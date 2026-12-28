//! E-0211 增补J3 消费测试：指令流契约/装载遍/最小解释器/启动契约
//! （证据=`evidence/summaries/e0211j-execchain.txt`；臂级锚随断言注记）。

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::jass::stream::{
    load_stream, Instr, LoadedStream, StreamLoadError, INIT_FUNC_NAME, OP_END, OP_FUNCDEF,
    RECORD_END, RECORD_PARAM, RECORD_SKIP,
};
use war3::jass::{slot_kind, EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_FUNC_NOT_FOUND, EXIT_OP_LIMIT};
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::boot::{
    self, resolve_script_name, run_named, CompiledProgram, FileStore, RunOutcome,
    ScriptNameResolution, UnitLoadError, BOOT_OP_LIMIT,
};
use war3::script_runtime::stream_vm::{StreamVm, VmError};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ===== 流构造小工具（发射序=FUN_6f7e97c0/96b0 实证形态） =====

/// 一条双字指令：word0=op<<24|a<<16|b<<8|c，word1=立即数。
fn ins(op: u8, a: u8, b: u8, c: u8, imm: u32) -> [u32; 2] {
    [
        ((op as u32) << 24) | ((a as u32) << 16) | ((b as u32) << 8) | c as u32,
        imm,
    ]
}

/// 函数定义：{03,id} {记录对}* {04,0} 体… {27,0}。
fn funcdef(sym: u32, records: &[(u8, u32)], body: &[[u32; 2]]) -> Vec<u32> {
    let mut v = ins(OP_FUNCDEF, 0, 0, 0, sym).to_vec();
    for &(tag, val) in records {
        v.extend(ins(tag, 0, 0, 0, val));
    }
    v.extend(ins(RECORD_END, 0, 0, 0, 0));
    for i in body {
        v.extend(i);
    }
    v.extend(ins(0x27, 0, 0, 0, 0));
    v
}

fn with_end(mut words: Vec<u32>) -> Vec<u32> {
    words.extend(ins(OP_END, 0, 0, 0, 0));
    words
}

fn resolver<'a>(map: &'a BTreeMap<u32, &'a str>) -> impl Fn(u32) -> Option<String> + 'a {
    move |k: u32| map.get(&k).map(|s| s.to_string())
}

/// 单函数流：装载→预置槽→自入口运行。
fn run_single(
    words: &[u32],
    seed: &[(u8, u8, i32)],
    op_limit: u32,
) -> (
    Result<war3::script_runtime::stream_vm::VmExit, VmError>,
    Vec<(u8, i32)>,
) {
    let loaded = load_stream(words, &|_| None).expect("装载遍失败");
    let mut vm = StreamVm::new(words, &loaded, loaded.funcs[0].entry_word);
    for &(r, k, v) in seed {
        vm.set_slot(r, k, v);
    }
    let res = vm.run(op_limit);
    let dump = (0u8..8)
        .map(|r| (vm.slot(r).kind, vm.slot(r).value))
        .collect();
    (res, dump)
}

// ===== 1) 指令字格式与装载遍 =====

#[test]
fn instr_word_format() {
    // 解释器取指序（word0 先/word1 后；op=word0>>0x18，三字节操作数）。
    let i = Instr::decode(0x0d12_3456, 0xcafe);
    assert_eq!(
        (i.op, i.a, i.b, i.c, i.imm),
        (0x0d, 0x12, 0x34, 0x56, 0xcafe)
    );
}

#[test]
fn loader_registers_funcs_and_init() {
    // FUN_6f7edff0 转录面：0x03 登记（word1=符号引用）、名=="<init>" 特判
    // 入专用链、记录对扫至 tag 0x04、0x28 参数槽记录后 pc 入跳转表、
    // 0x0c 跳过、0x01 终止。
    let mut words = funcdef(
        7,
        &[(RECORD_SKIP, 0), (RECORD_PARAM, 3)],
        &[ins(0x20, 0, 1, 2, 0)],
    );
    let second_at = words.len();
    words.extend(funcdef(9, &[(RECORD_PARAM, 5)], &[]));
    let words = with_end(words);

    let names = BTreeMap::from([(7u32, "config"), (9u32, INIT_FUNC_NAME)]);
    let loaded = load_stream(&words, &resolver(&names)).unwrap();
    assert_eq!(loaded.end_word, Some(words.len() - 2));
    assert_eq!(loaded.funcs.len(), 2);
    let f0 = &loaded.funcs[0];
    assert_eq!(f0.symbol, 7);
    assert_eq!(f0.name.as_deref(), Some("config"));
    assert!(!f0.is_init);
    // 体入口=0x03 头两字之后（FUN_6f7ec2d0 第二参同位=声明域首字）。
    assert_eq!(f0.entry_word, 2);
    // 参数记录（槽 3）→记录后 pc：头 2 字+0x0c 对 2 字+0x28 对 2 字=6。
    assert_eq!(f0.params, vec![(3, 6)]);
    assert_eq!(loaded.jump_table[3], Some(6));
    // 第二函数：头 2 字+0x28 对 2 字。
    assert_eq!(loaded.funcs[1].entry_word, second_at + 2);
    assert_eq!(loaded.jump_table[5], Some(second_at + 4));
    // <init> 专用链（依出现序；FUN_6f7ec2d0 特判 InitFuncAddr）。
    assert_eq!(loaded.init_funcs, vec![1]);
    assert!(loaded.funcs[1].is_init);
    // 符号解析失败如实承载 None。
    let loaded2 = load_stream(&words, &|_| None).unwrap();
    assert_eq!(loaded2.funcs[0].name, None);
    assert!(loaded2.init_funcs.is_empty());
}

#[test]
fn loader_unterminated_funcdef() {
    // 0x03 后记录表无 0x04 终止=流截断（产品结构化失败）。
    let mut words = ins(OP_FUNCDEF, 0, 0, 0, 7).to_vec();
    words.extend(ins(RECORD_PARAM, 0, 0, 0, 3));
    assert_eq!(
        load_stream(&words, &|_| None),
        Err(StreamLoadError::UnterminatedFuncDef { symbol: 7 })
    );
}

// ===== 2) 解释器臂级向量（FUN_6f7f1a20 转录） =====

#[test]
fn vm_literal_load() {
    // 0x0c 字面量装槽：slot[a] = {型=b, 值=word1}；串型（6）走 intern 助手
    // （FUN_6f7f1540 体未取→显式未实现）。
    let words = with_end(funcdef(1, &[], &[ins(0x0c, 0, slot_kind::INTEGER, 0, 7)]));
    let (res, _) = run_single(&words, &[], BOOT_OP_LIMIT);
    assert_eq!(res.unwrap().return_value, Some(7));
    // real 位型承载。
    let words = with_end(funcdef(
        1,
        &[],
        &[ins(0x0c, 0, slot_kind::REAL, 0, 2.5f32.to_bits())],
    ));
    let (res, dump) = run_single(&words, &[], BOOT_OP_LIMIT);
    res.unwrap();
    assert_eq!(dump[0].0, slot_kind::REAL);
    assert_eq!(f32::from_bits(dump[0].1 as u32), 2.5f32);
    // 串字面量：symref 直载（增补K——发射侧 NodeString FUN_6f7e9fe0 定谳
    // imm=intern symref；引擎运行期 intern 臂 FUN_6f7f1540 体未取，产品
    // 承载面=symref id）。
    let words = with_end(funcdef(1, &[], &[ins(0x0c, 0, slot_kind::STRING, 0, 5)]));
    let (res, dump) = run_single(&words, &[], BOOT_OP_LIMIT);
    match res {
        Ok(exit) => {
            assert_eq!(exit.code, EXIT_COMPLETED);
            assert_eq!(dump[0], (slot_kind::STRING, 5));
        }
        other => panic!("期望串字面量 symref 直载，得 {other:?}"),
    }
}

#[test]
fn vm_mul_copy_return() {
    // 三地址形 a = b op c：0x22 乘（s0 = s5*s6）→0x27 返回（返回值=帧槽 0
    // 值=inst+0x70）；声明域终止字 0x04=解释器空操作（计入派发）。
    let words = with_end(funcdef(1, &[], &[ins(0x22, 0, 5, 6, 0)]));
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::INTEGER, 4), (6, slot_kind::INTEGER, 2)],
        BOOT_OP_LIMIT,
    );
    let exit = res.unwrap();
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(8));
    assert_eq!(exit.dispatched, 3); // 04+乘+返回
                                    // 0x0d 槽拷贝：slots[a] = slots[b]。
    let words = with_end(funcdef(
        1,
        &[],
        &[ins(0x0d, 0, 5, 6, 0), ins(0x21, 0, 0, 6, 0)],
    ));
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::INTEGER, 30), (6, slot_kind::INTEGER, 4)],
        BOOT_OP_LIMIT,
    );
    let exit = res.unwrap();
    assert_eq!(exit.return_value, Some(26)); // (30→s0)-4
}

#[test]
fn vm_add_sub_wrapping() {
    // 0x20 加：32 位回绕（臂=整加直算）。
    let words = with_end(funcdef(1, &[], &[ins(0x20, 0, 5, 6, 0)]));
    let (res, _) = run_single(
        &words,
        &[
            (5, slot_kind::INTEGER, 3),
            (6, slot_kind::INTEGER, i32::MAX),
        ],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(i32::MAX.wrapping_add(3)));
    // 0x21 减：s0 = s5 - s6（按 kind[c] 分派，结果型=kind[b]）。
    let words = with_end(funcdef(1, &[], &[ins(0x21, 0, 5, 6, 0)]));
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::INTEGER, 10), (6, slot_kind::INTEGER, 4)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(6));
}

#[test]
fn vm_div_and_mod_paths() {
    let div = |c: i32| {
        let words = with_end(funcdef(1, &[], &[ins(0x23, 0, 5, 6, 0)]));
        run_single(
            &words,
            &[(5, slot_kind::INTEGER, 7), (6, slot_kind::INTEGER, c)],
            BOOT_OP_LIMIT,
        )
        .0
    };
    assert_eq!(div(2).unwrap().return_value, Some(3));
    // 整除数 0→引擎返回码 7（0x23 臂）。
    let z = div(0).unwrap();
    assert_eq!(z.code, EXIT_DIV_BY_ZERO);
    assert_eq!(z.return_value, None);
    // 0x24 模：模数 0→值 0（与 0x23 不对称——臂如实）。
    let words = with_end(funcdef(1, &[], &[ins(0x24, 0, 5, 6, 0)]));
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::INTEGER, 7), (6, slot_kind::INTEGER, 0)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(0));
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::INTEGER, 7), (6, slot_kind::INTEGER, 4)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(3));
    // real 除（增补N 表转录后闭合）：除数==0.0f（DAT_6fbb81d4）→7（判定
    // 先行）；非零=b×引擎近似倒数（FUN_6f052af0/6f053ff0 表法——非 IEEE
    // 除的舍入差按位保留）。1.0/2.0→0x3f000000。
    let words = with_end(funcdef(1, &[], &[ins(0x23, 0, 5, 6, 0)]));
    let one = 1.0f32.to_bits() as i32;
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::REAL, one), (6, slot_kind::REAL, 0)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().code, EXIT_DIV_BY_ZERO);
    let (res, _) = run_single(
        &words,
        &[
            (5, slot_kind::REAL, one),
            (6, slot_kind::REAL, 2.0f32.to_bits() as i32),
        ],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(0x3f00_0000));
    // 位同（含相等）→恰 1.0f（FUN_6f052af0 快路径）。
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::REAL, one), (6, slot_kind::REAL, one)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(0x3f80_0000));
}

#[test]
fn vm_compare_and_bool_family() {
    let check = |op: u8, kb: u8, vb: i32, vc: i32, want: bool| {
        let words = with_end(funcdef(1, &[], &[ins(op, 6, 5, 6, 0)]));
        let (res, dump) = run_single(
            &words,
            &[(5, kb, vb), (6, slot_kind::INTEGER, vc)],
            BOOT_OP_LIMIT,
        );
        res.unwrap();
        assert_eq!(dump[6].0, slot_kind::BOOLEAN, "op={op:#x}");
        assert_eq!(dump[6].1, i32::from(want), "op={op:#x}");
    };
    // 0x1a/0x1b ==/!=（bool 臂=非零等价：2 与 5 同为真；int 臂=整值比）。
    check(0x1a, slot_kind::BOOLEAN, 2, 5, true);
    check(0x1b, slot_kind::BOOLEAN, 2, 0, true);
    check(0x1a, slot_kind::INTEGER, 3, 3, true);
    check(0x1a, slot_kind::INTEGER, 2, 5, false);
    check(0x1b, slot_kind::INTEGER, 3, 4, true);
    // 其余型（handle 域 2/code 3）=整值直比（臂默认支）。
    check(0x1a, slot_kind::HANDLE, 0x1234, 0x1234, true);
    check(0x1b, slot_kind::HANDLE, 7, 7, false);
    // 0x1c..0x1f 整比（操作数取向逐臂转录）。
    check(0x1c, slot_kind::INTEGER, 3, 4, true); // b<=c
    check(0x1d, slot_kind::INTEGER, 3, 4, false); // c<=b
    check(0x1e, slot_kind::INTEGER, 3, 4, true); // b<c
    check(0x1f, slot_kind::INTEGER, 3, 4, false); // c<b
                                                  // real 直比（位型承载；四臂无助手）。
    let (a, b) = (1.5f32.to_bits() as i32, 2.5f32.to_bits() as i32);
    check(0x1e, slot_kind::REAL, a, b, true);
    check(0x1f, slot_kind::REAL, a, b, false);
    check(0x1c, slot_kind::REAL, a, a, true);
    // 0x18 and / 0x19 or（双非零/双零判定）。
    check(0x18, slot_kind::INTEGER, 1, 1, true);
    check(0x18, slot_kind::INTEGER, 1, 0, false);
    check(0x19, slot_kind::INTEGER, 0, 1, true);
    check(0x19, slot_kind::INTEGER, 0, 0, false);

    // 0x25 取负（int=负；real=符号位异或 0x80000000）。
    let words = with_end(funcdef(1, &[], &[ins(0x25, 6, 0, 0, 0)]));
    let (_, dump) = run_single(&words, &[(6, slot_kind::INTEGER, 5)], BOOT_OP_LIMIT);
    assert_eq!(dump[6].1, -5);
    let (_, dump) = run_single(
        &words,
        &[(6, slot_kind::REAL, 1.5f32.to_bits() as i32)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(f32::from_bits(dump[6].1 as u32), -1.5f32);
    // 0x26 逻辑非（值<1→1）。
    let words = with_end(funcdef(1, &[], &[ins(0x26, 6, 0, 0, 0)]));
    let (_, dump) = run_single(&words, &[(6, slot_kind::INTEGER, 0)], BOOT_OP_LIMIT);
    assert_eq!(dump[6].1, 1);
    let (_, dump) = run_single(&words, &[(6, slot_kind::INTEGER, 3)], BOOT_OP_LIMIT);
    assert_eq!(dump[6].1, 0);
    // real 相等比较（增补N 闭合）：|a−b|<0.001f（FUN_6f03f960——
    // DAT_6fb59398=0x3a83126f）非位相等。0.1f+0.2f vs 0.3f：位不等但
    // 容差内→真（位相等会假）。
    let words = with_end(funcdef(1, &[], &[ins(0x1a, 0, 5, 6, 0)]));
    let near = 0.1f32 + 0.2f32;
    let (res, _) = run_single(
        &words,
        &[
            (5, slot_kind::REAL, near.to_bits() as i32),
            (6, slot_kind::REAL, 0.3f32.to_bits() as i32),
        ],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(1));
    let (res, _) = run_single(
        &words,
        &[(5, slot_kind::REAL, 0), (6, slot_kind::REAL, 0x3f80_0000)],
        BOOT_OP_LIMIT,
    );
    assert_eq!(res.unwrap().return_value, Some(0));
}

#[test]
fn vm_jumps_and_op_limit() {
    // 跳转目标=装载遍 0x28 记录登记的 pc 表项（槽 2→声明域末=0x04 终止字，
    // 穿过后回到体首）。0x29（a 槽值非 0 跳）：入口穿 28,04→26(s7:0→1)→
    // 29 跳回 04→26(1→0)→29 不跳→0d→27。派发=28,04,26,29,04,26,29,0d,27=9。
    let words = with_end(funcdef(
        1,
        &[(RECORD_PARAM, 2)],
        &[
            ins(0x26, 7, 0, 0, 0),
            ins(0x29, 7, 0, 0, 2),
            ins(0x0d, 0, 5, 0, 0),
        ],
    ));
    let (res, _) = run_single(
        &words,
        &[(7, slot_kind::INTEGER, 0), (5, slot_kind::INTEGER, 42)],
        BOOT_OP_LIMIT,
    );
    let exit = res.unwrap();
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(42));
    assert_eq!(exit.dispatched, 9);
    // 0x2a（值==0 跳）：s7 初 5→非→0→跳回→非→1→不跳→返回；同 8 派发。
    let words = with_end(funcdef(
        1,
        &[(RECORD_PARAM, 2)],
        &[
            ins(0x26, 7, 0, 0, 0),
            ins(0x2a, 7, 0, 0, 2),
            ins(0x0d, 0, 5, 0, 0),
        ],
    ));
    let (res, _) = run_single(
        &words,
        &[(7, slot_kind::INTEGER, 5), (5, slot_kind::INTEGER, 9)],
        BOOT_OP_LIMIT,
    );
    let exit = res.unwrap();
    assert_eq!(exit.return_value, Some(9));
    assert_eq!(exit.dispatched, 9);
    // 不跳即落下一条：毒指令 0x11（增补K=变量写臂——无 symref 侧表→
    // UnresolvedSymbol 结构化失败面）被执行。
    let words = with_end(funcdef(
        1,
        &[(RECORD_PARAM, 2)],
        &[ins(0x29, 7, 0, 0, 2), ins(0x11, 0, 0, 0, 0)],
    ));
    let (res, _) = run_single(&words, &[(7, slot_kind::INTEGER, 0)], BOOT_OP_LIMIT);
    assert!(matches!(
        res,
        Err(VmError::UnresolvedSymbol { op: 0x11, .. })
    ));
    // op 预算=派发条数：0x2b 无条件跳回=死环；预算 5→返回码 2。
    let words = with_end(funcdef(1, &[(RECORD_PARAM, 2)], &[ins(0x2b, 0, 0, 0, 2)]));
    let (res, _) = run_single(&words, &[], 5);
    let exit = res.unwrap();
    assert_eq!(exit.code, EXIT_OP_LIMIT);
    assert_eq!(exit.dispatched, 5);
    assert_eq!(exit.return_value, None);
    // 跳转目标缺记录→产品结构化失败。
    let words = with_end(funcdef(1, &[], &[ins(0x2b, 0, 0, 0, 99)]));
    let (res, _) = run_single(&words, &[], BOOT_OP_LIMIT);
    assert_eq!(res, Err(VmError::JumpTargetMissing { slot: 99 }));
}

#[test]
fn vm_stream_integrity_errors() {
    // 体无 0x27 收尾且流截断→Truncated（产品结构化）。
    let mut words = ins(OP_FUNCDEF, 0, 0, 0, 1).to_vec();
    words.extend(ins(RECORD_END, 0, 0, 0, 0));
    let (res, _) = run_single(&words, &[], BOOT_OP_LIMIT);
    assert_eq!(res, Err(VmError::Truncated { word: 4 }));
    // 体内撞 0x01（装载遍终止字；解释器 switch 无该臂）→EndInStream。
    let mut words = ins(OP_FUNCDEF, 0, 0, 0, 1).to_vec();
    words.extend(ins(RECORD_END, 0, 0, 0, 0));
    words.extend(ins(OP_END, 0, 0, 0, 0));
    // 装载遍在 0x04 后回到主环，0x01 终止装载——函数仍已登记。
    let loaded = load_stream(&words, &|_| None).unwrap();
    assert_eq!(loaded.funcs.len(), 1);
    let mut vm = StreamVm::new(&words, &loaded, loaded.funcs[0].entry_word);
    assert_eq!(vm.run(BOOT_OP_LIMIT), Err(VmError::EndInStream { word: 4 }));
}

// ===== 3) 启动契约：名解析/单元装载/run-by-name =====

#[test]
fn script_name_resolution_contract() {
    // FUN_6f76e2d0 转录：剥扩展（遇 `\` 止）+ ".j" 在档优先→回落
    // war3map.j（档已挂载）→失败。
    let none = |_: &str| false;
    let sidecar = r"Maps\FrozenThrone\(2)BootyBay.j";
    assert_eq!(
        resolve_script_name(
            r"Maps\FrozenThrone\(2)BootyBay.w3m",
            &|n| n == sidecar,
            true
        ),
        Some(ScriptNameResolution::Sidecar {
            name: sidecar.to_string()
        })
    );
    // 副档缺席→回落（引擎运行期拼 "war3map"+".j"——字面零命中机制面）。
    assert_eq!(
        resolve_script_name(r"Maps\FrozenThrone\(2)BootyBay.w3m", &none, true),
        Some(ScriptNameResolution::War3mapFallback {
            name: "war3map.j".to_string()
        })
    );
    // 档未挂载且副档缺席→None（装载核即止）。
    assert_eq!(
        resolve_script_name(r"Maps\(2)BootyBay.w3m", &none, false),
        None
    );
    // 无扩展名：不剥，直拼 ".j"。
    assert_eq!(
        resolve_script_name(r"Maps\plainname", &|n| n == r"Maps\plainname.j", false),
        Some(ScriptNameResolution::Sidecar {
            name: r"Maps\plainname.j".to_string()
        })
    );
    // 目录段含点而末段无点：回扫遇 `\` 先止→不剥（目录点非扩展名）。
    assert_eq!(
        resolve_script_name(r"Maps\1.26\map", &|n| n == r"Maps\1.26\map.j", true),
        Some(ScriptNameResolution::Sidecar {
            name: r"Maps\1.26\map.j".to_string()
        })
    );
}

/// 语料装载面：地图档（war3map.j）优先，war3.mpq 兜底（scripts\ 回落）。
struct CorpusStore {
    war3: RefCell<Archive>,
    crypt: CryptTable,
    map: RefCell<MapArchive>,
}

impl CorpusStore {
    fn open_booty_bay() -> (Self, PathBuf) {
        Self::open_booty_bay_tagged("unit")
    }

    /// 并发测试各用独立临时名（同套件两测同图提取竞速——实测坑）。
    fn open_booty_bay_tagged(tag: &str) -> (Self, PathBuf) {
        let corpus = Path::new(CORPUS);
        let mut arch = Archive::open(&corpus.join("war3.mpq")).expect("缺基准语料 war3.mpq");
        let crypt = CryptTable::new();
        let w3m = arch
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("war3.mpq 缺 (2)BootyBay.w3m");
        let tmp = std::env::temp_dir().join(format!("e0211j_bootybay_{tag}.w3m"));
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

#[test]
fn corpus_boot_chain_booty_bay() {
    let (store, tmp) = CorpusStore::open_booty_bay();
    // ① 名解析：副档（地图路径剥扩展+.j）不在档→回落 war3map.j。
    let map_path = tmp.to_string_lossy().to_string();
    let resolution = resolve_script_name(&map_path, &|n| store.read(n).is_some(), true).unwrap();
    assert_eq!(
        resolution,
        ScriptNameResolution::War3mapFallback {
            name: "war3map.j".to_string()
        }
    );
    // ② 三文件单元：common.j/blizzard.j 裸名 MISS 经 scripts\ 回落自
    // war3.mpq（FUN_6f1f0910 回落支）；第三名自地图档。
    assert!(store.read("common.j").is_none());
    assert!(store.read("blizzard.j").is_none());
    let unit = boot::load_script_unit(&store, "war3map.j").unwrap();
    assert_eq!(unit.common_j.len(), 113_082);
    assert_eq!(unit.blizzard_j.len(), 296_643);
    assert_eq!(unit.third_name, "war3map.j");
    // 第三名长度=jass_runtime_e0211 既有锚同值。
    assert_eq!(unit.third.len(), 21_075);
    // 哈希链：公式汇编直证；值=产品推演回归锚（非引擎运行值对照——
    // FUN_6f1c0640 体直证沿留 J3-⑦）。
    assert_eq!(unit.chain_hash, 0x7f53_602d);
    // ③ 源码声明面（token 级）：config/main 双声明（行号=语料事实）。
    let src = std::str::from_utf8(&unit.third).unwrap();
    let funcs = boot::source_function_names(src);
    assert!(funcs.contains(&(519, "main".to_string())));
    assert!(funcs.contains(&(539, "config".to_string())));
    assert_eq!(boot::declares_boot_functions(src), (true, true));
    // ④ 编译登记面：编译器未实现（J3-②）→空登记表上 run-by-name=
    // 引擎返回码 5（FUN_6f7f2940 名查不中支）——真实语料在产品侧的
    // 诚实失败路径（声明在源≠已编译登记）。
    let words: Vec<u32> = Vec::new();
    let empty_loaded = LoadedStream::default();
    let program = CompiledProgram {
        words: &words,
        loaded: &empty_loaded,
        symbol_names: &[],
    };
    let out = run_named(&program, "config", true, BOOT_OP_LIMIT);
    assert_eq!(out.engine_exit_code(), Some(EXIT_FUNC_NOT_FOUND));
    assert_eq!(
        out,
        RunOutcome::FuncNotFound {
            name: "config".to_string()
        }
    );
}

#[test]
fn corpus_unit_negative_paths() {
    let (store, _tmp) = CorpusStore::open_booty_bay_tagged("negative");
    struct Deny<'a>(&'a CorpusStore, &'static [&'static str]);
    impl FileStore for Deny<'_> {
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            if self.1.contains(&name) {
                return None;
            }
            self.0.read(name)
        }
    }
    // 第三名缺席（DotA 形态：按名提取未命中）→无条件门失败。
    assert_eq!(
        boot::load_script_unit(
            &Deny(&store, &["war3map.j", r"scripts\war3map.j"]),
            "war3map.j"
        ),
        Err(UnitLoadError::ThirdMissing {
            name: "war3map.j".to_string()
        })
    );
    // common.j 缺席→param_4=1 强制门（装载序首位失败）。
    assert_eq!(
        boot::load_script_unit(
            &Deny(&store, &["common.j", r"scripts\common.j"]),
            "war3map.j"
        ),
        Err(UnitLoadError::CommonMissing)
    );
    // blizzard.j 缺席→param_5=1 强制门。
    assert_eq!(
        boot::load_script_unit(
            &Deny(&store, &["blizzard.j", r"scripts\blizzard.j"]),
            "war3map.j"
        ),
        Err(UnitLoadError::BlizzardMissing)
    );
    // 仅封裸名不封 scripts\：回落支救回（先直查后前缀）。
    assert!(boot::load_script_unit(&Deny(&store, &["common.j"]), "war3map.j").is_ok());
}

#[test]
fn run_named_boot_contract_synthetic() {
    // 合成程序按实证发射序构造：<init>+config+main；FUN_6f7f2940 走位。
    // <init>：s0 = 6*7；config：s0 = 20+22；main：s0 = 100-1（字面量 0x0c
    // 驱动——无外部预置槽，全部由指令流自身装载）。
    let lit = |slot: u8, v: u32| ins(0x0c, slot, slot_kind::INTEGER, 0, v);
    let mut words = funcdef(1, &[], &[lit(1, 6), lit(2, 7), ins(0x22, 0, 1, 2, 0)]);
    words.extend(funcdef(
        2,
        &[],
        &[lit(1, 20), lit(2, 22), ins(0x20, 0, 1, 2, 0)],
    ));
    words.extend(funcdef(
        3,
        &[],
        &[lit(1, 100), lit(2, 1), ins(0x21, 0, 1, 2, 0)],
    ));
    let words = with_end(words);
    let names = BTreeMap::from([(1u32, INIT_FUNC_NAME), (2u32, "config"), (3u32, "main")]);
    let loaded = boot::load_product(&words, &resolver(&names)).unwrap();
    let program = CompiledProgram {
        words: &words,
        loaded: &loaded,
        symbol_names: &[],
    };
    assert_eq!(program.loaded.init_funcs, vec![0]);
    // "config"（装载核期形：run_init=1）：先逐 <init>，再跑目标。
    match run_named(&program, "config", true, BOOT_OP_LIMIT) {
        RunOutcome::Ran {
            init_results,
            result,
        } => {
            assert_eq!(init_results.len(), 1);
            let init = init_results[0].as_ref().unwrap();
            assert_eq!((init.code, init.return_value), (EXIT_COMPLETED, Some(42)));
            assert_eq!(result.unwrap().return_value, Some(42)); // config=20+22
        }
        other => panic!("期望 Ran，得 {other:?}"),
    }
    // "main"（世界启动期形：run_init=0）：不重跑 init。
    match run_named(&program, "main", false, BOOT_OP_LIMIT) {
        RunOutcome::Ran {
            init_results,
            result,
        } => {
            assert!(init_results.is_empty());
            assert_eq!(result.unwrap().return_value, Some(99)); // main=100-1
        }
        other => panic!("期望 Ran，得 {other:?}"),
    }
    // 名不在登记表→返回码 5。
    assert_eq!(
        run_named(&program, "nope", true, BOOT_OP_LIMIT).engine_exit_code(),
        Some(EXIT_FUNC_NOT_FOUND)
    );
    // init 结果不设门（引擎形：返回值丢弃）——init op 尽不阻断目标函数。
    let mut words = funcdef(1, &[(RECORD_PARAM, 2)], &[ins(0x2b, 0, 0, 0, 2)]);
    words.extend(funcdef(2, &[], &[ins(0x0d, 0, 5, 0, 0)]));
    let words = with_end(words);
    let loaded = boot::load_product(&words, &resolver(&names)).unwrap();
    let program = CompiledProgram {
        words: &words,
        loaded: &loaded,
        symbol_names: &[],
    };
    match run_named(&program, "config", true, 16) {
        RunOutcome::Ran {
            init_results,
            result,
        } => {
            // init 恒以 BOOT_OP_LIMIT（300000）跑——与目标函数预算无关。
            let init = init_results[0].as_ref().unwrap();
            assert_eq!(init.code, EXIT_OP_LIMIT);
            assert_eq!(init.dispatched, BOOT_OP_LIMIT);
            assert_eq!(result.unwrap().code, EXIT_COMPLETED);
        }
        other => panic!("期望 Ran，得 {other:?}"),
    }
}

// ===== 增补R：串拼接 0x20（RCString 串堆族）=====

use war3::script_runtime::stream_vm::{
    NativeBridge, Slot, StringHeap, VmSession, RUNTIME_STRING_BASE,
};

/// 最小堆桥（12dc7972 后运行期串堆宿主=桥；程序零 native 面）。
#[derive(Default)]
struct StringsBridge {
    strings: StringHeap,
}

impl NativeBridge for StringsBridge {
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

/// 带符号表+会话跑单函数（串拼接臂需要两侧表与运行期串堆）。
fn run_with_strings(
    names: &[&str],
    seed: &[(u8, i32)],
    body: &[[u32; 2]],
) -> (
    Result<war3::script_runtime::stream_vm::VmExit, VmError>,
    Vec<(u8, i32)>,
    StringHeap,
) {
    let words = with_end(funcdef(1, &[], body));
    let loaded = load_stream(&words, &|_| None).expect("装载遍失败");
    let owned: Vec<String> = names.iter().map(|s| s.to_string()).collect();
    let mut bridge = StringsBridge::default();
    let mut session = VmSession::with_bridge(&mut bridge);
    let mut vm = StreamVm::new(&words, &loaded, loaded.funcs[0].entry_word)
        .with_symbols(&owned)
        .with_session(&mut session);
    for &(r, v) in seed {
        vm.set_slot(r, slot_kind::STRING, v);
    }
    let res = vm.run(BOOT_OP_LIMIT);
    let dump = (0u8..8)
        .map(|r| (vm.slot(r).kind, vm.slot(r).value))
        .collect();
    // 串堆随桥存活（引擎 CStringManager 进程级同形；VmSession 不持堆）。
    drop(vm);
    drop(session);
    (res, dump, bridge.strings)
}

#[test]
fn string_concat_hits_literal_domain_first() {
    // intern 表=字面量串表同体（FUN_6f7eda90 id×0x10+表基与 6f0510b0 查建
    // 同表）⇒ "foo"+"bar" 命中既有字面量 "foobar" → 同 id（等价臂 id 比较
    // 语义自洽的证据面）。
    let (res, dump, _) = run_with_strings(
        &["foo", "bar", "foobar"],
        &[(1, 0), (2, 1)],
        &[ins(0x20, 0, 1, 2, 0)],
    );
    assert_eq!(res.unwrap().return_value, Some(2), "拼接命中字面量域 id");
    assert_eq!(dump[0], (slot_kind::STRING, 2));
}

#[test]
fn string_concat_runtime_intern_dedup_and_equality() {
    // 新内容入会话串堆（RUNTIME_STRING_BASE 起）；同内容拼接两次=同 id
    // （intern 去重）；0x1a id 等价成立。
    let body = [
        ins(0x20, 0, 1, 2, 0), // s0 = "a"+"b"
        ins(0x20, 3, 1, 2, 0), // s3 = "a"+"b"（再拼接）
        ins(0x1a, 4, 0, 3, 0), // s4 = (s0 == s3)
    ];
    let (res, dump, strings) = run_with_strings(&["a", "b"], &[(1, 0), (2, 1)], &body);
    let id = dump[0].1;
    assert_eq!(
        res.unwrap().return_value,
        Some(id),
        "返回值=帧槽 0=运行期 id"
    );
    assert_eq!(dump[3].1, id, "同内容拼接 intern 去重同 id");
    assert!(id >= RUNTIME_STRING_BASE, "新内容入运行期域");
    assert_eq!(strings.get(id), Some("ab"));
    assert_eq!(dump[4].1, 1, "0x1a id 等价真");
}

#[test]
fn string_concat_empty_identity() {
    // 引擎空串语义（FUN_6f050d30：lhs 空→copy rhs/rhs 空→保 lhs）在
    // 同表 intern 下退化为 ""+x==x、x+""==x（字面量 id 幂等）。
    let (res, dump, _) = run_with_strings(&["", "x"], &[(1, 0), (2, 1)], &[ins(0x20, 0, 1, 2, 0)]);
    assert_eq!(res.unwrap().return_value, Some(1), "空+x=x");
    assert_eq!(dump[0], (slot_kind::STRING, 1));
    let (res, dump, _) = run_with_strings(&["", "x"], &[(1, 1), (2, 0)], &[ins(0x20, 0, 1, 2, 0)]);
    assert_eq!(res.unwrap().return_value, Some(1), "x+空=x");
    assert_eq!(dump[0], (slot_kind::STRING, 1));
}

#[test]
fn string_concat_without_session_is_structured_reject() {
    // 无会话=运行期串堆无处安放：结构化 UnsupportedOp（锚=拼接驱动体）。
    let words = with_end(funcdef(1, &[], &[ins(0x20, 0, 1, 2, 0)]));
    let loaded = load_stream(&words, &|_| None).unwrap();
    let names = ["a".to_string(), "b".to_string()];
    let mut vm = StreamVm::new(&words, &loaded, loaded.funcs[0].entry_word).with_symbols(&names);
    vm.set_slot(1, slot_kind::STRING, 0);
    vm.set_slot(2, slot_kind::STRING, 1);
    match vm.run(BOOT_OP_LIMIT) {
        Err(VmError::UnsupportedOp { op, anchor, .. }) => {
            assert_eq!((op, anchor), (0x20, 0x6f05_0d30));
        }
        other => panic!("期望 UnsupportedOp，得 {other:?}"),
    }
}

#[test]
fn string_heap_intern_is_content_addressed() {
    // StringHeap 单元：内容寻址、id 单调、跨域不冲突。
    let mut h = StringHeap::new();
    let a = h.intern("hello");
    let b = h.intern("world");
    assert_ne!(a, b);
    assert_eq!(h.intern("hello"), a, "同内容同 id");
    assert_eq!(h.get(a), Some("hello"));
    assert_eq!(h.get(b), Some("world"));
    assert!(h.get(0).is_none(), "字面量域不经本堆解析");
}
