//! 调码壳全形与 0x12 通知时位（E-0211 增补Z-3 C13/C14/C16 消费，2026-12-07）。
//!
//! C13：op 预算 0x493e0=300000 明写压栈（0x6f1bfb48，G1.oplimit/H1 栈参钉）——
//! 域层叶（`run_core_entry`）与臂内嵌套（`run_nested_entry`）共用
//! [`war3::script_runtime::stream_vm::CALL_SHELL_OP_LIMIT`]；超时（rc=2）
//! 出参零写＝叶 0 确定面（H1.oplimit）；JASS 布尔返回位型＝帧槽 0 值 dword
//! 原样单字透传无布尔钳制（0x6f7f284c＝G1.ret_arm；H1.bool_nonstd imm=7→
//! *out=7）；解释器出口站全集恰 6、无 0 号站（G1.exits）；「返串槽」勘误＝
//! 临时子 VM 缓存槽（产品＝逐调新建实例——结构面差异登记，无行为面）。
//!
//! C14：0x12 写监视通知＝同步内联（G2 全序——changed 门→前置 RELEASE→元素
//! 写→未变化零通知→后置 RETAIN→新键名查→jmp 派发环头），通知调用点＝
//! VM-attended 边界（与 0x15 臂同构——续体泵挂通知调用返回后）；0x11 写先
//! 于名查同形（G2.c11_order；产品 pair A 面无承载＝E-0242 U-VE-3 沿留）。
//!
//! C16：q 解析核无类型级缓存（H3.qcache 三跑）——TriggerKindSource 类型级
//! 单点建模保留（登记非行为改判）。
//!
//! 预期值＝`evidence/summaries/e0211-boolexpr-ev3-{static,emu}.txt` 行机械
//! 解析（sha256 LF 归一与登记值钉合）。

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use war3::jass::slot_kind;
use war3::jass::{
    EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_ERROR, EXIT_OP_LIMIT, EXIT_SUSPEND, EXIT_SYNC_WAIT,
};
use war3::script_runtime::stream_vm::{
    NativeBridge, NestedOutcome, Slot, StreamVm, StringHeap, VarCell, VmError, VmExit, VmSession,
    CALL_SHELL_OP_LIMIT,
};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::world_runtime::boolexpr::{leaf_value, LeafOutcome, TriggerKindSource};

use super::jass;

const EV3_STATIC: &str = "evidence/summaries/e0211-boolexpr-ev3-static.txt";
const EV3_EMU: &str = "evidence/summaries/e0211-boolexpr-ev3-emu.txt";
/// 两 Z-3 摘要 LF 归一 sha256（增补Z-3 R148 登记值）。
const EV3_STATIC_SHA256_LF: &str =
    "484f5bb3f95d4ab148e52d7cead6f889fd19b73a0f8474c95dd415350f829e9b";
const EV3_EMU_SHA256_LF: &str = "a215f332fa4b2717e7f49aa1ed3ee0fd2f8cfd4cff7dfc098e00a13ca1a6bc82";

fn read(rel: &str) -> String {
    String::from_utf8(std::fs::read(repo_file(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}")))
        .unwrap()
}

fn repo_file(rel: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../")
        .join(rel)
}

fn sha256_lf(bytes: &[u8]) -> String {
    use super::sha256;
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    let digest = sha256(&lf);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// 两 Z-3 摘要身份钉（LF 归一 sha256 与登记值钉合——防摘要漂移）。
#[test]
fn z3_summaries_sha256_pins() {
    assert_eq!(
        sha256_lf(&std::fs::read(repo_file(EV3_STATIC)).unwrap()),
        EV3_STATIC_SHA256_LF
    );
    assert_eq!(
        sha256_lf(&std::fs::read(repo_file(EV3_EMU)).unwrap()),
        EV3_EMU_SHA256_LF
    );
}

// ===== C13 =====

/// C13 op 预算钉：`CALL_SHELL_OP_LIMIT`＝0x493e0（G1.oplimit 站 0x6f1bfb48
/// `push 0x493e0`；H1 VM_RUN 替身栈参 arg3 钉同值）。
#[test]
fn c13_call_shell_op_limit_pin() {
    assert_eq!(CALL_SHELL_OP_LIMIT, 0x493e0, "调码壳 op 预算明写值");
    assert_eq!(CALL_SHELL_OP_LIMIT, 300_000);
    let st = read(EV3_STATIC);
    assert!(
        st.contains("push 0x493e0"),
        "G1.oplimit：op 预算 300000 明写压栈"
    );
    assert!(
        st.contains("'Script function timeout!'"),
        "G1.msg：状态 2 语义＝脚本函数超时"
    );
    let emu = read(EV3_EMU);
    assert!(
        emu.contains("arg3=0x493e0"),
        "H1 栈参钉：VM_RUN 替身 arg3=op 预算"
    );
}

/// C13 出口站全集恰 6（G1.exits）：1 RETURN/2 op 预算/3 Sleep/4 sync wait/
/// 6 未初始化读/7 除零——**无 0 号出口站**（状态 0＝emu 注入面、引擎调码路
/// 不可达＝产品无需为 0 建行为；产品码 0 面＝结构化失败非引擎返回码）。
#[test]
fn c13_exit_station_set_exactly_six_no_zero() {
    assert_eq!(EXIT_COMPLETED, 1, "0x6f7f2856 正常 RETURN");
    assert_eq!(EXIT_OP_LIMIT, 2, "0x6f7f1c4f op 预算耗尽");
    assert_eq!(EXIT_SUSPEND, 3, "0x6f7f282c Sleep 让出");
    assert_eq!(EXIT_SYNC_WAIT, 4, "0x6f7f20a0 sync wait");
    assert_eq!(EXIT_ERROR, 6, "0x6f7f202e 未初始化读·压栈");
    assert_eq!(EXIT_DIV_BY_ZERO, 7, "0x6f7f2874 除零·运行错");
    let st = read(EV3_STATIC);
    assert!(
        st.contains("无 0 号出口站"),
        "G1.exits：出口站全集恰 6、无 0 号站"
    );
}

/// C13 JASS 布尔返回位型（G1.ret_arm＝0x6f7f284c `mov eax,[ebx+0x70]`＋
/// `mov [ecx],eax`）：0x27 边界返回＝帧槽 0 值 dword 原样单字透传、无布尔
/// 钳制（emu H1.bool_nonstd：imm=7→*out=7）——VM 级 `return 7` 经返回臂
/// 原值出参（布尔 1/0 位型由编译器字面量发射保证，VM 全链不归一）。
#[test]
fn c13_return_slot0_dword_passthrough_no_bool_clamp() {
    let src = "\
globals
    integer sink = 0
endglobals
function seven takes nothing returns integer
    return 7
endfunction
";
    let out = jass::compile(src);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    let exit = jass::run_fn(&mut domain, &program, "seven");
    assert_eq!(exit.code, EXIT_COMPLETED, "状态 1＝正常 RETURN");
    assert_eq!(exit.return_value, Some(7), "帧槽 0 值原样透传（无钳制）");
}

/// 死循环条件函数源（超时向量用——`exitwhen i < 0` 永假，预算内必不退出）。
const SRC_TIMEOUT: &str = "\
type trigger extends handle
globals
    integer t_hits = 0
endglobals
function tmo takes nothing returns boolean
    local integer i = 0
    loop
        exitwhen i < 0
        set i = i + 1
    endloop
    return true
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddCondition(t, Condition(function tmo))
    call TriggerRegisterTimerEvent(t, 0.05, false)
endfunction
";

/// C13 超时叶＝0 确定面（H1.oplimit）：条件函数 op 预算 300000 耗尽→rc=2、
/// **出参零写**（RETURN 未执行——`return_value=None`）→域层叶映射
/// `unwrap_or(0)`＝EAX=(2==1)?…:0＝0、eval 不通过；journal `ConditionRun`
/// 行载 `Ok(exit{code:2})`（引擎日志臂「Script function timeout!」＝诊断
/// 通道、产品承载＝本行 status=2——登记）。
#[test]
fn c13_timeout_leaf_zero_out_zero_written() {
    let out = jass::compile(SRC_TIMEOUT);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm");
    let r = domain.on_game_tick(&program, true, false, 0.06);
    assert_eq!(r.fires.len(), 1, "定时到期 fire");
    let report = match &r.fires[0].dispatch {
        Some(DispatchOutcome::Fired(report)) => report,
        other => panic!("域层 fire 须真评估：{other:?}"),
    };
    assert!(report.kind_gate_open, "fire 门开");
    assert!(!report.eval_passed, "超时叶＝0 ⇒ 聚合假、动作环不进");
    assert!(r.fires[0].action_runs.is_empty());
    // ConditionRun 行＝调码壳状态臂的产品承载面：code=2、出参零写。
    let runs: Vec<&Result<VmExit, VmError>> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ConditionRun { outcome, .. } => Some(outcome),
            _ => None,
        })
        .collect();
    assert_eq!(runs.len(), 1, "tmo 恰一次");
    let exit = runs[0].as_ref().expect("超时＝Ok(exit) 非结构化失败");
    assert_eq!(exit.code, EXIT_OP_LIMIT, "rc=2＝op 预算耗尽");
    assert!(
        exit.return_value.is_none(),
        "出参零写（RETURN 未执行——出参清零面）"
    );
    // 叶值面：LeafOutcome 同映射下 status=2 → leaf 0。
    let leaf = LeafOutcome::Ran {
        status: exit.code as i32,
        out: exit.return_value.unwrap_or(0),
    };
    assert_eq!(leaf_value(&leaf), 0, "超时叶 EAX=0 确定面");
    let emu = read(EV3_EMU);
    assert!(
        emu.contains("rc=2、**出参零写**"),
        "H1.oplimit 行在档（出参零写钉）"
    );
}

// ===== C14 =====

/// C14 e2e 桥：on_string_array_write 记录通知序；take_nested_call/resume_nested
/// 承载续体泵对合（通知调用点＝VM-attended 边界）。
struct PumpBridge {
    requests: VecDeque<u32>,
    notified: Vec<(String, bool)>,
    outcomes: Vec<NestedOutcome>,
    strings: StringHeap,
}

impl NativeBridge for PumpBridge {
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
    fn on_string_array_write(&mut self, text: &str, replaced_out: bool) {
        self.notified.push((text.to_string(), replaced_out));
    }
    fn take_nested_call(&mut self) -> Option<u32> {
        self.requests.pop_front()
    }
    fn resume_nested(
        &mut self,
        outcome: NestedOutcome,
    ) -> Result<Slot, war3::script_runtime::stream_vm::NativeUnsupported> {
        self.outcomes.push(outcome);
        Ok(Slot { kind: 0, value: 0 })
    }
}

/// 0x12 写监视源：同槽先写 "A" 再写 "B"（值变化门两向）。
const SRC_NOTIFY: &str = "\
globals
    string array arr
    integer pump_hits = 0
endglobals
function pumpme takes nothing returns nothing
    set pump_hits = pump_hits + 1
endfunction
function writer takes nothing returns nothing
    set arr[0] = \"A\"
    set arr[0] = \"B\"
endfunction
";

/// 同值重写源（G2.post_skip：只写零通知向量）。
const SRC_SAME: &str = "\
globals
    string array arr
endglobals
function writer2 takes nothing returns nothing
    set arr[0] = \"K\"
    set arr[0] = \"K\"
endfunction
";

fn func_entry(program: &war3::script_runtime::boot::CompiledProgram<'_>, name: &str) -> usize {
    program
        .loaded
        .funcs
        .iter()
        .find(|f| f.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("{name} 在档"))
        .entry_word
}

/// 声明型种子（raw session 不跑 `<init>`——全局声明面以 VarCell 显式种子
/// 承载：`string array arr` ⇒ kind=STRING（0x12 臂 declared_kind 读此）、
/// `integer pump_hits` ⇒ kind=INTEGER（0x0e 读/0x11 写须有格）；两者均
/// initialized=true＝`<init>` 已按声明初始化后的全局态）。
fn seed_globals(seeds: &[(&str, u8)]) -> BTreeMap<String, VarCell> {
    seeds
        .iter()
        .map(|(n, k)| {
            (
                (*n).to_string(),
                VarCell {
                    kind: *k,
                    value: 0,
                    initialized: true,
                    array: None,
                },
            )
        })
        .collect()
}

/// C14 通知调用点＝VM-attended 边界（G2 全序·同步内联）：①通知序＝首写
/// （旧元素缺席）只有后置（"A",false——U-VE-1 零通知沿留形），次写＝前置
/// （"A",true）+后置（"B",false）（引擎 changed 门→前置 RELEASE→写→后置
/// RETAIN）；②桥调用返回后续体泵挂起请求同步跑完（pumpme 真执行、结局
/// `Ran(Ok(rc=1))` 回填、全局副作用可见、请求取尽零残留）；③同值重写＝只
/// 写零通知（changed 门 setne→je 回环）。
#[test]
fn c14_notify_vm_attended_pump_and_zero_notify_on_unchanged() {
    let out = jass::compile(SRC_NOTIFY);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let pump_entry = func_entry(&program, "pumpme");
    let writer_entry = func_entry(&program, "writer");
    let mut bridge = PumpBridge {
        requests: VecDeque::from([pump_entry as u32]),
        notified: Vec::new(),
        outcomes: Vec::new(),
        strings: StringHeap::new(),
    };
    // ①②：writer 两次异值写——通知序＋通知后泵。
    {
        let mut session = VmSession {
            globals: seed_globals(&[
                ("arr", slot_kind::STRING),
                ("pump_hits", slot_kind::INTEGER),
            ]),
            bridge: Some(&mut bridge),
        };
        {
            let mut vm = StreamVm::new(program.words, program.loaded, writer_entry)
                .with_symbols(program.symbol_names)
                .with_session(&mut session);
            let exit = vm.run(CALL_SHELL_OP_LIMIT).expect("writer 正常跑完");
            assert_eq!(exit.code, EXIT_COMPLETED);
        }
        assert_eq!(session.globals["pump_hits"].value, 1, "泵内 pumpme 真执行");
    }
    assert_eq!(
        bridge.notified,
        vec![
            ("A".to_string(), false),
            ("A".to_string(), true),
            ("B".to_string(), false)
        ],
        "通知序＝后置(新)/前置(旧)/后置(新)"
    );
    assert_eq!(bridge.outcomes.len(), 1, "泵恰一回填（一次通知挂泵一请求）");
    match &bridge.outcomes[0] {
        NestedOutcome::Ran(Ok(exit)) => {
            assert_eq!(exit.code, EXIT_COMPLETED, "pumpme 边界帧 rc=1");
            assert!(
                exit.return_value.is_some(),
                "边界帧 0x27 臂＝槽 0 值出参（void 函数槽 0 未写＝0 值域）"
            );
        }
        other => panic!("pumpme 结局＝Ran(Ok)：{other:?}"),
    }
    assert!(bridge.requests.is_empty(), "泵取尽挂起请求（无残留）");
    // ③：同值重写＝只写零通知。
    bridge.notified.clear();
    let out2 = jass::compile(SRC_SAME);
    let asm2 = jass::assemble(&out2);
    let program2 = asm2.program();
    let w2 = func_entry(&program2, "writer2");
    {
        let mut session2 = VmSession {
            globals: seed_globals(&[("arr", slot_kind::STRING)]),
            bridge: Some(&mut bridge),
        };
        let mut vm2 = StreamVm::new(program2.words, program2.loaded, w2)
            .with_symbols(program2.symbol_names)
            .with_session(&mut session2);
        vm2.run(CALL_SHELL_OP_LIMIT).expect("writer2 跑完");
    }
    assert_eq!(
        bridge.notified,
        vec![("K".to_string(), false)],
        "同值重写零通知（只写零 notify）"
    );
    let st = read(EV3_STATIC);
    assert!(
        st.contains("jmp 0x6f7f1c3a"),
        "G2.tail：0x12 臂尾直跳派发环头＝同步内联"
    );
    assert!(
        st.contains("0x6f7f1d9d call FUN_6f7ec660"),
        "G2.c11_order：0x11 写先于名查（产品 pair A 面无承载＝U-VE-3 沿留）"
    );
}

// ===== C16 =====

/// C16 无类型级缓存勘误（H3.qcache）：q 解析核每解析新 q（自由链复用）——
/// C8「按类型缓存则全实例共用 kind 对」读法作废；产品 TriggerKindSource
/// 类型级单点建模保留（登记非行为改判——建模锚原值不动）。
#[test]
fn c16_kind_source_modeling_face_unchanged_no_type_cache() {
    let src = TriggerKindSource::MODEL_ANCHOR;
    assert_eq!(src.fold_kind, 2);
    assert_eq!(src.gate_initial, 2);
    assert_eq!(TriggerKindSource::default(), src, "类型级单点缺省＝建模锚");
    let emu = read(EV3_EMU);
    assert!(
        emu.contains("q2≠q1）＝无类型级缓存"),
        "H3.qcache：同 tag 两跑两枚 q（无类型级缓存）在档"
    );
    assert!(
        emu.contains("推回自由链后跑 3 复用 q1"),
        "H3.qcache：自由链复用面在档"
    );
}
