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

/// 武器三态经真目录管线进 VM（172 刀桥侧收口——组装行随 170 编译强制
/// 落库，本件补 e2e）：UnitData.attacks_melee/attacks_ranged →
/// UnitClassification → IsUnitType 码 7/8 谓词；无武器（hwtw 形状）双 false
#[test]
fn weapon_tri_state_reaches_attacker_predicates() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertUnitType takes integer i returns unittype
native IsUnitType takes unit u, unittype t returns boolean
globals
unittype melee = ConvertUnitType(7)
unittype ranged = ConvertUnitType(8)
boolean foo_melee = false
boolean foo_ranged = true
boolean rif_melee = true
boolean rif_ranged = false
boolean twr_melee = true
boolean twr_ranged = true
endglobals
function main takes nothing returns nothing
    set foo_melee = IsUnitType(CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0), melee)
    set foo_ranged = IsUnitType(CreateUnit(Player(0), 'hfoo', 1.0, 0.0, 0.0), ranged)
    set rif_melee = IsUnitType(CreateUnit(Player(0), 'hrif', 2.0, 0.0, 0.0), melee)
    set rif_ranged = IsUnitType(CreateUnit(Player(0), 'hrif', 2.0, 1.0, 0.0), ranged)
    set twr_melee = IsUnitType(CreateUnit(Player(1), 'hwtw', 3.0, 0.0, 0.0), melee)
    set twr_ranged = IsUnitType(CreateUnit(Player(1), 'hwtw', 3.0, 1.0, 0.0), ranged)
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
        *b"hfoo",
        UnitData {
            attacks_melee: true,
            moves_ground: true,
            ..data()
        },
    );
    catalog.units.insert(
        *b"hrif",
        UnitData {
            attacks_ranged: true,
            moves_ground: true,
            ..data()
        },
    );
    catalog.units.insert(*b"hwtw", data()); // 无武器：双 false
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    for (name, expected) in [
        ("foo_melee", true),
        ("foo_ranged", false),
        ("rif_melee", false),
        ("rif_ranged", true),
        ("twr_melee", false),
        ("twr_ranged", false),
    ] {
        assert_eq!(
            game.vm().global(name),
            Some(&w3jassvm::Value::Bool(expected)),
            "{name}"
        );
    }
}

/// 武器三态 e2e（172 刀 catalog 半边收口——桥组装 2 行随 170 刀落库，
/// 此为全链证）：ua1w → `attacks_melee/attacks_ranged` → UnitClassification
/// → IsUnitType 码 7/8（MELEE/RANGED_ATTACKER）。无武器双 false
/// （真图 e00E 哑兵同语义；语料分布 249/298/289 零双 true 由
/// objdata unit_data 语料锁负责，此处只证链路）
#[test]
fn weapon_tristate_reaches_melee_ranged_predicates() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertUnitType takes integer i returns unittype
native IsUnitType takes unit u, unittype t returns boolean
globals
unittype melee = ConvertUnitType(7)
unittype ranged = ConvertUnitType(8)
boolean footman_is_melee = false
boolean footman_is_ranged = true
boolean archer_is_melee = true
boolean archer_is_ranged = false
boolean dummy_is_melee = true
boolean dummy_is_ranged = true
endglobals
function main takes nothing returns nothing
    set footman_is_melee = IsUnitType(CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0), melee)
    set footman_is_ranged = IsUnitType(CreateUnit(Player(0), 'hfoo', 1.0, 0.0, 0.0), ranged)
    set archer_is_melee = IsUnitType(CreateUnit(Player(0), 'harc', 2.0, 0.0, 0.0), melee)
    set archer_is_ranged = IsUnitType(CreateUnit(Player(0), 'harc', 3.0, 0.0, 0.0), ranged)
    set dummy_is_melee = IsUnitType(CreateUnit(Player(0), 'e00E', 4.0, 0.0, 0.0), melee)
    set dummy_is_ranged = IsUnitType(CreateUnit(Player(0), 'e00E', 5.0, 0.0, 0.0), ranged)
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
        *b"hfoo",
        UnitData {
            attacks_melee: true,
            ..data()
        },
    );
    catalog.units.insert(
        *b"harc",
        UnitData {
            attacks_ranged: true,
            ..data()
        },
    );
    catalog.units.insert(*b"e00E", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    for (name, expected) in [
        ("footman_is_melee", true),
        ("footman_is_ranged", false),
        ("archer_is_melee", false),
        ("archer_is_ranged", true),
        ("dummy_is_melee", false),
        ("dummy_is_ranged", false),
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

/// 暴击装配 e2e（本刀，136 刀数据面消费）：with_abilities 的暴击族指纹门
/// 命中（A0BF 形：DataA 概率 × DataB 乘数纯被动面板）→ backend 查表；
/// abilList 挂载的单位 `Def.crit` 即真，未挂单位 None。掷骰/乘伤行为面
/// 由 w3sim combat 域三件锁（纯函数/100% 档/双跑）
#[test]
fn crit_profile_rides_abil_list_into_def() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
globals
unit wolf
unit plain
endglobals
function main takes nothing returns nothing
    set wolf = CreateUnit(Player(0), 'owar', 128.0, 128.0, 0.0)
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
    catalog.units.insert(*b"owar", data());
    catalog.units.insert(*b"hfoo", data());
    catalog.abilities.insert(*b"owar", vec![*b"A0BF"]);
    let mut abils = w3objdata::AbilityCatalog::default();
    // A0BF 形（图内影子行语料锚缩比）：指纹门四臂全过
    abils.abilities.insert(
        *b"A0BF",
        w3objdata::AbilityData {
            levels: 1,
            move_factors: [Some(0.25), None, None, None],
            attack_factors: [Some(2.0), None, None, None],
            ..Default::default()
        },
    );
    // 指纹门外（带耗魔）——同挂不装配（门的双保险）
    abils.abilities.insert(
        *b"A0BG",
        w3objdata::AbilityData {
            levels: 1,
            mana_costs: [Some(5.0), None, None, None],
            move_factors: [Some(0.25), None, None, None],
            attack_factors: [Some(2.0), None, None, None],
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
    let by_x = |game: &ScriptedGame<'_>, x: f32| {
        game.world()
            .entities
            .iter()
            .find(|e| (e.x - x).abs() < 1.0)
            .cloned()
            .expect("按出生 x 定位")
    };
    assert_eq!(
        by_x(&game, 128.0).definition().crit,
        Some(w3sim::CritProfile {
            chance: 0.25,
            multiplier: 2.0
        }),
        "abilList 挂 A0BF（指纹门内）→ Def.crit"
    );
    assert_eq!(by_x(&game, 256.0).definition().crit, None, "未挂单位无暴击");
}

/// 学习型被动·暴击册同步（本刀）：`UnitAddAbility`/`SetUnitAbilityLevel`/
/// `UnitRemoveAbility` 的世界侧换装——学习占槽（逐级取值）、升级取对应
/// 级槽、遗忘回出生源（abilList 先天被动不随册移除消失——引擎口径）
#[test]
fn learned_crit_swaps_world_profile() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
native UnitRemoveAbility takes unit u, integer a returns boolean
native SetUnitAbilityLevel takes unit u, integer a, integer l returns integer
globals
unit u
unit w
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    set w = CreateUnit(Player(0), 'owar', 256.0, 128.0, 0.0)
endfunction
function learn takes nothing returns nothing
    call UnitAddAbility(u, 'A0BF')
endfunction
function uplevel takes nothing returns nothing
    call SetUnitAbilityLevel(u, 'A0BF', 3)
endfunction
function forget takes nothing returns nothing
    call UnitRemoveAbility(u, 'A0BF')
endfunction
function forget_born takes nothing returns nothing
    call UnitRemoveAbility(w, 'A0BF')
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
    catalog.units.insert(*b"owar", data());
    catalog.abilities.insert(*b"owar", vec![*b"A0BF"]);
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"A0BF",
        w3objdata::AbilityData {
            levels: 3,
            move_factors: [Some(0.25), Some(0.3), Some(0.35), None],
            attack_factors: [Some(2.0), Some(4.0), Some(6.0), None],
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
    let crit_at = |game: &ScriptedGame<'_>, x: f32| {
        game.world()
            .entities
            .iter()
            .find(|e| (e.x - x).abs() < 1.0)
            .map(|e| e.definition().crit)
            .expect("按出生 x 定位")
    };
    let cp = |c: f32, m: f32| {
        Some(w3sim::CritProfile {
            chance: c,
            multiplier: m,
        })
    };
    // 出生：u 无源、w 带 abilList 源（1 级槽）
    assert_eq!(crit_at(&game, 128.0), None);
    assert_eq!(crit_at(&game, 256.0), cp(0.25, 2.0), "出生 abilList 源");
    // 学习：u 占槽取 1 级槽
    game.call("learn").unwrap();
    assert_eq!(
        crit_at(&game, 128.0),
        cp(0.25, 2.0),
        "UnitAddAbility → 换装"
    );
    // 升级：取 3 级槽
    game.call("uplevel").unwrap();
    assert_eq!(
        crit_at(&game, 128.0),
        cp(0.35, 6.0),
        "SetUnitAbilityLevel(3) → 逐级槽"
    );
    // 遗忘：学习源摘除回出生源（u 无出生 → None）
    game.call("forget").unwrap();
    assert_eq!(crit_at(&game, 128.0), None, "遗忘 → 回出生源（无 → None）");
    // 先天被动：册移除不消失（abilList 是出生面，非学习面）
    game.call("forget_born").unwrap();
    assert_eq!(
        crit_at(&game, 256.0),
        cp(0.25, 2.0),
        "先天被动不随册移除消失（出生源回退）"
    );
}
