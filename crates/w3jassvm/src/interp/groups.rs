//! 组容器 native（common.j Group API 的无单位枚举子集）。
//!
//! 语义锁（语料实证，1.26 签名照抄）：
//! - **GroupAddUnit/GroupRemoveUnit 返回 nothing**（后来版本的 boolean 是
//!   社区扩展臆测，1.26 common.j 签名如此）；
//! - 组是**有序集合**：去重、加入序即枚举序、FirstOfGroup = 首位；
//! - **ForGroup 枚举开始时锁定快照**：回调里移除的成员本轮仍被访问、
//!   新加的本轮不可见——引擎行为（社区实测；否则 `GroupRemoveUnit(g,
//!   GetEnumUnit())` 这类遍历清除惯用法会漏访或重访）。
//!
//! 单位域已入表（interp::units），枚举按创建序——本域承接其枚举面：
//! **GroupEnumUnitsOfPlayer / GroupEnumUnitsInRange[Counted]**（重建语义
//! 与 ForceEnumPlayers 同制：先清空 → 候选逐个过 filter → 收满即停，
//! 过滤回调内 GetEnumUnit/GetFilterUnit = 当前候选）。OfType 要单位名
//! （objdata 元数据）、
//! InRect*/OfLoc* 要几何域（rect/location 表）、Selected 要选区状态——留桩。
//!
//! **假设而非实证**（记此处待定案）：null/已销毁组的一切操作空转不报错；
//! DestroyGroup 后句柄立即失效（不做引擎的句柄复用窗口）；半径判据 =
//! 平方距离 ≤ r²（含边界等号，r<0 空、r=0 恰圆心）。

use std::rc::Rc;

use super::sched::EnumCtx;
use crate::value::{Handle, Value};
use crate::ExecError;

/// 命中组域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateGroup" => {
            let h = it.alloc_handle();
            it.sched.groups.create(h);
            r(Value::Handle(h))
        }
        "DestroyGroup" => {
            if let Some(h) = handle(0) {
                it.sched.groups.destroy(h);
            }
            r(Value::Null)
        }
        "GroupAddUnit" => {
            if let (Some(g), Some(u)) = (handle(0), handle(1)) {
                it.sched.groups.add(g, u);
            }
            r(Value::Null)
        }
        "GroupRemoveUnit" => {
            if let (Some(g), Some(u)) = (handle(0), handle(1)) {
                it.sched.groups.remove(g, u);
            }
            r(Value::Null)
        }
        "GroupClear" => {
            if let Some(g) = handle(0) {
                it.sched.groups.clear(g);
            }
            r(Value::Null)
        }
        "FirstOfGroup" => r(handle(0)
            .and_then(|g| it.sched.groups.first(g))
            .map_or(Value::Null, Value::Handle)),
        "IsUnitInGroup" => {
            let (u, g) = (handle(0), handle(1));
            let hit = match (u, g) {
                (Some(u), Some(g)) => it.sched.groups.contains(g, u),
                _ => false,
            };
            r(Value::Bool(hit))
        }
        // 枚举/过滤上下文共栈（EnumCtx 同一槽：过滤回调内 GetFilterUnit =
        // 当前候选，与 ForGroup 内 GetEnumUnit = 当前成员——假设档：引擎侧
        // 两 native 是否分槽未证，真图用法各居其位，语义面等价）
        "GetEnumUnit" | "GetFilterUnit" => {
            r(it.sched.enum_unit().map_or(Value::Null, Value::Handle))
        }
        "GroupEnumUnitsOfPlayer" => {
            let g = handle(0)?;
            let p = handle(1)?;
            let filter = handle(2).and_then(|b| it.sched.boolexpr(b));
            let cands = it.units.of_player(p);
            Some(enum_units(it, g, cands, filter, None).map(|_| Value::Null))
        }
        "GroupEnumUnitsInRange" | "GroupEnumUnitsInRangeCounted" => {
            let g = handle(0)?;
            let (x, y, radius) = (
                args.get(1).map_or(0.0, Value::as_num),
                args.get(2).map_or(0.0, Value::as_num),
                args.get(3).map_or(0.0, Value::as_num),
            );
            let filter = handle(4).and_then(|b| it.sched.boolexpr(b));
            let cands = it.units.in_range(x, y, radius);
            let limit = (name == "GroupEnumUnitsInRangeCounted").then(|| match args.get(5) {
                Some(Value::Int(i)) => *i,
                _ => 0,
            });
            Some(enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        "ForGroup" => {
            let g = handle(0)?;
            // null 回调：空转（与引擎"不调"一致）
            let Some(code) = args.get(1).and_then(Value::as_code) else {
                return r(Value::Null);
            };
            Some(for_group(it, g, &code).map(|_| Value::Null))
        }
        _ => None,
    }
}

/// 枚举组成员逐个跑回调（快照制见模块注释）；空组/已销毁组 = 一次不跑。
/// 回调内错误原样上抛（枚举栈先弹再抛，不留悬挂上下文）
fn for_group(it: &mut super::Interp<'_>, g: Handle, code: &Rc<str>) -> Result<(), ExecError> {
    let Some(members) = it.sched.groups.snapshot(g) else {
        return Ok(());
    };
    for u in members {
        it.sched.push_enum(EnumCtx {
            unit: Some(u),
            player: None,
            ..Default::default()
        });
        let r = it.call_code(code, 0);
        it.sched.pop_enum();
        r?;
    }
    Ok(())
}

/// 重建组：清空 → 候选（调用方按判据取好的创建序快照）逐个过 filter
/// （null = 全过）→ 收满 limit 即停。过滤回调内 GetEnumUnit = 当前候选。
/// 候选判据按域给：OfPlayer/InRange 在本域，InRect/OfLoc 在几何域
pub(crate) fn enum_units(
    it: &mut super::Interp<'_>,
    g: Handle,
    cands: Vec<Handle>,
    filter: Option<Rc<str>>,
    limit: Option<i32>,
) -> Result<(), ExecError> {
    it.sched.groups.clear(g);
    let mut added = 0i32;
    for u in cands {
        if limit.is_some_and(|cap| added >= cap) {
            break;
        }
        if let Some(code) = &filter {
            it.sched.push_enum(EnumCtx {
                unit: Some(u),
                player: None,
                ..Default::default()
            });
            let r = it.call_code(code, 0);
            it.sched.pop_enum();
            // 错型返回已被函数边界零化成 false，这里只认真布尔
            if !matches!(r?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.groups.add(g, u);
        added += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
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
}
