//! 触发器事件源刀面 e2e（E-0231 刀16+E-0211 增补P/Q 消费，2026-11-16）：
//! 事件 journal 逐边落档（注册→监听挂载→fire→分发站→动作环）+**触发顺序
//! 证据序**（族最小堆：到期+注册序平键——事实J，非 JASS API 名序）+嵌套
//! 重入（0x15 尾排空=嵌套动作环形）+回放确定性（同程序同带⇒同 journal）
//! +源侧三态登记档钉死（TimerEvent 唯一 Closed 源；Pending 无自主激发；
//! Unsupported 红线）。

#![allow(dead_code)]

use war3::script_runtime::compiler;

use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::tick_exec::{
    replay, ReplayStep, TickExecCore, TickExecDomain, TriggerJournalOp,
};
use war3::world_events::{trigger_sources, ConsumerStatus};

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

/// 装配件（所有权件——CompiledProgram 全借用形）。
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

fn boot_domain(program: &CompiledProgram<'_>) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    let out = domain.run_named(program, "<init>");
    assert!(matches!(out, boot::RunOutcome::Ran { .. }), "{out:?}");
    domain
}

fn run_fn(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) -> i32 {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran { result, .. } => result.expect("vm err").return_value.unwrap_or(0),
        other => panic!("{other:?}"),
    }
}

/// journal 边判别名（结构断言用——不比对具体进入字）。
fn kind(op: &TriggerJournalOp) -> &'static str {
    match op {
        TriggerJournalOp::Registered { .. } => "Registered",
        TriggerJournalOp::GameStateWritten { .. } => "GameStateWritten",
        TriggerJournalOp::PlayerStateWritten { .. } => "PlayerStateWritten",
        TriggerJournalOp::RegistrationRejected { .. } => "RegistrationRejected",
        TriggerJournalOp::Family1Armed { .. } => "Family1Armed",
        TriggerJournalOp::Tick { .. } => "Tick",
        TriggerJournalOp::TimerFire { .. } => "TimerFire",
        TriggerJournalOp::Dispatched { .. } => "Dispatched",
        TriggerJournalOp::ActionRun { .. } => "ActionRun",
        // E-0211 增补Z 消费（2026-12-05）：条件叶逐条调码行（域层 fire 路径）。
        TriggerJournalOp::ConditionRun { .. } => "ConditionRun",
        TriggerJournalOp::TimerHandlerRun { .. } => "TimerHandlerRun",
        TriggerJournalOp::ReentrantDrain { .. } => "ReentrantDrain",
        TriggerJournalOp::HostRun { .. } => "HostRun",
        TriggerJournalOp::DeathEmitted { .. } => "DeathEmitted",
        TriggerJournalOp::DeathFireCore { .. } => "DeathFireCore",
        TriggerJournalOp::RegionEmitted { .. } => "RegionEmitted",
        TriggerJournalOp::RegionFireCore { .. } => "RegionFireCore",
        TriggerJournalOp::PlayerResultEmitted { .. } => "PlayerResultEmitted",
        TriggerJournalOp::PlayerResultFireCore { .. } => "PlayerResultFireCore",
        TriggerJournalOp::PlayerResultCleared { .. } => "PlayerResultCleared",
        TriggerJournalOp::GroupEnumCollected { .. } => "GroupEnumCollected",
        TriggerJournalOp::ForGroupPlanned { .. } => "ForGroupPlanned",
        TriggerJournalOp::ForGroupMemberRun { .. } => "ForGroupMemberRun",
        // E-0309 I3 消费（2026-12-02 I2-W）：物品事件发射两边。
        TriggerJournalOp::ItemEmitted { .. } => "ItemEmitted",
        TriggerJournalOp::ItemFireCore { .. } => "ItemFireCore",
        // GAME-TICK-W R226 接线（E-0231 WSIM 整合窗）：族2/3/4 派发执行位三边。
        TriggerJournalOp::FamilyDispatch { .. } => "FamilyDispatch",
        TriggerJournalOp::Family4Patrol { .. } => "Family4Patrol",
        TriggerJournalOp::Family4PatrolRejected { .. } => "Family4PatrolRejected",
        // DOTA-PURCHASE-W 消费（d37481428·E-0256 增补十一）：售卖单位购买路径三边
        // （入边/发射边/单键激发核 0x8030d；基线同步 2026-12-19 TESTVEC-SYNC-W）。
        TriggerJournalOp::PurchaseRequested { .. } => "PurchaseRequested",
        TriggerJournalOp::SellUnitEmitted { .. } => "SellUnitEmitted",
        TriggerJournalOp::SellUnitFireCore { .. } => "SellUnitFireCore",
    }
}

/// seq 单调且稠密（1..=len）。
fn assert_seq_dense(domain: &TickExecDomain) {
    let journal = domain.core.trigger_journal();
    for (i, e) in journal.iter().enumerate() {
        assert_eq!(e.seq, i as u32 + 1, "seq 应稠密单调");
    }
}

// ===== 1) 全链 journal：注册→监听→fire→分发站→动作环；同 due 触发序 =====

/// 三个监听同一到期时刻（两触发器+一 TimerStart handler）：**触发顺序=注册
/// 序**（族最小堆平键 [node+0x14] tiebreak——E-0231 事实J 证据序，非 API
/// 名序）；trace 编码执行序=123；journal 边序=Tick→（TimerFire→Dispatched
/// →ActionRun|TimerHandlerRun）×N 交错。
#[test]
fn journal_full_chain_and_same_due_order() {
    let src = "\
type trigger extends handle
type timer extends handle
globals
    integer trace = 0
endglobals
function A1 takes nothing returns nothing
    set trace = trace * 10 + 1
endfunction
function A2 takes nothing returns nothing
    set trace = trace * 10 + 2
endfunction
function H1 takes nothing returns nothing
    set trace = trace * 10 + 3
endfunction
function arm takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local timer t3 = CreateTimer()
    call TriggerAddAction(t1, function A1)
    call TriggerAddAction(t2, function A2)
    call TriggerRegisterTimerEvent(t1, 0.05, false)
    call TriggerRegisterTimerEvent(t2, 0.05, false)
    call TimerStart(t3, 0.05, false, function H1)
endfunction
function read_trace takes nothing returns integer
    return trace
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");
    // P③/P④ 边界：双 kind=显式输入（2=AND 族——空条件表折算=1 过 TEST）。
    let triggers: Vec<i32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    assert_eq!(triggers.len(), 2, "注册恰两条（键 0x80204）");
    for &t in &triggers {}

    // 未到期窗：Tick 边零 fire（0.03 帧＝推进支，TIMER-W5 G1 重基平移
    // due: 0.05 → soft_sub(0.05, 0.03) = 0x3ca3d70b）。
    let r = domain.on_game_tick(&program, true, false, 0.03);
    assert!(r.fires.is_empty());
    // 到期窗（TIMER-W5 / TIMER-EV4 G1 主链重基挂接）：0.05 帧 dt=0.02→cand=
    // 0x3ca3d70b ≥ 重基后 due 0x3ca3d70b→三 fire 于 t=0.05 当帧按注册序触发
    // （旧「0.05 帧零 fire、0.12 帧才触发」系 G1 挂接前未平移 due 所致假延迟）
    // ——journal 快照先于读回运行（HostRun 边）。
    let r = domain.on_game_tick(&program, true, false, 0.05);
    assert_eq!(r.fires.len(), 3, "G1：重基后于 t=0.05 当帧三者齐发");
    assert_seq_dense(&domain);
    let names: Vec<&str> = domain
        .core
        .trigger_journal()
        .iter()
        .map(|e| kind(&e.op))
        .collect();
    let trace = run_fn(&mut domain, &program, "read_trace");
    assert_eq!(trace, 123, "执行序=注册序（t1→t2→timer）");

    // 尾窗结构（arm 后）：〔未到期窗 Tick〕+到期窗 Tick→(TimerFire→
    // Dispatched→ActionRun)×2→TimerFire→TimerHandlerRun。
    let tail: Vec<&str> = names[names.len() - 9..].to_vec();
    assert_eq!(
        tail,
        vec![
            "Tick",
            "TimerFire",
            "Dispatched",
            "ActionRun",
            "TimerFire",
            "Dispatched",
            "ActionRun",
            "TimerFire",
            "TimerHandlerRun",
        ],
        "fire 逐条交错（收集后执行的产品结构如实落档）"
    );

    // 注册行：两条 Registered（键 0x80204、句柄=源句柄域）+三条监听挂载。
    let journal = domain.core.trigger_journal();
    let registered: Vec<_> = journal
        .iter()
        .filter(|e| matches!(e.op, TriggerJournalOp::Registered { .. }))
        .collect();
    assert_eq!(registered.len(), 2);
    for e in &registered {
        let TriggerJournalOp::Registered {
            native,
            key,
            trigger,
            handle,
        } = e.op
        else {
            unreachable!()
        };
        assert_eq!(native, "TriggerRegisterTimerEvent");
        assert_eq!(key, Some(0x80204));
        assert!(triggers.contains(&trigger));
        assert!(
            (war3::script_runtime::tick_exec::TIMER_HANDLE_BASE
                ..war3::script_runtime::tick_exec::HEVENT_HANDLE_BASE)
                .contains(&handle),
            "TimerEvent 返回句柄=源句柄域"
        );
    }
    let armed: Vec<_> = journal
        .iter()
        .filter(|e| matches!(e.op, TriggerJournalOp::Family1Armed { .. }))
        .collect();
    assert_eq!(armed.len(), 3, "双通道监听挂载各一条");
    for e in &armed {
        let TriggerJournalOp::Family1Armed { due, periodic, .. } = e.op else {
            unreachable!()
        };
        assert!((due - 0.05f32).abs() < 1e-6, "due=注册时族时刻+timeout");
        assert!(!periodic);
    }
    // fire 行：node_seq 升序（注册序 tiebreak）。
    let fires: Vec<u32> = journal
        .iter()
        .filter_map(|e| match e.op {
            TriggerJournalOp::TimerFire { node_seq, .. } => Some(node_seq),
            _ => None,
        })
        .collect();
    assert_eq!(fires.len(), 3);
    assert!(fires[0] < fires[1] && fires[1] < fires[2], "堆平键=注册序");
    // 分发站行：两触发器按注册序、全部 Fired。
    let dispatched: Vec<i32> = journal
        .iter()
        .filter_map(|e| match e.op {
            TriggerJournalOp::Dispatched { trigger, .. } => Some(trigger),
            _ => None,
        })
        .collect();
    assert_eq!(dispatched, triggers, "分发序=注册序");
    for e in journal.iter() {
        if let TriggerJournalOp::Dispatched { outcome, .. } = &e.op {
            assert!(
                matches!(
                    outcome,
                    war3::script_runtime::trigger_events::DispatchOutcome::Fired(_)
                ),
                "空条件表 AND 折=过 TEST：{outcome:?}"
            );
        }
    }
}

// ===== 2) 嵌套 TriggerExecute 重入（0x15 尾排空=嵌套动作环形） =====

/// t1 动作 A1 内 TriggerExecute(t2)：t2.B1 在 A1 的 0x15 尾**即时**排空
/// （引擎=动作环同步嵌套——M④/增补M 重入协议），先于 t1.A2；trace=123；
/// journal 在 ActionRun(A1) 与 ActionRun(A2) 之间落 ReentrantDrain([B1])。
#[test]
fn nested_trigger_execute_reentrancy() {
    let src = "\
type trigger extends handle
globals
    integer trace = 0
    trigger inner = null
endglobals
function B1 takes nothing returns nothing
    set trace = trace * 10 + 2
endfunction
function A1 takes nothing returns nothing
    set trace = trace * 10 + 1
    call TriggerExecute(inner)
endfunction
function A2 takes nothing returns nothing
    set trace = trace * 10 + 3
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    set inner = CreateTrigger()
    call TriggerAddAction(inner, function B1)
    call TriggerAddAction(t, function A1)
    call TriggerAddAction(t, function A2)
    call TriggerRegisterTimerEvent(t, 0.05, false)
endfunction
function read_trace takes nothing returns integer
    return trace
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
    let outer = triggers[0];

    let r = domain.on_game_tick(&program, true, false, 0.05);
    assert_eq!(r.fires.len(), 1);
    let trace = run_fn(&mut domain, &program, "read_trace");
    assert_eq!(trace, 123, "嵌套序=A1→B1→A2（同步重入非尾批）");

    let names: Vec<&str> = domain
        .core
        .trigger_journal()
        .iter()
        .map(|e| kind(&e.op))
        .collect();
    // ActionRun 边在 run_entry 收口后落档（嵌套排空发生在 run 内）——
    // ReentrantDrain 位于 A1 的 ActionRun 边**之前**、Dispatched 之后
    // （末位 HostRun=read_trace 读回运行）。
    let tail: Vec<&str> = names[names.len() - 5..].to_vec();
    assert_eq!(
        tail,
        vec![
            "Dispatched",
            "ReentrantDrain",
            "ActionRun",
            "ActionRun",
            "HostRun"
        ],
        "嵌套排空边落在 A1 运行内（先于 A1/A2 收口边）"
    );
    // ReentrantDrain 恰一行（B1 进入字）。
    let drains: Vec<_> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ReentrantDrain { entries } => Some(entries.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(drains.len(), 1);
    assert_eq!(drains[0].len(), 1, "单条嵌套动作");
}

// ===== 3) 回放确定性：同程序同带⇒同 journal+同域可观察面 =====

/// 带含：门关帧/暂停帧/周期重臂窗/类型级 kind 源＋fire 门统计值（产品显式输入
/// ——E-0211 增补Z C8：两枚 kind 出自域对象表，旧带步 `SetEvalKinds{trigger,..}`
/// 逐触发器写面撤销）；双跑 journal 全量相等+定时器域/注册表/全局 hits 同值。
#[test]
fn replay_tape_determinism() {
    let src = "\
type trigger extends handle
type timer extends handle
globals
    integer hits = 0
endglobals
function A takes nothing returns nothing
    set hits = hits + 1
endfunction
function H takes nothing returns nothing
    set hits = hits + 10
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    local timer m = CreateTimer()
    call TriggerAddAction(t, function A)
    call TriggerRegisterTimerEvent(t, 0.02, true)
    call TimerStart(m, 0.05, false, function H)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();

    let eval_kinds = |domain: &mut TickExecDomain| {
        let t = domain.core.registry.registrations()[0].trigger;
        t
    };
    // 带构造（先起一域定 fire 门统计值步骤的触发器句柄，回放带按句柄复放）。
    let probe = {
        let mut d = replay(&program, &[ReplayStep::Call { name: "arm" }]);
        eval_kinds(&mut d)
    };
    let tape: Vec<ReplayStep<'_>> = vec![
        ReplayStep::Call { name: "<init>" },
        // 建触发器前给类型级 kind 源（折算 AND 族／fire 门初值 2）。
        ReplayStep::SetKindSource {
            fold_kind: 2,
            gate_initial: 2,
        },
        ReplayStep::Call { name: "arm" },
        ReplayStep::SetGateStat {
            trigger: probe,
            value: 2,
        },
        ReplayStep::Tick {
            gate_open: false,
            paused: false,
            now: 0.01,
        },
        ReplayStep::Tick {
            gate_open: true,
            paused: false,
            now: 0.02,
        },
        ReplayStep::Tick {
            gate_open: true,
            paused: true,
            now: 0.03,
        },
        ReplayStep::Tick {
            gate_open: true,
            paused: false,
            now: 0.05,
        },
        ReplayStep::Tick {
            gate_open: true,
            paused: false,
            now: 0.1,
        },
    ];
    let a = replay(&program, &tape);
    let b = replay(&program, &tape);
    assert_seq_dense(&a);
    assert_eq!(
        a.core.trigger_journal(),
        b.core.trigger_journal(),
        "同程序同带⇒同 journal（回放确定性契约）"
    );
    assert_eq!(a.core.timer_domain, b.core.timer_domain);
    assert_eq!(
        a.core.registry.registrations(),
        b.core.registry.registrations()
    );
    // 交叉可观察面（TIMER-W5 / TIMER-EV4 G1 主链重基挂接＋TIMER-EV2 ②③）：
    // 门关帧零步进；0.02 帧推进支 A#1 触发重臂 0.04→重基平移 A=0.02、H≈0.03、
    // now=0；暂停帧（0.03）+0x40 不写零 fire；0.05 帧 dt=0.02→cand=0.02≥A(0.02)
    // →A#2 当帧触发重臂 0.04（H≈0.03>0.02 留堆）；0.10 帧 dt=0.05→cand=0.07≥
    // H(0.03)/A(0.04)/A(0.06)→堆序 H→A#3→A#4（重臂 0.08>0.07 停）＝hits 14
    // （旧 13 系 G1 挂接前 0.02 帧未重基导致丢 1 次 A 周期）。
    let hits_a = a.global("hits").map(|c| c.value);
    let hits_b = b.global("hits").map(|c| c.value);
    assert_eq!(hits_a, hits_b);
    assert_eq!(
        hits_a,
        Some(4 + 10),
        "G1：A 四击（0.02×1＋0.05×1＋0.10×2）+H 一击（0.10 帧）"
    );
    // 周期重臂行+门关帧边各在档。
    let ops = a.core.trigger_journal();
    assert!(ops.iter().any(|e| matches!(
        e.op,
        TriggerJournalOp::Tick {
            gate_open: false,
            ..
        }
    )));
    assert!(ops
        .iter()
        .any(|e| matches!(e.op, TriggerJournalOp::TimerFire { rearmed: true, .. })));
    assert!(ops
        .iter()
        .any(|e| matches!(e.op, TriggerJournalOp::TimerHandlerRun { .. })));
    // 暂停帧：Tick 边在档但零 TimerFire（该帧无 fire 行——下一非暂停帧补）。
    let tick_rows: Vec<bool> = ops
        .iter()
        .filter_map(|e| match e.op {
            TriggerJournalOp::Tick { paused, .. } => Some(paused),
            _ => None,
        })
        .collect();
    assert_eq!(tick_rows.iter().filter(|p| **p).count(), 1, "恰一暂停帧");
}

// ===== 4) 门/暂停/结构化拒的 journal 边 =====

#[test]
fn gate_pause_and_registration_reject_edges() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};

    let src = "\
type timer extends handle
globals
    integer hits = 0
endglobals
function H takes nothing returns nothing
    set hits = hits + 1
endfunction
function arm takes nothing returns nothing
    local timer m = CreateTimer()
    call TimerStart(m, 0.01, false, function H)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");

    // 门关帧（FUN_6f02efc0 门）：Tick 边在档、零 fire、零步进。
    let r = domain.on_game_tick(&program, false, false, 0.5);
    assert!(!r.gate_open && r.fires.is_empty());
    assert_eq!(domain.core.timer_domain.families[0].tick_count_044, 0);
    assert!(matches!(
        domain.core.trigger_journal().last().map(|e| &e.op),
        Some(TriggerJournalOp::Tick {
            gate_open: false,
            ..
        })
    ));
    // 暂停帧（[timer+0x4c]&1）：Tick 边在档、零步进零 fire（T6a——E-0231
    // 增补（TIMER-ELAPSED-EV）emu：+0x40 不写；旧读「推进照走」勘误退役）。
    let r = domain.on_game_tick(&program, true, true, 0.5);
    assert!(r.fires.is_empty());
    // TIMER-W4 F1 翻面（TIMER-EV3 ③ EM2＋T6 pair2）：暂停帧零重基 tick。
    assert_eq!(
        domain.core.timer_domain.families[0].tick_count_044, 0,
        "暂停帧零累加"
    );
    assert_eq!(
        domain.core.timer_domain.families[0].now_040, 0.0,
        "暂停帧 +0x40 不写（T6a）"
    );
    // 放行帧（TIMER-EV2 ②：0.5 帧=空转支基=cand 0<0.01 零 fire；0.6 帧
    // dt=0.1→cand=0.1≥0.01 到期）：fire+handler 落档。
    let r = domain.on_game_tick(&program, true, false, 0.5);
    assert_eq!(r.fires.len(), 0, "空转支基=cand 0 零 fire（TIMER-EV2 ②）");
    let r = domain.on_game_tick(&program, true, false, 0.6);
    assert_eq!(r.fires.len(), 1);
    assert!(domain
        .core
        .trigger_journal()
        .iter()
        .any(|e| matches!(e.op, TriggerJournalOp::TimerHandlerRun { .. })));

    // 注册族拒绝返面：③值域门=结构化拒沿守（锚=native fn VA）；①型门=
    // Q1（E-0269 增补 JGAP-EV）空事件句柄＋journal 边（va=实际入口）；
    // 被拒=零注册行。
    let mut core = TickExecCore::new();
    let t = core.try_call("CreateTrigger", &[]).unwrap().value;
    let h = |v: i32| Slot {
        kind: slot_kind::HANDLE,
        value: v,
    };
    let err = core
        .try_call("TriggerRegisterGameEvent", &[h(t), h(0xb)])
        .unwrap_err();
    assert_eq!(err.anchor, 0x6f1f_9570);
    let err = core
        .try_call("TriggerRegisterPlayerEvent", &[h(t)])
        .unwrap_err();
    assert_eq!(err.anchor, 0x6f1f_9a20);
    // GameStateEvent 型门拒（Q1 继承形：null 支直 ret——返空事件句柄，
    // GameState 专属登记不落；journal 恰一边、va=实际入口 0x6f1f9650）。
    let out = core
        .try_call(
            "TriggerRegisterGameStateEvent",
            &[
                h(0xdead),
                h(0),
                h(0),
                Slot {
                    kind: slot_kind::REAL,
                    value: 0,
                },
            ],
        )
        .unwrap();
    assert_eq!(out.kind, slot_kind::HANDLE);
    assert_eq!(out.value, 0, "Q1 空事件句柄");
    assert!(core.game_state_subscriptions().is_empty());
    assert!(core.registry.registrations().is_empty());
    let rejected: Vec<_> = core
        .trigger_journal()
        .iter()
        .filter(|e| matches!(e.op, TriggerJournalOp::RegistrationRejected { .. }))
        .collect();
    assert_eq!(rejected.len(), 3, "三次拒各落一 edge（两值域门＋一型门）");
    let gate_reject = &rejected[2];
    match &gate_reject.op {
        TriggerJournalOp::RegistrationRejected { native, va } => {
            assert_eq!(*native, "TriggerRegisterGameStateEvent");
            assert_eq!(*va, 0x6f1f_9650, "va=实际入口（REGISTRATION_FAMILY 行）");
        }
        ref other => panic!("应 RegistrationRejected：{other:?}"),
    }
    // 成功注册+值域内枚举（0x100∈GameEvent 域——已证发射站键 0x80300 同键）。
    let out = core
        .try_call("TriggerRegisterGameEvent", &[h(t), h(0x100)])
        .unwrap();
    assert!(out.value != 0);
    let last = core.trigger_journal().last().unwrap();
    match last.op {
        TriggerJournalOp::Registered {
            native,
            key,
            trigger,
            ..
        } => {
            assert_eq!(native, "TriggerRegisterGameEvent");
            assert_eq!(key, Some(0x80300), "键算术=0x80200+枚举");
            assert_eq!(trigger, t);
        }
        ref other => panic!("应注册行：{other:?}"),
    }
}

#[test]
fn player_chat_registration_keeps_source_and_match_arguments() {
    let compiled = compile(
        r#"
type trigger extends handle
type player extends handle
type event extends handle

globals
    string chat_prefix = "go"
endglobals

function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    local string prompt = chat_prefix + " now"
    call TriggerRegisterPlayerChatEvent(null, Player(0), "ignore", true)
    call TriggerRegisterPlayerChatEvent(t, Player(2), "ready", true)
    call TriggerRegisterPlayerChatEvent(t, Player(4), prompt, false)
endfunction
"#,
    );
    let assembled = assemble(&compiled);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_fn(&mut domain, &program, "arm");

    let registrations = domain.core.registry.registrations();
    assert_eq!(registrations.len(), 2);
    for (registration, (player, pattern, exact_match)) in registrations
        .iter()
        .zip([(2, "ready", true), (4, "go now", false)])
    {
        assert_eq!(registration.native.name, "TriggerRegisterPlayerChatEvent");
        assert_eq!(registration.player, Some(player));
        let chat = registration.chat.expect("chat registration arguments");
        assert_eq!(chat.exact_match, exact_match);
        assert_eq!(
            domain
                .string_text(program.symbol_names, chat.pattern_id)
                .as_deref(),
            Some(pattern)
        );
    }
}

// ===== 5) 源侧三态登记档钉死（world_events::trigger_sources） =====

/// 21 行与 REGISTRATION_FAMILY 名集对合；三态分类钉死（**E-0263 §6 扩张
/// 后口径：Closed 11/21 有分母**——TimerEvent+VariableEvent+GameStateEvent
/// +死亡族三面〔DeathEvent/UnitEvent/PlayerUnitEvent〕+FilterUnitEvent/
/// UnitInRange/PlayerStateEvent/PlayerEvent/PlayerAllianceChange；Pending=
/// 近闭空洞〔EnterRegion/LeaveRegion/PlayerChatEvent〕+域在档消费语义
/// 未取〔TimerExpire/Dialog×2/GameEvent〕；Unsupported=无证据域红线）；
/// 每行 chain/evidence 非空（可追溯下限）。
#[test]
fn trigger_sources_pinned() {
    use std::collections::BTreeSet;
    let rows = trigger_sources();
    assert_eq!(rows.len(), 21, "注册族 21 行全表");
    let names: BTreeSet<&str> = rows.iter().map(|e| e.name).collect();
    let family: BTreeSet<&str> = war3::script_runtime::trigger_events::REGISTRATION_FAMILY
        .iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, family, "源侧表与注册族表名集对合（零漏零多）");
    for e in rows {
        assert!(!e.chain.is_empty(), "{} chain 空", e.name);
        assert!(!e.evidence.is_empty(), "{} evidence 空", e.name);
    }
    let status = |name: &str| {
        rows.iter()
            .find(|e| e.name == name)
            .unwrap_or_else(|| panic!("{name} 缺行"))
            .status
    };
    // Closed 13 行（E-0263 §6 定谳 11+E-0267 区域收口 2——分母=21）。
    let closed_count = rows
        .iter()
        .filter(|e| e.status == ConsumerStatus::Closed)
        .count();
    assert_eq!(
        closed_count, 13,
        "E-0263 §6 11+E-0267 区域 2=Closed 13/21（分母钉死）"
    );
    for name in ["TriggerRegisterEnterRegion", "TriggerRegisterLeaveRegion"] {
        assert_eq!(status(name), ConsumerStatus::Closed, "{name}（E-0267）");
    }
    for name in [
        "TriggerRegisterTimerEvent",
        "TriggerRegisterVariableEvent",
        "TriggerRegisterGameStateEvent",
        "TriggerRegisterDeathEvent",
        "TriggerRegisterUnitEvent",
        "TriggerRegisterFilterUnitEvent",
        "TriggerRegisterUnitInRange",
        "TriggerRegisterPlayerStateEvent",
        "TriggerRegisterPlayerEvent",
        "TriggerRegisterPlayerUnitEvent",
        "TriggerRegisterPlayerAllianceChange",
    ] {
        assert_eq!(status(name), ConsumerStatus::Closed, "{name}");
    }
    // Pending：近闭空洞（聊天派发体——零点火面）+域在档消费语义未取
    // （区域两行经 E-0267 收口移出）。
    for name in [
        "TriggerRegisterTimerExpireEvent",
        "TriggerRegisterGameEvent",
        "TriggerRegisterPlayerChatEvent",
        "TriggerRegisterDialogEvent",
        "TriggerRegisterDialogButtonEvent",
    ] {
        assert_eq!(status(name), ConsumerStatus::Pending, "{name}");
    }
    // Unsupported：源=无证据域（单位状态变更/trackable 交互）红线不实现。
    for name in [
        "TriggerRegisterUnitStateEvent",
        "TriggerRegisterTrackableHitEvent",
        "TriggerRegisterTrackableTrackEvent",
    ] {
        assert_eq!(status(name), ConsumerStatus::Unsupported, "{name}");
    }
    // 顺序纪律注记在档（证据序声明——非 JASS API 名序）。
    assert!(rows
        .iter()
        .any(|e| e.chain.contains("FUN_6f0370f0") && e.status == ConsumerStatus::Closed));
}
