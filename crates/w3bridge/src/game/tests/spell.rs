//! 施法面：五相位回灌 / 法力同步 / buff 眩晕同拍闭环。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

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
