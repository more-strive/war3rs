//! 战斗类型域——自 entity.rs 拆出（§4.1 职责拆模块：806 行超 800 硬
//! 上限收口刀）。攻/护甲类型与乘数表、暴击/攻击时序画像、出手载荷
//! 与弹道——纯数据定义（行为结算在 world::combat）。门面 re-export
//! 保 crate::entity::* 路径稳定（消费面零改动）。

use crate::EntityId;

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

/// 攻击目标引用——单位实体，或破坏物（普攻杀树，G2 攻击目标臂）。
/// 破坏物不在实体 id 空间（doo 种子序独立表），显式分码与
/// [`crate::Order::UseItemOnDestructable`] 同纪律；Copy 无 Box。
/// 哈希折叠（hash.rs）：Unit 路径与旧 EntityId 编码**逐位相同**
/// （既有单位弹道基线零漂移），Tree 路径在 id 后附加 1 字节 tag。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRef {
    Unit(EntityId),
    /// 破坏物世界 id（静态册/死亡集同一空间）
    Tree(u32),
}

/// 出手进行中（attack point 倒计时）。target 变更 = 重起（新指令打断旧挥击）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Windup {
    pub target: TargetRef,
    pub remaining: u32,
}

/// 在飞的攻击弹道。速度与伤害在**发射时快照**——对局中改画像/定义不影响
/// 已离手的弹道（确定性：弹道命运由发射瞬间的世界唯一决定）。
/// 攻击者死亡不召回（war3 同构）；目标死亡/被清理则消散无伤害
/// （树目标同语义：树被砍倒 = 消散）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projectile {
    /// 全局发射序（单调递增；Vec 序 = 发射序 = 哈希序）
    pub seq: u64,
    pub source: EntityId,
    pub target: TargetRef,
    pub x: f32,
    pub y: f32,
    /// 每 tick 位移（发射时从攻击者画像快照）
    pub speed: f32,
    /// 单发 raw 伤害（发射时掷骰快照；impact 时过减免）
    pub damage: u32,
    /// 攻击类型（发射时快照——impact 时攻击者可能已不在场）
    pub attack_type: AttackType,
}
