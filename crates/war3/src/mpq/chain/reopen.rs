//! 重开族：reopen_archive/nested_archive_from_mount/alias_archive（Storm!293/270 模型）。
use super::*;

impl ArchiveChain {
    /// Storm!293（0x22ae0）转录。mode 派生三则 → 268 → 节点 `[+0x110]==INVALID`
    /// （`cmp imm8 0xff` 符号扩展，0x22b68）分流：
    ///
    /// - **INVALID（MPQ 挂载 FILEREC）**：`[block+0xc]&0x1ff00` 非零 → 0x21610 关
    ///   + SetLastError(0x3ee)@0x22cf9 返 0；否则嵌套档 ARCHIVEREC 0x25c 建档：
    ///   +0/+4 链域清零（0x22c07/0x22c0d）、+0x8=#501(name)、+0x10c=[卷+0x10c]@
    ///   0x22c3f、+0x110=[卷+0x110]@0x22c53、+0x258=0@0x22c62、+0x114=(flags>>2)&1
    ///   @0x22c6c、+0x118=arg2 键@0x22c75、+0x148=1@0x22c7b、+0x14c=父 FILEREC@
    ///   0x22c85、+0x138=0x20 缓冲@0x22ca1、+0x130=[block+0]@0x22caf、+0x134=
    ///   [block+8]+[block+0]@0x22cc0、0x20af0 入链、恒返 1；
    /// - **非 INVALID（本地盘 FILEREC：+0x110=实柄）**：0x21610 关旧节点@0x22b72 →

    ///   mode 重派生 → 0x1f030 本地盘存在性@0x22bb6（模型=路径存在检查；体未解=
    ///   边界）→ 266 重开（name,arg2,arg3,out）@0x22bc3，返回=266 结果。
    ///
    /// 293 的 mode 无 bit2（∈{1,2,3}），故 268 子调永不走流式句柄形态，
    /// `out` 恒为节点。
    pub fn reopen_archive(
        &mut self,
        name: &[u8],
        key: i32,
        flags: u32,
        gamedir: &Path,
    ) -> Result<usize, StormError> {
        let mode = self.derive_reopen_mode();
        let opened = self.open_file(name, mode, gamedir)?;
        let filerec = match opened {
            OpenedFile::ArchiveHit {
                stream_handle: None,
                filerec,
            }
            | OpenedFile::LocalDisk {
                stream_handle: None,
                filerec,
            } => filerec.expect("293：mode 无 bit2 时 out 恒为节点"),
            _ => unreachable!("293：mode 派生不含 bit2，268 不产流式句柄"),
        };
        let is_mount = self.files[filerec].os_handle == HANDLE_INVALID;
        if !is_mount {
            // 本地盘 FILEREC：关旧（0x21610@0x22b72）→ 0x1f030 → 266 重开。
            let path = self.files[filerec].path.clone().ok_or(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            self.close_file(filerec);
            // 0x1f030 本地盘存在性（体未解——模型按存在性检查记录边界）。
            if !std::path::Path::new(std::str::from_utf8(&path).map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?)
            .exists()
            {
                return Err(StormError {
                    last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
                });
            }
            let id = self.open_archive(&path, key, flags)?;
            return Ok(id);
        }
        // 嵌套档路径：[block+0xc]&0x1ff00 非零 → 关 + SetLastError(0x3ee)@0x22cf9；
        // 否则嵌套 ARCHIVEREC 建档（0x22bdb..0x22ceb）。
        let slot = self.files[filerec]
            .block
            .clone()
            .expect("挂载 FILEREC 必有 block");
        if slot.entry.flags & 0x1_ff00 != 0 {
            self.close_file(filerec);
            return Err(StormError {
                last_error: lookup::LAST_ERROR_BLOCK_REJECTED,
            });
        }
        Ok(self.nested_archive_from_mount(filerec, name, key, flags))
    }

    /// 293 嵌套档建档段（0x22bdb..0x22ceb）独立面：入参=挂载 FILEREC（+0x110==-1、
    /// block 已过 0x1ff00 门）+ 293 实参。逐点写序：+0/+4 链域清零（0x22c07/0x22c0d）、
    /// +0x8=#501(name)（0x22c18-0x22c22）、+0x10c=[卷+0x10c]@0x22c3f、
    /// +0x110=[卷+0x110]@0x22c53、+0x258=0@0x22c62、+0x114=(flags>>2)&1@0x22c6c、
    /// +0x118=arg2 键@0x22c75、+0x148=1@0x22c7b、+0x14c=父 FILEREC@0x22c85、
    /// +0x138=0x20 缓冲@0x22ca1、+0x130=[block+0]@0x22caf、+0x134=[block+8]+[block+0]
    /// @0x22cc0、0x20af0 入链@0x22cc6、恒返 1@0x22cd8。表解析属运行期行为
    /// （嵌套档双表从父档存储读）——本刀不实现（volume=None）。
    pub fn nested_archive_from_mount(
        &mut self,
        filerec: usize,
        name: &[u8],
        key: i32,
        flags: u32,
    ) -> usize {
        let parent_volume = self.files[filerec].volume.expect("挂载 FILEREC 必有父卷");
        let slot = self.files[filerec]
            .block
            .clone()
            .expect("挂载 FILEREC 必有 block");
        let mut rec = ArchiveRec::new_zeroed(
            copy_cap(name, PATH_CAP),
            key,
            PathBuf::new(), // 嵌套档无独立 OS 路径（共享父卷句柄）
        );
        rec.os_handle = self.archives[parent_volume].os_handle; // +0x10c 共享父卷句柄
        rec.flag_bit1 = self.archives[parent_volume].flag_bit1; // +0x110 继承
        rec.flag_bit2 = (flags >> 2) & 1 != 0; // +0x114 @0x22c6c
        rec.mount_refs = 1; // +0x148 @0x22c7b
        rec.parent_file = Some(filerec); // +0x14c @0x22c85
        rec.header_buf_cap = NESTED_BUF_CAP; // +0x138=0x20 @0x22ca1
        rec.archive_pos = slot.entry.offset; // +0x130 @0x22caf
        rec.file_size = slot.entry.real_size.wrapping_add(slot.entry.offset); // +0x134 @0x22cc0
        let id = self.archives.len();
        self.archives.push(rec);
        self.chain_insert(id); // 0x20af0 @0x22cc6
        id // 恒返 1 @0x22cd8
    }

    // -- 0x23070：别名开档 ---------------------------------------------------

    /// 0x23070（内部函数，导出表无指向）转录：a1（源档）NULL 即断言 0x57；
    /// ARCHIVEREC 0x25c 建档（flags 8）+0/+4 清零、+0x8=#501(源路径)@0x23112 侧、
    /// +0x10c=[源+0x10c]@0x23127、+0x118=arg3 键@0x23138、+0x150=源档指针
    /// （`89 b7`@0x23145）、+0x154=arg2 名内联串（#501 cap 0x7fffffff@0x2313e-
    /// 0x23155）、+0x258=0@0x2314b、+0x148=1@0x2315a + inc [源+0x148]@0x23164、
    /// 自链头降序插入（同 0x20af0 口径@0x2316a）、恒返 1。
    pub fn alias_archive(
        &mut self,
        source: usize,
        name: &[u8],
        key: i32,
    ) -> Result<usize, StormError> {
        let src = self.archives.get(source).ok_or(StormError {
            last_error: LAST_ERROR_INVALID_PARAM,
        })?;
        let mut rec = ArchiveRec::new_zeroed(
            copy_cap(&src.path, PATH_CAP), // +0x8=#501(源路径)
            key,
            src.open_path.clone(),
        );
        rec.os_handle = src.os_handle; // +0x10c=[源+0x10c] 共享源句柄
        rec.source_archive = Some(source); // +0x150（0x23145）
        rec.self_name = Some(copy_cap(name, usize::MAX)); // +0x154 cap 0x7fffffff
        rec.mount_refs = 1; // +0x148=1 @0x2315a
                            // +0x258=0（0x2314b）在 new() 内。
        let id = self.archives.len();
        self.archives.push(rec);
        self.archives[source].mount_refs += 1; // inc [源+0x148] @0x23164
        self.chain_insert(id); // 自链头降序（0x2316a）
        Ok(id) // 恒返 1 @0x231ec
    }

    // -- 嵌套档表解析（产品承载面） ------------------------------------------

    /// 嵌套档装配期双表解析。[`nested_archive_from_mount`] 按 E-0098 只写字段
    /// （volume=None——原版 293 建档段不解析表，+0x138=0x20 头缓冲即懒解析形态；
    /// **解析时机未证**，本面以装配期急解析等价承载，如实注记）。
    ///
    /// 双表从父卷文件字节读出：base=父卷 `archive_pos`+block 偏移（语料深度 1 时
    /// 父 pos=0，与 +0x130=[block+0] 直录等值；**深层嵌套的累加口径未证**——
    /// E-0098 只直录 [block+0]，边界注记）。293 的 0x1ff00 门已拒收压缩族 ⇒
    /// STORED 嵌套档头在父档字节内原样可读（语料四嵌套实体 T.mpq/War3_low.mpq/
    /// War3_med.mpq/A.mpq 全 flags=0x80000000，E-0130 面＋块级复核）。成功后
    /// volume 参与链查档/挂载读（open_path 承载父卷路径——FILEREC 读经
    /// [卷+0x130]+block 偏移定位，`read_file_rec` 同式）。
    ///
    /// 边界：非嵌套档（无父 FILEREC）→ 0x57；父 FILEREC 缺卷/block（合成残形）
    /// 或头解析失败 → LAST_ERROR_UNREGISTERED（原版懒解析失败面未证，不猜）。
    pub fn attach_nested_volume(&mut self, id: usize) -> Result<(), StormError> {
        let parent_file = self.archives[id].parent_file.ok_or(StormError {
            last_error: LAST_ERROR_INVALID_PARAM,
        })?;
        let volume_id = self.files[parent_file].volume.ok_or(StormError {
            last_error: LAST_ERROR_UNREGISTERED,
        })?;
        let slot = self.files[parent_file].block.clone().ok_or(StormError {
            last_error: LAST_ERROR_UNREGISTERED,
        })?;
        let (parent_pos, parent_path) = {
            let p = &self.archives[volume_id];
            (p.archive_pos as u64, p.open_path.clone())
        };
        if parent_path.as_os_str().is_empty() {
            // 父卷自身无路径承载（深层嵌套未接，同上边界注记）。
            return Err(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            });
        }
        let volume = Archive::open_at(&parent_path, parent_pos + slot.entry.offset as u64)
            .map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
        let rec = &mut self.archives[id];
        rec.open_path = parent_path;
        rec.volume = Some(volume);
        Ok(())
    }

    // -- 0x21610 / 0x205c0：文件关闭与广播 -----------------------------------
}
