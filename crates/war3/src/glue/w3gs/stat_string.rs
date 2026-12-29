//! `statString` 明文块/7-bit 掩码编码与 sockaddr 编码。

use super::*;

pub fn encode_sockaddr_v4(ip: Ipv4Addr, port: u16) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0..2].copy_from_slice(&2u16.to_le_bytes()); // AF_INET
    b[2..4].copy_from_slice(&port.to_be_bytes());
    b[4..8].copy_from_slice(&ip.octets());
    b
}

/// 编码 W3GS `statString`（每 7 字节前置 1 字节高位掩码，避免 NUL 截断；兼容原版 1.27 与 `decode_w3g_stat_string`）。
pub fn encode_stat_string(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + raw.len() / 7 + 2);
    for chunk in raw.chunks(7) {
        let mut mask = 1u8;
        let mut block = [0u8; 7];
        for (i, &b) in chunk.iter().enumerate() {
            if b % 2 == 0 {
                block[i] = b + 1;
            } else {
                block[i] = b;
                mask |= 1u8 << (i + 1);
            }
        }
        out.push(mask);
        out.extend_from_slice(&block[..chunk.len()]);
    }
    out
}

/// 解码 W3GS `statString`（还原每 7 字节高位掩码编码）。
pub fn decode_stat_string(encoded: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(encoded.len());
    let mut i = 0usize;
    while i < encoded.len() {
        let mask = encoded[i];
        i += 1;
        for bit in 0..7 {
            if i >= encoded.len() {
                break;
            }
            let b = encoded[i];
            i += 1;
            if (mask & (1u8 << (bit + 1))) == 0 {
                out.push(b.wrapping_sub(1));
            } else {
                out.push(b);
            }
        }
    }
    out
}

/// statString 明文块内 `map_path` 的 cstr 缓冲上限（`FUN_6f04dcb0(buf, 0x36)`，含 NUL；E-0331 增补 Q10b）。
pub const STATSTR_MAP_PATH_CAP: usize = 0x36;
/// statString 明文块内 `creator` 的 cstr 缓冲上限（`cap 0x10` → `stat+0x8a`）。
pub const STATSTR_CREATOR_CAP: usize = 0x10;

/// `statString` 明文块解码结果（E-0331 增补 Q10 布局；`stat` 结构域与 case 4 消费面见
/// `glue/lansession/lmjoin_sel_e0331`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatStringPlain {
    /// `stat+0x31`：游戏速度（`0=SLOW/1=NORMAL/2=FAST`；解码体校验 `<=2`，超限整块判失败）。
    pub speed: u8,
    /// `stat+0x34`：高级选项旗标（与速度**分立的独立字段、无位剥离**；`0x648`=默认旗标，
    /// `AdvancedOptionsDisplay::SetFlags` 对其隐藏整板，E-0331 增补 Q10a/Q6）。
    pub adv_flags: u32,
    /// `stat+0x38`：地图宽（格）。
    pub map_width: u16,
    /// `stat+0x3a`：地图高（格）。
    pub map_height: u16,
    /// `stat+0x3c`：地图 CRC32。
    pub map_crc: u32,
    /// `stat+0x54`：地图相对路径（cap [`STATSTR_MAP_PATH_CAP`] 含 NUL）。
    pub map_path: String,
    /// `stat+0x8a`：创建者名（cap [`STATSTR_CREATOR_CAP`] 含 NUL）。
    pub creator: String,
    /// `stat+0x40..0x54`：可选 20B SHA-1（缺 ⇒ 原版清零，此处 `None`）。
    pub map_sha1: Option<[u8; 20]>,
}

/// cstr 编码端内容上限（`cap` 含 NUL ⇒ 内容至多 `cap−1` 字节；原版按裸字节截断，不回落码点边界）。
fn cstr_bytes_capped(s: &str, cap: usize) -> &[u8] {
    let b = s.as_bytes();
    if cap == 0 || b.len() < cap {
        b
    } else {
        &b[..cap - 1]
    }
}

/// 构造 `statString` 明文块并按 7-bit 掩码编码（E-0331 增补 Q10 双向布局）：
/// `[0] u8 speed`、`[1..4] u32 adv_flags LE`、`[5..6] u16 map_w`、`[7..8] u16 map_h`、
/// `[9..12] u32 map_crc`、`cstr map_path`、`cstr creator`、尾 `1B`（→`stat+0x30`）。
/// `map_path`/`creator` 超上限按原版 cstr 读回口径截到 `cap−1` 字节内容。
///
/// **未决**：尾 `1B` 的取值来源未证（编码体 `0x6f841bf0` 尾段未逐句，任务记录未决①），产品取
/// `0x00` 显式占位；20B SHA-1 支未在本构造器暴露（原版「缺则清零」为合法态）。
pub fn build_stat_string_encoded(
    speed: u8,
    adv_flags: u32,
    map_width: u16,
    map_height: u16,
    map_crc: u32,
    map_path: &str,
    creator: &str,
) -> Vec<u8> {
    build_map_stat_string_encoded(
        speed, adv_flags, [map_width, map_height], map_crc, map_path, creator, None,
    )
}

/// Map statString including the optional digest after the C strings and tail flag.
pub fn build_map_stat_string_encoded(
    speed: u8,
    adv_flags: u32,
    [map_width, map_height]: [u16; 2],
    map_crc: u32,
    map_path: &str,
    creator: &str,
    map_sha1: Option<[u8; 20]>,
) -> Vec<u8> {
    let mut raw = Vec::with_capacity(34 + map_path.len() + creator.len());
    raw.push(speed);
    raw.extend_from_slice(&adv_flags.to_le_bytes());
    raw.extend_from_slice(&map_width.to_le_bytes());
    raw.extend_from_slice(&map_height.to_le_bytes());
    raw.extend_from_slice(&map_crc.to_le_bytes());
    raw.extend_from_slice(cstr_bytes_capped(map_path, STATSTR_MAP_PATH_CAP));
    raw.push(0);
    raw.extend_from_slice(cstr_bytes_capped(creator, STATSTR_CREATOR_CAP));
    raw.push(0);
    raw.push(0); // 尾 1B → stat+0x30（取值未证，任务记录未决①）
    if let Some(sha1) = map_sha1 {
        raw.extend_from_slice(&sha1);
    }
    encode_stat_string(&raw)
}

/// 解析 `statString` 明文块（E-0331 增补 Q10 解码体 `0x6f842750` 顺序读模型）：
/// `speed <= 2` 门 → creator 后**必读 `1B`**（→`stat+0x30`）→ 恰余 20B 读 SHA-1、余 0 则 SHA-1
/// 缺（原版清零），其余尾形判失败（尾游标==总长，`0x6f8428b5 cmp ecx,edx`）。
///
/// **未决**：尾门段 `0x6f84284f..0x6f8428b5` 未逐句转录，顺序读模型按摘要（任务记录未决②）。
pub fn parse_stat_string_encoded(encoded: &[u8]) -> Option<StatStringPlain> {
    let raw = decode_stat_string(encoded);
    let mut off = 0usize;
    let speed = read_u8(&raw, &mut off)?;
    if speed > 2 {
        return None;
    }
    let adv_flags = read_u32_le(&raw, &mut off)?;
    let map_width = read_u16_le(&raw, &mut off)?;
    let map_height = read_u16_le(&raw, &mut off)?;
    let map_crc = read_u32_le(&raw, &mut off)?;
    let map_path = String::from_utf8_lossy(read_cstr_bytes(&raw, &mut off)?).into_owned();
    let creator = String::from_utf8_lossy(read_cstr_bytes(&raw, &mut off)?).into_owned();
    let _trailing = read_u8(&raw, &mut off)?; // → stat+0x30
    let map_sha1 = if raw.len() - off == 20 {
        let mut sha = [0u8; 20];
        sha.copy_from_slice(&raw[off..off + 20]);
        off += 20;
        Some(sha)
    } else {
        None
    };
    if off != raw.len() {
        return None;
    }
    Some(StatStringPlain {
        speed,
        adv_flags,
        map_width,
        map_height,
        map_crc,
        map_path,
        creator,
        map_sha1,
    })
}
