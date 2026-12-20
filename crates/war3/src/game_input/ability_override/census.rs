//! CAbility 派生类 +0x340/+0x344 覆写族 census 全谱表（E-0335 增补
//! OVR-CENSUS-EV R601＋OVR340-EV R607 消费，2026-12-20 BATTLE-OVR340-W；
//! 纯机械转录表，零行为）。
//!
//! # 证据链（OVR-CENSUS-EV·对局台账 R601＝9ae284a73；OVR340-EV·R607＝5c4ffdbb92）
//!
//! - 权威面＝`docs/evidence/e0335.md` 增补（OVR-CENSUS-EV）节＋增补
//!   （OVR340-EV）节；验收向量＝`evidence/summaries/e0335-overridecensus-ev.txt`
//!   （sha256 `63ad13e3…72b5`）＋`evidence/summaries/e0335-ovr340-ev.txt`
//!   （sha256 `c97981af…ddc2`）；模型来源＝在库探针
//!   `evidence/parsers/probe_e0335_overridecensus_ev.py`（26/26）＋
//!   `evidence/parsers/probe_e0335_ovr340_ev.py`（104/104）PIN 机械转录，
//!   期望值绝不取自本实现输出（消费窗零 REA job）。
//! - **census 全谱**（TD `.?AVCAbility*` 全族 493 → COL sig==0 严格校验 →
//!   strict vtable 491，slot0..5 全 .text 假阳剔除）：每表 slot208/209
//!   （+0x340/+0x344）读值三分型——五型既档体（EV3/EV4 逐位 join 零漂移：
//!   Spell 按 0x6f3ea1e0／放 0x6f3ea290、基 no-op 0x6f3ea1d0/0x6f3ea220、
//!   Aura 0x6f3e1640、InProgress 0x6f405140）／基表 210 槽复用形
//!   （0x6f0562e0×12+0x6f056300·Couple/Awaken 族转发）／真新体 134 种全
//!   walk。R601「Spell 族 10 列名『等』＝名单未穷尽」就此穷尽。
//! - **非平凡行 220**＝slot 值非五型既档体的 vtable 行（noncode 与真新体
//!   两族承载；两槽皆五型既档体的行不在表内）：`CENSUS_NONTRIVIAL` 逐行
//!   [vtable VA·RTTI 名·+0x340 槽值·+0x344 槽值] 原样转录——槽值含
//!   .rdata 数据假阳读数（ASCII 碎片如 CAbility 0x6d6d7553）与真代码 VA，
//!   不判读不清洗。
//! - **真新体 134 种**：`NEW_BODIES` 逐体 [体 VA·服务槽·宿主类数·宿主名]
//!   ——宿主名承探针 PIN 截断形（**前 3 个**；`owners_count` 为真值，
//!   全表和恰 350＝R601 C4「新体 350 行闭合」）；69 长体（≥65B）全
//!   attribution 见 `LONG_OWNERS`（ovr340 探针 attrib，无截断）。
//! - **69 长体 own-body PIN**（R607 面一，R601 committed PIN 直读 join
//!   69/69 零漂移）：`LONG_BODIES` 逐体 extent/字节数/指令数/boundary/
//!   sha256。10,903B/3,789 条；同构族 8 组 22 体（地址归一 SEQ 同构·
//!   值源/桩目标互异）归并见父模块 [`super::OVR340_ISO_GROUPS`]。
//! - **勘误候选承档**（原文不回改·归属窗复核＝R601/R607 档面既记）：
//!   R601 L206「NeutralRegenLife 0x6fa8b164」＝机读 .rdata 零区占位非代码
//!   （head8 全零）＝该类 +0x340 槽值指向 .rdata 占位非覆写函数体＝
//!   noncode340 分型（noncode340 恰 36 行同族）；CAbilityHarvest
//!   s344=0x47776f4c（ASCII 'LogG'）＝表边界假阳（「表长＝下一 vtable
//!   距离」估计在子对象边界越界读相邻数据）。本表槽值原样承载该两读数，
//!   分型事实以 `S340_NONCODE`/`S344_NONCODE` 计数承载。
//!
//! # 边界（未证不实现）
//!
//! - spell/base/aura/inprog 分型的 221/55/6/3（+0x340）与 217/56（+0x344）
//!   类全名单＝探针 PIN 侧 VA roster（vtable 地址无类名，不建模）；本表
//!   只承载计数与名级行（非平凡 220＋新体 134）。
//! - 短体（≤64B）65 种 own-body 逐句＝R601 已 SEQ 落档（探针 body_walks），
//!   本窗不落逐句（模型只落族谱与段级叙事——四大体逐句深面沿留另窗）。

/// 覆写体服务的槽位（census 探针 `slot` 字段原值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OvrSlot {
    /// 同一体同时服务 +0x340 与 +0x344（双槽一体系）。
    Both,
    /// 仅 +0x340。
    S340,
    /// 仅 +0x344。
    S344,
}

impl OvrSlot {
    /// 探针 PIN 原词（机械对照用）。
    pub fn pin_word(self) -> &'static str {
        match self {
            OvrSlot::Both => "both",
            OvrSlot::S340 => "340",
            OvrSlot::S344 => "344",
        }
    }
}

/// census 非平凡行（vtable VA·RTTI 类名·+0x340/+0x344 槽值原样）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CensusRow {
    /// strict vtable 表 VA（.rdata）。
    pub vtable: u32,
    /// RTTI 类名（`.?AVCAbility*@@` 原样）。
    pub class: &'static str,
    /// slot208（+0x340）槽值原样（代码 VA 或 .rdata 数据假阳读数）。
    pub s340: u32,
    /// slot209（+0x344）槽值原样。
    pub s344: u32,
}

/// 真新体一行（census 探针 walk；宿主名承 PIN 截断形——前 3 个，
/// `owner_count` 为真值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewBody {
    /// 新体体 VA（.text）。
    pub body: u32,
    /// 服务槽位。
    pub slot: OvrSlot,
    /// 宿主类数（真值；全表和恰 350）。
    pub owner_count: usize,
    /// 宿主 RTTI 名（PIN 截断形：前 3 个；count≤3 时即全名单）。
    pub owner_names: &'static [&'static str],
}

/// 长体 own-body PIN 行（R607 面一；R601 committed PIN 直读 join）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongBodyPin {
    /// 体起点 VA（含）。
    pub start: u32,
    /// 体终点 VA（不含）。
    pub end: u32,
    /// 字节数。
    pub bytes: usize,
    /// 指令数。
    pub insns: usize,
    /// boundary 形（`ret+cc(n)`／`jmp+cc(n)`／`seamless`）。
    pub boundary: &'static str,
    /// 体字节 sha256（R601/R607 双窗 join 基）。
    pub sha: &'static str,
}

/// 长体类归属行（ovr340 探针 attrib；无截断全名单——82 行闭合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyOwners {
    /// 体 VA。
    pub body: u32,
    /// +0x340 槽宿主 RTTI 名全名单。
    pub s340: &'static [&'static str],
    /// +0x344 槽宿主 RTTI 名全名单。
    pub s344: &'static [&'static str],
}

// ─────────────────────────
// census 分型计数（探针 PIN census 字段机械值）
// ─────────────────────────

/// strict vtable 总行数（TD 全族 493 经 COL sig==0 严格校验＋slot0..5 假阳
/// 剔除后）。
pub const CENSUS_VTABLE_STRICT: usize = 491;
/// +0x340 槽值＝Spell 按体（0x6f3ea1e0）的类数。
pub const S340_SPELL: usize = 221;
/// +0x340 槽值＝基 no-op（0x6f3ea1d0）的类数。
pub const S340_BASE: usize = 55;
/// +0x340 槽值＝Aura 体（0x6f3e1640）的类数。
pub const S340_AURA: usize = 6;
/// +0x340 槽值＝InProgress 体（0x6f405140）的类数。
pub const S340_INPROG: usize = 3;
/// +0x340 槽值非代码（.rdata 占位/ASCII 碎片）的类数。
pub const S340_NONCODE: usize = 36;
/// +0x340 槽值＝真新体的类数（491−221−55−6−3−36）。
pub const S340_NEW_BODY: usize = 170;
/// +0x344 槽值＝Spell 放体（0x6f3ea290）的类数。
pub const S344_SPELL: usize = 217;
/// +0x344 槽值＝基裸 ret（0x6f3ea220）的类数。
pub const S344_BASE: usize = 56;
/// +0x344 槽值非代码的类数。
pub const S344_NONCODE: usize = 38;
/// +0x344 槽值＝真新体的类数（491−217−56−38）。
pub const S344_NEW_BODY: usize = 180;
/// 非平凡行数（至少一槽非五型既档体；两槽皆五型的行不在内）。
pub const NONTRIVIAL_ROWS: usize = 220;
/// 真新体种数（短体 65＋长体 69）。
pub const NEW_BODY_KINDS: usize = 134;
/// 短体种数（≤64B；R601 已全 SEQ 逐句落档）。
pub const NEW_BODY_SHORT: usize = 65;
/// 长体种数（≥65B；R607 面 one-body 全 SEQ 落档）。
pub const NEW_BODY_LONG: usize = 69;
/// 新体宿主行总数（owner rows；长体 82＋短体 268）。
pub const OWNER_ROWS: usize = 350;
/// 短体宿主行数。
pub const OWNER_ROWS_SHORT: usize = 268;
/// 长体宿主行数（=s340 48＋s344 34）。
pub const OWNER_ROWS_LONG: usize = 82;
/// 长体 +0x340 宿主行数。
pub const OWNER_ROWS_LONG_S340: usize = 48;
/// 长体 +0x344 宿主行数。
pub const OWNER_ROWS_LONG_S344: usize = 34;

// ─────────────────────────
// census 非平凡行 220（vtable VA 升序；探针 census.nontrivial 逐行转录）
// ─────────────────────────

/// census 非平凡行全表（220 行；行序＝探针 PIN 原序）。
pub const CENSUS_NONTRIVIAL: &[CensusRow] = &[
    CensusRow {
        vtable: 0x6f9957ec,
        class: ".?AVCAbility@@",
        s340: 0x6d6d7553,
        s344: 0x6e696e6f,
    },
    CensusRow {
        vtable: 0x6f995fa8,
        class: ".?AVCAbilityInterfaced@@",
        s340: 0x6f3e9910,
        s344: 0x6f021ca0,
    },
    CensusRow {
        vtable: 0x6f9965d0,
        class: ".?AVCAbilityAcolyteHarvest@@",
        s340: 0x74747542,
        s344: 0x736e6f,
    },
    CensusRow {
        vtable: 0x6f996950,
        class: ".?AVCAbilityAlarm@@",
        s340: 0x6f410f10,
        s344: 0x6f402020,
    },
    CensusRow {
        vtable: 0x6f997030,
        class: ".?AVCAbilityAura@@",
        s340: 0x6f3e1640,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f998998,
        class: ".?AVCAbilityPersistentBonus@@",
        s340: 0x6f53f000,
        s344: 0x6f0385c0,
    },
    CensusRow {
        vtable: 0x6f998cbc,
        class: ".?AVCAbilityRegenBase@@",
        s340: 0x6f0218c0,
        s344: 0x6f3d5c90,
    },
    CensusRow {
        vtable: 0x6f998ffc,
        class: ".?AVCAbilityRegenLife@@",
        s340: 0x6fa8a904,
        s344: 0x6f0218c0,
    },
    CensusRow {
        vtable: 0x6f999340,
        class: ".?AVCAbilityRegenMana@@",
        s340: 0x6f3f3310,
        s344: 0x6f3e9090,
    },
    CensusRow {
        vtable: 0x6f99a124,
        class: ".?AVCAbilityAuraRegenLife@@",
        s340: 0x6f3e1720,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f99a48c,
        class: ".?AVCAbilityAuraRegenMana@@",
        s340: 0x6f3e17a0,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f99a7f4,
        class: ".?AVCAbilityAuraBlightRegen@@",
        s340: 0x6f3e1690,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f99ab5c,
        class: ".?AVCAbilityNeutralRegenLife@@",
        s340: 0x6fa8b164,
        s344: 0x6f3f2730,
    },
    CensusRow {
        vtable: 0x6f99aeb0,
        class: ".?AVCAbilityNeutralRegenMana@@",
        s340: 0x6f3f2640,
        s344: 0x6f3e8af0,
    },
    CensusRow {
        vtable: 0x6f99b200,
        class: ".?AVCAbilityNeutralRegen@@",
        s340: 0x6f021ca0,
        s344: 0x6f021ae0,
    },
    CensusRow {
        vtable: 0x6f99b508,
        class: ".?AVCAbilityBlightGrowth@@",
        s340: 0x6f410b70,
        s344: 0x6f401b30,
    },
    CensusRow {
        vtable: 0x6f99bc50,
        class: ".?AVCAbilityBlightRegen@@",
        s340: 0x65676552,
        s344: 0x66694c6e,
    },
    CensusRow {
        vtable: 0x6f99c020,
        class: ".?AVCAbilityModalSpell@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f99c468,
        class: ".?AVCAbilityAutoTargetSpell@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f99c908,
        class: ".?AVCAbilityBaseBuild@@",
        s340: 0x64,
        s344: 0x6f726548,
    },
    CensusRow {
        vtable: 0x6f99ce64,
        class: ".?AVCAbilityInProgress@@",
        s340: 0x6f405140,
        s344: 0x6f3fd4d0,
    },
    CensusRow {
        vtable: 0x6f99d1c8,
        class: ".?AVCAbilityBuildInProgress@@",
        s340: 0x6f405140,
        s344: 0x6f3fd4d0,
    },
    CensusRow {
        vtable: 0x6f99d580,
        class: ".?AVCAbilityHarvestBase@@",
        s340: 0x6f414620,
        s344: 0x6fa8bc1c,
    },
    CensusRow {
        vtable: 0x6f99d8d8,
        class: ".?AVCAbilityHarvestReturn@@",
        s340: 0x6f4146b0,
        s344: 0x6fa8bd34,
    },
    CensusRow {
        vtable: 0x6f99dc30,
        class: ".?AVCAbilityHarvestLumber@@",
        s340: 0x6f4146b0,
        s344: 0x6fa8be50,
    },
    CensusRow {
        vtable: 0x6f99df88,
        class: ".?AVCAbilityHarvest@@",
        s340: 0x6f4146b0,
        s344: 0x47776f4c,
    },
    CensusRow {
        vtable: 0x6f99ed48,
        class: ".?AVCAbilityNeutral@@",
        s340: 0x6f038ba0,
        s344: 0x6f3e9910,
    },
    CensusRow {
        vtable: 0x6f99f058,
        class: ".?AVCAbilityAllied@@",
        s340: 0x6f038ba0,
        s344: 0x6f3e9910,
    },
    CensusRow {
        vtable: 0x6f9a48f8,
        class: ".?AVCAbilityWarp@@",
        s340: 0x6f4109a0,
        s344: 0x6f401900,
    },
    CensusRow {
        vtable: 0x6f9a4c00,
        class: ".?AVCAbilityRepair@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9a508c,
        class: ".?AVCAbilityRenew@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9a5518,
        class: ".?AVCAbilityRestoration@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9a84f8,
        class: ".?AVCAbilityOnFire@@",
        s340: 0x6f0385c0,
        s344: 0x6f3db730,
    },
    CensusRow {
        vtable: 0x6f9a8818,
        class: ".?AVCAbilityOnFireHuman@@",
        s340: 0x6f0385c0,
        s344: 0x6f3db730,
    },
    CensusRow {
        vtable: 0x6f9a8b38,
        class: ".?AVCAbilityOnFireOrc@@",
        s340: 0x6f0385c0,
        s344: 0x6f3db730,
    },
    CensusRow {
        vtable: 0x6f9a8e58,
        class: ".?AVCAbilityOnFireNightElf@@",
        s340: 0x6f0385c0,
        s344: 0x6f3db730,
    },
    CensusRow {
        vtable: 0x6f9a9178,
        class: ".?AVCAbilityOnFireUndead@@",
        s340: 0x63,
        s344: 0x69624143,
    },
    CensusRow {
        vtable: 0x6f9a95e4,
        class: ".?AVCAbilityQueue@@",
        s340: 0x6f415210,
        s344: 0x6f4177b0,
    },
    CensusRow {
        vtable: 0x6f9a99d8,
        class: ".?AVCAbilityRally@@",
        s340: 0x69624143,
        s344: 0x7974696c,
    },
    CensusRow {
        vtable: 0x6f9a9d68,
        class: ".?AVCAbilityBuildQueue@@",
        s340: 0x69624143,
        s344: 0x7974696c,
    },
    CensusRow {
        vtable: 0x6f9aa0f0,
        class: ".?AVCAbilityResearch@@",
        s340: 0x0,
        s344: 0x6fa8fb14,
    },
    CensusRow {
        vtable: 0x6f9aa448,
        class: ".?AVCAbilityRevive@@",
        s340: 0x6f3e0540,
        s344: 0x6fa8fc20,
    },
    CensusRow {
        vtable: 0x6f9aa7a0,
        class: ".?AVCAbilityAwaken@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9aaad0,
        class: ".?AVCAbilityRoot@@",
        s340: 0x6f3ea1d0,
        s344: 0x6f3ea230,
    },
    CensusRow {
        vtable: 0x6f9aae2c,
        class: ".?AVCAbilityTreeOfLife@@",
        s340: 0x6fa8ff50,
        s344: 0x6f3f18c0,
    },
    CensusRow {
        vtable: 0x6f9ab180,
        class: ".?AVCAbilityBaseSell@@",
        s340: 0x6fa90064,
        s344: 0x6f3f2f20,
    },
    CensusRow {
        vtable: 0x6f9ab4d4,
        class: ".?AVCAbilitySellUnit@@",
        s340: 0x6f3fc400,
        s344: 0x6f41bcc0,
    },
    CensusRow {
        vtable: 0x6f9ab830,
        class: ".?AVCAbilitySellUnitDynamic@@",
        s340: 0x6f3fc400,
        s344: 0x6f41bcc0,
    },
    CensusRow {
        vtable: 0x6f9abb8c,
        class: ".?AVCAbilitySellItem@@",
        s340: 0x6f3f6840,
        s344: 0x6fa903a8,
    },
    CensusRow {
        vtable: 0x6f9abee4,
        class: ".?AVCAbilitySellItemDynamic@@",
        s340: 0x6f3f6840,
        s344: 0x6fa904c0,
    },
    CensusRow {
        vtable: 0x6f9ac23c,
        class: ".?AVCAbilityMakeItem@@",
        s340: 0x6f3f67c0,
        s344: 0x6fa905c8,
    },
    CensusRow {
        vtable: 0x6f9ac594,
        class: ".?AVCAbilityPurchaseItem@@",
        s340: 0x6d657449,
        s344: 0x0,
    },
    CensusRow {
        vtable: 0x6f9addbc,
        class: ".?AVCAbilityAttack@@",
        s340: 0x72617547,
        s344: 0x74655264,
    },
    CensusRow {
        vtable: 0x6f9ae190,
        class: ".?AVCAbilityMorph@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9b0b24,
        class: ".?AVCAbilityRangerArrow@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9b333c,
        class: ".?AVCAbilityChemicalRage@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9b5580,
        class: ".?AVCAbilityCargoHold@@",
        s340: 0x6f0218c0,
        s344: 0x6f496c90,
    },
    CensusRow {
        vtable: 0x6f9b7fa8,
        class: ".?AVCAbilityAuraBrilliance@@",
        s340: 0x6f4a19b0,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9b87ac,
        class: ".?AVCAbilityAuraCommand@@",
        s340: 0x6f4a1a00,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9b8e9c,
        class: ".?AVCAbilityAuraKotoBeast@@",
        s340: 0x6f4a1a80,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9b958c,
        class: ".?AVCAbilityAuraTrueshot@@",
        s340: 0x6f4a1b70,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9ba104,
        class: ".?AVCAbilityAuraDevotion@@",
        s340: 0x6f3e1640,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9ba820,
        class: ".?AVCAbilityAuraEndurance@@",
        s340: 0x6f3e1640,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9baf10,
        class: ".?AVCAbilityAuraSlow@@",
        s340: 0x6f3e1640,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9bb9cc,
        class: ".?AVCAbilityAuraPlague@@",
        s340: 0x6f4a1b00,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9bc0f4,
        class: ".?AVCAbilityAuraThorns@@",
        s340: 0x6f3e1640,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9bc80c,
        class: ".?AVCAbilityAuraUnholy@@",
        s340: 0x6f3e1640,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9bcf18,
        class: ".?AVCAbilityAuraVampiric@@",
        s340: 0x6f4a1bf0,
        s344: 0x6f3f6ae0,
    },
    CensusRow {
        vtable: 0x6f9bd6b4,
        class: ".?AVCAbilityBloodlust@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9bdeb8,
        class: ".?AVCAbilityFrenzy@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9bfccc,
        class: ".?AVCAbilityBarkskin@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9c0d44,
        class: ".?AVCAbilityBearForm@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9c1934,
        class: ".?AVCAbilityFlamingArrows@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9c25a0,
        class: ".?AVCAbilityBlackArrow@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9c2ed0,
        class: ".?AVCAbilityGoldMineBase@@",
        s340: 0x6f038610,
        s344: 0x6f0390d0,
    },
    CensusRow {
        vtable: 0x6f9c3250,
        class: ".?AVCAbilityPossessedGoldMine@@",
        s340: 0x6f038bb0,
        s344: 0x6f038ba0,
    },
    CensusRow {
        vtable: 0x6f9c3564,
        class: ".?AVCAbilityBlightedGoldMine@@",
        s340: 0x7974696c,
        s344: 0x67696c42,
    },
    CensusRow {
        vtable: 0x6f9c74ac,
        class: ".?AVCAbilityBunker@@",
        s340: 0x6f4b1080,
        s344: 0x6f4a95e0,
    },
    CensusRow {
        vtable: 0x6f9c802c,
        class: ".?AVCAbilityBurrow@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9c847c,
        class: ".?AVCAbilitySubmerge@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9c93bc,
        class: ".?AVCAbilityChaosBase@@",
        s340: 0x6f3e9910,
        s344: 0x6f4cc8b0,
    },
    CensusRow {
        vtable: 0x6f9c96c8,
        class: ".?AVCAbilityChaos@@",
        s340: 0x6f3e9910,
        s344: 0x6f4cc8b0,
    },
    CensusRow {
        vtable: 0x6f9c99d4,
        class: ".?AVCAbilityChaosCargoLoad@@",
        s340: 0x6f4a5190,
        s344: 0x6fa985e8,
    },
    CensusRow {
        vtable: 0x6f9ce1ec,
        class: ".?AVCAbilityColdArrows@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9ce764,
        class: ".?AVCAbilityCouple@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9cea94,
        class: ".?AVCAbilityCoupleArcher@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9cedc4,
        class: ".?AVCAbilityCoupleHippogryph@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9d0f20,
        class: ".?AVCAbilityRavenForm@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9d1370,
        class: ".?AVCAbilityStoneForm@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9d17c0,
        class: ".?AVCAbilityAvengerForm@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9d24e4,
        class: ".?AVCAbilityItemReincarnation@@",
        s340: 0x69624143,
        s344: 0x7974696c,
    },
    CensusRow {
        vtable: 0x6f9d2854,
        class: ".?AVCAbilityRescuable@@",
        s340: 0x6f3e9910,
        s344: 0x6f410d80,
    },
    CensusRow {
        vtable: 0x6f9d3754,
        class: ".?AVCAbilityReplenish@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9d3be8,
        class: ".?AVCAbilityReplenishLife@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9d407c,
        class: ".?AVCAbilityReplenishMana@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9d58d8,
        class: ".?AVCAbilityReturn@@",
        s340: 0x6f3db830,
        s344: 0x6f038bb0,
    },
    CensusRow {
        vtable: 0x6f9d76c4,
        class: ".?AVCAbilityTrain@@",
        s340: 0x6f5871d0,
        s344: 0x6f568130,
    },
    CensusRow {
        vtable: 0x6f9d7a24,
        class: ".?AVCAbilitySacrifice@@",
        s340: 0x6f4ff8e0,
        s344: 0x6f4e92d0,
    },
    CensusRow {
        vtable: 0x6f9d81dc,
        class: ".?AVCAbilitySacrificeInProgress@@",
        s340: 0x69624143,
        s344: 0x7974696c,
    },
    CensusRow {
        vtable: 0x6f9d9630,
        class: ".?AVCAbilitySelfDestruct@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9d9fd8,
        class: ".?AVCAbilityDeathDamageAoe@@",
        s340: 0x6e6f,
        s344: 0x69624143,
    },
    CensusRow {
        vtable: 0x6f9da944,
        class: ".?AVCAbilityShadowMeld@@",
        s340: 0x6f4ed4a0,
        s344: 0x6f3ea220,
    },
    CensusRow {
        vtable: 0x6f9daca0,
        class: ".?AVCAbilityHide@@",
        s340: 0x6f4ed410,
        s344: 0x6f3ea220,
    },
    CensusRow {
        vtable: 0x6f9de204,
        class: ".?AVCAbilitySleepAlways@@",
        s340: 0x6f4f9980,
        s344: 0x6f0385c0,
    },
    CensusRow {
        vtable: 0x6f9de528,
        class: ".?AVCAbilityCreepSleep@@",
        s340: 0x7974696c,
        s344: 0x65656c53,
    },
    CensusRow {
        vtable: 0x6f9dec4c,
        class: ".?AVCAbilitySlow@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9df0f0,
        class: ".?AVCAbilitySoulTrapped@@",
        s340: 0x6f3e9910,
        s344: 0x6f410d80,
    },
    CensusRow {
        vtable: 0x6f9e1844,
        class: ".?AVCAbilitySpellSteal@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9e1ddc,
        class: ".?AVCAbilitySphere@@",
        s340: 0x6f0218c0,
        s344: 0x6f4e1a70,
    },
    CensusRow {
        vtable: 0x6f9e2568,
        class: ".?AVCAbilitySpiderAttack@@",
        s340: 0x6f4ec510,
        s344: 0x6f4e8a00,
    },
    CensusRow {
        vtable: 0x6f9e28b4,
        class: ".?AVCAbilitySpiked@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9e2be4,
        class: ".?AVCAbilityReinforce@@",
        s340: 0x6faa043c,
        s344: 0x6f4f2cc0,
    },
    CensusRow {
        vtable: 0x6f9e37e4,
        class: ".?AVCAbilityRaiseDead@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9e3c78,
        class: ".?AVCAbilityCarrionScarabs@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9e4f74,
        class: ".?AVCAbilityVengeance@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9e579c,
        class: ".?AVCAbilityLeash@@",
        s340: 0x6e655666,
        s344: 0x6e616567,
    },
    CensusRow {
        vtable: 0x6f9e8270,
        class: ".?AVCAbilityHero@@",
        s340: 0x6f50a8b0,
        s344: 0x6f50cb90,
    },
    CensusRow {
        vtable: 0x6f9e95a4,
        class: ".?AVCAbilityNotifyDamage@@",
        s340: 0x6f056af0,
        s344: 0x6f513990,
    },
    CensusRow {
        vtable: 0x6f9ea160,
        class: ".?AVCAbilityBuild@@",
        s340: 0x6f526910,
        s344: 0x6f5266d0,
    },
    CensusRow {
        vtable: 0x6f9ea4c4,
        class: ".?AVCAbilityNeutralBuild@@",
        s340: 0x6f5269d0,
        s344: 0x6f5266e0,
    },
    CensusRow {
        vtable: 0x6f9ea828,
        class: ".?AVCAbilityHumanBuild@@",
        s340: 0x6f526920,
        s344: 0x6f5266d0,
    },
    CensusRow {
        vtable: 0x6f9eab8c,
        class: ".?AVCAbilityOrcBuild@@",
        s340: 0x6f5269d0,
        s344: 0x6f5266e0,
    },
    CensusRow {
        vtable: 0x6f9eaef0,
        class: ".?AVCAbilityNightElfBuild@@",
        s340: 0x6f526a70,
        s344: 0x6f526740,
    },
    CensusRow {
        vtable: 0x6f9eb254,
        class: ".?AVCAbilityUndeadBuild@@",
        s340: 0x6f526be0,
        s344: 0x6f526790,
    },
    CensusRow {
        vtable: 0x6f9eb5b8,
        class: ".?AVCAbilityNagaBuild@@",
        s340: 0x6f5269d0,
        s344: 0x6f5266e0,
    },
    CensusRow {
        vtable: 0x6f9ebf30,
        class: ".?AVCAbilityAutoDispelMagic@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9eef0c,
        class: ".?AVCAbilityAttackBonus@@",
        s340: 0x6f056af0,
        s344: 0x6f543a40,
    },
    CensusRow {
        vtable: 0x6f9ef244,
        class: ".?AVCAbilityAttackSpeedBonus@@",
        s340: 0x6f543cf0,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9ef578,
        class: ".?AVCAbilityDefenseBonus@@",
        s340: 0x6f513950,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9ef8ac,
        class: ".?AVCAbilityAttributeBonus@@",
        s340: 0x6f4082a0,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9f1040,
        class: ".?AVCAbilitySightBonus@@",
        s340: 0x6f513950,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9f1374,
        class: ".?AVCAbilityMaxLifeBonus@@",
        s340: 0x6f513950,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9f16a8,
        class: ".?AVCAbilityMaxManaBonus@@",
        s340: 0x6f544270,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9f19dc,
        class: ".?AVCAbilityMoveSpeedBonus@@",
        s340: 0x6faa539c,
        s344: 0x6f536660,
    },
    CensusRow {
        vtable: 0x6f9f1d40,
        class: ".?AVCAbilityItemRegenMana@@",
        s340: 0x6f5369a0,
        s344: 0x6f52e750,
    },
    CensusRow {
        vtable: 0x6f9f4da8,
        class: ".?AVCAbilityFlag@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9f50d8,
        class: ".?AVCAbilityFlagHuman@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9f5408,
        class: ".?AVCAbilityFlagOrc@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9f5738,
        class: ".?AVCAbilityFlagUndead@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9f5a68,
        class: ".?AVCAbilityFlagNightElf@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6f9f5d98,
        class: ".?AVCAbilityVampireBonus@@",
        s340: 0x6f408360,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6f9f6d00,
        class: ".?AVCAbilityItemSpellReduction@@",
        s340: 0x6f056af0,
        s344: 0x6f408360,
    },
    CensusRow {
        vtable: 0x6f9f7870,
        class: ".?AVCAbilityEntangle@@",
        s340: 0x6f49e5b0,
        s344: 0x6f49e850,
    },
    CensusRow {
        vtable: 0x6f9f7b8c,
        class: ".?AVCAbilityEntangledGoldMine@@",
        s340: 0x6f038bb0,
        s344: 0x6f038ba0,
    },
    CensusRow {
        vtable: 0x6f9f7ea0,
        class: ".?AVCAbilityEntangleCargo@@",
        s340: 0x7974696c,
        s344: 0x61746e45,
    },
    CensusRow {
        vtable: 0x6f9f828c,
        class: ".?AVCAbilityHeal@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9f8714,
        class: ".?AVCAbilityNeutralHeal@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6f9fab6c,
        class: ".?AVCAbilityInventory@@",
        s340: 0x7974696c,
        s344: 0x65766e49,
    },
    CensusRow {
        vtable: 0x6f9faef4,
        class: ".?AVCAbilityMount@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6f9fbea8,
        class: ".?AVCAbilityDamageBonusBase@@",
        s340: 0x6f521160,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fc1e4,
        class: ".?AVCAbilityDamageBonusBaseEx@@",
        s340: 0x6f521500,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fc520,
        class: ".?AVCAbilityFireDamageBonus@@",
        s340: 0x6f522dd0,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fc93c,
        class: ".?AVCAbilityFreezeDamageBonus@@",
        s340: 0x6f521880,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fcc78,
        class: ".?AVCAbilityFrostDamageBonus@@",
        s340: 0x6f521e60,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fcfb4,
        class: ".?AVCAbilityLightningDamageBonus@@",
        s340: 0x6f522ef0,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fd914,
        class: ".?AVCAbilityPoisonDamageBonus@@",
        s340: 0x6f522310,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9fec44,
        class: ".?AVCAbilityCorruptionDamageBonus@@",
        s340: 0x6f5227d0,
        s344: 0x6f056af0,
    },
    CensusRow {
        vtable: 0x6f9ff4cc,
        class: ".?AVCAbilitySpellEffectBonus@@",
        s340: 0x6f0218c0,
        s344: 0x6f523130,
    },
    CensusRow {
        vtable: 0x6f9ffffc,
        class: ".?AVCAbilityItemRaiseDead@@",
        s340: 0x6f52fdc0,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa011a4,
        class: ".?AVCAbilityTankTurret@@",
        s340: 0x6b6e6154,
        s344: 0x72727554,
    },
    CensusRow {
        vtable: 0x6fa01504,
        class: ".?AVCAbilityTarget@@",
        s340: 0x6f3db7b0,
        s344: 0x6f3dbbc0,
    },
    CensusRow {
        vtable: 0x6fa06d00,
        class: ".?AVCAbilityRoboGoblin@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6fa075e8,
        class: ".?AVCAbilityWander@@",
        s340: 0x6f038ba0,
        s344: 0x6f3e9910,
    },
    CensusRow {
        vtable: 0x6fa080b0,
        class: ".?AVCAbilityTornadoWander@@",
        s340: 0x6f038ba0,
        s344: 0x6f3e9910,
    },
    CensusRow {
        vtable: 0x6fa083c0,
        class: ".?AVCAbilityTornadoDamage@@",
        s340: 0x6f410d80,
        s344: 0x6f401d70,
    },
    CensusRow {
        vtable: 0x6fa08a38,
        class: ".?AVCAbilityTornadoSpin@@",
        s340: 0x6f4cd2f0,
        s344: 0x6f4c0db0,
    },
    CensusRow {
        vtable: 0x6fa0a330,
        class: ".?AVCAbilityTranquilityRegen@@",
        s340: 0x6faad508,
        s344: 0x6f576730,
    },
    CensusRow {
        vtable: 0x6fa0ab74,
        class: ".?AVCAbilityStarfallDrain@@",
        s340: 0x6f56d250,
        s344: 0x6f58e030,
    },
    CensusRow {
        vtable: 0x6fa0b374,
        class: ".?AVCAbilityMonsoonDrain@@",
        s340: 0x6f56d250,
        s344: 0x6f58e030,
    },
    CensusRow {
        vtable: 0x6fa12fdc,
        class: ".?AVCAbilityWispHarvest@@",
        s340: 0x6f414620,
        s344: 0x6fab05c4,
    },
    CensusRow {
        vtable: 0x6fa13334,
        class: ".?AVCAbilityCargo@@",
        s340: 0x6f038eb0,
        s344: 0x6f57e580,
    },
    CensusRow {
        vtable: 0x6fa16fdc,
        class: ".?AVCAbilityFrostBreath@@",
        s340: 0x6e6f6f4d,
        s344: 0x69616c47,
    },
    CensusRow {
        vtable: 0x6fa175f4,
        class: ".?AVCAbilityUpgradeInProgress@@",
        s340: 0x6f405140,
        s344: 0x6f3fd4d0,
    },
    CensusRow {
        vtable: 0x6fa17a34,
        class: ".?AVCAbilityUpgrade@@",
        s340: 0x7974696c,
        s344: 0x72677055,
    },
    CensusRow {
        vtable: 0x6fa18d88,
        class: ".?AVCAbilityDivineShield@@",
        s340: 0x6f3ea1e0,
        s344: 0x6f5b6c20,
    },
    CensusRow {
        vtable: 0x6fa1a40c,
        class: ".?AVCAbilityDefend@@",
        s340: 0x6f5b6c00,
        s344: 0x6f5b6c10,
    },
    CensusRow {
        vtable: 0x6fa1a76c,
        class: ".?AVCAbilityMagicDefense@@",
        s340: 0x6f5b6c00,
        s344: 0x6f5b6c10,
    },
    CensusRow {
        vtable: 0x6fa1bac4,
        class: ".?AVCAbilityDevourCargo@@",
        s340: 0x6fab37b4,
        s344: 0x6f5bdc30,
    },
    CensusRow {
        vtable: 0x6fa1ddec,
        class: ".?AVCAbilityWeb@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa26240,
        class: ".?AVCAbilityEtherealForm@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6fa26690,
        class: ".?AVCAbilityCorporealForm@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6fa27210,
        class: ".?AVCAbilityCurse@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa286f0,
        class: ".?AVCAbilityFaerieFire@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa2b944,
        class: ".?AVCAbilityDeathSpawn@@",
        s340: 0x6f3e9910,
        s344: 0x6f021ca0,
    },
    CensusRow {
        vtable: 0x6fa2bc50,
        class: ".?AVCAbilityDeathSpawnSpider@@",
        s340: 0x6f3e9910,
        s344: 0x6f021ca0,
    },
    CensusRow {
        vtable: 0x6fa2bf5c,
        class: ".?AVCAbilityDeathSpawnSpiderling@@",
        s340: 0x656e6972,
        s344: 0x44646552,
    },
    CensusRow {
        vtable: 0x6fa2c6e4,
        class: ".?AVCAbilityIncinerateArrow@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa2f3e8,
        class: ".?AVCAbilityFlamingAttack@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa316f4,
        class: ".?AVCAbilityFrostArmorAuto@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa32090,
        class: ".?AVCAbilityGoldMine@@",
        s340: 0x0,
        s344: 0x6faba98c,
    },
    CensusRow {
        vtable: 0x6fa323e8,
        class: ".?AVCAbilityGraveyard@@",
        s340: 0x6f021ca0,
        s344: 0x6f021ae0,
    },
    CensusRow {
        vtable: 0x6fa326f0,
        class: ".?AVCAbilityGraveyardCorpse@@",
        s340: 0x6f056af0,
        s344: 0x6f513c00,
    },
    CensusRow {
        vtable: 0x6fa34fd8,
        class: ".?AVCAbilityMove@@",
        s340: 0x69624143,
        s344: 0x7974696c,
    },
    CensusRow {
        vtable: 0x6fa365f0,
        class: ".?AVCAbilityImmolation@@",
        s340: 0x6f3ea1e0,
        s344: 0x6f610f50,
    },
    CensusRow {
        vtable: 0x6fa39390,
        class: ".?AVCAbilityInnerFire@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa39c8c,
        class: ".?AVCAbilityPermInvis@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6fa39fbc,
        class: ".?AVCAbilityGhost@@",
        s340: 0x6f0562e0,
        s344: 0x6f056300,
    },
    CensusRow {
        vtable: 0x6fa3a2ec,
        class: ".?AVCAbilityGhostVisible@@",
        s340: 0x6f410b70,
        s344: 0x6f401b30,
    },
    CensusRow {
        vtable: 0x6fa3aa34,
        class: ".?AVCAbilityItemPermInvis@@",
        s340: 0x7974696c,
        s344: 0x0,
    },
    CensusRow {
        vtable: 0x6fa3b248,
        class: ".?AVCAbilityInvulnerable@@",
        s340: 0x6c,
        s344: 0x69624143,
    },
    CensusRow {
        vtable: 0x6fa3b9f8,
        class: ".?AVCAbilityLandMine@@",
        s340: 0x6f021bb0,
        s344: 0x6f0562e0,
    },
    CensusRow {
        vtable: 0x6fa3bd2c,
        class: ".?AVCAbilityLightningAttack@@",
        s340: 0x6f62b470,
        s344: 0x6f622000,
    },
    CensusRow {
        vtable: 0x6fa3c5a8,
        class: ".?AVCAbilityLocust@@",
        s340: 0x6f056300,
        s344: 0x6f038eb0,
    },
    CensusRow {
        vtable: 0x6fa3e784,
        class: ".?AVCAbilityManaBattery@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa3f95c,
        class: ".?AVCAbilityManaFlare@@",
        s340: 0x6f3ea1e0,
        s344: 0x6f611010,
    },
    CensusRow {
        vtable: 0x6fa4069c,
        class: ".?AVCAbilityManaShield@@",
        s340: 0x6f3ea1e0,
        s344: 0x6f6110f0,
    },
    CensusRow {
        vtable: 0x6fa40e70,
        class: ".?AVCAbilityMeatCargo@@",
        s340: 0x6f615fc0,
        s344: 0x6f60f780,
    },
    CensusRow {
        vtable: 0x6fa415b8,
        class: ".?AVCAbilityMeatLoad@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa42264,
        class: ".?AVCAbilityMetamorphosis@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6fa426e0,
        class: ".?AVCAbilityCallToArms@@",
        s340: 0x6fabfab0,
        s344: 0x6f0218c0,
    },
    CensusRow {
        vtable: 0x6fa42a24,
        class: ".?AVCAbilityMilitia@@",
        s340: 0x6f62f900,
        s344: 0x6fabfc9c,
    },
    CensusRow {
        vtable: 0x6fa430ec,
        class: ".?AVCAbilityMilitiaConvert@@",
        s340: 0x736d,
        s344: 0x69624143,
    },
    CensusRow {
        vtable: 0x6fa44d58,
        class: ".?AVCAbilityNightVision@@",
        s340: 0x6f038ba0,
        s344: 0x6f3e9910,
    },
    CensusRow {
        vtable: 0x6fa45068,
        class: ".?AVCAbilityUltraVision@@",
        s340: 0x6f60b0f0,
        s344: 0x6fac0a48,
    },
    CensusRow {
        vtable: 0x6fa462fc,
        class: ".?AVCAbilityPoisonArrows@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa46790,
        class: ".?AVCAbilityParasite@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa47480,
        class: ".?AVCAbilityPhaseShift@@",
        s340: 0x6f610f40,
        s344: 0x6f6111b0,
    },
    CensusRow {
        vtable: 0x6fa487a4,
        class: ".?AVCAbilityPhoenix@@",
        s340: 0x6f52fdd0,
        s344: 0x6f52fde0,
    },
    CensusRow {
        vtable: 0x6fa52370,
        class: ".?AVCAbilityDB@@",
        s340: 0x6f6ce900,
        s344: 0x6f6d1c60,
    },
    CensusRow {
        vtable: 0x6fa524b8,
        class: ".?AVCAbilityMetaDB@@",
        s340: 0x6f6d0ec0,
        s344: 0x6f6cf3a0,
    },
];

// ─────────────────────────
// 真新体 134 种（census 探针 walk；宿主名承 PIN 截断形——前 3 个）
// ─────────────────────────

/// 真新体全表（134 行；体 VA 升序＝探针 PIN 原序）。
pub const NEW_BODIES: &[NewBody] = &[
    NewBody {
        body: 0x6f0218c0,
        slot: OvrSlot::Both,
        owner_count: 6,
        owner_names: &[
            ".?AVCAbilityRegenBase@@",
            ".?AVCAbilityRegenLife@@",
            ".?AVCAbilityCargoHold@@",
        ],
    },
    NewBody {
        body: 0x6f021ae0,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilityNeutralRegen@@", ".?AVCAbilityGraveyard@@"],
    },
    NewBody {
        body: 0x6f021bb0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityLandMine@@"],
    },
    NewBody {
        body: 0x6f021ca0,
        slot: OvrSlot::Both,
        owner_count: 5,
        owner_names: &[
            ".?AVCAbilityInterfaced@@",
            ".?AVCAbilityNeutralRegen@@",
            ".?AVCAbilityDeathSpawn@@",
        ],
    },
    NewBody {
        body: 0x6f0385c0,
        slot: OvrSlot::Both,
        owner_count: 6,
        owner_names: &[
            ".?AVCAbilityPersistentBonus@@",
            ".?AVCAbilityOnFire@@",
            ".?AVCAbilityOnFireHuman@@",
        ],
    },
    NewBody {
        body: 0x6f038610,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityGoldMineBase@@"],
    },
    NewBody {
        body: 0x6f038ba0,
        slot: OvrSlot::Both,
        owner_count: 7,
        owner_names: &[
            ".?AVCAbilityNeutral@@",
            ".?AVCAbilityAllied@@",
            ".?AVCAbilityPossessedGoldMine@@",
        ],
    },
    NewBody {
        body: 0x6f038bb0,
        slot: OvrSlot::Both,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityPossessedGoldMine@@",
            ".?AVCAbilityReturn@@",
            ".?AVCAbilityEntangledGoldMine@@",
        ],
    },
    NewBody {
        body: 0x6f038eb0,
        slot: OvrSlot::Both,
        owner_count: 2,
        owner_names: &[".?AVCAbilityCargo@@", ".?AVCAbilityLocust@@"],
    },
    NewBody {
        body: 0x6f0390d0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityGoldMineBase@@"],
    },
    NewBody {
        body: 0x6f0562e0,
        slot: OvrSlot::Both,
        owner_count: 20,
        owner_names: &[
            ".?AVCAbilityAwaken@@",
            ".?AVCAbilityCouple@@",
            ".?AVCAbilityCoupleArcher@@",
        ],
    },
    NewBody {
        body: 0x6f056300,
        slot: OvrSlot::Both,
        owner_count: 13,
        owner_names: &[
            ".?AVCAbilityAwaken@@",
            ".?AVCAbilityCouple@@",
            ".?AVCAbilityCoupleArcher@@",
        ],
    },
    NewBody {
        body: 0x6f056af0,
        slot: OvrSlot::Both,
        owner_count: 12,
        owner_names: &[
            ".?AVCAbilityNotifyDamage@@",
            ".?AVCAbilityAttackBonus@@",
            ".?AVCAbilityItemSpellReduction@@",
        ],
    },
    NewBody {
        body: 0x6f3d5c90,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityRegenBase@@"],
    },
    NewBody {
        body: 0x6f3db730,
        slot: OvrSlot::S344,
        owner_count: 4,
        owner_names: &[
            ".?AVCAbilityOnFire@@",
            ".?AVCAbilityOnFireHuman@@",
            ".?AVCAbilityOnFireOrc@@",
        ],
    },
    NewBody {
        body: 0x6f3db7b0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTarget@@"],
    },
    NewBody {
        body: 0x6f3db830,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityReturn@@"],
    },
    NewBody {
        body: 0x6f3dbbc0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTarget@@"],
    },
    NewBody {
        body: 0x6f3e0540,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityRevive@@"],
    },
    NewBody {
        body: 0x6f3e1690,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraBlightRegen@@"],
    },
    NewBody {
        body: 0x6f3e1720,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraRegenLife@@"],
    },
    NewBody {
        body: 0x6f3e17a0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraRegenMana@@"],
    },
    NewBody {
        body: 0x6f3e8af0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityNeutralRegenMana@@"],
    },
    NewBody {
        body: 0x6f3e9090,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityRegenMana@@"],
    },
    NewBody {
        body: 0x6f3e9910,
        slot: OvrSlot::Both,
        owner_count: 12,
        owner_names: &[
            ".?AVCAbilityInterfaced@@",
            ".?AVCAbilityNeutral@@",
            ".?AVCAbilityAllied@@",
        ],
    },
    NewBody {
        body: 0x6f3ea230,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityRoot@@"],
    },
    NewBody {
        body: 0x6f3f18c0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTreeOfLife@@"],
    },
    NewBody {
        body: 0x6f3f2640,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityNeutralRegenMana@@"],
    },
    NewBody {
        body: 0x6f3f2730,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityNeutralRegenLife@@"],
    },
    NewBody {
        body: 0x6f3f2f20,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityBaseSell@@"],
    },
    NewBody {
        body: 0x6f3f3310,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityRegenMana@@"],
    },
    NewBody {
        body: 0x6f3f67c0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMakeItem@@"],
    },
    NewBody {
        body: 0x6f3f6840,
        slot: OvrSlot::S340,
        owner_count: 2,
        owner_names: &[".?AVCAbilitySellItem@@", ".?AVCAbilitySellItemDynamic@@"],
    },
    NewBody {
        body: 0x6f3f6ae0,
        slot: OvrSlot::S344,
        owner_count: 15,
        owner_names: &[
            ".?AVCAbilityAura@@",
            ".?AVCAbilityAuraRegenLife@@",
            ".?AVCAbilityAuraRegenMana@@",
        ],
    },
    NewBody {
        body: 0x6f3fc400,
        slot: OvrSlot::S340,
        owner_count: 2,
        owner_names: &[".?AVCAbilitySellUnit@@", ".?AVCAbilitySellUnitDynamic@@"],
    },
    NewBody {
        body: 0x6f3fd4d0,
        slot: OvrSlot::S344,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityInProgress@@",
            ".?AVCAbilityBuildInProgress@@",
            ".?AVCAbilityUpgradeInProgress@@",
        ],
    },
    NewBody {
        body: 0x6f401900,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityWarp@@"],
    },
    NewBody {
        body: 0x6f401b30,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilityBlightGrowth@@", ".?AVCAbilityGhostVisible@@"],
    },
    NewBody {
        body: 0x6f401d70,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTornadoDamage@@"],
    },
    NewBody {
        body: 0x6f402020,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAlarm@@"],
    },
    NewBody {
        body: 0x6f4082a0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAttributeBonus@@"],
    },
    NewBody {
        body: 0x6f408360,
        slot: OvrSlot::Both,
        owner_count: 2,
        owner_names: &[
            ".?AVCAbilityVampireBonus@@",
            ".?AVCAbilityItemSpellReduction@@",
        ],
    },
    NewBody {
        body: 0x6f4109a0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityWarp@@"],
    },
    NewBody {
        body: 0x6f410b70,
        slot: OvrSlot::S340,
        owner_count: 2,
        owner_names: &[".?AVCAbilityBlightGrowth@@", ".?AVCAbilityGhostVisible@@"],
    },
    NewBody {
        body: 0x6f410d80,
        slot: OvrSlot::Both,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityRescuable@@",
            ".?AVCAbilitySoulTrapped@@",
            ".?AVCAbilityTornadoDamage@@",
        ],
    },
    NewBody {
        body: 0x6f410f10,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAlarm@@"],
    },
    NewBody {
        body: 0x6f414620,
        slot: OvrSlot::S340,
        owner_count: 2,
        owner_names: &[".?AVCAbilityHarvestBase@@", ".?AVCAbilityWispHarvest@@"],
    },
    NewBody {
        body: 0x6f4146b0,
        slot: OvrSlot::S340,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityHarvestReturn@@",
            ".?AVCAbilityHarvestLumber@@",
            ".?AVCAbilityHarvest@@",
        ],
    },
    NewBody {
        body: 0x6f415210,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityQueue@@"],
    },
    NewBody {
        body: 0x6f4177b0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityQueue@@"],
    },
    NewBody {
        body: 0x6f41bcc0,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilitySellUnit@@", ".?AVCAbilitySellUnitDynamic@@"],
    },
    NewBody {
        body: 0x6f496c90,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityCargoHold@@"],
    },
    NewBody {
        body: 0x6f49e5b0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityEntangle@@"],
    },
    NewBody {
        body: 0x6f49e850,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityEntangle@@"],
    },
    NewBody {
        body: 0x6f4a19b0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraBrilliance@@"],
    },
    NewBody {
        body: 0x6f4a1a00,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraCommand@@"],
    },
    NewBody {
        body: 0x6f4a1a80,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraKotoBeast@@"],
    },
    NewBody {
        body: 0x6f4a1b00,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraPlague@@"],
    },
    NewBody {
        body: 0x6f4a1b70,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraTrueshot@@"],
    },
    NewBody {
        body: 0x6f4a1bf0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAuraVampiric@@"],
    },
    NewBody {
        body: 0x6f4a5190,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityChaosCargoLoad@@"],
    },
    NewBody {
        body: 0x6f4a95e0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityBunker@@"],
    },
    NewBody {
        body: 0x6f4b1080,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityBunker@@"],
    },
    NewBody {
        body: 0x6f4c0db0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTornadoSpin@@"],
    },
    NewBody {
        body: 0x6f4cc8b0,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilityChaosBase@@", ".?AVCAbilityChaos@@"],
    },
    NewBody {
        body: 0x6f4cd2f0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTornadoSpin@@"],
    },
    NewBody {
        body: 0x6f4e1a70,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySphere@@"],
    },
    NewBody {
        body: 0x6f4e8a00,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySpiderAttack@@"],
    },
    NewBody {
        body: 0x6f4e92d0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySacrifice@@"],
    },
    NewBody {
        body: 0x6f4ec510,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySpiderAttack@@"],
    },
    NewBody {
        body: 0x6f4ed410,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityHide@@"],
    },
    NewBody {
        body: 0x6f4ed4a0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityShadowMeld@@"],
    },
    NewBody {
        body: 0x6f4f2cc0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityReinforce@@"],
    },
    NewBody {
        body: 0x6f4f9980,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySleepAlways@@"],
    },
    NewBody {
        body: 0x6f4ff8e0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySacrifice@@"],
    },
    NewBody {
        body: 0x6f50a8b0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityHero@@"],
    },
    NewBody {
        body: 0x6f50cb90,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityHero@@"],
    },
    NewBody {
        body: 0x6f513950,
        slot: OvrSlot::S340,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityDefenseBonus@@",
            ".?AVCAbilitySightBonus@@",
            ".?AVCAbilityMaxLifeBonus@@",
        ],
    },
    NewBody {
        body: 0x6f513990,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityNotifyDamage@@"],
    },
    NewBody {
        body: 0x6f513c00,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityGraveyardCorpse@@"],
    },
    NewBody {
        body: 0x6f521160,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityDamageBonusBase@@"],
    },
    NewBody {
        body: 0x6f521500,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityDamageBonusBaseEx@@"],
    },
    NewBody {
        body: 0x6f521880,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityFreezeDamageBonus@@"],
    },
    NewBody {
        body: 0x6f521e60,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityFrostDamageBonus@@"],
    },
    NewBody {
        body: 0x6f522310,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityPoisonDamageBonus@@"],
    },
    NewBody {
        body: 0x6f5227d0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityCorruptionDamageBonus@@"],
    },
    NewBody {
        body: 0x6f522dd0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityFireDamageBonus@@"],
    },
    NewBody {
        body: 0x6f522ef0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityLightningDamageBonus@@"],
    },
    NewBody {
        body: 0x6f523130,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilitySpellEffectBonus@@"],
    },
    NewBody {
        body: 0x6f5266d0,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilityBuild@@", ".?AVCAbilityHumanBuild@@"],
    },
    NewBody {
        body: 0x6f5266e0,
        slot: OvrSlot::S344,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityNeutralBuild@@",
            ".?AVCAbilityOrcBuild@@",
            ".?AVCAbilityNagaBuild@@",
        ],
    },
    NewBody {
        body: 0x6f526740,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityNightElfBuild@@"],
    },
    NewBody {
        body: 0x6f526790,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityUndeadBuild@@"],
    },
    NewBody {
        body: 0x6f526910,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityBuild@@"],
    },
    NewBody {
        body: 0x6f526920,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityHumanBuild@@"],
    },
    NewBody {
        body: 0x6f5269d0,
        slot: OvrSlot::S340,
        owner_count: 3,
        owner_names: &[
            ".?AVCAbilityNeutralBuild@@",
            ".?AVCAbilityOrcBuild@@",
            ".?AVCAbilityNagaBuild@@",
        ],
    },
    NewBody {
        body: 0x6f526a70,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityNightElfBuild@@"],
    },
    NewBody {
        body: 0x6f526be0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityUndeadBuild@@"],
    },
    NewBody {
        body: 0x6f52e750,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityItemRegenMana@@"],
    },
    NewBody {
        body: 0x6f52fdc0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityItemRaiseDead@@"],
    },
    NewBody {
        body: 0x6f52fdd0,
        slot: OvrSlot::S340,
        owner_count: 14,
        owner_names: &[
            ".?AVCAbilityMorph@@",
            ".?AVCAbilityChemicalRage@@",
            ".?AVCAbilityBearForm@@",
        ],
    },
    NewBody {
        body: 0x6f52fde0,
        slot: OvrSlot::S344,
        owner_count: 14,
        owner_names: &[
            ".?AVCAbilityMorph@@",
            ".?AVCAbilityChemicalRage@@",
            ".?AVCAbilityBearForm@@",
        ],
    },
    NewBody {
        body: 0x6f536660,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMoveSpeedBonus@@"],
    },
    NewBody {
        body: 0x6f5369a0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityItemRegenMana@@"],
    },
    NewBody {
        body: 0x6f53f000,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityPersistentBonus@@"],
    },
    NewBody {
        body: 0x6f543a40,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAttackBonus@@"],
    },
    NewBody {
        body: 0x6f543cf0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityAttackSpeedBonus@@"],
    },
    NewBody {
        body: 0x6f544270,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMaxManaBonus@@"],
    },
    NewBody {
        body: 0x6f568130,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTrain@@"],
    },
    NewBody {
        body: 0x6f56d250,
        slot: OvrSlot::S340,
        owner_count: 2,
        owner_names: &[".?AVCAbilityStarfallDrain@@", ".?AVCAbilityMonsoonDrain@@"],
    },
    NewBody {
        body: 0x6f576730,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTranquilityRegen@@"],
    },
    NewBody {
        body: 0x6f57e580,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityCargo@@"],
    },
    NewBody {
        body: 0x6f5871d0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityTrain@@"],
    },
    NewBody {
        body: 0x6f58e030,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilityStarfallDrain@@", ".?AVCAbilityMonsoonDrain@@"],
    },
    NewBody {
        body: 0x6f5b6c00,
        slot: OvrSlot::S340,
        owner_count: 2,
        owner_names: &[".?AVCAbilityDefend@@", ".?AVCAbilityMagicDefense@@"],
    },
    NewBody {
        body: 0x6f5b6c10,
        slot: OvrSlot::S344,
        owner_count: 2,
        owner_names: &[".?AVCAbilityDefend@@", ".?AVCAbilityMagicDefense@@"],
    },
    NewBody {
        body: 0x6f5b6c20,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityDivineShield@@"],
    },
    NewBody {
        body: 0x6f5bdc30,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityDevourCargo@@"],
    },
    NewBody {
        body: 0x6f60b0f0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityUltraVision@@"],
    },
    NewBody {
        body: 0x6f60f780,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMeatCargo@@"],
    },
    NewBody {
        body: 0x6f610f40,
        slot: OvrSlot::S340,
        owner_count: 36,
        owner_names: &[
            ".?AVCAbilityModalSpell@@",
            ".?AVCAbilityAutoTargetSpell@@",
            ".?AVCAbilityRepair@@",
        ],
    },
    NewBody {
        body: 0x6f610f50,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityImmolation@@"],
    },
    NewBody {
        body: 0x6f611010,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityManaFlare@@"],
    },
    NewBody {
        body: 0x6f6110f0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityManaShield@@"],
    },
    NewBody {
        body: 0x6f6111b0,
        slot: OvrSlot::S344,
        owner_count: 37,
        owner_names: &[
            ".?AVCAbilityModalSpell@@",
            ".?AVCAbilityAutoTargetSpell@@",
            ".?AVCAbilityRepair@@",
        ],
    },
    NewBody {
        body: 0x6f615fc0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMeatCargo@@"],
    },
    NewBody {
        body: 0x6f622000,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityLightningAttack@@"],
    },
    NewBody {
        body: 0x6f62b470,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityLightningAttack@@"],
    },
    NewBody {
        body: 0x6f62f900,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMilitia@@"],
    },
    NewBody {
        body: 0x6f6ce900,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityDB@@"],
    },
    NewBody {
        body: 0x6f6cf3a0,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMetaDB@@"],
    },
    NewBody {
        body: 0x6f6d0ec0,
        slot: OvrSlot::S340,
        owner_count: 1,
        owner_names: &[".?AVCAbilityMetaDB@@"],
    },
    NewBody {
        body: 0x6f6d1c60,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityDB@@"],
    },
    NewBody {
        body: 0x6f726548,
        slot: OvrSlot::S344,
        owner_count: 1,
        owner_names: &[".?AVCAbilityBaseBuild@@"],
    },
];

// ─────────────────────────
// 69 长体 own-body PIN（R607 面一；R601 committed PIN 直读 join）
// ─────────────────────────

/// 69 长体 own-body extent/boundary/sha 全表（体 VA 升序＝探针 PIN 原序；
/// 合计 10,903B/3,789 条）。
pub const LONG_BODIES: &[LongBodyPin] = &[
    LongBodyPin {
        start: 0x6f038eb0,
        end: 0x6f038fef,
        bytes: 319,
        insns: 113,
        boundary: "ret+cc(1)",
        sha: "c7b1fbf7f4dfcb7bb830b933763c7d31dad39a35fac33b54251d8c0818ceecfb",
    },
    LongBodyPin {
        start: 0x6f0390d0,
        end: 0x6f0391ee,
        bytes: 286,
        insns: 99,
        boundary: "ret+cc(2)",
        sha: "f3ea096a45b97730ec258eadae97cd3c06a2ddcc37458721c85484dfdd7bf9eb",
    },
    LongBodyPin {
        start: 0x6f3e0540,
        end: 0x6f3e077b,
        bytes: 571,
        insns: 182,
        boundary: "ret+cc(5)",
        sha: "5ee9564a8b13e45cfbaa73d2d6e1bb1e104f43589532122a4c56c64d599a6a6d",
    },
    LongBodyPin {
        start: 0x6f3e1690,
        end: 0x6f3e171e,
        bytes: 142,
        insns: 56,
        boundary: "ret+cc(2)",
        sha: "f696a1a1c13f15746ab4b3b81ad46814aab199070ab688791b3da20e15a6aa21",
    },
    LongBodyPin {
        start: 0x6f3e1720,
        end: 0x6f3e1793,
        bytes: 115,
        insns: 41,
        boundary: "ret+cc(12)",
        sha: "c1492098375d5d217bad615c0c2441baa05437672a3e747859ef22a2e39f5ced",
    },
    LongBodyPin {
        start: 0x6f3e17a0,
        end: 0x6f3e181b,
        bytes: 123,
        insns: 43,
        boundary: "ret+cc(5)",
        sha: "c4689def1861b17ee2d133799cd4e93c8044afd71a69c50b4f8ed6ef614dba08",
    },
    LongBodyPin {
        start: 0x6f3ea230,
        end: 0x6f3ea286,
        bytes: 86,
        insns: 26,
        boundary: "ret+cc(10)",
        sha: "b186ec679d12af9f7114115ddaa3cc0134d447848d9fb936a24ba2b011f5a6cf",
    },
    LongBodyPin {
        start: 0x6f3f18c0,
        end: 0x6f3f1928,
        bytes: 104,
        insns: 35,
        boundary: "ret+cc(8)",
        sha: "2c69d6763a65d638af7c730eff1c787122b957449b7dcfb74322416dfe8405d8",
    },
    LongBodyPin {
        start: 0x6f3f2640,
        end: 0x6f3f26b5,
        bytes: 117,
        insns: 37,
        boundary: "ret+cc(11)",
        sha: "6dce795edcd12e38b5268baa3cb237d7a2869fd333d3744af5c44df292512db6",
    },
    LongBodyPin {
        start: 0x6f3f2730,
        end: 0x6f3f279e,
        bytes: 110,
        insns: 36,
        boundary: "ret+cc(2)",
        sha: "b88455cd81b743c3db286c6d78a3fa2500a6740cce6e2865c3bde19a561a2b8d",
    },
    LongBodyPin {
        start: 0x6f3f2f20,
        end: 0x6f3f2f8e,
        bytes: 110,
        insns: 36,
        boundary: "ret+cc(2)",
        sha: "232affccb61c2c7fa1a7f64428ecad7b73797b4d0a023ac2e53c163fc1d99ea7",
    },
    LongBodyPin {
        start: 0x6f3f3310,
        end: 0x6f3f3378,
        bytes: 104,
        insns: 35,
        boundary: "ret+cc(8)",
        sha: "4c61a74a90824763f84ce1b7eb2bf32d7fcbc7398babbfd4e3dbc6db88395b02",
    },
    LongBodyPin {
        start: 0x6f3f67c0,
        end: 0x6f3f683a,
        bytes: 122,
        insns: 53,
        boundary: "ret+cc(6)",
        sha: "649536fe4265f918319e437fd730ceaf455ac2c85d32f7528c042f51093a64fe",
    },
    LongBodyPin {
        start: 0x6f3f6840,
        end: 0x6f3f68ba,
        bytes: 122,
        insns: 53,
        boundary: "ret+cc(6)",
        sha: "35d1164187d275e396a5e32a0cf4112f7a44384716f160650bb9bfd6f0a5a2d2",
    },
    LongBodyPin {
        start: 0x6f3fc400,
        end: 0x6f3fc496,
        bytes: 150,
        insns: 57,
        boundary: "ret+cc(10)",
        sha: "286faf5b313031ea33be49a35f1b3a17489c0ca8a2b36a4ea201ce38aa092319",
    },
    LongBodyPin {
        start: 0x6f401900,
        end: 0x6f4019a0,
        bytes: 160,
        insns: 46,
        boundary: "seamless",
        sha: "d88cd189d969062c854ae18db2fe80b0b39f38a06695e8ce9e04daff079eb642",
    },
    LongBodyPin {
        start: 0x6f401b30,
        end: 0x6f401b73,
        bytes: 67,
        insns: 23,
        boundary: "ret+cc(12)",
        sha: "a147568e8671786636aa9a0a64debfd386d40311dffca2e7874265e3087e91a0",
    },
    LongBodyPin {
        start: 0x6f4082a0,
        end: 0x6f408357,
        bytes: 183,
        insns: 71,
        boundary: "ret+cc(9)",
        sha: "56749e30147d47b89c4908279b137ad1f03a4deecbafa869308b46303e0fc5e3",
    },
    LongBodyPin {
        start: 0x6f408360,
        end: 0x6f4085ba,
        bytes: 602,
        insns: 249,
        boundary: "ret+cc(6)",
        sha: "3739c68384a4d6f05e549dfb1eaa74c91aa9f7633dd7c7aaaf903944aafc9181",
    },
    LongBodyPin {
        start: 0x6f4109a0,
        end: 0x6f410a2a,
        bytes: 138,
        insns: 46,
        boundary: "ret+cc(6)",
        sha: "54442f93cbdadb898ed2065e9d9358ee647a0dffd3a1a931f7114c15be1fddde",
    },
    LongBodyPin {
        start: 0x6f410b70,
        end: 0x6f410bd1,
        bytes: 97,
        insns: 35,
        boundary: "ret+cc(12)",
        sha: "8124c97337346248ac100267ff237433ae1134258c6e670dd185e973d136e8dd",
    },
    LongBodyPin {
        start: 0x6f410f10,
        end: 0x6f410f8c,
        bytes: 124,
        insns: 53,
        boundary: "ret+cc(4)",
        sha: "26346254d8c9571660ad6a88bb9c1b0db389e8d2af2bc2e74dc31358d8739742",
    },
    LongBodyPin {
        start: 0x6f414620,
        end: 0x6f4146af,
        bytes: 143,
        insns: 41,
        boundary: "ret+cc(1)",
        sha: "72e5d2aea6335f3210039c9431a55fce33accda9a0a0632a10051bf61effcb55",
    },
    LongBodyPin {
        start: 0x6f415210,
        end: 0x6f415297,
        bytes: 135,
        insns: 55,
        boundary: "ret+cc(9)",
        sha: "2163104fb11c4d970f8703e9dc43f7891b4b7cb9caf1a54f07521708237627fb",
    },
    LongBodyPin {
        start: 0x6f41bcc0,
        end: 0x6f41bd38,
        bytes: 120,
        insns: 50,
        boundary: "ret+cc(8)",
        sha: "d0b7b5fb984ae8444a265fbe9b6b050e9f2e12ad7d3e4c61ce3e884eff402f83",
    },
    LongBodyPin {
        start: 0x6f4a19b0,
        end: 0x6f4a19f3,
        bytes: 67,
        insns: 25,
        boundary: "ret+cc(12)",
        sha: "9628a0a4dad95eeeddc4b1b7d31065369ced9b232231af6b3c24d933b9ab02db",
    },
    LongBodyPin {
        start: 0x6f4a1a00,
        end: 0x6f4a1a7d,
        bytes: 125,
        insns: 46,
        boundary: "ret+cc(3)",
        sha: "b162c4b5442b458dd470624f5e7649ed5efc9122384af909b7ae46124bec8b95",
    },
    LongBodyPin {
        start: 0x6f4a1a80,
        end: 0x6f4a1afd,
        bytes: 125,
        insns: 46,
        boundary: "ret+cc(3)",
        sha: "95ecf7b708730a2e6d5bb2d3a54eb493c1213c789415a69aab2165e88bcd21e2",
    },
    LongBodyPin {
        start: 0x6f4a1b00,
        end: 0x6f4a1b65,
        bytes: 101,
        insns: 37,
        boundary: "seamless",
        sha: "d9908d0a38e4f9f4cf5df7c392df42c6b2b41553be48ebea55f7c4b1fba116ca",
    },
    LongBodyPin {
        start: 0x6f4a1b70,
        end: 0x6f4a1bed,
        bytes: 125,
        insns: 46,
        boundary: "ret+cc(3)",
        sha: "e8f843ac7b67522989a6f2dd1431dab25dd1bb0d7c6a21192c94de39c35689b5",
    },
    LongBodyPin {
        start: 0x6f4c0db0,
        end: 0x6f4c0e00,
        bytes: 80,
        insns: 26,
        boundary: "seamless",
        sha: "349c7973935b157e35c63c66186bf943f3f354a9a3783983f38f473693cce696",
    },
    LongBodyPin {
        start: 0x6f4cc8b0,
        end: 0x6f4cc8fe,
        bytes: 78,
        insns: 32,
        boundary: "ret+cc(2)",
        sha: "649fed150eb81baa1e4b4ed19ac1472c38f823136a86bcb7a9d7c14f8748ab6d",
    },
    LongBodyPin {
        start: 0x6f4cd2f0,
        end: 0x6f4cd340,
        bytes: 80,
        insns: 26,
        boundary: "seamless",
        sha: "6f7fd2abf17c5e2013d6afa80ddee7be2cb72608e93b66f31fea380d8ec31580",
    },
    LongBodyPin {
        start: 0x6f4e1a70,
        end: 0x6f4e1b15,
        bytes: 165,
        insns: 46,
        boundary: "ret+cc(11)",
        sha: "178a2ff2dc79a714eff7ea843f29220a9ecbc0db66417766fc52a082b913181a",
    },
    LongBodyPin {
        start: 0x6f4e92d0,
        end: 0x6f4e9354,
        bytes: 132,
        insns: 44,
        boundary: "jmp+cc(12)",
        sha: "d3e8c7f7b09772860796c7dc1f4aa1ba9234d40d14d3dd02df061660cd91c239",
    },
    LongBodyPin {
        start: 0x6f4ed410,
        end: 0x6f4ed49d,
        bytes: 141,
        insns: 44,
        boundary: "ret+cc(3)",
        sha: "ecddbfd179a7c7051ad5fe6162bfd34120dc3a15f48ac3a26c850761064c6dcf",
    },
    LongBodyPin {
        start: 0x6f4ed4a0,
        end: 0x6f4ed52d,
        bytes: 141,
        insns: 44,
        boundary: "ret+cc(3)",
        sha: "83e44cdf6425f3a5ebd4996e4f1c3022db3257679a4ee4b92bbfc8a58d529107",
    },
    LongBodyPin {
        start: 0x6f4f2cc0,
        end: 0x6f4f2d38,
        bytes: 120,
        insns: 37,
        boundary: "ret+cc(8)",
        sha: "457a6a43a03e719423359fc0604672b17400d74f85149a176be02a4f64713b9f",
    },
    LongBodyPin {
        start: 0x6f4ff8e0,
        end: 0x6f4ff953,
        bytes: 115,
        insns: 39,
        boundary: "ret+cc(12)",
        sha: "aac5679b53a3608a32027fca436d498e4fd3e4e3c3dea7fbc06877419c215633",
    },
    LongBodyPin {
        start: 0x6f50a8b0,
        end: 0x6f50a8f1,
        bytes: 65,
        insns: 21,
        boundary: "jmp+cc(12)",
        sha: "86958fe8098063d0bea425518ebc69b4d14124c35ff7690e753309bd579893cc",
    },
    LongBodyPin {
        start: 0x6f50cb90,
        end: 0x6f50cbd7,
        bytes: 71,
        insns: 30,
        boundary: "ret+cc(9)",
        sha: "a135601e3acc9ee99776af05268804b0662a4e7bd37fe9377ca51e092da37a9d",
    },
    LongBodyPin {
        start: 0x6f522310,
        end: 0x6f522394,
        bytes: 132,
        insns: 40,
        boundary: "ret+cc(12)",
        sha: "52950bed80b9a0bf49a16d611434e6268e92228e578bd63524642cf89d2f61c8",
    },
    LongBodyPin {
        start: 0x6f5227d0,
        end: 0x6f522875,
        bytes: 165,
        insns: 46,
        boundary: "ret+cc(11)",
        sha: "32f4147d1572d252bd29de7603b7dece067639dd2a4a9298f0a9f8d238e2260f",
    },
    LongBodyPin {
        start: 0x6f522dd0,
        end: 0x6f522e5b,
        bytes: 139,
        insns: 41,
        boundary: "ret+cc(5)",
        sha: "8c73f0e78b0dfd3bbaeb36f782f81ee4f717240912cd3f04eea2c0cde231c90c",
    },
    LongBodyPin {
        start: 0x6f522ef0,
        end: 0x6f522f7b,
        bytes: 139,
        insns: 41,
        boundary: "ret+cc(5)",
        sha: "e8626662de1fa996c6e18a08a65357321fbb768bedc89a246c616055ed38a672",
    },
    LongBodyPin {
        start: 0x6f523130,
        end: 0x6f5231bb,
        bytes: 139,
        insns: 41,
        boundary: "ret+cc(5)",
        sha: "c88e024993813d933bfe344683afb07d64ae70f26b87c696797d1193e6510844",
    },
    LongBodyPin {
        start: 0x6f5266e0,
        end: 0x6f526734,
        bytes: 84,
        insns: 28,
        boundary: "ret+cc(12)",
        sha: "d5a26e9797207caec8878e2ffe610994aa9c6cd8e101b9f7f927f99696d848d1",
    },
    LongBodyPin {
        start: 0x6f526740,
        end: 0x6f526784,
        bytes: 68,
        insns: 24,
        boundary: "seamless",
        sha: "4fc0443dc1d462309f57a2c7c702c3d05ba0e06f59970eda19f65a82ee8681f6",
    },
    LongBodyPin {
        start: 0x6f526790,
        end: 0x6f52684f,
        bytes: 191,
        insns: 74,
        boundary: "ret+cc(1)",
        sha: "dfdcacee401e2247c9d21e18971f2880833da4237d97da7c3e5fa29712dcf9ae",
    },
    LongBodyPin {
        start: 0x6f526920,
        end: 0x6f5269c8,
        bytes: 168,
        insns: 64,
        boundary: "ret+cc(8)",
        sha: "e7290f9aadfc18f6685431ab081fb8442970744cae79bfe34da1d745db0241c7",
    },
    LongBodyPin {
        start: 0x6f5269d0,
        end: 0x6f526a6c,
        bytes: 156,
        insns: 50,
        boundary: "ret+cc(4)",
        sha: "6b16a1bfc388afeef50f1150134624a908df5778c20347c30983ab29dfc0558a",
    },
    LongBodyPin {
        start: 0x6f526a70,
        end: 0x6f526bd7,
        bytes: 359,
        insns: 109,
        boundary: "ret+cc(9)",
        sha: "ae76e73a3c0ffba9df34d41145ed41101f56dc712cad3d9d0ea2196af71e0208",
    },
    LongBodyPin {
        start: 0x6f526be0,
        end: 0x6f526cf3,
        bytes: 275,
        insns: 93,
        boundary: "ret+cc(12)",
        sha: "7e0b88eb7a50f1a48b8d9e81c566669fad90985682a70e7396613b019150d643",
    },
    LongBodyPin {
        start: 0x6f536660,
        end: 0x6f5366ce,
        bytes: 110,
        insns: 36,
        boundary: "ret+cc(2)",
        sha: "045e4d184c36756f1704ceee97a505ac576ae178615dba74ede1ea4b0df127f0",
    },
    LongBodyPin {
        start: 0x6f5369a0,
        end: 0x6f536a18,
        bytes: 120,
        insns: 37,
        boundary: "ret+cc(8)",
        sha: "23ea5bbf6859ea2a0f207c4899d6c8f907268054e2e7fb7b37874832861af5c0",
    },
    LongBodyPin {
        start: 0x6f543a40,
        end: 0x6f543a81,
        bytes: 65,
        insns: 24,
        boundary: "ret+cc(12)",
        sha: "3a9ab5d21a6e7e543217bbabfc08260344fbebc87b47bbb438cea06e38cac0ef",
    },
    LongBodyPin {
        start: 0x6f543cf0,
        end: 0x6f543d31,
        bytes: 65,
        insns: 24,
        boundary: "ret+cc(12)",
        sha: "ccff7fb9dc6900eaf1554a42e557e8acfef980c55fc294bda4d03ee63964eb78",
    },
    LongBodyPin {
        start: 0x6f544270,
        end: 0x6f5442b1,
        bytes: 65,
        insns: 24,
        boundary: "ret+cc(12)",
        sha: "7456f1dd8f46085e736f9c352b1ad5c5dea89071fd30bd4d85ae424a049a1de8",
    },
    LongBodyPin {
        start: 0x6f568130,
        end: 0x6f5682de,
        bytes: 430,
        insns: 153,
        boundary: "ret+cc(2)",
        sha: "6afb74db3ef3f76fbbbb123e51911a617397a15b1601e3a97d77a38de5fe4d83",
    },
    LongBodyPin {
        start: 0x6f576730,
        end: 0x6f576798,
        bytes: 104,
        insns: 35,
        boundary: "ret+cc(8)",
        sha: "4247d5f35e8da5d6356bbf537961f70a122a0246b9a21586ae4491466bfc219e",
    },
    LongBodyPin {
        start: 0x6f5871d0,
        end: 0x6f587304,
        bytes: 308,
        insns: 115,
        boundary: "ret+cc(12)",
        sha: "a4d7caa2f52ebb52d6f4fd4c6a135ddb9e2fc3986e363aa4728b9d5afaa92385",
    },
    LongBodyPin {
        start: 0x6f5b6c20,
        end: 0x6f5b6d00,
        bytes: 224,
        insns: 67,
        boundary: "seamless",
        sha: "cd330a6d908869c8737c67ecf20a1cff5d6616caa9f3b839fd98616b2cc7c4c5",
    },
    LongBodyPin {
        start: 0x6f610f50,
        end: 0x6f611009,
        bytes: 185,
        insns: 58,
        boundary: "ret+cc(7)",
        sha: "b42ab9cc51fdeeb2ad0f6196dc38f3c67d575c7bf84069c05787dbcb8d0d5843",
    },
    LongBodyPin {
        start: 0x6f611010,
        end: 0x6f6110ec,
        bytes: 220,
        insns: 78,
        boundary: "ret+cc(4)",
        sha: "26a50e7490128149277a9ee2de22d5fa89d6d5158586735a302b6638aec63a22",
    },
    LongBodyPin {
        start: 0x6f6110f0,
        end: 0x6f6111a9,
        bytes: 185,
        insns: 58,
        boundary: "ret+cc(7)",
        sha: "7b7de83c7662e59d8833019aeb8a624234f50a32d9f3acdf721ada200061eb27",
    },
    LongBodyPin {
        start: 0x6f615fc0,
        end: 0x6f61602e,
        bytes: 110,
        insns: 36,
        boundary: "ret+cc(2)",
        sha: "56bbaee7fa9e374e470fec4e64bfcf915aa771f39c6bfc1a4539987b208ae705",
    },
    LongBodyPin {
        start: 0x6f62f900,
        end: 0x6f62f9c7,
        bytes: 199,
        insns: 77,
        boundary: "ret+cc(9)",
        sha: "f8d61cae401b21d8a03c85a2073ed3b13f6d41aefc939341fdea39bf3d0cd5b5",
    },
    LongBodyPin {
        start: 0x6f6cf3a0,
        end: 0x6f6cf466,
        bytes: 198,
        insns: 75,
        boundary: "ret+cc(10)",
        sha: "2848779f4629782d300f309a0275dc5abcd997849e008af9a47061a924f987fa",
    },
    LongBodyPin {
        start: 0x6f6d0ec0,
        end: 0x6f6d0f9b,
        bytes: 219,
        insns: 81,
        boundary: "ret+cc(5)",
        sha: "1896e20e99fc3bf89d69f3ff290679c6066cc9d1a92000971a05ac09915f1df8",
    },
];

// ─────────────────────────
// 69 长体类归属（ovr340 探针 attrib；无截断全名单——82 行闭合）
// ─────────────────────────

/// 长体类归属全表（体 VA 升序；总宿主行 82＝s340 48＋s344 34）。
pub const LONG_OWNERS: &[BodyOwners] = &[
    BodyOwners {
        body: 0x6f038eb0,
        s340: &[".?AVCAbilityCargo@@"],
        s344: &[".?AVCAbilityLocust@@"],
    },
    BodyOwners {
        body: 0x6f0390d0,
        s340: &[],
        s344: &[".?AVCAbilityGoldMineBase@@"],
    },
    BodyOwners {
        body: 0x6f3e0540,
        s340: &[".?AVCAbilityRevive@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3e1690,
        s340: &[".?AVCAbilityAuraBlightRegen@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3e1720,
        s340: &[".?AVCAbilityAuraRegenLife@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3e17a0,
        s340: &[".?AVCAbilityAuraRegenMana@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3ea230,
        s340: &[],
        s344: &[".?AVCAbilityRoot@@"],
    },
    BodyOwners {
        body: 0x6f3f18c0,
        s340: &[],
        s344: &[".?AVCAbilityTreeOfLife@@"],
    },
    BodyOwners {
        body: 0x6f3f2640,
        s340: &[".?AVCAbilityNeutralRegenMana@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3f2730,
        s340: &[],
        s344: &[".?AVCAbilityNeutralRegenLife@@"],
    },
    BodyOwners {
        body: 0x6f3f2f20,
        s340: &[],
        s344: &[".?AVCAbilityBaseSell@@"],
    },
    BodyOwners {
        body: 0x6f3f3310,
        s340: &[".?AVCAbilityRegenMana@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3f67c0,
        s340: &[".?AVCAbilityMakeItem@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3f6840,
        s340: &[".?AVCAbilitySellItem@@", ".?AVCAbilitySellItemDynamic@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f3fc400,
        s340: &[".?AVCAbilitySellUnit@@", ".?AVCAbilitySellUnitDynamic@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f401900,
        s340: &[],
        s344: &[".?AVCAbilityWarp@@"],
    },
    BodyOwners {
        body: 0x6f401b30,
        s340: &[],
        s344: &[".?AVCAbilityBlightGrowth@@", ".?AVCAbilityGhostVisible@@"],
    },
    BodyOwners {
        body: 0x6f4082a0,
        s340: &[".?AVCAbilityAttributeBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f408360,
        s340: &[".?AVCAbilityVampireBonus@@"],
        s344: &[".?AVCAbilityItemSpellReduction@@"],
    },
    BodyOwners {
        body: 0x6f4109a0,
        s340: &[".?AVCAbilityWarp@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f410b70,
        s340: &[".?AVCAbilityBlightGrowth@@", ".?AVCAbilityGhostVisible@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f410f10,
        s340: &[".?AVCAbilityAlarm@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f414620,
        s340: &[".?AVCAbilityHarvestBase@@", ".?AVCAbilityWispHarvest@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f415210,
        s340: &[".?AVCAbilityQueue@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f41bcc0,
        s340: &[],
        s344: &[".?AVCAbilitySellUnit@@", ".?AVCAbilitySellUnitDynamic@@"],
    },
    BodyOwners {
        body: 0x6f4a19b0,
        s340: &[".?AVCAbilityAuraBrilliance@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4a1a00,
        s340: &[".?AVCAbilityAuraCommand@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4a1a80,
        s340: &[".?AVCAbilityAuraKotoBeast@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4a1b00,
        s340: &[".?AVCAbilityAuraPlague@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4a1b70,
        s340: &[".?AVCAbilityAuraTrueshot@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4c0db0,
        s340: &[],
        s344: &[".?AVCAbilityTornadoSpin@@"],
    },
    BodyOwners {
        body: 0x6f4cc8b0,
        s340: &[],
        s344: &[".?AVCAbilityChaos@@", ".?AVCAbilityChaosBase@@"],
    },
    BodyOwners {
        body: 0x6f4cd2f0,
        s340: &[".?AVCAbilityTornadoSpin@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4e1a70,
        s340: &[],
        s344: &[".?AVCAbilitySphere@@"],
    },
    BodyOwners {
        body: 0x6f4e92d0,
        s340: &[],
        s344: &[".?AVCAbilitySacrifice@@"],
    },
    BodyOwners {
        body: 0x6f4ed410,
        s340: &[".?AVCAbilityHide@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4ed4a0,
        s340: &[".?AVCAbilityShadowMeld@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f4f2cc0,
        s340: &[],
        s344: &[".?AVCAbilityReinforce@@"],
    },
    BodyOwners {
        body: 0x6f4ff8e0,
        s340: &[".?AVCAbilitySacrifice@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f50a8b0,
        s340: &[".?AVCAbilityHero@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f50cb90,
        s340: &[],
        s344: &[".?AVCAbilityHero@@"],
    },
    BodyOwners {
        body: 0x6f522310,
        s340: &[".?AVCAbilityPoisonDamageBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f5227d0,
        s340: &[".?AVCAbilityCorruptionDamageBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f522dd0,
        s340: &[".?AVCAbilityFireDamageBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f522ef0,
        s340: &[".?AVCAbilityLightningDamageBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f523130,
        s340: &[],
        s344: &[".?AVCAbilitySpellEffectBonus@@"],
    },
    BodyOwners {
        body: 0x6f5266e0,
        s340: &[],
        s344: &[
            ".?AVCAbilityNagaBuild@@",
            ".?AVCAbilityNeutralBuild@@",
            ".?AVCAbilityOrcBuild@@",
        ],
    },
    BodyOwners {
        body: 0x6f526740,
        s340: &[],
        s344: &[".?AVCAbilityNightElfBuild@@"],
    },
    BodyOwners {
        body: 0x6f526790,
        s340: &[],
        s344: &[".?AVCAbilityUndeadBuild@@"],
    },
    BodyOwners {
        body: 0x6f526920,
        s340: &[".?AVCAbilityHumanBuild@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f5269d0,
        s340: &[
            ".?AVCAbilityNagaBuild@@",
            ".?AVCAbilityNeutralBuild@@",
            ".?AVCAbilityOrcBuild@@",
        ],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f526a70,
        s340: &[".?AVCAbilityNightElfBuild@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f526be0,
        s340: &[".?AVCAbilityUndeadBuild@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f536660,
        s340: &[],
        s344: &[".?AVCAbilityMoveSpeedBonus@@"],
    },
    BodyOwners {
        body: 0x6f5369a0,
        s340: &[".?AVCAbilityItemRegenMana@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f543a40,
        s340: &[],
        s344: &[".?AVCAbilityAttackBonus@@"],
    },
    BodyOwners {
        body: 0x6f543cf0,
        s340: &[".?AVCAbilityAttackSpeedBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f544270,
        s340: &[".?AVCAbilityMaxManaBonus@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f568130,
        s340: &[],
        s344: &[".?AVCAbilityTrain@@"],
    },
    BodyOwners {
        body: 0x6f576730,
        s340: &[],
        s344: &[".?AVCAbilityTranquilityRegen@@"],
    },
    BodyOwners {
        body: 0x6f5871d0,
        s340: &[".?AVCAbilityTrain@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f5b6c20,
        s340: &[],
        s344: &[".?AVCAbilityDivineShield@@"],
    },
    BodyOwners {
        body: 0x6f610f50,
        s340: &[],
        s344: &[".?AVCAbilityImmolation@@"],
    },
    BodyOwners {
        body: 0x6f611010,
        s340: &[],
        s344: &[".?AVCAbilityManaFlare@@"],
    },
    BodyOwners {
        body: 0x6f6110f0,
        s340: &[],
        s344: &[".?AVCAbilityManaShield@@"],
    },
    BodyOwners {
        body: 0x6f615fc0,
        s340: &[".?AVCAbilityMeatCargo@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f62f900,
        s340: &[".?AVCAbilityMilitia@@"],
        s344: &[],
    },
    BodyOwners {
        body: 0x6f6cf3a0,
        s340: &[],
        s344: &[".?AVCAbilityMetaDB@@"],
    },
    BodyOwners {
        body: 0x6f6d0ec0,
        s340: &[".?AVCAbilityMetaDB@@"],
        s344: &[],
    },
];

/// 按体起点查长体 PIN 行。
pub fn long_body(start: u32) -> Option<&'static LongBodyPin> {
    LONG_BODIES.iter().find(|b| b.start == start)
}

/// 按体查类归属行。
pub fn owners_of(body: u32) -> Option<&'static BodyOwners> {
    LONG_OWNERS.iter().find(|o| o.body == body)
}

/// 按体查真新体行。
pub fn new_body(body: u32) -> Option<&'static NewBody> {
    NEW_BODIES.iter().find(|b| b.body == body)
}

/// 按类 RTTI 名查非平凡行。
pub fn census_row(class: &str) -> Option<&'static CensusRow> {
    CENSUS_NONTRIVIAL.iter().find(|r| r.class == class)
}
