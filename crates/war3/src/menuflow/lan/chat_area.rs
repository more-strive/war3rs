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
//! 起，见 `frame_update` 闭包注记）。
//!
//! 增补五事实⑬（MENU-CHAT-SCROLLBAR-W，2026-12-10）：`ChatScrollBar` 四件绑定与绘制面
//! 由 [`emit_chat_scrollbar_parts`] 落码——背景/增钮/减钮/滑块全自生效 FDF 树读名字、
//! 尺寸与纹理源（`ScrollBarParts::bind`）；背景几何＝`scroll_rect` 宿主矩形、滑块＝
//! `thumb_offset`＋垂直 BOTTOM 锚。
//!
//! 增补六事实⑯（MENU-SCROLLBTN-W，2026-12-10，R167）：**增/减钮定位站定谳消费**——
//! `CScrollBar` ctor 内建两钮（钮 A/inc `[+0x1fc]` token 0x40110064、钮 B/dec `[+0x200]`
//! token 0x40110065），定位站 `FUN_6f0abbc0` 轴门分支（垂直 inc `TOP←TOP(1)`＝顶带／
//! dec `BOTTOM←BOTTOM(7)`＝底带；水平 inc `RIGHT←RIGHT(5)`／dec `LEFT←LEFT(3)`；偏移恒
//! (0,0)）——R165 `unplaced` 缺位面退役；发射侧布点走 `button_anchor_rect_ui` 纯核，
//! slot66 只动拇指（A10）。发射序＝背板→dec→inc→拇指（头插序机制＋ctor 创建序拇指→
//! inc→dec 的承载推定；滚动条内子件绘制序原版未逐证——登记沿留——**已由增补七事实㉔
//! 勘正**，见下）。
//!
//! 增补六消费续刀（MENU-INPUT-W，2026-12-10，R169）：**runtime 实时输入接线落码**——
//! 钮相位→slot3 token＝`menuflow/lan.rs` 相位臂（布点命中＝[`chat_scrollbar_button_rects_px`]
//! 与发射布点同源）；滚轮泵侧投递＝`menuflow/mouse.rs` `feed_wheel` 屏 11 臂（泵 case12
//! `FUN_6f05a0e0` 面在库＝E-0244①/E-0273 未决④/E-0277 滚动泵链全序；sink 注册域沿留
//! ＝命中矩形工程承载）；按住自动重复泵＝`menuflow/runtime.rs` `pump_chat_scrollbar_repeat`
//! （slot11 `FUN_6f0abb20` 每帧站）。键盘臂到达链（CTextArea 槽21 焦点域）未证＝不接线
//! 移交（转录面 `keyboard_scroll` 维持）。
//!
//! 增补七事实㉔（MENU-EV13，R170 取证；MENU-ORDER-W R172 消费落码）：**子件绘制序
//! 勘正定谳**——槽9 基体 `FUN_6f099210` 四类共享无覆写：自渲染族槽11/12/13（站
//! 0x6f099446/44d/454）先于子链环（环头 0x6f09946d）⇒ 背板先于全部子件；挂链
//! `FUN_6f098390` 空表标记别名（`[M+4]≡[parent+0x1c]`，0x6f09844d-5b 逐指令）⇒
//! 渲染环自 `[+0x1c]` 最旧端起＝绘制序＝创建序（三子件 ctor 实参全 `(owner,0,0)`
//! z 扫描不触发；创建序拇指→inc→dec，D4/D5）＝**背板→拇指→inc→dec**（探针机械模拟
//! D6 对拍；R167「背板→dec→inc→拇指」头插序推定作废——[`emit_chat_scrollbar_parts`]
//! 发射序已按本序改落）。键盘臂到达链定谳＝屏 11 内 `FUN_6f0b6070` 静态不可达
//! （事实㉒㉓：焦点舞步恒走改派路不自取＋无 TabFocus FDF 属性＋模态哈希/键盘捕获
//! 无静态绑定站）——转录面保留不拆不接，见 [`crate::glue::textarea`]。

use crate::fdf::layout::UiScale;
use crate::fdf::tree::{FrameTree, Node};
use crate::font::{markup_walk, MarkupAlign};
use crate::glue::mapinfo::argb_to_rgba_f32;
use crate::glue::textarea::{
    button_anchor_rect_ui, row_layout, row_rect, scroll_rect, thumb_anchor_rect_ui,
    trim_zone_to_row_bytes, RowSegment, ScrollBarPartKind, ScrollBarParts, TextAreaState,
    ROW_SHADOW_COLOR_ARGB, ROW_SHADOW_OFFSET_UI,
};
use crate::render::frameui::{
    backdrop_border_pieces_xy, glyph_advance_e0224, node_frame_type, shadow_offset_e0234_xy,
    shadow_quads_e0234, text_markup_quads_e0224_anchored, BackdropFace, DrawList, DrawQuad,
    GlyphProvider, MarkupVAlign, DEFAULT_BACKDROP_CORNER_SIZE,
};
use crate::render::texture::{ui_texture_flags, UI_TEXTURE_FLAGS_BASE};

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

// ─────────────────────────
// 屏 11 `ChatScrollBar` 子件（E-0325 增补五事实⑬；C-SB-1..5）
// ─────────────────────────

/// 滚动条子件发射产物（`parts`/`visible`/矩形均为验收可读面）。
#[derive(Debug, Clone, Default)]
pub struct ChatScrollBarEmit {
    /// 子件 quad（纹理索引＝`list.textures` 下标，调用方合并时需偏移）。
    pub list: DrawList,
    /// 生效 FDF 树绑定四件（背景/增/减/滑块）。
    pub parts: ScrollBarParts,
    /// `+0x20c` 子帧显示旗（短历史隐藏＝不发射）。
    pub visible: bool,
    /// `scroll_rect` 施加矩形（UI `{c0,c1,c2,c3}`）。
    pub scroll_rect_ui: Option<[f32; 4]>,
    /// 滑块已求值矩形（UI）。
    pub thumb_rect_ui: Option<[f32; 4]>,
    /// 增/减钮已布点矩形（UI；角色＋`button_anchor_rect_ui` 产物——增补六事实⑯；
    /// 列表序＝发射序 inc→dec（拇指先于两钮发射，增补七事实㉔）。
    pub buttons: Vec<(ScrollBarPartKind, [f32; 4])>,
}

/// 屏 11 `ChatTextArea` 已求值矩形（UI `{c0,c1,c2,c3}`；屏幕 y-down → y-up 翻转，
/// 与 [`emit_chat_area_rows`] 同式）。
fn ta_rect_ui(ta_px: [f32; 4], ui_scale: UiScale) -> [f32; 4] {
    let (sx, sy) = (ui_scale.x, ui_scale.y);
    [-ta_px[3] / sy, ta_px[0] / sx, -ta_px[1] / sy, ta_px[2] / sx]
}

/// UI 矩形 → 屏幕像素 `[x0,y0,x1,y1]`（顶行在上；与行框发射同轴）。
fn ui_rect_to_px(r: [f32; 4], ui_scale: UiScale) -> [f32; 4] {
    [
        r[1] * ui_scale.x,
        -r[2] * ui_scale.y,
        r[3] * ui_scale.x,
        -r[0] * ui_scale.y,
    ]
}

fn valid_px(r: [f32; 4]) -> bool {
    r[2] > r[0] && r[3] > r[1]
}

/// 四边内缩（`insets=[左,上,右,下]` 像素；`BackdropFace::insets_px_xy` 序）。
fn inset_px(r: [f32; 4], insets: [f32; 4]) -> [f32; 4] {
    [
        r[0] + insets[0],
        r[1] + insets[1],
        r[2] - insets[2],
        r[3] - insets[3],
    ]
}

/// 纹理去重入表（与走查侧 `texture_index` 同形：路径即键、首见写 flags）。
fn push_texture(list: &mut DrawList, path: &str, flags: u8) -> u32 {
    if let Some(i) = list.textures.iter().position(|p| p == path) {
        return i as u32;
    }
    list.textures.push(path.to_owned());
    list.texture_flags.push(flags);
    (list.textures.len() - 1) as u32
}

/// 背板发射（E-0223④：背景片→九宫八片；几何取宿主滚动条矩形）。
///
/// `ControlBackdrop` 绑定面几何恒取宿主帧矩形（E-0223④⑥）；背景片＝
/// `BackdropBackgroundInsets` 内缩、`BackdropTileBackground` 置位时 UV 平铺
/// （帧宽/尺寸×帧高/尺寸）；边框九宫按 EdgeFile/分文件两模式。
/// 屏 11 背板语料无 `DecorateFileNames`，皮肤键展开不在本刀（chat_area 无 skin
/// resolver）——若语料改带该旗标需回取证窗（登记沿留）。
fn emit_scrollbar_backdrop(list: &mut DrawList, node: &Node, frame_px: [f32; 4], scale: UiScale) {
    let face = BackdropFace::of(node);
    let corner_val = face
        .corner_size
        .map(|v| v as f32)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_BACKDROP_CORNER_SIZE);
    let (sx, sy) = (corner_val * scale.x, corner_val * scale.y);
    if !(sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0) {
        return;
    }
    let bg_tile_val = face
        .background_size
        .map(|v| v as f32)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(corner_val);
    let (tile_x, tile_y) = (bg_tile_val * scale.x, bg_tile_val * scale.y);
    if let Some(path) = crate::render::frameui::backdrop_background(node) {
        let dst = inset_px(frame_px, face.insets_px_xy(scale));
        if valid_px(dst) {
            let uv = match face.tile {
                true if tile_x > 0.0 && tile_y > 0.0 => [
                    0.0,
                    0.0,
                    (frame_px[2] - frame_px[0]) / tile_x,
                    (frame_px[3] - frame_px[1]) / tile_y,
                ],
                _ if face.mirrored => [1.0, 0.0, 0.0, 1.0],
                _ => [0.0, 0.0, 1.0, 1.0],
            };
            let idx = push_texture(list, path, ui_texture_flags(face.tile));
            list.quads.push(DrawQuad {
                dst,
                uv,
                uv_corners: None,
                texture: idx,
                color: [1.0; 4], // 直发轨恒白（E-0223②）
                frame_alpha: 1.0,
                z: None,
            });
        }
    }
    let Some(edge_file_mode) = face.border_mode() else {
        return;
    };
    for spec in backdrop_border_pieces_xy(frame_px, sx, sy, edge_file_mode, face.half_sides) {
        if !face.piece_enabled(spec.piece) {
            continue;
        }
        let path = if edge_file_mode {
            face.edge_file.as_deref()
        } else {
            face.split_file_path(spec.piece)
        };
        let Some(path) = path else { continue };
        if !valid_px(spec.dst) {
            continue;
        }
        let idx = push_texture(list, path, ui_texture_flags(true));
        list.quads.push(DrawQuad {
            dst: spec.dst,
            uv: spec.uv,
            uv_corners: spec.uv_corners,
            texture: idx,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        });
    }
}

/// 屏 11 `ChatScrollBar` 子件发射（C-SB-1..5＋增补六 C-SB2-2 布点）：
///
/// - **C-SB-1 绑定**：`area.scroll_child_name`（apply[24] 绑定趟产物）→生效 FDF 树
///   同名 `SCROLLBAR` 节点→[`ScrollBarParts::bind`] 四件（名字/尺寸/纹理源全自真档）；
/// - **C-SB-2 矩形**：`scroll_rect` 施加（`SetHeight(内高)`＋`TOPRIGHT←文本区
///   TOPRIGHT(−Inset,−Inset)`、宽＝施加宽因子 0.0165）；背景几何＝宿主滚动条矩形；
/// - **C-SB2-2 增/减钮**：定位站 `FUN_6f0abbc0` 轴门分支（[`button_anchor_rect_ui`]，
///   轴＝运行期 `ScrollBarState::axis`、宽/高自 FDF 件节点读）；发射序＝背板→拇指→
///   inc→dec（**增补七事实㉔ 绘制序逐证**，MENU-EV13 R170：槽9 基体 `FUN_6f099210`
///   自渲染族〔槽11/12/13，站 0x6f099446..54〕先于子链环〔环头 0x6f09946d〕、渲染环自
///   `[+0x1c]` 最旧端起＝绘制序＝创建序〔拇指→inc→dec，D4/D5＋探针机械模拟 D6〕；
///   R167 头插序推定「背板→dec→inc→拇指」勘正作废）；
/// - **C-SB-3 滑块**：`thumb_offset`（`vt[69]` 公式单源）＋垂直 `BOTTOM` 锚
///   （`thumb_anchor_rect_ui`）；0.01×0.01 自 FDF 读；slot66 只动拇指（增补六 A10）；
///   拇指先于两钮发射（创建序首位＝最旧端先画，增补七事实㉔）；
/// - **C-SB-4 显隐**：`+0x20c` 隐藏（短历史）＝零发射；显示（溢出）＝背景＋两钮＋滑块。
pub fn emit_chat_scrollbar_parts(
    area: &TextAreaState,
    tree: &FrameTree,
    ta_px: [f32; 4],
    ui_scale: UiScale,
) -> ChatScrollBarEmit {
    let mut out = ChatScrollBarEmit {
        visible: area.scrollbar.visible,
        ..Default::default()
    };
    let rect_ui = ta_rect_ui(ta_px, ui_scale);
    let layout = row_layout(
        rect_ui,
        area.scrollbar.width_factor,
        area.line_height,
        area.line_gap,
        area.inset,
    );
    let scroll_ui = scroll_rect(
        rect_ui,
        area.inset,
        layout.inner_height,
        area.scrollbar.width_factor,
    );
    out.scroll_rect_ui = Some(scroll_ui);
    let Some(name) = area.scroll_child_name.as_deref() else {
        return out;
    };
    let Some(node) = tree
        .named(name)
        .find(|n| node_frame_type(n) == Some("SCROLLBAR"))
    else {
        return out;
    };
    out.parts = ScrollBarParts::bind(tree, node);
    if !area.scrollbar.visible {
        return out; // 短历史：`+0x20c` 子帧隐藏（`vt+0xd0`），子件零发射
    }
    if let Some(part) = &out.parts.backdrop {
        if let Some(n) = tree.node(part.node) {
            emit_scrollbar_backdrop(
                &mut out.list,
                n,
                ui_rect_to_px(scroll_ui, ui_scale),
                ui_scale,
            );
        }
    }
    // 滑块（增补七事实㉔：创建序首位＝最旧端先画，先于两钮发射）。
    if let Some(part) = &out.parts.thumb {
        let (w, h) = (part.width.unwrap_or(0.0), part.height.unwrap_or(0.0));
        if w > 0.0 && h > 0.0 {
            let offset = area.scrollbar.thumb_offset(layout.inner_height, h);
            let r = thumb_anchor_rect_ui(scroll_ui, w, h, offset);
            out.thumb_rect_ui = Some(r);
            if let Some(path) = part.background.as_deref() {
                let dst = ui_rect_to_px(r, ui_scale);
                let idx = push_texture(&mut out.list, path, UI_TEXTURE_FLAGS_BASE);
                out.list.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: idx,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
    }
    // 增/减钮（增补六事实⑯ 布点；增补七事实㉔ 发射序＝inc 先发、dec 末件——创建序
    // 拇指→inc→dec ＝ 绘制序）。矩形走 [`scrollbar_button_rects_ui`] 单源（发射布点
    // 与输入命中同链）。
    let vertical = area.scrollbar.axis != 0;
    let button_rects = scrollbar_button_rects_ui(&out.parts, scroll_ui, vertical);
    for (kind, r) in &button_rects {
        out.buttons.push((*kind, *r));
        let part = match kind {
            ScrollBarPartKind::DecButton => out.parts.dec.as_ref(),
            ScrollBarPartKind::IncButton => out.parts.inc.as_ref(),
            _ => continue,
        };
        let Some(path) = part.and_then(|p| p.background.as_deref()) else {
            continue;
        };
        let dst = ui_rect_to_px(*r, ui_scale);
        let idx = push_texture(&mut out.list, path, UI_TEXTURE_FLAGS_BASE);
        out.list.quads.push(DrawQuad {
            dst,
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: idx,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        });
    }
    out
}

/// 增/减钮布点 UI 矩形（定位站 `FUN_6f0abbc0` 轴门分支承载；发射布点与输入命中
/// 单源）。序＝inc→dec（增补七事实㉔：创建序拇指→inc→dec＝绘制序；R167 C-SB2-6
/// 「dec→inc」头插序推定勘正作废）。
fn scrollbar_button_rects_ui(
    parts: &ScrollBarParts,
    scroll_ui: [f32; 4],
    vertical: bool,
) -> Vec<(ScrollBarPartKind, [f32; 4])> {
    [&parts.inc, &parts.dec]
        .into_iter()
        .flatten()
        .filter_map(|part| {
            let (w, h) = (part.width.unwrap_or(0.0), part.height.unwrap_or(0.0));
            button_anchor_rect_ui(scroll_ui, vertical, part.kind, w, h).map(|r| (part.kind, r))
        })
        .collect()
}

/// 屏 11 增/减钮命中矩形（px `[x0,y0,x1,y1]`；MENU-INPUT-W W1＝鼠标相位→slot3
/// 接线消费面，2026-12-10 R169）。几何与 [`emit_chat_scrollbar_parts`] 发射布点
/// **单源**（同一 emit 的 `buttons` UI 矩形→`ui_rect_to_px`）——输入命中面与画面
/// 布点恒一致。隐藏（`+0x20c` 短历史）或绑定缺位＝空表（不可命中）。序＝inc→dec
/// （与发射序同，增补七事实㉔）。
pub fn chat_scrollbar_button_rects_px(
    area: &TextAreaState,
    tree: &FrameTree,
    ta_px: [f32; 4],
    ui_scale: UiScale,
) -> Vec<(ScrollBarPartKind, [f32; 4])> {
    emit_chat_scrollbar_parts(area, tree, ta_px, ui_scale)
        .buttons
        .into_iter()
        .map(|(kind, r)| (kind, ui_rect_to_px(r, ui_scale)))
        .collect()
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
