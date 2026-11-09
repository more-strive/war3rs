//! 技能数据消费面：AbilityData.slk 基值 × w3a 覆盖（3.3 施法管线 / 3.6
//! 的数据前置）。字段 4CC → 底表列映射（生效层 AbilityMetaData 探针定案，
//! 2026-11-04，748 元数据行 / 799 底表行）：
//!
//! | 4CC | 列（repeat=4 为 1..4 级） | type | 消费方 |
//! |---|---|---|---|
//! | alev | levels | int | 等级数（DotA 哑技能等级查询的边界） |
//! | aher | hero | bool | 英雄技能（技能点习得） |
//! | aite | item | bool | 物品技能 |
//! | arlv | reqLevel | int | 习得等级门槛 |
//! | acdn | Cool1..4 | unreal | 冷却（秒） |
//! | acas | Cast1..4 | unreal | 施法前摇（秒；无列 = 即时） |
//! | amcs | Cost1..4 | int | 耗魔 |
//! | adur | Dur1..4 | unreal | buff 非英雄时长（AHtb 风暴之锤 5s） |
//! | ahdu | HeroDur1..4 | unreal | buff 英雄时长（同技能 3s——语料铁证） |
//! | aare | Area1..4 | unreal | 作用范围 |
//! | aran | Rng1..4 | unreal | 施法距离（ANca 被动全线缺列 = None） |
//! | atar | targs1..4 | targetList | 目标词表（27 token，见 [`Targets`]） |
//! | abuf | BuffID1..4 | buffList | 施加的 buff（逗号 4CC 表，DotA buff 系统地基） |
//! | aart | Art1..4 | string | 按钮图标路径（HUD 真图标；`-` 记 None） |
//!
//! "-" = 空格标记（底表行级缺席，如 levels=1 技能的 Cool2..4）——数值侧
//! 记 [`None`]，不伪装成 0。EfctID（aeff，order-N 效果链）v1 不接——
//! 3.3 消费 BuffID 为主，余量记档。桥/sim 消费腿归下一个占桥者。

use std::collections::BTreeMap;

use w3formats::w3o::{FieldValue, ObjKind, ObjectModification, ObjectTable};

use crate::{resolve_base, GameData, ObjDataError, Result};

mod hero_stats;
mod reincarnation;
pub(crate) mod spellbook;
use hero_stats::{from_data_columns, set_value as set_hero_stat_value};
pub use hero_stats::{HeroAttributeBonus, HeroStatLadder};

/// SLK 分级列上限（Cool1..4/Cost1..4…）；levels 越界钳到本值
pub const MAX_ABILITY_LEVELS: usize = 4;

/// 无级字段（repeat=0，底表列名即 4CC 映射目标）
const SCALAR_FIELDS: &[[u8; 4]] = &[*b"alev", *b"aher", *b"aite", *b"arlv"];
/// 分级字段（repeat=4，逐级 1..=4 解析/覆盖）
const LEVEL_FIELDS: &[[u8; 4]] = &[
    *b"acdn", *b"amcs", *b"adur", *b"ahdu", *b"aare", *b"aran", *b"atar", *b"abuf", *b"acas",
    *b"aart",
];

// —— 目标词表（targs 逗号 token；全表值域 27 个，2026-11-04 生效层实证）——
// bit = 1 << 词表序（字母序定死，双侧同值）；未知 token 忽略（假设档记此）
pub const TARGET_AIR: u32 = 1 << 0;
pub const TARGET_ALIVE: u32 = 1 << 1;
pub const TARGET_ALLY: u32 = 1 << 2;
pub const TARGET_ANCIENT: u32 = 1 << 3;
pub const TARGET_BRIDGE: u32 = 1 << 4;
pub const TARGET_DEAD: u32 = 1 << 5;
pub const TARGET_DEBRIS: u32 = 1 << 6;
pub const TARGET_ENEMY: u32 = 1 << 7;
pub const TARGET_FRIEND: u32 = 1 << 8;
pub const TARGET_GROUND: u32 = 1 << 9;
pub const TARGET_HERO: u32 = 1 << 10;
pub const TARGET_INVU: u32 = 1 << 11;
pub const TARGET_ITEM: u32 = 1 << 12;
pub const TARGET_MECHANICAL: u32 = 1 << 13;
pub const TARGET_NEUTRAL: u32 = 1 << 14;
pub const TARGET_NONANCIENT: u32 = 1 << 15;
pub const TARGET_NONHERO: u32 = 1 << 16;
pub const TARGET_NONSAPPER: u32 = 1 << 17;
pub const TARGET_NOTSELF: u32 = 1 << 18;
pub const TARGET_ORGANIC: u32 = 1 << 19;
pub const TARGET_PLAYER: u32 = 1 << 20;
pub const TARGET_SELF: u32 = 1 << 21;
pub const TARGET_STRUCTURE: u32 = 1 << 22;
pub const TARGET_TREE: u32 = 1 << 23;
pub const TARGET_VULN: u32 = 1 << 24;
pub const TARGET_WALL: u32 = 1 << 25;
pub const TARGET_WARD: u32 = 1 << 26;

/// targs 逗号词表位集（token → bit 见 TARGET_* 常量；未知 token 忽略）。
/// 语义判定（敌方/友方/空中…与单位属性的 AND）归 3.3 施法管线，数据侧只记账
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Targets(pub u32);

impl Targets {
    /// SLK 逗号表（大小写不敏感；"-"/"_" 记空）
    pub fn from_slk(s: &str) -> Self {
        let mut bits = 0u32;
        for t in s.split(',') {
            bits |= match t.trim().to_ascii_lowercase().as_str() {
                "air" => TARGET_AIR,
                "alive" => TARGET_ALIVE,
                "ally" => TARGET_ALLY,
                "ancient" => TARGET_ANCIENT,
                "bridge" => TARGET_BRIDGE,
                "dead" => TARGET_DEAD,
                "debris" => TARGET_DEBRIS,
                "enemy" => TARGET_ENEMY,
                "friend" => TARGET_FRIEND,
                "ground" => TARGET_GROUND,
                "hero" => TARGET_HERO,
                "invu" => TARGET_INVU,
                "item" => TARGET_ITEM,
                "mechanical" => TARGET_MECHANICAL,
                "neutral" => TARGET_NEUTRAL,
                "nonancient" => TARGET_NONANCIENT,
                "nonhero" => TARGET_NONHERO,
                "nonsapper" => TARGET_NONSAPPER,
                "notself" => TARGET_NOTSELF,
                "organic" => TARGET_ORGANIC,
                "player" => TARGET_PLAYER,
                "self" => TARGET_SELF,
                "structure" => TARGET_STRUCTURE,
                "tree" => TARGET_TREE,
                "vuln" => TARGET_VULN,
                "wall" => TARGET_WALL,
                "ward" => TARGET_WARD,
                _ => 0,
            };
        }
        Self(bits)
    }

    /// 词表是否含该 token 位
    pub fn has(&self, token: u32) -> bool {
        self.0 & token != 0
    }

    /// 空（无任何目标位）
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

/// 装备属性加成（第一百八十九刀）：四族装备能力的**净值**，各族独立
/// 字段（同一 DataA1 列在不同族语义不同——`AIat` 是攻击力、`AIde` 是
/// 护甲、`AIml` 是生命上限、`AImm` 是魔法上限，绝不可混读）。
/// 单位 = 原版面板单位（攻击力点/护甲点/生命点/魔法点），换算归桥
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ItemStatBonus {
    /// 攻击力 +N（`AIat`，加在伤害下限与上限）
    pub damage: f32,
    /// 护甲 +N（`AIde`，进护甲值公式）
    pub armor: f32,
    /// 生命上限 +N（`AIml`，装备时当前生命同涨）
    pub max_hp: f32,
    /// 魔法上限 +N（`AImm`，装备时当前魔法同涨）
    pub max_mana: f32,
}

impl ItemStatBonus {
    /// 全零（非四族 / 无值）——桥侧求和后据此判「无装备加成」
    pub fn is_zero(&self) -> bool {
        self.damage == 0.0 && self.armor == 0.0 && self.max_hp == 0.0 && self.max_mana == 0.0
    }
}

/// 装备三围加成（第二百零二刀）：`AIab` 族（Item Hero Stat Bonus）的
/// 净值——槽义 DataA=敏捷 / DataB=智力 / DataC=力量（真图名号交叉定案，
/// 见 [`AbilityData::item_attribute_bonus`]）。单位 = 面板属性点。
/// 变身形态对（幻象/变身勘察切片③）：`(变身形单位码, 回归形单位码)`。
/// 时长不复刻——与 buff 英雄轨共用 `hero_durations`（AEme 的 HeroDur
/// 列本就是变身持续秒）。`DataA` 回归形 v1 不消费（引擎按施法前定义
/// 快照回归，链式变身语义记档）——保真入库供后续刀取用
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphUnits {
    pub alt: [u8; 4],
    pub revert: [u8; 4],
}

/// 消费走 VM 记账户装备层 + 三围派生链（97 刀 hero_stats_changed），
/// 与 189 四族的「折入定义」通道不同（三围是多出口派生源）
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ItemAttributeBonus {
    /// 敏捷 +N（DataA；派生护甲/攻速/移速）
    pub agility: f32,
    /// 智力 +N（DataB；派生魔法上限/回复）
    pub intelligence: f32,
    /// 力量 +N（DataC；派生生命上限/回复）
    pub strength: f32,
}

/// 一个技能的施法面数值；数槽下标 0 = 等级 1（1 基概念、0 基存储）。
/// 数值 None = 底表该级列缺席（"-"，如 levels=1 技能的 2..4 级）或
/// 地图修改未动——以 [`Self::levels`] 为有效性边界
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityData {
    /// 等级数（alev/levels 列原值，本刀解钳——图内哑技能可达 40、Aamk
    /// 「+」10 级；分级数槽仍止于 [`MAX_ABILITY_LEVELS`]，越界读走
    /// slot 4 回退，习得闸类消费面（learn_caps）吃原值）
    pub levels: u8,
    /// 英雄技能（aher → hero）
    pub is_hero: bool,
    /// 物品技能（aite → item）
    pub is_item: bool,
    /// 习得等级门槛（arlv → reqLevel）
    pub req_level: i32,
    /// 冷却（acdn → Cool1..4，秒）
    pub cooldowns: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 施法前摇（acas → Cast1..4，秒）：起手到 Cast/Effect/Finish 的延迟。
    /// 图内 83 技带值（AHbz 暴风雪 0.5s 四级全同；A0XX 自定义 0.15-60s）；
    /// 无列（AHtb/Aslo）= None = 即时施法（56 刀假设档「恒 0」的数据兑现）
    pub cast_points: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 耗魔（amcs → Cost1..4）
    pub mana_costs: [Option<f32>; MAX_ABILITY_LEVELS],
    /// buff 非英雄时长（adur → Dur1..4，秒）
    pub durations: [Option<f32>; MAX_ABILITY_LEVELS],
    /// buff 英雄时长（ahdu → HeroDur1..4，秒；AHtb 5/3 双轨语料铁证）
    pub hero_durations: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 作用范围（aare → Area1..4）
    pub areas: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 施法距离（aran → Rng1..4；None = 全线缺列（被动，ANca）或该级缺席）
    pub cast_ranges: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 目标语表（atar → targs1..4）
    pub targets: [Targets; MAX_ABILITY_LEVELS],
    /// 施加的 buff（abuf → BuffID1..4，逗号 4CC 表；DotA buff 系统地基）
    pub buff_ids: [Vec<[u8; 4]>; MAX_ABILITY_LEVELS],
    /// 施法命令串（aord → Profile 段 Order 键，如 AHtb="thunderbolt"——
    /// 3.11b 字符串 order 施法路由的真值源；None = 段内无键/底表无此技能）。
    /// 数据流：元数据 slk=Profile/field=Order → `Units\*AbilityFunc.txt`
    /// 段内 `Order=` 键（与弹道速度 Missilespeed 同机制）
    pub order: Option<String>,
    /// 移速保留系数（DataA1..4 字面列直读——减速效果码刀）：0.6 = 保留
    /// 60% 原速。基表铁证 Aslo=0.6（TFT 女妖 Slow -40% 移速）；**语义按
    /// 引擎 Slow 族「保留系数」解**——DotA 自定义族（A0DX 0.2..0.5 等
    /// 像减速量表）语义歧义记假设档挂真机终审。w3a Data 短码覆盖不接
    /// （元数据把 Data 系压平为 field=Data，无法定位槽位列——记档）
    pub move_factors: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 攻速保留系数（DataB1..4 字面列直读——107 刀攻速侧）：0.25 = 攻击
    /// 冷却/前摇 ×4。底表 Aslo=0.25（女妖 Slow 攻速面）；图内 A2ZE/A2BF
    /// 0.28-0.5。同 move_factors 的假设档（引擎 Slow 族「保留系数」口径）
    pub attack_factors: [Option<f32>; MAX_ABILITY_LEVELS],
    /// 按钮图标路径（aart → Art1..4，HUD 真图标消费）：`CommandButtons\BTN*.blp`
    /// 一类路径；`-`/空记 None（该级未设）。等级间常同图，逐级存真值不折
    pub arts: [Option<String>; MAX_ABILITY_LEVELS],
    /// 行为基座码（SLK 字面 `code` 列直读——第一百八十六刀）：技能的
    /// **行为族**，与对象 id（alias）可不同。语料锚：DotA 图内 `A06G`
    /// 的 code=`AIde`（护甲加成族）而 **name=`Creep next waypoint`**；
    /// 11 个 `AIms` 行 code 同为 `AIms`。语义消费在桥侧（族判定——
    /// `is_slow`/`is_crit_family` 同先例），本字段只保真值
    pub code: Option<[u8; 4]>,
    /// 变身形态对（幻象/变身勘察切片③，code=`AEme` 族）：`UnitID{lv}` =
    /// 变身形单位码（整组数值列在 UnitData 换装）、`DataA{lv}` = 回归形
    /// 单位码。**4CC 串列**——与 data_a 的数值读不同径（`Cell::as_f64`
    /// 对 "Edem" 答 None，必须专读）。ANcl 复用行 402 条零 UnitID 列
    /// （优化器底码噪音，探针实证）——族门只认 AEme（12 技全真身）
    pub morphs: [Option<MorphUnits>; MAX_ABILITY_LEVELS],
    /// DataA1..4 **原值**（不经保留系数域过滤——第一百八十六刀）：
    /// 同一列在减速族（order=slow）是保留系数 0.6，在 `AIms` 族是
    /// 绝对加成 +50 u/s，域不同不可共用一个字段。`-`/非数值记 None
    pub data_a: [Option<f32>; MAX_ABILITY_LEVELS],
    /// DataB1..4 原值（第二百零二刀）：同 [`Self::data_a`] 的字面直读
    /// 纪律。同一列在减速族是攻速保留系数 0.25（107 刀）、在 `AIab`
    /// 三围族是智力整数加成——原值与 [`Self::attack_factors`] 的
    /// (0,1] 域过滤并存，消费方按族门自取
    pub data_b: [Option<f32>; MAX_ABILITY_LEVELS],
    /// DataC1..4 原值（第二百零二刀）：`AIab` 三围族的力量整数加成列；
    /// 其余族暂无消费面，保真值不预判语义
    pub data_c: [Option<f32>; MAX_ABILITY_LEVELS],
    /// Aamk「属性加点」阶梯；仅 code=`Aamk` 行建档。
    pub hero_stats: Option<Box<HeroStatLadder>>,
}

impl AbilityData {
    /// 有效等级边界内的槽索引（等级 1 基；越界/级数外答 None）
    fn slot_idx(&self, level: u32) -> Option<usize> {
        (1..=self.levels as u32)
            .contains(&level)
            .then(|| (level as usize - 1).min(MAX_ABILITY_LEVELS - 1))
    }

    /// 冷却（等级 1 基；越界答 None——消费方免自查 levels）
    pub fn cooldown(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.cooldowns[i])
    }

    /// 施法前摇（等级 1 基；缺席 = 即时施法）
    pub fn cast_point(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.cast_points[i])
    }

    pub fn mana_cost(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.mana_costs[i])
    }

    /// buff 时长：目标是否英雄选 Dur/HeroDur 轨（两轨皆缺席答 None）
    pub fn buff_duration(&self, level: u32, target_is_hero: bool) -> Option<f32> {
        let track = if target_is_hero {
            &self.hero_durations
        } else {
            &self.durations
        };
        self.slot_idx(level).and_then(|i| track[i])
    }

    pub fn area(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.areas[i])
    }

    pub fn cast_range(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.cast_ranges[i])
    }

    pub fn targets(&self, level: u32) -> Targets {
        self.slot_idx(level)
            .map(|i| self.targets[i])
            .unwrap_or_default()
    }

    pub fn buff_ids(&self, level: u32) -> &[[u8; 4]] {
        match self.slot_idx(level) {
            Some(i) => &self.buff_ids[i],
            None => &[],
        }
    }

    /// 移速保留系数（等级 1 基；越界/缺席答 None——消费方按不减速处理）
    pub fn move_factor(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.move_factors[i])
    }

    /// 装备移速**绝对加成**（u/s，等级 1 基；第一百八十六刀）。
    /// 族门 = 行为基座码 `AIms`（Item Move Speed Bonus——TFT 真值表：
    /// DataA1 为 +40/+50/+55/+60/+90/+91/+100/+522 绝对增量，**不是**
    /// 保留系数，故与 [`Self::move_factor`] 分字段）。图内 11 行语料
    /// 锚见 `tests/ability_speed_bonus.rs`；非 AIms 族答 None（护甲加成
    /// `AIde` 的 DataA1=1..5 不得被误读成移速）
    pub fn item_speed_bonus(&self, level: u32) -> Option<f32> {
        if self.code != Some(*b"AIms") {
            return None;
        }
        self.slot_idx(level)
            .and_then(|i| self.data_a[i])
            .filter(|v| v.is_finite() && *v > 0.0)
    }

    /// 攻速保留系数（等级 1 基；缺席 = 无攻速面）
    pub fn attack_factor(&self, level: u32) -> Option<f32> {
        self.slot_idx(level).and_then(|i| self.attack_factors[i])
    }

    /// 装备属性**净值**（第一百八十九刀）：按行为基座码分派到
    /// [`ItemStatBonus`] 的单一位，其余位 0。族门真值（图内
    /// `AbilityData.slk` 直读 + `ItemAbilityStrings.txt` 名号双锁）：
    ///
    /// | code | 族名 | DataA1 语义 | 图内引用物品 |
    /// |---|---|---|---|
    /// | `AIat` | Item Damage Bonus | 攻击力 +N（+9/+15/+46…） | 81 |
    /// | `AIde` | Item Armor Bonus | 护甲 +N（+3/+4/+5/+10…） | 45 |
    /// | `AIml` | Item Life Bonus | 生命上限 +N（+50…+450） | 10 |
    /// | `AImm` | Item Mana Bonus | 魔法上限 +N（+100…+400） | 6 |
    ///
    /// **符号不滤**：`AIat`/`AIde` 在底表确有负行（-1..-128 的减益/诅咒
    /// 族），与 186 的 `item_speed_bonus` 只取正值不同——移速负值在原版
    /// 走减速通道（另族），而攻/甲负值就是本族的净额。装备引用语料内
    /// 无负值（探针核过：|v|≥9000 与 <0 的行零物品引用），故不钳。
    /// 非四族答 None（`AIms` 移速另走 [`Self::item_speed_bonus`]）
    pub fn item_stat_bonus(&self, level: u32) -> Option<ItemStatBonus> {
        let code = self.code?;
        let v = self.slot_idx(level).and_then(|i| self.data_a[i])?;
        if !v.is_finite() {
            return None;
        }
        let mut b = ItemStatBonus::default();
        match &code {
            b"AIat" => b.damage = v,
            b"AIde" => b.armor = v,
            b"AIml" => b.max_hp = v,
            b"AImm" => b.max_mana = v,
            _ => return None,
        }
        Some(b)
    }

    /// 装备攻速**加成百分比**（IAS，等级 1 基；第一百九十二刀）。
    /// 族门 = 行为基座码 `AIas`（Item Attack Speed Bonus）。真值：DataA1
    /// 是**小数百分比**（0.15 = +15%），与 [`Self::attack_factor`] 的保留
    /// 系数（0.6 = 攻速降到 60%）、与 `Aslo` 的 DataA1 三域三义，不可跨读。
    ///
    /// 图内语料（`AbilityData.slk` × `ItemAbilityStrings.txt` 双锁）：76 行
    /// AIas，物品引用 18 行，值域 0.1/0.15/0.25/0.3/0.5/0.55/0.8/1.2（全为
    /// 正加成；底表的 −0.1..−1.4 负行**零物品引用** = 减速类，走另族）。
    /// 非 AIas 族答 None；符号不滤（消费方按原版 −80%/+400% 地板天花板钳）
    pub fn item_attack_speed(&self, level: u32) -> Option<f32> {
        if self.code != Some(*b"AIas") {
            return None;
        }
        self.slot_idx(level)
            .and_then(|i| self.data_a[i])
            .filter(|v| v.is_finite())
    }

    /// 装备三围**净值**（第二百零二刀）。族门 = 行为基座码 `AIab`
    /// （Item Hero Stat Bonus——全族名号同串，值域分布见单围变体）。
    /// **槽义定案**（真图名号 × 槽位交叉铁证）：
    ///
    /// | 槽 | 属性 | 铁证行（名号 × 只填该槽） | 基座码族 |
    /// |---|---|---|---|
    /// | DataA | 敏捷 | `A016`「Item Agility Bonus」A=10 | `AIa1/3/6` |
    /// | DataB | 智力 | `A01Q`「Item Int Bonus」B=10 | `AIi1/3/6` |
    /// | DataC | 力量 | `A00I`「Item Strength Bonus」C=25 | `AIs1/3/6` |
    ///
    /// 复合件双锁：S&Y `A0CW` A=16 C=16（+16 敏 +16 力）、Manta `A051`
    /// A=26 B=10 C=10（+26 敏 +10 智 +10 力）——与 DotA 6.83 面板吻合；
    /// 全属性 `AIx1/2/5` 与「+N all」行（A02I 25/25/25）三槽同填。
    /// 图内 102 行全 levels=1、引用面值域 1..200 全正（符号不滤，与
    /// 189 四族同纪律）。三槽全缺答 None（A0T4/5/6 空行）；部分缺按 0
    pub fn item_attribute_bonus(&self, level: u32) -> Option<ItemAttributeBonus> {
        if self.code != Some(*b"AIab") {
            return None;
        }
        let i = self.slot_idx(level)?;
        let g = |v: Option<f32>| v.filter(|v| v.is_finite()).unwrap_or(0.0);
        let b = ItemAttributeBonus {
            agility: g(self.data_a[i]),
            intelligence: g(self.data_b[i]),
            strength: g(self.data_c[i]),
        };
        (b.agility != 0.0 || b.intelligence != 0.0 || b.strength != 0.0).then_some(b)
    }

    /// 按钮图标路径（等级 1 基；该级缺席时**回退 1 级**——引擎「未设逐级
    /// 图标沿用低级」的口径；连 1 级都没有 = 全线无图标答 None）。
    /// 越界等级也走回退链（如 levels=1 的技能被问 2 级）
    pub fn art(&self, level: u32) -> Option<&str> {
        let i = self
            .slot_idx(level)
            .unwrap_or(0)
            .min(MAX_ABILITY_LEVELS - 1);
        self.arts[i]
            .as_deref()
            .or(self.arts[0].as_deref())
            .filter(|s| !s.is_empty())
    }

    /// 暴击族指纹门（PRD 管线数据半边）：**非施放的被动攻击修正面板**——
    /// 无 order（无命令串）/无施法前摇/无耗魔/无 buff 时长，且
    /// DataA∈(0,1)（概率域）× DataB∈(1,8]（乘数域）。带 buff 不否决
    /// （语料锚：A0BF 挂 B01C 标记 buff——暴击飘字/脚本钩子用，非施加
    /// 语义）。判据是数据指纹而非基座码（图内 SLK 影子行无 code 链接
    /// ——探针定案：w3a 仅标准段、DotA 暴击真身 A0BF 是 SLK 直读行）；
    /// **假设档**：指纹与 Critical Strike 族的对应未真机实证（bash 族
    /// DataB 若为伤害加成可能落入同指纹——真图全表唯一命中 A0BF 是
    /// 当前锚），真机终审挂档
    pub fn is_crit_family(&self) -> bool {
        self.order.is_none()
            && self.cast_points.iter().all(Option::is_none)
            && self.mana_costs.iter().all(Option::is_none)
            && self.durations.iter().all(Option::is_none)
            && self.move_factors[0].is_some_and(|x| x > 0.0 && x < 1.0)
            && self.attack_factors[0].is_some_and(|x| x > 1.0 && x <= 8.0)
    }

    /// 暴击画像（等级取值；非暴击族/该级缺席答 None）：
    /// `(概率 0..1, 伤害乘数 >1)`——概率乘数都读 DataA/B 字面列
    /// （102/107 刀直读链的暴击语义消费）。sim 侧 PRD 掷骰 + impact
    /// 乘伤害（乘数在减免前——引擎口径假设档）由后续刀接
    pub fn crit(&self, level: u32) -> Option<(f32, f32)> {
        if !self.is_crit_family() {
            return None;
        }
        let i = self.slot_idx(level)?;
        Some((self.move_factors[i]?, self.attack_factors[i]?))
    }

    /// 变身画像（等级取值；非 AEme 族/该级缺席答 None）：`(形态对,
    /// 持续秒)`——持续与 buff 英雄轨共用 HeroDur 列（AEme 语义本就
    /// 如此）。消费：桥逐级喂 morph 画像表，Effect 相位换装（勘察
    /// 切片③）
    pub fn morph(&self, level: u32) -> Option<(MorphUnits, f32)> {
        let i = self.slot_idx(level)?;
        Some((self.morphs[i]?, self.hero_durations[i]?))
    }

    /// w3a 覆盖写入（分级字段 level 1..=4；0 = 整字段缺省，忽略）
    fn set(&mut self, field: [u8; 4], level: i32, value: &FieldValue) {
        // 无级三件 + reqLevel 先行
        match &field {
            b"alev" => {
                let v = match value {
                    FieldValue::Int(v) => *v,
                    FieldValue::Str(s) => match s.trim().parse::<i32>() {
                        Ok(v) => v,
                        Err(_) => return,
                    },
                    _ => return,
                };
                // 原值入档（本刀解钳）：分级数槽止于 MAX_ABILITY_LEVELS、
                // 越界读走 slot 4 回退（slot_idx 内收），levels 本身保真
                self.levels = v.clamp(0, i32::from(u8::MAX)) as u8;
                return;
            }
            // Aamk 族三槽覆写（本刀）：Iagi=敏/Iint=智/Istr=力（探针实证
            // which 1/2/3 与码一一对应，冗余不消费）。阶梯未建（非 Aamk
            // 族行）如实忽略；等级可越 MAX_ABILITY_LEVELS——SLK Data 列
            // 止于 4，L5+ 只能走此径（DotA 6.83d w3a 写到 L15）
            b"Iagi" | b"Iint" | b"Istr" => {
                if level >= 1 {
                    let v = match value {
                        FieldValue::Int(v) => *v,
                        FieldValue::Real(v) | FieldValue::Unreal(v) if v.is_finite() => *v as i32,
                        FieldValue::Str(s) => match s.trim().parse::<i32>() {
                            Ok(v) => v,
                            Err(_) => return,
                        },
                        _ => return,
                    };
                    if let Some(ladder) = self.hero_stats.as_deref_mut() {
                        set_hero_stat_value(ladder, field, level, v);
                    }
                }
                return;
            }
            b"aher" | b"aite" => {
                let flag = match value {
                    FieldValue::Int(v) => *v != 0,
                    FieldValue::Str(s) => s.trim().parse::<i32>().is_ok_and(|v| v != 0),
                    _ => false,
                };
                if &field == b"aher" {
                    self.is_hero = flag;
                } else {
                    self.is_item = flag;
                }
                return;
            }
            b"arlv" => {
                if let FieldValue::Int(v) = value {
                    self.req_level = *v;
                }
                return;
            }
            // 施法命令串（aord → Profile 段 Order 键，3.11b）：标量级字段
            // （元数据 repeat=0），必须走 level==0 分支——放进下面的分级区
            // 会被 checked_sub(1) 提前 return 挡掉
            b"aord" => {
                if let FieldValue::Str(s) = value {
                    let t = s.trim();
                    self.order = (!t.is_empty() && t != "-" && t != "_").then(|| t.to_string());
                }
                return;
            }
            _ => {}
        }
        let Some(idx) = level
            .checked_sub(1)
            .filter(|&i| i < MAX_ABILITY_LEVELS as i32)
        else {
            return;
        };
        let idx = idx as usize;
        match &field {
            b"atar" => {
                if let FieldValue::Str(s) = value {
                    self.targets[idx] = Targets::from_slk(s);
                }
                return;
            }
            b"abuf" => {
                if let FieldValue::Str(s) = value {
                    self.buff_ids[idx] = parse_buff_list(s);
                }
                return;
            }
            // 按钮图标（aart → Art1..4）：字符串分级字段，别落进下面的数值槽
            b"aart" => {
                if let FieldValue::Str(s) = value {
                    let t = s.trim();
                    self.arts[idx] = (!t.is_empty() && t != "-" && t != "_").then(|| t.to_string());
                }
                return;
            }
            _ => {}
        }
        let v = match value {
            FieldValue::Int(v) => *v as f32,
            FieldValue::Real(v) | FieldValue::Unreal(v) if v.is_finite() => *v,
            FieldValue::Str(s) => match s.trim().parse::<f32>() {
                Ok(v) if v.is_finite() => v,
                _ => return,
            },
            _ => return,
        };
        let slot = match &field {
            b"acdn" => &mut self.cooldowns,
            b"acas" => &mut self.cast_points,
            b"amcs" => &mut self.mana_costs,
            b"adur" => &mut self.durations,
            b"ahdu" => &mut self.hero_durations,
            b"aare" => &mut self.areas,
            b"aran" => &mut self.cast_ranges,
            _ => return,
        };
        slot[idx] = Some(v.max(0.0));
    }
}

/// buffList 逗号表 → 4CC 列表（"-"/"_" 记空；非 4 字节 token 忽略）
fn parse_buff_list(s: &str) -> Vec<[u8; 4]> {
    s.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty() && *t != "_" && *t != "-")
        .filter_map(|t| t.as_bytes().try_into().ok())
        .collect()
}

/// 确定顺序的技能目录；孤儿保留记录（同 [`crate::UnitCatalog`]）
#[derive(Debug, Clone, Default)]
pub struct AbilityCatalog {
    pub abilities: BTreeMap<[u8; 4], AbilityData>,
    pub orphans: Vec<[u8; 4]>,
    /// Aspb 容器码 → 内含技能表（279 刀，[`spellbook::collect`]——
    /// code==Aspb 族 DataA1 逗号 4CC 列表；DotA 图内 485 行）
    pub spellbooks: BTreeMap<[u8; 4], Vec<[u8; 4]>>,
}

impl GameData {
    /// 读取全部标准技能基值，并覆盖 w3a 标准段与自定义段；无 w3a 的图照用基值
    pub fn ability_catalog(&mut self, changes: Option<&ObjectTable>) -> Result<AbilityCatalog> {
        if let Some(table) = changes {
            if table.kind != ObjKind::Abilities {
                return Err(ObjDataError::NotAbilities(table.kind));
            }
        }
        let meta = self.meta(ObjKind::Abilities)?.clone();
        let ids: Vec<[u8; 4]> = self
            .keyed("AbilityData")?
            .keys()
            .filter_map(|key| key.as_bytes().try_into().ok())
            .collect();
        // 施法命令串（aord → Profile 段 Order=，3.11b）：与弹道速度
        // Missilespeed 同机制（元数据 slk=Profile / field=Order）。
        // 先按 id 批量取好再进装配循环（借用分离；只查不遍历）
        let order_of: BTreeMap<[u8; 4], String> = {
            let funcs = self.unit_funcs()?;
            ids.iter()
                .filter_map(|id| {
                    let section = std::str::from_utf8(id).ok()?;
                    funcs
                        .get(section, "Order")
                        .map(|s| (*id, s.trim().to_string()))
                })
                .collect()
        };
        let mut base = BTreeMap::new();
        for id in ids {
            let mut data = AbilityData {
                order: order_of.get(&id).filter(|s| !s.is_empty()).cloned(),
                ..Default::default()
            };
            for field in SCALAR_FIELDS {
                if let Some(row) = meta.rows.get(field) {
                    if let (_, Some(value)) = resolve_base(self, row, id, 0)? {
                        data.set(*field, 0, &value);
                    }
                }
            }
            for field in LEVEL_FIELDS {
                let Some(row) = meta.rows.get(field) else {
                    continue;
                };
                for level in 1..=MAX_ABILITY_LEVELS as i32 {
                    if let (_, Some(value)) = resolve_base(self, row, id, level)? {
                        data.set(*field, level, &value);
                    }
                }
            }
            // DataA/DataB1..4 移速/攻速保留系数（减速刀 + 107 攻速侧）：
            // **字面列名直读**——元数据把 Data 系压平为 field=Data 的短码
            // 族（sla1/spb1…），无法从元数据定位槽位列，只能按 TFT 表列名
            // 直取；ROC 表 Data11 形不接（级联后 TFT 表覆盖，记档）。
            // 防御：非正/非有限值不收（保留系数域 (0,1]，坏数据不减速）
            {
                let key_s = String::from_utf8_lossy(&id).to_string();
                if let Some(row) = self.keyed("AbilityData")?.get(&key_s) {
                    // 行为基座码（第一百八十六刀）：同为字面列直读——
                    // 元数据不覆盖 code（它是 alias 之外的族标识）
                    if let Some(c) = row.get("code").map(w3formats::slk::Cell::as_str) {
                        if let Ok(b) = <[u8; 4]>::try_from(c.as_bytes()) {
                            data.code = Some(b);
                        }
                    }
                    for (i, (col_a, col_b, col_c)) in [
                        ("DataA1", "DataB1", "DataC1"),
                        ("DataA2", "DataB2", "DataC2"),
                        ("DataA3", "DataB3", "DataC3"),
                        ("DataA4", "DataB4", "DataC4"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        if let Some(v) = row.get(*col_a).and_then(w3formats::slk::Cell::as_f64) {
                            if v.is_finite() {
                                // 原值（族语义留给消费方）+ 保留系数域过滤
                                data.data_a[i] = Some(v as f32);
                            }
                            if v.is_finite() && v > 0.0 {
                                data.move_factors[i] = Some(v as f32);
                            }
                        }
                        // B/C 原值（第二百零二刀）：data_b 与 attack_factors
                        // 双读并存（AIab 的 DataB=10 是智力整数，>1 被
                        // 保留系数域滤掉，互不污染）
                        if let Some(v) = row.get(*col_b).and_then(w3formats::slk::Cell::as_f64) {
                            if v.is_finite() {
                                data.data_b[i] = Some(v as f32);
                            }
                            if v.is_finite() && v > 0.0 {
                                data.attack_factors[i] = Some(v as f32);
                            }
                        }
                        if let Some(v) = row.get(*col_c).and_then(w3formats::slk::Cell::as_f64) {
                            if v.is_finite() {
                                data.data_c[i] = Some(v as f32);
                            }
                        }
                    }
                }
                // Aamk「属性加点」阶梯建档（本刀）：族门 = code 列
                //（A0NR/A0QM 同族残行同建档——零引用死码，入册无害）。
                // SLK DataA/B/C 只播前 min(levels, 4) 槽；L5+ 与逐槽
                // 覆写全走 w3a set() 三码臂。levels 此刻已由 SCALAR 段
                // 先行入档（真值——图内 levels 列 =10）
                if data.code == Some(*b"Aamk") {
                    data.hero_stats = Some(Box::new(from_data_columns(
                        data.levels,
                        &data.data_a,
                        &data.data_b,
                        &data.data_c,
                    )));
                }
                // 变身形态对（幻象/变身勘察切片③）：族门只认 AEme——
                // ANcl 复用行 402 条零 UnitID（优化器底码噪音，探针实证），
                // DataA 的 4CC 串在数值读径上恒 None，须专读字符串列。
                // 两列同级齐备才入档（半对 = 坏数据不变身）
                if data.code == Some(*b"AEme") {
                    if let Some(row) = self.keyed("AbilityData")?.get(&key_s) {
                        for (i, (col_alt, col_rev)) in [
                            ("UnitID1", "DataA1"),
                            ("UnitID2", "DataA2"),
                            ("UnitID3", "DataA3"),
                            ("UnitID4", "DataA4"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let code4 = |col: &str| -> Option<[u8; 4]> {
                                let s = row.get(col).map(w3formats::slk::Cell::as_str)?.trim();
                                <[u8; 4]>::try_from(s.as_bytes()).ok()
                            };
                            if let (Some(alt), Some(revert)) = (code4(col_alt), code4(col_rev)) {
                                data.morphs[i] = Some(MorphUnits { alt, revert });
                            }
                        }
                    }
                }
            }
            base.insert(id, data);
        }
        let mut catalog = AbilityCatalog {
            abilities: base.clone(),
            orphans: Vec::new(),
            spellbooks: BTreeMap::new(),
        };
        if let Some(table) = changes {
            for obj in &table.original {
                apply(&base, &mut catalog, obj.original, obj);
            }
            for obj in &table.custom {
                apply(&base, &mut catalog, obj.new, obj);
            }
        }
        // Aspb 容器面（279 刀）：keyed 级联表直读（图内导入 SLK 的
        // 485 行容器全在这层）；w3a 对容器 DataA 的修改不覆盖此表——
        // DotA 实证容器全走图内 SLK，w3a 容器修改归后续记档
        catalog.spellbooks = spellbook::collect(self);
        Ok(catalog)
    }
}

fn apply(
    base: &BTreeMap<[u8; 4], AbilityData>,
    catalog: &mut AbilityCatalog,
    id: [u8; 4],
    obj: &ObjectModification,
) {
    let mut data = base.get(&obj.original).cloned().unwrap_or_default();
    if !base.contains_key(&obj.original) {
        catalog.orphans.push(id);
    }
    for field in &obj.fields {
        data.set(field.field, field.level, &field.value);
    }
    catalog.abilities.insert(id, data);
}

#[cfg(test)]
mod tests;
