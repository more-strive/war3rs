//! 实体类型与数值表 —— 模拟层的"数据定义"部分。
//!
//! 与 [`crate::world`]（行为）分文件：M5 起数值表将由 objdata 运行时定义替换、
//! 字段会大量增加，定义与行为分开演化，互相不拖拽。

use crate::{EntityId, PlayerId};

/// 实体类别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ancient,
    Hero,
    Melee,
    /// JASS 脚本 CreateUnit 落世界的单位：有对象定义时可执行显式移动/攻击；
    /// 无定义时为静止摆件。自动索敌/兵线指令仍由后续脚本命令管线接线。
    Script,
}

impl Kind {
    pub fn tag(self) -> u32 {
        match self {
            Kind::Ancient => 1,
            Kind::Hero => 2,
            Kind::Melee => 3,
            Kind::Script => 4,
        }
    }
}

/// 单位分类位（对象目录真值；与 `w3jassvm::UnitClassification` /
/// `w3objdata::units::CLASS_*` 同值——双 crate 同值集先例）。
/// [`Def::class`] 为 `None` = 无目录数据（内建简化图/未知 rawcode）——
/// 分类闸诚实降级为不限制，不把「缺数据」误判成「全否」。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitClass {
    pub is_hero: bool,
    pub is_building: bool,
    pub moves_ground: bool,
    pub moves_flying: bool,
    /// 逗号分类表位（bit = 1 << UNIT_TYPE 码；值域同 objdata `classes`）
    pub bits: u32,
}

/// 类别数值表（v0 硬编码；objdata 合并后由运行时定义替换）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Def {
    pub max_hp: u32,
    /// 每 tick 位移（世界单位）
    pub speed: f32,
    pub damage: u32,
    /// 攻击距离（中心到中心——攻击判定不算碰撞半径，原版攻击碰撞另有圆形）
    pub range: f32,
    /// 攻击间隔（tick）
    pub cooldown: u32,
    /// 索敌范围
    pub aggro: f32,
    /// 视野半径（w3server 迷雾过滤用）
    pub vision: f32,
    /// 真视半径：照出**隐身**敌方单位的圈（0 = 无真视；普通视野照不出隐身）
    pub true_sight: f32,
    /// 碰撞尺寸原值（UnitUI.slk collisionSize / ucol 口径）。运行时按
    /// [`crate::world::collision::tiered`] 量化成档位半径参与分离/避让；
    /// 0 = 无碰撞（可自由重叠）。内建默认为假设档——真图经 ucol 链替换
    pub collision: f32,
    /// 对象目录分类位（施法 targets 闸的分类面真值；`None` = 无数据不限制）
    pub class: Option<UnitClass>,
    /// 暴击被动（PRD 管线消费半边）：出生 abilList × 暴击族指纹门
    /// （`w3objdata::AbilityData::is_crit_family`，136 刀）由桥解析注入；
    /// `None` = 无暴击（内建图/无目录单位）。掷骰在 combat 出手现场
    /// （PRD——社区常数表，`Entity.crit_streak` 携带连败计数）
    pub crit: Option<CritProfile>,
}

/// 暴击画像（数据半边 136 刀 × 消费半边本刀的交点）：
/// chance = 名义概率（0..1，PRD 档位取最近 5%）、multiplier = 伤害
/// 乘数（>1，掷中在减免前乘进 raw——引擎口径假设档）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CritProfile {
    pub chance: f32,
    pub multiplier: f32,
}

/// 攻击类型（减免表行键；值域 = atkType1 SLK token，桥接层映射——
/// w3objdata 侧有同值枚举 AttackKind，classify 分类位的双 crate 格局）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackType {
    Normal,
    Piercing,
    Siege,
    Magic,
    Chaos,
    Hero,
    Spell,
}

impl AttackType {
    pub fn tag(self) -> u32 {
        match self {
            AttackType::Normal => 0,
            AttackType::Piercing => 1,
            AttackType::Siege => 2,
            AttackType::Magic => 3,
            AttackType::Chaos => 4,
            AttackType::Hero => 5,
            AttackType::Spell => 6,
        }
    }
}

/// 护甲类型（减免表列键；值域 = defType SLK token，桥接层映射）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmorType {
    Light,
    Medium,
    Heavy,
    Fortified,
    Hero,
    Unarmored,
    Divine,
}

impl ArmorType {
    pub fn tag(self) -> u32 {
        match self {
            ArmorType::Light => 0,
            ArmorType::Medium => 1,
            ArmorType::Heavy => 2,
            ArmorType::Fortified => 3,
            ArmorType::Hero => 4,
            ArmorType::Unarmored => 5,
            ArmorType::Divine => 6,
        }
    }
}

/// 攻击×护甲乘数表（社区定案：Blizzard 官方指南 + liquipedia/wiki.gg 交叉
/// 一致，2026-11-03）。行 = [`AttackType::tag`] 序，列 = [`ArmorType::tag`] 序。
/// 锚点：普通克中甲 150%、穿刺克轻甲 200%、攻城克城甲 150%、魔法克重甲
/// 200%、混沌全通（神圣仅混沌有效）。
pub(crate) const TYPE_MULTIPLIER: [[f32; 7]; 7] = [
    //                     Light  Medium  Heavy  Fort   Hero   Unarm  Divine
    /* Normal   */
    [1.00, 1.50, 1.00, 0.70, 1.00, 1.00, 0.05],
    /* Piercing */ [2.00, 0.75, 1.00, 0.35, 0.50, 1.50, 0.05],
    /* Siege    */ [1.00, 0.50, 1.00, 1.50, 0.50, 1.50, 0.05],
    /* Magic    */ [1.25, 0.75, 2.00, 0.35, 0.50, 1.00, 0.05],
    /* Chaos    */ [1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 1.00],
    /* Hero     */ [1.00, 1.00, 1.00, 0.50, 1.00, 1.00, 0.05],
    /* Spell    */ [1.00, 1.00, 1.00, 1.00, 0.70, 1.00, 0.05],
];

/// 脚本单位的对象定义（桥接层从合并后的 objdata 转换；模拟层不依赖资产 I/O）。
/// 伤害 = 掷骰（base.damage 为下限 = base+骰数，另见 damage_dice/sides——
/// 按 [`crate::rng`] 逐骰真分布，非均匀区间）；结算 = 减免表 × 护甲值公式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDefinition {
    pub type_id: i32,
    pub base: Def,
    pub armor: f32,
    pub max_mana: f32,
    pub initial_mana: f32,
    pub damage_max: u32,
    pub night_vision: f32,
    /// 骰子数（atkType1 同表的 dmgDice1；0 = 平底不掷）
    pub damage_dice: u32,
    /// 骰面数（dmgSidesPerDie1；< 2 的骰恒 1）
    pub damage_sides: u32,
    /// 攻击类型（减免表行键）
    pub attack_type: AttackType,
    /// 护甲类型（减免表列键）
    pub armor_type: ArmorType,
    /// HP 回复（每 tick；3.5 regen 管线，96 刀）：桥从「StrRegenBonus×
    /// 力量」每秒率 × TICK 量化注入；0 = 不回复（内置图/未接线单位零
    /// 变化）。hp 是 u32——小数部分由 [`Entity::regen_acc`] 累加器保真
    pub hp_regen: f32,
    /// MP 回复（每 tick）：桥从「IntRegenBonus×智力」量化注入；mana 为
    /// f32 直累加，上限 max_mana 钳制
    pub mana_regen: f32,
}

impl UnitDefinition {
    /// 定义也属于模拟输入：同血量但移速/伤害等不同必须立即产生不同哈希。
    pub(crate) fn hash(&self) -> u64 {
        let words = [
            self.type_id as u32,
            self.base.max_hp,
            self.base.speed.to_bits(),
            self.base.damage,
            self.base.range.to_bits(),
            self.base.cooldown,
            self.base.aggro.to_bits(),
            self.base.vision.to_bits(),
            self.base.true_sight.to_bits(),
            self.base.collision.to_bits(),
            // 分类位属于模拟输入（施法 targets 闸的判定面）：known 标记 +
            // 四布尔打包 + 逗号表位。
            self.base.class.map_or(0, |c| {
                0x10 | u32::from(c.is_hero)
                    | (u32::from(c.is_building) << 1)
                    | (u32::from(c.moves_ground) << 2)
                    | (u32::from(c.moves_flying) << 3)
            }),
            self.base.class.map_or(0, |c| c.bits),
            self.armor.to_bits(),
            self.max_mana.to_bits(),
            self.initial_mana.to_bits(),
            self.damage_max,
            self.night_vision.to_bits(),
            self.damage_dice,
            self.damage_sides,
            self.attack_type.tag(),
            self.armor_type.tag(),
            self.hp_regen.to_bits(),
            self.mana_regen.to_bits(),
            // 暴击画像（本刀）：known 标记 0x1 + 概率/乘数混合词——静态
            // 模拟输入，不同暴击必须立即产生不同哈希（分类位同款纪律）
            self.base.crit.map_or(0, |c| {
                0x1 ^ c.chance.to_bits() ^ c.multiplier.to_bits().rotate_left(1)
            }),
        ];
        let mut h = 0xcbf29ce484222325u64;
        for byte in words.into_iter().flat_map(u32::to_le_bytes) {
            h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        h
    }
}

/// 攻击时序画像（战斗 v1）：出手前置 + 弹道。默认 = 即时近战——与引入本
/// 类型前的战斗行为逐位一致（内置简化图与未接线脚本单位零变化），真实时序
/// 由桥接层从对象数据注入（[`crate::World::set_attack_profile`]）。
///
/// **假设而非实证**（记此处待探针地图定案）：backswing 折叠进 cooldown
/// （v1 无取消后摇语义）；挥击中单位止步；出手失败（目标出逃/死亡）不耗冷却。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackProfile {
    /// 出手前置（tick）：起手到伤害落地/弹道离手的延迟；0 = 即时
    pub attack_point: u32,
    /// 弹道速度（每 tick 位移）；None = 近战即时命中。
    /// 非正速度按即时命中处理（防御面：坏数据不得令弹道永飞）
    pub projectile: Option<f32>,
    /// 出手后摇（tick，ubs1 量化）：出手后站桩窗——**新移动指令立即取消**
    /// （war3 手感：移动令取消 backswing）；窗内自动追击被抑制。0 = 无后摇
    pub backswing_ticks: u32,
}

impl Default for AttackProfile {
    /// 即时近战——v0 行为
    fn default() -> Self {
        Self {
            attack_point: 0,
            projectile: None,
            backswing_ticks: 0,
        }
    }
}

impl AttackProfile {
    /// 画像属于模拟输入：时序不同必须立即产生不同哈希（同
    /// [`UnitDefinition::hash`] 之理——两个攻击点不同的世界不能"哈希一致"）
    pub(crate) fn hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        for byte in self.attack_point.to_le_bytes() {
            h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        match self.projectile {
            None => h = (h ^ u64::from(0u8)).wrapping_mul(0x100000001b3),
            Some(speed) => {
                h = (h ^ u64::from(1u8)).wrapping_mul(0x100000001b3);
                for byte in speed.to_bits().to_le_bytes() {
                    h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
            }
        }
        for byte in self.backswing_ticks.to_le_bytes() {
            h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        h
    }
}

/// 出手进行中（attack point 倒计时）。target 变更 = 重起（新指令打断旧挥击）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Windup {
    pub target: EntityId,
    pub remaining: u32,
}

/// 在飞的攻击弹道。速度与伤害在**发射时快照**——对局中改画像/定义不影响
/// 已离手的弹道（确定性：弹道命运由发射瞬间的世界唯一决定）。
/// 攻击者死亡不召回（war3 同构）；目标死亡/被清理则消散无伤害。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projectile {
    /// 全局发射序（单调递增；Vec 序 = 发射序 = 哈希序）
    pub seq: u64,
    pub source: EntityId,
    pub target: EntityId,
    pub x: f32,
    pub y: f32,
    /// 每 tick 位移（发射时从攻击者画像快照）
    pub speed: f32,
    /// 单发 raw 伤害（发射时掷骰快照；impact 时过减免）
    pub damage: u32,
    /// 攻击类型（发射时快照——impact 时攻击者可能已不在场）
    pub attack_type: AttackType,
}

pub fn def(kind: Kind) -> Def {
    match kind {
        Kind::Ancient => Def {
            max_hp: 2000,
            speed: 0.0,
            damage: 0,
            range: 0.0,
            cooldown: 0,
            aggro: 0.0,
            vision: 1400.0,
            // 基地自带真视（对应原版塔防真视）：隐身刺客贴到基地才现形
            true_sight: 700.0,
            // 建筑无寻路碰撞（社区实证：建筑靠路径纹理阻挡，不占单位碰撞）
            collision: 0.0,
            class: None,
            crit: None,
        },
        Kind::Hero => Def {
            max_hp: 1500,
            speed: 15.0, // 300 u/s
            damage: 70,
            range: 110.0,
            cooldown: 35,
            aggro: 900.0,
            vision: 1200.0,
            true_sight: 0.0,
            // 大多数英雄在 32 档（社区数据库口径；假设档，真图 ucol 替换）
            collision: 32.0,
            class: None,
            crit: None,
        },
        Kind::Melee => Def {
            max_hp: 550,
            speed: 11.0, // 220 u/s
            damage: 45,
            // 近战射程取 hfoo 实证口径（原版近战射程 > 碰撞半径和：
            // 单位贴身（64）即在射程内——碰撞层引入后 40 会让兵永远够不着）
            range: 100.0,
            cooldown: 30,
            aggro: 500.0,
            vision: 800.0,
            true_sight: 0.0,
            // 步兵 31（三库一致的社区实证；假设档，真图 ucol 替换）
            collision: 31.0,
            class: None,
            crit: None,
        },
        Kind::Script => Def {
            max_hp: 500,
            speed: 0.0, // 摆件：不动不打，被打了也不还手
            damage: 0,
            range: 0.0,
            cooldown: 0,
            aggro: 0.0,
            vision: 0.0,
            true_sight: 0.0,
            // 摆件/守卫类多为 0 碰撞（社区印象，未实证——保守取 0 不挡路）
            collision: 0.0,
            class: None,
            crit: None,
        },
    }
}

/// 玩家指令（模拟层用 f32；线上/录像走 w3proto::Order 的 i16 量化，由服务器换算）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    Move {
        unit: EntityId,
        x: f32,
        y: f32,
    },
    Attack {
        unit: EntityId,
        target: EntityId,
    },
    Stop {
        unit: EntityId,
    },
    /// 攻击移动（2.3 残余·玩家侧）：Move + 自动索敌姿态在 apply 内**原子**落地
    /// ——桥侧旧两步法（apply 后单独开位）保留兼容，但录像/命令流走本变体，
    /// 回放与实况同径（姿态不丢——desync 纪律）
    AttackMove {
        unit: EntityId,
        x: f32,
        y: f32,
    },
    /// 商店购物（3.4 购买链）：世界只做旁路记账（买家/商店存在 + 买家
    /// 存活的常规闸），语义闸（金/库存/满包）在 VM `engine_buy_item`——
    /// 世界不拥有物品/金币概念
    BuyItem {
        unit: EntityId,
        shop: EntityId,
        item: i32,
    },
    /// 施法（3.11a 玩家侧入口）：`target` 有值为目标施法（坐标随之由目标
    /// 位置决定，`x`/`y` 不参与），无值为点/无目标施法。
    ///
    /// `level` 由下令方给出——**等级权威在 VM 技能册**，桥侧脚本路径从
    /// `ability_level` 取；玩家路径 v1 信任客户端的自报等级（服务端只在
    /// (ability, level) 有画像时施加限制，未注册组合按既有「缺数据不限制」
    /// 语义），补权威面归 3.11b ById 刀。
    Cast {
        unit: EntityId,
        ability: i32,
        level: u8,
        target: Option<EntityId>,
        x: f32,
        y: f32,
    },
    /// 用物品（真人操作链第一刀）：与 [`Order::BuyItem`] 同构的世界旁路——
    /// **世界不拥有物品概念**，只做下令单位存在/存活与点形式界内常规闸，
    /// 语义闸（槽位有物、物品首技能、施法五闸）在桥消费拍
    /// `engine_use_item`。`slot` 是背包槽位 0..5；`target`/`(x, y)` 口径
    /// 与 [`Order::Cast`] 相同
    UseItem {
        unit: EntityId,
        slot: u8,
        target: Option<EntityId>,
        x: f32,
        y: f32,
    },
    /// 学技能（真人操作链第二刀）：与 [`Order::BuyItem`] 同构的世界旁路——
    /// **世界不拥有技能概念**，只做下令单位存在/存活常规闸（无坐标——
    /// 界内闸不适用），语义闸（技能点>0、册内有此技、级<上限、英雄级
    /// ≥习得门槛）在桥消费拍 `engine_learn_skill`
    LearnSkill {
        unit: EntityId,
        ability: i32,
    },
    /// 聊天上行（真人聊天链）：**宿主侧事件，世界零语义**——Match 在
    /// 生效拍拦截（记入录像命令流 + 转发 Pump::chat），不进
    /// `world.apply` 的实义路径；本变体存在于 sim 枚举只为
    /// RecordedOrder/命令流的类型完整。定长缓冲（63 字节 v1 上限）
    /// 保 Copy——与 w3proto::Order::Chat 同构
    Chat {
        len: u8,
        buf: [u8; 63],
    },
}

impl Order {
    /// 聊天令便捷读回：按 len 截断的 UTF-8（非法序列以替代字符降级）
    pub fn chat_text(&self) -> &str {
        match self {
            Order::Chat { len, buf } => {
                std::str::from_utf8(&buf[..(*len as usize).min(63)]).unwrap_or("\u{FFFD}")
            }
            _ => "",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError {
    NoSuchUnit,
    UnitDead,
    OutOfBounds,
    /// 施法五闸任一不过（已施法中/冷却/法力/目标不存活/超出射程）。
    /// 刻意**不分类**：分类即泄漏（目标隐身与目标超距对客户端是同一种
    /// 「放不出来」，与 `UnseenTarget` 的同码纪律一致）
    CastRejected,
    BuyRejected,
    /// 用物品规则不满足；与 BuyRejected 分码——空槽/物品无主动/目标
    /// 不可用对客户端是可分辨的拒绝类，且不与购买语义混淆（同码纪律：
    /// 类内不细分，类间分码防探测）
    UseItemRejected,
}

/// 对局事件（与 w3proto::GameEvent 同形；模拟层不量化）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SimEvent {
    Damage {
        source: EntityId,
        target: EntityId,
        amount: u32,
    },
    Died {
        unit: EntityId,
        killer: Option<EntityId>,
        /// 死亡位置（3.5：击杀 XP 分摊圈以死者为心——事件在 step 清理拍
        /// 移除实体前捕获，消费方无须回查实体表）
        x: f32,
        y: f32,
    },
}

/// 破隐后的重隐等待（3.8；fade 真值刀换装）：引擎全局过渡时长
/// `InvisSpeed = 0.4s`（底表两档同值）→ 20Hz × **8 tick**。此前 1s/20tick
/// 是无数据假设档；各技能自带 transition 字段的覆盖经 misc/画像接入
/// （`World::recloak_ticks` 可配——apply_misc 量化注入）
pub const CLOAK_FADE_TICKS: u32 = 8;

/// buff 生命周期事件（3.11c，旁路 vec——spell_events 同款先例：桥取走
/// 回灌 VM `IsUnitType(STUNNED)`；不进 SimEvent）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuffEvent {
    pub unit: EntityId,
    /// buff 4CC（原样 i32）
    pub buff: i32,
    /// true = 获得（Effect 相位施加）、false = 过期（timers 拍）
    pub gained: bool,
}

#[derive(Debug, Clone)]
pub struct Entity {
    pub id: EntityId,
    pub kind: Kind,
    /// None = 自制简化图/未接对象目录；Some = 真实脚本单位基础数值。
    pub unit_definition: Option<UnitDefinition>,
    /// 0 = 西队，1 = 东队
    pub team: u8,
    /// 控制它的玩家槽位（英雄专有；小兵/古树为 None）
    pub owner: Option<PlayerId>,
    pub x: f32,
    pub y: f32,
    pub hp: u32,
    /// 无敌只限制攻击/伤害与技能目标；脚本生命写入及 KillUnit 不经过此闸。
    pub invulnerable: bool,
    /// 精确生命 = hp + life_offset；hp 为向上取整的网络投影，余量在 (-1, 0]。
    pub life_offset: f32,
    /// 显式移动目标
    pub goal: Option<(f32, f32)>,
    /// 剩余路径拐点（世界坐标，首元素 = 下一拐点）。
    /// **派生态**：(位置, goal, 网格) 的确定函数——不进哈希/快照/线协议
    pub path: Vec<(f32, f32)>,
    /// 当前攻击目标
    pub attack: Option<EntityId>,
    /// 攻击移动姿态（命令族 2.3）：goal 保留 + 逐 tick 自动索敌（索敌圈 =
    /// definition().aggro）；交战中 goal 不清——目标死后恢复行军。
    /// apply 的新显式指令一律清此位；桥经 set_auto_acquire 单独开启
    pub auto_acquire: bool,
    /// 攻击冷却剩余 tick（自**出手**起算——BAT 语义，前置期不计时）
    pub cooldown: u32,
    /// 攻击时序画像（默认即时近战；桥接层经 set_attack_profile 注入真实时序）
    pub profile: AttackProfile,
    /// 出手进行中（None = 未在挥击）——进哈希（见 world::hash）
    pub windup: Option<Windup>,
    /// 后摇剩余 tick（出手时置，递减到 0；移动指令清零 = 取消）
    pub backswing: u32,
    /// 隐身（影袭者等）的**效果态**：无真视的单位/玩家看不见它。
    /// 攻击出手/施法受令会破隐（3.8 v1），倒计时归零重隐——
    /// 自然隐身与临时隐身共用此位，破隐语义无差别
    pub invisible: bool,
    /// 重隐倒计时（tick；None = 不在破隐窗口）。攻击/施法破隐时置
    /// [`CLOAK_FADE_TICKS`]，归零且无新交互 → invisible 回 true。
    /// 进哈希（隐身效果的翻转是世界可观测状态）
    pub recloak: Option<u32>,
    /// 当前法力（3.3 施法管线）：定义缺席 = 0（内置简化图无魔法概念）；
    /// 扣费在 cast point 到达时刻（引擎同构），回复自 96 刀走 regen 拍
    /// （`UnitDefinition::mana_regen`）——进哈希
    pub mana: f32,
    /// HP 回复小数累加器（3.5 regen 管线，96 刀）：hp 是 u32，速率
    /// <1/tick 时逐拍 floor 会永久丢回复——攒到 ≥1 才 +1（剩余继扣）。
    /// 进哈希（决定未来血量的演化状态，recloak 同理）
    pub regen_acc: f32,
    /// 进行中的施法（None = 未在施法）——进哈希；打断/死亡 → 只发 Endcast
    pub cast: Option<Cast>,
    /// 技能冷却（(4CC, 剩余 tick)，入列序 = 首施序；按序递减不遍历键）
    pub ability_cds: Vec<(i32, u32)>,
    /// 在身 buff（(4CC, 剩余 tick)，入列序 = 首挂序；同码重施加刷新时长）。
    /// 效果分类查 [`crate::BuffKind::of`]（白名单：BPSE=眩晕）；过期在
    /// timers 拍（recloak 同款）。进哈希（buff 在身改变单位可行动性——
    /// 语义字段漏掉 = 哈希失真，隐身位先例）
    pub buffs: Vec<(i32, u32)>,
    /// 施加隐身的 buff 码侧面表（110 刀 buff 临时隐身）：入列序 = 首挂序
    /// （与 buffs 同拍过期——tick_down 出列时同步移除；空 = 无隐身源，
    /// invisible 随之翻假且 recloak 收口）。进哈希（决定未来隐身态演化）
    pub invis_buffs: Vec<i32>,
    /// 减速态（3.11c 余量·减速效果码 + 107 刀攻速侧）：(移速保留系数,
    /// 攻速保留系数, 剩余 tick)——cast Effect 相位随减速族 buff 施加
    /// （系数挂 ability 侧，探针定案）；攻速面 None = 该施加无 DataB
    /// （仅移速减速）；两系数独立取更深、与时长同拍刷新/过期（假设档：
    /// 引擎多减速叠加规则复杂，v1 单态取最强）。**消费**：移动拍 ×移速；
    /// 出手冷却与起手 windup ÷攻速（动画缩放口径，与 agi 攻速除法复合）。
    /// 进哈希（改变移动/攻击能力的可观测状态）
    pub slow: Option<(f32, Option<f32>, u32)>,
    /// 暴击 PRD 连败计数（本刀）：出手未触发 +1、触发清零、上限 1000。
    /// **不入哈希**——掷骰流的确定函数，与 RNG 流状态同纪律
    /// （3.6a「RNG 不进世界哈希」先例；replay 同命令流必同序列）
    pub crit_streak: u16,
}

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

impl Entity {
    pub fn is_attackable(&self) -> bool {
        self.is_alive() && !self.invulnerable
    }

    /// 无敌目标须显式声明 invulnerable；仅 invulnerable 不接收普通目标。
    pub fn spell_target_allowed(&self, targets: u32) -> bool {
        const INVULNERABLE: u32 = 1 << 11;
        const VULNERABLE: u32 = 1 << 24;
        if self.invulnerable {
            targets & INVULNERABLE != 0
        } else {
            targets & INVULNERABLE == 0 || targets & VULNERABLE != 0
        }
    }
    pub fn life(&self) -> f32 {
        (self.hp as f32 + self.life_offset).max(0.0)
    }

    pub(crate) fn set_life(&mut self, life: f32) {
        let life = life.clamp(0.0, self.definition().max_hp as f32);
        self.hp = life.ceil() as u32;
        self.life_offset = life - self.hp as f32;
    }

    pub fn definition(&self) -> Def {
        self.unit_definition
            .map_or_else(|| def(self.kind), |d| d.base)
    }

    /// 当前视野半径（昼夜时钟刀，server 雾面消费）：夜用 night_vision
    /// （仅目录单位有——内建单位夜视未建模，回落昼视记假设档），昼用
    /// vision。委托 [`crate::UnitDefinition::sight`]
    pub fn sight(&self, night: bool) -> f32 {
        self.unit_definition
            .map_or_else(|| self.definition().vision, |d| d.sight(night))
    }

    /// 已显形（`Bdet` 在身——显影尘/真视族的揭示标记）：true = 隐身位
    /// 不再挡普通视野（w3server 迷雾过滤消费）。揭示与门控（眩晕/减速）
    /// 不同类：它改变的是**可见性**而非行动，故挂在实体读面
    pub fn is_revealed(&self) -> bool {
        self.buffs.iter().any(|&(c, _)| c == BUFF_DETECTED)
    }

    /// 攻击类型：无对象定义时按类别缺省（内置简化图的原型对位——英雄打
    /// 英雄攻击，其余普通；假设档：内置局不经对象数据）
    pub fn attack_type(&self) -> AttackType {
        self.unit_definition.map_or_else(
            || match self.kind {
                Kind::Hero => AttackType::Hero,
                _ => AttackType::Normal,
            },
            |d| d.attack_type,
        )
    }

    /// 护甲类型：无定义时古树城甲/英雄英雄甲/其余中甲；无定义也无甲值
    pub fn armor_type(&self) -> ArmorType {
        self.unit_definition.map_or_else(
            || match self.kind {
                Kind::Ancient => ArmorType::Fortified,
                Kind::Hero => ArmorType::Hero,
                Kind::Melee | Kind::Script => ArmorType::Medium,
            },
            |d| d.armor_type,
        )
    }

    /// 护甲值：无定义 = 0（内置类别不参与护甲公式）
    pub fn armor_value(&self) -> f32 {
        self.unit_definition.map_or(0.0, |d| d.armor)
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
}
