//! S2 帧树呈现（E-0216 槽9 绘制序 → DrawList → 多 quad 批离屏/在窗呈现）。
//!
//! 证据链（本刀全部只读消费，零新取证）：
//! - **E-0216 事实①**（槽9 `FUN_6f099210` 完整体）：守卫 this+0xb0 `&3`/`&0x20`
//!   → 槽46（vt+0xb8）边界矩形 → 槽47（vt+0xbc）内衬/裁剪 → 翻转门
//!   `flags&4 ∧ flags&8`（设备带收 `1.0−v / 1.0−u` 形）→ 绘制三元组
//!   （`flags&3==0` 时槽11/槽12/槽13；槽12 基体空体）→ 子链遍历
//!   （this+0x1c 头、node+8 兄弟、node+0xc 子对象 → 递归子对象槽9）→
//!   裁剪还原。**绘制序=子链序**（本层 DrawList 序即 painter 序）。
//! - **E-0216 事实③**：槽11 基体 `FUN_6f0a2300`：背景 `this+0x140≠0` →
//!   `FUN_6f18f030` 背景子件遍历（CSimpleTexture 族派发）；边框门
//!   （+0x158>0 ∨ +0x14c>0）→ 边框发射族。
//! - **E-0216 事实④**：合成编排 `FUN_6f175550` 层背景 quad z=500.0f
//!   （`FUN_6f0d30f0`）＝z 序锚（本层常量 [`LAYER_BACKDROP_Z`]；帧树
//!   quad 的 z 未证＝未决①，DrawQuad.z 承载 `Option`）。
//! - **E-0216 事实⑧**：翻转门 `&4∧&8` 时 UV=1.0−u / 1.0−v 翻转形；
//!   层背景常态 UV=(0,1.0)。
//! - **E-0140/E-0143/E-0222**（`fdf::layout` 已落码）：[`SlotQuadEval`] 六求值器
//!   规范引擎＝本层布局输入（from 槽表/六求值器精确算术/哨兵语义全在该层，本层
//!   只消费；E-0222③ SetPoint 施加语义=槽按 **from** 写入、锚对象 id=**to**、
//!   y 零翻转；E-0222 前 QuadEval 近似形按其类型级证伪标注退役出本层，
//!   fdf::layout 内存留供 layout_e0143 对照测试）。
//! - **E-0135**：纹理上传/quad 光栅化件（`upload_rgba8_mips`/最近邻/
//!   WARP 确定性面），本层 FramePipeline 与 S1 BlitPipeline 同族扩展。
//! - **E-0083/E-0069**：`BackdropBackground`（attr 0x121，STR，t7
//!   `FUN_6f0837d0` 串族 setter）＝BACKDROP 帧背景纹理属性字面。
//! - **E-0223 事实②③④⑤**（2026-11-13 线E-2 消费刀，纹理面追加段）：
//!   ②颜色调制链（CSimpleTexture 槽9 `FUN_6f0bf8f0`：宿主+0x88 alpha 字节 ×
//!   自+0x68 alpha 字节 / 0xFF → 色 quad +0x69..+0x6C；合成非全不透明白 →
//!   +0x70=本地色指针，否则 NULL=默认白；Backdrop 直发轨恒 0xFFFFFFFF）；
//!   ③`BackdropBackgroundSize`＝边框片元 Width/Height（边厚）+背景平铺 UV
//!   基准（非背景 UV 子矩形；运行期 `FUN_6f0a4cd0` 背景平铺倍数=帧宽/尺寸
//!   ×帧高/尺寸、边条长轴跨度=宽/尺寸−2 钳 0）；④边框九宫双轨（直发轨
//!   `FUN_6f0a4cd0` 位门序：背景→BR→TR→BL→TL→B→T→R→L，EdgeFile 模式=
//!   贴图 8 等分条带表+选择子、分文件模式=象限/半条；边片几何=0.95×尺寸
//!   沿长轴内缩）；⑤UI 纹理 flags 生产端（`FUN_6f0c11e0`：`0x11 | 平铺位
//!   0xC`→[`crate::render::texture::ui_texture_flags`]，寻址承载
//!   CLAMP_TO_EDGE/REPEAT 同形）。
//! - **E-0217 事实③**：字形缓存键=`(size<<16)|char` u32 打包、advance
//!   float、矩形基址发射——[`GlyphProvider`] 接口形状锚（本体归栅格刀，
//!   本刀只定接口+[`NoGlyphs`] 空实现）。
//!
//! **工程选型（原版未证处，不冒充原版行为，均登记 e0216.md 消费注记）**：
//! 1. 守卫极性：`&3/&0x20` 任一位置位 → 跳过该帧整棵子树（构造零值=绘制，
//!    与 cframe 构造清零面一致；位极性未在档）。
//! 2. 槽47 内衬/裁剪：以矩形相交实现（帧边界∩当前裁剪），未证细节沿留。
//! 3. c0..c3 → 像素轴：c1=左/c3=右、c2=上/c0=下（E-0143 推导符号
//!    c3=c1+w、c2=c0+h ⇒ Y 向上），像素换算 `py = 宿主高 − c`（渲染轴
//!    命名未证＝E-0140 未决⑥沿留）。
//! 4. SetAllPoints → 四角槽写（对父帧矩形、零偏移，入槽 0/2/6/8＝四边模板组
//!    交点，求值侧「四角显式锚全查中」；施加侧写方未证＝E-0140 未决⑤沿留）。
//!    SetPoint 按 E-0222③ 语义入 **from** 槽（锚对象 id=to、偏移原样写入零
//!    变换、同槽后写者胜=bd8a0 旧锚注销释放覆写）；SetAllPoints 角先写、
//!    后随 SetPoint 声明覆写同槽。
//! 5. 名字→属性/布局解析：FDF 名字面映射（名字作用域解析未证＝E-0116
//!    未决沿留）；同名取最后声明（对合 `FrameArena::register_child_name`
//!    同名覆盖语义）。
//! 6. 单一 ui_scale：SetPoint 偏移与宽高因子同乘一个尺度（原版尺度写方
//!    未证；X/Y 分轴 vs 单轴未证）。
//! 7. 背景纹理 quad（E-0223②③ 收口后）：颜色=宿主 alpha×自 alpha 调制形
//!   （默认白，见 [`modulated_white_color`]）；几何=`BackdropBackgroundInsets`
//!   内缩；UV=常态全矩形 (0,0,1,1)+翻转门形、`BackdropTileBackground` 置位时
//!   平铺倍数（帧宽/尺寸 × 帧高/尺寸）。边框九宫=EdgeFile/分文件模式按
//!   E-0223④ 发射（原「不消费」面已收口）。
//! 8. 帧动画推进（帧数据[1]−=帧时差）未证：DrawQuad 只记录 `frame_alpha`
//!   （face+0x60 值，E-0017），不推进；alpha 调制已按 E-0223② 接通（选型
//!   见 [`modulated_white_color`] 文档）。

use std::collections::HashMap;

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, ANCHOR_SLOT_COUNT};
use crate::fdf::tree::{FrameTree, Node, NodeId};
use crate::render::texture::{ui_texture_flags, UI_TEXTURE_FLAGS_BASE, UI_TEXTURE_FLAGS_TILE_BITS};
use std::borrow::Cow;

// ─────────────────────────
// 槽9 序常量（E-0216 ①）
// ─────────────────────────

/// 槽9 守卫可见位掩码（this+0xb0 `&3`；E-0216 ①/E-0094 对合；极性见模块文档
/// 选型 1）。
pub const SLOT9_GUARD_VISIBLE_MASK: u32 = 3;
/// 槽9 守卫附加位（this+0xb0 `&0x20`；E-0216 ①）。
pub const SLOT9_GUARD_EXTRA_MASK: u32 = 0x20;
/// 翻转门 u 位（this+0xb0 `&4`；须与 `&8` 同时置位，E-0216 ①/⑧）。
pub const SLOT9_FLIP_U_BIT: u32 = 4;
/// 翻转门 v 位（this+0xb0 `&8`）。
pub const SLOT9_FLIP_V_BIT: u32 = 8;
/// 层背景 quad z 锚（`FUN_6f0d30f0(…, z=500.0f)`，E-0216 ④；帧树 quad 的
/// z 未证＝未决①，本常量供合成层消费方锚定）。
pub const LAYER_BACKDROP_Z: f32 = 500.0;

/// 翻转门 UV 变换（E-0216 ①/⑧：`&4∧&8` 时设备带收 `1.0−v / 1.0−u` 形——
/// 本层以矩形分量补数承载：`[u0,v0,u1,v1] → [1−u0, 1−v0, 1−u1, 1−v1]`
/// （uv 矩形按 TL/TR/BR/BL 角序消费，见 [`FramePipeline`] 顶点装配；四角
/// 各自补数即得镜像）。
pub fn flip_uv_gate(uv: [f32; 4]) -> [f32; 4] {
    [1.0 - uv[0], 1.0 - uv[1], 1.0 - uv[2], 1.0 - uv[3]]
}

/// `BackdropBackground` 属性字面读取（attr 0x121 STR，t7 `FUN_6f0837d0` 串族；
/// E-0083/E-0069）。值取首个字符串字面。
pub fn backdrop_background(node: &Node) -> Option<&str> {
    node.properties
        .iter()
        .find(|p| p.name == "BackdropBackground")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

// ─────────────────────────
// DrawList（纯数据，无 wgpu）
// ─────────────────────────

/// 一条绘制项（quad）。`dst` 为目的矩形（顶行在上像素空间 `[x0,y0,x1,y1]`，
/// 由布局四分量经轴换算得出）；`uv` 为 `[u0,v0,u1,v1]`；`texture` 为
/// [`DrawList::textures`] 下标；`color` 为顶点色——纹理面=E-0223② 调制形
/// （默认白，见 [`modulated_white_color`]；边框直发轨恒白），文本字形面=
/// E-0111 已证 `|cRRGGBB` 染色（两类语义并存于同一字段，消费方按 quad
/// 来源区分）；`frame_alpha` 忠实记录帧 face+0x60 值（E-0017）；`z` 为已证
/// z 锚（帧树 quad `None`＝未证）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawQuad {
    pub dst: [f32; 4],
    pub uv: [f32; 4],
    pub texture: u32,
    pub color: [f32; 4],
    pub frame_alpha: f32,
    pub z: Option<f32>,
}

/// 帧树绘制列表：quad 序＝槽9 子链序（painter 序）；`textures` 为去重纹理
/// 资产路径表（调用方经 `blp` 解码 → [`crate::render::texture::rgba8_payload`]
/// → [`upload_rgba8_mips`] 上传后按下标喂 [`FramePipeline`]）；
/// `texture_flags` 为逐纹理生产端 flags（E-0223⑤：`0x11 | 平铺位 0xC`，
/// 与 `textures` 等长、同下标；walk 侧首见写入，外部手构列表可空＝全缺省
/// `0x11`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawList {
    pub quads: Vec<DrawQuad>,
    pub textures: Vec<String>,
    pub texture_flags: Vec<u8>,
}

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

// ─────────────────────────
// 布局求解（E-0140/E-0143/E-0222 fdf::layout 消费侧；E-0222 起走
// SlotQuadEval 六求值器规范引擎，QuadEval 近似形退役出本层）
// ─────────────────────────

/// E-0223② 颜色调制链（CSimpleTexture 槽9 `FUN_6f0bf8f0` 体级语义）：
/// 合成 alpha 字节 = 宿主 alpha 字节 × 自 alpha 字节 / 0xFF（整除，写
/// +0x6C）；合成非全不透明白（<0xFE ∨ RGB≠白）→ +0x70=本地色指针 =
/// `[r,g,b,合成/255]`，否则 +0x70=NULL=**默认白 `[1;4]`**（含合成=0xFE——
/// ≥0xFE 即走 NULL 白路径，原版边界如此）。
///
/// - `rgb`＝本地色指针的 RGB 覆写建模面（`None`=白）；FDF Backdrop 属性族
///   （E-0069 0x120..0x12f）无背景色属性字面，当前无来源、恒 `None`
///   （负断言见 frameui_texture_e0223）。
/// - 宿主字节桥：模型帧 alpha（face+0x60，E-0017）按 `≤0 → 0xFF` 承载——
///   构造清零面+SetAlpha ε 门（E-0017②：`|新−旧|≥FLT_EPSILON` 才动作，
///   0.0→0.0 恒被拦）下 `0.0` 只能是「未立值」，映射原版宿主 +0x88 缺省
///   0xFF（否则缺省 UI 全透明，与 E-0223② 默认白缺省路径矛盾）；float→
///   字节写方（帧 +0x114 float → 宿主 +0x88 字节）未逐体＝E-0223 未决②
///   沿留，此处以 round 承载。
pub fn modulated_white_color(host_alpha: f32, self_alpha: f32, rgb: Option<[f32; 3]>) -> [f32; 4] {
    let host_byte = if host_alpha <= 0.0 {
        0xFF
    } else {
        (host_alpha.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    let self_byte = (self_alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    let composite = (u16::from(host_byte) * u16::from(self_byte) / 255) as u8;
    let (r, g, b) = match rgb {
        None => (1.0f32, 1.0, 1.0),
        Some([r, g, b]) => (r, g, b),
    };
    if composite >= 0xFE && rgb.is_none() {
        [1.0, 1.0, 1.0, 1.0] // +0x70=NULL＝默认白
    } else {
        [r, g, b, f32::from(composite) / 255.0]
    }
}

/// 边框片元键（E-0223④ `FUN_6f0a4cd0` 位门：字节 +0x1B0 位 {0x10,0x20,
/// 0x40,0x80}=四角/{1,2,4,8}=四边；名称面=FDF `BackdropCornerFlags`
/// NAMEVAL 八名，名→位表未 dump（E-0100 枚举七表不含），本模型按名直接
/// 选片，位号不承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderPiece {
    BottomRight,
    TopRight,
    BottomLeft,
    TopLeft,
    Bottom,
    Top,
    Right,
    Left,
}

/// 发射序＝`FUN_6f0a4cd0` 位门 if 序（背景→BR→TR→BL→TL→B→T→R→L）。
pub const BORDER_PIECE_ORDER: [BorderPiece; 8] = [
    BorderPiece::BottomRight,
    BorderPiece::TopRight,
    BorderPiece::BottomLeft,
    BorderPiece::TopLeft,
    BorderPiece::Bottom,
    BorderPiece::Top,
    BorderPiece::Right,
    BorderPiece::Left,
];

impl BorderPiece {
    /// FDF `BackdropCornerFlags` 名字面（E-0069 0x125 NAMEVAL 八名）。
    pub fn flag_name(self) -> &'static str {
        match self {
            BorderPiece::BottomRight => "BR",
            BorderPiece::TopRight => "UR",
            BorderPiece::BottomLeft => "BL",
            BorderPiece::TopLeft => "UL",
            BorderPiece::Bottom => "B",
            BorderPiece::Top => "T",
            BorderPiece::Right => "R",
            BorderPiece::Left => "L",
        }
    }
}

/// EdgeFile 模式 8 等分条带表（E-0223④ 全档常量直证：角条半区
/// [0.5,0.625]/[0.625,0.75]/[0.75,0.875]/[0.875,1.0]＝BR/TR/BL/TL、
/// 边条半区 [0,0.125]/[0.125,0.25]/[0.25,0.375]/[0.375,0.5]＝B/T/R/L，
/// `FUN_6f0a4cd0` 逐位门常量对合）。返回 `[lo,hi]` 带区间。
pub fn edge_file_band(piece: BorderPiece) -> [f32; 2] {
    match piece {
        BorderPiece::BottomRight => [0.5, 0.625],
        BorderPiece::TopRight => [0.625, 0.75],
        BorderPiece::BottomLeft => [0.75, 0.875],
        BorderPiece::TopLeft => [0.875, 1.0],
        BorderPiece::Bottom => [0.0, 0.125],
        BorderPiece::Top => [0.125, 0.25],
        BorderPiece::Right => [0.25, 0.375],
        BorderPiece::Left => [0.375, 0.5],
    }
}

/// 分文件模式边片半条/全条带（E-0223④：B/R 取下半 [0,0.5]、T/L 取上半
/// [0.5,1]，`FUN_6f0a4cd0` ec==0 支常量对合；HalfSides 旗标=+0x1C0）。
/// 角片象限 UV 在 [`backdrop_border_pieces`] 内联（ec==0 支常量）。
pub fn split_file_band(piece: BorderPiece, half_sides: bool) -> [f32; 2] {
    match piece {
        BorderPiece::Bottom | BorderPiece::Right => [0.0, if half_sides { 0.5 } else { 1.0 }],
        BorderPiece::Top | BorderPiece::Left => [if half_sides { 0.5 } else { 0.0 }, 1.0],
        _ => [0.0, 1.0],
    }
}

/// 一个边框片元（几何+UV；顶行在上像素空间）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderPieceQuad {
    pub piece: BorderPiece,
    pub dst: [f32; 4],
    pub uv: [f32; 4],
}

/// 边框九宫片元表（E-0223④ 直发轨 `FUN_6f0a4cd0` 体转录）。
///
/// - `frame_dst`＝帧全矩形（像素空间）；`size_px`＝边厚（BackdropBackground
///   Size×尺度，E-0223③ 定谳：边框片元 Width/Height）；`edge_file`＝true
///   EdgeFile 单贴图 8 等分模式 / false 分文件模式。
/// - 几何：角片=size 方块贴四角；边片长轴两端各内缩 `0.95×size`
///   （`FUN_6f0a4cd0` `fVar3 = 尺寸×0.95`）。
/// - UV（`[u0,v0,u1,v1]` 角形矩形，u↔dst-x、v↔dst-y）：带区落在片元**厚度
///   轴**、repeat 倍数落在**长轴**——B/T 边带区在 v、L/R 边带区在 u（片元
///   相对原体逐边旋转的承载形；`FUN_6f0a65e0`（发射前 UV 修正体）未逐体，
///   逐边镜像/轴序残余未证＝E-0223 未决⑥ 邻面沿留）。repeat 倍数
///   M=max(0, 帧宽/尺寸−2)、M2=max(0, 帧高/尺寸−2)（`local_110/local_10c`
///   钳 0）。角片带区在 v、对轴全距 [0,1]（「角片 u 全高」）。
/// - 分文件模式：角=象限（BR=(0,0)-(0.5,0.5) 族）；边=半条/全条
///   （[`split_file_band`]）。
pub fn backdrop_border_pieces(
    frame_dst: [f32; 4],
    size_px: f32,
    edge_file: bool,
    half_sides: bool,
) -> Vec<BorderPieceQuad> {
    let [x0, y0, x1, y1] = frame_dst;
    let s = size_px;
    let inset = 0.95 * s;
    let long_x = (x0 + inset, x1 - inset); // B/T 边长轴带
    let long_y = (y0 + inset, y1 - inset); // L/R 边长轴带
    let m_x = ((x1 - x0) / s - 2.0).max(0.0); // B/T repeat 倍数
    let m_y = ((y1 - y0) / s - 2.0).max(0.0); // L/R repeat 倍数
    BORDER_PIECE_ORDER
        .iter()
        .copied()
        .map(|piece| {
            let (dst, uv) = match piece {
                BorderPiece::BottomRight => {
                    let d = [x1 - s, y1 - s, x1, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.0, 0.0, 0.5, 0.5]
                    };
                    (d, uv)
                }
                BorderPiece::TopRight => {
                    let d = [x1 - s, y0, x1, y0 + s];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.5, 0.0, 1.0, 0.5]
                    };
                    (d, uv)
                }
                BorderPiece::BottomLeft => {
                    let d = [x0, y1 - s, x0 + s, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.0, 0.5, 0.5, 1.0]
                    };
                    (d, uv)
                }
                BorderPiece::TopLeft => {
                    let d = [x0, y0, x0 + s, y0 + s];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, 1.0, hi]
                    } else {
                        [0.5, 0.5, 1.0, 1.0]
                    };
                    (d, uv)
                }
                // 边族：带区在厚度轴、repeat 倍数在长轴（模块文档注记）。
                BorderPiece::Bottom => {
                    let d = [long_x.0, y1 - s, long_x.1, y1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, m_x, hi]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [0.0, lo, m_x, hi]
                    };
                    (d, uv)
                }
                BorderPiece::Top => {
                    let d = [long_x.0, y0, long_x.1, y0 + s];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [0.0, lo, m_x, hi]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [0.0, lo, m_x, hi]
                    };
                    (d, uv)
                }
                BorderPiece::Right => {
                    let d = [x1 - s, long_y.0, x1, long_y.1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, m_y]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [lo, 0.0, hi, m_y]
                    };
                    (d, uv)
                }
                BorderPiece::Left => {
                    let d = [x0, long_y.0, x0 + s, long_y.1];
                    let uv = if edge_file {
                        let [lo, hi] = edge_file_band(piece);
                        [lo, 0.0, hi, m_y]
                    } else {
                        let [lo, hi] = split_file_band(piece, half_sides);
                        [lo, 0.0, hi, m_y]
                    };
                    (d, uv)
                }
            };
            BorderPieceQuad { piece, dst, uv }
        })
        .collect()
}

/// FDF Backdrop 属性面（E-0069 0x120..0x12f 块域语句→E-0085 值文法；
/// 属性字面全保留在 `Node::properties`，本面只读）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackdropFace {
    /// `BackdropTileBackground`（0x122，[EXPECT] 旗标；+0x1B4 平铺镜像的
    /// FDF 面）。
    pub tile: bool,
    /// `BackdropBackgroundSize`（0x127，EXPECT+RD_FLOAT+MASK_SET1 单值；
    /// E-0223③ 定谳=边框片元宽高/平铺基准，非背景 UV 子矩形）。
    pub background_size: Option<f64>,
    /// `BackdropBackgroundInsets`（0x123，SET4 四值；装配侧 config+0x40..0x4C
    /// 四 insets 重排，序未逐体＝E-0223 未决⑦ 沿留，模型按 [左,上,右,下]
    /// 承载——语料对称值下无差）。
    pub background_insets: Option<[f64; 4]>,
    /// `BackdropEdgeFile`（0x12e，STR；+0x17C≠0=EdgeFile 模式选择子）。
    pub edge_file: Option<String>,
    /// `BackdropCornerFile`（0x124，STR；分文件模式角贴图）。
    pub corner_file: Option<String>,
    /// `BackdropLeftFile/TopFile/RightFile/BottomFile`（0x128..0x12b，STR）。
    pub left_file: Option<String>,
    pub top_file: Option<String>,
    pub right_file: Option<String>,
    pub bottom_file: Option<String>,
    /// `BackdropHalfSides`（0x12c，[EXPECT] 旗标；分文件边半条门 +0x1C0）。
    pub half_sides: bool,
    /// `BackdropCornerFlags`（0x125，RD_STRING+NAMEVAL 八名）→ 启用片元名集；
    /// 缺省=None＝全八片启用（位门生产端 +0x1B0 写方未证＝E-0223 未决④，
    /// 常见档形全八名的宽松缺省，登记沿留）。
    pub corner_flags: Option<Vec<String>>,
}

fn prop_str(node: &Node, name: &str) -> Option<String> {
    node.properties
        .iter()
        .find(|p| p.name == name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.clone()),
            _ => None,
        })
}

fn prop_num(node: &Node, name: &str) -> Option<f64> {
    node.properties
        .iter()
        .find(|p| p.name == name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Num(s) => s.parse::<f64>().ok(),
            _ => None,
        })
}

fn prop_nums4(node: &Node, name: &str) -> Option<[f64; 4]> {
    let p = node.properties.iter().find(|p| p.name == name)?;
    let mut out = [0.0f64; 4];
    for (i, v) in p.values.iter().take(4).enumerate() {
        out[i] = match v {
            crate::fdf::Value::Num(s) => s.parse::<f64>().ok()?,
            _ => return None,
        };
    }
    if p.values.len() < 4 {
        return None;
    }
    Some(out)
}

fn prop_flag(node: &Node, name: &str) -> bool {
    node.properties.iter().any(|p| p.name == name)
}

impl BackdropFace {
    /// 定义树节点 → Backdrop 属性面（属性字面直读；缺省=`Default`）。
    pub fn of(node: &Node) -> Self {
        Self {
            tile: prop_flag(node, "BackdropTileBackground"),
            background_size: prop_num(node, "BackdropBackgroundSize"),
            background_insets: prop_nums4(node, "BackdropBackgroundInsets"),
            edge_file: prop_str(node, "BackdropEdgeFile"),
            corner_file: prop_str(node, "BackdropCornerFile"),
            left_file: prop_str(node, "BackdropLeftFile"),
            top_file: prop_str(node, "BackdropTopFile"),
            right_file: prop_str(node, "BackdropRightFile"),
            bottom_file: prop_str(node, "BackdropBottomFile"),
            half_sides: prop_flag(node, "BackdropHalfSides"),
            corner_flags: prop_str(node, "BackdropCornerFlags").map(|s| {
                s.split('|')
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_owned)
                    .collect()
            }),
        }
    }

    /// 边框模式：EdgeFile 单贴图（E-0223④ ec=1）/分文件（ec=0）/无发射。
    pub fn border_mode(&self) -> Option<bool> {
        if self.edge_file.is_some() {
            Some(true)
        } else if self.corner_file.is_some()
            || self.left_file.is_some()
            || self.top_file.is_some()
            || self.right_file.is_some()
            || self.bottom_file.is_some()
        {
            Some(false)
        } else {
            None
        }
    }

    /// 分文件模式片元→贴图路径（角=CornerFile、B/T/R/L=Bottom/Top/Right/
    /// LeftFile；缺文件=该片不发射——句柄组生产端未逐体＝E-0223 未决④，
    /// 缺省跳过承载）。
    pub fn split_file_path(&self, piece: BorderPiece) -> Option<&str> {
        match piece {
            BorderPiece::BottomRight
            | BorderPiece::TopRight
            | BorderPiece::BottomLeft
            | BorderPiece::TopLeft => self.corner_file.as_deref(),
            BorderPiece::Bottom => self.bottom_file.as_deref(),
            BorderPiece::Top => self.top_file.as_deref(),
            BorderPiece::Right => self.right_file.as_deref(),
            BorderPiece::Left => self.left_file.as_deref(),
        }
    }

    /// 片元是否启用（`BackdropCornerFlags` 名集；缺省全启用）。
    pub fn piece_enabled(&self, piece: BorderPiece) -> bool {
        match &self.corner_flags {
            None => true,
            Some(names) => names.iter().any(|n| n == piece.flag_name()),
        }
    }

    /// Insets 四值 → 像素（×ui_scale；缺省/值缺席=零内缩）。
    pub fn insets_px(&self, scale: f32) -> [f32; 4] {
        self.background_insets
            .map(|v| {
                [
                    v[0] as f32 * scale,
                    v[1] as f32 * scale,
                    v[2] as f32 * scale,
                    v[3] as f32 * scale,
                ]
            })
            .unwrap_or([0.0; 4])
    }
}

/// 布局求值器（拉取式：按名字递归解依赖，环=哨兵失败）。
struct LayoutSolver<'a> {
    arena: &'a FrameArena,
    tree: &'a FrameTree,
    /// FDF 名 → 定义树节点（同名取最后声明；模块文档选型 5）。
    node_of: HashMap<&'a str, NodeId>,
    scale: f32,
    solved: HashMap<FrameId, Option<LayoutRect>>,
    solving: Vec<FrameId>,
}

impl<'a> LayoutSolver<'a> {
    fn new(arena: &'a FrameArena, tree: &'a FrameTree, scale: f32) -> Self {
        let mut node_of = HashMap::new();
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
            solved: HashMap::new(),
            solving: Vec::new(),
        }
    }

    fn node_of_frame(&self, frame: FrameId) -> Option<&'a Node> {
        let name = self.arena.body(frame).fdf_name.as_deref()?;
        self.node_of
            .get(name)
            .map(|&id| self.tree.node(id).expect("节点在树"))
    }

    /// 帧矩形（memo；环内再入 → `None`=哨兵失败）。
    fn rect_of_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        if let Some(cached) = self.solved.get(&frame) {
            return *cached;
        }
        if self.solving.contains(&frame) {
            return None; // 布局环＝重入检测失败（E-0143 重入卫兵语义同构）
        }
        self.solving.push(frame);
        let solved = self.solve_frame(frame);
        self.solving.pop();
        self.solved.insert(frame, solved);
        solved
    }

    /// 按名字解矩形（SetPoint 锚目标；名字面映射＝模块文档选型 5）。
    fn rect_of_name(&mut self, name: &str) -> Option<LayoutRect> {
        let frame = self.arena.find_child(name)?;
        self.rect_of_frame(frame)
    }

    fn solve_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        let node = self.node_of_frame(frame)?;
        let inputs = &node.layout;
        // E-0222①③ 规范面：槽表 [Option<AnchorBinding>; 9] 按 **from** 索引
        // （bd8a0 `this+8+slot×4` 转录）；模板查找按 own-edge 模板 id 序扫槽、
        // 哨兵落穿（SlotQuadEval 引擎内，本层只供槽表）。
        let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
        // SetAllPoints → 四角槽写（选型 4：对父帧矩形、零偏移；施加侧写方
        // 未证＝E-0140 未决⑤沿留；槽 0/2/6/8 恰入四边模板组＝四角显式锚
        // 全查中，E-0222② 槽表语义）。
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
        // SetPoint → from 槽写入（E-0222③：锚对象 id=**to**、偏移原样写入
        // 零变换；同槽后写者胜=bd8a0 旧锚注销释放覆写语义）。`from ≥ 9` 越界
        // 按丢弃（SlotQuadEval::from_layout_inputs 同口径；锚名表 0..9 不可达）。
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
        let eval = SlotQuadEval {
            slots,
            width_factor: inputs.width.map(|v| v as f32),
            height_factor: inputs.height.map(|v| v as f32),
            scale: self.scale,
        };
        eval.solve()
    }
}

// ─────────────────────────
// 槽9 序遍历 → DrawList
// ─────────────────────────

/// 像素矩形（顶行在上）：`[x0,y0,x1,y1]`。
type PxRect = [f32; 4];

fn layout_to_px(rect: &LayoutRect, host: &LayoutRect) -> PxRect {
    // 选型 3：c1=左/c3=右、c2=上/c0=下（Y 向上布局）→ 顶行在上像素空间。
    [
        rect.c[1] - host.c[1],
        host.c[2] - rect.c[2],
        rect.c[3] - host.c[1],
        host.c[2] - rect.c[0],
    ]
}

fn intersect_px(a: PxRect, b: PxRect) -> Option<PxRect> {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = a[2].min(b[2]);
    let y1 = a[3].min(b[3]);
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1, y1])
}

/// 四边内缩（E-0223③ 装配侧 insets：`insets=[左,上,右,下]` 像素，序＝
/// `BackdropFace::background_insets` 选型注记）。可能产出退化矩形，调用方
/// 经 [`intersect_px`] 有效性检验。
fn inset_px(rect: PxRect, insets: [f32; 4]) -> PxRect {
    [
        rect[0] + insets[0],
        rect[1] + insets[1],
        rect[2] - insets[2],
        rect[3] - insets[3],
    ]
}

/// 槽9 序帧树遍历（E-0216 ①）。
///
/// - `root`＝遍历根帧（渲染根，`FUN_6f09be30` → 渲染根槽9 的对象侧）；
///   其矩形取 `host_rect`（CILayer 宿主矩形模型，E-0216 ⑤；根自身布局
///   输入不再求值），像素换算基准同源。
/// - `ui_scale`＝偏移/宽高因子尺度（选型 6）。
/// - `texture_of`＝定义树节点 → 纹理资产路径（缺省取
///   [`backdrop_background`]）。
///
/// 槽9 序转录：守卫 → 槽46 边界 → 槽47 内衬（矩形相交）→ 翻转门 →
/// 绘制三元组（槽11 背景子件 quad＝E-0223②③ 调制/Insets/Tile 面；槽12
/// 空体；槽13 边框族＝E-0223④ 九宫发射）→ 子链递归 → 裁剪还原（局部
/// 变量自然还原）。
pub fn walk_screen(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
) -> DrawList {
    let mut solver = LayoutSolver::new(arena, tree, ui_scale);
    // 根矩形＝宿主矩形（不再求值根自身布局输入）。
    solver.solved.insert(root, Some(host_rect));
    let mut out = DrawList::default();
    let clip = layout_to_px(&host_rect, &host_rect); // 全屏裁剪
    let mut walker = FrameWalker {
        solver: &mut solver,
        host: host_rect,
        texture_of: &texture_of,
        out: &mut out,
    };
    walker.frame(root, clip);
    out
}

/// 遍历上下文（宿主矩形/纹理解析/输出沿树线程传递）。
struct FrameWalker<'a, 'b, F> {
    solver: &'a mut LayoutSolver<'b>,
    host: LayoutRect,
    texture_of: &'a F,
    out: &'a mut DrawList,
}

impl<F: Fn(&Node) -> Option<String>> FrameWalker<'_, '_, F> {
    /// 纹理去重入表（路径+生产端 flags 同下标；首见写入，flags 后见不覆
    /// ——同一贴图异 flags 共用属未证面，登记沿留）。
    fn texture_index(&mut self, path: &str, flags: u8) -> u32 {
        match self.out.textures.iter().position(|p| p == path) {
            Some(i) => i as u32,
            None => {
                self.out.textures.push(path.to_owned());
                self.out.texture_flags.push(flags);
                (self.out.textures.len() - 1) as u32
            }
        }
    }

    fn frame(&mut self, id: FrameId, clip: PxRect) {
        // 借用值先拷出（flags/alpha 为 Copy；Node 引用经 'b 独立存活）。
        let arena = self.solver.arena;
        let body = arena.body(id);
        let flags = body.flags_c; // this+0xb0 门控 dword 的模型承载（cframe）
        let alpha = body.alpha();
        // 守卫（E-0216 ①；极性＝模块文档选型 1）。
        if (flags & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags & SLOT9_GUARD_EXTRA_MASK) != 0 {
            return;
        }
        // 槽46 边界矩形 → 槽47 内衬（矩形相交承载，选型 2）。
        let bounds = self.solver.rect_of_frame(id);
        let inset = bounds
            .map(|r| intersect_px(clip, layout_to_px(&r, &self.host)))
            .flatten()
            .unwrap_or(clip);
        // 翻转门（flags&4 ∧ flags&8，E-0216 ①/⑧）。
        let flip = (flags & SLOT9_FLIP_U_BIT) != 0 && (flags & SLOT9_FLIP_V_BIT) != 0;
        // 绘制三元组门（flags&3==0；守卫已保证到此处 &3==0，条件照录）。
        if (flags & SLOT9_GUARD_VISIBLE_MASK) == 0 {
            // 槽11 背景子件（FUN_6f18f030 → CSimpleTexture 族派发）+槽13/直发
            // 轨边框九宫（E-0223②③④ 收口；发射序=背景→BR→TR→BL→TL→B→T→
            // R→L）。
            let node = self.solver.node_of_frame(id);
            if let Some(node) = node {
                let face = BackdropFace::of(node);
                let scale = self.solver.scale;
                let frame_px = bounds.map(|r| layout_to_px(&r, &self.host));
                let size_px = face
                    .background_size
                    .map(|v| v as f32 * scale)
                    .filter(|s| s.is_finite() && *s > 0.0);
                if let Some(frame) = frame_px {
                    // 背景片：几何=Insets 内缩∩裁剪；UV=Tile 平铺倍数（帧全
                    // 矩形/尺寸，E-0223③ `FUN_6f0a4cd0` fStack_100/fc 面）/
                    // 全矩形+翻转门；颜色=宿主 alpha×自 alpha 调制（E-0223②）。
                    if let Some(path) = (self.texture_of)(node) {
                        let dst = intersect_px(inset, inset_px(frame, face.insets_px(scale)));
                        if let Some(dst) = dst {
                            let base_uv = match (face.tile, size_px) {
                                (true, Some(s)) => [
                                    0.0,
                                    0.0,
                                    (frame[2] - frame[0]) / s,
                                    (frame[3] - frame[1]) / s,
                                ],
                                _ => [0.0, 0.0, 1.0, 1.0],
                            };
                            let uv = if flip { flip_uv_gate(base_uv) } else { base_uv };
                            let index = self.texture_index(&path, ui_texture_flags(face.tile));
                            self.out.quads.push(DrawQuad {
                                dst,
                                uv,
                                texture: index,
                                color: modulated_white_color(alpha, 1.0, None),
                                frame_alpha: alpha,
                                z: None, // 帧树 quad z 未证
                            });
                        }
                    }
                    // 边框九宫（E-0223④：尺寸缺席=不发射；片元∩裁剪无效即跳）。
                    if let Some(s) = size_px {
                        if let Some(edge_file_mode) = face.border_mode() {
                            for spec in
                                backdrop_border_pieces(frame, s, edge_file_mode, face.half_sides)
                            {
                                if !face.piece_enabled(spec.piece) {
                                    continue;
                                }
                                let path = if edge_file_mode {
                                    face.edge_file.as_deref()
                                } else {
                                    face.split_file_path(spec.piece)
                                };
                                let Some(path) = path else {
                                    continue; // 分文件缺贴图=该片不发射（未决④承载）
                                };
                                let Some(dst) = intersect_px(inset, spec.dst) else {
                                    continue;
                                };
                                // 边贴图 repeat 伸缩消费面定谳（E-0223④「边片
                                // u 向按 repeat 伸缩」）→寻址承载 REPEAT；生产
                                // 端 c11e0 实参未证（未决④）。
                                let index = self.texture_index(path, ui_texture_flags(true));
                                self.out.quads.push(DrawQuad {
                                    dst,
                                    uv: spec.uv,
                                    texture: index,
                                    color: [1.0; 4], // 直发轨恒 0xFFFFFFFF（E-0223②(b)）
                                    frame_alpha: alpha,
                                    z: None,
                                });
                            }
                        }
                    }
                }
            }
            // 槽12 基体=空体（FUN_6f09bac0 return）。
        }
        // 子链遍历（this+0x1c 头 → node+8 兄弟；arena children Vec 序＝头插序）。
        let children = arena.children(id);
        for child in children {
            self.frame(child, inset);
        }
        // 裁剪还原：inset 为局部变量，递归返回即还原（槽9 尾部语义）。
    }
}

// ─────────────────────────
// 多 quad 批管线（S1 BlitPipeline 同族；WARP 离屏验证 + 在窗内容钩子共用）
// ─────────────────────────

const SHADER_SRC: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
};

@vertex
fn vs(@location(0) pos: vec2f, @location(1) uv: vec2f, @location(2) color: vec4f) -> VsOut {
    var out: VsOut;
    out.pos = vec4f(pos, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    return textureSample(tex, samp, in.uv) * in.color;
}
"#;

/// DrawList → 顶点/索引载荷（CPU 预换算 NDC；像素空间顶行在上）——
/// [`FramePipeline::render_list_to_rgba8`]（离屏+read back 面）与直接绘制
/// 路径（[`crate::render::gpu_ui`]）共用的几何装配面。顶点布局=pos+UV+
/// 顶点色（8 float/顶点），4 顶点+6 索引/quad；索引 u16 ⇒ 单批上限
/// 16384 quad（[`MAX_QUADS_PER_BATCH`] 承载，超限列表由调用方分段绘制）。
pub fn assemble_quad_geometry(list: &DrawList, vp_w: f32, vp_h: f32) -> (Vec<f32>, Vec<u16>) {
    let mut verts: Vec<f32> = Vec::with_capacity(list.quads.len() * 32);
    let mut indices: Vec<u16> = Vec::with_capacity(list.quads.len() * 6);
    assemble_quad_geometry_into(list, vp_w, vp_h, &mut verts, &mut indices);
    (verts, indices)
}

/// [`assemble_quad_geometry`] 的复用承载面（资源生命周期刀B，纯工程零
/// 语义改动）：清空并复用调用方缓冲容量（帧循环稳态零堆分配——直绘路径
/// [`crate::render::gpu_ui::GpuUiRenderer`] 的持久 scratch 消费面）。逐
/// quad 算术与返回值版**单点同源**（返回值版即本函数包装），输出逐字节
/// 相等由测试承载。
pub fn assemble_quad_geometry_into(
    list: &DrawList,
    vp_w: f32,
    vp_h: f32,
    verts: &mut Vec<f32>,
    indices: &mut Vec<u16>,
) {
    verts.clear();
    indices.clear();
    verts.reserve(list.quads.len() * 32);
    indices.reserve(list.quads.len() * 6);
    for quad in &list.quads {
        debug_assert!(
            verts.len() / 8 <= u16::MAX as usize - 4,
            "u16 索引域：单批 >16384 quad 须由 texture_runs 分段"
        );
        let base = (verts.len() / 8) as u16;
        let [x0, y0, x1, y1] = quad.dst;
        let corners = [
            (x0, y0, quad.uv[0], quad.uv[1]),
            (x1, y0, quad.uv[2], quad.uv[1]),
            (x1, y1, quad.uv[2], quad.uv[3]),
            (x0, y1, quad.uv[0], quad.uv[3]),
        ];
        for (px, py, u, v) in corners {
            verts.push((px / vp_w) * 2.0 - 1.0); // NDC x
            verts.push(1.0 - (py / vp_h) * 2.0); // NDC y（顶行在上 → 翻转）
            verts.push(u);
            verts.push(v);
            verts.extend_from_slice(&quad.color);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 连续同纹理绘制段（直接绘制路径的批量面）。**painter 序保持**：段按
/// DrawList 序扫描产出，段内/段间顺序均不变——同纹理连续 quad 合并为一次
/// draw call，与逐 quad 绘制在无混合（S1 先例）/无深度（FramePipeline 面）
/// 下逐位等价；纹理交替处不合并（bind group 换绑即分段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureRun {
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// 段首 quad 下标。
    pub start: u32,
    /// 段内 quad 数。
    pub count: u32,
}

/// u16 索引域单批 quad 上限（4 顶点/quad ⇒ 65536/4）。
pub const MAX_QUADS_PER_BATCH: usize = 16384;

/// 扫描 DrawList 产出连续同纹理绘制段（`max_quads_per_batch` 上限切段，
/// 防御取 `max(1)`）。纯函数。
pub fn texture_runs(list: &DrawList, max_quads_per_batch: usize) -> Vec<TextureRun> {
    let mut runs = Vec::new();
    texture_runs_into(list, max_quads_per_batch, &mut runs);
    runs
}

/// [`texture_runs`] 的复用承载面（资源生命周期刀C：直绘路径持久 scratch
/// 消费，clear+容量复用；扫描算术与返回值版单点同源）。
pub fn texture_runs_into(list: &DrawList, max_quads_per_batch: usize, out: &mut Vec<TextureRun>) {
    let max = (max_quads_per_batch.max(1)) as u32;
    out.clear();
    out.reserve(list.quads.len().min(16));
    for (i, quad) in list.quads.iter().enumerate() {
        let i = i as u32;
        match out.last_mut() {
            Some(run)
                if run.texture == quad.texture && run.count < max && run.start + run.count == i =>
            {
                run.count += 1;
            }
            _ => out.push(TextureRun {
                texture: quad.texture,
                start: i,
                count: 1,
            }),
        }
    }
}

/// runs 实际引用的纹理下标去重序（首见序；资源生命周期刀C 的惰性建组面
/// ——纹理表含未被本帧引用的项〔atlas 页集等〕时只为引用项建 bind
/// group）。纯函数。
pub fn run_texture_indices(runs: &[TextureRun]) -> Vec<u32> {
    let mut indices = Vec::new();
    run_texture_indices_into(runs, &mut indices);
    indices
}

/// [`run_texture_indices`] 的复用承载面（刀C：直绘路径持久 scratch 消费，
/// clear+容量复用；去重序与返回值版单点同源）。
pub fn run_texture_indices_into(runs: &[TextureRun], out: &mut Vec<u32>) {
    out.clear();
    for run in runs {
        if !out.contains(&run.texture) {
            out.push(run.texture);
        }
    }
}

/// quad 纹理下标越界预检（绘制前统一暴露，与逐 quad 路径同错误面：取
/// painter 序首个越界 quad 的下标）。刀C：稠密/惰性两建组入口单源。
pub(crate) fn check_texture_bounds(
    list: &DrawList,
    textures: &[wgpu::Texture],
) -> Result<(), FrameRenderError> {
    if let Some(quad) = list
        .quads
        .iter()
        .find(|q| q.texture as usize >= textures.len())
    {
        return Err(FrameRenderError::TextureMissing {
            index: quad.texture,
        });
    }
    Ok(())
}

/// DrawList 光栅化失败原因。
#[derive(Debug)]
pub enum FrameRenderError {
    /// quad 纹理下标越界（DrawList 与纹理表不一致）。
    TextureMissing { index: u32 },
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}

/// 帧树多 quad 批管线：顶点（NDC pos + UV + 顶点色，CPU 预换算）逐 quad
/// 四角 + 六索引；**寻址按纹理生产端 flags 分流**（E-0223⑤：平铺位 0xC→
/// 双轴 REPEAT、缺省双轴 CLAMP_TO_EDGE——wgpu 承载与原版扩展活路径同形）；
/// 过滤承载最近邻（S1 验证口径同款，WARP 逐位确定性先例；LINEAR 生产位
/// 已在 [`crate::render::texture::sampler_semantics`] 语义层承载，管线面
/// 切换归后续像素锚重制刀）；混合关闭（S1 先例：UI quad 混合语义未取证）。
/// 绘制序＝DrawList 序（painter；无深度缓冲）。
pub struct FramePipeline {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    sampler_repeat: wgpu::Sampler,
}

impl FramePipeline {
    pub fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER_SRC)),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-s2-frameui-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-s2-frameui-pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 32,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 8,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
                            shader_location: 2,
                        },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None, // 混合关闭（S1 先例：无混合语义取证）
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("war3-s2-frameui-nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        // E-0223⑤ 平铺位 0xC → 双轴 REPEAT（缺省 CLAMP_TO_EDGE 上面同形）。
        let sampler_repeat = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("war3-s2-frameui-nearest-repeat"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        Self {
            pipeline,
            bind_group_layout,
            sampler,
            sampler_repeat,
        }
    }

    /// 单纹理 bind group（寻址按纹理生产端 flags 分流：平铺位→REPEAT——
    /// E-0223⑤；flags 表缺席〔外部手构列表〕＝缺省 0x11=CLAMP_TO_EDGE）。
    /// 全部建组面的单源构造体（刀C：稠密/惰性两入口共用；刀D：直绘跨帧
    /// 缓存路径〔`crate::render::gpu_ui`〕经 pub(crate) 消费）。
    pub(crate) fn bind_group_for_texture(
        &self,
        device: &wgpu::Device,
        tex: &wgpu::Texture,
        flags: u8,
    ) -> wgpu::BindGroup {
        let sampler = if flags & UI_TEXTURE_FLAGS_TILE_BITS != 0 {
            &self.sampler_repeat
        } else {
            &self.sampler
        };
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-s2-frameui-bg"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// 每纹理 bind group（全表稠密面）。[`FramePipeline::render_list_to_rgba8`]
    /// 的共用面；纹理下标越界返回 [`FrameRenderError::TextureMissing`]。
    /// 在窗直绘路径走 [`FramePipeline::bind_groups_for_indices`]（runs 引用
    /// 面惰性建组，刀C）。
    pub fn bind_groups_for(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        check_texture_bounds(list, textures)?;
        let mut bind_groups = Vec::with_capacity(textures.len());
        for (i, tex) in textures.iter().enumerate() {
            let flags = list
                .texture_flags
                .get(i)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 指定下标集的 bind group（runs 引用面惰性建组，资源生命周期刀C）：
    /// `indices` 与返回序一一对应——直绘路径只为
    /// [`run_texture_indices`] 实际引用的纹理建组，未引用表项（atlas 页集
    /// 等）零对象创建。像素契约：未引用纹理的 bind group 属「创建未绑定」
    /// 对象，不创建不改变输出帧（测试承载）。采样器分流/flags 语义与
    /// [`FramePipeline::bind_groups_for`] 单源（[`FramePipeline::
    /// bind_group_for_texture`]）。
    pub fn bind_groups_for_indices(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
        indices: &[u32],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        let mut bind_groups = Vec::with_capacity(indices.len());
        for &i in indices {
            let tex = textures
                .get(i as usize)
                .ok_or(FrameRenderError::TextureMissing { index: i })?;
            let flags = list
                .texture_flags
                .get(i as usize)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 在**已开的 render pass** 上按预计算纹理段直绘（直接绘制路径核心，
    /// [`crate::render::gpu_ui`] 消费）：绑定管线+调用方持有的顶点/索引
    /// buffer，逐段换绑+`draw_indexed`。`bind_groups`＝按下标稀疏表
    /// （`textures.len()` 槽位，`None`=未建组——本帧未引用；run 引用到
    /// `None` 槽＝纹理下标越界，返回 [`FrameRenderError::TextureMissing`]）；
    /// `runs` 由调用方经 [`texture_runs_into`] 预计算（painter 序保持）；
    /// `index_count`＝已写入索引数（0=仅绑定不绘制）。
    pub fn draw_runs_into_pass(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        runs: &[TextureRun],
        bind_groups: &[Option<wgpu::BindGroup>],
        vertex_buffer: &wgpu::Buffer,
        index_buffer: &wgpu::Buffer,
        index_count: u32,
    ) -> Result<(), FrameRenderError> {
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        if index_count == 0 {
            return Ok(());
        }
        for run in runs {
            let bg = bind_groups
                .get(run.texture as usize)
                .and_then(|slot| slot.as_ref())
                .ok_or(FrameRenderError::TextureMissing {
                    index: run.texture,
                })?;
            pass.set_bind_group(0, bg, &[]);
            let first = run.start * 6;
            let end = first + run.count * 6;
            pass.draw_indexed(first..end.min(index_count), 0, 0..1);
        }
        Ok(())
    }

    /// 把 `list` 光栅化到 `width×height` offscreen 目标并 read back RGBA8
    /// 行主序字节（顶行在前）。`textures` 与 [`DrawList::textures`] 下标对应
    /// （经 [`upload_rgba8_mips`] 上传）。清屏色透明 (0,0,0,0)。
    ///
    /// 这是**离屏+read back 验证面**（WARP 逐位口径，ADR-0002 审定点②）；
    /// 在窗/任意目标直绘（无 read back）走 [`crate::render::gpu_ui`]。
    pub fn render_list_to_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DrawList,
        textures: &[wgpu::Texture],
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, FrameRenderError> {
        // 顶点/索引（CPU 预换算 NDC；像素空间顶行在上）。
        let (verts, indices) = assemble_quad_geometry(list, width as f32, height as f32);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-vb"),
            size: verts.len().max(1) as u64 * 4,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-ib"),
            size: indices.len().max(1) as u64 * 2,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !verts.is_empty() {
            let mut bytes = Vec::with_capacity(verts.len() * 4);
            for f in &verts {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            queue.write_buffer(&vertex_buffer, 0, &bytes);
        }
        if !indices.is_empty() {
            let mut bytes = Vec::with_capacity(indices.len() * 2);
            for i in &indices {
                bytes.extend_from_slice(&i.to_le_bytes());
            }
            queue.write_buffer(&index_buffer, 0, &bytes);
        }
        // 每纹理 bind group（寻址按生产端 flags 分流——共用面，见
        // bind_groups_for）。
        let bind_groups = self.bind_groups_for(device, list, textures)?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-s2-frameui-offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-s2-frameui-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-s2-frameui-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.create_view(&wgpu::TextureViewDescriptor::default()),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for (i, quad) in list.quads.iter().enumerate() {
                let bg = bind_groups.get(quad.texture as usize).ok_or(
                    FrameRenderError::TextureMissing {
                        index: quad.texture,
                    },
                )?;
                pass.set_bind_group(0, bg, &[]);
                pass.draw_indexed((i * 6) as u32..(i * 6 + 6) as u32, 0, 0..1);
            }
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-readback"),
            size: (padded as u64) * height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|_| FrameRenderError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| FrameRenderError::MapFailed)?;
        let mut out = Vec::with_capacity((bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
        }
        drop(data);
        readback.unmap();
        Ok(out)
    }
}
