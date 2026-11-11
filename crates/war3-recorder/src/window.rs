//! 原版窗口定位（E-0078 契约常量）：类名 `"Warcraft III"` 主窗查找与矩形读取。
//!
//! 外部驱动口径（ADR-0001 §决策 2）：只按窗口契约定位，不做 DLL 注入、
//! 不读进程内部状态。

#![cfg(windows)]

use windows::core::{s, PCSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowA, GetWindowRect, SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
};

/// 主窗类名（E-0078：`CLASS_MAIN` 契约，`FUN_6f0e7d10` 注册段转录）。
pub const CLASS_MAIN: &str = "Warcraft III";

/// 定位原版主窗。未找到（游戏未启动）显式报错，不猜测句柄。
/// FindWindowA 仅在类/窗口不存在（或参数非法——本工具不产生）时失败，
/// 因此任何失败都按「窗口未找到」口径报告。
pub fn find_war3_window() -> Result<HWND, String> {
    let hwnd = unsafe { FindWindowA(s!("Warcraft III"), PCSTR::null()) };
    match hwnd {
        Ok(h) if !h.0.is_null() => Ok(h),
        Ok(_) | Err(_) => Err(format!(
            "未找到类名 {CLASS_MAIN:?} 的窗口（原版进程未运行？）；recorder 不代启游戏，先手动启动原版到主菜单"
        )),
    }
}

/// 窗口矩形（屏幕坐标 left,top,right,bottom）。失败显式报错。
pub fn window_rect(hwnd: HWND) -> Result<(i32, i32, i32, i32), String> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut r) }.map_err(|e| format!("GetWindowRect 失败：{e}"))?;
    Ok((r.left, r.top, r.right, r.bottom))
}

/// 将原版窗口移到屏幕外，避免测试时遮挡桌面。窗口尺寸和 Z 序保持不变。
pub fn move_window(hwnd: HWND, x: i32, y: i32) -> Result<(), String> {
    unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOP),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    }
    .map_err(|e| format!("SetWindowPos 失败：{e}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn class_constant_matches_e0078() {
        // E-0078 契约钉死：主窗类 "Warcraft III"。
        assert_eq!(super::CLASS_MAIN, "Warcraft III");
    }
}
