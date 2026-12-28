//! E-0211 增补K 消费测试：JASS 源→指令流最小编译器+VM 扩臂+boot 会话接线
//! （证据=`evidence/summaries/e0211k-compilerchain.txt`；发射序锚随断言注记）。

#![allow(dead_code)]

mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use war3::script_runtime::compiler;

use war3::jass::stream::load_stream;
use war3::jass::{slot_kind, EXIT_COMPLETED, EXIT_ERROR};
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::boot::{self, run_named_in, CompiledProgram, FileStore, BOOT_OP_LIMIT};
use war3::script_runtime::compiler::{
    compile_unit, CompileError, CompileOptions, SourceFile, INIT_FUNC_NAME, KEYWORDS,
};
use war3::script_runtime::stream_vm::{NativeBridge, Slot, VmSession};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ===== 1) 词法面：关键字表/引擎 token 码锚（零桥 DFA dump 对合） =====

/// 临时台＝TEMP 子目录（rust 进程写 TEMP 根 code 5 机器级护栏——项目记忆；
/// 子目录由本进程自建，pid 标签防并行互踩）。
fn temp_subdir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("war3rs-e0211k-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建 TEMP 子目录");
    dir
}

#[test]
fn keyword_table_engine_token_codes() {
    assert_eq!(KEYWORDS.len(), 37);
    let get = |w: &str| {
        KEYWORDS
            .iter()
            .find(|(k, _)| *k == w)
            .map(|(_, c)| *c)
            .unwrap()
    };
    // FUN_6f7faff0 尾 switch 类码映射（probe_e0211k_tables.py 同锚）。
    assert_eq!(get("function"), 0x11b);
    assert_eq!(get("endfunction"), 0x115);
    assert_eq!(get("call"), 0x110);
    assert_eq!(get("return"), 0x122);
    assert_eq!(get("set"), 0x124);
    assert_eq!(get("local"), 0x11e);
    assert_eq!(get("native"), 0x120);
    assert_eq!(get("takes"), 0x125);
    assert_eq!(get("returns"), 0x123);
    assert_eq!(get("nothing"), 0x121);
    assert_eq!(get("integer"), 0x102);
    assert_eq!(get("real"), 0x104);
    assert_eq!(get("string"), 0x103);
    assert_eq!(get("boolean"), 0x101);
    assert_eq!(get("handle"), 0x107);
    assert_eq!(get("true"), 0x10d);
    assert_eq!(get("false"), 0x10e);
    assert_eq!(get("null"), 0x106);
}

// ===== 2) 合成链：发射序逐字断言+执行+返回值 =====

/// 解码字对为 (op,a,b,c,imm)。
fn decode(words: &[u32], i: usize) -> (u32, u32, u32, u32, u32) {
    (
        words[i] >> 24,
        (words[i] >> 16) & 0xff,
        (words[i] >> 8) & 0xff,
        words[i] & 0xff,
        words[i + 1],
    )
}

#[test]
fn synthetic_function_emission_and_run() {
    let src = "\
function f takes nothing returns integer
    local integer x = 41
    set x = 42
    return x
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    assert_eq!(out.functions.len(), 1);
    assert_eq!(out.functions[0].name, "f");
    assert_eq!(out.functions[0].returns_value, true);

    // 发射序（FUN_6f7e9740/9ad0/4a10/9da0 对读）：
    // 0x03,sym(f) / 0x05{a=4},sym(x) / 0x0c{a=0,b=4},41 / 0x11{a=0},sym(x)
    // / 0x0e{a=1,b=4},sym(x) / 0x0d{a=0,b=1},0 / 0x27,0 / 0x0c{a=0,b=0},0
    // / 0x27,0 / 0x04,0 / 0x01,0
    let w = &out.words;
    let mut i = 0;
    assert_eq!(decode(w, i), (0x03, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x05, 4, 0, 0, sym(&out, "x")));
    i += 2;
    assert_eq!(decode(w, i), (0x0c, 0, 4, 0, 41));
    i += 2; // 字面量 reg0=槽0（引擎分配器同起）
    assert_eq!(decode(w, i), (0x11, 0, 0, 0, sym(&out, "x")));
    i += 2;
    // set x = 42：reg0 已释放但游标单调→reg1。
    assert_eq!(decode(w, i), (0x0c, 1, 4, 0, 42));
    i += 2;
    assert_eq!(decode(w, i), (0x11, 1, 0, 0, sym(&out, "x")));
    i += 2;
    assert_eq!(decode(w, i), (0x0e, 2, 4, 0, sym(&out, "x")));
    i += 2;
    assert_eq!(decode(w, i), (0x0d, 0, 2, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x27, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x0c, 0, 0, 0, 0));
    i += 2; // returns 类型默认值
    assert_eq!(decode(w, i), (0x27, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x04, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x01, 0, 0, 0, 0));
    i += 2;
    assert_eq!(i, w.len());

    // 装载+执行（编译器侧表 resolver+会话）。
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("预期 Ran：{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(42));
}

fn sym(out: &compiler::CompileOutput, name: &str) -> u32 {
    out.symbol_names.iter().position(|n| n == name).unwrap() as u32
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

// ===== 3) native 调用桥：记录宿主+全局常量链 =====

/// 记录宿主：NATIVE_TABLE 查 argc/返回型；调用记录（Rc 共享——会话持
/// `&mut Recorder` 期间断言面走克隆句柄）+固定值回放。
struct Recorder {
    calls: std::rc::Rc<RefCell<Vec<(String, Vec<Slot>)>>>,
    ret: f32,
    strings: war3::script_runtime::stream_vm::StringHeap,
}

impl Recorder {
    fn new(ret: f32) -> Self {
        Recorder {
            calls: std::rc::Rc::new(RefCell::new(Vec::new())),
            ret,
            strings: Default::default(),
        }
    }
}

/// sig 参数计数（script_runtime 全扫描规则：`;` 跳过、`H`+小写串=1 参、
/// B/C/I/R/S 各 1 参）。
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

impl NativeBridge for Recorder {
    fn info(&self, name: &str) -> Option<(u8, u8)> {
        war3::jass::native(name).map(|e| (sig_argc(e.sig) as u8, sig_ret(e.sig)))
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        self.calls
            .borrow_mut()
            .push((name.to_string(), args.to_vec()));
        Slot {
            kind: slot_kind::REAL,
            value: self.ret.to_bits() as i32,
        }
    }

    fn intern_string(&mut self, text: &str) -> i32 {
        self.strings.intern(text)
    }

    fn runtime_string_text(&self, id: i32) -> Option<String> {
        self.strings.get(id).map(str::to_owned)
    }
}

#[test]
fn native_call_chain_and_globals_init() {
    let src = "\
globals
    constant real R = Deg2Rad(2.5)
    integer g
endglobals
function pick takes nothing returns real
    call SyncSelections(  )
    return R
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
    // <init> 在最前（NodeFile 发射序）。
    assert_eq!(out.functions[0].name, INIT_FUNC_NAME);
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = Recorder::new(9.5);
    let log = bridge.calls.clone();
    let mut session = VmSession::with_bridge(&mut bridge);
    // config 站位：以 pick 为目标且 run_init=false——<init> 经 init_funcs 由
    // config 语义驱动；此处直接跑 <init>（等价装载核期初始化面）。
    let init = run_named_in(&program, INIT_FUNC_NAME, false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    // <init> 内 Deg2Rad 已调（全局常量求值=调用落槽 0→0x11 写）。
    assert!(
        log.borrow().iter().any(|(n, _)| n == "Deg2Rad"),
        "{:?}",
        log.borrow()
            .iter()
            .map(|(n, _)| n.clone())
            .collect::<Vec<_>>()
    );

    let outcome = run_named_in(&program, "pick", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    // 返回值=全局常量 R（<init> 写入 9.5 的桥回放位型）。
    assert_eq!(exit.return_value, Some(9.5f32.to_bits() as i32));
    assert!(log
        .borrow()
        .iter()
        .any(|(n, a)| n == "SyncSelections" && a.is_empty()));
}

// ===== 4) 未初始化读与 native 未知名（返回码 6/结构化失败） =====

#[test]
fn uninitialized_read_and_native_unknown() {
    let src = "\
function u takes nothing returns integer
    local integer x
    return x
endfunction
function v takes nothing returns nothing
    call TotallyUnknownNative(  )
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    // 未注册 native 名=引擎编译错 0x2f 面；产品=发射 0x16 JASS 调用（诚实：
    // 注册判定由选项供给，本测试恒 false——调用不拒）。
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "u", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    // 0x0e 读未初始化局部→返回码 6（引擎 +0x18==0 同位）。
    assert_eq!(ran.expect("vm err").code, EXIT_ERROR);
}

// ===== 5) 界外结构化拒绝 =====

#[test]
fn unsupported_constructs_structured() {
    let src = "native AddIndicator takes widget w, real x returns nothing
function a takes nothing returns nothing
    debug call SyncSelections(  )
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    );
    // **增补O 后数组族全支持**：余界外=native 声明面记录（形参表不入流）
    // 与 `debug` 前缀（NodeDebug 未取证）。
    let out = out.expect("compile");
    let whats: Vec<&str> = out.unsupported.iter().map(|u| u.what).collect();
    assert!(whats.contains(&"native 形参声明"), "{whats:?}");
    assert!(whats.contains(&"debug 语句前缀"), "{whats:?}");
    assert!(whats.contains(&"函数体含界外构造"), "{whats:?}");
    assert!(out.functions.is_empty(), "{:?}", out.functions);
}

// ===== 5d) 二元表达式（E-0211 增补N：K② 收口——FUN_6f7e9300 发射序
// +vt+0x14 getter 常量表 0x6f7eb0e0..1c0） =====

#[test]
fn binary_emission_exact_sequence() {
    let src = "function f takes integer a, integer b returns integer
    return a + b
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    // FUN_6f7e9300 发射序：形参 0x08×2 后——0x0e a→r0（b=N−k+1 距离序）；
    // 0x13,r0（压左）→0x0e b→r1→alloc r2→0x14,r2（弹=左）→0x20{r2,r2,r1}。
    let w = &out.words;
    let mut i = 0;
    assert_eq!(decode(w, i), (0x03, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x08, 4, 3, 0, sym(&out, "a")));
    i += 2;
    assert_eq!(decode(w, i), (0x08, 4, 2, 0, sym(&out, "b")));
    i += 2;
    assert_eq!(decode(w, i), (0x0e, 0, 4, 0, sym(&out, "a")));
    i += 2;
    assert_eq!(decode(w, i), (0x13, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x0e, 1, 4, 0, sym(&out, "b")));
    i += 2;
    assert_eq!(decode(w, i), (0x14, 2, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x20, 2, 2, 1, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x0d, 0, 2, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x27, 0, 0, 0, 0));
    i += 2;
    // 执行（经调用方传实参）：f(20, 22)=42。
    let src = "function f takes integer a, integer b returns integer
    return a + b
endfunction
function call_f takes nothing returns integer
    return f( 20, 22 )
endfunction
";
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "call_f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(42));
}

#[test]
fn arithmetic_precedence_and_mixed_ops() {
    let src = "function p1 takes nothing returns integer
    return 2 + 3 * 4
endfunction
function p2 takes nothing returns integer
    return ( 2 + 3 ) * 4
endfunction
function p3 takes nothing returns integer
    return 7 / 2
endfunction
function p4 takes nothing returns integer
    return 7 % 2
endfunction
function p5 takes nothing returns integer
    return 10 - 2 - 3
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    for (name, expect) in [("p1", 14), ("p2", 20), ("p3", 3), ("p4", 1), ("p5", 5)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.code, EXIT_COMPLETED, "{name}");
        assert_eq!(exit.return_value, Some(expect), "{name}");
    }
}

#[test]
fn comparisons_and_not_precedence() {
    let src = "function c1 takes nothing returns integer
    if 3 > 2 then
        return 1
    endif
    return 0
endfunction
function c2 takes nothing returns integer
    if not 1 == 2 then
        return 2
    endif
    return 0
endfunction
function c3 takes nothing returns integer
    if 1 <= 1 and 2 >= 3 or 4 != 5 then
        return 3
    endif
    return 0
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    // c3: (1<=1 and 2>=3)=假短路 or (4!=5)=真 → 3。
    for (name, expect) in [("c1", 1), ("c2", 2), ("c3", 3)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.return_value, Some(expect), "{name}");
    }
}

#[test]
fn real_arithmetic_and_epsilon_equality() {
    let src = "function r1 takes nothing returns real
    return 1.5 + 2.5
endfunction
function r2 takes nothing returns real
    return 2.5 - 0.25
endfunction
function r3 takes nothing returns real
    return 1.5 * 2.0
endfunction
function r4 takes nothing returns boolean
    return 0.1 + 0.2 == 0.3
endfunction
function r5 takes nothing returns boolean
    return 1.0 == 2.0
endfunction
function r6 takes nothing returns boolean
    return 1.5 < 2.5
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    for (name, expect) in [("r1", 4.0f32), ("r2", 2.25f32), ("r3", 3.0f32)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.code, EXIT_COMPLETED, "{name}");
        assert_eq!(exit.return_value, Some(expect.to_bits() as i32), "{name}");
    }
    // r4：位不等但 |差|<0.001 → 真（FUN_6f03f960 容差语义——位相等会假）。
    // r5：假；r6：浮直比真。
    for (name, expect) in [("r4", 1), ("r5", 0), ("r6", 1)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.return_value, Some(expect), "{name}");
    }
}

#[test]
fn string_equality_interned_and_real_div_table_recip() {
    let src = "function s1 takes nothing returns boolean
    return \"abc\" == \"abc\"
endfunction
function s2 takes nothing returns boolean
    return \"abc\" != \"abd\"
endfunction
function d1 takes nothing returns real
    return 1.0 / 3.0
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    for (name, expect) in [("s1", 1), ("s2", 1)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.return_value, Some(expect), "{name}");
    }
    // real 除=FUN_6f052af0：b×引擎近似倒数（FUN_6f053ff0 表法——增补N 表
    // 转录后按位保留）。1.0/3.0 → 0x3EAAAAAB（表+一步修正结果；本例与
    // IEEE 除同位，一般情况下两法有舍入差——按位保留=引擎形）。
    let outcome = run_named_in(&program, "d1", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(0x3EAA_AAABu32 as i32));
}

// ===== 5c) 帧栈与 0x16 JASS 调用（E-0211 增补L：FUN_6f7f1810/2fb0/3100/
// 3020/9cc0 体级——K⑤/J3-⑥/K⑨ 收口消费） =====

#[test]
fn param_emission_exact_sequence() {
    let src = "\
function f takes integer x, real y returns nothing
    call SyncSelections(  )
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| true,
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
    // FUN_6f7e9cc0 发射序：头后逐参 0x08——首参 b=N+1=3、末参 b=2
    // （含返回地址槽的栈顶 1 基距）。
    let w = &out.words;
    assert_eq!(decode(w, 0), (0x03, 0, 0, 0, 0));
    assert_eq!(decode(w, 2), (0x08, 4, 3, 0, sym(&out, "x")));
    assert_eq!(decode(w, 4), (0x08, 5, 2, 0, sym(&out, "y")));
    assert_eq!(decode(w, 6), (0x15, 0, 0, 0, sym(&out, "SyncSelections")));
    assert_eq!(decode(w, 8), (0x27, 0, 0, 0, 0));
    assert_eq!(decode(w, 10), (0x04, 0, 0, 0, 0));
    assert_eq!(decode(w, 12), (0x01, 0, 0, 0, 0));
    assert_eq!(w.len(), 14);
}

#[test]
fn jass_call_args_and_return_register() {
    let src = "\
function first takes integer a, integer b returns integer
    return a
endfunction
function second takes integer a, integer b returns integer
    return b
endfunction
function passthrough takes integer n returns integer
    return n
endfunction
function pick1 takes nothing returns integer
    return first( 7, 9 )
endfunction
function pick2 takes nothing returns integer
    return second( 7, 9 )
endfunction
function chain takes nothing returns integer
    return passthrough( first( 7, 9 ) )
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    for (name, expect) in [("pick1", 7), ("pick2", 9), ("chain", 7)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.code, EXIT_COMPLETED, "{name}");
        assert_eq!(exit.return_value, Some(expect), "{name}");
    }
}

#[test]
fn recursive_call_frames_terminate() {
    // 递归帧链：布尔翻转到真即返——0x16 深帧+0x27 逐帧回落+槽 0 返回链。
    let src = "\
globals
    boolean flip = false
endglobals
function r takes integer n returns integer
    set flip = not flip
    if flip then
        return n
    endif
    return r( n )
endfunction
function start takes nothing returns integer
    return r( 42 )
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    let init = run_named_in(&program, INIT_FUNC_NAME, false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    let outcome = run_named_in(&program, "start", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    // 第二层 flip=true → 返回 n=42（首层 n 也=42——逐层同值传递）。
    assert_eq!(exit.return_value, Some(42));
}

#[test]
fn call_unknown_function_structured() {
    let src = "\
function f takes nothing returns nothing
    call TotallyMissing(  )
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    // 0x16 被调名不在编译登记表（引擎侧编译期已拒/运行期 UB——产品结构化）。
    match ran {
        Err(war3::script_runtime::stream_vm::VmError::UnknownFunction { name }) => {
            assert_eq!(name, "TotallyMissing");
        }
        other => panic!("预期 UnknownFunction：{other:?}"),
    }
}

// ===== 5b) 控制流：if/elseif/else + loop/exitwhen + and/or 短路 =====
// （E-0211 增补K④ 逐段转录消费：FUN_6f7e9920/9a50/9650/91d0/9bf0——发射序
// 逐字断言+真实执行；槽号=单元级计数器自 0 起。）

#[test]
fn call_expression_jass_with_args() {
    // 调用表达式实参（0x13 左序压栈）+ JASS 调用（call 语句位）。
    let src = "\
function add_note takes integer n returns nothing
    call SyncSelections(  )
endfunction
function run takes nothing returns nothing
    call add_note( 3 )
endfunction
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
    // run 体发射：0x0c r0←3 / 0x13 r0 / 0x16 add_note / 0x0b 1。
    let w = &out.words;
    let mut i = 0;
    assert_eq!(decode(w, i), (0x03, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x08, 4, 2, 0, sym(&out, "n")));
    i += 2;
    assert_eq!(decode(w, i), (0x15, 0, 0, 0, sym(&out, "SyncSelections")));
    i += 2;
    // 找 run 函数体（第二组 0x03）。
    while decode(w, i).0 != 0x03 {
        i += 2;
    }
    i += 2;
    assert_eq!(decode(w, i), (0x0c, 0, 4, 0, 3));
    i += 2;
    assert_eq!(decode(w, i), (0x13, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x16, 0, 0, 0, sym(&out, "add_note")));
    i += 2;
    assert_eq!(decode(w, i), (0x0b, 1, 0, 0, 0));
    i += 2;
    // 执行：被调方经帧链读实参 n=3（0x08），native 过桥。
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = Recorder::new(0.0);
    let log = bridge.calls.clone();
    let mut session = VmSession::with_bridge(&mut bridge);
    let outcome = run_named_in(&program, "run", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    assert_eq!(ran.expect("vm err").code, EXIT_COMPLETED);
    assert!(log.borrow().iter().any(|(n, _)| n == "SyncSelections"));
}

#[test]
fn if_elseif_else_emission_exact_sequence() {
    let src = "\
function f takes nothing returns nothing
    if true then
        call A(  )
    elseif false then
        call B(  )
    else
        call C(  )
    endif
endfunction
";
    let opts = CompileOptions {
        is_native: &|n| matches!(n, "A" | "B" | "C"),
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
    // FUN_6f7e9920 发射序（外层 if 槽 s=0,1；elseif 嵌套 if 槽 s=2,3）。
    // 寄存器轨迹：外层 cond true→reg0（a==0 不释放=引擎 `if (reg!=0)` 守卫
    // 同形）；嵌套 cond false→reg1（游标单调，reg0 在用）。
    // [true→reg0] 0x2a,a=0,imm=0 → A(0x15,sym=1) → 0x2b,imm=1 → 0x28,imm=0
    // → [false→reg1] 0x2a,a=1,imm=2 → B(0x15,sym=2) → 0x2b,imm=3
    // → 0x28,imm=2 → C(0x15,sym=3) → 0x28,imm=3 → 0x28,imm=1 → 0x27/0x04 尾。
    let w = &out.words;
    let mut i = 0;
    assert_eq!(decode(w, i), (0x03, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x0c, 0, 8, 0, 1));
    i += 2; // true → reg0
    assert_eq!(decode(w, i), (0x2a, 0, 0, 0, 0));
    i += 2; // cond==0→slot0（else 位）
    assert_eq!(decode(w, i), (0x15, 0, 0, 0, sym(&out, "A")));
    i += 2; // call A
    assert_eq!(decode(w, i), (0x2b, 0, 0, 0, 1));
    i += 2; // then 尾跳 end
    assert_eq!(decode(w, i), (0x28, 0, 0, 0, 0));
    i += 2; // else 位标
    assert_eq!(decode(w, i), (0x0c, 1, 8, 0, 0));
    i += 2; // 嵌套 cond false → reg1
    assert_eq!(decode(w, i), (0x2a, 1, 0, 0, 2));
    i += 2;
    assert_eq!(decode(w, i), (0x15, 0, 0, 0, sym(&out, "B")));
    i += 2; // call B
    assert_eq!(decode(w, i), (0x2b, 0, 0, 0, 3));
    i += 2;
    assert_eq!(decode(w, i), (0x28, 0, 0, 0, 2));
    i += 2;
    assert_eq!(decode(w, i), (0x15, 0, 0, 0, sym(&out, "C")));
    i += 2; // call C（嵌套 else 体）
    assert_eq!(decode(w, i), (0x28, 0, 0, 0, 3));
    i += 2; // 嵌套 end
    assert_eq!(decode(w, i), (0x28, 0, 0, 0, 1));
    i += 2; // 外层 end
    assert_eq!(decode(w, i), (0x27, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x04, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x01, 0, 0, 0, 0));
    i += 2;
    assert_eq!(i, w.len());
}

#[test]
fn if_execution_branch_selection() {
    let src = "\
function t1 takes nothing returns integer
    if true then
        return 1
    else
        return 2
    endif
    return 0
endfunction
function t2 takes nothing returns integer
    if false then
        return 1
    else
        return 2
    endif
    return 0
endfunction
function which takes nothing returns integer
    if false then
        return 1
    elseif true then
        return 2
    else
        return 3
    endif
    return 0
endfunction
function empty_then takes nothing returns integer
    if true then
    endif
    return 7
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    for (name, expect) in [("t1", 1), ("t2", 2), ("which", 2), ("empty_then", 7)] {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, &mut session);
        let ran = match outcome {
            boot::RunOutcome::Ran { result, .. } => result,
            other => panic!("{name}: {other:?}"),
        };
        let exit = ran.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(exit.code, EXIT_COMPLETED, "{name}");
        assert_eq!(exit.return_value, Some(expect), "{name}");
    }
}

#[test]
fn loop_exitwhen_emission_and_execution() {
    let src = "\
function spin takes nothing returns integer
    local boolean done = false
    local integer n = 0
    loop
        exitwhen done
        set done = true
        set n = 5
    endloop
    return n
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    // FUN_6f7e9a50/9650 发射序（环槽 s=0,1；exit 槽=s+1=1）：
    // 0x28,imm=0（顶标）→ [exitwhen cond done→reg2] 0x29,a=2,imm=1 →
    // …体… → 0x2b,imm=0（回跳）→ 0x28,imm=1（出口）。
    let w = &out.words;
    let mut found_top = false;
    let mut found_back = false;
    let mut found_exit_cond = false;
    let mut found_exit_mark = false;
    let mut i = 0;
    while i + 1 < w.len() {
        let (op, a, _b, _c, imm) = decode(w, i);
        match (op, a, imm) {
            (0x28, 0, 0) => found_top = true,
            (0x29, 2, 1) => found_exit_cond = true,
            (0x2b, 0, 0) => found_back = true,
            (0x28, 0, 1) => found_exit_mark = true,
            _ => {}
        }
        i += 2;
    }
    assert!(found_top && found_back && found_exit_cond && found_exit_mark);
    // 出口标在回跳之后（发射序=引擎序）。
    let pos = |op: u32, imm: u32| -> Option<usize> {
        let mut j = 0;
        while j + 1 < w.len() {
            let (o, _a, _b, _c, im) = decode(w, j);
            if o == op && im == imm {
                return Some(j);
            }
            j += 2;
        }
        None
    };
    let back = pos(0x2b, 0).expect("回跳");
    let mark_exit = pos(0x28, 1).expect("出口标");
    let mark_top = pos(0x28, 0).expect("顶标");
    assert!(mark_top < back && back < mark_exit);

    // 执行：首轮 done=false 不跳→置 done/n；次轮 0x29 跳出→return 5。
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "spin", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(5));
}

#[test]
fn infinite_loop_hits_op_limit() {
    let src = "\
function f takes nothing returns nothing
    loop
    endloop
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, 64, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    // 死环=预算耗尽返回码 2（引擎 instance+0x44 同位）。
    assert_eq!(ran.expect("vm err").code, war3::jass::EXIT_OP_LIMIT);
}

#[test]
fn and_or_shortcircuit_semantics() {
    let src = "\
function sc takes nothing returns integer
    if false and Mark(  ) then
        return 1
    endif
    if true or Mark(  ) then
        return 2
    endif
    return 3
endfunction
";
    let opts = CompileOptions {
        is_native: &|n| n == "Mark",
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
    // FUN_6f7e91d0/9bf0 发射序抽查：短路侧字面量夹在两标之间——
    // and：`0x28,s1`+`0x0c,a=0,b=8,imm=0(false)`+`0x28,s1+1`；
    // or：同位 `imm=1(true)`（结果 reg=右 reg——调用表达式=槽 0）。
    let w = &out.words;
    let mut and_literal = false;
    let mut or_literal = false;
    let mut i = 0;
    while i + 5 < w.len() {
        let (m1, _, _, _, s1) = decode(w, i);
        let (lit, a2, b2, _, imm2) = decode(w, i + 2);
        let (m2, _, _, _, s2) = decode(w, i + 4);
        if m1 == 0x28 && lit == 0x0c && a2 == 0 && b2 == 8 && m2 == 0x28 && s2 == s1 + 1 {
            if imm2 == 0 {
                and_literal = true;
            }
            if imm2 == 1 {
                or_literal = true;
            }
        }
        i += 2;
    }
    assert!(and_literal, "and 短路字面量发射形缺失");
    assert!(or_literal, "or 短路字面量发射形缺失");

    // 执行：短路=Mark 永不被调；返回 2（第二环 then 支）。
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = Recorder::new(0.0);
    let log = bridge.calls.clone();
    let mut session = VmSession::with_bridge(&mut bridge);
    let outcome = run_named_in(&program, "sc", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(2));
    assert!(
        !log.borrow().iter().any(|(n, _)| n == "Mark"),
        "短路失败：Mark 被调用 {:?}",
        log.borrow()
    );
}

#[test]
fn and_or_operands_and_precedence() {
    let src = "\
function pick takes nothing returns integer
    local boolean a = true
    local boolean b = false
    if a and b then
        return 1
    endif
    if a and not b then
        return 2
    endif
    if b or a then
        return 3
    endif
    return 4
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "pick", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    // true and false → 1 不达；true and not false → 2。
    assert_eq!(exit.return_value, Some(2));
}

#[test]
fn exitwhen_outside_loop_is_parse_error() {
    let src = "\
function f takes nothing returns nothing
    exitwhen true
endfunction
";
    let opts = CompileOptions::default();
    let err = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    );
    assert!(
        matches!(err, Err(CompileError::Parse { .. })),
        "预期结构化 Parse 拒绝（CompileOutput 无 Debug——枚举位对合）"
    );
}

#[test]
fn stray_endif_is_parse_error() {
    let src = "\
function f takes nothing returns nothing
    if true then
        call SyncSelections(  )
    endif
    endif
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| true,
    };
    let err = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    );
    assert!(
        matches!(err, Err(CompileError::Parse { .. })),
        "预期结构化 Parse 拒绝（CompileOutput 无 Debug——枚举位对合）"
    );
}

// ===== 5e) 数组族（E-0211 增补O：FUN_6f7ea0e0/6f7e9e10 数组支+0x10/0x12
// 臂+FUN_6f7ed050/6f7ec6e0 体——惰性存储/容量界读） =====

#[test]
fn array_write_read_grow_and_bounds() {
    let src = "globals
    integer array g
endglobals
function f takes nothing returns integer
    local integer array a
    set a[3] = 30
    set a[1] = 10
    set g[2] = 20
    return a[3] + a[1] + g[2] + a[99]
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    let init = run_named_in(&program, INIT_FUNC_NAME, false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    // 30+10+20+越界读 0（容量界——FUN_6f7ed050 越界→0）=60。
    assert_eq!(exit.return_value, Some(60));
}

#[test]
fn array_read_before_write_is_zero() {
    // 未写读=0（引擎存储惰性：null 读→0——非返回码 6 的未初始化面）。
    let src = "function f takes nothing returns integer
    local integer array a
    return a[0]
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(0));
}

#[test]
fn array_write_emission_exact_sequence() {
    // FUN_6f7e9e10 数组支：索引→0x13 压→值→0x14 弹新 reg→0x12{新,值}。
    let src = "function f takes nothing returns nothing
    local integer array a
    set a[2] = 7
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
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
    let w = &out.words;
    let mut i = 0;
    assert_eq!(decode(w, i), (0x03, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x06, 4, 0, 0, sym(&out, "a")));
    i += 2;
    assert_eq!(decode(w, i), (0x0c, 0, 4, 0, 2));
    i += 2; // 索引字面量 2→reg0
    assert_eq!(decode(w, i), (0x13, 0, 0, 0, 0));
    i += 2; // 压索引
    assert_eq!(decode(w, i), (0x0c, 1, 4, 0, 7));
    i += 2; // 值字面量 7→reg1
    assert_eq!(decode(w, i), (0x14, 2, 0, 0, 0));
    i += 2; // 弹=索引→reg2
    assert_eq!(decode(w, i), (0x12, 2, 1, 0, sym(&out, "a")));
    i += 2; // a[reg2]=reg1（a=索引 b=值——NodeSet 体对合）
}

/// 数组元素赋值的弹回寄存器随语句释放（2026-12-11 DotA 挂死回归）。
///
/// `0x14` 弹回索引的寄存器是本语句私有临时（写出后即死）；此前不释放→单函数
/// 每条 `set a[i]=…` 漏 1 位，256 位图耗尽后 `Parser::alloc` 游标环不终止
/// （进程无输出空转——DotA v6.83d `scripts\war3map.j` 第 9884 行起单函数数千条
/// 数组赋值实测）。回归面=有界时间内编译完成＋每条赋值恰一条 `0x12`＋零界外
/// （溢出保护若触发会落「寄存器位图耗尽」界外记录→本断言红而非挂死）。
#[test]
fn dense_array_writes_release_pop_register() {
    let mut src = String::from("function f takes nothing returns nothing\nlocal integer array a\n");
    for k in 0..600 {
        src.push_str(&format!("set a[{k}] = {k}\n"));
    }
    src.push_str("endfunction\n");
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: &src,
        }],
        &opts,
    )
    .expect("稠密数组赋值应编译");
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let names: Vec<&str> = out.functions.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, vec!["f"], "唯一函数不得被回滚");
    let writes = out.words.chunks(2).filter(|c| c[0] >> 24 == 0x12).count();
    assert_eq!(writes, 600, "每条数组赋值恰一条 0x12");
}

/// `constant function` 修饰符前缀（与 `constant native` 同形跳过——引擎侧 LR
/// 规则锚未单独取＝产品面语法；语料锚=DotA v6.83d `scripts\war3map.j` 80 处，
/// 首见第 29645 行）。此前顶层落 `other`＝确定性 Parse 拒（整单元不可编译）。
#[test]
fn constant_function_modifier_compiles_and_runs() {
    let src = "constant function seven takes nothing returns integer
return 7
endfunction
function f takes nothing returns integer
local integer x = 0
set x = seven()
return x
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .expect("constant function 应编译");
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let names: Vec<&str> = out.functions.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, vec!["seven", "f"]);
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("预期 Ran：{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(7), "constant function 调用返回");
}

// ===== 6) 词法负例 =====

#[test]
fn lexer_failures() {
    let opts = CompileOptions::default();
    let err = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: "function f\"",
        }],
        &opts,
    );
    assert!(matches!(err, Err(CompileError::Lex { .. })));
}

// ===== 7) 真实语料链（Booty Bay 三文件单元） =====

/// 语料装载面：地图档（war3map.j）优先，war3.mpq 兜底（scripts\ 回落）。
struct CorpusStore {
    war3: RefCell<Archive>,
    crypt: CryptTable,
    map: RefCell<MapArchive>,
}

impl CorpusStore {
    fn open_booty_bay(tag: &str) -> (Self, PathBuf) {
        let corpus = Path::new(CORPUS);
        let mut arch = Archive::open(&corpus.join("war3.mpq")).expect("缺基准语料 war3.mpq");
        let crypt = CryptTable::new();
        let w3m = arch
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("war3.mpq 缺 (2)BootyBay.w3m");
        let tmp = temp_subdir().join(format!("e0211k_bootybay_{tag}.w3m"));
        std::fs::write(&tmp, &w3m).expect("临时盘写地图失败");
        let map = MapArchive::open(&tmp).expect("HM3W 开档失败");
        (
            Self {
                war3: RefCell::new(arch),
                crypt,
                map: RefCell::new(map),
            },
            tmp,
        )
    }
}

impl FileStore for CorpusStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        self.war3
            .borrow_mut()
            .read_file(&self.crypt, name.as_bytes())
            .ok()
    }
}

fn corpus_unit(tag: &str) -> (boot::ScriptUnit, PathBuf) {
    let (store, tmp) = CorpusStore::open_booty_bay(tag);
    let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元装载");
    (unit, tmp)
}

fn compile_corpus(unit: &boot::ScriptUnit) -> compiler::CompileOutput {
    let common = String::from_utf8(unit.common_j.clone()).expect("common.j utf8");
    let blizzard = String::from_utf8(unit.blizzard_j.clone()).expect("blizzard.j utf8");
    let third = String::from_utf8(unit.third.clone()).expect("war3map.j utf8");
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &common,
            },
            SourceFile {
                name: "blizzard.j",
                text: &blizzard,
            },
            SourceFile {
                name: "war3map.j",
                text: &third,
            },
        ],
        &opts,
    )
    .expect("语料编译")
}

#[test]
fn corpus_compile_shape() {
    let (unit, _tmp) = corpus_unit("shape");
    let out = compile_corpus(&unit);
    // native 声明面：common.j 791（boot 前后形态）+ 语料 type 声明。
    assert!(out.native_decls >= 780, "{}", out.native_decls);
    assert!(out.type_decls >= 40, "{}", out.type_decls);
    // 交付目标：Trig_Melee_Initialization_Actions（8 个无参 native 调用）编译。
    let names: Vec<&str> = out.functions.iter().map(|f| f.name.as_str()).collect();
    assert!(
        names.contains(&"Trig_Melee_Initialization_Actions"),
        "{names:?}"
    );
    assert!(names.contains(&"InitGlobals"), "{names:?}");
    assert!(names.contains(&"CreateAllUnits"), "{names:?}");
    // **增补N 后 main/config 均编译**（算术+比较+fourCC+`function` 引用
    // 全解锁——main 的算术/函数引用界外面就此闭合）。
    assert!(names.contains(&"main"), "{names:?}");
    assert!(names.contains(&"config"), "{names:?}");
    // **增补O 后全语料编译**：数组族闭合——零函数回滚（界外记录只剩
    // native 声明面形参表 token，非编译阻塞）。
    assert!(out.functions.len() > 600, "{}", out.functions.len());
    let unsupported_whats: Vec<&str> = out.unsupported.iter().map(|u| u.what).collect();
    for w in &unsupported_whats {
        assert_eq!(w, &"native 形参声明", "非声明面界外残留：{w}");
    }
    // <init> 在首（全局常量 ConvertXxx 调用求值面）。
    assert_eq!(out.functions[0].name, INIT_FUNC_NAME);
}

#[test]
fn corpus_real_function_source_to_return_value() {
    let (unit, _tmp) = corpus_unit("run1");
    let out = compile_corpus(&unit);
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = Recorder::new(7.5);
    let log = bridge.calls.clone();
    let mut session = VmSession::with_bridge(&mut bridge);

    // ① 装载核期等价：跑 <init>（全局常量初始化——ConvertPlayerColor 族
    // native 调用求值）。
    let init = run_named_in(&program, INIT_FUNC_NAME, false, BOOT_OP_LIMIT, &mut session);
    assert!(
        matches!(init, boot::RunOutcome::Ran { ref result, .. } if result.as_ref().map(|e| e.code) == Ok(EXIT_COMPLETED)),
        "{init:?}"
    );

    // ② 交付边界：真实地图脚本函数 源码→指令流→执行→返回值。
    //    blizzard.j `GetRandomDirectionDeg`：return GetRandomReal(0, 360)。
    let outcome = run_named_in(
        &program,
        "GetRandomDirectionDeg",
        false,
        BOOT_OP_LIMIT,
        &mut session,
    );
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(7.5f32.to_bits() as i32));
    // 桥收到 GetRandomReal(0, 360)：实数实参按位。
    let snapshot: Vec<(String, Vec<Slot>)> = log.borrow().clone();
    let (_name, args) = snapshot
        .iter()
        .rev()
        .find(|(n, _)| n == "GetRandomReal")
        .expect("GetRandomReal 调用在案");
    assert_eq!(args.len(), 2);
    assert_eq!(args[0].kind, slot_kind::REAL);
    assert_eq!(args[0].value, 0.0f32.to_bits() as i32);
    assert_eq!(args[1].kind, slot_kind::REAL);
    assert_eq!(args[1].value, 360.0f32.to_bits() as i32);

    // ③ 全局读返回：`QueuedTriggerCountBJ`：return bj_queuedExecTotal
    //    （blizzard.j 全局，<init> 初始化为 0）。
    let outcome = run_named_in(
        &program,
        "QueuedTriggerCountBJ",
        false,
        BOOT_OP_LIMIT,
        &mut session,
    );
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(0));

    // ④ 多调用真实函数：CustomDefeatLoadBJ（blizzard.j——PauseGame(true)+
    // DisplayLoadDialog() 双真 native 调用）全程过桥。
    let outcome = run_named_in(
        &program,
        "CustomDefeatLoadBJ",
        false,
        BOOT_OP_LIMIT,
        &mut session,
    );
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    assert_eq!(ran.expect("vm err").code, EXIT_COMPLETED);
    // 尾部两调用序=源序（PauseGame(true) 先于 DisplayLoadDialog()——
    // 实参左序 0x13 先压先弹同栈序）。
    let tail: Vec<String> = log
        .borrow()
        .iter()
        .map(|(n, _)| n.clone())
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    assert_eq!(tail, vec!["PauseGame", "DisplayLoadDialog"], "{tail:?}");
}

#[test]
fn corpus_config_runs_jass_call_chain_to_subset_boundary() {
    let (unit, _tmp) = corpus_unit("cfg");
    let out = compile_corpus(&unit);
    let names: Vec<&str> = out.functions.iter().map(|f| f.name.as_str()).collect();
    assert!(names.contains(&"config"), "{names:?}");
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = Recorder::new(0.0);
    let log = bridge.calls.clone();
    let mut session = VmSession::with_bridge(&mut bridge);
    // 装载核期序：先 <init>（全局常量初始化），后 config。
    let init = run_named_in(&program, INIT_FUNC_NAME, false, BOOT_OP_LIMIT, &mut session);
    assert!(matches!(init, boot::RunOutcome::Ran { .. }));
    // **增补O 后 config 全函数真实执行至完成**（返回码 1）：0x16 调用链
    // （InitCustomPlayerSlots→SetPlayerSlotAvailable〔数组写已解锁〕→
    // InitGenericPlayerSlots→InitAllyPriorities）+直发 native 全过桥。
    // 此前的 UnknownFunction/SetPlayerSlotAvailable 子集边界随数组族
    // 闭合而消解。
    let outcome = run_named_in(&program, "config", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED, "config 未完成");
    // config 直发 + 深链 native 均真实过桥。
    let called: Vec<String> = log.borrow().iter().map(|(n, _)| n.clone()).collect();
    for expect in [
        "SetMapName",
        "SetPlayers",
        "DefineStartLocation",
        "SetPlayerColor",
    ] {
        assert!(called.iter().any(|n| n == expect), "{called:?}");
    }
}

// ===== 增补K⑥ 消费：null 域（NodeNull 类型化值域+0x13 压栈门+矩阵拒） =====
// 证据：E-0211 增补K⑥（evidence/summaries/e0211k6-nulltype.txt §2/§3/§5/§6）
// +E-0251（nullgate-census §走向全谱）。u1..u4=K⑥ §6 验收用例形。

/// u1 发射序：null 字面量发射 `0x0c{a=r, b=2}, 0`（null 基型 id=2——NodeNull
/// 构造器基值 +0x10=2，发射器 FUN_6f7e9b80 读节点型；旧 b=0→槽型 0→0x13
/// 门 FUN_6f7f30c0 committed==0→码 6）。
#[test]
fn null_literal_emits_null_base_kind() {
    let src = "\
type widget extends handle
function f takes nothing returns widget
    local widget w = null
    return w
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "null.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    // 发射序：0x09,sym(widget)/0x0a,sym(handle)（type 声明发射）/ 0x03,sym(f)
    // / 0x05{a=2},sym(w) / 0x0c{a=0,b=2},0 / 0x11{a=0},sym(w)
    // / 0x0e{a=1,b=2},sym(w) / 0x0d{a=0,b=1},0 / 0x27 / 0x0c{a=0,b=0},0（尾默认
    // 返回值=kind 0 值 0——FUN_6f7e9740 尾既有转录，synthetic_function 同锚；
    // 0x27 槽 0 直读零型检查故运行无门冲突）/ 0x27 / 0x04 / 0x01。
    let w = &out.words;
    let mut i = 0;
    assert_eq!(decode(w, i), (0x09, 0, 0, 0, sym(&out, "widget")));
    i += 2;
    assert_eq!(decode(w, i), (0x0a, 0, 0, 0, sym(&out, "handle")));
    i += 2;
    assert_eq!(decode(w, i), (0x03, 0, 0, 0, sym(&out, "f")));
    i += 2;
    assert_eq!(decode(w, i), (0x05, 2, 0, 0, sym(&out, "w")));
    i += 2;
    assert_eq!(
        decode(w, i),
        (0x0c, 0, 2, 0, 0),
        "null 字面量 b=2（K⑥ §6 唯一必改）"
    );
    i += 2;
    assert_eq!(decode(w, i), (0x11, 0, 0, 0, sym(&out, "w")));
    i += 2;
    assert_eq!(decode(w, i), (0x0e, 1, 2, 0, sym(&out, "w")));
    i += 2;
    assert_eq!(decode(w, i), (0x0d, 0, 1, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x27, 0, 0, 0, 0));
    i += 2;
    assert_eq!(
        decode(w, i),
        (0x0c, 0, 0, 0, 0),
        "尾默认返回值 kind 0=FUN_6f7e9740 既有锚"
    );
    i += 2;
    assert_eq!(decode(w, i), (0x27, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x04, 0, 0, 0, 0));
    i += 2;
    assert_eq!(decode(w, i), (0x01, 0, 0, 0, 0));
    i += 2;
    assert_eq!(i, w.len());
}

/// u1 运行期：null 实参经 0x13 压栈门（kind 2≠0 过）→native 编组 'H' 原值
/// 透传 0（K⑥ §4）——Recorder 捕获 {kind=2, value=0}。源形=Booty Bay main
/// 原句同构（ForceEnumPlayers(force, boolexpr) 双 handle null）。
#[test]
fn null_argument_pushes_through_gate_and_marshals_zero() {
    let src = "\
type force extends handle
type boolexpr extends handle
function f takes nothing returns nothing
    local force g = null
    call ForceEnumPlayers(g, null)
endfunction
";
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "nullcall.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut bridge = Recorder::new(0.0);
    let log = bridge.calls.clone();
    let mut session = VmSession::with_bridge(&mut bridge);
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("预期 Ran：{other:?}"),
    };
    assert_eq!(ran.expect("vm err").code, EXIT_COMPLETED);
    let calls = log.borrow();
    assert_eq!(calls.len(), 1, "{calls:?}");
    let (name, args) = &calls[0];
    assert_eq!(name, "ForceEnumPlayers");
    assert_eq!(args.len(), 2);
    // 'H' 编组原值透传（K⑥ §4）：{kind=2 基型, 值 0}——ForceEnumPlayers null
    // filter 免疫数据面（e0245 契约）。
    assert_eq!(
        (args[0].kind, args[0].value),
        (slot_kind::HANDLE, 0),
        "null force=基型 2 值 0"
    );
    assert_eq!(
        (args[1].kind, args[1].value),
        (slot_kind::HANDLE, 0),
        "null boolexpr 同域"
    );
}

/// u2 比较域：`local handle h = null` + `h == null` → 0x1a default 臂值等
/// （型 2 不读型域值等——K⑥ §3/E-0251 定谳④）→ 真路径执行。
#[test]
fn null_compare_value_equality_true_path() {
    let src = "\
type handle2 extends handle
function f takes nothing returns integer
    local handle2 h = null
    if h == null then
        return 1
    endif
    return 2
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "nullcmp.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("预期 Ran：{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(1), "null==null 值等→真路径");
}

/// u3 重铸面：`local string s = null`→`set s = null`→0x11 写（引擎 committed
/// 2→声明型重铸=本侧 cell 声明型+读侧指令 b 域回装等价承载，K⑥ §3/注记）
/// →`s == null` 值等真。
#[test]
fn null_string_set_recast_reads_back_equal() {
    let src = "\
function f takes nothing returns integer
    local string s = null
    set s = null
    if s == null then
        return 1
    endif
    return 2
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "nullstr.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("预期 Ran：{other:?}"),
    };
    let exit = ran.expect("vm err");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(1), "set null→重铸声明型→值等真");
}

/// u4 负例（引擎同形采 (a)）：Set 矩阵拒绝——integer/real/boolean←null=编译
/// 错（引擎检查体 FUN_6f7ebc30 矩阵：integer←仅 4/real←{4,5}/boolean←仅 8；
/// 体行为码 0x28；文案张力 K⑥ §7① 已登记归 E-0211 归属窗）。code/string/
/// handle 族←null 合法（u1..u3 已断）。
#[test]
fn set_matrix_rejects_null_into_value_kinds() {
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let cases: [(&str, &str, &str); 4] = [
        ("", "local integer i = null", "integer-local"),
        ("", "local real r = null", "real-local"),
        ("", "local boolean b = null", "boolean-local"),
        (
            "globals\n    integer n_i\nendglobals\n",
            "set n_i = null",
            "integer-global",
        ),
    ];
    for (globals, decl, tyname) in cases {
        let src = format!(
            "{globals}function f takes nothing returns integer\n    {decl}\n    return 0\nendfunction\n"
        );
        let err = compile_unit(
            &[SourceFile {
                name: "nullneg.j",
                text: &src,
            }],
            &opts,
        )
        .err()
        .unwrap_or_else(|| panic!("{tyname}←null 应编译错"));
        let CompileError::Parse { what, .. } = &err else {
            panic!("{tyname}：应 Parse 错：{err:?}")
        };
        assert!(
            what.contains("Set 矩阵拒绝") && what.contains("0x28"),
            "{tyname}：错误应锚引擎矩阵：{what}"
        );
    }
}

/// 0x13 门负对照（守卫面）：真未初始化槽（提交域 0）压栈仍拒——引擎同形
/// （kind 0≠null 基型 2；「引擎 kind==0 拒」机械钥匙=提交域 0，K⑥ §5⑥）。
#[test]
fn uninitialized_slot_push_gate_still_rejects() {
    // 手写字流（不经编译器——制造旧 null 发射形 b=0 的运行面）：
    // 0x03{sym f} / 0x0c{a=0,b=0},0（kind 0 槽） / 0x13{a=0}（门：kind 0→码 6）
    // / 0x27 / 0x04。
    let mut words: Vec<u32> = Vec::new();
    let mut emit = |op: u32, a: u32, b: u32, c: u32, imm: u32| {
        words.push((op << 24) | (a << 16) | (b << 8) | c);
        words.push(imm);
    };
    emit(0x03, 0, 0, 0, 0); // FUNCDEF sym0
    emit(0x0c, 0, 0, 0, 0); // 字面量 kind=0 值 0（未初始化等价面）
    emit(0x13, 0, 0, 0, 0); // 压栈门
    emit(0x27, 0, 0, 0, 0); // return
    emit(0x04, 0, 0, 0, 0); // FUNCEND
    let loaded = load_stream(&words, &|k| {
        Some(match k {
            0 => "f".to_string(),
            _ => format!("s{k}"),
        })
    })
    .expect("装载遍");
    let asm = Assembled {
        loaded,
        words: &words,
        symbols: &["f".to_string()],
    };
    let program = asm.program();
    let mut session = VmSession::new();
    let outcome = run_named_in(&program, "f", false, BOOT_OP_LIMIT, &mut session);
    let ran = match outcome {
        boot::RunOutcome::Ran { result, .. } => result,
        other => panic!("预期 Ran：{other:?}"),
    };
    assert_eq!(
        ran.expect("vm err").code,
        EXIT_ERROR,
        "提交域 0（kind 0）压栈=引擎码 6（K⑥ §3/§5⑥ 机械钥匙=提交域非值）"
    );
}

// ===== 增补K⑥ real←integer 赋值矩阵：全局初值／局部初值／set 写入整数字面量转换 =====
// 证据：E-0211 增补K⑥（FUN_6f7ebc30 case 5|10 real←integer 插转换）＋
//       FUN_6f7e9510（NodeCast 发射 0x17）＋解释器 case 0x17→FUN_6f053b90（E-0250
//       softfloat::int_to_f32 / E-0328 M-I2R 截断式 i32→f32）。

#[test]
fn integer_expression_argument_to_real_uses_truncating_cast() {
    let src = "\
function probe takes nothing returns real
    local integer value = 16777219
    return identity(value) + identity(0.5)
endfunction
function identity takes real value returns real
    return value
endfunction
";
    let out = compile_unit(
        &[SourceFile {
            name: "call_cast.j",
            text: src,
        }],
        &CompileOptions::default(),
    )
    .unwrap();
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let exit = run_named_in(&program, "probe", false, BOOT_OP_LIMIT, &mut session);
    let boot::RunOutcome::Ran {
        result: Ok(exit), ..
    } = exit
    else {
        panic!("{exit:?}")
    };
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(16_777_218.0f32.to_bits() as i32));
}

/// 在指令流中定位写向指定符号的 `(0x0c, a, b, c, imm)` + `(0x11, a, 0, 0, sym)` 对，
/// 返回全部命中的 `(literal_kind, imm)`（按出现序）。
fn find_literal_writes_to_sym(out: &compiler::CompileOutput, name: &str) -> Vec<(u32, u32)> {
    let target = sym(out, name);
    let w = &out.words;
    let mut hits = Vec::new();
    let mut i = 0;
    while i + 3 < w.len() {
        let (op0, a0, b0, c0, imm0) = decode(w, i);
        let (op1, a1, _, _, imm1) = decode(w, i + 2);
        if op0 == 0x0c && c0 == 0 && op1 == 0x11 && a1 == a0 && imm1 == target {
            hits.push((b0, imm0));
        }
        i += 2;
    }
    hits
}

/// 三入口（全局初值／局部初值／set 写入含 real 数组与形参）的 120／1500／2000 转换，
/// 并以同值 integer 声明及原生 real 字面量（含 `-0.0`）作对照。
#[test]
fn real_assignment_int_literal_three_entries_emission_and_run() {
    let src = "\
globals
    constant real G_DELAY = 120
    real g_clear = 1500
    real g_mine = 2000
    real g_set_target = 0.0
    constant integer IG_DELAY = 120
    integer ig_clear = 1500
    constant real RG_NATIVE = 120.0
endglobals
function probe_real takes real p returns real
    local real l_delay = 120
    local real l_clear = 1500
    local real l_mine = 2000
    local real array ra
    local integer il_clear = 1500
    local integer array ia
    local real r_neg_zero = -0.0
    set g_set_target = 2000
    set l_delay = 1500
    set p = 120
    set ra[0] = 120
    set ra[1] = 1500
    set ra[2] = 2000
    set il_clear = 2000
    set ia[0] = 120
    return r_neg_zero
endfunction
function probe_real_entry takes nothing returns real
    return probe_real(120)
endfunction
function read_globals takes nothing returns real
    return G_DELAY + g_clear + g_mine + g_set_target
endfunction
function read_locals takes nothing returns real
    local real a = 120
    local real b = 1500
    local real c = 2000
    set a = 120
    return a + b + c
endfunction
function read_array takes nothing returns real
    local real array ra
    set ra[0] = 120
    set ra[1] = 1500
    set ra[2] = 2000
    return ra[0] + ra[1] + ra[2]
endfunction
function read_ints takes nothing returns integer
    local integer a = 120
    local integer b = 1500
    set a = 2000
    return IG_DELAY + ig_clear + a + b
endfunction
";
    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "real_int_three.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);

    // 1) 发射层：三个入口的 real 目标均发射 KIND_REAL(5) + IEEE/FUN_6f053b90 位型。
    assert_eq!(
        find_literal_writes_to_sym(&out, "G_DELAY"),
        vec![(5, 120.0f32.to_bits())],
        "全局常量 real=120 应转为 KIND_REAL 0x42f00000"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "g_clear"),
        vec![(5, 1500.0f32.to_bits())],
        "全局变量 real=1500 应转为 KIND_REAL 0x44bb8000"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "g_mine"),
        vec![(5, 2000.0f32.to_bits())],
        "全局变量 real=2000 应转为 KIND_REAL 0x44fa0000"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "g_set_target"),
        vec![(5, 0.0f32.to_bits()), (5, 2000.0f32.to_bits())],
        "set 全局 real=2000 应转为 KIND_REAL 0x44fa0000"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "l_delay"),
        vec![(5, 120.0f32.to_bits()), (5, 1500.0f32.to_bits())],
        "局部初值 real=120 与 set 局部 real=1500 均应为 KIND_REAL"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "l_clear"),
        vec![(5, 1500.0f32.to_bits())],
        "局部初值 real=1500 应为 KIND_REAL"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "l_mine"),
        vec![(5, 2000.0f32.to_bits())],
        "局部初值 real=2000 应为 KIND_REAL"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "p"),
        vec![(5, 120.0f32.to_bits())],
        "set real 形参=120 应为 KIND_REAL"
    );
    // 同值 integer 对照：保持 KIND_INTEGER(4) 与原整数位型。
    assert_eq!(
        find_literal_writes_to_sym(&out, "IG_DELAY"),
        vec![(4, 120)],
        "integer 常量 120 必须保持整数位型"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "ig_clear"),
        vec![(4, 1500)],
        "integer 全局 1500 必须保持整数位型"
    );
    assert_eq!(
        find_literal_writes_to_sym(&out, "il_clear"),
        vec![(4, 1500), (4, 2000)],
        "integer 局部初值与 set 必须保持整数位型"
    );
    // 原生 real 字面量保护。
    assert_eq!(
        find_literal_writes_to_sym(&out, "RG_NATIVE"),
        vec![(5, 120.0f32.to_bits())],
        "原生 real 120.0 保持 KIND_REAL"
    );

    // 2) 运行期验证：VM 执行读回精确浮点位型与整数对照。
    let asm = assemble(&out);
    let program = asm.program();
    let mut session = VmSession::new();
    let init = run_named_in(&program, INIT_FUNC_NAME, false, BOOT_OP_LIMIT, &mut session);
    assert!(
        matches!(init, boot::RunOutcome::Ran { result: Ok(ref e), .. } if e.code == EXIT_COMPLETED)
    );

    let run_f = |name: &str, sess: &mut VmSession<'_>| -> i32 {
        let outcome = run_named_in(&program, name, false, BOOT_OP_LIMIT, sess);
        let boot::RunOutcome::Ran { result, .. } = outcome else {
            panic!("{name}: 预期 Ran：{outcome:?}");
        };
        let exit = result.expect("vm err");
        assert_eq!(exit.code, EXIT_COMPLETED, "{name} 应完成");
        exit.return_value.expect("有返回值")
    };
    // probe_real_entry→probe_real(120) 既验证 -0.0 原生 real 符号位保留，
    // 又经调用链执行 real 形参 `set p = 120` 与 `set g_set_target = 2000`。
    let neg_zero_bits = run_f("probe_real_entry", &mut session) as u32;
    assert_eq!(
        neg_zero_bits,
        (-0.0f32).to_bits(),
        "原生 real -0.0 必须保留符号位 0x80000000"
    );
    assert_eq!(
        run_f("read_globals", &mut session) as u32,
        (120.0f32 + 1500.0 + 2000.0 + 2000.0).to_bits(),
        "全局 real 120+1500+2000+2000 浮点加法结果"
    );
    assert_eq!(
        run_f("read_locals", &mut session) as u32,
        (120.0f32 + 1500.0 + 2000.0).to_bits(),
        "局部 real 120+1500+2000 浮点加法结果"
    );
    assert_eq!(
        run_f("read_array", &mut session) as u32,
        (120.0f32 + 1500.0 + 2000.0).to_bits(),
        "real 数组元素 set 120+1500+2000 浮点加法结果"
    );
    assert_eq!(
        run_f("read_ints", &mut session),
        120 + 1500 + 2000 + 1500,
        "同值 integer 对照保持整数加法"
    );
}

/// 负字面量、括号、各进制整数字面量与 FUN_6f053b90（E-0250/E-0328 截断式 i32→f32）
/// 精度边界，及二元复合表达式／null 矩阵保护。
#[test]
fn real_assignment_int_literal_negative_and_precision_boundaries() {
    // (源文本, 语义对应的 i32 值, 引擎 FUN_6f053b90 预期位型)
    let samples: &[(&str, i32, u32)] = &[
        ("0", 0, 0x0000_0000),                 // M-I2R1
        ("-0", 0, 0x0000_0000),                // 整数 -0 == 0 → FUN_6f053b90(0) = +0.0（非 -0.0）
        ("-120", -120, 0xc2f0_0000),           // 负 120
        ("-123456", -123456, 0xc7f1_2000),     // E-0328 M-I2R2 真字节锚
        ("--120", 120, 0x42f0_0000),           // 双重取负
        ("(120)", 120, 0x42f0_0000),           // 括号分组
        ("(-120)", -120, 0xc2f0_0000),         // 括号内负字面量
        ("-(120)", -120, 0xc2f0_0000),         // 括号外负号
        ("0x10", 16, 0x4180_0000),             // 0x 十六进制
        ("$20", 32, 0x4200_0000),              // $ 十六进制
        ("010", 8, 0x4100_0000),               // 八进制
        ("'A'", 65, 0x4282_0000),              // 字符字面量
        ("16777216", 16_777_216, 0x4b80_0000), // 2^24 精确上界
        ("16777217", 16_777_217, 0x4b80_0000), // 2^24+1 向零截断
        ("16777219", 16_777_219, 0x4b80_0001), // 2^24+3 向零截断（区别于 IEEE 偶舍 0x4b80_0002）
        ("-16777219", -16_777_219, 0xcb80_0001),
        ("2147483647", i32::MAX, 0x4eff_ffff), // i32::MAX 截断（区别于 IEEE 0x4f00_0000）
        ("-2147483647", -i32::MAX, 0xceff_ffff),
        ("-2147483648", i32::MIN, 0xcf00_0000), // i32::MIN = -2^31
    ];

    let mut src = String::from("globals\n");
    for (idx, (lit, _, _)) in samples.iter().enumerate() {
        src.push_str(&format!("    real g_{idx} = {lit}\n"));
    }
    src.push_str("endglobals\nfunction check_all takes nothing returns integer\n");
    for (idx, (lit, _, _)) in samples.iter().enumerate() {
        src.push_str(&format!("    local real l_{idx} = {lit}\n"));
        src.push_str(&format!("    set l_{idx} = {lit}\n"));
    }
    // 保护复合二元表达式：以整数字面量起头的 `1 + 2` 不得把左操作数单独改成 KIND_REAL。
    src.push_str("    local real bin_guard = 1 + 2\n");
    src.push_str("    return 0\nendfunction\n");

    let opts = CompileOptions {
        is_native: &|_| false,
    };
    let out = compile_unit(
        &[SourceFile {
            name: "real_bounds.j",
            text: &src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);

    for (idx, (lit, val, expect_bits)) in samples.iter().enumerate() {
        // 与库内 E-0250/E-0328 同源软浮点模型交叉核对。
        assert_eq!(
            war3::world_runtime::softfloat::int_to_f32(*val).to_bits(),
            *expect_bits,
            "样本 {lit} 应与 softfloat::int_to_f32 逐位一致"
        );
        assert_eq!(
            find_literal_writes_to_sym(&out, &format!("g_{idx}")),
            vec![(5, *expect_bits)],
            "全局 real = {lit} 位型不符"
        );
        assert_eq!(
            find_literal_writes_to_sym(&out, &format!("l_{idx}")),
            vec![(5, *expect_bits), (5, *expect_bits)],
            "局部初值／set real = {lit} 位型不符"
        );
    }

    // 复合表达式 `local real bin_guard = 1 + 2` 保护：不得把 `1` 错转成 KIND_REAL。
    // 在 check_all 尾 `bin_guard` 之前找到两条相邻字面量 1 和 2，均应为 KIND_INTEGER(4)。
    let bg_sym = sym(&out, "bin_guard");
    let w = &out.words;
    let write_pos = (0..w.len())
        .step_by(2)
        .find(|&i| {
            let (op, _, _, _, imm) = decode(w, i);
            op == 0x11 && imm == bg_sym
        })
        .expect("bin_guard 应有 0x11 写");
    // bin_guard 写入前发射序：0x0c(1,b=4) → 0x13 → 0x0c(2,b=4) → 0x14 → 0x20 → 0x11
    let (op_lhs, _, b_lhs, _, imm_lhs) = decode(w, write_pos - 10);
    let (op_rhs, _, b_rhs, _, imm_rhs) = decode(w, write_pos - 6);
    assert_eq!(
        (op_lhs, b_lhs, imm_lhs),
        (0x0c, 4, 1),
        "1+2 左操作数须保 KIND_INTEGER"
    );
    assert_eq!(
        (op_rhs, b_rhs, imm_rhs),
        (0x0c, 4, 2),
        "1+2 右操作数须保 KIND_INTEGER"
    );

    // 既有 null 矩阵保护：set real = null 仍编译错 0x28。
    let null_set_src = "\
function f takes nothing returns nothing
    local real r = 0
    set r = null
endfunction
";
    let err = compile_unit(
        &[SourceFile {
            name: "real_null_set.j",
            text: null_set_src,
        }],
        &opts,
    )
    .err()
    .expect("set real = null 应编译错");
    let CompileError::Parse { what, .. } = err else {
        panic!("应 Parse 错：{err:?}");
    };
    assert!(
        what.contains("Set 矩阵拒绝") && what.contains("0x28"),
        "{what}"
    );
}

/// 有效覆盖份语料（E-0130：地图档链首 + War3Patch > War3xLocal > War3x > war3）验证：
/// 1. Booty Bay 与 Lost Temple 两张原版近战图编译 `<init>` 的三条目标常量
///    （`bj_STOCK_RESTOCK_INITIAL_DELAY`=120、`bj_MELEE_CLEAR_UNITS_RADIUS`=1500、
///    `bj_MELEE_MINE_SEARCH_RADIUS`=2000）及同源其余非零整→实全局常量均为 KIND_REAL；
/// 2. 跑至 `boot:main` 结束采集 `Family1Armed.due` 与 `GroupEnumCollected.radius`，
///    确认无小整数位型且精确命中 120.0f / 1500.0f / 2000.0f。
#[test]
fn corpus_effective_melee_real_constants_and_events() {
    use std::num::NonZeroUsize;
    use war3::game_session::{self, LoadPolicy, StartOutcome};
    use war3::script_runtime::tick_exec::TriggerJournalOp;
    use war3::world_entry::WorldEntryChain;

    let root = Path::new(CORPUS);
    if !root.join("War3Patch.mpq").is_file() || !root.join("war3.mpq").is_file() {
        eprintln!("SKIP_ENV 缺 War3Patch.mpq / war3.mpq");
        return;
    }

    struct EffectiveStore {
        map: RefCell<MapArchive>,
        game: Vec<RefCell<Archive>>,
        crypt: CryptTable,
    }
    impl EffectiveStore {
        fn open(root: &Path, map_path: &Path) -> Self {
            let mut game = Vec::new();
            for (name, _, _) in war3::loader::installroot::ARCHIVE_OPEN_TABLE.iter() {
                let arch = Archive::open(&root.join(name)).expect("安装根 MPQ 开档");
                game.push(RefCell::new(arch));
            }
            game.reverse();
            EffectiveStore {
                map: RefCell::new(MapArchive::open(map_path).expect("HM3W 开档")),
                game,
                crypt: CryptTable::new(),
            }
        }
    }
    impl FileStore for EffectiveStore {
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            if let Ok(b) = self.map.borrow_mut().read(name.as_bytes()) {
                return Some(b);
            }
            let nb = name.as_bytes();
            for a in &self.game {
                if let Ok(b) = a.borrow_mut().read_file(&self.crypt, nb) {
                    return Some(b);
                }
            }
            None
        }
    }

    struct MinHost;
    impl war3::worldstart::WorldStartHost for MinHost {
        fn world_init(&mut self) -> bool {
            true
        }
        fn gate_flag(&mut self) -> bool {
            true
        }
        fn session_switch_reset(&mut self) -> bool {
            true
        }
        fn gate_0x104(&mut self) -> bool {
            true
        }
        fn mapset_ready(&mut self) -> bool {
            true
        }
        fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
            true
        }
        fn rate_idx_param(&mut self) -> u32 {
            0
        }
        fn probe_0210a0(&mut self) -> bool {
            true
        }
        fn cgameui_present(&mut self) -> bool {
            true
        }
        fn in_game_mode(&mut self) -> bool {
            true
        }
        fn gfx_adapter_ok(&mut self) -> bool {
            true
        }
        fn has_pending_result(&mut self) -> bool {
            false
        }
    }

    let maps = [
        ("booty", "war3.mpq", "(2)BootyBay.w3m"),
        ("lt", "War3x.mpq", "(4)LostTemple.w3m"),
    ];
    let crypt = CryptTable::new();

    let mut failures: Vec<String> = Vec::new();
    for (tag, arch_name, inner) in maps {
        let mut arch = Archive::open(&root.join(arch_name)).expect("开地图所在 MPQ");
        let w3m = arch.read_file(&crypt, inner.as_bytes()).expect("提取地图");
        let tmp = temp_subdir().join(format!("e0211_real_lit_{tag}_{}.w3m", std::process::id()));
        std::fs::write(&tmp, &w3m).expect("写临时地图");

        let store = EffectiveStore::open(root, &tmp);
        let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元装载");
        // E-0130 有效覆盖份（War3Patch.mpq 胜者）字节长钉值。
        assert_eq!(
            unit.common_j.len(),
            166_690,
            "{tag} common.j 应为 War3Patch 生效份"
        );
        assert_eq!(
            unit.blizzard_j.len(),
            451_847,
            "{tag} blizzard.j 应为 War3Patch 生效份"
        );

        let out = compile_corpus(&unit);
        let expected_consts: &[(&str, f32)] = &[
            ("bj_STOCK_RESTOCK_INITIAL_DELAY", 120.0),
            ("bj_MELEE_CLEAR_UNITS_RADIUS", 1500.0),
            ("bj_MELEE_MINE_SEARCH_RADIUS", 2000.0),
            ("bj_STOCK_RESTOCK_INTERVAL", 30.0),
            ("bj_SMARTPAN_TRESHOLD_PAN", 500.0),
            ("bj_SMARTPAN_TRESHOLD_SNAP", 3500.0),
        ];
        let mut const_records = Vec::new();
        for &(cname, fval) in expected_consts {
            let hits = find_literal_writes_to_sym(&out, cname);
            eprintln!(
                "[{tag}] const {cname}: hits={:?} (expect kind=5 bits=0x{:08x})",
                hits.iter()
                    .map(|(k, b)| format!("(kind={k}, imm=0x{b:08x}, f32={})", f32::from_bits(*b)))
                    .collect::<Vec<_>>(),
                fval.to_bits()
            );
            const_records.push((cname, fval, hits));
        }

        // 运行至 boot:main 结束，观测 Family1Armed.due 与 GroupEnumCollected.radius。
        let session = match game_session::LoadSession::new(&tmp, LoadPolicy::default()).run() {
            StartOutcome::Started(s) => s,
            other => panic!("{tag} LoadSession 失败：{other:?}"),
        };
        let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        chain
            .install_script_lane(out.words, out.symbol_names)
            .expect("车道装载");
        let init_out = chain.script_run_named(INIT_FUNC_NAME, false);
        assert!(matches!(
            init_out,
            Some(boot::RunOutcome::Ran { result: Ok(ref e), .. }) if e.code == EXIT_COMPLETED
        ));
        let cfg_out = chain.script_boot_config();
        assert!(matches!(
            cfg_out,
            Some(boot::RunOutcome::Ran { result: Ok(ref e), .. }) if e.code == EXIT_COMPLETED
        ));
        {
            let exec = chain.script_exec_mut().expect("车道在场");
            let host = exec.core.map_host_mut();
            host.slot_states.insert(0, 1);
            host.slot_states.insert(1, 1);
            host.races.insert(0, 1);
            host.races.insert(1, 2);
            host.version = Some(1);
        }
        chain.register_tick_handlers();
        let mut host = MinHost;
        chain
            .begin_world(&mut host, true, 0, 0)
            .expect("begin_world");
        let main_out = chain.script_run_named("main", false);
        assert!(matches!(
            main_out,
            Some(boot::RunOutcome::Ran { result: Ok(ref e), .. }) if e.code == EXIT_COMPLETED
        ));

        let journal = chain
            .script_exec_mut()
            .expect("车道")
            .core
            .trigger_journal();
        let armed_dues: Vec<(u32, f32, u32)> = journal
            .iter()
            .filter_map(|e| match e.op {
                TriggerJournalOp::Family1Armed { node_seq, due, .. } => {
                    Some((node_seq, due, due.to_bits()))
                }
                _ => None,
            })
            .collect();
        let enum_radii: Vec<(i32, f32, u32, i32)> = journal
            .iter()
            .filter_map(|e| match e.op {
                TriggerJournalOp::GroupEnumCollected {
                    group,
                    radius,
                    count,
                } => Some((group, radius, radius.to_bits(), count)),
                _ => None,
            })
            .collect();
        eprintln!("[{tag}] Family1Armed.due = {armed_dues:?}");
        eprintln!("[{tag}] GroupEnumCollected = {enum_radii:?}");

        for (cname, fval, hits) in const_records {
            if hits != vec![(5, fval.to_bits())] {
                failures.push(format!(
                    "{tag} {cname} 产物应为 [(5, 0x{:08x})]，实得 {hits:?}",
                    fval.to_bits()
                ));
            }
        }
        if !armed_dues
            .iter()
            .any(|&(_, d, b)| b == 120.0f32.to_bits() && d == 120.0)
        {
            failures.push(format!(
                "{tag} Family1Armed.due 应含 120.0f（0x42f00000），实得 {armed_dues:?}"
            ));
        }
        if !enum_radii
            .iter()
            .any(|&(_, r, b, _)| b == 1500.0f32.to_bits() && r == 1500.0)
        {
            failures.push(format!(
                "{tag} GroupEnumCollected.radius 应含 1500.0f（0x44bb8000），实得 {enum_radii:?}"
            ));
        }
        if !enum_radii
            .iter()
            .any(|&(_, r, b, _)| b == 2000.0f32.to_bits() && r == 2000.0)
        {
            failures.push(format!(
                "{tag} GroupEnumCollected.radius 应含 2000.0f（0x44fa0000），实得 {enum_radii:?}"
            ));
        }
        for &(_, d, b) in &armed_dues {
            if d != 0.0 && d.abs() < 1e-4 {
                failures.push(format!(
                    "{tag} Family1Armed.due 残留小整数位型：due={d} bits=0x{b:08x}"
                ));
            }
        }
        for &(_, r, b, _) in &enum_radii {
            if r != 0.0 && r.abs() < 1e-4 {
                failures.push(format!(
                    "{tag} GroupEnumCollected.radius 残留小整数位型：radius={r} bits=0x{b:08x}"
                ));
            }
        }

        let _ = std::fs::remove_file(&tmp);
    }
    assert!(
        failures.is_empty(),
        "有效覆盖份语料检查失败：\n{}",
        failures.join("\n")
    );
}

// ===== 8) 真实语料链（DotA v6.83d 保护图：scripts\war3map.j 回落＋constant function） =====

/// DotA 语料身份门（容器哈希登记集与 `tests/mapload_e0212.rs` 同源：取证
/// f7bbaad8…／重打包 326d7ea8… 双身份，嵌套内容逐字节全同）。
const DOTA_SHA256: [&str; 2] = [
    "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c",
    "326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495",
];

/// DotA 第三脚本字节长（`scripts\war3map.j`；E-0212 消费注记·scripts\ 回落）。
const DOTA_SCRIPT_BYTES: usize = 3_169_637;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 生效覆盖序 store（地图档链首＋War3Patch.mpq 生效份——E-0044/E-0130；
/// `boot::load_with_scripts_fallback` 的 `scripts\` 回落在两档间同一序）。
struct DotaStore {
    patch: RefCell<Archive>,
    crypt: CryptTable,
    map: RefCell<MapArchive>,
}

impl FileStore for DotaStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        self.patch
            .borrow_mut()
            .read_file(&self.crypt, name.as_bytes())
            .ok()
    }
}

/// DotA v6.83d 三文件单元（2026-12-11）：顶名 `war3map.j` hash 零命中、
/// `scripts\war3map.j` 在档（UTF-8/CRLF）——经 `boot::load_with_scripts_fallback`
/// 的 `scripts\` 回落装载（引擎第三脚本读面 FUN_6f1f0910 同序）。此前两处停点
/// 已闭：①单函数数千条数组赋值泄漏弹回寄存器→`Parser::alloc` 游标环挂死；
/// ②`constant function` 顶层 Parse 拒。钉值＝本语料确定性锚（身份 f7bbaad8…）。
#[test]
fn corpus_dota_scripts_fallback_unit_compiles() {
    let path = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    if !path.is_file() {
        eprintln!("SKIP_ENV 缺基准语料 DotA v6.83d.w3x：{}", path.display());
        return;
    }
    let blob = std::fs::read(&path).expect("读 DotA 语料");
    let got = hex(&common::sha256(&blob));
    assert!(
        DOTA_SHA256.contains(&got.as_str()),
        "DotA 语料身份漂移：{got}（新身份须先登记，tests/mapload_e0212.rs 同集）"
    );
    let tmp = temp_subdir().join("e0211k_dota_unit.w3x");
    std::fs::write(&tmp, &blob).expect("临时盘写地图");
    let map = MapArchive::open(&tmp).expect("DotA HM3W 开档");
    let _ = std::fs::remove_file(&tmp);
    assert!(
        !map.contains(b"war3map.j"),
        "顶名 war3map.j 不在 hash 表（E-0212 在档性矩阵 ○）"
    );
    assert!(
        map.contains(b"scripts\\war3map.j"),
        "scripts\\war3map.j 在 hash 表（E-0212 消费注记·scripts\\ 回落）"
    );
    let patch = Archive::open(&Path::new(CORPUS).join("War3Patch.mpq")).expect("War3Patch.mpq");
    let store = DotaStore {
        patch: RefCell::new(patch),
        crypt: CryptTable::new(),
        map: RefCell::new(map),
    };
    let unit =
        boot::load_script_unit(&store, "war3map.j").expect("DotA 三文件单元（scripts\\ 回落）");
    assert_eq!(unit.third_name, "war3map.j");
    assert_eq!(
        unit.third.len(),
        DOTA_SCRIPT_BYTES,
        "scripts\\war3map.j 字节长"
    );
    assert_eq!(
        unit.common_j.len(),
        166_690,
        "common.j 生效源=War3Patch（E-0130 胜者）"
    );
    assert_eq!(
        unit.blizzard_j.len(),
        451_847,
        "blizzard.j 生效源=War3Patch（E-0130 胜者）"
    );

    let out = compile_corpus(&unit);
    let names: Vec<&str> = out.functions.iter().map(|f| f.name.as_str()).collect();
    for must in ["main", "config", "InvisibilityUnitId"] {
        assert!(
            names.contains(&must),
            "函数表缺 {must}（constant function 首见第 29645 行）"
        );
    }
    // 编译面钉值含 E-0211 K⑥ 实参转换（语料身份 f7bbaad8…）。
    assert_eq!(out.words.len(), 1_292_662, "指令字数");
    assert_eq!(out.functions.len(), 5_666, "函数数（含 <init>）");
    assert_eq!(out.unsupported.len(), 1_002, "界外记录数");
    assert_eq!(out.native_decls, 1_160, "native 声明数");
    assert_eq!(out.type_decls, 91, "type 声明数");
}
