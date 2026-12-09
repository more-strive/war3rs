//! 展开态 `CMenu` 逐项文字发射（E-0334 事实④ 出字面收口，2026-12-09 用户报障
//! 「分辨率下拉后参数都没有显示出来」修复）。
//!
//! 原版机制（E-0334 事实④）：`CMenu::AddItem`（`FUN_6f0b2f70`）新建的项是
//! `CListBoxItem`——**项帧自身即文字帧**（vtable 槽 31/32/33＝`CTextFrame` 族覆写，
//! 对齐/色/旗标/文本直接写在项帧上，无内层文字帧），`FUN_6f0b3000` 置
//! `JustV=1`（MIDDLE）／`JustH=0`（LEFT）／主色＝ctor 白／高亮色＝菜单 `+0x204`
//! （`FUN_6f0b3790` 写项 `+0x1f8`——悬停文字色通道，E-0334 事实④ apply[21] 位 2
//! 语料 `0.99 0.827 0.0705 1.0` ⇒ `0xFFFCD211`）／文字旗标 `|= 0x208`／项字号＝
//! 菜单 `+0x208`（≤0 ⇒ 柄 0 走父链＝模板 `MasterFont 0.011`；
//! `ResolutionMenu` 填充体 `FUN_6f299570` 恒覆写，E-0337 事实①）。
//! 项帧几何＝`CMenu::Layout`（`FUN_6f0b3430`，E-0315 事实④）锚 `TOPLEFT` 至
//! `x=+border`——产品侧由 [`super::widgets::OpenPopupOverlay::item_px`] 承载。
//!
//! 发射序＝置顶层：屏文字 → 光标 → 编辑框主文字 → **菜单项文字**
//! （`menuflow/runtime` 文字发射尾段接线）。

use crate::fdf::layout::UiScale;
use crate::font::MarkupAlign;
use crate::render::frameui::listbox_highlight_e0334b::unpack_argb_e0334b;
use crate::render::frameui::text::{text_markup_quads_e0224_anchored, MarkupVAlign};
use crate::render::frameui::widgets::OpenPopupOverlay;
use crate::render::DrawQuad;

/// `CListBoxItem` 文字旗标＝ctor 站 `|= 0x208`（E-0334 事实④ `FUN_6f0b3000`）——
/// `0x8`＝FIXEDSIZE（行高源切面像素高，E-0224 事实①）＋`0x200`（其余位发射无关承载）。
pub const MENU_ITEM_TEXT_FONT_FLAGS: u32 = 0x208;

/// 项字号缺省（菜单 `+0x208`≤0 ⇒ 柄 0 走父链）：语料
/// `StandardPopupMenuMenuTemplate FrameFont "MasterFont",0.011`——与几何侧
/// （`options_widgets` 项宽估测）同一取值式。
pub const MENU_ITEM_DEFAULT_FONT_UI: f32 = 0.011;

/// 展开菜单逐项出字（P-A 契约）。逐项＝项矩形内 `JustH LEFT`／`JustV MIDDLE`
/// 单行发射（菜单项不折行），rest 色＝ctor 白、悬停项＝高亮色（`+0x1f8` 通道，
/// [`unpack_argb_e0334b`] 解包 `A<<24|R<<16|G<<8|B`）。字号按 `ui_scale.y`
/// 栅格化（文字站同轴口径，`atlas.rs` 字号注记）。
pub fn popup_item_text_quads_xy(
    popup: &OpenPopupOverlay,
    ui_scale: UiScale,
    y_scale: f32,
    provider: &dyn crate::render::GlyphProvider,
) -> Vec<DrawQuad> {
    let font_ui = if popup.item_font_height > 0.0 {
        popup.item_font_height
    } else {
        MENU_ITEM_DEFAULT_FONT_UI
    };
    let px_h = crate::render::frameui::font_pixel_height_e0224(font_ui * ui_scale.y, y_scale);
    let frame_h = crate::font::textblock::ctx_line_height(
        crate::font::textblock::line_height_source(MENU_ITEM_TEXT_FONT_FLAGS, 0),
        px_h as f32,
        px_h as f32,
        1.0,
    );
    let hover_color = unpack_argb_e0334b(popup.highlight_argb);
    let mut out = Vec::new();
    for (i, (text, rect)) in popup.texts.iter().zip(popup.item_px.iter()).enumerate() {
        if text.is_empty() {
            continue;
        }
        let color = if popup.hover_index == Some(i) {
            hover_color
        } else {
            [1.0; 4]
        };
        let w = (rect[2] - rect[0]).max(1.0);
        out.extend(text_markup_quads_e0224_anchored(
            text,
            px_h,
            MENU_ITEM_TEXT_FONT_FLAGS,
            MarkupAlign::Left,
            MarkupVAlign::Middle,
            w,
            color,
            *rect,
            frame_h,
            y_scale,
            0.0,
            provider,
        ));
    }
    out
}
