//! 屏上发射面（E-0333 消费注记三 (e) 屏上发射边界清单三件；HUD-W5 纯消费
//! 写码窗，2026-12-07；零 REA job、零 War3.exe 启动/attach、零运行期探针、
//! 零新 E-ID——纯消费）。
//!
//! 三件（入口清单＝e0333.md 消费注记三「屏上发射边界（(e) 登记）」原文）：
//! - **①String 帧矩形→CSimpleRender 绘制→字形 quad**：语料锚
//!   [`build_contract::FDF_ANCHORS`]＋写站缓冲
//!   [`crate::game_hud::simple_render::SimpleRender::text`] 既有承载上接线
//!   ——四 String 帧（主面）＋FPS/mem 两渲染（同族同法：锚/高/色＝建帧契约
//!   Q2 钉值 [`build_contract`]，写站同 `FUN_6f0c1020` 承载）；
//! - **②盖＝可点区域接入命中测试**（`CoverGeometry`+`CoverBind`）：矩形谓词
//!   `glue::mousehit::rect_contains`（E-0244⑤ `FUN_6f0bd460` 闭区间——菜单
//!   线单源）＋进入/离开经 [`hover`] H9 面派发（码 5/6→处理器四门）；
//! - **③tooltip 帧按 [`tooltip_frame::TipFrame::final_layout`] 出 quad**：
//!   背景/行/图标按 final_layout 可见集与钉定锚链定位（V1/V2/V4 重锚向量）。
//!
//! 证据单源与不猜面（逐条在档）：
//! - 锚点九宫算术＝[`crate::fdf::layout::anchor_x`]/[`anchor_y`]（E-0140①/
//!   E-0222③ 转录原语）公式级的 y-down 像素系换算 [`anchor_point_px`]——
//!   套件以引擎原语 c 系往返对拍（`battle_hud_e0333e`）；
//! - 字形发射＝`render::frameui::text` 既有面（E-0111/E-0217/E-0224/E-0234
//!   菜单线转录单源）——本面只接线，`GlyphProvider`＝显式输入；
//!   CSimpleRender 侧发射链逐句同一性＝(e) 入口清单登记面（沿留）；
//! - **成本渲染 ctor 锚链已转录**（E-0333 增补（HUD-EV5）§E static §2E 六站
//!   全量）——成本渲染[k] 矩形按内化链推出（[`tooltip_frame::COST_ANCHOR_X`]
//!   ＝(slot3, rel=icon[k], id5) 锚；宽 0＝ctor costs[].width=0 承载、高＝
//!   [`tooltip_frame::RenderCell::height`] 显式输入字段），R140「成本渲染矩形
//!   ＝显式输入」结构化缺口就此闭合（HUD-W6 消费）；
//! - 纹理解析＝显式输入 [`TipQuadEnv::texture_of`]（名字→调用方纹理表
//!   下标）；ToolTipBorder 背景＝描述体实例面（[`tooltip_frame::TooltipBg`]
//!   终值形）＋E-0223④ 九宫通用形发射（中块＝四角内缩矩形＋8 边片
//!   EdgeFile 条带，直发轨位门序 BR→TR→BL→TL→B→T→R→L；帧树走查序＝
//!   E-0216/E-0223 域沿留）；ResourceBar.fdf 的 Texture 语句
//!   （GoldIcon 等 CSimpleTexture 族）非 String/CSimpleRender 族＝不在 (e)①
//!   清单（沿留）；
//! - 刻度＝显式输入（`ui_scale` 单尺度＝frameui 选型 6 沿留、E-0005 缺省
//!   800；`y_scale`＝`DAT_6fbbd358` 写方未接线）；无 Width 声明帧的折行宽
//!   未证＝`max_width` 无穷承载（语料四帧：三 INHERITS 无 Width、Upkeep
//!   0.07578125）；
//! - 无 Width 帧仅 JUSTIFYRIGHT 承载（语料如此）；Center 需 Width（Upkeep
//!   已钉）。绘制序＝ctor 链序承载——槽9 走查绘制序（E-0216）对 TipFrame/
//!   资源条面未消费（登记）。
//!
//! quad 语义：文本 quad `color`＝顶点色（E-0111 染色域）；纹理 quad
//! `color`＝调制域（E-0223②，默认白）；`z`＝None（帧树 z 未证沿留）；
//! `frame_alpha`=1.0（face+0x60 值未跟踪面）。发射产物＝quad/op 记录
//! （SPLAT-W2 FrameOutcome 站清单同族观察面）——GPU 呈现接线归渲染线
//! 消费窗。

use crate::font::MarkupAlign;
use crate::game_hud::resources::build_contract;
use crate::game_hud::resources::hover;
use crate::game_hud::resources::tooltip_frame::{self, TipFrame};
use crate::glue::mousehit::{rect_contains, HitRect};
use crate::render::frameui::border::{backdrop_border_pieces, BorderPiece};
use crate::render::frameui::{
    font_pixel_height_e0224, text_markup_quads_e0224_anchored, DrawQuad, GlyphProvider,
    MarkupVAlign,
};

/// 背景直发轨边片段序（E-0223④ 位门序：背景→BR→TR→BL→TL→B→T→R→L——
/// 背景中块由调用方先发，本表＝其后八边片）。
const BACKDROP_DRAW_PIECES: [BorderPiece; 8] = [
    BorderPiece::BottomRight,
    BorderPiece::TopRight,
    BorderPiece::BottomLeft,
    BorderPiece::TopLeft,
    BorderPiece::Bottom,
    BorderPiece::Top,
    BorderPiece::Right,
    BorderPiece::Left,
];

// ─────────────────────────
// 锚点九宫像素算术（E-0140①/E-0222③ 公式级换算）
// ─────────────────────────

/// 帧锚（own 点＝自身九宫位、rel 点＝相对帧九宫位、(x, y)＝相对偏移）。
/// FDF `Anchor <点>, x, y` 单点形＝own=rel=<点>；C++ 建帧体
/// `FUN_6f0bd8a0(slot, rel, id, x, y, inv)` 形＝own=slot、rel=id。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameAnchor {
    /// 自身九宫位（0..8）。
    pub own: u32,
    /// 相对帧九宫位（0..8）。
    pub rel: u32,
    /// x 偏移（相对值）。
    pub x: f32,
    /// y 偏移（相对值；y-up 语义）。
    pub y: f32,
}

/// 九宫点→像素点（y-down）。`anchor_x`（E-0140① 槽1）：列取 `id%3`
/// （0/3/6 左列→offset+c1、1/4/7 中列→中点+offset、2/5/8 右列→offset+c3）；
/// `anchor_y`（槽2）：行取 `id/3`（0/1/2 首行→offset+c2 顶、3/4/5 中行→
/// 中点+offset、6/7/8 末行→offset+c0 底）——c 系 y-up，像素系取负折返
/// （`render::frameui` 布局→像素换算同向）。基线实现（gate=Some(false)
/// 无 −c1/−c0 平移）。
pub fn anchor_point_px(id: u32, off_x: f32, off_y: f32, rect_px: [f32; 4]) -> [f32; 2] {
    let [x0, y0, x1, y1] = rect_px;
    let x = match id % 3 {
        0 => x0 + off_x,
        1 => (x0 + x1) * 0.5 + off_x,
        _ => x1 + off_x,
    };
    let y = match id / 3 {
        0 => y0 - off_y,
        1 => (y0 + y1) * 0.5 - off_y,
        _ => y1 - off_y,
    };
    [x, y]
}

/// 帧矩形自自身锚点（own 点位置 + 宽高像素）。
pub fn rect_from_point(id: u32, p: [f32; 2], w: f32, h: f32) -> [f32; 4] {
    let x0 = match id % 3 {
        0 => p[0],
        1 => p[0] - w * 0.5,
        _ => p[0] - w,
    };
    let y0 = match id / 3 {
        0 => p[1],
        1 => p[1] - h * 0.5,
        _ => p[1] - h,
    };
    [x0, y0, x0 + w, y0 + h]
}

/// ARGB 打包色 → `[r,g,b,a]` 0..1（字节序 A,R,G,B——写站色字节拆写同源）。
pub fn argb_to_rgba(argb: u32) -> [f32; 4] {
    [
        ((argb >> 16) & 0xff) as f32 / 255.0,
        ((argb >> 8) & 0xff) as f32 / 255.0,
        (argb & 0xff) as f32 / 255.0,
        ((argb >> 24) & 0xff) as f32 / 255.0,
    ]
}

// ─────────────────────────
// ① String/FPS·mem 帧字形 quad（CSimpleRender 绘制接线）
// ─────────────────────────

/// 单帧发射输入（String 帧/FPS·mem 通用）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameText<'a> {
    /// 帧锚。
    pub anchor: FrameAnchor,
    /// 帧宽（相对值；None＝语料未声明 Width——矩形宽以 0 承载＝仅
    /// JUSTIFYRIGHT 有效、折行宽＝无穷，见模块头注记）。
    pub width: Option<f32>,
    /// 帧高（相对值）。
    pub height: f32,
    /// 水平对齐（语料 FontJustificationH；无 Width 帧仅 Right 承载）。
    pub align: MarkupAlign,
    /// 垂直对齐（语料无 FontJustificationV ⇒ Top＝构造清零面 0）。
    pub valign: MarkupVAlign,
    /// 文本（写站缓冲有效串；None/空＝零 quad）。
    pub text: Option<&'a str>,
    /// ARGB 色（写站色面——基色，markup `|c` 逐字覆写 RGB）。
    pub argb: u32,
    /// 字体相对字号（语料 Font "MasterFont",0.01）。
    pub font: f32,
}

/// 资源条四 String 帧矩形（语料锚 [`build_contract::FDF_ANCHORS`]，TOPRIGHT
/// 单点形 ↔ 资源条宿主矩形；Upkeep 帧宽＝[`build_contract::FDF_UPKEEP_WIDTH`]、
/// 余三帧无 Width 声明）。返回 px 矩形 `[x0,y0,x1,y1]`（顶行在上）。
pub fn string_frame_rects(host_px: [f32; 4], ui_scale: f32) -> [[f32; 4]; 4] {
    string_frame_rects_xy(host_px, ui_scale, ui_scale)
}

/// E-0235: offsets and sizes use the corresponding viewport axis.
pub fn string_frame_rects_xy(host_px: [f32; 4], sx: f32, sy: f32) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for (i, &(slot, x, y)) in build_contract::FDF_ANCHORS.iter().enumerate() {
        let width = (slot == build_contract::FDF_JUSTIFY_CENTER_SLOT)
            .then_some(build_contract::FDF_UPKEEP_WIDTH);
        let point = anchor_point_px(2, x * sx, y * sy, host_px);
        out[i] = rect_from_point(2, point, width.unwrap_or_default() * sx,
            build_contract::TEMPLATE_HEIGHT * sy);
    }
    out
}

/// 单帧矩形（锚→锚点→矩形；宽缺省＝0 承载——仅锚点边有效）。
pub fn frame_rect(
    anchor: &FrameAnchor,
    width: Option<f32>,
    height: f32,
    host_px: [f32; 4],
    ui_scale: f32,
) -> [f32; 4] {
    let w = width.map(|w| w * ui_scale).unwrap_or(0.0);
    let h = height * ui_scale;
    let p = anchor_point_px(
        anchor.rel,
        anchor.x * ui_scale,
        anchor.y * ui_scale,
        host_px,
    );
    rect_from_point(anchor.own, p, w, h)
}

/// 单帧字形 quad（(e)① 接线体）：帧矩形→对齐锚→`text_markup_quads_e0224_`
/// `anchored` 字形 quad 序。font_flags=0（markup `|c` 解析无条件、样式位
/// FDF 驱动文本恒无斜体面——E-0215④ 半元舍入恒开同源承载）。
pub fn frame_text_quads(
    frame: &FrameText,
    host_px: [f32; 4],
    ui_scale: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let Some(text) = frame.text.filter(|t| !t.is_empty()) else {
        return Vec::new();
    };
    let rect = frame_rect(&frame.anchor, frame.width, frame.height, host_px, ui_scale);
    let font_px = font_pixel_height_e0224(frame.font * ui_scale, y_scale);
    let max_width = frame.width.map(|w| w * ui_scale).unwrap_or(f32::INFINITY);
    text_markup_quads_e0224_anchored(
        text,
        font_px,
        0,
        frame.align,
        frame.valign,
        max_width,
        argb_to_rgba(frame.argb),
        rect,
        frame.height * ui_scale,
        y_scale,
        0.0,
        provider,
    )
}

/// 资源条四 String 帧字形 quad（(e)① 主面）：文本/色＝调用方供给（H4 读数
/// 站域）；对齐＝语料（Upkeep JUSTIFYCENTER、余 JUSTIFYRIGHT）；垂直＝Top。
pub fn resource_bar_text_quads(
    texts: &[Option<&str>; 4],
    colours: &[u32; 4],
    host_px: [f32; 4],
    ui_scale: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    resource_text_at(texts, colours, &string_frame_rects(host_px, ui_scale), ui_scale, ui_scale, y_scale, provider)
}

/// Draw into the exact same rectangles as the hover covers. The last scale
/// is the font rasterizer scale, independent of the layout axis pair.
pub fn resource_text_at(
    texts: &[Option<&str>;4], colours: &[u32;4], rects: &[[f32;4];4],
    ui_scale: f32, height_scale: f32, y_scale: f32, provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let mut out = Vec::new();
    for i in 0..4usize {
        let slot = build_contract::FDF_ANCHORS[i].0;
        let align = if slot == build_contract::FDF_JUSTIFY_CENTER_SLOT {
            MarkupAlign::Center
        } else {
            MarkupAlign::Right
        };
        let frame = FrameText {
            anchor: FrameAnchor {
                own: 2,
                rel: 2,
                x: build_contract::FDF_ANCHORS[i].1,
                y: build_contract::FDF_ANCHORS[i].2,
            },
            width: (slot == build_contract::FDF_JUSTIFY_CENTER_SLOT)
                .then_some(build_contract::FDF_UPKEEP_WIDTH),
            height: build_contract::TEMPLATE_HEIGHT,
            align,
            valign: MarkupVAlign::Top,
            text: texts[i],
            argb: colours[i],
            font: build_contract::TEMPLATE_SCALE,
        };
        out.extend(frame_text_quads_at(
            &frame, rects[i], ui_scale, height_scale, y_scale, provider,
        ));
    }
    out
}

/// FPS/mem 两渲染字形 quad（(e)① 同族）：锚 slot0↔bar id2（x=−0.417/−0.36125、
/// y=−0.0625——建帧契约 Q2 钉值）、高 0.015625、色 0xc0ffff40；对齐缺省
/// 左/顶（无 justification 钉值）。文本＝站域格式化产物（`" FPS: %-4.1f"`
/// 等——调用方供给）。
pub fn fps_mem_text_quads(
    fps: Option<&str>,
    mem: Option<&str>,
    host_px: [f32; 4],
    ui_scale: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let mut out = Vec::new();
    for (mem_flag, text) in [(false, fps), (true, mem)] {
        let Some(text) = text.filter(|t| !t.is_empty()) else {
            continue;
        };
        let frame = FrameText {
            anchor: FrameAnchor {
                own: 0,
                rel: 2,
                x: if mem_flag {
                    build_contract::MEM_ANCHOR_X
                } else {
                    build_contract::FPS_ANCHOR_X
                },
                y: build_contract::FPS_MEM_ANCHOR_Y,
            },
            width: None,
            height: build_contract::FPS_MEM_HEIGHT,
            align: MarkupAlign::Left,
            valign: MarkupVAlign::Top,
            text: Some(text),
            argb: build_contract::FPS_MEM_COLOUR,
            font: build_contract::TEMPLATE_SCALE,
        };
        out.extend(frame_text_quads(
            &frame, host_px, ui_scale, y_scale, provider,
        ));
    }
    out
}

/// 矩形就位形 [`frame_text_quads`]（[`resource_bar_text_quads`] 内部共用——
/// 矩形已按语料锚解出）。
fn frame_text_quads_at(
    frame: &FrameText,
    rect: [f32; 4],
    ui_scale: f32,
    height_scale: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let Some(text) = frame.text.filter(|t| !t.is_empty()) else {
        return Vec::new();
    };
    let font_px = font_pixel_height_e0224(frame.font * height_scale, y_scale);
    let max_width = frame.width.map(|w| w * ui_scale).unwrap_or(f32::INFINITY);
    text_markup_quads_e0224_anchored(
        text,
        font_px,
        0,
        frame.align,
        frame.valign,
        max_width,
        argb_to_rgba(frame.argb),
        rect,
        frame.height * height_scale,
        y_scale,
        0.0,
        provider,
    )
}

// ─────────────────────────
// ② 盖＝可点区域命中测试（CoverGeometry+CoverBind 接线）
// ─────────────────────────

/// 四盖矩形（`CoverGeometry` 接线）：盖锚＝own slot2 ↔ 文本帧 i 点 id2、偏移
/// (0,0)（[`build_contract::COVER_ANCHOR`]）；尺寸＝宽 0.071875·s × 高
/// 0.01875·s（[`build_contract::COVER_WIDTH`]/[`COVER_HEIGHT`] 位型值）。
pub fn cover_rects(text_rects: &[[f32; 4]; 4], ui_scale: f32) -> [HitRect; 4] {
    cover_rects_xy(text_rects, ui_scale, ui_scale)
}

pub fn cover_rects_xy(text_rects: &[[f32;4];4], sx: f32, sy: f32) -> [HitRect;4] {
    let w = build_contract::COVER_WIDTH * sx;
    let h = build_contract::COVER_HEIGHT * sy;
    let mut out = [HitRect {
        x0: 0.0,
        x1: 0.0,
        y0: 0.0,
        y1: 0.0,
    }; 4];
    for i in 0..4usize {
        let tr = anchor_point_px(2, 0.0, 0.0, text_rects[i]);
        let r = rect_from_point(2, tr, w, h);
        out[i] = HitRect {
            x0: r[0],
            y0: r[1],
            x1: r[2],
            y1: r[3],
        };
    }
    out
}

/// 盖命中状态（资源条悬停域的工程位承载——引擎 `[bar+0x158]/[+0x15c]` 由
/// 构建体尾段 HoverArm/离开臂写，此处=发射面的当前命中序号）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CoverHover {
    /// 当前命中盖序（None＝界外）。
    pub hovered: Option<usize>,
}

/// 盖命中步进（(e)② 接线体）：矩形谓词 [`rect_contains`]（E-0244⑤ 闭区间）
/// 定命中盖；命中变化 ⇒ 先离旧盖（码 6）后进新盖（码 5）——移出先于移入的
/// 事件序（**有意口径：边界点归属＝槽序首中承载、离开/进入次序未单证**
/// ——登记 e0333.md 消费注记五）。派发经 [`hover::enter`]/[`hover::leave`]
/// （H9 面：CGameUI `+0x1ac` 门＋处理器四门）。
pub fn cover_hit_step(
    mouse: [f32; 2],
    rects: &[HitRect; 4],
    covers: &[hover::ResourceCover; 4],
    state: &mut CoverHover,
    env: &mut hover::HoverEnv,
    ops: &mut Vec<hover::HoverOp>,
) {
    let hit = rects
        .iter()
        .position(|r| rect_contains(r, mouse[0], mouse[1]));
    if hit == state.hovered {
        return;
    }
    if let Some(old) = state.hovered {
        hover::leave(&covers[old], env, ops);
    }
    if let Some(new) = hit {
        hover::enter(&covers[new], env, ops);
    }
    state.hovered = hit;
}

/// 四盖绑定态（`CoverBind` 接线：`FUN_6f3b4720(盖, 5, 6, 处理器)`——进入码 5/
/// 离开码 6/处理器＝`[bar+0x160]` 槽值）。
pub fn cover_bindings(handler: u32) -> [hover::ResourceCover; 4] {
    std::array::from_fn(|_| {
        let mut c = hover::ResourceCover::default();
        hover::bind_cover(
            &mut c,
            build_contract::COVER_BIND_ARGS.0,
            build_contract::COVER_BIND_ARGS.1,
            handler,
        );
        c
    })
}

// ─────────────────────────
// ③ tooltip 帧按 final_layout 出 quad
// ─────────────────────────

/// tooltip 发射环境（显式输入域；成本渲染矩形＝E6 六站内化后不再显式输入
/// ——R140 接口退役，HUD-W6 消费）。
pub struct TipQuadEnv<'a> {
    /// CGameUI+0x428 锚相对帧像素矩形（惰取锚 slot8↔id8 的 rel——显式输入）。
    pub host_428_px: [f32; 4],
    /// UI 单尺度（像素/相对值）。
    pub ui_scale: f32,
    /// 全局 Y 缩放（`DAT_6fbbd358` 写方未接线＝显式输入）。
    pub y_scale: f32,
    /// 字形供给（E-0217/E-0224 接口——显式输入）。
    pub provider: &'a dyn GlyphProvider,
    /// 纹理解析（皮肤名→调用方纹理表下标；None＝缺席记录不出 quad）。
    pub texture_of: &'a dyn Fn(&str) -> Option<u32>,
}

/// tooltip 发射产物（quad 序＋纹理解析记录＋结构化缺口）。
#[derive(Debug, Clone, PartialEq)]
pub struct TipEmission {
    /// quad 序（ctor 链序承载：背景→渲染1→显对（图标/成本）→渲染2→渲染3；
    /// 槽9 走查绘制序未消费＝登记）。
    pub quads: Vec<DrawQuad>,
    /// 已解析纹理（(下标, 皮肤名)——序＝首见序）。
    pub texture_names: Vec<(u32, String)>,
    /// 解析缺席的皮肤名（quad 抑制）。
    pub missing_textures: Vec<String>,
    /// 结构化缺口（沿留登记面）。
    pub gaps: Vec<&'static str>,
}

/// tooltip 帧字形/纹理 quad（(e)③ 接线体）。前置＝调用方已跑
/// `replay_build`/`row_set`（final_layout 在 row_set 尾调内执行）——本面读
/// `TipFrame` 终态（width/height＝布局产物、cost_flags＝显对旗、缓冲文本）。
///
/// 位置链（全钉定面＝E-0333 增补（HUD-EV5）§E 六站全量）：tip 矩形＝惰取
/// 锚 own8↔+0x428 点 8（y=0.1625）＋final_layout 宽高；渲染1＝ctor 锚 own0↔
/// tip 点 0（x=0.005、y=−0.005）；渲染2＝final_layout 重锚（rel=图标0
/// （shown≠0）否则渲染1、id6、y=−0.005）；渲染3＝重锚（name_flag≠0→渲染2、
/// 否则 shown≠0→图标0、否则渲染1）；图标0＝ctor 锚 own0↔渲染1 点 6
/// （y=−0.004〔K11 真值 0xbb83126f〕）＋边长 0.009375²；图标 i>0＝ctor 锚
/// own3↔成本渲染[i−1] 点 5（x=0.00625）；成本渲染[k]＝ctor 锚 own3↔
/// 图标[k] 点 5（x=0.003125）＋宽 0（ctor costs[].width=0）＋格高字段；
/// 子对象＝ctor 锚 own6↔tip 点 6（x=0.007、y=0.0056875，ctor 面承载——
/// 子对象无 (e) 清单 quad 出口）。
pub fn tip_quads(tip: &TipFrame, env: &TipQuadEnv) -> TipEmission {
    let s = env.ui_scale;
    let mut out = TipEmission {
        quads: Vec::new(),
        texture_names: Vec::new(),
        missing_textures: Vec::new(),
        gaps: Vec::new(),
    };
    // tip 矩形：BR＝+0x428 点 8 + (0, 0.1625)（惰取锚）；矩形自 own 点 8
    // ＋final_layout 宽高（相对值→像素）。
    let br = anchor_point_px(8, 0.0, tooltip_frame::LAZY_ANCHOR_Y * s, env.host_428_px);
    let tip_rect = rect_from_point(8, br, tip.width * s, tip.height * s);
    // 背景（0x34B 描述体实例面终值形＋E-0223④ 九宫通用形）：中块＝四角
    // 内缩矩形（ToolTipBackground 纹理）＋8 边片（EdgeFile 8 等分条，
    // ToolTipBorder 纹理），序＝直发轨位门序（背景先、边片
    // BR→TR→BL→TL→B→T→R→L——E-0223④ 在档；帧树走查序＝E-0216/E-0223 域
    // 沿留，ctor 链序承载）。发射门＝实例数据面（构造帧恒在场；synthetic
    // 无描述体帧＝无背景 quad 如实）。
    if let Some(bg) = tip.bg.as_ref() {
        let size_px = bg.scale * s;
        let ins = [
            bg.corner_insets[0] * s,
            bg.corner_insets[1] * s,
            bg.corner_insets[2] * s,
            bg.corner_insets[3] * s,
        ];
        let bg_rect = [
            tip_rect[0] + ins[0],
            tip_rect[1] + ins[1],
            tip_rect[2] - ins[2],
            tip_rect[3] - ins[3],
        ];
        push_texture_quad(
            &mut out,
            env,
            &bg.background_name,
            bg_rect,
            [1.0; 4],
            None,
            None,
        );
        let pieces = backdrop_border_pieces(tip_rect, size_px, true, false);
        for piece in BACKDROP_DRAW_PIECES {
            let q = pieces
                .iter()
                .find(|p| p.piece == piece)
                .expect("九宫片元表全八片在场");
            push_texture_quad(
                &mut out,
                env,
                &bg.border_name,
                q.dst,
                [1.0; 4],
                Some(q.uv),
                q.uv_corners,
            );
        }
    }
    // 渲染1（ctor 锚 own0↔tip 点 0、x=0.005、y=−0.005；宽未钉＝折行宽无穷）。
    let r1_tl = anchor_point_px(
        0,
        tooltip_frame::RENDER1_ANCHOR_X * s,
        tooltip_frame::LINE_ANCHOR_Y * s,
        tip_rect,
    );
    let r1_rect = [
        r1_tl[0],
        r1_tl[1],
        r1_tl[0],
        r1_tl[1] + tip.render1.height * s,
    ];
    out.gaps.push("render1_wrap_width_unpinned");
    emit_render(&mut out, env, &tip.render1, r1_rect, None);
    // 显对游标（final_layout 同式：cost_flags[i]≠0 ⇒ 图标[cursor]+成本[cursor]）。
    let mut shown_pairs: Vec<(usize, usize)> = Vec::new();
    let mut cursor = 0usize;
    for i in 0..4usize {
        if tip.cost_flags[i] == 0 {
            continue;
        }
        shown_pairs.push((cursor, i));
        cursor += 1;
    }
    let shown = cursor;
    // 图标0（ctor 锚 own0↔渲染1 点 6、y=−0.004＝0xbb83126f〔K11 真值〕；
    // 边长 0.009375²）。
    let mut icon_rects: [Option<[f32; 4]>; 4] = [None; 4];
    if shown != 0 {
        let tl = anchor_point_px(6, 0.0, tooltip_frame::ICON0_ANCHOR_Y * s, r1_rect);
        let side = tooltip_frame::ICON_SIZE * s;
        let rect = [tl[0], tl[1], tl[0] + side, tl[1] + side];
        icon_rects[0] = Some(rect);
        push_texture_quad(
            &mut out,
            env,
            tooltip_frame::ICON_NAMES[0],
            rect,
            argb_to_rgba(tooltip_frame::COLOUR_BLACK),
            None,
            None,
        );
    }
    // 成本/图标对（E6 六站内化——成本渲染矩形按 ctor 锚链推出：own3↔
    // icon[k] 点 5、x=0.003125、宽 0＝ctor costs[].width=0、高＝格高字段；
    // icon i>0＝ctor 锚 own3↔成本[i−1] 点 5、x=0.00625；成本色 0xfffed312、
    // 对齐未钉＝左承载）。
    for &(c, _i) in &shown_pairs {
        let icon_rect = icon_rects[c].expect("shown 对 ⇒ 图标[c] 已锚");
        let tl = anchor_point_px(5, tooltip_frame::COST_ANCHOR_X * s, 0.0, icon_rect);
        let cost_rect = rect_from_point(3, tl, 0.0, tip.costs[c].height * s);
        emit_render(
            &mut out,
            env,
            &tip.costs[c],
            cost_rect,
            Some(tooltip_frame::COLOUR_GOLD),
        );
        out.gaps.push("cost_justify_unpinned_left_carried");
        if c + 1 < shown {
            let p = anchor_point_px(5, tooltip_frame::ICON_STEP_X * s, 0.0, cost_rect);
            let side = tooltip_frame::ICON_SIZE * s;
            let rect = rect_from_point(3, p, side, side);
            icon_rects[c + 1] = Some(rect);
            push_texture_quad(
                &mut out,
                env,
                tooltip_frame::ICON_NAMES[c + 1],
                rect,
                argb_to_rgba(tooltip_frame::COLOUR_BLACK),
                None,
                None,
            );
        }
    }
    // 渲染2（final_layout 重锚：rel=图标0（shown≠0）否则渲染1；id6、y=−0.005；
    // 宽 0.21 ctor 三连）。
    let rel2_rect = if shown != 0 {
        icon_rects[0].expect("shown≠0 ⇒ 图标0 在场")
    } else {
        r1_rect
    };
    let r2_tl = anchor_point_px(6, 0.0, tooltip_frame::LINE_ANCHOR_Y * s, rel2_rect);
    let r2_rect = [
        r2_tl[0],
        r2_tl[1],
        r2_tl[0] + tooltip_frame::CTOR_WIDTH * s,
        r2_tl[1] + tip.render2.height * s,
    ];
    emit_render(&mut out, env, &tip.render2, r2_rect, None);
    // 渲染3（重锚：name_flag≠0→渲染2、否则 shown≠0→图标0、否则渲染1）。
    let rel3_rect = if tip.name_flag != 0 {
        r2_rect
    } else if shown != 0 {
        icon_rects[0].expect("shown≠0 ⇒ 图标0 在场")
    } else {
        r1_rect
    };
    let r3_tl = anchor_point_px(6, 0.0, tooltip_frame::LINE_ANCHOR_Y * s, rel3_rect);
    let r3_rect = [
        r3_tl[0],
        r3_tl[1],
        r3_tl[0] + tooltip_frame::CTOR_WIDTH * s,
        r3_tl[1] + tip.render3.height * s,
    ];
    emit_render(&mut out, env, &tip.render3, r3_rect, None);
    out
}

/// 渲染格文本 quad（渲染矩形＋格色/覆写色→anchored 发射；格宽未声明＝
/// 折行宽无穷）。
fn emit_render(
    out: &mut TipEmission,
    env: &TipQuadEnv,
    cell: &tooltip_frame::RenderCell,
    rect: [f32; 4],
    colour_override: Option<u32>,
) {
    let Some(text) = cell.text().map(|b| String::from_utf8_lossy(b).into_owned()) else {
        return;
    };
    if text.is_empty() {
        return;
    }
    let argb = match colour_override {
        Some(c) => c,
        None => {
            let [a, r, g, b] = cell.render.colour;
            (u32::from(a) << 24) | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
        }
    };
    let font_px =
        font_pixel_height_e0224(build_contract::TEMPLATE_SCALE * env.ui_scale, env.y_scale);
    let max_width = if rect[2] > rect[0] {
        rect[2] - rect[0]
    } else {
        f32::INFINITY
    };
    let quads = text_markup_quads_e0224_anchored(
        &text,
        font_px,
        0,
        MarkupAlign::Left,
        MarkupVAlign::Top,
        max_width,
        argb_to_rgba(argb),
        rect,
        cell.height * env.ui_scale,
        env.y_scale,
        0.0,
        env.provider,
    );
    out.quads.extend(quads);
}

/// 纹理 quad（解析命中→quad＋首见名记录；缺席→missing 记录＋抑制）。
/// `uv`/`uv_corners`＝调用方给定（九宫边片 EdgeFile 条带/旋转角；缺省
/// None＝全矩形常态面）。
fn push_texture_quad(
    out: &mut TipEmission,
    env: &TipQuadEnv,
    name: &str,
    rect: [f32; 4],
    color: [f32; 4],
    uv: Option<[f32; 4]>,
    uv_corners: Option<[[f32; 2]; 4]>,
) {
    let Some(idx) = (env.texture_of)(name) else {
        out.missing_textures.push(name.to_string());
        return;
    };
    if !out
        .texture_names
        .iter()
        .any(|(i, n)| *i == idx && n == name)
    {
        out.texture_names.push((idx, name.to_string()));
    }
    out.quads.push(DrawQuad {
        dst: rect,
        uv: uv.unwrap_or([0.0, 0.0, 1.0, 1.0]),
        uv_corners,
        texture: idx,
        color,
        frame_alpha: 1.0,
        z: None,
    });
}
