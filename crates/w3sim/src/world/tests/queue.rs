//! Shift 指令队列（ADR-0017 分刀 1）：入队/清队/容量/弹栈语义。
//!
//! 弹栈三挂钩只 e2e 验①②（移动到达、攻击目标失效）——③（施法完成）
//! 与①同走 `advance_queue` 单点，e2e 需施法画像注册（成本不成比例），
//! 机制面由①②覆盖。

use super::*;
use crate::Order;

/// 排队移动令薄壳（玩家 0 英雄 = id 3，[`tests::determinism_same_commands_same_hash`] 同款锚）
fn q_move(unit: u32, x: f32, y: f32) -> Order {
    let intent = crate::QueuedIntent::from_order(Order::Move { unit, x, y }).expect("Move 可排");
    Order::Queued(intent)
}

/// 排队令入队：不立即生效（goal 不变）、入队拍镜像发令事件、显式令清整队
#[test]
fn queued_move_waits_and_explicit_order_clears() {
    let mut w = World::new_single_lane_3v3();
    let (sx, sy) = {
        let e = w.entity(3).unwrap();
        (e.x, e.y)
    };
    let (ax, ay) = (sx + 200.0, sy);
    let (bx, by) = (sx + 400.0, sy);
    w.apply(Order::Move {
        unit: 3,
        x: ax,
        y: ay,
    })
    .unwrap();
    w.apply(q_move(3, bx, by)).unwrap();
    assert_eq!(w.queue_len(3), 1, "排队令入队");
    // 不立即生效：goal 仍是首令
    assert_eq!(w.entity(3).unwrap().goal, Some((ax, ay)));
    // 发令镜像在入队拍（假设档：弹栈不重发——事件数 = 2 条 Move）
    let evs: Vec<_> = w
        .drain_order_events()
        .into_iter()
        .filter(|e| e.unit == 3)
        .collect();
    assert_eq!(evs.len(), 2, "首令 + 入队镜像（弹栈不另发）");
    // 显式令清整队
    w.apply(Order::Move {
        unit: 3,
        x: bx,
        y: by,
    })
    .unwrap();
    assert_eq!(w.queue_len(3), 0, "非 shift 令取代整队");
}

/// 弹栈挂钩①：首令到达 → 队首弹出执行（goal 换队令）→ 到达后队列空
#[test]
fn queued_move_executes_on_arrival() {
    let mut w = World::new_single_lane_3v3();
    let (sx, sy) = {
        let e = w.entity(3).unwrap();
        (e.x, e.y)
    };
    let (ax, ay) = (sx + 150.0, sy);
    let (bx, by) = (sx + 300.0, sy);
    w.apply(Order::Move {
        unit: 3,
        x: ax,
        y: ay,
    })
    .unwrap();
    w.apply(q_move(3, bx, by)).unwrap();
    // 走到首令到达（150 世界单位 @ 270 u/s ≈ 12 tick，给 40 tick 余量；
    // 全程 ~2s，先于任何出兵波次交战面）
    let mut arrived_a = false;
    for _ in 0..40 {
        w.step();
        if w.entity(3).unwrap().goal == Some((bx, by)) {
            arrived_a = true;
            break;
        }
    }
    assert!(arrived_a, "首令到达应弹队首换成队令");
    assert_eq!(w.queue_len(3), 0, "弹栈即清");
    // 走完队令：goal 清 + 位置≈队令
    let mut arrived_b = false;
    for _ in 0..40 {
        w.step();
        if w.entity(3).unwrap().goal.is_none() {
            arrived_b = true;
            break;
        }
    }
    assert!(arrived_b, "队令走完应清 goal");
    let e = w.entity(3).unwrap();
    assert!(
        (e.x - bx).abs() < 2.0 && (e.y - by).abs() < 2.0,
        "终点≈队令"
    );
}

/// 弹栈挂钩②：攻击目标失效（死）= 攻击令完成 → 弹队首（队令是移动，
/// 弹出即成新 goal）。当前令是攻击（attack=Some）而非排队攻击——排队
/// 态的目标死在弹栈时才裁决（execute ok=false 如实落空，不在此测）
#[test]
fn queued_move_pops_when_current_attack_target_dies() {
    let mut w = World::new_single_lane_3v3();
    w.apply(Order::Attack { unit: 3, target: 6 }).unwrap();
    w.apply(q_move(3, 1700.0, 1024.0)).unwrap();
    assert_eq!(w.queue_len(3), 1);
    // 目标阵亡（直接改血——is_alive 阈值面，regen/tests 同款直改惯例）
    w.entity_mut(6).unwrap().hp = 0;
    w.step();
    assert_eq!(w.queue_len(3), 0, "目标失效弹队首");
    assert_eq!(w.entity(3).unwrap().attack, None, "死目标清账");
    assert_eq!(
        w.entity(3).unwrap().goal,
        Some((1700.0, 1024.0)),
        "弹出的移动令即成新 goal"
    );
}

/// 坏载荷拒收（防御面）：未知 tag 的扁平意图 = 静默拒绝（no-panic 契约，
/// 不把坏字节放成令）
#[test]
fn malformed_intent_payload_is_rejected() {
    let mut w = World::new_single_lane_3v3();
    let bad = Order::Queued(crate::QueuedIntent {
        tag: 99,
        unit: 3,
        a: 0,
        b: 0,
        c: 0,
        level: 0,
        x: 0.0,
        y: 0.0,
    });
    assert_eq!(
        w.apply(bad),
        Err(crate::ApplyError::NoSuchUnit),
        "未知 tag 拒收"
    );
    assert_eq!(w.queue_len(3), 0);
}

/// 容量闸：满队（32）丢新令不挤最旧（#7 候选语义，假设档）
#[test]
fn queue_cap_drops_newest() {
    let mut w = World::new_single_lane_3v3();
    w.apply(Order::Move {
        unit: 3,
        x: 1500.0,
        y: 1024.0,
    })
    .unwrap();
    for i in 0..40 {
        w.apply(q_move(3, 1500.0 + i as f32, 1024.0)).unwrap();
    }
    assert_eq!(
        w.queue_len(3),
        crate::world::orders::ORDER_QUEUE_CAP,
        "满队封顶"
    );
    // 队首未被挤掉：仍是第一个入队的路点（tag 1 / x=1500）
    let first = w.entity(3).unwrap().order_queue.first().copied().unwrap();
    assert_eq!(first.tag, 1, "队首 = 最早的路点令");
    assert!((first.x - 1500.0).abs() < f32::EPSILON, "队首未被挤掉");
}

/// 队列进哈希：同世界差一条排队令必可分；同命令流双世界哈希恒等
#[test]
fn queue_enters_world_hash() {
    let mut a = World::new_single_lane_3v3();
    let mut b = World::new_single_lane_3v3();
    a.apply(Order::Move {
        unit: 3,
        x: 1500.0,
        y: 1024.0,
    })
    .unwrap();
    a.apply(q_move(3, 1700.0, 1024.0)).unwrap();
    b.apply(Order::Move {
        unit: 3,
        x: 1500.0,
        y: 1024.0,
    })
    .unwrap();
    assert_ne!(a.hash(), b.hash(), "差一条排队令必须哈希可分");
    b.apply(q_move(3, 1700.0, 1024.0)).unwrap();
    assert_eq!(a.hash(), b.hash(), "同命令流哈希恒等（确定性）");
}

/// 即时令分岔（分刀 2，#6 候选语义假设档）：脚本即时令执行生效但
/// **队列原样**——当前令完成拍弹栈自然续队；事件按 Issue 相位镜像
#[test]
fn instant_order_executes_without_touching_queue() {
    let mut w = World::new_single_lane_3v3();
    let (sx, sy) = {
        let e = w.entity(3).unwrap();
        (e.x, e.y)
    };
    let (ax, ay) = (sx + 200.0, sy);
    let (bx, by) = (sx + 400.0, sy);
    // 玩家 shift 链：现行 A + 队尾 B
    w.apply(Order::Move {
        unit: 3,
        x: ax,
        y: ay,
    })
    .unwrap();
    w.apply(q_move(3, bx, by)).unwrap();
    assert_eq!(w.queue_len(3), 1);
    // 脚本即时令 C：执行生效（goal 翻 C）但队列不动
    let (cx, cy) = (sx + 100.0, sy);
    w.apply_instant(Order::Move {
        unit: 3,
        x: cx,
        y: cy,
    })
    .unwrap();
    assert_eq!(w.queue_len(3), 1, "即时令不清队");
    assert_eq!(w.entity(3).unwrap().goal, Some((cx, cy)), "即时令即行");
    // 事件面：即时令 Issue 相位入线（A 入队时显式=Issue、B 入队=QueuedIssue）
    let evs = w.drain_order_events();
    assert_eq!(evs.len(), 3, "A/B/C 三令三事件");
    assert_eq!(evs[0].phase, crate::world::orderev::OrderEventPhase::Issue);
    assert_eq!(
        evs[1].phase,
        crate::world::orderev::OrderEventPhase::QueuedIssue,
        "队令入队镜像不翻相位"
    );
    assert_eq!(evs[2].phase, crate::world::orderev::OrderEventPhase::Issue);
    assert_eq!((evs[2].x, evs[2].y), (cx, cy));
}

/// 弹栈 PopExec：队令开始执行拍只同步不发新令事件——current_order 的
/// 世界侧镜像（VM 侧 fire_world_order 据相位处理，w3jassvm 测试锁）
#[test]
fn queue_pop_emits_pop_exec_phase_event() {
    let mut w = World::new_single_lane_3v3();
    let (sx, sy) = {
        let e = w.entity(3).unwrap();
        (e.x, e.y)
    };
    let (ax, ay) = (sx + 96.0, sy);
    let (bx, by) = (sx + 192.0, sy);
    w.apply(Order::Move {
        unit: 3,
        x: ax,
        y: ay,
    })
    .unwrap();
    w.apply(q_move(3, bx, by)).unwrap();
    w.drain_order_events();
    // 推进到 A 到达（96 单位 ≈ 2.4 格/s @ 522 顶速；给足 tick 预算）
    for _ in 0..40 {
        w.step();
    }
    assert!(w.queue_len(3) <= 1, "A 到达拍弹栈（B 在队或已续跑）");
    let evs = w.drain_order_events();
    let pops: Vec<_> = evs
        .iter()
        .filter(|e| e.phase == crate::world::orderev::OrderEventPhase::PopExec)
        .collect();
    assert!(
        !pops.is_empty(),
        "弹栈拍有 PopExec 事件（B 开始执行=真当前令）"
    );
    assert_eq!(pops[0].kind, crate::world::orderev::OrderEventKind::Move);
    assert_eq!((pops[0].x, pops[0].y), (bx, by));
}

/// shift+H（H 保持入队）：队尾依序弹栈执行落 hold 姿态（可排队族第 6 形）
#[test]
fn queued_hold_executes_on_pop_with_stance() {
    let mut w = World::new_single_lane_3v3();
    let (sx, sy) = {
        let e = w.entity(3).unwrap();
        (e.x, e.y)
    };
    // 当前令：远点移动（多拍走完，给弹栈留窗口）
    w.apply(Order::Move {
        unit: 3,
        x: sx + 400.0,
        y: sy,
    })
    .unwrap();
    let intent = crate::QueuedIntent::from_order(Order::Hold { unit: 3 }).expect("Hold 可排");
    w.apply(Order::Queued(intent)).unwrap();
    assert_eq!(w.queue_len(3), 1, "Hold 入队（可排队族）");
    // 未弹栈前 hold 不落（队令尚未执行）
    assert!(w.entity(3).unwrap().hold.is_none(), "队令未执行不落姿态");
    // 到达拍弹栈：hold 姿态落位（goal 清、锚=到位坐标）
    for _ in 0..40 {
        w.step();
        if w.queue_len(3) == 0 {
            break;
        }
    }
    assert!(w.queue_len(3) <= 1, "到达拍弹栈（Hold 在队或已续跑）");
    let e = w.entity(3).unwrap();
    assert!(e.hold.is_some(), "弹栈执行落保持姿态");
    assert!(e.goal.is_none(), "hold 清场同 Stop");
    // PopExec 事件 kind = Hold（orderev 映射臂）
    let evs = w.drain_order_events();
    let pops: Vec<_> = evs
        .iter()
        .filter(|e| e.phase == crate::world::orderev::OrderEventPhase::PopExec)
        .collect();
    assert!(
        pops.iter()
            .any(|e| e.kind == crate::world::orderev::OrderEventKind::Hold),
        "弹栈拍 Hold 事件（orderev 映射臂）"
    );
}
