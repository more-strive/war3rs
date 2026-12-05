//! 域层（VM 外）JASS 编译驱动（与 `jass_tick_exec_e0211_e0231.rs` 同款范式）。

#![allow(dead_code)]

use war3::jass::stream::load_stream;
use war3::jass::EXIT_COMPLETED;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::stream_vm::{Slot, VmExit};
use war3::script_runtime::tick_exec::TickExecDomain;

#[path = "../../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};

pub fn compile(src: &str) -> compiler::CompileOutput {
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

/// 驱动面别名（`nested.rs` 等子模块的函数签名简写）。
pub type Domain = TickExecDomain;
pub type Prog<'a> = CompiledProgram<'a>;

/// 装配件（所有权件——CompiledProgram 全借用形）。
pub struct Assembled<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled<'_> {
    pub fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

pub fn assemble<'a>(out: &'a compiler::CompileOutput) -> Assembled<'a> {
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    Assembled {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

/// 装配执行域+跑 `<init>`（全局初始化）。
pub fn boot_domain(program: &CompiledProgram<'_>) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    let out = domain.run_named(program, "<init>");
    assert!(matches!(out, boot::RunOutcome::Ran { .. }), "{out:?}");
    domain
}

/// 跑单函数到结束（宿主侧推进面）。
pub fn run_fn(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) -> VmExit {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran { result, .. } => result.expect("vm err"),
        other => panic!("{other:?}"),
    }
}

/// 读整数全局（经零参函数返回值）。
pub fn read_int(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) -> i32 {
    let exit = run_fn(domain, program, name);
    assert_eq!(exit.code, EXIT_COMPLETED, "{name} 未正常返回：{exit:?}");
    exit.return_value.expect("返回值")
}

pub fn handle(h: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::HANDLE,
        value: h,
    }
}

pub fn real(v: f32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}
