//! TerrainGpu 纹理/层混合扩展面：W3E 字段驱动的采样与分层合成（wgpu）。
//!
//! 证据链与边界：
//! - **E-0212 刀15**：`ground14`（`W3eTileV11::ground14()`）与
//!   `level_nibble`（flag 低 4 位，钳前）是字段级闭合证据。
//!   **E-0249 勘正 1（P2 线D D2 执行）**：`ground14`=角点高度域
//!   （h14）、`level_nibble`=**纹理下标**（flag 字节低 4 位）——本管线
//!   无覆盖槽时取 `level_nibble`（经 [`super::terrain_blend::
//!   remap_corner_texture_nibbles`] 装载期重映射后的值），**不再用
//!   `ground14` 作槽**；`ground14` 只进诊断编码面（terrain_gpu）。
//! - **E-0252 ③（P2 线D D2 消费）**：采样器=地形默认 flags 契约
//!   （`terrain_blend::terrain_sampler_descriptor`——min
//!   LINEAR_MIPMAP_NEAREST/mag LINEAR/双轴 REPEAT；Storm!406=R-G4
//!   显式入参），替换前 Nearest/Clamp 工程绑定。UV=**中心纹素坐标**
//!   （`(floor(dim/2)+0.5)/dim`——LINEAR 档在纹素中心退化为精确纹素，
//!   CPU oracle 逐字节等价保持；逐 tile UV 映射=R-G1 沿留不实现）。
//!   引擎层组织/四角混合公式未证，本层不冒充原版地形外观。
//! - **E-0135 / E-0112 / E-0046 / E-0235 刀4**：纹理上传 = `Rgba8Unorm`；
//!   CMYK32 四通道 JPEG 在 BLP 层按 Adobe 反相式转 BGRA 后上传，逐位
//!   ±1 LSB 未决按 E-0235 未决⑤登记。
//! - **E-0234 m 轮**：`BlendModeE0234` 六档来自零桥钉值的 GL 源/目标因子表
//!   （`DAT_6fb66c30/48`）。[`blend_state_e0234`] 做 GL 因子→wgpu 因子的
//!   机械映射；实际层合成在片元着色器按同一因子表逐层累积（层→混合档
//!   的分配由调用方显式声明，原版地形层混合公式未证）。
//! - **ADR-0002 §3 / 审定点②**：离屏验证走 `DeviceType::Cpu`，同输入双 run
//!   逐位相等；CPU oracle 覆盖不透明档（其他档仅做层间差异/映射测试）。
//!
//! 工程绑定（不冒充原版）：
//! 1. 采样 UV = 槽纹理中心纹素坐标（验证面编码；E-0252 采样契约下的
//!    精确性承载）；格点坐标→NDC 沿用 `terrain_gpu` 诊断管线；无相机/
//!    世界比例/轴向证据，不投影不缩放不翻轴。
//! 2. 一个 tile 单元在离屏目标占 1 像素——验证面编码，不是原版地形像素。
//! 3. 层 pass 按声明序在片元内合成：命中 `level_nibble` 的层取纹理，按该层
//!    显式混合档写入累积色；未命中层不改变该 tile 结果。
//! 4. 单次 draw 完成整帧，避免多 render pass 的目标保留行为差异影响
//!    层间叠加；同档多层不需要切换管线，层序仍是唯一合成序。

use super::device::{blend_pair_e0234, BlendModeE0234};
use super::terrain_art::TerrainTexturePayload;
use super::terrain_blend::terrain_sampler_descriptor;
use super::terrain_gpu::{pack_terrain_vertices, validate_terrain_mesh_for_gpu, TerrainGpuError};
use super::terrain_mesh::{cell_of_index, TerrainMesh};

/// 单次合成支持的层数上限（uniform 数组与 shader 常量同源）。
pub const MAX_TEXTURED_LAYERS: usize = 16;
/// uniform 字节数：grid(16) + clear(16) + layers(16×16) + tex(16)。
const PARAMS_BYTES: usize = 16 + 16 + MAX_TEXTURED_LAYERS * 16 + 16;

/// 纹理化地形 GPU 错误面（全部结构化；不静默跳过槽/层）。
#[derive(Debug, Clone, PartialEq)]
pub enum TerrainTexturedGpuError {
    /// 基础网格校验失败（诊断管线同错误面）。
    Gpu(TerrainGpuError),
    /// 无纹理槽（不能构造数组纹理）。
    NoTextures,
    /// 数组层数超设备上限。
    TextureArrayTooLarge { layers: usize, max: u32 },
    /// 槽间尺寸不一致（数组纹理要求同 w/h）。
    PayloadSizeMismatch {
        slot: usize,
        expected: (u32, u32),
        got: (u32, u32),
    },
    /// 纹理下标/覆盖槽超出载荷表长。
    TextureSlotOutOfRange { slot: u32, count: usize },
    /// 拼版画布奇偶不齐（居中放置无法落整纹素——结构化拒；全部槽尺寸
    /// 相同则不进拼版路径）。
    PayloadParityMismatch {
        slot: usize,
        canvas: (u32, u32),
        got: (u32, u32),
    },
    /// 层号超 level nibble 4 位域。
    LayerOutOfRange { layer: u8 },
    /// 层计划超出单次合成上限。
    TooManyLayers { count: usize, max: usize },
    /// E-0234 混合因子无 wgpu 映射。
    BlendFactorUnsupported(u32),
    /// 绘制范围越界。
    DrawRangeExceeded { end: u32, index_count: u32 },
    /// 离屏目标格式失配（验证面＝Rgba8Unorm）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败。
    MapFailed,
}

impl std::fmt::Display for TerrainTexturedGpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gpu(e) => write!(f, "地形网格校验失败：{e}"),
            Self::NoTextures => write!(f, "纹理化地形无纹理槽"),
            Self::TextureArrayTooLarge { layers, max } => {
                write!(f, "数组纹理层 {layers} 超设备上界 {max}")
            }
            Self::PayloadSizeMismatch {
                slot,
                expected,
                got,
            } => write!(
                f,
                "纹理槽 {slot} 尺寸 {got:?}≠首槽 {expected:?}（数组纹理要求同尺寸）"
            ),
            Self::TextureSlotOutOfRange { slot, count } => {
                write!(f, "纹理槽 {slot} 越界（载荷数 {count}）")
            }
            Self::PayloadParityMismatch { slot, canvas, got } => write!(
                f,
                "纹理槽 {slot} 尺寸 {got:?} 与画布 {canvas:?} 奇偶不齐（居中拼版拒）"
            ),
            Self::LayerOutOfRange { layer } => write!(f, "层号 {layer} 出 level nibble 4 位域"),
            Self::TooManyLayers { count, max } => {
                write!(f, "层计划 {count} 层超单次合成上限 {max}")
            }
            Self::BlendFactorUnsupported(v) => write!(f, "E-0234 混合因子 0x{v:x} 无 wgpu 映射"),
            Self::DrawRangeExceeded { end, index_count } => {
                write!(f, "绘制范围终点 {end} 超出索引数 {index_count}")
            }
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "纹理化地形目标格式失配：{pipeline:?}≠{target:?}")
            }
            Self::MapFailed => write!(f, "read back 映射失败"),
        }
    }
}

impl std::error::Error for TerrainTexturedGpuError {}

/// E-0234 GL 混合因子常量 → wgpu 因子（零桥值机械映射，不猜其他档）。
fn gl_factor_to_wgpu(v: u32) -> Option<wgpu::BlendFactor> {
    match v {
        0x0000 => Some(wgpu::BlendFactor::Zero),     // GL_ZERO
        0x0001 => Some(wgpu::BlendFactor::One),      // GL_ONE
        0x0300 => Some(wgpu::BlendFactor::Src),      // GL_SRC_COLOR
        0x0302 => Some(wgpu::BlendFactor::SrcAlpha), // GL_SRC_ALPHA
        0x0303 => Some(wgpu::BlendFactor::OneMinusSrcAlpha), // GL_ONE_MINUS_SRC_ALPHA
        0x0306 => Some(wgpu::BlendFactor::Dst),      // GL_DST_COLOR
        _ => None,
    }
}

/// 由 E-0234 设备混合档构造 wgpu 混合态（色/α 同因子——`glBlendFunc`
/// 对两路同形；加色方程对应 GL 默认 FUNC_ADD）。
pub fn blend_state_e0234(
    mode: BlendModeE0234,
) -> Result<wgpu::BlendState, TerrainTexturedGpuError> {
    let (src, dst) = blend_pair_e0234(mode as u32)
        .map_err(|v| TerrainTexturedGpuError::BlendFactorUnsupported(v))?;
    let src = gl_factor_to_wgpu(src).ok_or(TerrainTexturedGpuError::BlendFactorUnsupported(src))?;
    let dst = gl_factor_to_wgpu(dst).ok_or(TerrainTexturedGpuError::BlendFactorUnsupported(dst))?;
    Ok(wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: src,
            dst_factor: dst,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: src,
            dst_factor: dst,
            operation: wgpu::BlendOperation::Add,
        },
    })
}

/// 单个层合成步骤（调用方显式声明；层号取 w3e `level_nibble` 钳前值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainLayerPass {
    /// 只合成 `level_nibble == layer` 的 tile。
    pub layer: u8,
    /// 显式纹理槽覆盖；`None` 时用 `ground14`。
    pub texture_slot_override: Option<u16>,
    /// E-0234 设备混合档（原版地形层→档位映射未证，调用方给定）。
    pub blend: BlendModeE0234,
}

/// 验证面通配层号（`TerrainLayerPass.layer` 取此值=匹配全部 tile——
/// 逐 tile 槽采样 oracle 面的声明承载；**非原版语义**，层→tile 原版
/// 组织=沿留）。
pub const LAYER_WILDCARD: u8 = 0xff;

/// 层合成序列（声明序=合成序；空序列=仅清屏）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainLayerPlan {
    pub passes: Vec<TerrainLayerPass>,
}

impl TerrainLayerPlan {
    pub fn new(passes: Vec<TerrainLayerPass>) -> Self {
        Self { passes }
    }

    /// 单不透明层便捷构造（测试/简单消费者；非原版默认行为）。
    pub fn opaque_layer(layer: u8, texture_slot_override: Option<u16>) -> Self {
        Self {
            passes: vec![TerrainLayerPass {
                layer,
                texture_slot_override,
                blend: BlendModeE0234::Opaque,
            }],
        }
    }
}

/// 离屏目标尺寸（每 tile 一格一像素；工程验证面）。
pub fn textured_target_size(width: u32, height: u32) -> (u32, u32) {
    (width, height)
}

/// 槽载荷居中拼版承载（验证面编码，非原版上传形——原版逐纹理绑定=
/// R-G1 沿留）。全同尺寸=直用；异尺寸=取 max 居中拼版（四周透明黑 0；
/// 奇偶不齐=结构化拒）。**GPU 上传与 CPU oracle 共用此单一源**。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanvasAssembly {
    /// 画布宽（=槽纹理宽）。
    pub width: u32,
    /// 画布高（=槽纹理高）。
    pub height: u32,
    /// 逐槽画布字节（RGBA8，w×h×4）。
    pub layers: Vec<Vec<u8>>,
}

/// 载荷表→统一尺寸画布（[`CanvasAssembly`]）。
pub fn payload_canvas_assembly(
    payloads: &[TerrainTexturePayload],
) -> Result<CanvasAssembly, TerrainTexturedGpuError> {
    if payloads.is_empty() {
        return Err(TerrainTexturedGpuError::NoTextures);
    }
    let (mw, mh) = payloads
        .iter()
        .fold((0u32, 0u32), |(a, b), p| (a.max(p.width), b.max(p.height)));
    let uniform = payloads.iter().all(|p| p.width == mw && p.height == mh);
    if !uniform {
        for (i, p) in payloads.iter().enumerate() {
            if (mw - p.width) % 2 != 0 || (mh - p.height) % 2 != 0 {
                return Err(TerrainTexturedGpuError::PayloadParityMismatch {
                    slot: i,
                    canvas: (mw, mh),
                    got: (p.width, p.height),
                });
            }
        }
    }
    let mut layers = Vec::with_capacity(payloads.len());
    for (i, p) in payloads.iter().enumerate() {
        let need = p.width as usize * p.height as usize * 4;
        if p.width == 0 || p.height == 0 || p.rgba.len() < need {
            return Err(TerrainTexturedGpuError::PayloadSizeMismatch {
                slot: i,
                expected: (mw, mh),
                got: (p.width, p.height),
            });
        }
        if uniform {
            layers.push(p.rgba[..need].to_vec());
        } else {
            // 居中放置：canvas 中心纹素 (mw/2, mh/2) ↔ 载荷中心纹素
            // (pw/2, ph/2)（偶尺寸平移不变性——fs 中心纹素 UV 单点采样
            // 精确承载的前提）。
            let mut canvas = vec![0u8; mw as usize * mh as usize * 4];
            let offx = ((mw - p.width) / 2) as usize;
            let offy = ((mh - p.height) / 2) as usize;
            for y in 0..p.height as usize {
                let src = y * p.width as usize * 4;
                let dst = ((y + offy) * mw as usize + offx) * 4;
                canvas[dst..dst + p.width as usize * 4]
                    .copy_from_slice(&p.rgba[src..src + p.width as usize * 4]);
            }
            layers.push(canvas);
        }
    }
    Ok(CanvasAssembly {
        width: mw,
        height: mh,
        layers,
    })
}

/// 不透明层合成的 CPU oracle（逐 tile 中心纹素；非不透明档返回
/// `None`——混合档像素精确值属设备读回面，不做未证 CPU 模拟）。
pub fn textured_opaque_oracle(
    mesh: &TerrainMesh,
    payloads: &[TerrainTexturePayload],
    plan: &TerrainLayerPlan,
) -> Option<Vec<u8>> {
    if plan
        .passes
        .iter()
        .any(|p| p.blend != BlendModeE0234::Opaque)
    {
        return None;
    }
    // 画布单一源（GPU 上传同源；中心纹素=画布中心——异尺寸居中拼版
    // 平移不变性成立）。
    let canvas = payload_canvas_assembly(payloads).ok()?;
    let cells = mesh.width as usize * mesh.height as usize;
    let mut out = vec![0u8; cells * 4];
    for idx in 0..cells.min(mesh.vertices.len() / 4) {
        let v = &mesh.vertices[idx * 4];
        let (c, r) = cell_of_index(idx, mesh.width, mesh.height, mesh.layout);
        let dst = ((r as usize * mesh.width as usize) + c as usize) * 4;
        for pass in &plan.passes {
            if v.level_nibble != pass.layer && pass.layer != LAYER_WILDCARD {
                continue;
            }
            // 槽语义（E-0249 勘正 1）：无覆盖槽=纹理下标（level_nibble 域）。
            let slot = pass
                .texture_slot_override
                .unwrap_or(u16::from(v.level_nibble)) as usize;
            if slot >= canvas.layers.len() {
                return None;
            }
            let tx = (canvas.width / 2) as usize;
            let ty = (canvas.height / 2) as usize;
            let layer = &canvas.layers[slot];
            let src = (ty * canvas.width as usize + tx) * 4;
            out[dst..dst + 4].copy_from_slice(&layer[src..src + 4]);
        }
    }
    Some(out)
}

const SHADER_SRC: &str = r#"
struct Params {
    // x=格宽 y=格高 z=层数 w=纹理槽数
    grid: vec4u,
    clear: vec4f,
    // 每项 x=层号 y=覆盖槽 z=覆盖开关 w=E-0234 混合档
    layers: array<vec4u, 16>,
    // x=槽纹理宽 y=槽纹理高（中心纹素 UV 入参）
    tex: vec4u,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(1) @binding(0) var tex: texture_2d_array<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) grid: vec2f,
    @location(1) @interpolate(flat) ground14: u32,
    @location(2) @interpolate(flat) level_nibble: u32,
};

@vertex
fn vs(
    @location(0) grid: vec2f,
    @location(1) ground14: u32,
    @location(2) level_nibble: u32,
) -> VsOut {
    let w = f32(params.grid.x);
    let h = f32(params.grid.y);
    var out: VsOut;
    out.pos = vec4f(grid.x / w * 2.0 - 1.0, 1.0 - grid.y / h * 2.0, 0.0, 1.0);
    out.grid = grid;
    out.ground14 = ground14;
    out.level_nibble = level_nibble;
    return out;
}

// E-0234 因子表的片元承载：与 blend_state_e0234 的零桥档位同值，
// 色/α 同因子，FUNC_ADD。混合档由调用方显式声明，不推断原版层关系。
fn e0234_blend(src: vec4f, dst: vec4f, mode: u32) -> vec4f {
    switch mode {
        case 0u: { return src; }                                            // ONE, ZERO
        case 1u: {                                                          // SRC_ALPHA, ONE_MINUS_SRC_ALPHA
            return src * vec4f(src.a) + dst * vec4f(1.0 - src.a);
        }
        case 3u: { return src * vec4f(src.a) + dst; }                       // SRC_ALPHA, ONE
        case 4u: { return src * dst; }                                      // DST_COLOR, ZERO
        case 5u: { return src * dst + dst * src; }                          // DST_COLOR, SRC_COLOR
        default: { return dst; }
    }
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    var acc = params.clear;
    // 中心纹素 UV（E-0252 ③ 采样契约下的精确性承载：LINEAR 档在纹素
    // 中心退化为精确纹素；逐 tile UV=R-G1 沿留）。
    let tw = f32(params.tex.x);
    let th = f32(params.tex.y);
    let uv = vec2f(floor(tw / 2.0) + 0.5, floor(th / 2.0) + 0.5) / vec2f(tw, th);
    for (var i: u32 = 0u; i < params.grid.z; i = i + 1u) {
        let layer = params.layers[i];
        if (in.level_nibble != layer.x && layer.x != 0xffu) { continue; }
        // 槽语义（E-0249 勘正 1）：无覆盖槽=重映射后纹理下标
        // （level_nibble 域）；ground14=高度域不进槽。
        var slot = in.level_nibble;
        if (layer.z != 0u) { slot = layer.y; }
        if (slot >= params.grid.w) { continue; }
        let src = textureSampleLevel(tex, samp, uv, i32(slot), 0.0);
        acc = e0234_blend(src, acc, layer.w);
    }
    return acc;
}
"#;

/// 纹理化地形 GPU 管线（数组纹理 + 片元内按声明序分层合成）。
pub struct TerrainTexturedGpu {
    pipeline: wgpu::RenderPipeline,
    params_buffer: wgpu::Buffer,
    params_bind: wgpu::BindGroup,
    layer_bind: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    _texture: wgpu::Texture,
    _sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    index_count: u32,
}

fn padded_rgba_rows(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let row = (width * 4) as usize;
    let padded = row.next_multiple_of(256);
    if padded == row {
        return data.to_vec();
    }
    let mut out = vec![0u8; padded * height as usize];
    for y in 0..height as usize {
        out[y * padded..y * padded + row].copy_from_slice(&data[y * row..(y + 1) * row]);
    }
    out
}

impl TerrainTexturedGpu {
    /// 按网格/载荷/层计划构建；任何槽尺寸/槽号/层号/混合档问题在构造期拒绝。
    ///
    /// `storm406_bits`=E-0252 ③ 默认采样 flags 公式的 Storm!406 承载值
    /// （R-G4 沿留——显式入参不注入缺省；0=查询零值承载形）。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mesh: &TerrainMesh,
        format: wgpu::TextureFormat,
        payloads: &[TerrainTexturePayload],
        plan: &TerrainLayerPlan,
        storm406_bits: u8,
    ) -> Result<Self, TerrainTexturedGpuError> {
        validate_terrain_mesh_for_gpu(mesh).map_err(TerrainTexturedGpuError::Gpu)?;
        if payloads.is_empty() {
            return Err(TerrainTexturedGpuError::NoTextures);
        }
        if plan.passes.len() > MAX_TEXTURED_LAYERS {
            return Err(TerrainTexturedGpuError::TooManyLayers {
                count: plan.passes.len(),
                max: MAX_TEXTURED_LAYERS,
            });
        }
        let max_layers = device.limits().max_texture_array_layers;
        if payloads.len() > max_layers as usize {
            return Err(TerrainTexturedGpuError::TextureArrayTooLarge {
                layers: payloads.len(),
                max: max_layers,
            });
        }
        // 槽载荷→统一画布（单一源=CPU oracle 同函数；异尺寸居中拼版=
        // 验证面承载，R-G1 沿留）。
        let canvas = payload_canvas_assembly(payloads)?;
        let (tw, th) = (canvas.width, canvas.height);
        for pass in &plan.passes {
            if pass.layer > 0x0f && pass.layer != LAYER_WILDCARD {
                return Err(TerrainTexturedGpuError::LayerOutOfRange { layer: pass.layer });
            }
            if let Some(slot) = pass.texture_slot_override {
                if slot as usize >= payloads.len() {
                    return Err(TerrainTexturedGpuError::TextureSlotOutOfRange {
                        slot: slot as u32,
                        count: payloads.len(),
                    });
                }
            }
            blend_state_e0234(pass.blend)?;
        }

        let mut params = vec![0u8; PARAMS_BYTES];
        params[0..4].copy_from_slice(&mesh.width.to_le_bytes());
        params[4..8].copy_from_slice(&mesh.height.to_le_bytes());
        params[8..12].copy_from_slice(&(plan.passes.len() as u32).to_le_bytes());
        params[12..16].copy_from_slice(&(payloads.len() as u32).to_le_bytes());
        for (i, pass) in plan.passes.iter().enumerate() {
            let off = 32 + i * 16;
            params[off..off + 4].copy_from_slice(&(pass.layer as u32).to_le_bytes());
            params[off + 4..off + 8]
                .copy_from_slice(&(pass.texture_slot_override.unwrap_or(0) as u32).to_le_bytes());
            params[off + 8..off + 12]
                .copy_from_slice(&(pass.texture_slot_override.is_some() as u32).to_le_bytes());
            params[off + 12..off + 16].copy_from_slice(&(pass.blend as u32).to_le_bytes());
        }
        // 中心纹素 UV 入参（E-0252 ③ 承载；@288=tex vec4u——画布维度）。
        let tex_off = 16 + 16 + MAX_TEXTURED_LAYERS * 16;
        params[tex_off..tex_off + 4].copy_from_slice(&tw.to_le_bytes());
        params[tex_off + 4..tex_off + 8].copy_from_slice(&th.to_le_bytes());
        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-texture-params"),
            size: PARAMS_BYTES as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&params_buffer, 0, &params);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-terrain-texture-array"),
            size: wgpu::Extent3d {
                width: tw,
                height: th,
                depth_or_array_layers: payloads.len() as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let row = (tw * 4) as usize;
        let padded = row.next_multiple_of(256);
        for (i, layer) in canvas.layers.iter().enumerate() {
            let bytes = padded_rgba_rows(layer, tw, th);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: i as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(th),
                },
                wgpu::Extent3d {
                    width: tw,
                    height: th,
                    depth_or_array_layers: 1,
                },
            );
        }
        // 数组纹理视图显式 D2Array：单槽载荷（1 层数组）的默认视图降维
        // D2，与 BGL 的 D2Array 绑定失配（绑定期校验崩——合帧验收套件
        // 单槽失败面测试暴露）；多槽默认视图本为 D2Array，显式化=同值
        // 承载，零语义变化。
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        // E-0252 ③ 采样契约（terrain_blend 单源；Storm!406 显式入参）。
        let sampler = device.create_sampler(&terrain_sampler_descriptor(storm406_bits));

        let params_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-terrain-texture-params-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(PARAMS_BYTES as u64),
                },
                count: None,
            }],
        });
        let layer_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-terrain-texture-layer-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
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
        let params_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-terrain-texture-params-bg"),
            layout: &params_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &params_buffer,
                    offset: 0,
                    size: None,
                }),
            }],
        });
        let layer_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-terrain-texture-layer-bg"),
            layout: &layer_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-terrain-texture-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(SHADER_SRC)),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-terrain-texture-pl"),
            bind_group_layouts: &[Some(&params_bgl), Some(&layer_bgl)],
            immediate_size: 0,
        });
        // 纹理面只消费诊断 wire format 的三个属性（0/8/12），但 stride
        // 与 TerrainGpu 同源（16B）；不另造 packed buffer。
        let texture_attrs: Vec<wgpu::VertexAttribute> = vec![
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint16,
                offset: 8,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint8,
                offset: 12,
                shader_location: 2,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-terrain-texture-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: super::terrain_gpu::TERRAIN_GPU_VERTEX_STRIDE as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &texture_attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                // 层因子在片元内按声明序合成，目标不再启用固定管线混合。
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                // NDC 验证面编码（无相机域）＝Always 直通＋写关（语义等价无
                // 深度；wgpu 30 pass 附着面要求全管线同格式——真实投影接线
                // 后随深度域 reopening）。
                depth_compare: Some(wgpu::CompareFunction::Always),
                depth_write_enabled: Some(false),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let vbytes = pack_terrain_vertices(&mesh.vertices);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-texture-vb"),
            size: vbytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buffer, 0, &vbytes);
        let mut ibytes = Vec::with_capacity(mesh.indices.len() * 4);
        for &i in &mesh.indices {
            ibytes.extend_from_slice(&i.to_le_bytes());
        }
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-texture-ib"),
            size: ibytes.len() as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&index_buffer, 0, &ibytes);

        Ok(Self {
            pipeline,
            params_buffer,
            params_bind,
            layer_bind,
            vertex_buffer,
            index_buffer,
            _texture: texture,
            _sampler: sampler,
            format,
            index_count: mesh.indices.len() as u32,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    pub fn index_count(&self) -> u32 {
        self.index_count
    }

    /// 单次绘制完成全部层合成（声明序=片元内合成序）。
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        range: std::ops::Range<u32>,
    ) -> Result<(), TerrainTexturedGpuError> {
        if range.end > self.index_count {
            return Err(TerrainTexturedGpuError::DrawRangeExceeded {
                end: range.end,
                index_count: self.index_count,
            });
        }
        if range.is_empty() {
            return Ok(());
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.params_bind, &[]);
        pass.set_bind_group(1, &self.layer_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(range, 0, 0..1);
        Ok(())
    }

    /// 离屏整帧验证（一格一像素；read back 去 256B 行填充）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        clear: wgpu::Color,
    ) -> Result<Vec<u8>, TerrainTexturedGpuError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(TerrainTexturedGpuError::FormatMismatch {
                pipeline: self.format,
                target: wgpu::TextureFormat::Rgba8Unorm,
            });
        }
        let mut clear_bytes = [0u8; 16];
        clear_bytes[0..4].copy_from_slice(&(clear.r as f32).to_le_bytes());
        clear_bytes[4..8].copy_from_slice(&(clear.g as f32).to_le_bytes());
        clear_bytes[8..12].copy_from_slice(&(clear.b as f32).to_le_bytes());
        clear_bytes[12..16].copy_from_slice(&(clear.a as f32).to_le_bytes());
        queue.write_buffer(&self.params_buffer, 16, &clear_bytes);

        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-terrain-texture-offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-terrain-texture-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-terrain-texture-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: {
                    // 模块内 oracle 直绘面与 pass 附着同深度（R322 WATERDEPTH-W
                    // ——pass 附着面要求全管线同格式）。
                    let dsz = target.size();
                    Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &crate::render::frame3d::one_shot_depth_view(
                            device, dsz.width, dsz.height,
                        ),
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    })
                },
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.draw(&mut pass, 0..self.index_count)?;
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-texture-readback"),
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
            .map_err(|_| TerrainTexturedGpuError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| TerrainTexturedGpuError::MapFailed)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e0234_blend_factors_map_to_wgpu() {
        let opaque = blend_state_e0234(BlendModeE0234::Opaque).unwrap();
        assert_eq!(opaque.color.src_factor, wgpu::BlendFactor::One);
        assert_eq!(opaque.color.dst_factor, wgpu::BlendFactor::Zero);
        let alpha = blend_state_e0234(BlendModeE0234::Alpha).unwrap();
        assert_eq!(alpha.color.src_factor, wgpu::BlendFactor::SrcAlpha);
        assert_eq!(alpha.color.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
        let add = blend_state_e0234(BlendModeE0234::AdditiveAlpha).unwrap();
        assert_eq!(add.color.dst_factor, wgpu::BlendFactor::One);
        let mul = blend_state_e0234(BlendModeE0234::ModulateDst).unwrap();
        assert_eq!(mul.color.src_factor, wgpu::BlendFactor::Dst);
        assert_eq!(mul.color.dst_factor, wgpu::BlendFactor::Zero);
        let dss = blend_state_e0234(BlendModeE0234::DstSrcColor).unwrap();
        assert_eq!(dss.color.src_factor, wgpu::BlendFactor::Dst);
        assert_eq!(dss.color.dst_factor, wgpu::BlendFactor::Src);
    }

    #[test]
    fn opaque_oracle_samples_center_texel() {
        let p = |slot: usize, color: [u8; 4]| {
            TerrainTexturePayload::single_mip(
                slot,
                format!("T{slot}"),
                format!("none\\T{slot}.blp"),
                2,
                2,
                color.repeat(4),
            )
        };
        let payloads = vec![p(0, [255, 0, 0, 255]), p(1, [0, 255, 0, 255])];
        let vertices = vec![
            super::super::terrain_mesh::TerrainVertex {
                x: 0.0,
                y: 0.0,
                ground14: 0,
                rec3_flags: 0,
                level_nibble: 0,
                byte9: 0,
                byte10: 0,
            };
            4
        ]
        .into_iter()
        .chain(vec![
            super::super::terrain_mesh::TerrainVertex {
                x: 1.0,
                y: 0.0,
                ground14: 1,
                rec3_flags: 0,
                level_nibble: 1,
                byte9: 0,
                byte10: 0,
            };
            4
        ])
        .collect();
        let mesh = TerrainMesh {
            layout: super::super::terrain_mesh::TileLayout::RowMajor,
            width: 2,
            height: 1,
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
        };
        let plan = TerrainLayerPlan::new(vec![
            TerrainLayerPass {
                layer: 0,
                texture_slot_override: Some(0),
                blend: BlendModeE0234::Opaque,
            },
            TerrainLayerPass {
                layer: 1,
                texture_slot_override: Some(1),
                blend: BlendModeE0234::Opaque,
            },
        ]);
        assert_eq!(
            textured_opaque_oracle(&mesh, &payloads, &plan),
            Some(vec![255, 0, 0, 255, 0, 255, 0, 255])
        );
    }
}
