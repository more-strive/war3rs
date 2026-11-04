//! 实体词表：下行负载里实体与事件的公共词汇。
//!
//! [`EntityState`] 是快照/增量的记录单元（19 B），[`GameEvent`] 是随帧下发的
//! 对局事件——两者都由 w3server 按可见性过滤后编码，本 crate 只定义形状。

use crate::EntityId;

/// 实体类别（v0 简化集；完整 rawcode 对象系统在 objdata 合并后接入）
/// `Ord` 只服务渲染端美术表的稳定排序，不影响线上编码
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntityKind {
    Ancient,
    Hero,
    Melee,
    /// JASS CreateUnit 落世界的摆件（桥接 v0）：不动不打，占位进快照
    Script,
}

impl EntityKind {
    pub(crate) fn tag(self) -> u8 {
        match self {
            EntityKind::Ancient => 1,
            EntityKind::Hero => 2,
            EntityKind::Melee => 3,
            EntityKind::Script => 4,
        }
    }
    pub(crate) fn from_tag(t: u8) -> Option<Self> {
        Some(match t {
            1 => EntityKind::Ancient,
            2 => EntityKind::Hero,
            3 => EntityKind::Melee,
            4 => EntityKind::Script,
            _ => return None,
        })
    }
}

/// 快照中的一条实体状态（已过滤：只有该玩家可见的实体）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityState {
    pub id: EntityId,
    pub kind: EntityKind,
    /// 0 = 西侧队，1 = 东侧队（v0 二阵营）
    pub team: u8,
    pub x: i16,
    pub y: i16,
    pub hp: u32,
    pub max_hp: u32,
    /// 迷雾残影：true = 这不是实况，而是**最后一次实见时的冻结状态**。
    ///
    /// 原版语义里建筑走出视野后客户端保留"最后所见"的残影——在服务端权威架构下，
    /// 这份记忆由服务器持有并下发（客户端不自己记，防止本地推演出隐藏状态）。
    /// 残影期间服务器**不得刷新它的任何字段**：刷新即泄漏
    /// （等于告诉你雾里那个建筑现在的状态）。实体重新被照亮时以实况（false）覆盖。
    pub ghost: bool,
}

/// 对局事件（同样按可见性过滤后下发）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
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
