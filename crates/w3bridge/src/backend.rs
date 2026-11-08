//! 世界后端域：[`WorldBackend`]——[`SimBackend`] 的 w3sim 适配器
//! （World 由它持有；VM 经 trait 回调落世界）。
//!
//! trait impl 整块在 [`sim`]（单块约束：一 type 一 trait 一 impl 块——
//! E0119 禁止按域拆多块，体量超限时整块迁出）；
//! XP 授予域在 [`xp`]，出生信息/观测记账是本域字段、随方法走。

use w3formats::w3e::Terrain;
use w3jassvm::{AbilityProfileWire, SimBackend, UnitInitialState, WorldDeath, WorldSpell};
use w3objdata::{UnitCatalog, UnitData};
use w3sim::{Order, World};

use crate::definition::definition;

pub(crate) mod crit;
pub(crate) mod feeds;
mod spawn;
use spawn::attack_profile_for;
mod sim;
mod state;
pub(crate) mod xp;

#[cfg(test)]
mod terrain_tests;
#[cfg(test)]
pub(crate) mod tests;

/// 原生玩家归属（与世界网络座位不同）、英雄性与等级，供 XP/AI 消费。
pub(crate) struct SpawnInfo {
    owner_slot: u8,
    is_hero: bool,
    /// ulev（UnitBalance.level）——被杀单位等级，授予表行键
    level: u32,
}

/// 单条装备能力的加成净值（第一百八十九刀）：桥侧能力表的值域 = 移速
/// （`AIms`，186）+ 四族属性（`AIat` 攻击 / `AIde` 护甲 / `AIml` 生命上限
/// / `AImm` 魔法上限）。**一条技能只命中一族**，其余恒 0——同一 DataA1 列
/// 在不同族语义完全不同，绝不可跨族读
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ItemAbilityBonus {
    pub(crate) speed: f32,
    pub(crate) damage: f32,
    pub(crate) armor: f32,
    pub(crate) max_hp: f32,
    pub(crate) max_mana: f32,
    /// 攻速加成（IAS 小数百分比，第一百九十二刀）：`AIas` 族 DataA1
    pub(crate) attack_speed: f32,
}

impl ItemAbilityBonus {
    /// 全零（非上述六族）= 不入表
    pub(crate) fn is_zero(&self) -> bool {
        self.speed == 0.0
            && self.damage == 0.0
            && self.armor == 0.0
            && self.max_hp == 0.0
            && self.max_mana == 0.0
            && self.attack_speed == 0.0
    }
}

/// w3sim::World 的 backend 适配器（注入 VM）。World 经共享句柄持有
/// （ADR-0010 D：ScriptedGame 持同一 `Rc<RefCell<World>>` 以供投影读面）——
/// 借用合同：**仅在两拍之间借用，泵内不重入**（ADR-0004 take/put 同族）
pub(crate) struct WorldBackend {
    pub(crate) player_layout: crate::PlayerLayout,
    pub(crate) world: std::sync::Arc<std::sync::Mutex<World>>,
    /// 真图地形（w3e 解析结果）；缺席 = 无地形概念，查询族答零值
    pub(crate) terrain: Option<Terrain>,
    /// 写侧地形态台账（2.5）：格(col,row) → (地面地块槽, 变体)；荒芜格 →
    /// 覆盖。查询**先查台账再落 w3e 初值**——w3e.rs「接上后本查询改走动态
    /// 台账」的兑现。单键读写永不迭代（确定性纪律）
    pub(crate) terrain_edits: std::collections::HashMap<(i32, i32), (usize, u8)>,
    pub(crate) blight_edits: std::collections::HashMap<(i32, i32), bool>,
    /// 写侧地形态累计格数（观测计数——combat_events 同款先例）
    pub(crate) terrain_edits_made: u64,
    /// 寻格网格（None = 无 wpm 概念，WALKABILITY 恒 true——不设障）
    pub(crate) pathing: Option<w3jassvm::PathGridWire>,
    /// SetTerrainPathable 覆盖层：格 → 可走性覆盖（v1 仅 WALKABILITY）
    pub(crate) pathable_edits: std::collections::HashMap<(i32, i32), bool>,
    /// 英雄 AI 开关（DoD 终局链 v1）
    pub(crate) hero_ai: bool,
    /// 英雄册（进场链）：槽位 → 世界英雄 id（select 时登记；AI 消费——
    /// 选择圈单位可能因隐藏块 is_hero=false，册是唯一可靠源）
    pub(crate) hero_of: std::collections::HashMap<u8, u32>,
    pub(crate) units: UnitCatalog,
    /// 破坏物模板表（CreateDestructable 族 v1）：kind → hp/遮挡/树判据
    /// ——装配期从破坏物目录快照（feeds.rs register 动态查表真值源）
    pub(crate) destruct_templates:
        std::collections::BTreeMap<[u8; 4], w3jassvm::DestructibleTemplateWire>,
    /// 单位自带技能表副本（115 刀）：spawn 时经 UnitInitialState.
    /// native_abilities 入 VM 册（GetUnitAbilityLevel 出生即真）
    pub(crate) unit_abilities: std::collections::BTreeMap<[u8; 4], Vec<[u8; 4]>>,
    /// 真视半径（119 刀，118 考古兑现）：单位 abilList 含 Adt1（Detect
    /// 被动）时的施法距离（Rng1，哨卫 oeye=1100）。0 = 无真视——
    /// with_abilities 从 ability catalog 提取（装载序在 config/main 前）
    pub(crate) true_sight_radius: f32,
    /// 暴击画像表（本刀→学习型刀）：技能 4CC → 逐级 [(概率, 乘数);4]
    /// （索引 = 级-1）——出生面取 1 级槽，学习面按册上等级取槽
    pub(crate) crit_profiles: std::collections::BTreeMap<i32, [Option<(f32, f32)>; 4]>,
    /// 装备能力加成表（第一百八十六/一百八十七刀）：技能 4CC → 1 级净值
    /// （`AIms` 移速 + `AIat`/`AIde`/`AIml`/`AImm` 四族属性；同列不同域，
    /// 一条技能只命中一族）。消费面 = 随身物品技能码求和
    /// （`unit_item_abilities`），不经出生画像/施法通道
    pub(crate) item_bonuses: std::collections::BTreeMap<i32, ItemAbilityBonus>,
    /// 出生暴击缓存（学习型刀）：世界 id → abilList 首中的出生源——
    /// 遗忘学习源后的回退基线（免重查 typeid）
    pub(crate) born_crit: std::collections::BTreeMap<u32, Option<w3sim::CritProfile>>,
    /// 学习暴击槽（学习型刀）：世界 id → (技能, 等级)。后学覆盖先学
    /// 与出生源（多暴击源叠加规则未证，假设档）；遗忘匹配槽才清
    pub(crate) learned_crit: std::collections::BTreeMap<u32, (i32, u8)>,
    /// 出生点记忆（观测：units_displaced_total 用；只查+计数，不参与模拟）
    pub(crate) spawns: std::collections::HashMap<u32, (f32, f32)>,
    pub(crate) info: std::collections::HashMap<u32, SpawnInfo>,
    /// 引擎 XP 分摊圈半径（misc HeroExpRange 覆盖；默认 melee 1200——
    /// warcraft3.info 实证。DotA=0.0：引擎分摊惰性，脚本自管 XP）
    pub(crate) xp_range: f32,
    /// 累计出生数（观测：与 spawns 图不同**不随 despawn 清位**——真图
    /// 「造了又移除」的 dummy 周期在 bridged 计数上不可见，出生流量是
    /// 唯一诚实信号，3.5 死亡同步起用于 e2e 的倒计时活跃断言）
    pub(crate) spawned_total: u64,
    /// 累计交战事件数（观测：Damage/Died 计数）
    pub(crate) combat_events: u64,
    /// 三围加成键（3.5 换算）：MiscData 五键经 apply_misc 注入；默认 =
    /// 原版缺省假设档（见 [`w3jassvm::AttributeBonusesWire::default`]）
    pub(crate) attr_bonuses: w3jassvm::AttributeBonusesWire,
    /// 上一拍世界事件（ADR-0010 A）：脚本泵→Match 投影的供给面——
    /// advance/advance_with_deaths 每拍覆盖，take_step_events 取走
    pub(crate) step_events: Vec<w3sim::SimEvent>,
    pub(crate) script_events: Vec<w3sim::SimEvent>,
}
