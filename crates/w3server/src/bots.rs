//! 服务端机器人（无头对局/测试用；确定性：无随机，平局取 id 序靠前）

use w3proto::{EntityId, PlayerId};
use w3sim::{anchors, Kind, Order as SimOrder};

use crate::session::{Match, Slot};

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
    // 只打**本队看得见**的目标：服务器会拒掉对隐身/雾外单位的攻击指令
    // （UnseenTarget），机器人无视野硬点只会白吃拒绝
    let vis = m.visible_ids(s.team);
    // 600 内最近可见敌方（id 序破平局；隐身敌人天然不在集合里）
    let mut best: Option<(f32, EntityId)> = None;
    for e in &w.entities {
        if !e.is_alive() || e.team == s.team || e.kind == Kind::Ancient {
            continue;
        }
        if !vis.contains(&e.id) {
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
    if let Some((_, id)) = best {
        return Some(SimOrder::Attack {
            unit: s.hero,
            target: id,
        });
    }
    // 无可见目标 → 冲敌方古树：看得见就点它，看不见就走过去。
    // 古树坐标是静态地图数据（公开情报），走位不构成信息泄漏；
    // 索敌半径 600 < 英雄视野 1200，走到跟前古树必然已进视野
    let ancient = enemy_ancient(s.team);
    if vis.contains(&ancient) {
        Some(SimOrder::Attack {
            unit: s.hero,
            target: ancient,
        })
    } else {
        let (x, y) = if s.team == 0 {
            anchors::EAST_ANCIENT
        } else {
            anchors::WEST_ANCIENT
        };
        Some(SimOrder::Move { unit: s.hero, x, y })
    }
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
