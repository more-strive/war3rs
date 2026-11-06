//! 名字族（183 刀）：对象目录侧表 → VM native 全链。
//!
//! 桥在 `with_unit_data*` 里把 `UnitCatalog::{names, proper_names}` 快照给
//! VM（`set_unit_names`），三个 native 由此答真名——本文件证明的是**接线**，
//! 真值语料（含 DotA 保护图隐藏字符串段的级联覆盖）由 w3objdata 的
//! `tests/unit_names.rs` 锁。

use crate::backend::tests::data;
use crate::ScriptedGame;
use std::collections::BTreeMap;
use w3jassvm::{Interp, Value};
use w3objdata::{UnitCatalog, UnitData};
use w3sim::{Arena, World};

const SRC: &str = r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
constant native GetUnitName takes unit u returns string
constant native GetObjectName takes integer objectId returns string
native GetHeroProperName takes unit u returns string
globals
unit a = null
unit b = null
string unit_name = ""
string obj_name = ""
string proper1 = ""
string proper2 = ""
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'Hblm', 0.0, 0.0, 0.0)
    set unit_name = GetUnitName(a)
    set obj_name = GetObjectName('Hblm')
    set proper1 = GetHeroProperName(a)
    set b = CreateUnit(Player(0), 'Hblm', 10.0, 0.0, 0.0)
    set proper2 = GetHeroProperName(b)
endfunction
"#;

fn game_with(catalog: UnitCatalog) -> ScriptedGame<'static> {
    let program = w3jass::parse(SRC).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
}

fn named_catalog() -> UnitCatalog {
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"Hblm",
        UnitData {
            is_hero: true,
            ..data()
        },
    );
    catalog.names.insert(*b"Hblm", "Keeper of the Light".into());
    catalog
        .proper_names
        .insert(*b"Hblm", vec!["Ezalor".into(), "Gandalf".into()]);
    catalog
}

/// 目录名字经桥进 VM：两个查询臂同源，名册按创建序轮取
#[test]
fn catalog_names_reach_vm_natives() {
    let mut game = game_with(named_catalog());
    game.call("main").unwrap();
    let s = |n: &str| match game.vm().global(n) {
        Some(Value::Str(v)) => v.to_string(),
        o => panic!("{n} 应为字符串，实际 {o:?}"),
    };
    assert_eq!(s("unit_name"), "Keeper of the Light", "GetUnitName");
    assert_eq!(s("obj_name"), "Keeper of the Light", "GetObjectName 同源");
    assert_eq!(s("proper1"), "Ezalor", "首只取名册首名");
    assert_eq!(s("proper2"), "Gandalf", "同类型第二只取第二名");
}

/// 无目录（空侧表）：三臂答空串——与接线前的零值桩同行为，
/// 「没装目录」不得让脚本看见差集
#[test]
fn empty_catalog_answers_empty_names() {
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"Hblm",
        UnitData {
            is_hero: true,
            ..data()
        },
    );
    let mut game = game_with(catalog);
    game.call("main").unwrap();
    for name in ["unit_name", "obj_name", "proper1", "proper2"] {
        assert_eq!(
            game.vm().global(name),
            Some(&Value::Str("".into())),
            "{name} 无目录应答空串"
        );
    }
}

/// 侧表与数值解耦（Copy 纪律）：只给名字不给数值，名字照样答得出
/// ——名字表缺席不阻止数值面，反之亦然
#[test]
fn names_do_not_depend_on_numeric_catalog() {
    let mut catalog = UnitCatalog::default();
    catalog.names.insert(*b"Hblm", "Lonely Name".into());
    catalog.proper_names = BTreeMap::new();
    let mut game = game_with(catalog);
    game.call("main").unwrap();
    assert_eq!(
        game.vm().global("unit_name"),
        Some(&Value::Str("Lonely Name".into())),
        "无 UnitData 行也答名字"
    );
    assert_eq!(
        game.vm().global("proper1"),
        Some(&Value::Str("".into())),
        "无名册 → 空串（不是 panic）"
    );
}
