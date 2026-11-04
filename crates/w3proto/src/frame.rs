//! 下行帧形态：全量关键帧（`Snapshot`）与实体级增量（`Delta`），及两者
//! 到客户端状态（`BTreeMap<EntityId, EntityState>`）的合并语义。
//!
//! 合并与关键帧重建互为逆运算——`Delta::apply_to` 与 [`apply_snapshot`]
//! 是客户端（`ClientView`）与端到端测试共用的唯一两份合并逻辑。

use std::collections::BTreeMap;

use crate::entity::{EntityState, GameEvent};
use crate::{EntityId, Tick};

/// 单 tick 下行快照（全量关键帧）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub tick: Tick,
    pub entities: Vec<EntityState>,
    pub events: Vec<GameEvent>,
}

/// 单 tick 实体级增量。
///
/// 语义是"相对上一帧的差"：`removed` 后 `upsert` 插入即可。服务器在
/// 无变化且无事件时不发包；客户端必须容忍空 delta（虽然服务器不会发）。
/// **丢帧即失同步**：任何一帧丢失都要等下一个关键帧（`Snapshot`）重建。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Delta {
    pub tick: Tick,
    /// 离开视野（或阵亡被清理）的实体
    pub removed: Vec<EntityId>,
    /// 新出现或状态有变的实体（整条记录）
    pub upsert: Vec<EntityState>,
    pub events: Vec<GameEvent>,
}

impl Delta {
    /// 客户端合并增量（与服务器分差逻辑互为逆运算）
    pub fn apply_to(&self, state: &mut BTreeMap<EntityId, EntityState>) {
        for id in &self.removed {
            state.remove(id);
        }
        for e in &self.upsert {
            upsert(state, *e);
        }
    }
}

/// 单条入册：唯一带本地语义的字段是 `facing == FACING_KEEP`——保持上次
/// 朝向（首次见到按 0）。这是表现层自由度（§5.6），不是客户端推演
fn upsert(state: &mut BTreeMap<EntityId, EntityState>, mut e: EntityState) {
    if e.facing == crate::entity::FACING_KEEP {
        e.facing = state.get(&e.id).map_or(0, |old| old.facing);
    }
    state.insert(e.id, e);
}

/// 把全量快照装进客户端状态（关键帧重建）。KEEP 的解算参照**清空前**的
/// 旧状态——重连/关键帧不该把所有静止单位的朝向硬扭回 0
pub fn apply_snapshot(state: &mut BTreeMap<EntityId, EntityState>, s: &Snapshot) {
    let old = std::mem::take(state);
    for e in &s.entities {
        let mut e = *e;
        if e.facing == crate::entity::FACING_KEEP {
            e.facing = old.get(&e.id).map_or(0, |o| o.facing);
        }
        state.insert(e.id, e);
    }
}
