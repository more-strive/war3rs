//! 攻防类型族（file_size_limit 拆分刀自 units.rs 迁入——纯搬家零语义）：
//! 攻击类型/护甲类型/HP 回复时段门/第二攻击档画像。`UnitData` 持有四者
//! （`attack_type`/`armor_type`/`regen_type`/`attack2`），路径经 units.rs
//! `pub use` 保持 `w3objdata::AttackKind` 等既有路径稳定。

/// HP 回复时段门（uhrt → UnitBalance.regenType）。生效层值域实证
/// {always, none, night, blight}；night/blight 的时段/荒芜条件未接线——
/// [`RegenType::hp_factor`] 按恒开处理（假设档，挂真机/时钟刀）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RegenType {
    #[default]
    Always,
    /// 不回复（hhou 城镇大厅实证）
    None,
    /// 仅夜间（时段门未接线——按恒开记假设档）
    Night,
    /// 仅荒芜地（同上）
    Blight,
}

impl RegenType {
    /// SLK token → 枚举（未知 token 归 Always——与缺列缺行同语义）
    pub fn from_slk(s: &str) -> Self {
        match s.trim() {
            "none" => RegenType::None,
            "night" => RegenType::Night,
            "blight" => RegenType::Blight,
            _ => RegenType::Always,
        }
    }

    /// 门控后的 HP 基值系数（night/blight 按恒开记假设档）
    pub fn hp_factor(self) -> f32 {
        match self {
            RegenType::None => 0.0,
            _ => 1.0,
        }
    }
}

/// 第二攻击档（UnitWeapons 的 `*2` 列族，元数据 4CC 见各字段注释）。
/// 生效与否由 [`UnitData::attacks_enabled`] bit1 门控——echm（仅攻击二）
/// 与 ugar（双攻击）为 1.26 语料锚点
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Attack2Profile {
    /// 基础伤害（ua2b → dmgplus2）
    pub damage_base: f32,
    /// 骰子数（ua2d → dice2）
    pub damage_dice: f32,
    /// 骰面（ua2s → sides2）
    pub damage_sides: f32,
    /// 射程（ua2r → rangeN2）
    pub range: f32,
    /// 攻击间隔（ua2c → cool2）
    pub interval: f32,
    /// 出手前置（udp2 → dmgpt2）
    pub attack_point: f32,
    /// 攻击收回（ubs2 → backSw2）
    pub backswing: f32,
    /// 远程（ua2w → weapTp2 ≠ normal；echm 为 msplash）
    pub is_ranged: bool,
    /// 攻击类型（ua2t → atkType2；echm 为 magic）
    pub attack_type: AttackKind,
}

/// 攻击类型（atkType1 的 SLK 值域；w3sim 侧各有同值枚举，桥映射——classify 模式）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AttackKind {
    #[default]
    Normal,
    Piercing,
    Siege,
    Magic,
    Chaos,
    Hero,
    Spell,
}

impl AttackKind {
    /// SLK token（大小写不敏感）；未知 token → Normal（假设档记此处）
    pub fn from_slk(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "piercing" | "pierce" => Self::Piercing,
            "siege" => Self::Siege,
            "magic" => Self::Magic,
            "chaos" => Self::Chaos,
            "hero" => Self::Hero,
            "spell" => Self::Spell,
            _ => Self::Normal,
        }
    }
}

/// 护甲类型（defType 的 SLK 值域：small/medium/large/fort/hero/normal/divine）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ArmorKind {
    Light,
    #[default]
    Medium,
    Heavy,
    Fortified,
    Hero,
    Unarmored,
    Divine,
}

impl ArmorKind {
    /// SLK token（大小写不敏感）；未知 token → Medium（假设档记此处）
    pub fn from_slk(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "small" | "light" => Self::Light,
            "large" | "heavy" => Self::Heavy,
            "fort" | "fortified" => Self::Fortified,
            "hero" => Self::Hero,
            "normal" | "none" | "unarmored" | "_" => Self::Unarmored,
            "divine" => Self::Divine,
            _ => Self::Medium,
        }
    }
}
