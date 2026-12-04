//! UDP 局域网发现数据包（`0x2F..=0x33`）。

use super::*;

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
