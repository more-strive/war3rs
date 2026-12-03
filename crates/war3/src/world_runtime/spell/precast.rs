//! S3：`CAbilitySpell` 7 级前置门与冷却系统（E-0310 Q2；2026-12-02 S2-W 写码窗）。
//!
//! 证据（`docs/evidence/e0310.md` Q2 + `evidence/summaries/e0310-spell-emu.txt` §4/§5）：
//! - `AAsp_vt3dc_PreCheck@0x6f3ded20(skip_silence, skip_mana)` 7 路错误码（真字节 11/11）：
//!   ① `[abil+0x3c]>0`→`0xdd`；② `[unit+0x5c]&0x40000000`（幻象）→`0xdd`；
//!   ③ `!skip_mana && !vt+0x370(1)`（蓝量不足）→`0xd1`；
//!   ④ `(+0x20&0x200) && !(+0x20&0x80000000)`（冷却未毕，bit31 旁路）→`0xd2`；
//!   ⑤ `!skip_silence && [abil+0x44]>0`（沉默/眩晕）→`0xb9`；
//!   ⑥ `!vt+0x268(0)`（玩家禁用/科技前置）→`0xb8`；
//!   ⑦ 物品无充能→`0x54`；全通过→`0x00`。
//! - `StartCooldown@0x6f418d20`：置 `+0x20|=0x200`，在 `[+0xd0]` 计时器排 `0xd01be`；
//! - `Abil_ResetCooldown@0x6f3da2a0`：仅当 `+0x20&0x200` 且剩余 `>0.01f` 时取消原计时器
//!   并重排 `0.01f`（`0x3c23d70a`）的 `0xd01be`；`<=0.01f` 跳过；
//! - `OnCooldownDone@0x6f3eedc0` 清 bit9；`PhaseCheck@0x6f3e5490`＝`hasMana&&!onCD`。

use super::ability::{CAbility, ABIL_FLAG_CD_IMMUNE, ABIL_FLAG_ON_COOLDOWN};

/// PreCheck 错误码：技能禁用计数 1／幻象。
pub const PRECHECK_DISABLED: u32 = 0xDD;
/// PreCheck 错误码：法力不足。
pub const PRECHECK_NO_MANA: u32 = 0xD1;
/// PreCheck 错误码：冷却未毕。
pub const PRECHECK_ON_COOLDOWN: u32 = 0xD2;
/// PreCheck 错误码：沉默/眩晕禁用计数 2。
pub const PRECHECK_SILENCED: u32 = 0xB9;
/// PreCheck 错误码：玩家禁用/科技未满足。
pub const PRECHECK_NOT_AVAILABLE: u32 = 0xB8;
/// PreCheck 错误码：物品无可用充能。
pub const PRECHECK_NO_CHARGE: u32 = 0x54;
/// PreCheck 全通过。
pub const PRECHECK_OK: u32 = 0x00;

/// 幻象单位位（`unit+0x5c & 0x40000000`）。
pub const UNIT_FLAG_ILLUSION: u32 = 0x4000_0000;
/// `UnitResetCooldown` 阈值 `0.01f`（`0x3c23d70a @ 0x6fb5939c`）。
pub const RESET_CD_EPS: f32 = 0.01;
/// 重排计时器时长位型（真字节 `0x3c23d70a`）。
pub const RESET_CD_DURATION_BITS: u32 = 0x3C23_D70A;
/// 冷却到期事件码 `0xd01be`。
pub const EVENT_COOLDOWN_DONE: u32 = 0xD01_BE;

/// `PreCheck` 的虚调用结果（探针 rig 替身；vt+0x370/0x268/0x314 与充能体）。
#[derive(Debug, Clone, Copy, Default)]
pub struct PreCheckProbes {
    /// vt+0x370 `HasEnoughMana@0x6f3eee60`。
    pub has_mana: bool,
    /// vt+0x268 `CanUseAvailTech@0x6f3fc4a0`（玩家可用＋科技前置）。
    pub can_use: bool,
    /// vt+0x314 是否物品技能。
    pub is_item: bool,
    /// `0x6f3fc050` 物品有可用充能。
    pub item_has_charge: bool,
}

/// `AAsp_vt3dc_PreCheck@0x6f3ded20(skip_silence, skip_mana)` 全 7 路门控。
///
/// `unit_flags_5c`＝施法者 `unit+0x5c`（幻象位）；`skip_mana`/`skip_silence` 为
/// 探针/调用方显式探针（true 跳过对应门）。
pub fn precheck(
    abil: &CAbility,
    unit_flags_5c: u32,
    probes: &PreCheckProbes,
    skip_silence: bool,
    skip_mana: bool,
) -> u32 {
    // ① 禁用计数 1（+0x3c）。
    if abil.disable_3c > 0 {
        return PRECHECK_DISABLED;
    }
    // ② 幻象单位禁止施法。
    if unit_flags_5c & UNIT_FLAG_ILLUSION != 0 {
        return PRECHECK_DISABLED;
    }
    // ③ 法力不足（skip_mana 跳过）。
    if !skip_mana && !probes.has_mana {
        return PRECHECK_NO_MANA;
    }
    // ④ 冷却未毕（bit31 旁路）。
    if abil.flags_20 & ABIL_FLAG_ON_COOLDOWN != 0 && abil.flags_20 & ABIL_FLAG_CD_IMMUNE == 0 {
        return PRECHECK_ON_COOLDOWN;
    }
    // ⑤ 沉默/眩晕（skip_silence 跳过）。
    if !skip_silence && abil.disable_44 > 0 {
        return PRECHECK_SILENCED;
    }
    // ⑥ 玩家禁用/科技未满足。
    if !probes.can_use {
        return PRECHECK_NOT_AVAILABLE;
    }
    // ⑦ 物品技能无充能。
    if probes.is_item && !probes.item_has_charge {
        return PRECHECK_NO_CHARGE;
    }
    PRECHECK_OK
}

/// `Spell_PhaseCheck@0x6f3e5490(phase)`：返回 `hasMana && !onCooldown`（真字节 4/4）。
pub fn phase_check(has_mana: bool, on_cooldown: bool) -> bool {
    has_mana && !on_cooldown
}

/// 计时器操作（产品承载 `[+0xd0]` 冷却计时器；`ev` 与 `duration_bits` 逐位对拍）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerSchedule {
    pub event: u32,
    pub duration_bits: u32,
}

/// `CAbilitySpell_StartCooldown@0x6f418d20`：置 bit9 并排 `0xd01be`。
pub fn start_cooldown(abil: &mut CAbility, cd_seconds: f32) -> TimerSchedule {
    abil.flags_20 |= ABIL_FLAG_ON_COOLDOWN;
    TimerSchedule {
        event: EVENT_COOLDOWN_DONE,
        duration_bits: cd_seconds.to_bits(),
    }
}

/// 计时器节点剩余：`GetRemaining@vt[0x18]` ＝ `expire - now`（节点空 → 0）。
///
/// 真字节：`[+0xd0]->vt[0x18](&rem)` 读的是**到期时刻减当前时刻**，不是缓存的剩余量
/// （V40：`expire=142.75, now=130.25 → 12.5`；V39：空节点 → 0）。
pub fn timer_remaining(expire: Option<f32>, now: f32) -> f32 {
    match expire {
        None => 0.0,
        Some(t) => t - now,
    }
}

/// `Abil_ResetCooldown@0x6f3da2a0` 的入口形：先取真实剩余（`expire - now`）再判。
///
/// IEEE-754 严格比较：`f32(10.01) - f32(10.0) = 0.01000023 > f32(0.01)` → **重排**
/// （V44b，`comiss` 后 `jae` 跳过的是 `<=` 分支）。
pub fn reset_cooldown_at(
    abil: &CAbility,
    expire: Option<f32>,
    now: f32,
) -> Option<(u32, TimerSchedule)> {
    reset_cooldown(abil, timer_remaining(expire, now))
}

/// `Abil_ResetCooldown@0x6f3da2a0`：仅当处于冷却且剩余 `>0.01f` 时取消并重排
/// `0.01f`；返回 `Some(重排)`（含取消动作计数＝1），否则 `None`（跳过）。
pub fn reset_cooldown(abil: &CAbility, remaining_seconds: f32) -> Option<(u32, TimerSchedule)> {
    if abil.flags_20 & ABIL_FLAG_ON_COOLDOWN == 0 {
        return None;
    }
    if remaining_seconds <= RESET_CD_EPS {
        return None;
    }
    Some((
        1, // canceled 原计时器数
        TimerSchedule {
            event: EVENT_COOLDOWN_DONE,
            duration_bits: RESET_CD_DURATION_BITS,
        },
    ))
}

/// `Spell_OnCooldownDone@0x6f3eedc0`：清 bit9（0x200）。
pub fn on_cooldown_done(abil: &mut CAbility) {
    abil.flags_20 &= !ABIL_FLAG_ON_COOLDOWN;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::spell::data::fourcc;

    fn abil() -> CAbility {
        CAbility::new(fourcc("AHbz"), None)
    }

    #[test]
    fn precheck_all_seven_paths() {
        let cases: Vec<(PreCheckProbes, u32, i32, u32, i32, bool, bool, u32)> = vec![
            // (probes, unit_flags, disable_3c, cooldown flags, disable_44, sm, ss, exp)
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                1,
                0,
                0,
                false,
                false,
                PRECHECK_DISABLED,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                UNIT_FLAG_ILLUSION,
                0,
                0,
                0,
                false,
                false,
                PRECHECK_DISABLED,
            ),
            (
                PreCheckProbes {
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                0,
                false,
                false,
                PRECHECK_NO_MANA,
            ),
            (
                PreCheckProbes {
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                0,
                true,
                false,
                PRECHECK_OK,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                ABIL_FLAG_ON_COOLDOWN,
                0,
                false,
                false,
                PRECHECK_ON_COOLDOWN,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                ABIL_FLAG_ON_COOLDOWN | ABIL_FLAG_CD_IMMUNE,
                0,
                false,
                false,
                PRECHECK_OK,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                1,
                false,
                false,
                PRECHECK_SILENCED,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                1,
                false,
                true,
                PRECHECK_OK,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                0,
                false,
                false,
                PRECHECK_NOT_AVAILABLE,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    is_item: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                0,
                false,
                false,
                PRECHECK_NO_CHARGE,
            ),
            (
                PreCheckProbes {
                    has_mana: true,
                    can_use: true,
                    item_has_charge: true,
                    ..Default::default()
                },
                0,
                0,
                0,
                0,
                false,
                false,
                PRECHECK_OK,
            ),
        ];
        for (probes, unit_flags, d3c, flags, d44, sm, ss, exp) in cases {
            let mut a = abil();
            a.disable_3c = d3c;
            a.disable_44 = d44;
            a.flags_20 = flags;
            assert_eq!(precheck(&a, unit_flags, &probes, ss, sm), exp, "{probes:?}");
        }
    }

    #[test]
    fn cooldown_lifecycle() {
        let mut a = abil();
        assert_eq!(phase_check(false, false), false);
        assert_eq!(phase_check(false, true), false);
        assert_eq!(phase_check(true, true), false);
        assert_eq!(phase_check(true, false), true);
        let sched = start_cooldown(&mut a, 12.0);
        assert_eq!(a.flags_20 & ABIL_FLAG_ON_COOLDOWN, ABIL_FLAG_ON_COOLDOWN);
        assert_eq!(
            sched,
            TimerSchedule {
                event: EVENT_COOLDOWN_DONE,
                duration_bits: 12.0_f32.to_bits()
            }
        );
        assert_eq!(reset_cooldown(&a, 0.005), None);
        // S13 真字节：真实剩余 `expire - now`。
        assert_eq!(timer_remaining(None, 130.25), 0.0);
        assert_eq!(timer_remaining(Some(142.75), 130.25), 12.5);
        assert_eq!(
            reset_cooldown_at(&a, Some(142.75), 130.25).is_some(),
            true,
            "12.5s > 0.01f 应重排"
        );
        // 边界 0.01f：等于阈值不重排。
        assert_eq!(reset_cooldown_at(&a, Some(0.01), 0.0), None);
        // IEEE 严格大于：f32(10.01)-f32(10.0) = 0.01000023 > 0.01 → 重排。
        let rem = timer_remaining(Some(10.01), 10.0);
        assert!(rem > RESET_CD_EPS, "rem={rem} 应严格大于 0.01");
        assert!(reset_cooldown_at(&a, Some(10.01), 10.0).is_some());
        assert_eq!(
            reset_cooldown(&a, 5.0),
            Some((
                1,
                TimerSchedule {
                    event: EVENT_COOLDOWN_DONE,
                    duration_bits: RESET_CD_DURATION_BITS
                }
            ))
        );
        on_cooldown_done(&mut a);
        assert_eq!(a.flags_20 & ABIL_FLAG_ON_COOLDOWN, 0);
    }
}
