//! 窗口创建契约层：Game.dll 注册类与创建序列的静态面产品化。
//!
//! 证据：E-0012（`FUN_6f0e7d10` 主窗口创建伪码全档：RegisterClassExA 字段逐项、
//! 窗口化/全屏双分支、CW_USEDEFAULT 四写；`FUN_6f0e9db0` BlizPlay 注册与创建段）、
//! E-0018（wndproc 归属与光标回退登记）、E-0056（本窗取证线沿用其公开常量比对口径）。
//!
//! 契约要点：
//! - 主窗类 `"Warcraft III"`：class style `0x20`（公开 SDK=CS_OWNDC）、wndproc
//!   `0x6f0e7e50`（E-0018 已解消息面，本层仅作不透明锚）、图标 `LoadImageA`
//!   型 1/尺寸 0×0/flags 0x40，名字取指针表 `0x6fb66a98`（两槽 `WAR3.ICO`/
//!   `WAR3X.ICO`，真档直读）索引 `-(p<2)&p`（即 p<2 取 p，否则 0）。
//! - 光标 `LoadCursorA(hInst,"BlizzardCursor.cur")`，失败回退 `LoadCursorA(hInst,0x7f00)`
//!   ——回退仍带模块实例（原版形状，非 IDC_ARROW 的 NULL 实例惯用法，按档转录）。
//! - 创建双分支：窗口化 `ex 0x40000/style 0x6cf0000/x=y=w=h=CW_USEDEFAULT`；
//!   全屏 `ex 0x40100/style 0x87000000/x=y=0/w=*(mode+8)/h=*(mode+0xc)`；
//!   标题两支均 `"Warcraft III"`；parent/menu=0、hInstance=GetModuleHandleA(0)、
//!   lpParam=调用方实参（E-0022 总装链 `in_ECX`）。
//! - BlizPlay 窗：类 style 0/无图标/背景 0/`LoadCursorA(NULL,0x7f00)`/类名
//!   `"BlizPlay"`；**仅一次注册守卫**（DAT_6fbc5dd4）；创建
//!   `ex 8/"Blizzard Player"/style 0x82000000/x=y=0/宽高取全局`（DAT_6fbc56b4/56b8，
//!   本层参数化）+ `ShowWindow(hwnd,1)`。gamma 链属 E-0018 设备面，不在本层。
//!
//! 样式位分解对照公开 WinUser 值（比对口径同 E-0056 GL 常量：命中标高置信），
//! 未命中位留空不命名。

/// 主窗类名（E-0012：`lpszClassName`）。
pub const CLASS_MAIN: &str = "Warcraft III";
/// 主窗标题（E-0012：两分支 `CreateWindowExA` 第三参均为此串）。
pub const TITLE_MAIN: &str = "Warcraft III";
/// BlizPlay 类名（E-0012：`local_630.lpszClassName`）。
pub const CLASS_BLIZPLAY: &str = "BlizPlay";
/// BlizPlay 窗标题（E-0012：`CreateWindowExA(8,"BlizPlay","Blizzard Player",…)`）。
pub const TITLE_BLIZPLAY: &str = "Blizzard Player";
/// 主窗光标资源名（E-0012：`LoadCursorA(hInst,"BlizzardCursor.cur")`）。
pub const CURSOR_FILE: &str = "BlizzardCursor.cur";
/// 光标回退资源号（E-0012：`0x7f00`；公开 SDK=IDC_ARROW 位值）。
pub const IDC_ARROW: usize = 0x7F00;
/// 主窗类样式（E-0012：`style = 0x20`；公开 SDK=CS_OWNDC）。
pub const CLASS_STYLE_MAIN: u32 = 0x20;
/// BlizPlay 类样式（E-0012：`local_630.style = 0`）。
pub const CLASS_STYLE_BLIZPLAY: u32 = 0;
/// 图标名指针表 `0x6fb66a98` 两槽（真档直读：`WAR3.ICO`/`WAR3X.ICO`）。
pub const ICON_TABLE: [&str; 2] = ["WAR3.ICO", "WAR3X.ICO"];
/// `LoadImageA` 型参（E-0012：实参 1；公开 SDK=IMAGE_ICON）。
pub const IMAGE_ICON: u32 = 1;
/// `LoadImageA` 装载标志（E-0012：实参 0x40；公开 SDK=LR_DEFAULTSIZE）。
pub const LR_DEFAULTSIZE: u32 = 0x40;

/// 主窗 wndproc 不透明锚（E-0018 `FUN_6f0e7e50`；消息面已在库证据，运行时实现另刀）。
pub const WNDPROC_MAIN: usize = 0x6F0E_7E50;
/// BlizPlay wndproc 不透明锚（E-0087 `FUN_6f0ea020` 已全解；运行时实现另刀）。
pub const WNDPROC_BLIZPLAY: usize = 0x6F0E_A020;

/// 窗口化扩展样式（E-0012 分支一实参 0x40000）。
pub const EX_WINDOWED: u32 = 0x0004_0000;
/// 全屏扩展样式（E-0012 分支二实参 0x40100）。
pub const EX_FULLSCREEN: u32 = 0x0004_0100;
/// BlizPlay 扩展样式（E-0012 实参 8）。
pub const EX_BLIZPLAY: u32 = 0x0000_0008;
/// 窗口化样式（E-0012 分支一实参 0x6cf0000）。
pub const STYLE_WINDOWED: u32 = 0x06CF_0000;
/// 全屏样式（E-0012 分支二实参 0x87000000）。
pub const STYLE_FULLSCREEN: u32 = 0x8700_0000;
/// BlizPlay 样式（E-0012 实参 0x82000000）。
pub const STYLE_BLIZPLAY: u32 = 0x8200_0000;
/// `CW_USEDEFAULT`（E-0012：四坐标实参 `-0x80000000`）。
pub const CW_USEDEFAULT: i32 = -0x8000_0000;

/// 图标表索引（E-0012：`(&PTR_s_WAR3_ICO)[-(uint)(p<2)&p]`——对**比较结果**取负做掩码：
/// p<2 时 `-(1)=0xFFFFFFFF&p=p`，否则 `-(0)=0&p=0`）。
pub fn icon_slot(icon_index: u32) -> usize {
    let mask: u32 = if icon_index < 2 { u32::MAX } else { 0 };
    (mask & icon_index) as usize
}

/// 主窗创建模式（E-0012 双分支；全屏尺寸取参数结构 `+8`/`+0xc`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `in_EDX == 0`：窗口化，坐标尺寸全 `CW_USEDEFAULT`。
    Windowed,
    /// `in_EDX != 0`：全屏，`x=y=0`，宽高取结构 `+8`/`+0xc`。
    Fullscreen { width: i32, height: i32 },
}

/// 公开 WinUser 窗口样式位表（比对口径：公开 SDK 值，仅作分解对照）。
const WS_BITS: [(u32, &str); 10] = [
    (0x8000_0000, "WS_POPUP"),
    (0x1000_0000, "WS_VISIBLE"),
    (0x0400_0000, "WS_CLIPSIBLINGS"),
    (0x0200_0000, "WS_CLIPCHILDREN"),
    (0x00C0_0000, "WS_CAPTION"),
    (0x0008_0000, "WS_SYSMENU"),
    (0x0004_0000, "WS_THICKFRAME"),
    (0x0002_0000, "WS_MINIMIZEBOX"),
    (0x0001_0000, "WS_MAXIMIZEBOX"),
    (0x0000_0000, "WS_OVERLAPPED"),
];

/// 公开 WinUser 扩展样式位表。
const WS_EX_BITS: [(u32, &str); 3] = [
    (0x0004_0000, "WS_EX_APPWINDOW"),
    (0x0000_0100, "WS_EX_WINDOWEDGE"),
    (0x0000_0008, "WS_EX_TOPMOST"),
];

/// 按公开 SDK 位值分解样式；未命中位不命名（留空，不猜）。
pub fn decompose_style(style: u32) -> Vec<&'static str> {
    WS_BITS
        .iter()
        .filter(|(bit, _)| *bit != 0 && style & *bit == *bit)
        .map(|(_, name)| *name)
        .collect()
}

/// 按公开 SDK 位值分解扩展样式。
pub fn decompose_ex_style(ex: u32) -> Vec<&'static str> {
    WS_EX_BITS
        .iter()
        .filter(|(bit, _)| ex & *bit == *bit)
        .map(|(_, name)| *name)
        .collect()
}
