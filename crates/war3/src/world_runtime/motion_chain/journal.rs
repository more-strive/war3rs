// ===== journal 行 =====

use super::*;

/// 弹道／驱动体运动步进链 journal 行（审计带；单调追加）。
#[derive(Debug, Clone, PartialEq)]
pub enum MotionChainRow {
    /// 接单（来源=点/立即；结局+订单 id）。
    Intake {
        unit: u32,
        point_intake: bool,
        order_id: u32,
        outcome: OrderIntake,
    },
    /// 目标修正（FUN_6f11b410→FUN_6f0f6940 环回退；格面缺席=无行）。
    TargetCorrected {
        unit: u32,
        from: [f32; 2],
        to: [f32; 2],
        gave_up: bool,
    },
    /// 装载即时首施加（FUN_6f6b2c70→FUN_6f6b6700）。
    LoaderApplied {
        unit: u32,
        order_id: u32,
        snapped: bool,
    },
    /// 到期条目派发（FUN_6f037140 Fired 执行侧；world_t=点火世界帧）。
    DueFired {
        unit: u32,
        order_id: u32,
        world_t: f32,
    },
    /// vt+0x48 目标体的定时条目支：预步已跑（FUN_6f11f9d0——锚定＋速度清零；
    /// follow_up=惰建后续请求条目 serial，已挂=None）。
    DueTargetPrestep { unit: u32, follow_up: Option<u32> },
    /// vt+0x48 目标体第二支（非定时条目到期——本链即 `'e~jp'` 后续请求条目；
    /// 增补五 C16）：摘 comp+0x20 槽条目（置抑制位）＋以条目 +0x1c 为事件码
    /// 做一次监听者通知。`detached`＝摘下的条目 serial；`notify`＝发出的记录
    /// （监听者缺席=None）。监听者 vt+0x18 的后续未转录。
    DueSchedDetachNotify {
        unit: u32,
        /// 事件码（`[entry+0x1c]`）。
        code: u32,
        detached: Option<u32>,
        notify: Option<ListenerRecord>,
    },
    /// 重臂/预步旧条目抑制派发（|=0x10000；FUN_6f037140 SuppressedOld）。
    SuppressedOld { unit: u32 },
    /// 尾发射（FUN_6f039010(this,0xd019c,id)）。
    MotionEventEmitted { unit: u32, key: u32, order_id: u32 },
    /// 到达脱离（吸附+脱离双门的产品承载；vt+0xa8 体=G8 未档）。
    ArrivalDetached { unit: u32, position: [f32; 2] },
    /// 复位站（FUN_6f11da90，this=provider：再锚定+速度清零+provider +0xc0/+0xc4
    /// 清零+旗标；承载位形见 `reset_station` 档注）。
    ResetStation { unit: u32, base: [f32; 2] },
    /// 单位移除（E-0264 死亡处理器「停单」+订单队列清空面）。
    UnitRemoved { unit: u32 },
    /// 暂停门翻转（[queue+0x4c] bit0；写方链=E-0213 暂停主通路，产品=
    /// 调用方显式）。
    PauseGateSet { paused: bool },
    /// 泵步 journal（FUN_6f02eef0；透传）。
    Pump(PumpStep),
    /// 不可达放弃（CAgentCantPathEvent 发射面=沿留⑭ 负观察，不伪造事件）。
    CantPath { unit: u32, fallback: [f32; 2] },
    /// 零/负速保持（R-UM-1 沿留：零速调度与吸附关系未闭——不施加不位移，
    /// 门 1 零臂+吸附的合成面不得据零输出瞬移）。
    ZeroSpeedHeld { unit: u32, order_id: u32 },
}
