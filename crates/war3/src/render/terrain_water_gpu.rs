//! 水体 GPU 通道（E-0300 增补十二 B/C/D 节消费·R318 WATERWIRE 写码窗；
//! 零新 REA job——ev49-a..d 四 job 补齐 LUT 四色源）。
//!
//! # 证据契约
//!
//! | 面 | 引擎形 | 本层 |
//! |---|---|---|
//! | 几何 | `FUN_6f718a70`（w44⑭ 落码 [`crate::render::terrain_water_geom::build_water_block_slot`]：`4N` 顶点/`6N` u16 索引/深度色查表） | 输入 [`WaterBlockSlot`] 列表逐块上传 |
//! | 深度色 LUT | `FUN_6f72b270`+`6f71ef30`：MinDepth/MaxDepth/DeepLevel＋四色列（CWaterDB 列 28–43，`FUN_6f6cd9a0` 打包 `0xAARRGGBB`＝行对象 `+0x170..+0x17c`） | 调用方 [`crate::render::terrain_water_geom::WaterDepthLut`] 预烘焙进顶点色 |
//! | 顶点色 | 逐水格 `depth=water_z−full_z` 查表（ARGB dword） | 直传 wire（小端字节序 B,G,R,A）——着色器重排 `.z.y.x.w` |
//! | 纹理 | `FUN_6f743420`：`"%s%02d"` 装载 `numTex` 帧；失败退纯色 `0x400000c0`（ARGB：A=0x40 R=0 G=0 B=0xc0） | [`TerrainWaterGpu::new`] 显式纹理或回退 1×1 纯色纹理 |
//! | 绘制 | `FUN_6f737960`：逐块 `draw_indexed(mode=3, bucket=1)`＋`bind_texture(tex,+0x158,+0x154)` | 逐槽 `set_vertex_buffer`/`set_index_buffer`/`draw_indexed` |
//! | 混合 | `FUN_6f704950(fmt, EDX=record_mask)`：`fmt=water_alpha_to_blend(alphaMode)`（E-0234 档） | [`blend_state_e0234`] 同源单管线 |
//!
//! # 边界（如实，不猜）
//!
//! - 帧动画步进（`FUN_6f715270` Z 振荡/U·V 步进/纹理选帧）与岸波＝
//!   `terrain_water_geom` 侧已落码，本层静态首帧承载＝动画接线沿留；
//! - 深度交互＝pass1 无深度面（地形 pass 结构沿留）——水体穿地形遮挡
//!   沿留（引擎为独立水面 pass 带深度，`record_mask` 8/9 双态均禁深写）；
//! - 附加形变层 `ctx+0x73c` 与逐顶点迷雾色＝显式空态边界（E-0300 既有）。

use crate::render::device::BlendModeE0234;
use crate::render::model_shading::{gpu::LIGHT_WGSL, EngineLight};
use crate::render::terrain_block_lighting::{BlockLighting, BLOCK_LIGHTS_WGSL};
use crate::render::terrain_textured::blend_state_e0234;
use crate::render::terrain_water_geom::{
    step_water_anim, WaterAnimParams, WaterAnimState, WaterBlockSlot,
};

const SHADER_SRC: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
};

@group(0) @binding(0) var<uniform> view_proj: mat4x4<f32>;
// x=u_off y=v_off z=z_off w=保留（FUN_6f715270 步进产物——GPU uniform 承载
// ＝产品架构面；动画数学=terrain_water_geom::step_water_anim 单源）。
@group(0) @binding(1) var<uniform> anim: vec4<f32>;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

// 顶点 wire：pos3f@0/uv2f@0xc/color unorm8x4@0x14（20B——ARGB dword 小端
// 字节序直传 B,G,R,A，fs 重排）。
@vertex
fn vs(@location(0) pos: vec3f, @location(1) uv: vec2f, @location(2) color: vec4f) -> VsOut {
    var out: VsOut;
    let world_pos = vec3f(pos.xy, pos.z + anim.z);
    out.pos = view_proj * vec4f(world_pos, 1.0);
    out.uv = uv + vec2f(anim.x, anim.y);
    // 引擎顶点色=ARGB dword（0xAARRGGBB）——unorm8x4 小端读入 (B,G,R,A)。
    let rgba = color.zyxw;
    out.color = rgba;
    // E-0300: format (0,3), constant normal +Z, COLOR_MATERIAL ambient/diffuse.
    if (block.flags.x != 0u) {
        let rgb = vertex_light(world_pos, vec3f(0.0, 0.0, 1.0), block.lights, block.flags.y);
        out.color = vec4f(clamp(rgb * rgba.rgb, vec3f(0.0), vec3f(1.0)), rgba.a);
    }
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let t = textureSampleLevel(tex, samp, in.uv, 0.0);
    return t * in.color;
}
"#;

/// 水纹理装载失败回退纯色 `0x400000c0`（ARGB；E-0300 增补十一
/// `FUN_6f743420` 回落形）。纹理像素按 RGBA 字节序落盘（B,G,R,A）。
pub const WATER_FALLBACK_RGBA_BYTES: [u8; 4] = [0x00, 0x00, 0xc0, 0x40];

/// 顶点 wire stride：pos 12B+uv 8B+color 4B。
pub const WATER_VERTEX_STRIDE: u64 = 24;
/// view uniform 字节数（列主序 mat4——geoset 同源）。
pub const WATER_VIEW_UNIFORM_BYTES: u64 = 64;
/// anim uniform 字节数（u_off/v_off/z_off/pad——`FUN_6f715270` 步进产物）。
pub const WATER_ANIM_UNIFORM_BYTES: u64 = 16;

/// 水体 GPU 错误面。
#[derive(Debug, Clone, PartialEq)]
pub enum TerrainWaterGpuError {
    /// 顶点/索引数不一致（块槽完整性门）。
    SlotShapeMismatch {
        slot: usize,
        positions: usize,
        uvs: usize,
        colors: usize,
    },
    /// 索引越顶点数（u16 域门）。
    IndexOutOfRange { slot: usize, index: u32, count: u32 },
    /// 顶点数越 u16 索引域（单槽 4N≤65536）。
    VertexCountExceeded { slot: usize, count: u32 },
    /// 混合档构造失败（E-0234 档域门）。
    Blend(String),
    /// 离屏目标格式失配。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
}

impl std::fmt::Display for TerrainWaterGpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SlotShapeMismatch {
                slot,
                positions,
                uvs,
                colors,
            } => write!(
                f,
                "水体块槽 {slot} 形失配：pos {positions}/uv {uvs}/color {colors}"
            ),
            Self::IndexOutOfRange { slot, index, count } => {
                write!(f, "水体块槽 {slot} 索引 {index} 越顶点数 {count}")
            }
            Self::VertexCountExceeded { slot, count } => {
                write!(f, "水体块槽 {slot} 顶点数 {count} 越 u16 索引域")
            }
            Self::Blend(e) => write!(f, "水体混合档：{e}"),
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "水体目标格式失配：{pipeline:?}≠{target:?}")
            }
        }
    }
}

impl std::error::Error for TerrainWaterGpuError {}

/// 水体 GPU 通道（逐块槽绘制=引擎 `FUN_6f737960` 逐块序直译）。
pub struct TerrainWaterGpu {
    pipeline: wgpu::RenderPipeline,
    view_buffer: wgpu::Buffer,
    view_bind: wgpu::BindGroup,
    anim_buffer: wgpu::Buffer,
    anim_params: Option<WaterAnimParams>,
    anim_state: Option<WaterAnimState>,
    tex_binds: Vec<wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    _textures: Vec<wgpu::Texture>,
    _sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    /// 逐槽顶点 (offset,len) 字节域。
    slot_vertex_ranges: Vec<(u64, u64)>,
    /// 逐槽索引 (offset,len) 字节域。
    slot_index_ranges: Vec<(u64, u64)>,
    slot_bounds: Vec<super::clip_volume::Bounds>,
    lighting: BlockLighting,
    lighting_enabled: bool,
}

impl TerrainWaterGpu {
    /// 构建水体通道（块槽形状门构造期拒绝）。
    ///
    /// `texture`=可选水面帧纹理 RGBA8 字节+尺寸（None=引擎回退纯色
    /// `0x400000c0`）；`blend`=E-0234 混合档（`water_alpha_to_blend` 映射
    /// 后档位）。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view_proj: &[f32; 16],
        format: wgpu::TextureFormat,
        slots: &[WaterBlockSlot],
        blend: BlendModeE0234,
        textures: &[(&[u8], u32, u32)],
        anim: Option<(WaterAnimParams, WaterAnimState)>,
    ) -> Result<Self, TerrainWaterGpuError> {
        // ── 顶点/索引缓冲：全槽汇入（逐槽字节域=引擎逐块 draw 承载） ──
        let mut vbytes = Vec::new();
        let mut ibytes = Vec::new();
        let mut slot_vertex_ranges = Vec::with_capacity(slots.len());
        let mut slot_index_ranges = Vec::with_capacity(slots.len());
        for (k, slot) in slots.iter().enumerate() {
            let n = slot.positions.len();
            if slot.uvs.len() != n || slot.colors.len() != n {
                return Err(TerrainWaterGpuError::SlotShapeMismatch {
                    slot: k,
                    positions: slot.positions.len(),
                    uvs: slot.uvs.len(),
                    colors: slot.colors.len(),
                });
            }
            if n > u16::MAX as usize {
                return Err(TerrainWaterGpuError::VertexCountExceeded {
                    slot: k,
                    count: n as u32,
                });
            }
            for i in &slot.indices {
                if (*i as u32) >= n as u32 {
                    return Err(TerrainWaterGpuError::IndexOutOfRange {
                        slot: k,
                        index: *i as u32,
                        count: n as u32,
                    });
                }
            }
            let voff = vbytes.len() as u64;
            for (p, (uv, c)) in slot.positions.iter().zip(slot.uvs.iter().zip(&slot.colors)) {
                vbytes.extend_from_slice(&p[0].to_le_bytes());
                vbytes.extend_from_slice(&p[1].to_le_bytes());
                vbytes.extend_from_slice(&p[2].to_le_bytes());
                vbytes.extend_from_slice(&uv[0].to_le_bytes());
                vbytes.extend_from_slice(&uv[1].to_le_bytes());
                vbytes.extend_from_slice(&c.to_le_bytes());
            }
            slot_vertex_ranges.push((voff, vbytes.len() as u64 - voff));
            let ioff = ibytes.len() as u64;
            for i in &slot.indices {
                ibytes.extend_from_slice(&i.to_le_bytes());
            }
            slot_index_ranges.push((ioff, ibytes.len() as u64 - ioff));
        }
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-water-vb"),
            size: (vbytes.len() as u64).max(4),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !vbytes.is_empty() {
            queue.write_buffer(&vertex_buffer, 0, &vbytes);
        }
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-water-ib"),
            size: (ibytes.len() as u64).max(4),
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !ibytes.is_empty() {
            queue.write_buffer(&index_buffer, 0, &ibytes);
        }

        // ── 纹理（`"%s%02d"` 逐帧；空=回退纯色 1×1 0x400000c0） ──
        let frames: Vec<(u32, u32, Vec<u8>)> = if textures.is_empty() {
            vec![(1, 1, WATER_FALLBACK_RGBA_BYTES.to_vec())]
        } else {
            textures
                .iter()
                .map(|(rgba, w, h)| (*w, *h, rgba.to_vec()))
                .collect()
        };
        let mut frame_binds = Vec::with_capacity(frames.len());
        for (fi, (tw, th, rgba)) in frames.iter().enumerate() {
            let tex_size = wgpu::Extent3d {
                width: *tw,
                height: *th,
                depth_or_array_layers: 1,
            };
            let texture_gpu = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-water-tex"),
                size: tex_size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let tex_view = texture_gpu.create_view(&wgpu::TextureViewDescriptor::default());
            // 行填充 256B 对齐（COPY_BYTES_PER_ROW_ALIGN——与 overlay 同法）。
            let row = (*tw * 4) as usize;
            let padded_row = row.next_multiple_of(256);
            let upload: std::borrow::Cow<'_, [u8]> = if padded_row == row {
                std::borrow::Cow::Borrowed(rgba)
            } else {
                let mut out = vec![0u8; padded_row * *th as usize];
                for y in 0..*th as usize {
                    out[y * padded_row..y * padded_row + row]
                        .copy_from_slice(&rgba[y * row..(y + 1) * row]);
                }
                std::borrow::Cow::Owned(out)
            };
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture_gpu,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &upload,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row as u32),
                    rows_per_image: Some(*th),
                },
                tex_size,
            );
            let _ = fi;
            frame_binds.push((texture_gpu, tex_view));
        }
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("war3-water-samp"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        // ── 布局/管线（geoset 同源 view+tex 两 BGL） ──
        let view_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-water-view-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(WATER_VIEW_UNIFORM_BYTES),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(WATER_ANIM_UNIFORM_BYTES),
                    },
                    count: None,
                },
            ],
        });
        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-water-tex-bgl"),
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
        let (lighting, light_bgl) = BlockLighting::new(device, vec![[0.0; 3]; slots.len()]);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-water-shader"),
            source: wgpu::ShaderSource::Wgsl(
                [SHADER_SRC, LIGHT_WGSL, BLOCK_LIGHTS_WGSL].concat().into(),
            ),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-water-pl"),
            bind_group_layouts: &[Some(&view_bgl), Some(&tex_bgl), Some(&light_bgl)],
            immediate_size: 0,
        });
        let blend =
            blend_state_e0234(blend).map_err(|e| TerrainWaterGpuError::Blend(e.to_string()))?;
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-water-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: WATER_VERTEX_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 12,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Unorm8x4,
                            offset: 20,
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
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            // 无剔除：绕序未证（与 geoset 同口径，不引入背面剔除假设）。
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                // FUN_6f704970 record_mask bit3（8/9 双态）＝glDepthMask 写关——
                // 增补十 A 节六位机位转录（test=LEQUAL 生效）。
                depth_write_enabled: Some(false),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let view_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-water-view"),
            size: WATER_VIEW_UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut view_bytes = Vec::with_capacity(64);
        for f in view_proj {
            view_bytes.extend_from_slice(&f.to_le_bytes());
        }
        queue.write_buffer(&view_buffer, 0, &view_bytes);
        // anim uniform（初始=state 现值——u/v/z 偏移）。
        let anim_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-water-anim"),
            size: WATER_ANIM_UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (anim_params, anim_state) = match anim {
            Some((p, s)) => (Some(p), Some(s)),
            None => (None, None),
        };
        let write_anim = |queue: &wgpu::Queue, st: &WaterAnimState| {
            let bytes = [
                st.u_off.to_le_bytes(),
                st.v_off.to_le_bytes(),
                st.z_off.to_le_bytes(),
                0f32.to_le_bytes(),
            ]
            .concat();
            queue.write_buffer(&anim_buffer, 0, &bytes);
        };
        if let Some(s) = anim_state.as_ref() {
            write_anim(queue, s);
        }
        let view_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-water-view-bind"),
            layout: &view_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: view_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: anim_buffer.as_entire_binding(),
                },
            ],
        });
        // 逐帧 bind 组（`"%s%02d"` 逐帧换装——FUN_6f743420 帧序列承载）。
        let tex_binds: Vec<wgpu::BindGroup> = frame_binds
            .iter()
            .map(|(_t, view)| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("war3-water-tex-bind"),
                    layout: &tex_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&sampler),
                        },
                    ],
                })
            })
            .collect();
        let textures_keep: Vec<wgpu::Texture> = frame_binds.into_iter().map(|(t, _)| t).collect();

        Ok(Self {
            pipeline,
            view_buffer,
            view_bind,
            anim_buffer,
            anim_params,
            anim_state,
            tex_binds,
            vertex_buffer,
            index_buffer,
            _textures: textures_keep,
            _sampler: sampler,
            format,
            slot_vertex_ranges,
            slot_index_ranges,
            slot_bounds: slots
                .iter()
                .map(|slot| super::clip_volume::Bounds::from_points(slot.positions.iter().copied()))
                .collect(),
            lighting,
            lighting_enabled: false,
        })
    }

    /// Enable Water.slk lighting using terrain block centers in water slot order.
    pub fn enable_lighting(&mut self, centers: &[[f32; 3]]) {
        self.lighting.set_centers(centers);
        self.lighting_enabled = true;
    }

    /// Submit the normal group 2 lights for the current frame (E-0313).
    pub fn write_scene_lights(&mut self, queue: &wgpu::Queue, lights: Option<&[EngineLight]>) {
        if self.lighting_enabled {
            self.lighting.write(queue, lights);
        }
    }

    /// 帧动画步进（`FUN_6f715270` 数学单源＋anim uniform 重写；`dt`=显式
    /// 输入——无 anim 参数=空操作）。
    pub fn step_anim(&mut self, queue: &wgpu::Queue, dt: f32) {
        if let (Some(params), Some(st)) = (self.anim_params.as_mut(), self.anim_state.as_mut()) {
            step_water_anim(params, st, dt);
            let bytes = [
                st.u_off.to_le_bytes(),
                st.v_off.to_le_bytes(),
                st.z_off.to_le_bytes(),
                0f32.to_le_bytes(),
            ]
            .concat();
            queue.write_buffer(&self.anim_buffer, 0, &bytes);
        }
    }

    /// 当前帧动画态读面（锚行/审计用）。
    pub fn anim_state(&self) -> Option<&WaterAnimState> {
        self.anim_state.as_ref()
    }

    /// 管线目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 顶点变换矩阵更新（列主序 clip 矩阵——geoset `write_view_proj` 同形；
    /// 对局相机逐帧重写为同源 view_proj）。
    pub fn write_view_proj(&self, queue: &wgpu::Queue, view_proj: &[f32; 16]) {
        let mut out = Vec::with_capacity(64);
        for f in view_proj {
            out.extend_from_slice(&f.to_le_bytes());
        }
        queue.write_buffer(&self.view_buffer, 0, &out);
    }

    /// 逐槽发射（引擎 `FUN_6f737960` 逐块 `draw_indexed` 序直译——geoset
    /// 同法逐槽字节域切片）。
    pub fn draw_all(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.draw_slots(pass, None);
    }

    /// Keep the water slot order. Its actual geometry can extend beyond the
    /// terrain surface, so test the water slot's own bounds.
    pub(super) fn draw_slots(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        clip: Option<&super::clip_volume::ClipVolume>,
    ) {
        let frame = self
            .anim_state
            .as_ref()
            .map(|st| st.tex_idx)
            .unwrap_or(0)
            .clamp(0, self.tex_binds.len() as i32 - 1) as usize;
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.view_bind, &[]);
        pass.set_bind_group(1, &self.tex_binds[frame], &[]);
        for slot in 0..self.slot_index_ranges.len() {
            let (voff, vlen) = self.slot_vertex_ranges[slot];
            let (ioff, ilen) = self.slot_index_ranges[slot];
            if ilen == 0 || clip.is_some_and(|clip| !clip.intersects(self.slot_bounds[slot])) {
                continue;
            }
            pass.set_bind_group(2, &self.lighting.bind, &[self.lighting.offset(slot as u32)]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(voff..voff + vlen));
            pass.set_index_buffer(
                self.index_buffer.slice(ioff..ioff + ilen),
                wgpu::IndexFormat::Uint16,
            );
            pass.draw_indexed(0..(ilen / 2) as u32, 0, 0..1);
        }
    }
}
