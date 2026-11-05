//! 对象目录面：分类位进谓词 / 出生技能入册 / 哨卫真视圈。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::{UnitCatalog, UnitData};
use w3sim::{Arena, World};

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

/// 115 列 uabi 出生入册 e2e：catalog.abilities 带 hfoo 的 [Adef,Aihn] →
/// CreateUnit 后 GetUnitAbilityLevel 即答 1（15 刀册系统的出生补全）
#[test]
fn native_abilities_reach_unit_registry_at_birth() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native GetUnitAbilityLevel takes unit u, integer a returns integer
globals
integer def_lvl = -1
integer ihn_lvl = -1
integer none_lvl = -1
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    set def_lvl = GetUnitAbilityLevel(u, 'Adef')
    set ihn_lvl = GetUnitAbilityLevel(u, 'Aihn')
    set none_lvl = GetUnitAbilityLevel(u, 'Aatk')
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
    catalog.abilities.insert(*b"hfoo", vec![*b"Adef", *b"Aihn"]);
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    let int = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g => panic!("{n} 应为整数：{g:?}"),
    };
    assert_eq!(int("def_lvl"), 1, "出生自带 Adef 即在册");
    assert_eq!(int("ihn_lvl"), 1, "出生自带 Aihn 即在册");
    assert_eq!(int("none_lvl"), 0, "未带技能如实 0");
}

/// 119 列哨卫真视圈 e2e（118 考古兑现）：with_abilities 的 Adt1（Rng=1100）
/// → backend 半径；catalog.abilities 的 oeye 挂 Adt1 → spawn 后
/// Def.true_sight == 1100（view.rs 真视圈消费面现成）；无 Adt1 单位 = 0
#[test]
fn sentry_ward_true_sight_from_adt1() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
globals
unit ward
unit plain
endglobals
function main takes nothing returns nothing
    set ward = CreateUnit(Player(0), 'oeye', 128.0, 128.0, 0.0)
    set plain = CreateUnit(Player(0), 'hfoo', 256.0, 128.0, 0.0)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"oeye", data());
    catalog.units.insert(*b"hfoo", data());
    catalog.abilities.insert(*b"oeye", vec![*b"Adt1"]);
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"Adt1",
        w3objdata::AbilityData {
            levels: 1,
            cast_ranges: [Some(1100.0), None, None, None],
            ..Default::default()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_abilities(&abils);
    game.call("main").unwrap();
    fn at(game: &ScriptedGame<'_>, x: f32) -> f32 {
        game.world()
            .entities
            .iter()
            .find(|e| (e.x - x).abs() < 1.0)
            .map(|e| e.definition().true_sight)
            .expect("按出生 x 定位")
    }
    assert_eq!(
        at(&game, 128.0),
        1100.0,
        "哨卫（abilList 含 Adt1）真视圈 = Rng1"
    );
    assert_eq!(at(&game, 256.0), 0.0, "无 Adt1 单位零真视");
}
