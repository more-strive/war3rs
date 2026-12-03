//! W3GS（`0xF7`）局域网 UDP 6112 发现与 TCP 建房/加入/大厅同步协议单源（E-0325 增补一 C6）。
//!
//! 全部帧魔数、opcode、端口、最大载荷长与字段序逐字节对齐 `Game.dll` 真字节取证
//! （`evidence/parsers/probe_e0325_w3gs_lan.py` → `evidence/summaries/e0325-w3gs-lan.txt`，32/32 PASS）。

use crate::glue::teamsetup::SlotRecord9B;
use std::net::Ipv4Addr;

/// W3GS 帧首字节魔数（`0x6f84a87b` / 全部序列化器首字节 `push 0xf7`）。
pub const W3GS_MAGIC: u8 = 0xF7;
/// 局域网 UDP 发现与缺省 TCP 监听端口（`0x6f84a991` / 五 UDP 发包站 `0x17e0` = 6112）。
pub const W3GS_DEFAULT_PORT: u16 = 6112;
/// 房主局域网广告定时刷新间隔（`0x6f84b0e0`: `push 0x1388` = 5000ms）。
pub const W3GS_ADVERTISE_REFRESH_MS: u64 = 5000;
/// `0x6f84a89c` 接收校验最大载荷长度（`0xffb` = 4091；总包长上限 4095）。
pub const W3GS_MAX_UDP_PAYLOAD: usize = 0x0FFB;

/// 产品 4CC：TFT `'W3XP'`（LE 线序 `'PX3W'`）与 RoC `'WAR3'`。
pub const PRODUCT_W3XP: u32 = u32::from_le_bytes(*b"PX3W");
pub const PRODUCT_WAR3: u32 = u32::from_le_bytes(*b"3RAW");
/// Warcraft III 1.27 版本号（`0x1b` = 27）。
pub const VERSION_127: u32 = 27;

// ── W3GS Opcode 常量（E-0325 增补一 Q2–Q4）──
pub const OP_PING_FROM_HOST: u8 = 0x01;
pub const OP_SLOTINFOJOIN: u8 = 0x04;
pub const OP_REJECTJOIN: u8 = 0x05;
pub const OP_PLAYERINFO: u8 = 0x06;
pub const OP_PLAYERLEFT: u8 = 0x07;
pub const OP_SLOTINFO: u8 = 0x09;
pub const OP_COUNTDOWN_START: u8 = 0x0A;
pub const OP_COUNTDOWN_END: u8 = 0x0B;
pub const OP_CHAT_FROM_HOST: u8 = 0x0F;
pub const OP_REQJOIN: u8 = 0x1E;
pub const OP_LEAVEGAME: u8 = 0x21;
pub const OP_CHAT_TO_HOST: u8 = 0x28;
pub const OP_SEARCHGAME: u8 = 0x2F;
pub const OP_GAMEINFO: u8 = 0x30;
pub const OP_CREATEGAME: u8 = 0x31;
pub const OP_REFRESHGAME: u8 = 0x32;
pub const OP_DECREATEGAME: u8 = 0x33;
pub const OP_MAPCHECK: u8 = 0x3D;
pub const OP_MAPSIZE: u8 = 0x42;
pub const OP_PONG_TO_HOST: u8 = 0x46;

/// `REJECTJOIN` (`0x05`) 拒绝码。
pub const REJECT_JOIN_FULL: u32 = 0x09;
pub const REJECT_JOIN_STARTED: u32 = 0x0A;
pub const REJECT_JOIN_WRONG_PASSWORD: u32 = 0x1B;

/// `CHAT_TO_HOST` / `CHAT_FROM_HOST` 载荷旗标。
pub const CHAT_FLAG_LOBBY: u8 = 0x10;
pub const CHAT_FLAG_TEAM_CHANGE: u8 = 0x11;
pub const CHAT_FLAG_COLOR_CHANGE: u8 = 0x12;
pub const CHAT_FLAG_RACE_CHANGE: u8 = 0x13;
pub const CHAT_FLAG_HANDICAP_CHANGE: u8 = 0x14;
pub const CHAT_FLAG_INGAME: u8 = 0x20;

/// 封装一条标准 W3GS 帧：`[0xF7, opcode, total_len_lo, total_len_hi, payload...]`。
pub fn frame_packet(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let total = 4usize.saturating_add(payload.len()).min(u16::MAX as usize);
    let mut out = Vec::with_capacity(total);
    out.push(W3GS_MAGIC);
    out.push(opcode);
    out.extend_from_slice(&(total as u16).to_le_bytes());
    out.extend_from_slice(&payload[..total - 4]);
    out
}

/// 从字节流头部尝试切出一条完整 W3GS 帧；返回 `Some((opcode, payload, consumed))`。
pub fn try_split_frame(buf: &[u8]) -> Result<Option<(u8, Vec<u8>, usize)>, &'static str> {
    if buf.len() < 4 {
        return Ok(None);
    }
    if buf[0] != W3GS_MAGIC {
        return Err("invalid-w3gs-magic");
    }
    let opcode = buf[1];
    let total = u16::from_le_bytes([buf[2], buf[3]]) as usize;
    if total < 4 {
        return Err("invalid-w3gs-length");
    }
    if buf.len() < total {
        return Ok(None);
    }
    Ok(Some((opcode, buf[4..total].to_vec(), total)))
}

/// 打包 16 字节 Windows `sockaddr_in`（`0x6f83eb10` 精确 16B）。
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

/// 构造 `statString` 明文块：`u32 flags + u8 0 + u16 width + u16 height + u32 crc + cstr map_path + cstr host_name`。
pub fn build_stat_string_encoded(
    game_flags: u32,
    map_width: u16,
    map_height: u16,
    map_crc: u32,
    map_path: &str,
    host_name: &str,
) -> Vec<u8> {
    let mut raw = Vec::with_capacity(16 + map_path.len() + host_name.len());
    raw.extend_from_slice(&game_flags.to_le_bytes());
    raw.push(0);
    raw.extend_from_slice(&map_width.to_le_bytes());
    raw.extend_from_slice(&map_height.to_le_bytes());
    raw.extend_from_slice(&map_crc.to_le_bytes());
    raw.extend_from_slice(map_path.as_bytes());
    raw.push(0);
    raw.extend_from_slice(host_name.as_bytes());
    raw.push(0);
    encode_stat_string(&raw)
}

/// 解析 `statString` 明文块，提取 `(game_flags, speed, map_path, host_name)`。
pub fn parse_stat_string_encoded(encoded: &[u8]) -> Option<(u32, u8, String, String)> {
    let raw = decode_stat_string(encoded);
    if raw.len() < 15 {
        return None;
    }
    let flags = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
    let speed = (flags & 0x03) as u8;
    let rest = &raw[13..];
    let z1 = rest.iter().position(|&b| b == 0)?;
    let map_path = String::from_utf8_lossy(&rest[..z1]).into_owned();
    let rest2 = &rest[z1 + 1..];
    let z2 = rest2.iter().position(|&b| b == 0).unwrap_or(rest2.len());
    let host_name = String::from_utf8_lossy(&rest2[..z2]).into_owned();
    Some((flags, speed, map_path, host_name))
}

fn read_u32_le(b: &[u8], off: &mut usize) -> Option<u32> {
    if *off + 4 > b.len() {
        return None;
    }
    let v = u32::from_le_bytes([b[*off], b[*off + 1], b[*off + 2], b[*off + 3]]);
    *off += 4;
    Some(v)
}

fn read_u16_le(b: &[u8], off: &mut usize) -> Option<u16> {
    if *off + 2 > b.len() {
        return None;
    }
    let v = u16::from_le_bytes([b[*off], b[*off + 1]]);
    *off += 2;
    Some(v)
}

fn read_u8(b: &[u8], off: &mut usize) -> Option<u8> {
    if *off >= b.len() {
        return None;
    }
    let v = b[*off];
    *off += 1;
    Some(v)
}

fn read_cstr_bytes<'a>(b: &'a [u8], off: &mut usize) -> Option<&'a [u8]> {
    let start = *off;
    let rel = b[start..].iter().position(|&c| c == 0)?;
    *off = start + rel + 1;
    Some(&b[start..start + rel])
}

/// UDP 局域网发现数据包（`0x2F..=0x33`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpW3gsPacket {
    SearchGame {
        product: u32,
        version: u32,
        host_counter: u32,
    },
    GameInfo {
        product: u32,
        version: u32,
        host_counter: u32,
        entry_key: u32,
        game_name: String,
        stat_encoded: Vec<u8>,
        slots_total: u32,
        game_type: u32,
        players_current: u32,
        slots_open: u32,
        uptime: u32,
        host_port: u16,
    },
    CreateGame {
        product: u32,
        version: u32,
        host_counter: u32,
    },
    RefreshGame {
        host_counter: u32,
        players_current: u32,
        slots_open: u32,
    },
    DecreateGame {
        host_counter: u32,
    },
}

impl UdpW3gsPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut p = Vec::new();
        match self {
            Self::SearchGame {
                product,
                version,
                host_counter,
            } => {
                p.extend_from_slice(&product.to_le_bytes());
                p.extend_from_slice(&version.to_le_bytes());
                p.extend_from_slice(&host_counter.to_le_bytes());
                frame_packet(OP_SEARCHGAME, &p)
            }
            Self::GameInfo {
                product,
                version,
                host_counter,
                entry_key,
                game_name,
                stat_encoded,
                slots_total,
                game_type,
                players_current,
                slots_open,
                uptime,
                host_port,
            } => {
                p.extend_from_slice(&product.to_le_bytes());
                p.extend_from_slice(&version.to_le_bytes());
                p.extend_from_slice(&host_counter.to_le_bytes());
                p.extend_from_slice(&entry_key.to_le_bytes());
                // GameInfoBlock (`0x6f83f3e0`): game_name, pwd(""), stat_string, slots_total, game_type
                p.extend_from_slice(game_name.as_bytes());
                p.push(0);
                p.push(0); // pwd = ""
                p.extend_from_slice(stat_encoded);
                p.push(0);
                p.extend_from_slice(&slots_total.to_le_bytes());
                p.extend_from_slice(&game_type.to_le_bytes());
                p.extend_from_slice(&players_current.to_le_bytes());
                p.extend_from_slice(&slots_open.to_le_bytes());
                p.extend_from_slice(&uptime.to_le_bytes());
                p.extend_from_slice(&host_port.to_le_bytes());
                frame_packet(OP_GAMEINFO, &p)
            }
            Self::CreateGame {
                product,
                version,
                host_counter,
            } => {
                p.extend_from_slice(&product.to_le_bytes());
                p.extend_from_slice(&version.to_le_bytes());
                p.extend_from_slice(&host_counter.to_le_bytes());
                frame_packet(OP_CREATEGAME, &p)
            }
            Self::RefreshGame {
                host_counter,
                players_current,
                slots_open,
            } => {
                p.extend_from_slice(&host_counter.to_le_bytes());
                p.extend_from_slice(&players_current.to_le_bytes());
                p.extend_from_slice(&slots_open.to_le_bytes());
                frame_packet(OP_REFRESHGAME, &p)
            }
            Self::DecreateGame { host_counter } => {
                p.extend_from_slice(&host_counter.to_le_bytes());
                frame_packet(OP_DECREATEGAME, &p)
            }
        }
    }

    pub fn decode(datagram: &[u8]) -> Option<Self> {
        if datagram.len() < 4 || datagram.len() - 4 > W3GS_MAX_UDP_PAYLOAD {
            return None;
        }
        let (op, payload, consumed) = try_split_frame(datagram).ok()??;
        if consumed != datagram.len() {
            return None;
        }
        let mut off = 0usize;
        match op {
            OP_SEARCHGAME => Some(Self::SearchGame {
                product: read_u32_le(&payload, &mut off)?,
                version: read_u32_le(&payload, &mut off)?,
                host_counter: read_u32_le(&payload, &mut off)?,
            }),
            OP_GAMEINFO => {
                let product = read_u32_le(&payload, &mut off)?;
                let version = read_u32_le(&payload, &mut off)?;
                let host_counter = read_u32_le(&payload, &mut off)?;
                let entry_key = read_u32_le(&payload, &mut off)?;
                let game_name =
                    String::from_utf8_lossy(read_cstr_bytes(&payload, &mut off)?).into_owned();
                let _pwd = read_cstr_bytes(&payload, &mut off)?;
                let stat_encoded = read_cstr_bytes(&payload, &mut off)?.to_vec();
                let slots_total = read_u32_le(&payload, &mut off)?;
                let game_type = read_u32_le(&payload, &mut off)?;
                let players_current = read_u32_le(&payload, &mut off)?;
                let slots_open = read_u32_le(&payload, &mut off)?;
                let uptime = read_u32_le(&payload, &mut off)?;
                let host_port = read_u16_le(&payload, &mut off)?;
                Some(Self::GameInfo {
                    product,
                    version,
                    host_counter,
                    entry_key,
                    game_name,
                    stat_encoded,
                    slots_total,
                    game_type,
                    players_current,
                    slots_open,
                    uptime,
                    host_port,
                })
            }
            OP_CREATEGAME => Some(Self::CreateGame {
                product: read_u32_le(&payload, &mut off)?,
                version: read_u32_le(&payload, &mut off)?,
                host_counter: read_u32_le(&payload, &mut off)?,
            }),
            OP_REFRESHGAME => Some(Self::RefreshGame {
                host_counter: read_u32_le(&payload, &mut off)?,
                players_current: read_u32_le(&payload, &mut off)?,
                slots_open: read_u32_le(&payload, &mut off)?,
            }),
            OP_DECREATEGAME => Some(Self::DecreateGame {
                host_counter: read_u32_le(&payload, &mut off)?,
            }),
            _ => None,
        }
    }
}

/// 打包 `SLOTINFO` / `SLOTINFOJOIN` 内嵌槽位字节块：`u8 num_slots + N×9B SlotRecord9B + u32 seed + u8 layout + u8 num_players`。
pub fn encode_slot_data(slots: &[SlotRecord9B], random_seed: u32, layout_style: u8) -> Vec<u8> {
    let n = slots.len().min(u8::MAX as usize);
    let mut out = Vec::with_capacity(1 + n * 9 + 6);
    out.push(n as u8);
    for s in &slots[..n] {
        out.extend_from_slice(&s.encode());
    }
    out.extend_from_slice(&random_seed.to_le_bytes());
    out.push(layout_style);
    out.push(n as u8);
    out
}

/// 解包 `SLOTINFO` / `SLOTINFOJOIN` 内嵌槽位字节块。
pub fn decode_slot_data(data: &[u8]) -> Option<(Vec<SlotRecord9B>, u32, u8)> {
    if data.is_empty() {
        return None;
    }
    let n = data[0] as usize;
    let need = 1 + n * 9 + 6;
    if data.len() < need {
        return None;
    }
    let mut slots = Vec::with_capacity(n);
    for i in 0..n {
        let off = 1 + i * 9;
        let arr: [u8; 9] = data[off..off + 9].try_into().ok()?;
        slots.push(SlotRecord9B::decode(arr));
    }
    let tail = 1 + n * 9;
    let seed = u32::from_le_bytes([data[tail], data[tail + 1], data[tail + 2], data[tail + 3]]);
    let layout_style = data[tail + 4];
    Some((slots, seed, layout_style))
}

/// TCP 握手与大厅同步包（E-0325 增补一 Q4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TcpW3gsPacket {
    PingFromHost(u32),
    PongToHost(u32),
    ReqJoin {
        host_counter: u32,
        entry_key: u32,
        listen_port: u16,
        peer_key: u32,
        player_name: String,
    },
    SlotInfoJoin {
        slot_data: Vec<u8>,
        player_id: u8,
        external_addr: [u8; 16],
    },
    RejectJoin(u32),
    PlayerInfo {
        counter: u32,
        player_id: u8,
        player_name: String,
    },
    PlayerLeft {
        player_id: u8,
        reason: u32,
    },
    SlotInfo {
        slot_data: Vec<u8>,
    },
    CountdownStart,
    CountdownEnd,
    LeaveGame(u32),
    Chat {
        from_host: bool,
        to_pids: Vec<u8>,
        from_pid: u8,
        flag: u8,
        extra: Vec<u8>,
    },
    MapCheck {
        map_path: String,
        file_size: u32,
        crc32: u32,
        xoro: u32,
        sha1: [u8; 20],
    },
    MapSize {
        size_flag: u8,
        map_size: u32,
    },
}

impl TcpW3gsPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut p = Vec::new();
        match self {
            Self::PingFromHost(v) => frame_packet(OP_PING_FROM_HOST, &v.to_le_bytes()),
            Self::PongToHost(v) => frame_packet(OP_PONG_TO_HOST, &v.to_le_bytes()),
            Self::ReqJoin {
                host_counter,
                entry_key,
                listen_port,
                peer_key,
                player_name,
            } => {
                p.extend_from_slice(&host_counter.to_le_bytes());
                p.extend_from_slice(&entry_key.to_le_bytes());
                p.push(0); // unknown cstr
                p.extend_from_slice(&listen_port.to_le_bytes());
                p.extend_from_slice(&peer_key.to_le_bytes());
                // PlayerIdent (`0x6f83f530`): cstr name + u8 extra_len(2) + [0,0]
                p.extend_from_slice(player_name.as_bytes());
                p.push(0);
                p.push(2);
                p.extend_from_slice(&[0, 0]);
                p.extend_from_slice(&encode_sockaddr_v4(Ipv4Addr::LOCALHOST, *listen_port));
                frame_packet(OP_REQJOIN, &p)
            }
            Self::SlotInfoJoin {
                slot_data,
                player_id,
                external_addr,
            } => {
                p.extend_from_slice(&(slot_data.len() as u16).to_le_bytes());
                p.extend_from_slice(slot_data);
                p.push(*player_id);
                p.extend_from_slice(external_addr);
                frame_packet(OP_SLOTINFOJOIN, &p)
            }
            Self::RejectJoin(r) => frame_packet(OP_REJECTJOIN, &r.to_le_bytes()),
            Self::PlayerInfo {
                counter,
                player_id,
                player_name,
            } => {
                p.extend_from_slice(&counter.to_le_bytes());
                p.push(*player_id);
                p.extend_from_slice(player_name.as_bytes());
                p.push(0);
                p.push(2);
                p.extend_from_slice(&[0, 0]);
                let zero_addr = [0u8; 16];
                p.extend_from_slice(&zero_addr);
                p.extend_from_slice(&zero_addr);
                frame_packet(OP_PLAYERINFO, &p)
            }
            Self::PlayerLeft { player_id, reason } => {
                p.push(*player_id);
                p.extend_from_slice(&reason.to_le_bytes());
                frame_packet(OP_PLAYERLEFT, &p)
            }
            Self::SlotInfo { slot_data } => {
                p.extend_from_slice(&(slot_data.len() as u16).to_le_bytes());
                p.extend_from_slice(slot_data);
                frame_packet(OP_SLOTINFO, &p)
            }
            Self::CountdownStart => frame_packet(OP_COUNTDOWN_START, &[]),
            Self::CountdownEnd => frame_packet(OP_COUNTDOWN_END, &[]),
            Self::LeaveGame(r) => frame_packet(OP_LEAVEGAME, &r.to_le_bytes()),
            Self::Chat {
                from_host,
                to_pids,
                from_pid,
                flag,
                extra,
            } => {
                let n = to_pids.len().min(u8::MAX as usize);
                p.push(n as u8);
                p.extend_from_slice(&to_pids[..n]);
                p.push(*from_pid);
                p.push(*flag);
                p.extend_from_slice(extra);
                frame_packet(
                    if *from_host {
                        OP_CHAT_FROM_HOST
                    } else {
                        OP_CHAT_TO_HOST
                    },
                    &p,
                )
            }
            Self::MapCheck {
                map_path,
                file_size,
                crc32,
                xoro,
                sha1,
            } => {
                p.extend_from_slice(&1u32.to_le_bytes());
                p.extend_from_slice(map_path.as_bytes());
                p.push(0);
                p.extend_from_slice(&file_size.to_le_bytes());
                p.extend_from_slice(&crc32.to_le_bytes());
                p.extend_from_slice(&xoro.to_le_bytes());
                p.extend_from_slice(sha1);
                frame_packet(OP_MAPCHECK, &p)
            }
            Self::MapSize {
                size_flag,
                map_size,
            } => {
                p.extend_from_slice(&1u32.to_le_bytes());
                p.push(*size_flag);
                p.extend_from_slice(&map_size.to_le_bytes());
                frame_packet(OP_MAPSIZE, &p)
            }
        }
    }

    pub fn decode(opcode: u8, payload: &[u8]) -> Option<Self> {
        let mut off = 0usize;
        match opcode {
            OP_PING_FROM_HOST => Some(Self::PingFromHost(read_u32_le(payload, &mut off)?)),
            OP_PONG_TO_HOST => Some(Self::PongToHost(read_u32_le(payload, &mut off)?)),
            OP_REQJOIN => {
                let host_counter = read_u32_le(payload, &mut off)?;
                let entry_key = read_u32_le(payload, &mut off)?;
                let _unk = read_cstr_bytes(payload, &mut off)?;
                let listen_port = read_u16_le(payload, &mut off)?;
                let peer_key = read_u32_le(payload, &mut off)?;
                let player_name =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let extra_len = read_u8(payload, &mut off)? as usize;
                if off + extra_len > payload.len() {
                    return None;
                }
                Some(Self::ReqJoin {
                    host_counter,
                    entry_key,
                    listen_port,
                    peer_key,
                    player_name,
                })
            }
            OP_SLOTINFOJOIN => {
                let slen = read_u16_le(payload, &mut off)? as usize;
                if off + slen + 1 + 16 > payload.len() {
                    return None;
                }
                let slot_data = payload[off..off + slen].to_vec();
                off += slen;
                let player_id = read_u8(payload, &mut off)?;
                let external_addr: [u8; 16] = payload[off..off + 16].try_into().ok()?;
                Some(Self::SlotInfoJoin {
                    slot_data,
                    player_id,
                    external_addr,
                })
            }
            OP_REJECTJOIN => Some(Self::RejectJoin(read_u32_le(payload, &mut off)?)),
            OP_PLAYERINFO => {
                let counter = read_u32_le(payload, &mut off)?;
                let player_id = read_u8(payload, &mut off)?;
                let player_name =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let extra_len = read_u8(payload, &mut off)? as usize;
                if off + extra_len > payload.len() {
                    return None;
                }
                Some(Self::PlayerInfo {
                    counter,
                    player_id,
                    player_name,
                })
            }
            OP_PLAYERLEFT => {
                let player_id = read_u8(payload, &mut off)?;
                let reason = read_u32_le(payload, &mut off)?;
                Some(Self::PlayerLeft { player_id, reason })
            }
            OP_SLOTINFO => {
                let slen = read_u16_le(payload, &mut off)? as usize;
                if off + slen > payload.len() {
                    return None;
                }
                Some(Self::SlotInfo {
                    slot_data: payload[off..off + slen].to_vec(),
                })
            }
            OP_COUNTDOWN_START => Some(Self::CountdownStart),
            OP_COUNTDOWN_END => Some(Self::CountdownEnd),
            OP_LEAVEGAME => Some(Self::LeaveGame(read_u32_le(payload, &mut off)?)),
            OP_CHAT_FROM_HOST | OP_CHAT_TO_HOST => {
                let n = read_u8(payload, &mut off)? as usize;
                if off + n + 2 > payload.len() {
                    return None;
                }
                let to_pids = payload[off..off + n].to_vec();
                off += n;
                let from_pid = read_u8(payload, &mut off)?;
                let flag = read_u8(payload, &mut off)?;
                let extra = payload[off..].to_vec();
                Some(Self::Chat {
                    from_host: opcode == OP_CHAT_FROM_HOST,
                    to_pids,
                    from_pid,
                    flag,
                    extra,
                })
            }
            OP_MAPCHECK => {
                let _unk = read_u32_le(payload, &mut off)?;
                let map_path =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let file_size = read_u32_le(payload, &mut off)?;
                let crc32 = read_u32_le(payload, &mut off)?;
                let xoro = read_u32_le(payload, &mut off)?;
                if off + 20 > payload.len() {
                    return None;
                }
                let sha1: [u8; 20] = payload[off..off + 20].try_into().ok()?;
                Some(Self::MapCheck {
                    map_path,
                    file_size,
                    crc32,
                    xoro,
                    sha1,
                })
            }
            OP_MAPSIZE => {
                let _unk = read_u32_le(payload, &mut off)?;
                let size_flag = read_u8(payload, &mut off)?;
                let map_size = read_u32_le(payload, &mut off)?;
                Some(Self::MapSize {
                    size_flag,
                    map_size,
                })
            }
            _ => None,
        }
    }

    /// 构造大厅聊天文本包（`flag = 0x10`, NUL 结尾 UTF-8）。
    pub fn lobby_chat(from_host: bool, to_pids: Vec<u8>, from_pid: u8, text: &str) -> Self {
        let mut extra = text.as_bytes().to_vec();
        extra.push(0);
        Self::Chat {
            from_host,
            to_pids,
            from_pid,
            flag: CHAT_FLAG_LOBBY,
            extra,
        }
    }

    /// 若本包为大厅聊天（`flag == 0x10`）则提取其正文文本。
    pub fn lobby_chat_text(&self) -> Option<String> {
        if let Self::Chat { flag, extra, .. } = self {
            if *flag == CHAT_FLAG_LOBBY {
                let end = extra.iter().position(|&b| b == 0).unwrap_or(extra.len());
                return Some(String::from_utf8_lossy(&extra[..end]).into_owned());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip_header_and_length() {
        let pkt = frame_packet(OP_SEARCHGAME, &[1, 2, 3]);
        assert_eq!(&pkt[..4], &[0xF7, OP_SEARCHGAME, 7, 0]);
        let (op, payload, consumed) = try_split_frame(&pkt).unwrap().unwrap();
        assert_eq!(op, OP_SEARCHGAME);
        assert_eq!(payload, vec![1, 2, 3]);
        assert_eq!(consumed, pkt.len());
        assert!(try_split_frame(&pkt[..3]).unwrap().is_none());
        assert!(try_split_frame(&[0x00, 1, 2, 3]).is_err());
    }

    #[test]
    fn udp_packets_roundtrip() {
        let cases = [
            UdpW3gsPacket::SearchGame {
                product: PRODUCT_W3XP,
                version: VERSION_127,
                host_counter: 7,
            },
            UdpW3gsPacket::CreateGame {
                product: PRODUCT_W3XP,
                version: VERSION_127,
                host_counter: 9,
            },
            UdpW3gsPacket::RefreshGame {
                host_counter: 9,
                players_current: 2,
                slots_open: 6,
            },
            UdpW3gsPacket::DecreateGame { host_counter: 9 },
        ];
        for c in cases {
            let bytes = c.encode();
            assert_eq!(&bytes[..1], &[W3GS_MAGIC]);
            assert_eq!(UdpW3gsPacket::decode(&bytes).as_ref(), Some(&c));
        }
    }

    #[test]
    fn gameinfo_roundtrip_with_statstring() {
        let stat = build_stat_string_encoded(
            0x1234 | 2,
            128,
            128,
            0xAB_CD_EF_01,
            "Maps\\(2)BootyBay.w3m",
            "Thrall",
        );
        let pkt = UdpW3gsPacket::GameInfo {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: 42,
            entry_key: 99,
            game_name: "Thrall's Game".to_string(),
            stat_encoded: stat,
            slots_total: 8,
            game_type: 1,
            players_current: 1,
            slots_open: 7,
            uptime: 12,
            host_port: 6112,
        };
        let bytes = pkt.encode();
        let back = UdpW3gsPacket::decode(&bytes).unwrap();
        let UdpW3gsPacket::GameInfo {
            game_name,
            stat_encoded,
            slots_total,
            players_current,
            host_port,
            ..
        } = back
        else {
            panic!("wrong variant");
        };
        assert_eq!(game_name, "Thrall's Game");
        assert_eq!(slots_total, 8);
        assert_eq!(players_current, 1);
        assert_eq!(host_port, 6112);
        let (flags, speed, map_path, host_name) = parse_stat_string_encoded(&stat_encoded).unwrap();
        assert_eq!(speed, 2);
        assert_eq!(map_path, "Maps\\(2)BootyBay.w3m");
        assert_eq!(host_name, "Thrall");
        assert_eq!(flags & 0x03, 2);
    }

    #[test]
    fn stat_string_mask_encoding_roundtrip() {
        // 偶数字节 +1 且掩码位清 0；奇数字节原样且掩码位置 1（每 7 字节一组前置掩码）。
        let raw: Vec<u8> = (0u8..=13).collect();
        let enc = encode_stat_string(&raw);
        assert_eq!(enc.len(), 2 * (1 + 7)); // 2 组
        assert_eq!(decode_stat_string(&enc), raw);
    }

    #[test]
    fn tcp_packets_roundtrip() {
        let slot_data = encode_slot_data(
            &[
                SlotRecord9B {
                    player_id: 1,
                    download_percent: 100,
                    slot_status: 2,
                    is_computer: 0,
                    team: 0,
                    color: 0,
                    race: 0x20,
                    ai_difficulty: 1,
                    handicap: 100,
                },
                SlotRecord9B {
                    player_id: 0,
                    download_percent: 255,
                    slot_status: 0,
                    is_computer: 0,
                    team: 0,
                    color: 1,
                    race: 0x20,
                    ai_difficulty: 1,
                    handicap: 100,
                },
            ],
            0x1234_5678,
            3,
        );
        let cases = [
            TcpW3gsPacket::PingFromHost(0xDEAD_BEEF),
            TcpW3gsPacket::PongToHost(0xDEAD_BEEF),
            TcpW3gsPacket::RejectJoin(REJECT_JOIN_FULL),
            TcpW3gsPacket::PlayerLeft {
                player_id: 3,
                reason: 7,
            },
            TcpW3gsPacket::CountdownStart,
            TcpW3gsPacket::CountdownEnd,
            TcpW3gsPacket::LeaveGame(7),
            TcpW3gsPacket::ReqJoin {
                host_counter: 1,
                entry_key: 2,
                listen_port: 6112,
                peer_key: 3,
                player_name: "Jaina".to_string(),
            },
            TcpW3gsPacket::SlotInfoJoin {
                slot_data: slot_data.clone(),
                player_id: 2,
                external_addr: encode_sockaddr_v4(Ipv4Addr::LOCALHOST, 6112),
            },
            TcpW3gsPacket::SlotInfo { slot_data },
            TcpW3gsPacket::lobby_chat(true, vec![0xFF], 1, "gl hf"),
            TcpW3gsPacket::lobby_chat(false, vec![1], 2, "你 好"),
            TcpW3gsPacket::MapCheck {
                map_path: "Maps\\(2)BootyBay.w3m".to_string(),
                file_size: 100,
                crc32: 7,
                xoro: 8,
                sha1: [9u8; 20],
            },
            TcpW3gsPacket::MapSize {
                size_flag: 1,
                map_size: 100,
            },
        ];
        for c in cases {
            let bytes = c.encode();
            let (op, payload, consumed) = try_split_frame(&bytes).unwrap().unwrap();
            assert_eq!(consumed, bytes.len());
            let back = TcpW3gsPacket::decode(op, &payload).unwrap();
            assert_eq!(back, c);
        }
        // 聊天文本提取
        let chat = TcpW3gsPacket::lobby_chat(true, vec![0xFF], 1, "hello");
        assert_eq!(chat.lobby_chat_text().as_deref(), Some("hello"));
    }

    #[test]
    fn slot_data_roundtrip() {
        let slots = vec![SlotRecord9B {
            player_id: 5,
            download_percent: 100,
            slot_status: 2,
            is_computer: 0,
            team: 1,
            color: 4,
            race: 1,
            ai_difficulty: 2,
            handicap: 80,
        }];
        let enc = encode_slot_data(&slots, 77, 3);
        let (back, seed, layout) = decode_slot_data(&enc).unwrap();
        assert_eq!(back, slots);
        assert_eq!(seed, 77);
        assert_eq!(layout, 3);
    }

    #[test]
    fn sockaddr_v4_is_16_bytes_af_inet() {
        let b = encode_sockaddr_v4(Ipv4Addr::new(192, 168, 1, 5), 6112);
        assert_eq!(b.len(), 16);
        assert_eq!(u16::from_le_bytes([b[0], b[1]]), 2);
        assert_eq!(u16::from_be_bytes([b[2], b[3]]), 6112);
        assert_eq!(&b[4..8], &[192, 168, 1, 5]);
    }
}
