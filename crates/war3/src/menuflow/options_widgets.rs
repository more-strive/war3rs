//! Options 屏（屏 3）表单控件全链运行态（E-0315 契约 C1–C5＋E-0289 偏好初值消费刀，M15）。
//!
//! 职责：
//! - 管理 `OptionsMenu` 三子面板（`GameplayPanel`/`VideoPanel`/`SoundPanel`）显隐同步；
//! - 持有全部 15 CheckBox、5 Slider、11 PopupMenu（8 静态 FDF `MenuItem`＋`ChatSupportMenu`＋
//!   `ResolutionMenu`＋`ProviderMenu`）、1 EditBox（`GamePortEditBox`，`max_chars=5`）与
//!   `OptionsConfirmDialog`（15s/1.0s 倒计时＋`0xaa000000` 暗幕）运行期状态；
//! - 产出 [`WidgetRenderOverlay`] 与文本覆写表供 `render::frameui` 实时绘制；
//! - 承接鼠标点击/悬停/拖拽、键盘字符/编辑键与每帧墙钟泵，产出偏好/派生同步动作。

use std::collections::{HashMap, HashSet};

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::{FrameTree, Node};
use crate::fdf::Value;
use crate::font::misc_ui::MiscUiConfig;
use crate::glue::evtrt::optsedit::texquality_derive;
use crate::glue::widgets::{
    match_display_mode, CheckBoxState, ConfirmOutcome, DisplayModeEntry, EditBoxState,
    OptionsConfirmState, PopupMenuState, SliderLayout, SliderState, OPTIONS_CONFIRM_SCRIM_ARGB,
};
use crate::prefs::RuntimePreferences;
use crate::render::frameui::{
    default_text_extent_ui, layout_px_rects_with_widgets_xy, node_f32_prop, node_str_prop,
    popup_menu_frame_name, popup_title_frame_name, resolve_editbox_font_height_in_tree,
    slider_thumb_frame_name, EditBoxTextOverlay, MarkupVAlign, OpenPopupOverlay, RuntimeText,
    RuntimeTextMap, WidgetRenderOverlay, SLOT9_GUARD_VISIBLE_MASK,
};

use super::lan::editbox_caret_overlay_xy;

// ── 子模块注记：OptionsWidgetsState 的 impl 按方法族分文件承载（2026-12-11 第三轮拆分班）——
// assemble（装配/偏好同步/读值）、render（渲染叠层/运行期文本）、mouse（按下/移动/释放/分辨率弹窗）、
// edit（字符与编辑键/下拉选择/确认弹窗/分辨率行/聊天菜单）；常量表、效果枚举、状态结构留根 ──
mod assemble;
mod edit;
mod mouse;
mod render;

/// Options 三子面板帧名（顺序对应 tab `0/1/2`：Gameplay/Video/Sound，E-0167 事实②）。
pub const OPTIONS_PANEL_NAMES: [&str; 3] = ["GameplayPanel", "VideoPanel", "SoundPanel"];

/// Options 全部 15 枚 CheckBox 与偏好 id 映射（E-0289 事实⑤ × `prefs/table.rs` 逐项核实）。
pub const OPTIONS_CHECKBOX_PREFS: [(&str, u32, Option<u32>); 15] = [
    ("MouseScrollDisableCheckBox", 0x28, None),
    ("TooltipsCheckBox", 0x2a, None),
    ("SubgroupCheckBox", 0x3b, None),
    ("FormationToggleCheckBox", 0x2d, None),
    ("CustomKeysCheckBox", 0x3d, None),
    ("HealthBarsCheckBox", 0x2b, None),
    ("AutosaveReplayCheckBox", 0x3f, None),
    ("SoundCheckBox", 0x1c, Some(0x08)),
    ("MusicCheckBox", 0x1a, Some(0x06)),
    ("AmbientCheckBox", 0x1e, Some(0x0b)),
    ("MovementCheckBox", 0x1f, None),
    ("SubtitlesCheckBox", 0x21, None),
    ("UnitCheckBox", 0x20, None),
    ("EnviroCheckBox", 0x19, None),
    ("PositionalCheckBox", 0x18, None),
];

/// Options 全部 5 枚 Slider 与偏好 id 映射（E-0289 事实⑤）。
pub const OPTIONS_SLIDER_PREFS: [(&str, u32, Option<u32>); 5] = [
    ("MouseScrollSlider", 0x27, None),
    ("KeyScrollSlider", 0x29, None),
    ("GammaSlider", 5, Some(0x0c)),
    ("SoundVolumeSlider", 0x1d, Some(0x09)),
    ("MusicVolumeSlider", 0x1b, Some(0x07)),
];

/// Options 静态/动态 PopupMenu 与偏好 id 映射（`ResolutionMenu` 走宿主显示模式表；
/// 选择维=E-0337 事实③四元组 (w,h,bpp,adapter=id3)）。
pub const OPTIONS_POPUP_PREFS: [(&str, Option<u32>, Option<u32>); 11] = [
    ("ChatSupportMenu", Some(0x4e), None),
    ("ResolutionMenu", None, Some(0x0d)),
    ("ModelDetailMenu", Some(6), None),
    ("AnimQualityMenu", Some(7), None),
    ("TextureQualityMenu", Some(8), Some(0x0e)),
    ("ParticlesMenu", Some(0xb), None),
    ("LightsMenu", Some(0xc), None),
    ("ShadowsMenu", Some(0xe), None),
    ("OcclusionMenu", Some(0xf), None),
    ("SpellFilterMenu", Some(0x15), None),
    ("ProviderMenu", Some(0x17), Some(0x0a)),
];

/// 无头验证用显示模式表（窗口装配走
/// [`super::host_display::enumerate_host_display_modes`] 宿主枚举，E-0337 契约 D1）。
pub const DEFAULT_DISPLAY_MODES: [DisplayModeEntry; 5] = [
    DisplayModeEntry {
        refresh: 60,
        width: 800,
        height: 600,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1024,
        height: 768,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1280,
        height: 960,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1280,
        height: 1024,
        bpp: 32,
    },
    DisplayModeEntry {
        refresh: 60,
        width: 1600,
        height: 1200,
        bpp: 32,
    },
];

/// `ProviderMenu` 固定三项（E-0337 事实⑥：表 `0x6fb694b4` 3 项 × 5 槽，计数恒 3
/// `FUN_6f339d00`、取名 `FUN_6f339d10(i)` i≤2；能力位测只在选择处理弹窗面，
/// 三项恒装填）。名字为 .rdata 直读字节（0x6f989060/0x6f98909c/0x6f9890dc）。
pub const PROVIDER_MENU_ITEMS: [&str; 3] = [
    "Dolby Surround",
    "Miles Emulated 3D",
    "Creative Labs EAX2 (tm)",
];

/// `ResolutionMenu` 项字号恒覆写映射（`FUN_6f299570`，E-0337 事实①/契约 D2）：
/// 同组行数 >0x16(22) → `0x3c03126f`（紧凑档 ≈0.008），否则 `0x3c343958`（常规档
/// ≈0.011）。位型直铸避免十进制舍入漂移；p0 恒 0 ⇒ 同组=全表（行数=项数）。
pub fn resolution_menu_item_font_height(item_count: usize) -> f32 {
    f32::from_bits(if item_count > 0x16 {
        0x3c03_126f
    } else {
        0x3c34_3958
    })
}

/// 控件交互后交给 `MenuRuntime` 消费的副作用。
#[derive(Debug, Clone, PartialEq)]
pub enum OptionsWidgetEffect {
    /// 控件态改变并要求同步到 `rt.ok_values`（及直发 case 通道）。
    PrefEdited {
        pref_id: u32,
        value: i32,
        case: Option<u32>,
    },
    /// `TextureQualityMenu` (`case 0x0e`) 派生 `{9=miplevel, 10=texcolordepth}`。
    TextureQualityDerived {
        sel: i32,
        miplevel: i32,
        texcolordepth: i32,
    },
    /// `ResolutionMenu` (`case 0x0d`) 触发 15s 分辨率确认弹窗。
    ResolutionConfirmOpened {
        previous_mode: usize,
        pending_mode: usize,
    },
    /// `OptionsConfirmDialog` 确认/取消/超时回滚结果。
    ConfirmResolved(ConfirmOutcome),
    /// 仅视觉变化（展开/收起下拉、聚焦/光标变化等），需要 `refresh()`。
    VisualOnly,
}

/// Options 屏（屏 3）表单控件全链状态。
#[derive(Debug, Clone)]
pub struct OptionsWidgetsState {
    pub active_tab: Option<u8>,
    pub checkboxes: HashMap<FrameId, (String, u32, Option<u32>, CheckBoxState)>,
    pub sliders: HashMap<FrameId, (String, u32, Option<u32>, SliderState)>,
    pub popups: HashMap<FrameId, (String, Option<u32>, Option<u32>, PopupMenuState)>,
    pub editboxes: HashMap<FrameId, (String, u32, EditBoxState)>,
    pub display_modes: Vec<DisplayModeEntry>,
    pub committed_mode: usize,
    pub dragging_slider: Option<FrameId>,
    pub open_popup: Option<FrameId>,
    pub focused_editbox: Option<FrameId>,
    pub confirm: OptionsConfirmState,
    /// `OptionsConfirmDialog` 独立 FDF 子树（按名从 `OptionsMenu.fdf` 定义编译，居中展示）。
    pub confirm_tree: Option<FrameTree>,
    pub confirm_root: Option<FrameId>,
    /// 上一次渲染展开菜单时的逐项像素矩形缓存（供点击/悬停命中）。
    last_open_popup_rect: Option<([f32; 4], Vec<[f32; 4]>)>,
    resolution_release: Option<ResolutionRelease>,
    /// 文本帧自适应尺寸真测回调（E-0315 事实① `CTextFrame::sub[6/7]`＝真实字形
    /// 度量）。`fontraster` 运行期由 menuflow 接线——**与出字路径同一函数**
    /// （`render::text_extent_of`）；`None`＝无字体的测试档走内置确定性估测。
    /// 2026-12-04 选项对齐刀：旧形控件布局恒走英文键名估测，zh-CN 下滑条
    /// LEFT←「慢」RIGHT 锚比真测宽 15.6px（「快」标签压进滑条）。
    pub text_measurer: Option<TextMeasurerHandle>,
}

/// 真测回调句柄（`&'static TextSizeFn` 的 `Debug`/`Clone` 载体）——定义见
/// [`super::text_measurer`]（第 106 轮迁出共享；本路径保留供既有消费面）。
pub use super::text_measurer::TextMeasurerHandle;

#[derive(Debug, Clone, Copy)]
enum ResolutionRelease {
    Title(FrameId),
    Consumed,
}

/// 下拉框标题按钮的 TEXT 子帧句柄（`PopupTitleFrame` 名→下拉框子帧→其 `TEXT` 子帧；
/// 对位原版 `CTextButtonFrame+0x1e4` 取字帧 `FUN_6f0b2470`）。
fn popup_title_text_frame(
    arena: &FrameArena,
    tree: &FrameTree,
    pfid: FrameId,
    popup_name: &str,
) -> Option<FrameId> {
    let tname = popup_title_frame_name(
        tree.nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(popup_name))?,
    )?;
    let button = arena
        .children(pfid)
        .into_iter()
        .find(|c| arena.body(*c).fdf_name.as_deref() == Some(tname))?;
    arena
        .children(button)
        .into_iter()
        .find(|c| arena.body(*c).fdf_kind.as_deref() == Some("TEXT"))
}

fn val_f32(v: &Value) -> Option<f32> {
    match v {
        Value::Num(s) => s.parse::<f32>().ok(),
        _ => None,
    }
}

/// `ChatSupportMenu` 装填纯核（`FUN_6f299430` 形，E-0337 增补 R141 §③/契约 E6）：
/// 计数＝`[ChatFonts] ChatFontCount`（`FUN_6f02a380` 配置路径），逐 `i∈0..count`
/// 查 `ChatFontDisplayName<i>`（`FUN_6f2a1fb0` 键名拼装→取值）；查得尾插、查无
/// 跳过——缺省语料（计数在档、逐键全无）＝空表（原版缺省静态面）。键序按
/// 索引升序（misc_ui 解析侧已排序）。
pub fn chat_support_menu_items(misc: &MiscUiConfig) -> Vec<String> {
    (0..misc.chat_font_count)
        .filter_map(|i| {
            misc.chat_font_display_names
                .iter()
                .find(|(k, _)| *k == i)
                .map(|(_, v)| v.clone())
        })
        .collect()
}

/// 焦点编辑框失焦（`FUN_6f0b0260(编辑框, 0)`：光标帧隐、闪烁使能清零）。字段级入参——
/// 调用点多持 `self.sliders`／`self.checkboxes`／`self.popups` 的可变借用，整 `self` 借用冲突。
fn blur_focused_editbox(
    editboxes: &mut HashMap<FrameId, (String, u32, EditBoxState)>,
    focused: &mut Option<FrameId>,
) {
    if let Some(prev) = focused.take() {
        if let Some((_, _, eb)) = editboxes.get_mut(&prev) {
            eb.set_focused(false);
        }
    }
}

fn point_in_rect(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

fn update_slider_from_px(
    sl: &mut SliderState,
    sr: [f32; 4],
    thumb_len_ui: f32,
    ui_scale: UiScale,
    px_x: f32,
    px_y: f32,
) -> crate::glue::widgets::SliderChangeEvent {
    if sl.layout == SliderLayout::Horizontal {
        let slider_len = (sr[2] - sr[0]) / ui_scale.x;
        let coord = (px_x - sr[0]) / ui_scale.x;
        sl.set_value_from_coord(coord, 0.0, slider_len, thumb_len_ui)
    } else {
        let slider_len = (sr[3] - sr[1]) / ui_scale.y;
        // 像素 y 向下，布局 y 向上：底沿在 sr[3]
        let coord = (sr[3] - px_y) / ui_scale.y;
        sl.set_value_from_coord(coord, 0.0, slider_len, thumb_len_ui)
    }
}
