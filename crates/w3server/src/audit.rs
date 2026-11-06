//! 泄漏校验器（ARCHITECTURE §6.1 的可复用实现；测试、CI 与 `w3cli sim` 共用）。
//!
//! 三项独立断言，任何一项不满足都是泄漏：
//! 1. **实体**：快照里每个敌方实体都必须真的在某己方存活单位视野内（几何 oracle，
//!    与过滤代码独立实现）；残影条目（`ghost=true`）豁免本项，改受第 2 项约束；
//! 2. **残影**：确在雾中（`post_visible` 不含它——可见却按残影下发即漏刷新），
//!    且逐位冻结于最后一次实见（见 [`ViewAudit`] 的基准重建）；
//! 3. **事件负载**：事件里出现的每个 id 必须 ∈ 本快照实体集合 ∪ `pre_visible`
//!    ∪ `{UNKNOWN_ENTITY}`。`pre_visible` 是 tick 开始时的可见集合（调用方在
//!    `tick()` 之前用 [`crate::session::Match::visible_ids`] 取得）——本 tick 开始时看得见、随即
//!    阵亡并被清理的实体，允许出现在 Died 事件里；除此之外的 id 都是越界。
//!
//! 注：`pre_visible` 是"该玩家此刻合法已知"的上界，所以断言 2 不会放过
//! "本 tick 才进入视野的隐藏单位"——它不在 tick 前的集合里。

use std::collections::{BTreeMap, BTreeSet};

use w3proto::{quant, Delta, EntityId, EntityState, Snapshot, Tick};
use w3sim::World;

use crate::view::event_ids;
use crate::UNKNOWN_ENTITY;

/// 单个实体的几何可见性判定（oracle 的原子断言）。
/// 隐身目标只有真视圈能通过（与过滤实现同语义、独立重算的几何）
fn entity_check(world: &World, team: u8, e: &EntityState, tick: Tick) -> Result<(), Leak> {
    if e.team == team {
        return Ok(()); // 己方恒可见
    }
    let (ex, ey) = (quant::decode_pos(e.x), quant::decode_pos(e.y));
    let invisible = world.entity(e.id).is_some_and(|t| t.invisible);
    for a in &world.entities {
        if a.team != team || !a.is_alive() {
            continue;
        }
        let (dx, dy) = (ex - a.x, ey - a.y);
        // 隐身目标换用真视圈；+1 是 i16 量化半格容差（0 半径不放大）
        let r = if invisible {
            a.definition().true_sight
        } else {
            // 昼夜时钟刀：夜用夜视（夜战雾收窄）
            a.sight(world.is_night())
        };
        let vis = if r > 0.0 { r + 1.0 } else { 0.0 };
        if vis > 0.0 && dx * dx + dy * dy <= vis * vis {
            return Ok(());
        }
    }
    Err(Leak {
        tick,
        team,
        entity: e.id,
        what: LeakKind::Entity,
    })
}

/// 事件负载 id 白名单判定：`allowed` = 该玩家此刻合法已知的 id 集合
fn event_check(
    ev: &w3proto::GameEvent,
    team: u8,
    tick: Tick,
    allowed: &BTreeSet<EntityId>,
) -> Result<(), Leak> {
    for id in event_ids(ev) {
        if id == UNKNOWN_ENTITY || allowed.contains(&id) {
            continue;
        }
        return Err(Leak {
            tick,
            team,
            entity: id,
            what: LeakKind::EventRef,
        });
    }
    Ok(())
}

pub fn verify_snapshot_visibility(
    world: &World,
    team: u8,
    pre_visible: &BTreeSet<EntityId>,
    post_visible: &BTreeSet<EntityId>,
    snap: &Snapshot,
) -> Result<(), Leak> {
    // —— 断言 1：实体几何可见（实见走几何 oracle，残影走形状检查）——
    for e in &snap.entities {
        if e.ghost {
            ghost_shape_check(team, post_visible, e, snap.tick)?;
        } else {
            entity_check(world, team, e, snap.tick)?;
        }
    }
    // —— 断言 2：事件负载不得引用未知 id ——
    let mut allowed = pre_visible.clone();
    allowed.extend(snap.entities.iter().map(|e| e.id));
    for ev in &snap.events {
        event_check(ev, team, snap.tick, &allowed)?;
    }
    Ok(())
}

/// 残影的结构检查（与冻结值无关的部分）：
/// - 己方实体不可能有残影——恒可见，没有"最后所见"一说；
/// - 实体此刻在可见集合里就必须以实见下发，仍按残影即漏刷新（正确性也是泄漏面：
///   残影语义被破坏的下一站就是把"实况"藏进残影里下发）
fn ghost_shape_check(
    team: u8,
    post_visible: &BTreeSet<EntityId>,
    e: &EntityState,
    tick: Tick,
) -> Result<(), Leak> {
    if e.team == team || post_visible.contains(&e.id) {
        return Err(Leak {
            tick,
            team,
            entity: e.id,
            what: LeakKind::GhostLive,
        });
    }
    Ok(())
}

/// 残影冻结检查：残影必须逐位等于"最后一次实见"（旗标除外）。
/// 没有实见来源的残影同样算泄漏——服务器凭空透露了一个从未照亮的实体
fn ghost_frozen_check(
    last_live: &BTreeMap<EntityId, EntityState>,
    team: u8,
    tick: Tick,
    e: &EntityState,
) -> Result<(), Leak> {
    let mut frozen = match last_live.get(&e.id) {
        Some(s) => *s,
        None => {
            return Err(Leak {
                tick,
                team,
                entity: e.id,
                what: LeakKind::GhostDrift,
            })
        }
    };
    frozen.ghost = true;
    if frozen != *e {
        return Err(Leak {
            tick,
            team,
            entity: e.id,
            what: LeakKind::GhostDrift,
        });
    }
    Ok(())
}

/// 客户端视角回放器（泄漏审计与测试共用）：
/// 按收到的帧重建"该玩家应该知道的状态"，同时逐条校验其合法性。
///
/// 断言：upsert 的敌方实体几何可见；残影**确在雾中**（`post_visible` 不含它）且
/// **逐位冻结**于最后一次实见；removed 必须是**该玩家已知**的 id
/// （否则等于提示"某个你没见过的东西消失了"）；事件 id ∈ 已知 ∪ tick 前可见 ∪ 哨兵。
///
/// 残影冻结的对账基准由**下行帧本身**重建（独立于服务器台账）：关键帧自包含、
/// 整体重建基准，其中的残影条目没有记忆可比（重连冷启动，只做形状检查）；
/// 其后增量链上的残影条目则要求逐位等于基准——"雾中刷新"在这里被抓现行。
pub struct ViewAudit {
    pub team: u8,
    pub known: BTreeMap<EntityId, EntityState>,
    /// 残影对账基准：每个敌方实体最后一次实见（ghost=false）的状态
    last_live: BTreeMap<EntityId, EntityState>,
}

impl ViewAudit {
    pub fn new(team: u8) -> Self {
        Self {
            team,
            known: BTreeMap::new(),
            last_live: BTreeMap::new(),
        }
    }

    pub fn apply_snapshot(
        &mut self,
        world: &World,
        pre_visible: &BTreeSet<EntityId>,
        post_visible: &BTreeSet<EntityId>,
        snap: &Snapshot,
    ) -> Result<(), Leak> {
        verify_snapshot_visibility(world, self.team, pre_visible, post_visible, snap)?;
        // 关键帧自包含：实见条目整体替换基准；残影条目无基准可比（冷启动）
        self.last_live = snap
            .entities
            .iter()
            .filter(|e| !e.ghost && e.team != self.team)
            .map(|e| (e.id, *e))
            .collect();
        w3proto::apply_snapshot(&mut self.known, snap);
        Ok(())
    }

    pub fn apply_delta(
        &mut self,
        world: &World,
        pre_visible: &BTreeSet<EntityId>,
        post_visible: &BTreeSet<EntityId>,
        d: &Delta,
    ) -> Result<(), Leak> {
        for e in &d.upsert {
            if e.ghost {
                ghost_shape_check(self.team, post_visible, e, d.tick)?;
                ghost_frozen_check(&self.last_live, self.team, d.tick, e)?;
            } else {
                entity_check(world, self.team, e, d.tick)?;
            }
        }
        for id in &d.removed {
            if !self.known.contains_key(id) {
                return Err(Leak {
                    tick: d.tick,
                    team: self.team,
                    entity: *id,
                    what: LeakKind::PhantomRemove,
                });
            }
        }
        let mut allowed = pre_visible.clone();
        allowed.extend(self.known.keys().copied());
        for ev in &d.events {
            event_check(ev, self.team, d.tick, &allowed)?;
        }
        // 校验通过才落账：removed 的实体不再是合法的残影来源；
        // 实见条目刷新基准——下一次成影必须冻结在这份值上
        for id in &d.removed {
            self.last_live.remove(id);
        }
        for e in &d.upsert {
            if !e.ghost && e.team != self.team {
                self.last_live.insert(e.id, *e);
            }
        }
        d.apply_to(&mut self.known);
        Ok(())
    }
}

/// 泄漏种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakKind {
    /// 快照里出现了视野外的实体
    Entity,
    /// 事件负载引用了既不在已知集合、也非 tick 前可见的 id
    EventRef,
    /// 增量要求删除一个该玩家从未见过的实体（等于提示"那里有东西消失了"）
    PhantomRemove,
    /// 残影本应实见：实体已被照亮（或根本是自己人），却仍按残影下发
    GhostLive,
    /// 残影不冻结：携带了最后所见之外的信息，或压根没有实见来源
    GhostDrift,
}

/// 一次可见性泄漏（含定位信息）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leak {
    pub tick: Tick,
    pub team: u8,
    pub entity: EntityId,
    pub what: LeakKind,
}

impl std::fmt::Display for Leak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.what {
            LeakKind::Entity => write!(
                f,
                "泄漏：tick {} 队伍 {} 的快照包含不可见实体 {}",
                self.tick, self.team, self.entity
            ),
            LeakKind::EventRef => write!(
                f,
                "泄漏：tick {} 队伍 {} 的事件引用了不可见实体 {}",
                self.tick, self.team, self.entity
            ),
            LeakKind::PhantomRemove => write!(
                f,
                "泄漏：tick {} 队伍 {} 被要求删除未知实体 {}",
                self.tick, self.team, self.entity
            ),
            LeakKind::GhostLive => write!(
                f,
                "泄漏：tick {} 队伍 {} 的实体 {} 已在视野内却仍按残影下发",
                self.tick, self.team, self.entity
            ),
            LeakKind::GhostDrift => write!(
                f,
                "泄漏：tick {} 队伍 {} 的残影 {} 携带了最后所见之外的信息",
                self.tick, self.team, self.entity
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::EntityKind;

    /// oracle 自身必须抓得住残影的两类错：雾中刷新（GhostDrift）与应实见却仍残影（GhostLive）
    #[test]
    fn audit_rejects_drifted_and_stale_ghosts() {
        let w = World::new_single_lane_3v3();
        // (1500,1024) 距西古树 1372 < 1400：对西队是实见位置
        let live = EntityState {
            id: 2,
            kind: EntityKind::Ancient,
            team: 1,
            x: 1500,
            y: 1024,
            hp: 2000,
            max_hp: 2000,
            mana: 0,
            max_mana: 0,
            ghost: false,
            illusion: false,
            action: Default::default(),
            facing: 255,
        };
        let mut audit = ViewAudit::new(0);
        audit
            .apply_snapshot(
                &w,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &Snapshot {
                    tick: 1,
                    entities: vec![live],
                    events: vec![],
                },
            )
            .unwrap();

        // 雾中刷新：残影携带了实见之后的新血量
        let mut drifted = live;
        drifted.ghost = true;
        drifted.hp = 777;
        assert!(matches!(
            audit.apply_delta(
                &w,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &Delta {
                    tick: 2,
                    removed: vec![],
                    upsert: vec![drifted],
                    events: vec![],
                }
            ),
            Err(Leak {
                what: LeakKind::GhostDrift,
                ..
            })
        ));

        // 应实见却仍残影：post_visible 含该实体
        let mut stale = live;
        stale.ghost = true;
        let lit: BTreeSet<EntityId> = [2u32].into_iter().collect();
        assert!(matches!(
            audit.apply_delta(
                &w,
                &BTreeSet::new(),
                &lit,
                &Delta {
                    tick: 3,
                    removed: vec![],
                    upsert: vec![stale],
                    events: vec![],
                }
            ),
            Err(Leak {
                what: LeakKind::GhostLive,
                ..
            })
        ));
    }
}
