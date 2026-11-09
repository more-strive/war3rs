//! 英雄面：三围加成读数 / 回复拍 / 升级成长跟随。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::{UnitCatalog, UnitData};
use w3sim::{Arena, World};

/// 3.5 三围换算 e2e：apply_misc 五键注入 → 英雄出生后 VM 的
/// MAX_LIFE/MAX_MANA 读数含加成（unit_initial_state 同点换算）；
/// 世界侧 definition 换算由 backend 单测锁（attribute_bonuses_feed_derived_stats）
#[test]
fn attribute_bonuses_reach_vm_through_apply_misc() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertUnitState takes integer i returns unitstate
native GetUnitState takes unit u, unitstate s returns real
globals
real maxhp = 0.0
real maxmana = 0.0
endglobals
function main takes nothing returns nothing
local unit u = CreateUnit(Player(0), 'Hamg', 128.0, 128.0, 0.0)
set maxhp = GetUnitState(u, ConvertUnitState(1))
set maxmana = GetUnitState(u, ConvertUnitState(3))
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
            hero_str: 14.0,
            hero_agi: 17.0,
            hero_int: 19.0,
            ..data()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    // DotA 6.83d 覆盖层五键（75 刀语料实测）
    let misc = w3objdata::MiscData {
        str_hit_point_bonus: Some(19.0),
        int_mana_bonus: Some(13.0),
        agi_defense_base: Some(-1.0),
        agi_defense_bonus: Some(0.14),
        agi_move_bonus: Some(0.0),
        ..Default::default()
    };
    game.apply_misc(&misc);
    game.call("main").unwrap();
    let real = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Real(v)) => *v,
        g => panic!("{n} 应为实数：{g:?}"),
    };
    assert_eq!(real("maxhp"), 420.0 + 266.0, "VM MAX_LIFE 含 14×19");
    assert_eq!(real("maxmana"), 100.0 + 247.0, "VM MAX_MANA 含 19×13");
}

/// 96 刀回蓝 e2e：apply_misc 八键（DotA 语料）→ 英雄出生 → 世界回复拍
/// 逐泵累积法力（19 智 × 0.04/s = 0.038/tick），上限 max_mana 钳制；
/// 满血英雄 HP 累加器不动（回复拍跳过满值单位）
#[test]
fn mana_regen_accrues_in_world_pump() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
function main takes nothing returns nothing
call CreateUnit(Player(0), 'Hamg', 128.0, 128.0, 0.0)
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
            hero_str: 14.0,
            hero_agi: 17.0,
            hero_int: 19.0,
            ..data()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    // DotA 6.83d 覆盖层八键（75 刀语料实测；96 刀消费 int_regen）
    let misc = w3objdata::MiscData {
        str_hit_point_bonus: Some(19.0),
        int_mana_bonus: Some(13.0),
        agi_defense_base: Some(-1.0),
        agi_defense_bonus: Some(0.14),
        agi_move_bonus: Some(0.0),
        str_regen_bonus: Some(0.03),
        agi_attack_speed_bonus: Some(0.01),
        int_regen_bonus: Some(0.04),
        ..Default::default()
    };
    game.apply_misc(&misc);
    game.call("main").unwrap();

    // 出生法力 = min(80,100) + 19×13 = 327；满血（686）不动 HP 累加器
    fn hero(game: &ScriptedGame) -> w3sim::Entity {
        game.world().entities.first().expect("英雄在世").clone()
    }
    assert!((hero(&game).mana - 327.0).abs() < 1e-4, "出生法力 80+247");
    assert_eq!(hero(&game).regen_acc, 0.0, "满血单位累加器不动");

    for _ in 0..20 {
        game.step().unwrap();
    }
    // 20 tick（=1s）× 0.038 = 0.76 —— 法力同拍可见
    assert!(
        (hero(&game).mana - (327.0 + 20.0 * 19.0 * 0.04 * 0.05)).abs() < 1e-3,
        "1 秒回蓝 0.76"
    );

    for _ in 0..10_000 {
        game.step().unwrap();
    }
    assert_eq!(hero(&game).mana, 100.0 + 247.0, "max_mana 钳制");
}

/// 97 刀升级成长跟随 e2e：AddHeroXP 过一级门槛 → 两侧同步长——
/// 世界定义换装（max_hp/冷却缩放/回复重算）+ 当前值随差量平移 +
/// VM GetUnitState 读数含本级成长（升级事件 handler 前完成）
#[test]
fn hero_growth_follows_into_world_and_vm() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddHeroXP takes unit h, integer xp, boolean c returns nothing
native GetUnitState takes unit u, unitstate s returns real
native ConvertUnitState takes integer i returns unitstate
globals
real vm_maxhp0 = 0.0
real vm_maxhp1 = 0.0
real vm_life1 = 0.0
real vm_maxmana1 = 0.0
endglobals
function main takes nothing returns nothing
local unit h = CreateUnit(Player(0), 'Hamg', 128.0, 128.0, 0.0)
set vm_maxhp0 = GetUnitState(h, ConvertUnitState(1))
call AddHeroXP(h, 100, false)
set vm_maxhp1 = GetUnitState(h, ConvertUnitState(1))
set vm_life1 = GetUnitState(h, ConvertUnitState(0))
set vm_maxmana1 = GetUnitState(h, ConvertUnitState(3))
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    // Hamg 基值 14/17/19，成长 2/1/1（门槛[2]=100 → 100 XP 恰一级 → 16/18/20）
    catalog.units.insert(
        *b"Hamg",
        UnitData {
            is_hero: true,
            hero_str: 14.0,
            hero_agi: 17.0,
            hero_int: 19.0,
            hero_str_growth: 2.0,
            hero_agi_growth: 1.0,
            hero_int_growth: 1.0,
            ..data()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    let misc = w3objdata::MiscData {
        str_hit_point_bonus: Some(19.0),
        int_mana_bonus: Some(13.0),
        agi_defense_base: Some(-1.0),
        agi_defense_bonus: Some(0.14),
        agi_move_bonus: Some(0.0),
        str_regen_bonus: Some(0.03),
        agi_attack_speed_bonus: Some(0.01),
        int_regen_bonus: Some(0.04),
        ..Default::default()
    };
    game.apply_misc(&misc);
    game.call("main").unwrap();

    let real = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Real(v)) => *v,
        g => panic!("{n} 应为实数：{g:?}"),
    };
    // 出生：420 + 14×19 = 686
    assert_eq!(real("vm_maxhp0"), 686.0, "出生 MAX_LIFE");
    // 一级成长后：420 + 16×19 = 724；当前随差量 +38（出生满血 → 仍满血）
    assert_eq!(real("vm_maxhp1"), 724.0, "16 力 × 19 + 420");
    assert_eq!(real("vm_life1"), 724.0, "满血升级仍满血");
    assert_eq!(real("vm_maxmana1"), 100.0 + 20.0 * 13.0, "20 智 × 13 + 100");

    // 世界侧：定义换装 + 当前值平移 + 冷却/回复重算（16/18/20 口径）
    fn hero(game: &ScriptedGame) -> w3sim::Entity {
        game.world().entities.first().expect("英雄在世").clone()
    }
    let e = hero(&game);
    assert_eq!(e.hp, 724, "世界当前 HP 随差量平移");
    assert_eq!(e.unit_definition.unwrap().base.max_hp, 724);
    // 1.35s ÷ (1+18×0.01) = 1.1441s → 23 tick（出生 24：攻速随成长提升）
    assert_eq!(
        e.unit_definition.unwrap().base.cooldown,
        23,
        "冷却随新敏缩放"
    );
    assert!((e.unit_definition.unwrap().hp_regen - 16.0 * 0.03 * 0.05).abs() < 1e-7);
    assert!((e.unit_definition.unwrap().mana_regen - 20.0 * 0.04 * 0.05).abs() < 1e-7);
    let mana = e.mana;
    assert!(
        (mana - (80.0 + 247.0 + 13.0)).abs() < 1e-3,
        "当前 MP +13 差量"
    );
}

/// 夜门登记 e2e（158 刀）：目录 `RegenType=Night` 单位 spawn 时登记世界
/// 侧表——昼不回复、夜回复（sim 侧判门单测另锁；此处验桥 spawn 接线）
#[test]
fn night_regen_units_register_at_spawn() {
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
    let mut d = data();
    d.hp_regen = 10.0; // 每秒率——桥量化后 0.5/tick（20 tick = +10 HP）
    d.regen_type = w3objdata::RegenType::Night;
    catalog.units.insert(*b"H000", d);
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    let uh = match game.vm().global("u") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("u 应为单位句柄：{g:?}"),
    };
    let wid = game.vm().world_id_of(uh).expect("u 已桥接世界");
    assert!(
        game.world().is_night_regen(wid),
        "RegenType=Night 单位 spawn 即登记夜门侧表"
    );
    // 昼：HP 不动；夜：HP 回复
    {
        let mut w = game.world();
        w.set_time_of_day(8.0);
        // World::entity_mut 是 crate 内面——这里直改实体表（测试手术刀）
        if let Some(e) = w.entities.iter_mut().find(|e| e.id == wid) {
            e.hp = 100;
        }
    }
    for _ in 0..20 {
        game.step().unwrap();
    }
    assert_eq!(game.world().entity(wid).unwrap().hp, 100, "昼：不回 HP");
    {
        let mut w = game.world();
        w.set_time_of_day(19.0);
    }
    for _ in 0..20 {
        game.step().unwrap();
    }
    assert!(
        game.world().entity(wid).unwrap().hp > 100,
        "夜：回复生效（{}）",
        game.world().entity(wid).unwrap().hp
    );
}

/// 333 余量·属性页数据半边 e2e：hero_panels 携带战斗属性四件——
/// 伤害骰面区间/护甲/移速取世界定义活值（definition 换单点真值，与
/// 战斗数学同源），等级走 VM `GetHeroLevel` 读面（AddHeroXP 后跟随）
#[test]
fn hero_panels_carry_combat_stats_and_level() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddHeroXP takes unit u, integer xp returns nothing
globals
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    call AddHeroXP(u, 200)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"H000",
        UnitData {
            is_hero: true,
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

    let rows = game.hero_panels();
    assert_eq!(rows.len(), 1, "玩家 0 一行");
    let r = &rows[0];
    // data()：damage_base 12 + 骰 1×2 面 → (13, 14)（dice_range 同式）
    assert_eq!(r.damage, Some((13, 14)), "伤害骰面区间=定义活值");
    assert_eq!(r.armor, Some(2.0), "护甲=data().armor");
    // data().move_speed 270：定义 ÷ TICK_SECONDS 回 ms 口径
    assert_eq!(r.move_speed, Some(270), "移速 ms 口径回环");
    // 默认门槛表 200 → 2 级（GetHeroLevel 读面经 native 单源）
    assert_eq!(r.level, 2, "AddHeroXP 200 → 等级 2");
}
