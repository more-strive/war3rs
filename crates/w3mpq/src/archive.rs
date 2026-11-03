//! MPQ v1 归档读取器
//!
//! 覆盖经典 War3 场景：`.w3x/.w3m` 地图与 1.x 客户端 `war3.mpq` 等资源包。
//! 解析不可信输入，所有偏移/长度均做边界检查，损坏数据返回 [`MpqError::Corrupt`]。

use crate::crypt;
use crate::decompress;
use crate::error::{MpqError, Result};

// ---- 块标志位（wowdev.wiki 规范） ----
pub const FLAG_IMPLODE: u32 = 0x0000_0100;
pub const FLAG_COMPRESS: u32 = 0x0000_0200;
pub const FLAG_ENCRYPTED: u32 = 0x0001_0000;
pub const FLAG_FIX_KEY: u32 = 0x0002_0000;
pub const FLAG_PATCH: u32 = 0x0010_0000;
pub const FLAG_SINGLE_UNIT: u32 = 0x0100_0000;
pub const FLAG_DELETE_MARKER: u32 = 0x0200_0000;
pub const FLAG_SECTOR_CRC: u32 = 0x0400_0000;
pub const FLAG_EXISTS: u32 = 0x8000_0000;

/// 哈希表中的哨兵值
pub const HASH_ENTRY_FREE: u32 = 0xFFFF_FFFF;
pub const HASH_ENTRY_DELETED: u32 = 0xFFFF_FFFE;

/// 哈希表条目快照（取证/名字字典反查用）
#[derive(Debug, Clone)]
pub struct HashEntryInfo {
    pub name1: u32,
    pub name2: u32,
    pub locale: u16,
    pub platform: u16,
    pub block_index: u32,
}

impl HashEntryInfo {
    pub fn is_free(&self) -> bool {
        self.block_index == HASH_ENTRY_FREE
    }
    pub fn is_deleted(&self) -> bool {
        self.block_index == HASH_ENTRY_DELETED
    }
    /// 指向有效块（名字存在且未删除）
    pub fn is_valid(&self) -> bool {
        self.block_index < HASH_ENTRY_DELETED
    }
}

/// 块表项（描述归档内一个文件）
#[derive(Debug, Clone)]
pub struct BlockEntry {
    /// 相对 MPQ 头起始的偏移
    pub file_position: u32,
    pub compressed_size: u32,
    pub file_size: u32,
    pub flags: u32,
}

impl BlockEntry {
    pub fn exists(&self) -> bool {
        self.flags & FLAG_EXISTS != 0
    }
    pub fn is_single_unit(&self) -> bool {
        self.flags & FLAG_SINGLE_UNIT != 0
    }
    pub fn is_encrypted(&self) -> bool {
        self.flags & FLAG_ENCRYPTED != 0
    }
    pub fn is_compressed(&self) -> bool {
        self.flags & (FLAG_COMPRESS | FLAG_IMPLODE) != 0
    }
}

#[derive(Debug, Clone)]
struct HashEntry {
    name1: u32,
    name2: u32,
    /// 语言 id：0 = 中性。保护图用它做文章（见 [`Archive::find`]）
    locale: u16,
    #[allow(dead_code)]
    platform: u16,
    block_index: u32,
}

/// 打开后的 MPQ 归档（数据全量驻留内存；地图级体积可接受）
#[derive(Debug, Clone)]
pub struct Archive {
    data: Vec<u8>,
    mpq_offset: usize,
    #[allow(dead_code)] // 留作诊断信息；v2+ 已在解析时拒绝
    format_version: u16,
    archive_size: u32,
    sector_size: usize,
    hash_table: Vec<HashEntry>,
    block_table: Vec<BlockEntry>,
}

fn is_mpq_v1(data: &[u8], off: usize) -> bool {
    data.get(off..off + 4) == Some(b"MPQ\x1A")
}

/// 解析 w3x/w3m 地图头，返回 MPQ 起始偏移提示（0 或非法时 None，交给对齐扫描兜底）
fn w3x_mpq_hint(data: &[u8]) -> Option<usize> {
    if !data.starts_with(b"HM3W") {
        return None;
    }
    // HM3W + u32 unknown + 地图名 cstring + u32 flags + u32 max_players + u32 mpq_offset
    let mut p = 8usize;
    let cap = data.len().min(8 + 1024);
    while p < cap && data[p] != 0 {
        p += 1;
    }
    if p + 12 > data.len() {
        return None;
    }
    let off = u32::from_le_bytes(data[p + 8..p + 12].try_into().unwrap()) as usize;
    (off > 0 && off < data.len()).then_some(off)
}

/// 定位 MPQ 头：w3x 提示 → 0x200 对齐扫描（`MPQ\x1A` 直头 / `MPQ\x1B` shunt）
fn locate_mpq(data: &[u8]) -> Result<usize> {
    if let Some(hint) = w3x_mpq_hint(data) {
        if is_mpq_v1(data, hint) {
            return Ok(hint);
        }
    }
    let limit = data.len().min(0x1_0000);
    let mut off = 0;
    while off + 4 <= limit {
        if is_mpq_v1(data, off) {
            return Ok(off);
        }
        if data[off..off + 4] == *b"MPQ\x1B" && off + 0x0C <= data.len() {
            let header_pos = u32::from_le_bytes(data[off + 8..off + 12].try_into().unwrap());
            let abs = off.saturating_add(header_pos as usize);
            if is_mpq_v1(data, abs) {
                return Ok(abs);
            }
        }
        off += 0x200;
    }
    Err(MpqError::NotArchive)
}

fn read_table<const N: usize>(
    data: &[u8],
    mpq_offset: usize,
    pos: u32,
    count: u32,
    key: u32,
) -> Result<Vec<[u32; N]>> {
    let count = count as usize;
    let total = count
        .checked_mul(N * 4)
        .ok_or_else(|| MpqError::Corrupt("表大小溢出".into()))?;
    let start = mpq_offset
        .checked_add(pos as usize)
        .ok_or_else(|| MpqError::Corrupt("表偏移溢出".into()))?;
    let end = start
        .checked_add(total)
        .ok_or_else(|| MpqError::Corrupt("表大小溢出".into()))?;
    if end > data.len() {
        return Err(MpqError::Corrupt(format!(
            "表区域越界: 需要 [{start:#x}, {end:#x})，实际 {:#x}",
            data.len()
        )));
    }
    let mut raw = data[start..end].to_vec();
    crypt::decrypt_block(&mut raw, key);
    (0..count)
        .map(|i| {
            let mut entry = [0u32; N];
            for (j, v) in entry.iter_mut().enumerate() {
                let at = i * N * 4 + j * 4;
                *v = u32::from_le_bytes(raw[at..at + 4].try_into().unwrap());
            }
            Ok(entry)
        })
        .collect()
}

impl Archive {
    /// 从文件路径打开
    pub fn open<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        let data = std::fs::read(path)?;
        Self::from_bytes(data)
    }

    /// 从内存数据打开（接管所有权）
    pub fn from_bytes(data: Vec<u8>) -> Result<Self> {
        let mpq_offset = locate_mpq(&data)?;
        let h = data
            .get(mpq_offset..mpq_offset + 0x20)
            .ok_or_else(|| MpqError::Corrupt("MPQ 头不完整".into()))?;
        let header_size = u32::from_le_bytes(h[0x04..0x08].try_into().unwrap());
        if header_size < 0x20 {
            return Err(MpqError::Corrupt(format!(
                "头大小异常: {header_size:#x}（< 0x20）"
            )));
        }
        let archive_size = u32::from_le_bytes(h[0x08..0x0C].try_into().unwrap());
        let format_version = u16::from_le_bytes(h[0x0C..0x0E].try_into().unwrap());
        if format_version > 0 {
            // v2+ 引入 HET/BET 表与 64 位扩展头，经典 War3 用不到
            return Err(MpqError::UnsupportedVersion(format_version));
        }
        let shift = u16::from_le_bytes(h[0x0E..0x10].try_into().unwrap());
        let sector_size = 512usize
            .checked_shl(shift as u32)
            .ok_or_else(|| MpqError::Corrupt(format!("扇区位移异常: {shift}")))?;
        let hash_pos = u32::from_le_bytes(h[0x10..0x14].try_into().unwrap());
        let block_pos = u32::from_le_bytes(h[0x14..0x18].try_into().unwrap());
        let hash_count = u32::from_le_bytes(h[0x18..0x1C].try_into().unwrap());
        let block_count = u32::from_le_bytes(h[0x1C..0x20].try_into().unwrap());

        if hash_count == 0 || !hash_count.is_power_of_two() {
            return Err(MpqError::Corrupt(format!(
                "哈希表大小非法: {hash_count}（须为 2 的幂）"
            )));
        }

        let raw_hash = read_table::<4>(
            &data,
            mpq_offset,
            hash_pos,
            hash_count,
            crypt::hash_table_key(),
        )?;
        let hash_table: Vec<HashEntry> = raw_hash
            .iter()
            .map(|e| HashEntry {
                name1: e[0],
                name2: e[1],
                locale: e[2] as u16,
                platform: (e[2] >> 16) as u16,
                block_index: e[3],
            })
            .collect();

        let raw_block = read_table::<4>(
            &data,
            mpq_offset,
            block_pos,
            block_count,
            crypt::block_table_key(),
        )?;
        let block_table: Vec<BlockEntry> = raw_block
            .iter()
            .map(|e| BlockEntry {
                file_position: e[0],
                compressed_size: e[1],
                file_size: e[2],
                flags: e[3],
            })
            .collect();

        // 解密结果合理性自检：至少一个哈希项指向有效块（全无效说明密钥/表解密错了）
        let valid = hash_table
            .iter()
            .filter(|e| e.block_index < block_count as u32)
            .count();
        if valid == 0 && block_count > 0 {
            return Err(MpqError::Corrupt("哈希表解密校验失败（无有效项）".into()));
        }

        Ok(Self {
            data,
            mpq_offset,
            format_version,
            archive_size,
            sector_size,
            hash_table,
            block_table,
        })
    }

    pub fn mpq_offset(&self) -> usize {
        self.mpq_offset
    }
    pub fn sector_size(&self) -> usize {
        self.sector_size
    }
    pub fn hash_table_size(&self) -> usize {
        self.hash_table.len()
    }
    pub fn block_count(&self) -> usize {
        self.block_table.len()
    }
    /// 头部声明的归档总大小
    pub fn archive_size(&self) -> u32 {
        self.archive_size
    }
    /// 归档是否被截断（下载不完整等）
    pub fn is_truncated(&self) -> bool {
        self.mpq_offset.saturating_add(self.archive_size as usize) > self.data.len()
    }

    pub fn block(&self, index: usize) -> Option<&BlockEntry> {
        self.block_table.get(index)
    }

    /// 迭代全部块表项
    pub fn blocks(&self) -> impl Iterator<Item = &BlockEntry> {
        self.block_table.iter()
    }

    /// 按桶下标迭代全部哈希表条目（含 FREE/DELETED 哨兵，用 [`HashEntryInfo::is_valid`] 判别）。
    /// 研究线用：名字字典反查（对候选名算 name1/name2 与全表比对）
    pub fn hash_entries(&self) -> impl Iterator<Item = (usize, HashEntryInfo)> + '_ {
        self.hash_table.iter().enumerate().map(|(i, e)| {
            (
                i,
                HashEntryInfo {
                    name1: e.name1,
                    name2: e.name2,
                    locale: e.locale,
                    platform: e.platform,
                    block_index: e.block_index,
                },
            )
        })
    }

    /// 按文件名查块索引（线性探测匹配，大小写不敏感，`/` 与 `\` 等价）。
    ///
    /// 同名多 locale 条目：优先中性（locale 0），否则取首个有效同名条目——
    /// 保护图常给 war3map.j 挂非零 locale 甩开"只认中性条目"的工具，
    /// StormLib 的打开语义就是"中性优先，退而求其次"
    pub fn find(&self, name: &str) -> Option<usize> {
        let mask = self.hash_table.len() - 1;
        let mut idx = (crypt::hash_string(name, crypt::hash_type::TABLE_OFFSET) as usize) & mask;
        let name1 = crypt::hash_string(name, crypt::hash_type::NAME_A);
        let name2 = crypt::hash_string(name, crypt::hash_type::NAME_B);
        let mut fallback: Option<usize> = None;
        for _ in 0..self.hash_table.len() {
            let e = &self.hash_table[idx];
            if e.name1 == name1 && e.name2 == name2 && e.block_index < HASH_ENTRY_DELETED {
                if e.locale == 0 {
                    return Some(e.block_index as usize);
                }
                fallback = fallback.or(Some(e.block_index as usize));
            }
            if e.block_index == HASH_ENTRY_FREE {
                break;
            }
            idx = (idx + 1) & mask;
        }
        fallback
    }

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
                    if let Ok(d) = self.read_block_inner(idx, Some(alt)) {
                        return Ok(d);
                    }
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
                return decompress::decompress_masked(&buf);
            }
            if block.flags & FLAG_IMPLODE != 0 {
                return Err(MpqError::UnsupportedCompression(0x08, "PKWARE DCL"));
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
                out.extend(decompress::decompress_masked(&buf)?);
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
