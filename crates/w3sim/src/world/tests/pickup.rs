//! 拾取令族（G4 地面物品）世界侧：旁路入队 + 常规闸（单位存在/存活）
//! ——物品闸全在桥消费拍（sim 无物品概念纪律）。

use super::*;
use crate::Order;

fn lane() -> World {
    World::new_single_lane_3v3()
}

fn hero_id(w: &World) -> EntityId {
    w.entities.iter().find(|e| e.kind == Kind::Hero).unwrap().id
}

/// 拾取令旁路入队：单位常规闸过 → 请求入册（drain 取走即清）；物品句柄
/// 号不验（VM 域权威——改包垃圾句柄到桥如实拒）
#[test]
fn pickup_request_bypasses_to_drain() {
    let mut w = lane();
    let hero = hero_id(&w);
    w.apply(Order::PickupItem {
        unit: hero,
        item: 90_017,
    })
    .expect("存活单位拾取令常规闸过");
    assert_eq!(w.drain_pickup_requests(), vec![(hero, 90_017)]);
    assert!(w.drain_pickup_requests().is_empty(), "取走即清");
}

/// 死单位拾取：常规闸同码拒（UnitDead），无旁路副作用
#[test]
fn dead_unit_pickup_is_rejected() {
    let mut w = lane();
    let hero = hero_id(&w);
    w.entity_mut(hero).unwrap().hp = 0; // 死亡位（tests.rs 同款直写）
    assert_eq!(
        w.apply(Order::PickupItem {
            unit: hero,
            item: 1
        }),
        Err(ApplyError::UnitDead)
    );
    assert!(w.drain_pickup_requests().is_empty());
}

/// 排队拾取（第七族）：Queued 包裹剥壳入队尾，弹栈拍转旁路请求
#[test]
fn queued_pickup_unwraps_and_executes_on_pop() {
    let mut w = lane();
    let hero = hero_id(&w);
    // 近距离两段路点（queue.rs 同款：150 世界单位 @ 270 u/s ≈ 12 tick，
    // 给 40 tick 余量——先于任何出兵波次交战面）
    let (sx, sy) = {
        let e = w.entity(hero).unwrap();
        (e.x, e.y)
    };
    let (ax, ay) = (sx + 150.0, sy);
    w.apply(Order::Move {
        unit: hero,
        x: ax,
        y: ay,
    })
    .unwrap();
    let queued = crate::QueuedIntent::from_order(Order::PickupItem {
        unit: hero,
        item: 7,
    })
    .expect("拾取令可排");
    w.apply(Order::Queued(queued)).unwrap();
    assert_eq!(w.entity(hero).unwrap().order_queue.len(), 1, "拾取令入队尾");
    // 首令到达弹栈 → 拾取令转执行 → 旁路请求
    let mut popped = false;
    for _ in 0..40 {
        w.step();
        if !w.drain_pickup_requests().is_empty() {
            popped = true;
            break;
        }
        w.drain_pickup_requests();
    }
    assert!(popped, "弹栈拍转旁路");
}
