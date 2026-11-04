//! 出兵泵 e2e（合成脚本）：TimerStart → 回调 CreateUnit → 世界落兵，
//! 全链只走公开 API。真图（6.83d）e2e 在 w3cli/tests/dota_map.rs（那边已有
//! 抽取/前奏装载链）。

use w3bridge::{ScriptedGame, TICK_SECONDS};
use w3jassvm::{Interp, Value};
use w3sim::{Arena, World};

/// 读整型全局（值类型错 = 测试自身写错，直接 panic）
fn g_int(g: &ScriptedGame<'_>, name: &str) -> i32 {
    match g.vm().global(name) {
        Some(Value::Int(i)) => *i,
        other => panic!("全局 {name} 应为整数，实际 {other:?}"),
    }
}

/// 泄漏式装载（测试专用）：Interp 借住 'static 单元，可自由返回
fn game(src: &str, world: World) -> (ScriptedGame<'static>, &'static [w3jass::Program]) {
    let prog = w3jass::parse(src).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    let g = ScriptedGame::new(vm, world);
    (g, units)
}

const WAVE_SCRIPT: &str = "
native CreateTimer takes nothing returns timer
native TimerStart takes timer t, real timeout, boolean periodic, code handlerFunc returns nothing
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
globals
timer t = CreateTimer()
integer spawned = 0
unit last = null
endglobals
function SpawnWave takes nothing returns nothing
    set spawned = spawned + 1
    set last = CreateUnit(Player(0), 'hfoo', 512.0, 1024.0, 270.0)
    set last = CreateUnit(Player(5), 'hfoo', 1536.0, 1024.0, 90.0)
endfunction
function main takes nothing returns nothing
    call TimerStart(t, 1.0, true, function SpawnWave)
endfunction";

fn empty_world() -> World {
    World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]))
}

#[test]
fn timer_wave_spawns_into_world() {
    let (mut g, _units) = game(WAVE_SCRIPT, empty_world());
    g.call("main").expect("main");

    // 1s 周期计时器：19 泵（0.95s）未到期，一兵未出
    for _ in 0..19 {
        g.step().expect("pump");
    }
    assert_eq!(g.vm().sim_bridged_units(), 0, "0.95s 不应出兵");
    assert_eq!(g_int(&g, "spawned"), 0, "回调未跑");

    // 第 20 泵精确到 1.00s，首波 2 兵落世界。
    g.step().expect("pump");
    assert_eq!(g.vm().sim_bridged_units(), 2, "首波应出 2 兵");
    assert_eq!(g_int(&g, "spawned"), 1);
    // 脚本侧句柄可用（不是零值桩）：第二次 CreateUnit 的返回值
    assert!(matches!(g.vm().global("last"), Some(Value::Handle(_))));

    assert_eq!(g.vm().game_time(), 1.0);
    // 周期重布防（due+timeout）：第 39 泵尚未到期，第 40 泵恰出第二波。
    for _ in 0..19 {
        g.step().expect("pump");
    }
    assert_eq!(g_int(&g, "spawned"), 1);
    g.step().expect("pump");
    assert_eq!(g.vm().sim_bridged_units(), 4);
    assert_eq!(g_int(&g, "spawned"), 2);
    assert_eq!(g.vm().game_time(), 2.0);
}

/// 无 backend 的 VM 走原链路（CreateUnit 直通 units 域）——回归护栏：
/// 桥是增量不是替换，独立 VM 行为分毫不动
#[test]
fn vm_without_backend_unchanged() {
    let prog = w3jass::parse(WAVE_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    vm.call("main").unwrap();
    for _ in 0..40 {
        vm.advance_clock(TICK_SECONDS).unwrap();
    }
    // 独立 VM：第 40 泵精确到 2s，计时器照跑，但没有桥接记账。
    assert_eq!(vm.sim_bridged_units(), 0);
    assert_eq!(vm_global_int(&vm, "spawned"), 2);
}

/// 桥接对局双跑确定性：同脚本同世界，40 泵后全局快照逐值相同
#[test]
fn bridged_game_deterministic_double_run() {
    let run_once = |world: World| {
        let (mut g, _) = game(WAVE_SCRIPT, world);
        g.call("main").unwrap();
        for _ in 0..40 {
            g.step().unwrap();
        }
        (
            g.vm().global_snapshot().to_vec(),
            g.vm().sim_bridged_units(),
        )
    };
    let (s1, c1) = run_once(empty_world());
    let (s2, c2) = run_once(empty_world());
    assert_eq!(c1, c2, "桥接单位数分叉");
    assert_eq!(s1, s2, "全局快照分叉");
}

/// 独立 VM 的整型全局读取（无 ScriptedGame 包装）
fn vm_global_int(vm: &Interp<'_>, name: &str) -> i32 {
    match vm.global(name) {
        Some(Value::Int(i)) => *i,
        other => panic!("全局 {name} 应为整数，实际 {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// 地形读三件套：backend 在位 + w3e 数据 → 真值；无图/无 backend → 零值
// ---------------------------------------------------------------------------

/// 与 w3formats::w3e 单测 fixture 同布局的小地形：offset(-512,-1024)、
/// 3×2 tilepoint、tilesets=[Adrt,Adrd]。锚点：cell(0,0) tex=1(Adrd)、
/// cell(2,0) 变体 5、cell(1,1) 荒地、cell(2,1) tex=0(Adrt)
fn probe_terrain() -> w3formats::w3e::Terrain {
    use w3formats::w3e::{Terrain, TilePoint};
    let mk = |tex: u8, var: u8| TilePoint {
        ground_height: 0x2000,
        water_raw: 0,
        texture_flags: tex,
        variations: var,
        layer_cliff: 0,
    };
    // 行主序、行 0 最南：3 宽 2 高
    Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt", *b"Adrd"],
        cliff_tilesets: vec![],
        width: 3,
        height: 2,
        offset_left: -512.0,
        offset_bottom: -1024.0,
        // cell(0,0)=tex1  cell(1,0)=tex1  cell(2,0)=tex1+var5
        // cell(0,1)=tex1  cell(1,1)=荒地(tex 0x21→1)  cell(2,1)=tex0
        cells: vec![
            mk(0x01, 0),
            mk(0x01, 0),
            mk(0x01, 0x05),
            mk(0x01, 0),
            mk(0x21, 0),
            mk(0x00, 0),
        ],
    }
}

const TERRAIN_SCRIPT: &str = "
native GetTerrainType takes real x, real y returns integer
native GetTerrainVariance takes real x, real y returns integer
native IsPointBlighted takes real x, real y returns boolean
globals
integer ttype = -1
integer tvar = -1
boolean blight = true
endglobals
function Probe takes nothing returns nothing
    set ttype = GetTerrainType(-512.0, -1024.0)
    set tvar = GetTerrainVariance(-256.0, -1024.0)
    set blight = IsPointBlighted(-384.0, -896.0)
endfunction
function main takes nothing returns nothing
endfunction";

/// 挂图后三件套答 w3e 真值（4CC 整数 / 变体 / 荒地标志）
#[test]
fn terrain_queries_with_terrain() {
    let prog = w3jass::parse(TERRAIN_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    let world = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let mut g = w3bridge::ScriptedGame::with_terrain(vm, world, probe_terrain());
    g.call("Probe").expect("Probe");

    // cell(0,0) tex=1 → Adrd；cell(2,0) 变体 5；cell(1,1) 荒地
    assert_eq!(g_int(&g, "ttype"), i32::from_be_bytes(*b"Adrd"));
    assert_eq!(g_int(&g, "tvar"), 5);
    assert!(matches!(g.vm().global("blight"), Some(Value::Bool(true))));
}

/// backend 在位但无图（new 而非 with_terrain）→ 与零值桩等价
#[test]
fn terrain_queries_without_terrain_are_zero() {
    let (mut g, _) = game(TERRAIN_SCRIPT, empty_world());
    g.call("Probe").expect("Probe");
    assert_eq!(g_int(&g, "ttype"), 0);
    assert_eq!(g_int(&g, "tvar"), 0);
    assert!(matches!(g.vm().global("blight"), Some(Value::Bool(false))));
}

/// backend 缺席 → 三件套仍是零值桩（回归护栏：桥不改变缺席链路）
#[test]
fn terrain_queries_without_backend_are_zero() {
    let prog = w3jass::parse(TERRAIN_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    vm.call("Probe").unwrap();
    assert_eq!(vm_global_int(&vm, "ttype"), 0);
    assert_eq!(vm_global_int(&vm, "tvar"), 0);
    assert!(matches!(vm.global("blight"), Some(Value::Bool(false))));
}

// ---------------------------------------------------------------------------
// chat 注入 → CreateUnitAtLoc → 世界落兵（模式选择管道的合成微缩）
// ---------------------------------------------------------------------------

const CHAT_SCRIPT: &str = "
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native TriggerRegisterPlayerChatEvent takes trigger t, player p, string chatMessageToDetect, boolean exactMatchOnly returns event
native CreateUnitAtLoc takes player id, integer unitid, location whichLocation, real face returns unit
native Location takes real x, real y returns location
native Player takes integer i returns player
globals
integer chat_spawned = 0
endglobals
function OnChat takes nothing returns nothing
    set chat_spawned = chat_spawned + 1
    call CreateUnitAtLoc(Player(0), 'hfoo', Location(256.0, 512.0), 90.0)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerRegisterPlayerChatEvent(t, Player(0), \"-spawn\", true)
    call TriggerAddAction(t, function OnChat)
endfunction";

/// 宿主 chat 注入按玩家命中注册、AtLoc 创建同步落世界；
/// 他人聊天不串台（注册按玩家）
#[test]
fn chat_injection_spawns_at_loc_into_world() {
    let (mut g, _) = game(CHAT_SCRIPT, empty_world());
    g.call("main").expect("main");

    // 他人槽位喊同串：PF0 只注册给 Player(0)，不触发
    g.chat(1, "-spawn").expect("chat 他家");
    assert_eq!(g_int(&g, "chat_spawned"), 0, "他家聊天不应触发");
    assert_eq!(g.vm().sim_bridged_units(), 0);

    // 注册玩家命中：回调 CreateUnitAtLoc → 单位落世界
    g.chat(0, "-spawn").expect("chat 本家");
    assert_eq!(g_int(&g, "chat_spawned"), 1);
    assert_eq!(g.vm().sim_bridged_units(), 1, "AtLoc 创建应落世界");
}

// ---------------------------------------------------------------------------
// 3.5 死亡同步链 e2e（合成目录打真战斗，全公开 API）：
// 世界击杀同 tick 回灌 VM（victim 翻死 + 死亡触发器点火）；
// 脚本 KillUnit 反向清世界桥接
// ---------------------------------------------------------------------------

const DEATH_SYNC_SCRIPT: &str = "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native IssueTargetOrder takes unit whichUnit, string order, unit target returns boolean
native KillUnit takes unit whichUnit returns nothing
native GetKillingUnit takes nothing returns unit
globals
integer deaths = 0
boolean killer_is_attacker = false
unit attacker = null
unit victim = null
endglobals
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
    set killer_is_attacker = GetKillingUnit() == attacker
endfunction
function DoKill takes nothing returns nothing
    call KillUnit(victim)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set attacker = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    set victim = CreateUnit(Player(5), 'hpea', 160.0, 128.0, 0.0)
    call TriggerRegisterUnitEvent(t, victim, ConvertUnitEvent(53))
    call TriggerAddAction(t, function OnDeath)
    call IssueTargetOrder(attacker, \"attack\", victim)
endfunction";

/// hfoo 伤者 / hpea 弱受者（10 hp 首击必杀）——数值沿 src/tests.rs 夹具口径
fn combat_catalog() -> w3objdata::UnitCatalog {
    let strong = w3objdata::UnitData {
        max_life: 420.0,
        armor: 2.0,
        damage_base: 12.0,
        damage_dice: 1.0,
        damage_sides: 2.0,
        attack_range: 90.0,
        attack_interval: 1.35,
        attack_point: 0.5,
        armor_type: w3objdata::ArmorKind::Light,
        attack_type: w3objdata::AttackKind::Normal,
        ..w3objdata::UnitData::default()
    };
    let weak = w3objdata::UnitData {
        max_life: 10.0,
        ..strong
    };
    w3objdata::UnitCatalog {
        units: std::collections::BTreeMap::from([(*b"hfoo", strong), (*b"hpea", weak)]),
        ..Default::default()
    }
}

fn death_sync_game() -> ScriptedGame<'static> {
    let prog = w3jass::parse(DEATH_SYNC_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    ScriptedGame::with_unit_data(vm, empty_world(), None, combat_catalog())
}

/// 世界击杀 → 同泵回灌：victim 翻死（死亡触发器点火一次）、映射清理、
/// 观测计数落账；后续泵不重发
#[test]
fn world_kill_syncs_vm_death_same_tick() {
    let mut g = death_sync_game();
    g.call("main").expect("main");
    assert_eq!(g.vm().sim_bridged_units(), 2);
    let mut died = false;
    for _ in 0..400 {
        g.step().expect("pump");
        if g_int(&g, "deaths") == 1 {
            died = true;
            break;
        }
    }
    assert!(died, "400 泵内世界应完成一杀");
    assert_eq!(g.vm().sim_bridged_units(), 1, "victim 映射随死亡清理");
    assert_eq!(g.deaths_synced_total(), 1, "世界死亡同步计数");
    assert!(
        matches!(g.vm().global("killer_is_attacker"), Some(Value::Bool(true))),
        "世界击杀回灌带 killer：GetKillingUnit == attacker"
    );
    for _ in 0..5 {
        g.step().expect("pump");
    }
    assert_eq!(g_int(&g, "deaths"), 1, "死亡迁移只发一次");
}

/// 脚本 KillUnit（VM→世界腿）：死亡事件照发、桥接清位、且**不**计入
/// 世界死亡同步观测（世界没杀——是脚本杀的）
#[test]
fn script_kill_clears_world_bridging() {
    let mut g = death_sync_game();
    g.call("main").expect("main");
    g.call("DoKill").expect("DoKill");
    assert_eq!(g_int(&g, "deaths"), 1, "脚本击杀走既有死亡事件链");
    assert_eq!(g.vm().sim_bridged_units(), 1, "世界桥接应清理");
    assert_eq!(g.deaths_synced_total(), 0, "脚本杀不计世界同步");
    // 攻击目标已从世界移除：后续泵照常（不 panic、不重发）
    for _ in 0..10 {
        g.step().expect("pump");
    }
    assert_eq!(g_int(&g, "deaths"), 1);
}

// ---------------------------------------------------------------------------
// 3.5 提交 2：击杀 XP 管线 e2e——英雄杀小兵得经验（引擎授予 →
// grant_xp → VM hero 表），misc 覆盖圈半径生效
// ---------------------------------------------------------------------------

const HERO_XP_SCRIPT: &str = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native IssueTargetOrder takes unit whichUnit, string order, unit target returns boolean
native GetHeroXP takes unit whichHero returns integer
native GetHeroLevel takes unit whichHero returns integer
globals
integer hero_xp = -1
integer hero_level = -1
unit hero = null
endglobals
function ProbeXP takes nothing returns nothing
    set hero_xp = GetHeroXP(hero)
    set hero_level = GetHeroLevel(hero)
endfunction
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    call IssueTargetOrder(hero, \"attack\", CreateUnit(Player(5), 'hpea', 160.0, 128.0, 0.0))
endfunction";

/// 英雄目录条目（is_hero + level 1）× 弱受者（10 hp 首击必杀）
fn hero_catalog() -> w3objdata::UnitCatalog {
    let hero = w3objdata::UnitData {
        max_life: 420.0,
        armor: 2.0,
        damage_base: 12.0,
        damage_dice: 1.0,
        damage_sides: 2.0,
        attack_range: 90.0,
        attack_interval: 1.35,
        attack_point: 0.5,
        armor_type: w3objdata::ArmorKind::Light,
        attack_type: w3objdata::AttackKind::Normal,
        is_hero: true,
        level: 1.0,
        ..w3objdata::UnitData::default()
    };
    let victim = w3objdata::UnitData {
        max_life: 10.0,
        level: 1.0,
        ..hero
    };
    w3objdata::UnitCatalog {
        units: std::collections::BTreeMap::from([(*b"hfoo", hero), (*b"hpea", victim)]),
        ..Default::default()
    }
}

fn hero_xp_game() -> ScriptedGame<'static> {
    let prog = w3jass::parse(HERO_XP_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    ScriptedGame::with_unit_data(vm, empty_world(), None, hero_catalog())
}

#[test]
fn hero_kills_creep_gains_engine_xp() {
    let mut g = hero_xp_game();
    g.call("main").expect("main");
    let mut killed = false;
    for _ in 0..400 {
        g.step().expect("pump");
        if g.deaths_synced_total() == 1 {
            killed = true;
            break;
        }
    }
    assert!(killed, "400 泵内应完成一杀");
    g.call("ProbeXP").expect("ProbeXP");
    assert_eq!(g_int(&g, "hero_xp"), 25, "1 级受害者独杀全额");
    assert_eq!(g_int(&g, "hero_level"), 1, "25 < 门槛 100 不升级");
}

/// misc 覆盖圈半径（DotA 口径 HeroExpRange=0.0）：引擎授予惰性
#[test]
fn hero_xp_inert_with_misc_zero_range() {
    let mut g = hero_xp_game();
    g.apply_misc(&w3objdata::MiscData {
        hero_xp_range: Some(0.0),
        ..Default::default()
    });
    g.call("main").expect("main");
    let mut killed = false;
    for _ in 0..400 {
        g.step().expect("pump");
        if g.deaths_synced_total() == 1 {
            killed = true;
            break;
        }
    }
    assert!(killed, "击杀照常回灌（死亡同步不受 misc 影响）");
    g.call("ProbeXP").expect("ProbeXP");
    assert_eq!(g_int(&g, "hero_xp"), 0, "圈 0 = 引擎不授予");
}

// ---------------------------------------------------------------------------
// 3.5 提交 3：ReviveHero e2e——死者翻活 + 世界实体重生（on_unit_created
// 同径：新世界 id、映射重建）+ 复活事件
// ---------------------------------------------------------------------------

const REVIVE_SCRIPT: &str = "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native KillUnit takes unit whichUnit returns nothing
native ReviveHero takes unit whichHero, real x, real y, boolean doEyecandy returns boolean
native ConvertUnitState takes integer i returns unitstate
native GetUnitState takes unit whichUnit, unitstate whichUnitState returns real
globals
integer revive_events = 0
boolean revived = false
real life_after_revive = -1.0
unit hero = null
endglobals
function OnRevive takes nothing returns nothing
    set revive_events = revive_events + 1
endfunction
function DoKill takes nothing returns nothing
    call KillUnit(hero)
endfunction
function DoRevive takes nothing returns nothing
    set revived = ReviveHero(hero, 256.0, 256.0, false)
    set life_after_revive = GetUnitState(hero, ConvertUnitState(0))
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set hero = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    call TriggerRegisterUnitEvent(t, hero, ConvertUnitEvent(83))
    call TriggerAddAction(t, function OnRevive)
endfunction";

#[test]
fn revive_respawns_world_entity_and_restores() {
    let prog = w3jass::parse(REVIVE_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    let mut g = ScriptedGame::with_unit_data(vm, empty_world(), None, hero_catalog());
    g.call("main").expect("main");
    assert_eq!(g.vm().sim_bridged_units(), 1);

    // 脚本击杀 → 世界 despawn + 映射清理（VM→世界腿）
    g.call("DoKill").expect("DoKill");
    assert_eq!(g.vm().sim_bridged_units(), 0);

    // 复活 → 世界重生（on_unit_created 同径）+ 满血 + 事件 83
    g.call("DoRevive").expect("DoRevive");
    assert!(matches!(g.vm().global("revived"), Some(Value::Bool(true))));
    assert_eq!(g.vm().sim_bridged_units(), 1, "世界实体重生、映射重建");
    match g.vm().global("life_after_revive") {
        Some(Value::Real(v)) => assert_eq!(*v, 420.0, "目录 max_life 满血复活"),
        o => panic!("life 应为实数，实际 {o:?}"),
    }
    assert_eq!(g_int(&g, "revive_events"), 1, "复活完成事件点火");

    // 重生实体照常运转（泵无误；deaths_synced 不增——不是世界击杀）
    for _ in 0..10 {
        g.step().expect("pump");
    }
    assert_eq!(g.deaths_synced_total(), 0);
    assert_eq!(g_int(&g, "revive_events"), 1);
}
