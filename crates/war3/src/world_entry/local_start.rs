//! 本地 LOOP 建房应答、倒计时请求及记录供给。
//!
//! E-0342 I/J/M 与 E-0344 事实 3/P5（`docs/evidence/e0342.md` / `e0344.md`）：
//! `6f85f790 → 6f8504b0` 入座并产 GameCreate；`6f864a50 → 6f872da0` 请求倒计时，
//! `6f85ff70/6f860100` 消费答复并产记录。0x10 体沿用 E-0219 的共用序列化形。
//!
//! 会话和配对流由调用方建立。这里承载单对流的本地房主链。调用方提供模板、Router
//! 房间分配、Provider 校验结果、来流地址以及建房后的描述符和槽带。

use std::num::NonZeroU32;

use super::local_ready::{client_stage, LocalReadyEdge, LocalReadyParticipant};
use crate::glue::w3gs::{LocalCreateReply, LocalCreateRequest, TcpW3gsPacket};
use crate::netcmd::chain::ChainRecord;
use crate::replay::{encode_game_create_body, RecordError};

const CREATE_PENDING: i32 = 1;
const CREATED: i32 = 4;
const COUNTDOWN: i32 = 5;
const GAME_CREATE: u8 = 0x10;
const GAME_START: u8 = 0x1b;
const ROUTER_CREATED: i32 = 1;
const ROUTER_COUNTDOWN_ENDED: i32 = 3;
const LOCAL_HOST_PID: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalStartEntry {
    Skirmish,
    LoadFile,
}

impl LocalStartEntry {
    /// 0x40090073 在两类观察者上的送达码（E-0342 J2/J4）。
    pub fn game_create_delivery_code(self) -> u8 {
        match self {
            Self::Skirmish => 0x0e,
            Self::LoadFile => 1,
        }
    }
}

/// 0x02 成功后，`6f8504b0` 从本机记录和客户端会话读取的输入。
pub struct LocalCreateInputs<'a> {
    /// `[sess+0x10c]`，用于入座 pid 的上界判定。
    pub player_capacity: u32,
    /// `[rec+0xb5]` 的 16B 名称缓冲。
    pub player_name: &'a [u8; 16],
    /// `[rec+0xc5/c6]` 的长度和字节。超过 8 时构包写长度 0。
    pub player_data: &'a [u8],
    /// `[sess+0x5c]` 的 0xb8 字节描述符，按原版小端布局。
    pub descriptor: &'a [u8; 0xb8],
}

/// 本地 LOOP 客户端，从挂流后的会话态 1 开始。
#[derive(Debug)]
pub struct LocalStartClient {
    entry: LocalStartEntry,
    game_id: NonZeroU32,
    stage: i32,
    local_pid: Option<u8>,
    room: Option<LocalCreateReply>,
}

impl LocalStartClient {
    pub fn new(entry: LocalStartEntry, game_id: NonZeroU32) -> Self {
        Self {
            entry,
            game_id,
            stage: CREATE_PENDING,
            local_pid: None,
            room: None,
        }
    }

    pub fn stage(&self) -> i32 {
        self.stage
    }

    pub fn room(&self) -> Option<LocalCreateReply> {
        self.room
    }

    /// `6f860e50` 的已挂流建房臂。会话 id 填入请求第四个 dword。
    pub fn request_create(
        &self,
        flow_game_id: NonZeroU32,
        template_id: NonZeroU32,
        template_key: u32,
        request_word: u32,
        inputs: &LocalCreateInputs<'_>,
    ) -> Option<TcpW3gsPacket> {
        if flow_game_id != self.game_id || self.stage != CREATE_PENDING {
            return None;
        }
        LocalCreateRequest::new(
            template_id.get(),
            template_key,
            request_word,
            self.game_id.get(),
            cstr_field(inputs.player_name),
            inputs.player_data,
        )
        .map(TcpW3gsPacket::LocalCreateRequest)
    }

    /// 客户端通过来流绑定找到本地会话。应答中的 room id 属于 Router。
    pub fn receive_create_packet(
        &mut self,
        flow_game_id: NonZeroU32,
        packet: &TcpW3gsPacket,
        inputs: &LocalCreateInputs<'_>,
    ) -> Result<Option<ChainRecord>, RecordError> {
        let TcpW3gsPacket::LocalCreateReply(reply) = packet else {
            return Ok(None);
        };
        let record = self.receive_create_reply(flow_game_id, reply.player_id, inputs)?;
        if record.is_some() {
            self.room = Some(*reply);
        }
        Ok(record)
    }

    /// 匹配 0x02 后写本机 pid、挂入参与链并置状态 4，交出 0x10 记录。
    /// 调用者提供当前流绑定的 game id。
    pub fn receive_create_reply(
        &mut self,
        flow_game_id: NonZeroU32,
        pid: u8,
        inputs: &LocalCreateInputs<'_>,
    ) -> Result<Option<ChainRecord>, RecordError> {
        if self.game_id != flow_game_id
            || self.stage >= 3
            || pid == 0
            || u32::from(pid) > inputs.player_capacity
        {
            return Ok(None);
        }
        let desc = inputs.descriptor;
        let flags = u32::from_le_bytes(desc[0xb4..].try_into().unwrap());
        let player_data = if inputs.player_data.len() <= 8 {
            inputs.player_data
        } else {
            &[]
        };
        let capacity = u32::from_le_bytes(desc[0xb0..0xb4].try_into().unwrap());
        let body = encode_game_create_body(
            1,
            pid,
            cstr_field(inputs.player_name),
            player_data,
            [
                cstr_field(&desc[..0x20]),
                cstr_field(&desc[0x20..0x30]),
                cstr_field(&desc[0x30..0xb0]),
            ],
            [capacity, flags, self.game_id.get()],
        )?;
        self.local_pid = Some(pid);
        self.stage = CREATED;
        Ok(Some(ChainRecord::new(GAME_CREATE, body, GAME_CREATE, true)))
    }

    /// GameCreate 观察者（`6f2d3d70/6f284590`）和组件槽 13 的请求门。
    pub fn request_countdown(
        &self,
        delivery_code: u8,
        kind: u32,
        event_slot: i32,
        local_slot: i32,
    ) -> Option<TcpW3gsPacket> {
        (delivery_code == self.entry.game_create_delivery_code()
            && kind == 1
            && event_slot == local_slot
            && matches!(self.stage, CREATED | COUNTDOWN))
        .then_some(TcpW3gsPacket::CountdownRequest(0))
    }

    /// 配对流交付 0x0a/0x0b 后推进 NetClient 会话态，交出对应记录。
    pub fn receive_countdown(
        &mut self,
        flow_game_id: NonZeroU32,
        packet: &TcpW3gsPacket,
    ) -> Option<ChainRecord> {
        if flow_game_id != self.game_id {
            return None;
        }
        let (stage, frame) = match packet {
            TcpW3gsPacket::CountdownStart if self.stage < COUNTDOWN => (COUNTDOWN, 0x1a),
            TcpW3gsPacket::CountdownEnd if self.stage < client_stage::LOAD_READY_CHECK => {
                (client_stage::LOAD_READY_CHECK, GAME_START)
            }
            _ => return None,
        };
        self.stage = stage;
        Some(ChainRecord::new(
            frame,
            1u32.to_le_bytes().to_vec(),
            frame,
            true,
        ))
    }

    /// 将入座产生的单人参与者链移交给装载完成路径。
    pub fn into_loading(self) -> Option<LocalReadyEdge> {
        let pid = self.local_pid?;
        (self.stage == client_stage::LOAD_READY_CHECK).then(|| {
            LocalReadyEdge::before_local_report(
                self.stage,
                Some(pid),
                [LocalReadyParticipant::new(pid, false)],
            )
        })
    }
}

/// Router 待匹配模板（E-0341 EV6）。Provider 返回值与模板 +0xcc 比较。
pub struct LocalCreateTemplate {
    pub id: NonZeroU32,
    pub key: u32,
    pub provider_value: u32,
}

/// 房间分配与 Provider 调用的结果（`6f870ae0 / 6f871d83`）。
pub struct LocalCreateRoom {
    pub id: NonZeroU32,
    pub room_word: u32,
    pub provider_value: u32,
}

/// 已配对 LOOP 流的 Router 端。建房成功后，本流是该房间的房主。
#[derive(Debug, Default)]
pub struct LocalStartRouter {
    room_stage: Option<i32>,
    host_loaded: bool,
}

impl LocalStartRouter {
    /// `6f871bc0` 的本地上行建房臂。调用方提供从模板表找到的条目和
    /// 来流地址，并在双键命中后分配房间、调用 Provider。
    pub fn route_create_request(
        &mut self,
        packet: &TcpW3gsPacket,
        template: Option<&LocalCreateTemplate>,
        peer_addr: [u8; 16],
        create_room: impl FnOnce(&LocalCreateTemplate) -> Option<LocalCreateRoom>,
    ) -> Option<TcpW3gsPacket> {
        if self.room_stage.is_some() {
            return None;
        }
        let TcpW3gsPacket::LocalCreateRequest(request) = packet else {
            return None;
        };
        let Some(template) = template.filter(|template| {
            request.template_id == template.id.get() && request.template_key == template.key
        }) else {
            return Some(TcpW3gsPacket::LocalCreateRejected);
        };
        let Some(room) = create_room(template) else {
            return Some(TcpW3gsPacket::LocalCreateRejected);
        };
        if room.provider_value != template.provider_value {
            return Some(TcpW3gsPacket::LocalCreateRejected);
        }
        self.room_stage = Some(ROUTER_CREATED);
        Some(TcpW3gsPacket::LocalCreateReply(LocalCreateReply {
            room_id: room.id.get(),
            room_word: room.room_word,
            player_id: LOCAL_HOST_PID,
            peer_addr,
        }))
    }

    pub fn route_countdown(&mut self, packet: &TcpW3gsPacket) -> Vec<TcpW3gsPacket> {
        let Some(stage) = &mut self.room_stage else {
            return Vec::new();
        };
        route_countdown_request(stage, true, false, packet)
    }

    /// `6f8737f0` 首次接受该房主的 0x23 后，回送携带同一 PID 的 0x08。
    pub fn route_loaded(&mut self, packet: &TcpW3gsPacket) -> Option<TcpW3gsPacket> {
        if self.room_stage != Some(ROUTER_COUNTDOWN_ENDED)
            || self.host_loaded
            || !matches!(packet, TcpW3gsPacket::GameLoadedSelf)
        {
            return None;
        }
        self.host_loaded = true;
        Some(TcpW3gsPacket::PlayerLoaded {
            slot: LOCAL_HOST_PID,
        })
    }
}

/// `6f872da0 → 6f8755a0` 的已匹配 Router 房间分支。调用者按发件记录查房间、
/// 校验流身份并提供房主和观察者位，返回值保持原版发包顺序。
pub fn route_countdown_request(
    stage: &mut i32,
    sender_is_host: bool,
    sender_is_observer: bool,
    packet: &TcpW3gsPacket,
) -> Vec<TcpW3gsPacket> {
    if !matches!(packet, TcpW3gsPacket::CountdownRequest(_))
        || !sender_is_host
        || sender_is_observer
        || *stage >= ROUTER_COUNTDOWN_ENDED
    {
        return Vec::new();
    }
    let mut replies = Vec::with_capacity(2);
    if *stage < 2 {
        replies.push(TcpW3gsPacket::CountdownStart);
    }
    *stage = ROUTER_COUNTDOWN_ENDED;
    replies.push(TcpW3gsPacket::CountdownEnd);
    replies
}

fn cstr_field(bytes: &[u8]) -> &[u8] {
    let end = bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len());
    &bytes[..end]
}
