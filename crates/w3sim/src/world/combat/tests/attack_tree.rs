//! 普攻杀树（G2 攻击目标臂——宿主入口 [`World::order_attack_destructible`]
//! 的 sim 腿全链锁）：入口闸（Kind/树存活/越界/亡单位）、与单位攻击臂的
//! 互斥、决策拍逼近 → 出手、raw 直扣结算（无单位侧事件）、弹道飞树 /
//! 树倒消散、树倒目标自动清除、哈希折叠区分两 id 空间。
//! 玩家 Order 变体 / 桥 VM 令族归第二段（占用板行记档）。

use super::*;
use crate::DestructibleSeed;

/// 种一棵树，返回世界 id（种子序 = 世界 id，G2 确定性口径）
fn seed_tree(w: &mut World, (x, y): (f32, f32), hp: i32, blocks: bool) -> u32 {
    let id = w.destructibles_len() as u32;
    w.seed_destructibles([DestructibleSeed {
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

fn run(w: &mut World, ticks: usize) -> Vec<SimEvent> {
    let mut ev = Vec::new();
    for _ in 0..ticks {
        ev.extend(w.step());
    }
    ev
}

/// 入口闸四拒：亡单位 / 越界树 / 死树 / 非 Hero|Script 的 Kind——
/// 全部答 false 且不落任何状态
#[test]
fn gate_rejects_bad_unit_dead_tree_and_melee() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let t = seed_tree(&mut w, (300.0, 256.0), 250, true);
    // 越界 id 拒
    assert!(!w.order_attack_destructible(a, 999));
    // 死树拒（先脚本杀）
    assert!(w.kill_destructible(t));
    assert!(!w.order_attack_destructible(a, t));
    assert!(w.entity(a).unwrap().attack_destructible.is_none());
    // Kind 闸：Melee 小兵拒（自动索敌不含树的引擎分工）；Ancient 拒
    w.entity_mut(a).unwrap().kind = crate::Kind::Melee;
    let t2 = seed_tree(&mut w, (350.0, 256.0), 250, false);
    assert!(!w.order_attack_destructible(a, t2));
    w.entity_mut(a).unwrap().kind = crate::Kind::Ancient;
    assert!(!w.order_attack_destructible(a, t2));
    // 亡单位拒（大伤害走 damage_unit 死亡迁移——战斗结算单源）
    w.entity_mut(a).unwrap().kind = crate::Kind::Script;
    let _ = w.damage_unit(a, a, 1.0e9);
    assert!(!w.order_attack_destructible(a, t2));
}

/// 近战全链：射程内下令 → tick1 出手 raw 直扣（无甲减免、无单位侧
/// Damage/Died 事件）→ BAT 窗内树倒 → 死亡集入册 + 目标自动清除
#[test]
fn melee_chops_tree_raw_direct_fall_and_autoclear() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let t = seed_tree(&mut w, (300.0, 256.0), 200, true); // 距 200 < range 300
    assert!(w.order_attack_destructible(a, t));
    let ev = run(&mut w, 1);
    // raw 100 直扣（200 → 100）：树不在实体表，误走单位路径则不扣血
    assert_eq!(w.destructible(t).unwrap().hp, 100);
    // 树受击不发单位侧事件（死亡增量由 server kill 台账随流，G3 下行）
    assert!(ev.is_empty(), "树受击不得产生单位事件，实测 {ev:?}");
    // 第二击倒树（hp 100 - 100 ≤ 0 → kill 单源路由）：BAT 20 窗内必落
    let mut fell_at = None;
    for k in 0..30 {
        run(&mut w, 1);
        if !w.destructible(t).unwrap().alive {
            fell_at = Some(k);
            break;
        }
    }
    assert!(fell_at.is_some(), "两击之内（BAT 20 窗）树必倒");
    let d = w.destructible(t).unwrap();
    assert_eq!(d.hp, 0, "kill 迁移置 0（damage_destructible 单源）");
    assert!(w.destruct_dead().contains(&t), "死亡集入册");
    // 树倒发生在 combat 拍，存活巡检在下一拍决策前跑——推进一拍后
    // 目标自动清除（单位 gone 分支同款）
    run(&mut w, 1);
    assert_eq!(w.entity(a).unwrap().attack_destructible, None);
}

/// 射程外下令 → ApproachTree 直线逼近（Follow 同款 v0 语义，无寻路）
/// → 进射程转 AttackTreeAt 出手 → hp 100 恰被 raw 100 一击放倒
#[test]
fn approach_then_release_at_range() {
    let mut w = combat_world();
    // 500 u/s ≈ 25 u/tick（20Hz）：400 距离 4 tick 进射程
    let a = spawn_mover(&mut w, 0, (100.0, 256.0), 500.0);
    let t = seed_tree(&mut w, (500.0, 256.0), 100, false); // 距 400 > range 300
    assert!(w.order_attack_destructible(a, t));
    run(&mut w, 1);
    assert!(w.entity(a).unwrap().x > 100.0, "射程外须先逼近");
    assert_eq!(w.destructible(t).unwrap().hp, 100, "逼近期不扣血");
    // 400 距离按实际步长（≈26.1 u/tick）四拍内进 range 300 → 下一拍出手
    run(&mut w, 3);
    let dist = 500.0 - w.entity(a).unwrap().x;
    assert!(dist < 300.0, "四拍内须进射程（实测距 {dist}）");
    run(&mut w, 1);
    assert!(
        !w.destructible(t).unwrap().alive,
        "进射程后出手，hp 100 恰被一击放倒"
    );
}

/// 远程弹道飞树：发射时快照 raw，飞行数 tick 后到达直扣；途中树倒
/// （脚本杀）→ 弹道消散无伤害
#[test]
fn ranged_projectile_flies_to_tree_and_dissipates_when_tree_falls() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged()); // 弹道 25/tick
    let t = seed_tree(&mut w, (300.0, 256.0), 250, false); // 距 200 → 飞 8 tick
    assert!(w.order_attack_destructible(a, t));
    run(&mut w, 1);
    assert_eq!(w.projectiles.len(), 1, "tick1 出手发射");
    assert_eq!(
        w.projectiles[0].target,
        TargetRef::Tree(t),
        "树目标弹道携带破坏物 id"
    );
    run(&mut w, 7); // 7 tick：在飞（175/200）
    assert_eq!(w.destructible(t).unwrap().hp, 250, "未到不扣");
    run(&mut w, 1); // 第 8 tick 到达
    assert!(w.projectiles.is_empty());
    assert_eq!(w.destructible(t).unwrap().hp, 150, "到达直扣 raw");
    // 第二发在飞途中树倒 → 消散：树倒即目标失效（与单位死亡同语义）
    run(&mut w, 19); // 冷却 20 窗内第二发出手（BAT 自出手起算）
    let flying = !w.projectiles.is_empty();
    if flying {
        assert!(w.kill_destructible(t), "外部杀树成功");
        run(&mut w, 10);
        assert!(w.projectiles.is_empty(), "树倒弹道消散");
        assert_eq!(w.destructible(t).unwrap().hp, 0);
    }
    // 树已倒的静态事实：不再有任何扣血路径复活它
    assert!(!w.destructible(t).unwrap().alive);
}

/// 互斥双向：攻单位中下令攻树 → attack 清空；攻树中下 Move/Attack 令 →
/// attack_destructible 清空（orders.rs execute 各显式令两臂同清）
#[test]
fn mutual_exclusion_with_unit_attack_and_orders() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_fighter(&mut w, 1, (200.0, 256.0), AttackProfile::default());
    let t = seed_tree(&mut w, (300.0, 256.0), 250, false);
    // 攻单位 → 转攻树：单位臂清
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    assert!(w.order_attack_destructible(a, t));
    let e = w.entity(a).unwrap();
    assert_eq!(e.attack, None, "树臂设立即清单位臂");
    assert_eq!(e.attack_destructible, Some(t));
    // 攻树 → 下单位攻击令：树臂清
    w.apply(Order::Attack { unit: a, target: b }).unwrap();
    let e = w.entity(a).unwrap();
    assert_eq!(e.attack, Some(b));
    assert_eq!(e.attack_destructible, None, "Attack 令清树臂");
    // 攻树 → Move 令：树臂清（走位打断攻树）
    assert!(w.order_attack_destructible(a, t));
    w.apply(Order::Move {
        unit: a,
        x: 400.0,
        y: 256.0,
    })
    .unwrap();
    assert_eq!(w.entity(a).unwrap().attack_destructible, None);
    // Stop 同清
    assert!(w.order_attack_destructible(a, t));
    w.apply(Order::Stop { unit: a }).unwrap();
    assert_eq!(w.entity(a).unwrap().attack_destructible, None);
}

/// 哈希折叠：windup/弹道携带 Tree 与 Unit 同 id 必须可区分（tag byte）；
/// A 树全链双跑同哈希（§5.5 确定性纪律的树侧扩展）
#[test]
fn hash_distinguishes_tree_and_unit_refs_doublerun_stable() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let base = w.hash();
    w.entity_mut(a).unwrap().windup = Some(Windup {
        target: TargetRef::Tree(7),
        remaining: 3,
    });
    let h_tree = w.hash();
    w.entity_mut(a).unwrap().windup = Some(Windup {
        target: TargetRef::Unit(7),
        remaining: 3,
    });
    let h_unit = w.hash();
    assert_ne!(h_tree, base, "树 windup 必须折叠进哈希");
    assert_ne!(h_tree, h_unit, "同 id 的 Tree/Unit 必须可区分");
    // 弹道同款
    w.entity_mut(a).unwrap().windup = None;
    let p = crate::Projectile {
        seq: 0,
        source: a,
        target: TargetRef::Tree(3),
        x: 0.0,
        y: 0.0,
        speed: 1.0,
        damage: 1,
        attack_type: AttackType::Normal,
    };
    w.projectiles.push(p);
    let hp_tree = w.hash();
    w.projectiles[0].target = TargetRef::Unit(3);
    assert_ne!(w.hash(), hp_tree, "弹道同 id 的 Tree/Unit 必须可区分");

    // 双跑同哈希：同命令流（下令攻树 + 推进 40 tick）两世界逐位一致
    fn run_case() -> (World, u64) {
        let mut w = combat_world();
        let a = spawn_fighter(&mut w, 0, (100.0, 256.0), ranged());
        let t = seed_tree(&mut w, (300.0, 256.0), 250, false);
        assert!(w.order_attack_destructible(a, t));
        for _ in 0..40 {
            w.step();
        }
        let h = w.hash();
        (w, h)
    }
    let (w1, h1) = run_case();
    let (w2, h2) = run_case();
    assert_eq!(h1, h2, "A 树全链双跑必须同哈希");
    // 终态对拍：树 hp/存活位逐位一致（树 hp 不入哈希——静态表纪律，
    // G2 死亡集折叠口径——用读面锁终态不漂移）
    for t in 0..w1.destructibles_len() as u32 {
        let (d1, d2) = (w1.destructible(t).unwrap(), w2.destructible(t).unwrap());
        assert_eq!((d1.hp, d1.alive), (d2.hp, d2.alive));
    }
}
