//! 会话槽台账（2.6 server 腿）：座位生命周期事件 → VM 16 槽布局推导。
//!
//! 事件源是传输层的座位簿记（w3net sim_loop：入座/断线/同名认回——
//! 4.1 语义：离线座按名保留），本域把它收敛成脚本可见的槽位真值
//! （GetPlayerSlotState/GetPlayerController 的注入源）。**无模拟耦合**：
//! 纯台账零 World 交互；槽位属初始化参数族，不进逐 tick 世界哈希
//! （ADR-0009 决策 2 同族——运行中翻转经宿主 setter，录像保真前置
//! 是翻转事件入录像命令流，归组局刀 recorder 面记档）。
//!
//! 码表 = common.j 常量（ConvertPlayerSlotState 实参 0..=2、
//! ConvertMapControl 实参 0..=5），与 w3jassvm players.rs 同源——
//! 本 crate 不依赖 VM（跨 crate 枚举依赖只值两张码表，换算落胶水点，
//! w3cli e2e 先例）。
//!
//! 假设档（真机语料缺席，待 4.3 探针定案）：
//! - 离座（座保留）controller 保持 USER 不翻转——DotA leaver 语义未定案；
//! - 观察位不在玩家槽空间（视点路由是每客户端 set_local_player 事，
//!   非槽位事）；传输层观察位 id ≥ 玩家槽容量，馈线天然不落本台账。

/// VM 玩家槽数（w3jassvm players.rs PLAYERS 同值）
pub const VM_SLOTS: usize = 16;

/// PLAYER_SLOT_STATE_EMPTY（common.j:353-355）
pub const SLOT_STATE_EMPTY: i32 = 0;
/// PLAYER_SLOT_STATE_PLAYING
pub const SLOT_STATE_PLAYING: i32 = 1;
/// PLAYER_SLOT_STATE_LEFT
pub const SLOT_STATE_LEFT: i32 = 2;

/// MAP_CONTROL_USER（common.j:286-291；本域只产 USER 与 NONE 两值）
pub const CONTROL_USER: i32 = 0;
/// MAP_CONTROL_NONE
pub const CONTROL_NONE: i32 = 5;

/// 单槽推导结果（Copy 快照，供宿主逐槽注入 VM）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotInfo {
    /// PLAYER_SLOT_STATE 码
    pub state: i32,
    /// MAP_CONTROL 码
    pub control: i32,
}

/// 座位两态：在线 / 离座（座按名保留，同名可认回——4.1）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seat {
    Online,
    Left,
}

/// 会话槽台账：玩家槽的就座/离座状态（观察位不在内）。
///
/// [`SessionSlots::layout`] 是「10 人局无洞」的推导面：16 个 VM 槽
/// **逐槽有真值**——已入座在线 → PLAYING/USER、离座保留 → LEFT/USER、
/// 从未入座/超容量 → EMPTY/NONE。
pub struct SessionSlots {
    /// 长度 = 玩家槽容量（≤ [`VM_SLOTS`]）；None = 从未入座
    seats: Vec<Option<Seat>>,
}

impl SessionSlots {
    /// 容量超过 VM 槽数无意义（脚本只见 16 槽），钳到 16
    pub fn new(player_capacity: usize) -> Self {
        Self {
            seats: vec![None; player_capacity.min(VM_SLOTS)],
        }
    }

    /// 入座/重连认回（越界 = 观察位 id 或坏 id：no-op）
    pub fn mark_online(&mut self, player: usize) {
        if let Some(seat) = self.seats.get_mut(player) {
            *seat = Some(Seat::Online);
        }
    }

    /// 离座（断线/退出）：**座保留**（4.1 按名认回语义），仅已入座槽
    /// 生效——从未入座的槽不得凭空变 LEFT
    pub fn mark_left(&mut self, player: usize) {
        if let Some(seat) = self.seats.get_mut(player) {
            if seat.is_some() {
                *seat = Some(Seat::Left);
            }
        }
    }

    /// VM 16 槽布局（逐槽有真值；容量外恒 EMPTY/NONE）
    pub fn layout(&self) -> [SlotInfo; VM_SLOTS] {
        let mut out = [SlotInfo {
            state: SLOT_STATE_EMPTY,
            control: CONTROL_NONE,
        }; VM_SLOTS];
        for (i, seat) in self.seats.iter().enumerate() {
            out[i] = match seat {
                Some(Seat::Online) => SlotInfo {
                    state: SLOT_STATE_PLAYING,
                    control: CONTROL_USER,
                },
                Some(Seat::Left) => SlotInfo {
                    state: SLOT_STATE_LEFT,
                    control: CONTROL_USER,
                },
                None => out[i],
            };
        }
        out
    }
}

#[cfg(test)]
mod tests;
