//! E-0328 增补二 M6 发射端 e2e（2026-12-04 REMAIN7-W 纯消费写码窗）。
//!
//! 覆盖「从实际事件生产端验证读值」：JASS 触发器注册（`TriggerRegisterUnitEvent`
//! /`TriggerRegisterPlayerUnitEvent`）→ 本窗发射端
//! [`TickExecDomain::emit_unit_interaction`]（攻击/救援）与
//! [`TickExecDomain::emit_unit_construct_finish`]（建造完成）→ 分发站 →
//! 动作环内调用 `GetAttacker`/`GetRescuer`/`GetConstructedStructure`，把读回值
//! 写入全局，测试在发射返回后读全局断言。
//!
//! 证据锚：`docs/evidence/e0328.md` 增补二 Q1（`0x80212`/`0x8023e` 玩家级
//! `[+0x38/+0x3c]`、单位级 `[+0x2c/+0x30]`；`0x8021c`/`0x80241` 尾跳
//! `GetTriggerUnit`）＋发射站写偏移表（`0x6f242980`/`0x6f65dbb0` 等）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::{TickExecDomain, UnitInteractionKind};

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

/// 装配件（所有权件——`CompiledProgram` 全借用形）。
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

fn run_main(domain: &mut TickExecDomain, program: &CompiledProgram<'_>) {
    match domain.run_named(program, "main") {
        boot::RunOutcome::Ran { .. } => {}
        other => panic!("{other:?}"),
    }
}

/// 交互/建造三族注册源：玩家级键（`18`=0x80212 攻击、`19`=0x80213 救援、
/// `28`=0x8021c 建造完成）与单位级键（`62`=0x8023e 攻击、`63`=0x8023f 救援、
/// `65`=0x80241 建造完成）各挂一条动作，把读值写进全局。
const INTERACTION_SRC: &str = "\
type trigger extends handle
type unit extends handle
type player extends handle
globals
    integer att_ply = -1
    integer att_unit = -1
    integer res_ply = -1
    integer res_unit = -1
    integer fin_ply = -1
    integer fin_unit = -1
    integer src_ply = -1
    integer src_unit = -1
endglobals
function ActAttPlies takes nothing returns nothing
    set att_ply = GetAttacker()
    set src_ply = GetTriggerUnit()
endfunction
function ActAttUnit takes nothing returns nothing
    set att_unit = GetAttacker()
    set src_unit = GetTriggerUnit()
endfunction
function ActResPlies takes nothing returns nothing
    set res_ply = GetRescuer()
endfunction
function ActResUnit takes nothing returns nothing
    set res_unit = GetRescuer()
endfunction
function ActFinPlies takes nothing returns nothing
    set fin_ply = GetConstructedStructure()
endfunction
function ActFinUnit takes nothing returns nothing
    set fin_unit = GetConstructedStructure()
endfunction
function main takes nothing returns nothing
    local trigger tAP = CreateTrigger()
    local trigger tAU = CreateTrigger()
    local trigger tRP = CreateTrigger()
    local trigger tRU = CreateTrigger()
    local trigger tFP = CreateTrigger()
    local trigger tFU = CreateTrigger()
    local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 270.0)
    local unit v = CreateUnit(Player(1), 'hfoo', 128.0, 128.0, 270.0)
    call TriggerRegisterPlayerUnitEvent(tAP, Player(0), 18, null)
    call TriggerAddAction(tAP, function ActAttPlies)
    call TriggerRegisterUnitEvent(tAU, u, 62)
    call TriggerAddAction(tAU, function ActAttUnit)
    call TriggerRegisterPlayerUnitEvent(tRP, Player(0), 19, null)
    call TriggerAddAction(tRP, function ActResPlies)
    call TriggerRegisterUnitEvent(tRU, u, 63)
    call TriggerAddAction(tRU, function ActResUnit)
    call TriggerRegisterPlayerUnitEvent(tFP, Player(0), 28, null)
    call TriggerAddAction(tFP, function ActFinPlies)
    call TriggerRegisterUnitEvent(tFU, u, 65)
    call TriggerAddAction(tFU, function ActFinUnit)
endfunction";

fn g(domain: &TickExecDomain, name: &str) -> i32 {
    domain
        .global(name)
        .unwrap_or_else(|| panic!("全局 {name} 应存在"))
        .value
}

/// 攻击/救援发射→动作内 `GetAttacker`/`GetRescuer` 读值（真字节键集与载荷槽）。
///
/// 断言面：
/// - 玩家级键窗口把**交互方**写在 `[+0x38/+0x3c]`、触发单位写在 `[+0x20/+0x24]`
///   → `GetAttacker()`/`GetRescuer()` 读回攻击者/救援者、`GetTriggerUnit()` 读回
///   被攻击者/被救者；
/// - 单位级键窗口把交互方写在 `[+0x2c/+0x30]` → 同一读回值；
/// - 两窗口独立（键集分立）：攻击发射不污染救援全局，反之亦然。
#[test]
fn m6_emitter_feeds_attacker_rescuer_payloads() {
    let out = compile(INTERACTION_SRC);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);

    let keys: Vec<u32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .filter_map(|r| r.key)
        .collect();
    for want in [0x80212u32, 0x8023e, 0x80213, 0x8023f, 0x8021c, 0x80241] {
        assert!(
            keys.contains(&want),
            "键 {want:#x} 应已注册（实得 {keys:x?}）"
        );
    }

    let units: Vec<i32> = domain.core.units().keys().copied().collect();
    assert!(units.len() >= 2, "main 造两单位（被交互方＋交互方）");
    let (target, actor) = (units[0], units[1]);

    // 攻击：玩家级 0x80212 先、单位级 0x8023e 后。
    let report =
        domain.emit_unit_interaction(&program, UnitInteractionKind::Attack, target, actor, true);
    assert_eq!(report.target, target);
    assert_eq!(report.actor, actor);
    assert_eq!(report.keys.len(), 2, "两键并发");
    assert_eq!(report.keys[0].key, 0x80212);
    assert!(report.keys[0].player_level, "0x80212 为玩家级键");
    assert_eq!(report.keys[1].key, 0x8023e);
    assert!(!report.keys[1].player_level, "0x8023e 为单位级键");
    for kr in &report.keys {
        assert!(!kr.gate_short_circuit, "已注册 → 不短路");
        assert!(!kr.dispatched.is_empty(), "分发站应有命中");
    }
    assert_eq!(g(&domain, "att_ply"), actor, "0x80212 窗口读 +0x38");
    assert_eq!(g(&domain, "att_unit"), actor, "0x8023e 窗口读 +0x2c");
    assert_eq!(g(&domain, "src_ply"), target, "0x80212 触发单位=被攻击者");
    assert_eq!(g(&domain, "src_unit"), target, "0x8023e 触发单位=被攻击者");
    assert_eq!(g(&domain, "res_ply"), -1, "攻击发射不点火救援键");
    assert_eq!(g(&domain, "fin_unit"), -1, "攻击发射不点火建造键");

    // 救援（对称）。
    let report =
        domain.emit_unit_interaction(&program, UnitInteractionKind::Rescue, target, actor, true);
    assert_eq!(report.keys[0].key, 0x80213);
    assert_eq!(report.keys[1].key, 0x8023f);
    assert_eq!(g(&domain, "res_ply"), actor, "0x80213 窗口读 +0x38");
    assert_eq!(g(&domain, "res_unit"), actor, "0x8023f 窗口读 +0x2c");

    // 建造完成：两键都读 ctx 槽 0（尾跳 GetTriggerUnit，无交互方对）。
    let report = domain.emit_unit_construct_finish(&program, target, true);
    assert_eq!(report.structure, target);
    assert_eq!(report.keys.len(), 2);
    assert_eq!(report.keys[0].key, 0x8021c);
    assert_eq!(report.keys[1].key, 0x80241);
    assert_eq!(g(&domain, "fin_ply"), target, "0x8021c 读槽 0");
    assert_eq!(g(&domain, "fin_unit"), target, "0x80241 读槽 0");
}

/// 窗口收口：发射返回后事件上下文必须清空（`FUN_6f2662e0` 回收对应面）——
/// 桥读三名在窗口外恒 `0`，且不复用上一窗口的载荷。
#[test]
fn m6_emitter_clears_window_after_dispatch() {
    let out = compile(INTERACTION_SRC);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);

    let target = *domain.core.units().keys().next().expect("单位");
    domain.emit_unit_interaction(&program, UnitInteractionKind::Attack, target, 0x11, true);
    // 窗口外：键/源/两对皆清（GetAttacker 读 0）。
    let v = domain
        .core
        .try_call("GetAttacker", &[])
        .expect("桥可用")
        .value;
    assert_eq!(v, 0, "窗口外 GetAttacker 必 0");
    let v = domain
        .core
        .try_call("GetConstructedStructure", &[])
        .expect("桥可用")
        .value;
    assert_eq!(v, 0, "窗口外 GetConstructedStructure 必 0");

    // 再次发射后窗口仍收口（不残留上一次的载荷）。
    domain.emit_unit_construct_finish(&program, target, false);
    let v = domain
        .core
        .try_call("GetRescuer", &[])
        .expect("桥可用")
        .value;
    assert_eq!(v, 0, "窗口外 GetRescuer 必 0");
}
