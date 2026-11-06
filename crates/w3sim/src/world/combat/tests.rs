//! 战斗 v1 语义锁：攻击点延迟/取消、弹道飞行/消散/不召回、
//! 同 tick 合并结算、哈希覆盖、双跑确定性。

use crate::arena::Arena;
use crate::entity::{Def, Windup};
use crate::{
    ArmorType, AttackProfile, AttackType, EntityId, Order, SimEvent, UnitDefinition, World,
};

/// 攻速加成域（第一百九十二刀）：§4.1 体量门禁拆分——出手节奏的
/// 装备攻速侧单测（本文件已顶到 800 行上限附近）
mod attack_speed;

/// 16×16 全开阔地（512×512 世界单位），不出兵（empty 即 next_wave=MAX）
fn combat_world() -> World {
    World::empty(Arena::from_cells(16, 16, vec![1u8; 16 * 16]))
}

/// hp 1000 / 伤 100 / 射程 300 / BAT 20 tick 的定义（速度可调）。
/// 无骰（恒 100）+ Normal×Unarmored=1.0 + 0 甲 → 既有断言全部保持原值；
/// 掷骰/减免的专测用结构体更新语法覆盖字段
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
            collision: 0.0, // 战斗测试零碰撞：不参与分离/避让，行为与 3.7 前逐位一致
            class: None,
            crit: None,
        },
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 100,
        night_vision: 0.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: AttackType::Normal,
        armor_type: ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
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
        backswing_ticks: 0,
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
            backswing_ticks: 0,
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
            backswing_ticks: 0,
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
            backswing_ticks: 0,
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
            backswing_ticks: 0,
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
            backswing_ticks: 0,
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
                backswing_ticks: 0,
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

/// 减免表 + 护甲值公式锚点（无骰 raw=100；含正甲/负甲路径）
#[test]
fn reduction_table_and_armor_formula() {
    let cases: &[(AttackType, ArmorType, f32, u32)] = &[
        (AttackType::Normal, ArmorType::Medium, 0.0, 150),
        (AttackType::Piercing, ArmorType::Light, 0.0, 200),
        (AttackType::Siege, ArmorType::Fortified, 0.0, 150),
        (AttackType::Chaos, ArmorType::Divine, 0.0, 100),
        (AttackType::Hero, ArmorType::Fortified, 0.0, 50),
        // armor 10：100×1.5×(1-0.6/1.6) = 93.75 → 94
        (AttackType::Normal, ArmorType::Medium, 10.0, 94),
        // armor -5：100×0.35×(2-0.94^5) ≈ 44.31 → 44（迭代乘法路径）
        (AttackType::Piercing, ArmorType::Fortified, -5.0, 44),
    ];
    for &(atk, arm, armor, want) in cases {
        let mut w = combat_world();
        let a = w.spawn_defined_script(
            0,
            100.0,
            256.0,
            UnitDefinition {
                attack_type: atk,
                ..fighter_def(0.0)
            },
        );
        let b = w.spawn_defined_script(
            5,
            200.0,
            256.0,
            UnitDefinition {
                armor,
                armor_type: arm,
                ..fighter_def(0.0)
            },
        );
        w.apply(Order::Attack { unit: a, target: b }).unwrap();
        assert_eq!(
            w.step(),
            vec![SimEvent::Damage {
                source: a,
                target: b,
                amount: want
            }],
            "{atk:?} vs {arm:?} armor {armor}"
        );
    }
}

/// 减免下限 1：raw 1 × 穿刺 × 城甲 × 20 甲 ≈ 0.16 → 钳到 1
#[test]
fn reduction_floors_at_one() {
    let mut w = combat_world();
    let mut atk = fighter_def(0.0);
    atk.base.damage = 1;
    atk.attack_type = AttackType::Piercing;
    let a = w.spawn_defined_script(0, 100.0, 256.0, atk);
    let mut t = fighter_def(0.0);
    t.armor = 20.0;
    t.armor_type = ArmorType::Fortified;
    let b = w.spawn_defined_script(5, 200.0, 256.0, t);
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    assert_eq!(
        w.step(),
        vec![SimEvent::Damage {
            source: a,
            target: b,
            amount: 1
        }]
    );
}

/// 掷骰真分布：2d3+10 → 全档 ∈ [12,16]，固定种子下多档可见
#[test]
fn dice_roll_within_true_distribution_bounds() {
    let mut w = combat_world();
    let mut atk = fighter_def(0.0);
    atk.base.damage = 12; // 下限 = 基数 10 + 骰数 2（bridge 同口径）
    atk.damage_dice = 2;
    atk.damage_sides = 3; // raw ∈ [12, 16]
    let a = w.spawn_defined_script(0, 100.0, 256.0, atk);
    let mut t = fighter_def(0.0);
    t.base.max_hp = 10_000;
    t.base.damage = 0;
    let b = w.spawn_defined_script(5, 200.0, 256.0, t);
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..100 * 21 {
        for e in w.step() {
            if let SimEvent::Damage { amount, .. } = e {
                assert!((12..=16).contains(&amount), "2d3+10 掷出 {amount}");
                seen.insert(amount);
            }
        }
    }
    assert!(
        seen.len() >= 2,
        "固定种子下 100 掷应见多个档位（实测 {seen:?}）"
    );
}

/// 掷骰 + 减免下的双跑确定性（掷骰序 = 世界历史的确定函数，RNG 不进哈希
/// 的前提即此：同起点同命令必同流）
#[test]
fn dice_and_reduction_double_run_deterministic() {
    let run = || {
        let mut w = combat_world();
        let mut atk = fighter_def(0.0);
        atk.damage_dice = 2;
        atk.damage_sides = 4;
        atk.attack_type = AttackType::Piercing;
        let a = w.spawn_defined_script(0, 100.0, 256.0, atk);
        let mut t = fighter_def(20.0);
        t.armor = 3.0;
        t.armor_type = ArmorType::Light;
        let b = w.spawn_defined_script(5, 300.0, 256.0, t);
        w.apply(Order::Attack { unit: a, target: b }).unwrap();
        w.apply(Order::Move {
            unit: b,
            x: 480.0,
            y: 480.0,
        })
        .unwrap();
        let mut hashes = Vec::new();
        for _ in 0..300 {
            w.step();
            hashes.push(w.hash());
        }
        hashes
    };
    assert_eq!(run(), run());
}

/// 3.2 v2 后摇：出手后站桩 backswing_ticks；移动指令立即取消（war3 手感）；
/// 后摇窗内自动追击被抑制、窗毕恢复
#[test]
fn backswing_stalls_then_cancel_by_move_order() {
    let mut w = combat_world();
    // 攻击者（速度 10 可移动）+ 目标（静立远端射程内）
    let a = spawn_fighter(
        &mut w,
        0,
        (100.0, 256.0),
        AttackProfile {
            attack_point: 0, // 即时出手
            projectile: None,
            backswing_ticks: 6,
        },
    );
    // 让攻击者能移动：换 definition 速度（fighter_def 是 0 速）→ 重新建档
    let id = w.spawn_defined_script(0, 100.0, 256.0, fighter_def(10.0));
    assert!(w.set_attack_profile(
        id,
        AttackProfile {
            attack_point: 0,
            projectile: None,
            backswing_ticks: 6,
        },
    ));
    let _ = a;
    let target = spawn_fighter(&mut w, 5, (300.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: id, target }).unwrap();
    // 出手（攻击拍），进入后摇；同时给移动目标——但先不清后摇直接泵
    w.step(); // 出手 + backswing=6→本 tick 递减后 5
    assert!(w.entity(id).unwrap().backswing > 0, "出手后应在后摇窗");
    let x0 = w.entity(id).unwrap().x;
    // 后摇窗内泵 3 tick：站桩不动（即便有 goal）
    w.apply(Order::Move {
        unit: id,
        x: 400.0,
        y: 256.0,
    })
    .unwrap();
    // ↑ 移动令本身取消后摇——验证「取消」：立即清 0
    assert_eq!(w.entity(id).unwrap().backswing, 0, "移动令立即取消后摇");
    w.step();
    assert!(
        w.entity(id).unwrap().x > x0,
        "取消后摇后应立即恢复移动（{x0} -> {}）",
        w.entity(id).unwrap().x
    );
}

/// 后摇窗内**无指令**时自动追击/行军被抑制（站桩），窗毕恢复
#[test]
fn backswing_suppresses_auto_movement_until_expiry() {
    let mut w = combat_world();
    let id = w.spawn_defined_script(0, 100.0, 256.0, fighter_def(10.0));
    assert!(w.set_attack_profile(
        id,
        AttackProfile {
            attack_point: 0,
            projectile: None,
            backswing_ticks: 6,
        },
    ));
    let target = spawn_fighter(&mut w, 5, (300.0, 256.0), AttackProfile::default());
    w.apply(Order::Attack { unit: id, target }).unwrap();
    // 出手后把攻击姿态换成 attack-move（同一 tick 内先攻击再给姿态会被
    // apply 的 backswing=0 清掉——故意分成两 tick：先泵出手，再下姿态令）
    w.step();
    assert!(w.entity(id).unwrap().backswing > 0);
    // 直接改 goal 不经 apply（模拟自动行军意图，不取消后摇）
    w.entity_mut(id).unwrap().goal = Some((400.0, 256.0));
    w.entity_mut(id).unwrap().attack = None;
    let x0 = w.entity(id).unwrap().x;
    for _ in 0..3 {
        w.step();
    }
    assert_eq!(
        w.entity(id).unwrap().x,
        x0,
        "后摇窗内自动行军应被抑制（站桩）"
    );
    // 后摇窗毕（6 tick 递减）恢复移动
    for _ in 0..3 {
        w.step();
    }
    assert!(w.entity(id).unwrap().backswing == 0);
    w.step();
    assert!(
        w.entity(id).unwrap().x > x0,
        "后摇窗毕应恢复行军（{x0} -> {}）",
        w.entity(id).unwrap().x
    );
}

// —— 暴击 PRD（本刀；数据半边 136 刀 A0BF 语料锁在 w3objdata）——

/// PRD 判定纯函数：档位常数（最近 5% 向上取档）、C×k 递增、触发归零、
/// 连败封顶、0 概率永不触发、100% 恒触发
#[test]
fn prd_roll_thresholds_and_streak_reset() {
    use super::{prd_c, prd_roll};
    // 25% 档：C = 0.08475 → k=1 阈值 84750 / k=2 阈值 169500
    assert_eq!(prd_c(0.25), 0.08475);
    assert_eq!(prd_c(0.22), 0.08475, "非整档向上取（22% → 25% 档）");
    assert_eq!(prd_c(0.2), 0.05570, "20% 档");
    assert_eq!(prd_c(1.0), 1.0, "100% 档");
    assert_eq!(prd_c(0.0), 0.0);
    // k=1：阈值边界（die 语义 1..=1e6）
    assert_eq!(prd_roll(84_750, 0.25, 0), (true, 0), "恰在阈值触发");
    assert_eq!(prd_roll(84_751, 0.25, 0), (false, 1), "阈值外连败 +1");
    // k=2（streak=1）：阈值翻倍——上把没中这把更容易
    assert_eq!(prd_roll(169_500, 0.25, 1), (true, 0), "连败后 k=2 阈值翻倍");
    assert_eq!(
        prd_roll(200_000, 0.25, 1),
        (false, 2),
        "k=2 阈值 169500 外连败 +1"
    );
    // 连败封顶
    // 深连败封顶：min(1, C·k) 到 1 —— 保底必触发（PRD 设计），u16 钳 1000 纯防御
    assert_eq!(
        prd_roll(1_000_000, 0.25, 1000),
        (true, 0),
        "C×k 封顶 1 = 保底"
    );
    // 极端档
    assert_eq!(prd_roll(1_000_000, 1.0, 0), (true, 0), "100% 恒触发");
    assert_eq!(prd_roll(1, 0.0, 0), (false, 1), "0 概率永不触发");
}

/// 暴击伤害：100% 档 ×2——出手掷中在减免前乘（0 甲 Normal×Unarmored
/// 基线 100 → 暴击 200）；无暴击画像单位行为逐位不变（掷骰不消耗）
#[test]
fn crit_doubles_damage_before_mitigation() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_mover(&mut w, 5, (300.0, 256.0), 0.0);
    // 攻击者挂 100% ×2 暴击（结构体更新语法，同掷骰专测先例）
    let mut def = fighter_def(0.0);
    def.base.crit = Some(crate::CritProfile {
        chance: 1.0,
        multiplier: 2.0,
    });
    let critter = w.spawn_defined_script(0, 150.0, 256.0, def);
    let _ = a;

    w.apply(Order::Attack {
        unit: critter,
        target: b,
    })
    .unwrap();
    let mut amounts = Vec::new();
    for _ in 0..80 {
        for ev in w.step() {
            if let SimEvent::Damage { amount, .. } = ev {
                amounts.push(amount);
            }
        }
    }
    assert!(!amounts.is_empty(), "攻击落地");
    assert!(
        amounts.iter().all(|&x| x == 200),
        "100% 暴击全 200（实测 {amounts:?}）"
    );
    assert_eq!(w.entity(b).unwrap().hp, 1000 - 200 * amounts.len() as u32);
    // streak 归零语义在纯函数测；此处补：连续暴击后 streak 保持 0
    assert_eq!(w.entity(critter).unwrap().crit_streak, 0);
}

/// 概率暴击双跑确定性：25% 档 ×3，两跑事件序列逐条相同（掷骰流 +
/// streak 演化同命令流必同序列——streak 不入哈希的纪律依据）
#[test]
fn probabilistic_crit_double_run_deterministic() {
    let run = || {
        let mut w = combat_world();
        let mut def = fighter_def(0.0);
        def.base.crit = Some(crate::CritProfile {
            chance: 0.25,
            multiplier: 3.0,
        });
        let a = w.spawn_defined_script(0, 100.0, 256.0, def);
        let b = spawn_mover(&mut w, 5, (300.0, 256.0), 0.0);
        w.apply(Order::Attack { unit: a, target: b }).unwrap();
        let mut amounts = Vec::new();
        for _ in 0..600 {
            for ev in w.step() {
                if let SimEvent::Damage { amount, .. } = ev {
                    amounts.push(amount);
                }
            }
        }
        (amounts, w.hash())
    };
    let (a1, h1) = run();
    let (a2, h2) = run();
    assert!(!a1.is_empty());
    assert!(
        a1.iter().all(|&x| x == 100 || x == 300),
        "伤害集合只含非暴击 100 / 暴击 300"
    );
    assert!(a1.contains(&300), "25% 档 600 tick 内必出暴击（固定种子）");
    assert_eq!(a1, a2, "两跑事件序列逐条同");
    assert_eq!(h1, h2, "两跑终局哈希同");
}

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
