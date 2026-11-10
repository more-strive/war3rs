//! 窗口后端抽象：记录后端测契约、win32 feature 门内做真实现。
//!
//! 证据：E-0036 `RegistryStore` 注入模式先例；调用序列即 E-0012 伪码序列。

use super::contract::{
    icon_slot, Mode, CLASS_BLIZPLAY, CLASS_MAIN, CLASS_STYLE_BLIZPLAY, CLASS_STYLE_MAIN,
    CURSOR_FILE, EX_BLIZPLAY, EX_FULLSCREEN, EX_WINDOWED, ICON_TABLE, IDC_ARROW,
    STYLE_BLIZPLAY, STYLE_FULLSCREEN, STYLE_WINDOWED, TITLE_BLIZPLAY, TITLE_MAIN, WNDPROC_BLIZPLAY,
    WNDPROC_MAIN, CW_USEDEFAULT,
};

/// 光标资源名（E-0012：文件名或 `0x7f00` 资源号两形；回退支仍带模块实例）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorName {
    File(&'static str),
    Id(usize),
}

/// 窗口后端接口——方法面即 E-0012 契约调用面；句柄以 `u32` 不透明承载。
pub trait WindowApi {
    /// `GetModuleHandleA(0)`（E-0012 首调，实例句柄兼作注册/创建实参）。
    fn get_module_handle(&mut self) -> u32;
    /// `LoadImageA(inst, name, 1, 0, 0, 0x40)`；0=失败。
    fn load_image_icon(&mut self, name: &str) -> u32;
    /// `LoadCursorA(inst, name)`；0=失败（回退判定由调用方做，按原档形状）。
    fn load_cursor(&mut self, name: CursorName) -> u32;
    /// `RegisterClassExA`（主窗类）；0=失败。
    fn register_class_ex(&mut self, style: u32, wndproc: usize, class: &str) -> u16;
    /// `RegisterClassA`（BlizPlay 类）；0=失败。
    fn register_class(&mut self, style: u32, wndproc: usize, class: &str) -> u16;
    /// `CreateWindowExA(ex, class, title, style, x, y, w, h, parent=0, menu=0, inst, param)`；
    /// 0=失败。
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
    ) -> u32;
    /// `ShowWindow(hwnd, cmd)`。
    fn show_window(&mut self, hwnd: u32, cmd: i32);
}

/// 主窗创建序列（E-0012 `FUN_6f0e7d10` 转录）。
///
/// 序列：`GetModuleHandleA(0)` → `LoadImageA(图标表[icon_slot])` →
/// `LoadCursorA("BlizzardCursor.cur")`（0 时回退 `LoadCursorA(inst,0x7f00)`，不中止）→
/// `RegisterClassExA`（0 即返 0）→ 双分支 `CreateWindowExA`。
pub fn create_main_window<B: WindowApi>(
    b: &mut B,
    icon_index: u32,
    mode: Mode,
    param: u32,
) -> u32 {
    let _inst = b.get_module_handle();
    let _icon = b.load_image_icon(ICON_TABLE[icon_slot(icon_index)]);
    let cursor = b.load_cursor(CursorName::File(CURSOR_FILE));
    if cursor == 0 {
        let _fallback = b.load_cursor(CursorName::Id(IDC_ARROW));
    }
    if b.register_class_ex(CLASS_STYLE_MAIN, WNDPROC_MAIN, CLASS_MAIN) == 0 {
        return 0;
    }
    match mode {
        Mode::Windowed => b.create_window_ex(
            EX_WINDOWED,
            CLASS_MAIN,
            TITLE_MAIN,
            STYLE_WINDOWED,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            param,
        ),
        Mode::Fullscreen { width, height } => b.create_window_ex(
            EX_FULLSCREEN,
            CLASS_MAIN,
            TITLE_MAIN,
            STYLE_FULLSCREEN,
            0,
            0,
            width,
            height,
            param,
        ),
    }
}

/// BlizPlay 创建态（E-0012：`DAT_6fbc5dd4` 注册守卫 + `DAT_6fbc54a4` hwnd 存储）。
#[derive(Debug, Default)]
pub struct BlizPlayState {
    registered: bool,
    hwnd: u32,
}

impl BlizPlayState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hwnd(&self) -> u32 {
        self.hwnd
    }
}

/// BlizPlay 窗创建序列（E-0012 `FUN_6f0e9db0` 注册/创建/ShowWindow 段转录；
/// 同函数的 gamma 链属 E-0018 设备面，不在本层）。
///
/// 守卫形状：`DAT_6fbc5dd4==0` 才注册，注册成功后置 1（失败不置）。
pub fn create_blizplay_window<B: WindowApi>(
    b: &mut B,
    state: &mut BlizPlayState,
    width: i32,
    height: i32,
    param: u32,
) {
    if !state.registered {
        if b.register_class(CLASS_STYLE_BLIZPLAY, WNDPROC_BLIZPLAY, CLASS_BLIZPLAY) == 0 {
            return; // 原档：注册失败即返，不置守卫
        }
        state.registered = true;
    }
    state.hwnd = b.create_window_ex(
        EX_BLIZPLAY,
        CLASS_BLIZPLAY,
        TITLE_BLIZPLAY,
        STYLE_BLIZPLAY,
        0,
        0,
        width,
        height,
        param,
    );
    b.show_window(state.hwnd, 1);
}
