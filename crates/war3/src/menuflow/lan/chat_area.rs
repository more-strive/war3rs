//! 屏 11 `ChatTextArea` 行框发射（E-0325 增补三契约 C1–C5 的呈现承载；MENU-CHAT-HIST-W，
//! 2026-12-09）。证据契约与模型见 [`crate::glue::textarea`] 档头。
//!
//! 本文件把 `CTextArea` 模型的行串按事实⑥几何发射成 quad 序：行 i 锚
//! `TOPLEFT(+Inset, −(Inset + i×步长))`、行框高＝行高 `+0x210`、文本宽 `W−2·Inset`、
//! 影色 `0xff000000`＋阴影位移对 `(+0.001, −0.001)`（E-0275④⑥ 对账：`FUN_6f0a9390`＝影色
//! 站，行帧主色＝`CTextFrame` ctor 缺省白）；行框不带字体，出字高按父链分支 2 回算
//! （`+0x34` 未写、柄非 0——E-0334 事实⑤）。行串＝断行单源
//! [`crate::font::markup_row_sources`] 按文本宽断行的源切片（`\n` 硬换行、`|c` 色码不计宽、
//! 超宽词首站回退——E-0224 事实④）。
//!
//! **未决（UNPROVEN，不选边）**：
//! - **可见行数**：增补三未决 1（`FUN_6f0b5c90` 行预算除数槽两读：字面 40 行／语义 4 行）
//!   未裁——本文件沿换接前的几何容量估值（`floor(框高 ÷ 行距步长)`，至少 1 行）承载，
//!   待执行台读数落库后换接 [`crate::glue::textarea::row_budget`]；
//! - **行↔行框映射**：增补三未决 6（`FUN_6f0b6180` 滚到底支）未逐句——沿换接前的「末 N 行、
//!   自上而下」承载；
//! - 窗口尺寸变化后的重解析：行串在追加时按当时文本宽断行（`+0x228` 待解析门），尺寸变化
//!   是否触发重断行未取证——不重解析（行框内再断属行框自身旗标面）。

use crate::fdf::layout::UiScale;
use crate::font::{markup_row_sources, MarkupAlign};
use crate::glue::mapinfo::argb_to_rgba_f32;
use crate::glue::textarea::{
    row_anchor_offset, TextAreaState, ROW_SHADOW_COLOR_ARGB, ROW_SHADOW_OFFSET_UI,
};
use crate::render::frameui::{
    glyph_advance_e0224, shadow_offset_e0234_xy, shadow_quads_e0234,
    text_markup_quads_e0224_anchored, DrawQuad, GlyphProvider, MarkupVAlign,
};

/// 行帧主色（`CTextFrame` ctor 缺省 `0xFFFFFFFF`，E-0334 事实⑥）。
pub const ROW_BASE_COLOR: [f32; 4] = [1.0; 4];
/// 行帧文字旗标（行构建零 `FUN_6f0a93e0` 调用＝ctor 缺省 0：色码与换行按字面处理、可断行）。
pub const ROW_FONT_FLAGS: u32 = 0;

/// 发射拒绝面（显式，不补默认）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatAreaEmitRefusal {
    /// 字体槽未解（`[FontHeights] ChatroomTextArea` 缺键读 0.0 的柄像素高未证——
    /// `glue::textarea` 档头未决 6）。
    FontUnresolved,
}

/// 可见行数（**UNPROVEN**：增补三未决 1 未裁——换接前几何容量估值承载：框高 ÷ 行距步长
/// 向下取整，至少 1 行）。
pub fn legacy_visible_rows(frame_height_px: f32, row_step_px: f32) -> usize {
    ((frame_height_px / row_step_px).floor().max(1.0)) as usize
}

/// 屏 11 `ChatTextArea` 聊天历史出行：待解析则先按文本宽断行入 ring（`FUN_6f0b6520` 门＝
/// 矩形可取 ∧ 缓存非空），再按行几何发射末 N 行。`ta_px`＝`ChatTextArea` 帧矩形
/// `[l, t, r, b]`（屏幕像素，y-down）；`viewport_y`＝视口高（句柄像素高量化用）；`y_scale`＝
/// 行进等价形的缩放入参（[`crate::font::markup_line_height`]，屏级直发站同值）。
pub fn emit_chat_area_rows(
    area: &mut TextAreaState,
    ta_px: [f32; 4],
    ui_scale: UiScale,
    viewport_y: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Result<Vec<DrawQuad>, ChatAreaEmitRefusal> {
    let font_px = area
        .row_font_px_height(viewport_y)
        .ok_or(ChatAreaEmitRefusal::FontUnresolved)?;
    let (sx, sy) = (ui_scale.x, ui_scale.y);
    // 文本宽纯核（事实⑥）：`(right−left) − 2×Inset`，像素＝UI 值×x 轴尺度。
    let frame_w_ui = (ta_px[2] - ta_px[0]) / sx;
    let text_width_ui = frame_w_ui - area.inset * crate::glue::textarea::CONST_TWO;
    let text_width_px = text_width_ui * sx;
    let font_size = font_px as u16;
    let mut advance_of = |ch: char| {
        glyph_advance_e0224(
            provider.advance(font_size, ch).unwrap_or(0.0),
            font_size as f32,
            0.0,
            0,
            1.0,
            true,
        )
    };
    if area.pending_parse() {
        area.parse_lines(true, &mut |cache| {
            markup_row_sources(
                cache,
                ROW_FONT_FLAGS,
                ROW_BASE_COLOR,
                text_width_px,
                &mut advance_of,
            )
        });
    }
    let row_step_ui = area.row_step();
    let row_h_px = area.line_height * sy;
    let visible = legacy_visible_rows(ta_px[3] - ta_px[1], row_step_ui * sy);
    let lines = area.lines_in_order();
    let start = lines.len().saturating_sub(visible);
    // 影偏换算（E-0234① 承载＋y 翻转；与屏 9 行 `to_screen_delta` 同式）。
    let shadow_delta = {
        let d = shadow_offset_e0234_xy(ROW_SHADOW_OFFSET_UI, ui_scale);
        [d[0], -d[1]]
    };
    let shadow_color = argb_to_rgba_f32(ROW_SHADOW_COLOR_ARGB);
    let mut out = Vec::new();
    for (k, line) in lines[start..].iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let [ax, ay] = row_anchor_offset(area.inset, row_step_ui, k as u32);
        // y-up 锚偏移 → 屏幕 y-down：行顶 = 区顶 − ay×sy。
        let x0 = ta_px[0] + ax * sx;
        let y0 = ta_px[1] - ay * sy;
        let row_px = [x0, y0, x0 + text_width_px, y0 + row_h_px];
        let quads = text_markup_quads_e0224_anchored(
            line,
            font_size,
            ROW_FONT_FLAGS,
            MarkupAlign::Left,
            MarkupVAlign::Top,
            text_width_px,
            ROW_BASE_COLOR,
            row_px,
            font_px as f32,
            y_scale,
            0.0,
            provider,
        );
        // 影先主后（E-0234① 提交序）。
        out.extend(shadow_quads_e0234(&quads, shadow_delta, shadow_color));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_visible_rows_is_floor_with_min_one() {
        // 语料框高 0.094375×1000=94.375 px、步长 0.0115×1000=11.5 px ⇒ 8（几何估值，非裁定值）。
        assert_eq!(legacy_visible_rows(94.375, 11.5), 8);
        assert_eq!(legacy_visible_rows(0.0, 11.5), 1);
        assert_eq!(legacy_visible_rows(11.5, 11.5), 1);
        assert_eq!(legacy_visible_rows(22.9, 11.5), 1);
    }

    #[test]
    fn unresolved_font_is_explicit_refusal() {
        let mut area = TextAreaState::new();
        let got = emit_chat_area_rows(
            &mut area,
            [10.0, 20.0, 471.875, 114.375],
            UiScale::uniform(1000.0),
            600.0,
            1.0,
            &crate::render::frameui::NoGlyphs,
        );
        assert_eq!(got.err(), Some(ChatAreaEmitRefusal::FontUnresolved));
    }
}
