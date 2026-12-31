//! GameTick 执行域 e2e（E-0231 事实G/J/K+E-0211 增补P/Q 消费，2026-11-16 刀2）：
//! JASS 脚本经 0x15 native 真注册 → GameTick 泵 → 族1 到期 fire → 分发站 →
//! 点火（M① 真评估）→ 动作环 → **帧栈真实执行**（全局副作用+ctx 槽 5 读回）。

#![allow(dead_code)]

mod common;
use war3::script_runtime::compiler;

use war3::jass::stream::load_stream;
use war3::jass::EXIT_COMPLETED;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::stream_vm::VmExit;
use war3::script_runtime::tick_exec::{
    FireTarget, TickExecCore, TickExecDomain, TriggerJournalOp, TIMER_HANDLE_BASE,
};
use war3::script_runtime::trigger_events::{DispatchOutcome, KEY_TIMER_EVENT};
use war3::tick_consumers::{FamilyCallback, TimerDomain};

fn compile(src: &str) -> compiler::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    out
}

/// 装配件（所有权件——CompiledProgram 全借用形：程序件经 [`Assembled::program`]
/// 租借，装载遍产物归本件持有）。
struct Assembled<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled<'_> {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

fn assemble<'a>(out: &'a compiler::CompileOutput) -> Assembled<'a> {
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    Assembled {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

/// 装配执行域+跑 `<init>`（全局初始化）。
fn boot_domain(program: &CompiledProgram<'_>) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    let out = domain.run_named(program, "<init>");
    assert!(matches!(out, boot::RunOutcome::Ran { .. }), "{out:?}");
    domain
}

/// 跑单函数（宿主侧推进面——arming/config 形）。
fn run_fn(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) -> VmExit {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran { result, .. } => result.expect("vm err"),
        other => panic!("{other:?}"),
    }
}

// ===== 1) 链全通：TimerStart→GameTick 泵→fire→帧栈执行+槽 5 读回 =====

/// JASS 侧：TimerStart 挂 handler（写全局 acted+GetExpiredTimer 读回 timer
/// 句柄入全局）；泵推进 0.075s（15ms×5 子步）→ 到期 fire → handler 经帧栈
/// 真实执行（E-0231 事实K 执行链全通）。
#[test]
fn timer_start_fires_handler_through_game_tick() {
    let src = "\
type timer extends handle
globals
    boolean acted = false
    timer expired = null
endglobals
function handler takes nothing returns nothing
    set acted = true
    set expired = GetExpiredTimer()
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 0.05, false, function handler)
endfunction
function read_acted takes nothing returns boolean
    return acted
endfunction
function read_expired takes nothing returns integer
    return GetHandleId(expired)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");
    // 未到期：0.03 帧＝推进支，TIMER-W5 G1 重基平移 due: 0.05 → soft_sub(0.05,0.03)≈0.02。
    let r = domain.on_game_tick(&program, true, false, 0.03);
    assert!(r.fires.is_empty(), "due=now+0.05 未到");
    // 到期子步（TIMER-W5 / TIMER-EV4 G1 主链重基挂接）：0.06 帧 dt=0.03→cand=0.03≥重基后
    // due≈0.02→于 t=0.06（已过 0.05）当帧单发触发（旧「0.06 帧零 fire、0.2 帧才发」系
    // G1 挂接前未平移 due 所致假延迟）。
    let r = domain.on_game_tick(&program, true, false, 0.06);
    assert_eq!(r.fires.len(), 1, "G1：重基后于 t=0.06 当帧单发恰一次");
    let f = &r.fires[0];
    assert!(!f.rearmed, "单发不重臂");
    match f.target {
        Some(FireTarget::Timer { handle }) => assert!(
            (TIMER_HANDLE_BASE..TIMER_HANDLE_BASE + 0x100).contains(&handle),
            "timer 句柄域"
        ),
        other => panic!("目标形态：{other:?}"),
    }
    assert_eq!(f.action_runs.len(), 1, "handlerFunc 一条");
    let exit = f.action_runs[0].1.as_ref().expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED, "帧栈执行完成");
    // handler 副作用：acted=true+expired=fire 现场 timer（槽 5 读回）。
    let acted = run_fn(&mut domain, &program, "read_acted");
    assert_eq!(acted.return_value, Some(1), "handler 未真实执行");
    let expired = run_fn(&mut domain, &program, "read_expired");
    match f.target {
        Some(FireTarget::Timer { handle }) => {
            assert_eq!(expired.return_value, Some(handle), "ctx 槽 5 读回失真")
        }
        _ => unreachable!(),
    }
    // fire 收口后槽 5 清零：再取 GetExpiredTimer=0。
    let r = domain.on_game_tick(&program, true, false, 0.3);
    assert!(r.fires.is_empty(), "单发已回收");
}

// ===== 2) TriggerRegisterTimerEvent 通路：注册→fire→分发站→真评估→动作 =====

/// 无条件触发器（gate kind=AND 族由宿主显式供给=P③/P④ 边界）：注册 0x80204
/// → 到期 → 分发站（ctx 槽 5=隐式源句柄）→ 点火（空条件表 AND 折=1 过 TEST）
/// → 动作经帧栈执行；动作序=添加序（F2 读 F1 副作用）。
#[test]
fn trigger_timer_event_fires_actions_in_order() {
    let src = "\
type trigger extends handle
type timer extends handle
globals
    boolean s1 = false
    boolean s2 = false
endglobals
function A1 takes nothing returns nothing
    set s1 = true
endfunction
function A2 takes nothing returns nothing
    set s2 = s1
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function A1)
    call TriggerAddAction(t, function A2)
    call TriggerRegisterTimerEvent(t, 0.1, false)
endfunction
function read_s2 takes nothing returns boolean
    return s2
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");
    // P③/P④ 边界：双 kind=显式输入（2=AND 族——空表折算=1 过 TEST）。
    let triggers: Vec<i32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    assert_eq!(triggers.len(), 1, "注册恰一条（键 0x80204）");

    let r = domain.on_game_tick(&program, true, false, 0.1);
    assert_eq!(r.fires.len(), 1);
    let f = &r.fires[0];
    assert!(matches!(f.target, Some(FireTarget::Trigger { .. })));
    let Some(DispatchOutcome::Fired(report)) = &f.dispatch else {
        panic!("分发站结果：{:?}", f.dispatch)
    };
    assert!(report.kind_gate_open && report.evaluated && report.eval_passed);
    assert_eq!(report.actions_queued, 2);
    assert_eq!(f.action_runs.len(), 2, "动作环两条");
    for (_, r) in &f.action_runs {
        assert_eq!(r.as_ref().expect("vm err").code, EXIT_COMPLETED);
    }
    // 动作序=添加序：A2 读到 A1 的副作用 → s2=true。
    let s2 = run_fn(&mut domain, &program, "read_s2");
    assert_eq!(s2.return_value, Some(1), "动作序非添加序或未执行");
    // 计数持久（M⑤）：求值 1/执行 1。
    use war3::script_runtime::trigger_host::TrigObj;
    match domain.core.host.object(triggers[0]) {
        Some(TrigObj::Trigger {
            eval_count_058,
            exec_count_05c,
            ..
        }) => {
            assert_eq!(*eval_count_058, 1);
            assert_eq!(*exec_count_05c, 1);
        }
        _ => panic!("触发器在档"),
    }
}

// ===== 3) 周期触发器：重臂续订+kind 门/条件真求值 =====

/// 周期 0.02：到期序按 TIMER-EV2 ②③（空转支收割基=cand、重臂 due=旧 due+
/// period 软加）；条件在档（TriggerAddCondition）→ 真评估（E-0211 增补Z C2：
/// 域层同步调码；旧锚「P② 结构化停 EvalBlocked@0x6f278bb0」被叶求值体闭合
/// 推翻——2026-12-05 改注）。
#[test]
fn periodic_trigger_rearm_and_condition_evaluates() {
    let src = "\
type trigger extends handle
type boolexpr extends handle
type conditionfunc extends handle
globals
    integer hits = 0
endglobals
function A takes nothing returns nothing
    set hits = hits + 1
endfunction
function cond takes nothing returns boolean
    return true
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function A)
    call TriggerRegisterTimerEvent(t, 0.02, true)
endfunction
function arm_cond takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddCondition(t, Condition(function cond))
    call TriggerRegisterTimerEvent(t, 0.02, false)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");
    let triggers: Vec<i32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    // 到期→fire→重臂（TIMER-EV2 ②③ emu E6：重臂 due=soft_add(0.02,0.02)=0.04），
    // 随即 TIMER-W5 G1 重基平移至 soft_sub(0.04, 0.02)=0.02、now_040=0.0。
    let r1 = domain.on_game_tick(&program, true, false, 0.02);
    assert_eq!(r1.fires.len(), 1);
    assert!(r1.fires[0].rearmed, "周期位重臂");
    // TIMER-W5 / TIMER-EV4 G1 主链重基挂接：r2（0.041 帧，dt=0.021→cand=0.021
    // ≥重基后 t1 due 0.02）→t1 于 t=0.041（已过 0.04）当帧二次触发（hits=2），
    // 重臂 due=soft_add(0.02,0.02)=0.04（旧 r2 零 fire 系 G1 挂接前未重基假延迟）。
    let r2 = domain.on_game_tick(&program, true, false, 0.041);
    assert_eq!(
        r2.fires.len(),
        1,
        "G1：空转支 cand=0.021≥重基后 t1 due 0.02 到期"
    );
    let hits = run_fn(&mut domain, &program, "read_hits");
    assert_eq!(hits.return_value, Some(2), "G1：r1+r2 两击＝hits=2");

    // 条件在档＝真求值：cond 返 true→叶 1→AND 折算 1→点火（t2 未挂动作＝动作环空）。
    run_fn(&mut domain, &program, "arm_cond");
    let all: Vec<i32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    let _t2 = *all.last().unwrap();
    // r3 窗（now=0.062）：t2 注册时族钟=0.021（r2 空转支尾）→t2 due=0.041；
    // r3 dt=0.021→cand=0.042：t1（重臂 due 0.04）在前→三击（hits=3）、
    // t2（due≈0.041）条件真点火（零动作）在后。
    let r3 = domain.on_game_tick(&program, true, false, 0.062);
    assert_eq!(r3.fires.len(), 2);
    let f = &r3.fires[0];
    assert_eq!(f.seq, r1.fires[0].seq, "到期序=t1（due 0.04）在前");
    assert!(f.rearmed, "t1 周期重臂续订");
    assert_eq!(f.action_runs.len(), 1, "t1 动作一击");
    let f = &r3.fires[1];
    let Some(DispatchOutcome::Fired(report)) = &f.dispatch else {
        panic!("t2 条件真应点火：{:?}", f.dispatch)
    };
    assert!(
        report.kind_gate_open && report.evaluated && report.eval_passed,
        "{report:?}"
    );
    assert!(f.action_runs.is_empty(), "t2 未挂动作＝动作环空");
    let hits = run_fn(&mut domain, &program, "read_hits");
    assert_eq!(
        hits.return_value,
        Some(3),
        "G1：t1 三击（0.02/0.041/0.062）+t2 零动作"
    );
}

// ===== 4) 门与暂停读数：gate_open=false 零步进；paused 拦截；族2/3/4 形状 =====

#[test]
fn gate_pause_and_non_jass_families() {
    let mut domain = TickExecDomain::new();
    let out = compile("function nop takes nothing returns nothing\nendfunction\n");
    let asm = assemble(&out);
    let program = asm.program();
    // 门拦截：[管理器+0x38]!=0 读数 → 零步进（FUN_6f02efc0 门）。
    let r = domain.on_game_tick(&program, false, false, 0.1);
    assert!(!r.gate_open && r.fires.is_empty());
    assert_eq!(domain.core.timer_domain.families[0].tick_count_044, 0);
    // 暂停位：步进推进照走（[0x40]=[0x48] 尾推+tick 计数）但零 fire。
    domain.core.timer_domain.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 0.01,
            flags_010: 0,
            enabled_012: 1,
            seq_014: 900,
            callback: FamilyCallback::DispatchStation,
            period: 1.0,
            tier: None,
        },
    );
    let r = domain.on_game_tick(&program, true, true, 0.5);
    assert!(r.fires.is_empty(), "暂停位门拦截 fire");
    // TIMER-W4 F1 翻面（TIMER-EV3 ③ EM2＋T6 pair2）：[堆+0x44]++ 在重基体
    // ＝推进支恰 1——暂停帧零累加（旧「含暂停帧」退役）。
    assert_eq!(
        domain.core.timer_domain.families[0].tick_count_044, 0,
        "暂停帧重基 tick 零累加"
    );
    // T6a（E-0231 增补（TIMER-ELAPSED-EV）emu）：暂停门→零步进零 fire 且
    // +0x40 不写（0x6f036e79 jne 直跳尾）——旧读「推进照走」勘误退役。
    assert_eq!(
        domain.core.timer_domain.families[0].now_040, 0.0,
        "暂停帧 +0x40 不写（T6a）"
    );
    // 族3（Behavior Dispatch）：fire=形状记账零执行（非 JASS 面）。
    domain.core.timer_domain.insert(
        2,
        war3::tick_consumers::TimerNode {
            due_04: 0.01,
            flags_010: 0,
            enabled_012: 1,
            seq_014: 901,
            callback: FamilyCallback::VtSlot18,
            period: 1.0,
            tier: None,
        },
    );
    let r = domain.on_game_tick(&program, true, false, 0.6);
    assert_eq!(r.fires.len(), 2, "族0〔due 0.01 到期〕+族3");
    let fam3 = &r.fires[1];
    assert_eq!(fam3.seq, 901);
    assert!(fam3.target.is_none() && fam3.dispatch.is_none() && fam3.action_runs.is_empty());
    // 裸族1 节点（无订阅目标）：fire 无执行（tick_runtime 形状测试面兼容）。
    domain.core.timer_domain.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 0.61,
            flags_010: 0,
            enabled_012: 1,
            seq_014: 902,
            callback: FamilyCallback::Direct,
            period: 1.0,
            tier: None,
        },
    );
    // TIMER-EV2 ②弹出成员归属：空转支收割基=cand（值源>cand 时 due∈(cand,
    // 值源] 零 fire——cand 追上后到期）。0.6 帧 cand=0.1、0.62 帧 cand=0.12
    // 均 <0.61；1.2 帧 dt=0.6→cand=soft_add(0.1,0.6)=0.7≥0.61→fire。
    let r = domain.on_game_tick(&program, true, false, 0.62);
    assert_eq!(
        r.fires.len(),
        0,
        "空转支 cand=0.12<0.61 零 fire（TIMER-EV2 ②）"
    );
    let r = domain.on_game_tick(&program, true, false, 1.2);
    assert_eq!(r.fires.len(), 1, "cand=0.7 追上 due 0.61");
    assert!(r.fires[0].target.is_none() && r.fires[0].action_runs.is_empty());
}

// ===== 5) 未支持 native 结构化失败（禁静默 0 槽） =====

/// 表内未转录体/表外名——两类结构化拒（锚透出），运行中止非静默 0。
///
/// 表内未转录体样板＝桥级台账**现场取样**（[`common::native_ledger`]，
/// GREEN-W 2026-12-03）：此前硬编码的 CaptainAtGoal（E-0330 R79 入桥退役）→
/// FirstOfGroup（E-0327 P4）→DestroyTimer（E-0292）→UnitDamageTarget（E-0318
/// U5）→GetAttacker／ForceEnumAllies（E-0328 R80）每名都在入桥当轮转红——
/// 「当下未取证」是台账属性，不是名的属性。全表清零时该臂 skip 并说明原因。
///
/// TimerGetElapsed 已由 E-0231 增补（JGAP-EV）Q3 落真读数，不再属本测拒面
/// （正向向量见 [`timer_get_elapsed_reads_elapsed_e0231`]）。
#[test]
fn unsupported_natives_fail_structured() {
    use war3::script_runtime::stream_vm::NativeBridge;
    let mut core = TickExecCore::new();
    match common::native_ledger::pick_unsupported() {
        Some(sample) => {
            let err = core.try_call(sample.name, &[]).unwrap_err();
            assert_eq!(err.name, sample.name);
            assert_eq!(err.anchor, sample.anchor, "{} 空参拒锚随取样", sample.name);
            assert_eq!(
                err.anchor,
                war3::jass::native(sample.name).unwrap().fn_va,
                "表内 fn_va 透出"
            );
        }
        None => eprintln!(
            "skip-with-reason: 表内未转录体样板缺席——桥级台账全表零 TableUnsupported\
             （「表内 fn_va 透出」臂本测未覆盖）"
        ),
    }
    let err = core.try_call("NoSuchNative", &[]).unwrap_err();
    assert_eq!(err.anchor, 0, "表外名锚 0");
    // VM 面：TimerGetElapsed 过桥后正常返回（旧 NativeUnsupported 中止面
    // 已由 JGAP-EV Q3 消费闭合——CreateTimer 未启动态＝产品零态 0.0）。
    let src = "type timer extends handle
function f takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerGetElapsed(t)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = TickExecDomain::new();
    match domain.run_named(&program, "f") {
        boot::RunOutcome::Ran { result, .. } => match result {
            Ok(exit) => assert_eq!(exit.code, EXIT_COMPLETED, "VM 正常跑完"),
            Err(e) => panic!("TimerGetElapsed 不应中止：{e:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// TimerGetElapsed（0x6f1f8f50→FUN_6f2148d0）读数（E-0231 增补（JGAP-EV）
/// Q3 定谳）——正常 native 入口四向量：
///
/// - 解析门 miss→0.0（0x6f1f8f50 null→EAX=0 位型）；
/// - 运行支 `soft_sub(timeout, soft_sub(due, now))`：(10, 12.5, 5.25)→2.75；
/// - 暂停支对显式剩余（`+0x50`）外层软减：timeout=10、remaining=4.25→5.75；
/// - 精度向量 (0.3, 0.7, 0.1)：引擎软浮点 f32 真值 0xBE999998
///   （−0.2999999523162842；emu E1b，非 f64 朴素 0xBE99999A）——负结果保留。
#[test]
fn timer_get_elapsed_reads_elapsed_e0231() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};

    let int = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let real = |v: f32| Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    };
    let elapsed = |core: &mut TickExecCore, h: i32| {
        let out = core
            .try_call("TimerGetElapsed", &[h_slot(h)])
            .expect("TimerGetElapsed 在档");
        assert_eq!(out.kind, slot_kind::REAL, "返回型 R");
        f32::from_bits(out.value as u32)
    };

    let mut core = TickExecCore::new();
    // ① 解析门 miss→0.0（0.0f 位型 0x00000000）。
    assert_eq!(
        elapsed(&mut core, 0x7777).to_bits(),
        0x0000_0000,
        "无效句柄→0.0"
    );
    let out = core
        .try_call("TimerGetElapsed", &[])
        .expect("空参＝句柄 0 解析 miss");
    assert_eq!(out.value, 0, "空参→0.0");

    // ② 运行支：CreateTimer→TimerStart(now=2.5,timeout=10)→now=5.25。
    let h = core.try_call("CreateTimer", &[]).unwrap().value;
    core.timer_domain.families[0].now_040 = 2.5;
    core.try_call("TimerStart", &[h_slot(h), real(10.0), int(0), int(0)])
        .expect("TimerStart 在档");
    core.timer_domain.families[0].now_040 = 5.25;
    assert_eq!(
        elapsed(&mut core, h),
        2.75,
        "due=12.5−now=5.25→remaining=7.25"
    );

    // ③ 暂停支：now=0 启动，now=5.75 暂停（显式 remaining=4.25）。
    let p = core.try_call("CreateTimer", &[]).unwrap().value;
    core.timer_domain.families[0].now_040 = 0.0;
    core.try_call("TimerStart", &[h_slot(p), real(10.0), int(0), int(0)])
        .expect("TimerStart 在档");
    core.timer_domain.families[0].now_040 = 5.75;
    core.try_call("PauseTimer", &[h_slot(p)])
        .expect("PauseTimer 在档");
    assert_eq!(elapsed(&mut core, p), 5.75, "timeout=10−remaining=4.25");

    // ④ 精度向量：TimerExtRecord 显式注入 (timeout, due, now)=(0.3,0.7,0.1)。
    let q = core.try_call("CreateTimer", &[]).unwrap().value;
    {
        let rec = core
            .player_trig_geom_mut()
            .timers_units
            .timer_ext
            .entry(q)
            .or_default();
        rec.timeout = 0.3;
        rec.due_time = 0.7;
        rec.running = true;
        rec.paused_remaining = 0.0;
        rec.live_remaining_override = None;
    }
    core.timer_domain.families[0].now_040 = 0.1;
    assert_eq!(
        elapsed(&mut core, q).to_bits(),
        0xBE99_9998,
        "引擎软浮点真值（emu E1b；e0231.md 文字 0xBD999998 为笔误）"
    );
    assert_eq!(
        f32::from_bits(0xBE99_9998),
        -0.299_999_95_f32,
        "负结果保留（体内零钳形）"
    );
}

// ===== 6) 锚与键对合（单源钉值） =====

/// TIMER_SELF_SUBSCRIPTION_KEY_E0231=KEY_TIMER_EVENT=0x80204（两侧测试锁
/// ——tick_consumers 与 trigger_events 的传递对合）；族1 布局四常量在档。
#[test]
fn key_and_layout_anchors() {
    assert_eq!(
        war3::tick_consumers::TIMER_SELF_SUBSCRIPTION_KEY_E0231,
        KEY_TIMER_EVENT
    );
    assert_eq!(KEY_TIMER_EVENT, 0x80204);
    assert_eq!(war3::tick_consumers::TIMER_FAMILY_STRIDE_E0231, 0xA8);
    assert_eq!(
        war3::tick_consumers::TIMER_FAMILY_OFFSETS_E0231,
        [0x14, 0xBC, 0x164]
    );
    assert_eq!(
        war3::script_runtime::tick_exec::va::FN_FAMILY1_FIRE,
        0x6f03_70f0
    );
    assert_eq!(
        war3::script_runtime::tick_exec::va::FN_TIMERSTART_DUAL,
        0x6f22_c070
    );
    assert_eq!(
        war3::script_runtime::tick_exec::va::FN_GET_EXPIRED_TIMER,
        0x6f1e_2410
    );
    // TimerDomain 形状面（刀11 回归钉值兼容）：FireReport 带 seq/due。
    let mut d = TimerDomain::default();
    d.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 0.5,
            flags_010: 0,
            enabled_012: 1,
            seq_014: 7,
            callback: FamilyCallback::DispatchStation,
            period: 1.0,
            tier: None,
        },
    );
    let r = d.step_family(0, false, 0.5);
    assert_eq!(r.fired.len(), 1);
    assert_eq!(r.fired[0].seq, 7);
    assert_eq!(r.fired[0].due, 0.5);
}

// ===== 7) 注册族 21 全桥 + GameState 固定键 + TriggerExecuteWait（2026-11-16 刀） =====

fn h_slot(h: i32) -> war3::script_runtime::stream_vm::Slot {
    war3::script_runtime::stream_vm::Slot {
        kind: war3::jass::slot_kind::HANDLE,
        value: h,
    }
}

/// 21 名逐行过桥（①型门/③值域门/⑤Hevent 记录）：键对合=Enum→0x80200+值、
/// 对象参数族固定键七枚（E-0263 §5 定谳 3→7：TimerEvent 0x80204/
/// GameStateEvent 0x80268/DeathEvent 0x80259/EnterRegion 0x80205/
/// LeaveRegion 0x80206/UnitInRange 0x8023d/AllianceChange 0x8020c——本刀
/// event_key 同步；PlayerStateEvent 0x8020b 键模型未同步仍走 0x80200+值）；
/// 句柄=Hevent 基+注册序（TimerEvent=源句柄·timer 域）。
#[test]
fn registration_family_bridge_all_21() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{sig_argc, HEVENT_HANDLE_BASE};
    use war3::script_runtime::trigger_events::{
        enum_arg_index, EventDomain, KEY_BASE, KEY_ENTER_REGION, KEY_GAME_STATE_EVENT,
        KEY_LEAVE_REGION, KEY_SPECIAL_020C, KEY_UNIT_IN_RANGE, REGISTRATION_FAMILY,
    };

    let mut core = TickExecCore::new();
    let t = core.try_call("CreateTrigger", &[]).unwrap().value;
    for nat in REGISTRATION_FAMILY.iter() {
        let enum_v = match nat.domain {
            EventDomain::GameEvent => Some(0xa),
            // E-0263 §5 值域门同步（{0xb..0x11}∪{0x105..0x10c}）：0xd=
            // EVENT_PLAYER_DEFEAT(13) 语料对合带——旧值 0xff 出域（M② 过宽
            // 读法勘正）。
            EventDomain::PlayerEvent => Some(0xd),
            EventDomain::PlayerUnitEvent => Some(0x12),
            EventDomain::UnitEvent => Some(0x3c),
            EventDomain::PlayerStateEvent => Some(0x19),
            EventDomain::UnitStateEvent => Some(0x80105),
            EventDomain::ObjectParam => None,
        };
        let argc = sig_argc(war3::jass::native(nat.name).unwrap().sig);
        let mut args = vec![Slot { kind: 0, value: 0 }; argc];
        args[0] = h_slot(t);
        // 区域族实参（E-0267 §6：region=0 缺席即返——桥测须给非零 region
        // 方入册；filter 槽零=native 表签名第三参）。
        if matches!(
            nat.name,
            "TriggerRegisterEnterRegion" | "TriggerRegisterLeaveRegion"
        ) {
            args[1] = h_slot(0x77);
        }
        if let (Some(i), Some(v)) = (enum_arg_index(nat), enum_v) {
            args[i] = Slot {
                kind: slot_kind::HANDLE,
                value: v as i32,
            };
        }
        let out = core
            .try_call(nat.name, &args)
            .unwrap_or_else(|e| panic!("{}: {e:?}", nat.name));
        assert_eq!(out.kind, slot_kind::HANDLE, "{}", nat.name);
        assert_ne!(out.value, 0, "{}", nat.name);
        let rec = *core.registry.registrations().last().unwrap();
        assert_eq!(rec.native.name, nat.name);
        assert_eq!(rec.trigger, t);
        let expect_key = match (nat.domain, enum_v) {
            (EventDomain::ObjectParam, _) => match nat.name {
                "TriggerRegisterTimerEvent" => {
                    Some(war3::script_runtime::trigger_events::KEY_TIMER_EVENT)
                }
                "TriggerRegisterGameStateEvent" => Some(KEY_GAME_STATE_EVENT),
                // E-0247 消费：widget 死亡线=对象参数族第三枚固定键。
                "TriggerRegisterDeathEvent" => {
                    Some(war3::script_runtime::trigger_events::KEY_WIDGET_DEATH)
                }
                // E-0263 §5/§7 消费：固定键 3→7 枚扩张（本刀 event_key 同步
                // ——区域=登记面钉值，激发=Pending 红线不动）。
                "TriggerRegisterEnterRegion" => Some(KEY_ENTER_REGION),
                "TriggerRegisterLeaveRegion" => Some(KEY_LEAVE_REGION),
                "TriggerRegisterUnitInRange" => Some(KEY_UNIT_IN_RANGE),
                "TriggerRegisterPlayerAllianceChange" => Some(KEY_SPECIAL_020C),
                _ => None,
            },
            (_, Some(v)) => Some(KEY_BASE + v),
            (_, None) => unreachable!(),
        };
        assert_eq!(rec.key, expect_key, "{}", nat.name);
        if nat.name == "TriggerRegisterTimerEvent" {
            assert!(
                (TIMER_HANDLE_BASE..HEVENT_HANDLE_BASE).contains(&out.value),
                "TimerEvent=源句柄域：{:#x}",
                out.value
            );
        } else {
            assert_eq!(out.value, HEVENT_HANDLE_BASE + rec.seq as i32);
        }
    }
    assert_eq!(core.registry.registrations().len(), 21);
    // GameState 固定键索引：该键下恰本触发器一条。
    assert_eq!(core.registry.registered_for(KEY_GAME_STATE_EVENT), vec![t]);
}

/// 注册门返面：③值域门外/缺枚举=结构化拒沿守（禁静默 0 槽，锚=注册 native
/// fn VA）；①型门=Q1（E-0269 增补 JGAP-EV）空事件句柄（见
/// [`registration_gate_reject_returns_empty_handle_all_21`]）；被拒=零记录。
#[test]
fn registration_bridge_rejects_structured() {
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};

    let mut core = TickExecCore::new();
    let t = core.try_call("CreateTrigger", &[]).unwrap().value;
    let err = core
        .try_call("TriggerRegisterGameEvent", &[h_slot(t), h_slot(0xb)])
        .unwrap_err();
    assert_eq!(err.name, "TriggerRegisterGameEvent");
    assert_eq!(err.anchor, 0x6f1f_9570, "natives 表 fn VA");
    assert!(err.what.contains("值域门"), "{}", err.what);
    let err = core
        .try_call("TriggerRegisterPlayerEvent", &[h_slot(t)])
        .unwrap_err();
    assert_eq!(err.anchor, 0x6f1f_9a20);
    assert!(core.registry.registrations().is_empty(), "被拒=零记录");
}

/// Q1（E-0269 增补 JGAP-EV，2026-12-07 消费刀）注册链①型门 21 站返面：
/// 零句柄/错误类型句柄（timer 句柄）→空事件句柄（`Ok(HANDLE 0)`），每失败
/// 恰一 `RegistrationRejected`（VA=实际入口=nat.va），零注册副作用
///（registry/GameState 专属登记/点火目标全零——journal 零 `Family1Armed`
////`Registered` 边）；区域缺席（region=0）空句柄沿守（E-0267 §6）；
/// 值域门结构化拒沿守（registration_bridge_rejects_structured）。
#[test]
fn registration_gate_reject_returns_empty_handle_all_21() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{sig_argc, HEVENT_HANDLE_BASE, TIMER_HANDLE_BASE};
    use war3::script_runtime::trigger_events::{enum_arg_index, REGISTRATION_FAMILY};

    // 每名值域内枚举（同 registration_family_bridge_all_21 取值——型门先行
    // 于值域门，保证被试门=①型门）。
    let in_domain_enum = |nat: &war3::script_runtime::trigger_events::RegistrationNative| {
        use war3::script_runtime::trigger_events::EventDomain;
        match nat.domain {
            EventDomain::GameEvent => Some(0xa),
            EventDomain::PlayerEvent => Some(0xd),
            EventDomain::PlayerUnitEvent => Some(0x12),
            EventDomain::UnitEvent => Some(0x3c),
            EventDomain::PlayerStateEvent => Some(0x19),
            EventDomain::UnitStateEvent => Some(0x80105),
            EventDomain::ObjectParam => None,
        }
    };
    for trigger_handle in [0, TIMER_HANDLE_BASE] {
        let mut core = TickExecCore::new();
        // 错误类型句柄支：timer 句柄（非 CTriggerWar3——host.object 判型门挡）。
        if trigger_handle != 0 {
            let th = core.try_call("CreateTimer", &[]).unwrap().value;
            assert_eq!(th, trigger_handle, "错误类型句柄=timer 域首句柄");
        }
        for nat in REGISTRATION_FAMILY.iter() {
            let argc = sig_argc(war3::jass::native(nat.name).unwrap().sig);
            let mut args = vec![Slot { kind: 0, value: 0 }; argc];
            args[0] = h_slot(trigger_handle);
            if let (Some(i), Some(v)) = (enum_arg_index(nat), in_domain_enum(nat)) {
                args[i] = Slot {
                    kind: slot_kind::HANDLE,
                    value: v as i32,
                };
            }
            let before = core.trigger_journal().len();
            let out = core
                .try_call(nat.name, &args)
                .unwrap_or_else(|e| panic!("{} 型门拒应返空句柄非错：{e:?}", nat.name));
            assert_eq!(out.kind, slot_kind::HANDLE, "{}", nat.name);
            assert_eq!(out.value, 0, "{} Q1 空事件句柄", nat.name);
            // 副作用红线：恰一 RegistrationRejected 边（va=实际入口），
            // 零注册行/GameState 登记零新增/零点火目标边。
            let edges = &core.trigger_journal()[before..];
            assert_eq!(edges.len(), 1, "{} 每失败恰一 journal 边", nat.name);
            match &edges[0].op {
                TriggerJournalOp::RegistrationRejected { native, va } => {
                    assert_eq!(*native, nat.name);
                    assert_eq!(*va, nat.va, "{} va=实际入口", nat.name);
                }
                ref other => panic!("{} 应 RegistrationRejected：{other:?}", nat.name),
            }
            assert!(
                core.registry.registrations().is_empty(),
                "{} 门拒零注册行",
                nat.name
            );
            assert!(
                core.game_state_subscriptions().is_empty(),
                "{} GameState 专属登记零新增",
                nat.name
            );
            assert!(
                !edges.iter().any(|e| matches!(
                    e.op,
                    TriggerJournalOp::Family1Armed { .. } | TriggerJournalOp::Registered { .. }
                )),
                "{} 零点火目标边",
                nat.name
            );
        }
    }
    // 区域缺席（region=0）沿守：有效触发器+零 region→空句柄＋恰一拒边。
    {
        let mut core = TickExecCore::new();
        let t = core.try_call("CreateTrigger", &[]).unwrap().value;
        for name in ["TriggerRegisterEnterRegion", "TriggerRegisterLeaveRegion"] {
            let nat = war3::script_runtime::trigger_events::registration_native(name).unwrap();
            let argc = sig_argc(war3::jass::native(name).unwrap().sig);
            let mut args = vec![Slot { kind: 0, value: 0 }; argc];
            args[0] = h_slot(t);
            let before = core.trigger_journal().len();
            let out = core.try_call(name, &args).unwrap();
            assert_eq!(out.kind, slot_kind::HANDLE);
            assert_eq!(out.value, 0, "{name} region=0 缺席即返空句柄（E-0267 §6）");
            let edges = &core.trigger_journal()[before..];
            assert_eq!(edges.len(), 1, "{name} 恰一拒边");
            assert!(
                matches!(&edges[0].op, TriggerJournalOp::RegistrationRejected { va, .. } if *va == nat.va),
                "{name} 拒边 va=实际入口"
            );
            assert!(core.registry.registrations().is_empty());
        }
        // 有效触发器注册面不回归（对照：region 非零入册→句柄≠0）。
        let mut core = TickExecCore::new();
        let t = core.try_call("CreateTrigger", &[]).unwrap().value;
        let mut args = vec![Slot { kind: 0, value: 0 }; 3];
        args[0] = h_slot(t);
        args[1] = h_slot(0x77);
        let out = core.try_call("TriggerRegisterEnterRegion", &args).unwrap();
        assert_ne!(
            out.value, 0,
            "非零 region 入册（registration_family_bridge_all_21 对照面）"
        );
        assert_eq!(core.registry.registrations().len(), 1);
        assert!(
            core.registry.registrations()[0].seq >= 1
                && out.value == HEVENT_HANDLE_BASE + core.registry.registrations()[0].seq as i32,
            "Hevent 句柄=基+注册序"
        );
    }
}

/// TriggerExecuteWait（FUN_6f1f9120）与 TriggerExecute 同体：动作进入字
/// 按添加序入重入排空队列（wait 位参落 [会话+0x6c]——消费方未逐=沿留）。
#[test]
fn trigger_execute_wait_shares_action_ring() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};

    let mut core = TickExecCore::new();
    let t = core.try_call("CreateTrigger", &[]).unwrap().value;
    core.try_call(
        "TriggerAddAction",
        &[
            h_slot(t),
            Slot {
                kind: slot_kind::CODE,
                value: 0x77,
            },
        ],
    )
    .unwrap();
    let out = core.try_call("TriggerExecuteWait", &[h_slot(t)]).unwrap();
    assert_eq!(out.value, 0);
    assert_eq!(core.take_reentrant_calls(), vec![0x77]);
}

// ===== E-0211 增补T/U（2026-11-16）：Convert* 恒等族+CreateGroup =====

/// 恒等族机械推导与调用面：块界=NATIVE_TABLE fn_va 落
/// [0x6f1db6d0, 0x6f1db9f0)（E-0211 增补T：44 体 `return param_1`）；调用
/// 返回=句柄型槽、值=实参整值原样（无界检查=引擎体如实转录）；CreateGroup
/// 产物=GROUP_HANDLE_BASE 起递增不透明句柄。
#[test]
fn convert_identity_family_and_create_group() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{
        is_convert_identity, CONVERT_BLOCK_HI, CONVERT_BLOCK_LO, GROUP_HANDLE_BASE,
    };

    // 机械推导：块界内 NATIVE_TABLE 条目=恒等族（44 条），块界外知名 native
    // 不入族；sig 全形 `(I)H*;`。
    let in_block: Vec<&str> = war3::jass::natives()
        .filter(|e| e.fn_va >= CONVERT_BLOCK_LO && e.fn_va < CONVERT_BLOCK_HI)
        .map(|e| e.name)
        .collect();
    assert_eq!(in_block.len(), 44, "块界内条目数（E-0211 增补T 块读）");
    for e in war3::jass::natives() {
        if e.fn_va >= CONVERT_BLOCK_LO && e.fn_va < CONVERT_BLOCK_HI {
            assert!(
                e.sig.starts_with("(I)H") && e.sig.ends_with(';'),
                "{} sig 应为 (I)H*; 形：{}",
                e.name,
                e.sig
            );
        }
    }
    assert!(is_convert_identity("ConvertPlayerColor"));
    assert!(is_convert_identity("ConvertRace"));
    assert!(!is_convert_identity("SetMapName"));
    assert!(!is_convert_identity("GetHandleId"));

    // 调用面：句柄值=实参整值。
    let mut core = TickExecCore::new();
    let out = core
        .try_call(
            "ConvertPlayerColor",
            &[Slot {
                kind: war3::jass::slot_kind::INTEGER,
                value: 3,
            }],
        )
        .unwrap();
    assert_eq!(out.kind, slot_kind::HANDLE);
    assert_eq!(out.value, 3);
    let out = core
        .try_call(
            "ConvertRace",
            &[Slot {
                kind: war3::jass::slot_kind::INTEGER,
                value: 7,
            }],
        )
        .unwrap();
    assert_eq!(out.kind, slot_kind::HANDLE);
    assert_eq!(out.value, 7);
    let out = core.try_call("CreateGroup", &[]).unwrap();
    assert_eq!(out.kind, slot_kind::HANDLE);
    assert_eq!(out.value, GROUP_HANDLE_BASE);
    let out = core.try_call("CreateGroup", &[]).unwrap();
    assert_eq!(out.value, GROUP_HANDLE_BASE + 1, "递增不透明身份");
}

// ===== E-0211 增补V（2026-11-16）：config/main 体面十一名 =====

/// 真实 Booty Bay war3map.j config 片段（真档 21075B/556 行 539-556 行原文
/// 转录——SetGamePlacement 实参 MAP_PLACEMENT_TEAMS_TOGETHER=ConvertPlacement(1)
/// 按 common.j 常量带展开形）：SetMapName→SetMapDescription→SetPlayers→
/// SetTeams→SetGamePlacement→DefineStartLocation×2 全量执行后停
/// **SetPlayerStartLocation@0x6f1f6300**（表内未转录体=结构化停；其后的
/// SetPlayerSlotAvailable 不在 1291 表=负观察在档）。宿主域状态逐字段对账
/// （E-0211 增补V 五体共域：+0x44/+0x98/+0x30+0x48/起始位置记录 index*0x2c）。
#[test]
fn cfgmain_config_fragment_real_corpus() {
    let src = r#"
function config takes nothing returns nothing
    call SetMapName( "TRIGSTR_003" )
    call SetMapDescription( "TRIGSTR_005" )
    call SetPlayers( 2 )
    call SetTeams( 2 )
    call SetGamePlacement( ConvertPlacement(1) )

    call DefineStartLocation( 0, -8384.0, 1792.0 )
    call DefineStartLocation( 1, 8448.0, 2048.0 )

    // Player setup
    call SetPlayerStartLocation( Player(0), 0 )
endfunction
"#;
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    // 真档 config 无 globals（〈init〉=common.j 常量带产物——语料链面在
    // world_entry_script §6）；片段直跑 config。增补W 落码后
    // SetPlayerStartLocation=已实现（0x6f1f6300 体：解析→obj+0x274 写）
    // ——config **至完成**（码 1）。
    let mut domain = TickExecDomain::new();
    match domain.run_named(&program, "config") {
        boot::RunOutcome::Ran { result, .. } => match result {
            Ok(exit) => assert_eq!(exit.code, 1, "config 完成码"),
            other => panic!("config 应完成（增补W 后无未支持 native），得 {other:?}"),
        },
        other => panic!("config 应可运行：{other:?}"),
    }
    // 宿主域状态（停点前全部写域对账）。
    let host = domain.core.map_host();
    assert_eq!(host.players, Some(2), "host+0x44 dword 直写");
    assert_eq!(host.teams, Some(2), "host+0x98 队伍数组计数");
    assert_eq!(
        host.placement,
        Some(1),
        "地图信息对象+0x48（ConvertPlacement(1) 恒等）"
    );
    let sl0 = host.start_locations.get(&0).expect("起始位置 0");
    assert_eq!(sl0.x, -8384.0f32);
    assert_eq!(sl0.y, 1792.0f32);
    assert!(sl0.defined, "[base+0xd0]=1");
    let sl1 = host.start_locations.get(&1).expect("起始位置 1");
    assert_eq!(sl1.x, 8448.0f32);
    assert_eq!(sl1.y, 2048.0f32);
    assert_eq!(host.start_locations.len(), 2);
    // 玩家域（增补W：SetPlayerStartLocation 0x6f1f6300=解析→obj+0x274）。
    let p0 = host.players_state.get(&0).expect("玩家槽 0 写域");
    assert_eq!(p0.start_location, 0, "+0x274=startLocIndex");
    // 串 id 记录面+消费侧文本解析（字面量域=symref 侧表——intern 表同体）。
    let name_id = host.name_id.expect("SetMapName 已执行");
    assert_eq!(
        domain.string_text(asm.symbols, name_id).as_deref(),
        Some("TRIGSTR_003")
    );
    let desc_id = host.description_id.expect("SetMapDescription 已执行");
    assert_eq!(
        domain.string_text(asm.symbols, desc_id).as_deref(),
        Some("TRIGSTR_005")
    );
}

/// 真实 Booty Bay war3map.j main 首三调用片段（真档 520-523 行原文转录——
/// CAMERA_MARGIN_* 四常量按 common.j 原文带入 globals）：SetCameraBounds
/// （GetCameraMargin×8 参计算）→SetDayNightModels→SetMapMusic **全量执行至
/// 完成**（码 1）；偏好注入（left=1/bottom=2）⇒ 对应臂 128.0/256.0 位移；
/// SetMapMusic random 位 CMOVNZ 两态（true→fade_bits=0xFFFFFFFF/false→
/// 实参位型）。
#[test]
fn cfgmain_main_fragment_camera_and_presentation() {
    let src = r#"
globals
    constant integer CAMERA_MARGIN_LEFT = 0
    constant integer CAMERA_MARGIN_RIGHT = 1
    constant integer CAMERA_MARGIN_TOP = 2
    constant integer CAMERA_MARGIN_BOTTOM = 3
endglobals

function mainlike takes nothing returns nothing
    call SetCameraBounds( -10240.0 + GetCameraMargin(CAMERA_MARGIN_LEFT), -5376.0 + GetCameraMargin(CAMERA_MARGIN_BOTTOM), 10240.0 - GetCameraMargin(CAMERA_MARGIN_RIGHT), 3840.0 - GetCameraMargin(CAMERA_MARGIN_TOP), -10240.0 + GetCameraMargin(CAMERA_MARGIN_LEFT), 3840.0 - GetCameraMargin(CAMERA_MARGIN_TOP), 10240.0 - GetCameraMargin(CAMERA_MARGIN_RIGHT), -5376.0 + GetCameraMargin(CAMERA_MARGIN_BOTTOM) )
    call SetDayNightModels( "Environment\\DNC\\DNCLordaeron\\DNCLordaeronTerrain\\DNCLordaeronTerrain.mdl", "Environment\\DNC\\DNCLordaeron\\DNCLordaeronUnit\\DNCLordaeronUnit.mdl" )
    call SetMapMusic( "Music", true, 0 )
endfunction

function musicpass takes nothing returns nothing
    call SetMapMusic( "Music", false, 0.5 )
endfunction
"#;
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);

    // 偏好注入先于运行（GetCameraMargin=运行期用户配置——显式输入面）。
    {
        let prefs = domain.core.camera_margins_mut();
        prefs.left = Some(1);
        prefs.bottom = Some(2);
    }
    let exit = run_fn(&mut domain, &program, "mainlike");
    assert_eq!(
        exit.code, EXIT_COMPLETED,
        "main 片段全量执行（增补V 十一名闭合）"
    );
    let pres = domain.core.presentation();
    // left=1→128.0/bottom=2→256.0；right/top 缺省 0.0。
    let bounds = pres.camera_bounds.expect("SetCameraBounds 已执行");
    let want = [
        -10240.0f32 + 128.0,
        -5376.0f32 + 256.0,
        10240.0f32,
        3840.0f32,
        -10240.0f32 + 128.0,
        3840.0f32,
        10240.0f32,
        -5376.0f32 + 256.0,
    ];
    assert_eq!(bounds, want, "GetCameraMargin 参计算（偏好臂×128.0）");
    // day/night 串 id+文本（真档 DNC 路径——JASS \\ 转义=单反斜杠值）。
    let day_id = pres.day_model_id.expect("day 模型");
    assert_eq!(
        domain.string_text(asm.symbols, day_id).as_deref(),
        Some("Environment\\DNC\\DNCLordaeron\\DNCLordaeronTerrain\\DNCLordaeronTerrain.mdl")
    );
    let night_id = pres.night_model_id.expect("night 模型");
    assert_eq!(
        domain.string_text(asm.symbols, night_id).as_deref(),
        Some("Environment\\DNC\\DNCLordaeron\\DNCLordaeronUnit\\DNCLordaeronUnit.mdl")
    );
    // SetMapMusic random=true→CMOVNZ fade_bits=0xFFFFFFFF。
    let music = pres.music.expect("SetMapMusic 已执行");
    assert_eq!(
        domain.string_text(asm.symbols, music.music_id).as_deref(),
        Some("Music")
    );
    assert!(music.random);
    assert_eq!(
        music.fade_bits, 0xFFFF_FFFF,
        "random≠0→-1 缺省（asm CMOVNZ）"
    );
    // 第二态：random=false→fade=实参位型（0.5f32=0x3F000000）。
    let _ = run_fn(&mut domain, &program, "musicpass");
    let music = domain.core.presentation().music.expect("覆写");
    assert!(!music.random);
    assert_eq!(music.fade_bits, 0x3F00_0000, "0.5f32 位型直传");
}

/// Player 稳定句柄（FUN_6f2651d0 幂等注册体级钉定——同槽恒同句柄）+
/// GetCameraMargin 四臂/default 臂+byte 写承载+结构化 Unsupported 沿守
/// （表内未转录/表外负观察/组操作族——禁静默 0 槽红线）。
#[test]
fn cfgmain_player_margins_and_structured_guards() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE;

    let i = |v: i32| Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    };
    let mut core = TickExecCore::new();
    let p0a = core.try_call("Player", &[i(0)]).unwrap();
    let p0b = core.try_call("Player", &[i(0)]).unwrap();
    assert_eq!(p0a, p0b, "同槽幂等（哈希查返既有句柄——增补V B 体）");
    assert_eq!(p0a.kind, slot_kind::HANDLE);
    assert_eq!(p0a.value, PLAYER_HANDLE_BASE);
    let p5 = core.try_call("Player", &[i(5)]).unwrap();
    assert_eq!(p5.value, PLAYER_HANDLE_BASE + 5);
    let hid = core.try_call("GetHandleId", &[p0a]).unwrap();
    assert_eq!(hid.value, p0a.value, "GetHandleId 恒等");

    // GetCameraMargin：缺省全 None→0×128.0=0.0（asm PUSH 0 缺省）；t>3
    // default 臂 EAX=0→0.0。
    for t in 0..=4 {
        let out = core.try_call("GetCameraMargin", &[i(t)]).unwrap();
        assert_eq!(out.kind, slot_kind::REAL, "sig (I)R");
        assert_eq!(f32::from_bits(out.value as u32), 0.0, "t={t} 缺省 0");
    }
    // 偏好注入（mut 写面——行为面由下臂循环对账）。
    core.camera_margins_mut().left = Some(1);
    core.camera_margins_mut().top = Some(2);
    for (t, expect) in [(0i32, 128.0f32), (1, 0.0), (2, 256.0), (3, 0.0), (4, 0.0)] {
        let out = core.try_call("GetCameraMargin", &[i(t)]).unwrap();
        assert_eq!(f32::from_bits(out.value as u32), expect, "t={t}");
    }

    // SetGamePlacement byte 承载（mov al/[ecx+0x48],al——低 8 位）。
    core.try_call("SetGamePlacement", &[i(0x1AA)]).unwrap();
    assert_eq!(core.map_host().placement, Some(0xAA));

    // SetFloatGameState（E-0248 消费后=真臂）：格写差报落 journal（值变化
    // 门）+GetFloatGameState(2) 注入面 miss→格面读回；param≠2 恒 0.0
    // （引擎 0x6f1e2500 体级形沿守）。
    core.try_call("SetFloatGameState", &[i(2), i(128.0f32.to_bits() as i32)])
        .unwrap();
    let gs_writes: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter(|e| matches!(e.op, TriggerJournalOp::GameStateWritten { state: 2, .. }))
        .collect();
    assert_eq!(gs_writes.len(), 1, "首写一条差报边");
    core.try_call("SetFloatGameState", &[i(2), i(128.0f32.to_bits() as i32)])
        .unwrap();
    let gs_writes2: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter(|e| matches!(e.op, TriggerJournalOp::GameStateWritten { state: 2, .. }))
        .collect();
    assert_eq!(gs_writes2.len(), 1, "同值再写零差报（值变化门）");
    let out = core.try_call("GetFloatGameState", &[i(2)]).unwrap();
    assert_eq!(f32::from_bits(out.value as u32), 128.0, "格面读回");
    let out = core.try_call("GetFloatGameState", &[i(3)]).unwrap();
    assert_eq!(f32::from_bits(out.value as u32), 0.0, "param≠2 恒 0");

    // 结构化 Unsupported 沿守：表外名（负观察 anchor=0）/
    // 表内未转录体（拒面样板＝桥级台账现场取样，GREEN-W 2026-12-03；此前硬编码
    // 的 FirstOfGroup〔E-0327 P4〕／CaptainAtGoal〔E-0330 R79〕／ForceEnumAllies
    // 〔E-0328 R80〕均在入桥当轮转红——改 [`common::native_ledger`] 动态取样，
    // 全表清零时 skip 并说明原因）。
    let err = core
        .try_call("SetPlayerSlotAvailable", &[p0a, i(0)])
        .unwrap_err();
    assert_eq!(err.anchor, 0, "不在 NATIVE_TABLE 1291（负观察在档）");
    let first = core
        .try_call("FirstOfGroup", &[i(0x6000_0000)])
        .expect("FirstOfGroup 已由 E-0327 P4 消费入桥");
    assert_eq!(first.value, 0, "空/未知组 FirstOfGroup 返 0");
    match common::native_ledger::pick_unsupported() {
        Some(sample) => {
            let err = core.try_call(sample.name, &[]).unwrap_err();
            assert_eq!(err.name, sample.name);
            assert_ne!(
                err.anchor, 0,
                "{} 表内未转录体 fn 在档=结构化拒（非静默）",
                sample.name
            );
        }
        None => eprintln!(
            "skip-with-reason: 表内未转录体样板缺席——桥级台账全表零 TableUnsupported\
             （「表内 fn 在档=结构化拒」臂本测未覆盖）"
        ),
    }
}

// ===== 9) 音频+相机界面（增补X：创建两工厂/运行三派发/状态特例/折叠域） =====

use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::{SoundRecord, SOUND_HANDLE_BASE};

/// 增补X 十臂：CreateMIDISound/CreateSoundFromLabel 记录面（句柄域
/// 0x7000_0000 起）+StartSound/StopSound/KillSoundWhenDone 域内改写域外
/// 静默+GetFloatGameState **==2 特例**+GetCameraBound 四臂折叠域显式输入
/// （缺省 0.0）。
#[test]
fn audio_and_camera_bound_faces() {
    let i = |v: i32| war3::script_runtime::stream_vm::Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    };
    let mut core = TickExecCore::new();
    let day = core
        .try_call("CreateMIDISound", &[i(0x11), i(20), i(20)])
        .expect("CreateMIDISound 在档");
    assert_eq!(day.value, SOUND_HANDLE_BASE, "声音句柄基+序");
    let night = core
        .try_call("CreateMIDISound", &[i(0x22), i(20), i(20)])
        .expect("第二个 MIDI");
    assert_eq!(night.value, SOUND_HANDLE_BASE + 1, "产物序单调");
    let rooster = core
        .try_call(
            "CreateSoundFromLabel",
            &[i(0x33), i(1), i(0), i(1), i(10000), i(10000)],
        )
        .expect("CreateSoundFromLabel 在档");
    assert_eq!(rooster.value, SOUND_HANDLE_BASE + 2);
    // 记录面（创建侧）。
    assert_eq!(
        core.sounds().get(&SOUND_HANDLE_BASE),
        Some(&SoundRecord {
            midi: true,
            label_id: 0x11,
            fade_in: 20,
            fade_out: 20,
            ..SoundRecord::default()
        })
    );
    assert_eq!(
        core.sounds().get(&(SOUND_HANDLE_BASE + 2)),
        Some(&SoundRecord {
            midi: false,
            label_id: 0x33,
            looping: true,
            stop_when_done: true,
            fade_in: 10000,
            fade_out: 10000,
            ..SoundRecord::default()
        })
    );
    // 运行侧三派发：域内改写/域外静默（FUN_6f1d0b50 解析失败 no-op）。
    core.try_call("StartSound", &[night]).expect("StartSound");
    core.try_call("StopSound", &[day, i(1), i(1)])
        .expect("StopSound");
    core.try_call("KillSoundWhenDone", &[rooster])
        .expect("KillSoundWhenDone");
    core.try_call("StartSound", &[i(0x7fff_0000)])
        .expect("域外句柄静默");
    let s = |c: &TickExecCore, h: i32| c.sounds().get(&h).unwrap().clone();
    let sn = s(&core, SOUND_HANDLE_BASE + 1);
    assert!(sn.started, "night StartSound（GetTimeOfDay 0.0<DAWN 臂）");
    assert!(!sn.stop_fadeout && !sn.stop_kill);
    let sd = s(&core, SOUND_HANDLE_BASE);
    assert!(!sd.started);
    assert!(sd.stop_fadeout && sd.stop_kill, "StopSound(fadeout,kill)");
    assert!(s(&core, SOUND_HANDLE_BASE + 2).kill_when_done);
    assert_eq!(core.sounds().len(), 3);
    // GetFloatGameState：param==2 特例（GAME_STATE_TIME_OF_DAY=ConvertFGameState
    // (2)）——显式注入读回；miss 与 param≠2 同为 0.0。
    core.set_float_game_state(2, 12.5);
    let v = |c: &mut TickExecCore, st: i32| {
        let out = c.try_call("GetFloatGameState", &[i(st)]).unwrap();
        f32::from_bits(out.value as u32)
    };
    assert_eq!(v(&mut core, 2), 12.5, "==2 特例读槽");
    assert_eq!(v(&mut core, 1), 0.0, "≠2 恒 0");
    // GetCameraBound 四臂：折叠域显式输入〔MinY,MinX,MaxY,MaxX〕=管理器
    // +0x4cc/+0x4d0/+0x4d4/+0x4d8（布局钉定）；缺省 0.0。
    let f0 = |c: &mut TickExecCore, n: &str| {
        let out = c.try_call(n, &[]).unwrap();
        f32::from_bits(out.value as u32)
    };
    for n in [
        "GetCameraBoundMinY",
        "GetCameraBoundMinX",
        "GetCameraBoundMaxY",
        "GetCameraBoundMaxX",
    ] {
        assert_eq!(f0(&mut core, n), 0.0, "{n} 缺省 0（W-⑤）");
    }
    core.set_camera_bound_folds([-5376.0, -10240.0, 3840.0, 10240.0]);
    assert_eq!(f0(&mut core, "GetCameraBoundMinY"), -5376.0);
    assert_eq!(f0(&mut core, "GetCameraBoundMinX"), -10240.0);
    assert_eq!(f0(&mut core, "GetCameraBoundMaxY"), 3840.0);
    assert_eq!(f0(&mut core, "GetCameraBoundMaxX"), 10240.0);
}

// ===== 10) 单位面（增补Y：CreateUnit 工厂+四 setter+注册族臂） =====

/// 增补Y 六臂：CreateUnit 记录面（玩家解析失败**返 null**）+四 setter 域内
/// 改写域外静默+SetUnitState **<4 门**+IssueImmediateOrder 名查与提交+
/// TriggerRegisterUnitEvent 值域门（体级勘正域 0x34..=0x58∪0x119..=0x129）
/// 与单位域门（双门任一不过返 0 非错）。
#[test]
fn unit_faces_and_unit_event_registration() {
    use war3::script_runtime::tick_exec::{UnitRecord, PLAYER_HANDLE_BASE, UNIT_HANDLE_BASE};
    let i = |v: i32| war3::script_runtime::stream_vm::Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    };
    let mut core = TickExecCore::new();
    // CreateUnit：玩家域内→新句柄+记录；域外（非玩家句柄）→0（无错）。
    let p0 = PLAYER_HANDLE_BASE + 0;
    let u = core
        .try_call(
            "CreateUnit",
            &[
                i(p0),
                i(0x6e67_6e73),
                i(2.0f32.to_bits() as i32),
                i(3.0f32.to_bits() as i32),
                i(90.0f32.to_bits() as i32),
            ],
        )
        .expect("CreateUnit 在档");
    assert_eq!(u.value, UNIT_HANDLE_BASE, "单位句柄基+序");
    let null = core
        .try_call("CreateUnit", &[i(0x1234_5678), i(0), i(0), i(0), i(0)])
        .expect("域外玩家静默形（返 0 非错）");
    assert_eq!(null.value, 0, "玩家解析失败=FUN_6f1d03d0 返 0 短路");
    let rec = core.units().get(&UNIT_HANDLE_BASE).unwrap();
    // `flags_20=2`＝可选旗创建期供给：E-0328 R525 落码＋E-0278 R529 定谳④
    // 勘正后为**产品显式缺省承载**（引擎创建链尾站 `FUN_6f6608c0(unit,1)`
    // 走订单记录链为 no-op 零写站，引擎创建链不置可选旗；`create_unit_world`
    // 在 `flags_5c & 0x4 == 0 && flags_5c & 0x100 == 0` 门下显式置 bit1，
    // 见 `script_runtime/tick_exec/state.rs`）。其余字段仍整记录对拍。
    assert_eq!(
        rec,
        &UnitRecord {
            owner: 0,
            unit_id: 0x6e67_6e73,
            x: 2.0,
            y: 3.0,
            face: 90.0,
            flags_20: 2,
            ..UnitRecord::default()
        }
    );
    // 四 setter。
    core.try_call("SetUnitAcquireRange", &[u, i(200.0f32.to_bits() as i32)])
        .unwrap();
    core.try_call("SetUnitState", &[u, i(0), i(999.0f32.to_bits() as i32)])
        .unwrap();
    core.try_call("SetUnitState", &[u, i(4), i(1.0f32.to_bits() as i32)])
        .unwrap(); // <4 门外=静默
    core.try_call("SetResourceAmount", &[u, i(12500)]).unwrap();
    core.install_order_table();
    let stop = core.intern_string("stop");
    let unknown = core.intern_string("unknown-order");
    assert_eq!(core.try_call("IssueImmediateOrder", &[u, i(unknown)]).unwrap().value, 0);
    assert_eq!(core.try_call("IssueImmediateOrder", &[u, i(stop)]).unwrap().value, 1);
    core.try_call("SetUnitAcquireRange", &[i(0x7fff_0000), i(1)])
        .unwrap(); // 单位域外静默
    let rec = core.units().get(&UNIT_HANDLE_BASE).unwrap();
    assert_eq!(rec.acquire_range, Some(200.0));
    assert_eq!(rec.states.get(&0), Some(&999.0), "state 0 写入");
    assert!(!rec.states.contains_key(&4), "<4 门（unitstate 枚举域）");
    assert_eq!(rec.resource_amount, Some(12500));
    assert_eq!(rec.immediate_orders, vec![(0xd0004, true)]);
    assert_eq!(core.units().len(), 1);
    // TriggerRegisterUnitEvent：触发器经 CreateTrigger（TRIGGER_DOMAIN 域）。
    let t = core.try_call("CreateTrigger", &[]).unwrap();
    // 域内（EVENT_UNIT_DEATH=53=0x35——体级勘正补入带）→注册成功+Hevent 句柄。
    let ev = core
        .try_call("TriggerRegisterUnitEvent", &[t, u, i(53)])
        .expect("域内注册成功");
    assert!(ev.value != 0, "返事件句柄");
    // 值域门外（0x33/0x59/0x118/0x12a）与单位域外→返 0 非错。
    for bad in [0x33, 0x59, 0x118, 0x12a] {
        let out = core
            .try_call("TriggerRegisterUnitEvent", &[t, u, i(bad)])
            .unwrap();
        assert_eq!(out.value, 0, "值域外 {bad:#x} 静默 0");
    }
    // 单位解析失败面（FUN_6f1d1550 返 0）=世界单位域缺席不建模（Y-②）：
    // 源句柄不验证，与注册族记录面同形（域内恒注册成功）。
}

// ===== 11) E-0245 InitBlizzard 四族容器（联盟/槽状态/Rect/Force+Filter/科技/四读侧） =====

/// E-0245 消费面：联盟域位掩码（写位序=源玩家 per-type 单元+0x78）+
/// SetPlayerState {0xf,0x10}×10/{1,2}×10+10⁷ 钳+<0x1a 门+槽状态双读（+0x270
/// 缺省 EMPTY/+0x268 记录→注入→5）+Rect min/max 折叠+四读 miss 0.0+Force
/// 位掩码容器与清零重建枚举（null 免疫/非空 filter=界外结构化拒）+Filter
/// code-id 缓存同节点新句柄+科技 GetOrAdd+0x18 与零科技 false+四读侧
/// （gamespeed/雾双/version 静态 -1 如实）+析构槽二名结构化拒（未决⑦）。
#[test]
fn initbase_four_family_containers() {
    use war3::script_runtime::tick_exec::{
        FilterFuncRecord, ForceRecord, RectRecord, PLAYER_HANDLE_BASE,
    };
    let i = |v: i32| war3::script_runtime::stream_vm::Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    };
    let b = |v: bool| war3::script_runtime::stream_vm::Slot {
        kind: war3::jass::slot_kind::BOOLEAN,
        value: v as i32,
    };
    let f = |v: f32| i(v.to_bits() as i32);
    let mut core = TickExecCore::new();
    let (p0, p1, p13) = (
        PLAYER_HANDLE_BASE,
        PLAYER_HANDLE_BASE + 1,
        PLAYER_HANDLE_BASE + 13,
    );
    let p5 = || i(PLAYER_HANDLE_BASE + 5);

    // —— 联盟域（ConfigureNeutralVictim 序：NV→各位置位/各玩家→NV 清位）——
    core.try_call("SetPlayerAlliance", &[i(p13), i(p0), i(0), b(true)])
        .unwrap();
    core.try_call("SetPlayerAlliance", &[i(p13), i(p1), i(0), b(true)])
        .unwrap();
    core.try_call("SetPlayerAlliance", &[i(p0), i(p13), i(0), b(false)])
        .unwrap();
    assert_eq!(core.alliance_mask(13, 0), 0b11, "NV→0/1 置位");
    assert_eq!(core.alliance_mask(0, 0), 0, "玩家 0→NV 清位（缺省 0）");
    // per-type 单元分立（type=5 与 type=0 不同 CAgentPtr 单元）。
    core.try_call("SetPlayerAlliance", &[i(p0), i(p1), i(5), b(true)])
        .unwrap();
    assert_eq!(core.alliance_mask(0, 5), 0b10, "type5 独立单元");
    assert_eq!(core.alliance_mask(0, 0), 0, "type0 不受 type5 写影响");
    // 读=同掩码测位（NEG/SBB/NEG 归一 0/1）；解析失败返 false。
    let out = core
        .try_call("GetPlayerAlliance", &[i(p13), i(p1), i(0)])
        .unwrap();
    assert_eq!(out.value, 1);
    let out = core
        .try_call("GetPlayerAlliance", &[i(p0), i(p13), i(0)])
        .unwrap();
    assert_eq!(out.value, 0, "已清位");
    let out = core
        .try_call("GetPlayerAlliance", &[i(0x99), i(p0), i(0)])
        .unwrap();
    assert_eq!(out.value, 0, "源解析失败返 false");
    // 任一解析失败=静默无副作用（三键=（13,0）/（0,0 清位惰建）/（0,5））。
    core.try_call("SetPlayerAlliance", &[i(0x99), i(p0), i(0), b(true)])
        .unwrap();
    assert_eq!(core.alliances_len(), 3, "域外源无新键");

    // —— SetPlayerState：{0xf,0x10}×10；{1,2}×10+>10⁷ 钳；<0x1a 门；静默门 ——
    core.try_call("SetPlayerState", &[i(p0), i(0xf), i(7)])
        .unwrap();
    assert_eq!(core.player_state(0, 0xf), Some(70), "GOLD_GATHERED ×10");
    core.try_call("SetPlayerState", &[i(p0), i(1), i(500)])
        .unwrap();
    assert_eq!(core.player_state(0, 1), Some(5000), "GOLD ×10");
    core.try_call("SetPlayerState", &[i(p0), i(2), i(5_000_000)])
        .unwrap();
    assert_eq!(core.player_state(0, 2), Some(10_000_000), ">10⁷ 钳");
    for (state, argument) in [(1, -1), (2, i32::MAX)] {
        core.try_call("SetPlayerState", &[i(p0), i(state), i(argument)])
            .unwrap();
        assert_eq!(core.player_state(0, state), Some(0));
        let read = core
            .try_call("GetPlayerState", &[i(p0), i(state)])
            .unwrap();
        assert_eq!(
            read.value, 0,
            "negative encoded resource must read back as zero"
        );
    }
    core.try_call("SetPlayerState", &[i(p0), i(7), i(0)])
        .unwrap();
    assert_eq!(core.player_state(0, 7), Some(0), "GIVES_BOUNTY=0 原值");
    core.try_call("SetPlayerState", &[i(p0), i(26), i(9)])
        .unwrap();
    assert_eq!(core.player_state(0, 26), None, "值域门外（<0x1a）无写");
    core.try_call("SetPlayerState", &[i(0x99), i(1), i(5)])
        .unwrap();
    assert_eq!(core.player_state(0x99, 1), None, "解析失败静默");

    // —— 槽状态双读 ——
    let out = core.try_call("GetPlayerSlotState", &[p5()]).unwrap();
    assert_eq!(out.value, 0, "+0x270 缺省 EMPTY");
    let out = core.try_call("GetPlayerSlotState", &[i(0x99)]).unwrap();
    assert_eq!(out.value, 0, "解析失败返 0=EMPTY");
    let out = core.try_call("GetPlayerController", &[i(0x99)]).unwrap();
    assert_eq!(out.value, 5, "解析失败返 5=MAP_CONTROL_NONE");
    // 会话注入面（+0x268/+0x270 写方=会话域沿留④）。
    core.map_host_mut().slot_states.insert(5, 1); // PLAYING
    core.map_host_mut().session_controllers.insert(5, 3); // NEUTRAL
    let out = core.try_call("GetPlayerSlotState", &[p5()]).unwrap();
    assert_eq!(out.value, 1);
    let out = core.try_call("GetPlayerController", &[p5()]).unwrap();
    assert_eq!(out.value, 3, "注入面读取");
    // config 带 SetPlayerController 写域记录优先（后写覆盖）。
    core.try_call("SetPlayerController", &[p5(), i(0)]).unwrap();
    let out = core.try_call("GetPlayerController", &[p5()]).unwrap();
    assert_eq!(out.value, 0, "记录优先于注入");

    // —— 四读侧 ——
    let out = core.try_call("GetGameSpeed", &[]).unwrap();
    assert_eq!(out.value, 0, "+0x47 缺省 0");
    core.map_host_mut().game_speed = Some(2);
    assert_eq!(core.try_call("GetGameSpeed", &[]).unwrap().value, 2);
    assert_eq!(
        core.try_call("IsFogEnabled", &[]).unwrap().value,
        0,
        "雾缺省 0"
    );
    assert_eq!(core.try_call("IsFogMaskEnabled", &[]).unwrap().value, 0);
    core.map_host_mut().fog_enabled = Some(1);
    assert_eq!(core.try_call("IsFogEnabled", &[]).unwrap().value, 1);
    assert_eq!(
        core.try_call("VersionGet", &[]).unwrap().value,
        -1,
        "静态镜像 0xffffffff 如实（-1 哨兵）"
    );
    core.map_host_mut().version = Some(1);
    assert_eq!(
        core.try_call("VersionGet", &[]).unwrap().value,
        1,
        "TFT 注入"
    );

    // —— Rect：min/max 双对折叠+四读+miss 0.0 ——
    let r = core
        .try_call("Rect", &[f(30.0), f(-10.0), f(-20.0), f(40.0)])
        .unwrap();
    let rb = war3::script_runtime::tick_exec::RECT_HANDLE_BASE;
    assert_eq!(r.value, rb, "rect 句柄基+序");
    assert_eq!(
        core.rects().get(&rb),
        Some(&RectRecord {
            min_x: -20.0,
            min_y: -10.0,
            max_x: 30.0,
            max_y: 40.0,
            destroy_requested: false,
        }),
        "x/y 对各自折叠"
    );
    let mut q = |name: &str| f32::from_bits(core.try_call(name, &[r]).unwrap().value as u32);
    assert_eq!(q("GetRectMinX"), -20.0);
    assert_eq!(q("GetRectMinY"), -10.0);
    assert_eq!(q("GetRectMaxX"), 30.0);
    assert_eq!(q("GetRectMaxY"), 40.0);
    for name in ["GetRectMinX", "GetRectMinY", "GetRectMaxX", "GetRectMaxY"] {
        assert_eq!(
            f32::from_bits(core.try_call(name, &[i(0x99)]).unwrap().value as u32),
            0.0,
            "{name} 解析失败恒 0.0f"
        );
    }

    // —— Force 容器 ——
    let force = core.try_call("CreateForce", &[]).unwrap();
    let fb = war3::script_runtime::tick_exec::FORCE_HANDLE_BASE;
    assert_eq!(force.value, fb, "force 句柄基+序");
    core.try_call("ForceAddPlayer", &[force, i(p0)]).unwrap();
    core.try_call("ForceAddPlayer", &[force, p5()]).unwrap();
    core.try_call("ForceAddPlayer", &[force, i(p13)]).unwrap();
    // 槽 5 已注入 PLAYING、13 未注入（EMPTY）——枚举前掩码=位写面（3 位）。
    assert_eq!(
        core.forces().get(&fb).map(|r| r.mask),
        Some((1 << 0) | (1 << 5) | (1 << 13)),
        "位写面（槽 0/5/13 三位）"
    );
    let out = core.try_call("IsPlayerInForce", &[i(p0), force]).unwrap();
    assert_eq!(out.value, 1);
    core.try_call("ForceRemovePlayer", &[force, i(p0)]).unwrap();
    assert_eq!(
        core.try_call("IsPlayerInForce", &[i(p0), force])
            .unwrap()
            .value,
        0
    );
    // 枚举重建：清零+[player+0x270]≠0 门（槽 5=PLAYING 唯一命中）。
    core.try_call("ForceEnumPlayers", &[force, i(0)]).unwrap();
    assert_eq!(
        core.forces().get(&fb).map(|r| r.mask),
        Some(1 << 5),
        "清零重建=槽状态门"
    );
    // 非 boolexpr 族 filter＝置空全收（**旧锚改注**：E-0211 增补Z Z6／S8b——
    // ForceEnumPlayers 核体 FUN_6f211290 存过滤式前经 is-a 查询调用；原断言「非空
    // filter=界外依赖→结构化拒@0x6f1e0d90」属 P② 沿留面，2026-12-05 翻）。裸句柄
    // 0x50 非 boolexpr 族→置空→按槽状态门重建（掩码不变）；含叶过滤式的结构化拒
    // 见 `battle_boolexpr_e0211::c7_filter_in_arm_enum`。
    core.try_call("ForceEnumPlayers", &[force, i(0x50)])
        .expect("非 boolexpr 族 filter 不拒");
    assert_eq!(
        core.forces().get(&fb).map(|r| r.mask),
        Some(1 << 5),
        "置空过滤式＝槽状态门重建（掩码不变）"
    );
    // 解析失败静默/返 0。
    core.try_call("ForceAddPlayer", &[i(0x99), i(p0)]).unwrap();
    core.try_call("ForceRemovePlayer", &[force, i(0x99)])
        .unwrap();
    assert_eq!(
        core.try_call("IsPlayerInForce", &[i(p0), i(0x99)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(core.forces().len(), 1);

    // —— Filter：code-id 缓存同节点+每次新句柄 ——
    let fa = core.try_call("Filter", &[i(0x1000)]).unwrap();
    let fb2 = core.try_call("Filter", &[i(0x1000)]).unwrap();
    let fc = core.try_call("Filter", &[i(0x2000)]).unwrap();
    assert_ne!(fa.value, fb2.value, "新借出实例=新句柄");
    let fbase = war3::script_runtime::tick_exec::FILTER_HANDLE_BASE;
    assert_eq!(
        core.filterfuncs().get(&fa.value),
        Some(&FilterFuncRecord {
            code_id: 0x1000,
            node_seq: core.filterfuncs().get(&fb2.value).unwrap().node_seq
        }),
        "同 code_id 命中同 wrapper 节点"
    );
    assert_ne!(
        core.filterfuncs().get(&fa.value).unwrap().node_seq,
        core.filterfuncs().get(&fc.value).unwrap().node_seq,
        "不同 code_id 不同节点"
    );
    assert_eq!(fa.value, fbase, "filterfunc 句柄基+序");

    // —— 科技族 ——
    let out = core
        .try_call("GetPlayerTechResearched", &[i(p0), i(0x5268_7274), b(true)])
        .unwrap();
    assert_eq!(out.value, 0, "零科技缺省 false（阈 1≤level）");
    core.set_tech_level(0, 0x5268_7274, 1);
    assert_eq!(
        core.try_call("GetPlayerTechResearched", &[i(p0), i(0x5268_7274), b(true)])
            .unwrap()
            .value,
        1
    );
    core.try_call("SetPlayerTechMaxAllowed", &[i(p0), i(0x7573_6b65), i(100)])
        .unwrap();
    assert_eq!(
        core.tech_max_allowed(0, 0x7573_6b65),
        Some(100),
        "[记录+0x18]=max"
    );
    core.try_call("SetPlayerTechMaxAllowed", &[i(0x99), i(1), i(1)])
        .unwrap();
    assert_eq!(core.tech_max_allowed(0x99, 1), None, "解析失败静默");

    // —— 槽布局二名记录形 ——
    core.try_call("SetAllItemTypeSlots", &[i(4)]).unwrap();
    core.try_call("SetAllUnitTypeSlots", &[i(8)]).unwrap();
    assert_eq!(core.map_host().item_type_slots, Some(4));
    assert_eq!(core.map_host().unit_type_slots, Some(8));

    // —— 析构槽二名（E-0292 定谳＋R137 消费：vt+0x5c=延迟关系解除请求登记槽
    // ——CForce/CRectWar3 槽23 直读 0x6f0385d0〔e0290n〕→薄壳代理桶查→真体
    // 0x6f10a830 CSiRequest<VPrRelation> 一次性幂等；产品=命中置 destroy_requested
    // 旗标**不除名容器**，miss→静默 void；真回收=PrRelation 请求泵=未决①沿留）——
    // 首调登记（force）：旗标置位、掩码/读侧原样（泵未跑行为）。
    core.try_call("DestroyForce", &[force]).unwrap();
    assert_eq!(
        core.forces()
            .get(&fb)
            .map(|rec| (rec.mask, rec.destroy_requested)),
        Some((1 << 5, true)),
        "DestroyForce 首调登记（掩码不除名）"
    );
    assert_eq!(
        core.try_call("IsPlayerInForce", &[p5(), force])
            .unwrap()
            .value,
        1,
        "已请求 force 成员读侧照常命中"
    );
    // 重复幂等（引擎=桶+0x20 已设→解析门 null 静默——观察面一致）。
    core.try_call("DestroyForce", &[force]).unwrap();
    assert_eq!(
        core.forces()
            .get(&fb)
            .map(|rec| (rec.mask, rec.destroy_requested)),
        Some((1 << 5, true)),
        "重复 DestroyForce 幂等静默"
    );
    // 无效句柄三态静默：null／未知／跨域（rect/filter 句柄不入 force 域）。
    for bad in [i(0), i(0x99), i(rb), i(fa.value)] {
        core.try_call("DestroyForce", &[bad]).unwrap();
    }
    assert_eq!(core.forces().len(), 1, "无效句柄零对象变化");
    // 首调登记（rect）：旗标置位、边界原样。
    core.try_call("RemoveRect", &[r]).unwrap();
    assert_eq!(
        core.rects().get(&rb).map(|rec| {
            (
                (rec.min_x, rec.min_y, rec.max_x, rec.max_y),
                rec.destroy_requested,
            )
        }),
        Some(((-20.0, -10.0, 30.0, 40.0), true)),
        "RemoveRect 首调登记（边界不除名）"
    );
    assert_eq!(
        f32::from_bits(core.try_call("GetRectMinX", &[r]).unwrap().value as u32),
        -20.0,
        "已请求 rect 读侧照常命中"
    );
    // 重复幂等+无效句柄三态静默（force/filter 句柄不入 rect 域）。
    core.try_call("RemoveRect", &[r]).unwrap();
    for bad in [i(0), i(0x99), i(fb), i(fa.value)] {
        core.try_call("RemoveRect", &[bad]).unwrap();
    }
    assert_eq!(
        core.rects().get(&rb).map(|rec| rec.destroy_requested),
        Some(true),
        "重复/无效句柄幂等静默"
    );
    // 共用分配入口（alloc_rect_crate）创建的 rect 登记同形：RectFromLoc（geom
    // 分派）＋GetWorldBounds（misc_ui_flow 分派）。
    let l1 = core.try_call("Location", &[f(5.0), f(6.0)]).unwrap();
    let l2 = core.try_call("Location", &[f(50.0), f(60.0)]).unwrap();
    let rfl = core.try_call("RectFromLoc", &[l1, l2]).unwrap();
    let wb = core.try_call("GetWorldBounds", &[]).unwrap();
    core.try_call("RemoveRect", &[rfl]).unwrap();
    core.try_call("RemoveRect", &[wb]).unwrap();
    assert_eq!(
        core.rects()
            .get(&rfl.value)
            .map(|rec| rec.destroy_requested),
        Some(true),
        "RectFromLoc 共用分配入口登记同形"
    );
    assert_eq!(
        core.rects().get(&wb.value).map(|rec| rec.destroy_requested),
        Some(true),
        "GetWorldBounds 共用分配入口登记同形"
    );
    // 几何更新站保留旗标：MoveRectTo（平移核携旗）＋SetRect（整记录替换分派层
    // 保留）——四字段照既有核更新、destroy_requested 不丢。
    core.try_call("MoveRectTo", &[r, f(10.0), f(20.0)]).unwrap();
    assert_eq!(
        core.rects().get(&rb).map(|rec| rec.destroy_requested),
        Some(true),
        "MoveRectTo 后旗标保留"
    );
    core.try_call("SetRect", &[r, f(-5.0), f(-6.0), f(7.0), f(8.0)])
        .unwrap();
    assert_eq!(
        core.rects().get(&rb).map(|rec| {
            (
                (rec.min_x, rec.min_y, rec.max_x, rec.max_y),
                rec.destroy_requested,
            )
        }),
        Some(((-5.0, -6.0, 7.0, 8.0), true)),
        "SetRect 整记录替换后旗标保留+四字段更新"
    );
    let _ = ForceRecord::default(); // derive 完整性（记录面 Default）
}

// ===== 12) E-0248 GameState 面：写读四臂+值域门注册+整数线二段 =====

/// 格写读 round-trip+值变化门（差报边数）+值域门（whichState>2 拒锚）+
/// 整数线二段（注册 LESS_THAN→SetInteger 跨 limit 触发分发站）+浮线
/// notify 门模型（0x80102 入门/0x80103 EQUAL 注册期定向不入门）。
#[test]
fn game_state_face_e0248() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::variable_events::{
        float_notify_gate, FloatNotifyOutcome, KEY_FLOAT_APPEND_BUCKET, TFVG_VTABLE,
    };

    let i = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let mut core = TickExecCore::new();

    // 整数格 round-trip+值变化门。
    core.try_call("SetIntegerGameState", &[i(1), i(500)])
        .unwrap();
    let out = core.try_call("GetIntegerGameState", &[i(1)]).unwrap();
    assert_eq!(out.value, 500);
    let before = core.trigger_journal().len();
    core.try_call("SetIntegerGameState", &[i(1), i(500)])
        .unwrap();
    assert_eq!(core.trigger_journal().len(), before, "同值零差报边");
    // miss 恒 0。
    assert_eq!(
        core.try_call("GetIntegerGameState", &[i(7)]).unwrap().value,
        0
    );

    // TriggerRegisterGameStateEvent：值域门（whichState>2 拒锚 0x6f1f9650）。
    let t = core.try_call("CreateTrigger", &[]).unwrap();
    let err = core
        .try_call("TriggerRegisterGameStateEvent", &[t, i(3), i(0), i(0)])
        .unwrap_err();
    assert_eq!(err.anchor, 0x6f1f_9650, "whichState>2 拒");

    // 整数线二段：which=1 注册 LESS_THAN(limit=2.0)→SetInteger(1, 1) 值
    // 1.0≤2.0∧≠→比较真→二段 0x80202 dispatch（kind=0 门→Fired 零动作）。
    core.try_call(
        "TriggerRegisterGameStateEvent",
        &[t, i(1), i(0), i(2.0f32.to_bits() as i32)],
    )
    .unwrap();
    core.try_call("SetIntegerGameState", &[i(1), i(1)]).unwrap();
    let dispatched: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match e.op {
            TriggerJournalOp::Dispatched { key, outcome, .. } if key == 0x80202 => Some(outcome),
            _ => None,
        })
        .collect();
    assert!(
        dispatched.iter().any(|o| matches!(
            o,
            DispatchOutcome::Fired { .. } | DispatchOutcome::EvalBlocked { .. }
        )),
        "整数线二段到达分发站：{dispatched:?}"
    );
    // 同值再写（1→1）零新二段。
    let n = core.trigger_journal().len();
    core.try_call("SetIntegerGameState", &[i(1), i(1)]).unwrap();
    assert_eq!(core.trigger_journal().len(), n, "同值零差报零二段");

    // 浮线 notify 门模型（tvfg CFloatEventReg slot3=FUN_6f25e970）。
    assert_eq!(
        float_notify_gate(0x80102, 0.0),
        FloatNotifyOutcome::DirectEmit
    );
    assert_eq!(
        float_notify_gate(0x80104, 0.0),
        FloatNotifyOutcome::DirectEmit
    );
    assert_eq!(
        float_notify_gate(0x80103, 0.0),
        FloatNotifyOutcome::OutOfGate,
        "EQUAL 注册期定向（FUN_6f256c10）不入门"
    );
    // 常量面钉死。
    assert_eq!(TFVG_VTABLE, 0x6F97_3B78);
    assert_eq!(KEY_FLOAT_APPEND_BUCKET, 0x80203);
}

// ===== 13) E-0247 死亡键族+判定门 =====

/// TriggerRegisterDeathEvent→固定键 0x80259（对象参数族第三枚）+
/// UnitEvent enum 53→0x80235+死亡发射键集+判定门三态（K-1 0.4f+0.005f
/// 容差带/阻死）＋带内未 armed 滞回＋与 entity_store death_gate_e0247
/// 同证据互证。
#[test]
fn death_keys_and_gate_e0247() {
    use war3::entity_store::death_gate_e0247;
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::trigger_events::{
        death_emission_keys, death_gate, DeathGate, DEATH_CHAIN_STEPS, KEY_UNIT_DEATH,
        KEY_WIDGET_DEATH,
    };

    let i = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let mut core = TickExecCore::new();
    let t = core.try_call("CreateTrigger", &[]).unwrap();
    // widget 死亡线：TriggerRegisterDeathEvent（对象参数族）→键 0x80259。
    core.try_call("TriggerRegisterDeathEvent", &[t, i(0x1234)])
        .unwrap();
    let reg: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match e.op {
            TriggerJournalOp::Registered { key, .. } => key,
            _ => None,
        })
        .collect();
    assert!(reg.contains(&KEY_WIDGET_DEATH), "0x80259 落账");
    // 单位线：enum 53 在 UnitEvent 门域内→键 0x80235。
    let u = core
        .try_call("CreateUnit", &[i(0), i(0), i(0), i(0)])
        .unwrap();
    core.try_call("TriggerRegisterUnitEvent", &[t, u, i(53)])
        .unwrap();
    let reg2: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match e.op {
            TriggerJournalOp::Registered { key, .. } => key,
            _ => None,
        })
        .collect();
    assert!(reg2.contains(&KEY_UNIT_DEATH), "0x80235=KEY_BASE+53");

    // 发射键集（单位=widget 子类三键并发；纯 widget 单键）。
    assert_eq!(
        death_emission_keys(true),
        &[0x80214, KEY_UNIT_DEATH, KEY_WIDGET_DEATH]
    );
    assert_eq!(death_emission_keys(false), &[KEY_WIDGET_DEATH]);

    // 判定门三态+跨模块互证（同证据 E-0247 crossnotify；旧值带外 10.0）。
    assert_eq!(
        death_gate(10.0, 0.5, false, false),
        DeathGate::AboveEarlyWarn
    );
    assert_eq!(
        death_gate(10.0, 0.05, false, true),
        DeathGate::BlockedByWatcher
    );
    assert_eq!(death_gate(10.0, 0.05, false, false), DeathGate::Died);
    assert_eq!(death_gate(10.0, 0.1, false, false), DeathGate::Died);
    // K-1 带上沿 0.405f（位型 0x3ECF_5C29）恰在带内→触发；0x3ECF_5C2A 在带外。
    assert_eq!(
        death_gate(10.0, f32::from_bits(0x3ECF_5C29), false, false),
        DeathGate::Died
    );
    assert_eq!(
        death_gate(10.0, f32::from_bits(0x3ECF_5C2A), false, false),
        DeathGate::AboveEarlyWarn
    );
    // 带内滞回：old=0.405 未 armed 不触发、armed 触发（未决⑦）。
    assert_eq!(
        death_gate(0.405, 0.2, false, false),
        DeathGate::AboveEarlyWarn
    );
    assert_eq!(death_gate(0.405, 0.2, true, false), DeathGate::Died);
    for (before, after, armed, resist) in [
        (10.0f32, 0.5f32, false, false),
        (10.0f32, 0.05f32, false, true),
        (10.0f32, 0.05f32, false, false),
        (0.405f32, 0.2f32, false, false),
        (0.405f32, 0.2f32, true, false),
    ] {
        let a = death_gate(before, after, armed, resist);
        let b = death_gate_e0247(before, after, armed, resist);
        assert_eq!(format!("{a:?}"), format!("{b:?}"), "同证据互证");
    }
    assert_eq!(DEATH_CHAIN_STEPS.len(), 7, "死亡处理器全序七步");
}

// ===== 8) TIMER-W2：E-0231 增补（TIMER-ELAPSED-EV）消费五件（R144，2026-12-07） =====

use war3::world_runtime::player_trig_geom::timer_unit as tu;

/// 族步进核全形＝`FUN_6f036e70(ecx=&dt, edx=族)`（E-0231 增补
/// （TIMER-ELAPSED-EV）② emu T6 位级三向钉；事实J/刀11「推进 [0x40]=[0x48]」
/// 旧读法勘误退役）。预期机械解析自
/// `evidence/summaries/e0231-timerelapsed-ev-emu.txt`：
///
/// - T6a 暂停门：eax=1、`[族+0x40]=5.25` 不变、零 fire、族对 (0,0)；
/// - T6b 空转支（值源 10.0>cand 6.25）：`+0x40←6.25`、FUN_6f035100 恰 1 次、
///   FUN_6f034f90 零（pair=(1,0)）；
/// - T6b2 反证向量 dt=0.5：`+0x40←5.75`（bits 0000b840 小端=0x40B80000——
///   cand=时刻+dt 加法语义钉）；
/// - T6c 推进支：终值=cand−值源=3.25（bits 00005040 小端=0x40500000）、
///   FUN_6f035100×2＋FUN_6f034f90×1（pair=(2,1)）；
/// - ε 冲零：`|carry|<8.00000009e-07`（[0x6fb59470]=0x3556bf95，E-0250 钉）
///   → carry←[0x6fbb81d4]=+0.0f（位型 0x00000000 正零）；
/// - `step_family` 差分供给：首步对齐（dt=src−now_040）、后续 dt=值源刷新差。
#[test]
fn timer_step_body_full_form_e0231() {
    let node = war3::tick_consumers::TimerNode {
        due_04: 100.0, // 不到期节点（不干扰时钟断言）
        flags_010: 0,
        enabled_012: 1,
        seq_014: 1,
        callback: FamilyCallback::DispatchStation,
        period: 1.0,
        tier: None,
    };
    // T6a：暂停门→零步进零 fire、+0x40 不写（0x6f036e79 jne 直跳尾）。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 5.25;
    d.insert(0, node);
    let r = d.step_family_with_dt(0, true, 3.0, 1.0);
    assert!(r.fired.is_empty());
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (0, 0));
    assert_eq!(d.families[0].now_040, 5.25, "T6a：+0x40 不变");
    // TIMER-W4 F1 翻面（TIMER-EV3 ③ EM2＋T6 pair2）：暂停帧零重基 tick。
    assert_eq!(d.families[0].tick_count_044, 0, "暂停帧零累加");

    // T6b：空转支（值源 10.0 > cand 6.25）→尾推 cand、pair=(1,0)。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 5.25;
    d.insert(0, node);
    let r = d.step_family_with_dt(0, false, 10.0, 1.0);
    assert!(r.fired.is_empty(), "due 100.0 阈值外");
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (1, 0));
    assert_eq!(d.families[0].now_040, 6.25, "T6b：+0x40←cand");

    // T6b2：dt=0.5 反证向量→cand=5.75（加法语义位级钉 0x40B80000）。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 5.25;
    let r = d.step_family_with_dt(0, false, 10.0, 0.5);
    assert_eq!(d.families[0].now_040.to_bits(), 0x40B8_0000, "T6b2");

    // T6c：推进支（值源 3.0 ≤ cand 6.25）→先回拨值源（fire 阈值=值源）、
    // 尾写余差 3.25（位级钉 0x40500000）、pair=(2,1)。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 5.25;
    d.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 2.5, // 阈值=值源 3.0 → 推进支内 fire
            flags_010: 0,
            enabled_012: 1,
            seq_014: 2,
            callback: FamilyCallback::DispatchStation,
            period: 1.0,
            tier: None,
        },
    );
    let r = d.step_family_with_dt(0, false, 3.0, 1.0);
    assert_eq!(r.fired.len(), 1, "推进支 fire 阈值=值源 3.0");
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (2, 1));
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0x4050_0000,
        "T6c：终值=cand−值源=3.25"
    );

    // ε 冲零：carry=0（src==cand）→[0x6fbb81d4]=+0.0f 位型 0x00000000
    // （非 −0.0f——cmova 取常量位型）。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 1.0;
    let r = d.step_family_with_dt(0, false, 1.5, 0.5);
    assert!(r.fired.is_empty());
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0x0000_0000,
        "ε 冲零→正零位型"
    );

    // step_family 差分供给：首步对齐 dt=src−now_040；后续 dt=值源刷新差。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 1.0;
    let r = d.step_family(0, false, 1.5); // dt=0.5 → cand=1.5=src → 推进支
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (2, 1));
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0,
        "推进支尾=余差 0（冲零）"
    );
    let r = d.step_family(0, false, 2.0); // dt=2.0−1.5=0.5 → cand=0.5；空转支
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (1, 0));
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0x3F00_0000,
        "空转支尾=cand=0.5"
    );
    // 暂停帧：last_refresh 照刷、时钟零步进（T6a）。
    let r = d.step_family(0, true, 2.5);
    assert!(r.fired.is_empty());
    assert_eq!(d.families[0].now_040.to_bits(), 0x3F00_0000, "暂停帧不写");
    let r = d.step_family(0, false, 3.0); // dt=3.0−2.5=0.5（暂停帧差分不计入）
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0x3F80_0000,
        "空转支 cand=0.5+0.5=1.0"
    );
}

/// 未启动三读数位型（emu T2）＋暂停支 dword 直拷（emu T3）＋TimerGetRemaining
/// 勘误锚（static A6/A7）＋类建模常量（static B1/B2/B3/B6/B7）——E-0231 增补
/// （TIMER-ELAPSED-EV）①③④⑤ 位级面。预期机械解析自双摘要。
#[test]
fn timer_unstarted_bits_and_anchors_e0231() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::NativeBridge;

    // ② 勘误锚（static A6/A7）：native 入口 0x6f1f8f80；被调核
    // FUN_6f215560=0x6f1f8f9a call 字节级——0x6f215570=体内中段
    // （test [eax+0x12],1 指令第 2 字节）非入口＝勘误候选成立。
    assert_eq!(tu::TIMER_GET_REMAINING_NATIVE, 0x6f1f_8f80);
    assert_eq!(tu::TIMER_GET_REMAINING_CORE, 0x6f21_5560);
    assert_eq!(
        war3::jass::native("TimerGetRemaining").unwrap().fn_va,
        0x6f1f_8f80,
        "natives 表对合"
    );
    // ④ 类建模常量（static B 组）：CTimerWar3 vt / +0x24=CAgentTimerExtended
    // （13 槽，非 CAgentTimer）/ FloatMini 两枚 / Extended 与基类 slot4/6 getter。
    assert_eq!(tu::CTIMERWAR3_VT, 0x6f97_1174);
    assert_eq!(tu::CAGENT_TIMER_EXTENDED_VT, 0x6f95_2aa0);
    assert_eq!(tu::CAGENT_TIMER_BASE_VT, 0x6f95_254c);
    assert_eq!(tu::FLOATMINI_VT, 0x6f96_fd80);
    assert_eq!(tu::EXTENDED_SLOT4_GETTER, 0x6f04_33f0);
    assert_eq!(tu::EXTENDED_SLOT6_GETTER, 0x6f04_3900);
    assert_eq!(tu::BASE_SLOT4_GETTER, 0x6f04_33c0);
    assert_eq!(tu::BASE_SLOT6_GETTER, 0x6f04_38c0);
    // TIMER-EV2 ⑥锚：slot3 fire 体（延展实站＋9828/30 写站宿主）＋120.0f
    // 档位步长常量。
    assert_eq!(tu::EXTENDED_SLOT3_FIRE_BODY, 0x6f04_3b70);
    assert_eq!(tu::EXTENDED_TIER_STEP_VA, 0x6fbb_8324);

    let real = |v: f32| war3::script_runtime::stream_vm::Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    };
    let int = |v: i32| war3::script_runtime::stream_vm::Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let mut core = TickExecCore::new();

    // emu T2：未启动（ctor 初值 node=0、[+0x48]=[+0x50]=[0x6fbb81d4]=0.0f）。
    // 出参=FUN_6f215560 暂停支 dword 直拷 [this+0x50]（0x6f215584..58d）。
    let h = core.try_call("CreateTimer", &[]).unwrap().value;
    let rem = core.try_call("TimerGetRemaining", &[h_slot(h)]).unwrap();
    assert_eq!(rem.kind, slot_kind::REAL, "返回型 R");
    assert_eq!(rem.value as u32, 0x0000_0000, "T2：remaining=[+0x50]=0.0f");
    let to = core.try_call("TimerGetTimeout", &[h_slot(h)]).unwrap();
    assert_eq!(to.value as u32, 0x0000_0000, "T2：timeout=[+0x48]=0.0f");
    let el = core.try_call("TimerGetElapsed", &[h_slot(h)]).unwrap();
    assert_eq!(
        el.value as u32, 0x8000_0000,
        "T2：elapsed=soft_sub(0,0)=−0.0f 位型（数值==0.0 等价；软减 0−0 边界=引擎真值）"
    );

    // emu T3：暂停态——now=0 启动 timeout=10、now=5.75 暂停（+0x50=4.25）、
    // elapsed=10.0−4.25=5.75（位级 0000b840）。
    let p = core.try_call("CreateTimer", &[]).unwrap().value;
    core.timer_domain.families[0].now_040 = 0.0;
    core.try_call("TimerStart", &[h_slot(p), real(10.0), int(0), int(0)])
        .expect("TimerStart 在档");
    core.timer_domain.families[0].now_040 = 5.75;
    core.try_call("PauseTimer", &[h_slot(p)])
        .expect("PauseTimer 在档");
    let rem = core.try_call("TimerGetRemaining", &[h_slot(p)]).unwrap();
    assert_eq!(rem.value as u32, 0x4088_0000, "T3：出参=[+0x50]=4.25 直拷");
    let el = core.try_call("TimerGetElapsed", &[h_slot(p)]).unwrap();
    assert_eq!(el.value as u32, 0x40B8_0000, "T3：elapsed=5.75");
}

/// 「当前到期定时器」全局登记写站（E-0231 增补（TIMER-ELAPSED-EV）关联面
/// ＋TIMER-EV2 ④⑤定谳）：Extended 槽3 fire 体 0x6f043b70 @0x6f043c20/25 写
/// [0x6fb59828]=node+0x1c＝键值承载（emu E2b 位级 0x80204=TimerStart 通道
/// 事件键——「到期值任钉」读法勘正落定）/[0x6fb59830]=Extended（产品=句柄
/// 承载）——TimerStart 通道专用；档位翻转早退无此写；
/// TriggerRegisterTimerEvent 通道宿主=CTriggerWar3 分发站无此写（不覆写）；
/// 读方（GetExpiredTimer 非槽5 通道）沿留。
#[test]
fn expired_timer_registration_write_station_e0231() {
    let src = "\
type timer extends handle
type trigger extends handle
globals
    integer hits = 0
endglobals
function handler takes nothing returns nothing
    set hits = hits + 1
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 0.05, false, function handler)
endfunction
function arm_trig takes nothing returns nothing
    local trigger tg = CreateTrigger()
    call TriggerRegisterTimerEvent(tg, 0.1, false)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    assert!(
        domain.core.expired_timer_registration.is_none(),
        "初始无登记"
    );
    run_fn(&mut domain, &program, "arm");
    // 未到期帧：无 fire＝写站不触（写站在 fire 体）。
    let r = domain.on_game_tick(&program, true, false, 0.03);
    assert!(r.fires.is_empty());
    assert!(domain.core.expired_timer_registration.is_none());
    // 到期帧：0.09 帧 dt=0.06→cand=0.06、空转支收割基=cand≥due 0.05→fire
    // （TIMER-EV2 ②弹出基=cand——旧 0.06 帧值源阈值面退役）。
    let r = domain.on_game_tick(&program, true, false, 0.09);
    assert_eq!(r.fires.len(), 1);
    let handle = match r.fires[0].target {
        Some(FireTarget::Timer { handle }) => handle,
        other => panic!("目标形态：{other:?}"),
    };
    assert_eq!(
        domain.core.expired_timer_registration,
        Some(war3::tick_consumers::ExpiredTimerRegistration {
            expiry_value_01c: Some(war3::tick_consumers::TIMER_SELF_SUBSCRIPTION_KEY_E0231),
            extended_handle: handle,
        }),
        "[0x6fb59828]=键值 0x80204（TIMER-EV2 ④⑤ emu E2b）/[0x6fb59830] 登记"
    );
    // TriggerRegisterTimerEvent 通道 fire：CTriggerWar3 槽3=分发站无此写
    // →登记保持 Timer 值不覆写。注册时族钟≈0.06（空转支尾）→due≈0.16：
    // 0.12 帧 cand=soft_add(0.06,0.03)≈0.09<0.16 零 fire；0.28 帧
    // cand=soft_add(0.06,0.19)≈0.25≥0.16 fire。
    let expected = domain.core.expired_timer_registration;
    run_fn(&mut domain, &program, "arm_trig");
    let r = domain.on_game_tick(&program, true, false, 0.12);
    assert!(r.fires.is_empty(), "触发器节点 due≈0.16 未到（cand≈0.09）");
    let r = domain.on_game_tick(&program, true, false, 0.28);
    assert_eq!(r.fires.len(), 1, "触发器通道到期 fire（cand≈0.25）");
    assert!(matches!(
        r.fires[0].target,
        Some(FireTarget::Trigger { .. })
    ));
    assert_eq!(
        domain.core.expired_timer_registration, expected,
        "登记保持（触发器通道不写）"
    );
}

// ===== 8) TIMER-EV2 契约五件消费（T3-1..T3-5；预期全机械解析自双摘要） =====

/// T3-1 供给包装对位 VA 锚（TIMER-EV2 ①）：步进微壳/宿主A 常量 dt/收割-重基
/// 体/入堆 sift-up/9828 登记三槽（接触站恰 4 枚全 W 零 R＝⑤负结论带界）。
#[test]
fn timer_ev2_supply_chain_anchors_e0231() {
    use war3::tick_consumers::va;
    assert_eq!(va::FN_TIMER_STEP_MICRO, 0x6f03_25c0);
    assert_eq!(va::FN_TIMER_GATE, 0x6f02_efc0); // 宿主B 常规档步进
    assert_eq!(va::FN_TIMER_EXPIRY_BATCH, 0x6f02_eef0); // 宿主A 分层档步进
    assert_eq!(va::DAT_FAMILY_LIST_B, 0x6fbb_82d4); // 宿主A 常量 dt 源
    assert_eq!(va::FN_HEAP_INSERT, 0x6f03_2650);
    assert_eq!(va::DAT_EXPIRED_REG_VALUE, 0x6fb5_9828);
    assert_eq!(va::DAT_EXPIRED_REG_HANDLE, 0x6fb5_9830);
    assert_eq!(va::DAT_EVENT_REG_ARRAY, 0x6fb5_9820);
    assert_eq!(va::FN_HEAP_POP[0], 0x6f03_1fc0);
    assert_eq!(va::FN_REARM[0], 0x6f03_6450);
    // 堆对象精化（TIMER-EV2 ①）：[族+0x40]/[族+0x44]=堆0/堆1 指针（0x54 块）
    // ——产品 TimerFamilyState 字段=堆对象时刻/值源/暂停/序号面平铺承载。
    assert_eq!(
        war3::tick_consumers::TIMER_FAMILY_PAIRS[0],
        (0x6f03_5100, 0x6f03_4f90)
    );
}

/// T3-2 fire 收集实现契约（TIMER-EV2 ②③ emu E3 位级）：收割体弹根循环=
/// 进入快照比较基、fire 报告序=堆序、收尾恢复快照（尾值=余差冲零位形）；
/// nodeB due 位型=emu 钉 0x411E6666（9.9f±1ulp 弹链位型注记——f32 常量即此
/// 位型）。
#[test]
fn timer_harvest_temp_advance_restore_e0231() {
    let mk = |due: f32, seq: u32| war3::tick_consumers::TimerNode {
        due_04: due,
        flags_010: 0,
        enabled_012: 1,
        seq_014: seq,
        callback: FamilyCallback::DispatchStation,
        period: 1.0,
        tier: None,
    };
    // emu E3 向量：堆=[A: due 9.5(seq 1), B: due 9.9(seq 2)]、进入快照 10.0。
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 10.0;
    d.insert(0, mk(9.5, 1));
    d.insert(0, mk(9.9, 2));
    assert_eq!(
        mk(9.9, 2).due_04.to_bits(),
        0x411E_6666,
        "9.9f 位型=emu E3 钉"
    );
    // 推进支（cand=soft_add(10,1)=11 ≥ 值源 10）→收割基=值源 10.0。
    let r = d.step_family_with_dt(0, false, 10.0, 1.0);
    assert_eq!(r.fired.len(), 2, "两节点弹出");
    assert_eq!(r.fired[0].seq, 1);
    assert_eq!(
        r.fired[0].due.to_bits(),
        0x4118_0000,
        "fire 窗堆钟=被弹 due 9.5"
    );
    assert_eq!(r.fired[1].seq, 2);
    assert_eq!(
        r.fired[1].due.to_bits(),
        0x411E_6666,
        "fire 窗堆钟=被弹 due 9.9（弹链位型）"
    );
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (2, 1));
    // 收尾=快照恢复→尾写余差 carry=soft_sub(11,10)=1.0（非 fire 窗 due）。
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0x3F80_0000,
        "收尾快照恢复→尾写余差 1.0（emu E3 尾=10.0 恢复+尾推等位）"
    );
}

/// T3-2 handler 执行窗堆钟＝精确 due（TIMER-EV2 ③读数差定谳消费闭合；emu E3）：
/// handler 内 TimerGetElapsed 读数基=被弹 due（旧面=步进核尾值 0.06 退役——
/// 位级断言 0.05f）。窗后族钟=空转支 cand 尾值（恢复形）。
#[test]
fn timer_fire_window_clock_is_due_e0231() {
    use war3::jass::slot_kind;
    use war3::world_runtime::softfloat::soft_add;
    let src = "\
type timer extends handle
globals
    real e = 0.0
endglobals
function handler takes nothing returns nothing
    local timer x = GetExpiredTimer()
    set e = TimerGetElapsed(x)
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 0.05, false, function handler)
endfunction
function read_e takes nothing returns real
    return e
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");
    // 0.03 帧：空转支（值源=纪元周期 300.0f 常量——TIMER-EV4 G1；cand=0.03）
    // 零 fire（due 0.05 阈值外）。
    let r = domain.on_game_tick(&program, true, false, 0.03);
    assert!(r.fires.is_empty());
    // 0.09 帧：空转支（300>cand 0.09）收割基=cand≥due 0.05→fire。
    // 执行窗 now_040=due 0.05：remaining=soft_sub(due,due)=0→elapsed=0.05
    // （TIMER-EV2 ③ emu E3「fire 窗堆钟=被弹节点 due」沿守）。
    let r = domain.on_game_tick(&program, true, false, 0.09);
    assert_eq!(r.fires.len(), 1);
    let e = run_fn(&mut domain, &program, "read_e");
    assert_eq!(
        e.return_value.map(|v| v as u32),
        Some(0x3D4C_CCCD),
        "handler 执行窗族钟读数基=精确 due 0.05（emu E3 临时推进）"
    );
    // 窗后族钟=步进核尾值（空转支 cand=soft_add(帧1 尾 0.03, dt)＝收尾恢复+
    // 尾写形；GAME-TICK-W R226 供给修正锚值——引擎真值形（值源=纪元周期常量、
    // 子 300 场景零重基）族钟恒绝对域，帧1 尾 0.03 不回绕；旧供给「值源=推进
    // 读数」把首帧判成推进支（恒等式 src<=cand）致族钟回绕 carry=0、旧锚
    // =soft_add(0,dt)——随供给修正平移，机制 pin（窗钟=due/恢复形）不变）。
    assert_eq!(
        domain.core.timer_domain.families[0].now_040.to_bits(),
        soft_add(0.03_f32, 0.09_f32 - 0.03_f32).to_bits(),
        "窗后=尾值 cand（收割恢复形；soft_add 机械对拍）"
    );
}

/// T3-2 周期重臂 due 链（TIMER-EV2 ② emu E6 位级）：新 due=堆钟（=被弹
/// 旧 due）+timeout＝soft_add(9.5,10.0)=19.5 bits 0x419C0000（精确累加不
/// 漂移——旧 threshold+period 退役）。
#[test]
fn timer_periodic_rearm_due_chain_e0231() {
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 9.5;
    d.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 9.5,
            flags_010: 0x1, // 周期位
            enabled_012: 1,
            seq_014: 5,
            callback: FamilyCallback::DispatchStation,
            period: 10.0,
            tier: None,
        },
    );
    // 1) 空转支（值源 300.0 > cand 10.5，无纪元重基）：直接验证 emu E6 重臂位钉
    //    due = soft_add(9.5, 10.0) = 19.5 (0x419C0000)。
    let r = d.step_family_with_dt(0, false, 300.0, 1.0);
    assert_eq!(r.fired.len(), 1);
    assert!(r.fired[0].rearmed, "周期位重臂");
    assert_eq!(
        r.fired[0].due.to_bits(),
        0x4118_0000,
        "fire 窗堆钟=被弹 due 9.5（收割语境堆钟）"
    );
    assert_eq!(
        d.families[0].heap[0].due_04.to_bits(),
        0x419C_0000,
        "空转支直读：重臂 due=soft_add(9.5,10.0)=19.5（emu E6 位级 0x419C0000）"
    );
    // 2) 推进支（TIMER-W5 G1：值源 10.0 ≤ cand 10.5）：收割①重臂 19.5 后立即
    //    经 rebase_family(10.0) 平移至 soft_sub(19.5,10.0)=9.5 (0x41180000)，
    //    now_040=carry=0.5，跨纪元剩余 9.5−0.5=9.0 == 19.5−10.5 守恒。
    let mut d_adv = TimerDomain::default();
    d_adv.families[0].now_040 = 9.5;
    d_adv.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 9.5,
            flags_010: 0x1,
            enabled_012: 1,
            seq_014: 5,
            callback: FamilyCallback::DispatchStation,
            period: 10.0,
            tier: None,
        },
    );
    let r_adv = d_adv.step_family_with_dt(0, false, 10.0, 1.0);
    assert_eq!(r_adv.fired.len(), 1);
    assert_eq!(
        d_adv.families[0].heap[0].due_04.to_bits(),
        0x4118_0000,
        "G1 推进支：重臂 19.5 经 rebase(10.0) 平移至 9.5"
    );
    assert_eq!(d_adv.families[0].now_040, 0.5, "推进支 carry=0.5");
    assert_eq!(d_adv.families[0].tick_count_044, 1, "纪元跨越计数 0→1");
}

/// T3-2 空转支收割基=cand（TIMER-EV2 ②弹出成员归属定谳）：due∈(cand,值源]
/// 节点零 fire（「fire 晚一步进增量」差异面证否）——cand 追上后到期。
#[test]
fn timer_idle_branch_pops_at_cand_base_e0231() {
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 3.0; // cand=soft_add(3.0,1.0)=4.0
    d.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 5.0, // cand 4.0 < due 5.0 ≤ 值源 6.0
            flags_010: 0,
            enabled_012: 1,
            seq_014: 3,
            callback: FamilyCallback::DispatchStation,
            period: 1.0,
            tier: None,
        },
    );
    // 空转支（src 6.0 > cand=soft_add(3.0,1.0)=4.0）：收割基=cand 4.0<5.0
    // →零 fire；旧面（基=值源 6.0）会在本帧 fire＝差异面证否对象。
    let r = d.step_family_with_dt(0, false, 6.0, 1.0);
    assert!(r.fired.is_empty(), "空转支基=cand 4.0<5.0 零 fire");
    assert_eq!((r.pair_6f035100_calls, r.pair_6f034f90_calls), (1, 0));
    assert_eq!(d.families[0].now_040.to_bits(), 0x4080_0000, "尾=cand 4.0");
    // cand 追上（soft_add(4.0,2.0)=6.0 ≥ 5.0，值源 7.0>6.0 仍空转支）→fire。
    let r = d.step_family_with_dt(0, false, 7.0, 2.0);
    assert_eq!(r.fired.len(), 1, "cand=6.0≥due 5.0 到期");
}

/// T3-3 分层钟公式四件（TIMER-EV2 ⑥④；emu E2/E2b 位级）：注册装填（due=
/// 堆钟+120 档位翻转点、period(+8)=120、tier=N/2、mod=soft_fmod(250,120)）＋
/// slot4=250.0/slot6=280.0 位级＋链行为（tier 翻转无分发→延展子节点同收割
/// 重弹→实 fire 恰一次）。
#[test]
fn timer_tiered_clock_contract_e0231() {
    use war3::tick_consumers::timer_start_e0231;
    use war3::world_runtime::player_trig_geom::timer_unit::TimerExtRecord;
    use war3::world_runtime::softfloat::{soft_add, soft_fmod};
    // emu E2b 装填等位：timeout=250/堆钟=100。
    let face = timer_start_e0231(100.0, 250.0, false, 1, false, true);
    assert_eq!(
        face.node.due_04.to_bits(),
        0x435C_0000,
        "due=堆钟+120=220（档位翻转点）"
    );
    assert_eq!(
        face.node.period.to_bits(),
        0x42F0_0000,
        "node+8=120 档步长落点"
    );
    let tier = face.node.tier.expect("分层臂装填");
    assert_eq!(tier.base_014, 2, "word[+0x14]=trunc(250)/120=2");
    assert_eq!(tier.remaining_016, 2, "word[+0x16]=2");
    assert!(tier.armed_bit4, "旗 bit4=0x10");
    assert_eq!(
        tier.mod_018,
        soft_fmod(250.0, 120.0),
        "[Ext+0x18]=fmod 核近似"
    );
    // 非分层臂：N==0→dur=max(soft_fmod(timeout,120.0),eps)（体共径站
    // 0x6f043137 soft_fmod→0x6f0431b8 同槽落 dur→0x6f0431c5 eps 钳——
    // E-0264 增补十二；TIMER-EV2 旧「dur=timeout」漏 fmod 回绕＝勘误候选）。
    let face0 = timer_start_e0231(5.25, 85.375, false, 2, false, true);
    let m0 = soft_fmod(85.375, 120.0);
    let dur0 = if m0 < 1e-4 { 1e-4 } else { m0 };
    assert_eq!(
        face0.node.due_04,
        soft_add(5.25, dur0),
        "N=0→due=soft_add(堆钟,clamp(soft_fmod,eps))——fmod 回绕位级可见"
    );
    assert!(face0.node.tier.is_none());
    // 触发器通道＝同一 slot2 体 0x6f0430d0（E-0264 增补十二裁定：订阅容器
    // CTimerEventReg+0x34＝CAgentTimerExtended）——timeout=250 走层装填臂，
    // due=soft_add(堆钟,120)=220；模数上限钳不在体（零 [Q+0x48] 读站）不承载。
    let face_trig = timer_start_e0231(100.0, 250.0, false, 3, false, false);
    assert_eq!(
        face_trig.node.due_04.to_bits(),
        0x435C_0000,
        "触发器通道同体：250s 层臂 due=soft_add(堆钟,120)=220"
    );
    let trig_tier = face_trig.node.tier.expect("触发器通道同体：层装填臂");
    assert_eq!(
        trig_tier.base_014, 2,
        "触发器通道 word[+0x14]=trunc(250)/120=2"
    );
    assert_eq!(
        face_trig.node.period.to_bits(),
        0x42F0_0000,
        "触发器通道同体：node+8=120"
    );
    // emu E2 公式位级：slot4=N×120+mod=250.0；slot6=(N−1)×120+(due−堆钟)+mod
    // =280.0——emu E2 输入=合成 mod=10.0（非 fmod 核输出；装填面 mod=核近似
    // 已由上方 tier.mod_018 断言承载）。
    let rec = TimerExtRecord {
        timeout: 250.0,
        due_time: 250.0,
        tier_base_014: 2,
        tier_remaining_016: 2,
        tier_mod_018: 10.0,
        ..Default::default()
    };
    assert_eq!(
        rec.slot4_elapsed_layered().to_bits(),
        0x437A_0000,
        "slot4=N×120+[Ext+0x18]=250.0（emu E2 位级 0x437A0000）"
    );
    assert_eq!(
        rec.slot6_remaining_layered(100.0).to_bits(),
        0x438C_0000,
        "slot6=(N−1)×120+(due−堆钟)+[Ext+0x18]=280.0（emu E2 位级）"
    );

    // 链行为向量（TickExecDomain）：tier 翻转无 handler、末层延展子节点同
    // 收割重弹→实 fire 恰一次。
    let src = "\
type timer extends handle
globals
    integer hits = 0
endglobals
function handler takes nothing returns nothing
    set hits = hits + 1
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 250.0, false, function handler)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");
    // 200 帧：推进支（cand=200=src）收割①（due 120）→tier 翻转 #1（word[+0x16]
    // 2→1）无 handler（hits=0）、重臂 due=240→TIMER-W5 G1 重基平移至 40.0、now=0。
    let r = domain.on_game_tick(&program, true, false, 200.0);
    assert_eq!(r.fires.len(), 1, "tier 翻转 #1（due 120）");
    assert!(
        r.fires[0].dispatch.is_none() && r.fires[0].action_runs.is_empty(),
        "档位翻转无分发"
    );
    // 230 帧：空转支 dt=30→cand=30<重基后 due 40（总时 230<240）零 fire。
    assert!(domain
        .on_game_tick(&program, true, false, 230.0)
        .fires
        .is_empty());
    // 300 帧（TIMER-W5 G1）：dt=70→cand=100≥40→tier 翻转 #2（due 40，1→0）→
    // 延展子节点 due=soft_add(40,mod)≈50 同收割重弹→于 t=300（已过 250.0）实 fire
    // （旧需推至 460 帧系 G1 挂接前 200 帧未重基所致假延迟）。
    let r = domain.on_game_tick(&program, true, false, 300.0);
    assert_eq!(r.fires.len(), 2, "G1：tier 翻转 #2＋延展子节点同收割重弹");
    assert!(r.fires[0].dispatch.is_none(), "末层翻转仍无分发");
    assert_eq!(
        r.fires[1].action_runs.len(),
        1,
        "延展子节点实 fire＝handler 执行"
    );
    let hits = run_fn(&mut domain, &program, "read_hits");
    assert_eq!(
        hits.return_value,
        Some(1),
        "单发恰一次（tier 翻转零 dispatch）"
    );
    // 读面镜像：word[+0x16] 相位随 fire 同步＝链首 due_time 跟随（TIMER-EV2
    // ⑥档位翻转点面）——产品读面 slot6 门归零＝尾臂基类形。
}

/// T3-4 soft_add 三面差异向量（TIMER-EV2 ⑧ emu E1 全域标定消费）：序不对称
/// （+0+−0=−0／−0+0=+0）、0.1+0.2 截断 1ulp（0x3E999999，IEEE 9A）、
/// FLT_MAX×2=NaN 0x7FFFFFFF（IEEE=+inf）；常规域=IEEE 同值。产品
/// soft_addsub 已复刻三面＝零改动（ea==0→对侧位型／25 位窗截断／进位饱和）。
#[test]
fn soft_add_global_faces_e0231() {
    use war3::world_runtime::softfloat::{soft_add, soft_sub};
    // 序不对称面（IEEE 两者=+0）。
    assert_eq!(
        soft_add(0.0, -0.0).to_bits(),
        0x8000_0000,
        "+0+−0=−0（emu E1）"
    );
    assert_eq!(
        soft_add(-0.0, 0.0).to_bits(),
        0x0000_0000,
        "−0+0=+0（emu E1）"
    );
    assert_eq!(
        soft_add(-0.0, -0.0).to_bits(),
        0x8000_0000,
        "−0+−0=−0（emu E1）"
    );
    // 截断 1ulp 面（IEEE=0x3E99999A）。
    assert_eq!(
        soft_add(0.1_f32, 0.2_f32).to_bits(),
        0x3E99_9999,
        "0.1+0.2=截断式少 1ulp（emu E1 位级）"
    );
    // 溢出面（IEEE=+inf 0x7F800000）。
    let flt_max = f32::MAX;
    assert_eq!(
        soft_add(flt_max, flt_max).to_bits(),
        0x7FFF_FFFF,
        "FLT_MAX×2=NaN 0x7FFFFFFF（emu E1 位级）"
    );
    // 常规域=IEEE 同值锚＋精确抵消。
    assert_eq!(soft_add(5.25, 1.0).to_bits(), 0x40C8_0000, "5.25+1.0=6.25");
    assert_eq!(soft_add(5.25, 0.5).to_bits(), 0x40B8_0000, "5.25+0.5=5.75");
    assert_eq!(soft_add(-5.0, 3.0).to_bits(), 0xC000_0000, "−5+3=−2");
    assert_eq!(
        soft_add(3.0, -5.0).to_bits(),
        0xC000_0000,
        "序换=−2（emu E1）"
    );
    assert_eq!(
        soft_sub(2.5, 2.5).to_bits(),
        0x0000_0000,
        "精确抵消=+0.0（emu E1）"
    );
    assert_eq!(
        soft_add(1.0, 1e-45).to_bits(),
        0x3F80_0000,
        "1+1e-45 对阶吞噬=1.0"
    );
}

// ===== TIMER-W4：TIMER-EV3 落码契约 F1–F6 消费（2026-12-08 R178） =====
//
// 证据：docs/evidence/e0231.md 增补（TIMER-EV3，R177）＋
// evidence/summaries/e0231-timerev3-{static,emu}.txt（probe 40/40＋19/19）。
// 预期位型全部机械解析自 emu 摘要在档行（不手抄中间量——软核域以产品
// soft_add/soft_sub 单源原语对合）。

/// F1 重基体真读法（TIMER-EV3 ③ EM2 位级）：`node.due←soft_sub(due, 值源)`
/// ＋`[堆+0x44] tick++`（预置 100→101）＝rebase_family 显式面位型对拍；
/// tick_count_044 翻面核（推进支恰 1／空转 0——T6 pair2 钉）；data[0] 哨兵
/// 消解注记（分配遗留槽零写零读）＝软核单源对合承载。
#[test]
fn timer_ev3_rebase_true_read_e0231() {
    use war3::tick_consumers::TimerTierChain;
    use war3::world_runtime::softfloat::soft_sub;

    let mk = |due: f32, seq: u32| war3::tick_consumers::TimerNode {
        due_04: due,
        flags_010: 0,
        enabled_012: 1,
        seq_014: seq,
        callback: FamilyCallback::DispatchStation,
        period: 1.0,
        tier: Some(TimerTierChain {
            base_014: 1,
            remaining_016: 0,
            mod_018: 0.0,
            armed_bit4: false,
        }),
    };
    // EMU2 向量：nodeA.due 12.5⊗10.0=2.5＝0x40200000 位级；nodeB.due
    // 9.9⊗10.0=引擎软核直算位型（EMU1 附注 −0.1f 域 0xBDCCCCCD）；data[0]
    // 哨兵位型不出现（分配遗留槽——EV2 旧读退役面）。
    let mut d = TimerDomain::default();
    d.insert(0, mk(12.5, 1));
    d.insert(0, mk(9.9, 2));
    d.families[0].tick_count_044 = 100; // EM2 预置
    let moved = d.rebase_family(0, 10.0);
    assert_eq!(moved, 2, "堆全节点平移");
    let a = &d.families[0].heap;
    let got_a = a.iter().find(|n| n.seq_014 == 1).expect("nodeA");
    assert_eq!(
        got_a.due_04.to_bits(),
        0x4020_0000,
        "EMU2：12.5⊗10.0=2.5 位级（soft_sub 读法）"
    );
    let got_b = a.iter().find(|n| n.seq_014 == 2).expect("nodeB");
    assert_eq!(
        got_b.due_04.to_bits(),
        soft_sub(9.9_f32, 10.0).to_bits(),
        "EMU2：9.9⊗10.0=引擎直算逐位一致（软核单源对合）"
    );
    assert_ne!(
        got_b.due_04.to_bits(),
        0x4141_4141,
        "data[0] 哨兵 41414141 不出现＝EV2 旧读退役"
    );
    // G3 销案（TIMER-EV4 F1 / EM1a·EM1b，2026-12-08 TIMER-W5）：引擎 0x6f0528b0
    // 真字节实得 9.9 − 10.0 = LE 00cdccbd = u32 0xBDCCCD00，与产品
    // crate::math::softfloat::soft_sub（soft_addsub）逐位相等（521/521 零分歧，
    // 见下方 timer_ev4_g3_soft_sub_521_zero_diverge_em1_e0231）。TIMER-EV3 §③
    // e0231.md L1126 所写 0xBDCCCCCD 为抄写笔误（旧证原文不动），旧注记
    // 「~51 ulp 位型分歧归取证域」已销案。
    assert_eq!(
        got_b.due_04.to_bits(),
        0xBDCC_CD00,
        "G3 位钉：9.9 − 10.0 = 0xBDCCCD00（0 ulp 分歧）"
    );
    assert_eq!(
        d.families[0].tick_count_044, 101,
        "EM2：[堆+0x44] 预置 100→101＝重基体 tick++ 伴生"
    );
    assert_eq!(d.families[0].heap.len(), 2, "EM2：count 不变＝纯标量平移");

    // tick 翻面核（T6 pair2 钉＋EM2）：空转支零累加（推进支恰 1 由既有
    // T6c 断言与上方 rebase 伴生承载；暂停/门关帧由翻面断言承载）。
    let mut d = TimerDomain::default();
    let r = d.step_family_with_dt(0, false, 10.0, 1.0);
    assert!(r.fired.is_empty());
    assert_eq!(r.pair_6f034f90_calls, 0, "空转支重基体零调（T6）");
    assert_eq!(
        d.families[0].tick_count_044, 0,
        "空转支零重基 tick（F1 翻面）"
    );
    // 推进支恰 1：cand=1.0=src → 收割窗（空堆）＋tick++。
    let r = d.step_family_with_dt(0, false, 1.0, 1.0);
    assert_eq!(r.pair_6f034f90_calls, 1, "推进支重基体恰 1（T6）");
    assert_eq!(d.families[0].tick_count_044, 1, "推进支恰 1（EM2 位级窗）");
}

/// F2 堆序真语义（TIMER-EV3 ④ EM3 三向量位级）：due 最小堆＋due **相等**
/// 才序号（u32）tie-break；sift 纯指针搬移 due 位型零漂移；pop 返被弹旧根。
/// 产品 heap_less/heap_pop 语义已合＝零行为改动，本测为对拍升级。
#[test]
fn timer_ev3_heap_order_true_semantics_e0231() {
    let mk = |due: f32, seq: u32| war3::tick_consumers::TimerNode {
        due_04: due,
        flags_010: 0,
        enabled_012: 1,
        seq_014: seq,
        callback: FamilyCallback::DispatchStation,
        period: 1.0,
        tier: None,
    };
    // EM3a：1ulp 相异对按 due 精确分序——弹序 [1.0, 0x3F800001(1.0+1ulp),
    // 2.0]，弹出位型逐一零漂移（sift 搬移不触碰 due 位型＝ucomiss 位读法）。
    let mut d = TimerDomain::default();
    d.insert(0, mk(1.0, 1));
    d.insert(0, mk(f32::from_bits(0x3F80_0001), 2));
    d.insert(0, mk(2.0, 3));
    let r = d.step_family_with_dt(0, false, 10.0, 10.0);
    assert_eq!(r.fired.len(), 3);
    assert_eq!(
        r.fired[0].due.to_bits(),
        0x3F80_0000,
        "EM3a：1.0 先出位型零漂移"
    );
    assert_eq!(
        r.fired[1].due.to_bits(),
        0x3F80_0001,
        "EM3a：1.0+1ulp 次出＝1ulp 相异对精确分序、位型保持"
    );
    assert_eq!(
        r.fired[2].due.to_bits(),
        0x4000_0000,
        "EM3a：moving(2.0) 末出位型零漂移"
    );
    // pop 返被弹旧根＝首出值==插入根位型（EM3a 返 eax=旧根位型钉）。
    assert_eq!(r.fired[0].seq, 1, "旧根节点身份跟随");

    // EM3b：due 相等→序号 tie-break（seq7 先于 seq100；ucomiss 相等臂
    // test ah,0x44+jnp→sbb/neg 序号比较）。
    let mut d = TimerDomain::default();
    d.insert(0, mk(5.0, 100));
    d.insert(0, mk(5.0, 7));
    let r = d.step_family_with_dt(0, false, 10.0, 10.0);
    assert_eq!(r.fired.len(), 2);
    assert_eq!(r.fired[0].seq, 7, "EM3b：due 相等 seq7 升根（tie-break）");
    assert_eq!(r.fired[1].seq, 100, "EM3b：seq100 留位次出");

    // EM3c：moving 小者 stop 不换——堆 [根 3.0, 子 8.0] 只根到期（空转支
    // src=10.0, dt=3.0 → cand=3.0 无重基平移）：pop 返根 3.0、子 8.0 留堆
    // 位型零漂移（comiss 不等臂 seta 选路＝moving<子 → stop）；另证推进支
    // src=3.0, dt=3.0 下 G1 rebase 将留堆子 8.0 平移为 5.0 (0x40A00000)。
    let mut d = TimerDomain::default();
    d.insert(0, mk(3.0, 1));
    d.insert(0, mk(8.0, 2));
    let r = d.step_family_with_dt(0, false, 10.0, 3.0);
    assert_eq!(r.fired.len(), 1, "EM3c：阈值 3.0 外子节点零 fire");
    assert_eq!(
        r.fired[0].due.to_bits(),
        0x4040_0000,
        "EM3c：moving 升根弹出"
    );
    assert_eq!(d.families[0].heap.len(), 1, "EM3c：原左子留位");
    assert_eq!(
        d.families[0].heap[0].due_04.to_bits(),
        0x4100_0000,
        "EM3c：子(8.0) 留位位型零漂移（空转支 stop 不换）"
    );
    let mut d_reb = TimerDomain::default();
    d_reb.insert(0, mk(3.0, 1));
    d_reb.insert(0, mk(8.0, 2));
    let r_reb = d_reb.step_family_with_dt(0, false, 3.0, 3.0);
    assert_eq!(r_reb.fired.len(), 1);
    assert_eq!(
        d_reb.families[0].heap[0].due_04.to_bits(),
        0x40A0_0000,
        "G1 推进支：留堆子 8.0 经 rebase(3.0) 平移至 5.0"
    );
}

/// F5 eps=1e-4f 翻面（TIMER-EV3 ②TIMER-W3 值域勘正钉）＋F6 fire 四臂行为面
/// （TIMER-EV3 ⑥ EMU4 四向量——fire_one 层 FireReport 面＋末层延展
/// amount=max(mod,eps) 位级；EM4b 端到端 new_due=soft_add(堆钟,1e-4f)）。
#[test]
fn timer_ev3_eps_and_fire_arms_e0231() {
    use war3::tick_consumers::{TimerTierChain, TIMER_REARM_EPS, TIMER_REARM_EPS_BITS};
    use war3::world_runtime::softfloat::{soft_add, soft_sub};

    // 常量位型对合（EM5/EM6 钉）：1e-4f==0x38D1B717（[0x6fb59394] raw
    // 17 b7 d1 38）。
    assert_eq!(TIMER_REARM_EPS.to_bits(), TIMER_REARM_EPS_BITS);
    assert_eq!(TIMER_REARM_EPS_BITS, 0x38D1_B717, "[0x6fb59394] 位钉");

    let mk_tier = |due: f32, seq: u32, remaining: u16, mod18: f32, armed: bool, periodic: bool| {
        war3::tick_consumers::TimerNode {
            due_04: due,
            flags_010: if periodic { 0x1 } else { 0 },
            enabled_012: 1,
            seq_014: seq,
            callback: FamilyCallback::DispatchStation,
            period: 120.0,
            tier: Some(TimerTierChain {
                base_014: 3,
                remaining_016: remaining,
                mod_018: mod18,
                armed_bit4: armed,
            }),
        }
    };
    // 到期驱动（TIMER-W5 G1 对齐 300.0f 纪元周期）：due=0、now=0、src=300.0、
    // dt=1.0 → 空转支 cand=1.0<300.0（不触发纪元重基平移），threshold=1.0 弹根 fire。
    let step = |d: &mut TimerDomain| d.step_family_with_dt(0, false, 300.0, 1.0);

    // 臂A（EMU4a tier-flip）：word16 2→1≠0＝零延展零登记面（tier_flip=true
    // ＝execute 层早退承载）。
    let mut d = TimerDomain::default();
    d.insert(0, mk_tier(0.0, 1, 2, 10.0, true, false));
    let r = step(&mut d);
    assert_eq!(r.fired.len(), 1);
    let f = &r.fired[0];
    assert!(f.tier_flip && f.rearmed, "臂A：翻转面（无分发）");
    assert_eq!(f.tier_remaining_016, Some(1), "臂A：word16 2→1 位级");
    assert_eq!(
        d.families[0].heap.len(),
        1,
        "臂A：翻转节点重插（零延展零 free）"
    );
    assert_eq!(
        d.families[0].heap[0].tier.expect("tier").remaining_016,
        1,
        "臂A：重插相位=1"
    );

    // 臂B（EMU4b 末层 mod==0）：延展 amount=**eps=1e-4f**（F5 翻面——旧
    // 0.0 退役）＋child bit4 清＋离队旗面（freed＋extend_child）；child
    // due=soft_add(0,1e-4)=1e-4≤阈值 1.0＝同收割重弹直发（引擎同形——
    // 收割循环回调内重装填），EM4b 端到端 new_due=**0x38D1B717** 位级经
    // child 直发 FireReport.due 承载。
    let mut d = TimerDomain::default();
    d.insert(0, mk_tier(0.0, 1, 1, 0.0, true, false));
    let r = step(&mut d);
    assert_eq!(
        r.fired.len(),
        2,
        "臂B：末层延展＋child 同收割重弹直发（收割循环重装填面）"
    );
    let f = &r.fired[0];
    assert!(f.tier_flip && f.tier_extend_child, "臂B：末层延展面");
    assert!(f.freed_to_freelist, "臂B：离队旗落真节点（0x10000 面）");
    assert_eq!(f.tier_remaining_016, Some(0), "臂B：末层相位=0");
    assert_eq!(
        r.fired[1].due.to_bits(),
        0x38D1_B717,
        "臂B/EM4b：child new_due=soft_add(堆钟 0.0, eps)=1e-4f 位型"
    );
    assert!(
        d.families[0].heap.is_empty(),
        "臂B：child 直发非周期臂 free（heap 空）"
    );

    // F5 EM5 三向量（延展量钳）：amount=max(mod, 1e-4f)。堆钟域 50.0
    // （EM5 fixture）＝due=50.0、阈值 60（推进支 src=60、cand=60）。
    //   5e-5→向上钳 1e-4f：child.due=soft_add(50.0,1e-4f)=0x4248001a（EM5
    //   位级——软核 50.0⊗1e-4f 位型，软核单源对合承载）；child 50.0001<60
    //   ＝同收割重弹直发（引擎同形），位型经 FireReport.due 承载。
    let mut d = TimerDomain::default();
    d.insert(0, mk_tier(50.0, 1, 1, 5e-5, true, false));
    let r = d.step_family_with_dt(0, false, 60.0, 60.0);
    assert_eq!(r.fired.len(), 2, "EM5 5e-5：延展＋child 重弹直发");
    assert_eq!(
        r.fired[0].tier_extend_child, true,
        "EM5 5e-5：延展面（向上钳）"
    );
    assert_eq!(
        r.fired[1].due.to_bits(),
        soft_add(50.0_f32, TIMER_REARM_EPS).to_bits(),
        "EM5 5e-5：amount 钳 1e-4f＝child.due=soft_add(50.0,eps)"
    );
    assert_eq!(
        r.fired[1].due.to_bits(),
        0x4248_001a,
        "EM5 5e-5：due bits=0x4248001a（50.0⊗1e-4f 软核位型）"
    );
    //   2.0→不动：child.due=soft_add(50.0,2.0)=52.0=0x42500000（EM5 位级）。
    let mut d = TimerDomain::default();
    d.insert(0, mk_tier(50.0, 1, 1, 2.0, true, false));
    let r = d.step_family_with_dt(0, false, 60.0, 60.0);
    assert_eq!(r.fired.len(), 2, "EM5 2.0：延展＋child 重弹直发");
    assert_eq!(r.fired[0].tier_extend_child, true, "EM5 2.0：延展面");
    assert_eq!(
        r.fired[1].due.to_bits(),
        0x4250_0000,
        "EM5 2.0：amount=max(2.0,eps)=2.0 不动＝52.0 位型"
    );

    // 臂C（EMU4c 直发周期）：延展后实 fire（bit4 已清）＋bit1 周期→word16
    // 重装=base＋due=soft_add(due,120)（eps 门 cmova 死臂不翻）＋9828/30
    // 写站面=execute 层 FireTarget::Timer 正常臂（见 timer_ev3_execute_
    // arms_registration）。
    let mut d = TimerDomain::default();
    d.insert(0, mk_tier(0.0, 1, 0, 10.0, false, true));
    let r = step(&mut d);
    let f = &r.fired[0];
    assert!(!f.tier_flip && f.rearmed, "臂C：直发周期面（分发）");
    assert_eq!(f.tier_remaining_016, Some(3), "臂C：word16 重装=N=base");
    let n = d.families[0].heap[0];
    let nt = n.tier.expect("周期重装");
    assert!(nt.armed_bit4, "臂C：bit4 重置（重装臂）");
    assert_eq!(
        n.due_04.to_bits(),
        0x42F0_0000,
        "臂C/EM4c：new due=soft_add(0,120)=120.0 位型（amount=42f00000）"
    );

    // 臂D（EMU4d＋TIMER-EV4 EM4a 末层 mod<0 非周期）：comiss jb→直发（无延展）
    // ＋清零 one-shot FUN_6f0434f0 撤布防→free；G2 升格 word[+0x16] 终态位钉=Some(0)。
    let mut d = TimerDomain::default();
    d.insert(0, mk_tier(0.0, 1, 1, -1.0, true, false));
    let r = step(&mut d);
    assert_eq!(r.fired.len(), 1);
    let f = &r.fired[0];
    assert!(!f.tier_flip, "臂D：直发＝分发面（非早退）");
    assert!(!f.tier_extend_child, "臂D：无延展（0x6f043670 零调用面）");
    assert!(f.freed_to_freelist, "臂D：清零 one-shot 撤布防→free");
    assert_eq!(
        f.tier_remaining_016,
        Some(0),
        "G2/EM4a 臂D 非周期终态：word[+0x16]==0（旧 None 占位升格引擎钉）"
    );
    assert_eq!(d.families[0].heap.len(), 0, "臂D：零重插（无延展无翻转）");
    assert_eq!(d.free_list_count, 1, "臂D：free 计数（撤布防面）");
    assert_eq!(d.fires, 1, "臂D：直发计数");
    // 软核对合（臂B 钳域自证）：soft_add(0.0,1e-4f)==1e-4f 位型。
    assert_eq!(
        soft_add(0.0_f32, TIMER_REARM_EPS).to_bits(),
        0x38D1_B717,
        "软核 0+x=x 位级＝EM4b 自洽"
    );
    // 软减读回面（F1 消费同源）：soft_sub 语义位型（EMU1 向量抽查）。
    assert_eq!(soft_sub(12.5_f32, 10.0).to_bits(), 0x4020_0000);
}

/// F3 值源链＋F4 宿主A 299 分块（TIMER-EV3 ①⑦⑧）：常量/锚位型钉＋EM8
/// 分块显式输入域对拍（测试内以 299.0 常量+soft_sub 读回模拟块划分——
/// 产品无宿主A 消费位＝显式输入域登记面）。
#[test]
fn timer_ev3_value_source_and_block_dt_e0231() {
    use war3::tick_consumers::{
        va, HOST_A_BLOCK_DT_BITS, SESSION_EDGE_DT_BITS, VALUE_SOURCE_INIT_BITS,
    };
    use war3::world_runtime::softfloat::soft_sub;

    // F3 值源链位型钉：300.0f=0x43960000（EM7）；锚对合（CRT thunk/四微壳/
    // 旁族/堆 ctor/值源 BSS）。
    assert_eq!(
        VALUE_SOURCE_INIT_BITS, 0x4396_0000,
        "EM7：[0x6fbb8268]=300.0f"
    );
    assert_eq!(va::FN_CRT_THUNK_VALUE_SRC_300, 0x6f001bf0, "CRT edx=0x12c");
    assert_eq!(va::FN_HEAP_CTOR, 0x6f02c790, "堆 ctor（初装站 0x6f02c836）");
    assert_eq!(va::DAT_VALUE_SRC_BSS, 0x6fbb8268, "值源初装 BSS 槽");
    assert_eq!(
        va::FN_VALUE_SRC_MICRO_SHELLS,
        [0x6f036da0, 0x6f036db0, 0x6f036dc0, 0x6f036dd0],
        "四微壳（[容器+0x44]←arg 间接寻址形＝[堆+0x48]）"
    );
    assert_eq!(
        va::FN_CLOCK_SLOT_SIDE_FAMILY,
        [0x6f036de0, 0x6f036df0, 0x6f036e00, 0x6f036e10],
        "钟槽旁族（[容器+0x40]←*arg 指针形）"
    );
    assert_eq!(va::DAT_REARM_EPS, 0x6fb59394, "eps 常量槽（F5 对合）");

    // F4 位型钉：299.0f=0x43958000（EM6）；0.1f=0x3DCCCCCD（三站配对步进
    // 恒 dt——E-0327 §①）。
    assert_eq!(
        HOST_A_BLOCK_DT_BITS, 0x4395_8000,
        "EM6：[0x6fbb82d4]=299.0f"
    );
    assert_eq!(SESSION_EDGE_DT_BITS, 0x3DCC_CCCD, "0.1f 恒 dt 位型");
    assert_eq!(va::FN_CRT_THUNK_HOST_DT_299, 0x6f001e20, "CRT edx=0x12b");
    assert_eq!(va::DAT_SESSION_EDGE_DT, 0x6fb593bc, "0.1f 常量槽");
    assert_eq!(
        va::FN_TIMER_EXPIRY_BATCH,
        0x6f02eef0,
        "宿主A 分层档步进（299 分块循环体）"
    );

    // EM8 显式输入域块划分（t=600）：块序 dt=[299.0,299.0,2.0]——块臂
    // &0x6fbb82d4×2＋尾步进 &t 一次（微壳调用窗的产品等位模拟，soft_sub
    // 读回 t−=299＝ja 回环域）。
    let block_dt = f32::from_bits(HOST_A_BLOCK_DT_BITS);
    assert!((block_dt - 299.0).abs() < 1e-4, "299.0f 值域");
    let mut t = 600.0_f32;
    let mut dts = Vec::new();
    while t > block_dt {
        dts.push(block_dt);
        t = soft_sub(t, block_dt); // 宿主A：soft_sub 读回 t−=299
    }
    dts.push(t); // 尾步进(&t)
    assert_eq!(dts.len(), 3, "EM8：微壳恰 3 调");
    assert_eq!(dts[0].to_bits(), 0x4395_8000, "EM8：块1 dt=299.0");
    assert_eq!(dts[1].to_bits(), 0x4395_8000, "EM8：块2 dt=299.0");
    assert_eq!(dts[2].to_bits(), 0x4000_0000, "EM8：尾步进 dt=2.0 位型");
}

/// F6 execute 层写站差异（EV2 ⑤ 读法维持）：臂A tier-flip＝零登记
/// （expired_timer_registration 不写——0x6f043cee 早退面）；分层链走完
/// 末层延展后直发（非 armed）＝registration 写站 0x80204 键＋Extended
/// 句柄（EMU4b→C 链等位：9828/9830 写站位级面）。经 TimerStart native
/// 真通道（extended_channel 分层臂装填——timeout=120/240 造 mod==0 域）。
#[test]
fn timer_ev3_execute_arms_registration_e0231() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::Slot;
    use war3::tick_consumers::TIMER_SELF_SUBSCRIPTION_KEY_E0231;

    let src = "globals\n    integer g_sink = 0\nendglobals\nfunction handler takes nothing returns nothing\nendfunction\n";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let real = |v: f32| Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    };
    let int = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };

    let mut domain = boot_domain(&program);
    // 臂A（timeout=240→N=2、remaining=2）：首到期帧双链 tier_flip＝零登记
    // （EMU4a：0x6fb59828/30 哨兵不变＝registration 保持 None）＋零分发。
    let t1 = domain.core.try_call("CreateTimer", &[]).unwrap().value;
    domain
        .core
        .try_call("TimerStart", &[h_slot(t1), real(240.0), int(0), int(0)])
        .expect("TimerStart 在档");
    let r = domain.on_game_tick(&program, true, false, 120.0);
    assert_eq!(r.fires.len(), 1, "臂A：首档到期帧（due=120 双链仅 t1 在）");
    assert!(r.fires[0].dispatch.is_none(), "臂A：tier_flip 零分发");
    assert!(
        domain.core.expired_timer_registration.is_none(),
        "臂A：零登记（9828/30 哨兵不变面）"
    );

    // 臂B 链（timeout=120→N=1、mod=0）：帧1 空转支（值源=纪元周期 300.0f
    // 常量——TIMER-EV4 G1，子 300 场景零重基＝族钟/dues 恒绝对域）链1 臂A
    // 重臂 due=soft_add(120,120)=240（不回绕）；此时注册链2（due=240、rem=1）。
    // 帧2（dt=120→空转支 cand=240）：链1（rem 1→0）与链2（rem 1→0）
    // 同于 t=240 触发末层延展（mod=0→eps，双 child due=soft_add(240,eps)），
    // 双者均延展早退零分发零登记。
    let t2 = domain.core.try_call("CreateTimer", &[]).unwrap().value;
    domain
        .core
        .try_call("TimerStart", &[h_slot(t2), real(120.0), int(0), int(0)])
        .expect("TimerStart 在档");
    let r = domain.on_game_tick(&program, true, false, 240.0);
    assert_eq!(
        r.fires.len(),
        2,
        "G1 帧2：链1（重臂 due=240）与链2（due=240）同于 t=240 末层延展"
    );
    assert!(
        r.fires.iter().all(|f| f.dispatch.is_none()),
        "帧2：双延展早退零分发"
    );
    assert!(
        domain.core.expired_timer_registration.is_none(),
        "帧2：末层延展零登记（离队旗落真节点面）"
    );
    // 帧3（dt=241→空转支 cand=481）：双延展 child（due=soft_add(240,eps)——
    // GAME-TICK-W R226 供给修正锚值：引擎真值形子 300 零重基，层 due 恒绝对
    // 域 240；旧锚 soft_add(120,eps) 系旧供给「值源=推进读数」重基平移相对域
    // 产物——机制 pin（延展早退/直发序/写站句柄）不变）按序直发（fires=2；
    // 先 child1〔t1〕后 child2〔t2〕），写站落末次直发句柄 t2。
    let r = domain.on_game_tick(&program, true, false, 481.0);
    assert_eq!(r.fires.len(), 2, "G1 帧3：child1 与 child2 依次直发");
    assert!(
        r.fires.iter().all(|f| f.dispatch.is_none()),
        "帧3：timer 通道 dispatch 恒 None（分发声仅 Trigger 通道承载）"
    );
    let expected_child_due =
        war3::math::softfloat::soft_add(240.0_f32, war3::tick_consumers::TIMER_REARM_EPS).to_bits();
    assert_eq!(
        r.fires[0].due.to_bits(),
        expected_child_due,
        "帧3 fire0：child1 due=soft_add(240,eps)"
    );
    assert_eq!(
        r.fires[1].due.to_bits(),
        expected_child_due,
        "帧3 fire1：child2 due=soft_add(240,eps)"
    );
    let reg = domain
        .core
        .expired_timer_registration
        .expect("帧3：直发写站在档");
    assert_eq!(
        reg.expiry_value_01c,
        Some(TIMER_SELF_SUBSCRIPTION_KEY_E0231),
        "臂C/EM4c：0x6fb59828=键 0x80204 写站位级"
    );
    assert_eq!(
        reg.extended_handle, t2,
        "0x6fb59830=Extended 句柄（帧3 末次直发=child2）"
    );
    // 帧4：堆空＝零 fire（双 child 已 free）。
    let r = domain.on_game_tick(&program, true, false, 940.0);
    assert_eq!(r.fires.len(), 0, "帧4：堆空零 fire");
}

// ===== TIMER-W5：TIMER-EV4 落码契约 G1–G5 消费（2026-12-08） =====
//
// 权威证据：docs/evidence/e0231.md 增补（TIMER-EV4，R191）
// 验收向量（LF 归一 SHA-256 机械钉）：
//   - evidence/summaries/e0231-timerev4-static.txt (17/17 PASS, 0 FAIL)
//   - evidence/summaries/e0231-timerev4-emu.txt    (13/13 PASS, 0 FAIL)
// 纪律声明：全部期望值机械解析自上述两份摘要；软浮点走 crate::math::softfloat 单源；
// 纯消费窗零 REA job、零新 E-ID、零 War3.exe 启动/attach。

const TIMER_EV4_STATIC_PATH: &str = "evidence/summaries/e0231-timerev4-static.txt";
const TIMER_EV4_STATIC_LF_SHA256: &str =
    "05db79927bc7b59fe05d3bc0aef5b7910cafaa6d46acea9dbc204200c9e769a7";
const TIMER_EV4_EMU_PATH: &str = "evidence/summaries/e0231-timerev4-emu.txt";
const TIMER_EV4_EMU_LF_SHA256: &str =
    "46b2dd2b7968dd121b8d61a0b7b87e4be7c70070094dfffa468f3342464b9491";

fn sha256_hex_lf(text: &str) -> String {
    let norm = text.replace("\r\n", "\n");
    let digest = common::sha256(norm.as_bytes());
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn load_timerev4_summary(rel: &str, expected_lf_sha256: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    let raw = std::fs::read_to_string(&full)
        .unwrap_or_else(|e| panic!("读取摘要失败 {}: {e}", full.display()));
    let got_sha = sha256_hex_lf(&raw);
    assert_eq!(got_sha, expected_lf_sha256, "{rel} LF 归一 SHA-256 漂移");
    raw.replace("\r\n", "\n")
}

fn extract_token_after<'a>(line: &'a str, marker: &str) -> &'a str {
    let idx = line
        .find(marker)
        .unwrap_or_else(|| panic!("行内缺少标记 {marker:?}: {line:?}"));
    let rest = &line[idx + marker.len()..];
    let end = rest
        .find(|c: char| {
            c.is_whitespace() || matches!(c, ')' | ',' | '\'' | ']' | ':' | '（' | '）')
        })
        .unwrap_or(rest.len());
    &rest[..end]
}

fn parse_hex_u32(tok: &str) -> u32 {
    let body = tok
        .strip_prefix("0x")
        .or_else(|| tok.strip_prefix("0X"))
        .unwrap_or(tok);
    u32::from_str_radix(body, 16).unwrap_or_else(|e| panic!("十六进制解析失败 {tok:?}: {e}"))
}

fn extract_all_hex_u32(s: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if end > start {
                if let Ok(v) = u32::from_str_radix(&s[start..end], 16) {
                    out.push(v);
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// 机械复刻 CPython 3 `random.Random(seed)`（MT19937 `init_by_array` +
/// `_randbelow_with_getrandbits`），用于 EM1 500 组固定种子 `0x20261208` 逐位复跑。
struct PyMt19937 {
    mt: [u32; 624],
    idx: usize,
}

impl PyMt19937 {
    fn new(seed: u32) -> Self {
        let mut mt = [0u32; 624];
        mt[0] = 19_650_218;
        for i in 1..624 {
            let prev = mt[i - 1];
            mt[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        let key = [seed];
        let mut i = 1usize;
        let mut j = 0usize;
        for _ in 0..624 {
            let prev = mt[i - 1];
            mt[i] = (mt[i] ^ (prev ^ (prev >> 30)).wrapping_mul(1_664_525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= 624 {
                mt[0] = mt[623];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
        }
        for _ in 0..623 {
            let prev = mt[i - 1];
            mt[i] =
                (mt[i] ^ (prev ^ (prev >> 30)).wrapping_mul(1_566_083_941)).wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                mt[0] = mt[623];
                i = 1;
            }
        }
        mt[0] = 0x8000_0000;
        Self { mt, idx: 624 }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 624 {
            for k in 0..624 {
                let y = (self.mt[k] & 0x8000_0000) | (self.mt[(k + 1) % 624] & 0x7fff_ffff);
                let mag = if y & 1 != 0 { 0x9908_b0df } else { 0 };
                self.mt[k] = self.mt[(k + 397) % 624] ^ (y >> 1) ^ mag;
            }
            self.idx = 0;
        }
        let mut y = self.mt[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    fn getrandbits(&mut self, k: u32) -> u32 {
        self.next_u32() >> (32 - k)
    }

    fn randbelow(&mut self, n: u32) -> u32 {
        let k = 32 - n.leading_zeros();
        loop {
            let r = self.getrandbits(k);
            if r < n {
                return r;
            }
        }
    }

    fn randint(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.randbelow((hi - lo + 1) as u32) as i32
    }

    fn choice<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.randbelow(items.len() as u32) as usize]
    }
}

/// 独立逐指令参照模型（`FUN_6f0528b0` 软减＋`FUN_6f052b50` `bsr` NLZ，
/// 对照 `e0231-timerev4-static.txt` F1 与 `probe_e0231_timerev4_emu.py` EM1）。
fn ref_6f0528b0_soft_sub_bits(abits: u32, bbits: u32) -> u32 {
    let bneg = bbits ^ 0x8000_0000; // 0x6f0528c4: xor eax, 0x80000000
    let ea = abits & 0x7f80_0000;
    let eb = bneg & 0x7f80_0000;
    if ea == 0 {
        return bneg;
    }
    if eb == 0 {
        return abits;
    }
    let sig = |bits: u32| -> i32 {
        let s = (bits as i32) >> 31;
        let m = (((bits & 0x007f_ffff) | 0x0080_0000) << 1) as i32;
        (m ^ s).wrapping_sub(s)
    };
    let mut sa = sig(abits);
    let mut sb = sig(bneg);
    let d = eb.wrapping_sub(ea) as i32;
    let res_exp = if d > 0 {
        if d >= 0x0b80_0000 {
            return bneg; // 0x6f052920: cmp ecx, 0xb800000
        }
        sa >>= d >> 23;
        eb
    } else {
        if d <= -0x0b80_0000 {
            return abits; // 0x6f05292f: cmp ecx, 0xf4800000
        }
        sb >>= (-d) >> 23;
        ea
    };
    let sum = sa.wrapping_add(sb);
    if sum == 0 {
        return 0;
    }
    let sign = (sum as u32) & 0x8000_0000;
    let abs = sum.wrapping_abs() as u32;
    // FUN_6f052b50 (0x6f052b57 bsr; je->0x20; 31 - bsr)
    let nlz = if abs == 0 {
        32
    } else {
        31 - (31 - abs.leading_zeros())
    } as i32;
    let shift = 8 - nlz;
    let norm = if shift >= 0 {
        abs >> shift
    } else {
        abs << (-shift)
    };
    let mant = norm & 0x007f_ffff; // 0x6f052987: and edi, 0x7fffff
    let exp = res_exp.wrapping_add(((shift - 1) as u32) << 23);
    mant | exp | sign
}

/// G5 登记面五件零行为＋双摘要 SHA-256 钉与四族步进核 call 序机械对拍
/// （`e0231-timerev4-{static,emu}.txt` 17/17＋13/13）。
#[test]
fn timer_ev4_summary_pins_and_g5_anchors_e0231() {
    use war3::tick_consumers::{va, TIMER_FAMILY_PAIRS, TIMER_FOUR_STEPS};

    let st = load_timerev4_summary(TIMER_EV4_STATIC_PATH, TIMER_EV4_STATIC_LF_SHA256);
    let em = load_timerev4_summary(TIMER_EV4_EMU_PATH, TIMER_EV4_EMU_LF_SHA256);
    assert!(
        st.lines().any(|l| l == "SUMMARY: 17/17 PASS, 0 FAIL"),
        "static 摘要计数行"
    );
    assert!(
        em.lines().any(|l| l == "SUMMARY: 13/13 PASS, 0 FAIL"),
        "emu 摘要计数行"
    );

    // G5-① FloatMini 仅 1 槽勘正＋CAgentField 19 类 slot3＋NIpse::CRlAgent +0x58 CDynTable
    let l_fm = st
        .lines()
        .find(|l| l.contains("FloatMini vt "))
        .expect("FloatMini 行");
    assert_eq!(
        va::VT_FLOAT_MINI,
        parse_hex_u32(extract_token_after(l_fm, "FloatMini vt "))
    );
    assert_eq!(
        va::FN_FLOAT_MINI_SLOT0,
        parse_hex_u32(extract_token_after(l_fm, "slot0="))
    );
    assert_eq!(
        va::RTTI_COL_INTEGER_ADJACENT,
        parse_hex_u32(extract_token_after(l_fm, "[+4]="))
    );
    let l_int = st
        .lines()
        .find(|l| l.contains("紧邻 Integer vt "))
        .expect("Integer 行");
    assert_eq!(
        va::VT_INTEGER,
        parse_hex_u32(extract_token_after(l_int, "紧邻 Integer vt "))
    );
    assert_eq!(
        va::RTTI_COL_INTEGER_ADJACENT,
        parse_hex_u32(extract_token_after(l_int, "COL="))
    );
    let slot3_vt_rows = st
        .lines()
        .filter(|l| l.trim_start().starts_with("slot3 @ 0x"))
        .count();
    assert_eq!(
        va::CAGENT_FIELD_SLOT3_VT_COUNT,
        slot3_vt_rows,
        "G5-①：0x6f043d80 .rdata 合法 RTTI 虚表数=19"
    );
    let l_a2 = st
        .lines()
        .find(|l| l.starts_with("[PASS] A2."))
        .expect("A2");
    assert_eq!(
        va::FN_CAGENT_FIELD_SLOT3,
        parse_hex_u32(extract_token_after(l_a2, "A2."))
    );
    assert_eq!(
        va::FN_PROJECTILE_POS_SLOT3,
        parse_hex_u32(extract_token_after(l_a2, "覆写为 "))
    );
    let l_host = st
        .lines()
        .find(|l| l.contains("宿主虚表 "))
        .expect("宿主虚表行");
    let l_der = st
        .lines()
        .find(|l| l.contains("派生虚表 "))
        .expect("派生虚表行");
    assert_eq!(
        va::VT_NIPSE_CRL_AGENT,
        parse_hex_u32(extract_token_after(l_host, "宿主虚表 "))
    );
    assert_eq!(
        va::VT_CAGENT_BASE_ABS,
        parse_hex_u32(extract_token_after(l_der, "派生虚表 "))
    );
    assert_eq!(va::CRL_AGENT_DYNTABLE_OFFSET, 0x58);
    let l_ag = st
        .lines()
        .find(|l| l.contains("AGILE_DATA vt "))
        .expect("AGILE_DATA 行");
    let l_aq = st
        .lines()
        .find(|l| l.contains("16 块 0x48B 对象 vt "))
        .expect("AgileAgentQuery 行");
    assert_eq!(
        va::VT_AGILE_DATA,
        parse_hex_u32(extract_token_after(l_ag, "AGILE_DATA vt "))
    );
    assert_eq!(
        va::VT_AGILE_AGENT_QUERY,
        parse_hex_u32(extract_token_after(l_aq, "对象 vt "))
    );

    // G5-② 0x6f0444e0 CListener slot2 清理链＋尾跳 0x6f044500→0x6f043e10（EM5b 静态可达）
    let l_44e0 = st
        .lines()
        .find(|l| l.contains("0x6f0444e0 E8="))
        .expect("0x6f0444e0 上游行");
    let hexes_44e0 = extract_all_hex_u32(l_44e0);
    assert_eq!(hexes_44e0[0], va::FN_CLISTENER_SLOT2_CLEANUP);
    assert_eq!(hexes_44e0[1], va::SITE_RANGELISTENER_SLOT2_CALL);
    assert_eq!(&hexes_44e0[2..6], &va::VT_CLISTENER_SLOT2_OWNERS[..]);
    assert!(
        st.lines()
            .any(|l| l.contains("0x6f044500:") && l.contains("jmp") && l.contains("0x6f043e10")),
        "G5-②：0x6f044500 尾跳 0x6f043e10"
    );
    assert_eq!(va::SITE_CLISTENER_SLOT2_TAIL_JMP, 0x6f04_4500);
    assert_eq!(va::FN_CAGENT_FIELD_SLOT2_HANDLE_CLEAR, 0x6f04_3e10);
    assert_eq!(va::FN_CLISTENER_UNSUB_SHIM, 0x6f03_9540);

    // G5-③ 0x6fbe40a8 / 0x6fbe40a4 双槽写方域
    let l_a8_w = st
        .lines()
        .find(|l| l.trim_start().starts_with("W @ 0x"))
        .expect("a8 写站行");
    assert_eq!(
        va::SITE_HANDLE_TABLE_FAST_WRITE,
        parse_hex_u32(extract_token_after(l_a8_w, "W @ "))
    );
    assert_eq!(va::DAT_HANDLE_TABLE_FAST_SLOT, 0x6fbe_40a8);
    assert_eq!(va::DAT_HANDLE_TABLE_OWNER_SLOT, 0x6fbe_40a4);
    assert_eq!(va::FN_HANDLE_TABLE_CTOR, 0x6f02_d4d0);
    assert_eq!(va::FN_HANDLE_TABLE_DTOR, 0x6f02_e3c0);
    let l_a4_w = st
        .lines()
        .find(|l| l.contains("0x6fbe40a4 拥有者槽"))
        .expect("a4 写站行");
    let a4_sites: Vec<u32> = extract_all_hex_u32(l_a4_w)
        .into_iter()
        .filter(|&v| v != va::DAT_HANDLE_TABLE_OWNER_SLOT)
        .collect();
    assert_eq!(
        a4_sites.as_slice(),
        &va::SITE_HANDLE_TABLE_OWNER_WRITES[..],
        "G5-③：0x6fbe40a4 恰 4 写站机械对合"
    );

    // G5-④ 四微壳＋钟槽旁族 .reloc 六通道全零死模板定性
    let l_rel = st
        .lines()
        .find(|l| l.contains("全 DLL HIGHLOW 重定位总数="))
        .expect("reloc 总数行");
    let parsed_total: u32 = extract_token_after(l_rel, "重定位总数=")
        .parse()
        .expect("u32");
    assert_eq!(va::GAME_DLL_HIGHLOW_RELOC_TOTAL, parsed_total);
    assert!(
        st.lines()
            .any(|l| l.contains("八微壳 + 0x6f036d80 .reloc 命中数: [0, 0, 0, 0, 0, 0, 0, 0, 0]")),
        "G5-④：八微壳+哨兵 .reloc 全零"
    );
    assert_eq!(va::FN_VALUE_SRC_DEAD_TEMPLATE_GUARD, 0x6f03_6d80);

    // G5-⑤ NLZ FUN_6f052b50=bsr ＋ G1 四族步进核 call 序机械对合
    let l_f1 = st
        .lines()
        .find(|l| l.starts_with("[PASS] F1."))
        .expect("F1");
    assert!(
        l_f1.contains("FUN_6f0528b0") && l_f1.contains("FUN_6f052b50") && l_f1.contains("bsr NLZ"),
        "G5-⑤：软减＋NLZ bsr 行在档"
    );
    assert_eq!(va::FN_SOFT_SUB, 0x6f05_28b0);
    assert_eq!(va::FN_SOFT_NLZ, 0x6f05_2b50);
    assert_eq!(va::FN_SOFT_FMOD, 0x6f05_3df0);
    assert_eq!(va::FN_EXTENDED_START_CORE, 0x6f04_30d0);
    assert_eq!(va::FN_EXTENDED_DISARM, 0x6f04_34f0);

    let step_lines: Vec<&str> = st
        .lines()
        .filter(|l| l.trim_start().starts_with("步进核 0x"))
        .collect();
    assert_eq!(step_lines.len(), 4, "G1：四族步进核全在档");
    for (idx, line) in step_lines.iter().enumerate() {
        let hs = extract_all_hex_u32(line);
        assert_eq!(hs.len(), 7, "步进核 + 6 calls: {line}");
        let (reap, rebase) = TIMER_FAMILY_PAIRS[idx];
        assert_eq!(hs[1], 0x6f05_29d0, "call0=soft_add");
        assert_eq!(hs[2], va::FN_SOFT_SUB, "call1=soft_sub(cand,值源)");
        assert_eq!(hs[3], va::FN_SOFT_SUB, "call2=soft_sub(carry,0)");
        assert_eq!(hs[4], reap, "call3=收割①");
        assert_eq!(hs[5], rebase, "call4=重基");
        assert_eq!(hs[6], reap, "call5=收割②");
        assert!(
            TIMER_FOUR_STEPS
                .iter()
                .any(|&(_, step_va)| step_va == hs[0]),
            "步进核 VA 在表: {:#x}",
            hs[0]
        );
    }
}

/// G1 主链 300s 纪元重基两段收割挂接位级对拍（`e0231-timerev4-emu.txt` EM2a/EM2b/EM2c）。
#[test]
fn timer_ev4_g1_epoch_rebase_two_pass_em2_e0231() {
    use war3::math::softfloat::soft_sub;

    let em = load_timerev4_summary(TIMER_EV4_EMU_PATH, TIMER_EV4_EMU_LF_SHA256);
    let lines: Vec<&str> = em.lines().collect();

    let f1_idx = lines
        .iter()
        .position(|l| l.trim_start().starts_with("帧1 "))
        .expect("EM2 帧1 行");
    let f2_idx = lines
        .iter()
        .position(|l| l.trim_start().starts_with("帧2 "))
        .expect("EM2 帧2 行");

    let parse_fire = |line: &str| -> (u32, u32, u32) {
        let seq: u32 = extract_token_after(line, "seq=").parse().expect("seq");
        let due_bits = parse_hex_u32(extract_token_after(line, "("));
        let ep: u32 = extract_token_after(line, "epoch_in_cb=")
            .parse()
            .expect("epoch_in_cb");
        (seq, due_bits, ep)
    };

    let f1_now_exp: f32 = extract_token_after(lines[f1_idx], "now=").parse().unwrap();
    let f1_ep_exp: u32 = extract_token_after(lines[f1_idx], "epoch=")
        .parse()
        .unwrap();
    let f1_cnt_exp: usize = extract_token_after(lines[f1_idx], "count=")
        .parse()
        .unwrap();
    let f1_n4_rem_exp: f32 = extract_token_after(lines[f1_idx], "N4_rem=")
        .parse()
        .unwrap();
    let f1_fires_exp: Vec<(u32, u32, u32)> = lines[f1_idx + 1..f2_idx]
        .iter()
        .filter(|l| l.contains("fire:"))
        .map(|l| parse_fire(l))
        .collect();
    assert_eq!(f1_fires_exp.len(), 4, "EM2a 帧1 恰 4 fire");

    let f2_now_exp: f32 = extract_token_after(lines[f2_idx], "now=").parse().unwrap();
    let f2_ep_exp: u32 = extract_token_after(lines[f2_idx], "epoch=")
        .parse()
        .unwrap();
    let f2_cnt_exp: usize = extract_token_after(lines[f2_idx], "count=")
        .parse()
        .unwrap();
    let f2_fires_exp: Vec<(u32, u32, u32)> = lines[f2_idx + 1..]
        .iter()
        .take_while(|l| l.contains("fire:"))
        .map(|l| parse_fire(l))
        .collect();
    assert_eq!(f2_fires_exp.len(), 2, "EM2b 帧2 恰 2 fire");
    let l_em2b = lines
        .iter()
        .find(|l| l.starts_with("[PASS] EM2b."))
        .expect("EM2b 行");
    let f2_n2_next_exp: f32 = extract_token_after(l_em2b, "N2_next_due=").parse().unwrap();

    let l_em2c = lines
        .iter()
        .find(|l| l.starts_with("[PASS] EM2c."))
        .expect("EM2c 行");
    let em2c_now_bits_exp = parse_hex_u32(extract_token_after(l_em2c, "now_bits="));
    let em2c_ep_exp: u32 = extract_token_after(l_em2c, "epoch=").parse().unwrap();

    // 构造 EM2 初始态：now=295.0, epoch=0, src=300.0, N1..N4
    let mk = |seq: u32, due: f32, period: f32, periodic: bool| war3::tick_consumers::TimerNode {
        due_04: due,
        flags_010: if periodic { 0x1 } else { 0 },
        enabled_012: 1,
        seq_014: seq,
        callback: FamilyCallback::DispatchStation,
        period,
        tier: None,
    };
    let mut d = TimerDomain::default();
    d.families[0].now_040 = 295.0;
    d.families[0].tick_count_044 = 0;
    d.insert(0, mk(1, 298.0, 0.0, false));
    d.insert(0, mk(2, 299.0, 2.5, true));
    d.insert(0, mk(3, 300.5, 0.0, false));
    d.insert(0, mk(4, 305.0, 0.0, false));

    // EM2a 帧1：dt=7.0, src=300.0 (cand=302.0 >= 300.0 -> 推进支两段收割夹重基)
    let r1 = d.step_family_with_dt(0, false, 300.0, 7.0);
    assert_eq!((r1.pair_6f035100_calls, r1.pair_6f034f90_calls), (2, 1));
    assert_eq!(
        d.families[0].now_040.to_bits(),
        f1_now_exp.to_bits(),
        "EM2a now"
    );
    assert_eq!(d.families[0].tick_count_044, f1_ep_exp, "EM2a epoch");
    assert_eq!(
        d.families[0].heap.len() + 1,
        f1_cnt_exp,
        "EM2a 堆余 2 节点（含 data[0] 哨兵 count=3）"
    );
    let got_f1: Vec<(u32, u32, u32)> = r1
        .fired
        .iter()
        .map(|f| (f.seq, f.due.to_bits(), f.epoch_044))
        .collect();
    assert_eq!(
        got_f1, f1_fires_exp,
        "EM2a 帧1 全序（含 N2 周期 2.5≤dt 7.0 跨纪元同帧双发）"
    );
    let n4 = d.families[0]
        .heap
        .iter()
        .find(|n| n.seq_014 == 4)
        .expect("N4 留堆");
    assert_eq!(
        soft_sub(n4.due_04, d.families[0].now_040).to_bits(),
        f1_n4_rem_exp.to_bits(),
        "EM2a 跨纪元 remaining=soft_sub(5.0,2.0)=3.0 守恒"
    );

    // EM2b 帧2：dt=4.0, src=300.0 (cand=6.0 < 300.0 -> 空转支单收割)
    let r2 = d.step_family_with_dt(0, false, 300.0, 4.0);
    assert_eq!((r2.pair_6f035100_calls, r2.pair_6f034f90_calls), (1, 0));
    assert_eq!(
        d.families[0].now_040.to_bits(),
        f2_now_exp.to_bits(),
        "EM2b now"
    );
    assert_eq!(d.families[0].tick_count_044, f2_ep_exp, "EM2b epoch 保持");
    assert_eq!(
        d.families[0].heap.len() + 1,
        f2_cnt_exp,
        "EM2b 堆余 1 节点（含 data[0] 哨兵 count=2）"
    );
    let got_f2: Vec<(u32, u32, u32)> = r2
        .fired
        .iter()
        .map(|f| (f.seq, f.due.to_bits(), f.epoch_044))
        .collect();
    assert_eq!(got_f2, f2_fires_exp, "EM2b 帧2 新纪元顺序触发");
    assert_eq!(
        d.families[0].heap[0].due_04.to_bits(),
        f2_n2_next_exp.to_bits(),
        "EM2b N2 重臂 6.5 留堆"
    );

    // EM2c ε 冲零门：carry = 5e-7 < [0x6fb59470]=8e-7 -> +0.0f (0x00000000) 且 epoch++
    let mut dc = TimerDomain::default();
    dc.families[0].now_040 = 1.0;
    dc.families[0].tick_count_044 = 0;
    let rc = dc.step_family_with_dt(0, false, 1.0, 5e-7);
    assert!(rc.fired.is_empty());
    assert_eq!(
        dc.families[0].now_040.to_bits(),
        em2c_now_bits_exp,
        "EM2c：carry=5e-7<8e-7 冲零为 +0.0f"
    );
    assert_eq!(
        dc.families[0].tick_count_044, em2c_ep_exp,
        "EM2c：epoch 0→1"
    );
}

/// G2 臂D `word[+0x16]` 终态位钉（`e0231-timerev4-emu.txt` EM4a/EM4b＋非分层 `bit4=0` 零触）。
#[test]
fn timer_ev4_g2_arm_d_word16_em4_e0231() {
    use war3::tick_consumers::TimerTierChain;

    let em = load_timerev4_summary(TIMER_EV4_EMU_PATH, TIMER_EV4_EMU_LF_SHA256);
    let l_one = em
        .lines()
        .find(|l| l.contains("臂D 非周期(真跑 0x6f0434f0):"))
        .expect("EM4a 行");
    let l_per = em
        .lines()
        .find(|l| l.contains("臂D 周期  (不调 0x6f0434f0):"))
        .expect("EM4b 行");

    let one_w14: u16 = extract_token_after(l_one, "w14=").parse().unwrap();
    let one_w16_exp: u16 = extract_token_after(l_one, "w16=").parse().unwrap();
    assert!(l_one.contains("cap670=[]"), "EM4a 670 零调");

    let per_w14: u16 = extract_token_after(l_per, "w14=").parse().unwrap();
    let per_w16_exp: u16 = extract_token_after(l_per, "w16=").parse().unwrap();
    let per_amount_bits_exp = parse_hex_u32(extract_token_after(l_per, "cap670=['"));

    let mk_arm_d = |w14: u16, armed_bit4: bool, periodic: bool| war3::tick_consumers::TimerNode {
        due_04: 0.0,
        flags_010: if periodic { 0x1 } else { 0 },
        enabled_012: 1,
        seq_014: 1,
        callback: FamilyCallback::DispatchStation,
        period: 120.0,
        tier: Some(TimerTierChain {
            base_014: w14,
            remaining_016: 1,
            mod_018: -1.0,
            armed_bit4,
        }),
    };

    // EM4a 分层臂D 非周期终态：Some(0)、不重插、入自由链、非早退。
    let mut d_one = TimerDomain::default();
    d_one.insert(0, mk_arm_d(one_w14, true, false));
    let r_one = d_one.step_family_with_dt(0, false, 300.0, 1.0);
    assert_eq!(r_one.fired.len(), 1);
    let f_one = &r_one.fired[0];
    assert!(!f_one.tier_flip && !f_one.tier_extend_child && !f_one.rearmed);
    assert!(f_one.freed_to_freelist);
    assert_eq!(
        f_one.tier_remaining_016,
        Some(one_w16_exp),
        "EM4a：分层臂D 非周期终态 word[+0x16]==0"
    );
    assert!(d_one.families[0].heap.is_empty(), "EM4a：670 零调零重插");
    assert_eq!(d_one.free_list_count, 1);

    // EM4b 分层臂D 周期终态：Some(w14)、bit4 回置、amount=120.0f (0x42F00000) 重插。
    let mut d_per = TimerDomain::default();
    d_per.insert(0, mk_arm_d(per_w14, true, true));
    let r_per = d_per.step_family_with_dt(0, false, 300.0, 1.0);
    assert_eq!(r_per.fired.len(), 1);
    let f_per = &r_per.fired[0];
    assert!(!f_per.tier_flip && !f_per.tier_extend_child && f_per.rearmed);
    assert!(!f_per.freed_to_freelist);
    assert_eq!(
        f_per.tier_remaining_016,
        Some(per_w16_exp),
        "EM4b：分层臂D 周期终态 word[+0x16]←word[+0x14]"
    );
    assert_eq!(d_per.families[0].heap.len(), 1, "EM4b：670 调 1 次重插");
    let rearmed = d_per.families[0].heap[0];
    let rt = rearmed.tier.expect("EM4b tier 保持");
    assert!(rt.armed_bit4, "EM4b：bit4 回置 (ext+0x10=0x12)");
    assert_eq!(rt.remaining_016, per_w16_exp);
    assert_eq!(
        rearmed.due_04.to_bits(),
        per_amount_bits_exp,
        "EM4b：重插 amount=120.0f (0x42F00000)"
    );
    assert_eq!(rearmed.period.to_bits(), per_amount_bits_exp);

    // 非分层臂D（bit4=0）：word[+0x16] 全程零触（保持 None），包括 tier=None 与 armed_bit4=false。
    let mut d_flat = TimerDomain::default();
    d_flat.insert(0, mk_arm_d(0, false, false));
    let r_flat = d_flat.step_family_with_dt(0, false, 300.0, 1.0);
    assert_eq!(r_flat.fired.len(), 1);
    assert_eq!(
        r_flat.fired[0].tier_remaining_016, None,
        "G2：非分层臂D (bit4=0) word[+0x16] 零触保持 None"
    );

    let mut d_none = TimerDomain::default();
    d_none.insert(
        0,
        war3::tick_consumers::TimerNode {
            due_04: 0.0,
            flags_010: 0,
            enabled_012: 1,
            seq_014: 2,
            callback: FamilyCallback::DispatchStation,
            period: -10.0,
            tier: None,
        },
    );
    let r_none = d_none.step_family_with_dt(0, false, 300.0, 1.0);
    assert_eq!(
        r_none.fired[0].tier_remaining_016, None,
        "G2：tier=None 保持 None"
    );
}

/// G3 软减 521 向量零分歧销案（`e0231-timerev4-emu.txt` EM1a/EM1b：21 定向＋500 随机
/// `0x20261208`＝521/521 逐位一致，`9.9 - 10.0 = 0xBDCCCD00` 销案旧注记）。
#[test]
fn timer_ev4_g3_soft_sub_521_zero_diverge_em1_e0231() {
    use war3::math::softfloat::soft_sub;

    let em = load_timerev4_summary(TIMER_EV4_EMU_PATH, TIMER_EV4_EMU_LF_SHA256);
    let l_99 = em
        .lines()
        .find(|l| l.contains("soft_sub(9.9, 10.0):"))
        .expect("EM1 9.9-10.0 行");
    let emu_99_exp = parse_hex_u32(extract_token_after(l_99, "emu u32="));
    let le_99_exp = extract_token_after(l_99, "LE bytes=");
    let prod_99_exp = parse_hex_u32(extract_token_after(l_99, "prod soft_addsub="));
    assert_eq!(emu_99_exp, prod_99_exp, "EM1a 摘要 emu==prod");

    let got_99 = soft_sub(9.9_f32, 10.0_f32).to_bits();
    assert_eq!(
        got_99, emu_99_exp,
        "G3/EM1a：9.9 − 10.0 = 0xBDCCCD00（非 L1126 误抄 0xBDCCCCCD）"
    );
    let le_bytes = got_99.to_le_bytes();
    let le_hex = format!(
        "{:02x}{:02x}{:02x}{:02x}",
        le_bytes[0], le_bytes[1], le_bytes[2], le_bytes[3]
    );
    assert_eq!(le_hex, le_99_exp, "G3/EM1a：小端字节 00cdccbd");

    let l_em1b = em
        .lines()
        .find(|l| l.starts_with("[PASS] EM1b."))
        .expect("EM1b 行");
    let seed = parse_hex_u32(extract_token_after(l_em1b, "（"));
    assert_eq!(seed, 0x2026_1208, "EM1b 固定种子机械解析");
    assert!(
        l_em1b.contains("521/521") && l_em1b.contains("dir_bad=0 rand_bad=0"),
        "EM1b 零分歧计数"
    );

    // 21 组定向向量（逐项对齐 probe_e0231_timerev4_emu.py EM1）
    let directed: [(f32, f32); 21] = [
        (12.5, 10.0),
        (9.9, 10.0),
        (5.25, 1.0),
        (0.3, 0.1),
        (0.1, 0.2),
        (0.0, 0.0),
        (-0.0, 0.0),
        (0.0, -0.0),
        (-0.0, -0.0),
        (1.0, 0.99999994),
        (300.0, 299.0),
        (300.0001, 300.0),
        (10.0, 9.9),
        (1e-4, 1e-4),
        (1e-38, 2e-38),
        (3.4028235e38, -3.4028235e38),
        (1.0, 1e-7),
        (1.0, 1e-8),
        (120.0, 119.99999),
        (-12.5, 10.0),
        (-9.9, -10.0),
    ];
    let mut checked = 0usize;
    for (idx, &(a, b)) in directed.iter().enumerate() {
        let ab = a.to_bits();
        let bb = b.to_bits();
        let prod = soft_sub(a, b).to_bits();
        let oracle = ref_6f0528b0_soft_sub_bits(ab, bb);
        assert_eq!(
            prod, oracle,
            "G3 定向向量 #{idx} ({a}, {b}): prod={prod:#010X} vs ref={oracle:#010X}"
        );
        checked += 1;
    }

    // 500 组固定种子 0x20261208 随机向量（与 CPython MT19937 逐位一致）
    let mut rng = PyMt19937::new(seed);
    for idx in 0..500 {
        let ea_opts = [0, rng.randint(1, 240), rng.randint(120, 135)];
        let ea = rng.choice(&ea_opts) as u32;
        let eb_opts = [0, ea as i32, (ea as i32 + rng.randint(-25, 25)).max(1)];
        let eb = rng.choice(&eb_opts) as u32;
        let ab =
            ((rng.randint(0, 1) as u32) << 31) | (ea << 23) | (rng.randint(0, 0x7f_ffff) as u32);
        let bb =
            ((rng.randint(0, 1) as u32) << 31) | (eb << 23) | (rng.randint(0, 0x7f_ffff) as u32);
        if idx == 0 {
            assert_eq!((ab, bb), (0x3cc2_ce42, 0x4032_c1c4), "MT19937 首向量对合");
        } else if idx == 499 {
            assert_eq!((ab, bb), (0x6230_92bc, 0x003a_6621), "MT19937 末向量对合");
        }
        let prod = soft_sub(f32::from_bits(ab), f32::from_bits(bb)).to_bits();
        let oracle = ref_6f0528b0_soft_sub_bits(ab, bb);
        assert_eq!(
            prod, oracle,
            "G3 随机向量 #{idx} ({ab:#010X}, {bb:#010X}): prod={prod:#010X} vs ref={oracle:#010X}"
        );
        checked += 1;
    }
    assert_eq!(checked, 521, "G3：21 定向＋500 随机＝521/521 零分歧销案");
}

/// G4 `soft_fmod(x, 120.0)` 整除域／正域 170 点零负／负超时 `-130.0` 入分层臂D 位钉
/// （`e0231-timerev4-emu.txt` EM3a/EM3b/EM3c）。
#[test]
fn timer_ev4_g4_soft_fmod_divisible_and_neg_timeout_em3_e0231() {
    use war3::math::softfloat::soft_fmod;
    use war3::tick_consumers::timer_start_e0231;

    let em = load_timerev4_summary(TIMER_EV4_EMU_PATH, TIMER_EV4_EMU_LF_SHA256);
    let l_3a = em
        .lines()
        .find(|l| l.starts_with("[PASS] EM3a."))
        .expect("EM3a 行");
    let zero_bits_exp = parse_hex_u32(extract_token_after(l_3a, "14 点全 "));
    assert_eq!(zero_bits_exp, 0x0000_0000);

    // EM3a：k*120 (k=0..10, 100, -1, -2) 共 14 点全部精确 +0.0f (0x00000000)
    let exact_ks: [i32; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 100, -1, -2];
    for &k in &exact_ks {
        let got = soft_fmod((k * 120) as f32, 120.0).to_bits();
        assert_eq!(
            got, zero_bits_exp,
            "G4/EM3a：soft_fmod({}*120, 120) 应精确 +0.0f，得 {got:#010X}",
            k
        );
    }

    // EM3b：正数域 k*120 ± 8 ulp (k=1..=10 共 170 点) 零负值
    let l_3b = em
        .lines()
        .find(|l| l.starts_with("[PASS] EM3b."))
        .expect("EM3b 行");
    let neg_exp: usize = extract_token_after(l_3b, "neg_count=").parse().unwrap();
    let mut tested = 0usize;
    let mut neg_cnt = 0usize;
    for k in 1..=10 {
        let bu = ((k * 120) as f32).to_bits();
        for du in -8i32..=8i32 {
            let x = f32::from_bits(bu.wrapping_add_signed(du));
            let u = soft_fmod(x, 120.0).to_bits();
            if u & 0x8000_0000 != 0 {
                neg_cnt += 1;
            }
            tested += 1;
        }
    }
    assert_eq!(tested, 170, "G4/EM3b：10×17=170 点全覆盖");
    assert_eq!(neg_cnt, neg_exp, "G4/EM3b：正数域零负值");

    // EM3c：StartCore(timeout=-130.0) → word14=word16=0xFFFF, bit4=1, mod=0xC1200005
    let l_3c = em
        .lines()
        .find(|l| l.contains("StartCore(timeout=-130.0):"))
        .expect("EM3c StartCore 行");
    let w14_exp = parse_hex_u32(extract_token_after(l_3c, "word14=")) as u16;
    let w16_exp = parse_hex_u32(extract_token_after(l_3c, "word16=")) as u16;
    let ext10_exp = parse_hex_u32(extract_token_after(l_3c, "ext+0x10="));
    let mod_bits_exp = parse_hex_u32(extract_token_after(l_3c, "mod="));

    let face = timer_start_e0231(0.0, -130.0, false, 1, false, true);
    let tier = face
        .node
        .tier
        .expect("EM3c：-130.0 经 idiv+movzx 误入分层臂");
    assert_eq!(tier.base_014, w14_exp, "EM3c word14=0xFFFF");
    assert_eq!(tier.remaining_016, w16_exp, "EM3c word16=0xFFFF");
    assert_eq!(tier.armed_bit4, (ext10_exp & 0x10) != 0, "EM3c bit4 置位");
    assert_eq!(
        tier.mod_018.to_bits(),
        mod_bits_exp,
        "EM3c mod=0xC1200005 (-10.0 < 0)"
    );
    assert!(tier.mod_018 < 0.0, "负超时 ≤ -120 非整倍产出 mod < 0");

    // 端到端闭环：该负超时装填出的 tier 在末层 (remaining=1→0) 直接触发臂D (非周期 Some(0))
    let mut final_node = face.node;
    final_node.due_04 = 0.0;
    final_node.tier = Some(war3::tick_consumers::TimerTierChain {
        remaining_016: 1,
        ..tier
    });
    let mut d = TimerDomain::default();
    d.insert(0, final_node);
    let r = d.step_family_with_dt(0, false, 300.0, 1.0);
    assert_eq!(r.fired.len(), 1);
    assert!(!r.fired[0].tier_flip, "负超时末层直发（臂D）");
    assert_eq!(
        r.fired[0].tier_remaining_016,
        Some(0),
        "负超时臂D 非周期终态 word[+0x16]=0"
    );
}
