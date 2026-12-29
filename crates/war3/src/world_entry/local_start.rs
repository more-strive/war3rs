//! 本地 LOOP 建房应答、倒计时请求及记录供给。
//!
//! E-0342 I/J/M 与 E-0344 事实 3/P5（`docs/evidence/e0342.md` / `e0344.md`）：
//! `6f85f790 → 6f8504b0` 入座并产 GameCreate；`6f864a50 → 6f872da0` 请求倒计时，
//! `6f85ff70/6f860100` 消费答复并产记录。0x10 体沿用 E-0219 的共用序列化形。
//!
//! 会话和配对流由调用方建立，0x02 以已解码的 pid 进入模型。调用方负责实际收发、
//! 描述符与身份来源、观察者派发、槽带提交及世界启动。这里只承载已配对的本地房主链。

use std::num::NonZeroU32;

use super::local_ready::{client_stage, LocalReadyEdge, LocalReadyParticipant};
use crate::glue::w3gs::TcpW3gsPacket;
use crate::netcmd::chain::ChainRecord;
use crate::replay::{encode_game_create_body, RecordError};

const CREATE_PENDING: i32 = 1;
const CREATED: i32 = 4;
const COUNTDOWN: i32 = 5;
const GAME_CREATE: u8 = 0x10;
const GAME_START: u8 = 0x1b;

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
}

impl LocalStartClient {
    pub fn new(entry: LocalStartEntry, game_id: NonZeroU32) -> Self {
        Self {
            entry,
            game_id,
            stage: CREATE_PENDING,
            local_pid: None,
        }
    }

    pub fn stage(&self) -> i32 {
        self.stage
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
        Ok(Some(
            ChainRecord::new(GAME_CREATE, body, GAME_CREATE, true).with_event_flags(flags),
        ))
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
        || *stage >= 3
    {
        return Vec::new();
    }
    let mut replies = Vec::with_capacity(2);
    if *stage < 2 {
        replies.push(TcpW3gsPacket::CountdownStart);
    }
    *stage = 3;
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
