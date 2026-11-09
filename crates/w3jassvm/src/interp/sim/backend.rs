//! 后端契约：[`SimBackend`]——VM 侧世界效应的落点，由桥接 crate 实现。

use super::wire::{
    AbilityProfileWire, AttributeBonusesWire, BuffProfileWire, CritProfileWire,
    DestructibleSeedWire, DestructibleTemplateWire, MorphProfileWire, PathGridWire, StepEventWire,
    UnitInitialState, WorldBuffEvent, WorldDeath, WorldOrderEvent, WorldSpell,
};

/// 用物品旁路请求（真人操作链）：`(单位世界 id, 槽位 0..=5, 目标世界
/// id, 落点)`。目标形式落点不参与（0 填充）；点形式目标 None。VM 不
/// 依赖 w3sim——tuple 同构，桥两侧各自命名
pub type UseItemRequestWire = (u32, u8, Option<u32>, (f32, f32));
/// 吃树请求线型（真人操作链 G3 交互腿）：`(单位世界 id, 槽位, 破坏物
/// 世界 id)`——树半边闸已在世界 apply 期过（界内 ∧ 存活）
pub type UseItemOnDestructableWire = (u32, u8, u32);
/// 拾取请求线型（真人操作链 G4 地面物品）：`(单位世界 id, 物品 VM 句柄
/// 号)`——物品闸全在引擎消费拍（在地面/射程/背包）
pub type PickupItemWire = (u32, u32);
/// 槽位交换请求线型（真人操作链 S6 物品拖拽）：`(单位世界 id, 槽 a,
/// 槽 b)`——槽位闸全在引擎消费拍（界内/双空）
pub type SwapItemSlotsWire = (u32, u8, u8);
/// 丢弃物品请求线型（真人操作链 S6 物品拖拽）：`(单位世界 id, 槽位)`
/// ——物品闸（有物/droppable）全在引擎消费拍
pub type DropItemWire = (u32, u8);

/// 模拟后端：CreateUnit 等世界效应的落点，桥接 crate 实现。
/// owner = 玩家槽位 0..=15（player 句柄减 PLAYER_BASE）。
pub trait SimBackend {
    fn unit_invulnerable(&mut self, _unit: u32) -> Option<bool> {
        None
    }
    fn set_unit_invulnerable(&mut self, _unit: u32, _enabled: bool) {}
    fn unit_position(&mut self, _unit: u32) -> Option<(f32, f32)> {
        None
    }
    fn set_unit_position(&mut self, _unit: u32, _x: f32, _y: f32) -> Option<(f32, f32)> {
        None
    }
    fn unit_positions(&mut self) -> Vec<(u32, f32, f32)> {
        Vec::new()
    }
    /// 持续状态权威读写；None = 后端未实现（独立 VM 沿用本地表）。
    fn unit_state(&mut self, _unit: u32, _code: u32) -> Option<f32> {
        None
    }
    fn set_unit_state(&mut self, _unit: u32, _code: u32, _value: f32) -> Option<f32> {
        None
    }
    /// 已结算脚本伤害，返回落地后生命。不得再次向 VM 回送同一受伤事件。
    fn damage_unit(&mut self, _source: u32, _target: u32, _amount: f32) -> Option<f32> {
        None
    }
    /// 本拍普通攻击伤害，按世界结算序供 VM 受伤触发器消费。
    fn world_damage_events(&mut self) -> Vec<(u32, u32, u32)> {
        Vec::new()
    }
    /// 本拍脚本事件并入下行；无人读取时下一拍覆盖，避免长期积压。
    fn finish_step_events(&mut self) {}
    /// 玩家商店交互：世界侧存活、距离与阵营访问闸。
    fn can_interact_shop(&mut self, _buyer: u32, _shop: u32) -> bool {
        false
    }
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
    /// 死亡效应与纯移除分离（默认后端沿用旧移除行为）。
    fn kill_unit(&mut self, unit: u32) {
        self.despawn_unit(unit);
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
    /// 攻击破坏物（`IssueTargetOrder(u,"attack",tree)` 的落点——目标在
    /// 破坏物 id 空间，不走 `order_attack`）。默认 false 同零值桩
    fn order_attack_destructible(&mut self, _unit: u32, _destructible: u32) -> bool {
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
    /// 破坏物种子注入（G2）：doo 放置 x 目录直读——世界侧建表（种子序 =
    /// 世界 id），VM 侧同序建句柄映射（宿主 inject_destructables）。默认
    /// 空转 = 无破坏物概念的后端不破坏缺席链路
    fn seed_destructibles(&mut self, _seeds: Vec<DestructibleSeedWire>) {}
    /// KillDestructable 死亡迁移：false = 越界/已死/后端无概念
    fn kill_destructible(&mut self, _id: u32) -> bool {
        false
    }
    /// 伤害半杀链（G3 续刀——UnitDamageTarget widget 臂解破坏物）：hp
    /// 递减→≤0 走杀树单源（死亡集/遮挡迁出随流）。false = 越界/已死/
    /// 非正量/后端无破坏物概念（默认桩不破坏缺席链）
    fn damage_destructible(&mut self, _id: u32, _amount: f32) -> bool {
        false
    }
    /// 脚本建树世界侧出生（CreateDestructable 族 v1）：动态出生追加表尾
    /// （id = 世界 id 确定性）。None = 无世界概念的后端（独立 VM 沿用
    /// 零值行为——句柄照发但不映射世界 id，防御面如实）
    fn spawn_destructible(&mut self, _seed: DestructibleSeedWire) -> Option<u32> {
        None
    }
    /// 脚本建树模板表注入（桥装配期从破坏物目录快照——kind → hp/遮挡/
    /// 树判据；CreateDestructable 动态查表，seed_destructibles 静态同源）
    fn register_destructible_templates(
        &mut self,
        _entries: Vec<([u8; 4], DestructibleTemplateWire)>,
    ) {
    }
    /// 脚本建树模板查表（CreateDestructable 动态面）：kind → hp/遮挡/
    /// 树判据；None = 未注入表/未知型（VM 侧防御缺省收口）
    fn destructible_template(&mut self, _kind: [u8; 4]) -> Option<DestructibleTemplateWire> {
        None
    }
    /// 生命回复 over-time（渐回真值窗）：ticks = 剩余 sim tick 数、
    /// per_tick = 每 tick 治疗量。在册刷新 = 计数器重置（XEO 重吃同径）。
    /// 返回是否受理（无世界概念的后端 false）
    fn apply_heal_over_time(&mut self, _unit: u32, _ticks: u32, _per_tick: f32) -> bool {
        false
    }
    /// GetWidgetLife 的破坏物读面：None = 越界/后端无概念
    fn destructible_life(&mut self, _id: u32) -> Option<f32> {
        None
    }
    /// 破坏物位置读面（G3 枚举域——EnumDestructablesInRect 的矩形
    /// 过滤与 GetDestructableX/Y 的真值源）：None = 越界/后端无概念
    fn destructible_pos(&mut self, _id: u32) -> Option<(f32, f32)> {
        None
    }
    /// 即时令四法（ADR-0017 分刀 2，#6 候选语义——**即发即忘不清队**，
    /// 假设档：REA 定案归后续）：VM `IssueInstant*` 家族专用分岔——与
    /// 非即时版同语义效果但保留单位队列（脚本即时令不打断玩家 shift
    /// 路点链）。默认委派非即时版 = 无世界概念的后端语义保持（缺席
    /// 链路不破坏）；stop 不设即时面（Instant* 家族无 stop 臂——打断
    /// 清队语义只归非即时 ImmediateOrder）
    fn order_instant_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.order_move(unit, x, y)
    }
    fn order_instant_attack(&mut self, unit: u32, target: u32) -> bool {
        self.order_attack(unit, target)
    }
    fn order_instant_attack_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.order_attack_move(unit, x, y)
    }
    fn cast_ability_instant(
        &mut self,
        unit: u32,
        ability: i32,
        level: u8,
        target: Option<u32>,
        point: Option<(f32, f32)>,
    ) -> bool {
        self.cast_ability(unit, ability, level, target, point)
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
    /// 注入变身画像（勘察切片③，AEme 族逐级）。默认空转 = 该后端无
    /// 变身概念，缺席链路不破坏
    fn set_morph_profiles(&mut self, _profiles: Vec<MorphProfileWire>) {}
    /// 取走累积的 buff 生命周期事件（3.11c；取走即清）。默认空
    fn buff_events(&mut self) -> Vec<WorldBuffEvent> {
        Vec::new()
    }
    /// 取走累积的世界发令事件（141；取走即清）——apply 受理成功的命令
    /// 镜像，脚本 Issue 与网络玩家令同径。默认空 = 无世界概念的后端
    fn order_events(&mut self) -> Vec<WorldOrderEvent> {
        Vec::new()
    }
    /// 世界 buff 等级读面（3.11c/3.8 余量）：脚本 `GetUnitAbilityLevel`
    /// 在技能册 miss 后回退到这里——施法管线挂的 buff（B 码）对脚本可见
    /// （真图显影尘 `GetUnitAbilityLevel(Bdet)` ×5 的语义面）。返回 0 =
    /// 不在身 / 该后端无世界 buff 概念（默认，缺席链路不破坏）
    fn world_buff_level(&mut self, _unit: u32, _buff: i32) -> i32 {
        0
    }
    /// 世界 buff 驱散（`UnitRemoveAbility(B码)` 的世界侧落点）：返回是否
    /// 命中。默认 false = 无世界 buff 概念的后端（VM 技能册记账面照旧）
    fn world_remove_buff(&mut self, _unit: u32, _buff: i32) -> bool {
        false
    }
    /// 幻象读回（幻象复制核刀）：`IsUnitIllusion` 真值源——世界
    /// `Entity.illusion` 位（默认 false = 无幻象概念的后端，桩行为
    /// 不破坏）
    fn world_is_illusion(&mut self, _unit: u32) -> bool {
        false
    }
    /// 幻象复制（幻象复制核刀）：镜像源的宿主触发面——`lifetime_ticks`
    /// 由调用方按 mirror 族 hero_dur 换算、`dmg_mult` DataB 列（输出倍率）。
    /// 返回幻象世界 id；默认 None（无复制核的后端）
    fn world_create_illusion(
        &mut self,
        _source: u32,
        _lifetime_ticks: u32,
        _dmg_mult: f32,
    ) -> Option<u32> {
        None
    }
    /// 昼夜钟跳变（昼夜时钟刀）：`SetTimeOfDay` 与
    /// `SetFloatGameState(TIME_OF_DAY)` 共用（真图写法是后者——DotA init
    /// 打 6.00）。默认空转 = 无时钟概念的后端
    fn set_time_of_day(&mut self, _hours: f32) {}
    /// 昼夜周期注入（misc 三键真值：DayLength=480/Dawn=6/Dusk=18）。
    /// 默认空转 = 世界走内建默认
    fn set_day_cycle(&mut self, _day_secs: f32, _dawn: f32, _dusk: f32) {}
    /// 重隐等待注入（fade 真值刀）：misc InvisSpeed 秒 → tick 量化由桥做。
    /// 默认空转 = 世界走内建默认（CLOAK_FADE_TICKS = 0.4s = 8 tick）
    fn set_recloak_ticks(&mut self, _ticks: u32) {}
    /// 取走累积的购买请求（3.4 购买链）：(买家世界 id, 商店世界 id, 物品
    /// 4CC)。默认空 = 无旁路概念的后端
    fn drain_buy_requests(&mut self) -> Vec<(u32, u32, i32)> {
        Vec::new()
    }
    /// 取走累积的用物品请求（真人操作链）：形态见 [`UseItemRequestWire`]。
    /// 默认空 = 无旁路概念的后端
    /// 取走累积的吃树请求（真人操作链 G3 交互腿）：形态见
    /// [`UseItemOnDestructableWire`]。缺席实现默认空（合成宿主无破坏物
    /// 语义——ADR-0004 默认空转先例）
    fn drain_use_item_destruct_requests(&mut self) -> Vec<UseItemOnDestructableWire> {
        Vec::new()
    }
    /// 取走累积的拾取请求（真人操作链 G4 地面物品）：形态见
    /// [`PickupItemWire`]。缺席实现默认空（合成宿主无物品语义——
    /// ADR-0004 默认空转先例）
    fn drain_pickup_requests(&mut self) -> Vec<PickupItemWire> {
        Vec::new()
    }
    /// 取走累积的槽位交换请求（真人操作链 S6 物品拖拽）：形态见
    /// [`SwapItemSlotsWire`]。缺席实现默认空（同上先例）
    fn drain_swap_item_requests(&mut self) -> Vec<SwapItemSlotsWire> {
        Vec::new()
    }
    /// 取走累积的丢弃请求（真人操作链 S6 物品拖拽）：形态见
    /// [`DropItemWire`]。缺席实现默认空（同上先例）
    fn drain_drop_item_requests(&mut self) -> Vec<DropItemWire> {
        Vec::new()
    }

    fn drain_use_item_requests(&mut self) -> Vec<UseItemRequestWire> {
        Vec::new()
    }
    /// 取走累积的学技能请求（真人操作链第二刀）：`(单位世界 id, 技能
    /// 4CC)`。默认空 = 无旁路概念的后端
    fn drain_learn_requests(&mut self) -> Vec<(u32, i32)> {
        Vec::new()
    }
    /// 世界昼夜钟读回（桥泵每步回灌 VM gamestate 用）。默认 0.0 =
    /// 无时钟概念的后端（桥侧按缺席跳过回灌）
    fn world_time_of_day(&mut self) -> f32 {
        0.0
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
    /// 注入暴击画像（本刀，136 刀数据面的消费面）：桥从 AbilityCatalog
    /// 暴击族指纹门提取；后端按 abilList 查表装配进 `Def.crit`。
    /// 默认空转 = 无暴击概念的后端（ADR-0004 缺席链路不破坏）
    fn set_crit_profiles(&mut self, _profiles: Vec<CritProfileWire>) {}
    /// 学习型被动（本刀）：UnitAddAbility/SetUnitAbilityLevel/Inc/Dec
    /// 受理后的世界侧同步——桥按 (ability, level) 查暴击表换装 `Def.crit`
    /// （学习源覆盖出生源）。默认空转
    fn ability_learned(&mut self, _world: u32, _ability: i32, _level: u8) {}
    /// 学习型被动的遗忘（UnitRemoveAbility 受理后）：学习源摘除——
    /// 桥重算（回出生源或 None）。默认空转
    fn ability_forgotten(&mut self, _world: u32, _ability: i32) {}
    /// 随身物品授予的技能码集合变化（第一百八十六刀）：拾取/丢弃/转移
    /// 后按**当前背包**重算的完整能力码表（去重，按首次出现序）。
    /// 与 `ability_learned` 分离——物品授予不走技能册（原版语义：
    /// 物品能力在装备期间对单位生效、卸下即失效），故不能用「学/忘」
    /// 事件表达（同一技能码可能既在册又由物品授予）。后端口径：
    /// **整表替换**（空表 = 该单位此刻无物品技能）。默认空转 = 无
    /// 装备概念的后端（ADR-0004 缺席链路不破坏）
    fn unit_item_abilities(&mut self, _world: u32, _abilities: &[i32]) {}
}
