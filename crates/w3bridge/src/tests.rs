use super::*;
use w3sim::{Arena, Order, SimEvent};

fn data() -> UnitData {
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

fn backend_with_unit(key: &[u8; 4], data: UnitData) -> WorldBackend {
    WorldBackend {
        world: World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: None,
        pathable_edits: std::collections::HashMap::new(),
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
    }
}

fn backend_fixture() -> WorldBackend {
    backend_with_unit(b"hfoo", data())
}

#[test]
fn object_values_drive_world_movement_attacks_and_initial_state() {
    let mut backend = backend_fixture();
    let rawcode = i32::from_be_bytes(*b"hfoo");
    let unit = backend.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    let target = backend.spawn_unit(5, rawcode, 160.0, 128.0, 0.0);
    let e = backend.world.entity(unit).unwrap();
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
        .world
        .apply(Order::Move {
            unit,
            x: 512.0,
            y: 128.0,
        })
        .unwrap();
    backend.advance();
    assert_eq!(backend.world.entity(unit).unwrap().x, 141.5);
    backend.world.apply(Order::Attack { unit, target }).unwrap();
    // 掷骰 + 减免的确定性落点：默认种子首掷 die(2)=2 → raw=14；
    // 14 × 1.0(Normal×Light) × (1-0.12/1.12) 在 f32 位级恰为 12.5 → half-up 13
    assert_eq!(
        backend.world.step(),
        vec![SimEvent::Damage {
            source: unit,
            target,
            amount: 13
        }]
    );
    assert_eq!(backend.world.entity(target).unwrap().hp, 407);
    for _ in 0..26 {
        assert!(backend.world.step().is_empty());
    }
    assert_eq!(backend.world.step().len(), 1, "第 27 tick 再攻击");

    let mut changed = backend_fixture();
    let other = changed.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    let mut same = backend_fixture();
    same.spawn_unit(0, rawcode, 128.0, 128.0, 0.0);
    assert_eq!(changed.world.hash(), same.world.hash());
    changed.world.entities[0]
        .unit_definition
        .as_mut()
        .unwrap()
        .armor = 3.0;
    assert_eq!(changed.world.entity(other).unwrap().hp, 420);
    assert_ne!(
        changed.world.hash(),
        same.world.hash(),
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
    let p = backend.world.entity(unit).unwrap().profile;
    assert_eq!(p.attack_point, 10, "0.5s → 10 tick");
    assert!(p.projectile.is_none(), "weapTp1=normal 近战即时");

    backend.world.apply(Order::Attack { unit, target }).unwrap();
    for i in 1..=10 {
        assert!(
            backend.world.step().is_empty(),
            "前置期第 {i} tick 不得有事件"
        );
    }
    assert_eq!(
        backend.world.step(),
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
    let p = backend.world.entity(rifle).unwrap().profile;
    assert_eq!(p.attack_point, 4, "0.17s → ceil(3.4) = 4 tick");
    assert_eq!(
        p.projectile,
        Some(PROJECTILE_SPEED_PER_TICK),
        "远程常量弹道"
    );
    backend
        .world
        .apply(Order::Attack {
            unit: rifle,
            target: victim,
        })
        .unwrap();
    for i in 1..=5 {
        assert!(
            backend.world.step().is_empty(),
            "前置+飞行第 {i} tick 不得有事件"
        );
    }
    assert_eq!(
        backend.world.step(),
        vec![SimEvent::Damage {
            source: rifle,
            target: victim,
            amount: 13
        }],
        "第 6 tick：windup 4（tick5 发射）+ 飞行 1（tick6 到达）"
    );
    assert!(backend.world.projectiles.is_empty(), "弹道已结算");
}

#[test]
fn vm_birth_states_are_initialized_before_region_enter_callbacks() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateUnitAtLoc takes player p, integer t, location l, real f returns unit
native Location takes real x, real y returns location
native ConvertUnitState takes integer i returns unitstate
native GetUnitState takes unit u, unitstate s returns real
native CreateRegion takes nothing returns region
native Rect takes real a, real b, real c, real d returns rect
native RegionAddRect takes region r, rect q returns nothing
native CreateTrigger takes nothing returns trigger
native TriggerRegisterEnterRegion takes trigger t, region r, boolexpr f returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native GetTriggerUnit takes nothing returns unit
globals
unitstate life = ConvertUnitState(0)
unitstate maxlife = ConvertUnitState(1)
unitstate mana = ConvertUnitState(2)
unitstate maxmana = ConvertUnitState(3)
real on_enter = 0.0
real hp = 0.0
real mp = 0.0
real maxmp = 0.0
unit u = null
endglobals
function enter takes nothing returns nothing
    set on_enter = GetUnitState(GetTriggerUnit(), life)
endfunction
function main takes nothing returns nothing
    local region r = CreateRegion()
    local trigger t = CreateTrigger()
    call RegionAddRect(r, Rect(0.0, 0.0, 500.0, 500.0))
    call TriggerRegisterEnterRegion(t, r, null)
    call TriggerAddAction(t, function enter)
    set u = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    set hp = GetUnitState(u, maxlife)
    set u = CreateUnitAtLoc(Player(5), 'hfoo', Location(160.0, 128.0), 0.0)
    set mp = GetUnitState(u, mana)
    set maxmp = GetUnitState(u, maxmana)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let backend = backend_fixture();
    let mut game = ScriptedGame::with_unit_data(vm, backend.world, None, backend.units);
    game.call("main").unwrap();
    for (name, expected) in [
        ("on_enter", 420.0),
        ("hp", 420.0),
        ("mp", 80.0),
        ("maxmp", 100.0),
    ] {
        assert_eq!(
            game.vm().global(name),
            Some(&w3jassvm::Value::Real(expected)),
            "{name}"
        );
    }
    assert_eq!(game.vm().sim_bridged_units(), 2);
}

/// 分类位经真目录管线进 VM：UnitData 分类字段 → UnitInitialState →
/// IsUnitType 谓词（自造 rawcode 无目录走默认对象语义 = 全 false）
#[test]
fn catalog_classification_reaches_is_unit_type_predicates() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertUnitType takes integer i returns unittype
native IsUnitType takes unit u, unittype t returns boolean
globals
unittype hero = ConvertUnitType(0)
unittype structure = ConvertUnitType(2)
unittype mechanical = ConvertUnitType(15)
boolean mage_is_hero = false
boolean tower_is_structure = false
boolean tower_is_mech = false
boolean custom_is_hero = true
endglobals
function main takes nothing returns nothing
    set mage_is_hero = IsUnitType(CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0), hero)
    set tower_is_structure = IsUnitType(CreateUnit(Player(1), 'hhou', 1.0, 0.0, 0.0), structure)
    set tower_is_mech = IsUnitType(CreateUnit(Player(1), 'hhou', 1.0, 1.0, 0.0), mechanical)
    set custom_is_hero = IsUnitType(CreateUnit(Player(0), 'e00E', 2.0, 0.0, 0.0), hero)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"Hamg",
        UnitData {
            is_hero: true,
            moves_ground: true,
            ..data()
        },
    );
    catalog.units.insert(
        *b"hhou",
        UnitData {
            is_building: true,
            classes: w3objdata::CLASS_MECHANICAL,
            ..data()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    for (name, expected) in [
        ("mage_is_hero", true),
        ("tower_is_structure", true),
        ("tower_is_mech", true),
        ("custom_is_hero", false),
    ] {
        assert_eq!(
            game.vm().global(name),
            Some(&w3jassvm::Value::Bool(expected)),
            "{name}"
        );
    }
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
    let e = backend.world.entity(a).unwrap();
    assert_eq!(e.attack, Some(b), "显式攻击落 e.attack");
    assert!(!e.auto_acquire && e.goal.is_none());

    assert!(backend.order_attack_move(a, 400.0, 128.0));
    let e = backend.world.entity(a).unwrap();
    assert_eq!(e.goal, Some((400.0, 128.0)), "attack-move 保留行军目标");
    assert!(e.auto_acquire, "attack-move 开姿态");
    assert_eq!(e.attack, None, "新指令清旧攻击目标");

    assert!(backend.order_move(a, 300.0, 128.0));
    assert!(
        !backend.world.entity(a).unwrap().auto_acquire,
        "显式 move 清姿态"
    );

    assert!(backend.order_attack_move(a, 400.0, 128.0));
    assert!(backend.order_stop(a));
    let e = backend.world.entity(a).unwrap();
    assert!(
        e.goal.is_none() && e.attack.is_none() && !e.auto_acquire,
        "stop 全清"
    );

    // 防御面：不存在的世界 id / 越界点 → false（war3 同构）
    assert!(!backend.order_attack_move(9_999, 0.0, 0.0));
    assert!(!backend.order_move(a, -50.0, 8_000.0), "越界点");
}

/// 命令族 2.3（脚本 → native）：Issue* 四变体经 sim 域分派的布尔语义——
/// 句柄映射、指令串路由（attack/smart/move/stop）、未识指令与 null 目标
/// 如实 false
#[test]
fn issue_natives_dispatch_through_sim_domain() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native IssueTargetOrder takes unit u, string order, widget target returns boolean
native IssuePointOrder takes unit u, string order, real x, real y returns boolean
native IssuePointOrderLoc takes unit u, string order, location l returns boolean
native IssueImmediateOrder takes unit u, string order returns boolean
native Location takes real x, real y returns location
globals
    unit a = null
    unit b = null
    boolean r_attack = true
    boolean r_point = true
    boolean r_loc = true
    boolean r_stop = true
    boolean r_patrol = true
    boolean r_null = true
    boolean r_smart = true
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    set b = CreateUnit(Player(5), 'hfoo', 160.0, 128.0, 0.0)
    set r_attack = IssueTargetOrder(a, "attack", b)
    set r_smart = IssueTargetOrder(a, "smart", b)
    set r_point = IssuePointOrder(a, "attack", 400.0, 128.0)
    set r_loc = IssuePointOrderLoc(a, "move", Location(300.0, 128.0))
    set r_stop = IssueImmediateOrder(a, "stop")
    set r_patrol = IssuePointOrder(a, "patrol", 400.0, 128.0)
    set r_null = IssueTargetOrder(a, "attack", null)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let backend = backend_fixture();
    let mut game = ScriptedGame::with_unit_data(vm, backend.world, None, backend.units);
    game.call("main").unwrap();
    for (name, expected) in [
        ("r_attack", true),
        ("r_smart", true),
        ("r_point", true),
        ("r_loc", true),
        ("r_stop", true),
        ("r_patrol", false),
        ("r_null", false),
    ] {
        assert_eq!(
            game.vm().global(name),
            Some(&w3jassvm::Value::Bool(expected)),
            "{name}"
        );
    }
    // 末指令为 stop → 世界侧全清（r_null 在 stop 后且失败，不改状态）
    assert_eq!(game.vm().sim_bridged_units(), 2);
}

// ---------------------------------------------------------------------------
// 3.5 死亡同步链：advance_with_deaths 回报（victim+killer）/ despawn_unit
// 世界侧移除与观测口径
// ---------------------------------------------------------------------------

fn weak_data() -> UnitData {
    let mut d = data();
    d.max_life = 10.0; // 首击必杀（fixture 伤害 ~13）
    d
}

fn two_unit_backend() -> WorldBackend {
    WorldBackend {
        world: World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: None,
        pathable_edits: std::collections::HashMap::new(),
        terrain: None,
        units: UnitCatalog {
            units: std::collections::BTreeMap::from([(*b"hfoo", data()), (*b"hpea", weak_data())]),
            ..Default::default()
        },
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
    }
}

/// 世界击杀经 advance_with_deaths 回报（victim/killer 世界 id 正确），
/// Damage/Died 计数口径与 advance 相同
#[test]
fn advance_with_deaths_reports_world_kill_with_killer() {
    let mut backend = two_unit_backend();
    let attacker = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
    backend
        .world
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
        .world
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
    assert!(backend.world.entity(id).is_none(), "世界实体应移除");
    assert!(!backend.despawn_unit(id), "重复移除如实 false");
    assert_eq!(
        backend.units_displaced_total(),
        0,
        "移除单位不再计入开拔观测"
    );
}

// ---------------------------------------------------------------------------
// 3.5 提交 2：击杀 XP 分摊（melee 口径）——白盒
// ---------------------------------------------------------------------------

fn hero_data() -> UnitData {
    let mut d = data();
    d.is_hero = true;
    d.level = 1.0;
    d
}

fn hero_victim_backend() -> WorldBackend {
    let mut victim = weak_data();
    victim.level = 1.0; // 授予表行键：1 级 → 25 XP
    WorldBackend {
        world: World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: None,
        pathable_edits: std::collections::HashMap::new(),
        terrain: None,
        units: UnitCatalog {
            units: std::collections::BTreeMap::from([(*b"hfoo", hero_data()), (*b"hpea", victim)]),
            ..Default::default()
        },
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
    }
}

/// 独杀：击杀者英雄全额（1 级受害者 25 XP）；英雄性/等级经出生信息表
#[test]
fn xp_grants_full_award_to_solo_hero_killer() {
    let mut backend = hero_victim_backend();
    let hero = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
    backend
        .world
        .apply(Order::Attack {
            unit: hero,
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
    let deaths = found.expect("400 步内应完成一杀");
    assert_eq!(deaths.len(), 1);
    assert_eq!(deaths[0].grants, vec![(hero, 25)], "独杀全额 25");
}

/// 双英雄同圈：floor 均摊 + 余数给世界 id 序最小者（25 → 13/12）；
/// 第三家玩家英雄不沾（melee 只分给击杀者玩家）
#[test]
fn xp_grants_split_between_same_player_heroes() {
    let mut backend = hero_victim_backend();
    let killer = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    let bystander = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 144.0, 128.0, 0.0);
    let outsider = backend.spawn_unit(2, i32::from_be_bytes(*b"hfoo"), 136.0, 128.0, 0.0);
    let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
    backend
        .world
        .apply(Order::Attack {
            unit: killer,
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
    let deaths = found.expect("400 步内应完成一杀");
    // 出局者（玩家 2）不在名单；圈内 25 → killer 13（id 序最小吃余数）+ bystander 12
    assert_eq!(deaths[0].grants, vec![(killer, 13), (bystander, 12)]);
    assert!(
        !deaths[0].grants.iter().any(|(id, _)| *id == outsider),
        "他人玩家英雄不分摊"
    );
}

/// DotA 口径：HeroExpRange=0.0 → 引擎分摊惰性（XP 归脚本系统，引擎不掺和）
#[test]
fn xp_grants_inert_with_zero_range() {
    let mut backend = hero_victim_backend();
    SimBackend::set_hero_xp_range(&mut backend, 0.0);
    let hero = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
    let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
    backend
        .world
        .apply(Order::Attack {
            unit: hero,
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
    let deaths = found.expect("400 步内应完成一杀");
    assert!(deaths[0].grants.is_empty(), "圈 0 = 引擎不授予");
}

/// 3.3 施法管线 e2e：宿主驱动 → 世界五闸/施法拍 → 相位回灌 VM 触发器
/// （玩家单位级 Effect 274 读全上下文 + 单位级 Channel 289/Endcast 293
/// 计数）+ 法力世界侧同步（GetUnitState 在 handler 内读扣费后值）
#[test]
fn spell_pipeline_fires_phases_and_syncs_mana() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
native CreateTrigger takes nothing returns trigger
native ConvertPlayerUnitEvent takes integer i returns playerevent
native ConvertUnitEvent takes integer i returns unitevent
native ConvertUnitState takes integer i returns unitstate
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerevent e, boolexpr f returns event
native TriggerRegisterUnitEvent takes trigger t, unit u, unitevent e returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native GetSpellAbilityId takes nothing returns integer
native GetSpellTargetUnit takes nothing returns unit
native GetSpellTargetX takes nothing returns real
native GetUnitState takes unit u, unitstate s returns real
native GetHandleId takes handle h returns integer
globals
integer g_ability = 0
integer g_target = 0
real g_x = 0.0
real g_mana = -1.0
integer g_channel = 0
integer g_effect = 0
integer g_endcast = 0
unit u
unit v
trigger t
trigger tc
trigger te
endglobals
function effect_action takes nothing returns nothing
    set g_ability = GetSpellAbilityId()
    set g_target = GetHandleId(GetSpellTargetUnit())
    set g_x = GetSpellTargetX()
    set g_mana = GetUnitState(GetTriggerUnit(), ConvertUnitState(2))
    set g_effect = g_effect + 1
endfunction
function channel_action takes nothing returns nothing
    set g_channel = g_channel + 1
endfunction
function endcast_action takes nothing returns nothing
    set g_endcast = g_endcast + 1
endfunction
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 180.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A000')
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(0), ConvertPlayerUnitEvent(274), null)
    call TriggerAddAction(t, function effect_action)
    set tc = CreateTrigger()
    call TriggerRegisterUnitEvent(tc, u, ConvertUnitEvent(289))
    call TriggerAddAction(tc, function channel_action)
    set te = CreateTrigger()
    call TriggerRegisterUnitEvent(te, u, ConvertUnitEvent(293))
    call TriggerAddAction(te, function endcast_action)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut backend = backend_with_unit(b"H000", data());
    // 世界侧画像：即时/耗蓝 30/冷却 10 拍/射程 200（v 在 52 距离内）
    backend.world.register_spell_profile(
        i32::from_be_bytes(*b"A000"),
        1,
        w3sim::SpellProfile {
            cast_point: 0,
            mana_cost: 30.0,
            cooldown: 10,
            range: 200.0,
        },
    );
    let mut game = ScriptedGame::with_unit_data(vm, backend.world, None, backend.units);
    game.call("main").unwrap();
    let (uh, vh) = match (game.vm().global("u"), game.vm().global("v")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("u/v 应为单位句柄：{g:?}"),
    };
    // 未学技能 → false
    assert!(!game.cast_ability(uh, i32::from_be_bytes(*b"A001"), Some(vh), None));
    // 已学 + 过五闸 → true；一泵内五相位齐发（即时施法）
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A000"), Some(vh), None));
    game.step().unwrap();
    game.step().unwrap();
    let int = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g => panic!("{n} 应为整数：{g:?}"),
    };
    let real = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Real(v)) => *v,
        g => panic!("{n} 应为实数：{g:?}"),
    };
    assert_eq!(
        int("g_ability"),
        i32::from_be_bytes(*b"A000"),
        "GetSpellAbilityId"
    );
    assert_eq!(int("g_target"), vh.0 as i32, "GetSpellTargetUnit 句柄");
    assert_eq!(real("g_x"), 180.0, "GetSpellTargetX = 目标位置");
    // 夹具 initial_mana=80：扣 30 后 handler 读到 50（世界真值同步）
    assert_eq!(real("g_mana"), 50.0, "handler 内法力 = 扣费后世界值");
    assert_eq!(int("g_channel"), 1);
    assert_eq!(int("g_effect"), 1);
    assert_eq!(int("g_endcast"), 1);
    // 冷却闸：同技能立即再施 → false
    assert!(!game.cast_ability(uh, i32::from_be_bytes(*b"A000"), Some(vh), None));
}

/// 2.5 写侧地形态：SetTerrainType（单格/方刷）与 SetBlight 族（圆域/单格/
/// 矩形）写台账，读三件套先查台账再落 w3e 初值
#[test]
fn terrain_writes_override_reads_via_ledger() {
    use w3formats::w3e::{Terrain, TilePoint};
    let n = 8usize;
    let terrain = Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt", *b"Adrd"],
        cliff_tilesets: vec![],
        width: n,
        height: n,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells: vec![
            TilePoint {
                ground_height: 0,
                water_raw: 0,
                texture_flags: 0,
                variations: 0,
                layer_cliff: 0
            };
            n * n
        ],
    };
    let mut b = WorldBackend {
        world: World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        terrain: Some(terrain),
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: None,
        pathable_edits: std::collections::HashMap::new(),
        units: UnitCatalog::default(),
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
    };
    let adrt = i32::from_be_bytes(*b"Adrt");
    let adrd = i32::from_be_bytes(*b"Adrd");
    // 基线：全图 Adrt、无荒芜
    assert_eq!(b.terrain_type_at(100.0, 100.0), adrt);
    assert!(!b.point_blighted(100.0, 100.0));
    // 单格刷（area=0）：类型+变体立即可读回，邻格不动
    b.set_terrain_type(100.0, 100.0, adrd, 7, 0, 0);
    assert_eq!(b.terrain_type_at(100.0, 100.0), adrd);
    assert_eq!(b.terrain_variance_at(100.0, 100.0), 7);
    assert_eq!(b.terrain_type_at(300.0, 100.0), adrt, "area=0 不应波及邻格");
    // 方刷（area=1 → 3×3，边界行截断）：中心 (300,100)=格(2,0)，波及 (1,0)/(3,0)
    b.set_terrain_type(300.0, 100.0, adrd, 0, 1, 0);
    assert_eq!(b.terrain_type_at(130.0, 100.0), adrd, "格(1,0) 在方刷内");
    assert_eq!(b.terrain_type_at(300.0, 100.0), adrd, "格(2,0) 刷心");
    assert_eq!(b.terrain_type_at(450.0, 100.0), adrd, "格(3,0) 在方刷内");
    assert_eq!(b.terrain_type_at(550.0, 100.0), adrt, "格(4,0) 之外不动");
    // 表外 4CC 不伪造：写无效、读不漂
    b.set_terrain_type(550.0, 100.0, i32::from_be_bytes(*b"Zzzz"), 0, 0, 0);
    assert_eq!(b.terrain_type_at(550.0, 100.0), adrt, "表外 4CC 不伪造");
    // 荒芜圆域：中心覆盖、远处不动、可撤（on=false 回落初值）
    b.set_blight(500.0, 500.0, 150.0, true);
    assert!(b.point_blighted(500.0, 500.0));
    assert!(!b.point_blighted(60.0, 60.0), "圆域外不受波及");
    b.set_blight(500.0, 500.0, 150.0, false);
    assert!(!b.point_blighted(500.0, 500.0), "撤荒芜回落 w3e 初值");
    // 单格与矩形变体
    b.set_blight_cell(60.0, 60.0, true);
    assert!(b.point_blighted(60.0, 60.0));
    b.set_blight_rect(600.0, 600.0, 900.0, 700.0, true);
    assert!(b.point_blighted(650.0, 650.0), "矩形内");
    assert!(!b.point_blighted(500.0, 500.0), "矩形外");
}

/// 2.5 收官件：IsTerrainPathable/SetTerrainPathable——WALKABILITY 走 wpm
/// 口径（CANT_WALK 不可走）+ 覆盖层后写胜；非 WALKABILITY 码恒 true（v1 记档）
#[test]
fn pathable_grid_and_overlay() {
    use w3jassvm::{PathGridWire, SimBackend};
    let mut b = WorldBackend {
        world: World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        terrain: None,
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: Some(PathGridWire {
            width: 4,
            height: 4,
            cells: vec![1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1], // 格(2,0) 禁走
            left: 0.0,
            bottom: 0.0,
        }),
        pathable_edits: std::collections::HashMap::new(),
        units: UnitCatalog::default(),
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
    };
    // wpm 口径：禁走格 false、可走格 true（格 32 单位：x=80 → col 2）
    assert!(!b.terrain_pathable(80.0, 10.0, 1), "CANT_WALK 格不可走");
    assert!(b.terrain_pathable(10.0, 10.0, 1));
    // 覆盖层后写胜：禁走格被 SetTerrainPathable 打开
    b.set_terrain_pathable(80.0, 10.0, 1, true);
    assert!(b.terrain_pathable(80.0, 10.0, 1), "覆盖层打开禁走格");
    // 反向：可走格关上
    b.set_terrain_pathable(10.0, 10.0, 1, false);
    assert!(!b.terrain_pathable(10.0, 10.0, 1));
    // 非 WALKABILITY 码：恒 true 且写 no-op（v1 记档）
    assert!(b.terrain_pathable(80.0, 10.0, 2), "FLYABILITY v1 恒 true");
    b.set_terrain_pathable(10.0, 10.0, 2, false);
    assert!(b.terrain_pathable(10.0, 10.0, 2), "非 WALK 写 no-op");
    // 图外不设障
    assert!(b.terrain_pathable(9999.0, 9999.0, 1));
}
