//! 文本字形域：GlyphProvider trait 族+E-0224 字形/UV/索引模板+markup 文本四边形发射（旧版 text_markup_quads 兼容保留）。
use super::*;

// ─────────────────────────
// GlyphProvider 占位接口（E-0217 形状锚；本体归栅格刀）
// ─────────────────────────

/// 字形缓存键（`FUN_6f0d76d0(size,char)`：`(size<<16)|char` u32 打包，
/// E-0217 事实③）。char 取低 16 位——**E-0236⑦ 收口**：原体即
/// `(size<<0x10)|(char&0xffff)` 显式掩码（引擎走查字节/DBCS 域 ≤0xFFFF），
/// 非「打包巧合」。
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

    /// 行格内基线位置（追加段，2026-12-04 选项对齐刀：原版字形在行格内的纵向落位
    /// 规则——行格顶起算、顶行在上像素系）。证据（全在库，零新取证）：
    /// - `FUN_6f0da870`（e0111rj/e217a raw）：每字形 quad 的 y 跨**整行格**
    ///   `[y, y+行高]`（顶边=`DAT_6fbbd394+fVar6+y`、底边=`DAT_6fbbd398+y`），
    ///   再把 GLYPHBITMAPDATA `+0x40`×`fVar22` 加到**四角 y**（E-0224 事实③记作
    ///   「加到四角 x＝右承载修正」＝轴误读，勘误候选）；
    /// - `FUN_6f0e2b10`（e150a/e128a raw）→ `FUN_6f0e2a50`（e150b raw）：以
    ///   `ascender(+0x1b4) − slot.bitmap_top(+0x68)` 求位图顶在格内的偏移 A、
    ///   溢出量 B（三支恒有 `A − B = ascender − bitmap_top`），位图行数钳
    ///   `min(rows, 格高)`；
    /// - `FUN_6f0e1200`（e0236a 汇编窗）：`+0x1b4 = round_half_away(ascender/
    ///   (|descender|+ascender) × 像素高)`。
    ///
    /// ⇒ 不变量：**基线 = 行格顶 + ascender × (行高/像素高)**（`fVar22`＝
    /// `FUN_6f0d0310 出值/+0x1b0` 缩放）。E-0224 事实①「首行基线=−行高」的 `y`
    /// 实为行格**底**沿。缺省实现＝`line_advance`（基线落在行格底——无 face 度量
    /// 的占位 provider 沿用旧形，不冒充原版；真 face 由
    /// [`crate::render::AtlasGlyphProvider`] 覆写）。
    fn cell_baseline(&self, _size: u16, line_advance: f32) -> f32 {
        line_advance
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
        // kern 对差值已由 markup_walk 内联施加（E-0234⑦ kern 感知刀——原
        // 行收集后处理形态退役）。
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
    /// `[dx, dy_top, dx+w, dy_top+h]`——度量源供给；位图顶=基线−bitmap_top
    /// 即已含原版 `+0x40×fVar22` 整格平移〔`FUN_6f0e2a50` 出参 B，加到四角
    /// **y**——2026-12-04 勘误：E-0224 事实③「加到四角 x＝右承载修正」为轴误读〕
    /// 与格内偏移 A 的合成；设备带角偏置 DAT_6fbbd388..398 未折入沿留）。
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

/// x 推进等价形（E-0224 事实③：`(间距项 + 对步进) × 缩放 + 非斜体截断折整`——
/// `fVar21 = ((int)((像素高+表项)×间距)×序数 + kern步进) × fVar22` 后非斜体
/// （引擎位 0x80 门）`(float)(int)` 截断；`fVar22=FUN_6f0d0310 出值/字体+0x1b0`，
/// 布局带内恒等→比值 1——缩放实际发生在字号入参带/测宽出参带，发射带纯
/// 设备像素，`scale` 缺省 1.0）。
///
/// - `pair_advance`=对步进（FUN_6f0d76d0 比例缓存/6f0d7870 等宽对表；本面
///   取 provider 单字 advance——kern 对差值已由 **E-0234⑦ 收口**：原版
///   缓存值=`ceil(度量)+FUN_6f0d8370(prev,cur)`〔调用站 0x6f0d7827 字节级
///   `ECX=param_1=前字, EDX=param_2=当前字`〕，重建侧拆分=本参数〔单字
///   advance〕+行收集点 [`crate::font::apply_row_kern_e0234`]〔对差值〕，
///   施加位=发射循环笔位序（计入当前字形）；**E-0217③ 缓存键
///   「(size<<16)|char」为操作数次序误读**——实为 `(前字<<16)|当前字`
///   勘误候选归 e0217 归属窗）；
/// - **表项勘误（2026-11-15 字体度量刀，raw+活档字节定谳）**：`DAT_6f9517c0`
///   表**不是 ±0.5 舍入表**——活档字节直读=`{…, 1.0, 1000.0, [−1]=0x42c80000,
///   [0]=0.0, [1]=2³², …}`，Ghidra 伪码 `[-(x>>31)]` 实为 `SHR EAX,0x1f`
///   逻辑移位索引 {0,1}（e0017 摘要 0x6f0e9f15 前置指令）——正域加项恒
///   **0.0**；故间距项=`(int)(像素高×间距)` 截断、非斜体终结=`(float)(int)`
///   截断。±0.5 半元舍入仅存在于 FUN_6f0d0310/0380 **无上下文缩放模式**
///   （体内字面量 `0.5×FUN_6f0d0430 符号`——与表无关；e0224a raw 三体），
///   E-0224 事实③「非斜体半元舍入」为误读该模式所致勘误。
/// - `half_round`（名字沿既有调用面）＝引擎位 0x80（斜体）门——glue 旗标链
///   不可达（E-0215④），FDF 驱动文本恒 `true`。
pub fn glyph_advance_e0224(
    pair_advance: f32,
    font_pixel_height: f32,
    char_spacing: f32,
    ordinal: u32,
    scale: f32,
    half_round: bool,
) -> f32 {
    let spacing_term = ((font_pixel_height * char_spacing) as i32) as f32 * ordinal as f32;
    let v = (spacing_term + pair_advance) * scale;
    if half_round {
        // 非斜体 finalize = (float)(int) 截断（da870 raw；见上表项勘误）。
        v as i32 as f32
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
        uv_corners: None,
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

/// 垂直对齐三态（追加段，2026-11-15 字体度量刀：E-0224 事实②
/// FontJustificationV 0x171 三名表——E-0100 事实⑤ `0x175→0/0x176→1/0x177→2`
/// （-1），名=E-0011 关键字表 JUSTIFYTOP/JUSTIFYMIDDLE/JUSTIFYBOTTOM；
/// 旗标合成 FUN_6f0a9620 `+0x21c(0/1/2→8/0x10/0x20)`；TEXTBLOCK 壳
/// FUN_6f17f6e0 解码 `&8→0/&0x20→2/否则 1`（**E-0217⑧-1 精化，2026-12-10
/// FONT-EV**：`&0x10`＝编译器无操作位——`mov eax,edi; cmovne edi,eax` 自赋
/// @0x6f17f7dc，非独立「→1」分支；带 0x10 与不带同归 1＝不可达态兜底；
/// 消费站三式见 [`crate::font::textblock::align_anchor_e0217`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupVAlign {
    /// 0=JUSTIFYTOP。
    Top = 0,
    /// 1=JUSTIFYMIDDLE。
    Middle = 1,
    /// 2=JUSTIFYBOTTOM。
    Bottom = 2,
}

/// 对齐锚（追加段，2026-11-15 字体度量刀：E-0224 事实① **FUN_6f0db0c0 体**
/// 〔在库 e0224a raw，档内「+0x74/+0x78 对齐后归一锚未逐体」注记的锚计算
/// 即此体〕的重建侧等价形）。水平锚按 `ctx+0x68`（JustH）：`2→ctx+0x3c+
/// ctx+0x20`（右=左沿+宽）、`1→ctx+0x3c×0.5+ctx+0x20`（中）、否则 `ctx+0x20`
/// （左）；垂直块原点锚按 `ctx+0x64`（JustV）：`0→ctx+0x40+ctx+0x24`（顶沿）、
/// `1→(ctx+0x40−总高)×0.5+ctx+0x24+总高`（块心=矩形心）、`2→ctx+0x24+总高`
/// （块底贴矩形底）。配合 FUN_6f0d7e30 发射空间（首行基线=−行高、逐行
/// −行进，块基线跨度=[−总高,−行高]），换算到顶行在上的像素系
/// （`rect_px=[l,t,r,b]`）：
/// - Top：首行格底 `t+行进`（与既有顶对齐工程承载 origin=帧顶+行高往返同值）；
/// - Middle：`t+(H−总高)/2+行进`；
/// - Bottom：`t+H−总高+行进`（末行格底=底沿）。
///
/// **返回的 y＝首行格底沿（发射空间原点），不是基线**（2026-12-04 选项对齐刀
/// 勘误：E-0224 事实①「首行基线=−行高」的 `y` 经 `FUN_6f0da870` quad 跨
/// `[y, y+行高]`＋`FUN_6f0e2a50` 落位规则定谳为行格底；真基线=行格顶+
/// [`GlyphProvider::cell_baseline`]，由 `emit_markup_rows_e0224` 折入——旧称
/// `first_baseline` 的锚公式三支逐值不变）。
///
/// 总高=行数×行进（db0c0 `(行−1)×ctx+0x6c+行×ctx+0x1c`，行距槽66 恒 0）；
/// `+0x74/+0x78` 设备带归一消费面（FUN_6f0e2da0 带）仍未逐体——重建侧在
/// 像素系直接消费锚公式，不冒充归一消费形。
pub fn text_anchor_e0224(
    align: crate::font::MarkupAlign,
    valign: MarkupVAlign,
    rect_px: [f32; 4],
    line_advance: f32,
    line_count: usize,
) -> [f32; 2] {
    let [l, t, r, b] = rect_px;
    let anchor_x = match align {
        crate::font::MarkupAlign::Left => l,
        crate::font::MarkupAlign::Center => l + (r - l) * 0.5,
        crate::font::MarkupAlign::Right => r,
    };
    let total = line_count as f32 * line_advance;
    let first_baseline = t + match valign {
        MarkupVAlign::Top => line_advance,
        MarkupVAlign::Middle => (b - t - total) * 0.5 + line_advance,
        MarkupVAlign::Bottom => (b - t) - total + line_advance,
    };
    [anchor_x, first_baseline]
}

/// 整段文字原点位移对（E-0339 事实①②③／契约 C1，2026-12-11 用户报障定因窗）。
///
/// FDF `FontJustificationOffset x y`（token 0x172 → 定义侧 def+0x1e0/+0x1e4、掩码 8
/// → APPLY `FUN_6f092fd0` `&8` 支 → `FUN_6f0a9fe0(帧, x, y)` 写 rt+0x208＝x／
/// rt+0x20c＝y）＝**整段文字原点位移对**：槽66 `FUN_6f0aa2d0` 建文字块时
/// `origin.x＝[rt+0x208]×[帧+0x114 尺度]＋帧左沿`、`origin.y＝[rt+0x20c]×尺度＋
/// 帧底沿`（站 0x6f0aa3c2..0x6f0aa417）。同名取末次声明；缺省 (0,0)；值域＝
/// FDF UI 域 y-up 相对单位。**引擎语义与属性名一致**——E-0275 事实⑥／E-0224 ②
/// 勘误二「名效倒挂」自 E-0339 起作废（阴影拷贝位移对＝`FontShadowOffset`）。
pub fn justification_offset_e0339(node: &Node) -> [f32; 2] {
    let num = |v: Option<&crate::fdf::Value>| -> Option<f32> {
        match v {
            Some(crate::fdf::Value::Num(s)) => s.parse::<f32>().ok(),
            _ => None,
        }
    };
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == "FontJustificationOffset")
        .and_then(|p| Some([num(p.values.first())?, num(p.values.get(1))?]))
        .unwrap_or([0.0, 0.0])
}

/// 位移后的对齐锚矩形（像素系 `[l,t,r,b]`，顶行在上；E-0339 契约 C1 重建侧）：整体
/// 平移 `[+x·sx, −y·sy, +x·sx, −y·sy]`（FDF y-up → 屏幕 y-down 翻号）；宽高不变
/// ——位移只进文字块原点，不进帧矩形与折行预算（自适应宽高体 `FUN_6f0a9b80`／
/// `FUN_6f0a9770` 零位移读站，E-0339 B6）。帧尺度恒 1.0（产品不建模，E-0339 未决 2）。
pub fn justification_anchor_rect_e0339(
    frame_rect_px: [f32; 4],
    just_offset: [f32; 2],
    ui_scale: crate::fdf::layout::UiScale,
) -> [f32; 4] {
    let dx = just_offset[0] * ui_scale.x;
    let dy = just_offset[1] * ui_scale.y;
    [
        frame_rect_px[0] + dx,
        frame_rect_px[1] - dy,
        frame_rect_px[2] + dx,
        frame_rect_px[3] - dy,
    ]
}

/// 字号像素链（追加段，2026-11-15 字体度量刀：E-0224 事实② CGxFont 度量
/// 初始化 FUN_6f0e1200 体的重建侧等价形；2026-11-16 E-0236 消费刀迁至
/// [`crate::font::metrics::pixel_height_e0236`]——本函数保留为渲染侧入口名，
/// 行为逐值不变）：请求高 → `max(请求, 2.0/全局 Y 缩放)`（+0x1c0；raw 形
/// `2.0/(DAT_6fbbd358+舍入表项)` 的表活档字节直读=`{0.0, 2³²}`、正域加 0.0
/// ——即干净的 2.0/缩放，Ghidra 伪码 `-(x>>31)` 实为 SHR 逻辑移位索引 {0,1}）
/// → round（库内既读 `+0xa4=round(+0x1c0)` 形）→ `min(…, 32)`（+0xa4 钳 ≤0x20，
/// `+0x1b0←+0xa4`）。`request_px` 为已折算像素的请求高（FDF 相对值→像素的装载期
/// 写方=E-0224 未决 b，调用方以 ×ui_scale 工程承载）。`.max(1.0)` 为 u16 承载护栏
/// （原版链经注册表缩放钳 ≤1.0 时下限 ≥2）。
pub fn font_pixel_height_e0224(request_px: f32, y_scale: f32) -> u16 {
    crate::font::metrics::pixel_height_e0236(request_px, y_scale)
}

/// 走查收集（sized/anchored 共用私有体：E-0224 事实③ 推进细化——行内序数
/// 感知间距项+半元舍入、行发射序数归零；事实④ 断行原版形=markup_walk 本体）。
pub(crate) fn walk_markup_rows_e0224(
    text: &str,
    font_size: u16,
    font_flags: u32,
    max_width: f32,
    base_color: [f32; 4],
    char_spacing: f32,
    provider: &dyn GlyphProvider,
) -> Vec<(Vec<crate::font::MarkupRowChar>, f32)> {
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
            // kern 对差值已由 markup_walk 内联施加（E-0234⑦ kern 感知刀）。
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
    rows
}

/// 行发射（sized/anchored 共用私有体：行格底=`origin[1]+i×line_advance`、
/// 基线=行格顶+[`GlyphProvider::cell_baseline`]（原版行格内落位规则，见该
/// 方法注记）；行 x=`origin[0]+start_x+笔位`；槽优先/`glyph_quad` 简单面回退）。
fn emit_markup_rows_e0224(
    rows: &[(Vec<crate::font::MarkupRowChar>, f32)],
    align: crate::font::MarkupAlign,
    origin: [f32; 2],
    line_advance: f32,
    font_size: u16,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let mut out = Vec::new();
    for (row_index, (chars, width)) in rows.iter().enumerate() {
        let start_x = align.start_x(*width);
        // 行格底（db0c0 块原点锚＋d7e30 首行 y=−行高、逐行 −行进）→ 行格顶 → 基线。
        let cell_top = origin[1] + row_index as f32 * line_advance - line_advance;
        let row_y = cell_top + provider.cell_baseline(font_size, line_advance);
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
    let rows = walk_markup_rows_e0224(
        text,
        font_size,
        font_flags,
        max_width,
        base_color,
        char_spacing,
        provider,
    );
    emit_markup_rows_e0224(&rows, align, origin, line_advance, font_size, provider)
}

/// 文本帧 markup 感知 quad 发射·对齐锚接线（追加段，2026-11-15 字体度量刀）：
/// [`text_markup_quads_e0224_sized`] 的 origin 显式入参面由 E-0224 事实①
/// FUN_6f0db0c0 对齐锚闭合——`frame_rect_px`（像素矩形 `[l,t,r,b]`，顶行在上）
/// + JustH/JustV 经 [`text_anchor_e0224`] 解出锚（水平=左沿/中点/右沿、
/// 垂直=Top/Middle/Bottom 三支首行格底）后发射。原 origin 面（顶对齐+调用方
/// 自算 x 锚）保留为覆写——既有测试/冒烟面不破。
pub fn text_markup_quads_e0224_anchored(
    text: &str,
    font_size: u16,
    font_flags: u32,
    align: crate::font::MarkupAlign,
    valign: MarkupVAlign,
    max_width: f32,
    base_color: [f32; 4],
    frame_rect_px: [f32; 4],
    frame_height: f32,
    y_scale: f32,
    char_spacing: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let line_advance = crate::font::markup_line_height(frame_height, y_scale);
    let rows = walk_markup_rows_e0224(
        text,
        font_size,
        font_flags,
        max_width,
        base_color,
        char_spacing,
        provider,
    );
    // 垂直锚需先知行数（db0c0 总高）——先走查后锚定，两段共用一次解析。
    let origin = text_anchor_e0224(align, valign, frame_rect_px, line_advance, rows.len());
    emit_markup_rows_e0224(&rows, align, origin, line_advance, font_size, provider)
}

/// 左下角 FPS 文本。位置按客户区定标，字形保持纵轴像素高。
pub fn fps_overlay_quads(
    text: &str,
    size: [f32; 2],
    font_height_ui: f32,
    provider: &dyn GlyphProvider,
) -> Vec<DrawQuad> {
    let [width, height] = size;
    let scale = crate::fdf::layout::UiScale::from_size(width, height);
    let left = 0.0082 * scale.x;
    let px_h = font_pixel_height_e0224(font_height_ui * scale.y, 1.0);
    text_markup_quads_e0224_anchored(
        text,
        px_h,
        0,
        crate::font::MarkupAlign::Left,
        MarkupVAlign::Bottom,
        width - left,
        [1.0; 4],
        [left, 0.0, width, height],
        f32::from(px_h),
        1.0,
        0.0,
        provider,
    )
}

// ─────────────────────────
// 阴影发射面（追加段，2026-11-15 E-0234 消费刀：事实① FUN_6f0dc380 提交端
// + E-0224② 字段域/槽66 折入面——见各条证据注记）
// ─────────────────────────

/// 影偏相对值→像素位移（E-0234① 消费链：FDF `FontShadowOffset` 两 float〔
/// 相对单位〕→CTextFrame rt+0x210/+0x214〔E-0339 事实①② 勘正：token 0x174→
/// def+0x1d8/+0x1dc→APPLY `&0x90`→`FUN_6f0a9390`；旧注「rt+0x208/+0x20c」系
/// E-0275 ⑥「名效倒挂」错案〕→影 setter 链→TEXTBLOCK ctx+0x34/
/// +0x38→`FUN_6f0d6650` dst 拷贝 `+(int)FUN_6f0d0380(x)/+(int)FUN_6f0d0310(y)`
/// ——0310/0380 **无上下文模式**=`值×DAT_6fbbd354/358 后 FUN_6f0d0430(x)=
/// 符号×0.5 半元舍入取整`（E-0224① 双模原语；DAT_6fbbd354/358=设备/相对
/// 比率）。重建侧：`Δpx = trunc(offset × ui_scale + sign×0.5)`（x/y 同一
/// 尺度=布局选型 6 单 ui_scale 沿留——原版 x/y 比率分轴 800/600，语料
/// 0.001/−0.001 两读法同值）。**y 轴语义**：FDF 值在 y-up 布局系（语料
/// −0.001=y 向下），返回 **y-up 位移**——消费方转屏幕 y-down 时取反。
pub fn shadow_offset_e0234(offset: [f32; 2], ui_scale: f32) -> [f32; 2] {
    shadow_offset_e0234_xy(offset, crate::fdf::layout::UiScale::uniform(ui_scale))
}

/// 分轴影偏换算（E-0234①：`FUN_6f0d0380` 用 X 分轴 `DAT_6fbbd354`、`FUN_6f0d0310` 用
/// Y 分轴 `DAT_6fbbd358`；返回 y-up 像素位移）。
pub fn shadow_offset_e0234_xy(offset: [f32; 2], scale: crate::fdf::layout::UiScale) -> [f32; 2] {
    let conv = |v: f32, s: f32| -> f32 {
        let scaled = v * s;
        let half = if scaled < 0.0 { -0.5 } else { 0.5 };
        (scaled + half) as i32 as f32
    };
    [conv(offset[0], scale.x), conv(offset[1], scale.y)]
}

/// 阴影 quad 交织发射（E-0234① FUN_6f0dc380 提交序：**逐条目影先主后**——
/// `entry+0x1c≠0` 门下 `6f0e35b0(…, 色=&CONCAT13(ctx+0x2f 基 alpha 字节,
/// ctx+0x30 影 RGB), …, entry+0x40)` 先发、主 pass 后发；**影色=单色全条目
/// 共享**（`|c` 逐顶点色不进影拷贝——主 pass 独有）。
///
/// - `delta`＝屏幕系位移（y-down；调用方经 [`shadow_offset_e0234`] 换算并
///   翻 y）。
/// - 影 quad=主 quad 的 dst 平移副本（UV/纹理/`frame_alpha` 保真；z 同主）。
pub fn shadow_quads_e0234(
    main: &[DrawQuad],
    delta: [f32; 2],
    shadow_color: [f32; 4],
) -> Vec<DrawQuad> {
    let mut out = Vec::with_capacity(main.len() * 2);
    for q in main {
        let mut s = *q;
        s.dst[0] += delta[0];
        s.dst[1] += delta[1];
        s.dst[2] += delta[0];
        s.dst[3] += delta[1];
        s.color = shadow_color;
        out.push(s);
        out.push(*q);
    }
    out
}
