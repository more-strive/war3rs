//! 本地 GameReady（0x1c）就绪接缝：NetClient 全员装载检查 `FUN_6f859e60` 的
//! 消费面与原版载荷入队（E-0342 增补 D 事实 D1／增补 F 事实 F2 消费）。
//!
//! 原版锚点：
//! - 唯一 0x1c 生产链：`FUN_6f859e60`（ECX=NetClient client）遍历
//!   `[client+0x11c]` 玩家链（空链返；任一 `[rec+0x80]&1==0` 返）；全部置位
//!   →`FUN_6f850780(1)`（4B 参数 1 → `FUN_6f84c9a0(0x1c, &param)` → EvtSched
//!   槽 0x18）→`FUN_6f85c620(client, 7)`（`[client+0x130]=7`）。
//! - callers=`FUN_6f860d70`／`FUN_6f8620e0`（NetClient 包处理/就绪握手），调用
//!   门=`[client+0x130]==6`。本接缝把该调用门折入消费面：站台 6 一次触发后置 7，
//!   重复完成边沿返回 [`LocalReadyEdgeOutcome::AlreadyFired`]，不再入队。
//! - 运行期捕获（增补 F F2）：EvtSched 槽 0x18、`payload+4=0x1c`、`len=4`，
//!   随后观测到 state 3→4；与静态唯一链一致，非 `env+0x614` 流。
//!
//! 消费侧沿用既有记录链：[`WorldEntryChain::consume_local_ready_edge`] 经
//! [`WorldEntryChain::push_command_record`] 入队 [`game_ready_record`]，`frame`
//! 走查产事件，帧尾 `drain_chain_events` 经 `netsession` 转移表执行
//! `FUN_6f310900→6f312740(4)`。EvtSched 整体模型/线程事件队/回放流/LAN/槽投影
//! 不在本模型范围。
//!
//! 产品边界（按 E-0342 消费窗口径）：真实参与集合（NetClient `[client+0x11c]`
//! 玩家链）、每参与者装载完成写方（`6f860d70` 包处理／`6f8620e0`）以及前置
//! STATE_3 的 0x1b GameStart 记录源均尚无产品供给端——正式路径保持
//! WorldInitialized／GATE-CLOSED；本接缝只接受调用方显式供给的参与者读数，
//! 不代造参与集合、装载完成来源或用装载函数返回冒充就绪。

use super::*;

/// NetClient 站台 `[client+0x130]` 的已证读数（E-0342 增补 D 事实 D1）。
pub mod client_stage {
    /// 装载/就绪检查站（`6f860d70` 查找门、`6f8620e0` 尾调用门 `==6`）。
    pub const LOAD_READY_CHECK: i32 = 6;
    /// 全员装载检查已触发（`6f85c620(client, 7)` 写入）。
    pub const ALL_LOADED_FIRED: i32 = 7;
}

/// 0x1c GameReady 记录的帧子码（`FUN_6f850780` 唯一发送体 `push 0x1c`）。
pub const GAME_READY_FRAME: u8 = 0x1c;
/// 0x1c 记录载荷参数（`FUN_6f859e60` 站 `6f859ea3` `push 1`；4 字节 LE）。
pub const GAME_READY_PARAM: u32 = 1;

/// 原版 0x1c GameReady 记录单一构造（载荷=4B 参数 1、slot=0、非泵旗标；
/// E-0342 增补 D/F）。产品入队面与 `--open-gate` 诊断注入共用此构造。
pub fn game_ready_record() -> ChainRecord {
    ChainRecord::new(
        GAME_READY_FRAME,
        GAME_READY_PARAM.to_le_bytes().to_vec(),
        0,
        false,
    )
}

/// NetClient 玩家链节点装载读数（E-0342 增补 D 事实 D1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalReadyParticipant {
    /// 玩家字节 `[rec+0xb4]`（`6f860d70` 按包字节匹配玩家记录）。
    pub player_byte: u8,
    /// 装载完成位 `[rec+0x80]&1`（全员检查唯一判据）。
    pub loaded: bool,
}

impl LocalReadyParticipant {
    pub fn new(player_byte: u8, loaded: bool) -> Self {
        Self {
            player_byte,
            loaded,
        }
    }
}

/// NetClient 全员装载完成边沿（消费面输入：玩家链 + 站台 `[client+0x130]`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalReadyEdge {
    stage_0130: i32,
    participants: Vec<LocalReadyParticipant>,
}

/// [`WorldEntryChain::consume_local_ready_edge`] 的结构化结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalReadyEdgeOutcome {
    /// 玩家链空：原版 `FUN_6f859e60` 早退，不入队。
    EmptyParticipants,
    /// 尚有参与者未置 `[rec+0x80]&1`：等待，不入队。
    Waiting { ready: usize, total: usize },
    /// `[client+0x130]==7`：完成边沿已触发过，重复边沿不再入队。
    AlreadyFired,
    /// 全员装载且站台==6：恰入队一条 0x1c 记录并置站台 7。
    Queued,
}

impl LocalReadyEdge {
    /// 在装载检查站（`[client+0x130]==6`）观察到的完成边沿输入。
    pub fn at_load_check_station(
        participants: impl IntoIterator<Item = LocalReadyParticipant>,
    ) -> Self {
        Self {
            stage_0130: client_stage::LOAD_READY_CHECK,
            participants: participants.into_iter().collect(),
        }
    }

    /// 玩家链只读视图（保序）。
    pub fn participants(&self) -> &[LocalReadyParticipant] {
        &self.participants
    }

    /// 站台读数 `[client+0x130]`。
    pub fn stage_0130(&self) -> i32 {
        self.stage_0130
    }

    /// 参与者装载完成输入：置匹配玩家字节的 `[rec+0x80]&1`（幂等，首置返 true）。
    /// 仅边沿输入更新面；网络包解析/锁/本机记录特例（`6f860d70` 全文）不在
    /// 本接缝范围。
    pub fn mark_loaded(&mut self, player_byte: u8) -> bool {
        let Some(p) = self
            .participants
            .iter_mut()
            .find(|p| p.player_byte == player_byte)
        else {
            return false;
        };
        if p.loaded {
            return false;
        }
        p.loaded = true;
        true
    }

    fn ready_counts(&self) -> (usize, usize) {
        let total = self.participants.len();
        let ready = self.participants.iter().filter(|p| p.loaded).count();
        (ready, total)
    }
}

impl WorldEntryChain {
    /// 消费一次本地 GameReady 完成边沿（E-0342 增补 D/F 消费面）。
    ///
    /// 序（原版 `FUN_6f859e60` + caller 站台门）：
    /// 1. `[client+0x130]==7` → [`AlreadyFired`](LocalReadyEdgeOutcome::AlreadyFired)
    ///    （重复完成边沿不再入队，对应 callers `==6` 门）；
    /// 2. 玩家链空 → [`EmptyParticipants`](LocalReadyEdgeOutcome::EmptyParticipants)；
    /// 3. 任一 `[rec+0x80]&1==0` → [`Waiting`](LocalReadyEdgeOutcome::Waiting)；
    /// 4. 全员置位 → 站台置 7、经 [`Self::push_command_record`] 入队一条
    ///    [`game_ready_record`]（0x1c 4B 参数 1）→ [`Queued`](LocalReadyEdgeOutcome::Queued)。
    ///
    /// 入队后的 `frame` 走查与 `netsession` 转移表（STATE_3→PLAYING）不在本
    /// 方法内；错态记录仍按既有转移表拒绝（状态/游戏钟保持）。本面不校验
    /// STATE_3，也不代造任何供给输入（原版生产体不读会话状态）。
    pub fn consume_local_ready_edge(&mut self, edge: &mut LocalReadyEdge) -> LocalReadyEdgeOutcome {
        if edge.stage_0130 == client_stage::ALL_LOADED_FIRED {
            return LocalReadyEdgeOutcome::AlreadyFired;
        }
        let (ready, total) = edge.ready_counts();
        if total == 0 {
            return LocalReadyEdgeOutcome::EmptyParticipants;
        }
        if ready < total {
            return LocalReadyEdgeOutcome::Waiting { ready, total };
        }
        edge.stage_0130 = client_stage::ALL_LOADED_FIRED;
        self.push_command_record(game_ready_record());
        LocalReadyEdgeOutcome::Queued
    }
}
