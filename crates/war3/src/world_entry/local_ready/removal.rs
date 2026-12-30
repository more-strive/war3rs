//! 装载参与者移除后的通知与全员重判（E-0344 事实3/4、E-0341 事实㊴）。
//!
//! `FUN_6f8620e0`：流/lag 清理 → 摘参与链 → 玩家表与辅助链清理 → 条件通知
//! `FUN_6f8509a0`（0x17）→ `FUN_6f85bf40` → 会话态6才调 `FUN_6f859e60`。
//! 来源：`docs/evidence/e0344.md`、`docs/evidence/e0341.md`，raw 为
//! `evidence/raw/out-20261212134222-ev26-b-followups-xfy3.json`。
//!
//! 本模块转录已有参与链模型上的编排；资源与索引归调用方所有，必须通过
//! [`ParticipantRemovalHooks`] 完成，不提供空缺省。0x1c 判据、构造和入队复用
//! [`WorldEntryChain::consume_local_ready_edge`]。线上离队帧解码、辅助容器本体、
//! 分配器/锁及 `FUN_6f85bf40` 内部不在本模块范围。

use super::{client_stage, LocalReadyEdge, LocalReadyEdgeOutcome, WorldEntryChain};

/// 移除节点的显式原值。pid 对应已登记节点，不由地图槽号换算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticipantRemovalInput {
    pub player_byte: u8,
    /// `[rec+0x44]`，不同于 `[rec+0xb4]` 的 pid。
    pub player_number_0044: u32,
    /// 原 `param_1`，按原值交给 lag 清理体 `FUN_6f8654f0`，语义未定。
    pub lag_argument: u32,
    /// 原 `FUN_6f8620e0` 的 `param_2`，业务名未在本面定谳。
    pub argument: u32,
    /// `[sess+0xc]`。
    pub game_id: u32,
    /// `[sess+0x160]` 原值；仅零/非零参与通知门。
    pub session_0160: u32,
}

/// `FUN_6f8509a0` 的四参原序；事件种类固定为0x17。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerLeftNotice {
    pub argument: u32,
    pub player_byte: u8,
    pub player_number_0044: u32,
    pub game_id: u32,
}

/// 参与链之外的必需副作用，由相应资源/索引所有者实现。
pub trait ParticipantRemovalHooks {
    /// 原体先清 `[rec+0x3c]` 流（若有），再处理 `[rec+0x80]&2` lag 位（若置）。
    /// `lag_argument` 是 `FUN_6f8654f0` 接收的原 `param_1`，不由 pid 推算。
    fn release_stream_and_lag(&mut self, player_byte: u8, lag_argument: u32);

    /// `FUN_6f862f20` 玩家表摘除；`remove_start_player` 为真才摘
    /// `[sess+0x128]` 的匹配 StartPlayer；总是摘匹配 HandoffReady，
    /// 仅 `[sess+0x260]==pid` 才清该字段为0。
    /// 调用时参与链已摘除，计数由其长度承载。
    fn remove_record_indexes(&mut self, player_byte: u8, remove_start_player: bool);

    /// 交付0x17通知，字段不转换为游戏槽号或 CNetCommand 编号。
    fn notify_player_left(&mut self, notice: PlayerLeftNotice);

    /// `FUN_6f85bf40` 站。尾部门读此站返回后的 `[sess+0x130]`。
    /// 显式可写站台供调用方承载该 callee 的状态副作用。
    fn refresh_session_6f85bf40(&mut self, stage_0130: &mut i32);
}

/// 已移除；非6态不会执行全员检查，以 None 表示该尾调用未发生。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticipantRemovalOutcome {
    pub ready_check: Option<LocalReadyEdgeOutcome>,
}

impl WorldEntryChain {
    /// 消费已定位参与节点的移除，保持 `FUN_6f8620e0` 的副作用顺序。
    ///
    /// 未知/重复 pid 返回 None、零副作用；这是本模型的身份安全边界，
    /// 不推断原版对无效记录指针的行为。本机记录身份与报告位不在原体清零，
    /// 因而本方法也不把它们改成另一个参与者。
    pub fn remove_loading_participant(
        &mut self,
        edge: &mut LocalReadyEdge,
        input: ParticipantRemovalInput,
        hooks: &mut impl ParticipantRemovalHooks,
    ) -> Option<ParticipantRemovalOutcome> {
        let index = edge
            .participants
            .iter()
            .position(|p| p.player_byte == input.player_byte)?;

        hooks.release_stream_and_lag(input.player_byte, input.lag_argument);
        let notify = edge.local_pid != Some(input.player_byte) || input.session_0160 == 0;
        edge.participants.remove(index);
        hooks.remove_record_indexes(
            input.player_byte,
            edge.stage_0130 < client_stage::LOAD_READY_CHECK,
        );
        if notify {
            hooks.notify_player_left(PlayerLeftNotice {
                argument: input.argument,
                player_byte: input.player_byte,
                player_number_0044: input.player_number_0044,
                game_id: input.game_id,
            });
        }
        hooks.refresh_session_6f85bf40(&mut edge.stage_0130);
        let ready_check = (edge.stage_0130 == client_stage::LOAD_READY_CHECK)
            .then(|| self.consume_local_ready_edge(edge));
        Some(ParticipantRemovalOutcome { ready_check })
    }
}
