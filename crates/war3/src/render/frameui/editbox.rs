//! `CEditBox` 光标帧出字（E-0315 契约 C5 的光标面收口，2026-12-05 M-CARET-W；纯消费零新取证）。
//!
//! 原版光标不是矩形——`CEditBox` ctor `FUN_6f0ae290` 建内建 `CTextFrame` `+0x258`
//! （父＝文本容器 `+0x250`；文本 `'|'`；主色 ctor 白、FDF `EditCursorColor` 覆写；
//! JustV=1；ctor 后隐藏——E-0334 事实①②）。四条既有证据合成其几何：
//! - **横向**：槽 66 每轮 `SetPoint(LEFT←容器 LEFT, x = w, y = 0)`，`w`＝
//!   `FUN_6f17fb90(柄(+0x254), text[0..cursor), 旗标 0xC000)` 即光标前缀的单行宽
//!   （E-0334 事实①(d)／C3）；
//! - **纵向**：帧只有 LEFT 一槽有锚——六求值器对首行/末行边走「中行 ± h/2」派生
//!   （E-0222 事实②）⇒ 光标帧以容器中线居中。此处直接用产品六求值器引擎
//!   [`SlotQuadEval`] 求解，不手推公式；
//! - **尺寸**：`CTextFrame::sub[6/7]` 自适应＝`'|'` 单行宽／一行行高（E-0315 事实①）；
//! - **字体**：`+0x258` 与主文字帧 `+0x254` 同父链（容器→编辑框→…→缺省档，
//!   E-0334 C6）⇒ 字号由叠层随光标带入，与正文出字同源。
//!
//! 显隐与闪烁相位在 [`crate::glue::widgets::EditBoxState`]（焦点进入 `FUN_6f0b0260`、
//! 抬起点击槽 15、每帧推进槽 11 `FUN_6f0afbe0`，周期 0.5 s）。
//!
//! 工程承载注记（原版未证处，不冒充原版行为）：槽 66 的选区滚动算术（光标越出
//! 容器视口时的滚动，E-0108 槽 66 行）未逐体——此处只按容器（`CScrollFrame`
//! 裁切容器）裁切字形 quad，不做滚动。

use crate::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, ANCHOR_SLOT_COUNT};
use crate::font::markup_line_height;
use crate::glue::widgets::{EDITBOX_PREFIX_MEASURE_FLAGS, EDITBOX_TEXT_FONT_FLAGS};
use crate::render::frameui::text::{text_markup_quads_e0224_anchored, walk_markup_rows_e0224};
use crate::render::frameui::{DrawQuad, GlyphProvider, MarkupVAlign};

/// 光标帧文本（ctor `SetText("|")`，E-0334 摘要 B 节 `+0x258` 终态）。
pub const EDITBOX_CARET_TEXT: &str = "|";

/// 单行不折行宽（像素）——`FUN_6f17fb90` 等价形：[`walk_markup_rows_e0224`] 于
/// `max_width=∞` 下各行宽的最大值（与屏文本真测 [`crate::render::text_extent_of`]
/// 同一推进源，故光标落点＝已出字前缀的行尾）。
pub fn text_single_line_width_px(
    text: &str,
    font_size: u16,
    font_flags: u32,
    char_spacing: f32,
    provider: &dyn GlyphProvider,
) -> f32 {
    walk_markup_rows_e0224(
        text,
        font_size,
        font_flags,
        f32::INFINITY,
        [1.0; 4],
        char_spacing,
        provider,
    )
    .into_iter()
    .map(|row| row.1)
    .fold(0.0f32, f32::max)
}

/// 光标帧矩形求解（像素 `[左, 上, 右, 下]`，顶行在上）：以 `scale=1` 在像素域跑
/// 六求值器——`slots[3]`＝`LEFT(3)←容器 LEFT(3)` 偏移 `(前缀宽, 0)`，宽高因子＝
/// 光标帧自适应尺寸；`None`＝尺寸为零（`edge_synth` 的 `s==0` 支）或容器无效。
pub fn caret_frame_rect_px(
    container_px: [f32; 4],
    prefix_w_px: f32,
    frame_w_px: f32,
    frame_h_px: f32,
) -> Option<[f32; 4]> {
    let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
    // 布局四分量 `[c0, c1, c2, c3]`＝各轴低侧/左/高侧/右（Y 向上系里 c0＝末行、c2＝首行）；
    // 像素系顶行在上，故低侧取容器上沿、高侧取容器下沿。
    slots[3] = Some(AnchorBinding {
        anchor: 3,
        offset: [prefix_w_px, 0.0],
        relative: Some(LayoutRect {
            c: [
                container_px[1],
                container_px[0],
                container_px[3],
                container_px[2],
            ],
        }),
    });
    let rect = SlotQuadEval {
        slots,
        width_factor: Some(frame_w_px),
        height_factor: Some(frame_h_px),
        scale: 1.0,
    }
    .solve()?;
    Some([rect.c[1], rect.c[0], rect.c[3], rect.c[2]])
}

/// 字形 quad 裁切到矩形（轴对齐 `uv=[u0,v0,u1,v1]` 形；四角 UV 覆写形不裁）。
/// 目的矩形取交，UV 按裁切比例同步收缩；零面积 → `None`。
pub fn clip_axis_aligned_quad(quad: &DrawQuad, clip: [f32; 4]) -> Option<DrawQuad> {
    if quad.uv_corners.is_some() {
        return Some(*quad);
    }
    let [x0, y0, x1, y1] = quad.dst;
    let cx0 = x0.max(clip[0]);
    let cy0 = y0.max(clip[1]);
    let cx1 = x1.min(clip[2]);
    let cy1 = y1.min(clip[3]);
    if !(cx1 > cx0 && cy1 > cy0 && x1 > x0 && y1 > y0) {
        return None;
    }
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let fx0 = (cx0 - x0) / (x1 - x0);
    let fx1 = (cx1 - x0) / (x1 - x0);
    let fy0 = (cy0 - y0) / (y1 - y0);
    let fy1 = (cy1 - y0) / (y1 - y0);
    let [u0, v0, u1, v1] = quad.uv;
    Some(DrawQuad {
        dst: [cx0, cy0, cx1, cy1],
        uv: [
            lerp(u0, u1, fx0),
            lerp(v0, v1, fy0),
            lerp(u0, u1, fx1),
            lerp(v0, v1, fy1),
        ],
        ..*quad
    })
}

/// 光标帧字形 quad 序：`'|'` 以光标帧字号出字（JustH 0＝左沿、JustV 1＝块心＝矩形心，
/// 帧矩形恰为一行格 ⇒ 与正文同格同基线），裁切到文本容器。帧矩形不可解或字形
/// 全在容器外 → 空序。
pub fn editbox_caret_quads(
    caret: &super::widgets::EditBoxCaretOverlay,
    ui_scale: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let px_h = crate::font::metrics::pixel_height_e0236(caret.font_height_ui * ui_scale, y_scale);
    let line_h = markup_line_height(px_h as f32, y_scale);
    let prefix_w = text_single_line_width_px(
        &caret.prefix,
        px_h,
        EDITBOX_PREFIX_MEASURE_FLAGS,
        0.0,
        provider,
    );
    let bar_w = text_single_line_width_px(
        EDITBOX_CARET_TEXT,
        px_h,
        EDITBOX_PREFIX_MEASURE_FLAGS,
        0.0,
        provider,
    );
    // `CTextFrame::sub[6]` 零测兜底（E-0315 事实①：结果精确为 0 → `1e-7f`）。
    let bar_w = if bar_w != 0.0 && !bar_w.is_nan() {
        bar_w
    } else {
        crate::fdf::layout::TEXT_MIN_EXTENT
    };
    let Some(rect) = caret_frame_rect_px(caret.container_px, prefix_w, bar_w, line_h) else {
        return Vec::new();
    };
    // 旗标 0：光标帧文字旗标块未取证；单个 `|` 居串尾按字面计（E-0334 事实⑦ 解析器
    // 返码 4），禁色/禁行断位对其无作用。
    text_markup_quads_e0224_anchored(
        EDITBOX_CARET_TEXT,
        px_h,
        0,
        crate::font::MarkupAlign::Left,
        MarkupVAlign::Middle,
        bar_w,
        caret.color,
        rect,
        px_h as f32,
        y_scale,
        0.0,
        provider,
    )
    .iter()
    .filter_map(|q| clip_axis_aligned_quad(q, caret.container_px))
    .collect()
}

/// 编辑框主文字帧 `+0x254` 出字（E-0334 C1／C4；2026-12-05 M-TEXT-2——屏 3
/// `GamePortEditBox` 正文自本函数落）。旗标 0x3008（ctor 旗标站
/// `FUN_6f0a93e0(+0x254, 0x3008)`：IGNORECOLORCODES｜IGNORENEWLINES｜FIXEDSIZE），
/// JustH 0＝LEFT、单行等价 Middle（见 [`EditBoxTextOverlay`] 注记）；max_w＝容器宽。
/// 槽 66 选区滚动算术未取证（M-CARET-W 未决 1）——正文不裁切不滚动，与屏 8/11
/// 局域网动态文字承载同形。
pub fn editbox_main_text_quads(
    overlay: &super::widgets::EditBoxTextOverlay,
    ui_scale: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    if overlay.text.is_empty() {
        return Vec::new();
    }
    let px_h =
        crate::font::metrics::pixel_height_e0236(overlay.font_height_ui * ui_scale, y_scale) as f32;
    let w = (overlay.container_px[2] - overlay.container_px[0]).max(1.0);
    text_markup_quads_e0224_anchored(
        &overlay.text,
        px_h as u16,
        EDITBOX_TEXT_FONT_FLAGS,
        crate::font::MarkupAlign::Left,
        MarkupVAlign::Middle,
        w,
        overlay.color,
        overlay.container_px,
        px_h,
        y_scale,
        0.0,
        provider,
    )
}
