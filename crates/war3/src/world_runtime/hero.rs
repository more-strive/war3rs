//! 英雄系统运行时域（E-0308 首批可落码契约 H1–H6 消费；纯消费零新取证）。
//!
//! 证据来源：`docs/evidence/e0308.md` Q1–Q5 与 `evidence/summaries/e0308-hero-emu.txt`
//! V1–V6（全部真字节 0 ULP 对拍）。
//!
//! 边界声明（未闭项不猜测填补）：
//! - `U-H1`：`GetHeroProperName` 称谓分配器与 `Propernames` 文本 Profile 读取未闭；
//! - `U-H2`/`U-H3`：击杀死亡分经验宿主与 `TWN1..TWN9` 升级数据表读出体未闭；
//! - `U-H4`：祭坛/酒馆排队复活状态机、特效/音效与死亡入槽上游站未闭；
//! - `U-H5`：物品/光环技能 `vt+0x2d4` 写入面与回血/回蓝修饰器逐帧结算通过绿字钩子解耦。

pub mod attrs;
pub mod exp;
pub mod profile;
pub mod proper_name;
pub mod regen;
pub mod revive;
pub mod setup;
pub mod skills;
pub mod tables;
pub mod xp;

/// 幻象旗标位（`[CUnit + 0x5c] & 0x4000_0000 != 0`，E-0308 Q1 `IsUnitIllusion @ 0x6f1e88c0`）。
pub const HERO_FLAG_ILLUSION: u32 = 0x4000_0000;

/// 死亡旗标位（`[CUnit + 0x5c] & 0x100 != 0`，E-0308 Q5 `CUnit_ReviveHero @ 0x6f678380`）。
pub const HERO_FLAG_DEAD: u32 = 0x0000_0100;

/// 尸体相关清理掩码（`[CUnit + 0x5c] &= ~0x2c00, &= ~0x4`，E-0308 Q5 `Unit_ReviveFinalize @ 0x6f677ef0`）。
pub const HERO_FLAG_REVIVE_CLEAR_MASK: u32 = 0x0000_2d04;

/// 能力标志位 bit7（`[CAbilityHero + 0x20] & 0x80`，控制 Int 回蓝修饰器挂载）。
pub const HERO_ABIL_FLAG_MANA_REGEN: u32 = 0x0000_0080;

/// 纯位运算英雄 ID 判定（`IsHeroUnitId @ 0x6f1e7b50`，E-0308 Q1）。
///
/// fourCC 最高字节在 ASCII `'A'..='Z'`（`0x41..=0x5a`）即返回 `true`，不查对象表。
#[inline]
pub const fn is_hero_unit_id(unit_id: u32) -> bool {
    ((unit_id >> 24).wrapping_sub(0x41)) <= 0x19
}

/// 英雄主属性枚举（`[CAbilityHero + 0xcc]`，E-0308 Q1 `0x6f64f61b` / `0x6f50b4c0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum PrimaryAttr {
    Str = 1,
    Int = 2,
    Agi = 3,
}

impl Default for PrimaryAttr {
    fn default() -> Self {
        Self::Str
    }
}

impl PrimaryAttr {
    /// 装载 `UnitBalance.slk::Primary` 按首字节编码：
    /// `'I'/'i' -> Int(2)`、`'A'/'a' -> Agi(3)`、其余（含 `'S'`）-> `Str(1)`。
    pub fn from_slk_str(s: &str) -> Self {
        match s.as_bytes().first().copied() {
            Some(b'I' | b'i') => Self::Int,
            Some(b'A' | b'a') => Self::Agi,
            _ => Self::Str,
        }
    }
}

/// 5 槽英雄可学技能定义（`[CAbilityHero + 0xf4..+0x134]`，E-0308 Q1/Q4）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HeroAbilitySlot {
    /// 技能 fourCC（0 表示空槽）。
    pub ability_id: u32,
    /// 最大等级（`AbilityDef+0x3c`）。
    pub max_level: u32,
    /// 基础需求英雄等级（`AbilityDef+0x40`）。
    pub req_level: u32,
    /// 跳级步长（`AbilityDef+0x44`，0 时回退 `MiscGame::HeroAbilityLevelSkip`）。
    pub level_skip: u32,
}

impl HeroAbilitySlot {
    pub const fn new(ability_id: u32, max_level: u32, req_level: u32, level_skip: u32) -> Self {
        Self {
            ability_id,
            max_level,
            req_level,
            level_skip,
        }
    }

    pub const fn empty() -> Self {
        Self {
            ability_id: 0,
            max_level: 0,
            req_level: 0,
            level_skip: 0,
        }
    }
}

/// 6 项已应用衍生加成缓存（`[CAbilityHero + 0x9c/+0xa4/+0xb0/+0xb8/+0xc0/+0xc8]`）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct HeroDerivedCache {
    pub primary_attack: f32,
    pub str_max_life: f32,
    pub agi_defense: f32,
    pub agi_move_speed: f32,
    pub agi_attack_speed: f32,
    pub int_max_mana: f32,
    pub str_life_regen: f32,
    pub int_mana_regen: f32,
}

/// `CAbilityHero` (`'AHer'`) 核心状态容器（E-0308 H1，挂于 `UnitRecord::hero: Option<HeroState>`）。
#[derive(Debug, Clone, PartialEq)]
pub struct HeroState {
    /// `+0x020` 能力标志（`Setup` 置 `0x80`）。
    pub abil_flags: u32,
    /// `+0x06c` 0-based 英雄等级（`GetHeroLevel` 返 `level_0based + 1`）。
    pub level_0based: i32,
    /// `+0x08c` 当前累计 XP。
    pub xp: i32,
    /// `+0x0ec` XP 挂起标志（`SuspendHeroXP` 直写）。
    pub suspend_xp: bool,
    /// `+0x090` 未分配技能点（`Setup` 初值 `min(1, sum(max_lv))`）。
    pub skill_points: i32,
    /// `+0x0cc` 主属性枚举（1=STR, 2=INT, 3=AGI）。
    pub primary_attr: PrimaryAttr,
    /// `+0x094` Str 基础+绿字槽（不含升级成长）。
    pub str_base_plus_bonus: i32,
    /// `+0x0a8` Agi 基础+绿字槽（不含升级成长）。
    pub agi_base_plus_bonus: i32,
    /// `+0x07c` Int 基础+绿字槽（不含升级成长）。
    pub int_base_plus_bonus: i32,
    /// `+0x0d4` / `+0x0e4` / `+0x0dc` 每级属性成长 softfloat。
    pub str_plus: f32,
    pub agi_plus: f32,
    pub int_plus: f32,
    /// `+0x09c..+0x0c8` 已应用的衍生加成缓存。
    pub derived_cache: HeroDerivedCache,
    /// `+0x0e8` / `+0x0ea` 称谓索引与重复后缀序号（U-H1 预留）。
    pub proper_name_idx: u16,
    pub proper_name_suffix: u16,
    /// `+0x0f4..+0x134` 5 槽可学英雄技能定义。
    pub ability_slots: [HeroAbilitySlot; 5],
    /// `+0x138` 玩家英雄训练序号。
    pub player_hero_ordinal: u32,
    /// 英雄是否正在祭坛/酒馆排队复活（`ReviveHero` 门 4，U-H4 预留）。
    pub queued_for_revive: bool,
    /// 英雄基础最大生命与 `mana0`（默认 100.0，供 `ReviveHero` 满血+`mana0` 初值）。
    pub max_life: f32,
    pub mana0: f32,
    /// 英雄人口占用（默认 5，供 `ReviveHero` 门 5 `FoodCeiling` 校验）。
    pub food_used: i32,
}

impl Default for HeroState {
    fn default() -> Self {
        Self::new_default(PrimaryAttr::Str, 0, 0, 0, 0.0, 0.0, 0.0)
    }
}

impl HeroState {
    pub fn new_default(
        primary_attr: PrimaryAttr,
        str_base: i32,
        agi_base: i32,
        int_base: i32,
        str_plus: f32,
        agi_plus: f32,
        int_plus: f32,
    ) -> Self {
        Self {
            abil_flags: HERO_ABIL_FLAG_MANA_REGEN,
            level_0based: 0,
            xp: 0,
            suspend_xp: false,
            skill_points: 1,
            primary_attr,
            str_base_plus_bonus: str_base,
            agi_base_plus_bonus: agi_base,
            int_base_plus_bonus: int_base,
            str_plus,
            agi_plus,
            int_plus,
            derived_cache: HeroDerivedCache::default(),
            proper_name_idx: 0,
            proper_name_suffix: 0,
            ability_slots: [HeroAbilitySlot::empty(); 5],
            player_hero_ordinal: 0,
            queued_for_revive: false,
            max_life: 500.0,
            mana0: 100.0,
            food_used: 5,
        }
    }

    /// 由对象数据装配的初始状态（[`setup::HeroSetupProfile`]）构造英雄状态：
    /// 覆盖 E-0308 Q1/Q5 已锚定的主属性、三围基础/成长、5 槽技能定义、`mana0`
    /// 与人口占用；技能点初值按 `Setup` 语义 `min(1, sum(max_lv))` 计算。
    /// 其余字段保留默认/构造器初值（边界见 [`setup`] 模块头注）。
    pub fn from_setup(profile: &setup::HeroSetupProfile) -> Self {
        let max_sum: u64 = profile
            .ability_slots
            .iter()
            .map(|s| u64::from(s.max_level))
            .sum();
        let mut hero = Self {
            primary_attr: profile.primary_attr,
            str_base_plus_bonus: profile.strength,
            agi_base_plus_bonus: profile.agility,
            int_base_plus_bonus: profile.intellect,
            str_plus: profile.str_plus,
            agi_plus: profile.agi_plus,
            int_plus: profile.int_plus,
            ability_slots: profile.ability_slots,
            skill_points: i32::from(max_sum > 0),
            mana0: profile.mana0,
            food_used: profile.food_used,
            ..Self::default()
        };
        hero.abil_flags |= HERO_ABIL_FLAG_MANA_REGEN;
        hero
    }
}
