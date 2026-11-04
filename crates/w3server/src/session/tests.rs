//! Match 会话机制测试：受理/定序/配额/生效期拒绝/错峰/队列上限/增量语义。
//! 迷雾与残影语义见 `fog.rs`，录像见 `replay.rs`（都是本模块的子模块，
//! 以便访问 Match 的私有字段做篡改类测试）。

use super::*;
use crate::bots;
use crate::wire::Reject;
use crate::{MAX_ORDERS_PER_TICK, UNKNOWN_ENTITY};
use w3proto::Snapshot;
use w3sim::Order as SO;

mod delay;
mod fog;
mod observer;
mod replay;

/// 某玩家的英雄 id（英雄 id 是东西交替分配的，不能靠 slot + 3 推算）
fn hero_of(player: PlayerId) -> EntityId {
    Match::new_3v3()
        .slot_of(player)
        .unwrap_or_else(|| panic!("玩家 {player} 应有槽位"))
        .hero
}

/// 测试辅助：直接空降实体（改世界会断录像对应关系——replay::tampering 测试钉的就是它）
fn tp(m: &mut Match, id: EntityId, x: f32, y: f32) {
    let mut world = m.world_mut();
    let e = world
        .entities
        .iter_mut()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("实体 {id} 应存在"));
    e.x = x;
    e.y = y;
}

/// 跑完一整局并导出录像（测试与 CLI 共用的编排）
fn play_to_end(max_ticks: u32) -> Match {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    while {
        let w = m.world();
        w.winner.is_none() && w.tick < max_ticks
    } {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty(), "机器人指令不该被拒");
        }
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    m
}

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
    // 也不能指挥小兵/古树（无主单位：报"不存在"比报"不是你的"更准确，
    // 因为所有权压根无从查起）
    let rejects = m.submit(0, &[SO::Stop { unit: 1 }]);
    assert_eq!(rejects, vec![Reject::NoSuchUnit(1)]);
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
    // 命令先入队，tick 边界才生效并进录像
    assert_eq!(m.pending_batches(), 1, "命令应排在 tick 边界，不立即生效");
    assert_eq!(m.replay().len(), 0);
    m.tick();
    assert_eq!(m.replay().len(), 1, "生效后进录像");
    assert_eq!(m.pending_batches(), 0);
}

/// 定序契约：seq 必须严格递增，重复/倒退整批拒
#[test]
fn stale_seq_is_rejected() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let o = SO::Stop { unit: 3 };
    assert!(m.submit_seq(0, 5, &[o]).is_empty());
    assert_eq!(
        m.submit_seq(0, 5, &[o]),
        vec![Reject::StaleSeq { got: 5, last: 5 }],
        "同一 seq 重放必须被拒"
    );
    assert_eq!(
        m.submit_seq(0, 3, &[o]),
        vec![Reject::StaleSeq { got: 3, last: 5 }],
        "倒序 seq 必须被拒"
    );
    assert!(m.submit_seq(0, 6, &[o]).is_empty(), "递增 seq 正常接受");
    // 每个玩家独立计数：玩家 3 的 seq 1 不受玩家 0 影响
    // （英雄 id 不是 slot+3：东西队交替分配，一律查 Slot.hero）
    let h3 = m.slot_of(3).unwrap().hero;
    assert!(m.submit_seq(3, 1, &[SO::Stop { unit: h3 }]).is_empty());

    // 重连：seq 从 1 重新开始必须能通过（否则重连者的命令全被判过期）
    m.reset_outbox(0);
    assert!(m.submit_seq(0, 1, &[o]).is_empty(), "重连后 seq 归零");
}

/// 同一批命令，提交顺序不同 → 世界必须一致（定序只认 (player, seq)）
#[test]
fn order_budget_blocks_flood() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let h = hero_of(0);
    let o = SO::Stop { unit: h };
    // 配额内：逐批塞满
    for seq in 1..=MAX_ORDERS_PER_TICK as u64 {
        assert!(m.submit_seq(0, seq, &[o]).is_empty(), "第 {seq} 条应被接受");
    }
    // 超一条也不行（含已排队的）
    assert_eq!(
        m.submit_seq(0, MAX_ORDERS_PER_TICK as u64 + 1, &[o]),
        vec![Reject::OrderBudget {
            cap: MAX_ORDERS_PER_TICK
        }]
    );
    // 单批超限同样整批拒
    m.tick();
    let over = vec![o; MAX_ORDERS_PER_TICK + 1];
    assert_eq!(
        m.submit_seq(0, MAX_ORDERS_PER_TICK as u64 + 2, &over),
        vec![Reject::OrderBudget {
            cap: MAX_ORDERS_PER_TICK
        }]
    );
}

/// 同一批命令，提交顺序不同 → 世界必须一致（定序只认 (player, seq)）
#[test]
fn submit_order_across_players_does_not_change_outcome() {
    let mk = || {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        m
    };
    let (o0, o3) = (
        SO::Move {
            unit: hero_of(0),
            x: 1500.0,
            y: 700.0,
        },
        SO::Move {
            unit: hero_of(3),
            x: 1900.0,
            y: 700.0,
        },
    );
    let mut a = mk();
    a.submit(0, &[o0]);
    a.submit(3, &[o3]);
    let mut b = mk();
    b.submit(3, &[o3]);
    b.submit(0, &[o0]);
    for _ in 0..20 {
        a.tick();
        b.tick();
    }
    assert_eq!(a.world().hash(), b.world().hash(), "提交顺序不得影响世界");
    assert_eq!(a.replay().len(), b.replay().len());
    assert_eq!(a.replay(), b.replay(), "录像顺序也必须一致");
}

/// 生效期拒绝走独立通道：不 panic、不污染录像，计数可查
#[test]
fn apply_error_is_recorded_separately() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 坐标越界：所有权这关是过的（单位是自己的），生效时被模拟层拒
    let rejects = m.submit(
        0,
        &[SO::Move {
            unit: hero_of(0),
            x: -50_000.0,
            y: -50_000.0,
        }],
    );
    assert!(rejects.is_empty(), "所有权这关是过的");
    m.tick();
    assert_eq!(m.apply_error_count(), 1);
    assert_eq!(m.apply_errors().len(), 1);
    assert_eq!(m.apply_errors()[0].1, 0);
    assert!(m.replay().is_empty(), "被拒命令不进录像");
    assert_eq!(m.take_apply_errors().len(), 1);
    assert_eq!(m.apply_errors().len(), 0);
    assert_eq!(m.apply_error_count(), 1, "取走明细不归零计数");
}

/// 关键帧错峰：热身之后同一 tick 不出现两个玩家同时收全量
#[test]
fn keyframes_are_staggered() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let mut per_tick: BTreeMap<Tick, Vec<PlayerId>> = BTreeMap::new();
    for _ in 0..crate::KEYFRAME_INTERVAL * 2 {
        m.tick();
        for p in 0..6u8 {
            let keyframe = m
                .drain(p)
                .iter()
                .any(|x| matches!(x, ServerMsg::Snapshot(_)));
            if keyframe {
                per_tick.entry(m.world().tick).or_default().push(p);
            }
        }
    }
    // 开局每人一帧关键帧（needs_keyframe 初始为真），之后必须错开
    let burst: Vec<&Vec<PlayerId>> = per_tick
        .iter()
        .filter(|(t, _)| **t > 1)
        .map(|(_, v)| v)
        .collect();
    assert!(
        burst.iter().all(|v| v.len() <= 1),
        "错峰后每 tick 至多一个玩家收全量，实际 {:?}",
        burst
    );
    // 总量不变：每人每 KEYFRAME_INTERVAL 一帧（±1 帧相位差）
    let total: usize = burst.iter().map(|v| v.len()).sum();
    assert!(
        (6 * 2 - 6..=6 * 2 + 6).contains(&total),
        "错峰不该改变关键帧总量，实际 {total}"
    );
}

/// drain 对未知玩家不 panic；帧队列有上限、丢最旧、丢后首包必为关键帧
#[test]
fn drain_unknown_player_and_bounded_queue() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    assert!(m.drain(9).is_empty(), "未知玩家应返回空表而非 panic");
    // 持续产生变化（每 tick 挪一点），逼队列触顶
    for i in 0..crate::MAX_QUEUED_FRAMES as u32 + 10 {
        m.submit(
            0,
            &[SO::Move {
                unit: 3,
                x: 100.0 + i as f32,
                y: 1024.0,
            }],
        );
        m.tick();
    }
    let msgs = m.drain(0);
    let frames = msgs
        .iter()
        .filter(|x| matches!(x, ServerMsg::Snapshot(_) | ServerMsg::Delta(_)))
        .count();
    assert_eq!(frames, crate::MAX_QUEUED_FRAMES, "队列应被压回上限");
    assert!(m.dropped_snapshots(0) >= 1, "应记录丢弃数");
    // 丢帧即失同步：下一次下发必须是全量关键帧
    m.submit(
        0,
        &[SO::Move {
            unit: 3,
            x: 500.0,
            y: 1024.0,
        }],
    );
    m.tick();
    let got = m.drain(0);
    assert!(
        matches!(got.first(), Some(ServerMsg::Snapshot(_))),
        "丢帧后首包必须是关键帧，实际 {got:?}"
    );
}

/// 增量语义：静止 tick 不发包，有变化才发，且只带变化的部分
#[test]
fn delta_only_carries_changes() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    m.tick(); // tick 1：关键帧
    assert!(matches!(m.drain(0).first(), Some(ServerMsg::Snapshot(_))));
    // 全场静止（无指令、首波未到）→ 不应有任何帧
    let mut sent_in_quiet = 0;
    for _ in 0..20 {
        m.tick();
        sent_in_quiet += m.drain(0).len();
    }
    assert_eq!(sent_in_quiet, 0, "静止 tick 不应发包");
    // 动一下 → 只带 1 个 upsert，且没有全量实体表
    m.submit(
        0,
        &[SO::Move {
            unit: 3,
            x: 100.0,
            y: 1024.0,
        }],
    );
    m.tick();
    let msgs = m.drain(0);
    let Some(ServerMsg::Delta(d)) = msgs.first() else {
        panic!("应为增量帧，实际 {msgs:?}")
    };
    assert_eq!(d.removed.len(), 0);
    assert!(
        d.upsert.len() <= 2,
        "只该带变化的实体，实际 {} 条",
        d.upsert.len()
    );
}

/// 攻击移动（2.3 玩家侧）：所有权闸同形（异名拒），生效后姿态落地
#[test]
fn attack_move_order_ownership_and_stance() {
    let mut m = Match::new_3v3();
    let mine = hero_of(0);
    let theirs = hero_of(3);
    // 异己单位 → NotYourUnit（与 Move/Attack 同闸）
    let r = m.submit(
        0,
        &[SO::AttackMove {
            unit: theirs,
            x: 100.0,
            y: 100.0,
        }],
    );
    assert!(matches!(r[0], crate::wire::Reject::NotYourUnit(_)));
    // 己方 → 受理且生效即姿态
    assert!(m
        .submit(
            0,
            &[SO::AttackMove {
                unit: mine,
                x: 600.0,
                y: 600.0
            }]
        )
        .is_empty());
    m.tick();
    let e = m.world().entity(mine).unwrap().clone();
    assert!(e.auto_acquire, "姿态应随令生效");
    assert_eq!(e.goal, Some((600.0, 600.0)));
}
