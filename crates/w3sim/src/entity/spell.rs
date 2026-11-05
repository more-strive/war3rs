//! 施法域类型段（自 entity.rs 按职责拆出，§4.1 体量门禁——Z3 窗勘图）：
//! 施法相位/事件/画像、targets 位常量与分类闸、显形 buff 码、进行中施法。
//! 经 entity.rs 顶 `pub use spell::*` 转出——`crate::entity::X` 与根
//! re-export 全路径零改动（消费面 world/cast.rs 与两 tests，grep 已核）。

use super::UnitClass;
use crate::EntityId;

/// 施法相位（3.3 施法管线）。世界侧自持值域，桥映射到
/// `w3jassvm::SpellPhase`（双 crate 同值集，classify/AttackKind 格局）：
/// 序 0..=4，与 patch_common.j 的 289-293（单位级）/272-276（玩家单位级）
/// 一一对应。**假设而非实证**（记此处待真机探针）：Channel 在受令时发；
/// Cast/Effect/Finish/Endcast 在 cast point 到达的同一 tick 依序发
/// （v1 无 backswing——真实 cast point 字段未接线，画像缺省 0 即时）；
/// 死亡/打断只发 Endcast。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastPhase {
    Channel,
    Cast,
    Effect,
    Finish,
    Endcast,
}

impl CastPhase {
    pub fn tag(self) -> u32 {
        match self {
            CastPhase::Channel => 0,
            CastPhase::Cast => 1,
            CastPhase::Effect => 2,
            CastPhase::Finish => 3,
            CastPhase::Endcast => 4,
        }
    }
}

/// 一次施法相位事件（桥回灌 VM 五相位触发器的数据源；不进 SimEvent——
/// 那是与 w3proto 同形的对局事件面，浮点成员破坏 Eq 纪律）。
/// mana_after = 事件时刻施法者当前法力（桥同步 VM 记账面——持续状态
/// 同步的首笔，GetUnitState(MANA) 自此与世界一致）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpellEvent {
    pub caster: EntityId,
    /// 技能 4CC（原样 i32）
    pub ability: i32,
    pub phase: CastPhase,
    pub target: Option<EntityId>,
    pub x: f32,
    pub y: f32,
    pub mana_after: f32,
}

/// 施法画像（cast point 前置 tick / 耗蓝 / 冷却 tick / 施法射程闸）。
/// 桥从 AbilityData 逐级转换注入（`register_spell_profile`）；
/// 缺席 = 即时/免费/无冷却/不限射程——**无数据不限制**假设档记此处
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpellProfile {
    pub cast_point: u32,
    pub mana_cost: f32,
    pub cooldown: u32,
    pub range: f32,
    /// 目标语表位集（112 刀队伍面 + 分类位地基刀）：enemy=1<<7 / ally=1<<2 /
    /// friend=1<<8 / self=1<<21，air=1<<0 / ground=1<<9 / hero=1<<10 /
    /// nonhero=1<<16 / structure=1<<22 / ancient=1<<3 / mechanical=1<<13 /
    /// ward=1<<26——与 w3objdata TARGET_* 同值双侧同值集。
    /// 0 = 不限制（「无数据不限制」语义延续）
    pub targets: u32,
    /// 效果半径（aare；0 = 单体/无范围——buff 只落显式目标）。> 0 时
    /// Effect 相位以施法点为心对半径内**符合 targets 过滤**的单位逐个
    /// 施加 buff（AoE 施加，cast.rs `apply_area`）——点施法/无目标施法
    /// （如显影尘 AItb）自此不掉 buff。半径比较走平方（无 sqrt）
    pub area: f32,
}

/// AbilityData targs 位（世界侧消费子集；与 w3objdata `TARGET_*` 同值）。
/// 完整 27 token 表在 w3objdata/abilities.rs，未列出的位世界侧暂不消费
pub const TARGET_AIR: u32 = 1 << 0;
pub const TARGET_ANCIENT: u32 = 1 << 3;
pub const TARGET_MECHANICAL: u32 = 1 << 13;
pub const TARGET_NONANCIENT: u32 = 1 << 15;
pub const TARGET_NONHERO: u32 = 1 << 16;
pub const TARGET_STRUCTURE: u32 = 1 << 22;
pub const TARGET_GROUND: u32 = 1 << 9;
pub const TARGET_HERO: u32 = 1 << 10;
pub const TARGET_WARD: u32 = 1 << 26;

/// 分类位闸（施法 targets 的单目标面）：词表里的分类 token 是**允许集**
/// （OR 语义）——目标命中任一已列分类即过；一个分类 token 都没有时该面
/// 不限制。例：`air,ground` = 空中或地面皆可；`structure` = 只许建筑。
///
/// **假设档**：token 的 OR 语义是 v1 最小解释（「structure/ancient 等
/// 缺席 = 不可选该类」的引擎负位语义未实证，留待真机探针）。
pub fn class_allows(class: UnitClass, targets: u32) -> bool {
    if targets == 0 {
        return true;
    }
    // 逗号分类表位（UNIT_TYPE 码：ANCIENT=19 / MECHANICAL=15 / WARD=26）
    let has = |code: u32| class.bits & (1 << code) != 0;
    let mut constrained = false;
    let mut allowed = false;
    let mut check = |present: bool, matches: bool| {
        if present {
            constrained = true;
            allowed |= matches;
        }
    };
    check(targets & TARGET_AIR != 0, class.moves_flying);
    check(targets & TARGET_GROUND != 0, class.moves_ground);
    check(targets & TARGET_HERO != 0, class.is_hero);
    check(targets & TARGET_NONHERO != 0, !class.is_hero);
    check(targets & TARGET_STRUCTURE != 0, class.is_building);
    check(targets & TARGET_ANCIENT != 0, has(19));
    check(targets & TARGET_NONANCIENT != 0, !has(19));
    check(targets & TARGET_MECHANICAL != 0, has(15));
    check(targets & TARGET_WARD != 0, has(26));
    !constrained || allowed
}

impl Default for SpellProfile {
    fn default() -> Self {
        Self {
            cast_point: 0,
            mana_cost: 0.0,
            cooldown: 0,
            targets: 0,
            range: f32::MAX,
            area: 0.0,
        }
    }
}

/// 「已显形」buff 码（`Bdet`——118 考古定案：引擎的显影标记，显影尘
/// AItb 的 BuffID；揭示语义属可见性而非行动门控，故走 [`Entity::
/// is_revealed`] 白名单码锚而不入 [`crate::BuffKind`]（门控分类）——
/// buff 域若收编效果分类，原地换源即可
pub const BUFF_DETECTED: i32 = i32::from_be_bytes(*b"Bdet");

/// 进行中的施法（cast point 倒计时）。target/point 二选一口径由受令方
/// 给全：target 存在时 x/y 快照为目标受令位置（GetSpellTargetX/Y 语义）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cast {
    pub ability: i32,
    pub level: u8,
    pub target: Option<EntityId>,
    pub x: f32,
    pub y: f32,
    pub remaining: u32,
}
