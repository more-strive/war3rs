//! region 域模块测试（随模块走，§4.1 的 `foo.rs + foo/tests.rs` 布局）

use crate::{Interp, Value};

const NATIVES: &str = "
native CreateRegion takes nothing returns region
native RemoveRegion takes region whichRegion returns nothing
native RegionAddRect takes region whichRegion, rect r returns nothing
native RegionClearRect takes region whichRegion, rect r returns nothing
native RegionAddCell takes region whichRegion, real x, real y returns nothing
native IsUnitInRegion takes region whichRegion, unit whichUnit returns boolean
native IsPointInRegion takes region whichRegion, real x, real y returns boolean
native IsLocationInRegion takes region whichRegion, location whichLocation returns boolean
native TriggerRegisterEnterRegion takes trigger whichTrigger, region whichRegion, boolexpr filter returns event
native TriggerRegisterLeaveRegion takes trigger whichTrigger, region whichRegion, boolexpr filter returns event
constant native GetTriggeringRegion takes nothing returns region
constant native GetTriggerUnit takes nothing returns unit
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native Filter takes code func returns filterfunc
native Rect takes real minx, real miny, real maxx, real maxy returns rect
native Location takes real x, real y returns location
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
native SetUnitX takes unit whichUnit, real newX returns nothing
native SetUnitY takes unit whichUnit, real newY returns nothing
native SetUnitPosition takes unit whichUnit, real newX, real newY returns nothing
native SetUnitPositionLoc takes unit whichUnit, location whichLocation returns nothing
native Player takes integer number returns player
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

fn flag(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

/// rect 聚合的 enter/leave roundtrip：入界/出界/界内平移/SetUnitPosition
/// 再入界；动作与 filter 内 GetTriggerUnit/GetTriggeringRegion 上下文
#[test]
fn rect_region_enter_leave_roundtrip() {
    let it = load(
        "
globals
region r = null
unit u = null
integer enters = 0
integer leaves = 0
boolean unit_ok = false
boolean region_ok = false
boolean filter_saw = false
endglobals
function EnterFilter takes nothing returns boolean
    set filter_saw = GetTriggerUnit() == u and GetTriggeringRegion() == r
    return true
endfunction
function OnEnter takes nothing returns nothing
    set enters = enters + 1
    set unit_ok = GetTriggerUnit() == u
    set region_ok = GetTriggeringRegion() == r
endfunction
function OnLeave takes nothing returns nothing
    set leaves = leaves + 1
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    set r = CreateRegion()
    call RegionAddRect(r, Rect(0.0, 0.0, 10.0, 10.0))
    call TriggerRegisterEnterRegion(t1, r, Filter(function EnterFilter))
    call TriggerAddAction(t1, function OnEnter)
    call TriggerRegisterLeaveRegion(t2, r, null)
    call TriggerAddAction(t2, function OnLeave)
    set u = CreateUnit(Player(0), 'hfoo', 20.0, 20.0, 0.0)
    call SetUnitX(u, 5.0)
    call SetUnitY(u, 5.5)
    call SetUnitY(u, 50.0)
    call SetUnitY(u, 90.0)
    call SetUnitPosition(u, 10.0, 10.0)
endfunction",
    );
    assert_eq!(int(&it, "enters"), 2, "X 入界一次；Position 到边界点再入界");
    assert_eq!(int(&it, "leaves"), 1, "Y 出界一次；界外平移不触发");
    assert!(flag(&it, "unit_ok"), "GetTriggerUnit = 当事单位");
    assert!(flag(&it, "region_ok"), "GetTriggeringRegion = 当事容器");
    assert!(flag(&it, "filter_saw"), "filter 内单位与容器都可见");
}

/// 查询面 + 防御面：IsPoint/Unit/LocationInRegion 三查询；RegionClearRect
/// 后判据失效不再触发；null region 查询 = false
#[test]
fn query_and_clear_rect() {
    let it = load(
        "
globals
region r = null
rect rr = null
unit u = null
integer enters = 0
boolean q_point = false
boolean q_edge = false
boolean q_unit = false
boolean q_loc = false
boolean q_null_region = false
boolean q_after_clear = false
endglobals
function OnEnter takes nothing returns nothing
    set enters = enters + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set r = CreateRegion()
    set rr = Rect(0.0, 0.0, 10.0, 10.0)
    call RegionAddRect(r, rr)
    call TriggerRegisterEnterRegion(t, r, null)
    call TriggerAddAction(t, function OnEnter)
    set q_point = IsPointInRegion(r, 5.0, 9.0)
    set q_edge = IsPointInRegion(r, 10.0, 10.0)
    set u = CreateUnit(Player(0), 'hfoo', 20.0, 0.0, 0.0)
    call SetUnitX(u, 5.0)
    set q_unit = IsUnitInRegion(r, u)
    set q_loc = IsLocationInRegion(r, Location(1.0, 1.0))
    set q_null_region = IsPointInRegion(null, 1.0, 1.0)
    call RegionClearRect(r, rr)
    set q_after_clear = IsUnitInRegion(r, u)
    call SetUnitX(u, 20.0)
    call SetUnitX(u, 5.0)
endfunction",
    );
    assert!(flag(&it, "q_point"), "点在内");
    assert!(flag(&it, "q_edge"), "闭区间含边界（与 rect 枚举同规）");
    assert!(flag(&it, "q_unit"), "单位位置在内");
    assert!(flag(&it, "q_loc"), "location 坐标在内");
    assert!(!flag(&it, "q_null_region"), "null region 查询 = false");
    assert!(!flag(&it, "q_after_clear"), "ClearRect 后判据失效");
    assert_eq!(
        int(&it, "enters"),
        1,
        "ClearRect 后 rect 不再参与归属：两次平移都不触发"
    );
}

/// cell 判据（32 世界格，假设档）：RegionAddCell(x,y) 启用 (x,y) 所在格，
/// 整格范围命中、邻格不命中；query 面与事件面同判据
#[test]
fn cell_membership() {
    let it = load(
        "
globals
region r = null
integer enters = 0
boolean q_in = false
boolean q_next = false
boolean q_out = false
endglobals
function OnEnter takes nothing returns nothing
    set enters = enters + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set r = CreateRegion()
    call RegionAddCell(r, 35.0, -3.0)
    call TriggerRegisterEnterRegion(t, r, null)
    call TriggerAddAction(t, function OnEnter)
    set q_in = IsPointInRegion(r, 32.0, -0.01)
    set q_next = IsPointInRegion(r, 64.0, -0.01)
    set q_out = IsPointInRegion(r, 31.99, -1.0)
    call CreateUnit(Player(0), 'hfoo', 31.0, -1.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', 33.0, -1.0, 0.0)
endfunction",
    );
    // (35,-3) 落格 (1,-1)：x∈[32,64)、y∈[-32,0)
    assert!(flag(&it, "q_in"), "格内左上角命中");
    assert!(!flag(&it, "q_next"), "相邻格 (2,-1) 不命中");
    assert!(!flag(&it, "q_out"), "格 (0,-1) 不命中");
    assert_eq!(int(&it, "enters"), 1, "创建即入界：格内一次，邻格不触发");
}

/// 创建入界 / 移除离界 / 死亡不迁移：CreateUnit 落点在内 = enter；
/// RemoveUnit 在内 = leave；KillUnit 不动位置不触发
#[test]
fn created_removed_and_death_boundaries() {
    let it = load(
        "
globals
region r = null
integer enters = 0
integer leaves = 0
endglobals
function OnEnter takes nothing returns nothing
    set enters = enters + 1
endfunction
function OnLeave takes nothing returns nothing
    set leaves = leaves + 1
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local unit a = null
    local unit b = null
    set r = CreateRegion()
    call RegionAddRect(r, Rect(0.0, 0.0, 10.0, 10.0))
    call TriggerRegisterEnterRegion(t1, r, null)
    call TriggerAddAction(t1, function OnEnter)
    call TriggerRegisterLeaveRegion(t2, r, null)
    call TriggerAddAction(t2, function OnLeave)
    set a = CreateUnit(Player(0), 'hfoo', 5.0, 5.0, 0.0)
    call KillUnit(a)
    set b = CreateUnit(Player(0), 'hfoo', 6.0, 6.0, 0.0)
    call RemoveUnit(b)
endfunction",
    );
    assert_eq!(int(&it, "enters"), 2, "两个单位都创建在界内");
    assert_eq!(int(&it, "leaves"), 1, "只有移除离界；死亡不动位置不触发");
}
