//! 偏好域真值 → 窗口/surface 参数推导（E-0005 真值回放面，纯函数）。
//!
//! 真值唯一来源 = prefs 产品面（E-0005/E-0032/E-0036）；本模块不含任何
//! 分辨率字面量默认假设（800×600 类值只允许经 `RuntimePreferences::read_int`
//! 的默认物化路径出现，测试对真档锚定）。

use crate::prefs::RuntimePreferences;

/// 偏好 id：reswidth（表项物理序 0，E-0005/E-0036；测试锚名称与默认值）。
pub const PREF_ID_RESWIDTH: u32 = 0;
/// 偏好 id：resheight（表项物理序 1）。
pub const PREF_ID_RESHEIGHT: u32 = 1;
/// 偏好 id：colordepth（表项物理序 2）。
pub const PREF_ID_COLORDEPTH: u32 = 2;
/// 偏好 id：adapter（表项物理序 3）。
pub const PREF_ID_ADAPTER: u32 = 3;
/// 偏好 id：refreshrate（表项物理序 4）。
pub const PREF_ID_REFRESH: u32 = 4;

/// 主窗标题两支同值（E-0078：FUN_6f0e7d10 双分支实参均 `"Warcraft III"`）。
pub const WINDOW_TITLE: &str = "Warcraft III";

/// 偏好域显示真值（S0 验收输入 = 偏好域逐项真值表，ADR-0002 审定点⑤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayTruth {
    /// reswidth（注册表 `\Video\reswidth`，E-0003/E-0032 键构造形状）。
    pub res_width: i32,
    /// resheight。
    pub res_height: i32,
    /// colordepth。
    pub color_depth: i32,
    /// adapter（显示适配器索引；原版消费面未取证，S0 只记录）。
    pub adapter: i32,
    /// refreshrate。
    pub refresh_rate: i32,
}

/// 经 prefs 产品面读显示真值（`read_int` 语义：缓存命中→未命中物化默认并回存，
/// E-0032 `FUN_6f023ed0`；注册表覆盖值须先行 `load_from_registry` 注入）。
pub fn read_display_truth(prefs: &mut RuntimePreferences) -> DisplayTruth {
    DisplayTruth {
        res_width: prefs.read_int(PREF_ID_RESWIDTH),
        res_height: prefs.read_int(PREF_ID_RESHEIGHT),
        color_depth: prefs.read_int(PREF_ID_COLORDEPTH),
        adapter: prefs.read_int(PREF_ID_ADAPTER),
        refresh_rate: prefs.read_int(PREF_ID_REFRESH),
    }
}

/// 主窗双分支（E-0012 `FUN_6f0e7d10`：EDX=0 窗口化 / EDX≠0 全屏）。
///
/// 分支选择器由上游调用面传入；「上游谁定分支」未取证（未决），本枚举不预设默认结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowMode {
    /// EDX=0：CreateWindowExA(0x40000, 0x6cf0000, CW_USEDEFAULT×4)。
    Windowed,
    /// EDX≠0：CreateWindowExA(0x40100, 0x87000000, 尺寸取参数结构 +8/+0xc)。
    Fullscreen,
}

/// S0 窗口创建参数（对拍输出面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowPlan {
    /// 双分支。
    pub mode: WindowMode,
    /// 标题（E-0078：两支均 `"Warcraft III"`）。
    pub title: &'static str,
    /// 窗口化支初始客户区尺寸：`None` = E-0012 窗口化支 CW_USEDEFAULT×4 语义
    /// （初始尺寸交 OS 默认，实际尺寸经 Resized 事件回流进 surface 配置）。
    pub windowed_inner_size: Option<(u32, u32)>,
    /// 全屏支尺寸：`Some((reswidth, resheight))`（E-0012 全屏支 +8/+0xc；
    /// 参数结构 ↔ 偏好真值连线未取证，S0 按真值表回放、连线未决登记）。
    pub fullscreen_size: Option<(u32, u32)>,
    /// refreshrate 真值（全屏显示模式试探入参，E-0012 `FUN_6f0e7980` 逐项比较语义）。
    pub refresh_hz: u32,
    /// colordepth 真值（原版像素格式/显示模式位深语义归设备链切片，S0 只记录）。
    pub color_depth: i32,
    /// adapter 真值（原版显示适配器选择；S0 演示壳策略面见 [`crate::render::adapter`]）。
    pub adapter_pref: i32,
}

/// 真值 → 窗口计划。尺寸/刷新非负钳位（负值不在任何证据面出现，防御性钳 0）。
pub fn derive_window_plan(truth: &DisplayTruth, mode: WindowMode) -> WindowPlan {
    let res = (
        truth.res_width.max(0) as u32,
        truth.res_height.max(0) as u32,
    );
    WindowPlan {
        mode,
        title: WINDOW_TITLE,
        windowed_inner_size: None, // E-0012 窗口化支：CW_USEDEFAULT×4
        fullscreen_size: match mode {
            WindowMode::Fullscreen => Some(res),
            WindowMode::Windowed => None,
        },
        refresh_hz: truth.refresh_rate.max(0) as u32,
        color_depth: truth.color_depth,
        adapter_pref: truth.adapter,
    }
}

/// surface 宽高钳位：wgpu `SurfaceConfiguration` 宽高下界 1
/// （最小化窗口等 0 尺寸事件不得直传 wgpu）。
pub fn clamp_surface_extent(width: u32, height: u32) -> (u32, u32) {
    (width.max(1), height.max(1))
}

/// 组装 surface 配置（纯函数，单测面）。`view_formats` 空、用途 RENDER_ATTACHMENT、
/// 色彩空间 Auto（wgpu 默认）、帧排队上限 2（S0 空循环无内容，取保守常量；
/// 色彩/呈现节奏逐项证据化归后续切片）。
pub fn derive_surface_config(
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    present_mode: wgpu::PresentMode,
    alpha_mode: wgpu::CompositeAlphaMode,
) -> wgpu::SurfaceConfiguration {
    let (width, height) = clamp_surface_extent(width, height);
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        color_space: wgpu::SurfaceColorSpace::Auto,
        width,
        height,
        present_mode,
        desired_maximum_frame_latency: 2,
        alpha_mode,
        view_formats: Vec::new(),
    }
}

/// 呈现模式推导：Fifo 恒被 wgpu 支持为兜底契约，防御序 Fifo→Mailbox→Immediate→
/// 枚举首列；空列返回 `None`（调用方按不可呈现处理）。
pub fn derive_present_mode(present_modes: &[wgpu::PresentMode]) -> Option<wgpu::PresentMode> {
    for preferred in [
        wgpu::PresentMode::Fifo,
        wgpu::PresentMode::Mailbox,
        wgpu::PresentMode::Immediate,
    ] {
        if present_modes.contains(&preferred) {
            return Some(preferred);
        }
    }
    present_modes.first().copied()
}
