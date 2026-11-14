//! E-0174 D7 + E-0142 证据检查：引擎输入回调 wndproc（FUN_6f153710）
//! 20 行消息表 + 键码门/掩码门/环形压入/坐标转换 + Game.dll 活档互证。
//!
//! 期望值取自 `evidence/summaries/e0142-backend-tail.txt` §0x6f153710
//! 伪码全文与 `evidence/summaries/e0174-g1res.txt` §G（五内层体伪码），
//! 不从实现输出倒推。语料缺失/活档字节不符=红。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::rtti;
use war3::window::input_wndproc::{
    cursor_recenter, engine_input_wndproc, key_gate, mouse_button_gate, targets, EngineInputState,
    EngineWndprocIo, KEY_GATE_TABLE,
};
use war3::window::pump;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

const HWND: u32 = 0x1234;

/// 记录 IO：OS 查询读数注入 + 调用落档。
#[derive(Default)]
struct RecIo {
    cursor: (i32, i32),
    client: (i32, i32),
    rect: (i32, i32, i32, i32),
    probe: bool,
    def_ret: u32,
    sink_ret: u32,
    def_calls: Vec<(u32, u32, u32, u32)>,
    sink_calls: Vec<(u32, u32)>,
    captures: Vec<u32>,
    releases: usize,
    cursor_pos_sets: Vec<(i32, i32)>,
    acp_calls: usize,
    client_calls: Vec<(u32, i32, i32)>,
}

impl EngineWndprocIo for RecIo {
    fn get_cursor_pos(&mut self) -> (i32, i32) {
        self.cursor
    }
    fn screen_to_client(&mut self, hwnd: u32, x: i32, y: i32) -> (i32, i32) {
        self.client_calls.push((hwnd, x, y));
        self.client
    }
    fn set_cursor_pos(&mut self, x: i32, y: i32) {
        self.cursor_pos_sets.push((x, y));
    }
    fn set_capture(&mut self, hwnd: u32) {
        self.captures.push(hwnd);
    }
    fn release_capture(&mut self) {
        self.releases += 1;
    }
    fn focus_window_rect(&mut self) -> (i32, i32, i32, i32) {
        self.rect
    }
    fn get_acp(&mut self) -> u32 {
        self.acp_calls += 1;
        936
    }
    fn modifier_probe(&mut self) -> bool {
        self.probe
    }
    fn def_window_proc(&mut self, hwnd: u32, msg: u32, wparam: u32, lparam: u32) -> u32 {
        self.def_calls.push((hwnd, msg, wparam, lparam));
        self.def_ret
    }
    fn input_sink(&mut self, wparam: u32, lparam: u32) -> u32 {
        self.sink_calls.push((wparam, lparam));
        self.sink_ret
    }
}

fn run(msg: u32, wparam: u32, lparam: u32, st: &mut EngineInputState, io: &mut RecIo) -> u32 {
    engine_input_wndproc(io, st, HWND, msg, wparam, lparam)
}

/// ① 锚面：VA 逐值 + 跨模块同址（泵侧空闲门/焦点查询/修饰键探针）+ 活档
/// is_code + 装配点 `MOV EDX,0x6f153710` 字节复验。
#[test]
fn anchors_live_in_game_dll() {
    // 跨模块同址锚（E-0104 泵侧读方 ↔ E-0174 写方）
    assert_eq!(targets::IDLE_GATE, pump::targets::IDLE_FLAG, "空闲门同址");
    assert_eq!(
        targets::FOCUS_QUERY,
        pump::targets::PREFILTER_FOCUS_QUERY,
        "焦点查询同体"
    );
    assert_eq!(
        targets::MODIFIER_PROBE,
        pump::targets::MODIFIER_PROBE,
        "修饰键探针同体"
    );
    // 环队列锚与泵侧共享（记录基/游标）
    let _ = pump::targets::RING_LOG_BASE; // 0x6fbdaa38 同基（push 侧模型内引用）

    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    let got: String = {
        let mut s = String::with_capacity(data.len() * 2);
        for b in sha256(&data) {
            s.push_str(&format!("{b:02x}"));
        }
        s
    };
    assert_eq!(got, GAME_DLL_SHA256, "Game.dll 哈希与登记不符");
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let bodies: [(u32, &str); 8] = [
        (targets::ENGINE_INPUT_WNDPROC as u32, "ENGINE_INPUT_WNDPROC"),
        (targets::RING_PUSH_DIRECT as u32, "RING_PUSH_DIRECT"),
        (targets::KEY_GATE as u32, "KEY_GATE"),
        (targets::MOUSE_MASK_GATE as u32, "MOUSE_MASK_GATE"),
        (targets::MOUSE_CACHE_STORE as u32, "MOUSE_CACHE_STORE"),
        (targets::CURSOR_RECENTER as u32, "CURSOR_RECENTER"),
        (targets::MODIFIER_PROBE as u32, "MODIFIER_PROBE"),
        (targets::FOCUS_QUERY as u32, "FOCUS_QUERY"),
    ];
    for (va, name) in bodies {
        assert!(rtti::is_code(&image, va), "{name} 0x{va:08x} 不在 .text");
    }
    // 装配点字节：0x6f027f06 `MOV EDX, 0x6f153710`（e0142 摘要汇编行直读）
    let rva = image
        .va_to_rva(targets::INSTALL_SITE as u32)
        .expect("装配点 VA 换算失败");
    let off = image.rva_to_offset(rva).expect("装配点 RVA→文件偏移失败") as usize;
    assert_eq!(
        &data[off..off + 5],
        &[0xBA, 0x10, 0x37, 0x15, 0x6F],
        "装配点应编码 MOV EDX, 0x6f153710"
    );
}

/// ② 键码门全表（E-0174 D7 FUN_6f152dc0 伪码逐 case）。
#[test]
fn key_gate_full_table() {
    // 字母/数字直过（码=VK）
    for vk in [0x30u32, 0x39, 0x41, 0x5A] {
        assert_eq!(key_gate(vk), Some(vk), "字母/数字直过 0x{vk:02x}");
    }
    // 直过带外沿：0x2F（'/'，非数字非字母）落 switch 且未映射
    assert_eq!(key_gate(0x2F), None, "0x2F 未映射");
    // F1..F12 → +0x290
    assert_eq!(key_gate(0x70), Some(0x300), "F1");
    assert_eq!(key_gate(0x73), Some(0x303), "F4（特值路）");
    assert_eq!(key_gate(0x7B), Some(0x30B), "F12");
    assert_eq!(key_gate(0x7C), None, "0x7C 带 F 区外未映射");
    // Shift=映射成功但码 0；Ctrl=1；Alt=2；Tab→0x203；Esc→0x200
    assert_eq!(key_gate(0x10), Some(0));
    assert_eq!(key_gate(0x11), Some(1));
    assert_eq!(key_gate(0x12), Some(2), "Alt→2（尾路特值）");
    assert_eq!(key_gate(0x09), Some(0x203));
    assert_eq!(key_gate(0x1B), Some(0x200));
    // 方向/翻页/编辑键族
    assert_eq!(key_gate(0x21), Some(0x20C));
    assert_eq!(key_gate(0x24), Some(0x20A));
    assert_eq!(key_gate(0x25), Some(0x204), "Left");
    assert_eq!(key_gate(0x28), Some(0x207), "Down");
    assert_eq!(key_gate(0x2E), Some(0x209), "Delete");
    // NumPad 族（0x6A 乘→0x10d 等；0x6C 分隔符未映射）
    assert_eq!(key_gate(0x6A), Some(0x10D));
    assert_eq!(key_gate(0x6F), Some(0x10E));
    assert_eq!(key_gate(0x6C), None, "VK_SEPARATOR 未映射");
    // OEM 族
    assert_eq!(key_gate(0xC0), Some(0x100));
    assert_eq!(key_gate(0xDE), Some(0x116));
    // switch 表自洽：逐行复核（表内无重复键）
    let mut seen = std::collections::HashSet::new();
    for (vk, code) in KEY_GATE_TABLE {
        assert!(seen.insert(*vk), "键 0x{vk:02x} 表内重复");
        assert_eq!(key_gate(*vk), Some(*code), "表行 0x{vk:02x}");
    }
    assert_eq!(
        KEY_GATE_TABLE.len(),
        48,
        "switch 表行数（伪码逐 case 计数）"
    );
    // 未映射代表
    for vk in [0x01u32, 0x0A, 0xA6, 0xE0, 0xFF] {
        assert_eq!(key_gate(vk), None, "未映射 0x{vk:02x}");
    }
}

/// ③ 鼠标掩码门（FUN_6f152d00）。
#[test]
fn mouse_mask_gate_table() {
    assert_eq!(mouse_button_gate(0x201, 0), Some(1));
    assert_eq!(mouse_button_gate(0x202, 0), Some(1));
    assert_eq!(mouse_button_gate(0x204, 0), Some(4));
    assert_eq!(mouse_button_gate(0x205, 0), Some(4));
    assert_eq!(mouse_button_gate(0x207, 0), Some(2));
    assert_eq!(mouse_button_gate(0x208, 0), Some(2));
    assert_eq!(mouse_button_gate(0x20B, 1), Some(8), "X1");
    assert_eq!(mouse_button_gate(0x20C, 2), Some(0x10), "X2");
    assert_eq!(mouse_button_gate(0x20B, 3), None, "X 高字非 1/2 门失败");
    assert_eq!(mouse_button_gate(0x20B, 0), None);
    assert_eq!(mouse_button_gate(0x203, 0), None, "0x203 未映射");
}

/// ④ 激活/失活：WM_ACTIVATEAPP 写空闲门（wparam 直写，落尾）；WM_ACTIVATE
/// 清掩码+入队 (0,0,0)（D7 表 0x1c/0x6 行）。
#[test]
fn activation_writes_idle_gate() {
    // 失活：wparam=0 → 空闲门 0（泵 idle_gate_open 语义开）
    let mut st = EngineInputState {
        idle_gate: 7,
        ..Default::default()
    };
    let mut io = RecIo {
        def_ret: 0x55,
        ..Default::default()
    };
    let r = run(0x001C, 0, 0, &mut st, &mut io);
    assert_eq!(st.idle_gate, 0, "失活写 0（E-0104 未决③写方收口）");
    assert_eq!(r, 0x55, "落尾 DefWindowProc");
    assert!(st.ring.is_empty(), "0x1c 不入队");
    // 激活：wparam=1 → 门 1
    let r2 = run(0x001C, 1, 0, &mut st, &mut io);
    assert_eq!(st.idle_gate, 1);
    assert_eq!(r2, 0x55);
    // WM_ACTIVATE：清掩码 + 入队 {hwnd, 6, 0,0,0} + 落尾
    let mut st = EngineInputState {
        button_mask: 5,
        ..Default::default()
    };
    let mut io = RecIo::default();
    run(0x0006, 1, 0, &mut st, &mut io);
    assert_eq!(st.button_mask, 0, "WM_ACTIVATE 清按键掩码");
    assert_eq!(st.ring.pop(), Some([HWND, 6, 0, 0, 0]));
    assert_eq!(io.def_calls.len(), 1, "落尾 DefWindowProc");
}

/// ⑤ WM_SIZE/WM_DISPLAYCHANGE 共体（D7 表 0x5/0x7e 行）：SIZE 恒写外框门；
/// 0x7e 仅抑制位非 0 时写。
#[test]
fn size_and_displaychange_shared_body() {
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    let lp = 0x00C8_0064; // w=100/h=200 打包
    run(0x0005, 0, lp, &mut st, &mut io);
    assert_eq!(st.outer_frame_gate, lp, "WM_SIZE 写外框门=lParam");
    // 0x7e：抑制位 0 → 不写
    let mut st2 = EngineInputState {
        outer_frame_gate: 9,
        ..Default::default()
    };
    run(0x007E, 0, 0x1111_2222, &mut st2, &mut io);
    assert_eq!(st2.outer_frame_gate, 9, "DISPLAYCHANGE 抑制位 0 不写");
    // 0x7e：抑制位非 0 → 写
    st2.displaychange_suppress = 1;
    run(0x007E, 0, 0x1111_2222, &mut st2, &mut io);
    assert_eq!(st2.outer_frame_gate, 0x1111_2222, "抑制位非 0 写");
}

/// ⑥ 关闭与系统命令族：WM_CLOSE 入队返 0；SC_CLOSE 同形；SC_KEYMENU 无钩
/// 返 0；钩在位优先于 SC_KEYMENU（raw 次序）；余走 DefWindowProc。
#[test]
fn close_and_syscommand_family() {
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    assert_eq!(run(0x0010, 0, 0, &mut st, &mut io), 0, "WM_CLOSE 返 0");
    assert_eq!(st.ring.pop(), Some([HWND, 0x10, 0, 0, 0]));
    assert!(io.def_calls.is_empty(), "WM_CLOSE 不落尾");
    // SC_CLOSE → 入队 (0,0,0) 返 0
    assert_eq!(run(0x0112, 0xF060, 0, &mut st, &mut io), 0);
    assert_eq!(st.ring.pop(), Some([HWND, 0x112, 0, 0, 0]));
    // 无钩 SC_KEYMENU → 返 0
    assert_eq!(run(0x0112, 0xF100, 0, &mut st, &mut io), 0);
    // 无钩其余 → DefWindowProc（lparam 透传）
    assert_eq!(run(0x0112, 0xF012, 0xAB, &mut st, &mut io), 0);
    assert_eq!(io.def_calls.last(), Some(&(HWND, 0x112, 0xF012, 0xAB)));
    // 钩在位：优先于 SC_KEYMENU/DefWindowProc（raw goto LAB_6f153784 次序）
    st.input_sink_installed = true;
    let mut io2 = RecIo {
        sink_ret: 0x77,
        ..Default::default()
    };
    assert_eq!(run(0x0112, 0xF100, 0x99, &mut st, &mut io2), 0x77);
    assert_eq!(io2.sink_calls, vec![(0xF100, 0x99)]);
    assert!(io2.def_calls.is_empty());
}

/// ⑦ 键盘四消息族：门命中入队（字段=伪码字面 lParam&0xffff）+特码分态；
/// 未映射落尾（D7 表 0x100/0x101/0x104/0x105 行）。
#[test]
fn keyboard_family_dispatch() {
    let mut st = EngineInputState::default();
    let mut io = RecIo {
        def_ret: 1,
        sink_ret: 2,
        ..Default::default()
    };
    // 普通映射键（'A' 直过码 0x41）：入队+返 0
    assert_eq!(run(0x0100, 0x41, 0x0001_0023, &mut st, &mut io), 0);
    assert_eq!(
        st.ring.pop(),
        Some([HWND, 0x100, 0x23, 0, 0]),
        "f2=lParam&0xffff 字面"
    );
    // KEYUP 同族同形
    assert_eq!(run(0x0101, 0x1B, 1, &mut st, &mut io), 0);
    assert_eq!(st.ring.pop(), Some([HWND, 0x101, 1, 0, 0]));
    // SYSKEYDOWN 映射（F4→0x303）探针 0 → 返 0 落尾前
    io.probe = false;
    assert_eq!(run(0x0104, 0x73, 1, &mut st, &mut io), 0);
    assert_eq!(st.ring.pop(), Some([HWND, 0x104, 1, 0, 0]));
    assert!(io.def_calls.is_empty(), "探针 0 不落尾");
    // F4 探针非 0 → 落尾（DefWindowProc）
    io.probe = true;
    assert_eq!(run(0x0104, 0x73, 1, &mut st, &mut io), 1);
    assert_eq!(st.ring.pop(), Some([HWND, 0x104, 1, 0, 0]));
    assert_eq!(io.def_calls.len(), 1, "探针非 0 落尾");
    // Alt（码 2）：无钩 → 返 0
    st.input_sink_installed = false;
    assert_eq!(run(0x0100, 0x12, 1, &mut st, &mut io), 0);
    assert_eq!(st.ring.pop(), Some([HWND, 0x100, 1, 0, 0]));
    // 未映射（VK 0xFF）→ 落尾不入队（无钩 → DefWindowProc）
    let before = io.def_calls.len();
    assert_eq!(run(0x0100, 0xFF, 1, &mut st, &mut io), 1);
    assert_eq!(io.def_calls.len(), before + 1, "未映射落尾");
    assert!(st.ring.is_empty(), "未映射不入队");
    // Alt：有钩 → 钩尾
    st.input_sink_installed = true;
    assert_eq!(run(0x0100, 0x12, 1, &mut st, &mut io), 2);
    assert_eq!(io.sink_calls.last(), Some(&(0x12, 1)));
}

/// ⑧ WM_CHAR：>0x7f 先 GetACP；入队字段=(short)lParam 字面（e0174 未决②
/// 沿留口径）；≤0x1f 控制字符落尾。
#[test]
fn wm_char_paths() {
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    // ASCII 可打印：无 GetACP，入队返 0
    assert_eq!(run(0x0102, 0x41, 0x1234_0042, &mut st, &mut io), 0);
    assert_eq!(
        st.ring.pop(),
        Some([HWND, 0x102, 0x42, 0, 0]),
        "(short)lParam 字面"
    );
    assert_eq!(io.acp_calls, 0);
    // 高字节字符（wparam 低字节>0x7f）：先 GetACP（返回值不消费）
    assert_eq!(run(0x0102, 0x30C2, 0xFFFF_FF80, &mut st, &mut io), 0);
    assert_eq!(
        st.ring.pop(),
        Some([HWND, 0x102, 0xFFFF_FF80, 0, 0]),
        "符号扩展"
    );
    assert_eq!(io.acp_calls, 1, ">0x7f 先 GetACP");
    // 控制字符 ≤0x1f：落尾不入队
    assert_eq!(run(0x0102, 0x1F, 7, &mut st, &mut io), 0);
    assert!(st.ring.is_empty());
    assert_eq!(io.def_calls.len(), 1);
}

/// ⑨ IME 族：0x10d/0x10e/0x10f 门控吞+入队两态；0x281 lParam 置 0 落尾；
/// 0x282 门关返 1；0x283-0x285 恒吞（D7 表）。
#[test]
fn ime_family_gates() {
    let mut st = EngineInputState::default();
    let mut io = RecIo {
        def_ret: 0x66,
        ..Default::default()
    };
    // 门关：三消息均返 1 且不入队
    for m in [0x010Du32, 0x010E, 0x010F] {
        assert_eq!(run(m, 5, 6, &mut st, &mut io), 1, "0x{m:x} 门关吞");
        assert!(st.ring.is_empty());
    }
    // 门开：入队 (wParam,lParam,0) 返 1
    st.ime_gate = 1;
    for m in [0x010Du32, 0x010E, 0x010F] {
        assert_eq!(run(m, 5, 6, &mut st, &mut io), 1);
        assert_eq!(st.ring.pop(), Some([HWND, m, 5, 6, 0]));
    }
    // 0x281：门开入队+lParam 置 0 落尾（不画组字窗）
    assert_eq!(run(0x0281, 5, 6, &mut st, &mut io), 0x66);
    assert_eq!(st.ring.pop(), Some([HWND, 0x281, 5, 6, 0]));
    assert_eq!(
        io.def_calls.last(),
        Some(&(HWND, 0x281, 5, 0)),
        "lParam 清零落尾"
    );
    // 0x281 门关：不入队仍清零落尾
    st.ime_gate = 0;
    assert_eq!(run(0x0281, 5, 6, &mut st, &mut io), 0x66);
    assert!(st.ring.is_empty());
    assert_eq!(io.def_calls.last(), Some(&(HWND, 0x281, 5, 0)));
    // 0x282 门关 → 返 1；门开 → 入队返 1
    assert_eq!(run(0x0282, 5, 6, &mut st, &mut io), 1);
    st.ime_gate = 1;
    assert_eq!(run(0x0282, 5, 6, &mut st, &mut io), 1);
    assert_eq!(st.ring.pop(), Some([HWND, 0x282, 5, 6, 0]));
    // 0x283/0x284/0x285：恒吞返 0
    for m in [0x283u32, 0x284, 0x285] {
        assert_eq!(run(m, 5, 6, &mut st, &mut io), 0, "0x{m:x} 吞");
        assert!(st.ring.is_empty());
    }
}

/// ⑩ WM_MOUSEMOVE 双模式坐标转换（D7 表 0x200 行）：绝对=ScreenToClient+
/// 缓存；Δ=锚点差+回中；锚点相等静默。
#[test]
fn mousemove_dual_mode() {
    // 绝对模式（门 0）
    let mut st = EngineInputState::default();
    let mut io = RecIo {
        cursor: (100, 200),
        client: (90, 180),
        ..Default::default()
    };
    run(0x0200, 0, 0, &mut st, &mut io);
    assert_eq!(
        io.client_calls,
        vec![(HWND, 100, 200)],
        "ScreenToClient(hwnd,cursor)"
    );
    assert_eq!(
        st.ring.pop(),
        Some([HWND, 0x200, 90, 180, 0]),
        "入队客户区坐标"
    );
    assert_eq!(st.mouse_cache[..2], [90, 180], "缓存 +0/+4");
    assert!(io.cursor_pos_sets.is_empty(), "绝对模式不回中");
    // Δ 模式：差值+回中
    let mut st = EngineInputState {
        mouse_mode_gate: 1,
        recenter_anchor: (400, 300),
        ..Default::default()
    };
    let mut io = RecIo {
        cursor: (410, 290),
        rect: (10, 20, 800, 600),
        ..Default::default()
    };
    run(0x0200, 0, 0, &mut st, &mut io);
    assert_eq!(
        st.ring.pop(),
        Some([HWND, 0x200, 10, 0xFFFF_FFF6, 0]),
        "Δ=cursor−锚点（y 负差值位形保持）"
    );
    assert_eq!(io.cursor_pos_sets, vec![(400, 300)], "SetCursorPos(回中)");
    assert_eq!(st.recenter_anchor, (400, 300), "锚点重写 right/2,bottom/2");
    assert_eq!(st.mouse_cache, [0; 3], "Δ 模式不写缓存");
    // 锚点相等：静默
    let mut io2 = RecIo {
        cursor: (400, 300),
        rect: (10, 20, 800, 600),
        ..Default::default()
    };
    run(0x0200, 0, 0, &mut st, &mut io2);
    assert!(st.ring.is_empty());
    assert!(io2.cursor_pos_sets.is_empty(), "相等不回中");
}

/// ⑪ 鼠标八键：SetCapture/掩码或入/抬起清位/守卫包夹/X 键返 1（D7 表）。
#[test]
fn mouse_buttons_capture_and_mask() {
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    let lp = 0x0140_0064; // x=100/y=320
                          // 左键按下（掩码 0 → SetCapture+|=1）
    assert_eq!(run(0x0201, 0, lp, &mut st, &mut io), 0);
    assert_eq!(io.captures, vec![HWND]);
    assert_eq!(st.button_mask, 1);
    assert_eq!(
        st.ring.pop(),
        Some([HWND, 0x201, 100, 320, 0]),
        "坐标=lParam 双字符号扩展"
    );
    // 已持掩码再按右键：不再 SetCapture，掩码或入 4
    run(0x0204, 0, lp, &mut st, &mut io);
    assert_eq!(io.captures.len(), 1, "掩码非 0 不再捕获");
    assert_eq!(st.button_mask, 5);
    // 左键抬起：清位 1 → 掩码 4 余 → 不释放
    assert_eq!(run(0x0202, 0, lp, &mut st, &mut io), 0);
    assert_eq!(st.button_mask, 4);
    assert_eq!(io.releases, 0);
    assert_eq!(st.release_guard, 0, "守卫收尾清 0");
    // 右键抬起：清位 4 → 归零 → ReleaseCapture 守卫包夹
    assert_eq!(run(0x0205, 0, lp, &mut st, &mut io), 0);
    assert_eq!(st.button_mask, 0);
    assert_eq!(io.releases, 1);
    // 排空前三条（右按/左抬/右抬——FIFO）
    assert_eq!(st.ring.pop(), Some([HWND, 0x204, 100, 320, 0]));
    assert_eq!(st.ring.pop(), Some([HWND, 0x202, 100, 320, 0]));
    assert_eq!(st.ring.pop(), Some([HWND, 0x205, 100, 320, 0]));
    // X1 按下（HIWORD(lParam)=1 → 掩码 8）返 1；入队高字=X 标志字（字面）
    assert_eq!(run(0x020B, 0, 0x0001_0064, &mut st, &mut io), 1, "X 键返 1");
    assert_eq!(st.button_mask, 8);
    assert_eq!(st.ring.pop(), Some([HWND, 0x20B, 100, 1, 0]));
    // X 高字 3：门失败落尾
    let before = io.def_calls.len();
    assert_eq!(run(0x020C, 0, 0x0003_0064, &mut st, &mut io), 0);
    assert_eq!(io.def_calls.len(), before + 1);
    assert!(st.ring.is_empty());
}

/// ⑫ 滚轮与捕获丢失：0x20a 入队双字；0x215（=WM_CAPTURECHANGED——E-0174
/// 表误名勘误候选）守卫 0 恢复位/守卫非 0 落尾。
#[test]
fn wheel_and_capture_changed() {
    let mut st = EngineInputState {
        button_mask: 3,
        ..Default::default()
    };
    let mut io = RecIo::default();
    // 滚轮：入队 (x,y) 返 0
    assert_eq!(run(0x020A, 0, 0x00C8_0064, &mut st, &mut io), 0);
    assert_eq!(st.ring.pop(), Some([HWND, 0x20A, 100, 200, 0]));
    // 捕获丢失（守卫 0）：清掩码+当前光标客户区坐标入队
    io.cursor = (50, 60);
    io.client = (45, 55);
    assert_eq!(run(0x0215, 0, 0, &mut st, &mut io), 0);
    assert_eq!(st.button_mask, 0, "捕获丢失清掩码");
    assert_eq!(st.ring.pop(), Some([HWND, 0x215, 45, 55, 0]));
    // 守卫非 0（自释放期）：静默落尾
    st.release_guard = 1;
    st.button_mask = 2;
    let before = io.def_calls.len();
    assert_eq!(run(0x0215, 0, 0, &mut st, &mut io), 0);
    assert_eq!(st.button_mask, 2, "守卫期不清");
    assert_eq!(io.def_calls.len(), before + 1);
}

/// ⑬ 尾公共与输入钩：default 消息 DefWindowProc 透传；钩在位→钩值；
/// WM_INPUTLANGCHANGE（0x51）入队返 1。
#[test]
fn tail_sink_and_inputlangchange() {
    let mut st = EngineInputState::default();
    let mut io = RecIo {
        def_ret: 0x1234_5678,
        ..Default::default()
    };
    // default（WM_TIMER 0x113）：透传
    assert_eq!(run(0x0113, 0x11, 0x22, &mut st, &mut io), 0x1234_5678);
    assert_eq!(io.def_calls, vec![(HWND, 0x113, 0x11, 0x22)]);
    // 钩在位：同消息走钩
    st.input_sink_installed = true;
    let mut io2 = RecIo {
        sink_ret: 0xAB,
        ..Default::default()
    };
    assert_eq!(run(0x0113, 0x11, 0x22, &mut st, &mut io2), 0xAB);
    assert_eq!(io2.sink_calls, vec![(0x11, 0x22)]);
    // 0x51：入队 (wParam,lParam,0) 返 1
    let mut io3 = RecIo::default();
    assert_eq!(run(0x0051, 7, 8, &mut st, &mut io3), 1);
    assert_eq!(st.ring.pop(), Some([HWND, 0x51, 7, 8, 0]));
}

/// ⑭ 环形压入机械层（FUN_6f153650）：回绕/满环第 16 推即丢最旧（先推进
/// 读游标）/第 17 推覆盖槽 0/与泵侧弹出对合。区分记录用滚轮消息（入队
/// 字段=lParam 双字；WM_CLOSE 族入队字段=字面 (0,0,0) 不可区分）。
#[test]
fn ring_push_mechanics() {
    // 基础序：三条推入按序弹出
    let mut st = EngineInputState::default();
    let mut io = RecIo::default();
    for i in 0..3u32 {
        run(0x020A, 0, i, &mut st, &mut io); // 滚轮：f2=(short)lParam
    }
    for i in 0..3u32 {
        assert_eq!(st.ring.pop().unwrap(), [HWND, 0x20A, i, 0, 0], "序 {i}");
    }
    assert!(st.ring.is_empty());

    // 满 16 推：第 16 推触发读游标推进（最旧记录 0 被丢弃，槽 0 未覆盖）
    let mut st = EngineInputState::default();
    for i in 0..16u32 {
        run(0x020A, 0, i, &mut st, &mut io);
    }
    assert_eq!(st.ring.read_cursor, 1, "第 16 推丢弃最旧（读游标 0→1）");
    assert_eq!(st.ring.fill_bound, 0, "填充界回绕 0");
    assert!(!st.ring.is_empty());
    assert_eq!(st.ring.slots[0][2], 0, "槽 0 仍是旧记录（尚未被覆盖）");
    let mut seq = Vec::new();
    while let Some(rec) = st.ring.pop() {
        assert_eq!(rec[0], HWND);
        assert_eq!(rec[1], 0x20A);
        seq.push(rec[2]);
    }
    assert_eq!(
        seq,
        (1..=15u32).collect::<Vec<_>>(),
        "可弹=记录 1..15（0 已丢）"
    );

    // 第 17 推：满环再次推进读游标（丢记录 1）并覆盖槽 0
    let mut st = EngineInputState::default();
    for i in 0..16u32 {
        run(0x020A, 0, i, &mut st, &mut io);
    }
    run(0x020A, 0, 99, &mut st, &mut io);
    assert_eq!(st.ring.read_cursor, 2, "第 17 推读游标 1→2");
    assert_eq!(st.ring.slots[0], [HWND, 0x20A, 99, 0, 0], "槽 0 被覆盖");
    let first = st.ring.pop().unwrap();
    assert_eq!(first[2], 2, "弹出从槽 2 起（记录 0/1 已丢）");
    let mut last = first;
    let mut count = 1;
    while let Some(rec) = st.ring.pop() {
        last = rec;
        count += 1;
    }
    assert_eq!(count, 15, "可弹 15 条");
    assert_eq!(last[2], 99, "末条=覆盖写的新记录");
}

/// ⑮ 回中体独立面：窗矩形 right/2·bottom/2 字面（非中点公式）。
#[test]
fn recenter_anchor_is_half_extent() {
    let mut st = EngineInputState::default();
    let mut io = RecIo {
        rect: (10, 20, 801, 603),
        ..Default::default()
    };
    let a = cursor_recenter(&mut io, &mut st);
    assert_eq!(
        a,
        (801 / 2, 603 / 2),
        "right/2、bottom/2 字面（非 (l+r)/2）"
    );
    assert_eq!(io.cursor_pos_sets, vec![(400, 301)]);
    assert_eq!(st.recenter_anchor, (400, 301));
}
