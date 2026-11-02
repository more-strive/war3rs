//! w3server —— 对局会话（M3 v0，无传输）
//!
//! 职责（ARCHITECTURE §5.6 下行设计）：
//! 1. **命令校验**：玩家只能指挥**自己**的英雄（所有权 + 模拟层存在性/存活/越界）；
//! 2. **tick 驱动**：固定步长推进 w3sim；
//! 3. **可见性过滤（迷雾 v1）**：每玩家快照只含其**队伍**视野内的实体——
//!    这同时就是带宽治理（迷雾天然砍掉大部分实体）；
//! 4. **录像**：命令流落盘（`replay`），可完整重放复现对局。
//!
//! 传输（WebSocket/TCP）下一轮接入：本 crate 的输出是"每玩家消息队列"，
//! 换任何传输都只是搬运 `drain()` 的内容，线格式与过滤逻辑不变。
//!
//! 可见性 v1 语义（队伍共享视野）：
//! - 己方实体**恒可见**；
//! - 敌方实体可见 ⇔ 存在己方存活单位与其距离 ≤ 该己方单位的视野半径；
//! - 事件可见 ⇔ 参与方（伤害的攻击者/受击者、死亡的阵亡者）在**本 tick 开始时**可见
//!   （死亡瞬间实体已被清理，用 tick 前掩码判定）；
//! - "迷雾内建筑残影"、隐身/真视等原版语义是 v2 议题。

use std::collections::BTreeMap;
use w3proto::{
    quant, EntityId, EntityKind, EntityState, GameEvent, PlayerId, ServerMsg, Snapshot, Tick,
    TICK_RATE_HZ,
};
use w3sim::{def, Kind, Order as SimOrder, SimEvent, World};

/// 槽位：玩家 ↔ 队伍 ↔ 英雄（单路 3v3：槽位 0..=5，英雄 id = 槽位 + 3）
#[derive(Debug, Clone, Copy)]
pub struct Slot {
    pub player: PlayerId,
    pub team: u8,
    pub hero: EntityId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    /// 不是你的单位（所有权红线：他人英雄/小兵/古树一律拒）
    NotYourUnit(EntityId),
    /// 该玩家不在本对局
    NoSuchPlayer(PlayerId),
    /// 模拟层拒绝（单位不存在/已死/坐标越界）
    Sim(w3sim::ApplyError),
}

impl std::fmt::Display for Reject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Reject::NotYourUnit(id) => write!(f, "单位 {id} 不属于你"),
            Reject::NoSuchPlayer(p) => write!(f, "玩家 {p} 不在对局中"),
            Reject::Sim(e) => write!(f, "模拟层拒绝：{e:?}"),
        }
    }
}

/// 一局对局（6 槽位单路 3v3）
pub struct Match {
    world: World,
    pub slots: Vec<Slot>,
    outbox: BTreeMap<PlayerId, Vec<ServerMsg>>,
    /// 自有录像：(生效 tick, 玩家, 指令)
    replay: Vec<(Tick, PlayerId, SimOrder)>,
    game_over_sent: bool,
}

impl Match {
    pub fn new_3v3() -> Self {
        let world = World::new_single_lane_3v3();
        // 槽位 → 英雄：按 owner 反查（英雄 id 的分配序是实现细节，不该在这里复刻）
        let slots: Vec<Slot> = (0..6u8)
            .map(|p| {
                let hero = world
                    .entities
                    .iter()
                    .find(|e| e.kind == Kind::Hero && e.owner == Some(p))
                    .unwrap_or_else(|| panic!("玩家 {p} 应有一个英雄"))
                    .id;
                Slot {
                    player: p,
                    team: p / 3,
                    hero,
                }
            })
            .collect();
        let mut outbox = BTreeMap::new();
        for s in &slots {
            outbox.insert(
                s.player,
                vec![ServerMsg::Welcome {
                    player: s.player,
                    tick_rate: TICK_RATE_HZ,
                }],
            );
        }
        Self {
            world,
            slots,
            outbox,
            replay: Vec::new(),
            game_over_sent: false,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// 直接改写世界（仅测试/无头工具编排用；正常流程只经 submit/tick）
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn replay(&self) -> &[(Tick, PlayerId, SimOrder)] {
        &self.replay
    }

    pub fn slot_of(&self, player: PlayerId) -> Option<&Slot> {
        self.slots.iter().find(|s| s.player == player)
    }

    /// 提交命令批：校验所有权后交给模拟（在下次 [`tick`](Self::tick) 生效）。
    /// 返回被拒命令及原因（顺序对应）
    pub fn submit(&mut self, player: PlayerId, orders: &[SimOrder]) -> Vec<Reject> {
        if self.slot_of(player).is_none() {
            return vec![Reject::NoSuchPlayer(player)];
        }
        let mut rejects = Vec::new();
        let eff_tick = self.world.tick + 1; // 本批命令的生效 tick
        for &o in orders {
            let owns =
                |m: &Self, id: EntityId| m.world.entity(id).and_then(|e| e.owner) == Some(player);
            let actor = match o {
                SimOrder::Move { unit, .. }
                | SimOrder::Attack { unit, .. }
                | SimOrder::Stop { unit } => unit,
            };
            if !owns(self, actor) {
                rejects.push(Reject::NotYourUnit(actor));
                continue;
            }
            match self.world.apply(o) {
                Ok(()) => self.replay.push((eff_tick, player, o)),
                Err(e) => rejects.push(Reject::Sim(e)),
            }
        }
        rejects
    }

    /// 推进一个 tick：模拟 → 生成各玩家的可见性过滤快照 → 入队（终局补发 GameOver）
    pub fn tick(&mut self) {
        if self.world.winner.is_some() && self.game_over_sent {
            return;
        }
        // tick 前掩码：本 tick 事件的可见性判定基准
        let pre_masks: Vec<Vec<bool>> = (0..2)
            .map(|team| team_visible_mask(&self.world, team))
            .collect();

        let events = self.world.step();
        let post_masks: Vec<Vec<bool>> = (0..2)
            .map(|team| team_visible_mask(&self.world, team))
            .collect();
        for s in &self.slots {
            let mask = &post_masks[s.team as usize];
            let pre = &pre_masks[s.team as usize];
            let entities: Vec<EntityState> = self
                .world
                .entities
                .iter()
                .enumerate()
                .filter(|(i, _)| mask[*i])
                .map(|(_, e)| EntityState {
                    id: e.id,
                    kind: kind_of(e.kind),
                    team: e.team,
                    x: quant::encode_pos(e.x),
                    y: quant::encode_pos(e.y),
                    hp: e.hp,
                    max_hp: def(e.kind).max_hp,
                })
                .collect();
            let events: Vec<GameEvent> = events
                .iter()
                .filter(|ev| match ev {
                    SimEvent::Damage { source, target, .. } => {
                        visible_by_id(&self.world, pre, *source)
                            || visible_by_id(&self.world, pre, *target)
                    }
                    SimEvent::Died { unit, .. } => visible_by_id(&self.world, pre, *unit),
                })
                .map(|ev| match ev {
                    SimEvent::Damage {
                        source,
                        target,
                        amount,
                    } => GameEvent::Damage {
                        source: *source,
                        target: *target,
                        amount: *amount,
                    },
                    SimEvent::Died { unit, killer } => GameEvent::Died {
                        unit: *unit,
                        killer: *killer,
                    },
                })
                .collect();
            self.outbox
                .get_mut(&s.player)
                .unwrap()
                .push(ServerMsg::Snapshot(Snapshot {
                    tick: self.world.tick,
                    entities,
                    events,
                }));
        }
        if let Some(winner) = self.world.winner {
            for s in &self.slots {
                self.outbox
                    .get_mut(&s.player)
                    .unwrap()
                    .push(ServerMsg::GameOver { winner });
            }
            self.game_over_sent = true;
        }
    }

    /// 取走该玩家待发的全部下行消息（传输层只需搬运这个）
    pub fn drain(&mut self, player: PlayerId) -> Vec<ServerMsg> {
        std::mem::take(self.outbox.get_mut(&player).expect("玩家不在对局中"))
    }
}

fn kind_of(k: Kind) -> EntityKind {
    match k {
        Kind::Ancient => EntityKind::Ancient,
        Kind::Hero => EntityKind::Hero,
        Kind::Melee => EntityKind::Melee,
    }
}

/// 队伍视野掩码（与 `world.entities` 下标对齐）：
/// 己方恒真；敌方须在某己方存活单位的视野圆内
fn team_visible_mask(world: &World, team: u8) -> Vec<bool> {
    let n = world.entities.len();
    let mut mask = vec![false; n];
    // 己方单位位置+视野（收集后按 id 序遍历，纪律同模拟层）
    let seers: Vec<(f32, f32, f32)> = world
        .entities
        .iter()
        .filter(|e| e.team == team && e.is_alive())
        .map(|e| (e.x, e.y, def(e.kind).vision))
        .collect();
    for (i, e) in world.entities.iter().enumerate() {
        if e.team == team {
            mask[i] = true;
        } else if e.is_alive() {
            for &(sx, sy, vis) in &seers {
                let (dx, dy) = (e.x - sx, e.y - sy);
                if dx * dx + dy * dy <= vis * vis {
                    mask[i] = true;
                    break;
                }
            }
        }
    }
    mask
}

/// 实体 id 是否在掩码内（事件过滤用；阵亡实体已被清理 → 不可见）
fn visible_by_id(world: &World, mask: &[bool], id: EntityId) -> bool {
    world
        .entities
        .iter()
        .zip(mask)
        .any(|(e, m)| e.id == id && *m)
}

/// ★ 泄漏校验器（ARCHITECTURE §6.1 的可复用实现；测试与 CI 共用）：
/// 用**几何 oracle**（与过滤代码独立实现）复核一份快照——
/// 快照里的每个敌方实体都必须真的在某己方存活单位视野内，否则即泄漏。
pub fn verify_snapshot_visibility(world: &World, team: u8, snap: &Snapshot) -> Result<(), Leak> {
    for e in &snap.entities {
        if e.team == team {
            continue; // 己方恒可见
        }
        let (ex, ey) = (quant::decode_pos(e.x), quant::decode_pos(e.y));
        let mut seen = false;
        for a in &world.entities {
            if a.team != team || !a.is_alive() {
                continue;
            }
            let (dx, dy) = (ex - a.x, ey - a.y);
            let vis = def(a.kind).vision + 1.0; // +1：i16 量化半格容差
            if dx * dx + dy * dy <= vis * vis {
                seen = true;
                break;
            }
        }
        if !seen {
            return Err(Leak {
                tick: snap.tick,
                team,
                entity: e.id,
            });
        }
    }
    Ok(())
}

/// 一次可见性泄漏（含定位信息）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leak {
    pub tick: Tick,
    pub team: u8,
    pub entity: EntityId,
}

impl std::fmt::Display for Leak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "泄漏：tick {} 队伍 {} 的快照包含不可见实体 {}",
            self.tick, self.team, self.entity
        )
    }
}

/// 服务端机器人（无头对局/测试用；确定性：无随机，平局取 id 序靠前）
pub mod bots {
    use super::*;
    use w3sim::anchors;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Policy {
        /// 全队推进：优先攻击 600 内最近敌人，否则冲敌方古树
        Push,
        /// 挂机（不发指令）
        Passive,
    }

    /// 生成本 tick 各玩家命令（决策节流：每 20 tick 一次）
    pub fn orders(m: &Match, team0: Policy, team1: Policy) -> Vec<(PlayerId, SimOrder)> {
        if !m.world().tick.is_multiple_of(20) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for s in &m.slots {
            let policy = if s.team == 0 { team0 } else { team1 };
            if policy == Policy::Passive {
                continue;
            }
            let Some(order) = push_order(m, s) else {
                continue;
            };
            out.push((s.player, order));
        }
        out
    }

    fn push_order(m: &Match, s: &Slot) -> Option<SimOrder> {
        let w = m.world();
        let hero = w.entity(s.hero)?;
        if !hero.is_alive() {
            return None;
        }
        // 600 内最近敌方（id 序破平局）
        let mut best: Option<(f32, EntityId)> = None;
        for e in &w.entities {
            if !e.is_alive() || e.team == s.team || e.kind == Kind::Ancient {
                continue;
            }
            let (dx, dy) = (e.x - hero.x, e.y - hero.y);
            let d2 = dx * dx + dy * dy;
            if d2 > 600.0 * 600.0 {
                continue;
            }
            if best.map(|(bd, _)| d2 < bd).unwrap_or(true) {
                best = Some((d2, e.id));
            }
        }
        let target = best
            .map(|(_, id)| id)
            .unwrap_or(if s.team == 0 { 2 } else { 1 });
        Some(SimOrder::Attack {
            unit: s.hero,
            target,
        })
    }

    /// 敌方古树 id（西=1 东=2）
    pub fn enemy_ancient(team: u8) -> EntityId {
        if team == 0 {
            2
        } else {
            1
        }
    }

    /// 兵线中点（供测试断言位置用）
    pub fn lane_center() -> (f32, f32) {
        let (ax, ay) = anchors::WEST_ANCIENT;
        let (bx, by) = anchors::EAST_ANCIENT;
        ((ax + bx) / 2.0, (ay + by) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3sim::Order as SO;

    #[test]
    fn welcome_and_ownership() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            let msgs = m.drain(p);
            assert_eq!(msgs.len(), 1, "开局应只有 Welcome");
            assert!(matches!(msgs[0], ServerMsg::Welcome { player, .. } if player == p));
        }
        // 玩家 0 不能指挥东队英雄（id 4，owner=玩家 3）
        let rejects = m.submit(
            0,
            &[SO::Move {
                unit: 4,
                x: 100.0,
                y: 100.0,
            }],
        );
        assert_eq!(rejects, vec![Reject::NotYourUnit(4)]);
        // 也不能指挥小兵/古树
        let rejects = m.submit(0, &[SO::Stop { unit: 1 }]);
        assert_eq!(rejects, vec![Reject::NotYourUnit(1)]);
        // 未知玩家
        let rejects = m.submit(9, &[SO::Stop { unit: 3 }]);
        assert_eq!(rejects, vec![Reject::NoSuchPlayer(9)]);
        // 自己的英雄可以
        assert!(m
            .submit(
                0,
                &[SO::Move {
                    unit: 3,
                    x: 100.0,
                    y: 100.0
                }]
            )
            .is_empty());
        // 录像记录了刚接受的那条
        assert_eq!(m.replay().len(), 1);
    }

    #[test]
    fn visibility_filter_hides_far_enemies() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        m.tick();
        // 西队玩家 0：开局只见己方（3 英雄 + 古树 id 1）；敌方一切不可见
        let msgs = m.drain(0);
        let ServerMsg::Snapshot(s) = &msgs[0] else {
            panic!("应下发快照，实际 {msgs:?}")
        };
        let ids: Vec<EntityId> = s.entities.iter().map(|e| e.id).collect();
        assert!(!ids.contains(&2), "东古树开局不可见（距离 > 视野）");
        assert!(!ids.contains(&6), "东英雄开局不可见");
        assert!(ids.contains(&1) && ids.contains(&3), "己方恒可见");
        verify_snapshot_visibility(m.world(), 0, s).unwrap();

        // 东队玩家 3 对称：看不到西古树（id 1）
        let msgs = m.drain(3);
        let ServerMsg::Snapshot(s) = &msgs[0] else {
            panic!("应下发快照")
        };
        let ids: Vec<EntityId> = s.entities.iter().map(|e| e.id).collect();
        assert!(!ids.contains(&1));
        assert!(ids.contains(&2));
        verify_snapshot_visibility(m.world(), 1, s).unwrap();
    }

    #[test]
    fn enemy_becomes_visible_when_in_range() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 西英雄（id 3）直接空降到东英雄（id 6）旁边 300 单位处 → 应互相可见
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x = 1728.0 - 300.0;
        m.tick();
        let msgs = m.drain(0);
        let ServerMsg::Snapshot(s) = &msgs[0] else {
            panic!("应下发快照")
        };
        assert!(s.entities.iter().any(|e| e.id == 6), "进入视野的敌人应可见");
        verify_snapshot_visibility(m.world(), 0, s).unwrap();
    }
}
