//! 数值消费面：SLK 元数据解析基值，再叠加 w3u；Profile 段（*UnitFunc.txt）
//! 经 `crate::profile` 解析。不加载模型。自定义对象继承父本的原始 SLK 行
//! （同 merge_table），不继承父本的地图修改。

use std::collections::BTreeMap;

use w3formats::w3o::{FieldValue, ObjKind, ObjectModification, ObjectTable};

use crate::{resolve_base, GameData, ObjDataError, Result};

const FIELDS: &[[u8; 4]] = &[
    *b"uhpm", *b"umpm", *b"umpi", *b"umvs", *b"udef", *b"ua1b", *b"ua1d", *b"ua1s", *b"ua1r",
    *b"ua1c", *b"uacq", *b"usid", *b"usin", *b"ubdg", *b"utyp", *b"umvt", *b"udp1", *b"ubs1",
    *b"ua1w", *b"ua1t", *b"ua1g", *b"udty", *b"ua1z", *b"uaen", *b"ucol", *b"ua2b", *b"ua2d",
    *b"ua2s", *b"ua2r", *b"ua2c", *b"ua2w", *b"ua2t", *b"ua2g", *b"udp2", *b"ubs2", *b"ulev",
    *b"ustr", *b"ustp", *b"uagi", *b"uagp", *b"uint", *b"uinp", *b"upra", *b"uhpr", *b"umpr",
    *b"uhrt", *b"ugol", *b"upoi",
];

// —— 分类位（bit = 1 << JASS UNIT_TYPE 码，双 crate 同值对应，桥接原样拷贝）——
// 码锚点 = patch_common.j ConvertUnitType 实参：GIANT=9 SUMMONED=10 UNDEAD=14
// MECHANICAL=15 PEON=16 SAPPER=17 TOWNHALL=18 ANCIENT=19 TAUREN=20
pub const CLASS_GIANT: u32 = 1 << 9;
pub const CLASS_SUMMONED: u32 = 1 << 10;
pub const CLASS_UNDEAD: u32 = 1 << 14;
pub const CLASS_MECHANICAL: u32 = 1 << 15;
pub const CLASS_PEON: u32 = 1 << 16;
pub const CLASS_SAPPER: u32 = 1 << 17;
pub const CLASS_TOWNHALL: u32 = 1 << 18;
pub const CLASS_ANCIENT: u32 = 1 << 19;
pub const CLASS_TAUREN: u32 = 1 << 20;

/// 未计升级、英雄属性、技能或光环的基础数值；单位和秒均保持 SLK 口径。
/// 分类位来源（生效层 SLK 实证，2026-11-03）：isbldg（建筑）、type 逗号表
/// （分类）、movetp（foot/horse/amph=地面，fly/hover/float=飞行，_=无）、
/// sort2∈{uher,vher}=英雄——后者不是元数据字段，直读底表列。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnitData {
    pub max_life: f32,
    pub max_mana: f32,
    pub initial_mana: f32,
    pub move_speed: f32,
    pub armor: f32,
    pub damage_base: f32,
    pub damage_dice: f32,
    pub damage_sides: f32,
    pub attack_range: f32,
    pub attack_interval: f32,
    pub acquisition_range: f32,
    pub day_vision: f32,
    pub night_vision: f32,
    /// 英雄（UnitBalance.sort2 = uher/vher；defType=="hero" 漏 3 个战役位，
    /// sort2 全中 88 个——选 sort2，假设档：引擎真判据未逆向，换判据只动此处）
    pub is_hero: bool,
    /// 建筑（UnitBalance.isbldg ≠ 0）
    pub is_building: bool,
    /// 地面/飞行移动（UnitData.movetp；hover/float 计飞行——气旋/浮行单位
    /// 可被对空攻击，社区共识；假设档记此）
    pub moves_ground: bool,
    pub moves_flying: bool,
    /// 逗号分类表位或（见 CLASS_* 常量；未知 token 忽略）
    pub classes: u32,
    /// 出手前置（UnitWeapons.dmgpt1，秒；战斗 v1 消费）
    pub attack_point: f32,
    /// 攻击收回（UnitWeapons.backSw1，秒）——v1 折叠进 BAT 不消费，读出备用
    /// （取消后摇提前下一击是后续刀）
    pub backswing: f32,
    /// 远程攻击（UnitWeapons.weapTp1 ≠ normal）
    pub is_ranged: bool,
    /// 近战攻击者（UnitWeapons.weapTp1 = normal 且真有武器——'-'/'_'/空
    /// 或列缺席 = 无武器，与本字段互斥的 [`UnitData::attacks_ranged`] 同为
    /// false；`IsUnitType(MELEE_ATTACKER)` 真值源，classify 刀）
    pub attacks_melee: bool,
    /// 远程攻击者（weapTp1 = missile/artillery 等真 token）。与既有的
    /// [`UnitData::is_ranged`] 差别：is_ranged 把列缺席/'-' 也判近战
    /// （模板值门控口径，行为保持零漂移）；本对以「真有武器」为前提
    pub attacks_ranged: bool,
    /// 攻击一目标位（ua1g→UnitWeapons.targs1 逗号表）：air/ground token
    /// 与否——**原始档数据，不计生效位**；读面走
    /// [`UnitData::attacks_flying`]/[`UnitData::attacks_ground`]（weapsOn
    /// 门控折算，hgyr 门控铁证：targs2 的 ground 惰性不计数）。词表实测
    /// 8 个（air/ground/structure/debris/item/ward/tree/wall），分类只消费两枚
    pub targs1_flying: bool,
    pub targs1_ground: bool,
    /// 攻击二目标位（ua2g→targs2；同 [`UnitData::targs1_flying`] 族口径）
    pub targs2_flying: bool,
    pub targs2_ground: bool,
    /// 攻击类型（UnitWeapons.atkType1，减免表行键）
    pub attack_type: AttackKind,
    /// 护甲类型（UnitBalance.defType，减免表列键）
    pub armor_type: ArmorKind,
    /// 弹道速度（Profile 段 `Missilespeed`，元数据键 ua1z/ua2z 同键别名——
    /// 引擎弹道速度是单位级单值；单位/秒，SLK 口径）。
    /// `None` = 段内无键（真近战，如 hfoo）；近战单位也可能带模板值——
    /// 是否消费由 `is_ranged` 门控，桥接层据此前设 AttackProfile.projectile
    pub projectile_speed: Option<f32>,
    /// 启用的攻击位（UnitWeapons.weapsOn，元数据键 uaen，ty=attackBits）：
    /// bit0=攻击一、bit1=攻击二。生效层全量分布（836 单位实测）{0:249 无攻击,
    /// 1:530 仅攻击一, 2:1 仅攻击二(echm 奇美拉), 3:56 双攻击(ugar 石像鬼等)}
    /// ——攻击档是否生效以本位为准，数值字段只是惰性数据
    pub attacks_enabled: u8,
    /// 第二攻击档数值（UnitWeapons.\*2 列；见 [`Attack2Profile`]）。
    /// 攻击一字段因桥/sim 消费面已平铺在本结构，攻击二收拢成组——
    /// 未来攻击一归组时以本结构为落点
    pub attack2: Attack2Profile,
    /// 碰撞尺寸（UnitBalance.collision，元数据键 ucol；SLK 原始值）。
    /// 生效层值域 8~196 且非 16/32/48 整齐（31 有 86 个）——
    /// 引擎档位量化（16≡31 同档）归 w3sim 3.7，数据侧存真值
    pub collision_size: f32,
    /// 单位等级（ulev → UnitBalance.level；3.5 击杀 XP 授予表行键）。
    /// 注意口径：这是**对象数据等级**（被杀时按此查授予表），英雄的
    /// 当前等级是运行态（VM hero 域），出生恒 1——两者不同物
    pub level: f32,
    /// 英雄三围基值（UnitBalance.STR/AGI/INT，元数据键 ustr/uagi/uint；
    /// 3.5 成长喂数——出生态经桥 HeroSeed 急建档）
    pub hero_str: f32,
    pub hero_agi: f32,
    pub hero_int: f32,
    /// 三围每级成长（STRplus/AGIplus/INTplus，unreal——1.8/3.2 等小数
    /// 成长靠 VM 侧累加器保精，见 hero 域）
    pub hero_str_growth: f32,
    pub hero_agi_growth: f32,
    pub hero_int_growth: f32,
    /// 主属性（upra → Primary，token STR/AGI/INT；'_' 缺席 = None）。
    /// v1 记账不消费（三围→伤害加成是 3.3/M5 面），桥可读
    pub primary_attr: Option<PrimaryAttr>,
    /// 基础 HP 回复（uhpr → UnitBalance.regenHP，每秒；生效层实证
    /// hfoo/hrif=0.25、**DotA 图内古树 etol/unpl=3**——3.5 余量刀：
    /// 96 刀「非英雄零回复」假设档闭账的喂数据）。受 regen_type 门控
    pub hp_regen: f32,
    /// 基础法力回复（umpr → UnitBalance.regenMana，每秒；无时段门——
    /// regenType 只管 HP。生效层英雄基线 0.01，图内 251 行非零）
    pub mana_regen: f32,
    /// HP 回复时段门（uhrt → regenType；生效层值域四值实证）
    pub regen_type: RegenType,
    /// 金价（ugol → UnitBalance.goldcost——列名全小写，175 探针定案）。
    /// 酒馆卖单位的引擎查扣真值源：底表 hfoo 135 / 英雄 425；DotA 图内
    /// 英雄异价（h09G=50 … h09I=1050）——引擎按 overlay 值收金
    pub gold_cost: i32,
    /// 点值（upoi → **UnitData 表** `points` 列——注意不是 UnitBalance，
    /// 175 探针定案）。GetUnitPointValue 真值源；底表样本恒 100
    pub point_value: i32,
}

/// 主属性（UnitBalance.Primary 的 token 值域）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryAttr {
    Str,
    Agi,
    Int,
}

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

impl UnitData {
    fn set(&mut self, field: [u8; 4], value: &FieldValue) {
        // 分类三字段走字符串/布尔路径（元数据 type = unitClass/moveType/bool）
        match &field {
            b"ubdg" => {
                self.is_building = match value {
                    FieldValue::Int(v) => *v != 0,
                    FieldValue::Str(s) => s.trim().parse::<i32>().is_ok_and(|v| v != 0),
                    _ => false,
                };
                return;
            }
            b"utyp" => {
                if let FieldValue::Str(s) = value {
                    self.classes = parse_classes(s);
                }
                return;
            }
            b"umvt" => {
                if let FieldValue::Str(s) = value {
                    match s.trim() {
                        "foot" | "horse" | "amph" => self.moves_ground = true,
                        "fly" | "hover" | "float" => self.moves_flying = true,
                        _ => {}
                    }
                }
                return;
            }
            b"ua1w" => {
                // weaponType 三态：normal = 近战即时；missile/artillery 等
                // 真 token = 远程；'-'/'_'/空 = 无武器（近战/远程攻击者
                // 双 false——原版语义：无攻击单位两谓词皆否）。is_ranged
                // 保持既有口径（缺席/'-' 判近战）零漂移
                if let FieldValue::Str(s) = value {
                    let t = s.trim();
                    let armed = !matches!(t, "_" | "-" | "");
                    self.attacks_melee = armed && t == "normal";
                    self.attacks_ranged = armed && t != "normal";
                    self.is_ranged = !is_melee_token(s);
                }
                return;
            }
            b"ua1t" => {
                if let FieldValue::Str(s) = value {
                    self.attack_type = AttackKind::from_slk(s);
                }
                return;
            }
            b"ua1g" => {
                // 目标词表逗号表（'-'/'_'/空 = 无目标）；原始档数据不计
                // 生效位——折算在 attacks_flying()/attacks_ground() 读面
                if let FieldValue::Str(s) = value {
                    self.targs1_flying = has_targ_token(s, "air");
                    self.targs1_ground = has_targ_token(s, "ground");
                }
                return;
            }
            b"udty" => {
                if let FieldValue::Str(s) = value {
                    self.armor_type = ArmorKind::from_slk(s);
                }
                return;
            }
            b"uhrt" => {
                if let FieldValue::Str(s) = value {
                    self.regen_type = RegenType::from_slk(s);
                }
                return;
            }
            // ua1z/ua2z 同键别名：引擎弹道速度是单位级单值（Profile
            // Missilespeed 无 1/2 后缀，元数据两行同指一键——生效层实证）
            b"ua1z" | b"ua2z" => {
                self.set_projectile(value);
                return;
            }
            b"uaen" => {
                // 攻击启用位（attackBits）：元数据 type 非数值 → Str 路径为主
                let bits = match value {
                    FieldValue::Int(v) => *v,
                    FieldValue::Str(s) => match s.trim().parse::<i32>() {
                        Ok(v) => v,
                        _ => return,
                    },
                    _ => return,
                };
                self.attacks_enabled = bits.clamp(0, 3) as u8;
                return;
            }
            b"ua2w" => {
                if let FieldValue::Str(s) = value {
                    self.attack2.is_ranged = !is_melee_token(s);
                }
                return;
            }
            b"upra" => {
                if let FieldValue::Str(s) = value {
                    self.primary_attr = match s.trim().to_ascii_uppercase().as_str() {
                        "STR" => Some(PrimaryAttr::Str),
                        "AGI" => Some(PrimaryAttr::Agi),
                        "INT" => Some(PrimaryAttr::Int),
                        _ => None,
                    };
                }
                return;
            }
            b"ua2t" => {
                if let FieldValue::Str(s) = value {
                    self.attack2.attack_type = AttackKind::from_slk(s);
                }
                return;
            }
            b"ua2g" => {
                if let FieldValue::Str(s) = value {
                    self.targs2_flying = has_targ_token(s, "air");
                    self.targs2_ground = has_targ_token(s, "ground");
                }
                return;
            }
            _ => {}
        }
        let v = match value {
            FieldValue::Int(v) => *v as f32,
            FieldValue::Real(v) | FieldValue::Unreal(v) if v.is_finite() => *v,
            _ => return,
        };
        match &field {
            b"uhpm" => self.max_life = v.max(0.0),
            b"umpm" => self.max_mana = v.max(0.0),
            b"umpi" => self.initial_mana = v.max(0.0),
            b"uhpr" => self.hp_regen = v.max(0.0),
            b"umpr" => self.mana_regen = v.max(0.0),
            b"umvs" => self.move_speed = v.max(0.0),
            b"udef" => self.armor = v,
            b"ua1b" => self.damage_base = v,
            b"ua1d" => self.damage_dice = v.max(0.0),
            b"ua1s" => self.damage_sides = v.max(0.0),
            b"ua1r" => self.attack_range = v.max(0.0),
            b"ua1c" => self.attack_interval = v.max(0.0),
            b"uacq" => self.acquisition_range = v.max(0.0),
            b"usid" => self.day_vision = v.max(0.0),
            b"usin" => self.night_vision = v.max(0.0),
            b"udp1" => self.attack_point = v.max(0.0),
            b"ubs1" => self.backswing = v.max(0.0),
            b"ucol" => self.collision_size = v.max(0.0),
            b"ua2b" => self.attack2.damage_base = v,
            b"ua2d" => self.attack2.damage_dice = v.max(0.0),
            b"ua2s" => self.attack2.damage_sides = v.max(0.0),
            b"ua2r" => self.attack2.range = v.max(0.0),
            b"ua2c" => self.attack2.interval = v.max(0.0),
            b"udp2" => self.attack2.attack_point = v.max(0.0),
            b"ubs2" => self.attack2.backswing = v.max(0.0),
            b"ulev" => self.level = v.max(0.0),
            b"ustr" => self.hero_str = v.max(0.0),
            b"uagi" => self.hero_agi = v.max(0.0),
            b"uint" => self.hero_int = v.max(0.0),
            b"ustp" => self.hero_str_growth = v.max(0.0),
            b"uagp" => self.hero_agi_growth = v.max(0.0),
            b"uinp" => self.hero_int_growth = v.max(0.0),
            // 金价/点值（ugol→UnitBalance.goldcost、upoi→UnitData.points，
            // 175 探针定案列名与表归属）；负值/缺席保持 0
            b"ugol" => self.gold_cost = (v.max(0.0)) as i32,
            b"upoi" => self.point_value = (v.max(0.0)) as i32,
            _ => {}
        }
    }

    /// 弹道速度写入：数值路径 + 字符串容错（地图修改表可能存成 unreal/str）
    fn set_projectile(&mut self, value: &FieldValue) {
        let v = match value {
            FieldValue::Int(v) => *v as f32,
            FieldValue::Real(v) | FieldValue::Unreal(v) if v.is_finite() => *v,
            FieldValue::Str(s) => match s.trim().parse::<f32>() {
                Ok(v) if v.is_finite() => v,
                _ => return,
            },
            _ => return,
        };
        self.projectile_speed = Some(v.max(0.0));
    }

    /// 骰子尚未接 RNG，消费方可明确选择范围端点；不把范围伪装为实际掷骰。
    pub fn damage_range(&self) -> (f32, f32) {
        dice_range(self.damage_base, self.damage_dice, self.damage_sides)
    }

    /// 可对空（UNIT_TYPE_ATTACKS_FLYING=5 真值源）：任一**生效**攻击档的
    /// targ 列含 air。生效位 = attacks_enabled（weapsOn）对应档——hgyr
    /// 门控铁证（weapsOn=1 仅攻击一，targs2 的 ground 惰性不计数）；
    /// weapsOn=0/缺席 = 无生效档双 false（nzep 与 melee/ranged 无武器同态）。
    /// 假设档：引擎谓词是否同样按 weapsOn 门控未逆向（gated 与本表
    /// 「惰性档不消费」纪律同源），挂 REA/真机终审
    pub fn attacks_flying(&self) -> bool {
        (self.attacks_enabled & 1 != 0 && self.targs1_flying)
            || (self.attacks_enabled & 2 != 0 && self.targs2_flying)
    }

    /// 可对地（码 6；同 [`UnitData::attacks_flying`] 门控口径，token=ground）
    pub fn attacks_ground(&self) -> bool {
        (self.attacks_enabled & 1 != 0 && self.targs1_ground)
            || (self.attacks_enabled & 2 != 0 && self.targs2_ground)
    }
}

/// 骰子范围（base+dice … base+dice×sides；sides<1 退化为定点）
fn dice_range(base: f32, dice: f32, sides: f32) -> (f32, f32) {
    let dice = dice.floor();
    let sides = sides.floor();
    if sides < 1.0 {
        let base = base.max(0.0);
        return (base, base);
    }
    ((base + dice).max(0.0), (base + dice * sides).max(0.0))
}

/// weaponType 列的近战 token（normal=即时近战；"-" 列缺席形态也算——
/// 生效层无 bit 开而 token 非法的单位，双保险）
fn is_melee_token(s: &str) -> bool {
    matches!(s.trim(), "normal" | "_" | "-" | "")
}

/// targ 逗号表 token 判定（大小写不敏感——值域全小写实测，防御面）
fn has_targ_token(s: &str, want: &str) -> bool {
    s.split(',').any(|t| t.trim().eq_ignore_ascii_case(want))
}

impl Attack2Profile {
    /// 攻击二骰子范围（同 [`UnitData::damage_range`] 口径）
    pub fn damage_range(&self) -> (f32, f32) {
        dice_range(self.damage_base, self.damage_dice, self.damage_sides)
    }
}

/// 确定顺序的单位目录；孤儿保留记录，调用方可在报告中识别缺父本的保护图对象。
#[derive(Debug, Clone, Default)]
pub struct UnitCatalog {
    pub units: BTreeMap<[u8; 4], UnitData>,
    pub orphans: Vec<[u8; 4]>,
    /// 单位自带技能表（uabi → UnitAbilities.slk 的 abilList，115 刀）：
    /// 底表 567/812 行带值（hfoo=Adef,Aihn / hrif=Aihn / Hamg=AInv 语料
    /// 锚）。独立于 UnitData（保其 Copy——Vec 不入体）；桥 spawn 时经
    /// UnitInitialState.native_abilities 入 VM 册 level=1——15 刀
    /// GetUnitAbilityLevel 册系统的出生补全 + 被动/暴击管线地基
    pub abilities: BTreeMap<[u8; 4], Vec<[u8; 4]>>,
    /// 商店/酒馆卖品面（usei=Sellitems / useu=Sellunits，Profile 段）：
    /// 底表 `*UnitFunc.txt` 的逗号对象码表（非 SLK 字段）。独立侧表
    /// （同 abilities 先例——保 UnitData: Copy，Vec 不入体）。**真图实证**：
    /// DotA 酒馆 37 段全 Sellunits（n005=12 英雄）、**物品店零 Sellitems**
    /// ——物品店走商店自有库存面（记档，购买链消费归后续）
    pub sales: BTreeMap<[u8; 4], SellLists>,
    /// 名字层（183 刀）：4CC → `Name=`（`Units\*UnitStrings.txt` 段合并；
    /// 语言随安装，DotA 优化图的图内段整表替换后为英文名）。独立侧表
    /// （同 abilities/sales 先例——保 `UnitData: Copy`，String 不入体）
    pub names: BTreeMap<[u8; 4], String>,
    /// 英雄名册（`Propernames=` 逗号表，保序保重）：`GetHeroProperName`
    /// 的取值源——原版按该类型的创建序轮取（索引规则见 jassvm hero 域）
    pub proper_names: BTreeMap<[u8; 4], Vec<String>>,
    /// 图标层（S2 余量）：4CC → `Art=`（`uico` 元数据正规链 → Profile 段
    /// `Units\*UnitFunc.txt`——usei/useu 同径；**真语料定案 2026-11-06**：
    /// unitUI.slk 无图标列、DotA 优化图无 w3u——自定义单位（E0xx 酒馆
    /// 英雄）全在图内 SLK 影子表，图标只此一源）。独立侧表（同
    /// abilities/names 先例——保 `UnitData: Copy`，String 不入体）
    pub icons: BTreeMap<[u8; 4], String>,
}

/// id 映射表（目录/侧表同构 `BTreeMap<[u8; 4], V>`）的**跨源查找**：
/// 精确命中优先，回退逐字节 ASCII 大小写不敏感。305 刀 `keyed_row`
/// 同款机器的消费侧延伸（306 余量·另刀）：目录键保持表内原文
/// （`Hpal`/`Hamg`/`Emoo`~`Etyr` 怪癖族——`keyed()` 键枚举口径自洽
/// 不动），而跨来源的 id——wire rawcode、脚本 spawn 定义、morph alt
/// ——通常小写，精确匹配对怪癖族全灭。同表真有仅 case 差双行时
/// 精确语义不回退（键集无碰撞组由 `keyed_row_casing` 语料锁背书）。
///
/// 消费方：w3bridge spawn/morph/暴击侧表查目录（`resolve_base` 咽喉
/// 之外的第二咽喉；sim.rs 侧查表点在途面让位，落库后补线）。
pub fn id_lookup<'a, V>(map: &'a BTreeMap<[u8; 4], V>, id: &[u8; 4]) -> Option<&'a V> {
    if let Some(v) = map.get(id) {
        return Some(v);
    }
    map.iter()
        .find(|(k, _)| k.iter().zip(id).all(|(a, b)| a.eq_ignore_ascii_case(b)))
        .map(|(_, v)| v)
}

/// 一个单位的卖品表（Profile 段逗号对象码；空表不入侧表）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SellLists {
    /// Sellitems（物品 4CC 表）
    pub items: Vec<[u8; 4]>,
    /// Sellunits（单位 4CC 表——酒馆卖英雄）
    pub units: Vec<[u8; 4]>,
}

/// Profile 段逗号对象码表（Sellitems/Sellunits）：trim、跳过 `-`/`_`/空，
/// 非 4 字节 token 忽略（与 abilList 清单同规）
fn parse_comma_list(s: &str) -> Vec<[u8; 4]> {
    s.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty() && *t != "_" && *t != "-")
        .filter_map(|t| t.as_bytes().try_into().ok())
        .collect()
}

/// type 逗号表 → 分类位或（大小写不敏感；Ward/standon/neutral 等无
/// UNIT_TYPE 常量的 token 忽略——生效层 6.83d 观测值域见模块注释）
fn parse_classes(s: &str) -> u32 {
    s.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty() && *t != "_")
        .map(|t| match t.to_ascii_lowercase().as_str() {
            "giant" => CLASS_GIANT,
            "summoned" => CLASS_SUMMONED,
            "undead" => CLASS_UNDEAD,
            "mechanical" => CLASS_MECHANICAL,
            "peon" => CLASS_PEON,
            "sapper" => CLASS_SAPPER,
            "townhall" => CLASS_TOWNHALL,
            "ancient" => CLASS_ANCIENT,
            "tauren" => CLASS_TAUREN,
            _ => 0,
        })
        .fold(0, |acc, bit| acc | bit)
}

impl GameData {
    /// 模型路径（`umdl` 元数据行 → UnitData 底表 `file` 列）——R3 三缝之一
    /// 在 objdata 侧的落点（ART3D §5）。
    ///
    /// 独立访问器而不进 [`UnitData`]：那是 `Copy` 的数值面（桥/sim 逐字段
    /// 消费），加 String 字段会把 Copy 拆掉并波及全部下游；路径只有渲染与
    /// 工具消费，不进战斗数值管线。返回归档相对路径（反斜杠）；空串/缺席
    /// = `None`（调用方走图标精灵降级）。
    ///
    /// 余量记档：w3u 的模型覆盖（改 `umdl` 的自定义单位，DotA 换皮英雄）
    /// 走 base 值，覆盖层待 R3 消费时接 `merge_table` 同款管线。
    pub fn unit_model(&mut self, id: &[u8; 4]) -> Result<Option<String>> {
        let Some(row) = self.meta(ObjKind::Units)?.rows.get(b"umdl").cloned() else {
            return Ok(None);
        };
        let (_, value) = resolve_base(self, &row, *id, 0)?;
        // UnitUI 的 file 列不带扩展名（`units\\human\\Footman\\Footman`）——
        // 归档里是编译后的 .mdx；装饰物表同款口径（props.rs 的 resolve 先例）。
        // 大小写保持数据原样：MPQ 查找大小写不敏感。
        match value {
            Some(FieldValue::Str(s)) if !s.trim().is_empty() => {
                let mut p = s.trim().replace('/', "\\");
                let lower = p.to_ascii_lowercase();
                if !(lower.ends_with(".mdx") || lower.ends_with(".mdl")) {
                    p.push_str(".mdx");
                }
                Ok(Some(p))
            }
            _ => Ok(None),
        }
    }

    /// 读取全部标准单位基值，并覆盖标准段与自定义段；无 w3u 的图照用基值。
    pub fn unit_catalog(&mut self, changes: Option<&ObjectTable>) -> Result<UnitCatalog> {
        if let Some(table) = changes {
            if table.kind != ObjKind::Units {
                return Err(ObjDataError::NotUnits(table.kind));
            }
        }
        let meta = self.meta(ObjKind::Units)?.clone();
        let mut ids: Vec<[u8; 4]> = self
            .keyed("UnitData")?
            .keys()
            .filter_map(|key| key.as_bytes().try_into().ok())
            .collect();
        // base 补缺键（第二百三十八刀）：图内裁剪 UnitData 不列的 base
        // 单位（ngme 系商店）进 sale 枚举——数据本体仍是图内整表，
        // 补进来的行在图内 keyed 查不到值，如实零值（不伪造 base 数值）
        ids.extend(self.base_fill_keys("UnitData")?);
        ids.sort_unstable();
        ids.dedup();
        let mut base = BTreeMap::new();
        // 金价行继承视图（224 刀）：自有格缺席才承接（见循环内注释），
        // 提前物化为值映射避免跨循环借用（slk 缓存可变借）
        let inherited_gold: std::collections::BTreeMap<String, i32> = self
            .slk("UnitBalance")
            .ok()
            .map(|s| {
                s.by_key_inherited()
                    .iter()
                    .filter_map(|(k, r)| {
                        r.get("goldcost")
                            .and_then(|c| c.as_f64())
                            .map(|v| (k.clone(), v.max(0.0) as i32))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let sale_ids = ids.clone();
        for id in ids {
            let mut data = UnitData::default();
            for field in FIELDS {
                if let Some(row) = meta.rows.get(field) {
                    if let (_, Some(value)) = resolve_base(self, row, id, 0)? {
                        data.set(*field, &value);
                    }
                }
            }
            // 英雄位不是元数据字段（不可被 w3u 修改），直读底表列。双档判据：
            // - 主档 `UnitBalance.sort2 ∈ {uher,vher}`（melee/战役两个编辑器桶；
            //   1.26 上 42/42 全中）
            // - 降档 `Primary ∈ {STR,AGI,INT}`（**仅当 sort2 列缺席**）——
            //   SLK 优化保护图（DotA 6.83d）整表替换后没有 sort2 列，而有
            //   Primary；图内 185 行，且全部落在护甲 defType=="hero" 的 356
            //   行之内（严格子集）。**不用 defType=="hero" 当判据**：那是
            //   护甲类型（small/medium/large/fort/hero/normal/divine），
            //   356 行里混着非英雄，语义不同不可替代。
            // 原版表口径对照：Primary 比 sort2 多 1 行（Nman，非英雄）——
            // 故主档存在时绝不看 Primary，原版侧行为零变化。
            // 表缺席（合成夹具）容错——无数据即无英雄位
            let key = String::from_utf8_lossy(&id).to_string();
            if let Some(row) = self.keyed("UnitBalance").ok().and_then(|t| t.get(&key)) {
                data.is_hero = match row.get("sort2") {
                    Some(cell) => matches!(cell.as_str().trim(), "uher" | "vher"),
                    None => row
                        .get("Primary")
                        .is_some_and(|c| matches!(c.as_str().trim(), "STR" | "AGI" | "INT")),
                };
                // 金价行继承（**目标性承接**，224 刀实证边界）：DotA 导入
                // 改版表的稀疏 dummy 行缺 goldcost 格时承接文件序上行
                // （same-as-above）——全货架价与图脚本 Recipe_Definitions
                // 价格表 101/105 双源吻合。**只承接 goldcost**：全表继承
                // 会翻既有语料锁（Primary 非空行 185=英雄判据、无 spd 列
                // =不移动 dummy 如实缺省——缺席本身是图数据真义，本刀
                // 实测记档），能力/物品表锁（A06G/AIa1/A0BF）同理不继承
                if data.gold_cost == 0 && !row.contains_key("goldcost") {
                    if let Some(v) = inherited_gold.get(&key) {
                        data.gold_cost = *v;
                    }
                }
            }
            base.insert(id, data);
        }
        // 自带技能表（115 刀）：UnitAbilities.slk 的 abilList 列直读
        //（uabi 元数据正规链；表/列缺席容错——合成夹具无此概念）
        let abilities = self
            .keyed("UnitAbilities")
            .ok()
            .map(|t| {
                t.iter()
                    .filter_map(|(key, row)| {
                        let id: [u8; 4] = key.as_bytes().try_into().ok()?;
                        let list = row.get("abilList")?.as_str();
                        let v: Vec<[u8; 4]> = list
                            .split(',')
                            .map(str::trim)
                            .filter(|t| !t.is_empty() && *t != "-" && *t != "_")
                            .filter_map(|t| t.as_bytes().try_into().ok())
                            .collect();
                        (!v.is_empty()).then_some((id, v))
                    })
                    .collect()
            })
            .unwrap_or_default();
        // 卖品面（Profile 段 usei=Sellitems / useu=Sellunits）：元数据正规链
        // 的 non-SLK 路径（同 ua1z 弹道速度先例），逐 id 解析逗号对象码表。
        // 空表不入侧表；表/键缺席容错（合成夹具零成本）
        let mut sales = BTreeMap::new();
        if let (Some(item_row), Some(unit_row)) = (
            meta.rows.get(b"usei").cloned(),
            meta.rows.get(b"useu").cloned(),
        ) {
            for id in sale_ids {
                let mut lists = SellLists::default();
                if let (_, Some(FieldValue::Str(s))) = resolve_base(self, &item_row, id, 0)? {
                    lists.items = parse_comma_list(&s);
                }
                if let (_, Some(FieldValue::Str(s))) = resolve_base(self, &unit_row, id, 0)? {
                    lists.units = parse_comma_list(&s);
                }
                if !lists.items.is_empty() || !lists.units.is_empty() {
                    sales.insert(id, lists);
                }
            }
        }
        // 名字层（183 刀）：`Units\*UnitStrings.txt` 段合并（Name/Propernames）。
        // 走级联读——保护图的字符串段是隐藏条目（listfile 被裁），按名直读命中。
        // 表缺席容错：合成夹具/精简安装名字全空，名册照用（名字是增益不是门槛）
        let strings = crate::strings::load(|p| self.read(p));
        let (names, proper_names) = strings.names_of(base.keys().copied());
        // 图标层（S2 余量）：`uico` → Profile 段 `Art=`（usei/useu 同径的
        // 元数据正规链；表缺席容错——无图安装/合成夹具图标全空）
        let mut icons = BTreeMap::new();
        if let Some(ico_row) = meta.rows.get(b"uico").cloned() {
            for id in base.keys().copied() {
                if let (_, Some(FieldValue::Str(s))) = resolve_base(self, &ico_row, id, 0)? {
                    let s = s.trim();
                    if !s.is_empty() && s != "-" && s != "_" {
                        icons.insert(id, s.to_string());
                    }
                }
            }
        }
        let mut catalog = UnitCatalog {
            units: base.clone(),
            orphans: Vec::new(),
            abilities,
            sales,
            // 名字层（183 刀）：字符串段读的是**级联**（图内隐藏段优先），
            // 与数值面同源——DotA 英雄名因此取图内英文名册而非基表中文名
            names,
            proper_names,
            icons,
        };
        if let Some(table) = changes {
            for obj in &table.original {
                apply(&base, &mut catalog, obj.original, obj);
            }
            for obj in &table.custom {
                apply(&base, &mut catalog, obj.new, obj);
            }
        }
        Ok(catalog)
    }
}

fn apply(
    base: &BTreeMap<[u8; 4], UnitData>,
    catalog: &mut UnitCatalog,
    id: [u8; 4],
    obj: &ObjectModification,
) {
    let mut data = base.get(&obj.original).copied().unwrap_or_default();
    if !base.contains_key(&obj.original) {
        catalog.orphans.push(id);
    }
    for field in &obj.fields {
        data.set(field.field, &field.value);
    }
    catalog.units.insert(id, data);
}

mod selection;
mod shadow;

pub use shadow::UnitShadow;

#[cfg(test)]
mod tests;
