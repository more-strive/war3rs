//! VariableEvent 源侧 e2e（E-0242 消费刀，2026-11-16）：串数组写监视接入
//! `stream_vm` 真实 0x12 写路径——注册（native 190 经 0x15）→真实 opcode
//! 写入（前置 EDX=1/后置 EDX=0）→订阅匹配（按串值内容）→六键比较→二段
//! 事件 0x80202→既有分发边界（`trigger_events::dispatch`）→fire→动作环
//! 真实执行。
//!
//! **负观察钉死**（E-0242 §5）：case 0x11 标量写只回调A——标量串写零监视
//! 调用；同值写（值变化门挡）与整数数组写（类型门挡）零监视调用。
//! **六键比较**：六键×真值表+双 ε 位级边界（EQUAL 0x3456BF95/NOT_EQUAL
//! 0x3A83126F——DAT_6fb59468/DAT_6fb59398 零桥钉值）。
//!
//! 测试桥=`NativeBridge` 适配器（TriggerHost+VariableEventRegistry 单体）：
//! `on_string_array_write` 默认方法实现内接 `notify_string_write`——与
//! `tick_exec` 族1 fire 的 dispatch 消费同口径（`EvalInput::Real`+源有效
//! 性 true）；P③/P④ 已由 E-0269 §4 收口（新触发器=AND 族初值——零条件
//! 条件表折算=1 过 TEST）。

#![allow(dead_code)] // #[path] 引入 compiler.rs 的既有死码面（兄弟测试同惯例）

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::collections::BTreeMap;

use compiler::{CompileOptions, SourceFile, compile_unit};
use war3::jass::stream::load_stream;
use war3::jass::{EXIT_COMPLETED, native, slot_kind};
use war3::script_runtime::boot::{self, BOOT_OP_LIMIT, CompiledProgram, RunOutcome};
use war3::script_runtime::stream_vm::{
    NativeBridge, RUNTIME_STRING_BASE, Slot, StreamVm, StringHeap, VarCell, VmError, VmExit,
    VmSession,
};
use war3::script_runtime::tick_exec::{is_convert_identity, sig_argc, sig_ret};
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::script_runtime::trigger_host::TriggerHost;
use war3::script_runtime::variable_events::{
    EPS_EQUAL, EPS_NOT_EQUAL, LIMITOP_KEY_BASE, VariableDispatchRecord, VariableEventRegistry,
    VariableEventReject, compare, notify_string_write,
};

fn compile(src: &str) -> compiler::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| native(n).is_some(),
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

/// 装配件（CompiledProgram 全借用形；装载遍产物归本件持有）。
struct Assembled<'a> {
    out: &'a compiler::CompileOutput,
    loaded: war3::jass::stream::LoadedStream,
}

impl Assembled<'_> {
    fn program(&self) -> CompiledProgram<'_> {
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
    Assembled { out, loaded }
}

/// 测试桥：触发器对象域（TriggerHost::call 单一分派）+Convert* 恒等族+
/// TriggerRegisterVariableEvent 注册（E-0242 注册链产品面）+串数组写监视
/// （默认方法实现=真通知）。
struct VarEventBridge {
    host: TriggerHost,
    registry: VariableEventRegistry,
    /// symtab 副本（varName 字面量域串解——FUN_6f0516f0 产品面；varName
    /// 不承运行期串域=U-VE-3）。
    symbols: Vec<String>,
    /// 逐次写监视调用档（text, replaced_out）——前后序对账面。
    watch_log: Vec<(String, bool)>,
    /// 二段分发结果档（比较过门才入——对账面）。
    records: Vec<VariableDispatchRecord>,
    /// 运行期串堆（12dc7972 堆迁 core 后宿主=桥——TickExecCore 产品实现
    /// 同形；VM 拼接 0x20 臂经 intern_string 入堆，TestCtx 卸独立持有）。
    strings: StringHeap,
}

impl VarEventBridge {
    fn new(symbols: &[String]) -> Self {
        VarEventBridge {
            host: TriggerHost::new(),
            registry: VariableEventRegistry::new(),
            symbols: symbols.to_vec(),
            watch_log: Vec::new(),
            records: Vec::new(),
            strings: StringHeap::new(),
        }
    }
}

impl NativeBridge for VarEventBridge {
    fn info(&self, name: &str) -> Option<(u8, u8)> {
        native(name).map(|e| (sig_argc(e.sig) as u8, sig_ret(e.sig)))
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        // 触发器对象域（增补M）：TriggerHost 单一分派。
        match self.host.call(name, args) {
            Ok(Some(slot)) => return slot,
            Ok(None) => {}
            Err(e) => panic!("触发器域结构化拒：{name} {e:?}"),
        }
        // Convert* 恒等族（增补T）：枚举句柄值=实参整值原样。
        if is_convert_identity(name) {
            return Slot {
                kind: slot_kind::HANDLE,
                value: args.first().map(|s| s.value).unwrap_or(0),
            };
        }
        // TriggerRegisterVariableEvent 0x6f1fa350（190 号）：型门→
        // [obj+0x34]=limitop+0x80101/[obj+0x38]=limit→名注册。返回槽=
        // 注册序承载（Hevent 铸造面不在本刀）。
        if name == "TriggerRegisterVariableEvent" {
            let trigger = args.first().map(|s| s.value).unwrap_or(0);
            let var_id = args.get(1).map(|s| s.value).unwrap_or(0);
            let limitop = args.get(2).map(|s| s.value).unwrap_or(0) as u32;
            let limit = f32::from_bits(args.get(3).map(|s| s.value).unwrap_or(0) as u32);
            assert!(var_id < RUNTIME_STRING_BASE, "varName 运行期串域=U-VE-3");
            let var_name = self
                .symbols
                .get(var_id as usize)
                .cloned()
                .expect("varName 字面量解析");
            return match self
                .registry
                .register(&self.host, trigger, &var_name, limitop, limit)
            {
                Ok(sub) => Slot {
                    kind: slot_kind::HANDLE,
                    value: sub.seq as i32,
                },
                Err(_) => Slot { kind: 0, value: 0 },
            };
        }
        Slot { kind: 0, value: 0 }
    }

    /// 运行期串堆 intern/读两必选法（12dc7972 桥面扩形——TickExecCore
    /// 产品实现同形：intern 内容寻址取 RUNTIME_STRING_BASE 起 id，
    /// 字面量域由调用侧先查保证）。
    fn intern_string(&mut self, text: &str) -> i32 {
        self.strings.intern(text)
    }

    fn runtime_string_text(&self, id: i32) -> Option<String> {
        self.strings.get(id).map(str::to_string)
    }

    /// 串数组写监视（E-0242 回调B 产品面）：记录+真通知（名查→比较→
    /// 二段 0x80202→分发站）。
    fn on_string_array_write(&mut self, text: &str, replaced_out: bool) {
        self.watch_log.push((text.to_string(), replaced_out));
        let fired = notify_string_write(&self.registry, &mut self.host, text, replaced_out);
        self.records.extend(fired);
    }
}

/// 会话宿主（globals take/restore 分域——TickExecDomain::run_named_full
/// 同形；串堆随桥，12dc7972 后 VmSession 无 strings 字段）。
struct TestCtx {
    bridge: VarEventBridge,
    globals: BTreeMap<String, VarCell>,
}

impl TestCtx {
    fn new(symbols: &[String]) -> Self {
        TestCtx {
            bridge: VarEventBridge::new(symbols),
            globals: BTreeMap::new(),
        }
    }

    /// 按名运行（run_init=false——`<init>` 显式先行一次；take/restore 分域
    /// 保持跨运行持久——TickExecDomain::run_named_full 同形）。
    fn run_fn(&mut self, program: &CompiledProgram<'_>, name: &str) -> VmExit {
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            bridge: Some(&mut self.bridge),
        };
        let out = boot::run_named_in(program, name, false, BOOT_OP_LIMIT, &mut session);
        let VmSession { globals, .. } = session;
        self.globals = globals;
        match out {
            RunOutcome::Ran { result, .. } => result.expect("vm err"),
            other => panic!("{other:?}"),
        }
    }

    /// 进入字直跑（动作环排空面——`tick_exec::run_entry` 同形）。
    fn run_entry(&mut self, program: &CompiledProgram<'_>, entry: u32) -> Result<VmExit, VmError> {
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            bridge: Some(&mut self.bridge),
        };
        let mut vm = StreamVm::new(program.words, program.loaded, entry as usize)
            .with_symbols(program.symbol_names)
            .with_session(&mut session);
        let r = vm.run(BOOT_OP_LIMIT);
        drop(vm);
        let VmSession { globals, .. } = session;
        self.globals = globals;
        r
    }
}

/// 期望完成码断言。
fn assert_completed(exit: &VmExit) {
    assert_eq!(exit.code, EXIT_COMPLETED, "VM 未完成：{exit:?}");
}

// ===== 1) 主链：注册→真实 0x12 写→后置值 0 fire→动作环真执行→前置值 1 拒 =====

#[test]
fn variable_event_post_write_fires_and_pre_replace_rejects() {
    let src = "\
type trigger extends handle
type limitop extends handle
globals
    string array arr
    integer fired_count = 0
endglobals
function act takes nothing returns nothing
    set fired_count = fired_count + 1
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    local limitop op_lt = ConvertLimitOp(0)
    call TriggerAddAction(t, function act)
    call TriggerRegisterVariableEvent(t, \"W\", op_lt, 0.5)
endfunction
function write_w takes nothing returns nothing
    set arr[0] = \"W\"
endfunction
function replace_x takes nothing returns nothing
    set arr[0] = \"X\"
endfunction
function read_fired takes nothing returns integer
    return fired_count
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut ctx = TestCtx::new(&out.symbol_names);
    assert_completed(&ctx.run_fn(&program, "<init>"));
    // 注册经真实 0x15：CreateTrigger→TriggerAddAction→TriggerRegisterVariableEvent。
    assert_completed(&ctx.run_fn(&program, "arm"));
    // 注册面（E-0242 §2）：订阅 {varName="W"（串值匹配域）, op=0x80101, limit=0.5}。
    assert_eq!(ctx.bridge.registry.watch_names(), vec!["W"]);
    let subs = ctx.bridge.registry.subscriptions_for("W");
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].op_key, LIMITOP_KEY_BASE);
    assert_eq!(subs[0].limit, 0.5);
    let t_handle = subs[0].trigger;
    // P③/P④ 双 kind=显式输入（2=AND 族——空条件表折算=1 过 TEST）。

    // 首 write（旧空≠"W"）：真实 opcode 0x12 后置监视——事件值 0 ⇒ 0<0.5 真。
    assert_completed(&ctx.run_fn(&program, "write_w"));
    assert_eq!(
        ctx.bridge.watch_log,
        vec![("W".to_string(), false)],
        "首写=仅后置（值 0）；旧值 null 前置面=U-VE-1 跳过"
    );
    // 二段分发到既有边界：dispatch Fired（eval/exec 计数各 1+动作入环）。
    assert_eq!(ctx.bridge.records.len(), 1);
    match &ctx.bridge.records[0].outcome {
        DispatchOutcome::Fired(r) => {
            assert!(r.kind_gate_open && r.evaluated && r.eval_passed);
            assert_eq!(r.eval_count_058, 1);
            assert_eq!(r.exec_count_05c, 1);
            assert_eq!(r.actions_queued, 1);
        }
        other => panic!("分发站结果：{other:?}"),
    }
    // 动作环排空：进入字经帧栈真实执行（fired_count 副作用）。
    while let Some(entry) = ctx.bridge.host.pop_pending_action_entry() {
        let r = ctx.run_entry(&program, entry);
        assert_completed(&r.expect("vm err"));
    }
    let read = ctx.run_fn(&program, "read_fired");
    assert_eq!(read.return_value, Some(1), "动作未真实执行");

    // 替换（旧="W"→新="X"）：前置值 1（text="W"）先于后置值 0（text="X"）。
    assert_completed(&ctx.run_fn(&program, "replace_x"));
    assert_eq!(
        ctx.bridge.watch_log,
        vec![
            ("W".to_string(), false),
            ("W".to_string(), true),
            ("X".to_string(), false),
        ],
        "证据序：前置（旧串替换出=1）先于后置（新串写入=0）"
    );
    // 前置 1<0.5 假不 fire；后置 text="X" 无订阅不 fire——records 不增。
    assert_eq!(ctx.bridge.records.len(), 1, "替换轮零新二段分发");
    let read = ctx.run_fn(&program, "read_fired");
    assert_eq!(read.return_value, Some(1), "替换轮不执行动作");
}

// ===== 2) 负观察：同值/非串数组/标量写零监视；局部串数组同臂监视 =====

#[test]
fn watch_gates_same_value_nonstring_scalar_and_local_array() {
    let src = "\
type trigger extends handle
type limitop extends handle
globals
    string array sarr
    integer array iarr
    string s = \"\"
endglobals
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    local limitop op_lt = ConvertLimitOp(0)
    call TriggerRegisterVariableEvent(t, \"W\", op_lt, 0.5)
endfunction
function w_first takes nothing returns nothing
    set sarr[0] = \"W\"
endfunction
function w_same takes nothing returns nothing
    set sarr[0] = \"W\"
endfunction
function w_int takes nothing returns nothing
    set iarr[0] = 7
endfunction
function w_scalar takes nothing returns nothing
    set s = \"W\"
endfunction
function w_local takes nothing returns nothing
    local string array larr
    set larr[1] = \"W\"
endfunction
";
    let out = compile(src);
    let asm = assemble(&out);
    let program = asm.program();
    let mut ctx = TestCtx::new(&out.symbol_names);
    assert_completed(&ctx.run_fn(&program, "<init>"));
    assert_completed(&ctx.run_fn(&program, "arm"));
    let t_handle = ctx.bridge.registry.subscriptions_for("W")[0].trigger;

    // 首写：后置命中一次。
    assert_completed(&ctx.run_fn(&program, "w_first"));
    assert_eq!(ctx.bridge.watch_log, vec![("W".to_string(), false)]);
    assert_eq!(ctx.bridge.records.len(), 1);

    // 同值再写：值变化门挡（旧值==新值——intern 同构同 id）。
    assert_completed(&ctx.run_fn(&program, "w_same"));
    assert_eq!(ctx.bridge.watch_log.len(), 1, "同值写零监视调用");

    // 整数数组写：类型门挡（元素型≠0xc）。
    assert_completed(&ctx.run_fn(&program, "w_int"));
    assert_eq!(ctx.bridge.watch_log.len(), 1, "非串数组写零监视调用");

    // 标量串写（case 0x11 只回调A——负观察钉死）。
    assert_completed(&ctx.run_fn(&program, "w_scalar"));
    assert_eq!(ctx.bridge.watch_log.len(), 1, "标量写零监视调用");

    // 局部串数组写：同一 0x12 臂（局部优先全局双查同门）。
    assert_completed(&ctx.run_fn(&program, "w_local"));
    assert_eq!(
        ctx.bridge.watch_log,
        vec![("W".to_string(), false), ("W".to_string(), false)]
    );
    assert_eq!(ctx.bridge.records.len(), 2, "局部数组写同触发二段");
}

// ===== 3) 六键比较核真值表+双 ε 位级边界（FUN_6f1e0540 直测） =====

#[test]
fn compare_core_six_keys_and_epsilon_boundaries() {
    let lt = LIMITOP_KEY_BASE; // 0x80101
    // LESS_THAN（≤∧≠）。
    assert!(compare(lt, 0.0, 0.5));
    assert!(!compare(lt, 0.5, 0.5));
    assert!(!compare(lt, 1.0, 0.5));
    // LESS_THAN_OR_EQUAL。
    assert!(compare(lt + 1, 0.5, 0.5));
    assert!(!compare(lt + 1, 0.6, 0.5));
    // EQUAL ε=0x3456BF95：|Δ|<ε——位级边界（次小浮点=真/位同 ε=假）。
    assert!(compare(lt + 2, EPS_EQUAL / 2.0, 0.0));
    assert!(compare(
        lt + 2,
        f32::from_bits(EPS_EQUAL.to_bits() - 1),
        0.0
    ));
    assert!(!compare(lt + 2, EPS_EQUAL, 0.0));
    // GREATER_THAN_OR_EQUAL。
    assert!(compare(lt + 3, 0.5, 0.5));
    assert!(compare(lt + 3, 1.0, 0.5));
    assert!(!compare(lt + 3, 0.0, 0.5));
    // GREATER_THAN（≤∧≠镜像）。
    assert!(compare(lt + 4, 1.0, 0.5));
    assert!(!compare(lt + 4, 0.5, 0.5));
    assert!(!compare(lt + 4, 0.0, 0.5));
    // NOT_EQUAL 阈值 0x3A83126F：|Δ|≥阈值——位同阈值=真/半阈=假。
    assert!(compare(lt + 5, EPS_NOT_EQUAL, 0.0));
    assert!(!compare(lt + 5, EPS_NOT_EQUAL / 2.0, 0.0));
    // 未知键：switch 无 default→恒 0（越域 limitop 注册后永不满足）。
    assert!(!compare(lt + 6, 0.0, 0.5));
    assert!(!compare(0x80100, 0.0, 0.5));
}

// ===== 4) 注册面：型门+名节点单例订阅并列+越域 limitop+miss 名零通知 =====

#[test]
fn registry_type_gate_name_node_singleton_and_miss() {
    let mut host = TriggerHost::new();
    let mut reg = VariableEventRegistry::new();
    // 型门：非触发器句柄拒（FUN_6f1d1410 失败形态）。
    assert_eq!(
        reg.register(&host, 0x1234, "W", 0, 0.5),
        Err(VariableEventReject::TriggerNotResolved)
    );
    // 触发器句柄（CreateTrigger native 分派产物）。
    let t = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    let s1 = reg.register(&host, t, "W", 0, 0.5).unwrap();
    let s2 = reg.register(&host, t, "W", 5, 0.25).unwrap();
    // 同串多次注册：名节点单例、订阅并列桶内（§9）。
    assert_eq!(reg.watch_names(), vec!["W"]);
    let subs = reg.subscriptions_for("W");
    assert_eq!(subs.len(), 2);
    assert_eq!(subs[0].op_key, 0x80101);
    assert_eq!(subs[0].limit, 0.5);
    assert_eq!(subs[1].op_key, 0x80106);
    assert_eq!(subs[1].limit, 0.25);
    assert_ne!(s1.seq, s2.seq);
    // 越域 limitop：不拒注册（native 无枚举门），键照编码、比较恒 0。
    let s3 = reg.register(&host, t, "W", 9, 0.5).unwrap();
    assert_eq!(s3.op_key, 0x80101 + 9);
    assert!(!compare(s3.op_key, 0.0, 0.5));
    // 名查 miss=零通知（回调B TEST EAX/JZ 同形）。
    assert!(notify_string_write(&reg, &mut host, "Z", false).is_empty());
    assert!(notify_string_write(&reg, &mut host, "Z", true).is_empty());
}
