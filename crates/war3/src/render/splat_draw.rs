//! 0xa0 叠层槽 → 绘制提交记录（E-0300 增补（SPLAT-EV）F／G／H 节＋增补十 A／B 设备态消费·
//! SPLAT-W3 层 7 首交付＋SPLAT-W4 全七站 19/3/8/17/4/7/21 补齐＋**SPLAT-W5 2026-12-08：
//! 采纳增补十五 §D.1 重大勘误＋解锁 GPU 栅格化 pass [`crate::render::splat_pass`]**；零新 REA job）。
//!
//! # 证据契约
//!
//! 本层把「已刷新的合法槽」（[`crate::render::terrain_cliff_fallback::FallbackObject`]，
//! 走查器 `FUN_6f7414b0` 帧前更新或站 21 单槽 `FUN_6f7373d0` 强刷完毕）转成**逐槽绘制提交记录**：
//! 位置／法线／UV／逐顶点色或常量色／纹理身份／索引＋设备态。GPU 栅格化执行面在
//! [`crate::render::splat_pass`]（消费注记十七①–⑤五缺口已由增补十五 §C 全部静态闭合）。
//!
//! | 面 | 式 | 锚 |
//! |---|---|---|
//! | 提交集合 | 前六站经 `FUN_6f737400(类号,子模式)`（站 19 `FUN_6f7378d0`／站 3·4 `FUN_6f737620`／站 8·17·7 直调）、站 21 单槽站经 `FUN_6f7373d0(idx)` 直调 `FUN_6f737310`（V6 发射序：格式 (0,3)→顶点流→`FUN_6f704950`→`FUN_6f0e3520(4)`→`FUN_6f0e3670`） | [`SplatDraw`] |
//! | 顶点流 | `VertexStream::fallback(count=[+0x54], per_vertex_color)`——色数 `[+0x84]==[+0x54]`⇒stride 4，否则 stride 0（勘误②） | [`SplatDraw::stream`] |
//! | 色带 | 逐顶点＝`[+0x88]` 色数组（`FUN_6f741330` 已填）；常量＝`FUN_6f7261d0` 出参（非影支 `[+0x48]` 直返；影支 `class==0` 按 D.1 重大勘误为 `FUN_6f63e110(slot.color, [CTerrain+0x2fc] ShadowImageColor)`，无链载 `edx`） | [`SplatColorBand`] |
//! | 设备态 | 类号表 `state=CLASS_STATE[类+6·bit9]`／`fmt=CLASS_FMT[类]`（0x6fa585a0／0x6fa585d0）；六位生效 `base&~record`（base=0x7f）＝bit0 Lighting／bit1 Fog／bit2 DepthFunc(LEQUAL·ALWAYS)／bit3 DepthMask／bit4 CullFace／bit5 DrawBuffer(BACK·FRONT) | [`SplatDeviceState`] |
//! | 混合／alpha | `FUN_6f704950(texobj,state,fmt)` 混合档 `ctx+0x3a0`＝`fmt`＝2 ⇒ `BLEND_TABLE[2]={SRC_ALPHA,ONE_MINUS_SRC_ALPHA}`＋`ALPHAREF_TABLE[2]=4`⇒`GL_GEQUAL(4×0x3b808081=0x3c808081)`；`glBlendEquation` 未导入⇒恒 `GL_FUNC_ADD` | [`SplatDeviceState::blend_src`] |
//! | 图元 | `FUN_6f0e3520(4,…)`⇒内部 mode 4⇒`GL_TRIANGLE_STRIP`；u16 索引 `[+0x94]` 数／`[+0x98]` 指 | [`SplatDeviceState::draw_mode`] |
//!
//! 六类生效态总表（增补十 B／增补十一 C；bit9 双行同值，全回退类一律禁深写）：
//! - `class 0`（影，站 3/4）／`class 1`（选圈，站 7）：`state=0x9` ⇒ **Lighting OFF／Fog ON／LEQUAL／DepthMask OFF／Cull ON／BACK**；
//! - `class 2/3/5`（标记，站 8/17；class 5 无专属层仅可由站 21 单槽绘）：`state=0xd` ⇒ **Lighting OFF／Fog ON／ALWAYS／DepthMask OFF／Cull ON／BACK**；
//! - `class 4`（UberSplat，站 19）：`state=0x8` ⇒ **Lighting ON／Fog ON／LEQUAL／DepthMask OFF／Cull ON／BACK**。

use crate::render::terrain_cliff_device::{VertexFormat, VertexStream};
use crate::render::terrain_cliff_fallback::constant_color::{
    constant_color, HOST_SHADOW_IMAGE_COLOR_OFFSET, SHADOW_IMAGE_COLOR_LOCAL,
};
use crate::render::terrain_cliff_fallback::{FallbackObject, SLOT_ACTIVE};
use crate::render::terrain_cliff_glstate::{
    fallback_class, FallbackClass, ALPHAREF_TABLE, BLEND_MODE_COUNT, BLEND_TABLE,
    FALLBACK_DRAW_MODE,
};
use crate::render::terrain_cliff_model::TextureKey;

/// 绘制流的常量色核（`FUN_6f7261d0`；值面见 [`crate::render::terrain_cliff_fallback::
/// constant_color`]）。
pub const FN_CONSTANT_COLOR: u32 = 0x6f72_61d0;
/// 回退绘制流（`FUN_6f737310`；V6 发射序）。
pub const FN_FALLBACK_DRAW: u32 = 0x6f73_7310;
/// 回退门（`FUN_6f737400`；槽过滤序）。
pub const FN_FALLBACK: u32 = 0x6f73_7400;
/// 顶点流格式 A／B 设体（`FUN_6f0e38e0`／`FUN_6f0e38d0`；格式 (0,3)）。
pub const FN_SET_FORMAT_A: u32 = 0x6f0e_38e0;
/// 顶点流格式 B 设体。
pub const FN_SET_FORMAT_B: u32 = 0x6f0e_38d0;
/// 顶点流发射（`FUN_6f0e35b0`；ECX=顶点数、EDX=位置指针）。
pub const FN_EMIT_STREAM: u32 = 0x6f0e_35b0;
/// 索引绘制（`FUN_6f0e3520(mode=4)`⇒`GL_TRIANGLE_STRIP`）。
pub const FN_DRAW_INDEXED_RAW: u32 = 0x6f0e_3520;
/// 结束批发射（`FUN_6f0e3670`）。
pub const FN_END_BATCH: u32 = 0x6f0e_3670;
/// 纹理绑定（`FUN_6f704950(值,EDX=state,fmt)`）。
pub const FN_BIND_TEXTURE: u32 = 0x6f70_4950;
/// 类号 state 表基址（两行×6 类）。
pub const CLASS_STATE_VA: u32 = 0x6fa5_85a0;
/// 类号 fmt 表基址。
pub const CLASS_FMT_VA: u32 = 0x6fa5_85d0;
/// 混合 SRC 因子表基址（6 项）。
pub const BLEND_SRC_VA: u32 = 0x6fb6_6c30;
/// 混合 DST 因子表基址（6 项）。
pub const BLEND_DST_VA: u32 = 0x6fb6_6c48;
/// alpha 参考表基址（6 项）。
pub const ALPHAREF_VA: u32 = 0x6fb6_6618;
/// `[CTerrain+0x2fc]` 字段偏移（`[FogOfWar] ShadowImageColor`，`FUN_6f7261d0` 影支第二操作数；
/// E-0300 增补十五 §D.1 正名，旧名 `HOST_FOG_COLOR_OFFSET` 同步重命名）。
pub const HOST_SHADOW_COLOR_OFFSET: u32 = HOST_SHADOW_IMAGE_COLOR_OFFSET;

/// 色带（`FUN_6f737310` 色分支）：逐顶点 stride 4／单常量色 stride 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatColorBand {
    /// 逐顶点色：`[+0x84]==[+0x54]`（色数==顶点数）⇒ `[+0x88]` 色数组、stride 4。
    PerVertex,
    /// 单常量色：`FUN_6f7261d0` 出参（非影支 `[+0x48]` 直返；影支雾乘）、stride 0。
    Constant(u32),
}

impl SplatColorBand {
    /// 设备侧色步长（4／0）。
    pub const fn stride(self) -> u32 {
        match self {
            Self::PerVertex => 4,
            Self::Constant(_) => 0,
        }
    }
}

/// 提交被跳过的原因（结构化；不静默造提交）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatSkipReason {
    /// `f&1`（active）未置——空槽/已释放槽。
    Inactive,
    /// 类号越表或 bit9 非 0／1（`fallback_class` 无值）。
    ClassStateUnmapped,
    /// `+0x4c==0`：纹理未装（`FUN_6f73ca20` 装载败；active 槽契约上不可达）。
    TextureMissing,
    /// 顶点数或索引数为 0（未跑索引体／空几何）。
    GeometryEmpty,
    /// 数组长度与计数不符（`+0x54`／`+0x94` 与三数组/u16 索引不等）。
    GeometryInconsistent,
}

/// 跳过的站槽记录（帧入口可断言「空槽跳过」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplatDrawSkip {
    /// 帧层号（`SplatStation::layer`）。
    pub layer: u8,
    /// 槽下标（`ctx+0x2cc` 数组序）。
    pub slot: usize,
    /// 原因。
    pub reason: SplatSkipReason,
}

/// 常量色支的显式输入（`FUN_6f7261d0` 影支第二操作数 `[CTerrain+0x2fc]`；E-0300 增补十五
/// §D.1 重大勘误采纳：退役虚假 `chain_edx` 字段并把 `fog_color` 正名为 `shadow_image_color`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplatColorInputs {
    /// `[CTerrain+0x2fc]`＝`UI\MiscData.txt` `[FogOfWar] ShadowImageColor`（基准语料 `0xaa00_0000`）。
    pub shadow_image_color: u32,
}

impl SplatColorInputs {
    /// 基准语料 `[FogOfWar] ShadowImageColor = 170,0,0,0`（`0xaa00_0000`）。
    pub const LOCAL_MISCDATA: Self = Self {
        shadow_image_color: SHADOW_IMAGE_COLOR_LOCAL,
    };

    /// 以显式 `shadow_image_color` 构造。
    pub const fn new(shadow_image_color: u32) -> Self {
        Self { shadow_image_color }
    }
}

impl Default for SplatColorInputs {
    /// 缺省＝0（**不**代表引擎值；基准语料请用 [`Self::LOCAL_MISCDATA`] 或显式给值）。
    fn default() -> Self {
        Self {
            shadow_image_color: 0,
        }
    }
}

/// 回退绘制的设备态（只装已核证条件；采样面不在内——见模块头「未闭状态」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplatDeviceState {
    /// `CLASS_STATE[类+6·bit9]`（绑定块 record 掩码）。
    pub state: u32,
    /// `CLASS_FMT[类]`（`FUN_6f704950` 第三实参＝混合档，回退六类全 2）。
    pub fmt: u32,
    /// `ctx+0x3a0` 混合档（回退路＝2，同 `fmt`）。
    pub blend: u32,
    /// 内部图元 mode（`FUN_6f0e3520(4)`⇒`GL_TRIANGLE_STRIP`）。
    pub draw_mode: u32,
    /// bit0 生效：`GL_LIGHTING`。
    pub lighting: bool,
    /// bit1 生效：`GL_FOG`。
    pub fog: bool,
    /// bit2 生效：`true`⇒`glDepthFunc(GL_LEQUAL)`／`false`⇒`GL_ALWAYS`。
    pub depth_lequal: bool,
    /// bit3 生效：`glDepthMask`（class 0/1/2/3/4/5 回退一律 `false`）。
    pub depth_write: bool,
    /// bit4 生效：`GL_CULL_FACE`。
    pub cull_face: bool,
    /// bit5 生效：`true`⇒`GL_BACK`／`false`⇒`GL_FRONT`。
    pub draw_buffer_back: bool,
    /// `BLEND_TABLE[blend].0`（`GL_SRC_ALPHA` 等）。
    pub blend_src: u32,
    /// `BLEND_TABLE[blend].1`（`GL_ONE_MINUS_SRC_ALPHA` 等）。
    pub blend_dst: u32,
    /// `ALPHAREF_TABLE[blend]`（`glAlphaFunc(GL_GEQUAL, α/255)` 的 α）。
    pub alpha_ref: u8,
}

impl SplatDeviceState {
    /// 由类号表取值（`fallback_class` 出参）装态：`FUN_6f704950(tex, state, fmt)` 的 `fmt`
    /// 即混合档（`CLASS_FMT` 六类全 2＝`FALLBACK_BLEND_MODE`）；`fmt` 越表＝`None`。
    pub fn from_class(class: FallbackClass) -> Option<Self> {
        let fmt = class.fmt;
        if fmt as usize >= BLEND_MODE_COUNT {
            return None;
        }
        let blend = fmt;
        let (blend_src, blend_dst) = *BLEND_TABLE.get(blend as usize)?;
        Some(Self {
            state: class.state,
            fmt,
            blend,
            draw_mode: FALLBACK_DRAW_MODE,
            lighting: class.bits[0],
            fog: class.bits[1],
            depth_lequal: class.bits[2],
            depth_write: class.bits[3],
            cull_face: class.bits[4],
            draw_buffer_back: class.bits[5],
            blend_src,
            blend_dst,
            alpha_ref: *ALPHAREF_TABLE.get(blend as usize)?,
        })
    }
}

/// 逐槽绘制提交（几何按借用面给——GPU 资源归调用方持有，本层只组合）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplatDraw<'a> {
    /// 帧层号（`SplatStation::layer`：19/3/8/17/4/7/21）。
    pub layer: u8,
    /// 槽下标（`ctx+0x2cc` 数组序＝引擎逐槽序）。
    pub slot: usize,
    /// 类号（`+0`）。
    pub class: u32,
    /// 纹理身份（`+0x4c` 对象键）。
    pub texture: &'a TextureKey,
    /// 设备态（深度／混合／图元；采样面未闭不在内）。
    pub device: SplatDeviceState,
    /// 顶点流格式（`FUN_6f0e38e0(0)`＋`FUN_6f0e38d0(3)`）。
    pub vertex_format: VertexFormat,
    /// 顶点流实参（count＝`[+0x54]`、步长族；色步长随色带）。
    pub stream: VertexStream,
    /// 色带选择。
    pub color_band: SplatColorBand,
    /// 位置（`+0x58`，12B/顶点，世界坐标）。
    pub positions: &'a [[f32; 3]],
    /// 法线（`+0x68`，12B/顶点）。
    pub normals: &'a [[f32; 3]],
    /// UV0（`+0x78`，8B/顶点）。
    pub uvs: &'a [[f32; 2]],
    /// 逐顶点色（`+0x88`；常量色支＝空片）。
    pub vertex_colors: &'a [u32],
    /// u16 索引（`+0x98`，数＝`[+0x94]`）。
    pub indices: &'a [u16],
}

impl<'a> SplatDraw<'a> {
    /// 由槽记录装提交（`FUN_6f737310` 的实参面）：active／类号表／纹理／几何四道合法性
    /// 前置检——不合法＝[`SplatSkipReason`]，不静默造空提交。
    pub fn from_slot(
        layer: u8,
        slot: usize,
        obj: &'a FallbackObject,
        colors: SplatColorInputs,
    ) -> Result<Self, SplatSkipReason> {
        if obj.flags & SLOT_ACTIVE == 0 {
            return Err(SplatSkipReason::Inactive);
        }
        let class =
            fallback_class(obj.class, obj.bit9()).ok_or(SplatSkipReason::ClassStateUnmapped)?;
        let device =
            SplatDeviceState::from_class(class).ok_or(SplatSkipReason::ClassStateUnmapped)?;
        let texture = obj
            .texture
            .as_ref()
            .ok_or(SplatSkipReason::TextureMissing)?;
        if obj.vertex_count == 0 || obj.index_count == 0 {
            return Err(SplatSkipReason::GeometryEmpty);
        }
        let nv = obj.vertex_count as usize;
        if obj.positions.len() != nv
            || obj.normals.len() != nv
            || obj.uvs.len() != nv
            || obj.indices.len() != obj.index_count as usize
        {
            return Err(SplatSkipReason::GeometryInconsistent);
        }
        let per_vertex = obj.per_vertex_color();
        if per_vertex && obj.vertex_colors.len() != nv {
            return Err(SplatSkipReason::GeometryInconsistent);
        }
        let color_band = if per_vertex {
            SplatColorBand::PerVertex
        } else {
            SplatColorBand::Constant(constant_color(
                obj.color,
                obj.class,
                colors.shadow_image_color,
            ))
        };
        Ok(Self {
            layer,
            slot,
            class: obj.class,
            texture,
            device,
            vertex_format: VertexFormat::FALLBACK,
            stream: VertexStream::fallback(obj.vertex_count, per_vertex),
            color_band,
            positions: &obj.positions,
            normals: &obj.normals,
            uvs: &obj.uvs,
            vertex_colors: &obj.vertex_colors,
            indices: &obj.indices,
        })
    }

    /// 顶点数（＝`stream.count`）。
    pub const fn vertex_count(&self) -> u32 {
        self.stream.count
    }

    /// 索引数（`[+0x94]`）。
    pub fn index_count(&self) -> usize {
        self.indices.len()
    }

    /// 拥有型摘要（帧结果面用；纹理身份克隆）。
    pub fn summary(&self) -> SplatDrawSummary {
        SplatDrawSummary {
            layer: self.layer,
            slot: self.slot,
            class: self.class,
            vertex_count: self.vertex_count(),
            index_count: self.indices.len() as u32,
            color_band: self.color_band,
            texture: self.texture.clone(),
            device: self.device,
            vertex_format: self.vertex_format,
        }
    }
}

/// 提交摘要（`FrameOutcome` 携带的拥有型记录：层号／槽序／几何计数／色带／纹理身份／设备态）。
#[derive(Debug, Clone, PartialEq)]
pub struct SplatDrawSummary {
    /// 帧层号。
    pub layer: u8,
    /// 槽下标。
    pub slot: usize,
    /// 类号。
    pub class: u32,
    /// 顶点数（`[+0x54]`）。
    pub vertex_count: u32,
    /// 索引数（`[+0x94]`）。
    pub index_count: u32,
    /// 色带选择（逐顶点／常量值）。
    pub color_band: SplatColorBand,
    /// 纹理身份。
    pub texture: TextureKey,
    /// 设备态。
    pub device: SplatDeviceState,
    /// 顶点流格式。
    pub vertex_format: VertexFormat,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::terrain_cliff_fallback::{
        index_body, CLASS_MARKER_2, CLASS_MARKER_3, CLASS_MARKER_5, CLASS_SELECTION_CIRCLE,
        CLASS_SHADOW, CLASS_UBERSPLAT, SLOT_SUB200,
    };
    use crate::render::terrain_cliff_glstate::FALLBACK_BLEND_MODE;

    fn slot(class: u32) -> FallbackObject {
        let mut s = FallbackObject {
            class,
            flags: SLOT_ACTIVE,
            texture: Some(TextureKey::DefaultBucket),
            color: 0x0102_0304,
            ..FallbackObject::default()
        };
        index_body::build(&mut s);
        s
    }

    /// class 1 设备态（`state=0x9`）：Lighting OFF／Fog ON／LEQUAL／DepthMask OFF／Cull ON／BACK。
    #[test]
    fn class1_device_state() {
        let s = slot(CLASS_SELECTION_CIRCLE);
        let d = SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).expect("合法槽");
        assert_eq!((d.device.state, d.device.fmt, d.device.blend), (0x9, 2, 2));
        assert!(!d.device.lighting, "bit0 生效＝0（Lighting 关）");
        assert!(d.device.fog, "bit1 生效＝1（Fog 开）");
        assert!(d.device.depth_lequal, "bit2 生效＝1（LEQUAL）");
        assert!(!d.device.depth_write, "bit3 生效＝0（禁深写）");
        assert!(d.device.cull_face, "bit4 生效＝1（Cull 开）");
        assert!(d.device.draw_buffer_back, "bit5 生效＝1（BACK）");
        assert_eq!((d.device.blend_src, d.device.blend_dst), (0x302, 0x303));
        assert_eq!(d.device.alpha_ref, 4, "ALPHAREF_TABLE[2]=4 ⇒ GEQUAL(4/255)");
        assert_eq!(d.device.draw_mode, 4, "内部 mode 4 ⇒ GL_TRIANGLE_STRIP");
        assert_eq!(d.vertex_format, VertexFormat::FALLBACK);
    }

    /// 全六类（class 0..=5 × bit9 ∈ {0,1}）设备态与影/非影常量色分支（增补十 A/B＋V6b）。
    #[test]
    fn all_six_classes_device_state_and_color_branch() {
        let expected: [(u32, u32, bool, bool); 6] = [
            (CLASS_SHADOW, 0x9, false, true),           // class 0：影
            (CLASS_SELECTION_CIRCLE, 0x9, false, true), // class 1：选圈
            (CLASS_MARKER_2, 0xd, false, false),        // class 2：ALWAYS
            (CLASS_MARKER_3, 0xd, false, false),        // class 3：ALWAYS
            (CLASS_UBERSPLAT, 0x8, true, true),         // class 4：UberSplat Lighting ON
            (CLASS_MARKER_5, 0xd, false, false),        // class 5：ALWAYS
        ];
        let colors = SplatColorInputs::new(0xff80_8080);
        for &(class, state, lighting, depth_lequal) in &expected {
            for bit9 in [false, true] {
                let mut s = slot(class);
                s.color = 0xff00_00ff;
                if bit9 {
                    s.flags |= SLOT_SUB200;
                }
                let d = SplatDraw::from_slot(21, 0, &s, colors).expect("六类均合法");
                assert_eq!(d.class, class);
                assert_eq!(d.device.state, state, "class {class} bit9={bit9}");
                assert_eq!(d.device.fmt, FALLBACK_BLEND_MODE);
                assert_eq!(d.device.blend, FALLBACK_BLEND_MODE);
                assert_eq!(d.device.lighting, lighting, "class {class} Lighting");
                assert!(d.device.fog, "class {class} Fog ON");
                assert_eq!(
                    d.device.depth_lequal, depth_lequal,
                    "class {class} DepthFunc"
                );
                assert!(!d.device.depth_write, "回退全六类一律禁深写");
                assert!(d.device.cull_face && d.device.draw_buffer_back);
                assert_eq!((d.device.blend_src, d.device.blend_dst), (0x302, 0x303));
                assert_eq!(d.device.alpha_ref, 4);
                assert_eq!(d.device.draw_mode, 4);
                let want_color = if class == CLASS_SHADOW {
                    // D.1 勘误＋V6b/E9：imageType==0 影支走 slot.color × shadow_image_color
                    0xff00_0080
                } else {
                    0xff00_00ff
                };
                assert_eq!(
                    d.color_band,
                    SplatColorBand::Constant(want_color),
                    "class {class} 常量色支"
                );
            }
        }
        // E9 语料 ShadowImageColor=0xaa000000 对拍
        let mut sh = slot(CLASS_SHADOW);
        sh.color = 0xff80_4020;
        let d_e9 = SplatDraw::from_slot(3, 0, &sh, SplatColorInputs::LOCAL_MISCDATA).unwrap();
        assert_eq!(d_e9.color_band, SplatColorBand::Constant(0xaa00_0000));
    }

    /// 色带两向：色数==顶点数⇒逐顶点；否则常量＝`[+0x48]` 直返（class 1 非影支）。
    #[test]
    fn color_band_two_ways() {
        let mut s = slot(CLASS_SELECTION_CIRCLE);
        let d = SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).expect("合法槽");
        assert_eq!(d.color_band, SplatColorBand::Constant(0x0102_0304));
        assert_eq!(d.stream.color_stride, 0);
        s.color_count = s.vertex_count;
        s.vertex_colors = vec![0x1122_3344; s.vertex_count as usize];
        let d = SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).expect("合法槽");
        assert_eq!(d.color_band, SplatColorBand::PerVertex);
        assert_eq!(d.stream.color_stride, 4);
        assert_eq!(d.vertex_colors.len(), s.vertex_count as usize);
    }

    /// 四道跳过面（active／类号表／纹理／几何）。
    #[test]
    fn skip_reasons() {
        let mut s = slot(CLASS_SELECTION_CIRCLE);
        s.flags = 0;
        assert_eq!(
            SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).unwrap_err(),
            SplatSkipReason::Inactive
        );
        let s = slot(7);
        assert_eq!(
            SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).unwrap_err(),
            SplatSkipReason::ClassStateUnmapped
        );
        let mut s = slot(CLASS_SELECTION_CIRCLE);
        s.texture = None;
        assert_eq!(
            SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).unwrap_err(),
            SplatSkipReason::TextureMissing
        );
        let mut s = slot(CLASS_SELECTION_CIRCLE);
        s.index_count = 0;
        s.indices.clear();
        assert_eq!(
            SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).unwrap_err(),
            SplatSkipReason::GeometryEmpty
        );
        let mut s = slot(CLASS_SELECTION_CIRCLE);
        s.indices.pop();
        assert_eq!(
            SplatDraw::from_slot(7, 0, &s, SplatColorInputs::default()).unwrap_err(),
            SplatSkipReason::GeometryInconsistent
        );
    }
}
