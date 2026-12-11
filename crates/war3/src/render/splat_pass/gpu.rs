//! 叠层 splat·GPU 栅格化输入与渲染 pass（`SplatGpuInputs`/`SplatGpuPass`/uniform 写入；
//! WGSL 着色器原始字符串整段随迁零改动；2026-12-11 自 `splat_pass.rs` 外移）。

use super::*;

// ── GPU 栅格化输入与渲染 pass ──

/// 叠层 GPU 栅格化 pass 的显式帧级输入（零缺省矩阵、零白贴图回退）。
pub struct SplatGpuInputs<'a> {
    /// 列主序 4×4 视图投影矩阵（世界坐标 → 裁剪空间；与 `WorldModels::view_proj` 同口径）。
    pub view_proj: Mat4,
    /// `TextureKey → &wgpu::Texture` 显式映射表（精确 `==` 匹配；缺失报结构化错误）。
    pub textures: &'a [(TextureKey, &'a wgpu::Texture)],
    /// 硬件 `GL_FOG` 参数（`[TerrainZFog]` / w3i / `SetTerrainFogEx`；`None`＝无雾或 `Gfx NoFog` 关雾）。
    pub fog: Option<SceneFog>,
    /// 场景灯表（仅 class 4 UberSplat `Lighting ON` 消费；按 `select_lights_e0304` 选 ≤8 盏）。
    pub lights: &'a [EngineLight],
    /// 选灯参考原点（用于 `select_lights_e0304` 点光权重排序）。
    pub light_origin: [f32; 3],
}

impl<'a> SplatGpuInputs<'a> {
    /// 按精确 `TextureKey` 查找对应 GPU 纹理。
    pub fn find_texture(&self, key: &TextureKey) -> Option<&'a wgpu::Texture> {
        self.textures
            .iter()
            .find_map(|(k, t)| (k == key).then_some(*t))
    }
}

/// 叠层 GPU pass 错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplatPassError {
    /// 槽引用的纹理键在 [`SplatGpuInputs::textures`] 中缺席（不白垫）。
    TextureMissing {
        layer: u8,
        slot: usize,
        texture: TextureKey,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SplatPipelineKey {
    depth_lequal: bool,
    cull_face: bool,
}

const SHADER_SRC: &str = r#"
struct GpuLight {
    pos_kind: vec4f,
    diffuse: vec4f,
    ambient_atten: vec4f,
};

struct DrawUniforms {
    view_proj: mat4x4f,
    fog: vec4f,
    fog_color_alpha: vec4f,
    flags: vec4f,
    lights: array<GpuLight, 8>,
};

@group(0) @binding(0) var<uniform> u: DrawUniforms;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) uv: vec2f,
    @location(2) depth: f32,
};

@vertex
fn vs(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    @location(3) uv: vec2f,
) -> VsOut {
    var out: VsOut;
    let clip = u.view_proj * vec4f(position, 1.0);
    out.pos = clip;
    out.depth = clip.w;
    out.uv = uv;
    // class 4 (Lighting ON) 经 GL_COLOR_MATERIAL(FRONT_AND_BACK, AMBIENT_AND_DIFFUSE) 受场景灯，
    // alpha 恒保持顶点色 alpha；其余 5 类直传顶点色。
    if (u.flags.x > 0.5) {
        var lrgb = vec3f(0.0, 0.0, 0.0);
        let count = u32(u.flags.z + 0.5);
        for (var i: u32 = 0u; i < 8u; i = i + 1u) {
            if (i >= count) {
                break;
            }
            let lt = u.lights[i];
            if (lt.diffuse.w < 0.5) {
                continue;
            }
            var to_light = vec3f(0.0, 0.0, 0.0);
            var att: f32 = 1.0;
            if (lt.pos_kind.w < 0.5) {
                let len = length(lt.pos_kind.xyz);
                if (len <= 0.0) {
                    continue;
                }
                to_light = -lt.pos_kind.xyz / len;
            } else {
                let d = lt.pos_kind.xyz - position;
                let len = length(d);
                if (len <= 0.0) {
                    continue;
                }
                to_light = d / len;
                att = 1.0 / (1.0 + len * len * lt.ambient_atten.w);
            }
            let ndl = max(dot(normal, to_light), 0.0);
            lrgb = lrgb + att * (lt.ambient_atten.xyz + ndl * lt.diffuse.xyz);
        }
        out.color = clamp(vec4f(lrgb * color.rgb, color.a), vec4f(0.0), vec4f(1.0));
    } else {
        out.color = color;
    }
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    // 纹理单元 0 GL_MODULATE (0x2100)
    let texel = textureSample(tex, samp, in.uv);
    var rgb = clamp(in.color.rgb * texel.rgb, vec3f(0.0), vec3f(1.0));
    let alpha = clamp(in.color.a * texel.a, 0.0, 1.0);
    // 硬件 GL_FOG（仅混 RGB，不改 alpha）
    if (u.flags.y > 0.5) {
        var f: f32 = 1.0;
        if (u.fog.w < 0.5) {
            let span = u.fog.y - u.fog.x;
            if (span != 0.0) {
                f = (u.fog.y - in.depth) / span;
            }
        } else if (u.fog.w < 1.5) {
            f = exp(-u.fog.z * in.depth);
        } else {
            let d = u.fog.z * in.depth;
            f = exp(-d * d);
        }
        f = clamp(f, 0.0, 1.0);
        rgb = clamp(f * rgb + (1.0 - f) * u.fog_color_alpha.rgb, vec3f(0.0), vec3f(1.0));
    }
    // GL_ALPHA_TEST GL_GEQUAL(0x3c808081) 等价
    if (alpha < u.fog_color_alpha.w) {
        discard;
    }
    return vec4f(rgb, alpha);
}
"#;

/// 0xa0 叠层 GPU 栅格化渲染器（由 [`crate::render::Frame3d`] 惰性持有并按帧格式管理）。
pub struct SplatGpuPass {
    format: wgpu::TextureFormat,
    shader: wgpu::ShaderModule,
    uniform_bgl: wgpu::BindGroupLayout,
    tex_bgl: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipelines: Vec<(SplatPipelineKey, wgpu::RenderPipeline)>,
    sampler_single: wgpu::Sampler,
    sampler_uber_mip: wgpu::Sampler,
    uniform_buf: wgpu::Buffer,
    uniform_cap: usize,
    uniform_bind: wgpu::BindGroup,
    vertex_buf: wgpu::Buffer,
    vertex_cap: u64,
    index_buf: wgpu::Buffer,
    index_cap: u64,
}

impl SplatGpuPass {
    /// 按目标颜色格式构造叠层 GPU 栅格化器。
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-splat-pass-shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER_SRC)),
        });
        let uniform_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-splat-uniform-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(DRAW_UNIFORM_BYTES as u64),
                },
                count: None,
            }],
        });
        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-splat-tex-bgl"),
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
            label: Some("war3-splat-pipeline-layout"),
            bind_group_layouts: &[Some(&uniform_bgl), Some(&tex_bgl)],
            immediate_size: 0,
        });
        let sampler_single = device.create_sampler(&splat_sampler_descriptor(0));
        let sampler_uber_mip = device.create_sampler(&splat_sampler_descriptor(CLASS_UBERSPLAT));
        let init_slots = 16usize;
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-splat-uniforms"),
            size: init_slots as u64 * DRAW_UNIFORM_STRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform_bind = make_uniform_bind(device, &uniform_bgl, &uniform_buf);
        let vertex_cap = 4096u64;
        let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-splat-vertices"),
            size: vertex_cap,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_cap = 2048u64;
        let index_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-splat-indices"),
            size: index_cap,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            format,
            shader,
            uniform_bgl,
            tex_bgl,
            pipeline_layout,
            pipelines: Vec::new(),
            sampler_single,
            sampler_uber_mip,
            uniform_buf,
            uniform_cap: init_slots,
            uniform_bind,
            vertex_buf,
            vertex_cap,
            index_buf,
            index_cap,
        }
    }

    /// 目标颜色格式变化时清空管线缓存并切换格式。
    pub fn ensure_format(&mut self, format: wgpu::TextureFormat) {
        if self.format != format {
            self.pipelines.clear();
            self.format = format;
        }
    }

    fn ensure_pipeline(&mut self, device: &wgpu::Device, key: SplatPipelineKey) -> usize {
        if let Some(i) = self.pipelines.iter().position(|(k, _)| *k == key) {
            return i;
        }
        let attrs = [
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
                format: wgpu::VertexFormat::Unorm8x4,
                offset: 24,
                shader_location: 2,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 28,
                shader_location: 3,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-splat-pipeline"),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &self.shader,
                entry_point: Some("vs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: SPLAT_VERTEX_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                strip_index_format: Some(wgpu::IndexFormat::Uint16),
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: if key.cull_face {
                    Some(wgpu::Face::Back)
                } else {
                    None
                },
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(false), // 全六类 DepthMask OFF
                depth_compare: Some(if key.depth_lequal {
                    wgpu::CompareFunction::LessEqual
                } else {
                    wgpu::CompareFunction::Always
                }),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &self.shader,
                entry_point: Some("fs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.format,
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
            multiview_mask: None,
            cache: None,
        });
        let idx = self.pipelines.len();
        self.pipelines.push((key, pipeline));
        idx
    }

    /// 将整帧叠层提交按发射序栅格化至 `color_view`（`LoadOp::Load` 颜色、全类 `DepthMask OFF`）。
    /// 返回实际发射的 GPU draw 数量。
    #[allow(clippy::too_many_arguments)]
    pub fn encode(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        color_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        load_depth: bool,
        draws: &[SplatDraw<'_>],
        gpu: &SplatGpuInputs<'_>,
    ) -> Result<usize, SplatPassError> {
        if draws.is_empty() {
            return Ok(0);
        }
        // 前置解析全部纹理（编码前拒、零部分编码）
        let mut resolved_tex: Vec<&wgpu::Texture> = Vec::with_capacity(draws.len());
        for d in draws {
            let tex =
                gpu.find_texture(d.texture)
                    .ok_or_else(|| SplatPassError::TextureMissing {
                        layer: d.layer,
                        slot: d.slot,
                        texture: d.texture.clone(),
                    })?;
            resolved_tex.push(tex);
        }
        // 选灯 ≤8 盏（仅 class 4 Lighting ON 使用，全帧同源）
        let selected_lights = select_lights_e0304(gpu.lights, gpu.light_origin, LIGHT_CAP_E0304);

        // 打包顶点、4B 对齐索引、以及每 draw 512B 对齐 uniform
        let mut v_bytes = Vec::<u8>::new();
        let mut i_bytes = Vec::<u8>::new();
        let mut u_bytes = vec![0u8; draws.len() * DRAW_UNIFORM_STRIDE as usize];
        let mut draw_plans =
            Vec::<(usize, u64, u64, u64, u64, u32, u32, wgpu::BindGroup)>::with_capacity(
                draws.len(),
            );

        for (k, (d, tex)) in draws.iter().zip(resolved_tex.iter()).enumerate() {
            let pipe_idx = self.ensure_pipeline(
                device,
                SplatPipelineKey {
                    depth_lequal: d.device.depth_lequal,
                    cull_face: d.device.cull_face,
                },
            );
            let v_off = v_bytes.len() as u64;
            let pv = pack_splat_vertices(d);
            let v_len = pv.len() as u64;
            v_bytes.extend_from_slice(&pv);

            // wgpu set_index_buffer 要求偏移 4B 对齐
            while i_bytes.len() % 4 != 0 {
                i_bytes.push(0);
            }
            let i_off = i_bytes.len() as u64;
            for &idx in d.indices {
                i_bytes.extend_from_slice(&idx.to_le_bytes());
            }
            let i_len = (d.indices.len() * 2) as u64;
            while i_bytes.len() % 4 != 0 {
                i_bytes.push(0);
            }

            let u_off = k * DRAW_UNIFORM_STRIDE as usize;
            write_draw_uniform(
                &mut u_bytes[u_off..u_off + DRAW_UNIFORM_BYTES],
                &gpu.view_proj,
                d.device.lighting,
                d.device.fog && gpu.fog.is_some(),
                gpu.fog.as_ref(),
                &selected_lights,
            );

            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let sampler = if d.class == CLASS_UBERSPLAT {
                &self.sampler_uber_mip
            } else {
                &self.sampler_single
            };
            let tex_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-splat-tex-bg"),
                layout: &self.tex_bgl,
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
            });
            draw_plans.push((
                pipe_idx,
                v_off,
                v_len,
                i_off,
                i_len,
                d.indices.len() as u32,
                u_off as u32,
                tex_bind,
            ));
        }

        // 扩容并上传三块缓冲
        if draws.len() > self.uniform_cap {
            self.uniform_cap = draws.len().next_power_of_two();
            self.uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-splat-uniforms"),
                size: self.uniform_cap as u64 * DRAW_UNIFORM_STRIDE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.uniform_bind = make_uniform_bind(device, &self.uniform_bgl, &self.uniform_buf);
        }
        queue.write_buffer(&self.uniform_buf, 0, &u_bytes);

        if v_bytes.len() as u64 > self.vertex_cap {
            self.vertex_cap = (v_bytes.len() as u64).next_power_of_two();
            self.vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-splat-vertices"),
                size: self.vertex_cap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        queue.write_buffer(&self.vertex_buf, 0, &v_bytes);

        if i_bytes.len() as u64 > self.index_cap {
            self.index_cap = (i_bytes.len() as u64).next_power_of_two();
            self.index_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-splat-indices"),
                size: self.index_cap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        queue.write_buffer(&self.index_buf, 0, &i_bytes);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("war3-frame3d-splat-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: if load_depth {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(1.0)
                    },
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        for &(pipe_idx, v_off, v_len, i_off, i_len, idx_count, u_off, ref tex_bind) in &draw_plans {
            pass.set_pipeline(&self.pipelines[pipe_idx].1);
            pass.set_bind_group(0, &self.uniform_bind, &[u_off]);
            pass.set_bind_group(1, tex_bind, &[]);
            pass.set_vertex_buffer(0, self.vertex_buf.slice(v_off..v_off + v_len));
            pass.set_index_buffer(
                self.index_buf.slice(i_off..i_off + i_len),
                wgpu::IndexFormat::Uint16,
            );
            pass.draw_indexed(0..idx_count, 0, 0..1);
        }
        Ok(draw_plans.len())
    }
}

fn make_uniform_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("war3-splat-uniform-bg"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size: wgpu::BufferSize::new(DRAW_UNIFORM_BYTES as u64),
            }),
        }],
    })
}

fn write_f32s(dst: &mut [u8], offset: usize, vals: &[f32]) {
    for (i, &v) in vals.iter().enumerate() {
        let p = offset + i * 4;
        dst[p..p + 4].copy_from_slice(&v.to_le_bytes());
    }
}

fn write_draw_uniform(
    dst: &mut [u8],
    view_proj: &Mat4,
    lighting_on: bool,
    fog_on: bool,
    fog: Option<&SceneFog>,
    lights: &[EngineLight],
) {
    debug_assert_eq!(dst.len(), DRAW_UNIFORM_BYTES);
    dst.fill(0);
    write_f32s(dst, 0, view_proj);
    let (fog_vec, fog_rgb) = match fog {
        Some(f) => ([f.start, f.end, f.density, f.mode as f32], f.color),
        None => ([0.0; 4], [0.0; 3]),
    };
    write_f32s(dst, 64, &fog_vec);
    write_f32s(
        dst,
        80,
        &[fog_rgb[0], fog_rgb[1], fog_rgb[2], SPLAT_ALPHA_REF],
    );
    let n_lights = lights.len().min(LIGHT_CAP_E0304);
    write_f32s(
        dst,
        96,
        &[
            if lighting_on { 1.0 } else { 0.0 },
            if fog_on { 1.0 } else { 0.0 },
            n_lights as f32,
            0.0,
        ],
    );
    for (i, lt) in lights.iter().take(n_lights).enumerate() {
        let base = 112 + i * 48;
        let kind_f = match lt.kind {
            LightKind::Directional => 0.0,
            LightKind::Point => 1.0,
        };
        write_f32s(dst, base, &[lt.pos[0], lt.pos[1], lt.pos[2], kind_f]);
        write_f32s(
            dst,
            base + 16,
            &[
                lt.diffuse[0] * lt.diffuse_scale,
                lt.diffuse[1] * lt.diffuse_scale,
                lt.diffuse[2] * lt.diffuse_scale,
                if lt.enabled { 1.0 } else { 0.0 },
            ],
        );
        write_f32s(
            dst,
            base + 32,
            &[
                lt.ambient[0] * lt.ambient_scale,
                lt.ambient[1] * lt.ambient_scale,
                lt.ambient[2] * lt.ambient_scale,
                ATTEN_QUADRATIC_E0304,
            ],
        );
    }
}
