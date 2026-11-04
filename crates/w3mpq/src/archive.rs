//! MPQ v1 归档读取器
//!
//! 覆盖经典 War3 场景：`.w3x/.w3m` 地图与 1.x 客户端 `war3.mpq` 等资源包。
//! 解析不可信输入，所有偏移/长度均做边界检查，损坏数据返回 [`MpqError::Corrupt`]。
//!
//! 域文件分层（§4.1）：本文件持格式词表（块标志/哨兵）、表条目类型、
//! `Archive` 装配与访问器；[`locate`]（头定位与表装载）、[`lookup`]
//! （名字查找）、[`reader`]（扇区读取管线与文件名表）分域落位。
//! 公共路径（`archive::FLAG_*` 等）不随分层漂移。

use crate::crypt;
use crate::error::{MpqError, Result};

mod locate;
mod lookup;
mod reader;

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

impl Archive {
    /// 从文件路径打开
    pub fn open<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        let data = std::fs::read(path)?;
        Self::from_bytes(data)
    }

    /// 从内存数据打开（接管所有权）
    pub fn from_bytes(data: Vec<u8>) -> Result<Self> {
        let mpq_offset = locate::locate_mpq(&data)?;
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

        let raw_hash = locate::read_table::<4>(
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

        let raw_block = locate::read_table::<4>(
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
}
