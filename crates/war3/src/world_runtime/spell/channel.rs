//! S11：引导波次、跟进与打断链（`U-S2` 结清）。
//!
//! 证据（`docs/evidence/e0310.md` 增补三 事实二；`e0310-us1-us2-us4-static.txt` §2 11 条 +
//! `e0310-us1-us2-us4-emu.txt` Q2 V15–V24）：
//! - **五阶段计时器**：CHANNEL `0xd01bb`（`0x6f3dde90`）、CAST `0xd01bc`（`0x6f3edc40`）、
//!   EFFECT/引导持续 `0xd01bd`、跟进 `0xd01c1`；
//! - **Phase3 分岔**（`SPELL_EFFECT@0x6f65f700` → `0x6f3da3c0`）：
//!   `[+0x94] > 0.001f`（`0x6fb59398`）→ 置 `[+0x20] |= 0x40000000`、走 `vt+0x398`、
//!   排 `0xd01bd`；否则走 `vt+0x39c(1)` 一次性收尾（V15–V16 的 `E0/E1` 即该分岔的输入）；
//! - **引导锁**：`OnChannel` 收到数据 1 时锁自身并禁用其它技能，同时刷新 UI；
//! - **跟进**：`SetFollowThrough(ft)` 后仅当美术时长 `> 0` 才排 `0xd01c1`（V17/V18）；
//! - **基础 `OnEndCast@0x6f3eecb0`**：发 `SPELL_ENDCAST`，若 `[+0x20] & 0x4000`
//!   则消耗物品点充能（`0x6f63df90`）；
//! - **打断** `OnInterrupt@0x6f41ba20`：`[+0x20] & 0x1000` 时清该位 → `vt+0x388`
//!   （OnEndCast）→ 取消 `[+0xbc]` 计时器 → 清 `+0x20` 的 bit2/bit11/bit30（V24）；
//! - **暴风雪停**（`0x6f49b220`）：`[+0x78]=0`、取消 `[+0x24]`、`[+0x84] -= 在飞`，
//!   仅当 `[+0x84]==0` 才取消 `[+0x4c]`（V20/V21）；
//! - **暴风雪 AI 自停**：`0xd01c1` 每 0.9f 检查，无目标累计 `[+0x140] >= 3` 时
//!   取消 `[+0x144]` 并停单位（V22）；
//! - **烈焰风暴**：`vt+0x39c` 仅在「完成（arg==1）」时落地火区，被打断（arg 0）只走
//!   基类 `Finish`（V23）。
//!
//! **显式边界**：`vt+0x398`（引导持续体）与 `vt+0x388` 的逐类覆盖未展开，只登记
//! 五个代表类的槽位分布（`U-S18`）。

/// 引导持续时间的最小判据（`0x6fb59398 = 0x3a83126f`，0.001）。
pub const CHANNEL_MIN_EPS: f32 = 0.001;
/// 技能 `+0x20` 的「引导中」位（bit30，`0x40000000`）。
pub const ABIL_FLAG_CHANNELING: u32 = 0x4000_0000;
/// 技能 `+0x20` 的「可打断」位（bit12，`0x1000`）。
pub const ABIL_FLAG_INTERRUPTIBLE: u32 = 0x1000;
/// 打断时清除的位集：bit2 | bit11 | bit30。
pub const INTERRUPT_CLEAR_MASK: u32 = 0x4 | 0x800 | 0x4000_0000;
/// 物品点消耗位（bit14，`0x4000`）。
pub const ABIL_FLAG_ITEM_CHARGE: u32 = 0x4000;

/// CHANNEL 阶段计时器 `0xd01bb`。
pub const TIMER_CHANNEL: u32 = 0xD01_BB;
/// CAST 阶段计时器 `0xd01bc`。
pub const TIMER_CAST: u32 = 0xD01_BC;
/// EFFECT/引导持续计时器 `0xd01bd`。
pub const TIMER_EFFECT: u32 = 0xD01_BD;
/// 跟进计时器 `0xd01c1`。
pub const TIMER_FOLLOW_THROUGH: u32 = 0xD01_C1;
/// `OnEndCast` 取消的计时器 `0x128`。
pub const TIMER_ENDCAST_CANCEL: u32 = 0x128;
/// 打断时取消的计时器字段偏移 `[+0xbc]`。
pub const TIMER_INTERRUPT_FIELD: u32 = 0xBC;

/// Phase3 的分岔结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase3Action {
    /// 引导持续：置 [`ABIL_FLAG_CHANNELING`]、走 `vt+0x398`、排 [`TIMER_EFFECT`]。
    Channel,
    /// 一次性收尾：走 `vt+0x39c(1)`。
    FinishOnce,
}

/// `SPELL_EFFECT` 的 `0x6f3da3c0` 分岔：`[+0x94] > 0.001f`。
pub fn phase3_action(channel_remaining_94: f32) -> Phase3Action {
    if channel_remaining_94 > CHANNEL_MIN_EPS {
        Phase3Action::Channel
    } else {
        Phase3Action::FinishOnce
    }
}

/// 可观察的引导动作（顺序即真字节调用序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChannelAction {
    /// 锁自身（`LockSelf`）。
    LockSelf,
    /// 禁用其它技能（`(1, 1)`）。
    DisableOtherAbils(u32, u32),
    /// 刷新 UI。
    RefreshUi,
    /// `SetFollowThrough(ft)`。
    SetFollowThrough(f32),
    /// 排计时器 `(码, 时长, 重复)`。
    ScheduleTimer(u32, f32, u32),
    /// 解禁其它技能 `(1, 0)`。
    UnlockOtherAbils(u32, u32),
    /// 取消计时器。
    CancelTimer(u32),
    /// 基类 `OnEndCast`。
    BaseOnEndCast,
}

/// `OnChannel` 的数据分岔：`1` → 加锁三连；`0` → 什么都不做（V15/V16）。
pub fn on_channel(data: u32) -> Vec<ChannelAction> {
    if data == 1 {
        vec![
            ChannelAction::LockSelf,
            ChannelAction::DisableOtherAbils(1, 1),
            ChannelAction::RefreshUi,
        ]
    } else {
        Vec::new()
    }
}

/// `SetFollowThrough` ＋ 美术时长门：只有 `art_duration > 0` 才排 `0xd01c1`。
pub fn follow_through(follow_through: f32, art_duration: f32) -> (f32, Option<f32>) {
    if art_duration > 0.0 {
        (follow_through, Some(art_duration))
    } else {
        (follow_through, None)
    }
}

/// 引导结束（`OnEndCast` 覆盖体）：解禁其它技能并取消 `0x128`。
pub fn on_end_cast() -> Vec<ChannelAction> {
    vec![
        ChannelAction::UnlockOtherAbils(1, 0),
        ChannelAction::CancelTimer(TIMER_ENDCAST_CANCEL),
        ChannelAction::BaseOnEndCast,
    ]
}

/// 打断计划（`OnInterrupt@0x6f41ba20`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterruptPlan {
    /// 被清除的「可打断」位。
    pub clear_interruptible: bool,
    /// 是否调 `vt+0x388`（OnEndCast）。
    pub call_on_end_cast: bool,
    /// 取消的计时器字段。
    pub cancel_timer_field: u32,
    /// 额外清除的 `+0x20` 位集（bit2/bit11/bit30）。
    pub clear_mask: u32,
}

/// `OnInterrupt`：`[+0x20] & 0x1000` 才动作，否则 `None`。
pub fn on_interrupt(flags_20: u32) -> Option<InterruptPlan> {
    if flags_20 & ABIL_FLAG_INTERRUPTIBLE == 0 {
        return None;
    }
    Some(InterruptPlan {
        clear_interruptible: true,
        call_on_end_cast: true,
        cancel_timer_field: TIMER_INTERRUPT_FIELD,
        clear_mask: INTERRUPT_CLEAR_MASK,
    })
}

/// 应用打断计划后的 `+0x20`（V24：结果为 0）。
pub fn apply_interrupt(flags_20: u32) -> u32 {
    match on_interrupt(flags_20) {
        None => flags_20,
        Some(p) => {
            let mut f = flags_20;
            if p.clear_interruptible {
                f &= !ABIL_FLAG_INTERRUPTIBLE;
            }
            f &= !p.clear_mask;
            f
        }
    }
}

/// 暴风雪停的结论（`0x6f49b220`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlizzardStop {
    /// `[+0x78]` 剩余波次（恒清 0）。
    pub remaining_waves: u32,
    /// 被取消的波次计时器槽 `[+0x24]`。
    pub cancel_wave_timer: bool,
    /// `[+0x84]` 扣掉在飞冲击后的值。
    pub pending_impacts_after: u32,
    /// 是否连带取消伤害计时器槽 `[+0x4c]`。
    pub cancel_damage_timer: bool,
}

/// 暴风雪停：在飞冲击保留时**不**取消伤害计时器（V20），否则取消（V21）。
pub fn blizzard_stop(pending_impacts: u32) -> BlizzardStop {
    BlizzardStop {
        remaining_waves: 0,
        cancel_wave_timer: true,
        pending_impacts_after: pending_impacts,
        cancel_damage_timer: pending_impacts == 0,
    }
}

/// 暴风雪 AI 自停：连续 3 个空波次 → 取消 `[+0x144]` 并停单位（V22）。
pub fn blizzard_ai_autostop(empty_waves: u32) -> Option<u32> {
    if empty_waves >= 3 {
        Some(0x144)
    } else {
        None
    }
}

/// 烈焰风暴收尾：仅「完成（arg==1）」时落地火区（V23 打断 → 不落地）。
pub fn flame_strike_finish(completed_arg: u32) -> bool {
    completed_arg == 1
}

/// 五个代表引导类在关键槽位上的覆盖分布（`vt` 基址 ＋ 覆盖槽 → 实现址）。
///
/// 地址取自静态探针的十进制槽值（逐项换算校验：`AHbz` 的 `0x418`＝`0x6f4abf10`、
/// `AHfs` 的 `0x418`＝`0x6f5b9850` 与 §3 代表表一致）。
pub const CHANNEL_CLASS_VTS: &[(&str, u32, &[(u32, u32)])] = &[
    (
        "ANcl", // CAbilityChannel
        0x6F9B_7744,
        &[
            (0x384, 0x6F4D_1480),
            (0x388, 0x6F4A_F040),
            (0x398, 0x6F4D_1590),
            (0x3B4, 0x6F49_FAC0),
            (0x418, 0x6F4A_C380),
            (0x424, 0x6F4A_C390),
            (0x428, 0x6F4A_C3A0),
        ],
    ),
    (
        "AHbz", // CAbilityBlizzard
        0x6F9C_44C0,
        &[
            (0x388, 0x6F4A_EF00),
            (0x3B4, 0x6F49_FAA0),
            (0x418, 0x6F4A_BF10),
        ],
    ),
    (
        "AHfs", // CAbilityFlameStrike
        0x6FA2_EF0C,
        &[
            (0x388, 0x6F5B_C350),
            (0x39C, 0x6F5B_C780),
            (0x3B4, 0x6F5A_BA70),
            (0x418, 0x6F5B_9850),
        ],
    ),
    (
        "AUdd", // CAbilityDeathAndDecay
        0x6FA1_85DC,
        &[(0x388, 0x6F5B_BEF0), (0x418, 0x6F5B_71C0)],
    ),
    (
        "AEsf", // CAbilityStarfall
        0x6FA0_AF78,
        &[(0x3C0, 0x6F56_EC80)],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase3_gate_vectors_v15_v16() {
        assert_eq!(phase3_action(0.0), Phase3Action::FinishOnce);
        assert_eq!(phase3_action(0.001), Phase3Action::FinishOnce, "严格大于");
        assert_eq!(phase3_action(0.0011), Phase3Action::Channel);
        // E0 → 不加锁；E1 → 三连。
        assert!(on_channel(0).is_empty());
        assert_eq!(
            on_channel(1),
            vec![
                ChannelAction::LockSelf,
                ChannelAction::DisableOtherAbils(1, 1),
                ChannelAction::RefreshUi
            ]
        );
    }

    #[test]
    fn follow_through_vectors_v17_v18() {
        assert_eq!(follow_through(5.5, 1.25), (5.5, Some(1.25)));
        assert_eq!(follow_through(3.0, 0.0), (3.0, None));
    }

    #[test]
    fn end_cast_and_interrupt_vectors_v19_v24() {
        assert_eq!(
            on_end_cast(),
            vec![
                ChannelAction::UnlockOtherAbils(1, 0),
                ChannelAction::CancelTimer(TIMER_ENDCAST_CANCEL),
                ChannelAction::BaseOnEndCast
            ]
        );
        // V24：`0x1000` 置位 → 有动作、清位后为 0。
        let p = on_interrupt(0x1000).expect("置位应有计划");
        assert!(p.call_on_end_cast);
        assert_eq!(p.cancel_timer_field, TIMER_INTERRUPT_FIELD);
        assert_eq!(apply_interrupt(0x1000), 0);
        // 未置位 → 不动作。
        assert_eq!(on_interrupt(0x0), None);
        assert_eq!(apply_interrupt(0x2000), 0x2000);
        // 混合位：只清 bit2/11/12/30。
        let mut f = 0x1000 | 0x4 | 0x800 | 0x4000_0000 | 0x2000;
        f = apply_interrupt(f);
        assert_eq!(f, 0x2000);
    }

    #[test]
    fn blizzard_vectors_v20_v21_v22() {
        let s = blizzard_stop(1);
        assert_eq!(s.remaining_waves, 0);
        assert!(s.cancel_wave_timer);
        assert_eq!(s.pending_impacts_after, 1);
        assert!(!s.cancel_damage_timer, "在飞冲击保留");
        let s = blizzard_stop(0);
        assert_eq!(s.pending_impacts_after, 0);
        assert!(s.cancel_damage_timer);
        assert_eq!(blizzard_ai_autostop(2), None);
        assert_eq!(blizzard_ai_autostop(3), Some(0x144));
        assert_eq!(blizzard_ai_autostop(5), Some(0x144));
    }

    #[test]
    fn flame_strike_vectors_v23() {
        assert!(flame_strike_finish(1), "完成才落地火区");
        assert!(!flame_strike_finish(0), "打断不落地");
    }
}
