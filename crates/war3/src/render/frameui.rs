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
//!   `FUN_6f0837d0` 串族 setter）＝BACKDROP 帧背景纹理属性字面；
//!   `ControlBackdrop`（CONTROL 族五连 0x145-0x14a，E-0069 事实③）＝
//!   CONTROL 帧常态背景面的子帧名绑定——绑定面几何恒取宿主帧矩形
//!   （E-0223④⑥：片元工厂四锚对宿主/insets、直发轨宿主尺寸驱动；面帧
//!   FDF 子帧形态不承载布局），Pushed/Disabled/MouseOverHighlight 三态
//!   绑定=运行态切换面未取证不消费（沿留）。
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

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::render::frameui::* 经 re-export 路径零变） =====

pub mod backend;
pub mod border;
pub mod text;
pub mod widgets;

pub use backend::*;
pub use border::*;
pub use text::*;
pub use widgets::*;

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

/// `DecorateFileNames` 旗标读取（attr 0x152，E-0306 增补二事实㉔：`FUN_6f073ee0@0x6f073f51` 置 `[def+0x54]=1`）。
pub fn has_decorate_file_names(node: &Node) -> bool {
    node.properties
        .iter()
        .any(|p| p.name == "DecorateFileNames")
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

/// `ControlBackdrop` 绑定名读取（CONTROL 族五连之一，E-0069 事实③
/// 0x145-0x14a；语料形 `ControlBackdrop "ButtonBackdropTemplate"`——
/// 按钮常态背景面帧名引用）。值取首个字符串字面。
pub fn control_backdrop(node: &Node) -> Option<&str> {
    control_state_backdrop(node, false)
}

/// CONTROL 族按态绑定名读取（E-0069③ 五连 0x145-0x14a）：常态=
/// `ControlBackdrop`、禁用态=`ControlDisabledBackdrop`（切换机制=E-0209
/// 未决② 收口：CONTROL 施加体四态门 def+0x170..0x17c + FUN_6f0be5a0(1,state)
/// 四态背板预建〔每态建 CBackdropFrame 填满控件+隐藏存 +0x1bc..0x1c8〕+
/// CButtonFrame 态机切态显隐——禁用态消费=禁用面子定义的纹理组）。
/// Pushed/MouseOverHighlight 两态=按压/悬停面（按压域已有独立高亮承载，
/// 本面沿留不消费）。值取首个字符串字面。
pub fn control_state_backdrop(node: &Node, disabled: bool) -> Option<&str> {
    let prop = if disabled {
        "ControlDisabledBackdrop"
    } else {
        "ControlBackdrop"
    };
    node.properties
        .iter()
        .find(|p| p.name == prop)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

/// 本帧或其祖先∈禁用集（同 [`crate::render::atlas`] 悬停父链判定的
/// 禁用域镜像——CControl 使能位经子链传播面）。
fn frame_in_set(arena: &FrameArena, id: FrameId, set: &[FrameId]) -> bool {
    let mut cur = Some(id);
    while let Some(c) = cur {
        if set.contains(&c) {
            return true;
        }
        cur = arena.body(c).parent;
    }
    false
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
    /// 屏空间 `[TL, TR, BR, BL]` 四角独立 `(u, v)` 覆写；`None` 时按轴对齐
    /// `uv = [u0, v0, u1, v1]` 展开（仅 `EdgeFile` 模式 `T`/`B` 边 90° 旋转 UV
    /// 需非 `None`，E-0223 2026-12-01 勘误增补）。
    pub uv_corners: Option<[[f32; 2]; 4]>,
    pub texture: u32,
    pub color: [f32; 4],
    pub frame_alpha: f32,
    pub z: Option<f32>,
}

impl DrawQuad {
    /// 屏空间 `[TL, TR, BR, BL]` 四角 UV（单源，供几何装配消费）。
    pub fn corner_uvs(&self) -> [[f32; 2]; 4] {
        self.uv_corners.unwrap_or([
            [self.uv[0], self.uv[1]],
            [self.uv[2], self.uv[1]],
            [self.uv[2], self.uv[3]],
            [self.uv[0], self.uv[3]],
        ])
    }
}

/// 帧树绘制列表：quad 序＝槽9 子链序（painter 序）；`textures` 为去重纹理
/// 资产路径表（调用方经 `blp` 解码 → [`crate::render::texture::rgba8_payload`]
/// → [`upload_rgba8_mips`] 上传后按下标喂 [`FramePipeline`]）；
/// `texture_flags` 为逐纹理生产端 flags（E-0223⑤：`0x11 | 平铺位 0xC`，
/// 与 `textures` 等长、同下标；walk 侧首见写入，外部手构列表可空＝全缺省
/// `0x11`）；`texture_modes` 为逐纹理 AlphaMode（E-0223⑤ 消费面：纹理
/// 不透明位→`0=DISABLE`/含 α→`2=BLEND`；同下标对齐，空/短表＝全 0
/// 〔不透明，外部手构列表缺省〕——mode 2 的混合方程=BLEND_SRC/DST 表
/// 档 2（SRC_ALPHA, ONE_MINUS_SRC_ALPHA）+alpha test ref 4/255〔E-0234
/// 六表族，`blend_pair_e0234`/`alpha_test_ref_e0234` 单源〕）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawList {
    pub quads: Vec<DrawQuad>,
    pub textures: Vec<String>,
    pub texture_flags: Vec<u8>,
    pub texture_modes: Vec<u8>,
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

/// 纯色 1×1 白色合成纹理键（供暗幕/悬停条/光标竖线经 `textureSample * color` 绘制）。
pub const SOLID_WHITE_TEX_KEY: &str = "builtin://solid_white";

/// 布局求值器（拉取式：按名字递归解依赖，环=哨兵失败）。
struct LayoutSolver<'a> {
    arena: &'a FrameArena,
    tree: &'a FrameTree,
    /// FDF 名 → 定义树节点（同名取最后声明；模块文档选型 5）。
    node_of: HashMap<&'a str, NodeId>,
    scale: f32,
    solved: HashMap<FrameId, Option<LayoutRect>>,
    solving: Vec<FrameId>,
    /// CSpriteFrame 内容定尺寸回退（E-0297 事实㉕；第 73 轮消费）：仅该帧、
    /// 且仅其宽/高因子×scale 为 0／NaN 时，宽/高取 `[宽, 高]`（UI 域单位）。
    size_fallback: Option<(FrameId, [Option<f32>; 2])>,
    /// C1（E-0315 事实①）：是否启用 `CTextFrame::sub[6/7]` 自适应文本宽高求解。
    enable_adaptive_text: bool,
    /// C1：可选外部文本测量回调（fontraster 真字形度量）。
    text_measurer: Option<&'a TextSizeFn<'a>>,
    /// C3（E-0315 事实③）：`Slider` 帧 → `(is_vertical, thumb_offset_ui)`。
    slider_thumbs: Option<&'a HashMap<FrameId, (bool, f32)>>,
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
            size_fallback: None,
            enable_adaptive_text: false,
            text_measurer: None,
            slider_thumbs: None,
        }
    }

    fn with_widgets(mut self, widgets: &'a WidgetRenderOverlay<'a>) -> Self {
        self.enable_adaptive_text = widgets.enable_adaptive_text || widgets.text_measurer.is_some();
        self.text_measurer = widgets.text_measurer;
        self.slider_thumbs = Some(&widgets.slider_thumbs);
        self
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
        // C3/C4（E-0315 事实③④）：父控件隐式锚点注入
        // - Slider 的 SliderThumbButtonFrame：水平 LEFT(3)→LEFT(3) 偏 (+off,0)，垂直 BOTTOM(7)→BOTTOM(7) 偏 (0,+off)；
        // - PopupMenu 的 PopupTitleFrame：若无显式锚点则 SetAllPoints 填满父 PopupMenu（0x6f0b3845）；
        // - PopupMenu 的 PopupArrowFrame：若父有 PopupButtonInset 则写 RIGHT(5)→RIGHT(5) 偏 (-inset,0)（0x6f094790）。
        if let Some(parent_id) = self.arena.parent(frame) {
            let my_name = self.arena.body(frame).fdf_name.as_deref();
            if let (Some(my_name), Some(parent_node)) = (my_name, self.node_of_frame(parent_id)) {
                if matches!(node_frame_type(parent_node), Some("SLIDER" | "SCROLLBAR"))
                    && slider_thumb_frame_name(parent_node) == Some(my_name)
                {
                    if let Some(parent_rect) = self.rect_of_frame(parent_id) {
                        let (is_vertical, off_ui) = self
                            .slider_thumbs
                            .and_then(|m| m.get(&parent_id).copied())
                            .unwrap_or((false, 0.0));
                        slots = [const { None }; ANCHOR_SLOT_COUNT];
                        if !is_vertical {
                            slots[3] = Some(AnchorBinding {
                                anchor: 3,
                                offset: [off_ui, 0.0],
                                relative: Some(parent_rect),
                            });
                        } else {
                            slots[7] = Some(AnchorBinding {
                                anchor: 7,
                                offset: [0.0, off_ui],
                                relative: Some(parent_rect),
                            });
                        }
                    }
                } else if matches!(
                    node_frame_type(parent_node),
                    Some("POPUPMENU" | "GLUEPOPUPMENU")
                ) {
                    if popup_title_frame_name(parent_node) == Some(my_name)
                        && inputs.points.is_empty()
                        && !inputs.set_all_points
                    {
                        if let Some(parent_rect) = self.rect_of_frame(parent_id) {
                            for slot in [0usize, 2, 6, 8] {
                                slots[slot] = Some(AnchorBinding {
                                    anchor: slot as u32,
                                    offset: [0.0; 2],
                                    relative: Some(parent_rect),
                                });
                            }
                        }
                    } else if popup_arrow_frame_name(parent_node) == Some(my_name) {
                        if let (Some(inset), Some(parent_rect)) =
                            (popup_button_inset(parent_node), self.rect_of_frame(parent_id))
                        {
                            slots[5] = Some(AnchorBinding {
                                anchor: 5,
                                offset: [-inset, 0.0],
                                relative: Some(parent_rect),
                            });
                        }
                    }
                }
            }
        }
        // CSpriteFrame 槽6/7 覆写（E-0297 事实㉕）与 CTextFrame 槽6/7 覆写（E-0315 事实①）：
        let content = match self.size_fallback {
            Some((id, ext)) if id == frame => ext,
            _ => [None, None],
        };
        let (width_factor, height_factor) = if self.enable_adaptive_text && is_text_frame(node) {
            let measured = match self.text_measurer {
                Some(measurer) => measurer(node),
                None => default_text_extent_ui(node, None),
            };
            (
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale,
                    inputs.width.map(|v| v as f32),
                    measured[0],
                )),
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale,
                    inputs.height.map(|v| v as f32),
                    measured[1],
                )),
            )
        } else {
            (
                crate::fdf::layout::factor_or_content(
                    self.scale,
                    inputs.width.map(|v| v as f32),
                    content[0],
                ),
                crate::fdf::layout::factor_or_content(
                    self.scale,
                    inputs.height.map(|v| v as f32),
                    content[1],
                ),
            )
        };
        let eval = SlotQuadEval {
            slots,
            width_factor,
            height_factor,
            scale: self.scale,
        };
        eval.solve()
    }
}

/// 内容定尺寸回退后的单帧像素矩形（CSpriteFrame 槽6/7 覆写，E-0297 事实㉕；
/// 第 73 轮）：`content`＝该帧内容包围盒 `[宽, 高]`（UI 域单位，已乘内容
/// scale）——仅当帧自身宽/高因子×scale 为 0／NaN 时顶替，其余帧不受影响。
/// 像素空间＝[`layout_px_rects`] 同选型 3（`[x0,y0,x1,y1]` 顶行在上，相对宿主
/// 原点；未与屏求交——引擎在提交面求交，原点对 (c1, c0) 不受其影响）。
pub fn layout_px_rect_with_content(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    frame: FrameId,
    content: [Option<f32>; 2],
) -> Option<[f32; 4]> {
    let mut solver = LayoutSolver::new(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host_rect));
    solver.size_fallback = Some((frame, content));
    solver
        .rect_of_frame(frame)
        .map(|r| layout_to_px(&r, &host_rect))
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
    walk_screen_with_state(arena, tree, root, host_rect, ui_scale, texture_of, &[])
}

/// [`walk_screen`] 带控件禁用态入参（E-0209② 四态背板消费面+E-0166/E-0296
/// BN 门）：`disabled`＝禁用控件帧集（含子帧经父链继承判定）；禁用控件的
/// CONTROL 族绑定面自常态 `ControlBackdrop` 切换为 `ControlDisabledBackdrop`
/// （原版=四态预建背板切显隐——本层以同几何面帧换绑承载，纹理组即差量）。
pub fn walk_screen_with_state(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
) -> DrawList {
    walk_screen_with_state_and_skin(
        arena, tree, root, host_rect, ui_scale, texture_of, disabled, None,
    )
}

/// [`walk_screen_with_state`] 叠加 `DecorateFileNames` 皮肤键回调（E-0306 增补二事实㉔）：
/// `skin_lookup` 对应全局装饰回调 `[0x6fbb9ca8] = FUN_6f2b7040`（查 `war3skins.txt`）。
/// 当节点声明 `DecorateFileNames` 且 `skin_lookup` 在场时，对 `BackdropBackground` 与
/// `BackdropEdgeFile` 先经皮肤表展开；未命中返回空串并按 `FUN_6f0932b0@0x6f0933c6` 跳过，
/// 不误补 `.blp`。
#[allow(clippy::too_many_arguments)]
pub fn walk_screen_with_state_and_skin(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
) -> DrawList {
    walk_screen_with_widgets(
        arena,
        tree,
        root,
        host_rect,
        ui_scale,
        texture_of,
        disabled,
        skin_lookup,
        None,
    )
}

/// [`walk_screen_with_state_and_skin`] 叠加表单控件渲染与自适应文本布局（E-0315 C1–C5）：
/// 传入 `widgets` 时：
/// - 启用 `CTextFrame` 自适应宽高与 `SliderThumbButtonFrame`/`PopupMenu` 隐式锚点；
/// - `CCheckBox` 勾选态按启用/禁用叠加 `CheckBoxCheckHighlight`/`CheckBoxDisabledCheckHighlight`；
/// - 主帧树走查完毕后按序叠画 `CEditBox` 光标、展开中 `CPopupMenu` 的 `CMenu` 浮层、
///   以及 `COptionsConfirmDialog` `0xaa000000` 全屏暗幕。
#[allow(clippy::too_many_arguments)]
pub fn walk_screen_with_widgets(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
    widgets: Option<&WidgetRenderOverlay<'_>>,
) -> DrawList {
    let mut solver = LayoutSolver::new(arena, tree, ui_scale);
    if let Some(w) = widgets {
        solver = solver.with_widgets(w);
    }
    // 根矩形＝宿主矩形（不再求值根自身布局输入）。
    solver.solved.insert(root, Some(host_rect));
    let mut out = DrawList::default();
    let clip = layout_to_px(&host_rect, &host_rect); // 全屏裁剪
    let mut walker = FrameWalker {
        solver: &mut solver,
        host: host_rect,
        texture_of: &texture_of,
        out: &mut out,
        disabled,
        skin_lookup,
        widgets,
    };
    walker.frame(root, clip);
    if let Some(w) = widgets {
        walker.emit_overlays(w, clip);
    }
    out
}

/// [`layout_px_rects`] 叠加 E-0315 表单控件与自适应文本布局（`CTextFrame::sub[6/7]`＋
/// `SliderThumbButtonFrame`＋`PopupTitleFrame`/`PopupArrowFrame`）。
pub fn layout_px_rects_with_widgets(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    widgets: &WidgetRenderOverlay<'_>,
) -> Vec<(FrameId, [f32; 4])> {
    let mut solver = LayoutSolver::new(arena, tree, ui_scale).with_widgets(widgets);
    solver.solved.insert(root, Some(host_rect));
    let mut out = Vec::new();
    collect_rects(arena, &mut solver, root, host_rect, &mut out);
    out
}

/// 布局求值矩形表（E-0244 接线面：`walk_screen` 同一求解器/同一遍历序的
/// 无发射变体）——逐帧 `(FrameId, 像素矩形 [x0,y0,x1,y1])`。
///
/// 序＝槽9 子链 painter 序（后项绘于上）；**命中优先序归调用方**（引擎逐子
/// 游走体未证〔E-0244 未决①〕——topmost-first=倒序为显式承载）。不可见
/// （守卫位）帧不入表；布局未解帧（SlotQuadEval 哨兵）不入表。像素空间=
/// [`walk_screen`] 同选型 3（`layout_to_px`：c1=左/c3=右、c2=上/c0=下，Y
/// 向上布局→顶行在上像素空间，相对宿主原点）。
pub fn layout_px_rects(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
) -> Vec<(FrameId, [f32; 4])> {
    let mut solver = LayoutSolver::new(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host_rect));
    let mut out = Vec::new();
    collect_rects(arena, &mut solver, root, host_rect, &mut out);
    out
}

/// `layout_px_rects` 递归体（`FrameWalker::frame` 同序：守卫→矩形→子链）。
fn collect_rects(
    arena: &FrameArena,
    solver: &mut LayoutSolver<'_>,
    id: FrameId,
    host: LayoutRect,
    out: &mut Vec<(FrameId, [f32; 4])>,
) {
    let flags = arena.body(id).flags_c;
    if (flags & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags & SLOT9_GUARD_EXTRA_MASK) != 0 {
        return;
    }
    if let Some(r) = solver.rect_of_frame(id) {
        out.push((id, layout_to_px(&r, &host)));
    }
    for child in arena.children(id) {
        collect_rects(arena, solver, child, host, out);
    }
}

/// 遍历上下文（宿主矩形/纹理解析/输出沿树线程传递）。
struct FrameWalker<'a, 'b, F> {
    solver: &'a mut LayoutSolver<'b>,
    host: LayoutRect,
    texture_of: &'a F,
    out: &'a mut DrawList,
    /// 禁用控件帧集（E-0209② 四态背板消费面——CONTROL 绑定面按态换绑）。
    disabled: &'a [FrameId],
    /// `DecorateFileNames` 皮肤键解析回调（E-0306 增补二事实㉔，`[0x6fbb9ca8] = FUN_6f2b7040`）。
    skin_lookup: Option<&'a dyn Fn(&str) -> Option<String>>,
    /// 表单控件运行期叠加态（E-0315 C1–C5）。
    widgets: Option<&'a WidgetRenderOverlay<'a>>,
}

impl<'a, 'b, F: Fn(&Node) -> Option<String>> FrameWalker<'a, 'b, F> {
    /// 消费 `DecorateFileNames`（E-0306 增补二事实㉔ `FUN_6f0932b0@0x6f09330c–0x6f0933a2`）：
    /// 仅当节点声明 `DecorateFileNames` 且 `skin_lookup` 在场时经 `war3skins.txt` 展开；
    /// 未命中或展开为空串 ⇒ 返回 `None`（原版 `FUN_6f2b7040` 清零首字节→空串以 0 传入 `0x6f0a62a0`）。
    fn decorate_path<'p>(&self, node: &Node, raw: &'p str) -> Option<Cow<'p, str>> {
        if raw.is_empty() {
            return None;
        }
        if has_decorate_file_names(node) {
            if let Some(lookup) = self.skin_lookup {
                return lookup(raw).filter(|s| !s.is_empty()).map(Cow::Owned);
            }
        }
        Some(Cow::Borrowed(raw))
    }
    /// 纹理去重入表（路径+生产端 flags 同下标；首见写入，flags 后见不覆
    /// ——同一贴图异 flags 共用属未证面，登记沿留）。入表前名字完成：
    /// **名缺 `.` 补 `.blp`**（E-0223⑤ `FUN_6f0c11e0` 名字完成端锚——
    /// HTEXTURE 注册查建的前置面；含点路径原样，引擎完成面仅无点形态）。
    fn texture_index(&mut self, path: &str, flags: u8) -> u32 {
        let completed;
        let path = if path.contains('.')
            || path.starts_with("builtin://")
            || path.starts_with("atlas://")
        {
            path
        } else {
            completed = format!("{path}.blp");
            completed.as_str()
        };
        match self.out.textures.iter().position(|p| p == path) {
            Some(i) => i as u32,
            None => {
                self.out.textures.push(path.to_owned());
                self.out.texture_flags.push(flags);
                (self.out.textures.len() - 1) as u32
            }
        }
    }

    /// 背景片+边框九宫发射（槽11 段共用面）：`node`＝属性承载帧（owner
    /// 自身或 [`control_backdrop`] 绑定面帧），`frame`＝几何承载帧矩形
    /// （px 空间）。发射序=背景→UL→UR→BL→BR→L→R→T→B（E-0223 2026-12-01 勘误增补）。
    fn emit_backdrop(&mut self, node: &Node, frame: PxRect, inset: PxRect, alpha: f32, flip: bool) {
        let face = BackdropFace::of(node);
        let scale = self.solver.scale;
        // E-0223 2026-12-01 勘误增补（0x6f0a4726/0x6f093636..674/0x6f0a4ddb..e3a）：
        // +0x1b8 = BackdropCornerSize（默认 0.025）驱动边框九宫厚度与边片 repeat；
        // +0x1bc = BackdropBackgroundSize（默认 0.0）仅驱动背景平铺，缺席/0 回落 +0x1b8。
        let corner_val = face
            .corner_size
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(DEFAULT_BACKDROP_CORNER_SIZE);
        let corner_px = (corner_val * scale)
            .is_finite()
            .then_some(corner_val * scale)
            .filter(|s| *s > 0.0);
        let bg_tile_val = face
            .background_size
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(corner_val);
        let bg_tile_px = (bg_tile_val * scale)
            .is_finite()
            .then_some(bg_tile_val * scale)
            .filter(|s| *s > 0.0);
        // 背景片：几何=Insets 内缩∩裁剪；UV=Tile 平铺倍数（帧全矩形/bg_tile_px）
        // ／Mirrored 水平翻转／常态全矩形+翻转门；颜色=宿主 alpha×自 alpha 调制（E-0223②）。
        if let Some(raw_path) = (self.texture_of)(node) {
            if let Some(path) = self.decorate_path(node, &raw_path) {
                let dst = intersect_px(inset, inset_px(frame, face.insets_px(scale)));
                if let Some(dst) = dst {
                    let base_uv = match (face.tile, bg_tile_px) {
                        (true, Some(s)) => [
                            0.0,
                            0.0,
                            (frame[2] - frame[0]) / s,
                            (frame[3] - frame[1]) / s,
                        ],
                        _ if face.mirrored => [1.0, 0.0, 0.0, 1.0],
                        _ => [0.0, 0.0, 1.0, 1.0],
                    };
                    let uv = if flip { flip_uv_gate(base_uv) } else { base_uv };
                    let index = self.texture_index(&path, ui_texture_flags(face.tile));
                    self.out.quads.push(DrawQuad {
                        dst,
                        uv,
                        uv_corners: None,
                        texture: index,
                        color: modulated_white_color(alpha, 1.0, None),
                        frame_alpha: alpha,
                        z: None, // 帧树 quad z 未证
                    });
                }
            }
        }
        // 边框九宫（E-0223 2026-12-01 勘误增补：边厚取 corner_px；片元∩裁剪无效即跳）。
        if let Some(s) = corner_px {
            if let Some(edge_file_mode) = face.border_mode() {
                let decorated_edge: Option<String> = if edge_file_mode {
                    face.edge_file
                        .as_deref()
                        .and_then(|raw| self.decorate_path(node, raw).map(Cow::into_owned))
                } else {
                    None
                };
                for spec in backdrop_border_pieces(frame, s, edge_file_mode, face.half_sides) {
                    if !face.piece_enabled(spec.piece) {
                        continue;
                    }
                    let path = if edge_file_mode {
                        decorated_edge.as_deref()
                    } else {
                        face.split_file_path(spec.piece)
                    };
                    let Some(path) = path else {
                        continue; // 分文件缺贴图或 DecorateFileNames 皮肤键未命中=该片不发射
                    };
                    let Some(dst) = intersect_px(inset, spec.dst) else {
                        continue;
                    };
                    // 边贴图 repeat 伸缩消费面定谳（`FUN_6f0a62dd`: `push 1` → 平铺位
                    // 0xC = REPEAT）。
                    let index = self.texture_index(path, ui_texture_flags(true));
                    self.out.quads.push(DrawQuad {
                        dst,
                        uv: spec.uv,
                        uv_corners: spec.uv_corners,
                        texture: index,
                        color: [1.0; 4], // 直发轨恒 0xFFFFFFFF（E-0223②(b)）
                        frame_alpha: alpha,
                        z: None,
                    });
                }
            }
        }
    }

    /// CONTROL 族绑定面帧（E-0069③ 绑定+E-0223④⑥ 几何；态选择=E-0209②
    /// 四态机制消费）：owner 的背景面＝属性名引用的**子帧**（FDF 子帧形态
    /// 不承载布局——原版侧背景面非独立布局帧：片元工厂四锚对宿主
    /// `bd8a0`/insets、直发轨 `FUN_6f0a4cd0` 宿主矩形尺寸驱动，几何恒取
    /// 宿主帧矩形）。**禁用控件**（本帧或祖先在 `disabled` 集）换绑
    /// `ControlDisabledBackdrop` 面（原版=FUN_6f0be5a0 四态预建背板切显隐；
    /// 本层同几何面换绑承载——纹理组即差量；Pushed/MouseOverHighlight
    /// 两态沿留不消费）。面帧自身布局可解的罕见形由其自身走查发射（既有
    /// 通例），此处只补无布局面帧——防双重发射。
    fn control_backdrop_face_node(&mut self, id: FrameId) -> Option<&'b Node> {
        let arena = self.solver.arena;
        let disabled = frame_in_set(arena, id, self.disabled);
        let name = self
            .solver
            .node_of_frame(id)
            .and_then(|n| control_state_backdrop(n, disabled))
            .map(str::to_owned)?;
        let face_frame = arena
            .children(id)
            .into_iter()
            .find(|c| arena.body(*c).fdf_name.as_deref() == Some(name.as_str()))?;
        if self.solver.rect_of_frame(face_frame).is_some() {
            return None;
        }
        self.solver.node_of_frame(face_frame)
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
            // 轨边框九宫（E-0223②③④ 收口）；随后 CONTROL 族 ControlBackdrop
            // 绑定面（E-0223②：CBackdropFrame 槽11 覆写=先 CFrame 槽11 全行为
            // +背景片——绑定面随宿主绘制段发射）。
            if let Some(frame) = bounds.map(|r| layout_to_px(&r, &self.host)) {
                if let Some(node) = self.solver.node_of_frame(id) {
                    self.emit_backdrop(node, frame, inset, alpha, flip);
                }
                if let Some(face_node) = self.control_backdrop_face_node(id) {
                    self.emit_backdrop(face_node, frame, inset, alpha, flip);
                }
                // C2（E-0315 事实②）：CCheckBox 勾选高亮叠加（启用→CheckBoxCheckHighlight，
                // 禁用→CheckBoxDisabledCheckHighlight；SetAllPoints 填满控件矩形）。
                self.emit_checkbox_highlight(id, frame, inset, alpha, flip);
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

    fn emit_checkbox_highlight(
        &mut self,
        id: FrameId,
        frame: PxRect,
        inset: PxRect,
        alpha: f32,
        flip: bool,
    ) {
        let Some(widgets) = self.widgets else {
            return;
        };
        if !widgets.checked_frames.contains(&id) {
            return;
        }
        let arena = self.solver.arena;
        let disabled = frame_in_set(arena, id, self.disabled);
        let Some(node) = self.solver.node_of_frame(id) else {
            return;
        };
        let Some(hi_name) = checkbox_highlight_frame_name(node, disabled) else {
            return;
        };
        let hi_node = arena
            .children(id)
            .into_iter()
            .find(|c| arena.body(*c).fdf_name.as_deref() == Some(hi_name))
            .and_then(|c| self.solver.node_of_frame(c));
        let Some(hi_node) = hi_node else {
            return;
        };
        let Some(raw_path) = highlight_alpha_file(hi_node) else {
            return;
        };
        let Some(path) = self.decorate_path(hi_node, raw_path) else {
            return;
        };
        let Some(dst) = intersect_px(inset, frame) else {
            return;
        };
        let uv = if flip {
            flip_uv_gate([0.0, 0.0, 1.0, 1.0])
        } else {
            [0.0, 0.0, 1.0, 1.0]
        };
        let index = self.texture_index(&path, UI_TEXTURE_FLAGS_BASE);
        self.out.quads.push(DrawQuad {
            dst,
            uv,
            uv_corners: None,
            texture: index,
            color: [1.0; 4],
            frame_alpha: alpha,
            z: None,
        });
    }

    /// 发射主帧树之上的表单控件浮层（E-0315 C4/C5：光标、展开下拉菜单、确认暗幕）。
    fn emit_overlays(&mut self, w: &WidgetRenderOverlay<'_>, clip: PxRect) {
        if let Some(caret) = w.editbox_caret {
            if let Some(dst) = intersect_px(clip, caret) {
                let idx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: idx,
                    color: [1.0, 1.0, 1.0, 1.0],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
        if let Some(popup) = &w.open_popup {
            if let Some(dst) = intersect_px(clip, popup.menu_px) {
                let bg_idx = match popup.backdrop_tex.as_deref() {
                    Some(p) if !p.is_empty() => self.texture_index(p, UI_TEXTURE_FLAGS_BASE),
                    _ => self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE),
                };
                let bg_color = if popup.backdrop_tex.is_some() {
                    [1.0; 4]
                } else {
                    [0.08, 0.08, 0.12, 0.94]
                };
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: bg_idx,
                    color: bg_color,
                    frame_alpha: 1.0,
                    z: None,
                });
                if let Some(edge) = popup.edge_tex.as_deref().filter(|s| !s.is_empty()) {
                    let s = popup.corner_px.max(4.0);
                    for spec in backdrop_border_pieces(popup.menu_px, s, true, false) {
                        if let Some(edst) = intersect_px(clip, spec.dst) {
                            let idx = self.texture_index(edge, ui_texture_flags(true));
                            self.out.quads.push(DrawQuad {
                                dst: edst,
                                uv: spec.uv,
                                uv_corners: spec.uv_corners,
                                texture: idx,
                                color: [1.0; 4],
                                frame_alpha: 1.0,
                                z: None,
                            });
                        }
                    }
                }
                if let Some(hi) = popup.hover_index.and_then(|i| popup.item_px.get(i).copied()) {
                    if let Some(hdst) = intersect_px(clip, hi) {
                        let widx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
                        self.out.quads.push(DrawQuad {
                            dst: hdst,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            uv_corners: None,
                            texture: widx,
                            color: [0.22, 0.36, 0.62, 0.55],
                            frame_alpha: 1.0,
                            z: None,
                        });
                    }
                }
            }
        }
        // E-0317 C2：Skirmish MapListBox 可见行（选中底框 0x990000ff＋行图标 BLP）。
        for row in &w.map_list_rows {
            if row.selected {
                if let Some(dst) = intersect_px(clip, row.row_px) {
                    let widx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
                    self.out.quads.push(DrawQuad {
                        dst,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        uv_corners: None,
                        texture: widx,
                        color: row.sel_bg_color,
                        frame_alpha: 1.0,
                        z: None,
                    });
                }
            }
            if let Some(dst) = intersect_px(clip, row.icon_px) {
                let tidx = self.texture_index(row.icon_tex, UI_TEXTURE_FLAGS_BASE);
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: tidx,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
        // E-0317 C4：MapInfoPane 图标（AuthIcon / MaxPlayersIcon）。
        for ico in &w.map_info_icons {
            if let Some(dst) = intersect_px(clip, ico.dst_px) {
                let tidx = self.texture_index(ico.tex, UI_TEXTURE_FLAGS_BASE);
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: tidx,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
        if let Some(scrim_color) = w.confirm_scrim {
            let idx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
            self.out.quads.push(DrawQuad {
                dst: clip,
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture: idx,
                color: scrim_color,
                frame_alpha: 1.0,
                z: None,
            });
        }
    }
}
