//! 文本字形域：GlyphProvider trait 族+E-0224 字形/UV/索引模板+markup 文本四边形发射（旧版 text_markup_quads 兼容保留）。
use super::*;

// ─────────────────────────
// GlyphProvider 占位接口（E-0217 形状锚；本体归栅格刀）
// ─────────────────────────

/// 字形缓存键（`FUN_6f0d76d0(size,char)`：`(size<<16)|char` u32 打包，
/// E-0217 事实③）。char 取低 16 位（原体 u32 键的 char 半字）。
pub fn glyph_cache_key(size: u16, ch: char) -> u32 {
    ((size as u32) << 16) | ((ch as u32) & 0xffff)
}

/// 文本栅格接口（E-0217：度量=advance float；发射=矩形基址 + glyph quad 序）。
/// 本刀只定形状；实现归栅格刀（TR-FONT）。帧树 TEXT 帧的字段域→字体参数
/// 映射未证（E-0111 字段面），本刀的帧树遍历不调用本接口。
pub trait GlyphProvider {
    /// 字形 advance（缓存命中 `node[7]` float 形，E-0217 ③）。
    fn advance(&self, size: u16, ch: char) -> Option<f32>;
    /// 一段文本 → glyph quad 序（`FUN_6f0da870(char*, len, &rect 基址, &x,
    /// &旗标)` 发射体形状，E-0217 ②；`base_rect` 为矩形基址）。
    fn glyph_quads(&self, text: &str, size: u16, base_rect: [f32; 4]) -> Vec<DrawQuad>;
    /// 单字形 quad 装配（追加段，2026-11-13 线二消费刀：E-0217 发射体形状的
    /// markup 面——`rect_origin`=[目的基址 x, 行基线 y]，已含文本原点+对齐
    /// 偏移+行内笔位；`color`=E-0111 已证顶点染色。UV/纹理装配在 provider
    /// 侧——E-0217 未决①（FUN_6f0da870 中段 quad UV/颜色装配）沿留，故
    /// 默认无实现返 `None`=无字形）。
    ///
    /// **色语义两分注记（不改旧结论）**：[`DrawQuad.color`] 纹理面注释
    /// （原「恒 `[1;4]`＝无调制」）已由 E-0223② 收口为调制形（默认白+宿主
    /// alpha×自 alpha 链，E-0216 未决① 就此闭合）；本方法产出的文本字形
    /// quad 的 color 是**顶点色**＝E-0111 已证 `|cRRGGBB` 染色语义（alpha
    /// 位按档内定案恒 1.0 无重放）——两类 color 并存于同一字段，消费方按
    /// quad 来源区分。
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        _rect_origin: [f32; 2],
        _color: [f32; 4],
    ) -> Option<DrawQuad> {
        None
    }

    /// 单字形发射槽供给（追加段，2026-11-13 线E-1 消费刀：E-0224 事实③
    /// FUN_6f0da870 中段发射面——provider 侧供 GLYPHBITMAPDATA 四域 UV+
    /// 纹理下标+字形几何，装配走 [`glyph_quad_from_slot_e0224`]）。
    /// 真图集/atlas 上传归后续刀（bin 单写者=线D）；默认 `None`=无槽
    /// （发射方回退 [`GlyphProvider::glyph_quad`] 简单面）。
    fn glyph_emit_slot(&self, _size: u16, _ch: char) -> Option<GlyphEmitSlot> {
        None
    }
}

/// 空实现（栅格刀归位前占位：advance 缺席、零 glyph）。
#[derive(Debug, Clone, Copy, Default)]
pub struct NoGlyphs;

impl GlyphProvider for NoGlyphs {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        None
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    // glyph_quad：默认 None（追加段默认实现，无字形无 quad）。
}

// ─────────────────────────
// 文本帧 markup 感知 quad 发射（追加段，2026-11-13 P1 前端实装班续班·线二
// 消费刀）：E-0111 渲染链 slot9→11→66→GxuFontUtil 尾段产品化
// ─────────────────────────

/// 文本帧 markup 感知 quad 发射（CTextFrame 槽66 渲染体 `FUN_6f0aa2d0` →
/// `FUN_6f17f6e0` → `FUN_6f0d7e30` 逐行执行器 → `FUN_6f0da870` 发射体的重建侧；
/// E-0111 增补段事实①渲染链 + E-0217 事实②执行器形，2026-11-13 线二消费刀；
/// 断行/色链注记 2026-11-13 线E-1 消费刀刷新——见下）。
///
/// - 解析与行规则（五返码/行首吞除/行基色重启不跨行/染色非吞字/**断行=
///   E-0224 事实④ 原版形**〔词首站回退+站后空白吞除+硬断优先+预算含首超
///   字符+断行行尾随空白裁，`markup_walk` 升级面〕/NOWRAP 单行即止）=单次
///   转录 [`crate::font::markup_walk`]（无门）；本函数只注入度量源
///   （provider advance）并把行发射成 quad 序。
/// - per-glyph 顶点色进 [`DrawQuad.color`]——**文本字形顶点色=已证
///   `|cRRGGBB` 染色语义**（E-0111 解析面 alpha 恒 ff；**发射面 alpha 恒基色
///   ctx+0x2f**=E-0224 事实③ 精化，两层并立）；与文件头 `DrawQuad.color`
///   注释「恒 `[1;4]`＝无调制」所指的**纹理面调制**（CSimpleTexture，E-0216
///   未决①）是两类语义，旧结论不改写，消费方按 quad 来源区分。
/// - 行 y 排布：第 i 行基线 y = `origin[1] + i × line_advance`。
///   `line_advance` **保留为显式入参覆写**——E-0224 事实①〔问③〕闭合行高/
///   行进（行进=行距 0+行高=max(帧高链值,2.0/Y缩放)），等价形缺省接线见
///   [`text_markup_quads_e0224`]（原「未取证不猜测值」沿留口径收口）。
/// - fontraster 门外的默认档路径经 [`GlyphProvider`] trait（+`NoGlyphs` 零
///   字形）保持可编译零新依赖；栅格门内真 advance 布局见
///   `font::raster::GlyphCache::layout_markup`（真字形 quad UV=四域对写装配
///   面 [`glyph_uv_e0224`]/[`GlyphEmitSlot`]，真图集归线D/后续刀）。
pub fn text_markup_quads(
    text: &str,
    font_size: u16,
    font_flags: u32,
    align: crate::font::MarkupAlign,
    max_width: f32,
    base_color: [f32; 4],
    origin: [f32; 2],
    line_advance: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let mut rows: Vec<(Vec<crate::font::MarkupRowChar>, f32)> = Vec::new();
    {
        let mut advance_of = |ch: char| provider.advance(font_size, ch).unwrap_or(0.0);
        let mut on_row = |row: &crate::font::MarkupRow| {
            rows.push((row.chars.clone(), row.width));
        };
        crate::font::markup_walk(
            text,
            font_flags,
            base_color,
            max_width,
            &mut advance_of,
            &mut on_row,
        );
    }
    let mut out = Vec::new();
    for (row_index, (chars, width)) in rows.iter().enumerate() {
        let start_x = align.start_x(*width);
        let row_y = origin[1] + row_index as f32 * line_advance;
        for rc in chars {
            let rect_origin = [origin[0] + start_x + rc.x, row_y];
            if let Some(quad) = provider.glyph_quad(font_size, rc.ch, rect_origin, rc.color) {
                out.push(quad);
            }
        }
    }
    out
}

// ─────────────────────────
// Backdrop 纹理面（追加段，2026-11-13 主菜单视觉闭合班·线E-2 消费刀）：
// E-0223②③④⑤——颜色调制链/BackgroundSize 边厚/九宫发射/平铺倍数/flags

// E-0224 事实③（+事实② 间距入参） 字形发射装配面（追加段，2026-11-13 主菜单视觉闭合班·线E-1
// 消费刀，纯消费零新取证）：FUN_6f0da870 中段定谳产品化——UV 四域两两对写
// 四角/顶点色基色链/x 推进等价形/每 quad 6 索引模板/text_markup_quads 的
// E-0224 事实① 行进缺省接线。发射面 API 就绪后线D/后续刀一行接通（menu_preview
// 「不发射字形 quad」现状不在本刀改——bin 单写者=线D）。
// ─────────────────────────

/// 单字形发射槽（E-0224 事实③：provider 供给面——GLYPHBITMAPDATA 四域 UV+纹理
/// 下标+字形几何；atlas 真身/纹理上传归后续刀）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphEmitSlot {
    /// atlas 子矩形四分量，**原生域序 `[{+0x48},{+0x4c},{+0x50},{+0x54}]`**
    /// （GLYPHBITMAPDATA 节点四值；对写映射见 [`glyph_uv_e0224`]）。
    pub uv_domains: [f32; 4],
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// 目的矩形（相对行基线原点的偏置+尺寸，顶行在上像素空间
    /// `[dx, dy_top, dx+w, dy_top+h]`——度量源供给；含右承载 `+0x40×fVar22`
    /// 修正面〔E-0224 事实③ GLYPHBITMAPDATA+0x40 项〕与角偏置由 provider 折入）。
    pub dst: [f32; 4],
}

/// UV 四域两两对写四角（E-0224 事实③：FUN_6f0da870 UV 装配段逐槽位——四域值
/// `+0x4c/+0x54` 成对写 u 槽（角{0,3}/角{1,2}）、`+0x50/+0x48` 成对写 v 槽
/// （角{0,1}/角{2,3}），无逐角独立 UV）→ [`DrawQuad::uv`] 四分量
/// （`[角{0,3}u, 角{0,1}v, 角{1,2}u, 角{2,3}v]`＝FramePipeline 角序兼容形）。
pub fn glyph_uv_e0224(domains: [f32; 4]) -> [f32; 4] {
    // domains = [+0x48, +0x4c, +0x50, +0x54]
    [domains[1], domains[2], domains[3], domains[0]]
}

/// x 推进等价形（E-0224 事实③：`(间距项 + 对步进) × 缩放 + 半元舍入`——
/// `fVar21 = ((int)((像素高+舍入项)×间距)×序数 + kern步进) × fVar22` 后非斜体
/// （引擎位 0x80 门）`FUN_6f0d0430(±1.0)×0.5` 半元舍入；`fVar22=
/// FUN_6f0d0310 出值/字体+0x1b0`，布局带内恒等→比值 1——缩放实际发生在
/// 字号入参带/测宽出参带，发射带纯设备像素，`scale` 缺省 1.0）。
///
/// - `pair_advance`=对步进（FUN_6f0d76d0 比例缓存/6f0d7870 等宽对表；本面
///   取 provider 单字 advance——kern 对差值=E-0224 未决 f 沿留）；
/// - 间距项舍入表 `DAT_6f9517c0[-(x>>31)]`＝round-half-away 标准形（x≥0
///   恒 +0.5）；
/// - `half_round`＝引擎位 0x80（斜体）门——glue 旗标链不可达（E-0215④），
///   FDF 驱动文本恒 `true`。
pub fn glyph_advance_e0224(
    pair_advance: f32,
    font_pixel_height: f32,
    char_spacing: f32,
    ordinal: u32,
    scale: f32,
    half_round: bool,
) -> f32 {
    let spacing_term = (((font_pixel_height + 0.5) * char_spacing) as i32) as f32 * ordinal as f32;
    let v = (spacing_term + pair_advance) * scale;
    if half_round {
        // FUN_6f0d0430(符号)×0.5 半元舍入：±0.5 + 取整（round-half-away）。
        let sign = if v < 0.0 { -0.5 } else { 0.5 };
        (v + sign) as i32 as f32
    } else {
        v
    }
}

/// 每 quad 6 索引模板（E-0224 事实③：FUN_6f0d9180 索引化尾——`DAT_6fb665b4/b8/bc`
/// 三 dword 高低半字模板 + `i×4` 顶点基步进）。三 dword 常量值未 dump（档只
/// 登记形）——重建侧取 `0,1,2/0,2,3` 两三角角序（FramePipeline 同一角序，
/// 覆盖同四角）；常量值补证沿留。
pub const GLYPH_QUAD_INDEX_TEMPLATE_E0224: [u16; 6] = [0, 1, 2, 0, 2, 3];

/// 按 E-0224 事实③ 模板为第 `quad` 个四边形产 6 索引（基=`quad×4`——
/// FUN_6f0d9180 `sVar2=(short)(i×4)`）。
pub fn glyph_quad_indices_e0224(quad: u32) -> [u16; 6] {
    let base = (quad * 4) as u16;
    GLYPH_QUAD_INDEX_TEMPLATE_E0224.map(|t| t + base)
}

/// 单字形 quad 装配（E-0224 事实③：槽+行内笔位+顶点色 → [`DrawQuad`]——UV=四域
/// 对写、dst=槽偏置随 `[pen_x, 基线 y]` 平移、色=`markup_walk` 基色链产物
/// 〔`|c` RGB+基色 alpha/FIXEDCOLOR 恒基色〕）。
pub fn glyph_quad_from_slot_e0224(
    slot: &GlyphEmitSlot,
    pen: [f32; 2],
    color: [f32; 4],
) -> DrawQuad {
    DrawQuad {
        dst: [
            slot.dst[0] + pen[0],
            slot.dst[1] + pen[1],
            slot.dst[2] + pen[0],
            slot.dst[3] + pen[1],
        ],
        uv: glyph_uv_e0224(slot.uv_domains),
        texture: slot.texture,
        color,
        frame_alpha: 1.0,
        z: None,
    }
}

/// 文本帧 markup 感知 quad 发射·E-0224 等价形缺省接线（追加段，线E-1 消费
/// 刀）：[`text_markup_quads`] 的行进显式入参面由 E-0224 事实① 闭合——
/// `line_advance = 行距(槽66 恒 0) + 行高 = max(帧高链值, 2.0/全局 Y 缩放)`
/// （[`crate::font::markup_line_height`]）；显式入参保留为覆写（原函数不动，
/// 既有测试不破）。
///
/// - 推进细化（E-0224 事实③）：行内序数感知间距项+半元舍入——`advance_of` 包装
///   [`glyph_advance_e0224`]（间距缺省 0=CTextFrame+0x218 槽66 恒 0；半元舍入
///   恒开=斜体 0x80 源侧不可达）；`ordinal` 经行重启计数器（共享 Cell，行发
///   射时归零）。
/// - 发射：provider 实现 [`GlyphProvider::glyph_emit_slot`] 时走
///   [`glyph_quad_from_slot_e0224`] 装配（E-0224 事实③ UV 对写面）；否则回退
///   [`GlyphProvider::glyph_quad`] 简单面（线二既有）。
/// - 断行=[`crate::font::markup_walk`] E-0224 事实④ 升级面（词首站回退+站后空白
///   吞除+硬断优先+预算含首超字符+断行行尾随空白裁）。
pub fn text_markup_quads_e0224(
    text: &str,
    font_size: u16,
    font_flags: u32,
    align: crate::font::MarkupAlign,
    max_width: f32,
    base_color: [f32; 4],
    origin: [f32; 2],
    frame_height: f32,
    y_scale: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    text_markup_quads_e0224_sized(
        text,
        font_size,
        font_flags,
        align,
        max_width,
        base_color,
        origin,
        frame_height,
        y_scale,
        0.0,
        provider,
    )
}

/// 同 [`text_markup_quads_e0224`]，字符间距显式覆写（E-0224 事实② 运行侧
/// CTextFrame+0x218 字符间距 float——FDF FontCharSpacing 0x17c 路径；
/// 槽66 路径恒 0）。`font_pixel_height` 取 `font_size`（间距项分母
/// CGxFont+0xa4 像素高的重建侧供给）。
pub fn text_markup_quads_e0224_sized(
    text: &str,
    font_size: u16,
    font_flags: u32,
    align: crate::font::MarkupAlign,
    max_width: f32,
    base_color: [f32; 4],
    origin: [f32; 2],
    frame_height: f32,
    y_scale: f32,
    char_spacing: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let line_advance = crate::font::markup_line_height(frame_height, y_scale);
    // 行内序数计数器（E-0224 事实③ 间距项×序数；行发射归零）。
    let ordinal = std::cell::Cell::new(0u32);
    let mut rows: Vec<(Vec<crate::font::MarkupRowChar>, f32)> = Vec::new();
    {
        let mut advance_of = |ch: char| -> f32 {
            let o = ordinal.get();
            ordinal.set(o + 1);
            let base = provider.advance(font_size, ch).unwrap_or(0.0);
            glyph_advance_e0224(base, font_size as f32, char_spacing, o, 1.0, true)
        };
        let mut on_row = |row: &crate::font::MarkupRow| {
            rows.push((row.chars.clone(), row.width));
            ordinal.set(0); // 行重启：序数归零（d7e30 行循环形）。
        };
        crate::font::markup_walk(
            text,
            font_flags,
            base_color,
            max_width,
            &mut advance_of,
            &mut on_row,
        );
    }
    let mut out = Vec::new();
    for (row_index, (chars, width)) in rows.iter().enumerate() {
        let start_x = align.start_x(*width);
        let row_y = origin[1] + row_index as f32 * line_advance;
        for rc in chars {
            let pen = [origin[0] + start_x + rc.x, row_y];
            let quad = match provider.glyph_emit_slot(font_size, rc.ch) {
                Some(slot) => glyph_quad_from_slot_e0224(&slot, pen, rc.color),
                None => match provider.glyph_quad(font_size, rc.ch, pen, rc.color) {
                    Some(q) => q,
                    None => continue,
                },
            };
            out.push(quad);
        }
    }
    out
}
