//! `ViewReplay` (`.w3g`) 与 `LoadSaved` (`.w3z`) 列表选中元数据直读解析（E-0329 C3）。
//!
//! 证据：E-0329 事实③（静态探针 Q3-C1/Q3-C2 ＋ Unicorn 真字节 Q3-E1）：
//! - `ViewReplay` 屏 13 case 2（`FUN_6f2dc0a0`）：
//!   - 选中无效时：`MapInfoPane::SetMapPath(NULL)` 清空，并将 `NumPlayersValue (+0x2f8)` 置空串 `""`；
//!   - 选中有效时：经 `FUN_6f30eab0` → `FUN_6f30e360` 读 `.w3g` 头 → `FUN_6f283400` 解码游戏设置块，
//!     提取地图路径传给 `MapInfoPane::SetMapPath (0x6f2e74c0)`，玩家数按 `"%d"` 写入 `NumPlayersValue`；
//! - `LoadSaved` 屏 14 case 2（`FUN_6f2dbb90`）：
//!   - 选中有效时：构造 `CSaveGame` 并调 `FUN_6f22fb40(path)` 读 `.w3z`；失败标记刷新列表；
//!   - 成功时：取存档摘要传 `MapInfoPane (0x6f2e4ff0)`、取地图路径传 `MapInfoPane::SetMapPath (0x6f2e74c0)`、
//!     拷贝 6×u32 版本/构建号字段至 `this+0x2f8..+0x30c`。

use crate::replay::{self, next_load_group};
use crate::save::{self, ChunkHeader};

/// `ViewReplay` 屏 13 选中 `.w3g` 提取的元数据（对应 `FUN_6f2dc0a0` 读出的地图路径与玩家数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayListMetadata {
    pub map_path: String,
    pub host_name: String,
    pub game_name: String,
    pub num_players: u32,
    pub slot_count: u32,
    pub magic: u32,
    pub version: u32,
    pub build: u32,
}

impl ReplayListMetadata {
    /// `FUN_6f2dc0a0` 格式化写入 `NumPlayersValue (+0x2f8)` 的 `"%d"` 串。
    pub fn format_num_players(&self) -> String {
        format!("{}", self.num_players)
    }
}

/// `LoadSaved` 屏 14 选中 `.w3z` 提取的元数据（对应 `FUN_6f2dbb90`：`FUN_6f1bfba0` 摘要、`FUN_6f1c62b0` 地图路径与 6×u32 版本字段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGameListMetadata {
    pub map_path: String,
    pub summary: String,
    pub version_words: [u32; 6],
}

/// 解码 WC3 `.w3g` 0x10 `GameCreate` 记录中的 7-bit 编码游戏设置串（`FUN_6f283400`）。
///
/// 每 8 字节为一组：`[mask, d0..d6]`，对第 `i ∈ 0..7` 字节，若 `(mask & (1 << (i + 1))) == 0`
/// 则原字节为 `d_i.wrapping_sub(1)`，否则为 `d_i`。
pub fn decode_w3g_stat_string(encoded: &[u8]) -> Vec<u8> {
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

/// 编码 WC3 `.w3g` 0x10 游戏设置块为无 NUL 7-bit 编码原始字节串（`FUN_6f283400` 逆操作）。
///
/// 明文布局：`u32 game_flags + u8 0 + u16 map_w + u16 map_h + u32 map_crc + cstr map_path + cstr host_name`。
/// 输出不含 `0x00`（mask 字节可能 `>= 0x80`，故按原始字节流返回而非 UTF-8 串）。
pub fn encode_w3g_stat_string(
    game_flags: u32,
    map_w: u16,
    map_h: u16,
    map_crc: u32,
    map_path: &str,
    host_name: &str,
) -> Vec<u8> {
    let mut plain = Vec::with_capacity(13 + map_path.len() + host_name.len() + 2);
    plain.extend_from_slice(&game_flags.to_le_bytes());
    plain.push(0);
    plain.extend_from_slice(&map_w.to_le_bytes());
    plain.extend_from_slice(&map_h.to_le_bytes());
    plain.extend_from_slice(&map_crc.to_le_bytes());
    plain.extend_from_slice(map_path.as_bytes());
    plain.push(0);
    plain.extend_from_slice(host_name.as_bytes());
    plain.push(0);

    let mut enc = Vec::with_capacity(plain.len() + plain.len() / 7 + 2);
    for chunk in plain.chunks(7) {
        let mut mask = 1u8;
        let mut group = Vec::with_capacity(chunk.len());
        for (idx, &b) in chunk.iter().enumerate() {
            if b % 2 == 0 {
                group.push(b.wrapping_add(1));
            } else {
                mask |= 1u8 << (idx + 1);
                group.push(b);
            }
        }
        enc.push(mask);
        enc.extend_from_slice(&group);
    }
    enc
}

/// 从解码后的游戏设置明文块读取 `(map_path, host_name)`（偏移 13 起两个 NUL 终止串）。
pub fn parse_decoded_stat_map_and_host(decoded: &[u8]) -> Option<(String, String)> {
    if decoded.len() <= 13 {
        return None;
    }
    let rest = &decoded[13..];
    let nul1 = rest.iter().position(|&b| b == 0)?;
    let map_path = String::from_utf8_lossy(&rest[..nul1]).into_owned();
    let rest2 = rest.get(nul1 + 1..).unwrap_or(&[]);
    let nul2 = rest2.iter().position(|&b| b == 0).unwrap_or(rest2.len());
    let host_name = String::from_utf8_lossy(&rest2[..nul2]).into_owned();
    Some((map_path, host_name))
}

fn read_cstr_slice(buf: &[u8], pos: &mut usize) -> Option<Vec<u8>> {
    let rest = buf.get(*pos..)?;
    let nul = rest.iter().position(|&b| b == 0)?;
    let out = rest[..nul].to_vec();
    *pos += nul + 1;
    Some(out)
}

/// 解析 `.w3g` 原始字节流提取 `ViewReplay` 所需元数据（复用 `crate::replay::parse`）。
pub fn extract_w3g_metadata(bytes: &[u8]) -> Option<ReplayListMetadata> {
    let rep = replay::parse(bytes).ok()?;
    let plain = rep.plaintext().ok()?;
    let group = next_load_group(&plain, 0);

    let mut map_path = String::new();
    let mut host_name = String::new();
    let mut game_name = String::new();
    let mut slot_count = 0u32;
    let mut has_host = false;
    let mut extra_players = 0u32;

    for rec in &group.others {
        match rec.subcode {
            0x10 => {
                // 0x10 GameCreate（E-0219 增补 6f83e290）：
                // [subcode 1][dword1 4][byte1 1][str1 cstr][blob4 len+data][str5 game_name]
                // [str6 cstr][str7 encoded_settings][dword8 slots][dword9][dword10]
                let body = plain.get(rec.offset..rec.offset + rec.len)?;
                let mut p = 1usize;
                if body.len() < p + 5 {
                    continue;
                }
                p += 5;
                let h_bytes = read_cstr_slice(body, &mut p)?;
                host_name = String::from_utf8_lossy(&h_bytes).into_owned();
                has_host = true;
                let blob_len = *body.get(p)? as usize;
                p += 1 + blob_len;
                let g_bytes = read_cstr_slice(body, &mut p)?;
                game_name = String::from_utf8_lossy(&g_bytes).into_owned();
                let _str6 = read_cstr_slice(body, &mut p)?;
                let encoded = read_cstr_slice(body, &mut p)?;
                let decoded = decode_w3g_stat_string(&encoded);
                if let Some((mp, stat_host)) = parse_decoded_stat_map_and_host(&decoded) {
                    if !mp.is_empty() {
                        map_path = mp;
                    }
                    if host_name.is_empty() && !stat_host.is_empty() {
                        host_name = stat_host;
                    }
                }
                if let Some(s_slice) = body.get(p..p + 4) {
                    slot_count = u32::from_le_bytes(s_slice.try_into().ok()?);
                }
            }
            0x16 => {
                extra_players = extra_players.saturating_add(1);
            }
            _ => {}
        }
    }

    if map_path.is_empty() {
        return None;
    }
    let num_players = if has_host {
        1 + extra_players
    } else {
        extra_players
    };
    Some(ReplayListMetadata {
        map_path,
        host_name,
        game_name,
        num_players,
        slot_count,
        magic: rep.header.magic,
        version: rep.header.version,
        build: rep.header.build,
    })
}

/// 从 RFC1950 stored 块流（`save::zlib_store_stream` 写出形）预扫描精确展开长度，
/// 供调用 `save::read_savegame(bytes, expected_len)` 时无需预先知道明文长度。
fn stored_zlib_uncompressed_len(payload: &[u8]) -> Option<usize> {
    if payload.len() < 6 {
        return None;
    }
    let cmf = payload[0];
    let flg = payload[1];
    if (cmf & 0x0f) != 8 || (((cmf as u16) << 8 | flg as u16) % 31) != 0 || (flg & 0x20) != 0 {
        return None;
    }
    let mut pos = 2usize;
    let mut total = 0usize;
    loop {
        let hdr = *payload.get(pos)?;
        pos += 1;
        let bfinal = (hdr & 1) != 0;
        let btype = (hdr >> 1) & 0x3;
        if btype != 0 {
            return None;
        }
        let len = u16::from_le_bytes(payload.get(pos..pos + 2)?.try_into().ok()?) as usize;
        let nlen = u16::from_le_bytes(payload.get(pos + 2..pos + 4)?.try_into().ok()?);
        if (len as u16) != !nlen {
            return None;
        }
        pos += 4;
        if pos.checked_add(len)? > payload.len() {
            return None;
        }
        pos += len;
        total = total.checked_add(len)?;
        if bfinal {
            break;
        }
    }
    (pos + 4 <= payload.len()).then_some(total)
}

/// 已知展开长度时解析 `.w3z` 原始字节流提取 `LoadSaved` 所需元数据（复用 `crate::save::read_savegame`）。
///
/// 按 `FUN_6f2dbb90`（`FUN_6f1bfba0` 摘要、`FUN_6f1c62b0` 地图路径与 6×u32 版本字段）组装。
pub fn extract_w3z_metadata_with_len(
    bytes: &[u8],
    expected_len: usize,
) -> Option<SavedGameListMetadata> {
    let (archive, content) = save::read_savegame(bytes, expected_len).ok()?;
    let map_path = String::from_utf8_lossy(&content.map.map_name).into_owned();
    if map_path.is_empty() {
        return None;
    }
    let first_hdr: Option<ChunkHeader> = save::first_header_of(&archive);
    let summary = format!(
        "{} (slots={}, budget_ms={})",
        map_path,
        content.slots.len(),
        content.clock.budget_2250
    );
    let version_words = [
        content.map.w3i_version,
        content.map.declared_player_slots,
        content.slots.len() as u32,
        content.clock.state_0278 as u32,
        first_hdr.map(|h| h.kind as u32).unwrap_or(0),
        first_hdr.map(|h| h.seq as u32).unwrap_or(0),
    ];
    Some(SavedGameListMetadata {
        map_path,
        summary,
        version_words,
    })
}

/// 自动探测 `save::write_savegame` stored zlib 展开长并解析 `.w3z` 元数据（`LoadSaved` 屏 14 case 2）。
pub fn extract_w3z_metadata(bytes: &[u8]) -> Option<SavedGameListMetadata> {
    let mut stream = save::ChunkStream::new(bytes);
    let mut payload = Vec::new();
    while let Some((_hdr, chunk)) = stream.next_chunk().ok()? {
        payload.extend_from_slice(chunk);
    }
    let expected_len = stored_zlib_uncompressed_len(&payload)?;
    extract_w3z_metadata_with_len(bytes, expected_len)
}
