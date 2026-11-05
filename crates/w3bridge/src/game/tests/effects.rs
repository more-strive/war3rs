//! 技能效果面：减速双系数 / buff 临时隐身 / 施法前摇。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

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

/// targets 分类位地基刀 e2e：AbilityData.targs 的 air 位经 with_abilities
/// 注入世界 → 施法闸按目标 `Def.class` 拒地面单位；换成飞行分类后放行。
/// （对象目录分类位与 VM 的 IsUnitType 同源，见 backend 单测）
#[test]
fn ability_target_class_bits_reach_world_gate() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
globals
unit u
unit v
unit w
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 300.0, 128.0, 0.0)
    set w = CreateUnit(Player(5), 'H001', 500.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A004')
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
    catalog.units.insert(
        *b"H001",
        w3objdata::UnitData {
            moves_flying: true,
            ..data()
        },
    );
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"A004",
        w3objdata::AbilityData {
            levels: 1,
            // targs = enemy,air：异队 + 只许飞行（正位约束）
            targets: [
                w3objdata::Targets::from_slk("enemy,air"),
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
    let h = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("{n} 应为单位句柄：{g:?}"),
    };
    let ability = i32::from_be_bytes(*b"A004");
    // H000 分类位全零（地面位亦未置）——air-only 应拒
    assert!(
        !game.cast_ability(h(&game, "u"), ability, Some(h(&game, "v")), None),
        "air-only：地面目标拒"
    );
    // H001 = 飞行分类（同一 AbilityData 画像）→ 放行
    assert!(
        game.cast_ability(h(&game, "u"), ability, Some(h(&game, "w")), None),
        "air-only：飞行目标放行"
    );
}

/// 3.11c/3.8 余量 e2e：施法挂的世界 buff（B 码）对脚本可见——
/// `GetUnitAbilityLevel(BPSE)` 技能册 miss 后回退世界在身 buff；
/// `UnitRemoveAbility(BPSE)` 驱散落世界（解控 + 到期回灌）。真图显影尘
/// `GetUnitAbilityLevel(Bdet)` 轮询的同一语义面。
#[test]
fn world_buff_visible_to_script_and_dispellable() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit u, integer a returns boolean
native UnitRemoveAbility takes unit u, integer a returns boolean
native GetUnitAbilityLevel takes unit u, integer a returns integer
native IsUnitType takes unit u, unittype t returns boolean
native ConvertUnitType takes integer i returns unittype
globals
unit u
unit v
integer lv_before = -1
integer lv_after = -1
boolean dispel_ok = false
boolean stunned_before = false
boolean stunned_after = true
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 180.0, 128.0, 0.0)
    call UnitAddAbility(u, 'A000')
endfunction
function probe_buff takes nothing returns nothing
    set lv_before = GetUnitAbilityLevel(v, 'BPSE')
    set stunned_before = IsUnitType(v, ConvertUnitType(11))
endfunction
function dispel takes nothing returns nothing
    set dispel_ok = UnitRemoveAbility(v, 'BPSE')
    set lv_after = GetUnitAbilityLevel(v, 'BPSE')
endfunction
function probe_stun takes nothing returns nothing
    set stunned_after = IsUnitType(v, ConvertUnitType(11))
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut world = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let a000 = i32::from_be_bytes(*b"A000");
    let bpse = i32::from_be_bytes(*b"BPSE");
    world.register_spell_profile(
        a000,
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
        a000,
        1,
        vec![w3sim::BuffEffect {
            buff: bpse,
            normal_ticks: 100,
            hero_ticks: 100,
            move_factor: None,
            attack_factor: None,
            invis: false,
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
    let vw = game.vm().world_id_of(vh).expect("v 已桥接世界");
    assert!(game.cast_ability(uh, a000, Some(vh), None));
    game.step().unwrap();
    {
        let w = game.world();
        let e = w.entity(vw).expect("世界实体在");
        assert!(
            e.buffs.iter().any(|&(c, _)| c == bpse),
            "施法 Effect 相位已挂世界 buff"
        );
    }
    game.call("probe_buff").unwrap();
    let int = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g2 => panic!("{n} 应为整数：{g2:?}"),
    };
    let boolg = |g: &ScriptedGame<'_>, n: &str| {
        matches!(g.vm().global(n), Some(w3jassvm::Value::Bool(true)))
    };
    assert_eq!(
        int(&game, "lv_before"),
        1,
        "B 码对脚本可见（技能册 miss 回退）"
    );
    assert!(
        boolg(&game, "stunned_before"),
        "同拍回灌：STUNNED 已真（既有 3.11c 链路）"
    );

    game.call("dispel").unwrap();
    assert!(boolg(&game, "dispel_ok"), "UnitRemoveAbility 驱散命中");
    assert_eq!(int(&game, "lv_after"), 0, "驱散后脚本查询答 0");
    assert!(
        game.world()
            .entity(vw)
            .is_none_or(|e| !e.buffs.iter().any(|&(c, _)| c == bpse)),
        "世界侧 buff 已出列"
    );

    // 统一时钟步进一拍让到期事件回灌，再读 STUNNED
    game.step().unwrap();
    game.call("probe_stun").unwrap();
    assert!(
        !boolg(&game, "stunned_after"),
        "驱散后 STUNNED 翻假（回灌与过期同径）"
    );
}
