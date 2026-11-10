//! MPQ 归档头解析（P0 首个产品代码切片）。
//!
//! 证据锚：docs/EVIDENCE.md E-0003（Game.dll 装载序实证四归档；
//! 本模块对原始档做解析，解析事实即证据来源——AGENTS.md「解析检查纳入测试」）。
//! 基准档：testdata/WarcraftIIIFrozenThrone/war3.mpq
//! sha256 0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c（451,831,950 B）。

/// MPQ v0 头（UserData 之后/档首）：字段序为格式事实，不得增删重排。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderV0 {
    pub header_size: u32,
    pub archive_size: u32,
    pub format_version: u16,
    pub block_size_shift: u16,
    pub hash_table_pos: u32,
    pub block_table_pos: u32,
    pub hash_size: u32,
    pub block_count: u32,
}

/// 档首 magic："MPQ\x1a"。
pub const MAGIC: [u8; 4] = *b"MPQ\x1a";

/// 从档首字节解析 v0 头。buf 须 ≥ 32 字节；magic 不符返回 None。
pub fn parse_header_v0(buf: &[u8]) -> Option<HeaderV0> {
    if buf.len() < 32 || buf[..4] != MAGIC {
        return None;
    }
    let u16at = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
    // 具名内部 fn 而非闭包：闭包体内的 `?` 只能从闭包自身返回，返回类型不继承外层函数，
    // 闭包写法须显式标注 `-> Option<u32>` 才合法；下方 6 个字段调用共用，具名 fn 最直白。
    fn u32at(buf: &[u8], o: usize) -> Option<u32> {
        Some(u32::from_le_bytes(buf.get(o..o + 4)?.try_into().ok()?))
    }
    Some(HeaderV0 {
        header_size: u32at(buf, 4)?,
        archive_size: u32at(buf, 8)?,
        format_version: u16at(12),
        block_size_shift: u16at(14),
        hash_table_pos: u32at(buf, 16)?,
        block_table_pos: u32at(buf, 20)?,
        hash_size: u32at(buf, 24)?,
        block_count: u32at(buf, 28)?,
    })
}
