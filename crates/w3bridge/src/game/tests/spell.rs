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
            area: 0.0,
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
            area: 0.0,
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

/// AoE buff 施加 e2e（126 刀，显影尘引擎侧）：with_abilities 组装
/// AItb 形画像（area 300 / 12s 双轨 / buff Bdet / 无队伍位词表）→
/// `cast_ability` 无目标施法（`UnitUseItem` 同径）→ 半径内**敌方**上
/// Bdet 且 `is_revealed`，半径外敌与同队友不沾；单体路径（area 0）回归
/// 由本文件既有两件锁定。
#[test]
fn aoe_dust_buff_reveals_enemies_through_catalog() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
globals
unit u
unit v
unit far
unit ally
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 300.0, 128.0, 0.0)
    set far = CreateUnit(Player(6), 'H000', 1800.0, 128.0, 0.0)
    set ally = CreateUnit(Player(1), 'H000', 200.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A005')
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    // moves_ground：尘词表 air,ground 是 OR 允许集——夹具分类位全零会被
    // 分类闸滤掉（真实单位 movetp 有值），给 H000 补地面位走正径
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            moves_ground: true,
            ..data()
        },
    );
    let mut abils = w3objdata::AbilityCatalog::default();
    // A005 = 尘形（AItb 语料锚缩比）：area 300、Dur 12 双轨、BuffID Bdet、
    // 词表 air,ground（无队伍位 → 世界侧敌方过滤）
    abils.abilities.insert(
        *b"A005",
        w3objdata::AbilityData {
            levels: 1,
            areas: [Some(300.0), None, None, None],
            durations: [Some(12.0), None, None, None],
            hero_durations: [Some(12.0), None, None, None],
            buff_ids: [vec![*b"Bdet"], vec![], vec![], vec![]],
            targets: [
                w3objdata::Targets::from_slk("air,ground"),
                Default::default(),
                Default::default(),
                Default::default(),
            ],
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
    let h = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("{n} 应为单位句柄：{g:?}"),
    };
    // 无目标施法（UnitUseItem 同径：cast_ability(None, None)）
    assert!(game.cast_ability(h("u"), i32::from_be_bytes(*b"A005"), None, None));
    game.step().unwrap();
    fn at(game: &ScriptedGame<'_>, x: f32) -> w3sim::Entity {
        game.world()
            .entities
            .iter()
            .find(|e| (e.x - x).abs() < 1.0)
            .cloned()
            .expect("按出生 x 定位")
    }
    let bdet = i32::from_be_bytes(*b"Bdet");
    let near = at(&game, 300.0);
    assert_eq!(
        near.buffs,
        vec![(bdet, 240)],
        "半径内敌方上 Bdet（12s = 240 tick）"
    );
    assert!(near.is_revealed(), "Bdet → 已显形（揭示谓词）");
    assert!(
        at(&game, 1800.0).buffs.is_empty(),
        "半径外敌方不沾（u 在 128，area 300 差 1472）"
    );
    assert!(
        at(&game, 200.0).buffs.is_empty(),
        "同队友军不沾（无队伍位 → 敌方）"
    );
}
