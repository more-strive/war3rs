//! inrange 域模块测试（随模块走，§4.1 的 `foo.rs + foo/tests.rs` 布局）。
//!
//! 脚本迁移路径（SetUnitPosition 族）与同步尾拍路径（世界移动经
//! sync_world_positions 成对评估）分两组覆盖；锚点方向（锚点迁移携带
//! 他者入圈）两路径各一锚。场景编进 JASS 函数、宿主按名调（regions
//! tests 同款骨架）。

use std::cell::RefCell;
use std::rc::Rc;

use crate::{Interp, SimBackend, Value};

const NATIVES: &str = "
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerRegisterUnitInRange takes trigger whichTrigger, unit whichUnit, real range, boolexpr filter returns event
native Filter takes code func returns filterfunc
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native SetUnitPosition takes unit whichUnit, real newX, real newY returns nothing
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
constant native GetTriggerUnit takes nothing returns unit
constant native GetFilterUnit takes nothing returns unit
";

const GLOBALS: &str = "
globals
integer fired = 0
integer fired_second = 0
unit last_unit = null
unit last_filter_unit = null
unit probe_a = null
unit probe_b = null
trigger probe_t = null
trigger probe_t2 = null
endglobals
";

const FUNCS: &str = "
function Act takes nothing returns nothing
set fired = fired + 1
set last_unit = GetTriggerUnit()
endfunction
function ActSecond takes nothing returns nothing
set fired_second = fired_second + 1
endfunction
function Flt takes nothing returns boolean
set last_filter_unit = GetFilterUnit()
return true
endfunction
function FltFalse takes nothing returns boolean
return false
endfunction
";

/// 场景编译 + 装载 + init_globals；main 与场景函数由宿主按名调
fn build(body: &str) -> Interp<'static> {
    let src = format!("{NATIVES}\n{GLOBALS}\n{FUNCS}\n{body}");
    let prog = w3jass::parse(&src).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it
}

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

fn unit_handle(it: &Interp<'_>, n: &str) -> u32 {
    match it.global(n) {
        Some(Value::Handle(h)) => h.0,
        o => panic!("{n} 应为单位句柄，实际 {o:?}"),
    }
}

// ———— 脚本迁移路径 ————

/// 入圈/圈内静默/出圈/再入圈 roundtrip + GetTriggerUnit = 入圈单位
#[test]
fn script_move_edge_roundtrip() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
endfunction
function into_circle takes nothing returns nothing
call SetUnitPosition(probe_b, 200.0, 0.0)
endfunction
function inside_circle takes nothing returns nothing
call SetUnitPosition(probe_b, 100.0, 0.0)
endfunction
function out_circle takes nothing returns nothing
call SetUnitPosition(probe_b, 1000.0, 0.0)
endfunction
function reenter takes nothing returns nothing
call SetUnitPosition(probe_b, 250.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    it.call("into_circle").expect("入圈");
    assert_eq!(int(&it, "fired"), 1, "入圈应点火一次");
    assert_eq!(
        unit_handle(&it, "last_unit"),
        unit_handle(&it, "probe_b"),
        "GetTriggerUnit 应为入圈单位（非锚点）"
    );
    it.call("inside_circle").expect("圈内");
    assert_eq!(int(&it, "fired"), 1, "圈内平移不应再触发");
    it.call("out_circle").expect("出圈");
    assert_eq!(int(&it, "fired"), 1, "出圈无事件");
    it.call("reenter").expect("再入圈");
    assert_eq!(int(&it, "fired"), 2, "再入圈应再触发");
}

/// 闭边界：恰跨到 ==r 入圈；圈内 ==r → <r 不触发
#[test]
fn boundary_inclusive() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
call SetUnitPosition(probe_b, 301.0, 0.0)
endfunction
function to_edge takes nothing returns nothing
call SetUnitPosition(probe_b, 300.0, 0.0)
endfunction
function inside_edge takes nothing returns nothing
call SetUnitPosition(probe_b, 299.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    assert_eq!(int(&it, "fired"), 0, "301 仍在圈外");
    it.call("to_edge").expect("到边界");
    assert_eq!(int(&it, "fired"), 1, "恰达 r 应入圈（含等号）");
    it.call("inside_edge").expect("圈内");
    assert_eq!(int(&it, "fired"), 1, "圈内不触发");
}

/// filter 门：false 整个触发器不跑；filter 内 GetFilterUnit = 入圈候选
#[test]
fn filter_gate_and_context() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
set probe_t2 = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerAddAction(probe_t2, function ActSecond)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, Filter(function Flt))
call TriggerRegisterUnitInRange(probe_t2, probe_a, 300.0, Filter(function FltFalse))
call SetUnitPosition(probe_b, 200.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    assert_eq!(int(&it, "fired"), 1, "真 filter 放行");
    assert_eq!(int(&it, "fired_second"), 0, "假 filter 拦下整个触发器");
    assert_eq!(
        unit_handle(&it, "last_filter_unit"),
        unit_handle(&it, "probe_b"),
        "filter 内 GetFilterUnit 应为入圈候选"
    );
}

/// 锚点方向：锚点迁移携带静止候选入圈，GetTriggerUnit 仍是候选
#[test]
fn anchor_move_sweeps_candidate() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
endfunction
function move_anchor takes nothing returns nothing
call SetUnitPosition(probe_a, 800.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    it.call("move_anchor").expect("锚点迁移");
    assert_eq!(
        int(&it, "fired"),
        1,
        "锚点迁移应携带候选入圈（dist 1000→200）"
    );
    assert_eq!(
        unit_handle(&it, "last_unit"),
        unit_handle(&it, "probe_b"),
        "候选为静止的 probe_b"
    );
}

/// 注册基线：注册时已在圈内的单位不补触发；出圈再入圈恢复触发
#[test]
fn registration_baseline_no_immediate_fire() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 100.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
endfunction
function out_circle takes nothing returns nothing
call SetUnitPosition(probe_b, 1000.0, 0.0)
endfunction
function reenter takes nothing returns nothing
call SetUnitPosition(probe_b, 200.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    assert_eq!(int(&it, "fired"), 0, "注册即在圈内 = 基线，不补触发");
    it.call("out_circle").expect("出圈");
    assert_eq!(int(&it, "fired"), 0, "出圈无事件");
    it.call("reenter").expect("再入圈");
    assert_eq!(int(&it, "fired"), 1, "再入圈恢复触发");
}

/// 创建落点已入圈 = 入圈（region enter 预置入界同规）
#[test]
fn creation_inside_fires() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
set probe_b = CreateUnit(Player(0), 'hfoo', 150.0, 0.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    assert_eq!(int(&it, "fired"), 1, "创建落点入圈应触发");
}

/// 死单位不作候选：KillUnit 后脚本迁移跨圈不触发
#[test]
fn dead_candidate_skipped() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
call KillUnit(probe_b)
call SetUnitPosition(probe_b, 200.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    assert_eq!(int(&it, "fired"), 0, "死单位不入圈");
}

/// 死锚点注册失效（规格考古定案：引擎保守同判）：锚亡后候选入圈不触发
#[test]
fn dead_anchor_registration_invalid() {
    let mut it = build(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
call KillUnit(probe_a)
endfunction
function into_circle takes nothing returns nothing
call SetUnitPosition(probe_b, 200.0, 0.0)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    it.call("into_circle").expect("入死锚圈");
    assert_eq!(int(&it, "fired"), 0, "死锚点注册应失效");
}

// ———— 同步尾拍路径（世界移动） ————

/// 假后端：世界 id 顺序分配，位置表由测试侧推动
struct World {
    state: Rc<RefCell<WorldState>>,
}

struct WorldState {
    next_id: u32,
    pos: Vec<(u32, f32, f32)>,
}

impl SimBackend for World {
    fn spawn_unit(&mut self, _owner: u8, _typeid: i32, x: f32, y: f32, _face: f32) -> u32 {
        let mut s = self.state.borrow_mut();
        let id = s.next_id;
        s.next_id += 1;
        s.pos.push((id, x, y));
        id
    }
    fn advance(&mut self) {}
    fn unit_position(&mut self, unit: u32) -> Option<(f32, f32)> {
        self.state
            .borrow()
            .pos
            .iter()
            .find(|u| u.0 == unit)
            .map(|u| (u.1, u.2))
    }
    fn set_unit_position(&mut self, unit: u32, x: f32, y: f32) -> Option<(f32, f32)> {
        self.state
            .borrow_mut()
            .pos
            .iter_mut()
            .find(|u| u.0 == unit)
            .map(|u| {
                u.1 = x;
                u.2 = y;
                (x, y)
            })
    }
    fn unit_positions(&mut self) -> Vec<(u32, f32, f32)> {
        self.state.borrow().pos.clone()
    }
}

/// 装载 + 注入 backend 后执行 setup（桥接后创建才落映射，sim tests 同规）
fn build_with_world(body: &str) -> (Interp<'static>, Rc<RefCell<WorldState>>) {
    let mut it = build(body);
    let state = Rc::new(RefCell::new(WorldState {
        next_id: 1,
        pos: Vec::new(),
    }));
    it.set_sim_backend(Box::new(World {
        state: Rc::clone(&state),
    }));
    (it, state)
}

const WORLD_SETUP: &str = "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 1000.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
endfunction
function main takes nothing returns nothing
endfunction";

/// 世界移动候选入圈：sync_world_positions 尾拍评估，恰点火一次
#[test]
fn world_sync_candidate_moves() {
    let (mut it, state) = build_with_world(WORLD_SETUP);
    it.call("setup").expect("setup");
    // 世界侧推进：候选（世界 id 2）移到 (200,0)
    state.borrow_mut().pos[1].1 = 200.0;
    it.sync_world_positions().expect("同步");
    assert_eq!(int(&it, "fired"), 1, "世界移动入圈应点火");
    assert_eq!(
        unit_handle(&it, "last_unit"),
        unit_handle(&it, "probe_b"),
        "GetTriggerUnit 应为世界移动的入圈候选"
    );
    // 再同步（圈内小步）：不重复点火
    state.borrow_mut().pos[1].1 = 150.0;
    it.sync_world_positions().expect("同步");
    assert_eq!(int(&it, "fired"), 1, "圈内不应重复点火");
}

/// 世界移动锚点：静止候选经成对评估入圈（尾拍的双方向覆盖）
#[test]
fn world_sync_anchor_moves() {
    let (mut it, state) = build_with_world(WORLD_SETUP);
    it.call("setup").expect("setup");
    state.borrow_mut().pos[0].1 = 800.0;
    it.sync_world_positions().expect("同步");
    assert_eq!(int(&it, "fired"), 1, "锚点世界移动应携带候选入圈");
    assert_eq!(
        unit_handle(&it, "last_unit"),
        unit_handle(&it, "probe_b"),
        "候选为静止的 probe_b"
    );
}

/// 注册基线在世界路径同样成立：首拍已在圈内（世界未动过）不点火
#[test]
fn world_sync_registration_baseline() {
    let (mut it, state) = build_with_world(
        "
function setup takes nothing returns nothing
set probe_a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set probe_b = CreateUnit(Player(0), 'hfoo', 100.0, 0.0, 0.0)
set probe_t = CreateTrigger()
call TriggerAddAction(probe_t, function Act)
call TriggerRegisterUnitInRange(probe_t, probe_a, 300.0, null)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("setup").expect("setup");
    assert_eq!(state.borrow().pos.len(), 2, "两单位应落世界");
    it.sync_world_positions().expect("同步");
    assert_eq!(int(&it, "fired"), 0, "注册基线：圈内现位不点火");
}
