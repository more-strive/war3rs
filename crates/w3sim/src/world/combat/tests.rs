//! 战斗 v1 语义锁：攻击点延迟/取消、弹道飞行/消散/不召回、
//! 同 tick 合并结算、哈希覆盖、双跑确定性。

use crate::arena::Arena;
use crate::entity::{Def, Windup};
use crate::{AttackProfile, EntityId, Order, SimEvent, UnitDefinition, World};

/// 16×16 全开阔地（512×512 世界单位），不出兵（empty 即 next_wave=MAX）
fn combat_world() -> World {
    World::empty(Arena::from_cells(16, 16, vec![1u8; 16 * 16]))
}

/// hp 1000 / 伤 100 / 射程 300 / BAT 20 tick 的定义（速度可调）
fn fighter_def(speed: f32) -> UnitDefinition {
    UnitDefinition {
        type_id: 0,
        base: Def {
            max_hp: 1000,
            speed,
            damage: 100,
            range: 300.0,
            cooldown: 20,
            aggro: 0.0,
            vision: 0.0,
            true_sight: 0.0,
        },
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 100,
        night_vision: 0.0,
    }
}

fn spawn_fighter(
    world: &mut World,
    slot: u8,
    (x, y): (f32, f32),
    profile: AttackProfile,
) -> EntityId {
    let id = world.spawn_defined_script(slot, x, y, fighter_def(0.0));
    assert!(world.set_attack_profile(id, profile), "刚创建的实体须在表");
    id
}

fn spawn_mover(world: &mut World, slot: u8, (x, y): (f32, f32), speed: f32) -> EntityId {
    world.spawn_defined_script(slot, x, y, fighter_def(speed))
}

fn ranged() -> AttackProfile {
    AttackProfile {
        attack_point: 0,
        projectile: Some(25.0),
    }
}

/// 攻击点 4 tick：首击晚 4 tick 落地（tick5 出手），BAT 自出手起算
/// （第二击 tick25 = 出手 + 冷却 20）
#[test]
fn attack_point_delays_hit_and_cooldown_starts_at_release() {
    let mut w = combat_world();
    let a = spawn_fighter(
        &mut w,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 4,
            projectile: None,
        },
    );
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    // tick1..4：起手 + 前置推进（remaining 4→3→2→1），无事件
    for i in 1..=4 {
        assert!(w.step().is_empty(), "前置期第 {i} tick 不得有事件");
    }
    assert_eq!(
        w.step(),
        vec![SimEvent::Damage {
            source: a,
            target: b,
            amount: 100
        }],
        "tick5 出手"
    );
    assert_eq!(w.entity(b).unwrap().hp, 900);
    assert_eq!(w.entity(a).unwrap().cooldown, 20, "BAT 自出手起算");
    // tick6..24 冷却空转；tick25 冷却归零 → **重新起手**（每次挥击都走攻击点，
    // war3 同构）；tick26..28 前置推进；tick29 第二击
    for i in 6..=28 {
        assert!(w.step().is_empty(), "冷却/前置期第 {i} tick 不得有事件");
    }
    let ev = w.step();
    assert_eq!(ev.len(), 1, "第二击 = 冷却结束 + 攻击点前置完");
    assert_eq!(w.entity(b).unwrap().hp, 800);
}

/// 决策拍在射程内、出手时刻（移动后）已出逃 → 取消：无伤害、不耗冷却
#[test]
fn fleeing_target_cancels_release_without_burning_cooldown() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_mover(&mut w, 5, (390.0, 256.0), 60.0); // dist 290 < 300
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.apply(Order::Move {
        unit: b,
        x: 500.0,
        y: 256.0,
    })
    .unwrap();
    // tick1：b 移动 +60 → dist 350 > 300 → 出手判定失败
    assert!(w.step().is_empty(), "出手判定失败不得有事件");
    assert_eq!(w.entity(b).unwrap().hp, 1000);
    assert_eq!(w.entity(a).unwrap().cooldown, 0, "取消不耗冷却");
    assert!(w.entity(a).unwrap().windup.is_none());
}

/// 前置期目标阵亡（决策拍变 Stand）→ 挥击取消，攻击者不耗冷却
#[test]
fn windup_cancels_when_target_dies_mid_swing() {
    let mut w = combat_world();
    let a = spawn_fighter(
        &mut w,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 4,
            projectile: None,
        },
    );
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    let k = spawn_fighter(&mut w, 0, (300.0, 256.0), AttackProfile::default()); // a 的队友
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.apply(Order::Attack { unit: k, target: b }).unwrap();
    w.entity_mut(b).unwrap().hp = 100; // k 一击致死
    let ev = w.step(); // tick1：k 即时击杀；a 仍在前置期
    assert_eq!(ev.len(), 2, "k 的击杀事件（Damage + Died）");
    assert!(matches!(ev[0], SimEvent::Damage { .. }));
    assert!(matches!(ev[1], SimEvent::Died { unit, .. } if unit == b));
    assert!(w.entity(a).unwrap().windup.is_some(), "tick1 仍在挥击");
    w.step(); // tick2：目标已亡 → 决策 Stand → 取消
    assert!(w.entity(a).unwrap().windup.is_none());
    assert_eq!(w.entity(a).unwrap().cooldown, 0, "取消不耗冷却");
}

/// 弹道：发射 tick 不动、飞行 ceil(dist/speed) tick 后到达；
/// BAT 自发射起算（第二发 tick21 离手、tick29 到达）
#[test]
fn projectile_flies_then_lands_and_second_shot_follows_bat() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged());
    let b = spawn_fighter(&mut w, 5, (300.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    assert!(w.step().is_empty(), "发射 tick 不落伤");
    assert_eq!(w.projectiles.len(), 1);
    assert_eq!(
        w.projectiles[0].x, 100.0,
        "发射位置 = 攻击者位置，本 tick 不动"
    );
    // 距离 200 / 速度 25 = 8 tick 飞行：tick2..8 在途、tick9 到达
    for i in 2..=8 {
        assert!(w.step().is_empty(), "飞行中第 {i} tick 不得有事件");
    }
    assert_eq!(
        w.step(),
        vec![SimEvent::Damage {
            source: a,
            target: b,
            amount: 100
        }],
        "tick9 到达"
    );
    assert_eq!(w.entity(b).unwrap().hp, 900);
    assert!(w.projectiles.is_empty());
    // 冷却 20 自 tick1 发射起算：tick10..20 空转、tick21 第二发离手
    // （attack_point 0 = 即时发射）、再飞 8 tick 到 tick29
    for i in 10..=20 {
        assert!(w.step().is_empty(), "冷却期第 {i} tick 不得有事件");
    }
    w.step(); // tick21：第二发离手
    assert!(w.projectiles.len() == 1, "第二发已发射");
    assert_eq!(w.projectiles[0].x, 100.0, "发射位置 = 攻击者位置");
    for i in 22..=28 {
        assert!(w.step().is_empty(), "第二次飞行第 {i} tick 不得有事件");
    }
    assert_eq!(
        w.step(),
        vec![SimEvent::Damage {
            source: a,
            target: b,
            amount: 100
        }],
        "tick29 第二发到达"
    );
    assert_eq!(w.entity(b).unwrap().hp, 800);
}

/// 弹道命运：目标阵亡 → 消散无伤害；攻击者阵亡 → 照飞照落（快照伤害）
#[test]
fn projectile_fizzles_on_target_death_but_not_source_death() {
    // 弹一：飞行途中目标阵亡 → 消散
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged());
    let b = spawn_fighter(&mut w, 5, (300.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.step(); // 发射
    w.entity_mut(b).unwrap().hp = 0; // 途中阵亡（直改 = 模拟外来致死）
    for _ in 0..10 {
        assert!(w.step().is_empty(), "目标亡后弹道消散，不得再落伤");
    }
    assert!(w.projectiles.is_empty());

    // 弹二：飞行途中攻击者阵亡 → 弹道照飞照落
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged());
    let b = spawn_fighter(&mut w, 5, (300.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.step(); // 发射（伤害 100 已快照进弹道）
    w.entity_mut(a).unwrap().hp = 0; // 攻击者阵亡：不召回（war3 同构）
    for _ in 0..7 {
        w.step(); // tick2..8 飞行
    }
    assert_eq!(
        w.step(),
        vec![SimEvent::Damage {
            source: a,
            target: b,
            amount: 100
        }],
        "tick9：阵亡攻击者的弹道照落（快照伤害）"
    );
    assert_eq!(w.entity(b).unwrap().hp, 900);
}

/// 同 tick 合并结算：近战互杀双方都落地（v0 不变式）；双弹道同 tick 到达
/// 同一目标 = 两笔 Damage（第二笔按剩余血封顶）+ 一次 Died
#[test]
fn same_tick_hits_resolve_simultaneously() {
    // 近战互杀
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    w.entity_mut(a).unwrap().hp = 100;
    w.entity_mut(b).unwrap().hp = 100;
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.apply(Order::Attack { unit: b, target: a }).unwrap();
    let ev = w.step();
    assert_eq!(ev.len(), 4, "双 Damage + 双 Died");
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, SimEvent::Damage { .. }))
            .count(),
        2
    );
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, SimEvent::Died { .. }))
            .count(),
        2
    );
    assert!(
        w.entity(a).is_none() && w.entity(b).is_none(),
        "互杀同 tick 双亡（清理拍移除）"
    );

    // 双远程（等距 200）同 tick 到达：b hp 150 → Damage 100 + Damage 50 + Died
    let mut w = combat_world();
    let a1 = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged());
    let a2 = spawn_fighter(&mut w, 0, (500.0, 256.0), ranged());
    let b = spawn_fighter(&mut w, 5, (300.0, 256.0), AttackProfile::default());
    w.entity_mut(b).unwrap().hp = 150;
    w.apply(Order::Attack {
        unit: a1,
        target: b,
    })
    .unwrap();
    w.apply(Order::Attack {
        unit: a2,
        target: b,
    })
    .unwrap();
    for _ in 0..8 {
        w.step(); // tick1..8：发射 + 飞行
    }
    let ev = w.step(); // tick9：双到达
    assert_eq!(ev.len(), 3);
    assert!(matches!(ev[0], SimEvent::Damage { amount: 100, .. }));
    assert!(
        matches!(ev[1], SimEvent::Damage { amount: 50, .. }),
        "按剩余血封顶"
    );
    assert!(matches!(ev[2], SimEvent::Died { .. }));
}

/// 哈希覆盖新状态：windup 进度/存在性、profile、弹道位置
#[test]
fn hash_covers_windup_projectile_and_profile() {
    // windup：进度差异 + None/Some 差异
    let mut w = combat_world();
    let a = spawn_fighter(
        &mut w,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 4,
            projectile: None,
        },
    );
    let b = spawn_fighter(&mut w, 5, (200.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    w.step(); // tick1：起手（remaining 置 4 后 continue，本 tick 不递减）
    let base = w.hash();
    w.entity_mut(a).unwrap().windup.as_mut().unwrap().remaining -= 1;
    assert_ne!(w.hash(), base, "windup 进度必须进哈希");
    w.entity_mut(a).unwrap().windup = None;
    assert_ne!(w.hash(), base, "None 与 Some 必须可区分");
    w.entity_mut(a).unwrap().windup = Some(Windup {
        target: b,
        remaining: 4,
    }); // 还原
    assert_eq!(w.hash(), base);

    // profile：未开打的两个世界仅攻击点不同 → 哈希立即不同
    let mut w3 = combat_world();
    spawn_fighter(
        &mut w3,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 5,
            projectile: None,
        },
    );
    let mut w4 = combat_world();
    spawn_fighter(
        &mut w4,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 6,
            projectile: None,
        },
    );
    assert_ne!(w3.hash(), w4.hash(), "攻击时序画像必须进哈希");

    // 弹道位置
    let mut w5 = combat_world();
    let a5 = spawn_fighter(&mut w5, 0, (100.0, 256.0), ranged());
    let b5 = spawn_fighter(&mut w5, 5, (300.0, 256.0), AttackProfile::default());
    w5.apply(Order::Attack {
        unit: a5,
        target: b5,
    })
    .unwrap();
    w5.step(); // 发射
    let h5 = w5.hash();
    w5.projectiles[0].x += 1.0;
    assert_ne!(w5.hash(), h5, "弹道位置必须进哈希");
}

/// 远程打移动目标（homing 每 tick 重瞄准）双跑：逐 tick 哈希序列相同
#[test]
fn ranged_combat_double_run_deterministic() {
    let run = || {
        let mut w = combat_world();
        let a = spawn_fighter(
            &mut w,
            0,
            (100.0, 256.0),
            AttackProfile {
                attack_point: 2,
                projectile: Some(30.0),
            },
        );
        let b = spawn_mover(&mut w, 5, (300.0, 256.0), 20.0);
        w.apply(Order::Attack { unit: a, target: b }).unwrap();
        w.apply(Order::Move {
            unit: b,
            x: 100.0,
            y: 100.0,
        })
        .unwrap();
        let mut hashes = Vec::new();
        for _ in 0..200 {
            w.step();
            hashes.push(w.hash());
        }
        hashes
    };
    assert_eq!(run(), run());
}
