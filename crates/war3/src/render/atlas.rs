//! 字形图集 GlyphProvider 实装 + 屏 TEXT 帧出字接线（E-0224①②③ 消费刀，
//! 2026-11-13 P1 续三班·线A，纯消费零新取证；**`fontraster` 门内**——循
//! `font::raster` 门惯例，默认档路径 [`GlyphProvider`] 仍是 `NoGlyphs`，
//! `render::frameui` 既有面零改动）。
//!
//! 证据链（全部既有在库，零新取证）：
//! - **E-0224 事实③〔问①〕**（FUN_6f0da870 中段）：UV=GLYPHBITMAPDATA 四域
//!   `{+0x48,+0x4c,+0x50,+0x54}` 两两对写四角（+0x4c/+0x54=u 域对、+0x50/+0x48=
//!   v 域对——`glyph_uv_e0224` 既有产品面）；纹理下标+几何=provider 供给面
//!   （[`GlyphEmitSlot`] 既有形状，本模块给真身）；顶点色链在发射面
//!   `text_markup_quads_e0224(_sized)` 既有面（`|c` RGB+基色 alpha）。
//! - **E-0224 事实②〔问②〕**（TEXT 帧→字体参数双对象域）：运行侧
//!   CTextFrame 字号 +0x34（FDF FontHeight 0x16d/FRAME 型 FrameFont 0x17d
//!   高）、FontColor 0x16c RGBA（缺省 A=1.0）、FontFlags 0x17b 八名表
//!   （E-0111③）、FontCharSpacing 0x17c、FontJustificationH 0x170 三名表
//!   （0/1/2=左/中/右）——本模块 [`text_params`] 逐属性消费。
//! - **E-0224 事实①〔问③〕**（行高/行进）：行高=max(帧高链值,2.0/Y缩放)、
//!   行距 0、首行基线=−行高——`text_markup_quads_e0224` 缺省接线既有面；
//!   FIXEDSIZE（引擎位 4）行高源=面像素高/缩放（FUN_6f0cf000 等价形）。
//! - **E-0105/E-0150/E-0217**（FRIZQT 装载序/FreeType 2 身份/GlyphCache 缓存
//!   键 `(size<<16)|char`）——字形栅格走 `font::raster::GlyphCache` 既有面；
//!   图集打包=`font::raster::GlyphAtlas` 追加段（工程胶水声明在彼处）。
//! - **E-0216/E-0140/E-0143/E-0222**（槽9 绘制序/SlotQuadEval 六求值器/
//!   SetPoint 语义）——[`emit_screen_text_quads`] 的屏走查面。
//!
//! ## 工程胶水声明（原版未证处，不冒充原版行为）
//! 1. **TEXT 帧矩形求值**：`render::frameui::LayoutSolver` 为私有面（本刀不改
//!    frameui），[`emit_screen_text_quads`] 以 [`SlotQuadEval`] 公共面本地镜像
//!    （SetAllPoints→四角槽写/SetPoint→from 槽写/名字查帧=注册表纯查/环哨兵——
//!    逐条同 `frameui::walk_screen` 装配序；镜像对拍见 tests/font_atlas_e0224）。
//!    文本 quad 追加在 DrawList 尾（槽9 子链序内文/景逐帧交错=既有装配面未含
//!    字形发射，交错序未证＝沿留）。
//! 2. **字号像素换算**：请求=FDF 相对高 × ui_scale（FDF 相对值→像素的装载
//!    期精确写方=CTextFrame +0x30 字体柄写方**未决 b** 沿留——工程承载）；
//!    后段链已按 **FUN_6f0e1200 体**（在库 e0224a raw）闭合：max(请求,
//!    2.0/Y缩放)→round→min(…,32)——[`font_pixel_height_e0224`] 承载
//!    （2026-11-15 字体度量刀）。
//! 3. **垂直/水平对齐锚**：**FUN_6f0db0c0 体**（在库 e0224a raw——档内
//!    「+0x74/+0x78 未逐体」注记的锚计算即此体）三支锚公式闭合——水平=
//!    左沿/中点/右沿（JustH）、垂直=Top/Middle/Bottom 首行格底（JustV 三名表
//!    E-0100⑤；壳解码 e217a raw——E-0217①「bit3/5/4」序勘误），经
//!    [`text_anchor_e0224`]/`text_markup_quads_e0224_anchored` 消费
//!    （2026-11-15 字体度量刀；原顶对齐+左沿锚工程承载退役——Top 支与原
//!    承载往返同值）。JustV 属性缺省=Top（CTextFrame 构造体未显式写
//!    +0x21c，池零初始化**推断级**；语料按钮模板显式 JUSTIFYMIDDLE）。
//!    **行格内基线**（2026-12-04 选项对齐刀）＝行格顶+ascender×缩放
//!    （[`GlyphProvider::cell_baseline`]——`FUN_6f0e2a50`/`FUN_6f0e2b10`/
//!    `FUN_6f0e1200` 在库定谳；旧「基线=行格底」为 E-0224①「首行基线=−行高」
//!    的轴位误读，全屏文字因此低 2px〔dfst〕/3px〔FRIZQT〕）。
//!    **整段文字原点位移**（E-0339 契约 C1，2026-12-11）：FDF `FontJustificationOffset
//!    x y`→`rt+0x208/+0x20c`→槽66 建块原点＝帧原点＋对×帧尺度；重建侧＝对齐锚
//!    矩形整体平移（[`justification_anchor_rect_e0339`]），宽高/折行预算/帧矩形
//!    不变。引擎语义与属性名一致（E-0275 ⑥「名效倒挂」自 E-0339 作废：阴影拷贝
//!    位移对＝`FontShadowOffset`→`rt+0x210/+0x214`）。
//!    `+0x74/+0x78` 设备带归一消费面（FUN_6f0e2da0 带）仍未逐体＝沿留。
//! 4. **GLYPHBITMAPDATA +0x40＝纵向整格平移**（`FUN_6f0e2a50` 出参 B，发射体加到
//!    四角 **y**——E-0224 事实③「加到四角 x＝右承载修正」勘误）：槽矩形按 FT
//!    语义直接给位图位置即与原版「格内偏移 A＋平移 B」同位（不变量自检见
//!    [`AtlasGlyphProvider::slot_of`]）；位图行数钳 `min(rows, 像素高)` 已折入。
//!    设备带角偏置（DAT_6fbbd388..398 ±0.5）仍不折入＝沿留；四域值域/翻转惯例
//!    以页内子矩形直接归一承载。
//! 5. **原版 atlas 页组织**：未取证（E-0224 适用范围不含）——页尺寸/打包算法
//!    =工程选择，见 `font::raster::GlyphAtlas` 模块声明。
//!
//! ## 未决（沿留，不猜）
//! - E-0224 未决 a（隐式 ECX 装载）/b（+0x30 字体柄写方）/f（kerning 对差值
//!   ——E-0234⑦ 定谳=三槽表 miss=0，恒等承载即等价）均不阻塞本发射面。
//!   **b 已由 E-0236② 收口**（写方唯一入口=SetFont `FUN_6f09ce60`，见
//!   [`crate::font::chain::set_font_plan`]）；本模块的字体选择面按 E-0236①
//!   后果链消费（[`TextFontSelection`] 计数，见 [`ScreenTextEmit`]）。
//! - **阴影面沿留（E-0234① 消费刀登记）**：门=FontShadowColor 声明在场
//!   （原版门=槽66 `FUN_6f0a9490(4)` 位；**位 4 写方已证**＝APPLY `&0x90` 支
//!   `FUN_6f0a9390`〔影色 0x10 或 `FontShadowOffset` 0x80 任一声明即置，E-0339
//!   事实②〕；语料色/偏移恒成对无反例）；影色 alpha 恒基色（dc380 CONCAT13——
//!   声明 A 值不进此路，`+0x33=min(影,基)` 钳链消费端未见）；影偏对取定义侧
//!   `FontShadowOffset` 槽 def+0x1d8/+0x1dc（E-0339；未声明时＝定义侧记录缺省，
//!   产品零位移承载）；x/y 比率
//!   分轴（原版 800/600）由布局选型 6 单 ui_scale 承载（语料 0.001/−0.001
//!   两读法同值）。

use std::cell::RefCell;

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, UiScale, ANCHOR_SLOT_COUNT};
use crate::fdf::tree::{FrameTree, Node, NodeId};
use crate::font::chain::{select_text_font, TextFontSelection};
use crate::font::metrics::{ascender_px_e0236, glyph_cell_place_e0150};
use crate::font::raster::{GlyphAtlas, GlyphCache};
use crate::font::textblock::{ctx_line_height, line_height_source};
use crate::render::frameui::widgets::{RuntimeText, RuntimeTextMap, TextSizeFn};
use crate::render::frameui::{
    font_pixel_height_e0224, glyph_cache_key, justification_anchor_rect_e0339,
    justification_offset_e0339, node_frame_type, shadow_offset_e0234_xy, shadow_quads_e0234,
    text_markup_quads_e0224_anchored, DrawQuad, GlyphEmitSlot, GlyphProvider, MarkupVAlign,
    SLOT9_GUARD_EXTRA_MASK, SLOT9_GUARD_VISIBLE_MASK,
};

/// 折行预算的工程容差（像素）。文本帧矩形＝真测自适应尺寸（E-0315 事实①：
/// GetWidth=不折行单行宽）时，走查预算恰等于行宽——px↔UI 因子往返
/// （`w/ui_scale×ui_scale`）的浮点噪声会让末字「溢出」折行（2026-12-03 局域网
/// 对版窗回执）。容差只进**折行预算**，不进帧矩形（2026-12-04 选项对齐刀勘误：
/// 旧形把余量加进测得尺寸，经锚链逐跳下推控件——TOPLEFT←BOTTOMLEFT 链每跳
/// +0.75px）。整数推进下不改变任何原版折行判定（行宽超预算 ≥1px 即折）。
pub const TEXT_WRAP_SLACK_PX: f32 = 0.75;

// ── 子模块注记：字形 provider 实装、递归出字与 TEXT 帧字体参数提取各自成文件；发射入口、尺寸测量与布局镜像留根 ──
mod emit;
mod gpu;
mod providers;

use emit::emit_frame;
pub use gpu::GpuGlyphAtlas;
pub use providers::*;

// ─────────────────────────
// 屏 TEXT 帧出字接线（工程装配面——menu_preview/tests 共用）
// ─────────────────────────

/// 屏文本发射产物（quads=槽9 序追加面；计数=结构化不静默面）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScreenTextEmit {
    /// 字形 quad 序（调用方追加进 [`crate::render::DrawList::quads`]）。
    pub quads: Vec<DrawQuad>,
    /// 出字 TEXT 帧数。
    pub frames_emitted: usize,
    /// 跳过 TEXT 帧数（无文本/无字号/矩形不可解——计数承载不静默逐帧行）。
    pub frames_skipped: usize,
    /// 出字帧中 FDF 字体名与实际装载文件一致（E-0236① 恒等绑定命中）。
    pub frames_named_font: usize,
    /// 出字帧中字体名缺失/空/不可装载 → 落默认档 FRIZQT（E-0236① 后果链）。
    pub frames_fallback_font: usize,
    /// 出字帧中 provider 未声明字体文件——选择面未验（不猜，E-0236 未决① 边界）。
    pub frames_font_unverified: usize,
    /// 悬停高亮命中帧数（E-0275⑤ 真值表 Highlight 支——0x200∧悬停）。
    pub frames_hover_hilite: usize,
    /// 帧名接管到 CJK face 的帧数（用户令 2026-11-19 本机实测行为——
    /// 运行期字体钩机械重建：帧名非可装载文件→dfst）。
    pub frames_font_hooked: usize,
    /// 声明了高亮/禁用色的帧数（域B/旗标输入面审计）。
    pub frames_hilite_declared: usize,
}
/// 屏 TEXT 帧出字（工程装配面：TEXT 帧→字体参数（E-0224②）→
/// `text_markup_quads_e0224_sized`→字形 quad 序）。
///
/// - 走查=槽9 序镜像（守卫位门/子链递归，见模块声明 1）；文本 quad 由调用方
///   追加 DrawList（本面不改 frameui）。
/// - `y_scale`=全局 Y 分辨率缩放（DAT_6fbbd358；预览工程承载 1.0）。
pub fn emit_screen_text_quads(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
) -> ScreenTextEmit {
    emit_screen_text_quads_with_state(
        arena,
        tree,
        root,
        host,
        ui_scale,
        y_scale,
        provider,
        hover,
        pressed,
        &[],
        None,
    )
}

/// 文本帧自适应尺寸真测（E-0315 事实① `CTextFrame::sub[6/7]` 原版语义：
/// GetWidth＝`FUN_6f17fb90` 不折行单行宽、GetHeight＝`FUN_6f17fcd0` 行数×行高
/// ——发射器**同一推进源**（`walk_markup_rows_e0224` + provider face）在
/// `max_width=∞` 下走查；返回 UI 域单位）。宽=各行真实行宽最大值、高=行数×行高，
/// **不加任何余量**（余量只进折行预算，见 [`TEXT_WRAP_SLACK_PX`]）。无文本/无
/// 字号的帧回退确定性估测 [`crate::render::frameui::widgets::default_text_extent_ui`]。
///
/// 控件布局与出字两条求值路径必须同用本函数（2026-12-04 选项对齐刀：旧形控件
/// 布局走英文键名估测——滑条 LEFT←「慢」RIGHT 锚在 zh-CN 下右偏 15.6px、「快」
/// 标签压进滑条；出字路径另加余量逐跳下推）。
pub fn text_extent_of(
    provider: &AtlasGlyphProvider<'_>,
    node: &Node,
    ui_scale: f32,
    y_scale: f32,
) -> [Option<f32>; 2] {
    text_extent_of_xy(provider, node, UiScale::uniform(ui_scale), y_scale)
}

/// 分轴定标版 [`text_extent_of`]（E-0315 事实① + E-0224 `FUN_6f17f6e0`）：
/// 字号按 `ui_scale.y`（`H/0.6`）栅格化（字形保持 1:1 像素），返回 `[w_px / ui_scale.x, h_px / ui_scale.y]`
/// 与 `CTextFrame::GetWidth`（`FUN_6f17fb90`）／`GetHeight`（`FUN_6f17fcd0`）分轴回算一致。
pub fn text_extent_of_xy(
    provider: &AtlasGlyphProvider<'_>,
    node: &Node,
    ui_scale: UiScale,
    y_scale: f32,
) -> [Option<f32>; 2] {
    match node
        .text
        .as_ref()
        .map(|t| t.value.as_str())
        .filter(|t| !t.is_empty())
    {
        Some(text) => {
            text_extent_of_text_xy(provider, node, None, text, ui_scale, y_scale, f32::INFINITY)
        }
        // 无文本/空文本＝估测回退（旧读数逐值不变）。
        None => crate::render::frameui::widgets::default_text_extent_ui(node, None),
    }
}

/// [`text_extent_of_xy`] 的文本可替换形（运行期文本覆写面：`text`＝`SetText` 回写缓冲；
/// `inherited_font`＝父链字体一跳，见 [`emit::inherited_frame_font`]；无字号回退同上）。
fn text_extent_of_text_xy(
    provider: &AtlasGlyphProvider<'_>,
    node: &Node,
    inherited_font: Option<&[crate::fdf::Value]>,
    text: &str,
    ui_scale: UiScale,
    y_scale: f32,
    max_width: f32,
) -> [Option<f32>; 2] {
    match emit::text_params_for(node, inherited_font, text, None, ui_scale.y, y_scale) {
        Some(p) => {
            let face = provider.face_view(provider.cjk_takeover(p.font_name.as_deref()));
            let rows = crate::render::frameui::text::walk_markup_rows_e0224(
                &p.text,
                p.font_size,
                p.font_flags,
                max_width,
                [1.0; 4],
                p.char_spacing,
                &face,
            );
            let w_px = rows.iter().map(|r| r.1).fold(0.0f32, f32::max);
            let line_h = crate::font::markup_line_height(p.frame_height, y_scale);
            let h_px = rows.len().max(1) as f32 * line_h;
            [Some(w_px / ui_scale.x), Some(h_px / ui_scale.y)]
        }
        None => crate::render::frameui::widgets::default_text_extent_ui(node, None),
    }
}

/// 使用文字发射器的字形与折行预算测量 FDF 文本帧高度。
pub(crate) fn wrapped_text_height_ui(
    provider: &AtlasGlyphProvider<'_>,
    node: &Node,
    text: &str,
    ui_scale: UiScale,
    y_scale: f32,
) -> Option<f32> {
    let max_width = node.layout.width.map_or(f32::INFINITY, |w| {
        w as f32 * ui_scale.x + TEXT_WRAP_SLACK_PX
    });
    text_extent_of_text_xy(provider, node, None, text, ui_scale, y_scale, max_width)[1]
}

/// 拥有型真测回调（供 `WidgetRenderOverlay::text_measurer` 消费——控件布局
/// 求值器与出字镜像同源真测；`provider` 随闭包持有，`'static`＝缓存/图集句柄
/// 本就 `'static` 泄漏承载）。定标 `ui_scale` 为创建期常量——窗口会拉伸的宿主
/// 用 [`scale_tracked_text_extent_measurer`] 或 [`scale_tracked_text_extent_measurer_xy`]。
pub fn owned_text_extent_measurer(
    provider: AtlasGlyphProvider<'static>,
    ui_scale: f32,
    y_scale: f32,
) -> Box<TextSizeFn<'static>> {
    Box::new(move |node| text_extent_of(&provider, node, ui_scale, y_scale))
}

/// 随定标真测回调（同 [`owned_text_extent_measurer`]，唯 `ui_scale` 取自共享单元
/// ——每次调用读当前值；宿主 `resize_host` 后写单元即跟随，`'static` 闭包只需
/// 泄漏一次）。
pub fn scale_tracked_text_extent_measurer(
    provider: AtlasGlyphProvider<'static>,
    y_scale: f32,
    ui_scale: std::rc::Rc<std::cell::Cell<f32>>,
) -> Box<TextSizeFn<'static>> {
    Box::new(move |node| text_extent_of(&provider, node, ui_scale.get(), y_scale))
}

/// 分轴随定标真测回调（`Rc<Cell<UiScale>>`，宽屏/最大化后分轴跟随）。
pub fn scale_tracked_text_extent_measurer_xy(
    provider: AtlasGlyphProvider<'static>,
    y_scale: f32,
    ui_scale: std::rc::Rc<std::cell::Cell<UiScale>>,
) -> Box<TextSizeFn<'static>> {
    Box::new(move |node| text_extent_of_xy(&provider, node, ui_scale.get(), y_scale))
}

/// [`emit_screen_text_quads`] 带控件禁用态入参（E-0275⑤ 槽66 三态真值表
/// 非激活支消费面）：`disabled`＝禁用控件帧集（本帧或祖先∈集=域A
/// ACTIVE 清——非激活 ∧ 无 0x80 施加位 ⇒ 主色灰化 `gray_out`）；
/// `runtime_text`＝运行期文本覆写表（`SetText` 回写面——出字顶替 `Node.text`，
/// 自适应测量同取覆写文本）。
#[allow(clippy::too_many_arguments)]
pub fn emit_screen_text_quads_with_state(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
    disabled: &[FrameId],
    runtime_text: Option<&RuntimeTextMap>,
) -> ScreenTextEmit {
    emit_screen_text_quads_with_state_xy(
        arena,
        tree,
        root,
        host,
        UiScale::uniform(ui_scale),
        y_scale,
        provider,
        hover,
        pressed,
        disabled,
        runtime_text,
    )
}

/// 分轴定标版 [`emit_screen_text_quads_with_state`]（`ui_scale = (W/0.8, H/0.6)`）。
#[allow(clippy::too_many_arguments)]
pub fn emit_screen_text_quads_with_state_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: UiScale,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
    disabled: &[FrameId],
    runtime_text: Option<&RuntimeTextMap>,
) -> ScreenTextEmit {
    let mut solver = TextLayoutMirror::new_xy(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host));
    solver.runtime_text = runtime_text;
    // 文本自适应尺寸（E-0315 事实①）＝[`text_extent_of_xy`]（与控件布局同一真测；
    // 覆写帧取覆写文本；父链字体由镜像侧按帧求得一跳）。
    let measure = |frame: FrameId,
                   node: &Node,
                   inherited_font: Option<&[crate::fdf::Value]>|
     -> [Option<f32>; 2] {
        // 文本源：运行期覆写在场即顶替编译期 `Node.text`；两者皆无或为空＝估测回退
        // （旧读数逐值不变；覆写空串＝`SetText("")` 无字形）。
        let text = runtime_text
            .and_then(|m| m.get(&frame))
            .map(|rt| rt.text.as_str())
            .or_else(|| node.text.as_ref().map(|t| t.value.as_str()))
            .filter(|t| !t.is_empty());
        match text {
            Some(text) => text_extent_of_text_xy(
                provider,
                node,
                inherited_font,
                text,
                ui_scale,
                y_scale,
                f32::INFINITY,
            ),
            None => crate::render::frameui::widgets::default_text_extent_ui(node, None),
        }
    };
    solver.text_measure = Some(&measure);
    let mut out = ScreenTextEmit::default();
    emit_frame(
        &mut solver,
        root,
        host,
        ui_scale,
        y_scale,
        provider,
        hover,
        pressed,
        disabled,
        &mut out,
    );
    out
}

/// 帧或其祖先==悬停目标（E-0275⑤ 域A 0x10 悬停位输入：命中目标=注册
/// 控件帧；TEXT 子帧经父链继承高亮——槽66 重建域A 位的帧树传播面）。
/// 本帧或其祖先∈禁用集（E-0275⑤ 域A ACTIVE 位清的输入面——CControl
/// 使能位经子链传播；禁用集=调用方按控件域求值，如 MM 屏 BN/Realm
/// 〔E-0166/E-0296〕）。
fn disabled_frame(arena: &FrameArena, id: FrameId, disabled: &[FrameId]) -> bool {
    let mut cur = Some(id);
    while let Some(c) = cur {
        if disabled.contains(&c) {
            return true;
        }
        cur = arena.body(c).parent;
    }
    false
}

fn frame_under_hover(arena: &FrameArena, id: FrameId, hover: Option<FrameId>) -> bool {
    let Some(target) = hover else { return false };
    let mut cur = Some(id);
    while let Some(c) = cur {
        if c == target {
            return true;
        }
        cur = arena.body(c).parent;
    }
    false
}

/// 布局镜像求值器（模块声明 1：`frameui::LayoutSolver` 槽语义的本地镜像，
/// 消费 [`SlotQuadEval`] 公共面；对拍锚=tests/font_atlas_e0224 真档 backdrop
/// 矩形逐值同值）。
struct TextLayoutMirror<'a> {
    arena: &'a FrameArena,
    tree: &'a FrameTree,
    node_of: std::collections::HashMap<&'a str, NodeId>,
    scale: UiScale,
    solved: std::collections::HashMap<FrameId, Option<LayoutRect>>,
    solving: Vec<FrameId>,
    /// 文本实测回调（E-0315① `CTextFrame::sub[6/7]` 真实字形度量——发射路径
    /// 经 provider 同一推进源测量；缺席=确定性估测回退）。入参＝帧句柄（查
    /// [`Self::runtime_text`] 覆写）＋节点＋父链字体一跳。
    text_measure:
        Option<&'a dyn Fn(FrameId, &Node, Option<&[crate::fdf::Value]>) -> [Option<f32>; 2]>,
    /// 运行期文本覆写表（`SetText` 回写面；出字与自适应测量同取）。
    runtime_text: Option<&'a RuntimeTextMap>,
}

impl<'a> TextLayoutMirror<'a> {
    fn new_xy(arena: &'a FrameArena, tree: &'a FrameTree, scale: UiScale) -> Self {
        let mut node_of = std::collections::HashMap::new();
        for node in tree.nodes() {
            if let Some(name) = node.name.as_deref() {
                node_of.insert(name, node.id);
            }
        }
        Self {
            arena,
            tree,
            node_of,
            scale,
            solved: std::collections::HashMap::new(),
            solving: Vec::new(),
            text_measure: None,
            runtime_text: None,
        }
    }

    fn node_of_frame(&self, frame: FrameId) -> Option<&'a Node> {
        let name = self.arena.body(frame).fdf_name.as_deref()?;
        self.node_of
            .get(name)
            .map(|&id| self.tree.node(id).expect("节点在树"))
    }

    /// 父链字体一跳（E-0275② 字号解析链 `FUN_6f0999d0`：自有 `+0x34>0` 直取，否则
    /// `+0x20` 父链）：帧自身无 `FrameFont`/`FontHeight` 声明时取外层
    /// `TEXTBUTTON`/`GLUETEXTBUTTON` 的 `FrameFont`（FDF `ButtonText` 子帧的声明关系）。
    fn inherited_frame_font(&self, frame: FrameId, node: &Node) -> Option<&'a [crate::fdf::Value]> {
        if emit::has_own_font(node) {
            return None;
        }
        let parent = self.arena.parent(frame)?;
        emit::button_frame_font(self.node_of_frame(parent)?)
    }

    /// 帧矩形（memo；环=哨兵失败——LayoutSolver 语义同形）。
    fn rect_of_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        if let Some(cached) = self.solved.get(&frame) {
            return *cached;
        }
        if self.solving.contains(&frame) {
            return None;
        }
        self.solving.push(frame);
        let solved = self.solve_frame(frame);
        self.solving.pop();
        self.solved.insert(frame, solved);
        solved
    }

    fn rect_of_name(&mut self, name: &str) -> Option<LayoutRect> {
        let frame = self.arena.find_child(name)?;
        self.rect_of_frame(frame)
    }

    /// 槽表装配（SetAllPoints 四角/SetPoint from 槽——`SlotQuadEval::solve`）。
    fn solve_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        let node = self.node_of_frame(frame)?;
        let inputs = &node.layout;
        // Button labels and inherited TEXT frames commonly carry only text/font
        // attributes.  Their rectangle is supplied by the owning control; the
        // instantiated frame tree keeps that parent relation even when the
        // expanded node has no local SetPoint/size entries.
        if !inputs.set_all_points
            && inputs.points.is_empty()
            && inputs.width.is_none()
            && inputs.height.is_none()
        {
            return self
                .arena
                .parent(frame)
                .and_then(|parent| self.rect_of_frame(parent));
        }
        let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
        if inputs.set_all_points {
            let parent = self.arena.parent(frame)?;
            let relative = self.rect_of_frame(parent)?;
            for slot in [0usize, 2, 6, 8] {
                slots[slot] = Some(AnchorBinding {
                    anchor: slot as u32,
                    offset: [0.0; 2],
                    relative: Some(relative),
                });
            }
        }
        for p in &inputs.points {
            let relative = self.rect_of_name(&p.name);
            let slot = p.anchor_from;
            if slot < ANCHOR_SLOT_COUNT {
                slots[slot] = Some(AnchorBinding {
                    anchor: p.anchor_to as u32,
                    offset: [p.x as f32, p.y as f32],
                    relative,
                });
            }
        }
        // E-0315 事实①（`CTextFrame::sub[6/7]` 自适应宽高）消费扩展：文本发射
        // 镜像与 frameui 主 walker（`LayoutSolver::solve_frame` 同契约）同源——
        // TEXT 族帧无显式 Width/Height 时以文本度量顶替。发射路径带 provider
        // （真实字形度量＝原版语义：FUN_6f17fb90/fcd0 同一字体度量面）；无
        // provider 面（`frame_rect_px` 对拍/估测承载）回退 `default_text_extent_ui`
        // 确定性估测。缺此分支时所有「单锚+无宽高」静态标签 rect=None 被跳过，
        // 并级联拖死锚在其上的 Value 帧（LAN/Options/Skirmish 标题标签零发射的
        // 根因——2026-12-03 局域网对版窗）。
        let (width_factor, height_factor) = if crate::render::frameui::widgets::is_text_frame(node)
        {
            let measured = match self.text_measure {
                Some(measure) => measure(frame, node, self.inherited_frame_font(frame, node)),
                None => crate::render::frameui::widgets::default_text_extent_ui(node, None),
            };
            (
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale.x,
                    inputs.width.map(|v| v as f32),
                    measured[0],
                )),
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale.y,
                    inputs.height.map(|v| v as f32),
                    measured[1],
                )),
            )
        } else {
            (
                inputs.width.map(|v| v as f32),
                inputs.height.map(|v| v as f32),
            )
        };
        let eval = SlotQuadEval {
            slots,
            width_factor,
            height_factor,
            scale: self.scale.x,
        };
        eval.solve_xy(self.scale.x, self.scale.y)
    }
}

/// 帧矩形像素镜像查取（镜像对拍面：本地镜像 vs `frameui::walk_screen` 装配序
/// ——tests/font_atlas_e0224 消费；`name`=FDF 帧名〔注册表纯查〕）。
pub fn frame_rect_px(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    name: &str,
) -> Option<[f32; 4]> {
    frame_rect_px_xy(arena, tree, root, host, UiScale::uniform(ui_scale), name)
}

/// 分轴定标版 [`frame_rect_px`]（`ui_scale = (W/0.8, H/0.6)`）。
pub fn frame_rect_px_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: UiScale,
    name: &str,
) -> Option<[f32; 4]> {
    let mut solver = TextLayoutMirror::new_xy(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host));
    let frame = arena.find_child(name)?;
    solver.rect_of_frame(frame).map(|r| layout_to_px(&r, &host))
}

/// 布局矩形 → 像素矩形（顶行在上；`frameui::layout_to_px` 同式——y=宿主高−c
/// 轴换算，模块声明 1 镜像面）。
fn layout_to_px(rect: &LayoutRect, host: &LayoutRect) -> [f32; 4] {
    [
        rect.c[1] - host.c[1],
        host.c[2] - rect.c[2],
        rect.c[3] - host.c[1],
        host.c[2] - rect.c[0],
    ]
}
