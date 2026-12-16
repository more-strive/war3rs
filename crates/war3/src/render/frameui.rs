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
//! - **E-0216 事实④**（z 映射由 **E-0223 RENDER-EV-95 事实①②** 全链收口）：
//!   合成编排 `FUN_6f175550` 链 1 正交 `(0,+500)`（`FUN_6f0d30f0`）下层背景
//!   quad `z=500.0f`（[`LAYER_BACKDROP_Z`]）落 `z_ndc=+1, z_depth=1.0`；
//!   `CSimpleTop` 槽11 `FUN_6f0b7e50` 覆盖为链 2 `FUN_6f190000` `(-500,+500)`
//!   ＋列 2×−1 后，槽12 `FUN_6f0c0260` 发射 `z_engine=[CSimpleRegion+0x80]×(-500.0)`
//!   ⇒ `z_ndc=+[+0x80], z_depth=([+0x80]+1)/2`；常态 2D UI（`[+0x7c]&2==0`）
//!   置 `record[0]=0xf` 强关 bit2 ⇒ `GL_ALWAYS`（无视缺省 `1.0f`），与本层无深度
//!   缓冲严格等价；仅 3D 世界血条置 `[+0x7c]|=2`→`0xb`→`GL_LEQUAL`（架构沿留，
//!   `DrawQuad.z` 维持 `Option` 零行为改动）。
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
//!   FDF 子帧形态不承载布局）。Pushed/Disabled/DisabledPushed/MouseOverHighlight
//!   四态绑定已消费（E-0255 取证增补二 事实⑤：槽66 `FUN_6f0bf4f0` 四态选板
//!   {enabled∧¬pushed→+0x1bc/enabled∧pushed→+0x1c0/¬enabled∧¬pushed→+0x1c4/
//!   ¬enabled∧pushed→+0x1c8}＝绑定面同几何换绑承载；HIGHLIGHT 子帧=
//!   单 quad 填满宿主＋HighlightAlphaFile/HighlightAlphaMode ADD=3，
//!   门=enabled∧hover，事实④/⑤）。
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
//! 1. 守卫极性（**2026-12-11 定谳，MENU-FOCUS6-W R189**）：`&3/&0x20` 任一位置位
//!    → 跳过该帧整棵子树。`&3` 两位语义＝E-0325 增补十一事实㊵ 定谳：位0＝
//!    自隐藏位（slot52 隐 `or eax,1`／slot53 显 `and eax,~1`）、位1＝父隐藏
//!    继承位（attach 规则 `child.bit1=((parent.&3!=0))*2`，另两写方＝显式 setter
//!    `FUN_6f09d3a0`＋子链重写器 `FUN_6f099610`）⇒ `&3 != 0`＝本帧隐藏（自隐藏
//!    ∨父隐藏继承），**与本层守卫现值等价＝零行为改动**（位级模型与逐位断言＝
//!    [`visgate_e0325`]）；E-0059「位0 可见」极性勘正候选采纳（位0 置＝隐藏）。
//!    `&0x20`（位5 已绘制）极性沿 E-0059 原档，本层照录不另释。构造零值＝绘制。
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
use crate::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, UiScale, ANCHOR_SLOT_COUNT};
use crate::fdf::tree::{FrameTree, Node, NodeId};
use crate::render::texture::{ui_texture_flags, UI_TEXTURE_FLAGS_BASE, UI_TEXTURE_FLAGS_TILE_BITS};
use std::borrow::Cow;

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::render::frameui::* 经 re-export 路径零变） =====

pub mod backend;
pub mod border;
pub mod editbox;
pub mod editbox_scroll_e0334b;
pub mod fit_e0334;
pub mod glyph_real_e0334b;
pub mod listbox_highlight_e0334b;
pub mod popup_items;
pub mod text;
pub mod visgate_e0325;
pub mod widgets;

pub use backend::*;
pub use border::*;
pub use editbox::*;
pub use editbox_scroll_e0334b::*;
pub use fit_e0334::*;
pub use glyph_real_e0334b::*;
pub use listbox_highlight_e0334b::*;
pub use popup_items::*;
pub use text::*;
pub use visgate_e0325::*;
pub use widgets::*;

// ─────────────────────────
// 槽9 序常量（E-0216 ①）
// ─────────────────────────

// 2026-12-07 架构刀 R1：两个守卫掩码已下沉到无 `render` 门的 `fdf::frameflags`
// （`glue`/`menuflow` 消费它们，留在本层会让 `render` 名义可选、实际必选）。
// 此处保留 re-export，旧路径 `crate::render::frameui::SLOT9_GUARD_*` 零变。
pub use crate::fdf::frameflags::{SLOT9_GUARD_EXTRA_MASK, SLOT9_GUARD_VISIBLE_MASK};

/// 翻转门 u 位（this+0xb0 `&4`；须与 `&8` 同时置位，E-0216 ①/⑧）。
pub const SLOT9_FLIP_U_BIT: u32 = 4;
/// 翻转门 v 位（this+0xb0 `&8`）。
pub const SLOT9_FLIP_V_BIT: u32 = 8;
/// 层背景 quad z 锚（`FUN_6f0d30f0(…, 0.0f, 500.0f)`，E-0216 ④；RENDER-EV-95
/// 事实①② 闭式收口：链 1 `FUN_6f175550` 下 `z=500.0`→`z_ndc=+1, z_depth=1.0`；
/// `CSimpleTop` 槽11 `FUN_6f0b7e50` 切换链 2 `FUN_6f190000` 后，常态 2D UI 批经
/// `record[0]=0xf`→`GL_ALWAYS` 忽略 z，本常量供合成层消费方锚定）。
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

/// CSimpleTexture 面属性三读器（CAM-CONSOLE 2026-12-12；E-0333 (e) 沿留
/// 清单「Texture 语句（CSimpleTexture 族）」解封＋CAM-EV3 ⑦ 语料定谳：
/// ConsoleUI/ResourceBar/UpperButtonBar 三档 16 个 File 站＝帧定义声明侧，
/// DecorateFileNames 裸名链消费）。
///
/// - `File`（语料形 `File "ConsoleTexture01"`）——Texture 元素节点才有效。
pub fn texture_face_file(node: &Node) -> Option<&str> {
    if !matches!(
        node.kind,
        crate::fdf::tree::NodeKind::Element(crate::fdf::ElementKind::Texture)
    ) {
        return None;
    }
    node.properties
        .iter()
        .find(|p| p.name == "File")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

/// FDF `TexCoord` 四值的引擎分量序（HUD-CONSOLEFIX 2026-12-14，R329）。
///
/// 语料文法 `TexCoord left, right, top, bottom` 的四个分量**不是** `u0,v0,u1,v1`。
/// 两路在库证据对拍定谳（零新取证，零桥字节复核）：
///
/// - **解析侧**（E-0085 语义摘要 `evidence/summaries/e0085-value-semantics.txt`
///   §Sprite 块 c990 case：`0x1da 4f→+0x48/+0x50/+0x44/+0x4c`）——四分量
///   `raw[0..4]` 依次落 FDF Texture 节点：`raw[0]→+0x48`、`raw[1]→+0x50`、
///   `raw[2]→+0x44`、`raw[3]→+0x4c`；
/// - **消费侧**（E-0223 事实④⑦，装配体 `FUN_6f096610` 调 `FUN_6f0c0ef0(node+0x44)`，
///   raw `evidence/raw/out-20261113044727-e0223a-simpletexture-y7ca.json`）：
///   `p = node+0x44` ⇒ `p[0]=raw[2](v0)`、`p[1]=raw[0](u0)`、`p[2]=raw[3](v1)`、
///   `p[3]=raw[1](u1)`；`SetUVRect` 写 `+0xC4..+0xE0` 四角 `(u,v)` 对恰好对应
///   `FUN_6f0c0e60` 顶点序 `(TL, BL, TR, BR)` = `{(raw[0],raw[2]), (raw[0],raw[3]),
///   (raw[1],raw[2]), (raw[1],raw[3])}`，即 **`u ∈ [raw[0], raw[1]]`、
///   `v ∈ [raw[2], raw[3]]`**。
///
/// 语料自洽复核（`UI\FrameDef\UI\ConsoleUI.fdf` 生效档，sha16 `76a3208eef2cbfa8`）：
/// 顶带首面 `Width 0.256 Height 0.032 TexCoord 0, 1, 0, 0.125` ⇒ `u∈[0,1], v∈[0,0.125]`
/// （8:1 与 `0.256/0.032` 一致）；二面 `Width 0.087 TexCoord 0, 0.33984375, 0, 0.125`
/// （`0.087/0.256 = 0.33984375`）；底带 `Width 0.256 Height 0.176 TexCoord 0, 1, 0.3125, 1`
/// （`1 - 0.3125 = 0.6875 = 0.176/0.256`）；`UpperButtonBar.fdf` 四行纵堆
/// `u∈[0, 0.6640625] × v∈[0,0.172]/[0.25,0.422]/[0.5,0.672]/[0.75,0.922]` 全对合。
///
/// 旧读法（把 `[u0, u1, v0, v1]` 原样直灌 [`DrawQuad::uv`]）自 CAM-CONSOLE
/// 2026-12-12 起在库＝底带 `v0==v1==1.0` 整片拉成单行竖纹、顶带 `u0==u1==0.0`
/// 压成单列横纹（用户截图定址 2026-12-14）。
pub const TEXCOORD_FDF_ORDER: [usize; 4] = [0, 2, 1, 3];

/// `TexCoord left, right, top, bottom` UV 窗 → [`DrawQuad::uv`] 的 `[u0, v0, u1, v1]`
/// （缺席=全矩形）。分量重排依据见 [`TEXCOORD_FDF_ORDER`]。
pub fn texture_face_texcoord(node: &Node) -> Option<[f32; 4]> {
    let p = node.properties.iter().find(|p| p.name == "TexCoord")?;
    if p.values.len() != 4 {
        return None;
    }
    let mut raw = [0.0f32; 4];
    for (i, v) in p.values.iter().enumerate() {
        raw[i] = crate::fdf::value::value_float(v)? as f32;
    }
    Some([
        raw[TEXCOORD_FDF_ORDER[0]],
        raw[TEXCOORD_FDF_ORDER[1]],
        raw[TEXCOORD_FDF_ORDER[2]],
        raw[TEXCOORD_FDF_ORDER[3]],
    ])
}

/// `AlphaMode` 名 → 混合模式字节（E-0085⑤ 六名全表〔E-0100 收口〕：
/// `DISABLE`=0/`ALPHAKEY`=1/`BLEND`=2/`ADD`=3/`MODULATE`=4/`MODULATE2X`=5；
/// 缺席=DISABLE 0——CSimpleTexture 缺省不透明，E-0223⑤ 消费面语义）。
/// 控制台语料：ConsoleUI 九面=ALPHAKEY、UpperButtonBar Highlight=ADD、余=
/// 缺席（framedef_e0103：语料 AlphaMode 形 ∈ 四名域，MODULATE/MODULATE2X
/// 零声明——4/5 管线承载沿留走不透明臂，见
/// [`crate::render::frameui::backend`] FramePipeline 头注）。
pub fn texture_face_alpha_mode(node: &Node) -> u8 {
    node.properties
        .iter()
        .find(|p| p.name == "AlphaMode")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => match s.as_str() {
                "DISABLE" => Some(0),
                "ALPHAKEY" => Some(1),
                "BLEND" => Some(2),
                "ADD" => Some(3),
                "MODULATE" => Some(4),
                "MODULATE2X" => Some(5),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or(0)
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
/// 值取首个字符串字面。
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

/// CONTROL 族四态选板绑定名（E-0255 取证增补二 事实⑤：槽66 `FUN_6f0bf4f0`
/// 选板体全形——能力字 [this+0x1cc] 位 0x20 臂四象限 {enabled∧¬pushed→
/// [+0x1bc]=`ControlBackdrop`／enabled∧pushed→[+0x1c0]=`ControlPushedBackdrop`／
/// ¬enabled∧¬pushed→[+0x1c4]=`ControlDisabledBackdrop`／¬enabled∧pushed→
/// [+0x1c8]=`ControlDisabledPushedBackdrop`}；本层=同几何绑定面换绑承载，
/// 纹理组即差量）。值取首个字符串字面。
pub fn control_state_backdrop4(node: &Node, enabled: bool, pushed: bool) -> Option<&str> {
    let prop = match (enabled, pushed) {
        (true, false) => "ControlBackdrop",
        (true, true) => "ControlPushedBackdrop",
        (false, false) => "ControlDisabledBackdrop",
        (false, true) => "ControlDisabledPushedBackdrop",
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

/// 槽五绑定名读取（E-0255 取证增补二 事实⑤/取证增补一 槽五对合：STRSET
/// 第五槽 `ControlMouseOverHighlight`→HIGHLIGHT 型子帧〔0x12 型门↔型名
/// 对合〕；语料 `ControlMouseOverHighlight "ButtonMouseOverHighlightTemplate"`，
/// EscMenuButtonTemplate 全档——事实⑧）。值取首个字符串字面。
pub fn control_mouse_over_highlight(node: &Node) -> Option<&str> {
    node.properties
        .iter()
        .find(|p| p.name == "ControlMouseOverHighlight")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

/// HIGHLIGHT 面纹理名（`HighlightAlphaFile` attr 0x183；corpus 值=
/// `EscMenuButtonMouseOverHighlight` war3skins 裸键〔DecorateFileNames 装饰面，
/// E-0306 链〕——事实⑧）。值取首个字符串字面。
pub fn highlight_alpha_file(node: &Node) -> Option<&str> {
    node.properties
        .iter()
        .find(|p| p.name == "HighlightAlphaFile")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

/// `HighlightAlphaMode` 名→混合模式字节（E-0085⑤/E-0100 六名全表同源：
/// DISABLE=0/ALPHAKEY=1/BLEND=2/ADD=3/MODULATE=4/MODULATE2X=5；缺席=
/// DISABLE 0——语料 EscMenu 按钮高亮恒 `ADD`=3〔事实⑧〕）。与
/// [`texture_face_alpha_mode`] 同表不同属性名（HighlightAlphaMode 0x184）。
pub fn highlight_alpha_mode(node: &Node) -> u8 {
    node.properties
        .iter()
        .find(|p| p.name == "HighlightAlphaMode")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => match s.as_str() {
                "DISABLE" => Some(0),
                "ALPHAKEY" => Some(1),
                "BLEND" => Some(2),
                "ADD" => Some(3),
                "MODULATE" => Some(4),
                "MODULATE2X" => Some(5),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or(0)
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
/// 来源区分）；`frame_alpha` 忠实记录帧 face+0x60 值（E-0017）；`z` 为可选
/// z 锚（常态 2D 帧树 quad 保持 `None`——RENDER-EV-95 事实①② 已证常态 2D UI
/// `record[0]=0xf`→`GL_ALWAYS` 与无深度缓冲 painter 序严格等价，仅世界空间 3D
/// 血条走 `0xb→GL_LEQUAL` 架构沿留，见 [`crate::render::frameui::backend`]
/// FramePipeline 头注）。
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
/// 〔不透明，外部手构列表缺省〕——mode 2 的混合方程=RGB BLEND_SRC/DST 表
/// 档 2（SRC_ALPHA, ONE_MINUS_SRC_ALPHA）+α 通道覆盖累加（UI-BLEND-A-FIX-W：
/// 目标 α＝覆盖度，两段合成 RGB 等价充要条件）+alpha test ref 4/255〔E-0234
/// 六表族，`blend_pair_e0234`/`alpha_test_ref_e0234` 单源〕；mode 1
/// （ALPHAKEY）＝档 2 同因子对+ref 192/255 discard、mode 3（ADD）＝
/// (SRC_ALPHA, ONE) 加色+α 不贡献覆盖度（RENDER-EV-90-C 落码，管线承载见
/// backend）；mode 4/5（MODULATE/MODULATE2X）＝目的缓冲反馈乘架构不可达
/// ＝不透明臂沿留（e0223 消费注记九登记）；合成纯色载体
/// [`SOLID_WHITE_TEX_KEY`] 记产品内建档 [`SOLID_FILL_BLEND_MODE`]）。
/// 批链收口（RENDER-EV-84a 事实③④）：引擎批记录 +0x0C=AlphaMode 经 flush
/// 体 `FUN_6f0c0260` fmt 推导（色指针==0∨AlphaMode>1)?AlphaMode:2→设备
/// 槽38→predraw 施加＝本表 mode 消费面的引擎原语；mode 生产端面＝纹理
/// 不透明位派生 {0,2}∪FDF 显式 AlphaMode 0..5（FUN_6f0c0a90 直写批记录
/// +0x90）∪直发轨 BlendAll 布尔两档化 {false→0, true→2}（RENDER-EV-85
/// 事实③，E-0255 直写表）。
/// 池域与投影/布局根收口（RENDER-EV-92/93/94/95）：引擎 C++ 批/文本池族
/// （`CGxStringBatch`/`BATCHEDRENDERFONTDESC`/`CDataAllocator.cpp` 具名池
/// `0x6fbba1d0`/`.data` 七组 `TSExplicitList` 锚带/`STRINGVIEWMATRICES`
/// `0x6fbbd360`/关机链 `FUN_6f027700→6f174d50→6f175df0→6f0cf420`）为纯内存
/// 管理细节，与本层 `Vec` 承载正交；UI 投影 z 映射与 `record[0]` bit2 极性
/// 勘正见 [`crate::render::frameui::backend`] `FramePipeline` 头注；`(e′)`
/// `CLayoutFrame` 域收口见 `layout` 子模块头注。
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
///   0xFF（否则缺省 UI 全透明，与 E-0223② 默认白缺省路径矛盾）；`+0x88`
///   字节写方已由 RENDER-EV-87 事实③ 收口（`FUN_6f0b9db0` 直接写 `[this+0x88]`
///   并经 `+0xd8`/`+0x120` 链向子帧 vt 槽9 传播；`CFrame_sub` 槽5 `FUN_6f0a26b0`
///   见 EV-95 事实③），本层 float→字节桥维持 `round` 承载。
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

/// 合成纯色载体 [`SOLID_WHITE_TEX_KEY`] 的逐纹理绘制档（LMCREATE-W，2026-12-06）。**产品
/// 内建载体专用值，不在原版 `AlphaMode` 枚举域 `0..5` 内**（E-0085②/E-0100⑤：
/// `DISABLE=0/ALPHAKEY=1/BLEND=2/ADD=3/MODULATE=4/MODULATE2X=5`）——`DrawList::texture_modes`
/// 对该载体记此值，`FramePipeline` 据此选载体管线：
/// - **RGB**＝BLEND 档 2 同式 `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`＋alpha test ref 4/255
///   （E-0223⑤×E-0234 表对）——载体所承载的是 ARGB 半透色（行选中底框 `0x990000ff`
///   E-0317④、确认暗幕 `0xaa000000` E-0315⑤），半透明度在顶点色上，载荷不透明位
///   〔`append` 自载荷 α 定档的等价判据〕不表达其混合语义；
/// - **α 通道**＝覆盖累加 `(ONE, ONE_MINUS_SRC_ALPHA)`。产品为两段合成（UI 画入透明
///   目标，再经 `crate::render::quad` 的 `(ONE, ONE_MINUS_SRC_ALPHA)` 叠到场景）：与
///   原版单段 GL 的 RGB 结果相等的充要条件是目标 α＝覆盖度 `1−Π(1−a_k)`。沿档 2 单式
///   （α 自混 `a²+d(1−a)`）时半透纯色叠不透明底残留 `a−a²` 场景渗漏、叠空底只剩 `a²`
///   覆盖度。带纹理 BLEND quad 的同类渗漏已随 UI-BLEND-A-FIX-W 推广修闭——mode 2
///   α 通道同覆盖累加，载体档与档 2 的 blend 状态自此文全同（哨兵分派保留＝生产端
///   语义分层：载体=顶点色承载半透、档 2=载荷 α 承载半透；修前锚 α 自混 191/194/92
///   随锚重制退役）。α 因子定性精化（RENDER-EV-84a 事实⑤）：引擎真值=
///   glBlendFunc 非 separate 自混形（静态闭合）；覆盖累加＝两段合成架构
///   必要承载，非引擎同值承载。
pub const SOLID_FILL_BLEND_MODE: u8 = 0xff;

// ── 子模块注记：布局求值器与槽9 序遍历/发射 walker 各自成文件；槽9 常量、DrawList、颜色调制与像素矩形原语留根 ──
mod layout;
mod walk;

pub use layout::*;
pub use walk::*;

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
