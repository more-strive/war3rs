//! 读取管线域：按名/按块索引取文件——密钥推导（FIX_KEY 公式 + 保护图裸名
//! 重试兼容）、单单元与扇区化两条解压路径、`(listfile)` 与探测名册。

use super::{
    Archive, BlockEntry, FLAG_COMPRESS, FLAG_EXISTS, FLAG_FIX_KEY, FLAG_IMPLODE, FLAG_SECTOR_CRC,
};
use crate::crypt;
use crate::decompress;
use crate::error::{MpqError, Result};

impl Archive {
    /// 按文件名读取（加密文件的密钥由文件名推导）。
    ///
    /// 保护图兼容：条目名与内容密钥可以不同源——DotA 6.83d 把条目挂在
    /// `scripts\war3map.j` 名下，内容却用裸名 `war3map.j` 的密钥加密。
    /// 首次解密校验失败（扇区偏移表越界/大小不符）时，用去路径的裸文件名
    /// 重推密钥再试一次（Ladik's MPQ Editor 同款兼容行为）。
    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let idx = self
            .find(name)
            .ok_or_else(|| MpqError::NotFound(name.to_string()))?;
        if idx >= self.block_table.len() {
            return Err(MpqError::Corrupt(format!(
                "哈希表指向越界块: {idx} >= {}",
                self.block_table.len()
            )));
        }
        let block = &self.block_table[idx];
        if !block.is_encrypted() {
            return self.read_block_inner(idx, None);
        }
        let key = self.file_key(block, name);
        match self.read_block_inner(idx, Some(key)) {
            Ok(d) => Ok(d),
            Err(primary) => {
                let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
                if base != name {
                    let alt = self.file_key(block, base);
                    // 裸名路径失败时透出裸名的错误而非 primary：裸名密钥在
                    // war3x 加密声音块上已实证正确（偏移表自校验），它的
                    // Err 是解密之后的真墙（如未支持压缩），primary 只是
                    // 「完整路径密钥解密失败」的表象
                    return self.read_block_inner(idx, Some(alt));
                }
                Err(primary)
            }
        }
    }

    /// 按块索引读取（加密块需要文件名推导密钥，此处无法提供）
    pub fn read_block(&self, index: usize) -> Result<Vec<u8>> {
        let block = self
            .block_table
            .get(index)
            .ok_or_else(|| MpqError::Corrupt(format!("块索引越界: {index}")))?;
        if block.is_encrypted() {
            return Err(MpqError::NeedNameForKey);
        }
        self.read_block_inner(index, None)
    }

    /// FIX_KEY 公式：`(hash(name) + file_position) ^ file_size`
    fn file_key(&self, block: &BlockEntry, name: &str) -> u32 {
        let mut key = crypt::hash_string(name, crypt::hash_type::FILE_KEY);
        if block.flags & FLAG_FIX_KEY != 0 {
            key = key.wrapping_add(block.file_position) ^ block.file_size;
        }
        key
    }

    fn read_block_inner(&self, index: usize, key: Option<u32>) -> Result<Vec<u8>> {
        let block = &self.block_table[index];
        if block.flags & FLAG_EXISTS == 0 {
            return Err(MpqError::Corrupt(format!("块 #{index} 不存在")));
        }
        let start = self
            .mpq_offset
            .checked_add(block.file_position as usize)
            .ok_or_else(|| MpqError::Corrupt("文件偏移溢出".into()))?;
        let end = start
            .checked_add(block.compressed_size as usize)
            .ok_or_else(|| MpqError::Corrupt("文件大小溢出".into()))?;
        if end > self.data.len() {
            return Err(MpqError::Corrupt(format!(
                "文件区域越界: [{start:#x}, {end:#x}) > {:#x}",
                self.data.len()
            )));
        }
        let payload = &self.data[start..end];
        if block.file_size == 0 {
            return Ok(Vec::new());
        }

        // 单单元文件：整块一次解压
        if block.is_single_unit() {
            let mut buf = payload.to_vec();
            if let Some(k) = key {
                crypt::decrypt_block(&mut buf, k);
            }
            if block.flags & FLAG_COMPRESS != 0 {
                return decompress::decompress_masked(&buf, block.file_size as usize);
            }
            if block.flags & FLAG_IMPLODE != 0 {
                // 单单元 implode：整块直接是 DCL 流，无扇区 mask 前缀
                // （StormLib SCompExplode 口径；真语料为扇区化 wts，此臂记假设档）
                return crate::explode::explode(&buf, block.file_size as usize);
            }
            return Ok(buf);
        }

        // 扇区化文件
        let sector = self.sector_size;
        let n_sectors = (block.file_size as usize).div_ceil(sector);
        // 压缩或带 CRC 的文件在数据前有 (n+1) 项扇区偏移表
        let has_offset_table = block.flags & (FLAG_COMPRESS | FLAG_SECTOR_CRC) != 0;
        let offsets: Option<Vec<u32>> = if has_offset_table {
            let need = (n_sectors + 1) * 4;
            if payload.len() < need {
                return Err(MpqError::Corrupt(format!(
                    "扇区偏移表越界: 需要 {need}，实际 {}",
                    payload.len()
                )));
            }
            let mut raw = payload[..need].to_vec();
            if let Some(k) = key {
                crypt::decrypt_block(&mut raw, k.wrapping_sub(1));
            }
            Some(
                raw.as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| u32::from_le_bytes(*c))
                    .collect(),
            )
        } else {
            None
        };

        let mut out = Vec::with_capacity(block.file_size as usize);
        for i in 0..n_sectors {
            let (s, e) = match &offsets {
                Some(v) => (v[i] as usize, v[i + 1] as usize),
                None => {
                    let s = i * sector;
                    let e = ((i + 1) * sector).min(payload.len());
                    (s, e)
                }
            };
            if s > e || e > payload.len() {
                return Err(MpqError::Corrupt(format!(
                    "扇区 #{i} 偏移越界: [{s:#x}, {e:#x}) > {:#x}",
                    payload.len()
                )));
            }
            let mut buf = payload[s..e].to_vec();
            if let Some(k) = key {
                crypt::decrypt_block(&mut buf, k.wrapping_add(i as u32));
            }
            let expected = ((block.file_size as usize) - i * sector).min(sector);
            if block.flags & FLAG_COMPRESS != 0 && buf.len() < expected {
                out.extend(decompress::decompress_masked(&buf, expected)?);
            } else if buf.len() == expected {
                out.extend_from_slice(&buf);
            } else {
                return Err(MpqError::Corrupt(format!(
                    "扇区 #{i} 大小不匹配: 存储 {}，期望 {expected}",
                    buf.len()
                )));
            }
        }
        Ok(out)
    }

    /// 解析 `(listfile)` 得到归档内文件名列表（无或损坏时为空）
    pub fn listfile_names(&self) -> Vec<String> {
        self.read("(listfile)")
            .map(|d| {
                String::from_utf8_lossy(&d)
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('#'))
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 归档内可读文件名：`(listfile)` + 探测常见 war3 地图段名（保护图常删 listfile）
    pub fn file_names(&self) -> Vec<String> {
        let mut names = self.listfile_names();
        let known = self.probe_names(
            &crate::WAR3_MAP_SEGMENTS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
        );
        for name in known {
            if !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                names.push(name);
            }
        }
        names.sort_by_key(|n| n.to_ascii_lowercase());
        names
    }

    /// 探测哪些候选名实际存在
    fn probe_names(&self, candidates: &[String]) -> Vec<String> {
        candidates
            .iter()
            .filter(|n| self.find(n).is_some())
            .cloned()
            .collect()
    }
}
