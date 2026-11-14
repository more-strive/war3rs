//! E-0104/E-0174 证据检查：泵 Recording 后端契约（`window::recording::
//! RecordingPump`）+ 引擎输入回调→环形队列→泵退出对闭环集成。
//!
//! 期望值取自 docs/evidence/e0104.md 泵循环逐分支（E-0087 ②汇编）与
//! e0174.md D7（压入体=填充界唯一推进方），不从实现输出倒推。
//! 默认档全走 Recording 后端；win32 真后端仅 feature 门内形状测试
//! （运行期窗口验证沿留 E-0078 未决④）。

use war3::window::input_wndproc::{engine_input_wndproc, EngineInputState, EngineWndprocIo};
use war3::window::pump::{run_pump, PumpHost, PumpOutcome, RingLog16, UiMsg};
use war3::window::recording::{PumpCall, RecordingPump};

fn msg() -> UiMsg {
    UiMsg {
        hwnd: 0x111,
        message: 0x20,
        wparam: 0,
    }
}

/// 零值消息（peek/get 未注入时的占位）。
fn blank_msg() -> UiMsg {
    UiMsg {
        hwnd: 0,
        message: 0,
        wparam: 0,
    }
}

/// ① 净分派环：Peek→入口对查→Get→预滤0→复查→Translate→Dispatch→复查→
/// 复Peek→复查→空闲收尾（E-0104 循环拓扑：回环目标=pending 测试）。
#[test]
fn recording_pump_net_dispatch_cycle() {
    let mut host = RecordingPump::net_dispatch(msg());
    let mut m = blank_msg();
    let out = run_pump(&mut host, &mut m);
    assert_eq!(out, PumpOutcome::Idle);
    assert_eq!(out.raw_return(), 0);
    assert_eq!(m.message, 0x20, "get 消费弹出消息");
    assert_eq!(
        host.calls,
        vec![
            PumpCall::Peek(true),
            PumpCall::ExitPair(false),
            PumpCall::Get(true),
            PumpCall::Prefilter(false),
            PumpCall::ExitPair(false),
            PumpCall::Translate,
            PumpCall::Dispatch { message: 0x20 },
            PumpCall::ExitPair(false),
            PumpCall::Peek(false),
            PumpCall::ExitPair(false),
            PumpCall::IdleGate(false),
        ],
        "净分派环调用序（含无探针短路：门关不查探针）"
    );
    assert_eq!(host.tail_count, 0);
    assert_eq!(host.quit_state, None);
}

/// ② WM_QUIT：Get==0 → 态槽 0xE → 返 1（raw 0x6f153441）。
#[test]
fn recording_pump_quit_writes_state_slot() {
    let mut host = RecordingPump::default();
    host.peek_script.push_back(true);
    host.get_script.push_back(false);
    let out = run_pump(&mut host, &mut blank_msg());
    assert_eq!(out, PumpOutcome::Quit);
    assert_eq!(out.raw_return(), 1);
    assert_eq!(host.quit_state, Some(0xE), "态槽值 0xE");
    assert_eq!(host.calls.last(), Some(&PumpCall::QuitState(0xE)));
}

/// ③ 预滤消费：直落尾（无 Translate/Dispatch、无复查——raw 0x6f1533c6
/// jne 直达）。
#[test]
fn recording_pump_prefilter_consume_skips_translate() {
    let mut host = RecordingPump::default();
    host.peek_script.push_back(true);
    host.get_script.push_back(true);
    host.prefilter_script.push_back(true);
    let out = run_pump(&mut host, &mut blank_msg());
    assert_eq!(out, PumpOutcome::ExitTail);
    assert_eq!(host.tail_count, 1);
    assert_eq!(
        host.calls,
        vec![
            PumpCall::Peek(true),
            PumpCall::ExitPair(false),
            PumpCall::Get(true),
            PumpCall::Prefilter(true),
            PumpCall::ExitTail,
        ],
        "预滤消费=最近出口"
    );
}

/// ④ Dispatch 后退出对失配：尾序前无复探询（E-0104 勘误③：复查四处拓扑）。
#[test]
fn recording_pump_pair_mismatch_after_dispatch() {
    let mut host = RecordingPump::default();
    host.peek_script.push_back(true);
    host.get_script.push_back(true);
    // 对查序：入口(false)→预滤后(false)→Dispatch 后(true)
    host.pair_script.extend([false, false, true]);
    let out = run_pump(&mut host, &mut blank_msg());
    assert_eq!(out, PumpOutcome::ExitTail);
    assert_eq!(
        host.calls,
        vec![
            PumpCall::Peek(true),
            PumpCall::ExitPair(false),
            PumpCall::Get(true),
            PumpCall::Prefilter(false),
            PumpCall::ExitPair(false),
            PumpCall::Translate,
            PumpCall::Dispatch { message: 0 },
            PumpCall::ExitPair(true),
            PumpCall::ExitTail,
        ],
        "Dispatch 后失配：尾序前无复探询"
    );
}

/// ⑤ 空闲链：门开∧探针非零→双工作体；门关短路（E-0117 事实③）。
#[test]
fn recording_pump_idle_chain() {
    let mut host = RecordingPump::default();
    host.idle_gate_open = true;
    host.idle_probe_fires = true;
    let out = run_pump(&mut host, &mut blank_msg());
    assert_eq!(out, PumpOutcome::Idle);
    assert_eq!(
        host.calls,
        vec![
            PumpCall::Peek(false),
            PumpCall::ExitPair(false),
            PumpCall::IdleGate(true),
            PumpCall::IdleProbe(true),
            PumpCall::IdleWork,
        ]
    );
    // 探针零：仅探针一步，无工作体
    let mut host2 = RecordingPump::default();
    host2.idle_gate_open = true;
    host2.idle_probe_fires = false;
    let out2 = run_pump(&mut host2, &mut blank_msg());
    assert_eq!(out2, PumpOutcome::Idle);
    assert_eq!(
        host2.calls.last(),
        Some(&PumpCall::IdleProbe(false)),
        "探针零短路"
    );
}

// ---------------------------------------------------------------------------
// 闭环集成：引擎 wndproc 压入 → 泵退出对 → 弹出（E-0174 D7 压入体=
// 填充界唯一推进方 × E-0104 泵读侧）
// ---------------------------------------------------------------------------

#[derive(Default)]
struct NoIo {
    def: Vec<(u32, u32, u32, u32)>,
}

impl EngineWndprocIo for NoIo {
    fn get_cursor_pos(&mut self) -> (i32, i32) {
        (0, 0)
    }
    fn screen_to_client(&mut self, _: u32, x: i32, y: i32) -> (i32, i32) {
        (x, y)
    }
    fn set_cursor_pos(&mut self, _: i32, _: i32) {}
    fn set_capture(&mut self, _: u32) {}
    fn release_capture(&mut self) {}
    fn focus_window_rect(&mut self) -> (i32, i32, i32, i32) {
        (0, 0, 0, 0)
    }
    fn get_acp(&mut self) -> u32 {
        0
    }
    fn modifier_probe(&mut self) -> bool {
        false
    }
    fn def_window_proc(&mut self, hwnd: u32, msg: u32, w: u32, l: u32) -> u32 {
        self.def.push((hwnd, msg, w, l));
        0
    }
    fn input_sink(&mut self, _: u32, _: u32) -> u32 {
        0
    }
}

/// 泵宿主适配：Recording 后端委托 + 环/空闲门引擎态承载（Win32Pump 同
/// 形状的默认档等价物——win32 真后端见 ⑧）。
struct RingPumpHost {
    rec: RecordingPump,
    ring: RingLog16,
    idle_gate: u32,
}

impl PumpHost for RingPumpHost {
    fn peek(&mut self, m: &mut UiMsg) -> bool {
        self.rec.peek(m)
    }
    fn get(&mut self, m: &mut UiMsg) -> bool {
        self.rec.get(m)
    }
    fn translate(&mut self, m: &UiMsg) {
        self.rec.translate(m);
    }
    fn dispatch(&mut self, m: &UiMsg) {
        self.rec.dispatch(m);
    }
    fn prefilter(&mut self, m: &mut UiMsg) -> bool {
        self.rec.prefilter(m)
    }
    fn exit_pair_changed(&mut self) -> bool {
        self.ring.read_cursor != self.ring.fill_bound
    }
    fn write_quit_state(&mut self, v: u32) {
        self.rec.write_quit_state(v);
    }
    fn idle_gate_open(&mut self) -> bool {
        self.idle_gate == 0
    }
    fn idle_probe(&mut self) -> bool {
        true
    }
    fn idle_work(&mut self) {
        self.rec.idle_work();
    }
    fn exit_tail(&mut self) {
        self.rec.exit_tail();
    }
}

/// ⑥ 闭环一：WM_CLOSE 入队 → 泵入口对查即失配 → 尾序出环 → 弹出原记录。
#[test]
fn closed_loop_wndproc_push_drives_pump_exit() {
    let mut st = EngineInputState::default();
    let mut io = NoIo::default();
    engine_input_wndproc(&mut io, &mut st, 0x1234, 0x0010, 0, 0); // WM_CLOSE
    assert!(!st.ring.is_empty(), "入队后环非空");

    let mut host = RingPumpHost {
        rec: RecordingPump::default(),
        ring: st.ring.clone(),
        idle_gate: 1,
    };
    let out = run_pump(&mut host, &mut blank_msg());
    assert_eq!(
        out,
        PumpOutcome::ExitTail,
        "入口对查失配即出环（raw 0x6f15338b）"
    );
    assert_eq!(out.raw_return(), 1);
    assert_eq!(host.rec.tail_count, 1);
    // 弹出=wndproc 压入的五字段原记录
    assert_eq!(host.ring.pop(), Some([0x1234, 0x10, 0, 0, 0]));
    assert!(host.ring.is_empty(), "弹出后空");
    // 空环后泵可再入（对查相等）
    host.rec.pair_script.clear();
    let out2 = run_pump(&mut host, &mut blank_msg());
    assert_eq!(out2, PumpOutcome::Idle, "空环→空闲路（门 1 关→无工作体）");
}

/// ⑦ 闭环二：WM_ACTIVATEAPP 失活写空闲门 0 → 泵空闲链开门（写方=读方
/// 闭环，E-0104 未决③/E-0174 D7 0x1c 行）。
#[test]
fn closed_loop_activation_controls_idle_gate() {
    let mut st = EngineInputState {
        idle_gate: 1,
        ..Default::default()
    };
    let mut io = NoIo::default();
    engine_input_wndproc(&mut io, &mut st, 0x1234, 0x001C, 0, 0); // 失活
    assert_eq!(st.idle_gate, 0);

    let mut host = RingPumpHost {
        rec: RecordingPump::default(),
        ring: st.ring.clone(),
        idle_gate: st.idle_gate,
    };
    let out = run_pump(&mut host, &mut blank_msg());
    assert_eq!(out, PumpOutcome::Idle);
    assert!(
        host.rec
            .calls
            .iter()
            .any(|c| matches!(c, PumpCall::IdleWork)),
        "失活→门 0→空闲链走双工作体（节流兜底）"
    );
    // 激活（wparam=1）→ 门 1 → 链短路
    engine_input_wndproc(&mut io, &mut st, 0x1234, 0x001C, 1, 0);
    let mut host2 = RingPumpHost {
        rec: RecordingPump::default(),
        ring: st.ring.clone(),
        idle_gate: st.idle_gate,
    };
    let out2 = run_pump(&mut host2, &mut blank_msg());
    assert_eq!(out2, PumpOutcome::Idle);
    assert!(
        !host2
            .rec
            .calls
            .iter()
            .any(|c| matches!(c, PumpCall::IdleWork)),
        "激活→门 1→整链跳过"
    );
}

/// ⑧ win32 真后端形状（feature 门内；零 FFI 调用——运行期窗口验证沿留）。
#[cfg(feature = "win32")]
#[test]
fn win32_pump_shape() {
    let mut p = war3::window::win32::Win32Pump::new();
    assert!(!p.exit_pair_changed(), "空环对查相等");
    assert!(p.idle_gate_open(), "门 0=开（DAT_6fb673ec 语义）");
    assert_eq!(p.quit_state, None);
    // 压入后对查失配（与 ⑥ 同形状）
    p.ring.push_record([1, 2, 3, 4, 5]);
    assert!(p.exit_pair_changed());
    // 预滤缺省关（总门 0 → 返 0，零 FFI）
    let mut m = blank_msg();
    assert!(!p.prefilter(&mut m));
}

/// 默认档 Win32Pump 占位（非 win32 feature：类型在位不可构造语义面）。
#[cfg(not(feature = "win32"))]
#[test]
fn win32_pump_stub_present() {
    // 占位类型编译在位即契约成立（真后端 feature 门内，E-0078 先例）
    let _ = std::marker::PhantomData::<war3::window::win32::Win32Pump>;
}
