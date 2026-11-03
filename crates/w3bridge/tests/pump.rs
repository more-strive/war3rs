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

    // ~1.00s：首波 2 兵落世界（f32 时钟 0.05×20 有舍入，边界容差 1 泵）
    for _ in 0..2 {
        g.step().expect("pump");
    }
    assert_eq!(g.vm().sim_bridged_units(), 2, "首波应出 2 兵");
    assert_eq!(g_int(&g, "spawned"), 1);
    // 脚本侧句柄可用（不是零值桩）：第二次 CreateUnit 的返回值
    assert!(matches!(g.vm().global("last"), Some(Value::Handle(_))));

    // 周期重布防（due+timeout）：2.25s 内必有第二波（实测泵 41 触发，
    // f32 累加致 1 泵级边界抖动——见模块注释与探针记录）
    for _ in 0..25 {
        g.step().expect("pump");
    }
    assert!(
        g.vm().sim_bridged_units() >= 4,
        "第二波未到: {}",
        g.vm().sim_bridged_units()
    );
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
    for _ in 0..45 {
        vm.advance_clock(TICK_SECONDS).unwrap();
    }
    // 独立 VM：计时器照跑、单位表照收，但没有桥接记账（泵 45 = 2.25s
    // ≥ 两波；f32 时钟边界抖动给 1 泵余量）
    assert_eq!(vm.sim_bridged_units(), 0);
    assert!(vm_global_int(&vm, "spawned") >= 2);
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
