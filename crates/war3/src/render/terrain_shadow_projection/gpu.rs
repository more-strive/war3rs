use super::*;
use crate::render::model_shading::{SceneFog, SCENE_FOG_WGSL};
use crate::render::quad::write_rgba8_mips;

// ── 投影 GPU 验证链 ──

/// 投影 GPU 错误面（全部结构化）。
#[derive(Debug, Clone, PartialEq)]
pub enum ShadowProjectionError {
    /// 缺少完整的投影掩码像素源。
    MaskPending(ShadowPending),
    /// 计划为空。
    EmptyPlan,
    /// 显式掩码源缺少某块（或尺寸错）。
    MaskMissing { block: usize, mask_index: usize },
    /// 更新指向当前投影计划没有分配的掩码记录。
    UnknownMaskRecord(u32),
    /// 显式掩码字节数不符（须 16×16×4）。
    MaskSizeInvalid {
        block: usize,
        mask_index: usize,
        bytes: usize,
    },
    /// 顶点模式不受支持（只承载 mode 3/4）。
    UnsupportedMode { block: usize, mode: u32 },
    /// 索引越出本块顶点数。
    IndexOutOfRange {
        block: usize,
        index: u16,
        vertices: usize,
    },
    /// 目标格式失配（验证面＝Rgba8Unorm）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败。
    MapFailed,
}

impl std::fmt::Display for ShadowProjectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MaskPending(p) => write!(f, "投影掩码源未闭：{}", p.as_str()),
            Self::EmptyPlan => write!(f, "投影计划为空"),
            Self::MaskMissing { block, mask_index } => {
                write!(f, "投影块 {block}（掩码记录 {mask_index}）缺显式掩码")
            }
            Self::UnknownMaskRecord(index) => write!(f, "投影计划没有掩码记录 {index}"),
            Self::MaskSizeInvalid {
                block,
                mask_index,
                bytes,
            } => write!(
                f,
                "投影块 {block}（掩码记录 {mask_index}）掩码字节 {bytes} ≠ {MASK_RGBA8_BYTES}"
            ),
            Self::UnsupportedMode { block, mode } => {
                write!(f, "投影块 {block} 图元模式 {mode} 未承载")
            }
            Self::IndexOutOfRange {
                block,
                index,
                vertices,
            } => write!(f, "投影块 {block} 索引 {index} 越界（顶点数 {vertices}）"),
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "投影目标格式失配：{pipeline:?}≠{target:?}")
            }
            Self::MapFailed => write!(f, "投影 read back 映射失败"),
        }
    }
}

impl std::error::Error for ShadowProjectionError {}

pub(super) const SHADOW_SHADER_SRC: &str = r#"
struct FrameUniforms {
    view_proj: mat4x4f,
    fog: vec4f,
    fog_color_enabled: vec4f,
};

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) depth: f32,
};

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(1) @binding(0) var mask_tex: texture_2d<f32>;
@group(1) @binding(1) var mask_samp: sampler;

// 投影节点/块级 quad 顶点 wire=FUN_6f0e35b0 格式 (0,2)：pos3f/normal3f/uv2f。
@vertex
fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> VsOut {
    var out: VsOut;
    out.pos = frame.view_proj * vec4f(pos, 1.0);
    out.depth = out.pos.w;
    out.uv = uv;
    return out;
}

// 投影 pass：unit0 mode=1（GL_MODULATE）→ 掩码贴图纹素；alpha test
// GEQUAL 4/255（ALPHAREF[2]/255，位型 0x3c80_8081，E-0300 增补十 B）；
// FOG 位按偏好开时沿共享地形雾函数（仅 RGB，alpha 保留）。
@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let c = textureSample(mask_tex, mask_samp, in.uv);
    if (c.a < bitcast<f32>(0x3c808081u)) {
        discard;
    }
    if (frame.fog_color_enabled.w == 0.0) {
        return c;
    }
    return vec4f(fog_rgb(c.rgb, frame.fog_color_enabled.rgb, frame.fog, in.depth), c.a);
}
"#;

const SHADOW_FRAME_BYTES: u64 = 64 + 32;

struct ShadowDrawItem {
    bind_index: usize,
    first_index: u32,
    index_count: u32,
    strip: bool,
}

/// 投影 GPU 绘制对象（验证链；生产因掩码源未闭不构造）。
pub struct ShadowProjectionGpu {
    pipeline_list: wgpu::RenderPipeline,
    pipeline_strip: wgpu::RenderPipeline,
    view_buffer: wgpu::Buffer,
    view_bind: wgpu::BindGroup,
    mask_binds: Vec<wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    draws: Vec<ShadowDrawItem>,
    format: wgpu::TextureFormat,
    mask_textures: BTreeMap<u32, (usize, wgpu::Texture)>,
    _sampler: wgpu::Sampler,
}

fn shadow_frame_bytes(view_proj: &[f32; 16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(SHADOW_FRAME_BYTES as usize);
    for f in view_proj {
        out.extend_from_slice(&f.to_le_bytes());
    }
    out.extend_from_slice(&[0u8; 32]);
    out
}

fn shadow_interleave(pos: &[[f32; 3]], nrm: &[[f32; 3]], uv: &[[f32; 2]]) -> Vec<u8> {
    let n = pos.len().min(nrm.len()).min(uv.len());
    let mut out = Vec::with_capacity(n * 32);
    for i in 0..n {
        for f in pos[i] {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for f in nrm[i] {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for f in uv[i] {
            out.extend_from_slice(&f.to_le_bytes());
        }
    }
    out
}

impl ShadowProjectionGpu {
    /// 构建投影 GPU 链（仅在显式掩码源 `ShadowMaskSource::Provided` 下可构建；
    /// `Pending` 结构化拒 [`ShadowProjectionError::MaskPending`]）。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        band: &CliffBand,
        plan: &ShadowProjectionPlan,
        masks: &ShadowMaskSource,
        format: wgpu::TextureFormat,
        view_proj: &[f32; 16],
        depth_setting: u32,
    ) -> Result<Self, ShadowProjectionError> {
        if plan.blocks.is_empty() {
            return Err(ShadowProjectionError::EmptyPlan);
        }
        let provided: &[ShadowMaskBlock] = match masks {
            ShadowMaskSource::Pending(p) => return Err(ShadowProjectionError::MaskPending(*p)),
            ShadowMaskSource::Provided(v) => v,
        };
        let spec = ProjectionGlStateSpec::from_tables().ok_or(ShadowProjectionError::EmptyPlan)?;
        let mut mask_by_block: BTreeMap<u32, &[u8]> = BTreeMap::new();
        for m in provided {
            mask_by_block.insert(m.block, m.pixels.as_slice());
        }
        let mut vbytes = Vec::new();
        let mut ibytes = Vec::new();
        let mut draws = Vec::new();
        let mut block_masks: Vec<&[u8]> = Vec::with_capacity(plan.blocks.len());
        for (bi, block) in plan.blocks.iter().enumerate() {
            let pixels = mask_by_block
                .get(&(block.mask_index as u32))
                .copied()
                .ok_or(ShadowProjectionError::MaskMissing {
                    block: bi,
                    mask_index: block.mask_index,
                })?;
            if pixels.len() != MASK_RGBA8_BYTES {
                return Err(ShadowProjectionError::MaskSizeInvalid {
                    block: bi,
                    mask_index: block.mask_index,
                    bytes: pixels.len(),
                });
            }
            block_masks.push(pixels);
            let bind_index = bi;
            // 块级 quad 段（FUN_6f737500：块+0x80≠0）：mode 3（FUN_6f705090）。
            if !block.quad_indices.is_empty() {
                let vcount = block.quad_positions.len();
                if let Some(&bad) = block.quad_indices.iter().find(|&&i| i as usize >= vcount) {
                    return Err(ShadowProjectionError::IndexOutOfRange {
                        block: bi,
                        index: bad,
                        vertices: vcount,
                    });
                }
                if block.quad_uvs.len() != vcount {
                    return Err(ShadowProjectionError::MaskSizeInvalid {
                        block: bi,
                        mask_index: block.mask_index,
                        bytes: block.quad_uvs.len(),
                    });
                }
                let base_v = (vbytes.len() / 32) as u32;
                vbytes.extend_from_slice(&shadow_interleave(
                    &block.quad_positions,
                    &block.quad_normals,
                    &block.quad_uvs,
                ));
                let base_i = (ibytes.len() / 4) as u32;
                for &i in &block.quad_indices {
                    ibytes.extend_from_slice(&(base_v + u32::from(i)).to_le_bytes());
                }
                draws.push(ShadowDrawItem {
                    bind_index,
                    first_index: base_i,
                    index_count: block.quad_indices.len() as u32,
                    strip: false,
                });
            }
            // 节点段：逐条目逐节点（FUN_6f737500 节点段）逐组（mode 3/4）。
            let band_block = band.blocks.get(block.block);
            let mut node_cursor = 0usize;
            if let Some(band_block) = band_block {
                for entry in &band_block.entries {
                    if entry.placement.is_none() {
                        continue;
                    }
                    for node in &entry.nodes {
                        let idx = node_cursor;
                        node_cursor += 1;
                        let pos = &block.node_positions[idx];
                        let nrm = &block.node_normals[idx];
                        let uv = &block.node_uvs[idx];
                        let vcount = pos.len();
                        if vcount == 0 {
                            continue;
                        }
                        for group in &node.groups {
                            let strip = match group.mode {
                                3 => false,
                                4 => true,
                                other => {
                                    return Err(ShadowProjectionError::UnsupportedMode {
                                        block: bi,
                                        mode: other,
                                    })
                                }
                            };
                            if let Some(&bad) =
                                group.indices.iter().find(|&&i| i as usize >= vcount)
                            {
                                return Err(ShadowProjectionError::IndexOutOfRange {
                                    block: bi,
                                    index: bad,
                                    vertices: vcount,
                                });
                            }
                            if group.indices.is_empty() {
                                continue;
                            }
                            let base_v = (vbytes.len() / 32) as u32;
                            vbytes.extend_from_slice(&shadow_interleave(pos, nrm, uv));
                            let base_i = (ibytes.len() / 4) as u32;
                            for &i in &group.indices {
                                ibytes.extend_from_slice(&(base_v + u32::from(i)).to_le_bytes());
                            }
                            draws.push(ShadowDrawItem {
                                bind_index,
                                first_index: base_i,
                                index_count: group.indices.len() as u32,
                                strip,
                            });
                        }
                    }
                }
            }
        }
        if draws.is_empty() {
            return Err(ShadowProjectionError::EmptyPlan);
        }
        let mut mask_textures = BTreeMap::new();
        let mut mask_views = Vec::with_capacity(block_masks.len());
        for (bi, (block, pixels)) in plan.blocks.iter().zip(block_masks).enumerate() {
            let (_, texture) = mask_textures
                .entry(block.mask_index as u32)
                .or_insert_with(|| {
                    let texture = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("war3-shadow-mask"),
                        size: wgpu::Extent3d {
                            width: MASK_SIZE,
                            height: MASK_SIZE,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    });
                    write_rgba8_mips(
                        device,
                        queue,
                        &texture,
                        MASK_SIZE,
                        MASK_SIZE,
                        &[(0, pixels)],
                    );
                    (bi, texture)
                });
            mask_views.push(texture.create_view(&wgpu::TextureViewDescriptor::default()));
        }
        let sampler = device.create_sampler(&shadow_mask_sampler_descriptor(depth_setting));

        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-shadow-frame-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(SHADOW_FRAME_BYTES),
                },
                count: None,
            }],
        });
        let mask_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-shadow-mask-bgl"),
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
        let frame_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-frame"),
            size: SHADOW_FRAME_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&frame_buffer, 0, &shadow_frame_bytes(view_proj));
        let frame_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-shadow-frame-bg"),
            layout: &frame_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &frame_buffer,
                    offset: 0,
                    size: None,
                }),
            }],
        });
        let mask_binds: Vec<wgpu::BindGroup> = mask_views
            .iter()
            .map(|view| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("war3-shadow-mask-bg"),
                    layout: &mask_bgl,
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

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-shadow-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Owned(
                [SHADOW_SHADER_SRC, SCENE_FOG_WGSL].concat(),
            )),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-shadow-pl"),
            bind_group_layouts: &[Some(&frame_bgl), Some(&mask_bgl)],
            immediate_size: 0,
        });
        let vertex_attrs = [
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
        let make_pipeline = |topology: wgpu::PrimitiveTopology| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-shadow-pipeline"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &vertex_attrs,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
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
                primitive: wgpu::PrimitiveState {
                    topology,
                    strip_index_format: (topology == wgpu::PrimitiveTopology::TriangleStrip)
                        .then_some(wgpu::IndexFormat::Uint32),
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: spec.cull_mode,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_compare: Some(spec.depth_compare),
                    depth_write_enabled: Some(spec.depth_write),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline_list = make_pipeline(wgpu::PrimitiveTopology::TriangleList);
        let pipeline_strip = make_pipeline(wgpu::PrimitiveTopology::TriangleStrip);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-vb"),
            size: vbytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buffer, 0, &vbytes);
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-ib"),
            size: ibytes.len() as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&index_buffer, 0, &ibytes);
        Ok(Self {
            pipeline_list,
            pipeline_strip,
            view_buffer: frame_buffer,
            view_bind: frame_bind,
            mask_binds,
            vertex_buffer,
            index_buffer,
            draws,
            format,
            mask_textures,
            _sampler: sampler,
        })
    }

    /// 管线目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 绘制项数（块级 quad＋节点组）。
    pub fn draw_count(&self) -> usize {
        self.draws.len()
    }

    /// 重传一个脏掩码记录的整张纹理（E-0300 `FUN_6f7424c0`）。
    pub fn write_mask_block(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mask: &ShadowMaskBlock,
    ) -> Result<(), ShadowProjectionError> {
        let (block, texture) = self
            .mask_textures
            .get(&mask.block)
            .ok_or(ShadowProjectionError::UnknownMaskRecord(mask.block))?;
        if mask.pixels.len() != MASK_RGBA8_BYTES {
            return Err(ShadowProjectionError::MaskSizeInvalid {
                block: *block,
                mask_index: mask.block as usize,
                bytes: mask.pixels.len(),
            });
        }
        write_rgba8_mips(
            device,
            queue,
            texture,
            MASK_SIZE,
            MASK_SIZE,
            &[(0, &mask.pixels)],
        );
        Ok(())
    }

    /// 更新投影矩阵（逐帧相机输入由调用方供给；世界→掩码空间的映射全在 UV 里）。
    pub fn write_view_proj(&self, queue: &wgpu::Queue, view_proj: &[f32; 16]) {
        queue.write_buffer(&self.view_buffer, 0, &shadow_frame_bytes(view_proj));
    }

    /// 写场景雾（GL_FOG 位随偏好；`None`＝关）。
    pub fn write_scene_fog(&self, queue: &wgpu::Queue, fog: Option<SceneFog>) {
        let mut bytes = [0u8; 32];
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
        queue.write_buffer(&self.view_buffer, 64, &bytes);
    }

    /// 提交全部投影绘制项（块级 quad 段＋节点段；绑定组按块切换）。
    pub fn draw_all(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.view_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        let mut last_bind = usize::MAX;
        let mut last_strip: Option<bool> = None;
        for d in &self.draws {
            if last_bind != d.bind_index {
                pass.set_bind_group(1, &self.mask_binds[d.bind_index], &[]);
                last_bind = d.bind_index;
            }
            if last_strip != Some(d.strip) {
                pass.set_pipeline(if d.strip {
                    &self.pipeline_strip
                } else {
                    &self.pipeline_list
                });
                last_strip = Some(d.strip);
            }
            pass.draw_indexed(d.first_index..d.first_index + d.index_count, 0, 0..1);
        }
    }

    /// 离屏验证（read back RGBA8）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        clear: wgpu::Color,
    ) -> Result<Vec<u8>, ShadowProjectionError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(ShadowProjectionError::FormatMismatch {
                pipeline: self.format,
                target: wgpu::TextureFormat::Rgba8Unorm,
            });
        }
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-shadow-offscreen"),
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
            label: Some("war3-shadow-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-shadow-pass"),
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
            self.draw_all(&mut pass);
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-readback"),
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
            .map_err(|_| ShadowProjectionError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| ShadowProjectionError::MapFailed)?;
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
