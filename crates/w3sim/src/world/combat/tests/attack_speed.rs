//! 装备攻速在**出手时刻**的缩放（第一百九十二刀，§4.1 体量门禁自
//! `combat/tests.rs` 拆出）：攻击点与 BAT 同除数、与减速保留系数按乘法
//! 复合、地板 −80% 的效果。

use super::{combat_world, spawn_fighter};
use crate::{AttackProfile, Order};

/// 装备攻速在**出手时刻**生效（第一百九十二刀）：攻击点与 BAT 同除数
/// 缩放——+100% 时 4 tick 前置 → 2 tick、20 tick BAT → 10；与减速保留
/// 系数按乘法复合（107 刀既有口径：`(1+IAS) × 保留系数`）；地板 −80%
/// 时除数 0.2 → BAT 变 5 倍（原版 −80% 攻速下限）
#[test]
fn attack_speed_bonus_scales_attack_point_and_bat() {
    // —— +100%：前置 4→2 tick，出手后 BAT 20→10 ——
    let mut w = combat_world();
    let a = spawn_fighter(
        &mut w,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 4,
            projectile: None,
            backswing_ticks: 0,
        },
    );
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    assert!(w.set_attack_speed_bonus(a, 1.0), "+100%");
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    assert!(w.step().is_empty(), "tick1 起手（remaining 2）");
    assert!(w.step().is_empty(), "tick2 推进 2→1");
    assert_eq!(w.step().len(), 1, "tick3 出手（前置 4→2 tick）");
    assert_eq!(w.entity(b).unwrap().hp, 900);
    assert_eq!(w.entity(a).unwrap().cooldown, 10, "BAT 20 ÷ 2 = 10");

    // —— 攻速 × 减速：+100% 与保留 0.6 复合 → 除数 1.2 ——
    // 前置 4/1.2=3.33→3、BAT 20/1.2=16.67→17（`(x+0.5) as u32` 既有口径；
    // 用例刻意避开 0.5 半整点——f64 表示让 .5 边界不可靠，如 4/1.6 实测
    // 落在 2.4999…→2，那是除数的表示误差而非语义问题）
    let mut w = combat_world();
    let a = spawn_fighter(
        &mut w,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 4,
            projectile: None,
            backswing_ticks: 0,
        },
    );
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    assert!(w.set_attack_speed_bonus(a, 1.0));
    w.entity_mut(a).unwrap().slow = Some((1.0, Some(0.6), 100));
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    for i in 1..=3 {
        assert!(w.step().is_empty(), "复合除数下第 {i} tick 仍在起手");
    }
    assert_eq!(w.step().len(), 1, "tick4 出手（前置 3 tick）");
    assert_eq!(
        w.entity(a).unwrap().cooldown,
        17,
        "20 ÷ (2×0.6) = 16.67 → 17"
    );

    // —— 地板 −80%：除数 0.2 → BAT 100 tick（钳位在 setter，除数恒 >0）——
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    assert!(w.set_attack_speed_bonus(a, -5.0), "越界先落到 −80% 地板");
    assert_eq!(w.entity(a).unwrap().attack_speed_bonus, -0.8);
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    assert_eq!(w.step().len(), 1, "攻击点 0：即时出手");
    assert_eq!(w.entity(a).unwrap().cooldown, 100, "BAT 20 ÷ 0.2 = 100");
}
