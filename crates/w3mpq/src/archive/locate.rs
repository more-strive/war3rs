//! MPQ 头定位与表装载：w3x 头提示 → 0x200 对齐扫描（直头/`MPQ\x1B` shunt），
//! 以及哈希表/块表区域的「边界校验 → 解密 → 定长条目解析」公共管线。

use crate::crypt;
use crate::error::{MpqError, Result};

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
pub(super) fn locate_mpq(data: &[u8]) -> Result<usize> {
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

/// 读取一张 N×u32 的已解密表（哈希表/块表共用：边界校验 → 整段解密 → 逐条切分）
pub(super) fn read_table<const N: usize>(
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
