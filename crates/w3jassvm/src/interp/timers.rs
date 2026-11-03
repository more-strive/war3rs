//! 计时器 native（common.j "Timer API" 全集，签名逐条对照 1.26 语料）：
//! CreateTimer / DestroyTimer / TimerStart / TimerGetElapsed /
//! TimerGetRemaining / TimerGetTimeout / PauseTimer / ResumeTimer /
//! GetExpiredTimer。
//!
//! 状态与到期语义在 [`super::sched`]；本文件只做参数落地与句柄分配。
//! 计时器 native 永不报 JASS 错误（引擎同理）：坏句柄一律防御性空转/回零。

use crate::value::Value;

/// 命中计时器 native → Some(结果)；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, crate::ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateTimer" => {
            let h = it.alloc_handle();
            it.sched.add_timer(h);
            r(Value::Handle(h))
        }
        "DestroyTimer" => {
            if let Some(h) = handle(0) {
                it.sched.remove_timer(h);
            }
            r(Value::Null)
        }
        // handlerFunc 可为 null（Blizzard.j 队列执行超时计时器即此用法）：照常布防，到期不调代码
        "TimerStart" => {
            if let Some(h) = handle(0) {
                let timeout = args.get(1).map_or(0.0, Value::as_num);
                let periodic = args.get(2).is_some_and(Value::as_bool);
                let handler = args.get(3).and_then(Value::as_code);
                it.sched.timer_start(h, timeout, periodic, handler);
            }
            r(Value::Null)
        }
        "TimerGetElapsed" => r(Value::Real(
            handle(0).map_or(0.0, |h| it.sched.timer_elapsed(h)),
        )),
        "TimerGetRemaining" => r(Value::Real(
            handle(0).map_or(0.0, |h| it.sched.timer_remaining(h)),
        )),
        "TimerGetTimeout" => r(Value::Real(
            handle(0).map_or(0.0, |h| it.sched.timer_timeout(h)),
        )),
        "PauseTimer" => {
            if let Some(h) = handle(0) {
                it.sched.pause_timer(h);
            }
            r(Value::Null)
        }
        "ResumeTimer" => {
            if let Some(h) = handle(0) {
                it.sched.resume_timer(h);
            }
            r(Value::Null)
        }
        "GetExpiredTimer" => r(it.sched.expired_timer().map_or(Value::Null, Value::Handle)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    /// common.j Timer API 原签名（测试脚本按真实装载声明）
    const NATIVES: &str = "
native CreateTimer takes nothing returns timer
native DestroyTimer takes timer whichTimer returns nothing
native TimerStart takes timer whichTimer, real timeout, boolean periodic, code handlerFunc returns nothing
native TimerGetElapsed takes timer whichTimer returns real
native TimerGetRemaining takes timer whichTimer returns real
native TimerGetTimeout takes timer whichTimer returns real
native PauseTimer takes timer whichTimer returns nothing
native ResumeTimer takes timer whichTimer returns nothing
native GetExpiredTimer takes nothing returns timer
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

    fn real(it: &Interp<'_>, name: &str) -> f32 {
        match it.global(name) {
            Some(Value::Real(r)) => *r,
            o => panic!("{name} 应为实数，实际 {o:?}"),
        }
    }

    fn str_of(it: &Interp<'_>, name: &str) -> String {
        match it.global(name) {
            Some(Value::Str(s)) => s.to_string(),
            o => panic!("{name} 应为字符串，实际 {o:?}"),
        }
    }

    /// 单次计时器：半程不响、到点响一次、过期不重响；
    /// GetExpiredTimer 在 handler 内取到自身，handler 外为 null
    #[test]
    fn one_shot_fires_once_with_expired_timer() {
        let mut it = load(
            "
globals
timer t = null
integer fired = 0
integer self_id = -1
endglobals
function OnTick takes nothing returns nothing
    set fired = fired + 1
    set self_id = GetHandleId(GetExpiredTimer())
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    call TimerStart(t, 0.5, false, function OnTick)
endfunction",
        );
        let want = match it.global("t") {
            Some(Value::Handle(h)) => h.0 as i32,
            o => panic!("{o:?}"),
        };
        it.advance_clock(0.25).unwrap();
        assert_eq!(int(&it, "fired"), 0, "半程不响");
        it.advance_clock(0.25).unwrap();
        assert_eq!(int(&it, "fired"), 1, "到点响一次");
        assert_eq!(int(&it, "self_id"), want, "handler 内取到自身句柄");
        it.advance_clock(10.0).unwrap();
        assert_eq!(int(&it, "fired"), 1, "过期不重响");

        let mut probe = load(
            "
globals
integer outside_id = -1
endglobals
function main takes nothing returns nothing
    set outside_id = GetHandleId(GetExpiredTimer())
endfunction",
        );
        probe.call("main").unwrap();
        assert_eq!(
            int(&probe, "outside_id"),
            0,
            "handler 外为 null → GetHandleId 0"
        );
    }

    /// 周期计时器：每泵至多一次（引擎循环粒度）、相位无漂移、布防序决胜同刻
    #[test]
    fn periodic_refires_drift_free_with_arm_order() {
        let mut it = load(
            "
globals
string log = \"\"
endglobals
function A takes nothing returns nothing
    set log = log + \"A\"
endfunction
function B takes nothing returns nothing
    set log = log + \"B\"
endfunction
function main takes nothing returns nothing
    local timer ta = CreateTimer()
    local timer tb = CreateTimer()
    call TimerStart(ta, 0.5, true, function A)
    call TimerStart(tb, 0.5, true, function B)
endfunction",
        );
        for _ in 0..4 {
            it.advance_clock(0.5).unwrap();
        }
        assert_eq!(str_of(&it, "log"), "ABABABAB", "同刻按布防序");
        // 大步长（dt=1.0 > timeout=0.5）也只补一次/泵，但相位保持 0.5 的整数倍
        it.advance_clock(1.0).unwrap();
        assert_eq!(str_of(&it, "log"), "ABABABABAB", "每泵至多补一次");
    }

    /// 回调内重布防：本泵不触发（快照制），下一泵照常
    #[test]
    fn rearm_inside_handler_waits_next_pump() {
        let mut it = load(
            "
globals
integer fired = 0
timer t = null
endglobals
function OnTick takes nothing returns nothing
    set fired = fired + 1
    call TimerStart(t, 0.0, false, function OnTick)
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    call TimerStart(t, 0.0, false, function OnTick)
endfunction",
        );
        it.advance_clock(0.05).unwrap();
        assert_eq!(int(&it, "fired"), 1, "泵内重布防不自旋");
        it.advance_clock(0.05).unwrap();
        assert_eq!(int(&it, "fired"), 2, "下一泵照常触发");
    }

    /// 暂停：elapsed/remaining 冻结；恢复后整体顺延；到期时 elapsed 恰为 timeout
    #[test]
    fn pause_freezes_and_resume_shifts() {
        let mut it = load(
            "
globals
timer t = null
real el = -1.0
real rem = -1.0
integer fired = 0
endglobals
function OnTick takes nothing returns nothing
    set fired = fired + 1
endfunction
function probe takes nothing returns nothing
    set el = TimerGetElapsed(t)
    set rem = TimerGetRemaining(t)
endfunction
function do_pause takes nothing returns nothing
    call PauseTimer(t)
endfunction
function do_resume takes nothing returns nothing
    call ResumeTimer(t)
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    call TimerStart(t, 1.0, false, function OnTick)
endfunction",
        );
        it.advance_clock(0.4).unwrap();
        it.call("do_pause").unwrap();
        it.advance_clock(0.5).unwrap();
        it.call("probe").unwrap();
        assert_eq!(real(&it, "el"), 0.4, "暂停后 elapsed 冻结");
        assert_eq!(real(&it, "rem"), 0.6, "暂停后 remaining 冻结");
        assert_eq!(int(&it, "fired"), 0);
        it.call("do_resume").unwrap();
        it.advance_clock(0.6).unwrap();
        assert_eq!(int(&it, "fired"), 1, "顺延后到点触发");
        it.call("probe").unwrap();
        assert_eq!(real(&it, "el"), 1.0, "elapsed 不含暂停区间");
        assert_eq!(real(&it, "rem"), 0.0);
    }

    /// 销毁的计时器不再触发、查询回零；TimerGetTimeout 在过期后仍报最近布防值
    #[test]
    fn destroyed_and_bad_handles_are_inert() {
        let mut it = load(
            "
globals
timer t = null
integer fired = 0
real el = -1.0
real to = -1.0
endglobals
function OnTick takes nothing returns nothing
    set fired = fired + 1
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    call TimerStart(t, 0.5, false, function OnTick)
    call DestroyTimer(t)
    set el = TimerGetElapsed(t)
    call TimerStart(null, 1.0, false, null)
endfunction",
        );
        it.advance_clock(1.0).unwrap();
        assert_eq!(int(&it, "fired"), 0);
        assert_eq!(real(&it, "el"), 0.0);

        let mut live = load(
            "
globals
timer t = null
real to = -1.0
endglobals
function OnTick takes nothing returns nothing
endfunction
function probe_to takes nothing returns nothing
    set to = TimerGetTimeout(t)
endfunction
function main takes nothing returns nothing
    set t = CreateTimer()
    call TimerStart(t, 2.0, false, function OnTick)
endfunction",
        );
        live.advance_clock(3.0).unwrap();
        live.call("probe_to").unwrap();
        assert_eq!(
            real(&live, "to"),
            2.0,
            "过期后 TimerGetTimeout 报最近布防值"
        );
    }
}
