//! CAbilityButton 派生类 +0x340/+0x344 覆写（E-0335 INPUT-EV3 Q8 消费，
//! 2026-12-07 INPUT-W3；纯核——92 派生类普查分型＋基 no-op 两体＋Spell/
//! Aura/InProgress 三型 +0x340 逐句覆写体）。
//!
//! # 证据链（INPUT-EV3 Q8；CAbility 家族 vt 全表机械扫描＋真字节钉）
//!
//! - **基表 0x6f997a60（210 槽）**：+0x340=0x6f3ea1d0＝`mov eax,[ecx];
//!   jmp [eax+0x318]`（`FF A0 18 03 00 00`——**尾跳次键取值器体地址**，无
//!   副作用 no-op 桩；基类读数=哨兵 [`super::layout_anchors::ABILITY_SENTINEL`]
//!   单一源）；+0x344=0x6f3ea220＝裸 `ret`（C3，无操作——EAX 透传）。
//!   92 基写站（C7 06 <vt>）复现恰 92（=[`super::layout_anchors::
//!   CABILITY_DERIVED_STATIONS`] 单一源）。
//! - **Spell 族 +0x340=0x6f3ea1e0 逐句**（真字节钉 0x6f3ea1e0..0x6f3ea20d；
//!   序言 `57 8B F9`）：`call [eax+0x314]`（`FF 90 14 03 00 00`）≠0→**尾跳
//!   [eax+0x378]**（`FF A0 78 03 00 00`＝施法启动槽，长表派生槽）；否则
//!   esi=`call [eax+0x348]`（当前施法码）vs `call [edx+0x308]`（主触发码）：
//!   相等→尾跳 [+0x378]（同码再按＝续招/停招路）；不等→ret。**+0x344=
//!   0x6f3ea290**＝释放对称体（首 2B `56 57` 钉）——**逐句沿留**。
//! - **Aura 族 +0x340=0x6f3e1640 逐句**：[this+0x30]（缺→FUN_6f038ae0 补取，
//!   =[`super::ability_button::FN_DEFAULT_UNIT_FETCH`] 单一源）→
//!   FUN_6f654a10(unit,事件)≠0→return；`call [eax+0x320]`（`FF 90 20 03 00
//!   00` 副码）→FUN_6f654740(事件,码)（订单受理门：0x6f6547c0/0x6f654890
//!   前门＋[this+0x1dc..] 掩码链逐单位 vt+0x26c——锚级承载）→`neg eax;
//!   sbb eax,eax; and eax,0xdd`（`F7 D8 1B C0 25 DD 00 00 00`）＝**返 0xdd
//!   （拒）/0**。
//! - **InProgress 族 +0x340=0x6f405140**＝`mov eax,1; ret`（`B8 01 00 00 00
//!   C3`；恒受理无动作）。
//! - **普查**（TD 名 `.?AVCAbility*` 全族机械扫描；表长≥210 槽者 +0x340 在
//!   表内）：Spell 族=CAbilitySpell 最大群（Spell/SimpleSpell/BlightPlacement/
//!   DetectAoe/FarSight/ItemDetectByBuff/ItemDetectAoe/ClosestTargetSpell/
//!   CargoHoldDeath/AttackMod **等——名单未穷尽＝登记**）；Aura 族四名全列；
//!   InProgress 族定性（成员未列名）；定名覆写余表见 [`OVERRIDE_CENSUS`]；
//!   **表短于 210 槽的 CAbility 系基类＝+0x340 域不在表内（继承基 no-op）**。
//! - **「构造订单→0x6f674540」粒度＝部分交付**：Spell 族订单构造不在 +0x340
//!   内而在 [+0x378] 槽体；0x6f674540 E8 调用站恰 14，其中五站在按下/释放带
//!   （0x6f409025/0x6f4090d8/0x6f40a5cf∈基按下体 0x6f40a510 禁用支直发；
//!   0x6f41ce8a/0x6f41d1f2∈基释放体带）。**[+0x378] 槽体逐句＝沿留**（逐
//!   能力语义＝e0310 U-S7 维持；本窗交付＝覆写普查表＋三型 +0x340 体逐句）。
//!
//! # 边界（未证不实现）
//!
//! - Spell +0x344（0x6f3ea290）释放对称体逐句＝沿留（锚＋首 2B 承载）。
//! - FUN_6f654740 订单受理门内层（前门两体＋掩码链）＝锚级（调用序承载）。
//! - 定名覆写余表（Alarm 等 11 名）体逐句＝未取（普查表落 VA）。
//! - Spell/Aura/InProgress 三型成员名单未穷尽处＝`OVERRIDE_CENSUS` 注记。

#[cfg(test)]
use super::ability_button::FN_DEFAULT_UNIT_FETCH;

// ─────────────────────────
// 锚（static 摘要 Q8 节机械行；测试逐项对拍）
// ─────────────────────────

/// 基 +0x340 按下尾转（0x6f3ea1d0＝`mov eax,[ecx]; jmp [eax+0x318]`）。
pub const FN_BASE_PRESS: u32 = 0x6f3e_a1d0;
/// 基 +0x344 释放尾转（0x6f3ea220＝裸 ret）。
pub const FN_BASE_RELEASE: u32 = 0x6f3e_a220;
/// 基按下尾转跳转槽（[eax+0x318]＝次键取值器体地址；字节 `FF A0 18 03 00 00`）。
pub const BASE_TAIL_SLOT: u32 = 0x318;
/// Spell 族 +0x340 覆写体（0x6f3ea1e0）与首字节钉序言（push edi; mov edi,ecx）。
pub const FN_SPELL_PRESS: u32 = 0x6f3e_a1e0;
/// Spell 族 +0x344 释放对称体（0x6f3ea290；**逐句沿留**）。
pub const FN_SPELL_RELEASE: u32 = 0x6f3e_a290;
/// Spell 门读数槽（[eax+0x314]；`FF 90 14 03 00 00`）。
pub const SPELL_GATE_SLOT: u32 = 0x314;
/// 施法启动槽（[eax+0x378]；`FF A0 78 03 00 00`——长表派生槽）。
pub const SPELL_LAUNCH_SLOT: u32 = 0x378;
/// 当前施法码槽（[eax+0x348]；`FF 90 48 03 00 00`）。
pub const SPELL_CASTING_SLOT: u32 = 0x348;
/// 主触发码槽（[edx+0x308]；`FF 92 08 03 00 00`——基类主键取值器槽族同址，
/// layout_anchors ABILITY_SLOT_FAMILY_OFFSETS[0]）。
pub const SPELL_PRIMARY_SLOT: u32 = 0x308;
/// Aura 族 +0x340 覆写体（0x6f3e1640）。
pub const FN_AURA_PRESS: u32 = 0x6f3e_1640;
/// Aura 副码槽（[eax+0x320]；`FF 90 20 03 00 00`）。
pub const AURA_SUBCODE_SLOT: u32 = 0x320;
/// Aura 单位-事件检查体（FUN_6f654a10(unit,事件)；≠0→return）。
pub const FN_AURA_UNIT_EVENT_CHECK: u32 = 0x6f65_4a10;
/// Aura 订单受理门（FUN_6f654740(事件,码)）。
pub const FN_AURA_ORDER_GATE: u32 = 0x6f65_4740;
/// Aura 折返拒码（`and eax,0xdd`＝非零受理门读数→0xdd；零→0）。
pub const AURA_REJECT_CODE: u32 = 0xdd;
/// InProgress 族 +0x340（0x6f405140＝`mov eax,1; ret`）。
pub const FN_INPROGRESS_PRESS: u32 = 0x6f40_5140;
/// InProgress 恒受理返回值。
pub const IN_PROGRESS_ACCEPT: u32 = 1;
/// 订单直发提交（0x6f674540；=[`super::ability_button::FN_SUBMIT_ORDER`]
/// 同址——消费引 ability_button 单一源，此处不复制）。
pub use super::ability_button::FN_SUBMIT_ORDER;
/// 0x6f674540 在按下/释放带的五站（Q8 部分交付注记：前三∈基按下体禁用支
/// 直发、后二∈基释放体带）。
pub const SUBMIT_ORDER_PRESS_RELEASE_SITES: [u32; 5] = [
    0x6f40_9025,
    0x6f40_90d8,
    0x6f40_a5cf,
    0x6f41_ce8a,
    0x6f41_d1f2,
];

// ─────────────────────────
// 普查分型与表
// ─────────────────────────

/// +0x340 覆写分型（普查面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideKind {
    /// 基 no-op 继承（长表派生未覆写）。
    BaseNoOp,
    /// Spell 族覆写（0x6f3ea1e0）。
    Spell,
    /// Aura 族覆写（0x6f3e1640）。
    Aura,
    /// InProgress 族覆写（0x6f405140）。
    InProgress,
    /// 定名覆写余表（体 VA 已录、逐句未取）。
    Named(u32),
    /// 表短于 210 槽——+0x340 域不在表内（继承基 no-op）。
    ShortTable,
}

/// 普查表一行（类名＝档面 TD 简名原样）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverrideRow {
    pub class: &'static str,
    pub kind: OverrideKind,
}

/// +0x340 覆写普查表（机械源＝e0335.md 增补（INPUT-EV3）Q8 节文本；测试
/// 从 DOC 抽取逐项对拍——Spell 族档面「等」＝名单未穷尽登记）。
pub const OVERRIDE_CENSUS: &[OverrideRow] = &[
    // Spell 族（CAbilitySpell 最大群；列名成员——档面「等」＝未穷尽）。
    OverrideRow {
        class: "Spell",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "SimpleSpell",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "BlightPlacement",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "DetectAoe",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "FarSight",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "ItemDetectByBuff",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "ItemDetectAoe",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "ClosestTargetSpell",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "CargoHoldDeath",
        kind: OverrideKind::Spell,
    },
    OverrideRow {
        class: "AttackMod",
        kind: OverrideKind::Spell,
    },
    // Aura 族（四名全列）。
    OverrideRow {
        class: "Aura",
        kind: OverrideKind::Aura,
    },
    OverrideRow {
        class: "AuraRegenLife",
        kind: OverrideKind::Aura,
    },
    OverrideRow {
        class: "AuraRegenMana",
        kind: OverrideKind::Aura,
    },
    OverrideRow {
        class: "AuraBlightRegen",
        kind: OverrideKind::Aura,
    },
    // 定名覆写余表（体 VA 已录、逐句未取）。
    OverrideRow {
        class: "Alarm",
        kind: OverrideKind::Named(0x6f41_0f10),
    },
    OverrideRow {
        class: "BlightGrowth",
        kind: OverrideKind::Named(0x6f41_0b70),
    },
    OverrideRow {
        class: "Harvest",
        kind: OverrideKind::Named(0x6f41_4620),
    },
    OverrideRow {
        class: "Harvest",
        kind: OverrideKind::Named(0x6f41_46b0),
    },
    OverrideRow {
        class: "PersistentBonus",
        kind: OverrideKind::Named(0x6f53_f000),
    },
    OverrideRow {
        class: "RegenMana",
        kind: OverrideKind::Named(0x6f3f_3310),
    },
    OverrideRow {
        class: "NeutralRegenMana",
        kind: OverrideKind::Named(0x6f3f_2640),
    },
    OverrideRow {
        class: "NeutralRegenLife",
        kind: OverrideKind::Named(0x6fa8_b164),
    },
    OverrideRow {
        class: "NeutralRegen",
        kind: OverrideKind::Named(0x6f02_1ca0),
    },
    OverrideRow {
        class: "ModalSpell",
        kind: OverrideKind::Named(0x6f61_0f40),
    },
    OverrideRow {
        class: "AutoTargetSpell",
        kind: OverrideKind::Named(0x6f61_0f40),
    },
    OverrideRow {
        class: "FlamingAttack",
        kind: OverrideKind::Named(0x6f61_0f40),
    },
];

// ─────────────────────────
// 三型覆写核
// ─────────────────────────

/// Spell 型 +0x340 裁决（0x6f3ea1e0 逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellPressOutcome {
    /// 门读数≠0 → 尾跳施法启动槽（[+0x378]）。
    GateLaunch,
    /// 门==0 ∧ 施法码==主触发码 → 同码再按＝续招/停招路 → 尾跳启动槽。
    SameKeyRelaunch,
    /// 门==0 ∧ 码不等 → ret（无动作）。
    Idle,
}

/// Spell 型 +0x340 逐句：`call [eax+0x314]`≠0→尾跳 [+0x378]；否则
/// `call [eax+0x348]` vs `call [edx+0x308]` 相等→尾跳 [+0x378]、不等→ret。
/// 尾跳＝`launch` 显式回调（施法启动槽体逐句＝沿留）。
pub fn spell_press(
    skill_gate_314: u32,
    casting_code: u32,
    primary_key: u32,
    launch: &mut dyn FnMut(),
) -> SpellPressOutcome {
    if skill_gate_314 != 0 {
        launch();
        return SpellPressOutcome::GateLaunch;
    }
    if casting_code == primary_key {
        launch();
        return SpellPressOutcome::SameKeyRelaunch;
    }
    SpellPressOutcome::Idle
}

/// Aura 型 +0x340 逐句（0x6f3e1640）：`None`＝FUN_6f654a10(unit,事件)≠0 早退
/// 返（不达折返段）；`Some(0)`＝受理门读数 0；`Some(0xdd)`＝非零读数折返
/// （`neg eax; sbb eax,eax; and eax,0xdd` 位级：非零→CF=1→-1&0xdd=0xdd）。
pub fn aura_press(unit_event_nonzero: bool, order_gate_result: u32) -> Option<u32> {
    if unit_event_nonzero {
        return None;
    }
    if order_gate_result == 0 {
        Some(0)
    } else {
        Some(AURA_REJECT_CODE)
    }
}

/// 基 +0x340（0x6f3ea1d0）＝尾跳次键取值器体地址：返回＝取值器读数（基类=
/// 哨兵；无副作用桩——不产生按钮动作）。
pub fn base_press(secondary_key_reader_value: u32) -> u32 {
    secondary_key_reader_value
}

/// 基 +0x344（0x6f3ea220）＝裸 ret：EAX 透传（无操作）。
pub fn base_release(passthrough: u32) -> u32 {
    passthrough
}

/// InProgress 型 +0x340（0x6f405140）＝恒受理（`mov eax,1; ret`；无动作）。
pub fn inprogress_press() -> u32 {
    IN_PROGRESS_ACCEPT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 基 no-op 两体：+0x340 返回取值器读数（哨兵）、+0x344 透传。
    #[test]
    fn base_noop_shapes() {
        let sentinel = super::super::layout_anchors::ABILITY_SENTINEL;
        assert_eq!(base_press(sentinel), sentinel);
        assert_eq!(base_press(0x42), 0x42);
        assert_eq!(base_release(0x7), 0x7);
        assert_eq!(base_release(0), 0);
        assert_eq!(BASE_TAIL_SLOT, 0x318);
    }

    /// Spell 型三路：门≠0 启动／同码再按启动／码不等 idle。
    #[test]
    fn spell_press_three_paths() {
        let mut launches = 0;
        let o = spell_press(1, 0x11, 0x22, &mut || launches += 1);
        assert_eq!(o, SpellPressOutcome::GateLaunch);
        assert_eq!(launches, 1);
        let o = spell_press(0, 0x33, 0x33, &mut || launches += 1);
        assert_eq!(o, SpellPressOutcome::SameKeyRelaunch);
        assert_eq!(launches, 2);
        let o = spell_press(0, 0x44, 0x55, &mut || launches += 1);
        assert_eq!(o, SpellPressOutcome::Idle);
        assert_eq!(launches, 2, "idle 不触发启动槽");
    }

    /// Aura 型折返位级：0→0、非零→0xdd、单位事件非零早退 None。
    #[test]
    fn aura_press_neg_sbb_and() {
        assert_eq!(aura_press(false, 0), Some(0));
        assert_eq!(aura_press(false, 1), Some(AURA_REJECT_CODE));
        assert_eq!(aura_press(false, 0xffff_ffff), Some(AURA_REJECT_CODE));
        assert_eq!(
            aura_press(true, 0),
            None,
            "单位-事件检查≠0 → return（早退）"
        );
        // 位级对拍：neg/sbb/and 三步手工复算（非零读数 x）。
        for x in [1u32, 2, 0x8000_0000, 0xdd, 0xde] {
            let neg = x.wrapping_neg();
            let cf = x != 0;
            let sbb = if cf { u32::MAX } else { 0 };
            assert_eq!(aura_press(false, x), Some(sbb & AURA_REJECT_CODE));
            let _ = neg;
        }
    }

    /// InProgress 恒受理。
    #[test]
    fn inprogress_always_accepts() {
        assert_eq!(inprogress_press(), 1);
        assert_eq!(IN_PROGRESS_ACCEPT, 1);
    }

    /// 普查表形状：Spell 10 列名＋Aura 4 名全列＋定名余表 12 行＋Harvest
    /// 双体；分型 VA 集合与三型锚同值。
    #[test]
    fn census_shape() {
        let spell = OVERRIDE_CENSUS
            .iter()
            .filter(|r| r.kind == OverrideKind::Spell)
            .count();
        let aura = OVERRIDE_CENSUS
            .iter()
            .filter(|r| r.kind == OverrideKind::Aura)
            .count();
        let named = OVERRIDE_CENSUS
            .iter()
            .filter(|r| matches!(r.kind, OverrideKind::Named(_)))
            .count();
        assert_eq!(spell, 10, "Spell 族列名成员（档面「等」＝未穷尽登记）");
        assert_eq!(aura, 4, "Aura 族四名全列");
        assert_eq!(named, 12, "定名覆写余表（Harvest 双体）");
        // 定名 VA 集合（档面逐值）。
        let named_vas: Vec<u32> = OVERRIDE_CENSUS
            .iter()
            .filter_map(|r| match r.kind {
                OverrideKind::Named(v) => Some(v),
                _ => None,
            })
            .collect();
        for v in [
            0x6f41_0f10,
            0x6f41_0b70,
            0x6f41_4620,
            0x6f41_46b0,
            0x6f53_f000,
            0x6f3f_3310,
            0x6f3f_2640,
            0x6fa8_b164,
            0x6f02_1ca0,
        ] {
            assert!(named_vas.contains(&v), "缺 {v:#x}");
        }
        assert_eq!(
            named_vas.iter().filter(|&&v| v == 0x6f61_0f40).count(),
            3,
            "ModalSpell/AutoTargetSpell/FlamingAttack 同体"
        );
        // 三型锚。
        assert_eq!(FN_SPELL_PRESS, 0x6f3e_a1e0);
        assert_eq!(FN_AURA_PRESS, 0x6f3e_1640);
        assert_eq!(FN_INPROGRESS_PRESS, 0x6f40_5140);
        assert_eq!(FN_SPELL_RELEASE, 0x6f3e_a290);
        assert_eq!(FN_BASE_PRESS, 0x6f3e_a1d0);
        assert_eq!(FN_BASE_RELEASE, 0x6f3e_a220);
        assert_eq!(FN_AURA_ORDER_GATE, 0x6f65_4740);
        assert_eq!(FN_AURA_UNIT_EVENT_CHECK, 0x6f65_4a10);
        assert_eq!(FN_DEFAULT_UNIT_FETCH, 0x6f03_8ae0);
        // 槽族。
        assert_eq!(SPELL_GATE_SLOT, 0x314);
        assert_eq!(SPELL_LAUNCH_SLOT, 0x378);
        assert_eq!(SPELL_CASTING_SLOT, 0x348);
        assert_eq!(SPELL_PRIMARY_SLOT, 0x308);
        assert_eq!(AURA_SUBCODE_SLOT, 0x320);
        // 0x6f674540 按下/释放带五站＋单一源同址。
        assert_eq!(SUBMIT_ORDER_PRESS_RELEASE_SITES.len(), 5);
        assert_eq!(
            FN_SUBMIT_ORDER,
            crate::game_input::ability_button::FN_SUBMIT_ORDER
        );
    }
}
