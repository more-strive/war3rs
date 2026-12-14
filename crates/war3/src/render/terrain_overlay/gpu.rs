//! 覆盖层 GPU 通道（逐桶绘制=引擎 20 桶序直译）。

use super::*;

// ── GPU 通道（逐桶绘制=引擎 20 桶序直译） ──

const SHADER_SRC: &str = r#"
struct Params {
    // x=格宽 y=格高 z=桶数 w=保留
    grid: vec4u,
    clear: vec4f,
    // 逐桶 {x=层号(0xffffffff=不绑定) yzw=保留}
    buckets: array<vec4u, 20>,
    // x=画布宽 y=画布高
    tex: vec4u,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(1) @binding(0) var tex: texture_2d_array<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) @interpolate(flat) bucket: u32,
};

@vertex
fn vs(
    @location(0) grid: vec2f,
    @location(1) @interpolate(flat) bucket: u32,
) -> VsOut {
    let w = f32(params.grid.x);
    let h = f32(params.grid.y);
    var out: VsOut;
    out.pos = vec4f(grid.x / w * 2.0 - 1.0, 1.0 - grid.y / h * 2.0, 0.0, 1.0);
    out.bucket = bucket;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let mapping = params.buckets[in.bucket];
    if (mapping.x == 0xffffffffu) { discard; }
    // 中心纹素 UV（E-0252 ③：LINEAR 档纹素中心退化=精确纹素）。
    let tw = f32(params.tex.x);
    let th = f32(params.tex.y);
    let uv = vec2f(floor(tw / 2.0) + 0.5, floor(th / 2.0) + 0.5) / vec2f(tw, th);
    return textureSampleLevel(tex, samp, uv, i32(mapping.x), 0.0);
}
"#;

/// 覆盖层 GPU 错误面。
#[derive(Debug, Clone, PartialEq)]
pub enum TerrainOverlayGpuError {
    /// 画布/计划错误。
    Canvas(OverlayCanvasError),
    /// 绘制范围越界（防御面——draw_all 恒全桶）。
    DrawRangeExceeded { end: u32, index_count: u32 },
    /// 离屏目标格式失配（验证面＝Rgba8Unorm）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败。
    MapFailed,
}

impl std::fmt::Display for TerrainOverlayGpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Canvas(e) => write!(f, "覆盖层纹理面失败：{e}"),
            Self::DrawRangeExceeded { end, index_count } => {
                write!(f, "覆盖层绘制终点 {end} 超出索引数 {index_count}")
            }
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "覆盖层目标格式失配：{pipeline:?}≠{target:?}")
            }
            Self::MapFailed => write!(f, "覆盖层 read back 映射失败"),
        }
    }
}

impl std::error::Error for TerrainOverlayGpuError {}

/// 覆盖层顶点 GPU wire stride（grid2f+z f32+attr 12B+桶号 u32=28B）。
pub const OVERLAY_VERTEX_STRIDE: u64 = 8 + 4 + 12 + 4;
/// uniform 字节数：grid(16)+clear(16)+buckets(20×16)+tex(16)。
const PARAMS_BYTES: usize = 16 + 16 + OVERLAY_BUCKET_COUNT * 16 + 16;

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

/// 覆盖层 GPU 管线（顶点 wire=grid xy+z+attr 12B+桶号；逐桶索引绘制）。
pub struct TerrainOverlayGpu {
    pipeline: wgpu::RenderPipeline,
    params_buffer: wgpu::Buffer,
    params_bind: wgpu::BindGroup,
    layer_bind: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    _texture: wgpu::Texture,
    _sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    /// 逐桶索引段（累计基；桶序=引擎绘制序 0..19）。
    bucket_ranges: [(u32, u32); OVERLAY_BUCKET_COUNT],
}

impl TerrainOverlayGpu {
    /// 构建覆盖层通道（画布/计划错误构造期拒绝）。
    ///
    /// `storm406_bits`=E-0252 ③ 采样 flags 承载（显式入参不注入缺省）。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        overlay: &TerrainOverlayMesh,
        format: wgpu::TextureFormat,
        plan: &OverlayTexturePlan,
        tile_payloads: &[TerrainTexturePayload],
        storm406_bits: u8,
    ) -> Result<Self, TerrainOverlayGpuError> {
        let (canvas, mapping) =
            overlay_bucket_canvases(plan, tile_payloads).map_err(TerrainOverlayGpuError::Canvas)?;
        let (tw, th) = (canvas.width, canvas.height);

        let mut params = vec![0u8; PARAMS_BYTES];
        params[0..4].copy_from_slice(&overlay.width.to_le_bytes());
        params[4..8].copy_from_slice(&overlay.height.to_le_bytes());
        params[8..12].copy_from_slice(&(OVERLAY_BUCKET_COUNT as u32).to_le_bytes());
        for (b, m) in mapping.iter().enumerate() {
            let off = 32 + b * 16;
            let layer = m.map(u32::from).unwrap_or(0xffff_ffff);
            params[off..off + 4].copy_from_slice(&layer.to_le_bytes());
        }
        let tex_off = 16 + 16 + OVERLAY_BUCKET_COUNT * 16;
        params[tex_off..tex_off + 4].copy_from_slice(&tw.to_le_bytes());
        params[tex_off + 4..tex_off + 8].copy_from_slice(&th.to_le_bytes());
        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-params"),
            size: PARAMS_BYTES as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&params_buffer, 0, &params);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-overlay-bucket-array"),
            size: wgpu::Extent3d {
                width: tw,
                height: th,
                depth_or_array_layers: canvas.layers.len().max(1) as u32,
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
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let sampler = device.create_sampler(&terrain_sampler_descriptor(storm406_bits));

        let params_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-overlay-params-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let params_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-overlay-params-bg"),
            layout: &params_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: params_buffer.as_entire_binding(),
            }],
        });
        let layer_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-overlay-layer-bgl"),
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
        let layer_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-overlay-layer-bg"),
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
            label: Some("war3-overlay-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(SHADER_SRC)),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-overlay-pl"),
            bind_group_layouts: &[Some(&params_bgl), Some(&layer_bgl)],
            immediate_size: 0,
        });
        let overlay_attrs: Vec<wgpu::VertexAttribute> = vec![
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: 24,
                shader_location: 1,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-overlay-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: OVERLAY_VERTEX_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &overlay_attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // 引擎 alpha 色洗（R291：α表 DAT_6fa54518={0x40,0x80,0xc0,0xff}
                    // 消费＝SRC_ALPHA,ONE_MINUS_SRC_ALPHA〔E-0234 档 1/2=Alpha；
                    // FUN_6f12a6a0 施加参 mode=2〕；旧 blend:None=不透明＝R269 黑覆根因）。
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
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

        // 顶点 wire：grid xy @0（投影面）+z f32 @8+attr 12B @12（PTYP=2
        // 域承载，shader 不消费）+桶号 u32 @24（flat 路由）。
        // 桶号取 tile 四角共享（同 tile 顶点恒同桶——覆盖字节→单桶）。
        let mut vbytes =
            Vec::with_capacity(overlay.vertices.len() * OVERLAY_VERTEX_STRIDE as usize);
        let mut ibytes = Vec::new();
        let mut bucket_ranges = [(0u32, 0u32); OVERLAY_BUCKET_COUNT];
        let mut base = 0u32;
        for (b, indices) in overlay.bucket_indices.iter().enumerate() {
            let start = base;
            for &i in indices {
                ibytes.extend_from_slice(&i.to_le_bytes());
                base += 1;
            }
            bucket_ranges[b] = (start, base);
        }
        // 索引引用全局顶点号；桶号按顶点归属回填（每 tile 顶点恒同桶）。
        let mut vertex_bucket = vec![0u32; overlay.vertices.len()];
        for (b, indices) in overlay.bucket_indices.iter().enumerate() {
            for &i in indices {
                vertex_bucket[i as usize] = b as u32;
            }
        }
        for (v, b) in overlay.vertices.iter().zip(vertex_bucket) {
            vbytes.extend_from_slice(&v.pos[0].to_le_bytes());
            vbytes.extend_from_slice(&v.pos[1].to_le_bytes());
            vbytes.extend_from_slice(&v.pos[2].to_le_bytes());
            vbytes.extend_from_slice(&v.corner_attr);
            vbytes.extend_from_slice(&b.to_le_bytes());
        }
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-vb"),
            size: vbytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buffer, 0, &vbytes);
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-ib"),
            size: ibytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !ibytes.is_empty() {
            queue.write_buffer(&index_buffer, 0, &ibytes);
        }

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
            bucket_ranges,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    pub fn index_count(&self) -> u32 {
        self.bucket_ranges[OVERLAY_BUCKET_COUNT - 1].1
    }

    /// 全桶绘制（桶序 0..19=引擎逐桶序；空段跳过）。
    pub fn draw_all(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.params_bind, &[]);
        pass.set_bind_group(1, &self.layer_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for (start, end) in &self.bucket_ranges {
            if start == end {
                continue;
            }
            pass.draw_indexed(*start..*end, 0, 0..1);
        }
    }

    /// 离屏整帧验证（一格一像素；read back 去 256B 行填充；oracle 对拍
    /// 须传黑 clear）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        clear: wgpu::Color,
    ) -> Result<Vec<u8>, TerrainOverlayGpuError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(TerrainOverlayGpuError::FormatMismatch {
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
            label: Some("war3-overlay-offscreen"),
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
            label: Some("war3-overlay-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-overlay-pass"),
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
            self.draw_all(&mut pass);
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-readback"),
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
            .map_err(|_| TerrainOverlayGpuError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| TerrainOverlayGpuError::MapFailed)?;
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
