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

/// 类别数值表（v0 硬编码；objdata 合并后由运行时定义替换）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Def {
    pub max_hp: u32,
    /// 每 tick 位移（世界单位）
    pub speed: f32,
    pub damage: u32,
    /// 攻击距离（中心到中心，v0 不算碰撞半径）
    pub range: f32,
    /// 攻击间隔（tick）
    pub cooldown: u32,
    /// 索敌范围
    pub aggro: f32,
    /// 视野半径（w3server 迷雾过滤用）
    pub vision: f32,
    /// 真视半径：照出**隐身**敌方单位的圈（0 = 无真视；普通视野照不出隐身）
    pub true_sight: f32,
}

/// 脚本单位的对象定义（桥接层从合并后的 objdata 转换；模拟层不依赖资产 I/O）。
/// v1：伤害取骰子范围下限、生命量化到整数；护甲和魔法值先保留供后续管线消费。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDefinition {
    pub type_id: i32,
    pub base: Def,
    pub armor: f32,
    pub max_mana: f32,
    pub initial_mana: f32,
    pub damage_max: u32,
    pub night_vision: f32,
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
            self.armor.to_bits(),
            self.max_mana.to_bits(),
            self.initial_mana.to_bits(),
            self.damage_max,
            self.night_vision.to_bits(),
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
        },
        Kind::Melee => Def {
            max_hp: 550,
            speed: 11.0, // 220 u/s
            damage: 45,
            range: 40.0,
            cooldown: 30,
            aggro: 500.0,
            vision: 800.0,
            true_sight: 0.0,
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
        },
    }
}

/// 玩家指令（模拟层用 f32；线上/录像走 w3proto::Order 的 i16 量化，由服务器换算）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    Move { unit: EntityId, x: f32, y: f32 },
    Attack { unit: EntityId, target: EntityId },
    Stop { unit: EntityId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError {
    NoSuchUnit,
    UnitDead,
    OutOfBounds,
}

/// 对局事件（与 w3proto::GameEvent 同形；模拟层不量化）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimEvent {
    Damage {
        source: EntityId,
        target: EntityId,
        amount: u32,
    },
    Died {
        unit: EntityId,
        killer: Option<EntityId>,
    },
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
    /// 显式移动目标
    pub goal: Option<(f32, f32)>,
    /// 剩余路径拐点（世界坐标，首元素 = 下一拐点）。
    /// **派生态**：(位置, goal, 网格) 的确定函数——不进哈希/快照/线协议
    pub path: Vec<(f32, f32)>,
    /// 当前攻击目标
    pub attack: Option<EntityId>,
    /// 攻击冷却剩余 tick
    pub cooldown: u32,
    /// 永久隐身（影袭者）：无真视的单位/玩家看不见它；攻击不破隐（v0 简化）
    pub invisible: bool,
}

impl Entity {
    pub fn definition(&self) -> Def {
        self.unit_definition
            .map_or_else(|| def(self.kind), |d| d.base)
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
}
