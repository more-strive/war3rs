//! E-0104 证据检查：泵/预滤/分发器/投递链 × E-0087/E-0094 raw 逐行互证。
//!
//! 期望值取自已登记证据（转录错位即红）：
//! - `evidence/summaries/e0061-msg-dispatch.txt`（E-0087 ②第二泵 91 指令 +
//!   ①分发器 115 指令逐行）
//! - `evidence/summaries/e0094-event-dispatch.txt`（E-0094 ③预滤 + ①投递链 +
//!   ④跳表 15 字节活档）
//! - raw 复读：`out-20261111025442-e94a-event-up1m.json`（`FUN_6f14db00`/
//!   `FUN_6f14e350`/`FUN_6f0991f0` 伪码）、`out-…-e94b…`（`FUN_6f0562e0`）、
//!   `out-…-e94c…`（`FUN_6f056300`/`FUN_6f14b050`）、`out-…-e94e…`
//!   （`FUN_6f056340`）

use std::collections::VecDeque;

use war3::window::pump::{
    deliver_event, engine_prefilter, is_activate_type, is_deliver_slot, run_pump,
    slot5_dispatch_base, targets, ui_dispatch, vk, AccelItem, GlueEvent, HandlerOutcome, ObsCall,
    ObsNode, ObserverModel, PrefilterIo, PrefilterRuntime, PumpHost, PumpOutcome, UiDispatchIo,
    UiMsg, UiObject, WM_CHAR,
};
use war3::window::wndproc::msg as wmsg;

fn dq(v: Vec<bool>) -> VecDeque<bool> {
    v.into()
}

// ---------------------------------------------------------------------------
// 泵（E-0087 ②：FUN_6f15336e 91 指令逐行）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum PCall {
    Peek(bool),
    Get(bool),
    Translate,
    Dispatch,
    Prefilter(bool),
    Pair(bool),
    QuitState(u32),
    IdleGate(bool),
    IdleProbe(bool),
    IdleWork,
    Tail,
}

#[derive(Debug, Default)]
struct ScriptPump {
    peek: VecDeque<bool>,
    get: VecDeque<bool>,
    prefilter: VecDeque<bool>,
    pair: VecDeque<bool>,
    idle_gate_open: bool,
    idle_probe_fires: bool,
    calls: Vec<PCall>,
    quit_value: Option<u32>,
}

fn pump_msg() -> UiMsg {
    UiMsg {
        hwnd: 0x111,
        message: 0x20,
        wparam: 0,
    }
}

impl PumpHost for ScriptPump {
    fn peek(&mut self, _msg: &mut UiMsg) -> bool {
        let r = self.peek.pop_front().unwrap_or(false);
        self.calls.push(PCall::Peek(r));
        r
    }

    fn get(&mut self, _msg: &mut UiMsg) -> bool {
        let r = self.get.pop_front().unwrap_or(false);
        self.calls.push(PCall::Get(r));
        r
    }

    fn translate(&mut self, _msg: &UiMsg) {
        self.calls.push(PCall::Translate);
    }

    fn dispatch(&mut self, _msg: &UiMsg) {
        self.calls.push(PCall::Dispatch);
    }

    fn prefilter(&mut self, _msg: &mut UiMsg) -> bool {
        let r = self.prefilter.pop_front().unwrap_or(false);
        self.calls.push(PCall::Prefilter(r));
        r
    }

    fn exit_pair_changed(&mut self) -> bool {
        let r = self.pair.pop_front().unwrap_or(false);
        self.calls.push(PCall::Pair(r));
        r
    }

    fn write_quit_state(&mut self, value: u32) {
        self.quit_value = Some(value);
        self.calls.push(PCall::QuitState(value));
    }

    fn idle_gate_open(&mut self) -> bool {
        self.calls.push(PCall::IdleGate(self.idle_gate_open));
        self.idle_gate_open
    }

    fn idle_probe(&mut self) -> bool {
        self.calls.push(PCall::IdleProbe(self.idle_probe_fires));
        self.idle_probe_fires
    }

    fn idle_work(&mut self) {
        self.calls.push(PCall::IdleWork);
    }

    fn exit_tail(&mut self) {
        self.calls.push(PCall::Tail);
    }
}

/// 净分派环：Peek(有)→对→Get→预滤0→对→Translate→Dispatch→对→复Peek(空)→对→
/// 空闲门/探针（燃焰假）→返 0（raw `xor eax,eax`）。
#[test]
fn pump_clean_dispatch_cycle() {
    let mut h = ScriptPump {
        peek: dq(vec![true, false]),
        get: dq(vec![true]),
        prefilter: dq(vec![false]),
        idle_gate_open: true,
        idle_probe_fires: false,
        ..Default::default()
    };
    let mut msg = pump_msg();
    let out = run_pump(&mut h, &mut msg);
    assert_eq!(out, PumpOutcome::Idle);
    assert_eq!(out.raw_return(), 0, "空闲路 raw 返 0");
    assert_eq!(
        h.calls,
        vec![
            PCall::Peek(true),
            PCall::Pair(false),
            PCall::Get(true),
            PCall::Prefilter(false),
            PCall::Pair(false),
            PCall::Translate,
            PCall::Dispatch,
            PCall::Pair(false),
            PCall::Peek(false),
            PCall::Pair(false),
            PCall::IdleGate(true),
            PCall::IdleProbe(false),
        ]
    );
    assert_eq!(h.quit_value, None);
    assert!(!h.calls.contains(&PCall::Tail), "净环不落尾序");
    assert!(!h.calls.contains(&PCall::IdleWork), "探针 0 不走工作体");
}

/// WM_QUIT：GetMessageA==0 → 态槽写 0xE → 返 1（raw `mov [edi],0xe`）。
#[test]
fn pump_quit_writes_state_slot_0xe() {
    let mut h = ScriptPump {
        peek: dq(vec![true]),
        get: dq(vec![false]),
        ..Default::default()
    };
    let mut msg = pump_msg();
    let out = run_pump(&mut h, &mut msg);
    assert_eq!(out, PumpOutcome::Quit);
    assert_eq!(out.raw_return(), 1);
    assert_eq!(
        h.quit_value,
        Some(targets::QUIT_STATE_SLOT),
        "raw mov [edi],0xe"
    );
    assert_eq!(targets::QUIT_STATE_SLOT, 0xE);
    assert_eq!(
        h.calls,
        vec![
            PCall::Peek(true),
            PCall::Pair(false),
            PCall::Get(false),
            PCall::QuitState(0xE)
        ]
    );
    assert!(!h.calls.contains(&PCall::Translate), "QUIT 路不 Translate");
}

/// 预滤消费：直接落尾（raw 0x6f1533c6 jne 直达，无退出对复查、不
/// Translate/Dispatch）。
#[test]
fn pump_prefilter_consumed_goes_straight_to_tail() {
    let mut h = ScriptPump {
        peek: dq(vec![true]),
        get: dq(vec![true]),
        prefilter: dq(vec![true]),
        ..Default::default()
    };
    let mut msg = pump_msg();
    let out = run_pump(&mut h, &mut msg);
    assert_eq!(out, PumpOutcome::ExitTail);
    assert_eq!(out.raw_return(), 1);
    assert_eq!(
        h.calls,
        vec![
            PCall::Peek(true),
            PCall::Pair(false),
            PCall::Get(true),
            PCall::Prefilter(true),
            PCall::Tail,
        ],
        "预滤消费后无 Pair 复查（raw 0x6f1533c6 直达 0x6f153413）"
    );
}

/// Dispatch 后退出对失配：落尾前**无**复探询（raw 0x6f1533f4 jne 直达）。
#[test]
fn pump_pair_changed_after_dispatch() {
    let mut h = ScriptPump {
        peek: dq(vec![true, true]),
        get: dq(vec![true]),
        prefilter: dq(vec![false]),
        pair: dq(vec![false, false, true]),
        ..Default::default()
    };
    let mut msg = pump_msg();
    let out = run_pump(&mut h, &mut msg);
    assert_eq!(out, PumpOutcome::ExitTail);
    assert_eq!(
        h.calls
            .iter()
            .filter(|c| matches!(c, PCall::Peek(_)))
            .count(),
        1,
        "失配路无复探询"
    );
    assert!(!h.calls.contains(&PCall::Translate) || h.calls.contains(&PCall::Dispatch));
    assert_eq!(h.calls.last(), Some(&PCall::Tail));
}

/// 复探询后失配：落尾不回环（raw 0x6f153411 jne 0x6f153413，相等才回
/// 0x6f1533a0 pending 测试）。
#[test]
fn pump_pair_changed_after_repeek() {
    let mut h = ScriptPump {
        peek: dq(vec![true, true]),
        get: dq(vec![true]),
        prefilter: dq(vec![false]),
        pair: dq(vec![false, false, false, true]),
        ..Default::default()
    };
    let mut msg = pump_msg();
    let out = run_pump(&mut h, &mut msg);
    assert_eq!(out, PumpOutcome::ExitTail);
    assert_eq!(
        h.calls,
        vec![
            PCall::Peek(true),
            PCall::Pair(false),
            PCall::Get(true),
            PCall::Prefilter(false),
            PCall::Pair(false),
            PCall::Translate,
            PCall::Dispatch,
            PCall::Pair(false),
            PCall::Peek(true),
            PCall::Pair(true),
            PCall::Tail,
        ]
    );
    assert_eq!(
        h.calls
            .iter()
            .filter(|c| matches!(c, PCall::Get(_)))
            .count(),
        1,
        "失配路不二次 Get"
    );
}

/// 进环即失配：初探询后落尾（raw 0x6f15338b jne）。
#[test]
fn pump_pair_changed_at_entry() {
    let mut h = ScriptPump {
        peek: dq(vec![false]),
        pair: dq(vec![true]),
        ..Default::default()
    };
    let mut msg = pump_msg();
    let out = run_pump(&mut h, &mut msg);
    assert_eq!(out, PumpOutcome::ExitTail);
    assert_eq!(
        h.calls,
        vec![PCall::Peek(false), PCall::Pair(true), PCall::Tail]
    );
}

/// 空闲链三门：门非 0 整链跳过（raw `cmp [0x6fb673ec],0 / jne`）；
/// 门 0 + 探针非 0 → 双工作体（0x6f1552e0→0x6f155860）。
#[test]
fn pump_idle_chain_gates() {
    // 门关：无探针无工作体
    let mut h = ScriptPump {
        peek: dq(vec![false]),
        idle_gate_open: false,
        ..Default::default()
    };
    let mut msg = pump_msg();
    assert_eq!(run_pump(&mut h, &mut msg), PumpOutcome::Idle);
    assert_eq!(
        h.calls,
        vec![
            PCall::Peek(false),
            PCall::Pair(false),
            PCall::IdleGate(false)
        ],
        "入口对查一次后直接空闲链；门关即返"
    );
    // 门开探针燃焰：双工作体
    let mut h2 = ScriptPump {
        peek: dq(vec![false]),
        idle_gate_open: true,
        idle_probe_fires: true,
        ..Default::default()
    };
    let out2 = run_pump(&mut h2, &mut msg);
    assert_eq!(out2, PumpOutcome::Idle);
    assert_eq!(
        h2.calls,
        [
            PCall::Peek(false),
            PCall::Pair(false),
            PCall::IdleGate(true),
            PCall::IdleProbe(true),
            PCall::IdleWork
        ],
        "门 0 ∧ 探针非 0 → 6f155870 → 6f1552e0 → 6f155860"
    );
}

// ---------------------------------------------------------------------------
// 引擎预滤（E-0094 ③：FUN_6f14db00 raw 伪码逐行）
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct PrefilterRec {
    accel: VecDeque<bool>,
    accel_calls: Vec<(u32, u32)>,
    sink: VecDeque<bool>,
    sink_msgs: Vec<UiMsg>,
    relays: Vec<(u32, UiMsg)>,
}

impl PrefilterIo for PrefilterRec {
    fn translate_accelerator(&mut self, hwnd: u32, accel: u32, _msg: &mut UiMsg) -> bool {
        self.accel_calls.push((hwnd, accel));
        self.accel.pop_front().unwrap_or(false)
    }

    fn ui_sink_dispatch(&mut self, msg: &mut UiMsg) -> bool {
        self.sink_msgs.push(*msg);
        self.sink.pop_front().unwrap_or(false)
    }

    fn relay(&mut self, msg_id: u32, msg: &UiMsg) {
        self.relays.push((msg_id, *msg));
    }
}

fn prefilter_msg() -> UiMsg {
    UiMsg {
        hwnd: 0x22,
        message: wmsg::WM_KEYDOWN,
        wparam: 0x41,
    }
}

fn prefilter_rt() -> PrefilterRuntime {
    PrefilterRuntime {
        total_gate: 1,
        accel_enable: 1,
        accel_items: vec![AccelItem {
            hwnd: 0x10,
            accel: 0x77,
        }],
        sink_count: 1,
        relay_hwnd: 0x33,
        focused_hwnd: 0x10,
        alt_gate_a: false,
        alt_gate_b: false,
        alt_focus_hwnd: 0,
    }
}

/// 总门关：返 0，零调用（raw `if (DAT_6fbda9c8 == 0) return 0`）。
#[test]
fn prefilter_gate_off() {
    let mut io = PrefilterRec::default();
    let mut rt = prefilter_rt();
    rt.total_gate = 0;
    let mut msg = prefilter_msg();
    assert!(!engine_prefilter(&mut io, &rt, &mut msg));
    assert!(io.accel_calls.is_empty());
    assert!(io.sink_msgs.is_empty());
    assert!(io.relays.is_empty(), "总门关无中继");
}

/// 加速键命中 ∧ 非 KEYDOWN：即返 1，无 sink 无中继（raw 提前 return 1）。
#[test]
fn prefilter_accel_hit_non_keydown_returns_immediately() {
    let mut io = PrefilterRec {
        accel: dq(vec![true]),
        ..Default::default()
    };
    let rt = prefilter_rt();
    let mut msg = prefilter_msg();
    msg.message = 0x18; // 非 WM_KEYDOWN
    assert!(engine_prefilter(&mut io, &rt, &mut msg));
    assert_eq!(io.accel_calls, vec![(0x10, 0x77)]);
    assert!(io.sink_msgs.is_empty());
    assert!(io.relays.is_empty());
}

/// 命中 ∧ KEYDOWN ∧ wParam≠0x2e：同即返 1（raw `if (wParam != 0x2e) return 1`）。
#[test]
fn prefilter_accel_hit_other_key_returns_immediately() {
    let mut io = PrefilterRec {
        accel: dq(vec![true]),
        ..Default::default()
    };
    let rt = prefilter_rt();
    let mut msg = prefilter_msg(); // KEYDOWN + 0x41
    assert!(engine_prefilter(&mut io, &rt, &mut msg));
    assert!(io.sink_msgs.is_empty());
    assert!(io.relays.is_empty());
}

/// 命中 ∧ KEYDOWN ∧ wParam==0x2e(VK_DELETE)：继续 sink 循环+中继且保持返 1
/// （raw goto LAB_6f14dbad；sink 全 0 仍返 1）。
#[test]
fn prefilter_accel_delete_continues_but_consumed() {
    let mut io = PrefilterRec {
        accel: dq(vec![true]),
        sink: dq(vec![false]),
        ..Default::default()
    };
    let rt = prefilter_rt();
    let mut msg = prefilter_msg();
    msg.wparam = vk::DELETE;
    assert!(engine_prefilter(&mut io, &rt, &mut msg), "特例保持消费位");
    assert_eq!(io.sink_msgs.len(), 1, "VK_DELETE 特例继续 sink");
    assert_eq!(io.relays.len(), 1, "特例仍中继");
}

/// 未命中：落 sink/中继，返 sink 结果（raw do-while 走完后归 0）。
#[test]
fn prefilter_accel_miss_falls_to_sinks() {
    let mut io = PrefilterRec {
        accel: dq(vec![false]),
        sink: dq(vec![false]),
        ..Default::default()
    };
    let rt = prefilter_rt();
    let mut msg = prefilter_msg();
    assert!(!engine_prefilter(&mut io, &rt, &mut msg));
    assert_eq!(io.accel_calls, vec![(0x10, 0x77)]);
    assert_eq!(io.sink_msgs.len(), 1);
    assert_eq!(io.relays.len(), 1);
}

/// sink 命中即停（raw `if (iVar2 != 0) { uVar5 = 1; break; }`）+ 中继常量 0x407。
#[test]
fn prefilter_sink_consumed_stops_and_relays_407() {
    let mut io = PrefilterRec {
        sink: dq(vec![true, true]),
        ..Default::default()
    };
    let mut rt = prefilter_rt();
    rt.accel_items.clear(); // 跳过加速段（使能位仍开，表空）
    rt.sink_count = 2;
    let mut msg = prefilter_msg();
    assert!(engine_prefilter(&mut io, &rt, &mut msg));
    assert_eq!(io.sink_msgs.len(), 1, "命中即 break，第二 sink 不调");
    let (id, _) = io.relays[0];
    assert_eq!(id, targets::RELAY_MSG, "SendMessageA 中继消息号");
    assert_eq!(targets::RELAY_MSG, 0x407);
}

/// sink 全 0：返 0（消费位不置）；中继仍发（raw 中继在返值前无条件执行）。
#[test]
fn prefilter_no_hit_returns_zero_but_relays() {
    let mut io = PrefilterRec {
        sink: dq(vec![false]),
        ..Default::default()
    };
    let mut rt = prefilter_rt();
    rt.accel_items.clear();
    let mut msg = prefilter_msg();
    assert!(!engine_prefilter(&mut io, &rt, &mut msg));
    assert_eq!(io.relays.len(), 1);
}

/// 加速键段双门：使能位 0（`DAT_6fb66fa4`）整段跳过；项 hAccTable==0 逐项跳过
/// （raw `hAccTable != 0` 守卫）。
#[test]
fn prefilter_accel_section_gates() {
    // 使能位 0：不调 TranslateAcceleratorA
    let mut io = PrefilterRec {
        accel: dq(vec![true]),
        sink: dq(vec![false]),
        ..Default::default()
    };
    let mut rt = prefilter_rt();
    rt.accel_enable = 0;
    let mut msg = prefilter_msg();
    assert!(!engine_prefilter(&mut io, &rt, &mut msg));
    assert!(io.accel_calls.is_empty(), "使能位 0 整段跳过");
    // 项无表：跳过该项
    let mut io2 = PrefilterRec {
        accel: dq(vec![true]),
        sink: dq(vec![false]),
        ..Default::default()
    };
    let mut rt2 = prefilter_rt();
    rt2.accel_items = vec![AccelItem {
        hwnd: 0x10,
        accel: 0,
    }];
    let mut msg2 = prefilter_msg();
    assert!(!engine_prefilter(&mut io2, &rt2, &mut msg2));
    assert!(io2.accel_calls.is_empty(), "hAccTable==0 项跳过");
}

/// 焦点条件两路：项 hWnd==FUN_6f14d670() 直过；备选三查询路与门逐位
/// （`FUN_6f151f90() ∧ FUN_6f14a790(0x10) ∧ hWnd==FUN_6f14a0e0()`）。
#[test]
fn prefilter_focus_conditions() {
    let rt = prefilter_rt(); // focused_hwnd==0x10==项 hWnd：直过
    let mut io = PrefilterRec {
        accel: dq(vec![true]),
        ..Default::default()
    };
    let mut msg = prefilter_msg();
    msg.message = 0x18;
    assert!(engine_prefilter(&mut io, &rt, &mut msg));
    assert_eq!(io.accel_calls, vec![(0x10, 0x77)], "焦点相等直过");

    // 项 hWnd≠焦点：备选路三查询全真 → 过
    let mut rt2 = prefilter_rt();
    rt2.accel_items = vec![AccelItem {
        hwnd: 0x99,
        accel: 0x77,
    }];
    rt2.alt_gate_a = true;
    rt2.alt_gate_b = true;
    rt2.alt_focus_hwnd = 0x99;
    let mut io2 = PrefilterRec {
        accel: dq(vec![true]),
        ..Default::default()
    };
    let mut msg2 = prefilter_msg();
    msg2.message = 0x18;
    assert!(engine_prefilter(&mut io2, &rt2, &mut msg2));
    assert_eq!(io2.accel_calls, vec![(0x99, 0x77)], "备选路全真则过");

    // 备选路第一门假：不调 Translate
    let mut rt3 = rt2.clone();
    rt3.alt_gate_a = false;
    let mut io3 = PrefilterRec::default();
    let mut msg3 = prefilter_msg();
    msg3.message = 0x18;
    assert!(!engine_prefilter(&mut io3, &rt3, &mut msg3));
    assert!(io3.accel_calls.is_empty(), "三查询路任一假即跳过");

    // 备选路焦点不匹配：不调 Translate
    let mut rt4 = rt2.clone();
    rt4.alt_focus_hwnd = 0x88;
    let mut io4 = PrefilterRec::default();
    let mut msg4 = prefilter_msg();
    msg4.message = 0x18;
    assert!(!engine_prefilter(&mut io4, &rt4, &mut msg4));
    assert!(io4.accel_calls.is_empty());
}

/// 中继窗 0：无 SendMessageA（raw `if (DAT_6fbda9a8 != 0)`）。
#[test]
fn prefilter_relay_gated_on_hwnd() {
    let mut io = PrefilterRec {
        sink: dq(vec![true]),
        ..Default::default()
    };
    let mut rt = prefilter_rt();
    rt.accel_items.clear();
    rt.relay_hwnd = 0;
    let mut msg = prefilter_msg();
    assert!(engine_prefilter(&mut io, &rt, &mut msg));
    assert!(io.relays.is_empty(), "中继窗 0 无中继");
}

// ---------------------------------------------------------------------------
// UI 键路由分发器（E-0087 ① + E-0094 ④：FUN_6f14e350 raw 逐行）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum DCall {
    Resolve(u32),
    Gwl(u32),
    Esc,
    Char4(u32, u8),
    Char10(u32, u8),
    Beep,
    Activate(u32),
    Gate,
    Probe(u32),
    List,
    Sibling(bool),
    Dialog(u32),
}

#[derive(Debug, Default)]
struct DispatchRec {
    resolve: VecDeque<Option<UiObject>>,
    gwl: VecDeque<bool>,
    esc: VecDeque<bool>,
    char4: VecDeque<bool>,
    char10: VecDeque<bool>,
    activate: VecDeque<bool>,
    gate: bool,
    probes: VecDeque<bool>,
    list: VecDeque<bool>,
    sibling: VecDeque<bool>,
    dialog: bool,
    calls: Vec<DCall>,
}

impl UiDispatchIo for DispatchRec {
    fn resolve(&mut self, hwnd: u32) -> Option<UiObject> {
        self.calls.push(DCall::Resolve(hwnd));
        self.resolve.pop_front().flatten()
    }

    fn gwl_id_and4(&mut self, child_hwnd: u32) -> bool {
        self.calls.push(DCall::Gwl(child_hwnd));
        self.gwl.pop_front().unwrap_or(false)
    }

    fn esc_activate(&mut self) -> bool {
        self.calls.push(DCall::Esc);
        self.esc.pop_front().unwrap_or(false)
    }

    fn char_type4(&mut self, obj: &UiObject, ch: u8) -> bool {
        self.calls.push(DCall::Char4(obj.child_hwnd, ch));
        self.char4.pop_front().unwrap_or(false)
    }

    fn char_type10(&mut self, obj: &UiObject, ch: u8) -> bool {
        self.calls.push(DCall::Char10(obj.child_hwnd, ch));
        self.char10.pop_front().unwrap_or(false)
    }

    fn message_beep(&mut self) {
        self.calls.push(DCall::Beep);
    }

    fn activate_default(&mut self, obj: &UiObject) -> bool {
        self.calls.push(DCall::Activate(obj.obj_type));
        self.activate.pop_front().unwrap_or(false)
    }

    fn tab_focus_gate(&mut self) -> bool {
        self.calls.push(DCall::Gate);
        self.gate
    }

    fn modifier_probe(&mut self, which: u32) -> bool {
        self.calls.push(DCall::Probe(which));
        self.probes.pop_front().unwrap_or(false)
    }

    fn list_focus_step(&mut self) -> bool {
        self.calls.push(DCall::List);
        self.list.pop_front().unwrap_or(false)
    }

    fn sibling_walk(&mut self, arg: bool) -> bool {
        self.calls.push(DCall::Sibling(arg));
        self.sibling.pop_front().unwrap_or(false)
    }

    fn is_dialog_message(&mut self, hwnd: u32, _msg: &UiMsg) -> bool {
        self.calls.push(DCall::Dialog(hwnd));
        self.dialog
    }
}

fn keydown(vk: u32) -> UiMsg {
    UiMsg {
        hwnd: 0x44,
        message: wmsg::WM_KEYDOWN,
        wparam: vk,
    }
}

fn obj4() -> UiObject {
    UiObject {
        flags: 0,
        obj_type: 4,
        child_hwnd: 0x55,
    }
}

/// ESC 全链真：解析→type4→GWL_ID&4→FUN_6f14b7c0 结果直返（raw `return BVar4`）。
#[test]
fn dispatcher_esc_chain_true() {
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(obj4())]),
        gwl: dq(vec![true]),
        esc: dq(vec![true]),
        dialog: true,
        ..Default::default()
    };
    let msg = keydown(vk::ESCAPE);
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls,
        vec![DCall::Resolve(0x44), DCall::Gwl(0x55), DCall::Esc],
        "ESC 命中直返，不落默认尾"
    );
}

/// ESC 全链假：FUN_6f14b7c0 返 0 也直返（不落 IsDialog）。
#[test]
fn dispatcher_esc_chain_false_returns_directly() {
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(obj4())]),
        gwl: dq(vec![true]),
        esc: dq(vec![false]),
        dialog: true,
        ..Default::default()
    };
    let msg = keydown(vk::ESCAPE);
    assert!(!ui_dispatch(&mut io, 0x66, &msg), "raw return BVar4（假）");
    assert_eq!(
        io.calls,
        vec![DCall::Resolve(0x44), DCall::Gwl(0x55), DCall::Esc]
    );
}

/// ESC 守卫逐一失败落默认链：type≠4（无 GWL 调用）；type4 但 GWL&4==0。
#[test]
fn dispatcher_esc_guards_fall_to_tail() {
    // type≠4：raw `cmp [eax+0x10],4 / jne`（GWL 不调）
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(UiObject {
            flags: 0,
            obj_type: 6,
            child_hwnd: 0x55,
        })]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    let msg = keydown(vk::ESCAPE);
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
    // type4 但 GWL&4==0：raw `test al,4 / je`→默认链
    let mut io2 = DispatchRec {
        resolve: VecDeque::from(vec![Some(obj4())]),
        gwl: dq(vec![false]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io2, 0x66, &msg));
    assert_eq!(
        io2.calls,
        vec![
            DCall::Resolve(0x44),
            DCall::Gwl(0x55),
            DCall::Gate,
            DCall::Dialog(0x66)
        ]
    );
}

/// ESC 无对象（解析 0）：落默认链（raw `test eax,eax / je 0x6f14e396`）。
#[test]
fn dispatcher_esc_no_obj() {
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![None]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    let msg = keydown(vk::ESCAPE);
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
}

/// WM_CHAR type4 处理成功：续落默认链（raw `test eax,eax / jne LAB_6f14e3ea`）。
#[test]
fn dispatcher_char_type4_handled_falls_through() {
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(obj4())]),
        char4: dq(vec![true]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    let msg = UiMsg {
        hwnd: 0x44,
        message: WM_CHAR,
        wparam: 0x41,
    };
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls,
        vec![
            DCall::Resolve(0x44),
            DCall::Char4(0x55, 0x41),
            DCall::Gate,
            DCall::Dialog(0x66)
        ],
        "处理成功续落 VK_RETURN 检查→默认链（无哔声）"
    );
}

/// WM_CHAR 处理失败：MessageBeep(0)+返 1（raw `FUN_6f14d370; mov eax,1`）。
#[test]
fn dispatcher_char_unhandled_beeps_and_consumes() {
    for (setup, call) in [
        (4u32, DCall::Char4(0x55, 0x41)),
        (10u32, DCall::Char10(0x55, 0x41)),
    ] {
        let mut io = DispatchRec {
            resolve: VecDeque::from(vec![Some(UiObject {
                flags: 0,
                obj_type: setup,
                child_hwnd: 0x55,
            })]),
            char4: dq(vec![false]),
            char10: dq(vec![false]),
            dialog: true,
            ..Default::default()
        };
        let msg = UiMsg {
            hwnd: 0x44,
            message: WM_CHAR,
            wparam: 0x41,
        };
        assert!(ui_dispatch(&mut io, 0x66, &msg), "type{setup} 未处理→消费");
        assert_eq!(io.calls, vec![DCall::Resolve(0x44), call, DCall::Beep]);
        assert!(!io.calls.contains(&DCall::Dialog(0x66)), "哔声路即返");
    }
}

/// WM_CHAR type10 分流与 type 其余/无对象落尾。
#[test]
fn dispatcher_char_type10_and_miss() {
    // type10 命中
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(UiObject {
            flags: 0,
            obj_type: 10,
            child_hwnd: 0x55,
        })]),
        char10: dq(vec![true]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    let msg = UiMsg {
        hwnd: 0x44,
        message: WM_CHAR,
        wparam: 0x61,
    };
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls[..2],
        [DCall::Resolve(0x44), DCall::Char10(0x55, 0x61)],
        "type==10 → FUN_6f14afa0"
    );
    // type 其余：无字符调用直落尾
    let mut io2 = DispatchRec {
        resolve: VecDeque::from(vec![Some(UiObject {
            flags: 0,
            obj_type: 6,
            child_hwnd: 0x55,
        })]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io2, 0x66, &msg));
    assert_eq!(
        io2.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
    // 无对象：落尾
    let mut io3 = DispatchRec {
        resolve: VecDeque::from(vec![None]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io3, 0x66, &msg));
    assert_eq!(
        io3.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
}

/// VK_RETURN 激活路真：flags&0x40==0 ∧ type∈{6,10,0x10,0x14} ∧ 槽7 非 0 → 返 1
/// （raw typed-case `if (iVar2 != 0) return 1`）。
#[test]
fn dispatcher_return_activate_true() {
    for t in targets::ACTIVATE_TYPES {
        let mut io = DispatchRec {
            resolve: VecDeque::from(vec![Some(UiObject {
                flags: 0,
                obj_type: t,
                child_hwnd: 0x55,
            })]),
            activate: dq(vec![true]),
            dialog: true,
            ..Default::default()
        };
        let msg = keydown(vk::RETURN);
        assert!(ui_dispatch(&mut io, 0x66, &msg), "type {t:#x} 激活");
        assert_eq!(io.calls, vec![DCall::Resolve(0x44), DCall::Activate(t)]);
    }
}

/// 槽7 返 0：续落默认链（raw typed-case 无 return → 落 0x6f14e432）。
#[test]
fn dispatcher_return_activate_false_falls_to_tail() {
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(UiObject {
            flags: 0,
            obj_type: 6,
            child_hwnd: 0x55,
        })]),
        activate: dq(vec![false]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    let msg = keydown(vk::RETURN);
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls,
        vec![
            DCall::Resolve(0x44),
            DCall::Activate(6),
            DCall::Gate,
            DCall::Dialog(0x66)
        ]
    );
}

/// RETURN 激活守卫逐一：flags 位 0x40 置位/type 非激活集/无对象 → 不调槽7。
#[test]
fn dispatcher_return_guards() {
    let msg = keydown(vk::RETURN);
    // 位 0x40 置位（raw `test [edx+4],0x40 / jne 0x6f14e432`）
    let mut io = DispatchRec {
        resolve: VecDeque::from(vec![Some(UiObject {
            flags: 0x40,
            obj_type: 6,
            child_hwnd: 0x55,
        })]),
        activate: dq(vec![true]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(
        io.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
    // type 非激活集（跳表字节 1 路）
    let mut io2 = DispatchRec {
        resolve: VecDeque::from(vec![Some(UiObject {
            flags: 0,
            obj_type: 7,
            child_hwnd: 0x55,
        })]),
        activate: dq(vec![true]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io2, 0x66, &msg));
    assert_eq!(
        io2.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
    // 无对象
    let mut io3 = DispatchRec {
        resolve: VecDeque::from(vec![None]),
        gate: false,
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io3, 0x66, &msg));
    assert_eq!(
        io3.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)]
    );
}

/// TAB 修饰键三态路由全分支（raw 0x6f14e44c..0x6f14e48d）：
/// d8b0(0)真→bca0（真→1/假→尾）；d8b0(0)假→d8b0(2)（真→尾/假→d8b0(1)→d190）。
#[test]
fn dispatcher_tab_modifier_routes() {
    let msg = keydown(vk::TAB);
    // 列表路真
    let mut io = DispatchRec {
        gate: true,
        probes: dq(vec![true]),
        list: dq(vec![true]),
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(io.calls, vec![DCall::Gate, DCall::Probe(0), DCall::List]);
    // 列表路假 → 尾
    let mut io2 = DispatchRec {
        gate: true,
        probes: dq(vec![true]),
        list: dq(vec![false]),
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io2, 0x66, &msg));
    assert_eq!(
        io2.calls,
        vec![
            DCall::Gate,
            DCall::Probe(0),
            DCall::List,
            DCall::Dialog(0x66)
        ]
    );
    // 兄弟路真（探针序 0→2→1；d190 实参=探针1结果）
    let mut io3 = DispatchRec {
        gate: true,
        probes: dq(vec![false, false, true]),
        sibling: dq(vec![true]),
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io3, 0x66, &msg));
    assert_eq!(
        io3.calls,
        vec![
            DCall::Gate,
            DCall::Probe(0),
            DCall::Probe(2),
            DCall::Probe(1),
            DCall::Sibling(true)
        ],
        "raw lea ecx,[eax+1] → 探针 1 结果作 FUN_6f14d190 实参；返 1 无哔声"
    );
    // 兄弟路假 → 尾
    let mut io4 = DispatchRec {
        gate: true,
        probes: dq(vec![false, false, false]),
        sibling: dq(vec![false]),
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io4, 0x66, &msg));
    assert_eq!(
        io4.calls,
        vec![
            DCall::Gate,
            DCall::Probe(0),
            DCall::Probe(2),
            DCall::Probe(1),
            DCall::Sibling(false),
            DCall::Dialog(0x66)
        ]
    );
    // d8b0(2) 真 → 尾（列表/兄弟都不走）
    let mut io5 = DispatchRec {
        gate: true,
        probes: dq(vec![false, true]),
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io5, 0x66, &msg));
    assert_eq!(
        io5.calls,
        vec![
            DCall::Gate,
            DCall::Probe(0),
            DCall::Probe(2),
            DCall::Dialog(0x66)
        ]
    );
}

/// TAB 焦点门假/非 TAB+KEYDOWN：直落尾，零探针（raw `FUN_6f14b050` 假
/// `je 0x6f14e493`；cmp 0x9/cmp 0x100 不中同尾）。
#[test]
fn dispatcher_tab_gate_and_msg_guards() {
    let msg = keydown(vk::TAB);
    // 门假
    let mut io = DispatchRec {
        gate: false,
        probes: dq(vec![true]),
        dialog: true,
        ..Default::default()
    };
    assert!(ui_dispatch(&mut io, 0x66, &msg));
    assert_eq!(io.calls, vec![DCall::Gate, DCall::Dialog(0x66)]);
    // 门真但非 TAB 键
    let mut io2 = DispatchRec {
        gate: true,
        probes: dq(vec![true]),
        dialog: true,
        ..Default::default()
    };
    let msg2 = keydown(0x41);
    assert!(ui_dispatch(&mut io2, 0x66, &msg2));
    assert_eq!(io2.calls, vec![DCall::Gate, DCall::Dialog(0x66)]);
    // 门真 TAB 但非 KEYDOWN（消息=WM_CHAR）：先落 CHAR 块 resolve（无对象）
    // 再续落 RETURN/默认链——raw WM_CHAR 分支先行（0x6f14e396）
    let mut io3 = DispatchRec {
        gate: true,
        probes: dq(vec![true]),
        dialog: true,
        ..Default::default()
    };
    let msg3 = UiMsg {
        hwnd: 0x44,
        message: WM_CHAR,
        wparam: vk::TAB,
    };
    assert!(ui_dispatch(&mut io3, 0x66, &msg3));
    assert_eq!(
        io3.calls,
        vec![DCall::Resolve(0x44), DCall::Gate, DCall::Dialog(0x66)],
        "WM_CHAR 先解析（无对象落默认链），TAB 链不触发（非 KEYDOWN）"
    );
}

/// 默认尾：IsDialogMessageA(this+4 hwnd, msg) 返回值透传（raw `return BVar4`）。
#[test]
fn dispatcher_default_tail_passthrough() {
    for expected in [true, false] {
        let mut io = DispatchRec {
            gate: false,
            dialog: expected,
            ..Default::default()
        };
        let msg = UiMsg {
            hwnd: 0x44,
            message: 0x99,
            wparam: 0,
        };
        assert_eq!(ui_dispatch(&mut io, 0x66, &msg), expected);
        assert_eq!(io.calls, vec![DCall::Gate, DCall::Dialog(0x66)]);
    }
}

/// 跳表字节活档与激活集（E-0094 ④ 直读字节 + raw typed-case 互证）。
#[test]
fn dispatcher_jumptable_registry() {
    assert_eq!(
        targets::JUMPTABLE_INDEX_BYTES,
        [0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 0],
        "0x6f14e4ac 15 字节活档（索引=type-6，0=激活路）"
    );
    let active: Vec<u32> = (0u32..15)
        .filter(|i| targets::JUMPTABLE_INDEX_BYTES[*i as usize] == 0)
        .map(|i| i + 6)
        .collect();
    assert_eq!(active, targets::ACTIVATE_TYPES, "激活集==字节 0 位+6");
    assert_eq!(targets::ACTIVATE_TYPES, [6, 10, 0x10, 0x14]);
    for t in targets::ACTIVATE_TYPES {
        assert!(is_activate_type(t));
    }
    // 非激活与界外（raw 索引=type-6；ja 0xe 越界）
    for t in [0u32, 4, 5, 7, 8, 9, 11, 12, 13, 15, 17, 18, 19, 21, 0x100] {
        assert!(!is_activate_type(t), "type {t:#x} 非激活路");
    }
}

// ---------------------------------------------------------------------------
// CGlueMgr 投递链（E-0094 ①：槽14-24→槽4→槽5→观察者哈希）
// ---------------------------------------------------------------------------

fn glue_event(key: u32) -> GlueEvent {
    GlueEvent {
        key,
        ..Default::default()
    }
}

fn model_with(nodes: Vec<Vec<ObsNode>>) -> ObserverModel {
    ObserverModel {
        unlink_flag: false,
        guard: 1,
        refcount: 0,
        buckets: nodes,
        count: 1,
        handler_results: VecDeque::new(),
        calls: Vec::new(),
        self_deleted: false,
    }
}

/// 槽界：14..=24 共 11 别名 thunk，界外无（E-0094 ①）。
#[test]
fn glue_slot_bounds() {
    assert!(!is_deliver_slot(13));
    assert!(is_deliver_slot(14));
    assert!(is_deliver_slot(17));
    assert!(is_deliver_slot(24));
    assert!(!is_deliver_slot(25));
    assert_eq!(
        targets::DELIVER_SLOT_LAST - targets::DELIVER_SLOT_FIRST + 1,
        targets::DELIVER_SLOT_COUNT as u16
    );
    assert_eq!(targets::DELIVER_SLOT_COUNT, 11);
}

/// 别名路由：任一槽号丢入槽4 基体（宿主写回）→ 槽5（守卫/计数/派发/回落/
/// 归零自删全链，E-0094 ① `FUN_6f0991f0`/`FUN_6f0562e0`/`FUN_6f056300` 逐行）。
#[test]
fn glue_alias_routes_to_slot4_then_slot5() {
    for slot in [14u16, 17, 19, 24] {
        let mut m = model_with(vec![]);
        let mut ev = glue_event(0xAB);
        deliver_event(&mut m, slot, 0x77, &mut ev);
        assert_eq!(ev.host, 0x77, "槽4 基体 *(event+0xC)=宿主（槽 {slot}）");
        assert_eq!(
            m.calls,
            vec![
                ObsCall::Guard(true),
                ObsCall::RefInc,
                ObsCall::Walk(0xAB),
                ObsCall::RefDec(0),
                ObsCall::SelfDelete,
            ],
            "槽5 全链（计数 0→1→0 归零自删）"
        );
        assert!(m.self_deleted);
    }
}

/// 槽5 守卫 0：返 0 零副作用（raw `if (in_ECX[2] != 0)` 否分支）。
#[test]
fn glue_slot5_guard_fail() {
    let mut m = model_with(vec![]);
    m.guard = 0;
    let mut ev = glue_event(1);
    assert!(!slot5_dispatch_base(&mut m, 1, &mut ev));
    assert_eq!(m.calls, vec![ObsCall::Guard(false)]);
    assert_eq!(m.refcount, 0);
    assert!(!m.self_deleted);
}

/// 引用计数持有：回落非零不自删（raw `if (*piVar1 == 0)` 才析构）。
#[test]
fn glue_slot5_refcount_hold_no_delete() {
    let mut m = model_with(vec![]);
    m.refcount = 2;
    let mut ev = glue_event(5);
    assert!(!slot5_dispatch_base(&mut m, 5, &mut ev));
    assert_eq!(
        m.calls,
        vec![
            ObsCall::Guard(true),
            ObsCall::RefInc,
            ObsCall::Walk(5),
            ObsCall::RefDec(2)
        ]
    );
    assert!(!m.self_deleted, "回落至 2 非零，不自删");
}

/// 派发值透传：槽5 返回观察者遍历结果（raw `return uVar2`）。
#[test]
fn glue_slot5_returns_walk_result() {
    let node = ObsNode {
        key: 0xAB,
        value: 0xCD,
        handler: Some(9),
    };
    let mut m = model_with(vec![vec![], vec![], vec![], vec![node]]); // 桶数=4
    m.handler_results = VecDeque::from(vec![HandlerOutcome::Done(true)]);
    let mut ev = glue_event(0xAB); // 0xAB & 3 == 3
    assert!(slot5_dispatch_base(&mut m, 0xAB, &mut ev));
    assert_eq!(ev.key, 0xCD, "命中回写 *(event+0x8)=节点+0xC 值");
    assert!(m.calls.contains(&ObsCall::Handler(9)));

    let mut m2 = model_with(vec![vec![], vec![], vec![], vec![node]]);
    m2.handler_results = VecDeque::from(vec![HandlerOutcome::Done(false)]);
    let mut ev2 = glue_event(0xAB);
    assert!(
        !slot5_dispatch_base(&mut m2, 0xAB, &mut ev2),
        "回调 0 → 派发值 0"
    );
}

/// 桶索引=键&(掩码-1)：不命中桶零调用（raw `*(桶表 + ((键&(掩码-1)))*4)`）。
#[test]
fn glue_bucket_index_and_miss() {
    let node = ObsNode {
        key: 0xAB,
        value: 1,
        handler: Some(3),
    };
    let mut m = model_with(vec![vec![], vec![], vec![], vec![node]]);
    let mut ev = glue_event(0xAA); // 0xAA & 3 == 2 ≠ 3
    assert!(!slot5_dispatch_base(&mut m, 0xAA, &mut ev));
    assert!(
        !m.calls.contains(&ObsCall::Handler(3)),
        "键落桶 2，节点在桶 3"
    );
    assert_eq!(ev.key, 0xAA, "未命中不回写");
}

/// 非中断遍历：同桶两命中节点逐个回调（raw do-while 无 break）。
#[test]
fn glue_walk_does_not_break_on_hit() {
    let n1 = ObsNode {
        key: 7,
        value: 11,
        handler: Some(1),
    };
    let n2 = ObsNode {
        key: 7,
        value: 22,
        handler: Some(2),
    };
    let mut m = model_with(vec![vec![n1, n2]]); // 桶数=1，索引恒 0
    m.handler_results = VecDeque::from(vec![
        HandlerOutcome::Done(false),
        HandlerOutcome::Done(true),
    ]);
    let mut ev = glue_event(7);
    assert!(slot5_dispatch_base(&mut m, 7, &mut ev));
    assert_eq!(
        m.calls[2..5],
        [ObsCall::Walk(7), ObsCall::Handler(1), ObsCall::Handler(2)],
        "首回调 0 不中断，续走次节点"
    );
    assert_eq!(ev.key, 22, "末次命中回写");
}

/// 消亡节点（handler 空）旗标两态：旗标 1 摘链+释放（`FUN_6f04d1f0`）且续走；
/// 旗标 0 保留跳过。
#[test]
fn glue_dying_node_flag_states() {
    let dying = ObsNode {
        key: 7,
        value: 0,
        handler: None,
    };
    let live = ObsNode {
        key: 7,
        value: 9,
        handler: Some(4),
    };
    // 旗标 1：摘链释放后续走命中
    let mut m = model_with(vec![vec![dying, live]]);
    m.unlink_flag = true;
    m.handler_results = VecDeque::from(vec![HandlerOutcome::Done(true)]);
    let mut ev = glue_event(7);
    assert!(slot5_dispatch_base(&mut m, 7, &mut ev));
    assert!(m.calls.contains(&ObsCall::Unlink));
    assert!(m.calls.contains(&ObsCall::NodeFree));
    assert!(m.calls.contains(&ObsCall::Handler(4)));
    assert_eq!(m.buckets[0].len(), 1, "消亡节点已移除");
    // 旗标 0：保留跳过（raw `if (*local_1c != '\x01') goto LAB_6f05646a` 前进），
    // 续走仍命中 live 节点并回调
    let mut m2 = model_with(vec![vec![dying, live]]);
    m2.unlink_flag = false;
    let mut ev2 = glue_event(7);
    assert!(
        !slot5_dispatch_base(&mut m2, 7, &mut ev2),
        "回调脚本空 → 派发值 0"
    );
    assert!(!m2.calls.contains(&ObsCall::Unlink));
    assert!(!m2.calls.contains(&ObsCall::NodeFree));
    assert_eq!(m2.buckets[0].len(), 2, "旗标 0 保留节点");
    assert!(
        m2.calls.contains(&ObsCall::Handler(4)),
        "消亡节点保留不拦截遍历，live 节点仍命中回调"
    );
}

/// 收尾重排条件：旗标 0 ∧ 计数增长（回调重入注册）→ `FUN_6f055fd0`；
/// 旗标 1 抑制；无增长不触发（raw `(*local_1c=='\0') && 快照<当前`）。
#[test]
fn glue_regrow_conditions() {
    let node = ObsNode {
        key: 3,
        value: 1,
        handler: Some(5),
    };
    let mut m = model_with(vec![vec![node]]);
    m.unlink_flag = false;
    m.handler_results = VecDeque::from(vec![HandlerOutcome::ReenterRegister(true)]);
    let mut ev = glue_event(3);
    assert!(slot5_dispatch_base(&mut m, 3, &mut ev));
    assert!(m.calls.contains(&ObsCall::Regrow), "计数 1→2 增长触发重排");

    // 旗标 1：不重排
    let mut m2 = model_with(vec![vec![node]]);
    m2.unlink_flag = true;
    m2.handler_results = VecDeque::from(vec![HandlerOutcome::ReenterRegister(true)]);
    let mut ev2 = glue_event(3);
    assert!(slot5_dispatch_base(&mut m2, 3, &mut ev2));
    assert!(!m2.calls.contains(&ObsCall::Regrow));

    // 无增长：不重排
    let mut m3 = model_with(vec![vec![node]]);
    m3.unlink_flag = false;
    m3.handler_results = VecDeque::from(vec![HandlerOutcome::Done(true)]);
    let mut ev3 = glue_event(3);
    assert!(slot5_dispatch_base(&mut m3, 3, &mut ev3));
    assert!(!m3.calls.contains(&ObsCall::Regrow));
}

// ---------------------------------------------------------------------------
// 锚面（raw 逐值防漂移）
// ---------------------------------------------------------------------------

#[test]
fn target_anchors_match_registry() {
    // 泵（E-0087 ②）
    assert_eq!(targets::PUMP_LOOP, 0x6F15_336E);
    assert_eq!(targets::PUMP_SPAN_END, 0x6F15_347E);
    assert_eq!(targets::PEEK_MESSAGE, 0x6F94_E884);
    assert_eq!(targets::GET_MESSAGE, 0x6F94_E850);
    assert_eq!(targets::TRANSLATE_MESSAGE, 0x6F94_E854);
    assert_eq!(targets::DISPATCH_MESSAGE, 0x6F94_E858);
    assert_eq!(targets::EXIT_PAIR_HEAD, 0x6FBD_AB7C);
    assert_eq!(targets::EXIT_PAIR_TAIL, 0x6FBD_AB78);
    assert_eq!(targets::QUIT_STATE_SLOT, 0xE);
    assert_eq!(targets::PEEK_FLAGS, 0);
    assert_eq!(targets::IDLE_FLAG, 0x6FB6_73EC);
    assert_eq!(targets::IDLE_PROBE, 0x6F15_5870);
    assert_eq!(targets::IDLE_WORK_A, 0x6F15_52E0);
    assert_eq!(targets::IDLE_WORK_B, 0x6F15_5860);
    assert_eq!(targets::PUMP_TAIL_PRE, 0x6F15_36D0);
    assert_eq!(targets::PUMP_TAIL_HOST, 0x6F15_35A0);
    assert_eq!(targets::PUMP_TAIL_PRE_ECX, 3);
    // 预滤（E-0094 ③ + e94a raw）
    assert_eq!(targets::ENGINE_PREFILTER, 0x6F14_DB00);
    assert_eq!(targets::PREFILTER_TOTAL_GATE, 0x6FBD_A9C8);
    assert_eq!(targets::PREFILTER_ACCEL_ENABLE, 0x6FB6_6FA4);
    assert_eq!(targets::PREFILTER_ACCEL_COUNT, 0x6FBD_A9E4);
    assert_eq!(targets::PREFILTER_ACCEL_TABLE, 0x6FBD_A9E8);
    assert_eq!(targets::PREFILTER_SINK_COUNT, 0x6FBD_A9D4);
    assert_eq!(targets::PREFILTER_RELAY_HWND, 0x6FBD_A9A8);
    assert_eq!(targets::ACCEL_ITEM_HWND, 0x10);
    assert_eq!(targets::ACCEL_ITEM_HACCTABLE, 0x18);
    assert_eq!(targets::RELAY_MSG, 0x407);
    assert_eq!(targets::PREFILTER_FOCUS_QUERY, 0x6F14_D670);
    assert_eq!(targets::PREFILTER_ALT_A, 0x6F15_1F90);
    assert_eq!(targets::PREFILTER_ALT_B, 0x6F14_A790);
    assert_eq!(targets::PREFILTER_ALT_B_ARG, 0x10);
    assert_eq!(targets::PREFILTER_ALT_C, 0x6F14_A0E0);
    // 分发器（E-0087 ① + E-0094 ④⑤）
    assert_eq!(targets::UI_DISPATCHER, 0x6F14_E350);
    assert_eq!(targets::HWND_RESOLVER, 0x6F14_9710);
    assert_eq!(targets::ESC_CHAIN, 0x6F14_B7C0);
    assert_eq!(targets::CHAR_TYPE4, 0x6F14_AF70);
    assert_eq!(targets::CHAR_TYPE10, 0x6F14_AFA0);
    assert_eq!(targets::MESSAGE_BEEP, 0x6F14_D370);
    assert_eq!(targets::TAB_FOCUS_GATE, 0x6F14_B050);
    assert_eq!(targets::MODIFIER_PROBE, 0x6F14_D8B0);
    assert_eq!(targets::LIST_FOCUS_STEP, 0x6F14_BCA0);
    assert_eq!(targets::SIBLING_TAB_WALK, 0x6F14_D190);
    assert_eq!(targets::GWL_ID, -0x10);
    assert_eq!(targets::JUMPTABLE_INDEX_TABLE, 0x6F14_E4AC);
    assert_eq!(targets::JUMPTABLE, 0x6F14_E4A4);
    assert_eq!(targets::ACTIVATE_ROUTE, 0x6F14_E427);
    assert_eq!(targets::DEFAULT_ROUTE, 0x6F14_E432);
    assert_eq!(targets::OBJ_FLAGS_FIELD, 0x4);
    assert_eq!(targets::OBJ_TYPE_FIELD, 0x10);
    assert_eq!(targets::OBJ_CHILD_HWND_FIELD, 0x14);
    assert_eq!(targets::OBJ_FLAGS_NO_ACTIVATE, 0x40);
    // 投递链（E-0094 ①）
    assert_eq!(targets::SLOT4_DELIVER, 0x6F09_91F0);
    assert_eq!(targets::SLOT5_DISPATCH, 0x6F05_6300);
    assert_eq!(targets::SLOT_DISPATCH_HELPER, 0x6F05_62E0);
    assert_eq!(targets::OBSERVER_WALK, 0x6F05_6340);
    assert_eq!(targets::OBSERVER_REGROW, 0x6F05_5FD0);
    assert_eq!(targets::NODE_FREE, 0x6F04_D1F0);
    assert_eq!(targets::HANDLER_VT_SLOT3, 0xC);
    assert_eq!(targets::SLOT4_VT_OFFSET, 0x10);
    assert_eq!(targets::SLOT5_VT_OFFSET, 0x14);
    assert_eq!(targets::EVENT_KEY_FIELD, 0x8);
    assert_eq!(targets::EVENT_HOST_FIELD, 0xC);
    assert_eq!(targets::EVENT_MASK_FIELD, 0x14);
    assert_eq!(targets::EVENT_X_FIELD, 0x24);
    assert_eq!(targets::EVENT_Y_FIELD, 0x28);
    // 键值与消息对照（公开 SDK 值；raw 字面）
    assert_eq!(vk::TAB, 0x09);
    assert_eq!(vk::RETURN, 0x0D);
    assert_eq!(vk::ESCAPE, 0x1B);
    assert_eq!(vk::DELETE, 0x2E);
    assert_eq!(WM_CHAR, 0x0102);
    assert_eq!(wmsg::WM_KEYDOWN, 0x0100, "复用 wndproc::msg 常量不重造");
}
