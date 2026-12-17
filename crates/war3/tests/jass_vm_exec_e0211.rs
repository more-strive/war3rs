//! JASS 独立执行域 e2e（E-0211 J3/K/L/M/N/O/R/T/U/V+E-0231 事实G/J/K 消费，
//! 2026-11-16）：已编译指令流确定性执行×事务原子性×native 分派三面。
//!
//! 覆盖面（任务书五类）：
//! 1. 常量/局部/全局（字面量装槽+变量双域读写+〈init〉提交）；
//! 2. 已证 native 调用（GetHandleId 恒等/Convert* 恒等族/CreateGroup/Player/
//!    config-main 体面记录面——增补T/U/V）；
//! 3. Unsupported native 结构化拒绝（世界帧族真锚+单位红线+通用回落 anchor 0）；
//! 4. 同输入双次执行逐字节一致（域状态指纹）；
//! 5. 错误时状态不被部分修改（码 6 整体回滚+结构化拒回滚）。
//!
//! **对拍锁**（防双转录漂移）：`vm_exec.rs` 与 lib `stream_vm` 为同证据双实现
//! ——`parity_with_lib_stream_vm` 以同程序（loop/算术/串拼接/real 表除）双侧
//! 运行，逐字段比对退出码/返回值/派发条数/全局单元。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;
#[path = "../src/script_runtime/vm_exec.rs"]
mod vm_exec;

use compiler::{CompileOptions, SourceFile, compile_unit};
use vm_exec::{
    BOOT_OP_LIMIT, CameraMarginsPrefs, EXIT_COMPLETED, EXIT_ERROR, EXIT_FUNC_NOT_FOUND,
    GROUP_HANDLE_BASE, MapMusicState, PLAYER_HANDLE_BASE, RUNTIME_STRING_BASE, RunOutcome,
    RunReport, StartLocationRecord, VarCell, VmError, VmExecDomain, VmProgram, WHAT_NOT_IN_SURFACE,
    WHAT_UNIT_REDLINE, WHAT_WORLD_FRAME, slot_kind,
};
use war3::jass::stream::load_stream;
use war3::math;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::stream_vm::{NativeBridge, Slot, StringHeap, VmSession};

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

/// 装配件（所有权件——`VmProgram`/`CompiledProgram` 全借用形；装载遍产物与
/// 函数表投影归本件持有）。
struct Assembled<'a> {
    out: &'a compiler::CompileOutput,
    loaded: war3::jass::stream::LoadedStream,
    funcs: Vec<vm_exec::VmFuncDef>,
}

impl Assembled<'_> {
    fn vm_program(&self) -> VmProgram<'_> {
        VmProgram {
            words: &self.out.words,
            symbol_names: &self.out.symbol_names,
            jump_table: &self.loaded.jump_table,
            funcs: &self.funcs,
        }
    }

    fn lib_program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: &self.out.words,
            loaded: &self.loaded,
            symbol_names: &self.out.symbol_names,
        }
    }
}

fn assemble<'a>(out: &'a compiler::CompileOutput) -> Assembled<'a> {
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    let funcs = loaded
        .funcs
        .iter()
        .map(|f| vm_exec::VmFuncDef {
            name: f.name.clone(),
            entry_word: f.entry_word,
        })
        .collect();
    Assembled { out, loaded, funcs }
}

fn expect_ran(o: RunOutcome) -> RunReport {
    match o {
        RunOutcome::Ran { report } => report,
        other => panic!("{other:?}"),
    }
}

fn cell(kind: u8, value: i32) -> VarCell {
    VarCell {
        kind,
        value,
        initialized: true,
        array: None,
    }
}

/// 跑单函数（Ran 断言；Err 面由各测试自持）。
fn run_fn(domain: &mut VmExecDomain, program: &VmProgram<'_>, name: &str) -> RunReport {
    let r = domain.run_function(program, name, BOOT_OP_LIMIT);
    expect_ran(r)
}

// ===== 1) 常量/局部/全局：字面量+〈init〉提交+局部算术 =====

#[test]
fn constants_locals_globals() {
    let src = "\
globals
    integer g_const = 7
    real g_real = 1.5
    string g_str = \"boot\"
    boolean g_flag = true
    integer g_plain
endglobals
function probe takes nothing returns integer
    local integer l = 35
    set l = l + g_const
    return l
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.vm_program();
    let mut domain = VmExecDomain::new();
    let r = run_fn(&mut domain, &program, "<init>");
    // 〈init〉=returns nothing 形：编译器不发默认返回值字面量 ⇒ 0x27 边界
    // 返回=槽 0 残留值（引擎 *out=槽 0 同形——返回值不断言具体值，对拍锁
    // 已钉与 stream_vm 行为一致）。
    assert_eq!(r.exit.as_ref().unwrap().code, EXIT_COMPLETED);
    assert!(r.committed);
    assert!(r.committed);
    assert_eq!(domain.global("g_const"), Some(&cell(slot_kind::INTEGER, 7)));
    assert_eq!(
        domain.global("g_real"),
        Some(&cell(slot_kind::REAL, 1.5f32.to_bits() as i32))
    );
    assert_eq!(domain.global("g_flag"), Some(&cell(slot_kind::BOOLEAN, 1)));
    let g_str = domain.global("g_str").expect("g_str 声明");
    assert!(g_str.initialized);
    assert_eq!(
        domain.string_text(&out.symbol_names, g_str.value),
        Some("boot".to_string())
    );
    // 无初值全局：0x07 声明落表但未初始化（引擎节点 +0x18==0 面）。
    let g_plain = domain.global("g_plain").expect("g_plain 声明");
    assert!(!g_plain.initialized && g_plain.value == 0);
    // 局部算术+全局读：35+7=42。
    let r = run_fn(&mut domain, &program, "probe");
    assert_eq!(r.exit.as_ref().unwrap().code, EXIT_COMPLETED);
    assert_eq!(r.exit.as_ref().unwrap().return_value, Some(42));
    assert!(r.committed);
}

// ===== 2) JASS 调用帧链：0x16 压帧/0x08 形参栈距/0x27 弹帧 =====

#[test]
fn jass_call_frame_chain() {
    let src = "\
function add2 takes integer a, integer b returns integer
    return a + b
endfunction
function main takes nothing returns integer
    return add2(3, 4)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.vm_program();
    let mut domain = VmExecDomain::new();
    let r = run_fn(&mut domain, &program, "main");
    assert_eq!(r.exit.as_ref().unwrap().code, EXIT_COMPLETED);
    assert_eq!(r.exit.as_ref().unwrap().return_value, Some(7));
    assert!(r.committed);
    // 名查不中：引擎码 5 同语义，域状态零变化。
    let before = domain.state_fingerprint();
    let r = domain.run_function(&program, "absent_fn", BOOT_OP_LIMIT);
    assert_eq!(r.engine_exit_code(), Some(EXIT_FUNC_NOT_FOUND));
    assert_eq!(domain.state_fingerprint(), before);
}

// ===== 3) 已证 native 调用（增补T/U/V 体面） =====

#[test]
fn proven_natives_dispatch() {
    let src = "\
globals
    integer pid = 0
    integer color_raw = 0
    integer group_id = 0
    real margin = 0.0
    string map_name = \"Booty Bay\"
endglobals
function arm takes nothing returns nothing
    set pid = GetHandleId(Player(1))
    set color_raw = GetHandleId(ConvertPlayerColor(2))
    set group_id = GetHandleId(CreateGroup())
    set margin = GetCameraMargin(0)
    call SetPlayers(4)
    call SetTeams(2)
    call SetMapName(map_name)
    call SetGamePlacement(ConvertPlacement(3))
    call DefineStartLocation(1, 100.0, -200.0)
    call SetMapMusic(\"Music\", true, 0)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.vm_program();
    let mut domain = VmExecDomain::new();
    // GetCameraMargin 偏好=显式输入（left=2 → 2×128.0=256.0）。
    *domain.camera_margins_mut() = CameraMarginsPrefs {
        left: Some(2),
        right: None,
        top: None,
        bottom: Some(-1),
    };
    run_fn(&mut domain, &program, "<init>");
    let r = run_fn(&mut domain, &program, "arm");
    assert_eq!(r.exit.as_ref().unwrap().code, EXIT_COMPLETED);
    assert!(r.committed);
    // Player=基+index 稳定句柄；GetHandleId 恒等（面2 定案）。
    assert_eq!(
        domain.global("pid"),
        Some(&cell(slot_kind::INTEGER, PLAYER_HANDLE_BASE + 1))
    );
    // Convert* 恒等族（增补T）：枚举句柄值=实参整值原样。
    assert_eq!(
        domain.global("color_raw"),
        Some(&cell(slot_kind::INTEGER, 2))
    );
    // CreateGroup（增补U）：GROUP_HANDLE_BASE 起序。
    assert_eq!(
        domain.global("group_id"),
        Some(&cell(slot_kind::INTEGER, GROUP_HANDLE_BASE))
    );
    // GetCameraMargin（增补V）：偏好 int 缺省 0×128.0。
    assert_eq!(
        domain.global("margin"),
        Some(&cell(slot_kind::REAL, 256.0f32.to_bits() as i32))
    );
    // config 体面记录（增补V 五体共域宿主）。
    let host = domain.map_host();
    assert_eq!(host.players, Some(4));
    assert_eq!(host.teams, Some(2));
    assert_eq!(host.placement, Some(3));
    assert_eq!(
        domain.string_text(&out.symbol_names, host.name_id.unwrap()),
        Some("Booty Bay".to_string())
    );
    assert_eq!(
        host.start_locations.get(&1),
        Some(&StartLocationRecord {
            x: 100.0,
            y: -200.0,
            defined: true,
        })
    );
    let music = domain.presentation().music.unwrap();
    assert_eq!(
        music,
        MapMusicState {
            music_id: music.music_id,
            random: true,
            fade_bits: 0xFFFF_FFFF,
        }
    );
    assert_eq!(
        domain.string_text(&out.symbol_names, music.music_id),
        Some("Music".to_string())
    );
    // CreateGroup 句柄序计入指纹域（第二个组=+1）。
    let src2 = "function g2 takes nothing returns integer\n    return GetHandleId(CreateGroup())\nendfunction\n";
    let out2 = compile(src2);
    let asm2 = assemble(&out2);
    let p2 = asm2.vm_program();
    let r = run_fn(&mut domain, &p2, "g2");
    assert_eq!(
        r.exit.as_ref().unwrap().return_value,
        Some(GROUP_HANDLE_BASE + 1)
    );
}

// ===== 4) Unsupported native 结构化拒绝 =====

#[test]
fn unsupported_native_structured_rejection() {
    let src = "\
globals
    integer leaked = 0
endglobals
function bad_timer takes nothing returns nothing
    set leaked = 1
    call CreateTimer()
endfunction
function bad_unit takes nothing returns nothing
    call CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 270.0)
endfunction
function bad_generic takes nothing returns nothing
    call I2S(5)
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.vm_program();
    let mut domain = VmExecDomain::new();
    run_fn(&mut domain, &program, "<init>");
    // 世界帧族：真锚拒（E-0231 管辖声明）+已写全局整体回滚。
    let r = run_fn(&mut domain, &program, "bad_timer");
    assert_eq!(
        r.exit,
        Err(VmError::NativeUnsupported {
            name: "CreateTimer".to_string(),
            what: WHAT_WORLD_FRAME,
            anchor: 0x6f1d_eab0,
        })
    );
    assert!(!r.committed);
    assert_eq!(domain.global("leaked"), Some(&cell(slot_kind::INTEGER, 0)));
    // 单位红线（无体级证据禁实现）。
    let r = run_fn(&mut domain, &program, "bad_unit");
    assert_eq!(
        r.exit,
        Err(VmError::NativeUnsupported {
            name: "CreateUnit".to_string(),
            what: WHAT_UNIT_REDLINE,
            anchor: 0x6f1d_eef0,
        })
    );
    assert!(!r.committed);
    // 通用回落：表内名但不在独立域闭合法面（anchor=0——fn 位在 NATIVE_TABLE）。
    let r = run_fn(&mut domain, &program, "bad_generic");
    assert_eq!(
        r.exit,
        Err(VmError::NativeUnsupported {
            name: "I2S".to_string(),
            what: WHAT_NOT_IN_SURFACE,
            anchor: 0,
        })
    );
    assert!(!r.committed);
}

// ===== 5) 同输入双次执行逐字节一致 =====

#[test]
fn deterministic_double_run() {
    let src = "\
globals
    integer acc = 0
    string label = \"n\"
endglobals
function spin takes nothing returns nothing
    local integer i = 0
    loop
        exitwhen i >= 5
        set acc = acc + i
        set i = i + 1
    endloop
    set label = label + \"x\"
endfunction
function read_acc takes nothing returns integer
    return acc
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.vm_program();
    let run_all = |domain: &mut VmExecDomain, program: &VmProgram<'_>| {
        run_fn(domain, program, "<init>");
        run_fn(domain, program, "spin");
        let r1 = run_fn(domain, program, "read_acc");
        run_fn(domain, program, "spin");
        let r2 = run_fn(domain, program, "read_acc");
        (r1, r2, domain.state_fingerprint())
    };
    let mut a = VmExecDomain::new();
    let mut b = VmExecDomain::new();
    let (ra1, ra2, fa) = run_all(&mut a, &program);
    let (rb1, rb2, fb) = run_all(&mut b, &program);
    // 运行序：spin ① acc=0+1+2+3+4=10；spin ② 累加=20。
    assert_eq!(ra1.exit, rb1.exit);
    assert_eq!(ra1.exit.as_ref().unwrap().return_value, Some(10));
    assert_eq!(ra2.exit, rb2.exit);
    assert_eq!(ra2.exit.as_ref().unwrap().return_value, Some(20));
    // 域状态指纹逐字节一致（全局/串堆/句柄序全量）。
    assert_eq!(fa, fb, "同输入双次执行指纹须逐字节一致");
    // 运行期串堆：拼接产物入堆（字面量域无 "nx"/"nxx" 同串）。
    let label = a.global("label").expect("label");
    let id = label.value;
    assert!(id >= RUNTIME_STRING_BASE, "拼接串入运行期堆：{id}");
    assert_eq!(
        a.string_text(&out.symbol_names, id),
        Some("nxx".to_string())
    );
}

// ===== 6) 错误时状态不被部分修改（码 6 整体回滚） =====

#[test]
fn error_atomicity_rollback() {
    let src = "\
globals
    integer g = 7
    integer h
endglobals
function partial takes nothing returns nothing
    set g = 99
    local integer t = h
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.vm_program();
    let mut domain = VmExecDomain::new();
    run_fn(&mut domain, &program, "<init>");
    assert_eq!(domain.global("g"), Some(&cell(slot_kind::INTEGER, 7)));
    let before = domain.state_fingerprint();
    let r = run_fn(&mut domain, &program, "partial");
    // 未初始化全局读→引擎码 6（0x0e 臂）；此前 set g=99 不得残留。
    assert_eq!(r.exit.as_ref().unwrap().code, EXIT_ERROR);
    assert!(!r.committed);
    assert_eq!(domain.global("g"), Some(&cell(slot_kind::INTEGER, 7)));
    assert_eq!(domain.state_fingerprint(), before, "失败运行后域状态须原样");
}

// ===== 7) 对拍锁：与 lib stream_vm 同程序逐字段一致（防双转录漂移） =====

/// lib 侧最小堆桥（12dc7972 串堆迁 core 后的对拍承载——产品 TickExecCore
/// 同形：堆 intern/读两法经桥。拼接 0x20 臂无桥=结构化拒「串拼接臂（无
/// 执行会话）」，故 parity lib 会话须带桥；程序零 native 面，info 空）。
#[derive(Default)]
struct HeapBridge {
    strings: StringHeap,
}

impl NativeBridge for HeapBridge {
    fn info(&self, _name: &str) -> Option<(u8, u8)> {
        None
    }

    fn call(&mut self, _name: &str, _args: &[Slot]) -> Slot {
        Slot { kind: 0, value: 0 }
    }

    fn intern_string(&mut self, text: &str) -> i32 {
        self.strings.intern(text)
    }

    fn runtime_string_text(&self, id: i32) -> Option<String> {
        self.strings.get(id).map(str::to_string)
    }
}

#[test]
fn parity_with_lib_stream_vm() {
    let src = "\
globals
    integer acc = 3
    string label = \"n\"
endglobals
function spin takes nothing returns nothing
    local integer i = 0
    loop
        exitwhen i >= 5
        set acc = acc + i
        set i = i + 1
    endloop
    set label = label + \"x\"
endfunction
function read_acc takes nothing returns integer
    return acc
endfunction
function divp takes nothing returns real
    return 7.0 / 3.0
endfunction
function identity_real takes real value returns real
    return value
endfunction
function castp takes nothing returns real
    return identity_real(read_acc())
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    // 独立域侧。
    let program = asm.vm_program();
    let mut domain = VmExecDomain::new();
    run_fn(&mut domain, &program, "<init>");
    run_fn(&mut domain, &program, "spin");
    let r_acc = run_fn(&mut domain, &program, "read_acc");
    let r_div = run_fn(&mut domain, &program, "divp");
    let r_cast = run_fn(&mut domain, &program, "castp");
    // lib stream_vm 侧（同程序+最小堆桥会话——程序零 native 面；
    // 12dc7972 后串堆=桥域，拼接臂无桥即结构化拒）。
    let lp = asm.lib_program();
    let mut bridge = HeapBridge::default();
    let mut session = VmSession::with_bridge(&mut bridge);
    let mut ran =
        |name: &str| match boot::run_named_in(&lp, name, false, BOOT_OP_LIMIT, &mut session) {
            boot::RunOutcome::Ran { result, .. } => result.expect("lib vm err"),
            other => panic!("{other:?}"),
        };
    ran("<init>");
    ran("spin");
    let l_acc = ran("read_acc");
    let l_div = ran("divp");
    let l_cast = ran("castp");
    // 退出码/返回值/派发条数逐字段对拍（含 real 表除位型——RECIP 表锁）。
    let d_acc = r_acc.exit.as_ref().unwrap();
    assert_eq!(
        (d_acc.code, d_acc.return_value, d_acc.dispatched),
        (l_acc.code, l_acc.return_value, l_acc.dispatched)
    );
    assert_eq!(d_acc.return_value, Some(13));
    let d_div = r_div.exit.as_ref().unwrap();
    assert_eq!(
        (d_div.code, d_div.return_value, d_div.dispatched),
        (l_div.code, l_div.return_value, l_div.dispatched)
    );
    assert_eq!(d_div.return_value, l_div.return_value);
    let d_cast = r_cast.exit.as_ref().unwrap();
    assert_eq!(
        (d_cast.code, d_cast.return_value, d_cast.dispatched),
        (l_cast.code, l_cast.return_value, l_cast.dispatched)
    );
    assert_eq!(d_cast.return_value, Some(13.0f32.to_bits() as i32));
    // 全局单元对拍（acc/label——值/初始化位/数组）。
    for name in ["acc", "label"] {
        let d = domain.global(name).expect("domain 全局");
        let l = session.globals.get(name).expect("lib 全局");
        assert_eq!(
            (d.kind, d.value, d.initialized, &d.array),
            (l.kind, l.value, l.initialized, &l.array),
            "{name}"
        );
    }
    // 运行期串堆对拍（12dc7972 后堆随桥——lib 侧经 HeapBridge 读）。
    let label_id = session.globals["label"].value;
    drop(session);
    assert_eq!(
        domain.string_text(&out.symbol_names, domain.global("label").unwrap().value),
        bridge.strings.get(label_id).map(str::to_string)
    );
}
