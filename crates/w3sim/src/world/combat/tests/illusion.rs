//! 幻象输出率族（勘察切片②，245 刀测试面）：近战即时路 + 投射物
//! 载荷两条缩放径——自 `tests.rs` 迁出（体量门禁刀）。

use super::*;

/// 幻象输出率（切片②，真值锚 A1WE=0.28）：幻象源出手伤害 × 倍率——
/// 即时近战路；非幻象同倍率不缩放（illusion 位守卫）
#[test]
fn illusion_dealt_mult_scales_melee_hit_only_for_illusions() {
    let mut w = combat_world();
    let src = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    let ill = w.create_illusion(src, 200, 0.28).expect("创建幻象");
    w.apply(Order::Attack {
        unit: ill,
        target: b,
    })
    .unwrap();
    let ev = w.step();
    assert!(
        ev.iter()
            .any(|e| matches!(e, SimEvent::Damage { source, amount: 28, .. } if *source == ill)),
        "幻象首击 100×0.28=28：{ev:?}"
    );
    assert_eq!(w.entity(b).unwrap().hp, 972);

    // 对照：非幻象源（同倍率被设但不生效）满伤 100
    let mut w2 = combat_world();
    let a2 = spawn_fighter(&mut w2, 0, (100.0, 256.0), AttackProfile::default());
    let b2 = spawn_fighter(&mut w2, 5, (200.0, 256.0), AttackProfile::default());
    w2.entities
        .iter_mut()
        .find(|e| e.id == a2)
        .unwrap()
        .illus_dmg_mult = 0.28;
    w2.apply(Order::Attack {
        unit: a2,
        target: b2,
    })
    .unwrap();
    let ev2 = w2.step();
    assert!(
        ev2.iter()
            .any(|e| matches!(e, SimEvent::Damage { source, amount: 100, .. } if *source == a2)),
        "非幻象不缩放：{ev2:?}"
    );

    // 对照：幻象未设倍率（0.0 = 244 存位语义）满伤
    let mut w3 = combat_world();
    let src3 = spawn_fighter(&mut w3, 0, (100.0, 256.0), AttackProfile::default());
    let b3 = spawn_fighter(&mut w3, 5, (200.0, 256.0), AttackProfile::default());
    let ill3 = w3.create_illusion(src3, 200, 0.0).expect("创建幻象");
    w3.apply(Order::Attack {
        unit: ill3,
        target: b3,
    })
    .unwrap();
    let ev3 = w3.step();
    assert!(
        ev3.iter()
            .any(|e| matches!(e, SimEvent::Damage { source, amount: 100, .. } if *source == ill3)),
        "未设倍率不缩放：{ev3:?}"
    );
}

/// 幻象输出率·弹道路：倍率随出手快照进弹道伤害，落点仍是缩放后值
#[test]
fn illusion_dealt_mult_scales_projectile_payload() {
    let mut w = combat_world();
    let src = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged());
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    let ill = w.create_illusion(src, 200, 0.28).expect("创建幻象");
    w.apply(Order::Attack {
        unit: ill,
        target: b,
    })
    .unwrap();
    let mut got = None;
    for _ in 0..30 {
        for ev in w.step() {
            if let SimEvent::Damage { source, amount, .. } = ev {
                if source == ill {
                    got = Some(amount);
                }
            }
        }
        if got.is_some() {
            break; // 首击即断——BAT 冷却后第二击会再落，非本测标的
        }
    }
    assert_eq!(got, Some(28), "弹道落点 100×0.28=28（快照面同缩放）");
    assert_eq!(w.entity(b).unwrap().hp, 972);
}
