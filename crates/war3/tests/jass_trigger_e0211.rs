//! E-0211 增补M 消费测试：触发器对象域+0x0f 函数引用+TriggerExecute 重入
//! 动作环（证据=`evidence/summaries/e0211m-trigger.txt`+面2 既有 raw）。

#![allow(dead_code)]

use war3::script_runtime::compiler;

use war3::jass::stream::load_stream;
use war3::jass::{slot_kind, EXIT_COMPLETED};
use war3::script_runtime::boot::{self, run_named_in, CompiledProgram, BOOT_OP_LIMIT};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::stream_vm::{NativeBridge, Slot, StringHeap, VmSession};
use war3::script_runtime::trigger_host::TriggerHost;

// ===== 组合桥：触发器域优先，其余记录回放 =====

struct TriggerBridge {
    host: TriggerHost,
    calls: std::cell::RefCell<Vec<String>>,
    strings: StringHeap,
}

impl TriggerBridge {
    fn new() -> Self {
        TriggerBridge {
            host: TriggerHost::new(),
            calls: std::cell::RefCell::new(Vec::new()),
            strings: StringHeap::new(),
        }
    }
}

fn sig_argc(sig: &str) -> usize {
    let body = &sig[1..sig.find(')').unwrap()];
    let b = body.as_bytes();
    let mut n = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b';' | b' ' => i += 1,
            b'H' => {
                i += 1;
                while i < b.len() && b[i].is_ascii_lowercase() {
                    i += 1;
                }
                n += 1;
            }
            b'B' | b'C' | b'I' | b'R' | b'S' | b'V' => {
                i += 1;
                n += 1;
            }
            _ => i += 1,
        }
    }
    n
}

fn sig_ret(sig: &str) -> u8 {
    let r = &sig[sig.find(')').unwrap() + 1..];
    let r = r.trim_end_matches(';');
    match r.as_bytes().first() {
        Some(b'B') => slot_kind::BOOLEAN,
        Some(b'I') => slot_kind::INTEGER,
        Some(b'R') => slot_kind::REAL,
        Some(b'S') => slot_kind::STRING,
        Some(b'H') | Some(b'C') => slot_kind::HANDLE,
        _ => 0,
    }
}

impl NativeBridge for TriggerBridge {
    fn info(&self, name: &str) -> Option<(u8, u8)> {
        war3::jass::native(name).map(|e| (sig_argc(e.sig) as u8, sig_ret(e.sig)))
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        self.calls.borrow_mut().push(name.to_string());
        match self.host.call(name, args) {
            Ok(Some(slot)) => slot,
            // 非触发器域：记录回放 0（测试源内此类调用只取副作用面）。
            Ok(None) => Slot { kind: 0, value: 0 },
            Err(e) => panic!("触发器域证据未闭合面被调：{e:?}"),
        }
    }

    fn intern_string(&mut self, text: &str) -> i32 {
        self.strings.intern(text)
    }

    fn runtime_string_text(&self, id: i32) -> Option<String> {
        self.strings.get(id).map(str::to_string)
    }

    fn take_reentrant_calls(&mut self) -> Vec<u32> {
        self.host.take_pending_action_entries()
    }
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

fn decode(words: &[u32], i: usize) -> (u32, u32, u32, u32, u32) {
    (
        words[i] >> 24,
        (words[i] >> 16) & 0xff,
        (words[i] >> 8) & 0xff,
        words[i] & 0xff,
        words[i + 1],
    )
}

// ===== 1) 0x0f 函数引用发射（FUN_6f7e9130 转录） =====

#[test]
fn code_ref_emission() {
    let src = "\
function F takes nothing returns nothing
    call SyncSelections(  )
endfunction
function arm takes nothing returns nothing
    set g_ref = function F
endfunction
globals
    code g_ref
endglobals
";
    let opts = CompileOptions {
        is_native: &|n| n == "SyncSelections",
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
    // arm 体：0x0e 读全局占位无关——直接找 0x0f 指令字：
    // `0x0f{a=reg, b=0, c=0}, imm=symref(F)`。
    let w = &out.words;
    let sym_f = out.symbol_names.iter().position(|n| n == "F").unwrap() as u32;
    let mut hit = 0;
    let mut i = 0;
    while i + 1 < w.len() {
        if decode(w, i) == (0x0f, 0, 0, 0, sym_f) {
            hit += 1;
        }
        i += 2;
    }
    assert_eq!(hit, 1, "0x0f 发射形缺失或重复");
}

// ===== 2) TriggerExecute 重入动作环：动作函数真实执行（全局副作用） =====

#[test]
fn trigger_execute_runs_actions_via_reentrancy() {
    let src = "\
type trigger extends handle
globals
    boolean acted = false
endglobals
function F takes nothing returns nothing
    set acted = true
endfunction
function arm_and_fire takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function F)
    call TriggerExecute(t)
endfunction
function read_acted takes nothing returns boolean
    return acted
endfunction
";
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
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = TriggerBridge::new();
    let mut session = VmSession::with_bridge(&mut bridge);
    let init = run_named_in(&program, "<init>", false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    let outcome = run_named_in(&program, "arm_and_fire", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    assert_eq!(ran.expect("vm err").code, EXIT_COMPLETED);
    // 动作 F 经重入排空真实执行：全局 acted=true。
    let outcome = run_named_in(&program, "read_acted", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(1), "动作未执行或 acted 未置位");
}

// ===== 3) 动作序=添加序（动作环链表走序） =====

#[test]
fn trigger_execute_action_order() {
    let src = "\
type trigger extends handle
globals
    boolean s1 = false
    boolean s2 = false
endglobals
function F1 takes nothing returns nothing
    set s1 = true
endfunction
function F2 takes nothing returns nothing
    set s2 = s1
endfunction
function arm_and_fire takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function F1)
    call TriggerAddAction(t, function F2)
    call TriggerExecute(t)
endfunction
function read_s2 takes nothing returns boolean
    return s2
endfunction
";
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
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = TriggerBridge::new();
    let mut session = VmSession::with_bridge(&mut bridge);
    let init = run_named_in(&program, "<init>", false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    let outcome = run_named_in(&program, "arm_and_fire", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    assert_eq!(ran.expect("vm err").code, EXIT_COMPLETED);
    // F2 读 s1：F1 先执行 ⇒ s2=true；反序则 s2=false（s1 当时未置位）。
    let outcome = run_named_in(&program, "read_s2", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.return_value, Some(1), "动作序非添加序");
}

// ===== 4) boolexpr 树与挂接模型（宿主侧对账） =====

#[test]
fn host_boolexpr_tree_and_attach() {
    use war3::script_runtime::trigger_host::{BoolExpr, TrigObj};
    let mut host = TriggerHost::new();
    let mk = |v: i32| Slot {
        kind: slot_kind::HANDLE,
        value: v,
    };
    let code = Slot {
        kind: slot_kind::CODE,
        value: 42,
    };
    let t = match host.call("CreateTrigger", &[]).unwrap().unwrap() {
        s => s.value,
    };
    let cond = host.call("Condition", &[code]).unwrap().unwrap().value;
    let other = host
        .call(
            "Condition",
            &[Slot {
                kind: slot_kind::CODE,
                value: 43,
            }],
        )
        .unwrap()
        .unwrap()
        .value;
    let and = host
        .call("And", &[mk(cond), mk(other)])
        .unwrap()
        .unwrap()
        .value;
    let not = host.call("Not", &[mk(and)]).unwrap().unwrap().value;
    assert_eq!(host.boolexpr(cond), Some(&BoolExpr::Leaf(42)));
    assert_eq!(
        host.boolexpr(and),
        Some(&BoolExpr::And(cond, other)),
        "And 双操作数"
    );
    assert_eq!(
        host.boolexpr(not),
        Some(&BoolExpr::Not(and)),
        "Not 单操作数"
    );
    // 挂接：triggerconditions 入表+包装句柄。
    let tc = host
        .call("TriggerAddCondition", &[mk(t), mk(and)])
        .unwrap()
        .unwrap()
        .value;
    assert!(matches!(host.object(tc), Some(TrigObj::Wrapper(w)) if *w == and));
    match host.object(t) {
        Some(TrigObj::Trigger { conditions, .. }) => assert_eq!(conditions, &vec![and]),
        other => panic!("trigger 对象形态：{other:?}"),
    }
    // TriggerEvaluate：宿主层无 VM 在场→叶求值体结构化拒。
    // **旧锚改注（E-0211 增补Z C2，2026-12-05）**：原锚 0x6f278bb0（折算环，
    // P② 时代「子树求值体未取」）——求值体已闭，折算环只读叶值；现停点＝
    // CFilterFunc 叶求值体 `FUN_6f1e04c0` 调 VM 之前（宿主层无调码通道，未接项
    // U1）。
    let err = host.call("TriggerEvaluate", &[mk(t)]).unwrap_err();
    assert_eq!(err.anchor, 0x6f1e_04c0);
    // DestroyTrigger 旧「体未取」结构化拒已撤销（E-0245 增补 JGAP-EV Q2＋
    // E-0292 定谳消费，2026-12-07）——壳体静默形与请求登记见下方第 8 节。
}

// ===== 5) 动作进入字=0x0f 槽值（FuncAddr 进入字贯通） =====

#[test]
fn action_entry_word_is_code_slot_value() {
    let mut host = TriggerHost::new();
    let t = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let code = Slot {
        kind: slot_kind::CODE,
        value: 77,
    };
    let _ta = host
        .call(
            "TriggerAddAction",
            &[
                Slot {
                    kind: slot_kind::HANDLE,
                    value: t,
                },
                code,
            ],
        )
        .unwrap()
        .unwrap();
    host.call(
        "TriggerExecute",
        &[Slot {
            kind: slot_kind::HANDLE,
            value: t,
        }],
    )
    .unwrap();
    assert_eq!(host.take_pending_action_entries(), vec![77]);
    assert!(host.take_pending_action_entries().is_empty(), "取走即清");
}

// ===== 6) TriggerClearActions：类型门＋只清动作链＋队列分立（E-0245 JGAP-EV Q2） =====
//
// 证据：`0x6f1f90a0` 壳（解析门 null→静默 void；命中→尾跳 `FUN_6f278dc0`）＋
// `FUN_6f278dc0` 逐句（循环摘 `[trig+0x44]` 链、载荷 rc 释放、节点 free、
// 链头空退出）——`docs/evidence/e0245.md`「增补（JGAP-EV 2026-12-06）」、
// `evidence/summaries/jgap-ev-static.txt` §Q2、`jgap-ev-emu.txt` E5。
// 三联族分立（动作 `8dc0`／条件 `8e90`／事件 `8f70`）。

#[test]
fn trigger_clear_actions_clears_chain_only_e0245() {
    use war3::script_runtime::trigger_host::TrigObj;

    let mut host = TriggerHost::new();
    let h = |v: i32| Slot {
        kind: slot_kind::HANDLE,
        value: v,
    };
    let code = |v: i32| Slot {
        kind: slot_kind::CODE,
        value: v,
    };

    let t1 = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let t2 = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let leaf = host.call("Condition", &[code(70)]).unwrap().unwrap().value;
    let tc = host
        .call("TriggerAddCondition", &[h(t1), h(leaf)])
        .unwrap()
        .unwrap()
        .value;

    // 多动作（t1 三枚 / t2 一枚）＋计数与裸值显式注入（清链不得触碰）。
    let a1 = host
        .call("TriggerAddAction", &[h(t1), code(11)])
        .unwrap()
        .unwrap()
        .value;
    host.call("TriggerAddAction", &[h(t1), code(12)]).unwrap();
    host.call("TriggerAddAction", &[h(t1), code(13)]).unwrap();
    host.call("TriggerAddAction", &[h(t2), code(21)]).unwrap();
    if let Some(TrigObj::Trigger {
        eval_count_058,
        exec_count_05c,
        gate_kind_064,
        last_result_074,
        ..
    }) = host.trigger_mut(t1)
    {
        *eval_count_058 = 4;
        *exec_count_05c = 2;
        *gate_kind_064 = 3;
        *last_result_074 = 1;
    }

    // 句柄无效 / 错误类型（条件包装、boolexpr、动作包装）：静默 void 且零副作用。
    for wrong in [0, tc, leaf, a1] {
        let out = host
            .call("TriggerClearActions", &[h(wrong)])
            .unwrap_or_else(|e| panic!("错误句柄 {wrong} 应静默：{e:?}"));
        let out = out.expect("TriggerClearActions 属本域");
        assert_eq!(out.value, 0, "void 返回");
        assert_eq!(out.kind, 0, "void 槽型");
    }
    match host.object(t1) {
        Some(TrigObj::Trigger { actions, .. }) => assert_eq!(actions, &[11, 12, 13]),
        other => panic!("触发器对象形态：{other:?}"),
    }

    // 队列分立（未决 U-2 的产品现状）：先 Execute 入队（`+0x58/+0x5c` 各 ++），
    // 再清链——已入队条目保留、计数不被清链改写。
    host.call("TriggerExecute", &[h(t1)]).unwrap();

    // 命中：清空 t1 动作链（返回被清进入字＝添加序）。
    assert_eq!(host.clear_trigger_actions(t1), Some(vec![11, 12, 13]));
    assert_eq!(
        host.take_pending_action_entries(),
        vec![11, 12, 13],
        "清链不动已入队动作（TriggerExecute 调用时快照）"
    );

    // 只清动作链：条件、计数、裸值、另一触发器全保持。
    match host.object(t1) {
        Some(TrigObj::Trigger {
            actions,
            conditions,
            eval_count_058,
            exec_count_05c,
            gate_kind_064,
            last_result_074,
            ..
        }) => {
            assert!(actions.is_empty(), "动作链应清空");
            assert_eq!(conditions, &vec![leaf], "条件链保留（三联族分立）");
            // TriggerExecute 使 +0x58/+0x5c 各 ++（4→5／2→3）；清链不再改动。
            assert_eq!(*eval_count_058, 5);
            assert_eq!(*exec_count_05c, 3);
            assert_eq!(*gate_kind_064, 3);
            assert_eq!(*last_result_074, 1);
        }
        other => panic!("触发器对象形态：{other:?}"),
    }
    match host.object(t2) {
        Some(TrigObj::Trigger { actions, .. }) => assert_eq!(actions, &[21], "另一触发器不受影响"),
        other => panic!("触发器对象形态：{other:?}"),
    }

    // 重复清空＝空链仍静默 void。
    assert_eq!(host.clear_trigger_actions(t1), Some(Vec::new()));
    host.call("TriggerClearActions", &[h(t1)]).unwrap();

    // 清空后的重新注册：动作重新可被调度。
    host.call("TriggerAddAction", &[h(t1), code(14)]).unwrap();
    host.call("TriggerExecute", &[h(t1)]).unwrap();
    assert_eq!(host.take_pending_action_entries(), vec![14]);
}

// ===== 7) TriggerClearActions → TriggerExecute：旧动作不再被随后一次执行调度 =====

#[test]
fn clear_actions_stops_old_actions_then_reregister_runs_e0245() {
    let src = "\
type trigger extends handle
globals
    integer hits = 0
    integer old_hits = 0
endglobals
function Old takes nothing returns nothing
    set old_hits = old_hits + 1
endfunction
function New takes nothing returns nothing
    set hits = hits + 1
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function Old)
    call TriggerClearActions(t)
    call TriggerAddAction(t, function New)
    call TriggerExecute(t)
    call TriggerAddAction(t, function New)
    call TriggerClearActions(t)
    call TriggerAddAction(t, function New)
    call TriggerExecute(t)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_old_hits takes nothing returns integer
    return old_hits
endfunction
";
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
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = TriggerBridge::new();
    let mut session = VmSession::with_bridge(&mut bridge);
    let init = run_named_in(&program, "<init>", false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    let outcome = run_named_in(&program, "arm", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    assert_eq!(ran.expect("vm err").code, EXIT_COMPLETED);

    // 旧动作（清空前注册）一次都没被调度。
    let exit = match run_named_in(
        &program,
        "read_old_hits",
        false,
        BOOT_OP_LIMIT,
        &mut session,
    ) {
        boot::RunOutcome::Ran { result, .. } => result.expect("vm err"),
        other => panic!("{other:?}"),
    };
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(0), "清空后旧动作仍被调度");

    // 两次「清空→重注册同 code 入口→执行」各恰执行一次（共 2）。
    let exit = match run_named_in(&program, "read_hits", false, BOOT_OP_LIMIT, &mut session) {
        boot::RunOutcome::Ran { result, .. } => result.expect("vm err"),
        other => panic!("{other:?}"),
    };
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(
        exit.return_value,
        Some(2),
        "清空后重新注册同入口未恰执行一次"
    );
}

// ===== 8) DestroyTrigger：延迟关系解除请求登记（E-0245 增补 JGAP-EV Q2＋E-0292 定谳） =====
//
// 证据：壳体 `0x6f1df7d0` 12 条（解析门 null→`pop ebp; ret` 静默 void〔EAX=0，
// emu E3〕；命中→尾跳 `[vt+0x5c]` 槽23 共享体 `0x6f0385d0`〔CTriggerWar3/CGroup
// 继承直读，emu E4〕）＋E-0292 §③ 真体 `0x6f10a830`（`[桶+0x20]==0` 幂等门→
// `CSiRequest<VPrRelation>` 登记）；raw `out-20261119001530-e0290a-*`／
// `out-20261119001703-e0290b-*`（`content[].text` JSON 本窗回读对合）。
// 引擎无立即表清/句柄除名/排程取消（真回收=请求泵，E-0292 未决① 沿留）——产品=
// destroy_requested 一次性旗标（幂等静默），与 DestroyTimer/DestroyGroup 同形。

#[test]
fn destroy_trigger_registers_relation_request_once_e0292() {
    use war3::script_runtime::trigger_host::TrigObj;
    let mut host = TriggerHost::new();
    let h = |v: i32| Slot {
        kind: slot_kind::HANDLE,
        value: v,
    };
    let code = |v: i32| Slot {
        kind: slot_kind::CODE,
        value: v,
    };
    let t = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let leaf = host.call("Condition", &[code(81)]).unwrap().unwrap().value;
    host.call("TriggerAddCondition", &[h(t), h(leaf)]).unwrap();
    host.call("TriggerAddAction", &[h(t), code(82)]).unwrap();
    // 已排队动作（TriggerExecute 调用时快照进 pending）先于销毁请求在档。
    host.call("TriggerExecute", &[h(t)]).unwrap();

    // 首次调用：静默 void（null 槽）＋请求登记。
    let out = host
        .call("DestroyTrigger", &[h(t)])
        .unwrap_or_else(|e| panic!("DestroyTrigger 应静默 void：{e:?}"));
    let out = out.expect("DestroyTrigger 属本域");
    assert_eq!((out.kind, out.value), (0, 0), "void 槽（EAX=0 静默形）");
    match host.object(t) {
        Some(TrigObj::Trigger {
            conditions,
            actions,
            eval_count_058,
            exec_count_05c,
            destroy_requested,
            ..
        }) => {
            assert!(*destroy_requested, "请求登记位");
            assert_eq!(conditions, &vec![leaf], "条件链不动（清表原语三联分立）");
            assert_eq!(actions, &[82], "动作链不动（引擎无立即表清）");
            assert_eq!(*eval_count_058, 1, "+0x58 计数保持（TriggerExecute ++）");
            assert_eq!(*exec_count_05c, 1, "+0x5c 计数保持");
        }
        other => panic!("销毁请求后对象仍应在档：{other:?}"),
    }
    // 已排队动作保持原状态（进入字＋所属触发器句柄原样）。
    assert_eq!(
        host.take_pending_actions()
            .iter()
            .map(|p| (p.entry, p.trigger))
            .collect::<Vec<_>>(),
        vec![(82, t)],
        "队列分立：登记请求不动已入队动作"
    );

    // 重复调用：幂等静默（引擎=桶+0x20 已设→解析门 null——观察面一致）。
    let out = host.call("DestroyTrigger", &[h(t)]).unwrap().expect("本域");
    assert_eq!((out.kind, out.value), (0, 0), "重复调用仍 void");
    match host.object(t) {
        Some(TrigObj::Trigger {
            destroy_requested, ..
        }) => assert!(*destroy_requested, "重复调用旗标仍 true、无重复副作用"),
        other => panic!("重复调用后对象仍应在档：{other:?}"),
    }
}

#[test]
fn destroy_trigger_invalid_handles_silent_void_e0245_e0292() {
    use war3::script_runtime::trigger_host::TrigObj;
    let mut host = TriggerHost::new();
    let h = |v: i32| Slot {
        kind: slot_kind::HANDLE,
        value: v,
    };
    let t = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let leaf = host
        .call(
            "Condition",
            &[Slot {
                kind: slot_kind::CODE,
                value: 83,
            }],
        )
        .unwrap()
        .unwrap()
        .value;
    let and = host
        .call("And", &[h(leaf), h(leaf)])
        .unwrap()
        .unwrap()
        .value;
    let wrapper = host
        .call(
            "TriggerAddAction",
            &[
                h(t),
                Slot {
                    kind: slot_kind::CODE,
                    value: 84,
                },
            ],
        )
        .unwrap()
        .unwrap()
        .value;

    // 三种无效句柄（解析门 null 支 `pop ebp; ret` 同形——emu E3）：
    // ①空句柄 0；②未知句柄（未注册域内值）；③非触发器对象（boolexpr 叶/节点、
    // 动作包装）——全部静默 void。
    for wrong in [0_i32, 0x7fff_0000, leaf, and, wrapper] {
        let out = host
            .call("DestroyTrigger", &[h(wrong)])
            .unwrap_or_else(|e| panic!("无效句柄 {wrong} 应静默：{e:?}"));
        let out = out.expect("DestroyTrigger 属本域");
        assert_eq!((out.kind, out.value), (0, 0), "句柄 {wrong} void 返回");
    }
    // 对象表零变化：触发器与 boolexpr 均原样在档。
    match host.object(t) {
        Some(TrigObj::Trigger {
            destroy_requested,
            actions,
            ..
        }) => {
            assert!(!*destroy_requested, "无效句柄不产生登记");
            assert_eq!(actions, &[84]);
        }
        other => panic!("触发器对象形态：{other:?}"),
    }
    assert!(
        matches!(host.object(leaf), Some(TrigObj::BoolExpr(_))),
        "boolexpr 对象不受无效句柄调用影响"
    );
}
