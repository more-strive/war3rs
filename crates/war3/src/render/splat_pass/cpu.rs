//! 叠层 splat·CPU 纯语义函数（E5–E10 机械对拍面：纹理旗标/路径/缓存键匹配/采样器/
//! BGRA 转换/顶点打包/GL 雾同步/片元合成；2026-12-11 自 `splat_pass.rs` 外移）。

use super::*;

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
