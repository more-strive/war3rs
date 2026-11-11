//! 输入回放通道（外部驱动，ADR-0001 §决策 2；不做 DLL 注入）：
//! - `SendInput`：全局注入（用户真实路径，需目标窗前台）；
//! - `PostMessage`：定向投递到原版主窗（E-0078 类名契约定位）。
//!
//! 单事件粒度：down/up 由时间线展开层已拆分，本层只执行单相位操作；
//! 键 `lParam` 采用公开 Win32 约定（down=0x00000001，up=0xC0000001；
//! 扫描码 0——E-0094 分发器按 VK/消息类型路由，扫描码不参与 UI 键路由）。

#![cfg(windows)]

use war3::harness::{KeyPhase, MouseButton};

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, PostMessageA, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN,
    WM_MBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

/// 输入通道（声明与解析平台无关，见 `channel`；此处为 FFI 实现别名）。
pub use crate::channel::Injector;

/// 单相位键盘事件回放。
pub fn inject_key(
    injector: Injector,
    hwnd: Option<HWND>,
    vk: u16,
    phase: KeyPhase,
) -> Result<(), String> {
    match injector {
        Injector::SendInput => {
            let flags = match phase {
                KeyPhase::Down | KeyPhase::Tap => {
                    windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS(0)
                }
                KeyPhase::Up => KEYEVENTF_KEYUP,
            };
            let input = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(vk),
                        wScan: 0,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let n = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
            if n != 1 {
                return Err(format!("SendInput 注入失败（返回 {n}）"));
            }
            Ok(())
        }
        Injector::PostMessage => {
            let hwnd = hwnd.ok_or_else(|| "PostMessage 通道需要已定位的原版窗口".to_string())?;
            let (msg, lparam) = match phase {
                KeyPhase::Down | KeyPhase::Tap => (WM_KEYDOWN, 0x0000_0001usize),
                KeyPhase::Up => (WM_KEYUP, 0xC000_0001usize),
            };
            unsafe {
                PostMessageA(
                    Some(hwnd),
                    msg,
                    WPARAM(vk as usize),
                    LPARAM(lparam as isize),
                )
            }
            .map_err(|e| format!("PostMessageA 失败：{e}"))?;
            Ok(())
        }
    }
}

/// 单相位鼠标事件回放（`x,y` 屏幕坐标）。
pub fn inject_mouse(
    injector: Injector,
    hwnd: Option<HWND>,
    button: MouseButton,
    x: i32,
    y: i32,
    phase: KeyPhase,
) -> Result<(), String> {
    match injector {
        Injector::SendInput => {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                MOUSEEVENTF_LEFTDOWN as L_DOWN, MOUSEEVENTF_LEFTUP as L_UP,
                MOUSEEVENTF_MIDDLEDOWN as M_DOWN, MOUSEEVENTF_MIDDLEUP as M_UP,
                MOUSEEVENTF_RIGHTDOWN as R_DOWN, MOUSEEVENTF_RIGHTUP as R_UP, MOUSE_EVENT_FLAGS,
            };
            // 先绝对移动到目标点，再注入按键相位。
            let (ax, ay) = to_absolute(x, y);
            let move_input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: windows::Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
                        dx: ax,
                        dy: ay,
                        mouseData: 0,
                        dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let btn_flags: MOUSE_EVENT_FLAGS = match (button, phase) {
                (MouseButton::Left, KeyPhase::Down | KeyPhase::Tap) => L_DOWN,
                (MouseButton::Left, KeyPhase::Up) => L_UP,
                (MouseButton::Right, KeyPhase::Down | KeyPhase::Tap) => R_DOWN,
                (MouseButton::Right, KeyPhase::Up) => R_UP,
                (MouseButton::Middle, KeyPhase::Down | KeyPhase::Tap) => M_DOWN,
                (MouseButton::Middle, KeyPhase::Up) => M_UP,
            };
            let btn_input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: windows::Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: 0,
                        dwFlags: btn_flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let n = unsafe {
                SendInput(
                    &[move_input, btn_input],
                    std::mem::size_of::<INPUT>() as i32,
                )
            };
            if n != 2 {
                return Err(format!("SendInput 鼠标注入失败（返回 {n}）"));
            }
            Ok(())
        }
        Injector::PostMessage => {
            let hwnd = hwnd.ok_or_else(|| "PostMessage 通道需要已定位的原版窗口".to_string())?;
            // 客户区坐标换算（WM_LBUTTONDOWN 系 lParam = MAKELPARAM(cx, cy)）。
            let mut pt = POINT { x, y };
            let ok = unsafe { ScreenToClient(hwnd, &mut pt) };
            if !ok.as_bool() {
                return Err("ScreenToClient 失败".into());
            }
            let lparam = ((pt.y as u16 as usize) << 16) | (pt.x as u16 as usize);
            let msg = match (button, phase) {
                (MouseButton::Left, KeyPhase::Down | KeyPhase::Tap) => WM_LBUTTONDOWN,
                (MouseButton::Left, KeyPhase::Up) => WM_LBUTTONUP,
                (MouseButton::Right, KeyPhase::Down | KeyPhase::Tap) => WM_RBUTTONDOWN,
                (MouseButton::Right, KeyPhase::Up) => WM_RBUTTONUP,
                (MouseButton::Middle, KeyPhase::Down | KeyPhase::Tap) => WM_MBUTTONDOWN,
                (MouseButton::Middle, KeyPhase::Up) => WM_MBUTTONUP,
            };
            unsafe { PostMessageA(Some(hwnd), msg, WPARAM(0), LPARAM(lparam as isize)) }
                .map_err(|e| format!("PostMessageA 鼠标失败：{e}"))?;
            Ok(())
        }
    }
}

/// 屏幕坐标 → SendInput 绝对归一化坐标（虚拟桌面 0..65535）。
fn to_absolute(x: i32, y: i32) -> (i32, i32) {
    unsafe {
        let sx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let sy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let sw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let sh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        let dx = ((x - sx) * 65535) / (sw - 1).max(1);
        let dy = ((y - sy) * 65535) / (sh - 1).max(1);
        (dx, dy)
    }
}
