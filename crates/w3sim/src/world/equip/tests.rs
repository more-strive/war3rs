//! 装备域回归（第一百八十六刀）：正向移速加成的加法通道与减速乘法通道
//! 的复合语义、防御钳制、哈希可分。

use super::super::cast::tests::{mobile_def, world_pair};
use crate::{Arena, Order, World};

/// 装备移速加成（第一百八十六刀）：**加法通道**——与减速的乘法通道
/// 相互独立，同时在场时按原版 `(基础 + 加成) × 保留系数` 折算；负数/
/// 非有限值防御钳 0；状态进世界哈希。
#[test]
fn speed_bonus_adds_and_multiplies_with_slow() {
    // —— 纯加成：10/tick 基础 + 5/tick 加成 = 15/tick ——
    let (mut w, a, _b) = world_pair();
    w.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    assert!(w.set_speed_bonus(a, 5.0), "在册实体受理");
    assert_eq!(w.entity(a).unwrap().speed_bonus, 5.0);
    w.apply(Order::Move {
        unit: a,
        x: 500.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..10 {
        w.step();
    }
    let dx = w.entity(a).unwrap().x - 100.0;
    assert!((dx - 150.0).abs() < 1e-3, "15/tick × 10 步 = 150（{dx}）");

    // —— 加成 × 减速：同速下 0.4 保留 → (10+5)×0.4 = 6/tick ——
    let (mut w, a, _b) = world_pair();
    w.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    assert!(w.set_speed_bonus(a, 5.0));
    w.entity_mut(a).unwrap().slow = Some((0.4, None, 100));
    w.apply(Order::Move {
        unit: a,
        x: 500.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..10 {
        w.step();
    }
    let dx = w.entity(a).unwrap().x - 100.0;
    assert!(
        (dx - 60.0).abs() < 1e-3,
        "加成后被减速乘算：6/tick × 10 步 = 60（{dx}）"
    );

    // —— 防御：负数/NaN 归 0（桥已滤，第二道闸）——
    assert!(w.set_speed_bonus(a, -3.0));
    assert_eq!(w.entity(a).unwrap().speed_bonus, 0.0, "负加成钳 0");
    assert!(w.set_speed_bonus(a, f32::NAN));
    assert_eq!(w.entity(a).unwrap().speed_bonus, 0.0, "NaN 归 0");
    assert!(!w.set_speed_bonus(9999, 1.0), "不在册 = false");
}

/// 加成进世界哈希：其余状态全同、只差一件靴子 → 哈希必须不同
/// （否则录像检查点无法发现「装备丢失」这类分叉）
#[test]
fn speed_bonus_enters_world_hash() {
    let mut plain = World::empty(Arena::from_cells(8, 8, vec![1; 64]));
    let mut booted = World::empty(Arena::from_cells(8, 8, vec![1; 64]));
    let a = plain.spawn_script(0, 100.0, 100.0);
    let b = booted.spawn_script(0, 100.0, 100.0);
    plain.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    booted.entity_mut(b).unwrap().unit_definition = Some(mobile_def());
    booted.set_speed_bonus(b, 5.0);
    assert_ne!(plain.hash(), booted.hash(), "移速加成必须可分");
    // 同值重复设不产生状态变化（幂等）
    let before = booted.hash();
    booted.set_speed_bonus(b, 5.0);
    assert_eq!(before, booted.hash());
}
