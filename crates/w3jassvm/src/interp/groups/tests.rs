//! 组容器域测试：加入去重/首位/快照枚举、null 与销毁组防御面、
//! GroupEnumUnits 四族（OfPlayer / OfType / InRect / InRange[OfLoc]
//! 及各自 Counted）的判据·过滤·收满即停·清空重建语义。

use crate::{Interp, Value};

// 单位域未接，测试用 CreateTimer 的句柄充数当单位——组表对句柄一视同仁
// （运行时无子类型），真单位接入后这些语义不变
const NATIVES: &str = "
native CreateGroup takes nothing returns group
native DestroyGroup takes group whichGroup returns nothing
native GroupAddUnit takes group whichGroup, unit whichUnit returns nothing
native GroupRemoveUnit takes group whichGroup, unit whichUnit returns nothing
native GroupClear takes group whichGroup returns nothing
native ForGroup takes group whichGroup, code callback returns nothing
native FirstOfGroup takes group whichGroup returns unit
native IsUnitInGroup takes unit whichUnit, group whichGroup returns boolean
native GetEnumUnit takes nothing returns unit
native CreateTimer takes nothing returns timer
native GetHandleId takes handle h returns integer
native I2S takes integer i returns string
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
constant native GetOwningPlayer takes unit whichUnit returns player
constant native GetUnitUserData takes unit whichUnit returns integer
native SetUnitUserData takes unit whichUnit, integer data returns nothing
native Player takes integer number returns player
native GetPlayerId takes player whichPlayer returns integer
native Filter takes code func returns filterfunc
native GroupEnumUnitsOfPlayer takes group whichGroup, player whichPlayer, boolexpr filter returns nothing
native GroupEnumUnitsInRange takes group whichGroup, real x, real y, real radius, boolexpr filter returns nothing
native GroupEnumUnitsInRangeCounted takes group whichGroup, real x, real y, real radius, boolexpr filter, integer countLimit returns nothing
native Rect takes real minx, real miny, real maxx, real maxy returns rect
native Location takes real x, real y returns location
native GroupEnumUnitsInRect takes group whichGroup, rect r, boolexpr filter returns nothing
native GroupEnumUnitsInRectCounted takes group whichGroup, rect r, boolexpr filter, integer countLimit returns nothing
native GroupEnumUnitsOfType takes group whichGroup, string unitname, boolexpr filter returns nothing
native GroupEnumUnitsOfTypeCounted takes group whichGroup, string unitname, boolexpr filter, integer countLimit returns nothing
native GroupEnumUnitsInRangeOfLoc takes group whichGroup, location whichLocation, real radius, boolexpr filter returns nothing
native GroupEnumUnitsInRangeOfLocCounted takes group whichGroup, location whichLocation, real radius, boolexpr filter, integer countLimit returns nothing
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

fn int(it: &Interp<'_>, name: &str) -> i32 {
    match it.global(name) {
        Some(Value::Int(i)) => *i,
        o => panic!("{name} 应为整数，实际 {o:?}"),
    }
}

fn id(it: &Interp<'_>, name: &str) -> i32 {
    int(it, &format!("{name}_id"))
}

/// 加入去重、IsUnitInGroup、FirstOfGroup=首位、ForGroup 按加入序访问且
/// 回调内 GetEnumUnit 逐个正确；Remove 后 FirstOfGroup 顺移、Clear 清空
#[test]
fn add_dedup_firstof_forgroup_order() {
    let it = load(
        "
globals
group g = null
unit a = null
unit b = null
unit c = null
integer a_id = -1
integer b_id = -1
boolean in_a = false
boolean in_c = false
integer visits = 0
integer first_id = -1
integer first_after_remove_id = -1
boolean first_after_clear_is_null = false
string log = \"\"
endglobals
function Probe takes nothing returns nothing
set visits = visits + 1
set log = log + I2S(GetHandleId(GetEnumUnit()))
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set a = CreateTimer()
set b = CreateTimer()
set c = CreateTimer()
set a_id = GetHandleId(a)
set b_id = GetHandleId(b)
call GroupAddUnit(g, a)
call GroupAddUnit(g, b)
call GroupAddUnit(g, a)
set in_a = IsUnitInGroup(a, g)
set in_c = IsUnitInGroup(c, g)
set first_id = GetHandleId(FirstOfGroup(g))
call ForGroup(g, function Probe)
call GroupRemoveUnit(g, a)
set first_after_remove_id = GetHandleId(FirstOfGroup(g))
call GroupClear(g)
set first_after_clear_is_null = FirstOfGroup(g) == null
endfunction",
    );
    assert_eq!(
        it.global("in_a"),
        Some(&Value::Bool(true)),
        "成员在组内（重复加入去重不误伤）"
    );
    assert_eq!(it.global("in_c"), Some(&Value::Bool(false)), "未加入的不在");
    assert_eq!(id(&it, "first"), id(&it, "a"), "FirstOfGroup = 首位");
    assert_eq!(int(&it, "visits"), 2, "去重后恰两位成员");
    assert_eq!(
        it.global("log"),
        Some(&Value::Str(
            format!("{}{}", id(&it, "a"), id(&it, "b")).into()
        )),
        "按加入序访问，GetEnumUnit 逐个正确"
    );
    assert_eq!(
        id(&it, "first_after_remove"),
        id(&it, "b"),
        "移除首位后 FirstOfGroup 顺移"
    );
    assert_eq!(
        it.global("first_after_clear_is_null"),
        Some(&Value::Bool(true)),
        "Clear 后 FirstOfGroup = null"
    );
}

/// 快照语义：回调里移除当前成员不影响本轮访问，新加成员本轮不可见
#[test]
fn forgroup_snapshots_membership() {
    let it = load(
        "
globals
group g = null
unit a = null
unit b = null
unit fresh = null
integer visits = 0
integer revisits = 0
endglobals
function Mutate takes nothing returns nothing
set visits = visits + 1
call GroupRemoveUnit(g, GetEnumUnit())
call GroupAddUnit(g, fresh)
endfunction
function Count takes nothing returns nothing
set revisits = revisits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set a = CreateTimer()
set b = CreateTimer()
set fresh = CreateTimer()
call GroupAddUnit(g, a)
call GroupAddUnit(g, b)
call ForGroup(g, function Mutate)
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(int(&it, "visits"), 2, "快照锁定：移除的成员本轮仍被访问");
    assert_eq!(
        int(&it, "revisits"),
        1,
        "边删边加后组里只剩 fresh，二次枚举恰一次"
    );
}

/// 防御面：null 组与已销毁组的一切操作空转；销毁后 FirstOfGroup = null
#[test]
fn null_and_destroyed_groups_are_noops() {
    let it = load(
        "
globals
group g = null
unit a = null
integer visits = 0
integer first_id = -1
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set a = CreateTimer()
call GroupAddUnit(null, a)
call ForGroup(null, function Count)
call GroupAddUnit(g, a)
call DestroyGroup(g)
call ForGroup(g, function Count)
call GroupClear(g)
set first_id = GetHandleId(FirstOfGroup(g))
endfunction",
    );
    assert_eq!(int(&it, "visits"), 0, "null/已销毁组一次都不枚举");
    assert_eq!(id(&it, "first"), 0, "销毁后 FirstOfGroup = null（句柄 0）");
}

/// GroupEnumUnitsOfPlayer：只收归属玩家的单位（创建序）、先清空旧成员、
/// filter 经 Filter 绑定且回调内 GetEnumUnit = 当前候选
#[test]
fn enum_units_of_player_filter_and_rebuild() {
    let it = load(
        "
globals
group g = null
unit u1 = null
unit u2 = null
unit u3 = null
unit u4 = null
integer visits = 0
integer marked_visits = 0
integer first_id = -1
integer u1_id = -1
boolean junk_gone = false
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function CountMarked takes nothing returns nothing
set marked_visits = marked_visits + 1
endfunction
function IsMarked takes nothing returns boolean
return GetUnitUserData(GetEnumUnit()) == 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set u1 = CreateUnit(Player(2), 'hfoo', 0.0, 0.0, 0.0)
call SetUnitUserData(u1, 1)
set u2 = CreateUnit(Player(2), 'hfoo', 1.0, 0.0, 0.0)
call SetUnitUserData(u2, 1)
set u3 = CreateUnit(Player(3), 'hfoo', 2.0, 0.0, 0.0)
set u4 = CreateUnit(Player(2), 'hfoo', 3.0, 0.0, 0.0)
set u1_id = GetHandleId(u1)
call GroupAddUnit(g, u3)
call GroupEnumUnitsOfPlayer(g, Player(2), null)
set first_id = GetHandleId(FirstOfGroup(g))
call ForGroup(g, function Count)
call GroupEnumUnitsOfPlayer(g, Player(2), Filter(function IsMarked))
call ForGroup(g, function CountMarked)
set junk_gone = not IsUnitInGroup(u3, g)
endfunction",
    );
    assert_eq!(
        int(&it, "visits"),
        3,
        "只收 Player(2) 的 u1/u2/u4（创建序重建，旧成员 u3 被清掉）"
    );
    assert_eq!(
        id(&it, "first"),
        id(&it, "u1"),
        "重建后首位 = 创建序第一个（u1 在 u3 之前创建）"
    );
    assert_eq!(int(&it, "marked_visits"), 2, "过滤器只放行 UserData=1 的");
    assert_eq!(
        it.global("junk_gone"),
        Some(&Value::Bool(true)),
        "清空重建：旧成员不再在组里"
    );
}

/// GroupEnumUnitsInRange 族：平方距离判据（3-4-5 边界含等号）、
/// r=0 恰圆心、r<0 空、Counted 收满即停
#[test]
fn enum_units_in_range_radius_semantics() {
    let it = load(
        "
globals
group g = null
integer visits = 0
integer first_id = -1
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
call CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 3.0, 4.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 10.0, 0.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
call GroupEnumUnitsInRange(g, 0.0, 0.0, 5.0, null)
call ForGroup(g, function Count)
call GroupEnumUnitsInRange(g, 0.0, 0.0, 4.5, null)
set visits = visits * 10
call ForGroup(g, function Count)
call GroupEnumUnitsInRange(g, 0.0, 0.0, 0.0, null)
set visits = visits * 10
call ForGroup(g, function Count)
call GroupEnumUnitsInRange(g, 0.0, 0.0, -1.0, null)
set visits = visits * 10
call ForGroup(g, function Count)
call GroupEnumUnitsInRangeCounted(g, 0.0, 0.0, 5.0, null, 2)
set visits = visits * 10
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(
        int(&it, "visits"),
        3_2_2_0_2_i32,
        "依次：r=5 含 3-4-5 边界共 3、r=4.5 排除边界共 2、
         r=0 恰圆心 2、r<0 空 0、Counted 收满 2"
    );
}

/// GroupEnumUnitsInRect 族：闭区间含四边（与 in_range 边界同规）、
/// null rect = 空组且**仍清空重建**（旧成员不残留）、Counted 收满即停
#[test]
fn enum_units_in_rect_closed_bounds_and_rebuild() {
    let it = load(
        "
globals
group g = null
rect r = null
integer visits = 0
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set r = Rect(0.0, 0.0, 100.0, 100.0)
call CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 100.0, 100.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 100.5, 50.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 50.0, -0.5, 0.0)
call GroupEnumUnitsInRect(g, r, null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsInRect(g, null, null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsInRectCounted(g, r, null, 1)
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(
        int(&it, "visits"),
        201,
        "依次：闭区间含两角共 2、null rect 清空重建共 0、Counted 收满 1"
    );
}

/// 矩形族的过滤面：GetFilterUnit = 当前候选（与 InRange 同槽），
/// 只有过滤通过者入组
#[test]
fn enum_in_rect_filter_sees_filter_unit() {
    let it = load(
        "
globals
group g = null
rect r = null
unit a = null
unit b = null
integer visits = 0
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function OnlyMarked takes nothing returns boolean
return GetUnitUserData(GetFilterUnit()) == 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set r = Rect(0.0, 0.0, 100.0, 100.0)
set a = CreateUnit(Player(0), 'hfoo', 10.0, 10.0, 0.0)
set b = CreateUnit(Player(0), 'hfoo', 20.0, 20.0, 0.0)
call SetUnitUserData(a, 1)
call GroupEnumUnitsInRect(g, r, Filter(function OnlyMarked))
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(int(&it, "visits"), 1, "只收过滤通过的 a");
}

/// GroupEnumUnitsOfType 族：unitname 是 4CC 文本，逐字节比类型码——
/// 类型不同不收、长度≠4 与大小写不同一律空（假设档），Counted 收满即停
#[test]
fn enum_units_of_type_fourcc_matching() {
    let it = load(
        "
globals
group g = null
integer visits = 0
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
call CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 10.0, 0.0, 0.0)
call CreateUnit(Player(0), 'hrif', 20.0, 0.0, 0.0)
call GroupEnumUnitsOfType(g, \"hfoo\", null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsOfType(g, \"hrif\", null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsOfType(g, \"hfo\", null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsOfType(g, \"Hfoo\", null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsOfTypeCounted(g, \"hfoo\", null, 1)
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(
        int(&it, "visits"),
        2_1_0_0_1,
        "依次：hfoo 2、hrif 1、长度 3 空 0、大小写不同空 0、Counted 收满 1"
    );
}

/// GroupEnumUnitsInRangeOfLoc 族：圆心由 location 表给，半径判据与
/// InRange 同规（3-4-5 边界含等号）；null location = 空组
#[test]
fn enum_units_in_range_of_loc() {
    let it = load(
        "
globals
group g = null
location loc = null
integer visits = 0
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set loc = Location(0.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 3.0, 4.0, 0.0)
call CreateUnit(Player(0), 'hfoo', 10.0, 0.0, 0.0)
call GroupEnumUnitsInRangeOfLoc(g, loc, 5.0, null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsInRangeOfLoc(g, null, 5.0, null)
call ForGroup(g, function Count)
set visits = visits * 10
call GroupEnumUnitsInRangeOfLocCounted(g, loc, 5.0, null, 1)
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(
        int(&it, "visits"),
        201,
        "依次：r=5 含 3-4-5 边界共 2、null location 清空为 0、Counted 收满 1"
    );
}

/// KillUnit ≠ RemoveUnit 的枚举面：死单位仍在枚举里，移除单位永不在
#[test]
fn dead_units_enum_removed_do_not() {
    let it = load(
        "
globals
group g = null
unit u_dead = null
unit u_removed = null
unit u_alive = null
integer visits = 0
endglobals
function Count takes nothing returns nothing
set visits = visits + 1
endfunction
function main takes nothing returns nothing
set g = CreateGroup()
set u_dead = CreateUnit(Player(0), 'hfoo', 1.0, 0.0, 0.0)
set u_removed = CreateUnit(Player(0), 'hfoo', 2.0, 0.0, 0.0)
set u_alive = CreateUnit(Player(0), 'hfoo', 3.0, 0.0, 0.0)
call KillUnit(u_dead)
call RemoveUnit(u_removed)
call GroupEnumUnitsInRange(g, 0.0, 0.0, 10.0, null)
call ForGroup(g, function Count)
endfunction",
    );
    assert_eq!(
        int(&it, "visits"),
        2,
        "死单位仍被枚举（尸体在衰变前可查），移除单位不在"
    );
}

/// 过滤上下文：枚举过滤回调内 GetFilterUnit = 当前候选、按创建序逐个
/// 可见（与 GetEnumUnit 共栈——DotA 1226 处 GetFilterUnit 全在此形状的
/// 过滤器里，零值桩时代拿 null 致过滤器形同虚设，本测试锁死补面语义）
#[test]
fn filter_callback_sees_candidates_via_get_filter_unit() {
    let it = load(
        "
globals
group g = null
unit u1 = null
unit u2 = null
integer u1_id = -1
integer u2_id = -1
integer visits = 0
string seen = \"\"
boolean kept_u1 = false
boolean kept_u2 = false
boolean filter_null_out_of_context = false
endglobals
function OnlyMarked takes nothing returns boolean
set visits = visits + 1
set seen = seen + I2S(GetHandleId(GetFilterUnit()))
return GetUnitUserData(GetFilterUnit()) == 1
endfunction
function main takes nothing returns nothing
set filter_null_out_of_context = GetFilterUnit() == null
set g = CreateGroup()
set u1 = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set u2 = CreateUnit(Player(0), 'hfoo', 1.0, 0.0, 0.0)
set u1_id = GetHandleId(u1)
set u2_id = GetHandleId(u2)
call SetUnitUserData(u2, 1)
call GroupEnumUnitsInRange(g, 0.0, 0.0, 10.0, Filter(function OnlyMarked))
set kept_u1 = IsUnitInGroup(u1, g)
set kept_u2 = IsUnitInGroup(u2, g)
endfunction",
    );
    assert_eq!(
        it.global("filter_null_out_of_context"),
        Some(&Value::Bool(true)),
        "上下文外读 GetFilterUnit = null（constant native 零值语义）"
    );
    assert_eq!(int(&it, "visits"), 2, "两个候选都进了过滤回调");
    assert_eq!(
        it.global("seen"),
        Some(&Value::Str(
            format!("{}{}", id(&it, "u1"), id(&it, "u2")).into()
        )),
        "候选按创建序经 GetFilterUnit 可见"
    );
    assert_eq!(
        it.global("kept_u1"),
        Some(&Value::Bool(false)),
        "未标记的被过滤掉"
    );
    assert_eq!(
        it.global("kept_u2"),
        Some(&Value::Bool(true)),
        "标记的按 GetFilterUnit 判定保留"
    );
}
