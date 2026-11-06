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

fn stat_sandbox() -> (World, crate::EntityId) {
    let (mut w, a, _b) = world_pair();
    let e = w.entity_mut(a).unwrap();
    e.unit_definition = Some(mobile_def());
    e.hp = 500;
    e.life_offset = 0.0;
    e.mana = 60.0;
    (w, a)
}

/// 装备属性四族折入定义（第一百八十九刀）：攻击力同加下限与上限、护甲/
/// 生命上限/魔法上限直加；**当前值随上限差量平移**（war3 语义）；卸下按
/// 镜像量精确回退（不是「再加一遍取反」的浮点往返）
#[test]
fn equip_stat_folds_into_definition_and_shifts_current_values() {
    use crate::EquipStatBonus;
    let (mut w, a) = stat_sandbox();
    let bonus = EquipStatBonus {
        damage: 9,
        armor: 4.0,
        max_hp: 200,
        max_mana: 100.0,
    };
    assert!(w.apply_equip_stat(a, bonus), "在册实体受理");

    let d = w.entity(a).unwrap().unit_definition.unwrap();
    assert_eq!((d.base.damage, d.damage_max), (9, 9), "攻击力下限上限同加");
    assert_eq!(d.armor, 4.0);
    assert_eq!(d.base.max_hp, 700, "500 + 200");
    assert_eq!(d.max_mana, 200.0, "100 + 100");
    let e = w.entity(a).unwrap();
    assert_eq!(e.hp, 700, "戴上加生命物品：当前生命同涨");
    assert_eq!(e.mana, 160.0, "魔法同涨（60 + 100）");

    // 同值重复设：幂等（不二次累加）
    assert!(w.apply_equip_stat(a, bonus));
    let d = w.entity(a).unwrap().unit_definition.unwrap();
    assert_eq!(d.base.max_hp, 700, "幂等");

    // 卸下：逐项归零，当前值随上限缩回（魔法被新上限钳）
    assert!(w.apply_equip_stat(a, EquipStatBonus::default()));
    let d = w.entity(a).unwrap().unit_definition.unwrap();
    assert_eq!(
        (
            d.base.damage,
            d.damage_max,
            d.armor,
            d.base.max_hp,
            d.max_mana
        ),
        (0, 0, 0.0, 500, 100.0),
        "精确回退到基础定义"
    );
    let e = w.entity(a).unwrap();
    assert_eq!(e.hp, 500, "当前生命缩回上限");
    assert_eq!(e.mana, 100.0, "当前魔法钳新上限");

    // 无目录定义的单位（内置摆件）无装备概念
    let (mut w2, _a2, bare) = world_pair();
    assert!(!w2.apply_equip_stat(bare, bonus), "定义缺席 = false");
    // 不在册的 id 同样 false（幂等合同）
    assert!(!w2.apply_equip_stat(9999, bonus));
}

/// 装备属性进世界哈希：其余状态全同、只差一件护甲 → 哈希必须可分
/// （镜像量决定卸下后回退到哪，属"未来可观测差异"——sym speed_bonus 同理）
#[test]
fn equip_stat_enters_world_hash() {
    use crate::EquipStatBonus;
    let mut plain = World::empty(Arena::from_cells(8, 8, vec![1; 64]));
    let mut armored = World::empty(Arena::from_cells(8, 8, vec![1; 64]));
    let a = plain.spawn_script(0, 100.0, 100.0);
    let b = armored.spawn_script(0, 100.0, 100.0);
    plain.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    armored.entity_mut(b).unwrap().unit_definition = Some(mobile_def());
    assert!(armored.apply_equip_stat(
        b,
        EquipStatBonus {
            armor: 5.0,
            ..Default::default()
        }
    ));
    assert_ne!(plain.hash(), armored.hash(), "装备护甲必须可分");
}

/// 522 u/s 移速天花板（第一百八十九刀）：加法通道合完再封顶，减速在
/// 封顶之后乘——26.1/tick 是 0.05s × 522 的量化值
#[test]
fn move_speed_capped_at_522_per_second() {
    const CAP: f32 = 26.1; // 522 u/s × 0.05 s/tick

    // 基础 10 + 加成 30 = 40/tick（远超 522 u/s 面板）→ 封顶 26.1/tick
    let (mut w, a, _b) = world_pair();
    w.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    assert!(w.set_speed_bonus(a, 30.0));
    w.apply(Order::Move {
        unit: a,
        x: 900.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..10 {
        w.step();
    }
    let dx = w.entity(a).unwrap().x - 100.0;
    assert!(
        (dx - CAP * 10.0).abs() < 1e-3,
        "封顶 26.1/tick × 10 步 = 261（{dx}）"
    );

    // 减速乘在封顶之后：26.1 × 0.5 = 13.05/tick
    let (mut w, a, _b) = world_pair();
    w.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    assert!(w.set_speed_bonus(a, 30.0));
    w.entity_mut(a).unwrap().slow = Some((0.5, None, 100));
    w.apply(Order::Move {
        unit: a,
        x: 900.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..10 {
        w.step();
    }
    let dx = w.entity(a).unwrap().x - 100.0;
    assert!(
        (dx - CAP * 0.5 * 10.0).abs() < 1e-3,
        "封顶后减速：13.05/tick × 10 步 = 130.5（{dx}）"
    );

    // 天花板内的加成不受影响（10 + 5 = 15/tick，186 语义不回归）
    let (mut w, a, _b) = world_pair();
    w.entity_mut(a).unwrap().unit_definition = Some(mobile_def());
    assert!(w.set_speed_bonus(a, 5.0));
    w.apply(Order::Move {
        unit: a,
        x: 900.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..10 {
        w.step();
    }
    let dx = w.entity(a).unwrap().x - 100.0;
    assert!((dx - 150.0).abs() < 1e-3, "天花板内不钳（{dx}）");
}

/// 上限钳位后的**精确回退**（第一百八十九刀尾刀）：折入时被钳掉的量不能
/// 在卸下时被反向放大。基础 500 生命 + 减益物品 −600 → 上限钳到 1，此时
/// 若镜像量记「请求量 −600」，卸下按 `1 − (−600)` 算得 **601**（永久污染，
/// 且 `equip_stat` 已归零、再无路径可修正）；记「实际折入量 −499」才回得到
/// 500。魔法上限同理（100 + (−300) 钳到 0，不是 300）
#[test]
fn equip_stat_rollback_is_exact_after_cap_clamping() {
    use crate::EquipStatBonus;
    let (mut w, a) = stat_sandbox(); // 基础 500 生命 / 100 魔法，当前 500 / 60
    let drain = EquipStatBonus {
        max_hp: -600,
        max_mana: -300.0,
        ..Default::default()
    };
    assert!(w.apply_equip_stat(a, drain));
    let d = w.entity(a).unwrap().unit_definition.unwrap();
    assert_eq!(d.base.max_hp, 1, "生命上限钳到下限 1");
    assert_eq!(d.max_mana, 0.0, "魔法上限钳到下限 0");
    let e = w.entity(a).unwrap();
    assert_eq!(e.equip_stat.max_hp, -499, "镜像记实际折入量（1 − 500）");
    assert_eq!(e.equip_stat.max_mana, -100.0, "镜像记实际折入量（0 − 100）");
    assert_eq!(e.hp, 1, "当前生命随上限缩到 1");
    assert_eq!(e.mana, 0.0, "当前魔法钳新上限 0");

    // 卸下：回到原基值（污染版本这里是 601 / 300）
    assert!(w.apply_equip_stat(a, EquipStatBonus::default()));
    let d = w.entity(a).unwrap().unit_definition.unwrap();
    assert_eq!(d.base.max_hp, 500, "卸下精确回到 500");
    assert_eq!(d.max_mana, 100.0, "卸下精确回到 100");
    let e = w.entity(a).unwrap();
    assert_eq!(e.equip_stat, EquipStatBonus::default(), "镜像归零");
    assert_eq!(e.hp, 500, "当前生命回到原上限");

    // 带钳位装备在场时换装定义（英雄升级 97 刀路径）：镜像量按新基值
    // 重记，卸载的**落点**仍精确（回新基值 600 而非旧基值 500）
    //
    // 已知限度：镜像只存「实际折入量」，升级重折只能用实际量
    // （600 − 499 = 101），减益物品少减的那 101 差额找不回来——按请求量
    // 重折需另存「装备前的基定义」（后续刀，本刀只保证卸载不产生永久污染）
    let (mut w, a) = stat_sandbox();
    assert!(w.apply_equip_stat(a, drain));
    let mut grown = mobile_def();
    grown.base.max_hp = 600;
    assert!(w.apply_hero_growth(a, grown), "换入目录基值定义");
    assert_eq!(
        w.entity(a).unwrap().unit_definition.unwrap().base.max_hp,
        101,
        "重折用实际折入量：600 − 499（限度见上）"
    );
    assert_eq!(
        w.entity(a).unwrap().equip_stat.max_hp,
        -499,
        "未触发钳位时实际量不变"
    );
    assert!(w.apply_equip_stat(a, EquipStatBonus::default()));
    assert_eq!(
        w.entity(a).unwrap().unit_definition.unwrap().base.max_hp,
        600,
        "卸下回新基值 600（落点精确）"
    );
}
