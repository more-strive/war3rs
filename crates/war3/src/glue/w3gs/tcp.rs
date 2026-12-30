//! TCP 握手与大厅同步包及其内嵌槽位数据块。

use super::*;

/// 槽带解码结果，容量独立于已序列化的条数。
#[derive(Debug, PartialEq, Eq)]
pub struct SlotRecordBandData {
    pub slots: Vec<SlotRecord9B>,
    pub seed: u32,
    pub layout_style: u8,
    pub capacity: u8,
}

/// 打包 `SLOTINFO` / `SLOTINFOJOIN` 内嵌槽位字节块：`u8 num_slots + N×9B SlotRecord9B + u32 seed + u8 layout + u8 num_players`。
pub fn encode_slot_data(slots: &[SlotRecord9B], random_seed: u32, layout_style: u8) -> Vec<u8> {
    encode_slot_record_band(slots, random_seed, layout_style, slots.len().min(u8::MAX as usize) as u8)
}

/// E-0342 K1: the local session band carries its capacity independently of count.
pub fn encode_slot_record_band(
    slots: &[SlotRecord9B],
    random_seed: u32,
    layout_style: u8,
    capacity: u8,
) -> Vec<u8> {
    let n = slots.len().min(u8::MAX as usize);
    let mut out = Vec::with_capacity(1 + n * 9 + 6);
    out.push(n as u8);
    for s in &slots[..n] {
        out.extend_from_slice(&s.encode());
    }
    out.extend_from_slice(&random_seed.to_le_bytes());
    out.push(layout_style);
    out.push(capacity);
    out
}

/// 解包槽带前缀，按记录条数定位尾部字段（E-0342 K1）。
pub fn decode_slot_record_band(data: &[u8]) -> Option<SlotRecordBandData> {
    let (&count, body) = data.split_first()?;
    let (records, tail) = body.split_at_checked(usize::from(count) * 9)?;
    let [a, b, c, d, layout_style, capacity, ..] = *tail else {
        return None;
    };
    let slots = records
        .as_chunks::<9>()
        .0
        .iter()
        .copied()
        .map(SlotRecord9B::decode)
        .collect();
    Some(SlotRecordBandData {
        slots,
        seed: u32::from_le_bytes([a, b, c, d]),
        layout_style,
        capacity,
    })
}

/// 解包 `SLOTINFO` / `SLOTINFOJOIN` 内嵌槽位字节块。
pub fn decode_slot_data(data: &[u8]) -> Option<(Vec<SlotRecord9B>, u32, u8)> {
    let band = decode_slot_record_band(data)?;
    Some((band.slots, band.seed, band.layout_style))
}
/// `0x27` ACK 单条目（事实⑨：`u16 tick + 4N 字节载荷前片`，Router 侧按
/// tick + 4N memcmp 合并）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AckEntry {
    pub tick: u16,
    pub data: Vec<u8>,
}

/// `6f866970` 的本地建房请求。身份字段保留原始字节。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCreateRequest {
    pub template_id: u32,
    pub template_key: u32,
    pub request_word: u32,
    pub client_game_id: u32,
    player_name: Vec<u8>,
    player_data: Vec<u8>,
}

impl LocalCreateRequest {
    pub fn new(
        template_id: u32,
        template_key: u32,
        request_word: u32,
        client_game_id: u32,
        player_name: &[u8],
        player_data: &[u8],
    ) -> Option<Self> {
        if player_name.len() >= 16 || player_name.contains(&0) || player_data.len() > 8 {
            return None;
        }
        Some(Self {
            template_id,
            template_key,
            request_word,
            client_game_id,
            player_name: player_name.to_vec(),
            player_data: player_data.to_vec(),
        })
    }
}

/// `6f866d10` 的本地建房应答。room_word 来自 Router 房间 +0xdc。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalCreateReply {
    pub room_id: u32,
    pub room_word: u32,
    pub player_id: u8,
    pub peer_addr: [u8; 16],
}

/// TCP 握手与大厅同步包（E-0325 增补一 Q4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TcpW3gsPacket {
    PingFromHost(u32),
    PongToHost(u32),
    LocalCreateRequest(LocalCreateRequest),
    LocalCreateReply(LocalCreateReply),
    LocalCreateRejected,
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
    CountdownRequest(u32),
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
    // ── 对局内族（E-0325 增补二 C9–C12）──
    /// `0x08 PLAYERLOADED`：`[u8 slot]`。
    PlayerLoaded {
        slot: u8,
    },
    /// `0x1B` 踢出：空载荷。
    Kick,
    /// `0x1C` 原因槽：`[u32]`。
    InGameReason(u32),
    /// `0x23 GAMELOADED_SELF`：空载荷。
    GameLoadedSelf,
    /// `0x26` 动作批：`body` = `ChatHdr + u32 tick + payload`（`[u32 crc]` 由编解码补齐/校验）。
    Action {
        body: Vec<u8>,
    },
    /// `0x27` ACK：`[u8 count][count×(u16 tick + 4N data)]`。
    Ack {
        entries: Vec<AckEntry>,
    },
    /// `0x0C` 空回合：`[u16 gap]`（6B 帧）。
    TurnEmpty {
        gap: u16,
    },
    /// `0x48` 有 pending 回合：`[u16 gap][u16 crc16][data]`（len=8+data）。
    TurnPending {
        gap: u16,
        data: Vec<u8>,
    },
    /// `0x29` 对局内 ping：空载荷。
    PingToRouter,
    /// `0x14` Router ping：`[u8]`。
    RouterPing(u8),
    /// `0x3E STARTUPLOAD`：`[u32 file_idx][u8 slot][u32 offset]`。
    UploadStart {
        file_idx: u32,
        slot: u8,
        offset: u32,
    },
    /// `0x3F STARTDOWNLOAD`：`[u32 file_idx][u8 slot]`。
    DownloadStart {
        file_idx: u32,
        slot: u8,
    },
    /// `0x41` MAPCHECK 反向 echo（与 `0x3D` 同构）。
    MapCheckEcho {
        map_path: String,
        file_size: u32,
        crc32: u32,
        xoro: u32,
        sha1: [u8; 20],
    },
    /// `0x43 MAPPART`：`[u8 src][u8 dst][u32 idx][u32 crc][u16 len]+data`。
    MapPart {
        src: u8,
        dst: u8,
        file_idx: u32,
        crc32: u32,
        data: Vec<u8>,
    },
    /// `0x44` 分片 ACK：`[u8 src][u8 dst][u32 idx][u32 offset]`。
    MapPartAck {
        src: u8,
        dst: u8,
        file_idx: u32,
        offset: u32,
    },
    /// `0x45` 分片 NOT OK：`[u8 src][u8 dst][u32 idx]`。
    MapPartNotOk {
        src: u8,
        dst: u8,
        file_idx: u32,
    },
}

impl TcpW3gsPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut p = Vec::new();
        match self {
            Self::PingFromHost(v) => frame_packet(OP_PING_FROM_HOST, &v.to_le_bytes()),
            Self::PongToHost(v) => frame_packet(OP_PONG_TO_HOST, &v.to_le_bytes()),
            Self::LocalCreateRequest(request) => {
                for word in [
                    request.template_id,
                    request.template_key,
                    request.request_word,
                    request.client_game_id,
                ] {
                    p.extend_from_slice(&word.to_le_bytes());
                }
                p.extend_from_slice(&request.player_name);
                p.push(0);
                p.push(request.player_data.len() as u8);
                p.extend_from_slice(&request.player_data);
                frame_packet(OP_LOCAL_CREATE_REQUEST, &p)
            }
            Self::LocalCreateReply(reply) => {
                p.extend_from_slice(&reply.room_id.to_le_bytes());
                p.extend_from_slice(&reply.room_word.to_le_bytes());
                p.push(reply.player_id);
                p.extend_from_slice(&reply.peer_addr);
                frame_packet(OP_LOCAL_CREATE_REPLY, &p)
            }
            Self::LocalCreateRejected => frame_packet(OP_LOCAL_CREATE_REJECTED, &[]),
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
            Self::CountdownRequest(value) => {
                frame_packet(OP_COUNTDOWN_REQUEST, &value.to_le_bytes())
            }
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
            Self::PlayerLoaded { slot } => frame_packet(OP_PLAYERLOADED, &[*slot]),
            Self::Kick => frame_packet(OP_KICK, &[]),
            Self::InGameReason(r) => frame_packet(OP_INGAME_REASON, &r.to_le_bytes()),
            Self::GameLoadedSelf => frame_packet(OP_GAMELOADED_SELF, &[]),
            Self::Action { body } => {
                if body.is_empty() {
                    // E5: count=0/plen=0 → 6B 空帧（无 crc 无体）
                    frame_packet(OP_ACTION, &[])
                } else {
                    p.extend_from_slice(&crc32_ieee(body).to_le_bytes());
                    p.extend_from_slice(body);
                    frame_packet(OP_ACTION, &p)
                }
            }
            Self::Ack { entries } => {
                let n = entries.len().min(ACK_MAX_GROUPS);
                p.push(n as u8);
                for e in &entries[..n] {
                    p.extend_from_slice(&e.tick.to_le_bytes());
                    p.extend_from_slice(&e.data);
                }
                frame_packet(OP_ACK, &p)
            }
            Self::TurnEmpty { gap } => frame_packet(OP_TURN_EMPTY, &gap.to_le_bytes()),
            Self::TurnPending { gap, data } => {
                p.extend_from_slice(&gap.to_le_bytes());
                p.extend_from_slice(&crc16_of(data).to_le_bytes());
                p.extend_from_slice(data);
                frame_packet(OP_TURN_PENDING, &p)
            }
            Self::PingToRouter => frame_packet(OP_PING_TO_ROUTER, &[]),
            Self::RouterPing(v) => frame_packet(OP_ROUTER_PING, &[*v]),
            Self::UploadStart {
                file_idx,
                slot,
                offset,
            } => {
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.push(*slot);
                p.extend_from_slice(&offset.to_le_bytes());
                frame_packet(OP_UPLOAD_START, &p)
            }
            Self::DownloadStart { file_idx, slot } => {
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.push(*slot);
                frame_packet(OP_DOWNLOAD_START, &p)
            }
            Self::MapCheckEcho {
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
                frame_packet(OP_MAPCHECK_ECHO, &p)
            }
            Self::MapPart {
                src,
                dst,
                file_idx,
                crc32,
                data,
            } => {
                // 片上限 0x5A2（事实⑧ 三处独立门；超限截断由调用方负责）
                let data = &data[..data.len().min(MAP_CHUNK_MAX)];
                p.push(*src);
                p.push(*dst);
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.extend_from_slice(&crc32.to_le_bytes());
                p.extend_from_slice(&(data.len() as u16).to_le_bytes());
                p.extend_from_slice(data);
                frame_packet(OP_MAPPART, &p)
            }
            Self::MapPartAck {
                src,
                dst,
                file_idx,
                offset,
            } => {
                p.push(*src);
                p.push(*dst);
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.extend_from_slice(&offset.to_le_bytes());
                frame_packet(OP_MAPPART_ACK, &p)
            }
            Self::MapPartNotOk { src, dst, file_idx } => {
                p.push(*src);
                p.push(*dst);
                p.extend_from_slice(&file_idx.to_le_bytes());
                frame_packet(OP_MAPPART_NOTOK, &p)
            }
        }
    }

    pub fn decode(opcode: u8, payload: &[u8]) -> Option<Self> {
        let mut off = 0usize;
        match opcode {
            OP_PING_FROM_HOST => Some(Self::PingFromHost(read_u32_le(payload, &mut off)?)),
            OP_PONG_TO_HOST => Some(Self::PongToHost(read_u32_le(payload, &mut off)?)),
            OP_LOCAL_CREATE_REQUEST => {
                let template_id = read_u32_le(payload, &mut off)?;
                let template_key = read_u32_le(payload, &mut off)?;
                let request_word = read_u32_le(payload, &mut off)?;
                let client_game_id = read_u32_le(payload, &mut off)?;
                let player_name = read_cstr_bytes(payload, &mut off)?;
                let data_len = usize::from(read_u8(payload, &mut off)?);
                let player_data = &payload[off..];
                if player_data.len() != data_len {
                    return None;
                }
                LocalCreateRequest::new(
                    template_id,
                    template_key,
                    request_word,
                    client_game_id,
                    player_name,
                    player_data,
                )
                .map(Self::LocalCreateRequest)
            }
            OP_LOCAL_CREATE_REPLY => Some(Self::LocalCreateReply(LocalCreateReply {
                room_id: read_u32_le(payload, &mut off)?,
                room_word: read_u32_le(payload, &mut off)?,
                player_id: read_u8(payload, &mut off)?,
                peer_addr: payload[off..].try_into().ok()?,
            })),
            OP_LOCAL_CREATE_REJECTED => payload.is_empty().then_some(Self::LocalCreateRejected),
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
            OP_COUNTDOWN_REQUEST => Some(Self::CountdownRequest(read_u32_le(payload, &mut off)?)),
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
            OP_PLAYERLOADED => Some(Self::PlayerLoaded {
                slot: read_u8(payload, &mut off)?,
            }),
            OP_KICK => {
                if payload.is_empty() {
                    Some(Self::Kick)
                } else {
                    None
                }
            }
            OP_INGAME_REASON => Some(Self::InGameReason(read_u32_le(payload, &mut off)?)),
            OP_GAMELOADED_SELF => {
                if payload.is_empty() {
                    Some(Self::GameLoadedSelf)
                } else {
                    None
                }
            }
            OP_ACTION => {
                if payload.is_empty() {
                    return Some(Self::Action { body: Vec::new() });
                }
                let crc = read_u32_le(payload, &mut off)?;
                let body = payload[off..].to_vec();
                if body.len() > ACTION_MAX_DATA || crc32_ieee(&body) != crc {
                    return None;
                }
                Some(Self::Action { body })
            }
            OP_ACK => {
                let count = read_u8(payload, &mut off)? as usize;
                if count > ACK_MAX_GROUPS {
                    return None;
                }
                let rest = &payload[off..];
                if count == 0 {
                    return Some(Self::Ack {
                        entries: Vec::new(),
                    });
                }
                // 发送侧各条目同为 4N 前缀；按均分投影解码（条目 ≥2B tick）
                if rest.len() < count * 2 || rest.len() % count != 0 {
                    return None;
                }
                let step = rest.len() / count;
                let mut entries = Vec::with_capacity(count);
                for i in 0..count {
                    let chunk = &rest[i * step..(i + 1) * step];
                    entries.push(AckEntry {
                        tick: u16::from_le_bytes([chunk[0], chunk[1]]),
                        data: chunk[2..].to_vec(),
                    });
                }
                Some(Self::Ack { entries })
            }
            OP_TURN_EMPTY => {
                if payload.len() != 2 {
                    return None;
                }
                Some(Self::TurnEmpty {
                    gap: read_u16_le(payload, &mut off)?,
                })
            }
            OP_TURN_PENDING => {
                let gap = read_u16_le(payload, &mut off)?;
                let crc = read_u16_le(payload, &mut off)?;
                let data = payload[off..].to_vec();
                if data.len() > TURN_RECV_MAX_DATA || crc16_of(&data) != crc {
                    return None;
                }
                Some(Self::TurnPending { gap, data })
            }
            OP_PING_TO_ROUTER => {
                if payload.is_empty() {
                    Some(Self::PingToRouter)
                } else {
                    None
                }
            }
            OP_ROUTER_PING => Some(Self::RouterPing(read_u8(payload, &mut off)?)),
            OP_UPLOAD_START => Some(Self::UploadStart {
                file_idx: read_u32_le(payload, &mut off)?,
                slot: read_u8(payload, &mut off)?,
                offset: read_u32_le(payload, &mut off)?,
            }),
            OP_DOWNLOAD_START => Some(Self::DownloadStart {
                file_idx: read_u32_le(payload, &mut off)?,
                slot: read_u8(payload, &mut off)?,
            }),
            OP_MAPCHECK_ECHO => {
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
                Some(Self::MapCheckEcho {
                    map_path,
                    file_size,
                    crc32,
                    xoro,
                    sha1,
                })
            }
            OP_MAPPART => {
                let src = read_u8(payload, &mut off)?;
                let dst = read_u8(payload, &mut off)?;
                let file_idx = read_u32_le(payload, &mut off)?;
                let crc32 = read_u32_le(payload, &mut off)?;
                let len = read_u16_le(payload, &mut off)? as usize;
                if len > MAP_CHUNK_MAX || off + len > payload.len() {
                    return None;
                }
                Some(Self::MapPart {
                    src,
                    dst,
                    file_idx,
                    crc32,
                    data: payload[off..off + len].to_vec(),
                })
            }
            OP_MAPPART_ACK => Some(Self::MapPartAck {
                src: read_u8(payload, &mut off)?,
                dst: read_u8(payload, &mut off)?,
                file_idx: read_u32_le(payload, &mut off)?,
                offset: read_u32_le(payload, &mut off)?,
            }),
            OP_MAPPART_NOTOK => Some(Self::MapPartNotOk {
                src: read_u8(payload, &mut off)?,
                dst: read_u8(payload, &mut off)?,
                file_idx: read_u32_le(payload, &mut off)?,
            }),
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
