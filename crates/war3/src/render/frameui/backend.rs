//! GPU 呈现后端：WGSL 着色器+几何装配+纹理分批（TextureRun/MAX_QUADS_PER_BATCH）+FramePipeline（E-0216 呈现环）。
use super::*;

// ─────────────────────────
// 多 quad 批管线（S1 BlitPipeline 同族；WARP 离屏验证 + 在窗内容钩子共用）
// ─────────────────────────

const SHADER_SRC: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
};

@vertex
fn vs(@location(0) pos: vec2f, @location(1) uv: vec2f, @location(2) color: vec4f) -> VsOut {
    var out: VsOut;
    out.pos = vec4f(pos, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    return textureSample(tex, samp, in.uv) * in.color;
}
"#;

/// DrawList → 顶点/索引载荷（CPU 预换算 NDC；像素空间顶行在上）——
/// [`FramePipeline::render_list_to_rgba8`]（离屏+read back 面）与直接绘制
/// 路径（[`crate::render::gpu_ui`]）共用的几何装配面。顶点布局=pos+UV+
/// 顶点色（8 float/顶点），4 顶点+6 索引/quad；索引 u16 ⇒ 单批上限
/// 16384 quad（[`MAX_QUADS_PER_BATCH`] 承载，超限列表由调用方分段绘制）。
pub fn assemble_quad_geometry(list: &DrawList, vp_w: f32, vp_h: f32) -> (Vec<f32>, Vec<u16>) {
    let mut verts: Vec<f32> = Vec::with_capacity(list.quads.len() * 32);
    let mut indices: Vec<u16> = Vec::with_capacity(list.quads.len() * 6);
    assemble_quad_geometry_into(list, vp_w, vp_h, &mut verts, &mut indices);
    (verts, indices)
}

/// [`assemble_quad_geometry`] 的复用承载面（资源生命周期刀B，纯工程零
/// 语义改动）：清空并复用调用方缓冲容量（帧循环稳态零堆分配——直绘路径
/// [`crate::render::gpu_ui::GpuUiRenderer`] 的持久 scratch 消费面）。逐
/// quad 算术与返回值版**单点同源**（返回值版即本函数包装），输出逐字节
/// 相等由测试承载。
pub fn assemble_quad_geometry_into(
    list: &DrawList,
    vp_w: f32,
    vp_h: f32,
    verts: &mut Vec<f32>,
    indices: &mut Vec<u16>,
) {
    verts.clear();
    indices.clear();
    verts.reserve(list.quads.len() * 32);
    indices.reserve(list.quads.len() * 6);
    for quad in &list.quads {
        debug_assert!(
            verts.len() / 8 <= u16::MAX as usize - 4,
            "u16 索引域：单批 >16384 quad 须由 texture_runs 分段"
        );
        let base = (verts.len() / 8) as u16;
        let [x0, y0, x1, y1] = quad.dst;
        let corners = [
            (x0, y0, quad.uv[0], quad.uv[1]),
            (x1, y0, quad.uv[2], quad.uv[1]),
            (x1, y1, quad.uv[2], quad.uv[3]),
            (x0, y1, quad.uv[0], quad.uv[3]),
        ];
        for (px, py, u, v) in corners {
            verts.push((px / vp_w) * 2.0 - 1.0); // NDC x
            verts.push(1.0 - (py / vp_h) * 2.0); // NDC y（顶行在上 → 翻转）
            verts.push(u);
            verts.push(v);
            verts.extend_from_slice(&quad.color);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 连续同纹理绘制段（直接绘制路径的批量面）。**painter 序保持**：段按
/// DrawList 序扫描产出，段内/段间顺序均不变——同纹理连续 quad 合并为一次
/// draw call，与逐 quad 绘制在无混合（S1 先例）/无深度（FramePipeline 面）
/// 下逐位等价；纹理交替处不合并（bind group 换绑即分段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureRun {
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// 段首 quad 下标。
    pub start: u32,
    /// 段内 quad 数。
    pub count: u32,
}

/// u16 索引域单批 quad 上限（4 顶点/quad ⇒ 65536/4）。
pub const MAX_QUADS_PER_BATCH: usize = 16384;

/// 扫描 DrawList 产出连续同纹理绘制段（`max_quads_per_batch` 上限切段，
/// 防御取 `max(1)`）。纯函数。
pub fn texture_runs(list: &DrawList, max_quads_per_batch: usize) -> Vec<TextureRun> {
    let mut runs = Vec::new();
    texture_runs_into(list, max_quads_per_batch, &mut runs);
    runs
}

/// [`texture_runs`] 的复用承载面（资源生命周期刀C：直绘路径持久 scratch
/// 消费，clear+容量复用；扫描算术与返回值版单点同源）。
pub fn texture_runs_into(list: &DrawList, max_quads_per_batch: usize, out: &mut Vec<TextureRun>) {
    let max = (max_quads_per_batch.max(1)) as u32;
    out.clear();
    out.reserve(list.quads.len().min(16));
    for (i, quad) in list.quads.iter().enumerate() {
        let i = i as u32;
        match out.last_mut() {
            Some(run)
                if run.texture == quad.texture && run.count < max && run.start + run.count == i =>
            {
                run.count += 1;
            }
            _ => out.push(TextureRun {
                texture: quad.texture,
                start: i,
                count: 1,
            }),
        }
    }
}

/// runs 实际引用的纹理下标去重序（首见序；资源生命周期刀C 的惰性建组面
/// ——纹理表含未被本帧引用的项〔atlas 页集等〕时只为引用项建 bind
/// group）。纯函数。
pub fn run_texture_indices(runs: &[TextureRun]) -> Vec<u32> {
    let mut indices = Vec::new();
    run_texture_indices_into(runs, &mut indices);
    indices
}

/// [`run_texture_indices`] 的复用承载面（刀C：直绘路径持久 scratch 消费，
/// clear+容量复用；去重序与返回值版单点同源）。
pub fn run_texture_indices_into(runs: &[TextureRun], out: &mut Vec<u32>) {
    out.clear();
    for run in runs {
        if !out.contains(&run.texture) {
            out.push(run.texture);
        }
    }
}

/// quad 纹理下标越界预检（绘制前统一暴露，与逐 quad 路径同错误面：取
/// painter 序首个越界 quad 的下标）。刀C：稠密/惰性两建组入口单源。
pub(crate) fn check_texture_bounds(
    list: &DrawList,
    textures: &[wgpu::Texture],
) -> Result<(), FrameRenderError> {
    if let Some(quad) = list
        .quads
        .iter()
        .find(|q| q.texture as usize >= textures.len())
    {
        return Err(FrameRenderError::TextureMissing {
            index: quad.texture,
        });
    }
    Ok(())
}

/// DrawList 光栅化失败原因。
#[derive(Debug)]
pub enum FrameRenderError {
    /// quad 纹理下标越界（DrawList 与纹理表不一致）。
    TextureMissing { index: u32 },
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}

/// 帧树多 quad 批管线：顶点（NDC pos + UV + 顶点色，CPU 预换算）逐 quad
/// 四角 + 六索引；**寻址按纹理生产端 flags 分流**（E-0223⑤：平铺位 0xC→
/// 双轴 REPEAT、缺省双轴 CLAMP_TO_EDGE——wgpu 承载与原版扩展活路径同形）；
/// 过滤承载最近邻（S1 验证口径同款，WARP 逐位确定性先例；LINEAR 生产位
/// 已在 [`crate::render::texture::sampler_semantics`] 语义层承载，管线面
/// 切换归后续像素锚重制刀）；混合关闭（S1 先例：UI quad 混合语义未取证）。
/// 绘制序＝DrawList 序（painter；无深度缓冲）。
pub struct FramePipeline {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    sampler_repeat: wgpu::Sampler,
}

impl FramePipeline {
    pub fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER_SRC)),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-s2-frameui-bgl"),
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
            label: Some("war3-s2-frameui-pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 32,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 8,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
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
                    blend: None, // 混合关闭（S1 先例：无混合语义取证）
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
            label: Some("war3-s2-frameui-nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        // E-0223⑤ 平铺位 0xC → 双轴 REPEAT（缺省 CLAMP_TO_EDGE 上面同形）。
        let sampler_repeat = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("war3-s2-frameui-nearest-repeat"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        Self {
            pipeline,
            bind_group_layout,
            sampler,
            sampler_repeat,
        }
    }

    /// 单纹理 bind group（寻址按纹理生产端 flags 分流：平铺位→REPEAT——
    /// E-0223⑤；flags 表缺席〔外部手构列表〕＝缺省 0x11=CLAMP_TO_EDGE）。
    /// 全部建组面的单源构造体（刀C：稠密/惰性两入口共用；刀D：直绘跨帧
    /// 缓存路径〔`crate::render::gpu_ui`〕经 pub(crate) 消费）。
    pub(crate) fn bind_group_for_texture(
        &self,
        device: &wgpu::Device,
        tex: &wgpu::Texture,
        flags: u8,
    ) -> wgpu::BindGroup {
        let sampler = if flags & UI_TEXTURE_FLAGS_TILE_BITS != 0 {
            &self.sampler_repeat
        } else {
            &self.sampler
        };
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-s2-frameui-bg"),
            layout: &self.bind_group_layout,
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
        })
    }

    /// 每纹理 bind group（全表稠密面）。[`FramePipeline::render_list_to_rgba8`]
    /// 的共用面；纹理下标越界返回 [`FrameRenderError::TextureMissing`]。
    /// 在窗直绘路径走 [`FramePipeline::bind_groups_for_indices`]（runs 引用
    /// 面惰性建组，刀C）。
    pub fn bind_groups_for(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        check_texture_bounds(list, textures)?;
        let mut bind_groups = Vec::with_capacity(textures.len());
        for (i, tex) in textures.iter().enumerate() {
            let flags = list
                .texture_flags
                .get(i)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 指定下标集的 bind group（runs 引用面惰性建组，资源生命周期刀C）：
    /// `indices` 与返回序一一对应——直绘路径只为
    /// [`run_texture_indices`] 实际引用的纹理建组，未引用表项（atlas 页集
    /// 等）零对象创建。像素契约：未引用纹理的 bind group 属「创建未绑定」
    /// 对象，不创建不改变输出帧（测试承载）。采样器分流/flags 语义与
    /// [`FramePipeline::bind_groups_for`] 单源（[`FramePipeline::
    /// bind_group_for_texture`]）。
    pub fn bind_groups_for_indices(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
        indices: &[u32],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        let mut bind_groups = Vec::with_capacity(indices.len());
        for &i in indices {
            let tex = textures
                .get(i as usize)
                .ok_or(FrameRenderError::TextureMissing { index: i })?;
            let flags = list
                .texture_flags
                .get(i as usize)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 在**已开的 render pass** 上按预计算纹理段直绘（直接绘制路径核心，
    /// [`crate::render::gpu_ui`] 消费）：绑定管线+调用方持有的顶点/索引
    /// buffer，逐段换绑+`draw_indexed`。`bind_groups`＝按下标稀疏表
    /// （`textures.len()` 槽位，`None`=未建组——本帧未引用；run 引用到
    /// `None` 槽＝纹理下标越界，返回 [`FrameRenderError::TextureMissing`]）；
    /// `runs` 由调用方经 [`texture_runs_into`] 预计算（painter 序保持）；
    /// `index_count`＝已写入索引数（0=仅绑定不绘制）。
    pub fn draw_runs_into_pass(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        runs: &[TextureRun],
        bind_groups: &[Option<wgpu::BindGroup>],
        vertex_buffer: &wgpu::Buffer,
        index_buffer: &wgpu::Buffer,
        index_count: u32,
    ) -> Result<(), FrameRenderError> {
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        if index_count == 0 {
            return Ok(());
        }
        for run in runs {
            let bg = bind_groups
                .get(run.texture as usize)
                .and_then(|slot| slot.as_ref())
                .ok_or(FrameRenderError::TextureMissing { index: run.texture })?;
            pass.set_bind_group(0, bg, &[]);
            let first = run.start * 6;
            let end = first + run.count * 6;
            pass.draw_indexed(first..end.min(index_count), 0, 0..1);
        }
        Ok(())
    }

    /// 把 `list` 光栅化到 `width×height` offscreen 目标并 read back RGBA8
    /// 行主序字节（顶行在前）。`textures` 与 [`DrawList::textures`] 下标对应
    /// （经 [`upload_rgba8_mips`] 上传）。清屏色透明 (0,0,0,0)。
    ///
    /// 这是**离屏+read back 验证面**（WARP 逐位口径，ADR-0002 审定点②）；
    /// 在窗/任意目标直绘（无 read back）走 [`crate::render::gpu_ui`]。
    pub fn render_list_to_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DrawList,
        textures: &[wgpu::Texture],
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, FrameRenderError> {
        // 顶点/索引（CPU 预换算 NDC；像素空间顶行在上）。
        let (verts, indices) = assemble_quad_geometry(list, width as f32, height as f32);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-vb"),
            size: verts.len().max(1) as u64 * 4,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-ib"),
            size: indices.len().max(1) as u64 * 2,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !verts.is_empty() {
            let mut bytes = Vec::with_capacity(verts.len() * 4);
            for f in &verts {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            queue.write_buffer(&vertex_buffer, 0, &bytes);
        }
        if !indices.is_empty() {
            let mut bytes = Vec::with_capacity(indices.len() * 2);
            for i in &indices {
                bytes.extend_from_slice(&i.to_le_bytes());
            }
            queue.write_buffer(&index_buffer, 0, &bytes);
        }
        // 每纹理 bind group（寻址按生产端 flags 分流——共用面，见
        // bind_groups_for）。
        let bind_groups = self.bind_groups_for(device, list, textures)?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-s2-frameui-offscreen"),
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
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-s2-frameui-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-s2-frameui-pass"),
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
            pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for (i, quad) in list.quads.iter().enumerate() {
                let bg = bind_groups.get(quad.texture as usize).ok_or(
                    FrameRenderError::TextureMissing {
                        index: quad.texture,
                    },
                )?;
                pass.set_bind_group(0, bg, &[]);
                pass.draw_indexed((i * 6) as u32..(i * 6 + 6) as u32, 0, 0..1);
            }
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-readback"),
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
            .map_err(|_| FrameRenderError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| FrameRenderError::MapFailed)?;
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
