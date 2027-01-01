//! Terrain geoset GPU 绘制带：批发射顶点流+逐条目纹理绑定+`FUN_6f705090` 直绘
//! 形（E-0300 增补三 J7/L7 消费；E-0268 面①绘制原语族；E-0252 ③采样契约；
//! E-0234 混合档）。零新 REA job。
//!
//! # 发射形（asm 级，FUN_6f7377b0 0x6f7377b0–0x6f737856）
//!
//! 1. `entry+0x18==−1 ∨ cell+0x40==0`→退（构建侧已滤零索引条目）。
//! 2. flush≠0→`FUN_6f704950(fmt, ECX=[entry] 纹理对象, EDX=0)`＝纹理绑定
//!    （本层=组 1 绑定组**逐发射重设**）。
//! 3. `FUN_6f737470(槽)==0`（设备 VB 未上传）∨ 显示模式位（`FUN_6f73de40`≠0）
//!    →`FUN_6f0e35b0(ECX=cell+0x10 顶点数, EDX=cell+0x14 位置, 0xc, cell+0x24
//!    法线, 0xc, 0,0,0,0, cell+0x34 UV, 8, 0, 0)`（槽 26 立即数组批发射 13 参形）。
//! 4. `FUN_6f705090(ECX=3, EDX=cell+0x40, cell+0x44, 0, conv, ctx+0x95c)`。
//! 5. `FUN_6f0e3670`（批尾）。
//!
//! 本层承载 conv==0 支：`FUN_6f0e3520`=elements(mode 3→`DAT_6fb66d8c[3]`=
//! GL_TRIANGLES, count, u16 索引)+立即绘制 ⇒ 逐发射 `draw_indexed(0..count)`。
//! 设备 VB 支（`FUN_6f737470`→`FUN_6f0e3500` vt 槽 40）与 CPU 批发射支绘**同一
//! 槽数据**（J2：`FUN_6f741610` 自同三流交织上传），wgpu 侧归一为单一路径。
//! conv≠0 索引转换支/`DAT_6fb6a624≠0` 清单支=
//! [`GeosetUnsupported::ConvPath`]/[`GeosetUnsupported::SortedListPath`]（不实现）。
//!
//! # 承载形
//!
//! - 顶点 wire=`FUN_6f741610` 交织 32B/顶点（pos3f@0/normal3f@0xc/uv2f@0x18）；
//!   索引 u16。全槽汇入单一顶点/索引缓冲（槽=字节区间；引擎=逐槽设备 VB，
//!   数据域同——`FUN_6f740cb0`+`FUN_6f72a590` 的槽内容逐字节承载）。
//! - 顶点变换=显式列主序 clip 矩阵 uniform（[`TerrainGeosetGpu::write_view_proj`]；
//!   相机域值生产方未闭合——不生成替代公式；验证面矩阵=
//!   [`GeosetRasterView::view_proj`]）。
//! - fmt=0/2 应用侧语义未证（[`GeosetUnsupported::FmtApplication`]）→E-0234 设备
//!   混合档由 [`GeosetBlendPlan`] 显式声明（每档一管线；同 `TerrainLayerPlan`
//!   口径，无缺省）。非 0 档同步带 alpha test（`FUN_6f0eb230`：`GL_ALPHA_TEST`＋
//!   `glAlphaFunc(GL_GEQUAL, ALPHAREF[mode]/255)`；geoset/cliff fmt 实参域={0,2}，
//!   非 0 恒 mode 2 → 阈值 4/255＝f32 位型 `0x3c80_8081`；E-0300 SPLAT-EV 契约 C5
//!   wgpu 对位=片元 `discard`；不透明档（mode 0）按引擎关 alpha test）。
//! - 采样器：生产=地形默认 flags 契约（E-0252 ③；Storm!406=R-G4 显式入参）；
//!   验证面=NEAREST（纹素选择确定，CPU oracle 可对拍——**非原版采样契约**）。
//! - 地形纹理上传（E-0252 ① BLP per-mip 回调 `FUN_6f197ed0`；E-0046 mip 链）：
//!   每槽上传全部原始解码 mip（`TerrainTexturePayload::mips`），`mip_level_count`
//!   =实际级数；片元两个入口用隐式导数 `textureSample` 让 GPU 按屏幕纹理尺寸选级
//!   （不再固定采样 mip 0）。alpha-test 阈值与 fog 契约不变。
//! - 载荷级数不完整/缺失（`declared_mip_count`≠实际级数或 `mip_issues` 非空）=
//!   构造期结构化拒 [`TerrainGeosetGpuError::MipChainInvalid`]，不静默回退 mip0。
//! - 越界 tile 的纯色纹理（`FUN_6f703b80`：桶/类实参未证）=构造期结构化拒
//!   （[`TerrainGeosetGpuError::PureColorTextureUnresolved`]），不白垫。

use crate::render::device::BlendModeE0234;
use crate::render::model_shading::{gpu::LIGHT_WGSL, EngineLight};
use crate::render::quad::write_rgba8_mips;
use crate::render::terrain_art::TerrainTexturePayload;
use crate::render::terrain_blend::terrain_sampler_descriptor;
use crate::render::terrain_block_bounds::block_sphere;
use crate::render::terrain_block_lighting::{BlockLighting, BLOCK_LIGHTS_WGSL};
use crate::render::terrain_geoset::{
    CellTexture, GeosetBlendPlan, GeosetEmission, GeosetRasterView, TerrainGeoset,
    GEOSET_VERTEX_STRIDE,
};
use crate::render::terrain_textured::{blend_state_e0234, TerrainTexturedGpuError};
use crate::render::texture::validate_mip_chain_refs;

/// FUN_6f705090/FUN_6f0e3550 的图元 mode（ECX=3→GL_TRIANGLES）。
pub const DRAW_MODE_TRIANGLES: u32 = 3;
/// GL_UNSIGNED_SHORT（索引元素类型，E-0268 面①）。
pub const GL_UNSIGNED_SHORT: u32 = 0x1403;
/// view_proj uniform 字节数（mat4x4f）。
pub const GEOSET_VIEW_UNIFORM_BYTES: u64 = 64;
const GEOSET_FRAME_UNIFORM_BYTES: u64 = GEOSET_VIEW_UNIFORM_BYTES + 32;

/// 采样器面（显式选择，无缺省）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeosetSampler {
    /// 验证面：NEAREST+双轴 REPEAT（纹素选择确定——CPU oracle 对拍用）。
    VerificationNearest,
    /// 生产：地形默认 flags 契约（E-0252 ③；`storm406_bits`=Storm!406 承载）。
    Terrain { storm406_bits: u8 },
}

/// 地面游程带 GPU 错误面（全部结构化）。
#[derive(Debug, Clone, PartialEq)]
pub enum TerrainGeosetGpuError {
    /// E-0234 混合因子无 wgpu 映射。
    Blend(TerrainTexturedGpuError),
    /// 发射引用的 tile 无载荷。
    TextureMissing { emission: usize, tile: u16 },
    /// 载荷表槽号重复。
    TextureSlotMismatch { index: usize, slot: usize },
    /// 载荷尺寸/字节长不自洽（不能上传）。
    TextureSizeInvalid {
        index: usize,
        slot: usize,
        width: u32,
        height: u32,
        bytes: usize,
    },
    /// 多 mip 链不完整或级尺寸不符（结构化拒；不回退 mip0）。
    MipChainInvalid {
        index: usize,
        slot: usize,
        reason: String,
    },
    /// 发射引用纯色纹理（`FUN_6f703b80` 桶/类实参未证）。
    PureColorTextureUnresolved { emission: usize },
    /// 绘制范围越界。
    DrawRangeExceeded { end: usize, count: usize },
    /// 离屏目标格式失配（验证面＝Rgba8Unorm）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败。
    MapFailed,
}

impl std::fmt::Display for TerrainGeosetGpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Blend(e) => write!(f, "地形游程带混合档：{e}"),
            Self::TextureMissing { emission, tile } => {
                write!(f, "发射 {emission} 的 tile {tile} 无纹理载荷")
            }
            Self::TextureSlotMismatch { index, slot } => {
                write!(f, "纹理载荷 {index} 的槽号 {slot} 重复")
            }
            Self::TextureSizeInvalid {
                index,
                slot,
                width,
                height,
                bytes,
            } => write!(
                f,
                "纹理载荷 {index}（槽 {slot}）尺寸 {width}×{height} 与字节长 {bytes} 不自洽"
            ),
            Self::MipChainInvalid {
                index,
                slot,
                reason,
            } => write!(f, "纹理载荷 {index}（槽 {slot}）mip 链无效：{reason}"),
            Self::PureColorTextureUnresolved { emission } => {
                write!(f, "发射 {emission} 引用纯色纹理（FUN_6f703b80 实参未证）")
            }
            Self::DrawRangeExceeded { end, count } => {
                write!(f, "绘制范围终点 {end} 超出发射数 {count}")
            }
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "地形游程带目标格式失配：{pipeline:?}≠{target:?}")
            }
            Self::MapFailed => write!(f, "地形游程带 read back 映射失败"),
        }
    }
}

impl std::error::Error for TerrainGeosetGpuError {}

/// 地面游程带 GPU 管线（发射清单+逐 tile 纹理绑定组+fmt→混合档管线）。
pub struct TerrainGeosetGpu {
    format: wgpu::TextureFormat,
    plan: GeosetBlendPlan,
    /// 格列/行数（离屏验证目标维）。
    cell_cols: u32,
    cell_rows: u32,
    /// 按混合档与背面剔除状态缓存管线。
    pipelines: Vec<(BlendModeE0234, bool, wgpu::RenderPipeline)>,
    world_camera: bool,
    view_buffer: wgpu::Buffer,
    view_bind: wgpu::BindGroup,
    lighting: BlockLighting,
    /// 按 tile 表下标索引的纹理绑定组（组 1：texture_2d+sampler）。
    texture_binds: Vec<Option<wgpu::BindGroup>>,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    /// 逐槽顶点字节区间 `(offset, len)`。
    slot_vertex_ranges: Vec<(u64, u64)>,
    /// 逐槽索引字节区间 `(offset, len)`。
    slot_index_ranges: Vec<(u64, u64)>,
    /// 每 tile 槽实际上传的 mip 级数（含 mip0；未绑定槽=0）。
    texture_mip_levels: Vec<u32>,
    emissions: Vec<GeosetEmission>,
    blocks: Vec<(std::ops::Range<usize>, super::clip_volume::Bounds)>,
    _textures: Vec<wgpu::Texture>,
    _sampler: wgpu::Sampler,
}

fn view_proj_bytes(view_proj: &[f32; 16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    for f in view_proj {
        out.extend_from_slice(&f.to_le_bytes());
    }
    out
}

const SHADER_SRC: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) depth: f32,
    @location(2) light_rgb: vec3f,
};

struct FrameUniforms {
    view_proj: mat4x4f,
    fog: vec4f,
    fog_color_enabled: vec4f,
};

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

// FUN_6f741610 vertex wire: pos3f@0, normal3f@0xc, uv2f@0x18.
@vertex
fn vs(@location(0) pos: vec3f, @location(1) normal: vec3f, @location(2) uv: vec2f) -> VsOut {
    var out: VsOut;
    out.pos = frame.view_proj * vec4f(pos, 1.0);
    out.depth = out.pos.w;
    out.uv = uv;
    out.light_rgb = vec3f(1.0);
    if (block.flags.x != 0u) {
        out.light_rgb = clamp(vertex_light(pos, normal, block.lights, block.flags.y),
                             vec3f(0.0), vec3f(1.0));
    }
    return out;
}

fn shade(texel: vec4f, in: VsOut) -> vec4f {
    var rgb = texel.rgb * in.light_rgb;
    if (frame.fog_color_enabled.w != 0.0) {
        rgb = fog_rgb(rgb, frame.fog_color_enabled.rgb, frame.fog, in.depth);
    }
    return vec4f(rgb, texel.a);
}

// 隐式导数采样（E-0252 ③ 默认 mip 链 + LINEAR_MIPMAP_NEAREST）：由 GPU 按
// 屏幕纹理尺寸选级，不固定 mip 0。
@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    return shade(textureSample(tex, samp, in.uv), in);
}

// 非不透明档（geoset/cliff fmt=2）：FUN_6f0eb230 开 GL_ALPHA_TEST +
// glAlphaFunc(GL_GEQUAL 0x206, ALPHAREF[2]/255 = 4/255)——E-0300 SPLAT-EV
// 契约 C5 wgpu 对位（阈值 f32 位型 0x3c80_8081）。
@fragment
fn fs_alpha_test(in: VsOut) -> @location(0) vec4f {
    let c = textureSample(tex, samp, in.uv);
    if (c.a < bitcast<f32>(0x3c808081u)) {
        discard;
    }
    return shade(c, in);
}
"#;

/// 档→片元入口：mode 0（Opaque）关 alpha test 走 `fs`；非 0 档走
/// `fs_alpha_test`（阈值见 shader 注；geoset/cliff 非 0 fmt 恒=2）。
fn geoset_fs_entry(mode: BlendModeE0234) -> &'static str {
    if mode == BlendModeE0234::Opaque {
        "fs"
    } else {
        "fs_alpha_test"
    }
}

/// 地形 geoset 片元两个入口（测试/审计锚：两入口均隐式采样，不固定 mip 0）。
pub const GEOSET_FRAGMENT_ENTRIES: [&str; 2] = ["fs", "fs_alpha_test"];

/// 地形 geoset shader 源（测试/审计锚：两入口 `textureSample`，无 `textureSampleLevel(..., 0.0)`）。
pub const GEOSET_SHADER_SRC: &str = SHADER_SRC;

/// 地形 geoset 采样器描述符（生产=地形默认 flags 契约 `terrain_sampler_descriptor`；
/// 验证面=NEAREST+lod 0 钳。测试/审计锚：单一源与构建设备采样器一致）。
pub fn geoset_sampler_descriptor(sampler: GeosetSampler) -> wgpu::SamplerDescriptor<'static> {
    match sampler {
        GeosetSampler::VerificationNearest => wgpu::SamplerDescriptor {
            label: Some("war3-geoset-sampler-nearest"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_min_clamp: 0.0,
            lod_max_clamp: 0.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None,
        },
        GeosetSampler::Terrain { storm406_bits } => terrain_sampler_descriptor(storm406_bits),
    }
}

impl TerrainGeosetGpu {
    /// 构建 GPU 绘制带（混合档/纹理引用/纯色未决=构造期结构化拒）。
    ///
    /// `textures[i].slot`=tile 表下标（发射的 `CellTexture::Tile(i)` 取
    /// `slot==i` 的载荷；未被引用的载荷允许在场）；`view_proj`=列主序 clip
    /// 矩阵（初始帧）。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        geoset: &TerrainGeoset,
        format: wgpu::TextureFormat,
        textures: &[TerrainTexturePayload],
        plan: &GeosetBlendPlan,
        sampler: GeosetSampler,
        view_proj: &[f32; 16],
    ) -> Result<Self, TerrainGeosetGpuError> {
        // 纹理载荷：槽号互异+按 tile 表下标索引。
        let max_tile = geoset
            .emissions
            .iter()
            .filter_map(|e| match e.texture {
                CellTexture::Tile(t) => Some(usize::from(t)),
                CellTexture::PureColor => None,
            })
            .max()
            .unwrap_or(0);
        let table_len = (max_tile + 1).max(textures.iter().map(|p| p.slot + 1).max().unwrap_or(0));
        let mut by_tile: Vec<Option<usize>> = vec![None; table_len];
        for (index, p) in textures.iter().enumerate() {
            if by_tile[p.slot].is_some() {
                return Err(TerrainGeosetGpuError::TextureSlotMismatch {
                    index,
                    slot: p.slot,
                });
            }
            by_tile[p.slot] = Some(index);
        }
        for (emission, e) in geoset.emissions.iter().enumerate() {
            match e.texture {
                CellTexture::Tile(t) => {
                    if by_tile[usize::from(t)].is_none() {
                        return Err(TerrainGeosetGpuError::TextureMissing { emission, tile: t });
                    }
                }
                CellTexture::PureColor => {
                    return Err(TerrainGeosetGpuError::PureColorTextureUnresolved { emission });
                }
            }
        }
        for (index, p) in textures.iter().enumerate() {
            let need = p.width as usize * p.height as usize * 4;
            if p.width == 0 || p.height == 0 || p.rgba.len() < need {
                return Err(TerrainGeosetGpuError::TextureSizeInvalid {
                    index,
                    slot: p.slot,
                    width: p.width,
                    height: p.height,
                    bytes: p.rgba.len(),
                });
            }
            // 原始多 mip 链完整性：缺失级/级尺寸冲突/声明级数不符=结构化拒，
            // 不静默回退到 mip0（E-0252 ① per-mip 回调 / E-0046）。
            if !p.mip_issues.is_empty() {
                return Err(TerrainGeosetGpuError::MipChainInvalid {
                    index,
                    slot: p.slot,
                    reason: format!("mip_issues={:?}", p.mip_issues),
                });
            }
            if p.declared_mip_count != p.mip_count() {
                return Err(TerrainGeosetGpuError::MipChainInvalid {
                    index,
                    slot: p.slot,
                    reason: format!(
                        "声明级数 {} ≠ 实际级数 {}",
                        p.declared_mip_count,
                        p.mip_count()
                    ),
                });
            }
            let slices = p.mip_slices();
            validate_mip_chain_refs(p.width, p.height, &slices).map_err(|e| {
                TerrainGeosetGpuError::MipChainInvalid {
                    index,
                    slot: p.slot,
                    reason: format!("{e:?}"),
                }
            })?;
        }
        let descriptor = geoset_sampler_descriptor(sampler);
        let gpu_sampler = device.create_sampler(&descriptor);

        let view_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-geoset-view-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(GEOSET_FRAME_UNIFORM_BYTES),
                },
                count: None,
            }],
        });
        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-geoset-tex-bgl"),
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
        let centers = geoset
            .blocks
            .iter()
            .map(|block| {
                let points = &geoset.slots[block.slot as usize].positions;
                let origin = points.first().copied().unwrap_or([0.0; 3]);
                let (z_min, z_max) = points.iter().fold((origin[2], origin[2]), |(lo, hi), p| {
                    (lo.min(p[2]), hi.max(p[2]))
                });
                block_sphere([origin[0], origin[1]], z_min, z_max, 0.0).center
            })
            .collect();
        let (lighting, light_bgl) = BlockLighting::new(device, centers);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-geoset-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Owned(
                [
                    SHADER_SRC,
                    LIGHT_WGSL,
                    BLOCK_LIGHTS_WGSL,
                    super::model_shading::SCENE_FOG_WGSL,
                ]
                .concat(),
            )),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-geoset-pl"),
            bind_group_layouts: &[Some(&view_bgl), Some(&tex_bgl), Some(&light_bgl)],
            immediate_size: 0,
        });
        let vertex_attrs: Vec<wgpu::VertexAttribute> = vec![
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
                format: wgpu::VertexFormat::Float32x2,
                offset: 24,
                shader_location: 2,
            },
        ];
        let mut pipelines = Vec::new();
        let mut pipeline_keys = vec![(plan.fmt0, false), (plan.fmt2, false)];
        for emission in &geoset.emissions {
            if emission.cull_back_faces_in_world {
                let mode = if emission.fmt == 0 {
                    plan.fmt0
                } else {
                    plan.fmt2
                };
                let key = (mode, true);
                if !pipeline_keys.contains(&key) {
                    pipeline_keys.push(key);
                }
            }
        }
        for (mode, cull_back) in pipeline_keys {
            if pipelines
                .iter()
                .any(|&(m, c, _)| m == mode && c == cull_back)
            {
                continue;
            }
            let blend = blend_state_e0234(mode).map_err(TerrainGeosetGpuError::Blend)?;
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-geoset-pipeline"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: GEOSET_VERTEX_STRIDE as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &vertex_attrs,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(geoset_fs_entry(mode)),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                // E-0300 事实①及增补十：悬崖主体记录 0 使用基态背面剔除。
                primitive: wgpu::PrimitiveState {
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: cull_back.then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    depth_write_enabled: Some(true),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            });
            pipelines.push((mode, cull_back, pipeline));
        }

        // 顶点/索引缓冲：全槽汇入（FUN_6f741610 交织逐槽字节承载）。
        let mut vbytes = Vec::new();
        let mut slot_vertex_ranges = Vec::with_capacity(geoset.slots.len());
        for slot in &geoset.slots {
            let inter = slot.upload_interleave();
            let offset = vbytes.len() as u64;
            vbytes.extend_from_slice(&inter);
            slot_vertex_ranges.push((offset, inter.len() as u64));
        }
        let mut ibytes = Vec::new();
        let mut slot_index_ranges = Vec::with_capacity(geoset.slots.len());
        for slot in &geoset.slots {
            let offset = ibytes.len() as u64;
            for &i in &slot.indices {
                ibytes.extend_from_slice(&i.to_le_bytes());
            }
            slot_index_ranges.push((offset, (slot.indices.len() * 2) as u64));
        }
        // Queue writes require four-byte alignment. Pad the upload tail while
        // preserving the actual Uint16 range of every draw.
        ibytes.resize(
            ibytes
                .len()
                .next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT as usize),
            0,
        );
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-geoset-vb"),
            size: vbytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !vbytes.is_empty() {
            queue.write_buffer(&vertex_buffer, 0, &vbytes);
        }
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-geoset-ib"),
            size: ibytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !ibytes.is_empty() {
            queue.write_buffer(&index_buffer, 0, &ibytes);
        }

        // 纹理上传+绑定组（逐 tile：texture_2d+sampler；行序=载荷行序）。
        // mip_level_count=实际解码级数（原始多 mip 链全传，E-0252 ① per-mip 回调）。
        let mut texture_binds: Vec<Option<wgpu::BindGroup>> = vec![None; table_len];
        let mut texture_mip_levels: Vec<u32> = vec![0; table_len];
        let mut keep_textures = Vec::with_capacity(textures.len());
        for p in textures {
            let mip_count = p.mip_count();
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-geoset-texture"),
                size: wgpu::Extent3d {
                    width: p.width,
                    height: p.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: mip_count,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let slices = p.mip_slices();
            write_rgba8_mips(device, queue, &texture, p.width, p.height, &slices);
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-geoset-tex-bg"),
                layout: &tex_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&gpu_sampler),
                    },
                ],
            });
            texture_binds[p.slot] = Some(bind);
            texture_mip_levels[p.slot] = mip_count;
            keep_textures.push(texture);
        }

        // view_proj uniform（组 0）。
        let bytes = view_proj_bytes(view_proj);
        let view_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-geoset-view"),
            size: GEOSET_FRAME_UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&view_buffer, 0, &bytes);
        let view_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-geoset-view-bg"),
            layout: &view_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &view_buffer,
                    offset: 0,
                    size: None,
                }),
            }],
        });

        let mut next = 0;
        let blocks = geoset
            .emissions
            .chunk_by(|a, b| a.block == b.block)
            .map(|emissions| {
                let start = next;
                next += emissions.len();
                let mut bounds = super::clip_volume::Bounds::from_points(
                    emissions
                        .iter()
                        .flat_map(|e| geoset.slots[e.slot as usize].positions.iter().copied()),
                );
                // E-0300 Q1: preserve the original padded XY block envelope.
                // Also enclose the actual GPU vertices, including atypical
                // input grids and the clipped blocks at the map perimeter.
                if let Some(origin) = geoset
                    .blocks
                    .get(emissions[0].block as usize)
                    .and_then(|block| geoset.slots.get(block.slot as usize))
                    .and_then(|slot| slot.positions.first())
                {
                    let padded = super::terrain_block_bounds::block_aabb(
                        [origin[0], origin[1]],
                        bounds.min[2],
                        bounds.max[2],
                    );
                    bounds.include(padded.min);
                    bounds.include(padded.max);
                }
                (start..next, bounds)
            })
            .collect();

        Ok(Self {
            format,
            plan: *plan,
            cell_cols: geoset.cell_cols,
            cell_rows: geoset.cell_rows,
            pipelines,
            world_camera: false,
            view_buffer,
            view_bind,
            lighting,
            texture_binds,
            vertex_buffer,
            index_buffer,
            slot_vertex_ranges,
            slot_index_ranges,
            texture_mip_levels,
            emissions: geoset.emissions.clone(),
            blocks,
            _textures: keep_textures,
            _sampler: gpu_sampler,
        })
    }

    /// 管线目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 发射数（`draw_range` 范围域上界）。
    pub fn emission_count(&self) -> usize {
        self.emissions.len()
    }

    /// 某 tile 槽实际上传的 mip 级数（含 mip0；未绑定槽=0）。
    pub fn texture_mip_level_count(&self, slot: usize) -> u32 {
        self.texture_mip_levels.get(slot).copied().unwrap_or(0)
    }

    /// 顶点变换矩阵更新（列主序 clip 矩阵；逐帧相机输入由调用方供给）。
    pub fn write_view_proj(&self, queue: &wgpu::Queue, view_proj: &[f32; 16]) {
        queue.write_buffer(&self.view_buffer, 0, &view_proj_bytes(view_proj));
    }

    /// 使用对局透视矩阵。此路径启用悬崖主体的正反面状态。
    pub fn write_world_view_proj(&mut self, queue: &wgpu::Queue, view_proj: &[f32; 16]) {
        self.write_view_proj(queue, view_proj);
        self.world_camera = true;
    }

    /// Update the scene fog sampled by terrain and cliff material passes.
    pub fn write_scene_fog(
        &self,
        queue: &wgpu::Queue,
        fog: Option<super::model_shading::SceneFog>,
    ) {
        let mut bytes = [0; 32];
        if let Some(fog) = fog {
            let values = fog
                .shader_params()
                .into_iter()
                .chain(fog.color)
                .chain([1.0]);
            for (dst, value) in bytes.chunks_exact_mut(4).zip(values) {
                dst.copy_from_slice(&value.to_le_bytes());
            }
        }
        queue.write_buffer(&self.view_buffer, GEOSET_VIEW_UNIFORM_BYTES, &bytes);
    }

    /// Set the E-0300 selection origins in draw block order, including water in the z bounds.
    pub fn set_block_light_centers(&mut self, centers: &[[f32; 3]]) {
        self.lighting.set_centers(centers);
    }

    /// Apply the current light group. An absent group preserves the unlit verification path.
    pub fn write_scene_lights(&mut self, queue: &wgpu::Queue, lights: Option<&[EngineLight]>) {
        self.lighting.write(queue, lights);
    }

    fn pipeline_for_fmt(&self, fmt: u8, cull_back: bool) -> &wgpu::RenderPipeline {
        // FUN_6f737860：首条目 fmt=0/后续 2 → 计划档。
        let mode = if fmt == 0 {
            self.plan.fmt0
        } else {
            self.plan.fmt2
        };
        &self
            .pipelines
            .iter()
            .find(|&&(m, c, _)| m == mode && c == cull_back)
            .expect("计划档管线在位（构造期逐档建）")
            .2
    }

    /// 逐发射绘制（`FUN_6f737860` 序的一段）：纹理绑定→批发射顶点/索引区间→
    /// `FUN_6f705090` 直绘（mode 3、conv=0）。
    pub fn draw_range(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        range: std::ops::Range<usize>,
    ) -> Result<(), TerrainGeosetGpuError> {
        if range.end > self.emissions.len() {
            return Err(TerrainGeosetGpuError::DrawRangeExceeded {
                end: range.end,
                count: self.emissions.len(),
            });
        }
        self.draw_emissions(pass, range)
    }

    /// E-0268/E-0300: emit only candidate blocks, in the full list's order.
    pub(super) fn draw_visible(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        clip: &super::clip_volume::ClipVolume,
    ) -> Result<(), TerrainGeosetGpuError> {
        let emissions = self
            .blocks
            .iter()
            .filter(|(_, bounds)| clip.intersects(*bounds))
            .flat_map(|(range, _)| range.clone());
        self.draw_emissions(pass, emissions)
    }

    fn draw_emissions(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        emissions: impl Iterator<Item = usize>,
    ) -> Result<(), TerrainGeosetGpuError> {
        // 视图绑定组对本段恒定：一次性绑定；管线/纹理绑定仅在变化时重设
        // （等价于逐发射重复设置同一状态，不改变绘制顺序与语义）。
        pass.set_bind_group(0, &self.view_bind, &[]);
        let mut last_pipeline = None;
        let mut last_light_offset = None;
        let mut last_tile: Option<usize> = None;
        for emission in emissions {
            let e = &self.emissions[emission];
            let light_offset = self.lighting.offset(e.block);
            if last_light_offset != Some(light_offset) {
                pass.set_bind_group(2, &self.lighting.bind, &[light_offset]);
                last_light_offset = Some(light_offset);
            }
            let cull_back = self.world_camera && e.cull_back_faces_in_world;
            let pipeline = (e.fmt, cull_back);
            if last_pipeline != Some(pipeline) {
                pass.set_pipeline(self.pipeline_for_fmt(e.fmt, cull_back));
                last_pipeline = Some(pipeline);
            }
            // FUN_6f704950(fmt, ECX=纹理对象, EDX=0)：flush=1 逐条目重绑。
            let tile = match e.texture {
                CellTexture::Tile(t) => usize::from(t),
                CellTexture::PureColor => {
                    return Err(TerrainGeosetGpuError::PureColorTextureUnresolved { emission })
                }
            };
            if last_tile != Some(tile) {
                let bind = self.texture_binds[tile].as_ref().ok_or(
                    TerrainGeosetGpuError::TextureMissing {
                        emission,
                        tile: match e.texture {
                            CellTexture::Tile(t) => t,
                            CellTexture::PureColor => u16::MAX,
                        },
                    },
                )?;
                pass.set_bind_group(1, bind, &[]);
                last_tile = Some(tile);
            }
            let (voff, vlen) = self.slot_vertex_ranges[e.slot as usize];
            let (ioff, ilen) = self.slot_index_ranges[e.slot as usize];
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(voff..voff + vlen));
            pass.set_index_buffer(
                self.index_buffer.slice(ioff..ioff + ilen),
                wgpu::IndexFormat::Uint16,
            );
            pass.draw_indexed(0..e.index_count, 0, 0..1);
        }
        Ok(())
    }

    /// 全发射绘制（`FUN_6f7376e0`：逐块 `FUN_6f737860` 逐条目序）。
    pub fn draw_all(&self, pass: &mut wgpu::RenderPass<'_>) -> Result<(), TerrainGeosetGpuError> {
        self.draw_range(pass, 0..self.emissions.len())
    }

    /// 离屏验证（顶视正交视图；`range`=发射下标范围——隔离对拍用；read back
    /// 去 256B 行填充）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &GeosetRasterView,
        clear: wgpu::Color,
        range: std::ops::Range<usize>,
    ) -> Result<Vec<u8>, TerrainGeosetGpuError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(TerrainGeosetGpuError::FormatMismatch {
                pipeline: self.format,
                target: wgpu::TextureFormat::Rgba8Unorm,
            });
        }
        let (width, height) = (
            self.cell_cols * view.pixels_per_cell,
            self.cell_rows * view.pixels_per_cell,
        );
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-geoset-offscreen"),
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
            label: Some("war3-geoset-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-geoset-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &crate::render::frame3d::one_shot_depth_view(device, width, height),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.draw_range(&mut pass, range)?;
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-geoset-readback"),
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
            .map_err(|_| TerrainGeosetGpuError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| TerrainGeosetGpuError::MapFailed)?;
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

    /// 地址锚与混合档去重前提（纯数据面；WARP 对拍在集成测试）。
    #[test]
    fn draw_mode_anchor() {
        assert_eq!(DRAW_MODE_TRIANGLES, 3);
        assert_eq!(GL_UNSIGNED_SHORT, 0x1403);
        assert_eq!(GEOSET_VIEW_UNIFORM_BYTES, 64);
        assert_eq!(GEOSET_VERTEX_STRIDE, 32);
    }

    /// view_proj 字节序（列主序 f32 LE）。
    #[test]
    fn view_proj_bytes_layout() {
        let mut m = [0.0f32; 16];
        m[0] = 1.0;
        m[15] = 2.0;
        let bytes = view_proj_bytes(&m);
        assert_eq!(bytes.len(), 64);
        assert_eq!(&bytes[..4], &1.0f32.to_le_bytes());
        assert_eq!(&bytes[60..], &2.0f32.to_le_bytes());
    }
}
