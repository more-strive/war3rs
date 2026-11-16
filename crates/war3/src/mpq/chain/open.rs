//! 开档族：open_archive/node_views/open_file(+block_ext)/notify_callback/finish_non_archive/mount_filerec/read_volume_table（Storm!266/268 模型）。
use super::*;

impl ArchiveChain {
    /// Storm!266（0x22820；`#266(name, idx, flags, &slot)`，E-0044 参形）。
    ///
    /// 入口门（E-0044 入口段）：name==NULL/空 或 out==NULL → SetLastError(0x57)
    /// 返 0；flags bit0 且开卷未命中 → SetLastError(0xf)。开卷+表解析体
    /// （0x1f0c0 名折叠/查找——未决边界）由 E-0006 已验证的 [`Archive::open`]
    /// 承载；flags bit1/bit2 布尔、0x1050 头缓冲、+0x130=0、GetFileSize→+0x134、
    /// +0x258=0 的写序照 E-0098 §2 逐点落位，末段 0x20af0 入链，返回=插入结果。
    ///
    /// `handle`：CreateFileA 产物的模型替身（真柄值=运行期；字段语义不受影响）。
    pub fn open_archive(&mut self, path: &[u8], key: i32, flags: u32) -> Result<usize, StormError> {
        if path.is_empty() || path[0] == 0 {
            return Err(StormError {
                last_error: LAST_ERROR_INVALID_PARAM,
            });
        }
        let open_path =
            PathBuf::from(std::str::from_utf8(&copy_cap(path, PATH_CAP)).map_err(|_| {
                StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                }
            })?);
        // 模型替身：0x1f0c0 开卷（E-0006 已验证）。
        let volume = match Archive::open(&open_path) {
            Ok(a) => a,
            Err(_) => {
                if flags & 1 != 0 {
                    return Err(StormError {
                        last_error: LAST_ERROR_OPEN_FAILED,
                    });
                }
                return Err(StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                });
            }
        };
        // GetFileSize（0x22a40 call [0x1504115c]）→ +0x134（0x22a4e）。
        let file_size = std::fs::metadata(&open_path)
            .map(|m| m.len() as u32)
            .unwrap_or(0);

        let mut rec = ArchiveRec::new_zeroed(copy_cap(path, PATH_CAP), key, open_path);
        rec.os_handle = self.synth_handle(); // CreateFileA 模型替身
        rec.flag_bit1 = (flags >> 1) & 1 != 0; // 0x22a01
        rec.flag_bit2 = (flags >> 2) & 1 != 0; // 0x22a1d
        rec.header_buf_cap = HEADER_BUF_CAP; // 0x22a30（0x1050）
        rec.archive_pos = 0; // 0x22a36
        rec.file_size = file_size; // 0x22a4e
        rec.switch_counter = 0; // 0x22a57
        rec.volume = Some(volume);
        let id = self.archives.len();
        self.archives.push(rec);
        if !self.chain_insert(id) {
            return Err(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            });
        }
        Ok(id)
    }

    // -- 0x1f850 读侧视图 --------------------------------------------------

    /// E-0093 `Node` 视图装配：+0x150 volume 间接（别名→源档）、+0x154 前缀串、
    /// +0x114 禁本地盘回退、+0x258>0 跳过——四个「写方未决」字段在此闭合。
    pub fn node_views(&self) -> Vec<Node<'_>> {
        self.order
            .iter()
            .map(|&id| {
                let rec = &self.archives[id];
                Node {
                    volume: rec.volume_of(&self.archives).map(|a| Volume {
                        archive: a,
                        local_fallback_blocked: rec.flag_bit2,
                    }),
                    prefix: rec.self_name.as_deref(),
                    skip: rec.switch_counter > 0,
                }
            })
            .collect()
    }

    // -- 268：文件开档三出口 ------------------------------------------------

    /// Storm!268（0x22d20）转录。0x1f850 查找（0x22db6；locale/平台为显式入参
    /// [`LocaleKey`]——Storm 运行期取 `[0x1504c2f0]`/`[0x1504c2f2]` 缺省，写方未
    /// 登记故成品显式传参不猜，E-0093 纪律；[`LocaleKey::NEUTRAL`]=四档 existing
    /// 条目 locale_platform 字全 `0x0` 的 en-US 中性语料定案，E-0130 语言维）后：
    ///
    /// - Miss → SetLastError(链尽 2) 返 0；
    /// - 本地盘命中（E-0098 ret 2）：流式（flags bit2）→ 句柄直出；否则本地盘
    ///   FILEREC——0x20600 池清零序建档、+0x8 路径（#501）、+0x10c=0x3a810 助手
    ///   @0x22e35、+0x110=柄、+0x144=1@0x22e51、+0x14c=0@0x22e5b；
    /// - MPQ 命中（E-0098 ret 1）：流式 → CreateFileA(卷路径)+SetFilePointer(
    ///   [block+0])@0x22eb9 句柄直出；否则 **FILEREC 挂载**——basename=
    ///   strrchr(':')→strrchr('\\\\')（0x22ed6/0x22ee6）、文件密钥
    ///   `(block.offset−[卷+0x130]+HashString(basename,3))^block.real`
    ///   （0x20000 门控@0x22f12，E-0007 同源）、扇区数 `(real−1+sector)/sector`
    ///   @0x22f46、扇区表 0xff00 门控 4*(n+1)@0x22f48，写序 +0x114=父卷@0x22f9f /
    ///   +0x11c=密钥@0x22fb0 / +0x128=扇区数@0x22fc1 / +0x110=-1@0x22fd2 /
    ///   +0x118=父 block 表项@0x22fdc / +0x12c=扇区表@0x22fe2 / +0x138=0x1000 缓冲
    ///   @0x22fed / +0x144=1@0x22ff5 / +0x14c=`[block+0x18]!=0 → [0x1505771c]`
    ///   否则 0（0x22fff/0x23007/0x2300e）/ +0x150=1@0x2301a / inc [卷+0x148]
    ///   @0x23024。
    ///
    /// 出口合流 0x23032：LeaveCS 后 `ebx!=0`（成功）才调回调
    /// `call [0x1504c2f4](名,[0x1504c2f8])`（0x23041-0x23052，stdcall）。
    pub fn open_file(
        &mut self,
        name: &[u8],
        flags: u32,
        gamedir: &Path,
    ) -> Result<OpenedFile, StormError> {
        self.open_file_with_block_ext(name, flags, gamedir, 0)
    }

    /// [`open_file`] 的装配变体：显式给 `[block+0x18]` 扩展字段值（写方未决，
    /// E-0098 未决项——装配层显式给值惯例，同 [`lookup`] 的 Node 视图）。
    /// locale/平台=中性缺省（语料定案，见 [`open_file`] 注）。
    pub fn open_file_with_block_ext(
        &mut self,
        name: &[u8],
        flags: u32,
        gamedir: &Path,
        block_ext18: u32,
    ) -> Result<OpenedFile, StormError> {
        self.open_file_full(name, flags, gamedir, LocaleKey::NEUTRAL, block_ext18)
    }

    /// [`open_file`] 的 locale 显式全参形（0x1f850 查找按入参 locale/平台走
    /// 严格/宽限两级探查，E-0048 批 E/G：中性条目 locale==0/platform==0 对任意
    /// 查询键宽限命中；非零 locale 条目的严格比对面在合成探查环测试
    /// `mpq_e0093` 已覆盖，语料无样本）。
    pub fn open_file_full(
        &mut self,
        name: &[u8],
        flags: u32,
        gamedir: &Path,
        locale: LocaleKey,
        block_ext18: u32,
    ) -> Result<OpenedFile, StormError> {
        let outcome = {
            let views = self.node_views();
            lookup::lookup(
                &views,
                None,
                name,
                flags,
                locale,
                &gamedir.to_string_lossy(),
                &self.crypt,
            )
        };
        match outcome {
            LookupOutcome::Archive {
                node, block_index, ..
            } => {
                // node 是链视图序号（0x1f850 走查步数），须经 order 映射回 slab 号。
                let slab = self.order[node];
                // volume 间接（0x1f850：+0x150 非零→源档卷）：别名命中取源档。
                let volume_id = self.archives[slab].source_archive.unwrap_or(slab);
                let (block, archive_pos) = {
                    let vol = &self.archives[volume_id];
                    let block = vol
                        .volume
                        .as_ref()
                        .and_then(|a| a.block_table.get(block_index as usize).copied())
                        .ok_or(StormError {
                            last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
                        })?;
                    (block, vol.archive_pos)
                };
                if flags & lookup::QUERY_FLAG_STREAM != 0 {
                    // CreateFileA(卷路径) + SetFilePointer([block+0])@0x22eb9。
                    let handle = self.synth_handle();
                    self.notify_callback(name);
                    return Ok(OpenedFile::ArchiveHit {
                        stream_handle: Some(handle),
                        filerec: None,
                    });
                }
                self.mount_filerec(
                    volume_id,
                    block_index,
                    block,
                    archive_pos,
                    name,
                    block_ext18,
                )?;
                self.notify_callback(name);
                Ok(OpenedFile::ArchiveHit {
                    stream_handle: None,
                    filerec: Some(self.files.len() - 1),
                })
            }
            other => self.finish_non_archive(other, flags, gamedir),
        }
    }

    // -- 0x22a90 / Storm!288：mode 派生查询形（E-0181 事实⑤/E-0048 导出锚）------

    /// 0x22a90（mode 派生文件开档包装，内部函数非导出）转录：`mov ecx,[0x1504c44c]`
    /// → bit0→|1、bit1→|2、链空∧全局 0→|1 兜底（=293 同一派生体，E-0181 事实⑤）
    /// → `0x22d20(0, flags, name, out)`（268 四参，a1=0 自链头）。locale 面为成品
    /// 显式入参（同 [`open_file_full`] 注记）。
    pub fn open_file_derived(
        &mut self,
        name: &[u8],
        gamedir: &Path,
        locale: LocaleKey,
    ) -> Result<OpenedFile, StormError> {
        let flags = self.derive_reopen_mode();
        self.open_file_full(name, flags, gamedir, locale, 0)
    }

    /// Storm!288（0x22250，`ret 0x4`）存在性查询形：flags 由 `[0x1504c44c]` bit0/1
    /// 派生 + 链头空且 mode==0 强置 bit0 兜底、ECX=0 自链头、出参三 NULL → 仅命中
    /// 布尔（E-0048 导出锚；mode 全局写方=`Storm#263` 唯一 setter，E-0172）。
    pub fn exists_288(&self, name: &[u8], gamedir: &str, locale: LocaleKey) -> bool {
        let flags = self.derive_reopen_mode();
        let views = self.node_views();
        lookup::query_exists(&views, name, flags, locale, gamedir, &self.crypt)
    }

    /// 268 出口合流（0x23032）：LeaveCS 后 `ebx!=0`（成功路径）才调
    /// `call [0x1504c2f4](名,[0x1504c2f8])`（0x23041-0x23052，stdcall 双参）。
    fn notify_callback(&mut self, name: &[u8]) {
        if let Some(cb) = &self.callback {
            let cookie = self.callback_cookie;
            cb(name, cookie);
        }
    }

    /// Local/Miss 出口的公共收尾（与 open_file 同形；拆出防重复）。
    fn finish_non_archive(
        &mut self,
        outcome: LookupOutcome,
        flags: u32,
        _gamedir: &Path,
    ) -> Result<OpenedFile, StormError> {
        match outcome {
            LookupOutcome::Miss { last_error } => Err(StormError { last_error }),
            LookupOutcome::Local { path } => {
                // CreateFileA（0x22de3 call [0x15041158]）模型替身。
                let file = std::fs::File::open(&path).map_err(|_| StormError {
                    last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
                })?;
                drop(file);
                let handle = self.synth_handle();
                if flags & lookup::QUERY_FLAG_STREAM != 0 {
                    self.notify_callback(path.as_bytes());
                    return Ok(OpenedFile::LocalDisk {
                        stream_handle: Some(handle),
                        filerec: None,
                    });
                }
                let mut rec = FileRec::pooled();
                rec.path = Some(copy_cap(path.as_bytes(), PATH_CAP)); // +0x8（规范化路径）
                rec.path_helper = Some(self.synth_handle()); // 0x3a810 助手@0x22e35 模型替身
                rec.os_handle = handle; // +0x110
                rec.refcount = 1; // +0x144 @0x22e51
                rec.stream_gate = false; // +0x14c=0 @0x22e5b
                let id = self.files.len();
                self.files.push(rec); // 0x20600 池 + 0x20520 入表
                self.notify_callback(path.as_bytes());
                Ok(OpenedFile::LocalDisk {
                    stream_handle: None,
                    filerec: Some(id),
                })
            }
            LookupOutcome::Archive { .. } => unreachable!("finish_non_archive 收 Archive 出口"),
        }
    }

    /// 268 挂载段（0x22ed0..0x23030）逐点写序。`name` 用于 basename 密钥派生；
    /// `block_ext18` 为 `[block+0x18]` 内存扩展字段的装配值（写方未决）。
    fn mount_filerec(
        &mut self,
        volume_id: usize,
        block_index: u32,
        block: BlockEntry,
        archive_pos: u32,
        name: &[u8],
        block_ext18: u32,
    ) -> Result<usize, StormError> {
        // basename：strrchr(':')→strrchr('\\')（0x22ed6/0x22ee6）。
        let base = super::super::base_name(name);
        // 文件密钥（E-0007 同源）：0x20000 门控@0x22f12。Storm 内存块节点的
        // offset 域=装载期重定基（装载体 0x15020a90 环 0x15020d3b..0x15020d79：
        // [卷+0x130]≠0 时逐节点 node[0]+=archive_pos，0 节点跳过），268 公式
        // （0x22f1b）再减回 [卷+0x130]——净算术=盘上相对 offset 直接进键，
        // 基准/嵌套档统一（[卷+0x130]=0 时两步相消；E-0098 裁决定谳，
        // probe_e0098_fixkey_rebase）。
        let mut key = self.crypt.hash_string(base, 3);
        if block.flags & FLAG_FIX_KEY != 0 {
            let node_offset = if block.offset == 0 {
                0
            } else {
                archive_pos.wrapping_add(block.offset)
            };
            key = node_offset.wrapping_sub(archive_pos).wrapping_add(key) ^ block.real_size;
        }
        // 扇区数 (real−1+sector)/sector @0x22f46（原文形；real=0 时 =0，与
        // (real+sector−1)/sector 等价）。
        let sector = self.archives[volume_id]
            .volume
            .as_ref()
            .map(|a| a.sector_size())
            .unwrap_or(0x200);
        let sector_count = block.real_size.wrapping_sub(1).wrapping_add(sector) / sector;
        // 扇区偏移表：0xff00 门控 4*(n+1) @0x22f48（0x04000000 扇区 CRC 档的表尾
        // 全档 CRC dword 不在本门读数内——偏移项仍是前 n+1 个，E-0043）。
        let sector_table = if block.compression() != 0 && block.real_size != 0 {
            Some(self.read_volume_table(volume_id, block, key, sector_count as usize)?)
        } else {
            None
        };

        let mut rec = FileRec::pooled(); // 0x20600 池清零序
        rec.volume = Some(volume_id); // +0x114 @0x22f9f
        rec.file_key = key; // +0x11c @0x22fb0
        rec.sector_count = sector_count; // +0x128 @0x22fc1
        rec.os_handle = HANDLE_INVALID; // +0x110=-1 @0x22fd2
        rec.block = Some(BlockSlot {
            index: block_index,
            entry: block,
            ext18: block_ext18, // [block+0x18] 内存扩展字段：写方未决，装配层显式给值
        }); // +0x118 @0x22fdc
        rec.sector_table = sector_table; // +0x12c @0x22fe2
        rec.buf_cap = MOUNT_BUF_CAP; // +0x138=0x1000 @0x22fed
        rec.refcount = 1; // +0x144 @0x22ff5
        rec.stream_gate = false; // 先按 0；下方 0x22fff 门控修正
        rec.stream_state = 1; // +0x150=1 @0x2301a
        let id = self.files.len();
        self.files.push(rec);
        // +0x14c 门控：[block+0x18]!=0 → [0x1505771c]，否则 0（0x22fff/0x23007/0x2300e）。
        // ext18 装配层给值（写方未决）。
        let gate_on = self.files[id].block.as_ref().is_some_and(|s| s.ext18 != 0);
        self.files[id].stream_gate = gate_on && self.stream_global;
        // inc [父卷+0x148]（挂载引用）@0x23024。
        self.archives[volume_id].mount_refs += 1;
        Ok(id)
    }

    /// 挂载扇区表读取（模型：路径重开卷文件取数——OS 句柄读的替身；表区
    /// FLAG_ENCRYPTED 时 key−1 整块解密，E-0007）。
    fn read_volume_table(
        &self,
        volume_id: usize,
        block: BlockEntry,
        key: u32,
        n: usize,
    ) -> Result<Vec<u32>, StormError> {
        use std::io::{Read, Seek, SeekFrom};
        let path = self.archives[volume_id].open_path.clone();
        let mut f = std::fs::File::open(&path).map_err(|_| StormError {
            last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
        })?;
        let tbl_len = 4 * (n + 1);
        let mut raw = vec![0u8; tbl_len];
        f.seek(SeekFrom::Start(
            self.archives[volume_id].archive_pos as u64 + block.offset as u64,
        ))
        .map_err(|_| StormError {
            last_error: LAST_ERROR_UNREGISTERED,
        })?;
        f.read_exact(&mut raw).map_err(|_| StormError {
            last_error: LAST_ERROR_UNREGISTERED,
        })?;
        if block.flags & FLAG_ENCRYPTED != 0 {
            self.crypt.decrypt(&mut raw, key.wrapping_sub(1));
        }
        Ok(raw
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect())
    }

    // -- 293：重开与嵌套挂载 ------------------------------------------------
}
