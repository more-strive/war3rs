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
    select_lights_e0304, vertex_light_e0304, EngineLight, SceneFog, LIGHT_CAP_E0304,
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
const DRAW_UNIFORM_BYTES: usize = 112 + super::model_shading::gpu::LIGHTS_BYTES;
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

// ── 子模块注记：0xa0 叠层 GPU 栅格化 pass 按职责分文件承载（2026-12-11 第三轮拆分班）——
// cpu（纹理旗标/路径/缓存键匹配/采样器/BGRA 转换/顶点打包/GL 雾同步/片元合成纯语义函数）、
// gpu（栅格化输入/管线键/着色器源/SplatGpuPass 与 uniform 写入）；GL 常量锚与 uniform 尺寸常量留根；
// 对外路径经 glob 再导出零变更 ──
mod cpu;
mod gpu;

pub use cpu::*;
pub use gpu::*;
