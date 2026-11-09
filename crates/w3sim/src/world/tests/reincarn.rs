//! AOre 重生域测试（G6 复活链 sim 腿）：死亡快照 → 台账计时 →
//! 归零复活（id 复用/满血满魔/尸位重生/挪尸钩）。真档语料锁
//! （A29M=140/A2XL=180）在 w3objdata tests/reincarn_corpus.rs——
//! 本文件锁世界行为。

use crate::world::tests::morph::def_of;

use super::run;

/// 战斗死亡 → 清理拍快照 → start → 计时归零复活：
/// id 复用（「复活 id 不变」纪律）、满血满魔、战斗态复位。
#[test]
fn reincarnation_revives_at_death_position_with_same_id() {
    let mut w = crate::World::new_single_lane_3v3();
    let victim = w
        .entities
        .iter()
        .find(|e| e.kind == crate::Kind::Hero)
        .unwrap()
        .id;
    let def = def_of(111, 500, 100.0);
    w.entity_mut(victim).unwrap().unit_definition = Some(def);
    w.entity_mut(victim).unwrap().hp = 500;
    w.entity_mut(victim).unwrap().mana = 100.0;
    w.entity_mut(victim).unwrap().attack = Some(victim); // 战斗态占位（复活应清）

    // 战斗击杀（damage_unit 同拍发 Died；清理拍在 step 尾）
    let killer = w.entities.iter().find(|e| e.id != victim).unwrap().id;
    let events = w.damage_unit(killer, victim, 9999.0);
    assert!(events
        .iter()
        .any(|e| matches!(e, crate::SimEvent::Died { .. })));
    run(&mut w, 1);
    assert!(w.entity(victim).is_none(), "死者清理拍出表");
    assert!(w.death_snapshots.contains_key(&victim), "快照一律入账");

    // 裁决正档：3 tick 后复活
    assert!(w.start_reincarnation(victim, 3));
    assert_eq!(w.reincarnation_of(victim), Some(3));
    run(&mut w, 3);
    let e = w.entity(victim).expect("3 tick 后复活（id 复用）");
    assert_eq!(e.hp, 500, "复活满血");
    assert_eq!(e.mana, 100.0, "复活满魔");
    assert!(e.attack.is_none(), "战斗态复位");
    assert!(w.reincarnation_of(victim).is_none(), "台账清空");
    assert!(w.death_snapshots.is_empty(), "快照被 start 占走");
}

/// 裁决负档：drop 后 start 拒答、死者永不复活
#[test]
fn dropped_snapshot_never_reincarnates() {
    let mut w = crate::World::new_single_lane_3v3();
    let victim = w
        .entities
        .iter()
        .find(|e| e.kind == crate::Kind::Hero)
        .unwrap()
        .id;
    let killer = w.entities.iter().find(|e| e.id != victim).unwrap().id;
    w.damage_unit(killer, victim, 9999.0);
    run(&mut w, 1);
    w.drop_death_snapshot(victim);
    assert!(!w.start_reincarnation(victim, 3), "快照已释放，拒入台账");
    run(&mut w, 10);
    assert!(w.entity(victim).is_none(), "无重生语义不复活");
}

/// 挪尸钩（DotA BRO 倒数剩 2s SetUnitPosition 同径）：
/// 台账坐标改写 → 复活落位=挪后坐标（尸位重生语义）
#[test]
fn death_position_hook_moves_revive_location() {
    let mut w = crate::World::new_single_lane_3v3();
    let victim = w
        .entities
        .iter()
        .find(|e| e.kind == crate::Kind::Hero)
        .unwrap()
        .id;
    let killer = w.entities.iter().find(|e| e.id != victim).unwrap().id;
    w.damage_unit(killer, victim, 9999.0);
    run(&mut w, 1);
    assert!(w.start_reincarnation(victim, 2));
    // 挪尸（脚本 SetUnitPosition 经 set_script_position 死者回退臂同径）
    assert!(w.set_death_position(victim, -4800.0, -4900.0));
    assert!(
        w.set_script_position(victim, -4800.0, -4900.0).is_some(),
        "脚本径同达"
    );
    run(&mut w, 2);
    let e = w.entity(victim).expect("复活");
    assert_eq!((e.x, e.y), (-4800.0, -4900.0), "复活落位=挪后尸位");
}

/// 计时拍快进中断不复活、恰点复活（台账剩余 tick 的确定性）
#[test]
fn reincarnation_waits_exact_ticks() {
    let mut w = crate::World::new_single_lane_3v3();
    let victim = w
        .entities
        .iter()
        .find(|e| e.kind == crate::Kind::Hero)
        .unwrap()
        .id;
    let killer = w.entities.iter().find(|e| e.id != victim).unwrap().id;
    w.damage_unit(killer, victim, 9999.0);
    run(&mut w, 1);
    w.start_reincarnation(victim, 5);
    run(&mut w, 4);
    assert!(w.entity(victim).is_none(), "4/5 tick 未到不复活");
    assert_eq!(w.reincarnation_of(victim), Some(1));
    run(&mut w, 1);
    assert!(w.entity(victim).is_some(), "恰 5 tick 复活");
}
