//! 引擎输入回调 wndproc（`FUN_6f153710`）——第三 wndproc 逐消息契约层
//! （E-0142 未决③「逐消息表归泵面窗」收口，消费 E-0174 D7 五内层体）。
//!
//! 证据链：E-0142（`evidence/summaries/e0142-backend-tail.txt` §0x6f153710
//! 主 switch 伪码全文；装配点 0x6f027f06 `MOV EDX,0x6f153710`、留存
//! DAT_6fbc5434=输入回调）+ E-0174（`evidence/summaries/e0174-g1res.txt`
//! §G：20 行消息表 + 五内层体伪码——压入体 FUN_6f153650/键码门
//! FUN_6f152dc0/掩码门 FUN_6f152d00/鼠标缓存 FUN_6f153df0/回中
//! FUN_6f152ca0）+ E-0104/E-0117（空闲链门/环形队列泵侧读方互证）。
//!
//! 本体覆盖 P0 面缺口：**激活/失活写方**（WM_ACTIVATEAPP→空闲门
//! `[0x6fb673ec]`=E-0104 未决③写方定案；WM_ACTIVATE→按键掩码清零）、
//! **鼠标坐标转换**（WM_MOUSEMOVE 双模式：绝对 ScreenToClient vs Δ+回中）、
//! **异常消息路径**（IME 五消息门+吞三、WM_CLOSE/SC_CLOSE/SC_KEYMENU
//! 分态）、**环形队列压入方**（FUN_6f153650=泵退出对填充界唯一推进体，
//! E-0094「无静态引用」未决收口）。
//!
//! **勘误候选（本刀消费发现，登记 e0174.md 归属注记）**：E-0174 D7 表
//! 0x215 行名「WM_MOUSEHWHEEL」误——0x0215=WM_CAPTURECHANGED（公开
//! SDK 值；WM_MOUSEHWHEEL=0x020E）；行为面（清掩码+重取光标坐标入队=
//! 捕获丢失恢复形）支持。0x285=WM_IME_SELECT（公开 SDK 值，e0174
//! 「无公开名」注记过保守）。
//!
//! **未证处不实现/字面承载**：WM_CHAR 与键盘族入队字段按伪码字面
//! `(short)lParam`/`lParam&0xffff` 转录（e0174 未决②：字符经寄存器入队
//! 的可能性未做汇编级确认）；入队记录 `+0/+4` 载体=wndproc 入参
//! hwnd/msg（伪码全程无重装载；门后调用点的寄存器重装载不能排除）；
//! FUN_6f153df0 `+8` 槽 ECX 载体未证（显式输入承载）；0x303 路修饰键
//! 探针 ecx 装载未证（io 查询承载）；回中体窗矩形取 `right/2·bottom/2`
//! 字面（非 (left+right)/2）；DAT_6fbdaa18 钩写方（0x6f153700 附体）与
//! DAT_6fb673e8 抑制位写方沿留（e0174 未决③）。

use super::pump::RingLog16;
use super::wndproc::msg as wmsg;

/// 调用目标 VA/全局锚（E-0142/E-0174 摘要逐值；契约常量，不做 FFI）。
pub mod targets {
    /// 引擎输入回调 wndproc `FUN_6f153710`（E-0142 装配点 0x6f027f06
    /// `MOV EDX,0x6f153710` 安装，留存 DAT_6fbc5434）。
    pub const ENGINE_INPUT_WNDPROC: usize = 0x6F15_3710;
    /// 体界末 `..0x6f153c30`（1313B/91 块）。
    pub const SPAN_END: usize = 0x6F15_3C30;
    /// 环形队列直接压入体 `FUN_6f153650`（callers 唯一=0x6f153710——
    /// E-0094「0x6f153651 无静态引用」未决收口=标签差一）。
    pub const RING_PUSH_DIRECT: usize = 0x6F15_3650;
    /// 键码门 `FUN_6f152dc0`（VK→引擎键码全表；callers 唯一=0x6f153710）。
    pub const KEY_GATE: usize = 0x6F15_2DC0;
    /// 鼠标掩码门 `FUN_6f152d00`（消息号→按键掩码）。
    pub const MOUSE_MASK_GATE: usize = 0x6F15_2D00;
    /// 鼠标位置缓存体 `FUN_6f153df0`（DAT_6fbdab80/84/88 三槽）。
    pub const MOUSE_CACHE_STORE: usize = 0x6F15_3DF0;
    /// 光标回中体 `FUN_6f152ca0`（GetWindowRect(FUN_6f14d670())→中点→
    /// SetCursorPos）。
    pub const CURSOR_RECENTER: usize = 0x6F15_2CA0;
    /// 修饰键探针 `FUN_6f14d8b0`（0x303 路调用；==`pump::targets::
    /// MODIFIER_PROBE` 同体）。
    pub const MODIFIER_PROBE: usize = 0x6F14_D8B0;
    /// 焦点窗三态查询 `FUN_6f14d670`（回中体取窗用；==`pump::targets::
    /// PREFILTER_FOCUS_QUERY` 同体）。
    pub const FOCUS_QUERY: usize = 0x6F14_D670;
    /// 装配点（0x6f027f06 `MOV EDX,0x6f153710`；E-0142）。
    pub const INSTALL_SITE: usize = 0x6F02_7F06;
    /// 输入回调留存全局 `DAT_6fbc5434`（E-0142）。
    pub const INPUT_CALLBACK_SLOT: usize = 0x6FBC_5434;

    // ---- 全局族（伪码 DAT_* 直读） ----
    /// WM_SIZE/WM_DISPLAYCHANGE 外框门 `DAT_6fbdaa1c`（E-0094 第二泵
    /// 外框门 `[0x6fbdaa1c]` 写方定案=本 wndproc）。
    pub const OUTER_FRAME_GATE: usize = 0x6FBD_AA1C;
    /// 鼠标模式门 `DAT_6fbdaa10`（0=绝对坐标模式；非 0=Δ+回中模式）。
    pub const MOUSE_MODE_GATE: usize = 0x6FBD_AA10;
    /// IME 门 `DAT_6fbdaa14`（IME 五消息族的启用位）。
    pub const IME_GATE: usize = 0x6FBD_AA14;
    /// 输入钩函数指针 `DAT_6fbdaa18`（尾公共：非空→钩 (wParam,lParam)；
    /// 写方沿留 e0174 未决③）。
    pub const INPUT_SINK: usize = 0x6FBD_AA18;
    /// 鼠标按键掩码 `DAT_6fbdaa30`（WM_ACTIVATE 清零；按下或/抬起清）。
    pub const BUTTON_MASK: usize = 0x6FBD_AA30;
    /// 释放守卫 `DAT_6fbdaa34`（ReleaseCapture 前后置 1/清 0；0x215 路读）。
    pub const RELEASE_GUARD: usize = 0x6FBD_AA34;
    /// DISPLAYCHANGE 抑制位 `DAT_6fb673e8`（非 0 时 0x7e 也写外框门；
    /// 写方沿留 e0174 未决③）。
    pub const DISPLAYCHANGE_SUPPRESS: usize = 0x6FB6_73E8;
    /// 空闲链门 `DAT_6fb673ec`（==`pump::targets::IDLE_FLAG` 同址——
    /// E-0104 未决③空闲门写方定案=WM_ACTIVATEAPP wParam）。
    pub const IDLE_GATE: usize = 0x6FB6_73EC;
    /// 鼠标位置缓存三槽基 `DAT_6fbdab80/84/88`。
    pub const MOUSE_CACHE_BASE: usize = 0x6FBD_AB80;
    /// 回中锚点对 `DAT_6fbdab8c/90`（窗矩形 right/2、bottom/2）。
    pub const RECENTER_ANCHOR_X: usize = 0x6FBD_AB8C;
    /// 回中锚点 y（DAT_6fbdab90）。
    pub const RECENTER_ANCHOR_Y: usize = 0x6FBD_AB90;

    // ---- 常量 ----
    /// 引擎键码特值：F4（0x73+0x290；F4 键专走修饰键探针路）。
    pub const ENGINE_KEY_F4: u32 = 0x303;
    /// 引擎键码特值：VK_MENU 映射值（alt；非零→钩优先路）。
    pub const ENGINE_KEY_ALT: u32 = 2;
    /// SC_KEYMENU（WM_SYSCOMMAND wparam；无钩时静默返 0）。
    pub const SC_KEYMENU: usize = 0xF100;
    /// F 键区偏移（VK 0x70..0x7b → +0x290）。
    pub const FKEY_OFFSET: u32 = 0x290;
}

/// 消息号补充（`wndproc::msg` 未列；公开 WinUser/IMM SDK 对照）。
pub mod msg {
    /// WM_INPUTLANGCHANGE。
    pub const WM_INPUTLANGCHANGE: u32 = 0x0051;
    /// WM_DISPLAYCHANGE。
    pub const WM_DISPLAYCHANGE: u32 = 0x007E;
    /// WM_CLOSE。
    pub const WM_CLOSE: u32 = 0x0010;
    /// WM_KEYUP。
    pub const WM_KEYUP: u32 = 0x0101;
    /// WM_SYSKEYDOWN。
    pub const WM_SYSKEYDOWN: u32 = 0x0104;
    /// WM_SYSKEYUP。
    pub const WM_SYSKEYUP: u32 = 0x0105;
    /// WM_IME_STARTCOMPOSITION。
    pub const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
    /// WM_IME_ENDCOMPOSITION（e0174 表记「并入 0x10d 域」）。
    pub const WM_IME_ENDCOMPOSITION: u32 = 0x010E;
    /// WM_IME_COMPOSITION。
    pub const WM_IME_COMPOSITION: u32 = 0x010F;
    /// WM_MOUSEMOVE。
    pub const WM_MOUSEMOVE: u32 = 0x0200;
    /// WM_LBUTTONDOWN。
    pub const WM_LBUTTONDOWN: u32 = 0x0201;
    /// WM_RBUTTONDOWN。
    pub const WM_RBUTTONDOWN: u32 = 0x0204;
    /// WM_RBUTTONUP。
    pub const WM_RBUTTONUP: u32 = 0x0205;
    /// WM_MBUTTONDOWN。
    pub const WM_MBUTTONDOWN: u32 = 0x0207;
    /// WM_MBUTTONUP。
    pub const WM_MBUTTONUP: u32 = 0x0208;
    /// WM_XBUTTONDOWN。
    pub const WM_XBUTTONDOWN: u32 = 0x020B;
    /// WM_XBUTTONUP。
    pub const WM_XBUTTONUP: u32 = 0x020C;
    /// WM_MOUSEWHEEL。
    pub const WM_MOUSEWHEEL: u32 = 0x020A;
    /// WM_CAPTURECHANGED（E-0174 D7 表误名 WM_MOUSEHWHEEL——勘误候选见
    /// 模块档；0x215 行为=捕获丢失恢复）。
    pub const WM_CAPTURECHANGED: u32 = 0x0215;
    /// WM_IME_SETCONTEXT。
    pub const WM_IME_SETCONTEXT: u32 = 0x0281;
    /// WM_IME_NOTIFY。
    pub const WM_IME_NOTIFY: u32 = 0x0282;
    /// WM_IME_CONTROL。
    pub const WM_IME_CONTROL: u32 = 0x0283;
    /// WM_IME_COMPOSITIONFULL。
    pub const WM_IME_COMPOSITIONFULL: u32 = 0x0284;
    /// WM_IME_SELECT（公开 SDK 值；e0174「0x285 无公开名」注记过保守）。
    pub const WM_IME_SELECT: u32 = 0x0285;
}

/// 鼠标按下类消息集（掩码或入；抬起类清掩码）。
pub const PRESS_FAMILY: [u32; 4] = [0x201, 0x207, 0x204, 0x20b];

// ---------------------------------------------------------------------------
// 键码门（E-0174 D7：FUN_6f152dc0 伪码全文转录）
// ---------------------------------------------------------------------------

/// 键码门 switch 全表（`FUN_6f152dc0` 伪码逐 case；default→未映射返 0）。
pub const KEY_GATE_TABLE: &[(u32, u32)] = &[
    (0x08, 0x202), // Backspace
    (0x09, 0x203), // Tab
    (0x0D, 0x201), // Enter
    (0x10, 0x000), // Shift：映射成功但码 0
    (0x11, 0x001), // Ctrl
    (0x12, 0x002), // Alt（尾路特值）
    (0x13, 0x211), // Pause
    (0x14, 0x20E), // Capital
    (0x1B, 0x200), // Esc
    (0x20, 0x020), // Space
    (0x21, 0x20C), // Prior
    (0x22, 0x20D), // Next
    (0x23, 0x20B), // End
    (0x24, 0x20A), // Home
    (0x25, 0x204), // Left
    (0x26, 0x205), // Up
    (0x27, 0x206), // Right
    (0x28, 0x207), // Down
    (0x2C, 0x212), // Print
    (0x2D, 0x208), // Insert
    (0x2E, 0x209), // Delete
    (0x60, 0x101), // NumPad0
    (0x61, 0x102),
    (0x62, 0x103),
    (0x63, 0x104),
    (0x64, 0x105),
    (0x65, 0x106),
    (0x66, 0x107),
    (0x67, 0x108),
    (0x68, 0x109),
    (0x6A, 0x10D), // Multiply
    (0x6B, 0x10B), // Add
    (0x6D, 0x10C), // Subtract
    (0x6E, 0x10F), // Decimal
    (0x6F, 0x10E), // Divide
    (0x90, 0x20F), // NumLock
    (0x91, 0x210), // Scroll
    (0xBA, 0x115), // OEM 1（;:）
    (0xBB, 0x110), // OEM 2（+）
    (0xBC, 0x117), // OEM 3（,）
    (0xBD, 0x111), // OEM 4（-）
    (0xBE, 0x118), // OEM 5（.）
    (0xBF, 0x119), // OEM 6（/?）
    (0xC0, 0x100), // OEM 7（`~）
    (0xDB, 0x112), // OEM 8（[）
    (0xDC, 0x114), // OEM 9（\）
    (0xDD, 0x113), // OEM 10（]）
    (0xDE, 0x116), // OEM 11（'）
];

/// 键码门 `FUN_6f152dc0(vk)`：字母（0x41..0x5A）/数字（0x30..0x39）直过
/// （码=VK）；F1..F12（0x70..0x7B）→VK+0x290；switch 表逐项；余未映射
/// 返 `None`（raw `*out=0; return 0`）。
pub fn key_gate(vk: u32) -> Option<u32> {
    let digit = (0x30..=0x39).contains(&vk);
    let letter = vk.wrapping_sub(0x41) <= 0x19;
    if digit || letter {
        return Some(vk); // raw 尾：*in_EDX = in_ECX; return 1（直过）
    }
    if (0x70..=0x7B).contains(&vk) {
        return Some(vk + targets::FKEY_OFFSET);
    }
    KEY_GATE_TABLE
        .iter()
        .find(|(k, _)| *k == vk)
        .map(|(_, code)| *code)
}

/// 鼠标掩码门 `FUN_6f152d00(msg, lparam_hi)`：201/202→1、204/205→4、
/// 207/208→2；20b/20c 按 `HIWORD(lParam)` 1→8/2→0x10；**未命中（含
/// 20b/20c 高字非 1/2）返 `None`**（raw `*param_1=0; return 0`——门失败，
/// 消息落尾走钩/DefWindowProc）。
pub fn mouse_button_gate(msg: u32, lparam_hi: i16) -> Option<u32> {
    match msg {
        0x201 | 0x202 => Some(1),
        0x204 | 0x205 => Some(4),
        0x207 | 0x208 => Some(2),
        0x20B | 0x20C => match lparam_hi {
            1 => Some(8),
            2 => Some(0x10),
            _ => None,
        },
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 引擎输入状态（wndproc 域 DAT_* 全局快照）
// ---------------------------------------------------------------------------

/// 引擎输入回调可变状态（`FUN_6f153710` 读写面的全局快照 + 环形队列）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EngineInputState {
    /// `[0x6fb673ec]` 空闲链门（WM_ACTIVATEAPP 写 wparam；泵
    /// `PumpHost::idle_gate_open` 读侧——跨模块同址锚）。
    pub idle_gate: u32,
    /// `[0x6fb673e8]` DISPLAYCHANGE 抑制位（写方沿留）。
    pub displaychange_suppress: u32,
    /// `[0x6fbdaa1c]` 外框门（WM_SIZE 写 lParam；0x7e 受抑制位门）。
    pub outer_frame_gate: u32,
    /// `[0x6fbdaa10]` 鼠标模式门（0=绝对 ScreenToClient；非 0=Δ+回中）。
    pub mouse_mode_gate: u32,
    /// `[0x6fbdaa14]` IME 门（IME 五消息族启用位）。
    pub ime_gate: u32,
    /// `[0x6fbdaa18]` 输入钩在位（非 0=尾公共走钩而非 DefWindowProc）。
    pub input_sink_installed: bool,
    /// `[0x6fbdaa30]` 鼠标按键掩码（WM_ACTIVATE 清零；或入/清位）。
    pub button_mask: u32,
    /// `[0x6fbdaa34]` 释放守卫（ReleaseCapture 前后 1/0）。
    pub release_guard: u32,
    /// `[0x6fbdab80/84/88]` 鼠标位置缓存三槽。
    pub mouse_cache: [u32; 3],
    /// `FUN_6f153df0` `+8` 槽载体（ECX，调用点装载未证——显式输入承载，
    /// 非缓存内容；默认 0）。
    pub mouse_cache_aux: u32,
    /// `[0x6fbdab8c/90]` 回中锚点（窗矩形 right/2、bottom/2）。
    pub recenter_anchor: (i32, i32),
    /// 环形记录队列（记录基 0x6fbdaa38；泵侧退出对=读/填充界游标）。
    pub ring: RingLog16,
}

/// 鼠标位置缓存体 `FUN_6f153df0`：`+0=*EDX`（x）、`+4=EDX[1]`（y）、
/// `+8=ECX`（载体未证——`mouse_cache_aux` 承载）。WM_MOUSEMOVE 绝对
/// 模式每步写入。
pub fn mouse_cache_store(st: &mut EngineInputState, x: i32, y: i32) {
    st.mouse_cache = [x as u32, y as u32, st.mouse_cache_aux];
}

/// 光标回中体 `FUN_6f152ca0`：窗矩形（焦点查询窗）`right/2`、`bottom/2`
/// → 锚点全局 → `SetCursorPos`（**字面 right/2——非 (left+right)/2**）。
/// 返回写入后的锚点。
pub fn cursor_recenter(io: &mut impl EngineWndprocIo, st: &mut EngineInputState) -> (i32, i32) {
    let (.., right, bottom) = io.focus_window_rect();
    let anchor = (right / 2, bottom / 2);
    st.recenter_anchor = anchor;
    io.set_cursor_pos(anchor.0, anchor.1);
    anchor
}

/// OS 查询/效果面（记录实现属测试设施；win32 FFI 归 `window::win32`
/// feature 门——本 trait 只承载已证调用形状）。
pub trait EngineWndprocIo {
    /// `GetCursorPos()`（WM_MOUSEMOVE / 0x215 路）。
    fn get_cursor_pos(&mut self) -> (i32, i32);
    /// `ScreenToClient(hwnd, pt)`（绝对模式坐标转换 / 0x215 路）。
    fn screen_to_client(&mut self, hwnd: u32, x: i32, y: i32) -> (i32, i32);
    /// `SetCursorPos(x, y)`（回中体尾调）。
    fn set_cursor_pos(&mut self, x: i32, y: i32);
    /// `SetCapture(hwnd)`（按下类且掩码原为零）。
    fn set_capture(&mut self, hwnd: u32);
    /// `ReleaseCapture()`（抬起类清零后；守卫 1→0 包夹）。
    fn release_capture(&mut self);
    /// `GetWindowRect(FUN_6f14d670())` 复合查询（回中体取窗=焦点查询
    /// 窗而非消息 hwnd；选择器实参未证，宿主承载）。返回 (l,t,r,b)。
    fn focus_window_rect(&mut self) -> (i32, i32, i32, i32);
    /// `GetACP()`（WM_CHAR 高字节路；返回值不被消费——调用形状承载）。
    fn get_acp(&mut self) -> u32;
    /// 修饰键探针 `FUN_6f14d8b0()`（0x303=F4 路；ecx 装载未证，宿主
    /// 查询承载；VK→GetKeyState 语义见 `pump::modifier_vk/state`）。
    fn modifier_probe(&mut self) -> bool;
    /// `DefWindowProcA(hwnd, msg, wParam, lParam)`（尾公共无钩路）。
    fn def_window_proc(&mut self, hwnd: u32, msg: u32, wparam: u32, lparam: u32) -> u32;
    /// 输入钩 `(*DAT_6fbdaa18)(wParam, lParam)`（尾公共有钩路）。
    fn input_sink(&mut self, wparam: u32, lparam: u32) -> u32;
}

/// 入队记录五字段（`+0/+4` 载体=wndproc 入参 hwnd/msg——伪码全程无
/// 重装载；门后调用点寄存器重装载不能排除，见模块档未决节）。
fn enqueue(st: &mut EngineInputState, hwnd: u32, msg: u32, f2: u32, f3: u32, f4: u32) {
    st.ring.push_record([hwnd, msg, f2, f3, f4]);
}

/// `(int)(short)x` 符号扩展（raw 入队字段形）。
fn sext16(x: u32) -> u32 {
    (x as u16 as i16) as i32 as u32
}

/// WM_SIZE/WM_DISPLAYCHANGE 共体（raw `switchD_6f1537c2_caseD_7e`）：
/// 抑制位非 0 ∨ msg≠0x7e → 外框门=lParam（WM_SIZE 恒写；0x7e 仅抑制
/// 位非 0 时写）。
fn size_displaychange_shared(st: &mut EngineInputState, msg: u32, lparam: u32) {
    if st.displaychange_suppress != 0 || msg != msg::WM_DISPLAYCHANGE {
        st.outer_frame_gate = lparam;
    }
}

/// IME 门控三分支体（0x10d/0x10e/0x10f 同构）：门开→入队
/// (wParam,lParam,0) 返 1；门关→仍返 1（吞，不入队）。
fn ime_gated(st: &mut EngineInputState, hwnd: u32, msg: u32, wparam: u32, lparam: u32) -> u32 {
    if st.ime_gate != 0 {
        enqueue(st, hwnd, msg, wparam, lparam, 0);
    }
    1
}

/// 引擎输入回调 wndproc（`FUN_6f153710` raw 伪码逐行转录；返回 LRESULT）。
///
/// 分支次序（伪码地址锚）：`<0x1d`（SIZE/ACTIVATE/CLOSE/ACTIVATEAPP）→
/// `<0x10e`（0x10d IME/0x51/0x7e/键盘四/0x102）→ `<0x201`（0x200 鼠标
/// 移动/0x10e/0x10f/0x112）→ `≥0x201` switch（鼠标八键/0x20a/0x215/
/// 0x281-0x285）→ 尾公共（空闲门写回〔仅 0x1c 生效〕+ 钩或 DefWindowProc）。
pub fn engine_input_wndproc(
    io: &mut impl EngineWndprocIo,
    st: &mut EngineInputState,
    hwnd: u32,
    msg: u32,
    wparam: u32,
    lparam: u32,
) -> u32 {
    let mut lparam = lparam;
    // 尾写回值：仅 0x1c 写新值（wparam）；余路写回原值=无操作
    let mut idle_write: Option<u32> = None;
    if msg < 0x1d {
        idle_write = Some(wparam); // raw uVar1 = param_1（0x1c 路保留）
        if msg != wmsg::WM_ACTIVATEAPP {
            idle_write = None; // raw uVar1 = DAT_6fb673ec（写回原值）
            if msg == wmsg::WM_SIZE {
                size_displaychange_shared(st, msg, lparam);
            } else if msg == wmsg::WM_ACTIVATE {
                st.button_mask = 0;
                enqueue(st, hwnd, msg, 0, 0, 0);
            } else if msg == msg::WM_CLOSE {
                enqueue(st, hwnd, msg, 0, 0, 0);
                return 0; // raw LAB_6f15373a
            }
        }
    } else if msg < 0x10E {
        if msg == msg::WM_IME_STARTCOMPOSITION {
            return ime_gated(st, hwnd, msg, wparam, lparam);
        }
        match msg {
            msg::WM_INPUTLANGCHANGE => {
                enqueue(st, hwnd, msg, wparam, lparam, 0);
                return 1; // raw switchD_6f1537c2_caseD_51
            }
            msg::WM_DISPLAYCHANGE => {
                size_displaychange_shared(st, msg, lparam);
            }
            wmsg::WM_KEYDOWN | msg::WM_KEYUP | msg::WM_SYSKEYDOWN | msg::WM_SYSKEYUP => {
                // 键码门（VK=消息 wParam；raw 寄存器装载未显——Win32 契约面）
                match key_gate(wparam) {
                    None => { /* 未映射：落尾（raw break） */ }
                    Some(code) => {
                        // 入队字段=伪码字面 lParam&0xffff（e0174 未决②沿留）
                        enqueue(st, hwnd, msg, lparam & 0xFFFF, 0, 0);
                        if code != targets::ENGINE_KEY_F4 {
                            if code != targets::ENGINE_KEY_ALT {
                                return 0;
                            }
                            // alt（码 2）：钩在→钩尾；否则返 0
                            if !st.input_sink_installed {
                                return 0;
                            }
                        } else {
                            // F4（码 0x303）：修饰键探针；0→返 0，非 0→落尾
                            if !io.modifier_probe() {
                                return 0;
                            }
                        }
                    }
                }
            }
            super::pump::WM_CHAR if 0x1F < wparam => {
                if 0x7F < (wparam & 0xFF) {
                    let _ = io.get_acp(); // 返回值不被消费（调用形状）
                }
                // 字段=伪码字面 (short)lParam（e0174 未决②沿留）
                enqueue(st, hwnd, msg, sext16(lparam), 0, 0);
                return 0;
            }
            // WM_CHAR ≤0x1f 控制字符：落尾（raw switch 落空）
            _ => { /* 落尾 */ }
        }
    } else if msg < 0x201 {
        if msg == msg::WM_MOUSEMOVE {
            let (sx, sy) = io.get_cursor_pos();
            if st.mouse_mode_gate == 0 {
                // 绝对模式：ScreenToClient 坐标转换 + 缓存
                let (cx, cy) = io.screen_to_client(hwnd, sx, sy);
                enqueue(st, hwnd, msg, cx as u32, cy as u32, 0);
                mouse_cache_store(st, cx, cy);
            } else if sx != st.recenter_anchor.0 || sy != st.recenter_anchor.1 {
                // Δ模式：与回中锚点差值入队 + 回中（锚点相等则静默）
                let (ax, ay) = st.recenter_anchor;
                enqueue(
                    st,
                    hwnd,
                    msg,
                    sx.wrapping_sub(ax) as u32,
                    sy.wrapping_sub(ay) as u32,
                    0,
                );
                cursor_recenter(io, st);
            }
        } else if msg == msg::WM_IME_ENDCOMPOSITION || msg == msg::WM_IME_COMPOSITION {
            return ime_gated(st, hwnd, msg, wparam, lparam);
        } else if msg == wmsg::WM_SYSCOMMAND {
            if wparam == wmsg::SC_CLOSE as u32 {
                enqueue(st, hwnd, msg, 0, 0, 0);
                return 0; // raw goto LAB_6f15373a
            }
            if st.input_sink_installed {
                // 钩尾（raw goto LAB_6f153784——次序在 SC_KEYMENU 之前）
                if let Some(v) = idle_write {
                    st.idle_gate = v;
                }
                return io.input_sink(wparam, lparam);
            }
            if wparam == targets::SC_KEYMENU as u32 {
                return 0;
            }
            // 余：DefWindowProcA（raw goto LAB_6f153c1c）
            return io.def_window_proc(hwnd, msg, wparam, lparam);
        }
    } else {
        match msg {
            0x201 | 0x202 | 0x204 | 0x205 | 0x207 | 0x208 | 0x20B | 0x20C => {
                let lparam_hi = (lparam >> 16) as u16 as i16;
                match mouse_button_gate(msg, lparam_hi) {
                    None => { /* 门失败：落尾（raw break） */ }
                    Some(mask) => {
                        if PRESS_FAMILY.contains(&msg) {
                            if st.button_mask == 0 {
                                io.set_capture(hwnd);
                            }
                            st.button_mask |= mask;
                        } else {
                            st.button_mask &= !mask;
                            if st.button_mask == 0 {
                                st.release_guard = 1;
                                io.release_capture();
                                st.release_guard = 0;
                            }
                        }
                        enqueue(st, hwnd, msg, sext16(lparam), sext16(lparam >> 16), 0);
                        if msg != 0x20B {
                            if msg != 0x20C {
                                return 0;
                            }
                            return 1;
                        }
                        return 1;
                    }
                }
            }
            msg::WM_MOUSEWHEEL => {
                enqueue(st, hwnd, msg, sext16(lparam), sext16(lparam >> 16), 0);
                return 0;
            }
            msg::WM_CAPTURECHANGED => {
                // E-0174 D7 表误名 WM_MOUSEHWHEEL——勘误候选见模块档
                if st.release_guard == 0 {
                    st.button_mask = 0;
                    let (sx, sy) = io.get_cursor_pos();
                    let (cx, cy) = io.screen_to_client(hwnd, sx, sy);
                    enqueue(st, hwnd, msg, cx as u32, cy as u32, 0);
                    return 0;
                }
                // 守卫非 0（自释放期）：落尾
            }
            msg::WM_IME_SETCONTEXT => {
                if st.ime_gate != 0 {
                    enqueue(st, hwnd, msg, wparam, lparam, 0);
                }
                lparam = 0; // raw param_2 = 0（不画 IME 组字窗）后落尾
            }
            msg::WM_IME_NOTIFY => {
                if st.ime_gate == 0 {
                    return 1;
                }
                enqueue(st, hwnd, msg, wparam, lparam, 0);
                return 1;
            }
            msg::WM_IME_CONTROL | msg::WM_IME_COMPOSITIONFULL | msg::WM_IME_SELECT => {
                return 0; // 吞
            }
            _ => { /* 落尾 */ }
        }
    }
    // 尾公共：空闲门写回（仅 0x1c 生效）→ 钩或 DefWindowProc
    if let Some(v) = idle_write {
        st.idle_gate = v;
    }
    if !st.input_sink_installed {
        return io.def_window_proc(hwnd, msg, wparam, lparam);
    }
    io.input_sink(wparam, lparam)
}
