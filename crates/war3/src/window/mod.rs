//! 窗口创建契约层：Game.dll 注册类与创建序列的产品化。
//!
//! 证据：E-0012（创建序列全档）、E-0018（wndproc/光标回退）、E-0056/E-0087
//! （本窗取证线的常量比对口径与 wndproc 锚）。结构：
//! - [`contract`]：常量与样式分解（公开 SDK 值对照，同 E-0056 GL 常量口径）；
//! - [`backend`]：`WindowApi` 后端抽象 + 两条创建序列函数（E-0012 转录）；
//! - [`recording`]：记录后端（确定性契约断言；泵侧 `RecordingPump` 同驻）；
//! - [`win32`]：feature="win32" 门内 FFI 真后端（默认档为空占位类型；
//!   泵四消息 API 静态接线=Win32Pump）；
//! - [`wndproc`]：双 wndproc 消息处理契约（E-0099：主窗/BlizPlay raw 逐行转录）；
//! - [`input_wndproc`]：引擎输入回调 wndproc（E-0142/E-0174 D7：
//!   `FUN_6f153710` 20 行消息表+键码/掩码门+坐标转换+环形入队）。

pub mod backend;
pub mod contract;
pub mod cursor;
pub mod dispatch;
pub mod input;
pub mod input_wndproc;
pub mod recording;
pub mod win32;
pub mod wndproc;

pub use backend::{
    create_blizplay_window, create_main_window, BlizPlayState, CursorName, WindowApi,
};
pub use contract::{icon_slot, Mode};
pub mod observer;
pub mod pump;

pub use pump::{
    deliver_event, engine_prefilter, run_pump, ui_dispatch, GlueEvent, PumpOutcome, UiMsg,
};

pub use input_wndproc::{
    cursor_recenter, engine_input_wndproc, key_gate, mouse_button_gate, EngineInputState,
    EngineWndprocIo,
};
