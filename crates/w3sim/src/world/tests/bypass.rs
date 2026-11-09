//! 旁路令族测试（UseItem/LearnSkill/SwapItemSlots/DropItem）——自
//! tests.rs 迁出（体量门禁刀）并随物品槽令族刀扩充。
//! 世界只做常规闸 + 旁路入队：语义闸在桥消费拍（断言止于两形入队与
//! 取走即清、被拒不入队）。

use super::*;

/// 用物品旁路入队（真人操作链第一刀）：apply 只做常规闸 + 点形式查界内，
/// 语义闸（槽位/物品/施法）在桥消费拍——世界侧只验两形入队与取走即清
#[test]
fn use_item_bypass_queues_both_forms_and_drains_clear() {
    let mut w = World::empty(single_lane_3v3());
    let hero = w.spawn(Kind::Hero, 0, None, (256.0, 1024.0));
    let foe = w.spawn(Kind::Hero, 5, None, (512.0, 1024.0));

    // 目标形式：坐标是 0 填充（线格式约定），不查界内照样入队
    w.apply(Order::UseItem {
        unit: hero,
        slot: 0,
        target: Some(foe),
        x: 0.0,
        y: 0.0,
    })
    .unwrap();
    // 点形式：落点须界内
    w.apply(Order::UseItem {
        unit: hero,
        slot: 1,
        target: None,
        x: 640.0,
        y: 1024.0,
    })
    .unwrap();
    assert_eq!(
        w.drain_use_item_requests(),
        vec![
            (hero, 0, Some(foe), (0.0, 0.0)),
            (hero, 1, None, (640.0, 1024.0))
        ],
        "两形按 apply 序入队"
    );
    assert!(w.drain_use_item_requests().is_empty(), "取走即清");

    // 点形式界外拒（与 Cast 点形式同口径）；单位不存在同常规闸
    assert_eq!(
        w.apply(Order::UseItem {
            unit: hero,
            slot: 0,
            target: None,
            x: 99999.0,
            y: 1024.0,
        }),
        Err(ApplyError::OutOfBounds)
    );
    assert_eq!(
        w.apply(Order::UseItem {
            unit: 9999,
            slot: 0,
            target: None,
            x: 640.0,
            y: 1024.0,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert!(w.drain_use_item_requests().is_empty(), "被拒的令不入队");
}

/// 学技能旁路入队（真人操作链第二刀）：无坐标形式——常规闸（存在/存活）
/// 过了就入队，语义闸（技能点/技能册/上限/习得等级）在桥消费拍
#[test]
fn learn_skill_bypass_queues_and_drains_clear() {
    let mut w = World::empty(single_lane_3v3());
    let hero = w.spawn(Kind::Hero, 0, None, (256.0, 1024.0));

    w.apply(Order::LearnSkill {
        unit: hero,
        ability: i32::from_be_bytes(*b"AHbz"),
    })
    .unwrap();
    w.apply(Order::LearnSkill {
        unit: hero,
        ability: i32::from_be_bytes(*b"Aamk"),
    })
    .unwrap();
    assert_eq!(
        w.drain_learn_requests(),
        vec![
            (hero, i32::from_be_bytes(*b"AHbz")),
            (hero, i32::from_be_bytes(*b"Aamk")),
        ],
        "按 apply 序入队"
    );
    assert!(w.drain_learn_requests().is_empty(), "取走即清");

    // 单位不存在同常规闸；被拒的令不入队
    assert_eq!(
        w.apply(Order::LearnSkill {
            unit: 9999,
            ability: i32::from_be_bytes(*b"AHbz"),
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert!(w.drain_learn_requests().is_empty(), "被拒的令不入队");
}

/// 物品槽令族旁路入队（S6 物品拖拽·服务侧半边）：无坐标形式——常规闸
/// （存在/存活）过了就入队；槽界内/双空（swap）与有物/droppable（drop）
/// 语义闸在桥消费拍
#[test]
fn item_slot_orders_bypass_queue_and_drain_clear() {
    let mut w = World::empty(single_lane_3v3());
    let hero = w.spawn(Kind::Hero, 0, None, (256.0, 1024.0));

    w.apply(Order::SwapItemSlots {
        unit: hero,
        a: 0,
        b: 5,
    })
    .unwrap();
    w.apply(Order::DropItem {
        unit: hero,
        slot: 2,
    })
    .unwrap();
    assert_eq!(
        w.drain_swap_item_requests(),
        vec![(hero, 0, 5)],
        "按 apply 序入队"
    );
    assert_eq!(w.drain_drop_item_requests(), vec![(hero, 2)]);
    assert!(w.drain_swap_item_requests().is_empty(), "取走即清");
    assert!(w.drain_drop_item_requests().is_empty(), "取走即清");

    // 单位不存在同常规闸；被拒的令不入队
    assert_eq!(
        w.apply(Order::SwapItemSlots {
            unit: 9999,
            a: 0,
            b: 1,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert_eq!(
        w.apply(Order::DropItem {
            unit: 9999,
            slot: 0,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert!(w.drain_swap_item_requests().is_empty(), "被拒的令不入队");
    assert!(w.drain_drop_item_requests().is_empty(), "被拒的令不入队");
}
