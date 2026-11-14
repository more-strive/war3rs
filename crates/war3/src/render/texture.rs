//! S1 纹理上传面：BLP 像素 → wgpu 纹理数据/采样语义（ADR-0002 §5 切片 S1）。
//!
//! 映射表（原版 GL 语义 → wgpu 实现，逐条证据锚见 `docs/evidence/e0135.md`）：
//! - [`Pixels::Bgra`] → 行变换重排 → `Rgba8Unorm` 直传（E-0112 事实①：行变换
//!   FUN_6f0eb9b0 32bpp 支路 = BGRA→RGBA 逐像素重排；上传格式 0x1908 = GL_RGBA，
//!   E-0046「GL_BGRA」标注勘误定案）。
//! - [`Pixels::FourChannel`] → **上传面显式拒绝**：第 4 通道语义未证
//!   （E-0051 未决③），不冒充可上传。
//! - [`Pixels::U16`] 三格式 → 位复制扩展到 RGBA8 承载：GL 内部格式 RGBA4/
//!   RGB5_A1/RGB5（E-0046 内部格式 LUT ↔ @0x14 tag 3/4/5）在 wgpu 无对应
//!   16bpp 打包格式，承载精度差按 ADR-0002「状态层可等价重建」面显式登记；
//!   扩展算法 = 位复制（nibble×0x11 / 5bit×0x21 / 6bit×0x41），是 wgpu 侧
//!   确定性选择，**GL 驱动读回行为未证**（E-0046 未决沿）。
//! - mip 链上限 = 1+floor(log2(max(w,h)))（FUN_6f7bea60 体级，E-0112）；
//!   逐级尺寸下限 1（与 `blp::Header::mip_dims` 同式）。
//! - 采样器：纹理对象标志字节按位映射（E-0046：&3 过滤 / &4&8 wrap）→
//!   语义枚举 [`FilterChoice`]/[`WrapChoice`]，wgpu 转换在 [`sampler_descriptor`]。
//!
//! 决策面全部纯函数（无 wgpu 句柄），由 `render_e0135` 表驱动断言。

use crate::blp::{Pixels, U16Format};

/// 上传载荷构造失败原因（语义层，非 wgpu 错误）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadError {
    /// 4 分量 JPEG 的第 4 通道语义未证（E-0051 未决③），上传面不冒充。
    FourChannelUnproven { level: u32 },
    /// 像素字节数与 (宽×高×每像素字节) 不符（解码器输出与头不一致的防御面）。
    ByteCountMismatch {
        level: u32,
        expected: usize,
        actual: usize,
    },
}

/// BGRA→RGBA 逐像素重排（FUN_6f0eb9b0 32bpp 支路体级语义，E-0112 事实①：
/// 源 B,G,R,A → 输出 R,G,B,A，4 B/px）。
pub fn bgra_to_rgba(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for px in bytes.chunks_exact(4) {
        out.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
    }
    out
}

/// 位复制扩展（bit replication）：N 位值复制到 8 位——高位左移拼接低位。
/// 4→8 = v*0x11；5→8 = v<<3 | v>>2；6→8 = v<<2 | v>>4。
const fn rep4(v: u8) -> u8 {
    v * 0x11
}
const fn rep5(v: u8) -> u8 {
    (v << 3) | (v >> 2)
}
const fn rep6(v: u8) -> u8 {
    (v << 2) | (v >> 4)
}

/// ARGB4444 单纹素解包（A3..0 R7..4 G11..8 B15..12，E-0057 U16 格式）→
/// 位复制扩展 RGBA8（nibble 复制）。GL 内部 RGBA4 承载口径见模块文档。
fn unpack_argb4444(texel: u16) -> [u8; 4] {
    let a = rep4(((texel & 0xf000) >> 12) as u8);
    let r = rep4(((texel & 0x0f00) >> 8) as u8);
    let g = rep4(((texel & 0x00f0) >> 4) as u8);
    let b = rep4((texel & 0x000f) as u8);
    [r, g, b, a]
}

/// RGB555+α1 单纹素解包（R4..0 G9..5 B14..10 α=bit15，E-0057）→
/// 位复制扩展 RGBA8（5bit 复制；α 0/255）。
fn unpack_rgb555(texel: u16) -> [u8; 4] {
    let r = rep5(((texel & 0x7c00) >> 10) as u8);
    let g = rep5(((texel & 0x03e0) >> 5) as u8);
    let b = rep5((texel & 0x001f) as u8);
    let a = if texel & 0x8000 != 0 { 0xff } else { 0x00 };
    [r, g, b, a]
}

/// RGB565 单纹素解包（R4..0 G10..5 B15..11，E-0057；无 α 消费 → 不透明承载）→
/// 位复制扩展 RGBA8（5bit/6bit 复制）。
fn unpack_rgb565(texel: u16) -> [u8; 4] {
    let r = rep5(((texel & 0xf800) >> 11) as u8);
    let g = rep6(((texel & 0x07e0) >> 5) as u8);
    let b = rep5((texel & 0x001f) as u8);
    [r, g, b, 0xff]
}

/// 像素形态 → `Rgba8Unorm` 上传载荷（语义层；wgpu 直传零再变换）。
///
/// `level` 仅用于错误定位。
pub fn rgba8_payload(pixels: &Pixels, level: u32) -> Result<Vec<u8>, UploadError> {
    match pixels {
        Pixels::Bgra(v) => {
            if v.len() % 4 != 0 {
                return Err(UploadError::ByteCountMismatch {
                    level,
                    expected: (v.len() + 3) & !3,
                    actual: v.len(),
                });
            }
            Ok(bgra_to_rgba(v))
        }
        Pixels::U16(fmt, v) => {
            if v.len() % 2 != 0 {
                return Err(UploadError::ByteCountMismatch {
                    level,
                    expected: (v.len() + 1) & !1,
                    actual: v.len(),
                });
            }
            let unpack: fn(u16) -> [u8; 4] = match fmt {
                U16Format::Argb4444 => unpack_argb4444,
                U16Format::Rgb555 => unpack_rgb555,
                U16Format::Rgb565 => unpack_rgb565,
            };
            let mut out = Vec::with_capacity(v.len() / 2 * 4);
            for texel in v.chunks_exact(2) {
                out.extend_from_slice(&unpack(u16::from_le_bytes([texel[0], texel[1]])));
            }
            Ok(out)
        }
        Pixels::FourChannel(_) => Err(UploadError::FourChannelUnproven { level }),
    }
}

/// mip 链上限（FUN_6f7bea60 体级：log2(max(w,h))+1，E-0112 事实③）。
pub fn mip_level_cap(width: u32, height: u32) -> u32 {
    let max = width.max(height).max(1);
    32 - max.leading_zeros() // = 1 + floor(log2(max))（max>=1）
}

/// 采样过滤语义（E-0046 过滤 LUT：min = {NEAREST, LINEAR, LINEAR_MIPMAP_NEAREST,
/// LINEAR_MIPMAP_LINEAR} / mag = {NEAREST, LINEAR, LINEAR, LINEAR}，
/// 标志字节 &3 索引）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterChoice {
    Nearest,
    Linear,
    MipmapNearest,
    MipmapLinear,
}

/// wrap 语义（E-0046：CLAMP/REPEAT + 0x812f CLAMP_TO_EDGE 扩展感知）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapChoice {
    /// GL_CLAMP（纹素中心钳位）。wgpu 无对应模式，承载为 ClampToEdge，
    /// 边缘差异已登记（e0135 契约映射表 7）。
    Clamp,
    Repeat,
    ClampToEdge,
}

/// 采样器语义（纹理对象标志字节 → 语义枚举；E-0046 位布局 &3 过滤 / &4&8 wrap /
/// &0x10 单层 / &0x20 16bpp 对齐）。`single_layer`/`align16bpp` 忠实记录位值，
/// **不参与采样映射**（单层位对 mip 采样的作用语义未单独取证，不推断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SamplerSemantics {
    /// GL min 过滤 LUT 值本身（含 mip 模式：LINEAR_MIPMAP_* 两值）。
    pub min: FilterChoice,
    pub mag: FilterChoice,
    pub wrap_s: WrapChoice,
    pub wrap_t: WrapChoice,
    /// &0x10 单层位（忠实记录）。
    pub single_layer: bool,
    /// &0x20 16bpp 对齐位（忠实记录；上传语义位）。
    pub align16bpp: bool,
}

/// 过滤 LUT（E-0046；&3 索引）。
const MIN_FILTER_LUT: [FilterChoice; 4] = [
    FilterChoice::Nearest,
    FilterChoice::Linear,
    FilterChoice::MipmapNearest,
    FilterChoice::MipmapLinear,
];
/// mag LUT（E-0046：0=NEAREST，1..3=LINEAR）。
const MAG_FILTER_LUT: [FilterChoice; 4] = [
    FilterChoice::Nearest,
    FilterChoice::Linear,
    FilterChoice::Linear,
    FilterChoice::Linear,
];

/// 标志字节 → 采样器语义。
///
/// 位布局（E-0046 纹理对象 [8] 标志字节）：&3 过滤索引；&4 = wrap S
/// （0=CLAMP / 1=REPEAT）；&8 = wrap T 同式；&0x10/&0x20 忠实记录不参与
/// 采样映射（见 [`SamplerSemantics`]）。CLAMP_TO_EDGE（0x812f，GL1.2+）
/// 为原版扩展感知支：扩展在场时 CLAMP 承载为 ClampToEdge——wgpu 侧只有
/// ClampToEdge 可用，该承载差异登记于 e0135 契约。
pub fn sampler_semantics(flags: u8) -> SamplerSemantics {
    let idx = (flags & 3) as usize;
    SamplerSemantics {
        min: MIN_FILTER_LUT[idx],
        mag: MAG_FILTER_LUT[idx],
        wrap_s: if flags & 4 != 0 {
            WrapChoice::Repeat
        } else {
            WrapChoice::Clamp
        },
        wrap_t: if flags & 8 != 0 {
            WrapChoice::Repeat
        } else {
            WrapChoice::Clamp
        },
        single_layer: flags & 0x10 != 0,
        align16bpp: flags & 0x20 != 0,
    }
}

/// 语义 → wgpu 采样器描述（薄转换；GL_CLAMP→ClampToEdge 承载差异见
/// [`WrapChoice::Clamp`] 文档）。
///
/// GL min LUT 值含 mip 模式（LINEAR_MIPMAP_*），wgpu 拆 min/mipmap 两轴：
/// LINEAR_MIPMAP_LINEAR → (Linear, Linear)；LINEAR / LINEAR_MIPMAP_NEAREST →
/// (Linear, Nearest)；NEAREST → (Nearest, Nearest)。
pub fn sampler_descriptor(sem: &SamplerSemantics) -> wgpu::SamplerDescriptor<'static> {
    let f = |c: FilterChoice| match c {
        FilterChoice::Nearest => wgpu::FilterMode::Nearest,
        _ => wgpu::FilterMode::Linear,
    };
    let m = |c: FilterChoice| match c {
        FilterChoice::MipmapLinear => wgpu::MipmapFilterMode::Linear,
        _ => wgpu::MipmapFilterMode::Nearest,
    };
    let w = |c: WrapChoice| match c {
        WrapChoice::Repeat => wgpu::AddressMode::Repeat,
        WrapChoice::Clamp | WrapChoice::ClampToEdge => wgpu::AddressMode::ClampToEdge,
    };
    wgpu::SamplerDescriptor {
        label: Some("war3-s1-sampler"),
        address_mode_u: w(sem.wrap_s),
        address_mode_v: w(sem.wrap_t),
        address_mode_w: w(sem.wrap_s),
        mag_filter: f(sem.mag),
        min_filter: f(sem.min),
        mipmap_filter: m(sem.min),
        lod_min_clamp: 0.0,
        lod_max_clamp: 32.0,
        compare: None,
        anisotropy_clamp: 1,
        border_color: None,
    }
}

// ─────────────────────────
// UI 纹理 flags 生产端（追加段，2026-11-13 主菜单视觉闭合班·线E-2 消费刀）
// ─────────────────────────

/// UI 纹理 flags 生产端基值（`FUN_6f0c11e0(name, tile)`，E-0223 事实⑤）：
/// `flags = 0x11 | (tile ? 0xC : 0)`——`&3=1`→LINEAR（min LUT[1]=0x2601）、
/// `&0x10`→单层禁 mip、`&4/&8`=平铺位 0xC（置位=双轴 REPEAT，缺省双轴 CLAMP
/// ——扩展活路径=CLAMP_TO_EDGE 0x812F，与 wgpu `ClampToEdge` 承载同形，E-0223⑤
/// 定谳/E-0135 未决②闭合）。洋红兜底（FUN_6f1974f0 0xFF00FF00）与缺名 `.blp`
/// 补名属资产装载面，不在本层实现（登记沿留）。
pub const UI_TEXTURE_FLAGS_BASE: u8 = 0x11;
/// 平铺位（双轴 REPEAT）。
pub const UI_TEXTURE_FLAGS_TILE_BITS: u8 = 0xC;

/// UI 纹理 flags 生产端（E-0223⑤：`0x11 | (tile ? 0xC : 0)`）。
pub const fn ui_texture_flags(tile: bool) -> u8 {
    if tile {
        UI_TEXTURE_FLAGS_BASE | UI_TEXTURE_FLAGS_TILE_BITS
    } else {
        UI_TEXTURE_FLAGS_BASE
    }
}

/// UI 纹理采样器描述（E-0223⑤ 生产端 flags 的采样消费面，管线层单源：
/// [`crate::render::frameui::FramePipeline`] 双采样器）：
/// - 过滤 = `&3=1` → min LUT[1]=0x2601 / mag LUT[1]=LINEAR（E-0046 LUT）；
/// - `&0x10` 单层禁 mip → **lod 钳 [0,0]**（单级采样语义：mip 链在场也只采
///   level 0——GL 单层纹理 LOD 天然钳 0 的 wgpu 承载）。E-0135 未决④的
///   **通用** flags→采样面仍不推断（[`sampler_descriptor`] 不动）；本函数
///   只消费 E-0223⑤ 已闭合的 UI 生产端 flags 集（`0x11|0xC`）。
/// - 寻址 = 平铺位 0xC → 双轴 REPEAT；缺省双轴 CLAMP_TO_EDGE（0x812F 扩展
///   活路径同形，E-0223⑤ 定谳）。
pub fn ui_sampler_descriptor(tile: bool) -> wgpu::SamplerDescriptor<'static> {
    let address = if tile {
        wgpu::AddressMode::Repeat
    } else {
        wgpu::AddressMode::ClampToEdge
    };
    wgpu::SamplerDescriptor {
        label: Some(if tile {
            "war3-s2-frameui-linear-repeat"
        } else {
            "war3-s2-frameui-linear"
        }),
        address_mode_u: address,
        address_mode_v: address,
        address_mode_w: address,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        lod_min_clamp: 0.0,
        lod_max_clamp: 0.0, // &0x10 单层禁 mip（E-0223⑤）
        compare: None,
        anisotropy_clamp: 1,
        border_color: None,
    }
}
