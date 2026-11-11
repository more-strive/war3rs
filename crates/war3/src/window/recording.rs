//! 记录后端：按 E-0012 契约断言调用序列/参数的确定性测试设施。

use super::backend::{CursorName, WindowApi};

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
