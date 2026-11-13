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
//! 7. 背景纹理 quad：UV 全矩形 (0,0,1,1)+翻转门形；`BackdropBackgroundSize`
//!   （UV 子矩形嫌疑）与边框发射（BackdropEdgeFile 九宫族）不消费——
//!   CSimpleTexture 子件最终 quad 参数未证＝E-0216 未决①。
//! 8. 帧动画推进（帧数据[1]−=帧时差）与 alpha 调制消费未证：DrawQuad 只
//!    记录 `frame_alpha`（face+0x60 值，E-0017），不乘入颜色。

use std::collections::HashMap;

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, ANCHOR_SLOT_COUNT};
use crate::fdf::tree::{FrameTree, Node, NodeId};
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
/// [`DrawList::textures`] 下标；`color` 为顶点色（当前恒 `[1;4]`＝无调制，
/// CSimpleTexture 颜色调制未证＝E-0216 未决①）；`frame_alpha` 忠实记录帧
/// face+0x60 值（E-0017；消费方未证，不乘入颜色）；`z` 为已证 z 锚
/// （帧树 quad `None`＝未证）。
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
/// → [`upload_rgba8_mips`] 上传后按下标喂 [`FramePipeline`]）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawList {
    pub quads: Vec<DrawQuad>,
    pub textures: Vec<String>,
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
    /// **色语义两分注记（不改旧结论）**：[`DrawQuad.color`] 既有注释「恒
    /// `[1;4]`＝无调制」指**纹理面**（CSimpleTexture 颜色调制未证＝E-0216
    /// 未决①）；本方法产出的文本字形 quad 的 color 是**顶点色**＝E-0111
    /// 已证 `|cRRGGBB` 染色语义（alpha 位按档内定案恒 1.0 无重放）——两类
    /// color 并存于同一字段，消费方按 quad 来源区分。
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        _rect_origin: [f32; 2],
        _color: [f32; 4],
    ) -> Option<DrawQuad> {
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
/// E-0111 增补段事实①渲染链 + E-0217 事实②执行器形，2026-11-13 线二消费刀）。
///
/// - 解析与行规则（五返码/行首吞除/行基色重启不跨行/染色非吞字/贪心断行/
///   NOWRAP 单行即止）=单次转录 [`crate::font::markup_walk`]（无门）；本函数
///   只注入度量源（provider advance）并把行发射成 quad 序。
/// - per-glyph 顶点色进 [`DrawQuad.color`]——**文本字形顶点色=E-0111 已证
///   `|cRRGGBB` 染色语义**（alpha 恒 1.0 无重放）；与文件头 `DrawQuad.color`
///   注释「恒 `[1;4]`＝无调制」所指的**纹理面调制**（CSimpleTexture，E-0216
///   未决①）是两类语义，旧结论不改写，消费方按 quad 来源区分。
/// - 行 y 排布：第 i 行基线 y = `origin[1] + i × line_advance`。
///   **`line_advance` 为显式入参、无默认值**——行高/行进（FUN_6f0d0310 体/
///   this+0x6c+0x1c）未取证＝E-0217 未决④沿留，不猜测值，由调用方供给。
/// - fontraster 门外的默认档路径经 [`GlyphProvider`] trait（+`NoGlyphs` 零
///   字形）保持可编译零新依赖；栅格门内真 advance 布局见
///   `font::raster::GlyphCache::layout_markup`（真字形 quad 待 atlas/UV 面
///   ＝E-0217 未决①，本面不冒充 UV）。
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
// 布局求解（E-0140/E-0143/E-0222 fdf::layout 消费侧；E-0222 起走
// SlotQuadEval 六求值器规范引擎，QuadEval 近似形退役出本层）
// ─────────────────────────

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
/// 绘制三元组（槽11 背景子件 quad；槽12 空体；槽13 边框族不发射＝未决①）→
/// 子链递归 → 裁剪还原（局部变量自然还原）。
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
            // 槽11 背景子件（FUN_6f18f030 → CSimpleTexture 族派发；最终 quad
            // 参数未证＝E-0216 未决① → 全矩形 UV + 翻转门形状级）。
            let node = self.solver.node_of_frame(id);
            if let Some(node) = node {
                if let Some(path) = (self.texture_of)(node) {
                    let uv = if flip {
                        flip_uv_gate([0.0, 0.0, 1.0, 1.0])
                    } else {
                        [0.0, 0.0, 1.0, 1.0]
                    };
                    let dst = bounds
                        .map(|r| intersect_px(inset, layout_to_px(&r, &self.host)))
                        .flatten();
                    if let Some(dst) = dst {
                        let index = match self.out.textures.iter().position(|p| p == &path) {
                            Some(i) => i,
                            None => {
                                self.out.textures.push(path);
                                self.out.textures.len() - 1
                            }
                        };
                        self.out.quads.push(DrawQuad {
                            dst,
                            uv,
                            texture: index as u32,
                            color: [1.0; 4], // 无调制（未决①）
                            frame_alpha: alpha,
                            z: None, // 帧树 quad z 未证（未决①）
                        });
                    }
                }
            }
            // 槽12 基体=空体（FUN_6f09bac0 return）；槽13 边框族不发射（未决①，
            // BackdropEdgeFile 九宫装配未证）。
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

/// DrawList 光栅化失败原因。
#[derive(Debug)]
pub enum FrameRenderError {
    /// quad 纹理下标越界（DrawList 与纹理表不一致）。
    TextureMissing { index: u32 },
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}

/// 帧树多 quad 批管线：顶点（NDC pos + UV + 顶点色，CPU 预换算）逐 quad
/// 四角 + 六索引；最近邻采样（S1 验证口径同款）；混合关闭（S1 先例：
/// UI quad 混合语义未取证）。绘制序＝DrawList 序（painter；无深度缓冲）。
pub struct FramePipeline {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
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
        Self {
            pipeline,
            bind_group_layout,
            sampler,
        }
    }

    /// 把 `list` 光栅化到 `width×height` offscreen 目标并 read back RGBA8
    /// 行主序字节（顶行在前）。`textures` 与 [`DrawList::textures`] 下标对应
    /// （经 [`upload_rgba8_mips`] 上传）。清屏色透明 (0,0,0,0)。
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
        let vp_w = width as f32;
        let vp_h = height as f32;
        let mut verts: Vec<f32> = Vec::with_capacity(list.quads.len() * 32);
        let mut indices: Vec<u16> = Vec::with_capacity(list.quads.len() * 6);
        for quad in &list.quads {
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
        // 每纹理 bind group。
        let mut bind_groups = Vec::with_capacity(textures.len());
        for tex in textures {
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            bind_groups.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-s2-frameui-bg"),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }));
        }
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
