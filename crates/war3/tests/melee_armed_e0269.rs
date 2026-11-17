//! melee 零条件武装真执行 e2e（E-0269 §4 消费桥消费刀，2026-11-18 写码窗
//! ev-movexec-consume，纯消费零新 job）：**验收向量 (a)**——零条件
//! TriggerEvaluate=true→TriggerExecute 动作环真跑（**禁 set_eval_kinds/
//! 直驱 melee 动作/吞 Unsupported**）。
//!
//! 消费面（e0269.md §2/§4，E-0211 增补M/P 在库互证）：
//! - 折算环 FUN_6f278bb0：根 kind 读 +0x48（`==6 ∨ ==2`→AND 模式）；
//!   **零条件（条件链空）快路径=AND 空=1（true）/OR 空=0（false）**；
//! - 七槽跳表 0x6f279210（kind 0·2 直返/1 取反/3 上升沿/4·6 与升/5 或非升
//!   />6 default 0）；全支写 [+0x74]；
//! - fire 站 FUN_6f27c020：[+0x58]++ →**+0x64 IntMini#2 kind≠0 门** →
//!   评估器 TEST → [+0x5c]++ → 动作环；
//! - **消费桥推断（analyst-inference 双锚=引擎 melee 实测武装+折算环
//!   asm）**：新触发器运行期根 kind∈{2,6}（AND 折算）——旧产品按 kind=0
//!   初值建模=U-B1 缺陷根因，ctor 初值勘正为 AND 族 2/2（运行期 dump=
//!   e0269 未决①沿留）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};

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

fn run(
    domain: &mut war3::script_runtime::tick_exec::TickExecDomain,
    program: &CompiledProgram<'_>,
    name: &str,
) {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran { .. } => {}
        other => panic!("{name}: {other:?}"),
    }
}

/// melee InitCustomTriggers 同构最小面：CreateTrigger+TriggerAddAction
/// **零事件零条件** + TriggerEvaluate + TriggerExecute（RunInitialization
/// Triggers→ConditionalTriggerExecute 的产品等价最小链）。
const SRC: &str = "\
type trigger extends handle
globals
    integer trace = 0
endglobals
function InitAction takes nothing returns nothing
    set trace = trace + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local boolean evalOk = false
    call TriggerAddAction(t, function InitAction)
    set evalOk = TriggerEvaluate(t)
    call TriggerExecute(t)
endfunction";

// ===== 1) 验收向量 (a)：零条件评估真→执行真（零 kind 显式输入） =====

#[test]
fn zero_condition_trigger_evaluate_true_and_execute_runs() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = war3::script_runtime::tick_exec::TickExecDomain::new();
    let r = domain.run_named(&program, "<init>");
    assert!(matches!(r, boot::RunOutcome::Ran { .. }), "{r:?}");
    run(&mut domain, &program, "main");

    // 动作环真跑：TriggerExecute（零条件评估真=melee 武装唯一门）。
    let trace = domain.global("trace").unwrap().value;
    assert_eq!(trace, 1, "TriggerExecute 动作执行（无 set_eval_kinds）");
}

// ===== 2) ctor 初值=AND 族 2/2（消费桥承载面） =====

#[test]
fn create_trigger_ctor_kinds_are_and_family() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = war3::script_runtime::tick_exec::TickExecDomain::new();
    let r = domain.run_named(&program, "<init>");
    assert!(matches!(r, boot::RunOutcome::Ran { .. }));
    run(&mut domain, &program, "main");
    // 对象域读面：新触发器双 kind=2/2（E-0269 §4 消费桥——非 0）。
    use war3::script_runtime::stream_vm::NativeBridge;
    let t = domain
        .core
        .try_call("CreateTrigger", &[])
        .expect("句柄")
        .value;
    match domain.core.host.object(t) {
        Some(war3::script_runtime::trigger_host::TrigObj::Trigger {
            gate_kind_064,
            eval_kind_048,
            ..
        }) => {
            assert_eq!((*gate_kind_064, *eval_kind_048), (2, 2), "ctor=AND 族初值");
        }
        other => panic!("触发器对象在场：{other:?}"),
    }
}

// ===== 3) fire 门语义保留：gate kind=0 →评估真仍不点火 =====

#[test]
fn gate_kind_zero_blocks_fire_while_eval_still_true() {
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = war3::script_runtime::tick_exec::TickExecDomain::new();
    let r = domain.run_named(&program, "<init>");
    assert!(matches!(r, boot::RunOutcome::Ran { .. }));
    // 取 main 前造的触发器句柄：经脚本再造一只（隔离面）。
    let t = domain
        .core
        .try_call("CreateTrigger", &[])
        .expect("CreateTrigger")
        .value;
    // 显式关 gate（+0x64 kind=0）：FUN_6f27c020 JZ 跳过全部。
    domain.core.host.set_eval_kinds(t, 0, 2);
    // TriggerEvaluate 照跑（评估≠fire 门）：零条件 AND=1。
    let v = domain
        .core
        .try_call("TriggerEvaluate", &[Slot { kind: 0, value: t }])
        .expect("TriggerEvaluate");
    assert_eq!(v.value, 1, "gate 关不碍评估（零条件 AND=true）");
    // dispatch 面：gate=0 →不点火（kind_gate_open=false）。
    let out = war3::script_runtime::trigger_events::dispatch(
        &mut domain.core.host,
        t,
        0x80205,
        true,
        war3::script_runtime::trigger_events::EvalInput::Real,
    );
    let fired_passed = match &out {
        war3::script_runtime::trigger_events::DispatchOutcome::Fired(r) => r.eval_passed,
        _ => false,
    };
    assert!(!fired_passed, "gate kind=0 →不点火：{out:?}");
    let _ = program;
}
