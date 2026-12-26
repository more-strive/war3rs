//! S1 offscreen 纹理 quad 光栅化（ADR-0002 §5 切片 S1 的无头验证路径）。
//!
//! 职责：把一张已上传的 wgpu 纹理以全屏 quad 直通采样到 offscreen 目标并
//! read back RGBA8 字节——**无头像素级验证的执行面**（ADR-0002 审定点②：
//! 自 S1 起逐位帧哈希；§3：WARP 软件适配器确定性）。
//!
//! - 顶点/UV 恒等映射（无翻转）：NDC (-1,+1)=目标左上 ↔ UV (0,0)=纹理数据
//!   首行。**原版精灵 quad 的 UV 方向语义未取证**（GL 行序=底行首 vs 数据
//!   图像序顶行首，FUN_6f0eb600 无行翻转记录），本路径不冒充原版精灵朝向，
//!   精灵层布局/朝向归 S2 取证面（e0135 契约未决清单）。
//! - 管线内建最近邻采样器（验证面确定性：read back 像素==纹素的逐位口径）；
//!   生产采样器按标志字节语义映射（[`super::texture::sampler_descriptor`]，
//!   E-0046 LUT），接线归 S2。
//! - 混合关闭：S1 无混合语义取证（GL_BLEND 开关状态归 S3 状态层面），
//!   alpha 直通输出。

use std::borrow::Cow;

use super::texture::{validate_mip_chain, UploadError};

/// quad 顶点（x, y NDC；u, v 纹理坐标）。顶点序：0 左上 / 1 右上 / 2 右下 / 3 左下。
pub const QUAD_VERTICES: [[f32; 4]; 4] = [
    [-1.0, 1.0, 0.0, 0.0], // 左上：NDC(-1,+1) ↔ UV(0,0)=数据首行
    [1.0, 1.0, 1.0, 0.0],
    [1.0, -1.0, 1.0, 1.0],
    [-1.0, -1.0, 0.0, 1.0],
];
/// 三角形索引（两三角覆盖 quad）。
pub const QUAD_INDICES: [u16; 6] = [0, 1, 2, 0, 2, 3];

/// 顶点缓冲字节（LE 打包；零依赖，不用 bytemuck）。
fn quad_vertex_bytes() -> Vec<u8> {
    let mut v = Vec::with_capacity(QUAD_VERTICES.len() * 16);
    for vert in &QUAD_VERTICES {
        for f in vert {
            v.extend_from_slice(&f.to_le_bytes());
        }
    }
    v
}

/// 索引缓冲字节（LE u16）。
fn quad_index_bytes() -> Vec<u8> {
    let mut v = Vec::with_capacity(QUAD_INDICES.len() * 2);
    for i in &QUAD_INDICES {
        v.extend_from_slice(&i.to_le_bytes());
    }
    v
}

/// 把 RGBA8 mip 链（`(level, 行主序字节)` 序列，每级行字节 = 4×该级宽，
/// 无行填充）上传为 `Rgba8Unorm` 纹理（mip 层数 = 链长；USAGE =
/// TEXTURE_BINDING | COPY_DST | COPY_SRC——COPY_SRC 为 E-0135 批次 b 逐级
/// read back 验收面增补，采样/上传语义零变化）。
///
/// 行填充对齐 256B（wgpu `TexelCopyBufferLayout::bytes_per_row` 对齐要求），
/// 数据侧逐行重排后写入。
///
/// 校验门（E-0135 批次 b 窗）：无效输入在创建任何 GPU 资源前受控 panic 并
/// 携带结构化诊断——原实现坏输入死于偶发 panic（短行切片越界 / wgpu 验证 /
/// 移位越界）或静默错帧（超长载荷截断 / 空链未写纹理 / 次级尺寸错只传前缀），
/// 复现登记见任务记录 RENDER-TXUP-W。结构化错误传播入口
/// [`upload_rgba8_mips_checked`]（四生产调用方迁移归各归属窗，登记未决②）。
pub fn upload_rgba8_mips(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    mips: &[(u32, Vec<u8>)],
) -> wgpu::Texture {
    upload_rgba8_mips_checked(device, queue, width, height, mips)
        .unwrap_or_else(|e| panic!("upload_rgba8_mips: 无效 mip 链输入 {width}x{height}: {e:?}"))
}

/// 校验+上传（结构化错误传播入口，E-0135 批次 b 窗）：契约见
/// [`super::texture::validate_mip_chain`]；校验不过不创建任何 GPU 资源。
/// 逐级写入路径与无校验版逐字节同形（256B 对齐/直传两分支保持）。
pub fn upload_rgba8_mips_checked(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
    mips: &[(u32, Vec<u8>)],
) -> Result<wgpu::Texture, UploadError> {
    validate_mip_chain(width, height, mips)?;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("war3-s1-upload"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips.len().max(1) as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let borrowed: Vec<(u32, &[u8])> = mips
        .iter()
        .map(|(level, data)| (*level, data.as_slice()))
        .collect();
    write_rgba8_mips(device, queue, &texture, width, height, &borrowed);
    Ok(texture)
}

/// 把借用的 RGBA8 mip 链写入已创建的 `Rgba8Unorm` 纹理（`mip_level_count`
/// 必须等于链长并由调用方校验）：逐级 `queue.write_texture`，行填充对齐 256B。
/// 单一上传循环：quad 与地形 geoset 多 mip 上传共用。
pub fn write_rgba8_mips(
    _device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
    mips: &[(u32, &[u8])],
) {
    for &(level, data) in mips {
        let w = (width >> level).max(1);
        let h = (height >> level).max(1);
        let row = (w * 4) as usize;
        let padded = row.next_multiple_of(256);
        // 行填充路径先物化重排缓冲，再统一取引用（借用期一致）。
        let padded_buf: Option<Vec<u8>> = if padded == row {
            None
        } else {
            // 逐行重排加 256B 对齐填充（零字节）。
            let mut buf = vec![0u8; padded * h as usize];
            for y in 0..h as usize {
                buf[y * padded..y * padded + row].copy_from_slice(&data[y * row..(y + 1) * row]);
            }
            Some(buf)
        };
        let bytes: &[u8] = padded_buf.as_deref().unwrap_or(data);
        let bpr = padded_buf.as_ref().map_or(row, |_| padded);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: level,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr as u32),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
}

const SHADER_SRC: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs(@location(0) pos: vec2f, @location(1) uv: vec2f) -> VsOut {
    var out: VsOut;
    out.pos = vec4f(pos, 0.0, 1.0);
    out.uv = uv;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    return textureSample(tex, samp, in.uv);
}
"#;

/// offscreen 光栅化失败原因。
#[derive(Debug)]
pub enum BlitError {
    /// 纹理缺 RENDER_ATTACHMENT/COPY_SRC 兼容用途（目标创建面）。
    TextureIncompatible,
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}

/// 纹理 quad 直通管线（无头验证路径）。
pub struct BlitPipeline {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
}

impl BlitPipeline {
    /// 创建管线与内建资源（最近邻采样器，验证口径见模块文档；顶点/索引
    /// 缓冲经 `queue` 一次性写入）。
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s1-blit"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER_SRC)),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-s1-blit-bgl"),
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
            label: Some("war3-s1-blit-pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s1-blit-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 16,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None, // 混合关闭（模块文档：S1 无混合语义取证）
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("war3-s1-blit-nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s1-blit-vb"),
            size: (QUAD_VERTICES.len() * 16) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s1-blit-ib"),
            size: (QUAD_INDICES.len() * 2) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buffer, 0, &quad_vertex_bytes());
        queue.write_buffer(&index_buffer, 0, &quad_index_bytes());
        Self {
            pipeline,
            bind_group_layout,
            sampler,
            vertex_buffer,
            index_buffer,
        }
    }

    /// 把 `texture`（取 `view` 全资源视图）以全屏 quad 直通采样到
    /// `width×height` offscreen 目标，read back RGBA8 行主序字节
    /// （顶行在前，= wgpu 纹理数据序）。
    pub fn render_to_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, BlitError> {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-s1-offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-s1-blit-bg"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-s1-offscreen-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-s1-offscreen-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.create_view(&wgpu::TextureViewDescriptor::default()),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, 0..1);
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s1-readback"),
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
            .map_err(|_| BlitError::MapFailed)?;
        let data = slice.get_mapped_range().map_err(|_| BlitError::MapFailed)?;
        // 去行填充：取每行前 bytes_per_row 字节。
        let mut out = Vec::with_capacity((bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
        }
        drop(data);
        readback.unmap();
        Ok(out)
    }

    /// 预乘混合变体构造（w48 窗口呈现架构承载）：色/α 双通道
    /// `(One, OneMinusSrcAlpha)`——UI 独立纹理（透明清屏内已按
    /// `(SrcAlpha, OneMinusSrcAlpha)` 混合 ⇒ 内容为 α 预乘形）经本式
    /// 合成=与直接画在底上代数等价（两层标准合成式）。
    pub fn with_blend(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let mut this = Self::new(device, queue, format);
        // 重建管线加混合态（BGL/采样器/顶点缓冲复用 new 的）。
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s1-blit"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER_SRC)),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-s1-blit-pl"),
            bind_group_layouts: &[Some(&this.bind_group_layout)],
            immediate_size: 0,
        });
        this.pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s1-blit-pipeline-premult"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 16,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2],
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
                            src_factor: wgpu::BlendFactor::One,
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
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        this
    }

    /// 在调用方已开的 render pass 上画全屏 blit quad（[`BlitPipeline`] 的
    /// 复用承载面——`menuflow` 在窗呈现「离屏合成+单 pass 上屏」架构的
    /// 上屏步；采样=直通最近邻=源纹素 1:1，与 [`BlitPipeline::render_to_
    /// rgba8`] 同管线同 quad，零语义分叉）。
    pub fn blit_into_pass(
        &self,
        device: &wgpu::Device,
        texture: &wgpu::Texture,
        pass: &mut wgpu::RenderPass<'_>,
    ) {
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-s1-blit-bg"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, 0..1);
    }
}
