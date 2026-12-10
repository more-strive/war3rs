//! 屏 11 `ChatTextArea` 行框发射（E-0325 增补四契约 C-HIST2-1..7 精化承载；CHAT-HIST2-W，
//! 2026-12-09；消费注记三 C1–C5 承载面之上的增量精化）。证据契约与模型见
//! [`crate::glue::textarea`] 档头。
//!
//! 增补四定谳精化（R153，`evidence/summaries/e0325f-chat-layout-ev2.txt` 259/259）：
//! - **C-HIST2-1 行几何**：行数 `n=floor(内高÷步长)`（内高＝`(c2−c0)−2×内缩`——增补三
//!   「两读并存」翻面为 8 行）；行框＝`SetHeight(行高)`＋`SetWidth(行框宽)`、矩形
//!   `{c0=上边−LH, c1=c1+Inset, c2=上边, c3=c1+Inset+行宽}`；滚动条 `SetHeight(内高)`＋
//!   锚 `TOPRIGHT←文本区 TOPRIGHT (−Inset,−Inset)`；
//! - **C-HIST2-2 滚动条宽来源**：`sbw`＝绑定 SCROLLBAR 帧经 FDF 施加的宽因子（屏 11＝
//!   模板 `Width 0.0165`；块内无绑定子帧＝ctor 缺省 0.03）——不写死常量；
//! - **C-HIST2-3 断行输入宽**＝行框宽同式（非 `(c3−c1)−2×内缩`）；
//! - **C-HIST2-4 行框阴影**：影色 `0xff000000`＋位移对 `(+0.001,−0.001)`；像素位移
//!   `dx=trunc(f32(0.001×视口宽)+0.5)`、`dy=trunc(f32(−0.001×视口高)−0.5)`（文本顶点系，
//!   −y＝屏幕向下→屏面偏移 `(dx,−dy)`）；影 alpha＝`min(影A, 基色A)`；
//! - **C-HIST2-5 帧更新序**：`+0x224`→行构建→`+0x228`→行解析→`+0x220`→滚到底/填行
//!   （[`crate::glue::textarea::TextAreaState::frame_update`]；宽/高 setter 惰性＝写因子
//!   ＋标脏不清有效位，矩形在消费点拉取——本发射即消费点拉取）；
//! - **C-HIST2-7 填充映射**：首逻辑行＝显示 ? `(int)上限−(int)位` : 0；环下标＝
//!   `MaxLines≠0 ∧ 数≥MaxLines ? 写位＋逻辑行(≥数减一次) : 逻辑行`；余框隐藏。
//!
//! 增补五定谳（CHATWRAP-EV，R158）：**窗口尺寸变化不触发重断行复核维持**（事实⑭
//! 三标写方全镜像普查——尺度 setter 只清 `+0x54`，行串不重解析、几何走本发射的消费点
//! 拉取）；行段原始字节承载（事实⑫ `FUN_6f17fc20` consumed 口径——段 0 自缓存首字节
//! 起，见 `frame_update` 闭包注记）。沿留（UNPROVEN，本窗未闭）：`ChatScrollBar` 滑块
//! 绘制面（增补四沿留 4）；行框旗标字/影站的 `CTextFrame` 对象面由发射参数承载。

use crate::fdf::layout::UiScale;
use crate::font::{markup_walk, MarkupAlign};
use crate::glue::mapinfo::argb_to_rgba_f32;
use crate::glue::textarea::{
    row_layout, row_rect, trim_zone_to_row_bytes, RowSegment, TextAreaState, ROW_SHADOW_COLOR_ARGB,
    ROW_SHADOW_OFFSET_UI,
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
    /// `glue::textarea` 档头未决 3）。
    FontUnresolved,
}

/// 影像素位移（C-HIST2-4；增补四事实② 执行台读数）：`FUN_6f0d0380/0310` 无上下文支
/// `v=f32(d×视口宽/高)`、`v±0.5` 后 `cvttss2si` 截断（x 用视口宽、y 用视口高——
/// E-0234① 分轴形 [`shadow_offset_e0234_xy`] 同式复用）；返回**屏面偏移** `(dx, −dy)`
/// （文本顶点系 −y＝屏幕向下）。读数向量：800×600→(+1,+1)屏面／640×480→(+1,+0)屏面。
pub fn shadow_pixel_displacement_screen(offset: [f32; 2], viewport_wh: [f32; 2]) -> [i32; 2] {
    let d = shadow_offset_e0234_xy(
        offset,
        UiScale {
            x: viewport_wh[0],
            y: viewport_wh[1],
        },
    );
    [d[0] as i32, -(d[1] as i32)]
}

/// 屏 11 `ChatTextArea` 聊天历史出行：按帧更新序（行构建→行解析→滚到底/填行）推进模型，
/// 再按已填行框发射。`ta_px`＝`ChatTextArea` 帧矩形 `[左, 顶, 右, 底]`（屏幕像素，
/// y-down）；`viewport_wh`＝视口 `[宽, 高]`（影像素位移轴；y 亦供句柄像素高量化）；
/// `y_scale`＝行进等价形的缩放入参（[`crate::font::markup_line_height`]，屏级直发站同值）。
pub fn emit_chat_area_rows(
    area: &mut TextAreaState,
    ta_px: [f32; 4],
    ui_scale: UiScale,
    viewport_wh: [f32; 2],
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Result<Vec<DrawQuad>, ChatAreaEmitRefusal> {
    let font_px = area
        .row_font_px_height(viewport_wh[1])
        .ok_or(ChatAreaEmitRefusal::FontUnresolved)?;
    let (sx, sy) = (ui_scale.x, ui_scale.y);
    // 文本区已求值矩形（消费点拉取；UI 域 {c0,c1,c2,c3}，y-up——屏幕 y-down 映射
    // 带 y 翻转：y_screen = −y_ui×sy，故 c0/c2 取负）。
    let rect_ui = [
        -ta_px[3] / sy, // c0（末行边/下）
        ta_px[0] / sx,  // c1（左）
        -ta_px[1] / sy, // c2（首行边/上）
        ta_px[2] / sx,  // c3（右）
    ];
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
    // 帧更新序（C-HIST2-5）：+0x224→行构建→+0x228→行解析（断行输入宽＝行框宽同式，
    // 模型侧按矩形＋sbw 算出传入）→+0x220→滚到底/填行。事实⑫ 段承载（FUN_6f17fc20
    // consumed 自行首起算——E-0334⑦ F9）：段＝行界延伸带（`glue::textarea::rows`
    // 档头④1 定界——段 0 自缓存首字节起、续段＝本行首保留字符位→下行首保留字符位、
    // 尾随空白裁；行尾色 token 随带归前段〔探针忠实〕、下行行首色码由 lead 前缀补显）；
    // 成串体（|C 携色＋0x200 帽）在 parse_lines 内
    // （[`crate::glue::textarea::stage_row_strings`]）。
    area.frame_update(Some(rect_ui), &mut |cache, wrap_width_ui| {
        let mut spans: Vec<(usize, usize, Option<u32>)> = Vec::new();
        markup_walk(
            cache,
            ROW_FONT_FLAGS,
            ROW_BASE_COLOR,
            wrap_width_ui * sx,
            &mut advance_of,
            &mut |row| {
                spans.push((row.source.start, row.source.end, row.source.lead_color));
            },
        );
        let mut segments: Vec<RowSegment> = Vec::with_capacity(spans.len());
        for (i, &(start, _end, lead)) in spans.iter().enumerate() {
            // 行界延伸带：段 0 自缓存首字节起（consumed 自行首起算——F9 口径）；
            // 续段＝本行首保留字符位→下行首保留字符位；末段至缓存尾。带裁断＝
            // [`RowSegment`]／[`crate::glue::textarea::trim_zone_to_row_bytes`]（最后
            // 行断 token 截断＋尾随空白裁——行尾色 token 随带归本段〔探针忠实〕、
            // 下行行首色码归下一段〔lead 前缀补显〕）。
            let begin = if i == 0 { 0 } else { start };
            let stop = if i + 1 < spans.len() {
                spans[i + 1].0
            } else {
                cache.len()
            };
            let bytes = trim_zone_to_row_bytes(&cache[begin..stop]);
            segments.push(RowSegment {
                bytes: bytes.to_owned(),
                lead,
            });
        }
        segments
    });
    // 行几何（C-HIST2-1）：行数＝floor(内高÷步长)；行框宽＝((c3−c1)−sbw)−2×内缩−0.0165。
    let layout = row_layout(
        rect_ui,
        area.scrollbar.width_factor,
        area.line_height,
        area.line_gap,
        area.inset,
    );
    // 影（C-HIST2-4）：影色 `0xff000000`、alpha=min(影A, 基色A)、像素位移按视口轴。
    let mut shadow_color = argb_to_rgba_f32(ROW_SHADOW_COLOR_ARGB);
    shadow_color[3] = shadow_color[3].min(ROW_BASE_COLOR[3]);
    let shadow_delta = shadow_pixel_displacement_screen(ROW_SHADOW_OFFSET_UI, viewport_wh);
    let mut out = Vec::new();
    for (k, line) in area.row_frames.iter().enumerate() {
        let Some(line) = line else {
            continue; // 余框 `vt+0xd0` 隐藏
        };
        if line.is_empty() {
            continue;
        }
        // 行框矩形行 k（几何单源 row_rect，UI y-up）→ 屏幕像素（y-down 翻转）：
        // y_top_screen = −c2_row×sy＝区顶＋(Inset+k×步长)×sy；高＝LH×sy；宽＝行框宽×sx。
        let r = row_rect(
            rect_ui,
            area.inset,
            layout.row_step,
            area.line_height,
            layout.row_width,
            k as u32,
        );
        let x0 = r[1] * sx;
        let y_top = -r[2] * sy;
        let row_px = [
            x0,
            y_top,
            x0 + layout.row_width * sx,
            y_top + area.line_height * sy,
        ];
        let quads = text_markup_quads_e0224_anchored(
            line,
            font_size,
            ROW_FONT_FLAGS,
            MarkupAlign::Left,
            MarkupVAlign::Top,
            layout.row_width * sx,
            ROW_BASE_COLOR,
            row_px,
            font_px as f32,
            y_scale,
            0.0,
            provider,
        );
        // 影先主后（E-0234① 提交序）。
        out.extend(shadow_quads_e0234(
            &quads,
            [shadow_delta[0] as f32, shadow_delta[1] as f32],
            shadow_color,
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v_h2_4_shadow_pixel_displacement_by_viewport() {
        // 增补四事实② 读数（文本顶点系）→ 屏面偏移 (dx, −dy)。
        let off = ROW_SHADOW_OFFSET_UI;
        let vp = |w, h| [w as f32, h as f32];
        assert_eq!(
            shadow_pixel_displacement_screen(off, vp(800, 600)),
            [1, 1],
            "800×600：影＝右移 1px、下移 1px"
        );
        assert_eq!(shadow_pixel_displacement_screen(off, vp(1024, 768)), [1, 1]);
        assert_eq!(
            shadow_pixel_displacement_screen(off, vp(1280, 1024)),
            [1, 1]
        );
        assert_eq!(
            shadow_pixel_displacement_screen(off, vp(1600, 1200)),
            [2, 1]
        );
        assert_eq!(
            shadow_pixel_displacement_screen(off, vp(1920, 1080)),
            [2, 1]
        );
        assert_eq!(
            shadow_pixel_displacement_screen(off, vp(2560, 1440)),
            [3, 1]
        );
        assert_eq!(shadow_pixel_displacement_screen(off, vp(640, 480)), [1, 0]);
        // ctor 缺省对 (+0.015,−0.015)@800×600 → 屏面 (+12, +9)。
        let ctor = [0.015f32, -0.015f32];
        assert_eq!(
            shadow_pixel_displacement_screen(ctor, vp(800, 600)),
            [12, 9]
        );
    }

    #[test]
    fn unresolved_font_is_explicit_refusal() {
        let mut area = TextAreaState::new();
        let got = emit_chat_area_rows(
            &mut area,
            [10.0, 20.0, 471.875, 114.375],
            UiScale::uniform(1000.0),
            [800.0, 600.0],
            1.0,
            &crate::render::frameui::NoGlyphs,
        );
        assert_eq!(got.err(), Some(ChatAreaEmitRefusal::FontUnresolved));
    }
}
