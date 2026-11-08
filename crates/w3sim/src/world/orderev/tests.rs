//! 发令事件域测试：apply 三形入队 / Cast 不入队 / 拒令不入队 / drain 即清。

use super::*;
use crate::{Arena, Order, World};

fn world_pair() -> (World, crate::EntityId, crate::EntityId) {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let a = w.spawn_script(0, 100.0, 100.0);
    let b = w.spawn_script(5, 300.0, 100.0);
    (w, a, b)
}

#[test]
fn accepted_orders_queue_kind_shaped_events() {
    let (mut w, a, b) = world_pair();
    assert!(w
        .apply(Order::Move {
            unit: a,
            x: 200.0,
            y: 300.0
        })
        .is_ok());
    assert!(w
        .apply(Order::AttackMove {
            unit: a,
            x: 400.0,
            y: 500.0
        })
        .is_ok());
    assert!(w.apply(Order::Attack { unit: a, target: b }).is_ok());
    assert!(w.apply(Order::Stop { unit: a }).is_ok());
    assert_eq!(
        w.drain_order_events(),
        vec![
            OrderEvent {
                unit: a,
                kind: OrderEventKind::Move,
                x: 200.0,
                y: 300.0,
                target: None,
                phase: OrderEventPhase::Issue
            },
            OrderEvent {
                unit: a,
                kind: OrderEventKind::AttackMove,
                x: 400.0,
                y: 500.0,
                target: None,
                phase: OrderEventPhase::Issue
            },
            OrderEvent {
                unit: a,
                kind: OrderEventKind::Attack,
                x: 0.0,
                y: 0.0,
                target: Some(b),
                phase: OrderEventPhase::Issue
            },
            OrderEvent {
                unit: a,
                kind: OrderEventKind::Stop,
                x: 0.0,
                y: 0.0,
                target: None,
                phase: OrderEventPhase::Issue
            },
        ],
        "四基础令按受理序入队（apply 序确定；显式令 Issue 相位）"
    );
    assert!(w.drain_order_events().is_empty(), "drain 取走即清");
}

#[test]
fn cast_and_rejected_orders_do_not_queue() {
    let (mut w, a, _b) = world_pair();
    // 施法：五相位事件已覆盖——不入队（假设档记档，防双计）
    assert!(w.order_cast(a, 0x4142_4344, 1, None, Some((150.0, 150.0))));
    // 拒令：界外移动 / 未知单位
    assert!(w
        .apply(Order::Move {
            unit: a,
            x: 999_999.0,
            y: 0.0
        })
        .is_err());
    assert!(w.apply(Order::Stop { unit: 9_999 }).is_err());
    assert!(w.drain_order_events().is_empty(), "Cast 与拒令均不入队");
}
