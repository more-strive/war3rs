//! 无敌状态跨索敌、前摇、在飞弹道与两种伤害入口的回归。
use crate::{
    ApplyError, Arena, AttackProfile, CastPhase, Kind, Order, SimEvent, SpellProfile, World,
};

fn fixture() -> (World, u32, u32) {
    let mut w = World::empty(Arena::from_cells(32, 32, vec![1; 1024]));
    let a = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    let b = w.spawn(Kind::Script, 1, None, (208.0, 128.0));
    (w, a, b)
}

#[test]
fn invulnerability_blocks_damage_and_affects_hash_but_not_life_writes_or_kill() {
    let (mut w, a, b) = fixture();
    let initial = w.hash();
    w.set_invulnerable(b, true);
    assert_ne!(w.hash(), initial);
    assert!(w.damage_unit(a, b, 9999.0).is_empty());
    assert_eq!(w.entity(b).unwrap().hp, 500);
    assert_eq!(w.set_unit_state(b, 0, 123.25), Some(123.25));
    assert!(matches!(w.kill_script_unit(b), Some(SimEvent::Died { .. })));
    assert!(w.entity(b).is_none());
    let id = w.spawn(Kind::Ancient, 1, None, (512.0, 128.0));
    w.set_invulnerable(id, true);
    w.kill_script_unit(id).unwrap();
    assert_eq!(w.winner, Some(0));
}

#[test]
fn attack_rejection_has_no_side_effect_and_attack_move_skips_invulnerable_targets() {
    let (mut w, a, b) = fixture();
    w.set_invulnerable(b, true);
    w.set_invulnerable(a, true); // 攻击者无敌不妨碍它攻击其他单位
    w.apply(Order::Move {
        unit: a,
        x: 600.0,
        y: 128.0,
    })
    .unwrap();
    w.drain_order_events();
    let before = w.hash();
    assert_eq!(
        w.apply(Order::Attack { unit: a, target: b }),
        Err(ApplyError::NoSuchUnit)
    );
    assert_eq!(w.hash(), before);
    assert!(w.drain_order_events().is_empty());
    let c = w.spawn(Kind::Script, 1, None, (224.0, 128.0));
    w.apply(Order::AttackMove {
        unit: a,
        x: 600.0,
        y: 128.0,
    })
    .unwrap();
    let events = w.step();
    assert!(events
        .iter()
        .any(|e| matches!(e, SimEvent::Damage { target, .. } if *target == c)));
    assert_eq!(w.entity(b).unwrap().hp, 500);
}

#[test]
fn target_turning_invulnerable_cancels_windup_without_spending_cooldown() {
    let (mut w, a, b) = fixture();
    w.set_attack_profile(
        a,
        AttackProfile {
            attack_point: 3,
            ..Default::default()
        },
    );
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.step();
    assert!(w.entity(a).unwrap().windup.is_some());
    w.set_invulnerable(b, true);
    for _ in 0..4 {
        assert!(w.step().is_empty());
    }
    let attacker = w.entity(a).unwrap();
    assert!(attacker.windup.is_none());
    assert_eq!(attacker.cooldown, 0);
    assert_eq!(w.entity(b).unwrap().hp, 500);
}

#[test]
fn projectile_checks_invulnerability_at_impact_and_can_hit_after_it_expires() {
    for expire in [false, true] {
        let (mut w, a, b) = fixture();
        w.set_attack_profile(
            a,
            AttackProfile {
                projectile: Some(20.0),
                ..Default::default()
            },
        );
        w.apply(Order::Attack { unit: a, target: b }).unwrap();
        w.step();
        assert_eq!(w.projectiles.len(), 1);
        w.apply(Order::Stop { unit: a }).unwrap();
        w.set_invulnerable(b, true);
        w.step();
        if expire {
            w.set_invulnerable(b, false);
        }
        for _ in 0..4 {
            w.step();
        }
        assert!(w.projectiles.is_empty());
        assert_eq!(w.entity(b).unwrap().hp < 500, expire);
    }
}

#[test]
fn spell_targets_honor_invulnerable_and_vulnerable_masks_and_recheck_cast_point() {
    const INVU: u32 = 1 << 11;
    const VULN: u32 = 1 << 24;
    let (mut w, a, b) = fixture();
    for (protected, masks) in [
        (
            true,
            [(0, false), (VULN, false), (INVU, true), (INVU | VULN, true)],
        ),
        (
            false,
            [(0, true), (VULN, true), (INVU, false), (INVU | VULN, true)],
        ),
    ] {
        w.set_invulnerable(b, protected);
        for (targets, expected) in masks {
            w.register_spell_profile(
                1,
                1,
                SpellProfile {
                    targets: targets | (1 << 7),
                    ..Default::default()
                },
            );
            assert_eq!(w.order_cast(a, 1, 1, Some(b), None), expected);
            w.entity_mut(a).unwrap().cast = None;
        }
    }
    w.entity_mut(a).unwrap().mana = 50.0;
    w.register_spell_profile(
        1,
        1,
        SpellProfile {
            cast_point: 3,
            mana_cost: 10.0,
            cooldown: 20,
            ..Default::default()
        },
    );
    assert!(w.order_cast(a, 1, 1, Some(b), None));
    w.drain_spell_events();
    w.set_invulnerable(b, true);
    w.step();
    let events = w.drain_spell_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].phase, CastPhase::Endcast);
    assert_eq!(w.entity(a).unwrap().mana, 50.0);
    assert!(w.entity(a).unwrap().ability_cds.is_empty());
}

#[test]
fn area_effects_filter_invulnerability_independently_of_team_and_class() {
    for include_invulnerable in [false, true] {
        let (mut w, a, b) = fixture();
        let c = w.spawn(Kind::Script, 1, None, (224.0, 128.0));
        w.set_invulnerable(b, true);
        let targets = (1 << 7) | (1 << 24) | if include_invulnerable { 1 << 11 } else { 0 };
        w.register_spell_profile(
            1,
            1,
            SpellProfile {
                targets,
                area: 300.0,
                ..Default::default()
            },
        );
        w.register_buff_profile(
            1,
            1,
            vec![crate::BuffEffect {
                buff: crate::BUFF_DETECTED,
                normal_ticks: 20,
                hero_ticks: 20,
                move_factor: None,
                attack_factor: None,
                invis: false,
            }],
        );
        assert!(w.order_cast(a, 1, 1, None, None));
        w.step();
        assert_eq!(!w.entity(b).unwrap().buffs.is_empty(), include_invulnerable);
        assert!(!w.entity(c).unwrap().buffs.is_empty());
    }
}
