//! backend 域测试：数值接线/攻击时序/指令族/死亡回报与观测口径。
//! fixtures（`data`/`backend_with_unit`/`weak_data`）供兄弟测试域共用
//! （xp/terrain_tests、game::tests）。

use super::xp::DEFAULT_XP_RANGE;
use super::*;
use crate::PROJECTILE_SPEED_PER_TICK;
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
        player_layout: Default::default(),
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
        destruct_templates: Default::default(),
        units: UnitCatalog {
            units: std::collections::BTreeMap::from([(*key, data)]),
            ..Default::default()
        },
        unit_abilities: std::collections::BTreeMap::new(),
        true_sight_radius: 0.0,
        crit_profiles: Default::default(),
        item_bonuses: Default::default(),
        born_crit: Default::default(),
        learned_crit: Default::default(),
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
        attr_bonuses: w3jassvm::AttributeBonusesWire::default(),
        step_events: Vec::new(),
        script_events: Vec::new(),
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
        str_regen: 0.03,
        agi_attack_speed: 0.01,
        int_regen: 0.04,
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

/// 96 刀 regen/攻速三键（Hamg × DotA 八键 0.03/0.01/0.04）：
/// - 回复速率：14×0.03、19×0.04 每秒 → ×TICK 量化为每 tick；
/// - 冷却：1.35s ÷ (1+17×0.01) = 1.1538s → 24 tick（div_ceil 半步）；
/// - 非英雄：三键全部不施加（速率 0、系数 1）
#[test]
fn regen_and_attack_speed_reach_world_definition() {
    use crate::definition::definition;
    use w3jassvm::AttributeBonusesWire;
    use w3objdata::UnitData;
    let bonuses = AttributeBonusesWire {
        str_hit_point: 19.0,
        int_mana: 13.0,
        agi_defense_base: -1.0,
        agi_defense_bonus: 0.14,
        agi_move: 0.0,
        str_regen: 0.03,
        agi_attack_speed: 0.01,
        int_regen: 0.04,
    };
    let hero = UnitData {
        is_hero: true,
        hero_str: 14.0,
        hero_agi: 17.0,
        hero_int: 19.0,
        ..data()
    };
    let d = definition(i32::from_be_bytes(*b"Hamg"), &hero, &bonuses);
    assert!(
        (d.hp_regen - 14.0 * 0.03 * 0.05).abs() < 1e-7,
        "14 力 × 0.03/s"
    );
    assert!(
        (d.mana_regen - 19.0 * 0.04 * 0.05).abs() < 1e-7,
        "19 智 × 0.04/s"
    );
    assert_eq!(
        d.base.cooldown, 24,
        "1.35s ÷ 1.17 → 23.08 tick → div_ceil 24"
    );

    // 非英雄：零回复、系数 1（1.35s → 27 tick 旧口径不变）
    let mort = UnitData {
        is_hero: false,
        ..data()
    };
    let d2 = definition(0, &mort, &bonuses);
    assert_eq!((d2.hp_regen, d2.mana_regen), (0.0, 0.0), "非英雄零回复");
    assert_eq!(d2.base.cooldown, 27, "非英雄不受攻速键");
}

/// 96 刀攻速系数也作用于攻击时序画像（原版「动画加速」口径）：
/// 攻击点 0.51s / 后摇 0.30s ÷ 1.17 → 9 / 6 tick；非英雄原值
#[test]
fn attack_speed_scales_attack_point_and_backswing() {
    let mut backend = backend_with_unit(
        b"Hamg",
        UnitData {
            is_hero: true,
            hero_agi: 17.0,
            attack_point: 0.51,
            backswing: 0.30,
            ..data()
        },
    );
    backend.attr_bonuses = w3jassvm::AttributeBonusesWire {
        agi_attack_speed: 0.01,
        ..Default::default()
    };
    let hero = backend.spawn_unit(0, i32::from_be_bytes(*b"Hamg"), 128.0, 128.0, 0.0);
    let e = backend.world().entity(hero).unwrap().clone();
    // 0.51e6/1.17 = 435897µs → div_ceil(50k) = 9；0.30e6/1.17 = 256410 → 6
    assert_eq!(e.profile.attack_point, 9, "攻击点随攻速缩放");
    assert_eq!(e.profile.backswing_ticks, 6, "后摇随攻速缩放");

    let mut plain = backend_with_unit(
        b"hfoo",
        UnitData {
            attack_point: 0.51,
            backswing: 0.30,
            ..data()
        },
    );
    plain.attr_bonuses = backend.attr_bonuses;
    let mort = plain.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    let e2 = plain.world().entity(mort).unwrap().clone();
    assert_eq!(e2.profile.attack_point, 11, "非英雄原值（0.51s → 11 tick）");
    assert_eq!(
        e2.profile.backswing_ticks, 6,
        "非英雄原值（0.30s → 6 tick）"
    );
}

/// targets 分类位地基刀：对象目录分类位随 definition 进世界（与 VM 的
/// unit_initial_state 同源），世界侧施法闸消费；无目录单位 class=None。
#[test]
fn definition_carries_unit_classification() {
    let mut d = data();
    d.is_hero = true;
    d.moves_flying = true;
    d.classes = w3objdata::CLASS_UNDEAD | w3objdata::CLASS_MECHANICAL;
    let def = crate::definition::definition(
        i32::from_be_bytes(*b"Hamg"),
        &d,
        &w3jassvm::AttributeBonusesWire::default(),
    );
    let class = def.base.class.expect("目录单位带分类位");
    assert!(class.is_hero, "sort2 英雄位");
    assert!(class.moves_flying, "movetp 飞行位");
    assert!(!class.moves_ground, "飞行不叠地面位");
    assert!(!class.is_building);
    assert_eq!(
        class.bits,
        w3objdata::CLASS_UNDEAD | w3objdata::CLASS_MECHANICAL,
        "逗号分类表位原样拷贝"
    );

    // 无目录数据：world 内建 def 的 class=None（不限制语义）
    assert!(
        w3sim::def(w3sim::Kind::Hero).class.is_none(),
        "内建定义无对象目录数据"
    );
}

/// 回复基值换真值（3.5 余量刀）：非英雄 = 基值×TICK（regenType=none
/// 清零、mana 无时段门）；英雄 =（基值 + 三围率）×TICK——96 刀公式
/// 漏了基线（0.25 + 16×0.03 的修正）。DotA 古树 3/s 的世界侧入口同式
#[test]
fn regen_base_values_flow_into_definition() {
    use crate::definition::definition;
    use w3jassvm::AttributeBonusesWire;
    let wire = AttributeBonusesWire {
        str_regen: 0.03,
        int_regen: 0.04,
        ..AttributeBonusesWire::default()
    };
    let mut d = data();
    d.hp_regen = 0.25;
    d.mana_regen = 0.01;
    let def = definition(i32::from_be_bytes(*b"hfoo"), &d, &wire);
    assert!(
        (def.hp_regen - 0.25 * crate::TICK_SECONDS).abs() < 1e-9,
        "非英雄纯基值"
    );
    assert!((def.mana_regen - 0.01 * crate::TICK_SECONDS).abs() < 1e-9);

    d.regen_type = w3objdata::RegenType::None;
    let def = definition(i32::from_be_bytes(*b"hfoo"), &d, &wire);
    assert_eq!(def.hp_regen, 0.0, "regenType=none 清零（hhou 口径）");
    assert!(
        (def.mana_regen - 0.01 * crate::TICK_SECONDS).abs() < 1e-9,
        "mana 无时段门"
    );

    d.regen_type = w3objdata::RegenType::Always;
    d.is_hero = true;
    d.hero_str = 16.0;
    d.hero_int = 20.0;
    let def = definition(i32::from_be_bytes(*b"H000"), &d, &wire);
    assert!(
        (def.hp_regen - (0.25 + 16.0 * 0.03) * crate::TICK_SECONDS).abs() < 1e-9,
        "英雄 = 基值 + 力量率"
    );
    assert!(
        (def.mana_regen - (0.01 + 20.0 * 0.04) * crate::TICK_SECONDS).abs() < 1e-9,
        "英雄 = mana 基值 + 智力率"
    );
}

/// 第一百八十六刀：`AIms` 装备加成 → 世界正向移速位。
/// 链路三段全在测：画像注入留表（只收 1 级）→ 拾取钩子求和 →
/// u/s × TICK 量化写世界；卸下整表为空即归零。
#[test]
fn item_speed_bonus_reaches_world() {
    use w3jassvm::{AbilityProfileWire, SimBackend};

    let mut b = backend_fixture();
    let id = b.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 100.0, 100.0, 0.0);
    let cc = |t: &[u8; 4]| i32::from_be_bytes(*t);
    let wire = |ability: i32, bonus: f32| AbilityProfileWire {
        ability,
        level: 1,
        cast_point: 0,
        mana_cost: 0.0,
        cooldown: 0,
        range: f32::MAX,
        targets: 0,
        area: 0.0,
        move_speed_bonus: bonus,
        item_damage_bonus: 0.0,
        item_armor_bonus: 0.0,
        item_max_hp_bonus: 0.0,
        item_max_mana_bonus: 0.0,
        item_attack_speed: 0.0,
    };
    // 靴子（+50）与一个非移速能力（0）同批注入——只有正加成入表
    b.install_ability_profiles(vec![wire(cc(b"A05U"), 50.0), wire(cc(b"A1HE"), 0.0)]);

    // 拾取：整表 [A05U, A1HE] → 只 AIms 那件计 50 u/s → 2.5/tick
    b.unit_item_abilities(id, &[cc(b"A05U"), cc(b"A1HE")]);
    let bonus = b.world.lock().unwrap().entity(id).unwrap().speed_bonus;
    assert!(
        (bonus - 2.5).abs() < 1e-6,
        "50 u/s × 0.05 s/tick = 2.5（{bonus}）"
    );

    // 两件叠加（+50 与 +55）：求和而非取最大（原版多来源加法）
    b.install_ability_profiles(vec![wire(cc(b"A1VR"), 55.0)]);
    b.unit_item_abilities(id, &[cc(b"A05U"), cc(b"A1VR")]);
    let bonus = b.world.lock().unwrap().entity(id).unwrap().speed_bonus;
    assert!(
        (bonus - 5.25).abs() < 1e-6,
        "(50+55) × 0.05 = 5.25（{bonus}）"
    );

    // 卸下：空表 = 归零（卸下即失效）
    b.unit_item_abilities(id, &[]);
    let bonus = b.world.lock().unwrap().entity(id).unwrap().speed_bonus;
    assert_eq!(bonus, 0.0, "空表归零");
}

/// 第一百八十九刀：`AIat`/`AIde`/`AIml`/`AImm` 四族 → 世界定义折入。
/// 链路：画像注入留表（只收 1 级）→ 拾取钩子求和 → `apply_equip_stat`
/// 折入定义 + 当前值随上限平移；卸下整表为空即精确回退。
/// **跨族不可混读**：同一 DataA1 列在四族语义各异（本测四条画像各装一个数）
#[test]
fn item_stat_bonuses_reach_world() {
    use w3jassvm::{AbilityProfileWire, SimBackend};

    let mut b = backend_fixture();
    let id = b.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 100.0, 100.0, 0.0);
    let cc = |t: &[u8; 4]| i32::from_be_bytes(*t);
    // 四族各一条画像（真图载体的码与值：AIt9=+9 攻、AId4=+4 甲、
    // AIlz=+50 生命、AImz=+100 魔法）
    let wire = |ability: i32, dmg: f32, armor: f32, hp: f32, mana: f32| AbilityProfileWire {
        ability,
        level: 1,
        cast_point: 0,
        mana_cost: 0.0,
        cooldown: 0,
        range: f32::MAX,
        targets: 0,
        area: 0.0,
        move_speed_bonus: 0.0,
        item_damage_bonus: dmg,
        item_armor_bonus: armor,
        item_max_hp_bonus: hp,
        item_max_mana_bonus: mana,
        item_attack_speed: 0.0,
    };
    b.install_ability_profiles(vec![
        wire(cc(b"AIt9"), 9.0, 0.0, 0.0, 0.0),
        wire(cc(b"AId4"), 0.0, 4.0, 0.0, 0.0),
        wire(cc(b"AIlz"), 0.0, 0.0, 50.0, 0.0),
        wire(cc(b"AImz"), 0.0, 0.0, 0.0, 100.0),
    ]);

    let (dmg0, dmg_max0, armor0, hp0, mana0) = {
        let w = b.world.lock().unwrap();
        let e = w.entity(id).unwrap();
        let d = e.unit_definition.expect("目录单位有定义");
        (
            d.base.damage,
            d.damage_max,
            d.armor,
            d.base.max_hp,
            d.max_mana,
        )
    };

    // 四件全戴
    b.unit_item_abilities(id, &[cc(b"AIt9"), cc(b"AId4"), cc(b"AIlz"), cc(b"AImz")]);
    {
        let w = b.world.lock().unwrap();
        let e = w.entity(id).unwrap();
        let d = e.unit_definition.expect("定义在");
        assert_eq!(d.base.damage, dmg0 + 9, "攻击力下限 +9");
        assert_eq!(d.damage_max, dmg_max0 + 9, "攻击力上限 +9（同额）");
        assert_eq!(d.armor, armor0 + 4.0, "护甲 +4");
        assert_eq!(d.base.max_hp, hp0 + 50, "生命上限 +50");
        assert_eq!(d.max_mana, mana0 + 100.0, "魔法上限 +100");
        assert_eq!(e.hp, hp0 + 50, "当前生命随上限同涨");
        assert_eq!(e.equip_stat.damage, 9, "镜像量记账");
    }

    // 卸下：精确回退到基础值
    b.unit_item_abilities(id, &[]);
    {
        let w = b.world.lock().unwrap();
        let e = w.entity(id).unwrap();
        let d = e.unit_definition.expect("定义在");
        assert_eq!(
            (
                d.base.damage,
                d.damage_max,
                d.armor,
                d.base.max_hp,
                d.max_mana
            ),
            (dmg0, dmg_max0, armor0, hp0, mana0),
            "卸下逐项回退"
        );
        assert_eq!(e.hp, hp0, "当前生命缩回");
        assert_eq!(e.equip_stat, w3sim::EquipStatBonus::default(), "镜像归零");
    }
}

/// 第一百九十二刀：`AIas` 攻速族 → 世界独立位。链路：画像注入留表（只收
/// 1 级）→ 拾取钩子求和 → `set_attack_speed_bonus`。**线性叠加**（原版
/// IAS 加法规：0.15 + 0.55 = 0.70，不是取最大）；卸下归零；越界按原版
/// 边界钳（−80%/+400%）
#[test]
fn item_attack_speed_reaches_world() {
    use w3jassvm::{AbilityProfileWire, SimBackend};

    let mut b = backend_fixture();
    let id = b.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 100.0, 100.0, 0.0);
    let cc = |t: &[u8; 4]| i32::from_be_bytes(*t);
    // 真图载体（I02P 手套 +15% / I04F 振奋 +55% / I0OO 月华 +120%）
    let wire = |ability: i32, ias: f32| AbilityProfileWire {
        ability,
        level: 1,
        cast_point: 0,
        mana_cost: 0.0,
        cooldown: 0,
        range: f32::MAX,
        targets: 0,
        area: 0.0,
        move_speed_bonus: 0.0,
        item_damage_bonus: 0.0,
        item_armor_bonus: 0.0,
        item_max_hp_bonus: 0.0,
        item_max_mana_bonus: 0.0,
        item_attack_speed: ias,
    };
    b.install_ability_profiles(vec![
        wire(cc(b"AIsx"), 0.15),
        wire(cc(b"A09L"), 0.55),
        wire(cc(b"A2FJ"), 1.2),
    ]);

    // 单件：+15%
    b.unit_item_abilities(id, &[cc(b"AIsx")]);
    let v = b
        .world
        .lock()
        .unwrap()
        .entity(id)
        .unwrap()
        .attack_speed_bonus;
    assert!((v - 0.15).abs() < 1e-6, "+15%（{v}）");

    // 两件叠加：加法（0.15 + 0.55 = 0.70），不是乘法也不是取最大
    b.unit_item_abilities(id, &[cc(b"AIsx"), cc(b"A09L")]);
    let v = b
        .world
        .lock()
        .unwrap()
        .entity(id)
        .unwrap()
        .attack_speed_bonus;
    assert!((v - 0.70).abs() < 1e-6, "0.15+0.55=0.70（{v}）");

    // 天花板：0.15+0.55+1.2+1.2+1.2 = 4.3 → 钳到 +400%（原版 IAS 上限）
    b.unit_item_abilities(
        id,
        &[
            cc(b"AIsx"),
            cc(b"A09L"),
            cc(b"A2FJ"),
            cc(b"A2FJ"),
            cc(b"A2FJ"),
        ],
    );
    let v = b
        .world
        .lock()
        .unwrap()
        .entity(id)
        .unwrap()
        .attack_speed_bonus;
    assert!((v - 4.0).abs() < 1e-6, "叠加越界钳到 +400%（{v}）");

    // 卸下：空表归零（卸下即失效）
    b.unit_item_abilities(id, &[]);
    let v = b
        .world
        .lock()
        .unwrap()
        .entity(id)
        .unwrap()
        .attack_speed_bonus;
    assert_eq!(v, 0.0, "空表归零");
}
