//! 菜单线文本真测回调共享句柄（E-0315 事实①＋消费注记二；菜单台账第 106 轮）。
//!
//! - [`TextMeasurerHandle`]：`&'static TextSizeFn` 的 `Debug`/`Clone` 载体（`dyn Fn` 自身
//!   不实现 `Debug`）——各屏控件状态体持有，构造 [`crate::render::WidgetRenderOverlay`] 时
//!   接入（回调缺席＝内置确定性估测回退）。
//! - [`SharedTextMeasurer`]：随宿主定标的共享测量器——闭包每次调用读 `Rc<Cell<f32>>` 里的
//!   当前 `ui_scale`。旧形 `render::owned_text_extent_measurer` 把装配期定标（800 宽＝1000）
//!   烧进 `'static` 闭包，窗口拉伸后自适应宽度估测滞留装配期读数
//!   （`menu-sp-cancel-resize-follow-20261204.md` 沿留）；本形由 `MenuRuntime::refresh` 在
//!   算出当前定标后写单元（`resize_host` → `refresh` 单源），闭包仍只泄漏一次。
//!   测量本体与出字镜像同一函数 `render::text_extent_of`（无余量；余量
//!   [`crate::render::TEXT_WRAP_SLACK_PX`] 只进折行预算）。

pub use crate::render::frameui::widgets::TextSizeFn;

/// 真测回调句柄（`&'static TextSizeFn` 的 `Debug`/`Clone` 载体——`dyn Fn` 自身
/// 不实现 `Debug`）。
#[derive(Clone, Copy)]
pub struct TextMeasurerHandle(pub &'static TextSizeFn<'static>);

impl std::fmt::Debug for TextMeasurerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TextMeasurerHandle(..)")
    }
}

/// 随定标共享测量器（见模块档）。
#[cfg(feature = "fontraster")]
#[derive(Clone)]
pub struct SharedTextMeasurer {
    handle: TextMeasurerHandle,
    ui_scale: std::rc::Rc<std::cell::Cell<f32>>,
}

#[cfg(feature = "fontraster")]
impl std::fmt::Debug for SharedTextMeasurer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedTextMeasurer")
            .field("ui_scale", &self.ui_scale.get())
            .finish()
    }
}

#[cfg(feature = "fontraster")]
impl SharedTextMeasurer {
    /// 以菜单字体运行期的 provider 建共享测量器（`ui_scale`＝建时定标，之后随
    /// [`Self::set_ui_scale`]；`y_scale`＝全局 Y 分辨率缩放）。
    pub fn new(
        provider: crate::render::AtlasGlyphProvider<'static>,
        ui_scale: f32,
        y_scale: f32,
    ) -> Self {
        let cell = std::rc::Rc::new(std::cell::Cell::new(ui_scale));
        let handle = TextMeasurerHandle(&*Box::leak(
            crate::render::scale_tracked_text_extent_measurer(
                provider,
                y_scale,
                std::rc::Rc::clone(&cell),
            ),
        ));
        Self {
            handle,
            ui_scale: cell,
        }
    }

    /// 分发给各屏状态体的回调句柄（所有句柄共享同一定标单元）。
    pub fn handle(&self) -> TextMeasurerHandle {
        self.handle
    }

    /// 当前定标读数。
    pub fn ui_scale(&self) -> f32 {
        self.ui_scale.get()
    }

    /// 写当前定标（`MenuRuntime::refresh` 调用——`resize_host` 后与布局同一值）。
    pub fn set_ui_scale(&self, ui_scale: f32) {
        self.ui_scale.set(ui_scale);
    }
}
