//! 记录后端：按 E-0012 契约断言调用序列/参数的确定性测试设施；
//! 泵侧（E-0104 契约）的 Recording 后端同驻本模块——默认档测试全走
//! 记录面（win32 真后端在 feature 门内，运行期验证沿留）。

use std::collections::VecDeque;

use super::backend::{CursorName, WindowApi};
use super::pump::{PumpHost, UiMsg};

/// 一次后端调用的完整参数记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    GetModuleHandle,
    LoadImageIcon {
        name: String,
    },
    LoadCursor {
        name: CursorName,
    },
    RegisterClassEx {
        style: u32,
        wndproc: usize,
        class: String,
    },
    RegisterClass {
        style: u32,
        wndproc: usize,
        class: String,
    },
    CreateWindowEx {
        ex: u32,
        class: String,
        title: String,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        param: u32,
    },
    ShowWindow {
        hwnd: u32,
        cmd: i32,
    },
}

/// 记录后端：可注入失败位（`cursor_fail`/`register_ex_fail`/`register_fail`/
/// `create_fail`），句柄按调用序递增（0 表示失败）。
#[derive(Debug, Default)]
pub struct RecordingBackend {
    pub calls: Vec<Call>,
    pub cursor_fail: bool,
    pub register_ex_fail: bool,
    pub register_fail: bool,
    pub create_fail: bool,
    next: u32,
}

impl RecordingBackend {
    pub fn new() -> Self {
        Self::default()
    }

    fn handle(&mut self, fail: bool) -> u32 {
        if fail {
            0
        } else {
            self.next += 1;
            self.next
        }
    }
}

impl WindowApi for RecordingBackend {
    fn get_module_handle(&mut self) -> u32 {
        self.calls.push(Call::GetModuleHandle);
        self.handle(false)
    }

    fn load_image_icon(&mut self, name: &str) -> u32 {
        self.calls.push(Call::LoadImageIcon {
            name: name.to_owned(),
        });
        self.handle(false)
    }

    fn load_cursor(&mut self, name: CursorName) -> u32 {
        self.calls.push(Call::LoadCursor { name });
        self.handle(self.cursor_fail)
    }

    fn register_class_ex(&mut self, style: u32, wndproc: usize, class: &str) -> u16 {
        self.calls.push(Call::RegisterClassEx {
            style,
            wndproc,
            class: class.to_owned(),
        });
        if self.register_ex_fail {
            0
        } else {
            1
        }
    }

    fn register_class(&mut self, style: u32, wndproc: usize, class: &str) -> u16 {
        self.calls.push(Call::RegisterClass {
            style,
            wndproc,
            class: class.to_owned(),
        });
        if self.register_fail {
            0
        } else {
            1
        }
    }

    fn create_window_ex(
        &mut self,
        ex: u32,
        class: &str,
        title: &str,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        param: u32,
    ) -> u32 {
        self.calls.push(Call::CreateWindowEx {
            ex,
            class: class.to_owned(),
            title: title.to_owned(),
            style,
            x,
            y,
            w,
            h,
            param,
        });
        self.handle(self.create_fail)
    }

    fn show_window(&mut self, hwnd: u32, cmd: i32) {
        self.calls.push(Call::ShowWindow { hwnd, cmd });
    }
}

// ---------------------------------------------------------------------------
// 泵侧记录后端（E-0104 契约：PumpHost 的默认档确定性实现）
// ---------------------------------------------------------------------------

/// 泵宿主调用记录项（`PumpHost` 十一钩逐调用落档；脚本结果随记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PumpCall {
    /// `PeekMessageA`（PM_NOREMOVE 探询）结果。
    Peek(bool),
    /// `GetMessageA` 结果（false=WM_QUIT）。
    Get(bool),
    /// `TranslateMessage`。
    Translate,
    /// `DispatchMessageA`（消息号随记）。
    Dispatch { message: u32 },
    /// 引擎预滤消费位。
    Prefilter(bool),
    /// 退出对复查 `[0x6fbdab7c]!=[0x6fbdab78]`（true=失配出环）。
    ExitPair(bool),
    /// WM_QUIT 路宿主态槽写（值 0xE）。
    QuitState(u32),
    /// 空闲链门读 `[0x6fb673ec]==0`。
    IdleGate(bool),
    /// 空闲探针 `FUN_6f155870()` 非零。
    IdleProbe(bool),
    /// 空闲工作体 `FUN_6f1552e0→Sleep`。
    IdleWork,
    /// 出环尾序。
    ExitTail,
}

/// 泵记录后端：脚本驱动 peek/get/预滤/退出对四读数 + 消息注入；调用序
/// 全落档（`calls`）。脚本耗尽后的缺省：peek/get=false（无消息/WM_QUIT）、
/// 预滤=false（未消费）、退出对=false（相等）——与 raw 循环回环语义对齐。
#[derive(Debug, Default)]
pub struct RecordingPump {
    /// 调用序全档。
    pub calls: Vec<PumpCall>,
    /// peek 结果脚本（raw：PM_NOREMOVE 探询返回值）。
    pub peek_script: VecDeque<bool>,
    /// get 结果脚本（raw：GetMessageA==0 即 WM_QUIT）。
    pub get_script: VecDeque<bool>,
    /// 预滤消费脚本。
    pub prefilter_script: VecDeque<bool>,
    /// 退出对失配脚本（true=失配→出环落尾）。
    pub pair_script: VecDeque<bool>,
    /// 消息序列（get 为真弹出消费；peek 为真只窥视首条）。
    pub messages: VecDeque<UiMsg>,
    /// 空闲链门开（`[0x6fb673ec]==0` 语义）。
    pub idle_gate_open: bool,
    /// 空闲探针非零。
    pub idle_probe_fires: bool,
    /// `write_quit_state` 末次写入。
    pub quit_state: Option<u32>,
    /// `exit_tail` 计数。
    pub tail_count: u32,
}

impl RecordingPump {
    pub fn new() -> Self {
        Self::default()
    }

    /// 净分派环脚本（最常用形状）：peek=true→get=true→预滤未消费→
    /// Translate/Dispatch→复探询 false（空闲收尾）——一条消息完整走环。
    pub fn net_dispatch(msg: UiMsg) -> Self {
        let mut p = RecordingPump::new();
        p.peek_script.push_back(true);
        p.get_script.push_back(true);
        p.messages.push_back(msg);
        p
    }
}

impl PumpHost for RecordingPump {
    fn peek(&mut self, msg: &mut UiMsg) -> bool {
        let r = self.peek_script.pop_front().unwrap_or(false);
        if r {
            if let Some(m) = self.messages.front() {
                *msg = *m;
            }
        }
        self.calls.push(PumpCall::Peek(r));
        r
    }

    fn get(&mut self, msg: &mut UiMsg) -> bool {
        let r = self.get_script.pop_front().unwrap_or(false);
        if r {
            if let Some(m) = self.messages.pop_front() {
                *msg = m;
            }
        }
        self.calls.push(PumpCall::Get(r));
        r
    }

    fn translate(&mut self, _msg: &UiMsg) {
        self.calls.push(PumpCall::Translate);
    }

    fn dispatch(&mut self, msg: &UiMsg) {
        self.calls.push(PumpCall::Dispatch {
            message: msg.message,
        });
    }

    fn prefilter(&mut self, _msg: &mut UiMsg) -> bool {
        let r = self.prefilter_script.pop_front().unwrap_or(false);
        self.calls.push(PumpCall::Prefilter(r));
        r
    }

    fn exit_pair_changed(&mut self) -> bool {
        let r = self.pair_script.pop_front().unwrap_or(false);
        self.calls.push(PumpCall::ExitPair(r));
        r
    }

    fn write_quit_state(&mut self, value: u32) {
        self.quit_state = Some(value);
        self.calls.push(PumpCall::QuitState(value));
    }

    fn idle_gate_open(&mut self) -> bool {
        self.calls.push(PumpCall::IdleGate(self.idle_gate_open));
        self.idle_gate_open
    }

    fn idle_probe(&mut self) -> bool {
        self.calls.push(PumpCall::IdleProbe(self.idle_probe_fires));
        self.idle_probe_fires
    }

    fn idle_work(&mut self) {
        self.calls.push(PumpCall::IdleWork);
    }

    fn exit_tail(&mut self) {
        self.tail_count += 1;
        self.calls.push(PumpCall::ExitTail);
    }
}
