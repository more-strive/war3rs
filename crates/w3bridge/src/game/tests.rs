//! 宿主域测试：出生状态先于 region 回调 / 分类位经目录进 VM /
//! Issue* 经 sim 域分派 / 施法管线 e2e（法力同步 + 五相位）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::{UnitCatalog, UnitData};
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
    let mut world = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    // 世界侧画像：即时/耗蓝 30/冷却 10 拍/射程 200（v 在 52 距离内）
    world.register_spell_profile(
        i32::from_be_bytes(*b"A000"),
        1,
        w3sim::SpellProfile {
            cast_point: 0,
            mana_cost: 30.0,
            cooldown: 10,
            range: 200.0,
            targets: 0,
        },
    );
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"H000", data());
    let mut game = ScriptedGame::with_unit_data(vm, world, None, catalog);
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

/// 3.11c buff 效果全链 e2e：施法命中（Effect 相位）→ 世界挂 BPSE 眩晕 →
/// 桥回灌（先于 spell dispatch）→ **Effect handler 内** IsUnitType(STUNNED)
/// 即读真（同拍闭环）；过期后回假。时长用 3 tick 短值（真值 5s/3s 双轨
/// 锁在 w3sim buff 域与 objdata 语料锚，本件锁回灌链路）
#[test]
fn buff_stun_backfeed_feeds_is_unit_type_stunned() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
native CreateTrigger takes nothing returns trigger
native ConvertPlayerUnitEvent takes integer i returns playerevent
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerevent e, boolexpr f returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native GetSpellTargetUnit takes nothing returns unit
native IsUnitType takes unit u, unittype t returns boolean
native ConvertUnitType takes integer i returns unittype
globals
boolean hit_stunned = false
integer effect_count = 0
unit u
unit v
trigger t
endglobals
function effect_action takes nothing returns nothing
    set hit_stunned = IsUnitType(GetSpellTargetUnit(), ConvertUnitType(11))
    set effect_count = effect_count + 1
endfunction
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 180.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A000')
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(0), ConvertPlayerUnitEvent(274), null)
    call TriggerAddAction(t, function effect_action)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut world = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    // 即时施法 + BPSE 眩晕 3 tick（H000 是 Script 摆件 → 非英雄轨）
    world.register_spell_profile(
        i32::from_be_bytes(*b"A000"),
        1,
        w3sim::SpellProfile {
            cast_point: 0,
            mana_cost: 0.0,
            cooldown: 0,
            range: f32::MAX,
            targets: 0,
        },
    );
    world.register_buff_profile(
        i32::from_be_bytes(*b"A000"),
        1,
        vec![w3sim::BuffEffect {
            buff: i32::from_be_bytes(*b"BPSE"),
            normal_ticks: 3,
            hero_ticks: 3,
            move_factor: None,
            invis: false,
            attack_factor: None,
        }],
    );
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"H000", data());
    let mut game = ScriptedGame::with_unit_data(vm, world, None, catalog);
    game.call("main").unwrap();
    let (uh, vh) = match (game.vm().global("u"), game.vm().global("v")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("u/v 应为单位句柄：{g:?}"),
    };
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A000"), Some(vh), None));
    game.step().unwrap();
    let int = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g2 => panic!("{n} 应为整数：{g2:?}"),
    };
    let boolg = |g: &ScriptedGame<'_>, n: &str| {
        matches!(g.vm().global(n), Some(w3jassvm::Value::Bool(true)))
    };
    assert_eq!(int(&game, "effect_count"), 1, "Effect 相位触发一次");
    assert!(
        boolg(&game, "hit_stunned"),
        "同拍闭环：Effect handler 内 STUNNED 已真（回灌先于 dispatch）"
    );
    // 过期（施加后 3 tick）→ 再起一次读数：第二次施法重新施加眩晕，
    // 新触发的 handler 仍读到 true（过期后重挂 = 回灌链路双向都在工作：
    // 先过期翻假、再施加翻真——中间的翻假由 w3sim buff 域单测锁定）
    for _ in 0..4 {
        game.step().unwrap();
    }
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A000"), Some(vh), None));
    game.step().unwrap();
    assert_eq!(int(&game, "effect_count"), 2);
    assert!(
        boolg(&game, "hit_stunned"),
        "过期后再命中重新翻真（重施加 + 回灌双向闭环）"
    );
}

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

/// 减速效果码刀 e2e：with_abilities 组装（order=slow 门控系数随 buff 画像
/// 入世界）→ cast_ability 施加 → 世界减速态置位 + 移动折算；非 slow 族
/// 技能即便 DataA 有值也不携带系数（桥侧门控）
#[test]
fn slow_factor_rides_ability_catalog_into_world() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
globals
unit u
unit v
unit ally
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 256.0, 128.0, 0.0)
    set ally = CreateUnit(Player(1), 'H000', 384.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A001')
    call UnitAddAbility(u, 'A002')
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
    // A001 = slow 族（order=slow，DataA 0.5，2s 双轨）；A002 = 非 slow 族
    // （DataA 照有值——桥侧 order 门控不携带）
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"A001",
        w3objdata::AbilityData {
            levels: 1,
            order: Some("slow".to_string()),
            durations: [Some(2.0), None, None, None],
            hero_durations: [Some(2.0), None, None, None],
            buff_ids: [vec![*b"BZZZ"], vec![], vec![], vec![]],
            move_factors: [Some(0.5), None, None, None],
            attack_factors: [Some(0.25), None, None, None],
            // 112 刀：targs=enemy（真图 slow 族典型词表）——同队目标应被
            // order_cast 新闸拒绝
            targets: [
                w3objdata::Targets::from_slk("enemy"),
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        },
    );
    abils.abilities.insert(
        *b"A002",
        w3objdata::AbilityData {
            levels: 1,
            durations: [Some(2.0), None, None, None],
            hero_durations: [Some(2.0), None, None, None],
            buff_ids: [vec![*b"BYYY"], vec![], vec![], vec![]],
            move_factors: [Some(0.9), None, None, None],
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
    let (uh, vh) = match (game.vm().global("u"), game.vm().global("v")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("u/v 应为单位句柄：{g:?}"),
    };
    // slow 族命中：2s = 40 tick × 0.5 保留
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A001"), Some(vh), None));
    game.step().unwrap();
    fn hero_at(game: &ScriptedGame<'_>, x: f32) -> w3sim::Entity {
        game.world()
            .entities
            .iter()
            .find(|e| (e.x - x).abs() < 1.0)
            .cloned()
            .expect("按出生 x 定位")
    }
    assert_eq!(
        hero_at(&game, 256.0).slow,
        Some((0.5, Some(0.25), 40)),
        "order=slow 族双系数随画像入世界（2s=40 tick；DataB 攻速面同载）"
    );
    // 非 slow 族：DataA 有值也不携带（桥侧门控）
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A002"), Some(vh), None));
    game.step().unwrap();
    let e = hero_at(&game, 256.0);
    assert!(
        matches!(e.slow, Some((0.5, _, _))),
        "BYYY 挂上但减速系数不被覆盖（首段 0.5 仍在，仅时长递减）"
    );
    assert_eq!(e.buffs.len(), 2, "双 buff 在身");
    // targets=enemy（112 刀）：施同队友方应被 order_cast 闸拒（自身目标
    // 恒过是假设档——见 cast.rs 闸注释）
    let ally = match game.vm().global("ally") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("ally 应为单位句柄：{g:?}"),
    };
    assert!(
        !game.cast_ability(uh, i32::from_be_bytes(*b"A001"), Some(ally), None),
        "enemy 词表：同队目标拒"
    );
}

/// 110 刀 buff 临时隐身 e2e：with_abilities 组装（order=windwalk → invis
/// 位）→ cast_ability → 目标即时隐身；非 windwalk 族不置隐
#[test]
fn windwalk_invis_rides_ability_catalog() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
globals
unit u
unit v
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 300.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A003')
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
    let mut abils = w3objdata::AbilityCatalog::default();
    // A003 = windwalk 族（探针形：DotA 自定义码 + B0XX buff）
    abils.abilities.insert(
        *b"A003",
        w3objdata::AbilityData {
            levels: 1,
            order: Some("windwalk".to_string()),
            durations: [Some(4.0), None, None, None],
            hero_durations: [Some(4.0), None, None, None],
            buff_ids: [vec![*b"B0WK"], vec![], vec![], vec![]],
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
    let (uh, vh) = match (game.vm().global("u"), game.vm().global("v")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("u/v 应为单位句柄：{g:?}"),
    };
    fn hero_at(game: &ScriptedGame<'_>, x: f32) -> w3sim::Entity {
        game.world()
            .entities
            .iter()
            .find(|e| (e.x - x).abs() < 1.0)
            .cloned()
            .expect("按出生 x 定位")
    }
    assert!(!hero_at(&game, 300.0).invisible, "施放前可见");
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A003"), Some(vh), None));
    game.step().unwrap();
    let e = hero_at(&game, 300.0);
    assert!(e.invisible, "windwalk 命中即时隐");
    assert_eq!(
        e.invis_buffs,
        vec![i32::from_be_bytes(*b"B0WK")],
        "自定义 buff 码入侧面表（码白名单不适用判据的实证）"
    );
    // 4 秒（80 tick）后无源不复隐
    for _ in 0..81 {
        game.step().unwrap();
    }
    let e = hero_at(&game, 300.0);
    assert!(!e.invisible, "过期翻显");
    assert!(e.invis_buffs.is_empty());
}

/// 3.4 商店库存消费 e2e：with_item_catalog 带 istr（2 秒）→ 脚本
/// AddItemToStock 上架 0/3 → 桥泵补货（40 tick = 2s 首件）→ max 钳制；
/// 单位表条目泵再多也不涨（脚本自管实证）
#[test]
fn item_stock_restocks_through_bridge_pump() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native AddUnitToStock takes unit whichUnit, integer unitId, integer currentStock, integer stockMax returns nothing
globals
unit shop
endglobals
function main takes nothing returns nothing
    set shop = CreateUnit(Player(0), 'nmrk', 128.0, 128.0, 0.0)
    call AddItemToStock(shop, 'gold', 0, 2)
    call AddUnitToStock(shop, 'odef', 0, 2)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"gold",
        w3objdata::ItemData {
            stock_regen: Some(2),
            ..Default::default()
        },
    );
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"nmrk", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_item_catalog(&items);
    game.call("main").unwrap();
    let shop = match game.vm().global("shop") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("shop 应为单位句柄：{g:?}"),
    };
    let gold = i32::from_be_bytes(*b"gold");
    let odef = i32::from_be_bytes(*b"odef");
    assert_eq!(game.vm().stock_level(shop, gold), Some(0), "上架 cur=0");
    for _ in 0..39 {
        game.step().unwrap();
    }
    assert_eq!(game.vm().stock_level(shop, gold), Some(0), "39 拍未到 2s");
    game.step().unwrap();
    assert_eq!(game.vm().stock_level(shop, gold), Some(1), "第 40 拍到货");
    for _ in 0..40 {
        game.step().unwrap();
    }
    assert_eq!(game.vm().stock_level(shop, gold), Some(2), "再 2s 补满");
    for _ in 0..80 {
        game.step().unwrap();
    }
    assert_eq!(game.vm().stock_level(shop, gold), Some(2), "max=2 钳制");
    assert_eq!(game.vm().stock_level(shop, odef), Some(0), "单位表不补货");
}

/// 106 刀施法前摇 e2e：with_abilities 组装 Cast=0.5s（图内 AHbz 覆盖值）
/// → cast_ability 受令后 **10 拍前摇期内无 Effect**、第 10 拍四相位依序
/// 到（56 刀「恒 0 即时」假设档的数据兑现面）
#[test]
fn cast_point_delays_effect_phase() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
native CreateTrigger takes nothing returns trigger
native ConvertPlayerUnitEvent takes integer i returns playerevent
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerevent e, boolexpr f returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
globals
integer effect_count = 0
integer channel_count = 0
unit u
unit v
trigger t
endglobals
function on_effect takes nothing returns nothing
    set effect_count = effect_count + 1
endfunction
function on_channel takes nothing returns nothing
    set channel_count = channel_count + 1
endfunction
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 300.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A001')
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(0), ConvertPlayerUnitEvent(274), null)
    call TriggerAddAction(t, function on_effect)
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(0), ConvertPlayerUnitEvent(272), null)
    call TriggerAddAction(t, function on_channel)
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
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"A001",
        w3objdata::AbilityData {
            levels: 1,
            cast_points: [Some(0.5), None, None, None],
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
    let (uh, vh) = match (game.vm().global("u"), game.vm().global("v")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("u/v 应为单位句柄：{g:?}"),
    };
    let int = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g2 => panic!("{n} 应为整数：{g2:?}"),
    };
    assert!(game.cast_ability(uh, i32::from_be_bytes(*b"A001"), Some(vh), None));
    game.step().unwrap();
    assert_eq!(int(&game, "channel_count"), 1, "Channel 受令时即发");
    assert_eq!(int(&game, "effect_count"), 0, "前摇第 1 拍：Effect 未到");
    for _ in 0..8 {
        game.step().unwrap();
    }
    assert_eq!(int(&game, "effect_count"), 0, "前摇第 9 拍仍未到");
    game.step().unwrap();
    assert_eq!(int(&game, "effect_count"), 1, "第 10 拍（0.5s）Effect 到");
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
