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
        ..UnitData::default()
    }
}

fn backend_fixture() -> WorldBackend {
    WorldBackend {
        world: World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        terrain: None,
        units: UnitCatalog {
            units: std::collections::BTreeMap::from([(*b"hfoo", data())]),
            ..Default::default()
        },
    }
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
    assert_eq!(e.unit_definition.unwrap().armor, 2.0);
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
