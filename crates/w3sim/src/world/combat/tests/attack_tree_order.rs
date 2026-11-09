//! 普攻杀树·第二段（玩家 [`Order::AttackTree`] 变体——342 首段 sim 腿的
//! 上行链全通）：apply 分发 → `order_attack_destructible` 单源复用、
//! 拒绝码归一（不可攻目标 = NoSuchUnit，Attack 无敌目标先例）、
//! 排队族（Shift 杀树连招）弹栈执行。

use super::*;
use crate::ApplyError;

/// 种一棵树，返回世界 id（种子序 = 世界 id——首段 seed_tree 同款）
fn seed_tree(w: &mut World, (x, y): (f32, f32), hp: i32, blocks: bool) -> u32 {
    let id = w.destructibles_len() as u32;
    w.seed_destructibles([crate::DestructibleSeed {
        kind: *b"ATtr",
        variation: 0,
        x,
        y,
        z: 0.0,
        hp,
        blocks_path: blocks,
        is_tree: true,
    }]);
    id
}

fn run(w: &mut World, ticks: usize) {
    for _ in 0..ticks {
        w.step();
    }
}

/// apply 全链：射程内下令 → tick1 出手 raw 直扣 → 两击倒树（与首段
/// `order_attack_destructible` 直调路径同语义——令效果单源复用的锁）
#[test]
fn order_apply_chops_tree_full_chain() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let t = seed_tree(&mut w, (300.0, 256.0), 200, true); // 距 200 < range 300
    w.apply(Order::AttackTree {
        unit: a,
        destructible: t,
    })
    .unwrap();
    let e = w.entity(a).unwrap();
    assert_eq!(e.attack_destructible, Some(t), "树臂随令落位");
    assert_eq!(e.attack, None, "互斥令断清单位臂");
    run(&mut w, 1);
    assert_eq!(w.destructible(t).unwrap().hp, 100, "tick1 出手 raw 直扣");
    // 两击倒树（BAT 20 窗内必落——首段同口径）
    let mut fell = false;
    for _ in 0..30 {
        run(&mut w, 1);
        if !w.destructible(t).unwrap().alive {
            fell = true;
            break;
        }
    }
    assert!(fell, "两击之内树必倒");
    assert!(w.destruct_dead().contains(&t), "死亡集入册");
}

/// 拒绝码归一：树半边不可攻（死树/越界 id/Kind 限）统一 NoSuchUnit
/// （Attack 无敌目标先例）；下令单位常规闸走 prepare（缺=NoSuchUnit、
/// 亡=UnitDead）
#[test]
fn order_rejections_collapse_to_no_such_unit() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let t = seed_tree(&mut w, (300.0, 256.0), 250, true);
    // 越界树 id：execute 臂拒（prepare 过了单位闸）
    assert_eq!(
        w.apply(Order::AttackTree {
            unit: a,
            destructible: 999,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    // 死树：同码（不可攻目标不分类）
    assert!(w.kill_destructible(t));
    assert_eq!(
        w.apply(Order::AttackTree {
            unit: a,
            destructible: t,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert!(
        w.entity(a).unwrap().attack_destructible.is_none(),
        "拒绝不落状态"
    );
    // Kind 限（Melee 拒——引擎分工：小兵自动索敌不含树）
    let t2 = seed_tree(&mut w, (350.0, 256.0), 250, false);
    w.entity_mut(a).unwrap().kind = crate::Kind::Melee;
    assert_eq!(
        w.apply(Order::AttackTree {
            unit: a,
            destructible: t2,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    w.entity_mut(a).unwrap().kind = crate::Kind::Hero;
    // 下令单位亡：prepare 的 UnitDead（单位闸先行，先于树闸）
    let _ = w.damage_unit(a, a, 1.0e9);
    assert_eq!(
        w.apply(Order::AttackTree {
            unit: a,
            destructible: t2,
        }),
        Err(ApplyError::UnitDead)
    );
    // 下令单位缺：prepare 的 NoSuchUnit
    assert_eq!(
        w.apply(Order::AttackTree {
            unit: 9999,
            destructible: t2,
        }),
        Err(ApplyError::NoSuchUnit)
    );
}

/// 排队族（Shift 杀树连招）：入队不立即生效 → 首令到达弹栈执行 →
/// 树臂落位照常出手
#[test]
fn queued_attack_tree_executes_on_pop() {
    let mut w = combat_world();
    // 500 u/s ≈ 25 u/tick：250 距离 ~10 tick 到达
    let a = spawn_mover(&mut w, 0, (100.0, 256.0), 500.0);
    let t = seed_tree(&mut w, (400.0, 256.0), 100, false);
    // 首令移动到 (350, 256)（512 界内）——弹栈时距树 50 < range 300
    w.apply(Order::Move {
        unit: a,
        x: 350.0,
        y: 256.0,
    })
    .unwrap();
    let intent = crate::QueuedIntent::from_order(Order::AttackTree {
        unit: a,
        destructible: t,
    })
    .expect("杀树令应可排");
    w.apply(Order::Queued(intent)).unwrap();
    assert_eq!(w.queue_len(a), 1, "排队令入队");
    assert_eq!(
        w.entity(a).unwrap().attack_destructible,
        None,
        "入队不立即生效"
    );
    // 走到首令到达 → 弹栈执行（距树 50，射程内）
    run(&mut w, 40);
    let e = w.entity(a).unwrap();
    assert_eq!(e.attack_destructible, Some(t), "首令到达后弹栈：树臂落位");
    // 出手倒树（hp 100 恰被 raw 100 一击放倒）
    let mut fell = false;
    for _ in 0..30 {
        run(&mut w, 1);
        if !w.destructible(t).unwrap().alive {
            fell = true;
            break;
        }
    }
    assert!(fell, "弹栈后出手，一击放倒");
}
