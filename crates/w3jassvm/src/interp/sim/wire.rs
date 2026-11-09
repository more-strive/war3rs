//! 跨层线上形（VM ↔ 后端契约的无损数据）：出生态/死亡/施法相位/画像/三围键/寻格网格。

use crate::interp::classify::UnitClassification;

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
    pub class: UnitClassification,
    /// 英雄种子（3.5）：is_hero 且目录有三围时 Some——on_unit_created 急
    /// 建档（基值+成长）；None = 非英雄/无目录（惰性建档全 0 不变）
    pub hero: Option<HeroSeed>,
    /// 出生自带技能（115 刀，uabi→abilList）：on_unit_created 逐个入册
    /// level=1（GetUnitAbilityLevel 出生即真——15 刀册系统的补全；
    /// 被动/暴击管线的地基）。空 = 无自带（引擎无技能单位）
    pub native_abilities: Vec<i32>,
    /// 点值（175 刀卖单位链）：upoi → UnitData.points（注意表归属是
    /// UnitData 不是 UnitBalance）。无目录 0
    pub point_value: i32,
    /// 出生库存种子（180 刀静态货架）：Profile 段 useu（Sellunits）的
    /// 静态货架——酒馆类单位出生即有货。条目 = (单位 4CC, cur, max)，
    /// 走 AddUnitToStock 同一记账（脚本 RemoveUnitFromStock 可管理）。
    /// 数量 (1,1) 是**假设档**：SellLists 无数量列，DotA 语境英雄全图
    /// 唯一（卖一即罄、不补货——tick_stock 单位表本就不走补货拍）。
    /// 空 = 无静态货架
    pub stock_units: Vec<(i32, i32, i32)>,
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
    /// 效果半径（126 刀 aare；0 = 单体/无范围——buff 只落显式目标）。
    /// area > 0 时 Effect 相位以施法点为心对半径内符合 targets 过滤的单位
    /// 逐个施加 buff（AoE——点施法/无目标施法自此不掉 buff）
    pub area: f32,
    /// 装备移速绝对加成（u/s，第一百八十六刀）：`AIms` 族 DataA1 原值
    /// （+40/+50/+55/+60/+90/+91/+100/+522 语料档）。**只对装备授予生效**
    /// ——桥在 `unit_item_abilities` 里按随身物品技能码求和，不经施法画像
    /// 应用到单位（同一技能码既可能是单位自带也可能来自物品，通道分开）
    pub move_speed_bonus: f32,
    /// 装备属性净值（第一百八十九刀）：`AIat`/`AIde`/`AIml`/`AImm` 四族
    /// 各自的 DataA1 原值（攻击力/护甲/生命上限/魔法上限）——只填命中的
    /// 那一族，其余恒 0。与 `move_speed_bonus` 同通道：桥按随身物品技能码
    /// 求和后写世界（装备授予，不经施法画像）。**符号不滤**——减益族
    /// 负值是合法净额（图内 AIat/AIde 有 -1..-128 行）
    pub item_damage_bonus: f32,
    pub item_armor_bonus: f32,
    pub item_max_hp_bonus: f32,
    pub item_max_mana_bonus: f32,
    /// 装备攻速加成（IAS 小数百分比，第一百九十二刀）：`AIas` 族 DataA1
    /// 原值（0.15 = +15%）。**与 `attack_factor`（保留系数）不同域**——
    /// 这一位是「攻速加快多少」，出手时按 `÷(1+pct)` 缩放冷却/攻击点/
    /// 后摇。同 `move_speed_bonus` 通道：只对装备授予生效，桥按随身物品
    /// 技能码求和（多件线性叠加——原版 IAS 加法规），不经施法画像
    pub item_attack_speed: f32,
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
/// 变身画像的线上形（幻象/变身勘察切片③）：AEme 族逐级——Effect
/// 相位把施法者换装为 `alt_typeid` 的 UnitDefinition，`duration_ticks`
/// 后回归施法前快照（DataA 回归形不消费——链式变身按快照链记档）。
/// 定义解析在桥（UnitCatalog 持有方），VM 不依赖 w3sim
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphProfileWire {
    pub ability: i32,
    pub level: u8,
    /// 变身形单位码（4CC as i32）——桥解析成 UnitDefinition 后注册
    pub alt_typeid: i32,
    /// 持续 tick（HeroDur 秒 × 20）
    pub duration_ticks: u32,
}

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

/// 世界发令事件（141，世界→VM 回灌）：apply 受理成功的命令镜像——
/// 脚本 Issue 与网络玩家令同径的世界侧单源。kind 语义形（0=Move/
/// 1=AttackMove/2=Attack/3=Stop），数字 order id 与三形事件码在
/// `orderev` 域映射（id 表 851968+w3g 动作码归消费侧单点持有）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldOrderEvent {
    pub unit: u32,
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    /// 目标形（Attack）的世界实体 id
    pub target: Option<u32>,
    /// 目标形且目标是破坏物（kind=6 AttackTree）时的世界破坏物 id——
    /// 与 `target` 互斥（304：破坏物不在实体 id 空间），VM 侧据此答
    /// `GetOrderTargetDestructable`
    pub destructible: Option<u32>,
    /// 触发语境（ADR-0017 分刀 2 三相）：0=Issue（触发+current_order
    /// 同步）/ 1=QueuedIssue（仅触发——队令尚未执行）/ 2=PopExec（仅
    /// 同步——弹栈执行开始才是真当前令，不点火）
    pub phase: u8,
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
/// 寻格网格的中性跨界形态（桥 → SimBackend；w3map 不进 VM 依赖图）
#[derive(Debug, Clone)]
pub struct PathGridWire {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
    pub left: f32,
    pub bottom: f32,
}

/// 暴击画像的线上形（本刀，PRD 管线消费半边）：桥从 AbilityCatalog 的
/// 暴击族指纹门（`is_crit_family`，136 刀）提取——chance = 名义概率
/// （DataA），multiplier = 伤害乘数（DataB）。世界侧 `Def.crit` 装配在
/// 桥 backend（abilList 查表，true_sight 同款）
/// 破坏物种子线上形（G2）：doo 放置 x 目录直读投影——数值已由桥换算
/// （hp 正数、blocks/is_tree 布尔），world 与 VM 两侧同构消费
#[derive(Debug, Clone)]
pub struct DestructibleSeedWire {
    pub kind: [u8; 4],
    pub variation: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub hp: i32,
    pub blocks_path: bool,
    pub is_tree: bool,
}

/// 破坏物模板线上形（CreateDestructable 族 v1）：目录直读投影——动态
/// 建树的 hp/遮挡/树判据真值（数值已由桥换算，DestructibleSeedWire 同款
/// 纪律）；unknown kind 由 VM 侧防御缺省
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DestructibleTemplateWire {
    pub hp: i32,
    pub blocks_path: bool,
    pub is_tree: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CritProfileWire {
    pub ability: i32,
    pub level: u8,
    pub chance: f32,
    pub multiplier: f32,
}
