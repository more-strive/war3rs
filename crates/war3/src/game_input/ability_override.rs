//! CAbilityButton 派生类 +0x340/+0x344 覆写（E-0335 INPUT-EV3 Q8 消费，
//! 2026-12-07 INPUT-W3；纯核——92 派生类普查分型＋基 no-op 两体＋Spell/
//! Aura/InProgress 三型 +0x340 逐句覆写体）。
//!
//! # 证据链二（OVR-CENSUS-EV R601＋OVR340-EV R607 消费，2026-12-20
//! BATTLE-OVR340-W＝对局台账 R620；census 全谱承载＋同构族 8 组 22 体＋
//! 族级语义钉五族＋Sacrifice→Train 两槽链＋caller/callee census 通道封口
//! ＋BuffID[] getter 体级）——权威面＝`docs/evidence/e0335.md` 增补
//! （OVR-CENSUS-EV）节＋增补（OVR340-EV）节；验收向量＝
//! `evidence/summaries/e0335-overridecensus-ev.txt`（sha256
//! `63ad13e3…72b5`）＋`evidence/summaries/e0335-ovr340-ev.txt`（sha256
//! `c97981af…ddc2`）；模型来源＝在库探针
//! `evidence/parsers/probe_e0335_overridecensus_ev.py`（26/26）＋
//! `probe_e0335_ovr340_ev.py`（104/104）PIN 机械转录。全谱表落
//! [`census`] 子模块（非平凡 220 行/真新体 134 种/长体 69 体 PIN/长体
//! 归属 82 行）；四大体（0x6f568130/0x6f5871d0/0x6f3e0540/0x6f408360）
//! 逐句深面不挂＝段级叙事域窗沿留（extent/SEQ PIN 已钉，见
//! [`census::LONG_BODIES`]）。 Spell 族 +0x340 槽值 0x6f3ea1e0 的 221 类
//! 全名单与 base/aura/inprog 分型 roster＝探针 PIN 侧 VA 列（vtable 地址
//! 无类名不建模），本模块承载分型计数。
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

mod census;
pub use census::*;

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

// ─────────────────────────
// OVR340-EV（R607）消费：同构族／族级语义钉／两槽链／caller-callee 封口／
// BuffID[] getter（R620 BATTLE-OVR340-W；期望值自探针 PIN 机械转录）
// ─────────────────────────

/// 同构族 8 组 22 体（地址归一 SEQ 同构·值源/桩目标互异；R607 面一）。
/// 4 体组＋3 体组×4＋2 体组×3——组内体指令序列同构，互异处只在取值站
/// （值源 VA）与桩目标（尾调/尾跳 VA），组号即 [`iso_group_of`] 返回值。
pub const OVR340_ISO_GROUPS: &[&[u32]] = &[
    // 4 体组 {NeutralRegenLife·BaseSell·MoveSpeedBonus·MeatCargo}（alloc10
    // 值取-分配族成员；组内同构）。
    &[0x6f3f2730, 0x6f3f2f20, 0x6f536660, 0x6f615fc0],
    // 3 体组 {TreeOfLife·RegenMana·TranquilityRegen}。
    &[0x6f3f18c0, 0x6f3f3310, 0x6f576730],
    // 3 体组 {AuraCommand·AuraKotoBeast·AuraTrueshot}。
    &[0x6f4a1a00, 0x6f4a1a80, 0x6f4a1b70],
    // 3 体组 {FireDamageBonus·LightningDamageBonus·SpellEffectBonus}。
    &[0x6f522dd0, 0x6f522ef0, 0x6f523130],
    // 3 体组 {AttackBonus·AttackSpeedBonus·MaxManaBonus}。
    &[0x6f543a40, 0x6f543cf0, 0x6f544270],
    // 2 体组 {MakeItem·SellItem}。
    &[0x6f3f67c0, 0x6f3f6840],
    // 2 体组 {Sphere·CorruptionDamageBonus}。
    &[0x6f4e1a70, 0x6f5227d0],
    // 2 体组 {Reinforce·ItemRegenMana}。
    &[0x6f4f2cc0, 0x6f5369a0],
];

/// 按体查同构组号（0..8；不在任何组＝`None`）。
pub fn iso_group_of(body: u32) -> Option<usize> {
    OVR340_ISO_GROUPS.iter().position(|g| g.contains(&body))
}

/// Aura +0x340 覆写族 8 体（族级语义钉一；R607 面三）＝早段（SEQ idx
/// 5-7）`call 0x6f3e1640`（=[`FN_AURA_PRESS`] 五型 Aura 既档体）→
/// per-class 载荷（载荷名承证据 P4 词；8 体即全 census 内调 Aura 体的
/// 体集合）。行＝(体 VA·载荷语义名)。
pub const FAMILY_AURA340: &[(u32, &str)] = &[
    (0x6f3e1690, "AuraBlightRegen"),
    (0x6f3e1720, "AuraRegenLife"),
    (0x6f3e17a0, "AuraRegenMana"),
    (0x6f4a19b0, "AuraBrilliance"),
    (0x6f4a1a00, "AuraCommand"),
    (0x6f4a1a80, "AuraKotoBeast"),
    (0x6f4a1b00, "AuraPlague"),
    (0x6f4a1b70, "AuraTrueshot"),
];

/// 值取-分配族 10 体（族级语义钉二）＝前站 per-class 值取（10 互异）→
/// `call 0x6f04d150`（E-0017 `CDataAllocator::Allocate` 既档）→ per-class
/// 尾调（7 互异）。行＝(体 VA·语义名·值取 VA·尾调 VA)——配对自探针 PIN
/// SEQ calls 序机械转录（前站值取→分配→尾调三连）。
pub const FAMILY_ALLOC10: &[(u32, &str, u32, u32)] = &[
    (0x6f3f18c0, "TreeOfLife", 0x6f3f9650, 0x6f3cb100),
    (0x6f3f2640, "NeutralRegenMana", 0x6f3f9860, 0x6f3cac90),
    (0x6f3f2730, "NeutralRegenLife", 0x6f3f9880, 0x6f3cc380),
    (0x6f3f2f20, "BaseSell", 0x6f3f99b0, 0x6f3cb100),
    (0x6f3f3310, "RegenMana", 0x6f3f9a40, 0x6f3ccf70),
    (0x6f4f2cc0, "Reinforce", 0x6f4f8cd0, 0x6f3cc960),
    (0x6f536660, "MoveSpeedBonus", 0x6f53ca40, 0x6f3cc380),
    (0x6f5369a0, "ItemRegenMana", 0x6f53cac0, 0x6f3cc960),
    (0x6f576730, "TranquilityRegen", 0x6f57cba0, 0x6f557600),
    (0x6f615fc0, "MeatCargo", 0x6f61cb50, 0x6f3cca20),
];

/// 值取-分配族共用分配原语（E-0017 `CDataAllocator::Allocate`
/// FUN_6f04d150 既档；同址单源族＝`fdf::cframe::targets::ALLOCATOR_ALLOC`
/// 等，本域按既有逐模块 const 惯例另立域名）。
pub const FN_CDATA_ALLOCATOR_ALLOCATE: u32 = 0x6f04_d150;

/// Storm 值域族 6 体（族级语义钉三）＝四站形 `{0x6f042e10, 0x6f055de0×2,
/// 0x6f1205ce（Storm thunk 域·E-0221 join）}`（六体同形，PIN SEQ 逐体
/// 复核）。
pub const FAMILY_STORM6: &[u32] = &[
    0x6f4e1a70, 0x6f522310, 0x6f5227d0, 0x6f522dd0, 0x6f522ef0, 0x6f523130,
];

/// Storm 值域族四站锚（PIN SEQ 复核：六体各含 0x6f042e10×1＋
/// 0x6f055de0×2＋0x6f1205ce×1）。
pub const STORM_ANCHORS: [u32; 3] = [0x6f04_2e10, 0x6f05_5de0, 0x6f12_05ce];

/// Attack 值域族 3 体（族级语义钉四）＝四站形 `{0x6f513950, per-class
/// 0x6f525760/0x6f5257c0/0x6f525820, 0x6f038ae0, 0x6f676600}`。行＝
/// (体 VA·语义名·per-class 值取 VA)。
pub const FAMILY_ATTACK3: &[(u32, &str, u32)] = &[
    (0x6f543a40, "AttackBonus", 0x6f525760),
    (0x6f543cf0, "AttackSpeedBonus", 0x6f5257c0),
    (0x6f544270, "MaxManaBonus", 0x6f525820),
];

/// Attack 值域族共用锚（0x6f038ae0＝[`super::ability_button::
/// FN_DEFAULT_UNIT_FETCH`] 同址 join；0x6f676600＝族尾站）。
pub const ATTACK3_SHARED_ANCHORS: [u32; 2] = [
    crate::game_input::ability_button::FN_DEFAULT_UNIT_FETCH,
    0x6f67_6600,
];

/// Attack 值域族首站锚。
pub const ATTACK3_HEAD_ANCHOR: u32 = 0x6f51_3950;

/// Build 族 7 体（族级语义钉五）＝槽位归属承证据 P4 词（s340/s344 分立）。
/// 行＝(体 VA·语义名·服务槽)。
pub const FAMILY_BUILD7: &[(u32, &str, OvrSlot)] = &[
    (0x6f526920, "HumanBuild", OvrSlot::S340),
    (0x6f5266e0, "NeutralBuild,OrcBuild,NagaBuild", OvrSlot::S344),
    (0x6f5269d0, "NeutralBuild,OrcBuild,NagaBuild", OvrSlot::S340),
    (0x6f526740, "NightElfBuild", OvrSlot::S344),
    (0x6f526a70, "NightElfBuild", OvrSlot::S340),
    (0x6f526790, "UndeadBuild", OvrSlot::S344),
    (0x6f526be0, "UndeadBuild", OvrSlot::S340),
];

/// Build 族发射对域 callee 锚（e0278/e0335 域 join 面；PIN SEQ 复核：
/// 0x6f03b720 ∈ {0x6f526790,0x6f526920,0x6f526be0}＋0x6f568130 Train344；
/// 0x6f67e640 ∈ {0x6f526790,0x6f526920}；0x6f662bf0 ∈ 0x6f526790）＋
/// 0x6f3e4860（=[`super::ability_button::FN_REFRESH_TAIL`] 同址 join）
/// ∈ {0x6f414620,0x6f5269d0,0x6f568130,0x6f5871d0}——族级锚集承载，
/// per-body 配对不发明。
pub const BUILD_ANCHORS: [u32; 4] = [
    0x6f03_b720,
    0x6f67_e640,
    0x6f66_2bf0,
    crate::game_input::ability_button::FN_REFRESH_TAIL,
];

/// Sacrifice→Train 两槽链（族级语义钉六）：+0x340 链＝Sacrifice
/// 0x6f4ff8e0（115B/39·直调恰 1＝单调 wrapper）→Train 0x6f5871d0
/// （308B/115 payload）；+0x344 链＝Sacrifice 0x6f4e92d0（132B/44·尾段
/// `call 0x6f568130`＋尾跳 0x6f65c480）→Train 0x6f568130（430B/153
/// payload）＝两槽各自挂 Train 载荷。
pub const FN_SACRIFICE340: u32 = 0x6f4f_f8e0;
/// Train +0x340 载荷体（Sacrifice340 单调直调靶）。
pub const FN_TRAIN340: u32 = 0x6f58_71d0;
/// Sacrifice +0x344 体（尾段 call Train344＋尾跳死亡守卫体）。
pub const FN_SACRIFICE344: u32 = 0x6f4e_92d0;
/// Train +0x344 载荷体（Sacrifice344 尾段直调靶）。
pub const FN_TRAIN344: u32 = 0x6f56_8130;

/// Sacrifice 两槽链路由（机械形：+0x340＝单调 wrapper 直调 Train340；
/// +0x344＝尾段直调 Train344 后尾跳死亡守卫体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SacrificeRoute {
    /// +0x340：Sacrifice340 wrapper → Train340 payload。
    Train340Payload,
    /// +0x344：Sacrifice344 → Train344 payload → 尾跳守卫体
    /// （[`crate::world_runtime::attack_chain::GUARD_BODY_EXT`] 同址 join）。
    Train344ThenGuardTailjump,
}

/// 按槽位取 Sacrifice 链路由。
pub fn sacrifice_route(slot: OvrSlot) -> SacrificeRoute {
    match slot {
        OvrSlot::Both | OvrSlot::S340 => SacrificeRoute::Train340Payload,
        OvrSlot::S344 => SacrificeRoute::Train344ThenGuardTailjump,
    }
}

/// 尾跳靶 0x6f65c480＝死亡守卫体起点（=[`crate::world_runtime::
/// attack_chain::GUARD_BODY_EXT`] `.0` 同址 join——TAILJUMP-EV R608/
/// DEATHGRD R618 落码域；此处只 join 不重写）。
pub const TAILJMP_GUARD_BODY: u32 = crate::world_runtime::attack_chain::GUARD_BODY_EXT.0;

/// 尾跳靶 0x6f6ba9a0＝+0x40 转发垫起点（=[`crate::world_runtime::
/// attack_chain::PAD_EXT`] `.0` 同址 join；尾跳宿主＝0x6f50a8b0 Hero
/// +0x340 体·PIN SEQ 尾条 `jmp 0x6f6ba9a0`）。
pub const TAILJMP_PAD_BODY: u32 = crate::world_runtime::attack_chain::PAD_EXT.0;

/// caller census（R607 面四·代码通道封口）：70 目标全镜像 .text E8/E9
/// 扫描＝E8 正 8 目标/213 站。行＝(目标 VA·E8 站数)。
pub const CALLER_E8_TARGETS: &[(u32, usize)] = &[
    (0x6f0390d0, 105), // GoldMineBase 载荷体·广域复用 0x6f02-0x6f89＋1 内链
    (0x6f3f6c10, 66),  // BuffID[] getter·外域（e0310 角色）
    (0x6f4082a0, 26),
    (0x6f408360, 7),
    (0x6f410f10, 6), // Alarm
    (0x6f5269d0, 1),
    (0x6f568130, 1),
    (0x6f5871d0, 1),
];

/// E9 正 3 目标/28 站。行＝(目标 VA·E9 站数)。
pub const CALLER_E9_TARGETS: &[(u32, usize)] = &[
    (0x6f4082a0, 20),
    (0x6f408360, 7),
    (0x6f414620, 1), // Harvest 短体尾跳（长体 0x6f414620 收尾）
];

/// 零代码引用目标数（70−E8 正 8−E9 独立目标）＝纯 vtable 表驱动
/// （数据通道＝slot208/209 槽值；.text dw 扫描零命中属预期＝vtable 在
/// 数据节）。
pub const CALLER_ZERO_CODE_TARGETS: usize = 61;

/// census 族内链六站（E8/E9 正站中的族内直调；行＝(站 VA·宿主体·宿主
/// 语义名·目标 VA·目标语义名·通道)）。
pub const INTERNAL_LINKS: &[(u32, u32, &str, u32, &str, &str)] = &[
    (
        0x6f4cc8bc,
        0x6f4cc8b0,
        "Chaos",
        0x6f0390d0,
        "GoldMineBase",
        "e8",
    ),
    (
        0x6f40834b,
        0x6f4082a0,
        "AttributeBonus",
        0x6f408360,
        "VampireBonus",
        "e8",
    ),
    (
        0x6f526a81,
        0x6f526a70,
        "NightElfBuild",
        0x6f5269d0,
        "NeutralBuild",
        "e8",
    ),
    (
        0x6f4e92f4,
        0x6f4e92d0,
        "Sacrifice344",
        0x6f568130,
        "Train344",
        "e8",
    ),
    (
        0x6f4ff945,
        0x6f4ff8e0,
        "Sacrifice340",
        0x6f5871d0,
        "Train340",
        "e8",
    ),
    (
        0x6f4146e4,
        0x6f4146b0,
        "Harvest×3",
        0x6f414620,
        "Harvest 长",
        "e9",
    ),
];

/// callee census（R607 面七·新登记面）：70 体 E8 直调 213 站→188
/// distinct 目标＝docs/evidence 全文既档命中 100＋新登记面 88（域窗
/// 按需）。
pub const CALLEE_DISTINCT: usize = 188;
/// callee distinct 中 docs/evidence 既档命中数。
pub const CALLEE_DOCS_HIT: usize = 100;
/// callee distinct 新登记面数（188−100）。
pub const CALLEE_NEW: usize = 88;

/// GS check 体 FUN_6f771125（=[`super::hotkey_clear::FN_GS_CHECK`] 同址
/// join）×5 站/3 体 {0x6f62f900 Militia／0x6f6cf3a0 MetaDB344／
/// 0x6f6d0ec0 MetaDB340}；行＝(站 VA·宿主体)。
pub const GS_CHECK_SITES: &[(u32, u32)] = &[
    (0x6f62f9bc, 0x6f62f900),
    (0x6f6cf432, 0x6f6cf3a0),
    (0x6f6cf45b, 0x6f6cf3a0),
    (0x6f6d0f5c, 0x6f6d0ec0),
    (0x6f6d0f90, 0x6f6d0ec0),
];

/// Storm thunk 引用形：0x6f1205ce×6 体／0x6f1205d4×1 体（E-0221 域
/// join；即 [`STORM_ANCHORS`] 成员）。
pub const STORM_THUNK_5CE_BODIES: usize = 6;
/// 0x6f1205d4 引用体数。
pub const STORM_THUNK_5D4_BODIES: usize = 1;

// ─────────────────────────
// BuffID[] getter own-body（R607 面五·R601③兑现＝0x6f3f6c10 全 SEQ）
// ─────────────────────────

/// BuffID[] 级位取值体（0x6f3f6c10；e0310:46/414「BuffID[] (0x6f3f6c10)
/// level_rec+0x4c/+0x50」＋e0310:703 波核 a12 参站既档 join）。
pub const FN_BUFF_ID_GET: u32 = 0x6f3f_6c10;
/// getter own-body extent `[0x6f3f6c10,0x6f3f6c65)`（85B/37 条·
/// `ret+cc(11)`）。
pub const BUFF_ID_GET_EXT: (u32, u32) = (0x6f3f_6c10, 0x6f3f_6c65);
/// getter 体字节数/指令数。
pub const BUFF_ID_GET_FACTS: (usize, usize) = (85, 37);
/// getter 体 boundary。
pub const BUFF_ID_GET_BOUNDARY: &str = "ret+cc(11)";
/// getter 体字节 sha256。
pub const BUFF_ID_GET_SHA: &str =
    "24a591de951033ecc2523133750db2d3fd0fd8af0786d22feb08150559580ec8";
/// getter 帧形站：edi=[ebp+8] 级位参（`mov edi,[ebp+8]`）。
pub const GETTER_LEVEL_ARG_SITE: u32 = 0x6f3f_6c15;
/// getter signed 门：`test edi,edi`＋`js 0x6f3f6c5d`（级位<0→出 0 路）。
pub const GETTER_SIGNED_GATE_SITE: u32 = 0x6f3f_6c1c;
/// getter 惰建缓存门：`cmp [esi+0x54],0`＋`jne 0x6f3f6c31`（+0x54 空→
/// 查建）。
pub const GETTER_CACHE_GATE_SITE: u32 = 0x6f3f_6c1e;
/// getter 查建站：`mov ecx,[esi+0x34]; xor edx,edx; call 0x6f68edf0`＝
/// CAbilityDefData* 惰建/查取（=[`super::super::game_hud::
/// cmdbar_emit_chain::ABILITY_DEF_LOOKUP_VA`] 同址 join）→回写 [esi+0x54]
/// （站 0x6f3f6c2e）。
pub const GETTER_LOOKUP_SITE: u32 = 0x6f3f_6c29;
/// getter 出 0 汇合点（`xor eax,eax; ret 8`）。
pub const GETTER_ZERO_EXIT: u32 = 0x6f3f_6c5d;
/// Aura +0x344 对称体 0x6f3f6ae0（11B/4 `push 0; push [ecx+0x50];
/// call 0x6f3f6c10; ret`·×15 类＝R601 C5 既档 join）。
pub const FN_AURA_SYM_RELEASE: u32 = 0x6f3f_6ae0;

/// getter 表域锚（级位行 stride 0x68；[行+0x4c]=BuffID[] 界·[行+0x50]=
/// BuffID[] 数组基——e0310 level_rec+0x4c/+0x50 join）。
pub const GETTER_ROW_STRIDE: u32 = 0x68;
/// BuffID[] 数组域锚。
pub const GETTER_ROW_LEN_OFF: u32 = 0x4c;
/// BuffID[] 数组基域锚。
pub const GETTER_ROW_IDS_OFF: u32 = 0x50;

/// getter 宿主供给形状（0x6f3f6c10 段级承载：`None`＝[this+0x54] 缓存
/// 空∧查建空；其余域按 PIN SEQ 原偏移承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuffIdFetch<'a> {
    /// [表+0x2c] 非零门（0→出 0）。
    pub gate_2c: u32,
    /// [表+0x50] 级位行数界。
    pub rows_50: u32,
    /// [级位行+0x4c] BuffID[] 界（列数）。
    pub ids_len_4c: u32,
    /// [级位行+0x50] BuffID[] 数组（`ids[idx]`＝读数）。
    pub ids_50: &'a [u32],
}

/// BuffID[] 级位取值段级模型（0x6f3f6c10 逐句）：
/// 级位<0（signed 门）→0；表 `None`→0；[表+0x2c]==0→0；
/// `level ≥ [表+0x50]`→0；`idx ≥ [行+0x4c]`→0；否则 `ids[idx]`
/// （`mov eax,[eax+edx*4]`）。查建缓存链（+0x54 空→0x6f68edf0→回写）
/// 为宿主态，由 `table` 实参承载（`None` 即查建后仍空）。
pub fn buff_id_get(level: i32, idx: u32, table: Option<&BuffIdFetch<'_>>) -> u32 {
    if level < 0 {
        return 0;
    }
    let Some(t) = table else { return 0 };
    if t.gate_2c == 0 {
        return 0;
    }
    if (level as u32) >= t.rows_50 {
        return 0;
    }
    if idx >= t.ids_len_4c {
        return 0;
    }
    t.ids_50.get(idx as usize).copied().unwrap_or(0)
}

// ─────────────────────────
// Modal 族尾跳 thunk 销案（R607 面六＝R601② 兑现）
// ─────────────────────────

/// Modal 族 s340/s344 同目标尾跳 thunk（0x6f62f7b0）＝R555 S-CAL4 既档闭
/// （carry18 摘要「95B/31 条·sha 7c5323b9…0aa6」＝R607 机读全串逐位对拍
/// 零漂移＝引用即闭销案）。
pub const FN_MODAL_TAIL_THUNK: u32 = 0x6f62_f7b0;
/// thunk extent `[0x6f62f7b0,0x6f62f80f)`（95B/31 条·`ret+cc(1)`）。
pub const MODAL_TAIL_THUNK_EXT: (u32, u32) = (0x6f62_f7b0, 0x6f62_f80f);
/// thunk 体字节 sha256（R555 S-CAL4 join 全串）。
pub const MODAL_TAIL_THUNK_SHA: &str =
    "7c5323b9762f680cfa41b6bc73c766690b16b7657297fa8e7f39788d3b320aa6";
/// Modal 双体（0x6f610f40 +0x340×36 类／0x6f6111b0 +0x344×37 类）＝单条
/// `jmp 0x6f62f7b0`（R601 档面「同目标 5B 尾跳 0x62f7b0」显示短写＝勘正
/// 候选承档：机读真靶 0x6f62f7b0，原文不回改）。
pub const MODAL_PAIR: (u32, u32) = (0x6f61_0f40, 0x6f61_11b0);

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
