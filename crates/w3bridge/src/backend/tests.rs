//! backend 域测试：数值接线/攻击时序/指令族/死亡回报与观测口径。
//! fixtures（`data`/`backend_with_unit`/`weak_data`）供兄弟测试域共用
//! （xp/terrain_tests、game::tests）。

use super::xp::DEFAULT_XP_RANGE;
use super::*;
use w3objdata::{ArmorKind, UnitData};
use w3sim::{Arena, ArmorType, AttackType, Order, SimEvent};

pub(crate) fn data() -> UnitData {
    UnitData {
        max_life: 420.0,
        max_mana: 100.0,
        initial_mana: 80.0,
        move_speed: 270.0,
        armor: 2.0,
        damage_base: 12.0,
        damage_dice: 1.0,
        damage_sides: 2.0,
        attack_range: 90.0,
        attack_interval: 1.35,
        day_vision: 1400.0,
        night_vision: 800.0,
        // Light 甲（Normal×Light=1.0）：减免只走护甲值公式，不混入类型表
        armor_type: ArmorKind::Light,
        ..UnitData::default()
    }
}

pub(crate) fn backend_with_unit(key: &[u8; 4], data: UnitData) -> WorldBackend {
    WorldBackend {
        world: std::sync::Arc::new(std::sync::Mutex::new(World::empty(Arena::from_cells(
            64,
            64,
            vec![1; 64 * 64],
        )))),
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: None,
        pathable_edits: std::collections::HashMap::new(),
        hero_ai: false,
        hero_of: std::collections::HashMap::new(),
        terrain: None,
        units: UnitCatalog {
            units: std::collections::BTreeMap::from([(*key, data)]),
            ..Default::default()
        },
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
        attr_bonuses: w3jassvm::AttributeBonusesWire::default(),
        step_events: Vec::new(),
    }
}

pub(crate) fn backend_fixture() -> WorldBackend {
    backend_with_unit(b"hfoo", data())
}

pub(crate) fn weak_data() -> UnitData {
    let mut d = data();
    d.max_life = 10.0; // 首击必杀（fixture 伤害 ~13）
    d
}

fn two_unit_backend() -> WorldBackend {
    let mut b = backend_with_unit(b"hfoo", data());
    b.units.units.insert(*b"hpea", weak_data());
    b
}

#[test]
fn object_values_drive_world_movement_attacks_and_initial_state() {
    let mut backend = backend_fixture();
    let rawcode = i32::from_be_bytes(*b"hfoo");
    let unit = backend.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    let target = backend.spawn_unit(5, rawcode, 160.0, 128.0, 0.0);
    let e = backend.world().entity(unit).unwrap().clone();
    assert_eq!(e.hp, 420);
    assert_eq!(e.definition().speed, 13.5, "270 u/s → 13.5 u/tick");
    assert_eq!(e.definition().cooldown, 27, "1.35s → 27 tick");
    let def = e.unit_definition.unwrap();
    assert_eq!(def.armor, 2.0);
    assert_eq!((def.damage_dice, def.damage_sides), (1, 2), "1d2 骰入定义");
    assert_eq!(def.attack_type, AttackType::Normal);
    assert_eq!(def.armor_type, ArmorType::Light, "fixture 覆盖");
    assert_eq!(
        backend.unit_initial_state(rawcode).unwrap().initial_mana,
        80.0
    );

    backend
        .world_mut()
        .apply(Order::Move {
            unit,
            x: 512.0,
            y: 128.0,
        })
        .unwrap();
    backend.advance();
    assert_eq!(backend.world().entity(unit).unwrap().x, 141.5);
    backend
        .world_mut()
        .apply(Order::Attack { unit, target })
        .unwrap();
    // 掷骰 + 减免的确定性落点：默认种子首掷 die(2)=2 → raw=14；
    // 14 × 1.0(Normal×Light) × (1-0.12/1.12) 在 f32 位级恰为 12.5 → half-up 13
    assert_eq!(
        backend.world_mut().step(),
        vec![SimEvent::Damage {
            source: unit,
            target,
            amount: 13
        }]
    );
    assert_eq!(backend.world().entity(target).unwrap().hp, 407);
    for _ in 0..26 {
        assert!(backend.world_mut().step().is_empty());
    }
    assert_eq!(backend.world_mut().step().len(), 1, "第 27 tick 再攻击");

    let mut changed = backend_fixture();
    let other = changed.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    let mut same = backend_fixture();
    same.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    assert_eq!(changed.world().hash(), same.world().hash());
    changed.world_mut().entities[0]
        .unit_definition
        .as_mut()
        .unwrap()
        .armor = 3.0;
    assert_eq!(changed.world().entity(other).unwrap().hp, 420);
    assert_ne!(
        changed.world().hash(),
        same.world().hash(),
        "未掉血前定义变化即进哈希"
    );
}

/// 战斗 v1 时序接线：攻击点 µs→tick 量化（ADR-0005 纪律）+ 远程弹道常量。
/// 近战 0.5s 前置 → 第 11 tick 落伤；远程 0.17s → ceil(3.4)=4 tick 前置 +
/// 40 距离 / 50 每 tick → 第 6 tick 落伤（tick5 发射、tick6 到达）
#[test]
fn attack_timing_drives_windup_and_projectile() {
    let mut backend = backend_with_unit(
        b"hfoo",
        UnitData {
            attack_point: 0.5,
            ..data()
        },
    );
    let rawcode = i32::from_be_bytes(*b"hfoo");
    let unit = backend.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    let target = backend.spawn_unit(5, rawcode, 168.0, 128.0, 0.0);
    let p = backend.world().entity(unit).unwrap().profile;
    assert_eq!(p.attack_point, 10, "0.5s → 10 tick");
    assert!(p.projectile.is_none(), "weapTp1=normal 近战即时");

    backend
        .world_mut()
        .apply(Order::Attack { unit, target })
        .unwrap();
    for i in 1..=10 {
        assert!(
            backend.world_mut().step().is_empty(),
            "前置期第 {i} tick 不得有事件"
        );
    }
    assert_eq!(
        backend.world_mut().step(),
        vec![SimEvent::Damage {
            source: unit,
            target,
            amount: 13
        }],
        "第 11 tick 出手落伤"
    );

    let mut backend = backend_with_unit(
        b"hrif",
        UnitData {
            attack_point: 0.17,
            attack_range: 400.0,
            is_ranged: true,
            ..data()
        },
    );
    let rifle = backend.spawn_unit(0, i32::from_be_bytes(*b"hrif"), 128.0, 128.0, 0.0);
    let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hrif"), 168.0, 128.0, 0.0);
    let p = backend.world().entity(rifle).unwrap().profile;
    assert_eq!(p.attack_point, 4, "0.17s → ceil(3.4) = 4 tick");
    assert_eq!(
        p.projectile,
        Some(PROJECTILE_SPEED_PER_TICK),
        "远程常量弹道"
    );
    backend
        .world_mut()
        .apply(Order::Attack {
            unit: rifle,
            target: victim,
        })
        .unwrap();
    for i in 1..=5 {
        assert!(
            backend.world_mut().step().is_empty(),
            "前置+飞行第 {i} tick 不得有事件"
        );
    }
    assert_eq!(
        backend.world_mut().step(),
        vec![SimEvent::Damage {
            source: rifle,
            target: victim,
            amount: 13
        }],
        "第 6 tick：windup 4（tick5 发射）+ 飞行 1（tick6 到达）"
    );
    assert!(backend.world().projectiles.is_empty(), "弹道已结算");
}

/// 命令族 2.3（方法 → 世界）：四 order 方法的世界侧落点——显式攻击落
/// e.attack、attack-move 挂 goal+姿态、显式指令清姿态、stop 全清
#[test]
fn order_methods_drive_world_state() {
    let mut backend = backend_fixture();
    let rawcode = i32::from_be_bytes(*b"hfoo");
    let a = backend.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    let b = backend.spawn_unit(5, rawcode, 160.0, 128.0, 0.0);

    assert!(backend.order_attack(a, b));
    let e = backend.world().entity(a).unwrap().clone();
    assert_eq!(e.attack, Some(b), "显式攻击落 e.attack");
    assert!(!e.auto_acquire && e.goal.is_none());

    assert!(backend.order_attack_move(a, 400.0, 128.0));
    let e = backend.world().entity(a).unwrap().clone();
    assert_eq!(e.goal, Some((400.0, 128.0)), "attack-move 保留行军目标");
    assert!(e.auto_acquire, "attack-move 开姿态");
    assert_eq!(e.attack, None, "新指令清旧攻击目标");

    assert!(backend.order_move(a, 300.0, 128.0));
    assert!(
        !backend.world().entity(a).unwrap().auto_acquire,
        "显式 move 清姿态"
    );

    assert!(backend.order_attack_move(a, 400.0, 128.0));
    assert!(backend.order_stop(a));
    let e = backend.world().entity(a).unwrap().clone();
    assert!(
        e.goal.is_none() && e.attack.is_none() && !e.auto_acquire,
        "stop 全清"
    );

    // 防御面：不存在的世界 id / 越界点 → false（war3 同构）
    assert!(!backend.order_attack_move(9_999, 0.0, 0.0));
    assert!(!backend.order_move(a, -50.0, 8_000.0), "越界点");
}

/// 世界击杀经 advance_with_deaths 回报（victim/killer 世界 id 正确），
/// Damage/Died 计数口径与 advance 相同
#[test]
fn advance_with_deaths_reports_world_kill_with_killer() {
    let mut backend = two_unit_backend();
    let attacker = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
    backend
        .world_mut()
        .apply(Order::Attack {
            unit: attacker,
            target: victim,
        })
        .unwrap();
    let mut found = None;
    for _ in 0..400 {
        let deaths = backend.advance_with_deaths();
        if !deaths.is_empty() {
            found = Some(deaths);
            break;
        }
    }
    assert_eq!(
        found.expect("400 步内应完成一杀"),
        vec![WorldDeath {
            victim,
            killer: Some(attacker),
            grants: Vec::new()
        }]
    );
    assert!(backend.combat_events_total() >= 2, "Damage + Died 都进计数");
}

/// despawn_unit：世界实体移除、幂等如实 false、开拔观测不再计入
/// （spawns 出生点记账随移除清位）
#[test]
fn despawn_unit_removes_entity_and_displaced_accounting() {
    let mut backend = backend_fixture();
    let id = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    backend
        .world_mut()
        .apply(Order::Move {
            unit: id,
            x: 512.0,
            y: 128.0,
        })
        .unwrap();
    for _ in 0..12 {
        backend.advance();
    }
    assert_eq!(backend.units_displaced_total(), 1, "12 泵 13.5/tick 已开拔");
    assert!(backend.despawn_unit(id));
    assert!(backend.world().entity(id).is_none(), "世界实体应移除");
    assert!(!backend.despawn_unit(id), "重复移除如实 false");
    assert_eq!(
        backend.units_displaced_total(),
        0,
        "移除单位不再计入开拔观测"
    );
}

// ---------------------------------------------------------------------------
// 3.5 三围换算（消费半边）：派生数值 = 平衡表基值 + 三围 × misc 加成键
// ---------------------------------------------------------------------------

/// Hamg 口径（str14/agi17/int19 × DotA 五键 19/13/-1.0/0.14/0）：
/// max_hp = 420+266（14×19）、max_mana = 100+247（19×13）、
/// armor = 2.0+1.38（-1.0+17×0.14）、initial_mana 随上限同步；
/// 非英雄（含 AgiDefenseBase）零加成
#[test]
fn attribute_bonuses_feed_derived_stats() {
    use crate::definition::definition;
    use w3jassvm::AttributeBonusesWire;
    use w3objdata::UnitData;
    let bonuses = AttributeBonusesWire {
        str_hit_point: 19.0,
        int_mana: 13.0,
        agi_defense_base: -1.0,
        agi_defense_bonus: 0.14,
        agi_move: 0.0,
    };
    let hero = UnitData {
        is_hero: true,
        hero_str: 14.0,
        hero_agi: 17.0,
        hero_int: 19.0,
        ..data()
    };
    let d = definition(i32::from_be_bytes(*b"Hamg"), &hero, &bonuses);
    assert_eq!(d.base.max_hp, 420 + 266, "14 力量 × 19");
    assert_eq!(d.max_mana, 100.0 + 247.0, "19 智力 × 13");
    assert!((d.armor - (2.0 + 1.38)).abs() < 1e-6, "-1.0 + 17×0.14");
    assert_eq!(d.initial_mana, 80.0 + 247.0, "出生法力随上限同步");

    // 非英雄：全零加成（AgiDefenseBase 也不施加）
    let mort = UnitData {
        is_hero: false,
        ..data()
    };
    let d2 = definition(0, &mort, &bonuses);
    assert_eq!(d2.base.max_hp, 420);
    assert!((d2.armor - 2.0).abs() < 1e-6);
    assert_eq!(d2.max_mana, 100.0);
}
