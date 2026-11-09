//! 实体类型与数值表 —— 模拟层的"数据定义"部分。
//!
//! 与 [`crate::world`]（行为）分文件：M5 起数值表将由 objdata 运行时定义替换、
//! 字段会大量增加，定义与行为分开演化，互相不拖拽。

use crate::{EntityId, PlayerId};

mod combat;
mod order;
mod queue;
mod spell;
pub(crate) use combat::TYPE_MULTIPLIER;
pub use combat::{
    ArmorType, AttackProfile, AttackType, CritProfile, Projectile, TargetRef, Windup,
};
pub use order::{ApplyError, Order};
pub use queue::QueuedIntent;
pub use spell::*;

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

/// 装备属性加成（第一百八十九刀）：`AIat`/`AIde`/`AIml`/`AImm` 四族的
/// 净值，桥按随身物品技能码求和后写入。
///
/// **语义 = 镜像量**：这四族在装/卸时**就地折入** [`UnitDefinition`]
/// （`World::apply_equip_stat`），定义仍是单点事实源（属性成长换装、
/// 脚本 SetUnitState 都走定义）。本结构只保「当前折入了多少」，
/// 卸下时按它精确回退——不依赖「再加一遍取反」的浮点往返。
/// 与 [`Entity::speed_bonus`] 不同：移速不能折定义（减速保留系数是
/// 乘法通道、且要能与加成叠加），故那一位独立成字段
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EquipStatBonus {
    /// 攻击力（加在伤害下限与上限；桥已 round 取整）
    pub damage: u32,
    /// 护甲（浮点，进护甲值公式）
    pub armor: f32,
    /// 生命上限（装备时当前生命同涨；卸下同缩，见 `apply_equip_stat`）
    pub max_hp: i32,
    /// 魔法上限（装备时当前魔法同涨）
    pub max_mana: f32,
}

impl EquipStatBonus {
    /// 全零（无装备属性）——换装路径据此走零变化快道
    pub fn is_zero(&self) -> bool {
        self.damage == 0 && self.armor == 0.0 && self.max_hp == 0 && self.max_mana == 0.0
    }
}

/// 变身状态（勘察切片③）：剩余 tick + 回归定义快照
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphState {
    pub remaining: u32,
    pub revert: Option<UnitDefinition>,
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
    /// 当前攻击目标（破坏物侧）——普攻杀树（G2 攻击目标臂）。与 `attack`
    /// 互斥：任一显式令（Move/Attack/Stop/Hold/Patrol/Cast 等）同时清两臂，
    /// 宿主入口 [`crate::World::order_attack_destructible`] 设树臂时清单位臂。
    /// 派生态（决策拍每 tick 由表重导出 Act）不入哈希；树亡由决策拍前
    /// 存活巡检清除（与 `attack` 的 gone 分支同款）
    pub attack_destructible: Option<u32>,
    /// 攻击移动姿态（命令族 2.3）：goal 保留 + 逐 tick 自动索敌（索敌圈 =
    /// definition().aggro）；交战中 goal 不清——目标死后恢复行军。
    /// apply 的新显式指令一律清此位；桥经 set_auto_acquire 单独开启
    pub auto_acquire: bool,
    /// 保持姿态（真人操作链 H 键，SOLO 行 118）：锚位 = 受令时当前位
    /// （v1 不回驻——被推挤后不归位记假设档）。决策臂语义：仅攻击
    /// **射程内**目标、永不 Follow 追击——与 Stop 的差异是保留自动采集、
    /// 与 attack-move 的差异是不推进。任意新显式指令清此位（Stop 同法）。
    /// 进哈希（姿态位，auto_acquire 同法）
    pub hold: Option<(f32, f32)>,
    /// 巡逻锚位（P 键）：受令时当前位——到达目标点后折返回此位。
    /// None = 非巡逻态。进哈希（hold 同法）
    pub patrol: Option<(f32, f32)>,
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
    /// 正向移速加成（第一百八十六刀）：每 tick 长度增量（已按
    /// TICK_SECONDS 换算，与 [`w3sim::Def::speed`] 同单位），来自装备
    /// 授予的 `AIms` 族能力（DataA1 绝对值 u/s）。**与 `slow` 是两条
    /// 独立通道**：原版语义 `(基础 + 加成) × 减速保留系数`——加成先加
    /// 后乘，减益 tuple 的驱散/过期语义也不共享。0 = 无加成（未接线/
    /// 无装备单位零变化）。进哈希（改变移动能力的可观测状态）
    pub speed_bonus: f32,
    /// 装备属性加成（第一百八十九刀）：**请求量**镜像——桥按随身物品
    /// 求和后的四族净值原文（攻击/护甲/生命上限/魔法上限）。属性成长
    /// 换装按它重折，故必须是请求量而非实际折入量；进哈希
    pub equip_stat: EquipStatBonus,
    /// 装备属性**实际折入量**（189 刀尾刀）：上限带钳位时与
    /// [`Entity::equip_stat`] 不等（基础 200 生命 + 物品 −300 钳到 1，
    /// 实际只折入 −199）。卸下按它逐项减回才是精确逆运算；进哈希
    /// （同定义配不同实际量的世界，卸装后数值不同——见 `world::hash`）
    pub equip_applied: EquipStatBonus,
    /// 装备攻速加成（IAS 小数百分比，第一百九十二刀）：来自装备授予的
    /// `AIas` 族能力（0.15 = +15%，多件线性叠加）。**不进定义**——IAS 是
    /// 出手时刻的缩放系数，与 [`Entity::slow`] 的攻速保留系数走同一除法
    /// 通道（冷却/攻击点/后摇 ÷ `1+pct`），故定义（含敏捷攻速、属性成长）
    /// 仍是单点事实源，换装无需重算定义。0 = 无加成。进哈希（同一份定义
    /// 配不同攻速的世界出手节奏不同）
    pub attack_speed_bonus: f32,
    /// 进行中的变身（幻象/变身勘察切片③）：Effect 相位置位、timers 拍
    /// 递减，归零回归 `MorphState.revert`（施法前定义快照——链式变身
    /// 取最近快照）。进哈希（定义换装经 unit_definition.hash() 可分；
    /// 寿命决定回归时刻，recloak 同纪律）
    pub morph: Option<MorphState>,
    /// 暴击 PRD 连败计数（本刀）：出手未触发 +1、触发清零、上限 1000。
    /// **不入哈希**——掷骰流的确定函数，与 RNG 流状态同纪律
    /// （3.6a「RNG 不进世界哈希」先例；replay 同命令流必同序列）
    pub crit_streak: u16,

    /// 幻象标记（幻象复制核刀，勘察 5e6e74d 切片①）：`create_illusion`
    /// 复制源实体时置 true——`IsUnitIllusion` 读回真值源；原版语义面：
    /// 幻象不进视野贡献（争议点，假设档——视野面消费待切片④）。
    /// 进哈希（可观测状态翻转）
    pub illusion: bool,
    /// 幻象寿命（tick；None = 非幻象）。timers 拍递减归零消散（buff
    /// tick_down 同款出列语义）；进哈希（决定未来存在性）
    pub illus_life: Option<u32>,
    /// 幻象伤害输出倍率（幻象切片②，probe_mirror_data 真值锚）：源为
    /// 幻象时出手伤害 × 此值——DotA mirror 族（base code=AOmi）dataB
    /// 列真值（A063 0.2/0.25/0.3/0.35 = Naga 镜像档、A1WE 0.28 = Manta、
    /// A0B8 0.33；dataB=1.0/空 = 无缩放）。**语义勘误记档**：244 存位时
    /// 按勘察行预判为「吸收率」（taken 侧）——真语料无 taken 锚（dataC
    /// 整数族 = DotA 触发参数），dealt 侧定案随本刀。0.0 = 未设不缩放
    /// （244 存位语义）。combat 消费在出手链尾（combat.rs）；进哈希
    pub illus_dmg_mult: f32,
    /// Shift 指令队列（ADR-0017 分刀 1）：待执行的扁平内令（可排五族，
    /// [`QueuedIntent`]），当前令完成后依序弹出执行（弹栈三挂钩 =
    /// 移动到达/攻击目标失效/施法完成拍——`world::orders::advance_queue`）。
    /// 显式令（非 queued）清空整队；进哈希（待执行意图是可观测演化态）
    pub order_queue: Vec<QueuedIntent>,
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
