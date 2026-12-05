//! E-0211 增补M 消费测试：触发器对象域+0x0f 函数引用+TriggerExecute 重入
//! 动作环（证据=`evidence/summaries/e0211m-trigger.txt`+面2 既有 raw）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::jass::{slot_kind, EXIT_COMPLETED};
use war3::script_runtime::boot::{self, run_named_in, CompiledProgram, BOOT_OP_LIMIT};
use war3::script_runtime::stream_vm::{NativeBridge, Slot, VmSession};
use war3::script_runtime::trigger_host::TriggerHost;

// ===== 组合桥：触发器域优先，其余记录回放 =====

struct TriggerBridge {
    host: TriggerHost,
    calls: std::cell::RefCell<Vec<String>>,
}

impl TriggerBridge {
    fn new() -> Self {
        TriggerBridge {
            host: TriggerHost::new(),
            calls: std::cell::RefCell::new(Vec::new()),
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
    // DestroyTrigger 同（体未取）。
    let err = host.call("DestroyTrigger", &[mk(t)]).unwrap_err();
    assert_eq!(err.anchor, 0x6f1d_f7d0);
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
