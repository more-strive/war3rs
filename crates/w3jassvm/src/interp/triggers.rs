//! 触发器 native（common.j Trigger API 的计时器事件子集 + boolexpr 绑定）。
//!
//! 语义锁（语料实证，非臆测）：
//! - **TriggerEvaluate 只求值条件并返回是否通过，不跑动作**——铁证
//!   Blizzard.j:661 `ConditionalTriggerExecute`：`if TriggerEvaluate(trig)
//!   then call TriggerExecute(trig)`，若 Evaluate 顺带跑动作该函数会把动作跑两遍；
//! - **TriggerExecute 直接跑动作，不看条件**——同上函数把两步分开调；
//! - 条件 = 按加入序 AND（boolexpr 包装，Filter/Condition 绑定 code）。
//!
//! 事件面本期接两族：计时器族在本域（TriggerRegisterTimerEvent 内置计时器
//! /TriggerRegisterTimerExpireEvent 挂用户计时器）；单位事件族（Convert*
//! 常量 + Register[Unit|PlayerUnit]Event + 死亡同步触发）在 events 域。
//! 其余 Register*（玩家/区域…）留签名零值桩，事件体系随 w3sim 接入再补。
//!
//! **假设而非实证**（记此处待定案）：事件触发过 enabled 门，而脚本直调
//! TriggerEvaluate/TriggerExecute 不过（引擎的 enable 检查在事件分发路径）；
//! ResetTrigger 重置 eval/exec 计数；DestroyBoolExpr/DestroyCondition/
//! DestroyFilter 为空操作（1.23+ boolexpr 引擎缓存，社区共识）。

use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 命中触发器域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateTrigger" => {
            let h = it.alloc_handle();
            it.sched.add_trigger(h);
            r(Value::Handle(h))
        }
        "DestroyTrigger" => {
            if let Some(h) = handle(0) {
                it.sched.remove_trigger(h);
            }
            r(Value::Null)
        }
        "ResetTrigger" => {
            if let Some(t) = it.sched.trigger_mut(handle(0)?) {
                t.eval_count = 0;
                t.exec_count = 0;
            }
            r(Value::Null)
        }
        "EnableTrigger" | "DisableTrigger" => {
            if let Some(t) = it.sched.trigger_mut(handle(0)?) {
                t.enabled = name == "EnableTrigger";
            }
            r(Value::Null)
        }
        "IsTriggerEnabled" => r(Value::Bool(
            handle(0).is_some_and(|h| it.sched.trigger_enabled(h)),
        )),
        "TriggerWaitOnSleeps" => {
            if let Some(t) = it.sched.trigger_mut(handle(0)?) {
                t.wait_on_sleeps = args.get(1).is_some_and(Value::as_bool);
            }
            r(Value::Null)
        }
        "IsTriggerWaitOnSleeps" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.sched.trigger(h))
                .is_some_and(|t| t.wait_on_sleeps),
        )),
        "TriggerAddAction" => {
            let g = handle(0)?;
            let Some(code) = args.get(1).and_then(Value::as_code) else {
                return r(Value::Null); // null 动作函数：不挂条目（防御）
            };
            let ah = it.alloc_handle();
            if let Some(t) = it.sched.trigger_mut(g) {
                t.actions.push((ah, code));
                r(Value::Handle(ah))
            } else {
                r(Value::Null)
            }
        }
        "TriggerRemoveAction" => {
            if let (Some(g), Some(ah)) = (handle(0), handle(1)) {
                if let Some(t) = it.sched.trigger_mut(g) {
                    t.actions.retain(|(h, _)| *h != ah);
                }
            }
            r(Value::Null)
        }
        "TriggerClearActions" => {
            if let Some(t) = it.sched.trigger_mut(handle(0)?) {
                t.actions.clear();
            }
            r(Value::Null)
        }
        "TriggerAddCondition" => {
            let g = handle(0)?;
            // boolexpr 句柄必须先经 Filter/Condition 绑定；未绑定（含 null）不挂条目
            let Some(code) = handle(1).and_then(|b| it.sched.boolexpr(b)) else {
                return r(Value::Null);
            };
            let ch = it.alloc_handle();
            if let Some(t) = it.sched.trigger_mut(g) {
                t.conditions.push((ch, code));
                r(Value::Handle(ch))
            } else {
                r(Value::Null)
            }
        }
        "TriggerRemoveCondition" => {
            if let (Some(g), Some(ch)) = (handle(0), handle(1)) {
                if let Some(t) = it.sched.trigger_mut(g) {
                    t.conditions.retain(|(h, _)| *h != ch);
                }
            }
            r(Value::Null)
        }
        "TriggerClearConditions" => {
            if let Some(t) = it.sched.trigger_mut(handle(0)?) {
                t.conditions.clear();
            }
            r(Value::Null)
        }
        // 动态函数执行（TriggerExecute 的串名变体）：立即按名调零参函数。
        // DotA 模式系统全靠它——PMI(名,模式旗标) → ExecuteFunc(名) 分派
        // 各模式的启动函数（WS2/AP、WM2/AR…），零桩下整族静默空转
        "ExecuteFunc" => {
            let ret = match args.first() {
                Some(Value::Str(s)) => it.call_code(s, _line).map(|_| Value::Null),
                _ => Ok(Value::Null), // 非串参：引擎同判错，这里防御零值
            };
            Some(ret)
        }
        "TriggerEvaluate" => {
            let g = handle(0)?;
            Some(evaluate(it, g).map(Value::Bool))
        }
        // TriggerExecuteWait 对 TriggerExecute 加"等睡眠"语义；解释器单线程无睡眠，
        // 直接等价 TriggerExecute（TriggerSleepAction 仍是桩，见模块注释）
        "TriggerExecute" | "TriggerExecuteWait" => {
            let g = handle(0)?;
            Some(execute(it, g).map(|_| Value::Null))
        }
        "TriggerRegisterTimerEvent" => {
            let g = handle(0)?;
            let timeout = args.get(1).map_or(0.0, Value::as_num);
            let periodic = args.get(2).is_some_and(Value::as_bool);
            let th = it.alloc_handle(); // 内置计时器（不对脚本暴露句柄语义）
            it.sched.add_internal_timer(th, g, timeout, periodic);
            if let Some(t) = it.sched.trigger_mut(g) {
                t.own_timers.push(th);
            }
            // event 是独立句柄对象（引擎同理；我们只分配不绑定——事件反注册是 DestroyTrigger 的活）
            r(Value::Handle(it.alloc_handle()))
        }
        "TriggerRegisterTimerExpireEvent" => {
            let g = handle(0)?;
            let th = handle(1)?;
            let Some(t) = it.sched.timer_mut(th) else {
                return r(Value::Null);
            };
            t.expire_triggers.push(g);
            r(Value::Handle(it.alloc_handle()))
        }
        "GetTriggeringTrigger" => r(it
            .sched
            .triggering_trigger()
            .map_or(Value::Null, Value::Handle)),
        "GetTriggerEvalCount" => r(Value::Int(
            handle(0)
                .and_then(|h| it.sched.trigger(h))
                .map_or(0, |t| t.eval_count),
        )),
        "GetTriggerExecCount" => r(Value::Int(
            handle(0)
                .and_then(|h| it.sched.trigger(h))
                .map_or(0, |t| t.exec_count),
        )),
        // boolexpr 绑定：Filter/Condition 把 code 包进句柄；Destroy 系是空操作
        "Filter" | "Condition" => {
            let h = it.alloc_handle();
            if let Some(code) = args.first().and_then(Value::as_code) {
                it.sched.add_boolexpr(h, code);
                r(Value::Handle(h))
            } else {
                r(Value::Null)
            }
        }
        "DestroyBoolExpr" | "DestroyCondition" | "DestroyFilter" => r(Value::Null),
        _ => None,
    }
}

/// 事件触发路径：enabled 门 → 条件 AND → 动作（eval/exec 计数各走各的入口）
pub(crate) fn fire(it: &mut super::Interp<'_>, g: Handle) -> Result<(), ExecError> {
    if !it.sched.trigger_enabled(g) {
        return Ok(());
    }
    if evaluate(it, g)? {
        execute(it, g)?;
    }
    Ok(())
}

/// 只求值条件（Blizzard.j:661 语义：不跑动作）。条件集为空 = 通过
pub(crate) fn evaluate(it: &mut super::Interp<'_>, g: Handle) -> Result<bool, ExecError> {
    let Some(t) = it.sched.trigger(g) else {
        return Ok(false); // 已销毁：不通过、不计数
    };
    let conds: Vec<Rc<str>> = t.conditions.iter().map(|(_, c)| c.clone()).collect();
    it.sched.bump_eval(g);
    for c in &conds {
        // 条件函数签名 boolean——错型返回已被 call 零化成 false，这里再防御一层
        if !matches!(it.call_code(c, 0)?, Value::Bool(true)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 直接跑动作（不看条件；按加入序）
pub(crate) fn execute(it: &mut super::Interp<'_>, g: Handle) -> Result<(), ExecError> {
    let Some(t) = it.sched.trigger(g) else {
        return Ok(());
    };
    let actions: Vec<Rc<str>> = t.actions.iter().map(|(_, a)| a.clone()).collect();
    it.sched.bump_exec(g);
    for a in &actions {
        it.call_code(a, 0)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const NATIVES: &str = "
native CreateTimer takes nothing returns timer
native TimerStart takes timer whichTimer, real timeout, boolean periodic, code handlerFunc returns nothing
native DestroyTimer takes timer whichTimer returns nothing
native GetExpiredTimer takes nothing returns timer
native CreateTrigger takes nothing returns trigger
native DestroyTrigger takes trigger whichTrigger returns nothing
native EnableTrigger takes trigger whichTrigger returns nothing
native DisableTrigger takes trigger whichTrigger returns nothing
native IsTriggerEnabled takes trigger whichTrigger returns boolean
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerClearActions takes trigger whichTrigger returns nothing
native TriggerAddCondition takes trigger whichTrigger, boolexpr condition returns triggercondition
native TriggerEvaluate takes trigger whichTrigger returns boolean
native TriggerExecute takes trigger whichTrigger returns nothing
native TriggerRegisterTimerEvent takes trigger whichTrigger, real timeout, boolean periodic returns event
native TriggerRegisterTimerExpireEvent takes trigger whichTrigger, timer t returns event
native Condition takes code func returns conditionfunc
native Filter takes code func returns filterfunc
native GetTriggeringTrigger takes nothing returns trigger
native GetTriggerEvalCount takes trigger whichTrigger returns integer
native GetTriggerExecCount takes trigger whichTrigger returns integer
native GetHandleId takes handle h returns integer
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

    /// Blizzard.j:661 语义锁：Evaluate 只跑条件、Execute 只跑动作，
    /// ConditionalTriggerExecute 的两步组合跑且只跑一遍动作
    #[test]
    fn evaluate_and_execute_are_separate() {
        let it = load(
            "
globals
trigger t = null
trigger tf = null
integer acts = 0
integer conds = 0
boolean ev = false
endglobals
function Act takes nothing returns nothing
    set acts = acts + 1
endfunction
function CondFalse takes nothing returns boolean
    set conds = conds + 1
    return false
endfunction
function main takes nothing returns nothing
    set t = CreateTrigger()
    call TriggerAddAction(t, function Act)
    set ev = TriggerEvaluate(t)
    call TriggerExecute(t)
    set tf = CreateTrigger()
    call TriggerAddAction(tf, function Act)
    call TriggerAddCondition(tf, Condition(function CondFalse))
    // ConditionalTriggerExecute 的语义（Blizzard.j:661 原样）
    if TriggerEvaluate(tf) then
        call TriggerExecute(tf)
    endif
endfunction",
        );
        assert_eq!(it.global("ev"), Some(&Value::Bool(true)), "空条件集 = 通过");
        assert_eq!(
            int(&it, "acts"),
            1,
            "Evaluate 不跑动作，Execute 跑且假条件拦住第二份"
        );
        assert_eq!(int(&it, "conds"), 1);
    }

    /// TriggerRegisterTimerEvent：到期触发动作；enabled 门拦事件路径；
    /// 动作内 GetTriggeringTrigger = 自身、GetExpiredTimer = null（内置计时器）；
    /// exec 计数只走执行入口
    #[test]
    fn timer_event_fires_respects_enabled_and_context() {
        let mut it = load(
            "
globals
trigger t = null
integer acts = 0
integer trig_id = -1
integer expired_id = -1
integer execs = -1
endglobals
function Act takes nothing returns nothing
    set acts = acts + 1
    set trig_id = GetHandleId(GetTriggeringTrigger())
    set expired_id = GetHandleId(GetExpiredTimer())
    set execs = GetTriggerExecCount(t)
endfunction
function disable_t takes nothing returns nothing
    call DisableTrigger(t)
endfunction
function main takes nothing returns nothing
    set t = CreateTrigger()
    call TriggerAddAction(t, function Act)
    call TriggerRegisterTimerEvent(t, 0.5, true)
endfunction",
        );
        let want = match it.global("t") {
            Some(Value::Handle(h)) => h.0 as i32,
            o => panic!("{o:?}"),
        };
        it.advance_clock(0.25).unwrap();
        assert_eq!(int(&it, "acts"), 0, "未到期");
        it.advance_clock(0.25).unwrap();
        assert_eq!(int(&it, "acts"), 1, "到期触发");
        assert_eq!(int(&it, "trig_id"), want, "动作内取到自身触发器");
        assert_eq!(
            int(&it, "expired_id"),
            0,
            "内置计时器：GetExpiredTimer 答 null"
        );
        assert_eq!(int(&it, "execs"), 1, "exec 计数先加再跑动作");
        it.call("disable_t").unwrap();
        it.advance_clock(1.0).unwrap();
        assert_eq!(int(&it, "acts"), 1, "enabled 门拦住事件路径");
    }

    /// TriggerRegisterTimerExpireEvent + TimerStart(null handler)：
    /// Blizzard.j 队列执行超时计时器的用法；动作内 GetExpiredTimer = 该计时器
    #[test]
    fn expire_event_with_null_handler_fires() {
        let mut it = load(
            "
globals
timer t = null
trigger g = null
integer acts = 0
integer expired_id = -1
endglobals
function Act takes nothing returns nothing
    set acts = acts + 1
    set expired_id = GetHandleId(GetExpiredTimer())
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    set g = CreateTrigger()
    call TriggerAddAction(g, function Act)
    call TriggerRegisterTimerExpireEvent(g, t)
    call TimerStart(t, 0.3, false, null)
endfunction",
        );
        let want = match it.global("t") {
            Some(Value::Handle(h)) => h.0 as i32,
            o => panic!("{o:?}"),
        };
        it.advance_clock(0.3).unwrap();
        assert_eq!(
            int(&it, "acts"),
            1,
            "null handler 计时器照样驱动 expire 事件"
        );
        assert_eq!(
            int(&it, "expired_id"),
            want,
            "expire 事件的 GetExpiredTimer = 该计时器"
        );
    }

    /// DestroyTrigger 拆除内置计时器（周期事件不再触发）；对已销毁触发器
    /// 直调 TriggerExecute 空转不报错
    #[test]
    fn destroy_disarms_events_and_direct_calls() {
        let mut it = load(
            "
globals
trigger t = null
integer acts = 0
endglobals
function Act takes nothing returns nothing
    set acts = acts + 1
endfunction
function main takes nothing returns nothing
    set t = CreateTrigger()
    call TriggerAddAction(t, function Act)
    call TriggerRegisterTimerEvent(t, 0.1, true)
    call TriggerExecute(t)
    call DestroyTrigger(t)
    call TriggerExecute(t)
endfunction",
        );
        assert_eq!(int(&it, "acts"), 1, "销毁前直调有效，销毁后空转");
        it.advance_clock(1.0).unwrap();
        assert_eq!(int(&it, "acts"), 1, "内置计时器随触发器拆除");
    }

    /// 时间事件参与执行后的确定性：同脚本两次完整跑（含泵），全局快照逐值相同
    #[test]
    fn evented_execution_is_deterministic() {
        let script = "
native I2S takes integer i returns string
globals
timer t = null
trigger g = null
integer hits = 0
integer order = 0
string log = \"\"
endglobals
function OnTimer takes nothing returns nothing
    set hits = hits + 1
endfunction
function Act takes nothing returns nothing
    set order = order * 10 + hits
    set log = log + I2S(hits)
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    call TimerStart(t, 0.25, true, function OnTimer)
    set g = CreateTrigger()
    call TriggerAddAction(g, function Act)
    call TriggerRegisterTimerEvent(g, 0.5, true)
endfunction
";
        let prog = w3jass::parse(&format!("{NATIVES}\n{script}")).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let run_once = || {
            let mut it = Interp::new();
            it.load(units);
            it.init_globals().unwrap();
            it.call("main").unwrap();
            for _ in 0..6 {
                it.advance_clock(0.25).unwrap();
            }
            it.global_snapshot()
        };
        let s1 = run_once();
        let s2 = run_once();
        assert_eq!(s1, s2, "同脚本同泵序列，快照必须逐值相同");
        // 且确实在跑（计时器 6 次、触发器 3 次，log 逐位可推）
        let log = s1.iter().find(|(k, _)| k == "log").expect("log 在");
        assert_eq!(
            log.1,
            Value::Str("135".into()),
            "0.5s/1.0s/1.5s 三次事件：周期计时器重布防拿新布防序，排在同刻的内置事件之后，
             故事件看到的 hits 是 1/3/5（重布防后触发 = 后布防后触发，规则自洽）"
        );
    }
}
