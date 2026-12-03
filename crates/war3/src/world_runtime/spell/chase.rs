//! S10：超距追击子订单 `0xd0174`/`0xd016b` 与施法恢复链（`U-S1` 结清）。
//!
//! 证据（`docs/evidence/e0310.md` 增补三 事实一；`e0310-us1-us2-us4-static.txt` §1 16 条 +
//! `e0310-us1-us2-us4-emu.txt` Q1 V01–V14）：`CAbilitySpell::StartCast@0x6f3ecdc0`
//! （`vt+0x378`）在目标超距/朝向不符时**先推一条追击子订单**，再由
//! `ValidateInRange@0x6f3e5110`（`vt+0x380`）与 `FinishOrRechase@0x6f3f08f0`
//! （`vt+0x39c`）构成「追—验—再追/收尾」闭环。
//!
//! 真字节要点：
//! - **即时（instant）直穿**：`flags & 0x100` 的即时施法**不推**追击子订单（V03）；
//! - 单位目标超距 → 推 `0xd0174(widget, range)`（V04，range＝`vt+0x408` 目标射程）；
//!   在射程内但朝向差 `> 0.2 rad`（`0x6fb593cc`）→ 推 `0xd0174(widget, FLT_MAX)`
//!   （V05：只转身不位移）；
//! - 点目标超距 → 推 `0xd016b(x, y, range)`（V07，range＝`vt+0x410` 点射程）；
//!   点在射程内但朝向差 → `0xd016b(x, y, FLT_MAX)`（V08）；
//! - **射程缓冲**：`ValidateInRange` 恒以 `useBuffer=1` 调 `vt+0x408`，即
//!   `range + Misc::SpellCastRangeBuffer`（默认 250.0，V02：600→850）；
//! - **bit18 `0x40000` 重追位**：超距且**可见**才置位（V10）；迷雾丢失（V11）或
//!   不可移动（V12）→ 直接失败、**不置位**；
//! - `FinishOrRechase`：`bit18` 置位 → 重排 `0xd0174/0xd016b` + `0xd015f`+`0xd0160`
//!   （锚 `0xd0066`）后走基类 `Finish`（V13）；未置位 → 清理目标/威胁、清 `flags`、
//!   走基类 `Finish`（V14）。
//!
//! **显式边界**：`0xd015f`/`0xd0160` 恢复事件的落地体
//! （`0x6f41adf0`/`0x6f41a200`）未展开，只登记分派目标（`U-S17`）。

/// 施法距离缓冲的默认值（`Misc::SpellCastRangeBuffer`，V02 真字节 250.0）。
pub const SPELL_CAST_RANGE_BUFFER_DEFAULT: f32 = 250.0;
/// 施法朝向容差（`0x6fb593cc = 0x3e4ccccd`，0.2 rad）。
pub const CAST_FACING_TOLERANCE_RAD: f32 = 0.2;
/// 「只转身」追击射程（`0x6fb59478 = 0x7f7fffff`）。
pub const FLT_MAX_TURN_ONLY_RANGE: f32 = 3.402_823_5e38;
/// 单位目标追击子订单 `0xd0174`。
pub const ORDER_CHASE_WIDGET: u32 = 0xD01_74;
/// 点目标追击子订单 `0xd016b`。
pub const ORDER_CHASE_POINT: u32 = 0xD01_6B;
/// 恢复事件 `0xd015f`（→ `0x6f41adf0`）。
pub const ORDER_RECOVERY_A: u32 = 0xD01_5F;
/// 恢复事件 `0xd0160`（→ `0x6f41a200`）。
pub const ORDER_RECOVERY_B: u32 = 0xD01_60;
/// 恢复事件的锚订单 `0xd0066`。
pub const ORDER_RECOVERY_ANCHOR: u32 = 0xD00_66;
/// 技能 `+0x20` 的「待重追」位（bit18，`0x40000`）。
pub const ABIL_FLAG_RECHASE: u32 = 0x4_0000;
/// 技能 `+0x20` 的「即时施法」位（bit8，`0x100`）。
pub const ABIL_FLAG_INSTANT: u32 = 0x100;
/// 单位 `+0x5c` 的死亡位（`&0x100`，V25 同源）。
pub const UNIT_FLAG_DEAD: u32 = 0x100;

/// 追击/恢复的目标形（决定推哪条子订单）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChaseTarget {
    /// 单位目标：`widget` ＋ `vt+0x408` 目标射程。
    Widget { widget: i32, range: f32 },
    /// 点目标：坐标 ＋ `vt+0x410` 点射程。
    Point { x: f32, y: f32, range: f32 },
}

/// 一条被推出的追击子订单（真字节 `PushWidget`/`PushPt` 两种形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChasePush {
    Widget {
        order_id: u32,
        widget: i32,
        range: f32,
    },
    Point {
        order_id: u32,
        x: f32,
        y: f32,
        range: f32,
    },
}

/// `StartCast` 的追击判定：即时施法直穿；超距用真实射程，朝向差用 `FLT_MAX`。
pub fn plan_start_cast_chase(
    instant: bool,
    target: ChaseTarget,
    dist: f32,
    facing_ok: bool,
) -> Option<ChasePush> {
    if instant {
        return None;
    }
    match target {
        ChaseTarget::Widget { widget, range } => {
            if dist > range {
                Some(ChasePush::Widget {
                    order_id: ORDER_CHASE_WIDGET,
                    widget,
                    range,
                })
            } else if !facing_ok {
                Some(ChasePush::Widget {
                    order_id: ORDER_CHASE_WIDGET,
                    widget,
                    range: FLT_MAX_TURN_ONLY_RANGE,
                })
            } else {
                None
            }
        }
        ChaseTarget::Point { x, y, range } => {
            if dist > range {
                Some(ChasePush::Point {
                    order_id: ORDER_CHASE_POINT,
                    x,
                    y,
                    range,
                })
            } else if !facing_ok {
                Some(ChasePush::Point {
                    order_id: ORDER_CHASE_POINT,
                    x,
                    y,
                    range: FLT_MAX_TURN_ONLY_RANGE,
                })
            } else {
                None
            }
        }
    }
}

/// `vt+0x408`/`vt+0x410` 的取值：`useBuffer` 时加上 `SpellCastRangeBuffer`。
pub fn get_cast_range(base_range: f32, use_buffer: bool, buffer: f32) -> f32 {
    if use_buffer {
        base_range + buffer
    } else {
        base_range
    }
}

/// `ValidateInRange` 输入（真字节恒 `useBuffer=1`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeCheck {
    /// 与目标的距离。
    pub dist: f32,
    /// `vt+0x408/0x410` 的原始射程。
    pub base_range: f32,
    /// 距离缓冲（`Misc::SpellCastRangeBuffer`）。
    pub buffer: f32,
    /// 目标是否可见（`0x6f6526a0`）。
    pub visible: bool,
    /// 施法者是否可移动（`0x6f651900`；定身/建筑为假）。
    pub can_move: bool,
}

/// `ValidateInRange` 结论：是否放行；不放行时是否置 bit18 重追位。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeVerdict {
    pub in_range: bool,
    pub set_rechase: bool,
    /// 本次取射程用的有效值（含缓冲；对拍用）。
    pub effective_range: f32,
}

/// `CAbilitySpell::ValidateInRange@0x6f3e5110`。
///
/// 次序（真字节）：先迷雾（V11）与可移动（V12）——任一为假即失败且**不置** bit18；
/// 再比 `dist <= range + buffer`（V09 放行）；超距且可见 → 失败 + 置 bit18（V10）。
pub fn validate_in_range(check: RangeCheck) -> RangeVerdict {
    let effective_range = get_cast_range(check.base_range, true, check.buffer);
    if !check.visible || !check.can_move {
        return RangeVerdict {
            in_range: false,
            set_rechase: false,
            effective_range,
        };
    }
    if check.dist <= effective_range {
        RangeVerdict {
            in_range: true,
            set_rechase: false,
            effective_range,
        }
    } else {
        RangeVerdict {
            in_range: false,
            set_rechase: true,
            effective_range,
        }
    }
}

/// `FinishOrRechase` 的计划（真字节 V13/V14 的可观察形）。
#[derive(Debug, Clone, PartialEq)]
pub struct FinishPlan {
    /// `bit18` 置位时重排的追击子订单。
    pub rechase: Option<ChasePush>,
    /// 恢复事件对：`(事件码, 锚订单)`；`bit18` 未置位时为空。
    pub recovery: Vec<(u32, u32)>,
    /// 是否清理当前目标与威胁（未置位分支）。
    pub clear_target_and_threat: bool,
}

/// `CAbilitySpell::FinishOrRechase@0x6f3f08f0`。
pub fn finish_or_rechase(flags_20: u32, target: ChaseTarget) -> FinishPlan {
    if flags_20 & ABIL_FLAG_RECHASE == 0 {
        return FinishPlan {
            rechase: None,
            recovery: Vec::new(),
            clear_target_and_threat: true,
        };
    }
    let rechase = match target {
        ChaseTarget::Widget { widget, range } => ChasePush::Widget {
            order_id: ORDER_CHASE_WIDGET,
            widget,
            range,
        },
        ChaseTarget::Point { x, y, range } => ChasePush::Point {
            order_id: ORDER_CHASE_POINT,
            x,
            y,
            range,
        },
    };
    FinishPlan {
        rechase: Some(rechase),
        recovery: vec![
            (ORDER_RECOVERY_A, ORDER_RECOVERY_ANCHOR),
            (ORDER_RECOVERY_B, ORDER_RECOVERY_ANCHOR),
        ],
        clear_target_and_threat: false,
    }
}

/// 恢复事件的分派目标（`switch(ev - 0xd0144)` 的两臂）。
pub fn recovery_dispatch(event: u32) -> Option<u32> {
    match event {
        ORDER_RECOVERY_A => Some(0x6F41_ADF0),
        ORDER_RECOVERY_B => Some(0x6F41_A200),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_cast_chase_vectors_v03_to_v08() {
        let w = ChaseTarget::Widget {
            widget: 0x77,
            range: 600.0,
        };
        // V03：即时施法直穿。
        assert_eq!(plan_start_cast_chase(true, w, 5000.0, false), None);
        // V04：超距 → 0xd0174(range=600)。
        assert_eq!(
            plan_start_cast_chase(false, w, 700.0, true),
            Some(ChasePush::Widget {
                order_id: ORDER_CHASE_WIDGET,
                widget: 0x77,
                range: 600.0
            })
        );
        // V05：在射程内但朝向差 → FLT_MAX。
        assert_eq!(
            plan_start_cast_chase(false, w, 100.0, false),
            Some(ChasePush::Widget {
                order_id: ORDER_CHASE_WIDGET,
                widget: 0x77,
                range: FLT_MAX_TURN_ONLY_RANGE
            })
        );
        // V06：在射程内且朝向 OK → 不追。
        assert_eq!(plan_start_cast_chase(false, w, 100.0, true), None);
        // V07：点超距 → 0xd016b(range=700)。
        let p = ChaseTarget::Point {
            x: 1200.0,
            y: 800.0,
            range: 700.0,
        };
        assert_eq!(
            plan_start_cast_chase(false, p, 900.0, true),
            Some(ChasePush::Point {
                order_id: ORDER_CHASE_POINT,
                x: 1200.0,
                y: 800.0,
                range: 700.0
            })
        );
        // V08：点在射程内但朝向差 → FLT_MAX。
        assert_eq!(
            plan_start_cast_chase(false, p, 10.0, false),
            Some(ChasePush::Point {
                order_id: ORDER_CHASE_POINT,
                x: 1200.0,
                y: 800.0,
                range: FLT_MAX_TURN_ONLY_RANGE
            })
        );
    }

    #[test]
    fn cast_range_buffer_vectors_v01_v02() {
        assert_eq!(get_cast_range(600.0, false, 250.0), 600.0);
        assert_eq!(get_cast_range(600.0, true, 250.0), 850.0);
    }

    #[test]
    fn validate_in_range_vectors_v09_to_v12() {
        let base = RangeCheck {
            dist: 700.0,
            base_range: 600.0,
            buffer: 250.0,
            visible: true,
            can_move: true,
        };
        // V09：缓冲内放行。
        let v = validate_in_range(base);
        assert!(v.in_range);
        assert!(!v.set_rechase);
        assert_eq!(v.effective_range, 850.0);
        // V10：超距可见 → 置 bit18。
        let v = validate_in_range(RangeCheck {
            dist: 900.0,
            ..base
        });
        assert!(!v.in_range);
        assert!(v.set_rechase);
        // V11：迷雾丢失 → 不置位。
        let v = validate_in_range(RangeCheck {
            dist: 900.0,
            visible: false,
            ..base
        });
        assert!(!v.in_range);
        assert!(!v.set_rechase);
        // V12：不可移动 → 不置位。
        let v = validate_in_range(RangeCheck {
            dist: 900.0,
            can_move: false,
            ..base
        });
        assert!(!v.in_range);
        assert!(!v.set_rechase);
    }

    #[test]
    fn finish_or_rechase_vectors_v13_v14() {
        let w = ChaseTarget::Widget {
            widget: 0x77,
            range: 600.0,
        };
        // V13：bit18 → 重排三单 + 两条恢复事件。
        let plan = finish_or_rechase(0x58000, w);
        assert_eq!(
            plan.rechase,
            Some(ChasePush::Widget {
                order_id: ORDER_CHASE_WIDGET,
                widget: 0x77,
                range: 600.0
            })
        );
        assert_eq!(
            plan.recovery,
            vec![
                (ORDER_RECOVERY_A, ORDER_RECOVERY_ANCHOR),
                (ORDER_RECOVERY_B, ORDER_RECOVERY_ANCHOR)
            ]
        );
        assert!(!plan.clear_target_and_threat);
        // V14：未置位 → 清目标/威胁。
        let plan = finish_or_rechase(0x18000, w);
        assert_eq!(plan.rechase, None);
        assert!(plan.recovery.is_empty());
        assert!(plan.clear_target_and_threat);
        // 恢复事件分派。
        assert_eq!(recovery_dispatch(ORDER_RECOVERY_A), Some(0x6F41_ADF0));
        assert_eq!(recovery_dispatch(ORDER_RECOVERY_B), Some(0x6F41_A200));
        assert_eq!(recovery_dispatch(0xD015E), None);
    }
}
