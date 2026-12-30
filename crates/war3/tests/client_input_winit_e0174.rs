//! P1 客户端窗口输入面验收（2026-11-16，纯消费零新取证；任务记录
//! `.zcode/plans/plan-p1-client-input-20261116.md`）。
//!
//! - **面一（窗口层记录后端等价对拍）**：`EngineWndprocIo` 记录实现驱动
//!   引擎输入 wndproc（E-0174 D7）→ `RingLog16` 记录 → `normalize_ring`
//!   ↔ winit 宿主构造器（`host_*` 单一源）逐字段相等——两输入通道同语义。
//! - **面二（映射核）**：`WinitInputHost` 键/修饰键/鼠标/滚轮/焦点/关闭
//!   映射核+审计计数（未映射键/不支持事件零伪造）。
//! - **面三（headless 输入序列全链）**：Booty Bay 真档 + FrameDriver：
//!   focus→移动→鼠标→滚轮=Noted 注记；Space press→release（open 门）=
//!   暂停命令对；blocked 门=ActivateBlocked 零命令；再激活=恢复。
//!
//! 边界（勿越）：鼠标/滚轮/字符/IME/焦点族=结构化 Unknown 去向注记
//! （E-0101⑥ 反证）；修饰键=活读快照非命令位（E-0117④）；本套件不宣称
//! 可玩。语料门：war3.mpq 缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::frame_driver::FrameDriver;
use war3::game_input::source::{
    host_close, host_focus, host_mouse_button, host_mouse_move, host_wheel, normalize_ring,
    HostMouseButton, InputOrigin, NormalizedInput,
};
use war3::game_input::winit_host::{
    mouse_button_of, vk_of, wheel_delta_from_lines, WinitInputHost,
};
use war3::game_input::{BusLedgerRow, KeyKind, ModifierSnapshot, ACTIVATE_GATE_OPEN};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::glue::evtrt::ActivateGate;
use war3::netcmd::SendGateReadings;
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::tick_runtime::WorldTickHost;
use war3::window::input_wndproc::{engine_input_wndproc, EngineInputState, EngineWndprocIo};
use war3::worldstart::WorldStartHost;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const HWND: u32 = 0x1234;

/// 激活门 blocked 读数（flags 0x40=RETURN 不激活位，E-0094④；本入口无
/// glue 焦点面的诚实缺省——game_client `--activate-gate` 同源）。
const GATE_BLOCKED: ActivateGate = ActivateGate {
    flags: 0x40,
    obj_type: 10,
};

/// 记录 IO：OS 查询读数注入 + 调用落档（window_input_wndproc_e0174 同形
/// 精简版）。
#[derive(Default)]
struct RecIo {
    cursor: (i32, i32),
    client: (i32, i32),
    captures: Vec<u32>,
    releases: usize,
}

impl EngineWndprocIo for RecIo {
    fn get_cursor_pos(&mut self) -> (i32, i32) {
        self.cursor
    }
    fn screen_to_client(&mut self, _hwnd: u32, _x: i32, _y: i32) -> (i32, i32) {
        self.client
    }
    fn set_cursor_pos(&mut self, _x: i32, _y: i32) {}
    fn set_capture(&mut self, hwnd: u32) {
        self.captures.push(hwnd);
    }
    fn release_capture(&mut self) {
        self.releases += 1;
    }
    fn focus_window_rect(&mut self) -> (i32, i32, i32, i32) {
        (0, 0, 1600, 1200)
    }
    fn get_acp(&mut self) -> u32 {
        936
    }
    fn modifier_probe(&mut self) -> bool {
        false
    }
    fn def_window_proc(&mut self, _hwnd: u32, _msg: u32, _wparam: u32, _lparam: u32) -> u32 {
        0
    }
    fn input_sink(&mut self, _wparam: u32, _lparam: u32) -> u32 {
        0
    }
}

/// wndproc 单消息驱动（记录后端口径）。
fn run(msg: u32, wparam: u32, lparam: u32, st: &mut EngineInputState, io: &mut RecIo) -> u32 {
    engine_input_wndproc(io, st, HWND, msg, wparam, lparam)
}

/// Win32 lParam 打包（x=LOWORD、y=HIWORD，带符号语义由归一化侧解）。
fn lparam(x: i32, y: i32) -> u32 {
    ((y as u16 as u32) << 16) | (x as u16 as u32)
}

// ===== 面一：窗口层记录后端等价对拍 =====

/// 鼠标八键族：wndproc 环记录归一化 ↔ 宿主构造器逐字段相等（掩码位经
/// `mouse_button_gate` 单一源：Left=1/Right=4/Middle=2/X1=8/X2=0x10）；
/// winit 键投影表同断言。按下类 SetCapture/抬起类 ReleaseCapture 顺带核。
#[test]
fn mouse_family_wndproc_ring_equivalence() {
    let cases = [
        (
            HostMouseButton::Left,
            MouseButton::Left,
            0x201u32,
            0x202u32,
            0i16,
            1u32,
        ),
        (
            HostMouseButton::Right,
            MouseButton::Right,
            0x204,
            0x205,
            0,
            4,
        ),
        (
            HostMouseButton::Middle,
            MouseButton::Middle,
            0x207,
            0x208,
            0,
            2,
        ),
        (HostMouseButton::X1, MouseButton::Back, 0x20B, 0x20C, 1, 8),
        (
            HostMouseButton::X2,
            MouseButton::Forward,
            0x20B,
            0x20C,
            2,
            0x10,
        ),
    ];
    for (host_btn, winit_btn, down, up, hi, mask) in cases {
        assert_eq!(mouse_button_of(winit_btn), host_btn, "winit 键投影");
        for (pressed, msg) in [(true, down), (false, up)] {
            let mut st = EngineInputState::default();
            let mut io = RecIo::default();
            // lParam 打包：左/中/右=LOWORD x+HIWORD y；X 族=LOWORD x+HIWORD
            // 指示位（公开 SDK——XBUTTON 族 lParam 无 y 坐标域）。
            let lp = if hi == 0 {
                lparam(30, 40)
            } else {
                ((hi as u16 as u32) << 16) | 30
            };
            let ret = run(msg, 0, lp, &mut st, &mut io);
            // 0x20B/0x20C=X 键特路返 1，余返 0（E-0174 D7 转录）。
            let want_ret = if msg == 0x20B || msg == 0x20C { 1 } else { 0 };
            assert_eq!(ret, want_ret, "msg={msg:#x} 返回值");
            let rec = st.ring.pop().expect("环内恰一条记录");
            let want_y = if hi == 0 { 40 } else { hi as i32 };
            assert_eq!(
                normalize_ring(&rec),
                host_mouse_button(host_btn, pressed, 30, want_y),
                "msg={msg:#x} 归一化等价"
            );
            assert_eq!(rec, [HWND, msg, 30, want_y as u32, 0], "入队五字段字面");
            assert_eq!(st.button_mask, if pressed { mask } else { 0 });
        }
    }
    // 捕获面：按下类 SetCapture（掩码原为零）/抬起清零后 ReleaseCapture。
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    run(0x201, 0, lparam(1, 2), &mut st, &mut io);
    run(0x202, 0, lparam(1, 2), &mut st, &mut io);
    assert_eq!(io.captures, vec![HWND]);
    assert_eq!(io.releases, 1);
}

/// 移动（绝对模式）+滚轮+关闭：wndproc 环归一化 ↔ 宿主构造器等价。
#[test]
fn move_wheel_close_wndproc_ring_equivalence() {
    // 移动：绝对模式（mouse_mode_gate=0）——ScreenToClient 读数入队。
    let mut st = EngineInputState::default();
    let mut io = RecIo {
        cursor: (311, 107),
        client: (311, 107),
        ..RecIo::default()
    };
    run(0x200, 0, 0, &mut st, &mut io);
    let rec = st.ring.pop().unwrap();
    assert_eq!(
        normalize_ring(&rec),
        host_mouse_move(311, 107),
        "绝对模式移动等价"
    );
    // 滚轮：f2=x、f3=delta（sext 对）。
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    run(0x20A, 0, lparam(5, -120), &mut st, &mut io);
    let rec = st.ring.pop().unwrap();
    assert_eq!(normalize_ring(&rec), host_wheel(5, -120), "滚轮等价");
    assert_eq!(wheel_delta_from_lines(-1.0), -120, "档位换算=±WHEEL_DELTA");
    // 关闭：WM_CLOSE 形态。
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    assert_eq!(run(0x10, 0, 0, &mut st, &mut io), 0);
    let rec = st.ring.pop().unwrap();
    assert_eq!(normalize_ring(&rec), host_close(), "关闭等价");
}

/// 焦点对：WM_ACTIVATEAPP=空闲门写（无环记录）+WM_ACTIVATE=掩码清+环
/// FocusChange——宿主构造器共发对 [`host_focus`] 两支同语义。
#[test]
fn focus_pair_wndproc_state_equivalence() {
    // 激活：wparam=1 → idle_gate=1。
    let mut st = EngineInputState {
        button_mask: 0x5,
        ..EngineInputState::default()
    };
    let mut io = RecIo::default();
    run(0x1C, 1, 0, &mut st, &mut io);
    assert_eq!(st.idle_gate, 1, "WM_ACTIVATEAPP 写 wparam");
    assert!(st.ring.is_empty(), "无环记录");
    // WM_ACTIVATE：掩码清+环 FocusChange。
    run(0x06, 1, 0, &mut st, &mut io);
    assert_eq!(st.button_mask, 0, "掩码清零");
    let rec = st.ring.pop().unwrap();
    assert_eq!(normalize_ring(&rec), NormalizedInput::FocusChange);
    // 宿主共发对（公开 SDK 两消息同到）：两支逐一等价。
    assert_eq!(
        host_focus(true),
        [
            NormalizedInput::FocusChange,
            NormalizedInput::FocusApp { idle_gate: 1 }
        ]
    );
    assert_eq!(
        host_focus(false),
        [
            NormalizedInput::FocusChange,
            NormalizedInput::FocusApp { idle_gate: 0 }
        ]
    );
}

// ===== 面二：WinitInputHost 映射核 =====

/// 键核：VK 转写（已证面孔+字母数字恒等域）+修饰键双写+未映射计数不进环。
#[test]
fn winit_host_key_cores_and_unrouted() {
    let mut h = WinitInputHost::new();
    // 已证面孔：Space press（引擎码=key_gate 单一源）。
    h.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Pressed,
        false,
    );
    assert_eq!(
        h.pending()[0].normalized,
        NormalizedInput::Key {
            vk: 0x20,
            kind: KeyKind::Press,
            repeat: 0,
            engine_code: Some(0x020),
        }
    );
    // 修饰键双写：入环（键码门 0x11→引擎码 1）+快照另册。
    h.on_key(
        PhysicalKey::Code(KeyCode::ControlLeft),
        ElementState::Pressed,
        false,
    );
    assert_eq!(
        h.modifiers(),
        ModifierSnapshot {
            ctrl: true,
            shift: false,
            alt: false
        }
    );
    assert_eq!(
        h.pending()[1].normalized,
        NormalizedInput::Key {
            vk: 0x11,
            kind: KeyKind::Press,
            repeat: 0,
            engine_code: Some(0x001),
        }
    );
    // 位图核（权威 ModifiersState）。
    h.on_modifiers(ModifiersState::CONTROL | ModifiersState::SHIFT);
    assert_eq!(
        h.modifiers(),
        ModifierSnapshot {
            ctrl: true,
            shift: true,
            alt: false
        }
    );
    // repeat 旗标→Repeat 三态。
    h.on_key(
        PhysicalKey::Code(KeyCode::Enter),
        ElementState::Pressed,
        true,
    );
    assert!(matches!(
        h.pending()[2].normalized,
        NormalizedInput::Key {
            kind: KeyKind::Repeat,
            vk: 0x0D,
            ..
        }
    ));
    // 未映射键：计数不进环（零伪造）。
    let before = h.pending_len();
    h.on_key(PhysicalKey::Code(KeyCode::F6), ElementState::Pressed, false);
    h.on_key(
        PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Windows(0x99)),
        ElementState::Pressed,
        false,
    );
    assert_eq!(h.unrouted_count(), 2);
    assert_eq!(h.pending_len(), before);
}

/// vk_of 面孔表（公开 SDK 恒等域+已证四面孔+修饰键）。
#[test]
fn vk_of_face_table() {
    assert_eq!(vk_of(KeyCode::Tab), Some(0x09));
    assert_eq!(vk_of(KeyCode::Enter), Some(0x0D));
    assert_eq!(vk_of(KeyCode::Escape), Some(0x1B));
    assert_eq!(vk_of(KeyCode::Space), Some(0x20));
    assert_eq!(vk_of(KeyCode::ShiftLeft), Some(0x10));
    assert_eq!(vk_of(KeyCode::ControlRight), Some(0x11));
    assert_eq!(vk_of(KeyCode::AltLeft), Some(0x12));
    assert_eq!(vk_of(KeyCode::KeyA), Some(0x41));
    assert_eq!(vk_of(KeyCode::Digit5), Some(0x35));
    assert_eq!(vk_of(KeyCode::F6), None, "未登映射不猜");
    assert_eq!(vk_of(KeyCode::Semicolon), None, "OEM 布局域不猜");
}

/// 鼠标/滚轮/焦点/关闭核：坐标承载（最近移动位）+不支持计数+帧装配。
#[test]
fn winit_host_mouse_wheel_focus_close_cores() {
    let mut h = WinitInputHost::new();
    h.on_cursor_moved(12.0, 34.0);
    assert_eq!(
        h.pending()[0].normalized,
        NormalizedInput::MouseMove {
            absolute: true,
            a: 12,
            b: 34,
        }
    );
    // 鼠标键：坐标=最近移动位（模块头边界 3）。
    h.on_mouse_input(ElementState::Pressed, MouseButton::Left);
    assert_eq!(
        h.pending()[1].normalized,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x: 12,
            y: 34,
        }
    );
    // 滚轮：纵向档→WM delta；横向档=unsupported（D7 无 0x20E 入队面）。
    h.on_mouse_wheel(MouseScrollDelta::LineDelta(0.0, 2.0));
    assert_eq!(
        h.pending()[2].normalized,
        NormalizedInput::Wheel { x: 12, y: 240 }
    );
    h.on_mouse_wheel(MouseScrollDelta::LineDelta(-1.0, 0.0));
    h.on_mouse_wheel(MouseScrollDelta::PixelDelta(PhysicalPosition::new(
        10.0, 10.0,
    )));
    assert_eq!(h.unsupported_count(), 2);
    assert_eq!(h.pending_len(), 3);
    // 焦点失活对+关闭请求。
    h.on_focused(false);
    h.on_close_requested();
    assert_eq!(h.pending_len(), 6);
    assert_eq!(h.pending()[3].origin, InputOrigin::Winit);
    // 帧装配（drain 单一源）：全量进 FrameInput.inputs，环清空。
    let frame = h.frame(250, ACTIVATE_GATE_OPEN, SendGateReadings::OPEN, None);
    assert_eq!(frame.ts_ms, 250);
    assert_eq!(frame.inputs.len(), 6);
    assert_eq!(h.pending_len(), 0);
}

#[test]
fn first_click_uses_handoff_position_without_replaying_menu_input() {
    let mut host = WinitInputHost::new();
    assert_eq!(host.last_cursor(), (0, 0));
    host.set_cursor_position(317.75, 82.5);
    assert!(host.pending().is_empty());

    host.on_mouse_input(ElementState::Pressed, MouseButton::Left);
    assert_eq!(host.pending_len(), 1);
    assert_eq!(
        host.pending()[0].normalized,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x: 317,
            y: 82,
        }
    );

    host.on_cursor_moved(550.0, 210.0);
    assert_eq!(host.last_cursor(), (550, 210));
    host.on_mouse_input(ElementState::Released, MouseButton::Left);
    assert_eq!(
        host.pending()[2].normalized,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: false,
            x: 550,
            y: 210,
        }
    );
}

// ===== 面三：headless 输入序列全链（Booty Bay 真档） =====

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（input_ring_e0174 同法）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("client_input_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 有限信用宿主（input_ring_e0174 同形）。
struct FiniteHost {
    credit: u32,
}

impl WorldStartHost for FiniteHost {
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

impl WorldTickHost for FiniteHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
}

/// 开跑态驱动器（input_ring_e0174 setup_playing 同形）。
fn setup_playing(tag: &str, credit: u32) -> FrameDriver<FiniteHost> {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    let session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    let chain = war3::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let mut driver = FrameDriver::new(chain, FiniteHost { credit });
    let desc = [0u32; DESCRIPTOR_DWORDS];
    driver.act(|chain, host| {
        chain.begin_world(host, true, 0, 0).expect("过终门");
        chain
            .net_join(host, 0, 1, true, &desc, 1, 7)
            .expect("加入站");
        chain.net_event_state3(host, 0, 1).expect("状态 3 站");
        chain.net_event_playing(host, 0, 1).expect("开跑站");
    });
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    driver
}

/// headless 输入序列（宿主域构造器同 game_client `--input-script` 面）：
/// ①blocked 门 Space 对=ActivateBlocked 零命令；②open 门 Space 对=暂停
/// 命令对（会话镜像置起+出站镜像）；③再激活=恢复；④噪声帧（focus/移动/
/// 鼠标/滚轮）全 Noted 注记零命令——E-0094④ 激活链×E-0101⑥ 反证×
/// E-0174 D7 归一化在宿主采集器供给面下的全链复现。
#[test]
fn headless_input_sequence_full_chain() {
    let mut driver = setup_playing("sequence", 64);
    let mut host = WinitInputHost::new();

    // 帧 0（blocked 门）：Space press+release → ActivateBlocked（Noted）。
    host.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Pressed,
        false,
    );
    host.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Released,
        false,
    );
    let frame = host.frame(25, GATE_BLOCKED, SendGateReadings::OPEN, None);
    let report = driver.push_frame(frame);
    assert_eq!(
        report.steps[0],
        war3::frame_driver::FrameStep::InputsCollected { count: 2 }
    );
    assert!(
        !driver.chain().session().lifecycle().paused(),
        "blocked 门零命令"
    );
    let ledger = driver.chain().input_bus().ledger();
    assert_eq!(ledger.len(), 2);
    assert!(ledger
        .iter()
        .all(|r| matches!(r, BusLedgerRow::Noted { .. })));

    // 帧 1（open 门）：Space press+release → 暂停命令对。
    host.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Pressed,
        false,
    );
    host.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Released,
        false,
    );
    driver.push_frame(host.frame(50, ACTIVATE_GATE_OPEN, SendGateReadings::OPEN, None));
    assert!(
        driver.chain().session().lifecycle().paused(),
        "open 门=Pause"
    );
    let ledger = driver.chain().input_bus().ledger();
    assert!(matches!(
        ledger.last(),
        Some(BusLedgerRow::OutboundEnqueued { .. })
    ));

    // 帧 2（噪声）：focus 失活对+移动+左键对+滚轮=6 条全 Noted（零命令）。
    host.on_focused(false);
    host.on_cursor_moved(100.0, 200.0);
    host.on_mouse_input(ElementState::Pressed, MouseButton::Left);
    host.on_mouse_input(ElementState::Released, MouseButton::Left);
    host.on_mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1.0));
    let len_before = driver.chain().input_bus().ledger().len();
    driver.push_frame(host.frame(75, ACTIVATE_GATE_OPEN, SendGateReadings::OPEN, None));
    let ledger = driver.chain().input_bus().ledger();
    assert_eq!(ledger.len(), len_before + 6);
    assert!(
        ledger[len_before..]
            .iter()
            .all(|r| matches!(r, BusLedgerRow::Noted { .. })),
        "噪声帧全 Noted"
    );
    assert!(
        driver.chain().session().lifecycle().paused(),
        "噪声不翻转暂停"
    );

    // 帧 3（open 门）：再激活 → Unpause（配对语义：+0x170 镜像翻转）。
    host.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Pressed,
        false,
    );
    host.on_key(
        PhysicalKey::Code(KeyCode::Space),
        ElementState::Released,
        false,
    );
    driver.push_frame(host.frame(100, ACTIVATE_GATE_OPEN, SendGateReadings::OPEN, None));
    assert!(
        !driver.chain().session().lifecycle().paused(),
        "再激活=Unpause"
    );
}
