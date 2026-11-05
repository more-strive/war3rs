//! 组装面：出生状态先于 region 回调 / 世界读面与泵交替借用。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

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
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"hfoo", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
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

/// ADR-0010 D 世界读面：两拍之间 `world()` 读到泵后最新状态（实体全集），
/// 且 `step` 与读面交替无借用冲突（借用即时释放的纪律锁）
#[test]
fn scripted_world_read_face_sees_post_pump_state() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
globals
unit u
unit v
endglobals
function main takes nothing returns nothing
set u = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
set v = CreateUnit(Player(5), 'hfoo', 200.0, 128.0, 0.0)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"hfoo", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    {
        let w = game.world();
        assert_eq!(w.entities.len(), 2, "读面见泵后实体全集");
        assert!(w.entities.iter().all(|e| e.x >= 128.0), "读面见实体位置");
    } // 借用释放
    game.step().unwrap();
    {
        let w = game.world();
        assert_eq!(w.entities.len(), 2, "step 后读面仍可借用（纪律锁）");
        assert!(w.tick > 0, "读面见泵推进的 tick");
    }
}

/// fade 真值刀：InvisSpeed 经 apply_misc 量化注入重隐等待——覆盖值换装、
/// 缺席走世界内建默认（底表 0.4s = 8 tick）
#[test]
fn invis_speed_quantizes_into_recloak_ticks() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
globals
unit u = null
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"H000", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    {
        let w = game.world();
        assert_eq!(w.recloak_ticks(), 8, "默认 = 底表 InvisSpeed 0.4s = 8 tick");
    }
    // 覆盖值：1.0s → 20 tick（量化下限 1 防零值图）
    let misc = w3objdata::MiscData {
        invis_speed: Some(1.0),
        ..Default::default()
    };
    game.apply_misc(&misc);
    assert_eq!(
        game.world().recloak_ticks(),
        20,
        "InvisSpeed 1.0s → 20 tick"
    );
    let misc = w3objdata::MiscData {
        invis_speed: Some(0.0),
        ..Default::default()
    };
    game.apply_misc(&misc);
    assert_eq!(game.world().recloak_ticks(), 1, "零值钳 1 tick");
}
