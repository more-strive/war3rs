//! 输入来源域与归一化（输入与命令域窗口·队列刀：E-0174 D7 × E-0117 ②④ ×
//! E-0094 ④ 消费——把 Win32 引擎输入回调环记录与 winit 事件归一为
//! [`super::InputEvent`] 可消费的来源面）。
//!
//! 纪律（任务边界 6）：winit 事件只是输入来源**之一**——本模块只做
//! 「winit 形状→VK 域」的宿主侧适配与来源标记，**不得反推原版未证行为**；
//! 原版输入面=E-0174 D7 引擎输入回调（Win32 消息域）。
//!
//! 环记录字段口径（E-0174 未决② 沿留注记）：键盘族入队字段=伪码字面
//! `lParam&0xffff`（公开 SDK=重复计数；引擎对该字段的消费语义未证——
//! 归一化按公开 SDK 契约分类，显式标注 U1）；VK 不在环记录内 ⇒ 键值由
//! 宿主供给（wndproc 调用点持有 wParam）。

use super::{InputEvent, KeyKind};
use crate::window::input_wndproc::{key_gate, mouse_button_gate, msg as d7msg, PRESS_FAMILY};
use crate::window::pump::RingLog16;

// ===== 来源域 =====

/// 输入来源（审计三元组之一：来源/序号/路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOrigin {
    /// Win32 引擎输入回调环记录（E-0174 D7：FUN_6f153710→FUN_6f153650）。
    Win32Ring,
    /// winit 事件（宿主窗口栈；来源标记=适配面，原版无此通道——不得反推）。
    Winit,
    /// 宿主/测试注入（headless 显式输入面，沿 `evtrt` 惯例）。
    Host,
}

impl InputOrigin {
    /// journal 标签（出站条目 `origin` 域直用）。
    pub fn label(self) -> &'static str {
        match self {
            InputOrigin::Win32Ring => "win32-ring",
            InputOrigin::Winit => "winit",
            InputOrigin::Host => "host",
        }
    }
}

// ===== 键分类（公开 SDK 契约面，U1 注记） =====

/// 环记录键盘族消息号（E-0174 D7 逐消息表）。
pub mod key_msg {
    pub const WM_KEYDOWN: u32 = 0x0100;
    pub const WM_KEYUP: u32 = 0x0101;
    pub const WM_SYSKEYDOWN: u32 = 0x0104;
    pub const WM_SYSKEYUP: u32 = 0x0105;
}

/// 由环记录 (msg, f2=重复计数) 分类键事件三态。
///
/// 按下类 msg∈{0x100,0x104}：重复计数>1 → [`KeyKind::Repeat`]，否则
/// [`KeyKind::Press`]；释放类 msg∈{0x101,0x105} → [`KeyKind::Release`]
/// （释放类重复计数无意义，恒 Release）。非键盘 msg=None。
/// **U1**：分类=公开 SDK 对 `lParam&0xffff` 字段的契约读法；引擎侧逐消息
/// 消费语义未证（e0174 未决② 同族）。
pub fn key_kind_from_ring(msg: u32, repeat: u16) -> Option<KeyKind> {
    match msg {
        key_msg::WM_KEYDOWN | key_msg::WM_SYSKEYDOWN => Some(if repeat > 1 {
            KeyKind::Repeat
        } else {
            KeyKind::Press
        }),
        key_msg::WM_KEYUP | key_msg::WM_SYSKEYUP => Some(KeyKind::Release),
        _ => None,
    }
}

/// winit 键输入形状（宿主侧适配面：winit `KeyboardInput` 的 VK 域投影；
/// **不依赖 winit crate**——由宿主窗口栈转写，`repeat`=winit 重复旗标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinitKeyInput {
    /// 宿主转写的 VK 值（物理键→VK 映射=宿主域，非引擎行为）。
    pub vk: u32,
    /// 是否自动重复（winit 重复旗标直转）。
    pub repeat: bool,
    /// 按下/释放。
    pub pressed: bool,
}

// ===== 环记录归一化 =====

/// 归一化输入（来源保留；未在库面结构化承载不丢弃）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalizedInput {
    /// 键盘族（vk=宿主供给；engine_code=`key_gate` 引擎键码域）。
    Key {
        vk: u32,
        kind: KeyKind,
        repeat: u16,
        engine_code: Option<u32>,
    },
    /// 修饰键探针读数（E-0117 事实④：which→VK→GetKeyState&0xf000——
    /// **消费期活读**，非事件流镜像；宿主供给）。
    ModifierProbe {
        which: u32,
        vk: u32,
        down: bool,
    },
    /// WM_ACTIVATE 环记录（f 字段=(0,0,0)——**方向未承载**；已证效果=
    /// 鼠标按键掩码清零，[`FOCUS_LOSS_EFFECTS`]）。
    FocusChange,
    /// WM_ACTIVATEAPP 效果（空闲门 DAT_6fb673ec=wParam；**无环记录**——
    /// 宿主由 EngineInputState.idle_gate 变化供给）。
    FocusApp {
        idle_gate: u32,
    },
    /// WM_CLOSE / WM_SYSCOMMAND SC_CLOSE。
    Close {
        sys: bool,
    },
    /// 鼠标八键（掩码位已过 `mouse_button_gate`；x/y=客户端域）。
    MouseButton {
        mask: u32,
        pressed: bool,
        x: i32,
        y: i32,
    },
    /// WM_MOUSEMOVE（absolute=真：客户端坐标；假：Δ+回中）。
    MouseMove {
        absolute: bool,
        a: i32,
        b: i32,
    },
    /// WM_MOUSEWHEEL（x/y=字面 sext(lParam) 对）。
    Wheel {
        x: i32,
        y: i32,
    },
    /// WM_CHAR（载体=伪码字面 sext(lParam)——非字符码，e0174 未决②）。
    Char {
        carrier: i16,
    },
    /// IME 族（0x10d/0x10e/0x10f/0x281/0x282 入队形态；0x283-0x285 吞三）。
    Ime {
        enqueued: bool,
    },
    /// WM_INPUTLANGCHANGE / WM_DISPLAYCHANGE。
    LangChange,
    DisplayChange,
    /// WM_CAPTURECHANGED（守卫==0 路：掩码清+光标客户端坐标入队）。
    CaptureLost {
        x: i32,
        y: i32,
    },
    /// 未在库消息域（结构化承载；含泵域未映射消息——不造面）。
    Unsupported {
        msg: u32,
        note: &'static str,
    },
}

/// `(int)(short)x`（环记录字段符号扩展读回）。
fn sext16(x: u32) -> i32 {
    x as u16 as i16 as i32
}

/// 环记录归一化（E-0174 D7 逐消息表：仅列**有入队形态**的消息；其余消息
/// 号=Unsupported——无入队面的消息不会出现在环内，出现即为宿主注入域）。
///
/// 键盘族返回 [`NormalizedInput::Key`] 的 `vk=0` 占位（VK 不在环记录——
/// 宿主经 [`ring_key`] 供给键值）；鼠标类坐标取 f2/f3 域。
pub fn normalize_ring(rec: &[u32; 5]) -> NormalizedInput {
    let [_, msg, f2, f3, _] = *rec;
    match msg {
        key_msg::WM_KEYDOWN | key_msg::WM_KEYUP | key_msg::WM_SYSKEYDOWN | key_msg::WM_SYSKEYUP => {
            let repeat = (f2 & 0xFFFF) as u16;
            let kind = key_kind_from_ring(msg, repeat).expect("键盘族 msg 已在匹配域");
            NormalizedInput::Key {
                vk: 0,
                kind,
                repeat,
                engine_code: None,
            }
        }
        0x06 => NormalizedInput::FocusChange, // WM_ACTIVATE（wndproc::msg 域）
        d7msg::WM_CLOSE => NormalizedInput::Close { sys: false },
        d7msg::WM_INPUTLANGCHANGE => NormalizedInput::LangChange,
        d7msg::WM_DISPLAYCHANGE => NormalizedInput::DisplayChange,
        crate::window::pump::WM_CHAR => NormalizedInput::Char {
            carrier: f2 as u16 as i16,
        },
        d7msg::WM_MOUSEMOVE => NormalizedInput::MouseMove {
            absolute: true, // 方式门读数不在记录内——宿主经 EngineInputState 供给
            a: sext16(f2),
            b: sext16(f3),
        },
        0x201 | 0x202 | 0x204 | 0x205 | 0x207 | 0x208 | 0x20B | 0x20C => {
            let lparam_hi = (f3 as u16) as i16;
            let mask = mouse_button_gate(msg, lparam_hi).expect("门已过的消息才有入队形态");
            NormalizedInput::MouseButton {
                mask,
                pressed: PRESS_FAMILY.contains(&msg),
                x: sext16(f2),
                y: sext16(f3),
            }
        }
        d7msg::WM_MOUSEWHEEL => NormalizedInput::Wheel {
            x: sext16(f2),
            y: sext16(f3),
        },
        d7msg::WM_CAPTURECHANGED => NormalizedInput::CaptureLost {
            x: sext16(f2),
            y: sext16(f3),
        },
        0x112 => NormalizedInput::Close { sys: true }, // WM_SYSCOMMAND（SC_CLOSE 形态）
        d7msg::WM_IME_STARTCOMPOSITION
        | d7msg::WM_IME_ENDCOMPOSITION
        | d7msg::WM_IME_COMPOSITION
        | d7msg::WM_IME_SETCONTEXT
        | d7msg::WM_IME_NOTIFY => NormalizedInput::Ime { enqueued: true },
        other => NormalizedInput::Unsupported {
            msg: other,
            note: "环内无此消息入队形态（E-0174 D7 表外）",
        },
    }
}

/// 键盘族环记录+宿主 VK → 归一化键事件（engine_code 过 `key_gate`）。
pub fn ring_key(vk: u32, rec: &[u32; 5]) -> NormalizedInput {
    let [_, msg, f2, _, _] = *rec;
    let repeat = (f2 & 0xFFFF) as u16;
    let kind = key_kind_from_ring(msg, repeat).unwrap_or(KeyKind::Press);
    NormalizedInput::Key {
        vk,
        kind,
        repeat,
        engine_code: key_gate(vk),
    }
}

/// winit 键 → 归一化键事件（来源域适配面；VK 域宿主转写，不反推引擎）。
pub fn winit_key(input: WinitKeyInput) -> NormalizedInput {
    NormalizedInput::Key {
        vk: input.vk,
        kind: match (input.pressed, input.repeat) {
            (false, _) => KeyKind::Release,
            (true, true) => KeyKind::Repeat,
            (true, false) => KeyKind::Press,
        },
        repeat: input.repeat as u16,
        engine_code: key_gate(input.vk),
    }
}

// ===== 宿主域构造器（P1 客户端窗口输入面·2026-11-16；winit 鼠标/滚轮/
// 焦点/关闭适配的单一源——掩码/坐标语义全经 E-0174 D7 同源表，零复制） =====

/// 宿主鼠标键（winit `MouseButton` 的域投影；非 winit crate 类型——
/// headless 脚本注入同面复用）。
///
/// 掩码位经 [`mouse_button_gate`]（E-0174 D7 掩码门单一源）：Left=1/
/// **Right=4/Middle=2**（引擎自有表，与公开 MK_* 旗标位序不同，勿按公开
/// 位序改写）/X1=8/X2=0x10（按 HIWORD 1/2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostMouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

impl HostMouseButton {
    /// (down 消息号, up 消息号, X 键 HIWORD 载荷)——消息族=公开 SDK 值；
    /// 掩码位仍由 [`mouse_button_gate`] 对消息号求值（单一源）。
    fn wm_family(self) -> (u32, u32, i16) {
        match self {
            HostMouseButton::Left => (0x201, 0x202, 0),
            HostMouseButton::Right => (0x204, 0x205, 0),
            HostMouseButton::Middle => (0x207, 0x208, 0),
            // X 键对：0x20B/0x20C 同族，HIWORD 载荷区分 X1/X2（公开 SDK）。
            HostMouseButton::X1 => (0x20B, 0x20C, 1),
            HostMouseButton::X2 => (0x20B, 0x20C, 2),
        }
    }
}

/// 宿主鼠标键事件 → 归一化（掩码位经掩码门单一源）。字段口径：
/// `x`=f2=客户域 x；`y`=f3——**左/中/右键=客户域 y，X 键族=HIWORD
/// 指示位（1/2）**（WM_XBUTTON* 的 HIWORD 是 XBUTTON1/2 指示位而非
/// 坐标，公开 SDK——与 wndproc 入队字面 `sext16(lParam>>16)` 同位形）。
pub fn host_mouse_button(
    button: HostMouseButton,
    pressed: bool,
    x: i32,
    y: i32,
) -> NormalizedInput {
    let (down, up, hi) = button.wm_family();
    let msg = if pressed { down } else { up };
    let mask = mouse_button_gate(msg, hi).expect("宿主键族恒在掩码门表内");
    NormalizedInput::MouseButton {
        mask,
        pressed,
        x,
        y,
    }
}

/// 宿主鼠标移动 → 归一化（恒绝对客户坐标——winit 无 Δ+回中供给面；双模式
/// 门=引擎运行期读数 DAT_6fbdaa10（E-0174 D7），宿主域不可复原）。
pub fn host_mouse_move(x: i32, y: i32) -> NormalizedInput {
    NormalizedInput::MouseMove {
        absolute: true,
        a: x,
        b: y,
    }
}

/// 宿主滚轮 → 归一化（`delta`=WM_MOUSEWHEEL delta 域〔公开 SDK 每档
/// ±WHEEL_DELTA=120〕；`x`=客户域横坐标）。
pub fn host_wheel(x: i32, delta: i32) -> NormalizedInput {
    NormalizedInput::Wheel { x, y: delta }
}

/// 宿主窗口焦点迁移 → 归一化对（WM_ACTIVATE+WM_ACTIVATEAPP 共发——公开
/// SDK 语义：激活迁移两消息同到。WM_ACTIVATE 支=掩码清零效果（E-0174 D7
/// 转录分支不判方向）；WM_ACTIVATEAPP 支=空闲门写 wparam=active）。
pub fn host_focus(active: bool) -> [NormalizedInput; 2] {
    [
        NormalizedInput::FocusChange,
        NormalizedInput::FocusApp {
            idle_gate: u32::from(active),
        },
    ]
}

/// 宿主关闭请求 → 归一化（WM_CLOSE 形态；winit CloseRequested=WM_CLOSE
/// 公开 SDK 对应）。
pub fn host_close() -> NormalizedInput {
    NormalizedInput::Close { sys: false }
}

/// winit 宿主不适配族（结构化注记表——不造面；本刀 U-A 未决项单一源）。
pub const WINIT_UNADAPTED_FAMILIES: [(&str, &str); 2] = [
    (
        "WM_CHAR",
        "环载体=sext16(lParam) 字面（e0174 未决②，非字符码）——winit 无该域",
    ),
    (
        "IME 族",
        "门控入队字段 wparam/lparam（E-0174 D7）——winit 事件不含原始域",
    ),
];

// ===== 焦点失活面（已证效果锚） =====

/// 焦点失活已证效果清单（E-0174 D7；锚=input_wndproc::targets 单一源）。
pub const FOCUS_LOSS_EFFECTS: [(&str, u32); 3] = [
    (
        "WM_ACTIVATE → 按键掩码清零（DAT_6fbdaa30）+入队 (0,0,0)",
        crate::window::input_wndproc::targets::BUTTON_MASK as u32,
    ),
    (
        "WM_ACTIVATEAPP → 空闲门写（DAT_6fb673ec=wParam；无环记录）",
        crate::window::input_wndproc::targets::IDLE_GATE as u32,
    ),
    (
        "WM_CAPTURECHANGED（守卫==0）→ 掩码清+光标坐标入队",
        crate::window::input_wndproc::targets::RELEASE_GUARD as u32,
    ),
];

// ===== 来源化输入（总线喂入面） =====

/// 带来源的输入事件（`InputEvent` 公开形状零改动——来源在包裹层承载）。
#[derive(Debug, Clone, Copy)]
pub struct SourcedInput {
    pub origin: InputOrigin,
    pub event: InputEvent,
}

impl SourcedInput {
    pub fn new(origin: InputOrigin, event: InputEvent) -> Self {
        SourcedInput { origin, event }
    }

    /// Win32 环域键事件。
    pub fn win32_key(vk: u32, kind: KeyKind, gate: crate::glue::evtrt::ActivateGate) -> Self {
        Self::new(InputOrigin::Win32Ring, InputEvent::Key { vk, kind, gate })
    }

    /// winit 域键事件（来源标记=适配面；行为与同 VK 的 Host 输入一致，
    /// 不另立未证语义）。
    pub fn winit_key(vk: u32, kind: KeyKind, gate: crate::glue::evtrt::ActivateGate) -> Self {
        Self::new(InputOrigin::Winit, InputEvent::Key { vk, kind, gate })
    }

    /// 宿主注入。
    pub fn host(event: InputEvent) -> Self {
        Self::new(InputOrigin::Host, event)
    }

    /// 归一化输入 → 来源化泵输入（键盘族=泵键面；其余=结构化去向注记——
    /// 鼠标/IME/焦点等无会话命令面，进泵即 [`super::InputReject::NoSessionCommand`]，
    /// 不造面）。
    pub fn from_normalized(
        origin: InputOrigin,
        norm: NormalizedInput,
        gate: crate::glue::evtrt::ActivateGate,
    ) -> Self {
        let event = match norm {
            NormalizedInput::Key { vk, kind, .. } => InputEvent::Key { vk, kind, gate },
            NormalizedInput::Unsupported { note, .. } => InputEvent::Unknown(note),
            other => InputEvent::Unknown(no_session_note(&other)),
        };
        SourcedInput { origin, event }
    }
}

/// 无会话命令面族的结构化去向注记（单一源：`from_normalized` 折叠与
/// [`crate::game_input::route`] 四去向路由共用本表——不各写一份文案）。
pub fn no_session_note(norm: &NormalizedInput) -> &'static str {
    match norm {
        NormalizedInput::MouseButton { .. } => {
            "鼠标面无会话命令（E-0101⑥ 反证：鼠标点击不走 hwnd 解析器）"
        }
        NormalizedInput::MouseMove { .. } => "鼠标移动面：坐标转换域（E-0174 D7 双模式）",
        NormalizedInput::Wheel { .. } => "滚轮面：无会话命令面在证",
        NormalizedInput::Char { .. } => "字符面：WM_CHAR 载体=lParam 字面（e0174 未决②）",
        NormalizedInput::Ime { .. } => "IME 族：门控入队面（E-0174 D7）",
        NormalizedInput::FocusChange => "WM_ACTIVATE：效果域（掩码清零），无会话命令",
        NormalizedInput::FocusApp { .. } => "WM_ACTIVATEAPP：效果域（空闲门写），无环记录",
        NormalizedInput::Close { .. } => "关闭面：退出链域，非命令队列",
        NormalizedInput::LangChange => "输入语言切换：无会话命令面",
        NormalizedInput::DisplayChange => "显示模式变更：外框门域（E-0174 D7）",
        NormalizedInput::CaptureLost { .. } => "捕获丢失恢复形：效果域（掩码清+坐标入队）",
        NormalizedInput::ModifierProbe { .. } => "修饰键=探针活读（E-0117④），无事件流命令面",
        NormalizedInput::Key { .. } | NormalizedInput::Unsupported { .. } => {
            "未在库输入族（结构化承载）"
        }
    }
}

/// 从环形队列弹出并归一化（FIFO 序保真；键值待宿主二次供给——见
/// [`ring_key`]）。
pub fn pop_normalized(ring: &mut RingLog16) -> Option<NormalizedInput> {
    ring.pop().map(|rec| normalize_ring(&rec))
}

// ===== 带戳输入面（时间戳/修饰键快照/分类；输入与命令域窗口·消费刀
// 2026-11-16） =====
//
// 纪律：E-0174 D7/E-0117 ② 环记录五字段（+0/+4=ECX/EDX 载 hwnd/msg，
// +8/+0xC/+0x10=三栈参）**无时间戳域在档** ⇒ `ts_ms`=宿主供给的模型面
// 审计字段（沿 worldclock `advance(ts_ms)` 帧驱动口径），不冒充引擎读数、
// 不参门序判定；修饰键态=探针消费期活读（E-0117 ④）⇒ 快照=宿主供给
// GetKeyState 读数的 bool 化，非事件流镜像，不参激活门判定（无证据）。

/// 修饰键快照（E-0117 ④ 探针读数 bool 化；宿主供给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModifierSnapshot {
    /// CTRL（VK 0x11，which 0）。
    pub ctrl: bool,
    /// SHIFT（VK 0x10，which 1）。
    pub shift: bool,
    /// ALT（VK 0x12，which 2）。
    pub alt: bool,
}

impl ModifierSnapshot {
    /// 全抬起快捷常量（测试/调用方）。
    pub const REST: ModifierSnapshot = ModifierSnapshot {
        ctrl: false,
        shift: false,
        alt: false,
    };

    /// 探针读数构造（两段体=单一源：which→VK 用 [`crate::window::pump::
    /// modifier_vk`]，高位带判定用 [`crate::window::pump::modifier_state`]——
    /// 入参=宿主供给的 `GetKeyState(VK)` 返回值，E-0117 ④ `test cx,ax`
    /// 掩码 0xf000 语义）。
    pub fn probe(ctrl_ks: i16, shift_ks: i16, alt_ks: i16) -> Self {
        ModifierSnapshot {
            ctrl: crate::window::pump::modifier_state(ctrl_ks),
            shift: crate::window::pump::modifier_state(shift_ks),
            alt: crate::window::pump::modifier_state(alt_ks),
        }
    }
}

/// 带戳输入（`SourcedInput` 公开形状零改动——时间戳/修饰快照在包裹层）。
#[derive(Debug, Clone, Copy)]
pub struct StampedInput {
    /// 宿主供给帧时间戳（ms；模型面审计字段，见模块注）。
    pub ts_ms: i32,
    /// 修饰键快照（探针活读 bool 化；审计承载，不参门序）。
    pub modifiers: ModifierSnapshot,
    pub inner: SourcedInput,
}

impl StampedInput {
    pub fn new(ts_ms: i32, modifiers: ModifierSnapshot, inner: SourcedInput) -> Self {
        StampedInput {
            ts_ms,
            modifiers,
            inner,
        }
    }
}

/// 输入分类（带戳审计行的类面：goal=按下/释放/重复〔`Key.kind`〕/修饰键/
/// 焦点失活五类可区分+其余结构化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputClass {
    /// 键盘族（`engine_routed`=键面经 `key_face` 已归类非 Unrouted）。
    Key {
        vk: u32,
        kind: KeyKind,
        engine_routed: bool,
    },
    /// 修饰键探针活读（E-0117 ④：消费期读数，非事件流——载荷=读数本体）。
    ModifierProbe {
        which: u32,
        vk: u32,
        down: bool,
    },
    /// 焦点失活族（WM_ACTIVATE/WM_ACTIVATEAPP/WM_CAPTURECHANGED——已证效果
    /// 三项=[`FOCUS_LOSS_EFFECTS`]；键盘镜像清除写方未证=U2，模型不动镜像）。
    FocusLoss,
    /// 镜头平移 tick。
    CameraPanTick,
    /// 鼠标面（无会话命令——E-0101 ⑥ 反证）。
    Mouse,
    /// 滚轮/字符/IME/语言·显示变更/关闭（各无会话命令面，结构化注记域）。
    Wheel,
    Char,
    Ime,
    Env,
    Close,
    /// ESC/取消（UI 域路由，无会话命令）。
    EscapeKey,
    CancelRequest,
    /// 未在库输入族。
    Unsupported,
}

/// 泵输入事件分类（`InputEvent` 域）。
pub fn class_of_event(ev: &InputEvent) -> InputClass {
    match ev {
        InputEvent::Key { vk, kind, .. } => InputClass::Key {
            vk: *vk,
            kind: *kind,
            engine_routed: !matches!(super::key_face(*vk), super::KeyFace::Unrouted),
        },
        InputEvent::CameraPanTick { .. } => InputClass::CameraPanTick,
        InputEvent::Escape { .. } => InputClass::EscapeKey,
        InputEvent::CancelRequest => InputClass::CancelRequest,
        InputEvent::Unknown(_) => InputClass::Unsupported,
    }
}

/// 归一化输入分类（`NormalizedInput` 域——比泵事件域多出焦点/鼠标/探针等
/// 结构化类；`from_normalized` 折叠为 `Unknown(note)` 的各族在此保留类面）。
pub fn class_of_normalized(norm: &NormalizedInput) -> InputClass {
    match norm {
        NormalizedInput::Key { vk, kind, .. } => InputClass::Key {
            vk: *vk,
            kind: *kind,
            engine_routed: !matches!(super::key_face(*vk), super::KeyFace::Unrouted),
        },
        NormalizedInput::ModifierProbe { which, vk, down } => InputClass::ModifierProbe {
            which: *which,
            vk: *vk,
            down: *down,
        },
        NormalizedInput::FocusChange | NormalizedInput::FocusApp { .. } => InputClass::FocusLoss,
        NormalizedInput::MouseButton { .. } | NormalizedInput::MouseMove { .. } => {
            InputClass::Mouse
        }
        NormalizedInput::Wheel { .. } => InputClass::Wheel,
        NormalizedInput::Char { .. } => InputClass::Char,
        NormalizedInput::Ime { .. } => InputClass::Ime,
        NormalizedInput::LangChange | NormalizedInput::DisplayChange => InputClass::Env,
        NormalizedInput::Close { .. } => InputClass::Close,
        NormalizedInput::CaptureLost { .. } => InputClass::FocusLoss,
        NormalizedInput::Unsupported { .. } => InputClass::Unsupported,
    }
}
