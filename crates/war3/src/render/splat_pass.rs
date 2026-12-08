//! 0xa0 叠层 GPU 栅格化 pass（E-0300 增补十五 SPLAT-EV2 §C／§E 契约 S-EV2-3 消费·
//! w44㉞ SPLAT-W5 写码窗；零新 REA job）。
//!
//! # 证据契约（`docs/evidence/e0300.md` 增补十五 §C；摘要 `e0300-splat-ev-{static,emu}.txt` C1–C5／E5–E10）
//!
//! 消费注记十七①–⑤五缺口全部静态闭合，本模块落地对应的 wgpu 栅格化管线与纯语义核：
//!
//! | 缺口 | 原版实证（E5–E10） | 本模块承载 |
//! |---|---|---|
//! | ① 采样 wrap/clamp | `FUN_6f73ca20` 非 class 4 `flags&0x3f=0x01`（`LINEAR/LINEAR` 无 mip）、class 4 `0x02`（`LINEAR/LINEAR_MIPMAP_NEAREST` 全 mip）、六类双轴 `GL_CLAMP_TO_EDGE (0x812f)`；`FUN_6f1964a0` 缓存键仅比低 6 位忽略高 26 位栈残值；class 0 拼 `ReplaceableTextures\Shadows\` | [`splat_texture_flags`]·[`splat_texture_path`]·[`splat_texture_cache_flags_match`]·[`splat_sampler_descriptor`] |
//! | ② 纹理单元模式 | 绑定块 `0x6fbedb08` unit 0 mode 恒 1、unit 1 零引用；`FUN_6f0eb230` 恒发 unit 0 `GL_MODULATE (0x2100)`、关 unit 1 | 着色器单纹 `clamp(lit * texel, 0, 1)` |
//! | ③ 逐顶点色 GL 形 | `FUN_6f0f1370` 格式 (0,3) → `FUN_6f0f12f0`：`glColorPointer(4, UNSIGNED_BYTE=0x1401, 0)` + `GL_COLOR_MATERIAL(GL_FRONT_AND_BACK=0x408, GL_AMBIENT_AND_DIFFUSE=0x1602)`（唯一站 `0x6f0ea9f0`）＋小端 `0xAARRGGBB` (`[B,G,R,A]`) 洗牌为 `[R,G,B,A]`（stride=4 逐点 / stride=0 单常量铺满）；`glDrawElements(GL_TRIANGLE_STRIP, u16)` | 顶点 36B `{pos3f, norm3f, Unorm8x4, uv2f}`·[`bgra_dword_to_rgba_bytes`]·[`pack_splat_vertices`]；class 4 Lighting ON 走场景灯 |
//! | ④ 硬件 `GL_FOG` | `CWorldFrameWar3+0x334` `CFog`←`[TerrainZFog]`（`Style=0, Start=3000, End=5000, Density=0.5, Color=255,0,0,0`）／w3i／`SetTerrainFogEx` → `FUN_6f0eac20` 差量同步（`GL_LINEAR=0x2601`／`GL_EXP=0x800`／`GL_EXP2=0x801`，`inv255=0x3b808081`） | 复用 [`SceneFog`] 于 `MODULATE` 后仅混 RGB·[`GlFogSync`]·[`TERRAIN_ZFOG_LOCAL`] |
//! | ⑤ alpha test & blend | `FUN_6f0eb230` `GL_ALPHA_TEST` + `GL_GEQUAL(0x206, 4×0x3b808081 = 0x3c808081)`；`glBlendEquation`/`glBlendFuncSeparate` 未导入恒 `(SrcAlpha, OneMinusSrcAlpha, Add)`；全类 `DepthMask OFF`（class 0/1/4 `LEQUAL`，class 2/3/5 `ALWAYS`） | 片元 `if (alpha < f32::from_bits(0x3c80_8081)) { discard; }` ＋硬件 Blend/Depth 状态 |
//!
//! # 边界（如实）
//!
//! - 叠层网格退化首点（[`crate::render::terrain_cliff_fallback::index_body::indices`]）使全部非退化
//!   三角形在 Z-up 俯视右手系下绕序为逆时针 CCW，与 `FrontFace::Ccw` + `Face::Back` 精确闭合。
//! - 缺失 `GL_EXT_texture_edge_clamp` 老驱动回退 `GL_CLAMP`（wgpu 仅 `ClampToEdge`）归增补十五 §F
//!   可选他机对照，不作首版阻塞。

use std::borrow::Cow;

use crate::render::model3d::Mat4;
use crate::render::model_shading::{
    select_lights_e0304, vertex_light_e0304, EngineLight, LightKind, SceneFog,
    ATTEN_QUADRATIC_E0304, LIGHT_CAP_E0304,
};
use crate::render::splat_draw::{SplatColorBand, SplatDraw};
use crate::render::terrain_cliff_fallback::{CLASS_SHADOW, CLASS_UBERSPLAT};
use crate::render::terrain_cliff_model::TextureKey;
use crate::render::wgpu;

// ── 地址与 GL 常量锚（static C1–C5／E5–E10） ──

/// `FUN_6f1964a0`（纹理缓存键比较：仅测低 6 位 `0x03/0x04/0x08/0x10/0x20`，忽略高 26 位）。
pub const FN_TEX_CACHE_LOOKUP: u32 = 0x6f19_64a0;
/// `FUN_6f0e5220`（已绑纹理脏检查门，29 条；E6a）。
pub const FN_BOUND_TEX_DIRTY_CHECK: u32 = 0x6f0e_5220;
/// `FUN_6f0eb230`（纹理单元／混合／alpha test GL 发射体，102 条；E6b）。
pub const FN_GL_STATE_COMMIT: u32 = 0x6f0e_b230;
/// `FUN_6f0f12f0`（格式 3 顶点色 BGRA→RGBA 洗牌＋`glColorPointer`＋`GL_COLOR_MATERIAL`，39 条；E7）。
pub const FN_VERTEX_COLOR_SHUFFLE: u32 = 0x6f0f_12f0;
/// `glColorMaterial` 全镜像唯一调用站（固定 `(GL_FRONT_AND_BACK, GL_AMBIENT_AND_DIFFUSE)`；C3）。
pub const FN_GL_COLOR_MATERIAL_SITE: u32 = 0x6f0e_a9f0;
/// `FUN_6f0eac20`（硬件 `GL_FOG` 差量同步体；E10）。
pub const FN_GL_FOG_SYNC: u32 = 0x6f0e_ac20;
/// `FUN_6f36c390`（对局 `CFog` 自 `[TerrainZFog]` 初始化／复位；C4a）。
pub const FN_TERRAIN_FOG_INIT: u32 = 0x6f36_c390;
/// `FUN_6f36d9b0`（对局 `CFog` 覆盖口：w3i `0x6f366eb5`／JASS `SetTerrainFogEx` `0x6f1f6c4f`；C4a）。
pub const FN_TERRAIN_FOG_OVERRIDE: u32 = 0x6f36_d9b0;

/// 纹理缓存键比较低 6 位掩码（`FUN_6f1964a0`）。
pub const TEX_CACHE_FLAGS_MASK: u32 = 0x3f;
/// 非 class 4 叠层纹理 flags 低 6 位（`LINEAR/LINEAR` 单层无 mip，双轴 `CLAMP_TO_EDGE`；E5a）。
pub const SPLAT_TEX_FLAGS_NON_UBER: u8 = 0x01;
/// class 4 UberSplat 纹理 flags 低 6 位（`LINEAR/LINEAR_MIPMAP_NEAREST` 全 mip，双轴 `CLAMP_TO_EDGE`；E5a）。
pub const SPLAT_TEX_FLAGS_UBERSPLAT: u8 = 0x02;
/// class 0（影）纹理前缀（`@0x6fa5919c`；E5a）。
pub const SHADOW_TEX_PREFIX: &str = "ReplaceableTextures\\Shadows\\";

/// `GL_CLAMP_TO_EDGE`（`0x812f`）。
pub const GL_CLAMP_TO_EDGE: u32 = 0x812f;
/// `GL_LINEAR_MIPMAP_NEAREST`（`0x2701`）。
pub const GL_LINEAR_MIPMAP_NEAREST: u32 = 0x2701;
/// `GL_MODULATE`（`0x2100`；E6b）。
pub const GL_MODULATE: u32 = 0x2100;
/// `GL_GEQUAL`（`0x206`；E6b）。
pub const GL_GEQUAL: u32 = 0x0206;
/// `GL_FRONT_AND_BACK`（`0x408`；`glColorMaterial` 唯一站）。
pub const GL_FRONT_AND_BACK: u32 = 0x0408;
/// `GL_AMBIENT_AND_DIFFUSE`（`0x1602`；`glColorMaterial` 唯一站）。
pub const GL_AMBIENT_AND_DIFFUSE: u32 = 0x1602;
/// `GL_LINEAR`（`0x2601`；雾模式表 `0x6fb66c60[0]`）。
pub const GL_FOG_MODE_LINEAR: u32 = 0x2601;
/// `GL_EXP`（`0x800`；雾模式表 `0x6fb66c60[1]`）。
pub const GL_FOG_MODE_EXP: u32 = 0x0800;
/// `GL_EXP2`（`0x801`；雾模式表 `0x6fb66c60[2]`）。
pub const GL_FOG_MODE_EXP2: u32 = 0x0801;
/// 硬件雾模式表 `0x6fb66c60` 四项（static C4a）。
pub const GL_FOG_MODE_TABLE: [u32; 4] = [0x2601, 0x0800, 0x0801, 0x0007];

/// `1/255` 原版单精度常量 `[0x6f95fa08]`＝`0x3b80_8081`（C5／E10）。
pub const INV255_BITS: u32 = 0x3b80_8081;
/// `ALPHAREF_TABLE[2]=4 × 0x3b808081`＝`0x3c80_8081`（E6b／C5：`GL_GEQUAL` 阈值）。
pub const SPLAT_ALPHA_REF_BITS: u32 = 0x3c80_8081;
/// `SPLAT_ALPHA_REF` 浮点值（`f32::from_bits(0x3c80_8081)`）。
pub const SPLAT_ALPHA_REF: f32 = f32::from_bits(SPLAT_ALPHA_REF_BITS);

/// 叠层顶点步长（字节）：`pos3f(12) + norm3f(12) + color_rgba8(4) + uv2f(8) = 36`。
pub const SPLAT_VERTEX_STRIDE: u64 = 36;
/// 每 draw uniform 有效负载（字节：mat4 64 + 3×vec4 48 + 8×GpuLight 384 = 496）。
const DRAW_UNIFORM_BYTES: usize = 496;
/// 每 draw dynamic uniform 步长（256B 对齐倍数 → 512B）。
const DRAW_UNIFORM_STRIDE: u64 = 512;

/// 基准语料 `UI\MiscData.txt` `[TerrainZFog]` 缺省场景雾（`Style=0, Start=3000, End=5000,
/// Density=0.5, Color=255,0,0,0`；增补十五 §C4a）。
pub const TERRAIN_ZFOG_LOCAL: SceneFog = SceneFog {
    mode: 0,
    start: 3000.0,
    end: 5000.0,
    density: 0.5,
    color: [0.0, 0.0, 0.0],
};

// ── 纯语义函数（E5–E10 机械对拍面） ──

/// `FUN_6f73ca20` 纹理 flags 低 6 位（E5a）：class 4 UberSplat → `0x02`（全 mip），其余 5 类 → `0x01`（单层）。
#[inline]
pub const fn splat_texture_flags(class: u32) -> u8 {
    if class == CLASS_UBERSPLAT {
        SPLAT_TEX_FLAGS_UBERSPLAT
    } else {
        SPLAT_TEX_FLAGS_NON_UBER
    }
}

/// `FUN_6f73ca20` 纹理路径（E5a）：class 0 拼 `ReplaceableTextures\Shadows\`，其余原样。
pub fn splat_texture_path(class: u32, file: &str) -> String {
    if class == CLASS_SHADOW {
        format!("{SHADOW_TEX_PREFIX}{file}")
    } else {
        file.to_string()
    }
}

/// `FUN_6f1964a0` 纹理缓存键标志匹配（E5b）：仅比较低 6 位（`0x3f`），高 26 位栈残值零影响。
#[inline]
pub const fn splat_texture_cache_flags_match(lhs: u32, rhs: u32) -> bool {
    (lhs & TEX_CACHE_FLAGS_MASK) == (rhs & TEX_CACHE_FLAGS_MASK)
}

/// 叠层采样器描述（缺口① C1／E5）：
/// - 双轴 `AddressMode::ClampToEdge`（六类 bit2/bit3 全 0）；
/// - `mag_filter = Linear`, `min_filter = Linear`, `mipmap_filter = Nearest`；
/// - class 4 开全 mip（`lod_max_clamp = 32.0`：`LINEAR/LINEAR_MIPMAP_NEAREST`），
///   其余 5 类单层无 mip（`lod_max_clamp = 0.0`：`LINEAR/LINEAR`）。
pub fn splat_sampler_descriptor(class: u32) -> wgpu::SamplerDescriptor<'static> {
    let is_uber = class == CLASS_UBERSPLAT;
    wgpu::SamplerDescriptor {
        label: Some(if is_uber {
            "war3-splat-uber-mip"
        } else {
            "war3-splat-single"
        }),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        lod_min_clamp: 0.0,
        lod_max_clamp: if is_uber { 32.0 } else { 0.0 },
        compare: None,
        anisotropy_clamp: 1,
        border_color: None,
    }
}

/// `FUN_6f0f12f0` 颜色洗牌（E7a/E7b）：小端 `0xAARRGGBB`（内存 `[B,G,R,A]`）→ `[R,G,B,A]` 4 字节。
#[inline]
pub const fn bgra_dword_to_rgba_bytes(argb: u32) -> [u8; 4] {
    [
        ((argb >> 16) & 0xff) as u8,
        ((argb >> 8) & 0xff) as u8,
        (argb & 0xff) as u8,
        ((argb >> 24) & 0xff) as u8,
    ]
}

/// 将单条 [`SplatDraw`] 打包为 36B 交织顶点流 `{pos3f, norm3f, color_rgba8(Unorm8x4), uv2f}`
/// （对拍 E7a `stride=4` 逐顶点洗牌／E7b `stride=0` 单常量色铺满）。
pub fn pack_splat_vertices(draw: &SplatDraw<'_>) -> Vec<u8> {
    let nv = draw.positions.len();
    let mut out = Vec::with_capacity(nv * SPLAT_VERTEX_STRIDE as usize);
    for i in 0..nv {
        let p = draw.positions[i];
        let n = draw.normals[i];
        let argb = match draw.color_band {
            SplatColorBand::PerVertex => draw.vertex_colors[i],
            SplatColorBand::Constant(c) => c,
        };
        let rgba = bgra_dword_to_rgba_bytes(argb);
        let uv = draw.uvs[i];
        for f in p {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for f in n {
            out.extend_from_slice(&f.to_le_bytes());
        }
        out.extend_from_slice(&rgba);
        for f in uv {
            out.extend_from_slice(&f.to_le_bytes());
        }
    }
    out
}

/// 硬件 `GL_FOG` 差量同步调用记录（`FUN_6f0eac20`；E10 对拍面）。
#[derive(Debug, Clone, PartialEq)]
pub enum GlFogCall {
    /// `glFogi(GL_FOG_MODE=0xb65, mode_gl)`。
    FogMode(u32),
    /// `glFogf(GL_FOG_START=0xb63, start)`。
    FogStart(f32),
    /// `glFogf(GL_FOG_END=0xb64, end)`。
    FogEnd(f32),
    /// `glFogf(GL_FOG_DENSITY=0xb62, density)`。
    FogDensity(f32),
    /// `glFogfv(GL_FOG_COLOR=0xb66, [r, g, b, a])`（`channel * f32::from_bits(0x3b80_8081)`）。
    FogColor([f32; 4]),
}

/// `FUN_6f0eac20` 雾五态记录（`dev+0x374..+0x384` 与影子 `dev+0x4f0..+0x500`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlFogState {
    /// 雾模式下标（0..3 → `GL_FOG_MODE_TABLE`）。
    pub style: u32,
    pub start: f32,
    pub end: f32,
    pub density: f32,
    /// 原始 `0xAARRGGBB` dword。
    pub color_argb: u32,
}

/// `FUN_6f0eac20` 硬件 `GL_FOG` 差量同步器（E10：首跑五发、次跑同值幂等零发）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlFogSync {
    shadow: GlFogState,
}

impl GlFogSync {
    /// 以指定影子初态构建同步器。
    pub const fn new(shadow: GlFogState) -> Self {
        Self { shadow }
    }

    /// 差量同步至 `desired`，更新影子并返回实际发出的 GL 调用列表。
    pub fn sync(&mut self, desired: &GlFogState) -> Vec<GlFogCall> {
        let mut calls = Vec::new();
        if self.shadow.style != desired.style {
            self.shadow.style = desired.style;
            let gl_mode = GL_FOG_MODE_TABLE
                .get(desired.style as usize)
                .copied()
                .unwrap_or(GL_FOG_MODE_LINEAR);
            calls.push(GlFogCall::FogMode(gl_mode));
        }
        if self.shadow.start.to_bits() != desired.start.to_bits() {
            self.shadow.start = desired.start;
            calls.push(GlFogCall::FogStart(desired.start));
        }
        if self.shadow.end.to_bits() != desired.end.to_bits() {
            self.shadow.end = desired.end;
            calls.push(GlFogCall::FogEnd(desired.end));
        }
        if self.shadow.density.to_bits() != desired.density.to_bits() {
            self.shadow.density = desired.density;
            calls.push(GlFogCall::FogDensity(desired.density));
        }
        if self.shadow.color_argb != desired.color_argb {
            self.shadow.color_argb = desired.color_argb;
            let inv255 = f32::from_bits(INV255_BITS);
            let r = (((desired.color_argb >> 16) & 0xff) as f32) * inv255;
            let g = (((desired.color_argb >> 8) & 0xff) as f32) * inv255;
            let b = ((desired.color_argb & 0xff) as f32) * inv255;
            let a = (((desired.color_argb >> 24) & 0xff) as f32) * inv255;
            calls.push(GlFogCall::FogColor([r, g, b, a]));
        }
        calls
    }
}

/// CPU 侧着色器精确镜像（供测试与 WARP 真像素逐像素对拍；返回 `None` 表 alpha test discard）。
#[allow(clippy::too_many_arguments)]
pub fn compose_splat_fragment(
    pos: [f32; 3],
    norm: [f32; 3],
    color_argb: u32,
    texel_rgba: [f32; 4],
    lighting: bool,
    fog_enabled: bool,
    lights: &[EngineLight],
    fog: Option<&SceneFog>,
    clip_depth: f32,
) -> Option<[f32; 4]> {
    let rgba8 = bgra_dword_to_rgba_bytes(color_argb);
    let vc = [
        f32::from(rgba8[0]) / 255.0,
        f32::from(rgba8[1]) / 255.0,
        f32::from(rgba8[2]) / 255.0,
        f32::from(rgba8[3]) / 255.0,
    ];
    let lit = if lighting {
        let lv = vertex_light_e0304(pos, norm, lights);
        [
            (lv[0] * vc[0]).clamp(0.0, 1.0),
            (lv[1] * vc[1]).clamp(0.0, 1.0),
            (lv[2] * vc[2]).clamp(0.0, 1.0),
            vc[3].clamp(0.0, 1.0),
        ]
    } else {
        vc
    };
    let mut rgb = [
        (lit[0] * texel_rgba[0]).clamp(0.0, 1.0),
        (lit[1] * texel_rgba[1]).clamp(0.0, 1.0),
        (lit[2] * texel_rgba[2]).clamp(0.0, 1.0),
    ];
    let alpha = (lit[3] * texel_rgba[3]).clamp(0.0, 1.0);
    if fog_enabled {
        if let Some(fg) = fog {
            let f = fg.factor(clip_depth);
            for (c, fc) in rgb.iter_mut().zip(fg.color) {
                *c = (f * *c + (1.0 - f) * fc).clamp(0.0, 1.0);
            }
        }
    }
    if alpha < SPLAT_ALPHA_REF {
        return None;
    }
    Some([rgb[0], rgb[1], rgb[2], alpha])
}

// ── GPU 栅格化输入与渲染 pass ──

/// 叠层 GPU 栅格化 pass 的显式帧级输入（零缺省矩阵、零白贴图回退）。
pub struct SplatGpuInputs<'a> {
    /// 列主序 4×4 视图投影矩阵（世界坐标 → 裁剪空间；与 `WorldModels::view_proj` 同口径）。
    pub view_proj: Mat4,
    /// `TextureKey → &wgpu::Texture` 显式映射表（精确 `==` 匹配；缺失报结构化错误）。
    pub textures: &'a [(TextureKey, &'a wgpu::Texture)],
    /// 硬件 `GL_FOG` 参数（`[TerrainZFog]` / w3i / `SetTerrainFogEx`；`None`＝无雾或 `Gfx NoFog` 关雾）。
    pub fog: Option<SceneFog>,
    /// 场景灯表（仅 class 4 UberSplat `Lighting ON` 消费；按 `select_lights_e0304` 选 ≤8 盏）。
    pub lights: &'a [EngineLight],
    /// 选灯参考原点（用于 `select_lights_e0304` 点光权重排序）。
    pub light_origin: [f32; 3],
}

impl<'a> SplatGpuInputs<'a> {
    /// 按精确 `TextureKey` 查找对应 GPU 纹理。
    pub fn find_texture(&self, key: &TextureKey) -> Option<&'a wgpu::Texture> {
        self.textures
            .iter()
            .find_map(|(k, t)| (k == key).then_some(*t))
    }
}

/// 叠层 GPU pass 错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplatPassError {
    /// 槽引用的纹理键在 [`SplatGpuInputs::textures`] 中缺席（不白垫）。
    TextureMissing {
        layer: u8,
        slot: usize,
        texture: TextureKey,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SplatPipelineKey {
    depth_lequal: bool,
    cull_face: bool,
}

const SHADER_SRC: &str = r#"
struct GpuLight {
    pos_kind: vec4f,
    diffuse: vec4f,
    ambient_atten: vec4f,
};

struct DrawUniforms {
    view_proj: mat4x4f,
    fog: vec4f,
    fog_color_alpha: vec4f,
    flags: vec4f,
    lights: array<GpuLight, 8>,
};

@group(0) @binding(0) var<uniform> u: DrawUniforms;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) uv: vec2f,
    @location(2) depth: f32,
};

@vertex
fn vs(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    @location(3) uv: vec2f,
) -> VsOut {
    var out: VsOut;
    let clip = u.view_proj * vec4f(position, 1.0);
    out.pos = clip;
    out.depth = clip.w;
    out.uv = uv;
    // class 4 (Lighting ON) 经 GL_COLOR_MATERIAL(FRONT_AND_BACK, AMBIENT_AND_DIFFUSE) 受场景灯，
    // alpha 恒保持顶点色 alpha；其余 5 类直传顶点色。
    if (u.flags.x > 0.5) {
        var lrgb = vec3f(0.0, 0.0, 0.0);
        let count = u32(u.flags.z + 0.5);
        for (var i: u32 = 0u; i < 8u; i = i + 1u) {
            if (i >= count) {
                break;
            }
            let lt = u.lights[i];
            if (lt.diffuse.w < 0.5) {
                continue;
            }
            var to_light = vec3f(0.0, 0.0, 0.0);
            var att: f32 = 1.0;
            if (lt.pos_kind.w < 0.5) {
                let len = length(lt.pos_kind.xyz);
                if (len <= 0.0) {
                    continue;
                }
                to_light = -lt.pos_kind.xyz / len;
            } else {
                let d = lt.pos_kind.xyz - position;
                let len = length(d);
                if (len <= 0.0) {
                    continue;
                }
                to_light = d / len;
                att = 1.0 / (1.0 + len * len * lt.ambient_atten.w);
            }
            let ndl = max(dot(normal, to_light), 0.0);
            lrgb = lrgb + att * (lt.ambient_atten.xyz + ndl * lt.diffuse.xyz);
        }
        out.color = clamp(vec4f(lrgb * color.rgb, color.a), vec4f(0.0), vec4f(1.0));
    } else {
        out.color = color;
    }
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    // 纹理单元 0 GL_MODULATE (0x2100)
    let texel = textureSample(tex, samp, in.uv);
    var rgb = clamp(in.color.rgb * texel.rgb, vec3f(0.0), vec3f(1.0));
    let alpha = clamp(in.color.a * texel.a, 0.0, 1.0);
    // 硬件 GL_FOG（仅混 RGB，不改 alpha）
    if (u.flags.y > 0.5) {
        var f: f32 = 1.0;
        if (u.fog.w < 0.5) {
            let span = u.fog.y - u.fog.x;
            if (span != 0.0) {
                f = (u.fog.y - in.depth) / span;
            }
        } else if (u.fog.w < 1.5) {
            f = exp(-u.fog.z * in.depth);
        } else {
            let d = u.fog.z * in.depth;
            f = exp(-d * d);
        }
        f = clamp(f, 0.0, 1.0);
        rgb = clamp(f * rgb + (1.0 - f) * u.fog_color_alpha.rgb, vec3f(0.0), vec3f(1.0));
    }
    // GL_ALPHA_TEST GL_GEQUAL(0x3c808081) 等价
    if (alpha < u.fog_color_alpha.w) {
        discard;
    }
    return vec4f(rgb, alpha);
}
"#;

/// 0xa0 叠层 GPU 栅格化渲染器（由 [`crate::render::Frame3d`] 惰性持有并按帧格式管理）。
pub struct SplatGpuPass {
    format: wgpu::TextureFormat,
    shader: wgpu::ShaderModule,
    uniform_bgl: wgpu::BindGroupLayout,
    tex_bgl: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipelines: Vec<(SplatPipelineKey, wgpu::RenderPipeline)>,
    sampler_single: wgpu::Sampler,
    sampler_uber_mip: wgpu::Sampler,
    uniform_buf: wgpu::Buffer,
    uniform_cap: usize,
    uniform_bind: wgpu::BindGroup,
    vertex_buf: wgpu::Buffer,
    vertex_cap: u64,
    index_buf: wgpu::Buffer,
    index_cap: u64,
}

impl SplatGpuPass {
    /// 按目标颜色格式构造叠层 GPU 栅格化器。
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-splat-pass-shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER_SRC)),
        });
        let uniform_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-splat-uniform-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(DRAW_UNIFORM_BYTES as u64),
                },
                count: None,
            }],
        });
        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-splat-tex-bgl"),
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
            label: Some("war3-splat-pipeline-layout"),
            bind_group_layouts: &[Some(&uniform_bgl), Some(&tex_bgl)],
            immediate_size: 0,
        });
        let sampler_single = device.create_sampler(&splat_sampler_descriptor(0));
        let sampler_uber_mip = device.create_sampler(&splat_sampler_descriptor(CLASS_UBERSPLAT));
        let init_slots = 16usize;
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-splat-uniforms"),
            size: init_slots as u64 * DRAW_UNIFORM_STRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform_bind = make_uniform_bind(device, &uniform_bgl, &uniform_buf);
        let vertex_cap = 4096u64;
        let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-splat-vertices"),
            size: vertex_cap,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_cap = 2048u64;
        let index_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-splat-indices"),
            size: index_cap,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            format,
            shader,
            uniform_bgl,
            tex_bgl,
            pipeline_layout,
            pipelines: Vec::new(),
            sampler_single,
            sampler_uber_mip,
            uniform_buf,
            uniform_cap: init_slots,
            uniform_bind,
            vertex_buf,
            vertex_cap,
            index_buf,
            index_cap,
        }
    }

    /// 目标颜色格式变化时清空管线缓存并切换格式。
    pub fn ensure_format(&mut self, format: wgpu::TextureFormat) {
        if self.format != format {
            self.pipelines.clear();
            self.format = format;
        }
    }

    fn ensure_pipeline(&mut self, device: &wgpu::Device, key: SplatPipelineKey) -> usize {
        if let Some(i) = self.pipelines.iter().position(|(k, _)| *k == key) {
            return i;
        }
        let attrs = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 12,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Unorm8x4,
                offset: 24,
                shader_location: 2,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 28,
                shader_location: 3,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-splat-pipeline"),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &self.shader,
                entry_point: Some("vs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: SPLAT_VERTEX_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                strip_index_format: Some(wgpu::IndexFormat::Uint16),
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: if key.cull_face {
                    Some(wgpu::Face::Back)
                } else {
                    None
                },
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(false), // 全六类 DepthMask OFF
                depth_compare: Some(if key.depth_lequal {
                    wgpu::CompareFunction::LessEqual
                } else {
                    wgpu::CompareFunction::Always
                }),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &self.shader,
                entry_point: Some("fs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let idx = self.pipelines.len();
        self.pipelines.push((key, pipeline));
        idx
    }

    /// 将整帧叠层提交按发射序栅格化至 `color_view`（`LoadOp::Load` 颜色、全类 `DepthMask OFF`）。
    /// 返回实际发射的 GPU draw 数量。
    #[allow(clippy::too_many_arguments)]
    pub fn encode(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        color_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        load_depth: bool,
        draws: &[SplatDraw<'_>],
        gpu: &SplatGpuInputs<'_>,
    ) -> Result<usize, SplatPassError> {
        if draws.is_empty() {
            return Ok(0);
        }
        // 前置解析全部纹理（编码前拒、零部分编码）
        let mut resolved_tex: Vec<&wgpu::Texture> = Vec::with_capacity(draws.len());
        for d in draws {
            let tex =
                gpu.find_texture(d.texture)
                    .ok_or_else(|| SplatPassError::TextureMissing {
                        layer: d.layer,
                        slot: d.slot,
                        texture: d.texture.clone(),
                    })?;
            resolved_tex.push(tex);
        }
        // 选灯 ≤8 盏（仅 class 4 Lighting ON 使用，全帧同源）
        let selected_lights = select_lights_e0304(gpu.lights, gpu.light_origin, LIGHT_CAP_E0304);

        // 打包顶点、4B 对齐索引、以及每 draw 512B 对齐 uniform
        let mut v_bytes = Vec::<u8>::new();
        let mut i_bytes = Vec::<u8>::new();
        let mut u_bytes = vec![0u8; draws.len() * DRAW_UNIFORM_STRIDE as usize];
        let mut draw_plans =
            Vec::<(usize, u64, u64, u64, u64, u32, u32, wgpu::BindGroup)>::with_capacity(
                draws.len(),
            );

        for (k, (d, tex)) in draws.iter().zip(resolved_tex.iter()).enumerate() {
            let pipe_idx = self.ensure_pipeline(
                device,
                SplatPipelineKey {
                    depth_lequal: d.device.depth_lequal,
                    cull_face: d.device.cull_face,
                },
            );
            let v_off = v_bytes.len() as u64;
            let pv = pack_splat_vertices(d);
            let v_len = pv.len() as u64;
            v_bytes.extend_from_slice(&pv);

            // wgpu set_index_buffer 要求偏移 4B 对齐
            while i_bytes.len() % 4 != 0 {
                i_bytes.push(0);
            }
            let i_off = i_bytes.len() as u64;
            for &idx in d.indices {
                i_bytes.extend_from_slice(&idx.to_le_bytes());
            }
            let i_len = (d.indices.len() * 2) as u64;
            while i_bytes.len() % 4 != 0 {
                i_bytes.push(0);
            }

            let u_off = k * DRAW_UNIFORM_STRIDE as usize;
            write_draw_uniform(
                &mut u_bytes[u_off..u_off + DRAW_UNIFORM_BYTES],
                &gpu.view_proj,
                d.device.lighting,
                d.device.fog && gpu.fog.is_some(),
                gpu.fog.as_ref(),
                &selected_lights,
            );

            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let sampler = if d.class == CLASS_UBERSPLAT {
                &self.sampler_uber_mip
            } else {
                &self.sampler_single
            };
            let tex_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-splat-tex-bg"),
                layout: &self.tex_bgl,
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
            });
            draw_plans.push((
                pipe_idx,
                v_off,
                v_len,
                i_off,
                i_len,
                d.indices.len() as u32,
                u_off as u32,
                tex_bind,
            ));
        }

        // 扩容并上传三块缓冲
        if draws.len() > self.uniform_cap {
            self.uniform_cap = draws.len().next_power_of_two();
            self.uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-splat-uniforms"),
                size: self.uniform_cap as u64 * DRAW_UNIFORM_STRIDE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.uniform_bind = make_uniform_bind(device, &self.uniform_bgl, &self.uniform_buf);
        }
        queue.write_buffer(&self.uniform_buf, 0, &u_bytes);

        if v_bytes.len() as u64 > self.vertex_cap {
            self.vertex_cap = (v_bytes.len() as u64).next_power_of_two();
            self.vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-splat-vertices"),
                size: self.vertex_cap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        queue.write_buffer(&self.vertex_buf, 0, &v_bytes);

        if i_bytes.len() as u64 > self.index_cap {
            self.index_cap = (i_bytes.len() as u64).next_power_of_two();
            self.index_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-splat-indices"),
                size: self.index_cap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        queue.write_buffer(&self.index_buf, 0, &i_bytes);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("war3-frame3d-splat-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: if load_depth {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(1.0)
                    },
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        for &(pipe_idx, v_off, v_len, i_off, i_len, idx_count, u_off, ref tex_bind) in &draw_plans {
            pass.set_pipeline(&self.pipelines[pipe_idx].1);
            pass.set_bind_group(0, &self.uniform_bind, &[u_off]);
            pass.set_bind_group(1, tex_bind, &[]);
            pass.set_vertex_buffer(0, self.vertex_buf.slice(v_off..v_off + v_len));
            pass.set_index_buffer(
                self.index_buf.slice(i_off..i_off + i_len),
                wgpu::IndexFormat::Uint16,
            );
            pass.draw_indexed(0..idx_count, 0, 0..1);
        }
        Ok(draw_plans.len())
    }
}

fn make_uniform_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("war3-splat-uniform-bg"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size: wgpu::BufferSize::new(DRAW_UNIFORM_BYTES as u64),
            }),
        }],
    })
}

fn write_f32s(dst: &mut [u8], offset: usize, vals: &[f32]) {
    for (i, &v) in vals.iter().enumerate() {
        let p = offset + i * 4;
        dst[p..p + 4].copy_from_slice(&v.to_le_bytes());
    }
}

fn write_draw_uniform(
    dst: &mut [u8],
    view_proj: &Mat4,
    lighting_on: bool,
    fog_on: bool,
    fog: Option<&SceneFog>,
    lights: &[EngineLight],
) {
    debug_assert_eq!(dst.len(), DRAW_UNIFORM_BYTES);
    dst.fill(0);
    write_f32s(dst, 0, view_proj);
    let (fog_vec, fog_rgb) = match fog {
        Some(f) => ([f.start, f.end, f.density, f.mode as f32], f.color),
        None => ([0.0; 4], [0.0; 3]),
    };
    write_f32s(dst, 64, &fog_vec);
    write_f32s(
        dst,
        80,
        &[fog_rgb[0], fog_rgb[1], fog_rgb[2], SPLAT_ALPHA_REF],
    );
    let n_lights = lights.len().min(LIGHT_CAP_E0304);
    write_f32s(
        dst,
        96,
        &[
            if lighting_on { 1.0 } else { 0.0 },
            if fog_on { 1.0 } else { 0.0 },
            n_lights as f32,
            0.0,
        ],
    );
    for (i, lt) in lights.iter().take(n_lights).enumerate() {
        let base = 112 + i * 48;
        let kind_f = match lt.kind {
            LightKind::Directional => 0.0,
            LightKind::Point => 1.0,
        };
        write_f32s(dst, base, &[lt.pos[0], lt.pos[1], lt.pos[2], kind_f]);
        write_f32s(
            dst,
            base + 16,
            &[
                lt.diffuse[0] * lt.diffuse_scale,
                lt.diffuse[1] * lt.diffuse_scale,
                lt.diffuse[2] * lt.diffuse_scale,
                if lt.enabled { 1.0 } else { 0.0 },
            ],
        );
        write_f32s(
            dst,
            base + 32,
            &[
                lt.ambient[0] * lt.ambient_scale,
                lt.ambient[1] * lt.ambient_scale,
                lt.ambient[2] * lt.ambient_scale,
                ATTEN_QUADRATIC_E0304,
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e5_e6_e7_e10_pure_models() {
        // E5a/E5b
        for c in 0..6u32 {
            assert_eq!(splat_texture_flags(c), if c == 4 { 0x02 } else { 0x01 });
        }
        assert_eq!(
            splat_texture_path(0, "foo.blp"),
            "ReplaceableTextures\\Shadows\\foo.blp"
        );
        assert_eq!(splat_texture_path(4, "foo.blp"), "foo.blp");
        assert!(splat_texture_cache_flags_match(0x01, 0xdead_bec1));
        assert!(!splat_texture_cache_flags_match(0x01, 0x02));

        // E6b alpha threshold
        assert_eq!(SPLAT_ALPHA_REF_BITS, 0x3c80_8081);
        assert_eq!(
            (4.0_f32 * f32::from_bits(INV255_BITS)).to_bits(),
            SPLAT_ALPHA_REF_BITS
        );

        // E7a/E7b BGRA -> RGBA shuffle
        let pv: Vec<u8> = [0x1122_3344u32, 0xaa55_6677, 0xff80_4020]
            .into_iter()
            .flat_map(bgra_dword_to_rgba_bytes)
            .collect();
        assert_eq!(
            pv,
            [0x22, 0x33, 0x44, 0x11, 0x55, 0x66, 0x77, 0xaa, 0x80, 0x40, 0x20, 0xff]
        );
        assert_eq!(
            bgra_dword_to_rgba_bytes(0xaa10_2030),
            [0x10, 0x20, 0x30, 0xaa]
        );

        // E10 hardware GL_FOG sync
        let mut sync = GlFogSync::new(GlFogState {
            style: 1,
            start: 20000.0,
            end: 50000.0,
            density: 0.0,
            color_argb: 0,
        });
        let desired = GlFogState {
            style: 0,
            start: 3000.0,
            end: 5000.0,
            density: 0.5,
            color_argb: 0xff10_2030,
        };
        let p1 = sync.sync(&desired);
        assert_eq!(p1.len(), 5);
        assert_eq!(p1[0], GlFogCall::FogMode(GL_FOG_MODE_LINEAR));
        assert_eq!(p1[1], GlFogCall::FogStart(3000.0));
        assert_eq!(p1[2], GlFogCall::FogEnd(5000.0));
        assert_eq!(p1[3], GlFogCall::FogDensity(0.5));
        assert!(sync.sync(&desired).is_empty(), "次跑幂等零发");
    }
}
