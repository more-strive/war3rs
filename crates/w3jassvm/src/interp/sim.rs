//! 模拟后端桥域：backend 在场时 CreateUnit 同步落模拟世界。
//!
//! 分层契约（对齐 ARCHITECTURE §3 "handle 表 id 语义可插拔"）：VM 持句柄
//! 语义——句柄分配/单位表/事件分发/region 穿越全在既有域，本域**不重写**；
//! backend 持模拟（世界实体/tick/战斗），由桥接 crate 实现（w3bridge，
//! 拥有 w3sim::World）经 [`crate::Interp::set_sim_backend`] 注入，w3jassvm
//! 自身不依赖 w3sim（构建图保持 VM 纯净，语料测试可独立跑）。
//!
//! 创建路径：units 域分配并落表 → 本域 on_unit_created 落世界、初始化对象
//! 状态、建立双向映射 → region enter。回调读到的已经是完整出生状态。
//! backend 缺席时创建钩子空转——保留 units 域独立行为。
//! CreateUnitAtLoc 同径并入（真图出兵走 Blizzard.j 的 CreateNUnitsAtLoc
//! 包装 → 循环 CreateUnitAtLoc，不并它则出兵全空转）。
//!
//! 地形读三件套（GetTerrainType/Variance、IsPointBlighted）也走 backend：
//! 真值是 w3e 地图数据（w3bridge 持有），不是 VM 容器——零值桩溢出真图
//! `-terrain` 扫描的边界就是本分派接上的动机。写侧（SetTerrainType/
//! SetBlight/SetTerrainPathable）后续刀。

use std::collections::HashMap;

use crate::value::{Handle, Value, PLAYER_BASE};
use crate::ExecError;

/// 无主单位的槽位兜底（与 units 域 NEUTRAL_PASSIVE 同值：bj_ 实证 15）
const NEUTRAL_SLOT: u8 = 15;

/// 英雄三围种子（3.5 提交 3 成长喂数）：基值整型（GetHeroStr 读数）、
/// 成长 unreal 原值（VM 侧小数累加器保精）。基值 0/成长 0 是合法态
/// （无目录的假设档），is_hero 与否由 class 位表达
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HeroSeed {
    pub str: i32,
    pub agi: i32,
    pub int: i32,
    pub str_growth: f32,
    pub agi_growth: f32,
    pub int_growth: f32,
}

/// 对象定义给出的出生状态；在 region enter 回调前写入，避免脚本读到零值初态。
#[derive(Debug, Clone)]
pub struct UnitInitialState {
    pub max_life: f32,
    pub max_mana: f32,
    pub initial_mana: f32,
    /// 分类位（IsUnitType 谓词面，分发在 classify 域）
    pub class: super::classify::UnitClassification,
    /// 英雄种子（3.5）：is_hero 且目录有三围时 Some——on_unit_created 急
    /// 建档（基值+成长）；None = 非英雄/无目录（惰性建档全 0 不变）
    pub hero: Option<HeroSeed>,
    /// 出生自带技能（115 刀，uabi→abilList）：on_unit_created 逐个入册
    /// level=1（GetUnitAbilityLevel 出生即真——15 刀册系统的补全；
    /// 被动/暴击管线的地基）。空 = 无自带（引擎无技能单位）
    pub native_abilities: Vec<i32>,
}

/// 世界侧一次死亡的回报（3.5 死亡同步链）：世界战斗打死单位时由 backend
/// 经 [`SimBackend::advance_with_deaths`] 上报，宿主泵转交
/// [`crate::Interp::sync_world_deaths`] 翻死 VM 单位（kill + 死亡事件）。
/// victim/killer 都是**世界实体 id**（killer 无主/自灭为 None）。
/// grants = 击杀 XP 授予名单（melee 分摊由桥算好：(英雄世界 id, XP)，
/// 提交 2 起 sync 逐条走 hero 域 grant_xp——与 AddHeroXP 同径含升级点火）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldDeath {
    pub victim: u32,
    pub killer: Option<u32>,
    pub grants: Vec<(u32, i32)>,
}

/// 世界侧一次施法相位的回报（3.3 施法管线）：世界施法状态机经
/// [`SimBackend::spell_events`] 上报，宿主泵转交 [`crate::Interp::fire_spell_event`]
/// 五相位分发。caster/target 都是**世界实体 id**；phase 序 0..=4 =
/// Channel/Cast/Effect/Finish/Endcast（与 `w3sim::CastPhase::tag` 同值——
/// 双 crate 同值集，classify 格局）；mana_after 供宿主同步 VM 法力记账。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldSpell {
    pub caster: u32,
    pub ability: i32,
    pub phase: u8,
    pub target: Option<u32>,
    pub x: f32,
    pub y: f32,
    pub mana_after: f32,
}

/// 施法画像的线上形（3.3）：桥从对象数据逐级转换注入（秒 → tick 量化
/// 在桥侧做完——ADR-0005 纪律）。缺省 `Default` 之外的字段全零 = 不限制
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AbilityProfileWire {
    pub ability: i32,
    pub level: u8,
    pub cast_point: u32,
    pub mana_cost: f32,
    pub cooldown: u32,
    pub range: f32,
    /// 目标语表位集（112 刀 v1：只消费队伍面三族位，与 w3objdata
    /// TARGET_* 同值——双 crate 同值集先例；0 = 不限制）
    pub targets: u32,
}

/// buff 画像的线上形（3.11c）：AbilityData 的 abuf（buff 表）+ ahdu/adur
/// 双轨时长，桥逐级量化注入。`effects` 每条 = (buff 4CC, 非英雄 tick,
/// 英雄 tick, 移速保留系数, 攻速保留系数)——轨的选择在世界施加时刻按
/// 目标英雄性挑（AHtb 非英雄 5s/英雄 3s 语料锚）。第 4/5 位 = 减速
/// 效果码刀（+107 攻速侧）：该条施加时携带的移速/攻速保留系数
/// （0.6 = 保留 60% 原速；None = 无该面减速——系数与分类都挂 ability
/// 侧[order=slow 族]，DotA 自定义 buff 码全变令码白名单不适用，探针
/// 定案记档）
#[derive(Debug, Clone, PartialEq)]
pub struct BuffProfileWire {
    pub ability: i32,
    pub level: u8,
    pub effects: Vec<BuffEffectWire>,
}

/// buff 效果条目的线上形（BuffProfileWire.effects 元素）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuffEffectWire {
    /// buff 4CC（原样 i32）
    pub buff: i32,
    /// 非英雄轨时长（tick）
    pub normal_ticks: u32,
    /// 英雄轨时长（tick）
    pub hero_ticks: u32,
    /// 移速保留系数（None = 无减速面）
    pub move_factor: Option<f32>,
    /// 攻速保留系数（None = 无攻速面，107 刀）
    pub attack_factor: Option<f32>,
    /// 施加隐身（110 刀 buff 临时隐身）：order==windwalk 族条目置位
    /// ——施加即时隐、buff 过期无源不复隐（探针：22 技码 14 自定义，
    /// 码白名单不适用，与 slow 同判据挂 ability 侧）
    pub invis: bool,
}

/// buff 生命周期事件（3.11c，世界→VM 回灌）：gained = true 获得（施法
/// Effect 相位施加）/ false 过期。桥按 buff 码分类消费（眩晕 →
/// `set_world_stunned`，`IsUnitType(STUNNED)` 真值源）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldBuffEvent {
    pub unit: u32,
    pub buff: i32,
    pub gained: bool,
}

/// 世界拍事件镜像（ADR-0010 A：脚本泵 → Match 投影）：`w3sim::SimEvent`
/// 的无损跨界形——trait 边界不能引用 w3sim 类型。kind: 0=Damage、1=Died；
/// Died 用 source=unit、target=killer（哨兵 0 = None）、带 x/y；
/// Damage 用 source/target/amount
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepEventWire {
    pub kind: u8,
    pub source: u32,
    pub target: u32,
    pub amount: u32,
    pub x: f32,
    pub y: f32,
}

/// 三围加成键的线上形（3.5 三围换算，75 刀数据半边的消费面）：桥从
/// MiscData 八键组装注入（96 刀起含 regen/攻速三键）；`Default` = 原版
/// 缺省**假设档**（引擎底表 Units\Misc.txt 本机 MPQ 缺席，社区口径
/// 「每敏捷 0.3 护甲」）——DotA 覆盖层实测值优先
/// （19/13/-1.0/0.14/0/0.03/0.01/0.04）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttributeBonusesWire {
    /// StrHitPointBonus：每点力量加 HP
    pub str_hit_point: f32,
    /// IntManaBonus：每点智力加 MP
    pub int_mana: f32,
    /// AgiDefenseBase：敏捷护甲底（DotA=-1.0）
    pub agi_defense_base: f32,
    /// AgiDefenseBonus：每点敏捷加护甲（原版假设 0.3）
    pub agi_defense_bonus: f32,
    /// AgiMoveBonus：每点敏捷加移速（DotA=0.0 即关）
    pub agi_move: f32,
    /// StrRegenBonus：每点力量加 HP 回复/秒（原版社区口径 0.05；DotA=0.03）
    /// ——世界侧回复拍消费（96 刀）
    pub str_regen: f32,
    /// AgiAttackSpeedBonus：每点敏捷加攻速系数（原版社区口径 0.02 =
    /// 每点 +2%；DotA=0.01）——冷却/攻击点/后摇同系数缩放（96 刀）
    pub agi_attack_speed: f32,
    /// IntRegenBonus：每点智力加 MP 回复/秒（原版社区口径 0.05；DotA=0.04）
    /// ——世界侧回复拍消费（96 刀）
    pub int_regen: f32,
}

impl Default for AttributeBonusesWire {
    fn default() -> Self {
        Self {
            str_hit_point: 25.0,
            int_mana: 15.0,
            agi_defense_base: 0.0,
            agi_defense_bonus: 0.3,
            agi_move: 0.0,
            str_regen: 0.05,
            agi_attack_speed: 0.02,
            int_regen: 0.05,
        }
    }
}

/// 模拟后端：CreateUnit 等世界效应的落点，桥接 crate 实现。
/// owner = 玩家槽位 0..=15（player 句柄减 PLAYER_BASE）。
/// 寻格网格的中性跨界形态（桥 → SimBackend；w3map 不进 VM 依赖图）
#[derive(Debug, Clone)]
pub struct PathGridWire {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
    pub left: f32,
    pub bottom: f32,
}

pub trait SimBackend {
    /// CreateUnit 的世界侧效应；返回世界实体 id（进双向映射表）
    fn spawn_unit(&mut self, owner: u8, typeid: i32, x: f32, y: f32, face: f32) -> u32;
    /// 世界推进一步（宿主每泵时钟前后调用；无世界时间概念的后端空转）
    fn advance(&mut self);
    /// 世界推进一步并回报本步死亡（世界→VM 死亡同步链的供给面，3.5）。
    /// 默认实现 = advance 且不回报——无死亡同步概念的后端保持旧语义
    fn advance_with_deaths(&mut self) -> Vec<WorldDeath> {
        self.advance();
        Vec::new()
    }
    /// 脚本侧 KillUnit/RemoveUnit 的世界侧效应：按世界 id 移除实体
    /// （见 `on_unit_killed`——双向映射在 VM 侧清）。默认 false =
    /// 与零值桩行为一致——无世界概念的后端不破坏缺席链路
    fn despawn_unit(&mut self, _unit: u32) -> bool {
        false
    }
    /// 未接对象目录/未知 rawcode 返回 None，沿用独立 VM 的零值状态。
    fn unit_initial_state(&mut self, _typeid: i32) -> Option<UnitInitialState> {
        None
    }
    /// 地形查询族（GetTerrainType/Variance、IsPointBlighted 的世界侧真值）。
    /// 默认零值 = 与零值桩行为一致——无地形概念的后端不破坏缺席链路
    fn terrain_type_at(&mut self, _x: f32, _y: f32) -> i32 {
        0
    }
    fn terrain_variance_at(&mut self, _x: f32, _y: f32) -> i32 {
        0
    }
    fn point_blighted(&mut self, _x: f32, _y: f32) -> bool {
        false
    }
    /// 写侧地形态（2.5）——`SetTerrainType` 六参实证（common.j）：
    /// area/shape 由后端解释（v1 假设档：area=0 单格、>0 方刷边长 2·area+1，
    /// shape 未消费记档）。默认 no-op = 与零值桩行为一致
    fn set_terrain_type(
        &mut self,
        _x: f32,
        _y: f32,
        _terrain: i32,
        _variation: i32,
        _area: i32,
        _shape: i32,
    ) {
    }
    /// SetBlight 族四变体归两面：圆域（SetBlight/Loc）与格域（Point/Rect）。
    /// owner 形参不分层——单荒芜层（IsPointBlighted 无主问询，记档）。
    /// 默认 no-op
    fn set_blight(&mut self, _x: f32, _y: f32, _radius: f32, _on: bool) {}
    fn set_blight_cell(&mut self, _x: f32, _y: f32, _on: bool) {}
    fn set_blight_rect(&mut self, _x0: f32, _y0: f32, _x1: f32, _y1: f32, _on: bool) {}
    /// 可走性查询（2.5 收官件——IsTerrainPathable 的世界侧真值）。
    /// code 为 PATHING_TYPE_* 码（1.27 实证 0..=7）。默认 true =
    /// 无寻格概念的后端不设障（与旧零值桩 false 的差是语义修正——
    /// 桥挂网格前可走性恒假会令真图脚本全走不可走分支）
    fn terrain_pathable(&mut self, _x: f32, _y: f32, _code: i32) -> bool {
        true
    }
    /// SetTerrainPathable 写面（v1 仅 WALKABILITY 有网格语义，其余码 no-op 记档）
    fn set_terrain_pathable(&mut self, _x: f32, _y: f32, _code: i32, _on: bool) {}
    /// 英雄 AI 开关（DoD 终局链 v1，宿主编排能力）：开 = 每个决策拍
    /// （20 tick）对每队最早建活英雄下发 attack-move 至敌方古树。
    /// 默认空转 = 无 AI 概念的后端不破坏缺席链路
    fn set_hero_ai(&mut self, _on: bool) {}
    /// 玩家选中单位（英雄进场链）：VM 点火 + 世界侧英雄册登记
    /// （hero_of[player] = world_id——选择圈单位可能因隐藏块缺 is_hero，
    /// AI 以册为准）。默认空转
    fn player_selected(&mut self, _player: u8, _unit: u32) {}
    /// 单位改主落世界（SetUnitOwner，91 刀 DotA 选人归属链）：世界实体
    /// owner 落位 + 阵营随主。默认空转
    fn set_unit_owner(&mut self, _unit: u32, _owner: u8) {}
    /// 英雄三围变化落世界（升级成长跟随，97 刀）：桥按**当前**三围重算
    /// 世界定义（派生位/回复/攻速全链）并换装（含时序画像重缩放）。
    /// 返回派生读数 `(max_life, max_mana)` 供 VM 侧同步读数；默认 None =
    /// 无目录概念的后端空转（VM 记账面仍已更新）
    fn hero_stats_changed(
        &mut self,
        _world_id: u32,
        _typeid: i32,
        _str: f32,
        _agi: f32,
        _int: f32,
    ) -> Option<(f32, f32)> {
        None
    }
    /// AI 决策拍（ScriptedGame::step 世界拍后调）。默认空转
    fn hero_ai_step(&mut self) {}
    /// 世界判胜读面（kind=Ancient 死亡后置位）。默认 None
    fn world_winner(&mut self) -> Option<u8> {
        None
    }

    /// 世界终位哈希（长程确定性观测——DoD 长泵双跑断言用）。默认 0 =
    /// 无世界概念的后端（合成测试桩不参与确定性验收）
    fn world_hash(&mut self) -> u64 {
        0
    }
    /// 注入寻格网格（2.5 收官件）：格 32 单位、1 = 可走——桥从
    /// w3map::WalkGrid 转换（AbilityProfileWire 同款跨界先例）。
    /// 默认空转 = 不设障
    fn set_pathing_grid(&mut self, _grid: PathGridWire) {}

    /// 写侧地形态累计格数（观测：2.5 恢复链 e2e 断言用）。默认 0
    fn terrain_edits_total(&mut self) -> u64 {
        0
    }
    /// 指令族（命令上下文 2.3）：单位/目标用**世界实体 id**（VM 侧已由
    /// world_of 映射好）。默认 false = 与零值桩行为一致——无世界指令概念
    /// 的后端不破坏缺席链路
    fn order_move(&mut self, _unit: u32, _x: f32, _y: f32) -> bool {
        false
    }
    fn order_attack(&mut self, _unit: u32, _target: u32) -> bool {
        false
    }
    fn order_stop(&mut self, _unit: u32) -> bool {
        false
    }
    /// 攻击移动（"attack"/"smart" 指向地面）：goal + 逐 tick 自动索敌，
    /// 目标死后恢复行军——DotA 兵线行为
    fn order_attack_move(&mut self, _unit: u32, _x: f32, _y: f32) -> bool {
        false
    }
    /// 观测：世界累计交战事件数（Damage/Died）。coverage/e2e 验证兵线
    /// 真的接触的信号——默认 0（无世界概念的后端不破坏缺席链路）
    fn combat_events_total(&mut self) -> u64 {
        0
    }
    /// 观测：离出生点超过 4 寻路格（128 单位）的单位数——兵线开拔信号
    fn units_displaced_total(&mut self) -> u64 {
        0
    }
    /// 观测：累计单位出生数（**不随移除清位**——「造了又移除」的 dummy
    /// 周期在 bridged 计数上不可见，出生流量是唯一诚实信号）
    fn units_spawned_total(&mut self) -> u64 {
        0
    }
    /// 引擎 XP 分摊圈半径（gameplay constants 的 HeroExpRange 覆盖；
    /// 默认 1200——warcraft3.info 实证 melee 默认。DotA=0.0 即引擎分摊
    /// 惰性，脚本自管 XP）。无 XP 概念的后端空转
    fn set_hero_xp_range(&mut self, _range: f32) {}
    /// 宿主驱动的施法（3.3）：单位/目标用**世界实体 id**，level = 施放
    /// 等级（桥从 VM 技能册取）。默认 false = 与零值桩行为一致——
    /// 无施法概念的后端不破坏缺席链路
    fn cast_ability(
        &mut self,
        _unit: u32,
        _ability: i32,
        _level: u8,
        _target: Option<u32>,
        _point: Option<(f32, f32)>,
    ) -> bool {
        false
    }
    /// 取走累积的施法相位事件（宿主泵每步后调；取走即清）。
    /// 默认空 = 与零值桩行为一致
    fn spell_events(&mut self) -> Vec<WorldSpell> {
        Vec::new()
    }
    /// 注入施法画像（桥把对象数据的逐级画像量化后喂给世界）。
    /// 默认空转
    fn set_ability_profiles(&mut self, _profiles: Vec<AbilityProfileWire>) {}
    /// 注入 buff 画像（3.11c，abuf/ahdu → 世界）。默认空转 = 该后端
    /// 无 buff 概念，缺席链路不破坏
    fn set_buff_profiles(&mut self, _profiles: Vec<BuffProfileWire>) {}
    /// 取走累积的 buff 生命周期事件（3.11c；取走即清）。默认空
    fn buff_events(&mut self) -> Vec<WorldBuffEvent> {
        Vec::new()
    }
    /// 注入三围加成键（3.5 三围换算，75 刀数据半边的消费面）。
    /// 默认空转 = 该后端无三围换算概念，缺席链路不破坏
    fn set_attribute_bonuses(&mut self, _bonuses: AttributeBonusesWire) {}
    /// 真视半径注入（119 刀，118 考古兑现）：Adt1（Detect 被动）的施法
    /// 距离——桥 with_abilities 提取，spawn 装配时进 Def.true_sight。
    /// 默认空转 = 无目录概念的后端
    fn set_true_sight_radius(&mut self, _radius: f32) {}
    /// 取走上一拍的世界事件镜像（ADR-0010 A：脚本泵 → Match 投影；
    /// 取走即清）。默认空 = 无世界事件概念的后端不破坏缺席链路
    fn take_step_events(&mut self) -> Vec<StepEventWire> {
        Vec::new()
    }
}

/// 桥接状态（Interp 字段）。两张映射只查不遍历——确定性纪律同 sched/units。
/// 键用裸 u32（句柄 id / 世界 id），不给 Handle 造 Hash 依赖
pub(crate) struct SimBridge {
    pub(crate) backend: Option<Box<dyn SimBackend>>,
    /// VM 句柄 id → 世界实体 id
    pub(crate) world_of: HashMap<u32, u32>,
    /// 世界实体 id → VM 句柄 id
    pub(crate) handle_of: HashMap<u32, u32>,
    /// ConvertPathingType memo（码↔柄双向——IsTerrainPathable 的参数解码与
    /// 常量 == 惯用法；players Convert 族同款，只查不迭代）
    pub(crate) pathing_h: HashMap<i32, u32>,
    pub(crate) pathing_c: HashMap<u32, i32>,
    /// 技能 order 串表（3.11b）：技能 4CC → 施法命令串（aord=Order 真值，
    /// 如 AHtb="thunderbolt"）。Issue*Order 字符串路由的技能匹配源——
    /// 只查不遍历（确定性纪律）；桥 with_abilities 注入
    pub(crate) ability_orders: HashMap<i32, String>,
}

impl SimBridge {
    pub(crate) fn new() -> Self {
        Self {
            backend: None,
            world_of: HashMap::new(),
            handle_of: HashMap::new(),
            pathing_h: HashMap::new(),
            pathing_c: HashMap::new(),
            ability_orders: HashMap::new(),
        }
    }
}

impl Default for SimBridge {
    fn default() -> Self {
        Self::new()
    }
}

/// 桥域公开 API（3.3 施法管线的宿主面）：id 映射 / 技能册等级 /
/// 世界法力同步——全部经 [`SimBridge`] 只查表，不新增 VM 状态。
impl<'a> crate::Interp<'a> {
    /// VM 句柄 → 世界实体 id（未桥接单位/摆件 = None）
    pub fn world_id_of(&self, unit: crate::value::Handle) -> Option<u32> {
        self.sim.world_of.get(&unit.0).copied()
    }

    /// 世界实体 id → VM 句柄（回灌事件时反向映射）
    pub fn handle_of_world(&self, world: u32) -> Option<crate::value::Handle> {
        self.sim
            .handle_of
            .get(&world)
            .map(|h| crate::value::Handle(*h))
    }

    /// 技能册等级查询（abilities 域记账面）：未学 = 0。宿主施法前的
    /// 「已学」闸——DotA 语境不施放未学技能
    pub fn ability_level(&self, unit: crate::value::Handle, ability: i32) -> i32 {
        let Some(u) = self.units.get(unit) else {
            return 0;
        };
        u.abilities
            .iter()
            .find(|a| a.code == ability)
            .map(|a| a.level)
            .unwrap_or(0)
    }

    /// 世界侧法力同步（持续状态同步首笔）：按世界 id 找句柄写 states
    /// 记账面——GetUnitState(MANA) 自此与世界一致。无映射/无单位空转
    pub fn set_world_mana(&mut self, world: u32, mana: f32) {
        if let Some(h) = self.sim.handle_of.get(&world).copied() {
            if let Some(u) = self.units.get_mut(crate::value::Handle(h)) {
                u.set_state(super::states::MANA, mana);
            }
        }
    }

    /// 世界侧眩晕同步（3.11c）：buff 生命周期事件回灌——`IsUnitType(
    /// STUNNED)` 的真值源（classify 谓词读单位记录此位）。无映射/无
    /// 单位空转。世界侧门控在 w3sim（buff 域），本面只管脚本可见性
    pub fn set_world_stunned(&mut self, world: u32, stunned: bool) {
        if let Some(h) = self.sim.handle_of.get(&world).copied() {
            if let Some(u) = self.units.get_mut(crate::value::Handle(h)) {
                u.stunned = stunned;
            }
        }
    }

    /// 注入技能 order 串表（3.11b）：技能 4CC → 施法命令串（aord=Order，
    /// 桥从 AbilityCatalog 拷贝）。Issue*Order 字符串路由的技能匹配源——
    /// 与视点槽同纪律：初始化参数，不进逐 tick 世界哈希。空串/空表不注入
    pub fn set_ability_orders(&mut self, orders: impl IntoIterator<Item = (i32, String)>) {
        self.sim.ability_orders.clear();
        for (ability, order) in orders {
            if !order.is_empty() {
                self.sim.ability_orders.insert(ability, order);
            }
        }
    }
}

/// 域分派。None = 不受理（backend 缺席或本域未接的名字——直通后续域）
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    // ConvertPathingType 是纯 VM memo（players/events Convert 族同款）——
    // 必须在 backend 门**之前**：真图 PATHING_TYPE_* 全局常量在 init_globals
    // 期初始化，彼时桥尚未挂（顺序：load → init_globals → set_sim_backend
    // → config/main）；门后放会令常量全 null
    if name == "ConvertPathingType" {
        let code = match args.first() {
            Some(Value::Int(v)) => *v,
            _ => 0,
        };
        let h = match it.sim.pathing_h.get(&code) {
            Some(&h) => Handle(h),
            None => {
                let h = it.alloc_handle();
                it.sim.pathing_h.insert(code, h.0);
                it.sim.pathing_c.insert(h.0, code);
                h
            }
        };
        return Some(Ok(Value::Handle(h)));
    }

    it.sim.backend.as_ref()?; // backend 缺席 = 本域不受理（借用即弃，只做判空）
                              // 地形读三件套（写侧 SetTerrainType/SetBlight 是后续刀，仍是零值桩）：
                              // 真值在 backend（w3bridge 持 w3e 数据）；签名 x,y 两实参
    if matches!(
        name,
        "GetTerrainType" | "GetTerrainVariance" | "IsPointBlighted"
    ) {
        let (x, y) = (
            args.first().map_or(0.0, Value::as_num),
            args.get(1).map_or(0.0, Value::as_num),
        );
        let mut backend = it.sim.backend.take().expect("checked above");
        let v = match name {
            "GetTerrainType" => Value::Int(backend.terrain_type_at(x, y)),
            "GetTerrainVariance" => Value::Int(backend.terrain_variance_at(x, y)),
            _ => Value::Bool(backend.point_blighted(x, y)),
        };
        it.sim.backend = Some(backend);
        return Some(Ok(v));
    }

    // —— 寻格三件（2.5 收官件）：ConvertPathingType memo（同码同柄，==
    // 常量本体惯用法）+ IsTerrainPathable 读 + SetTerrainPathable 写。
    // 码经 memo 反查；坏柄/解码不出 → WALKABILITY(1) 假设档（零值桩时代
    // pathingtype 恒 null，脚本传进来的只有真常量柄——解码不出属异常输入）
    if matches!(
        name,
        "ConvertPathingType" | "IsTerrainPathable" | "SetTerrainPathable"
    ) {
        let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
        let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
        match name {
            "IsTerrainPathable" => {
                let code = args
                    .get(2)
                    .and_then(Value::as_handle)
                    .and_then(|h| it.sim.pathing_c.get(&h.0).copied())
                    .unwrap_or(1);
                let mut backend = it.sim.backend.take().expect("checked above");
                let v = backend.terrain_pathable(num(0), num(1), code);
                it.sim.backend = Some(backend);
                return Some(Ok(Value::Bool(v)));
            }
            _ => {
                let code = args
                    .get(2)
                    .and_then(Value::as_handle)
                    .and_then(|h| it.sim.pathing_c.get(&h.0).copied())
                    .unwrap_or(1);
                let mut backend = it.sim.backend.take().expect("checked above");
                backend.set_terrain_pathable(num(0), num(1), code, flag(3));
                it.sim.backend = Some(backend);
                return Some(Ok(Value::Null));
            }
        }
    }

    // —— 物品主动使用（3.4 收尾）：UnitUseItem×3——物品 4CC 查名册**首技能**
    // （v1 假设档：多技能取首个、等级恒 1——DotA 物品主动皆 1 级；充能不
    // 消费、在包性不查，记档）→ 直入 3.3 世界施法闸 cast_ability（不经
    // 技能册等级闸——物品授予不走 UnitAddAbility，技能册查不到是常态而非
    // 未学）。目标为 widget 基型：非单位句柄无世界映射 → None（如实不施）
    if matches!(
        name,
        "UnitUseItem" | "UnitUseItemPoint" | "UnitUseItemTarget"
    ) {
        let handle = |i: usize| args.get(i).and_then(Value::as_handle);
        let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
        let ability = handle(1)
            .and_then(|h| it.item.type_id_of(h))
            .and_then(|t| it.item.info_of(t))
            .and_then(|i| i.ability_ids.first().copied());
        let unit = handle(0).and_then(|u| it.sim.world_of.get(&u.0).copied());
        if let (Some(unit), Some(ability)) = (unit, ability) {
            let (target, point) = match name {
                "UnitUseItem" => (None, None),
                "UnitUseItemPoint" => (None, Some((num(2), num(3)))),
                _ => (
                    handle(2).and_then(|t| it.sim.world_of.get(&t.0).copied()),
                    None,
                ),
            };
            let mut backend = it.sim.backend.take().expect("checked above");
            backend.cast_ability(unit, ability, 1, target, point);
            it.sim.backend = Some(backend);
        }
        return Some(Ok(Value::Null));
    }

    // —— 写侧地形（2.5）：SetTerrainType 六参（x,y,terrainType,variation,
    // area,shape——common.j 实证）+ SetBlight 族四变体（owner 形参不分层：
    // 单荒芜层，IsPointBlighted 无主问询记档；Loc/Rect 变体借几何域句柄
    // 取位）。SetTerrainPathable（wpm 寻路面）与 SetWaterBaseColor（interp
    // 壳面）仍留桩记档——v1 范围外
    if matches!(
        name,
        "SetTerrainType" | "SetBlight" | "SetBlightPoint" | "SetBlightLoc" | "SetBlightRect"
    ) {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(v)) => *v,
            _ => 0,
        };
        let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
        let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
        let handle = |i: usize| args.get(i).and_then(Value::as_handle);
        let mut backend = it.sim.backend.take().expect("checked above");
        match name {
            "SetTerrainType" => {
                backend.set_terrain_type(num(0), num(1), int(2), int(3), int(4), int(5))
            }
            "SetBlight" => backend.set_blight(num(1), num(2), num(3), flag(4)),
            "SetBlightPoint" => backend.set_blight_cell(num(1), num(2), flag(3)),
            "SetBlightLoc" => {
                // loc 句柄取位（2.5 首个 loc 消费面；null/坏柄落 (0,0) 假设档）
                let (x, y) = handle(1)
                    .and_then(|h| it.geom.loc_get(h))
                    .unwrap_or((0.0, 0.0));
                backend.set_blight(x, y, num(2), flag(3));
            }
            _ => {
                if let Some(r) = handle(1).and_then(|h| it.geom.rect_get(h)) {
                    backend.set_blight_rect(r.minx, r.miny, r.maxx, r.maxy, flag(2));
                }
            }
        }
        it.sim.backend = Some(backend);
        return Some(Ok(Value::Null));
    }

    // —— 指令族（命令上下文 2.3，v1 = 四个字符串变体；ById/Instant/Build
    // 留零值桩——诚实留在桩册）。参数序：单位句柄、指令串、（点/位置/目标）。
    // 指令串大小写敏感、未识指令如实 false（war3 对单位不能接受的指令亦
    // 返 false——假设档：未逐一逆向，按字面匹配）。
    if let Some(order) = name.strip_prefix("Issue").and_then(|n| {
        // IssuePointOrder / IssuePointOrderLoc / IssueTargetOrder / IssueImmediateOrder
        // （ById 后缀的整型指令变体不在此列——仍在桩册）
        match n {
            "PointOrder" | "PointOrderLoc" | "TargetOrder" | "ImmediateOrder" => Some(n),
            _ => None,
        }
    }) {
        let handle = args.first().and_then(Value::as_handle);
        let unit = handle.and_then(|h| it.sim.world_of.get(&h.0).copied());
        let order_str = match args.get(1) {
            Some(Value::Str(s)) => s.as_ref(),
            _ => "",
        };
        // 点坐标：PointOrder 直接实参；PointOrderLoc 从几何域位置表读
        // （对齐 units 域 CreateUnitAtLoc 的 loc_get 读法；坏柄 → (0,0)）
        let point = if order == "PointOrder" {
            Some((
                args.get(2).map_or(0.0, Value::as_num),
                args.get(3).map_or(0.0, Value::as_num),
            ))
        } else if order == "PointOrderLoc" {
            args.get(2)
                .and_then(Value::as_handle)
                .and_then(|l| it.geom.loc_get(l))
        } else {
            None
        };
        let target = if order == "TargetOrder" {
            args.get(2).and_then(Value::as_handle).and_then(|h| {
                // 目标是 widget 基型：非单位句柄（物品/可破坏物）无世界映射 → None
                it.sim.world_of.get(&h.0).copied()
            })
        } else {
            None
        };
        let Some(unit) = unit else {
            return Some(Ok(Value::Bool(false))); // 未桥接单位（backend 后挂/摆件）
        };
        let mut backend = it.sim.backend.take().expect("checked above");
        let ok = match order {
            _ if order_str == "stop" && order == "ImmediateOrder" => backend.order_stop(unit),
            _ if (order_str == "attack" || order_str == "smart") && order == "TargetOrder" => {
                match target {
                    Some(t) => backend.order_attack(unit, t),
                    None => false,
                }
            }
            _ if (order_str == "attack" || order_str == "smart")
                && (order == "PointOrder" || order == "PointOrderLoc") =>
            {
                match point {
                    Some((x, y)) => backend.order_attack_move(unit, x, y),
                    None => false,
                }
            }
            _ if order_str == "move" && (order == "PointOrder" || order == "PointOrderLoc") => {
                match point {
                    Some((x, y)) => backend.order_move(unit, x, y),
                    None => false,
                }
            }
            // 技能 order 串路由（3.11b）：基础命令四串之外，查单位技能册的
            // 已学技能 × 注入的 order 串表（aord=Order 真值，如 "thunderbolt"），
            // 命中即施法——真图脚本施法惯用入口（字符串形态；数字 ById 的
            // order id 表在引擎二进制，留桩诚实记档）。等级 = 技能册等级；
            // 同一串多技能取「技能添加序首个」（假设档）
            _ => {
                let skill = handle.and_then(|h| {
                    it.units.get(h).and_then(|u| {
                        u.abilities
                            .iter()
                            .find(|entry| {
                                it.sim
                                    .ability_orders
                                    .get(&entry.code)
                                    .is_some_and(|s| s == order_str)
                            })
                            .map(|entry| (entry.code, entry.level))
                    })
                });
                match skill {
                    Some((ability, level)) if level > 0 => backend.cast_ability(
                        unit,
                        ability,
                        level.clamp(0, i32::from(u8::MAX)) as u8,
                        target,
                        point,
                    ),
                    _ => false,
                }
            }
        };
        it.sim.backend = Some(backend);
        return Some(Ok(Value::Bool(ok)));
    }
    None
}

/// 单位表落表后、region enter 前调用；创建、默认状态与双向映射在回调前就绪。
pub(crate) fn on_unit_created(it: &mut super::Interp<'_>, handle: Handle) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    let unit = it.units.get(handle).expect("创建后调用");
    let owner_slot = match unit.owner.0.checked_sub(PLAYER_BASE) {
        Some(slot) => slot.min(15) as u8,
        _ => NEUTRAL_SLOT,
    };
    let world_id = backend.spawn_unit(owner_slot, unit.typeid, unit.x, unit.y, unit.face);
    let initial = backend.unit_initial_state(unit.typeid);
    it.sim.backend = Some(backend);
    it.sim.world_of.insert(handle.0, world_id);
    it.sim.handle_of.insert(world_id, handle.0);
    if let Some(initial) = initial {
        if let Some(hero_seed) = initial.hero {
            super::hero::seed(it, handle, &hero_seed);
        }
        let unit = it.units.get_mut(handle).expect("创建后调用");
        unit.life = initial.max_life;
        unit.max_life = initial.max_life;
        unit.max_mana = initial.max_mana;
        unit.mana = initial.initial_mana.min(initial.max_mana);
        unit.class = initial.class;
        // 出生自带技能入册（115 別）：level=1、同 UnitAddAbility 形
        //（permanent 假设档 false——引擎变身保留语义未证）
        for code in initial.native_abilities {
            if !unit.abilities.iter().any(|a| a.code == code) {
                unit.abilities.push(super::units::AbilityEntry {
                    code,
                    level: 1,
                    permanent: false,
                });
            }
        }
    }
}

/// 单位表 kill/remove 之后调用（3.5 双向死亡同步的 VM→世界腿）：
/// 世界实体移除 + 双向映射清理。世界侧可能已自行移除（世界击杀后
/// sync_world_deaths 先清过映射）——despawn 返 false 不视为错误。
/// backend 缺席 = 空转（独立 VM 行为不变）
pub(crate) fn on_unit_killed(it: &mut super::Interp<'_>, handle: Handle) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    if let Some(world_id) = it.sim.world_of.remove(&handle.0) {
        it.sim.handle_of.remove(&world_id);
        backend.despawn_unit(world_id);
    }
    it.sim.backend = Some(backend);
}

/// VM 侧 SetUnitOwner 落世界（91 刀：DotA 选人归属链——ZO1 把十英雄
/// 逐个改主到玩家，此前零值桩吞掉令脚本世界所有权闸全关）。
/// backend 缺席/无世界映射 = 空转（VM 记账面仍已更新）
pub(crate) fn on_unit_owner(it: &mut super::Interp<'_>, handle: Handle, owner_slot: u8) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    if let Some(&world_id) = it.sim.world_of.get(&handle.0) {
        backend.set_unit_owner(world_id, owner_slot);
    }
    it.sim.backend = Some(backend);
}

/// 英雄三围变化落两侧（升级成长跟随，97 刀）：世界定义换装（桥按当前
/// 三围重算派生位/回复/攻速全链）+ VM 读数同步（max 随差量平移当前值）。
/// 点火面：advance_levels（升级成长后、英雄升级事件前——handler 读到的
/// MAX_LIFE 已含本级成长）/ Set 三围写侧 / revive（世界重生按基值重套后
/// 以成长值覆回）。建档缺席（非英雄/未播种）或未桥接 = 空转
pub(crate) fn on_hero_stats(it: &mut super::Interp<'_>, handle: Handle) {
    let Some((str, agi, int)) = super::hero::stats(it, handle) else {
        return;
    };
    let Some(unit) = it.units.get(handle) else {
        return;
    };
    let typeid = unit.typeid;
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    let derived = it.sim.world_of.get(&handle.0).and_then(|&world_id| {
        backend.hero_stats_changed(world_id, typeid, str as f32, agi as f32, int as f32)
    });
    it.sim.backend = Some(backend);
    let Some((max_life, max_mana)) = derived else {
        return;
    };
    let Some(u) = it.units.get_mut(handle) else {
        return;
    };
    // VM 读数同步：与世界侧 apply_hero_growth 同语义——上限涨则当前随涨
    // （war3 升级手感）、缩则钳；死亡只换上限不涨当前（复活全额重套）
    let d_hp = max_life - u.max_life;
    u.max_life = max_life;
    if u.alive {
        u.life = if d_hp >= 0.0 {
            (u.life + d_hp).min(max_life)
        } else {
            u.life.min(max_life)
        };
    } else {
        u.life = u.life.min(max_life);
    }
    let d_mp = max_mana - u.max_mana;
    u.max_mana = max_mana;
    if u.alive {
        u.mana = if d_mp >= 0.0 {
            (u.mana + d_mp).min(max_mana).max(0.0)
        } else {
            u.mana.min(max_mana)
        };
    } else {
        u.mana = u.mana.min(max_mana);
    }
}

/// 世界死亡同步（世界→VM 腿，宿主泵在 advance_with_deaths 后经
/// [`crate::Interp::sync_world_deaths`] 调）：victim 经反向映射翻死 VM
/// 单位——走 units::kill + fire_unit_death 既有链（DotA 死亡系统的
/// 点火面自此看到世界击杀）；随后逐条应用 grants（击杀 XP：hero 域
/// grant_xp——Suspend 门/重算/升级点火与 AddHeroXP 同径）。未映射
/// （未桥接/已移除）或已死 = 空转；按回报序应用（世界事件序确定）
pub(crate) fn sync_world_deaths(
    it: &mut super::Interp<'_>,
    deaths: Vec<WorldDeath>,
) -> Result<(), ExecError> {
    for d in deaths {
        let Some(&h) = it.sim.handle_of.get(&d.victim) else {
            continue;
        };
        let h = Handle(h);
        if it.units.kill(h) {
            // 世界击杀的击杀者：killer 世界 id 经反向映射取句柄（击杀者
            // 已被同步清理/未桥接 → None，GetKillingUnit 答 null——如实）
            let killer_handle = d
                .killer
                .and_then(|k| it.sim.handle_of.get(&k))
                .copied()
                .map(Handle);
            // 世界侧实体已在 step 清理拍移除——despawn 返 false 属预期，
            // 这里复用同一钩子做映射清理，与 KillUnit 路径同构
            on_unit_killed(it, h);
            super::events::fire_unit_death(it, h, killer_handle)?;
        }
        for (hero_id, xp) in d.grants {
            if let Some(&hh) = it.sim.handle_of.get(&hero_id) {
                super::hero::grant_xp(it, Handle(hh), xp)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
