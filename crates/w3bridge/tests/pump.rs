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
