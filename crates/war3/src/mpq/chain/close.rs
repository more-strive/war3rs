//! 闭档与读族：close_file/broadcast_close/read_file_rec（Storm!110 流式状态机）。
use super::*;

impl ArchiveChain {
    /// 0x21610 文件侧转录：哨兵/NULL 兜底（0x150494d0@0x21623——模型=越界号
    /// 静默跳过）、+0x144 dec@0x21660、dec 至 0 → 0x1e600 析构+0x2be40 释放
    /// （析构体内部未解=边界；模型以 refcount 归 0 表达析构态，列表条目保留）。
    pub fn close_file(&mut self, id: usize) -> bool {
        let Some(rec) = self.files.get_mut(id) else {
            return false; // 哨兵/非法号：静默（0x21623 NULL 兜底形）
        };
        if rec.refcount > 0 {
            rec.refcount -= 1;
        }
        true
    }

    /// 0x205c0 转录：遍历 [0x150494c8] 文件列表，`[node+0x24]==目标档` →
    /// `[node+0x1c]=flag`（0x205d5/0x205e0/0x205e5）。
    pub fn broadcast_close(&mut self, archive_id: usize, flag: u32) {
        for f in &mut self.files {
            if f.owner == archive_id {
                f.broadcast_flag = flag;
            }
        }
    }

    // -- 0x20110：FILEREC 读函数 ---------------------------------------------

    /// 0x20110..0x203ba 转录（扇区粒度随机读）：
    ///
    /// - 流式标签段（全部由 +0x14c!=0 门控@0x2013e）：offset==0 → `0x7de0(&+0x148,1)`
    ///   （体未解=边界，记调用事实）+ 清累计@0x2015d + 状态 2@0x20163；
    ///   `[+0x154]!=offset` → 状态 1（0x201a5/0x202b2/0x20345 三路同形）；
    ///   状态 2 读完成 → `add [+0x154], 本次读长`（0x20221/0x202fc/0x203a6）。
    /// - 读钳制：`[block+8]`=real_size 上界（+0x118→[+8] 读钳制）。
    /// - 数据面：+0x114=卷 → [卷+0x124]=扇区尺寸/[卷+0x128]=扇区表（0x2016d-
    ///   0x20185）；0x20080 扇区对齐两处；0x1fbe0 读主链（E-0006）@0x202cc；
    ///   0x3f200 拷贝两处。扇区解密/解压按 E-0007（表 key−1/扇区 key+序号）与
    ///   mod.rs 既有标记分发（模型以路径重开卷取数——OS 句柄读替身）。
    ///
    /// 返回实际读字节数（0 = offset 越界/EOF）。
    pub fn read_file_rec(
        &mut self,
        id: usize,
        offset: u64,
        buf: &mut [u8],
    ) -> Result<usize, StormError> {
        let (volume_id, slot, key) = {
            let f = self.files.get(id).ok_or(StormError {
                last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
            })?;
            let vol = f.volume.ok_or(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            let slot = f.block.clone().ok_or(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            (vol, slot, f.file_key)
        };
        // 流式标签段（+0x14c 门控）。
        if self.files[id].stream_gate {
            let f = &mut self.files[id];
            if offset == 0 {
                // 0x7de0(&+0x148,1)——体未解，仅记调用事实（mode 1）。
                self.list_helper_calls.push((0x148, 1));
                f.stream_accum = 0; // 0x2015d
                f.stream_state = 2; // 0x20163
            } else if f.stream_accum != offset as u32 {
                f.stream_state = 1; // 0x201a5/0x202b2/0x20345 非顺序
            }
        }
        // 读钳制：[block+8]=real_size。
        let real = slot.entry.real_size as u64;
        if offset >= real {
            return Ok(0);
        }
        // 单块单元（0x01000000）：268 挂载虽按 0xff00 门读了「表」，但其 FILEREC
        // 读路径（0x20110 三路形态对应面）未被 E-0098 契约覆盖——显式报错不猜实现
        // （语料 58 例，E-0043；读面缺口登记 e0110.md 未决）。
        if slot.entry.flags & super::super::FLAG_SINGLE_UNIT != 0 {
            return Err(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            });
        }
        let want = (buf.len() as u64).min(real - offset) as usize;

        use std::io::{Read, Seek, SeekFrom};
        let sector = self.archives[volume_id]
            .volume
            .as_ref()
            .map(|a| a.sector_size())
            .unwrap_or(0x200) as u64;
        let archive_pos = self.archives[volume_id].archive_pos as u64;
        let path = self.archives[volume_id].open_path.clone();
        let mut f = std::fs::File::open(&path).map_err(|_| StormError {
            last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
        })?;

        let mut out = 0usize;
        if let Some(table) = &self.files[id].sector_table {
            // 0x200 族：扇区偏移表粒度读（n=+0x128；表=+0x12c）。
            let n = self.files[id].sector_count as u64;
            let first = offset / sector;
            let last = (offset + want as u64 - 1) / sector;
            for k in first..=last.min(n.saturating_sub(1)) {
                let k = k as usize;
                let start = table[k] as u64;
                let end = table[k + 1] as u64;
                if end <= start {
                    return Err(StormError {
                        last_error: LAST_ERROR_UNREGISTERED,
                    });
                }
                let mut data = vec![0u8; (end - start) as usize];
                f.seek(SeekFrom::Start(
                    archive_pos + slot.entry.offset as u64 + start,
                ))
                .map_err(|_| StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                })?;
                f.read_exact(&mut data).map_err(|_| StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                })?;
                if slot.entry.flags & FLAG_ENCRYPTED != 0 {
                    self.crypt.decrypt(&mut data, key.wrapping_add(k as u32));
                }
                // 末扇区实长（mod.rs 同式）。
                let mut real_len = sector as usize;
                if k as u64 == n - 1 {
                    let tail = real as usize & (sector as usize - 1);
                    if tail != 0 {
                        real_len = tail;
                    }
                }
                let plain = if data.len() == real_len {
                    data
                } else {
                    // 标记字节分发（FUN_15015bf0；mod.rs 既有产品面，E-0043）。
                    let marker = *data.first().ok_or(StormError {
                        last_error: LAST_ERROR_UNREGISTERED,
                    })?;
                    super::super::decompress_marked(marker, &data[1..], real_len, slot.entry.flags)
                        .map_err(|_| StormError {
                            last_error: LAST_ERROR_UNREGISTERED,
                        })?
                };
                // 0x3f200 拷贝：扇区内切片对齐调用方窗口。
                let sec_base = k as u64 * sector;
                let from = (offset.saturating_sub(sec_base)) as usize;
                let to = ((offset + want as u64).saturating_sub(sec_base)) as usize;
                let from = from.min(plain.len());
                let to = to.min(plain.len());
                if to > from {
                    buf[out..out + (to - from)].copy_from_slice(&plain[from..to]);
                    out += to - from;
                }
            }
        } else {
            // 无压缩族/无表：直读（block.offset 起；0x20080 对齐后的直读形）。
            let mut data = vec![0u8; want];
            f.seek(SeekFrom::Start(
                archive_pos + slot.entry.offset as u64 + offset,
            ))
            .map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            f.read_exact(&mut data).map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            buf[..want].copy_from_slice(&data);
            out = want;
        }
        // 状态 2 读完成 → 累计 += 本次读长（0x20221/0x202fc/0x203a6）。
        if self.files[id].stream_gate && self.files[id].stream_state == 2 {
            self.files[id].stream_accum += out as u32;
        }
        Ok(out)
    }
}
