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

fn no_session_note(norm: &NormalizedInput) -> &'static str {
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
