//! PRE2 粒子·GPU 粒子通道（wgpu；与 Model3dRenderer 共享深度缓冲、同 pass 尾段绘制；
//! 2026-12-11 自 `particle2.rs` 外移，WGSL 着色器原始字符串整段随迁零改动）。

use super::*;

// ---------------------------------------------------------------------------
// GPU 粒子通道（wgpu；与 Model3dRenderer 共享深度缓冲、同 pass 尾段绘制）
// ---------------------------------------------------------------------------

const PARTICLE_SHADER: &str = r#"
struct ParticleUniforms {
    proj: mat4x4f,
    // (start, end, density, mode)
    fog: vec4f,
    // (r, g, b, fog_on)
    fog_color: vec4f,
    // (alpha_ref, 0, 0, 0)
    params: vec4f,
};

@group(0) @binding(0) var<uniform> u: ParticleUniforms;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) depth: f32,
};

@vertex
fn vs(@location(0) position: vec3f, @location(1) uv: vec2f, @location(2) color: vec4f) -> VsOut {
    var out: VsOut;
    let clip = u.proj * vec4f(position, 1.0);
    out.pos = clip;
    out.uv = uv;
    out.color = color;
    out.depth = clip.w;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let texel = textureSample(tex, samp, in.uv);
    var rgb = clamp(in.color.rgb * texel.rgb, vec3f(0.0), vec3f(1.0));
    let alpha = clamp(in.color.a * texel.a, 0.0, 1.0);
    if (u.fog_color.w > 0.5) {
        var f: f32;
        if (u.fog.w < 0.5) {
            f = (u.fog.y - in.depth) / (u.fog.y - u.fog.x);
        } else if (u.fog.w < 1.5) {
            f = exp(-u.fog.z * in.depth);
        } else {
            let d = u.fog.z * in.depth;
            f = exp(-d * d);
        }
        f = clamp(f, 0.0, 1.0);
        rgb = f * rgb + (1.0 - f) * u.fog_color.rgb;
    }
    if (alpha <= u.params.x) {
        discard;
    }
    return vec4f(rgb, alpha);
}
"#;

const PARTICLE_UNIFORM_BYTES: usize = 112;

pub(super) fn particle_uniform_bytes(
    proj: &Mat4,
    alpha_ref: f32,
    fog: Option<&SceneFog>,
    fog_on: bool,
) -> [u8; PARTICLE_UNIFORM_BYTES] {
    let mut out = [0u8; PARTICLE_UNIFORM_BYTES];
    let mut off = 0usize;
    let mut push = |f: f32| {
        out[off..off + 4].copy_from_slice(&f.to_le_bytes());
        off += 4;
    };
    for &m in proj {
        push(m);
    }
    if let Some(f) = fog {
        push(f.start);
        push(f.end);
        push(f.density);
        push(f.mode as f32);
        push(f.color[0]);
        push(f.color[1]);
        push(f.color[2]);
        push(if fog_on { 1.0 } else { 0.0 });
    } else {
        for _ in 0..8 {
            push(0.0);
        }
    }
    push(alpha_ref);
    push(0.0);
    push(0.0);
    push(0.0);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ParticlePipeKey {
    device_blend_mode: u32,
    depth_write: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ParticleUniformKey {
    device_blend_mode: u32,
    receives_fog: bool,
}

/// 挂载在 `Model3dRenderer` 上的 GPU 粒子渲染状态（E-0322 C4）。
pub struct Particle2Gpu {
    pub system: Particle2System,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Vec<(ParticlePipeKey, wgpu::RenderPipeline)>,
    uniform_keys: Vec<ParticleUniformKey>,
    uniform_buffers: Vec<wgpu::Buffer>,
    emitter_pipeline: Vec<usize>,
    emitter_binds: Vec<wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    vertex_cap: usize,
    index_buffer: wgpu::Buffer,
    index_cap: usize,
    batches: Vec<Particle2DrawBatch>,
    /// 上次步进时刻（毫秒，用于计算实时 `dt`）。
    last_time_ms: Option<i64>,
    /// 当前投影矩阵（`Model3dRenderer::set_camera` 同步）。
    proj: Mat4,
    fog: Option<SceneFog>,
    shading_on: bool,
}

impl Particle2Gpu {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        system: Particle2System,
        textures: &[TexturePayload],
        proj: Mat4,
        fog: Option<SceneFog>,
        shading_on: bool,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-particle2"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(PARTICLE_SHADER)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-particle2-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pll = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-particle2-pll"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });

        let gl_factor = |c: u32| match c {
            0x1 => wgpu::BlendFactor::One,
            0x302 => wgpu::BlendFactor::SrcAlpha,
            0x303 => wgpu::BlendFactor::OneMinusSrcAlpha,
            0x300 => wgpu::BlendFactor::Src,
            0x306 => wgpu::BlendFactor::Dst,
            _ => wgpu::BlendFactor::Zero,
        };

        let make_pipeline = |key: ParticlePipeKey| -> wgpu::RenderPipeline {
            let blend =
                blend_pair_e0234(key.device_blend_mode)
                    .ok()
                    .map(|(s, d)| wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: gl_factor(s),
                            dst_factor: gl_factor(d),
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: gl_factor(s),
                            dst_factor: gl_factor(d),
                            operation: wgpu::BlendOperation::Add,
                        },
                    });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-particle2-pipe"),
                layout: Some(&pll),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: PARTICLE_VERTEX_STRIDE,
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
                                format: wgpu::VertexFormat::Float32x4,
                                offset: 20,
                                shader_location: 2,
                            },
                        ],
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(key.depth_write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };

        // 上传粒子贴图（与 1×1 白兜底）。
        let upload_tex = |w: u32, h: u32, rgba: &[u8]| -> wgpu::TextureView {
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-particle2-tex"),
                size: wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &t,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w.max(1) * 4),
                    rows_per_image: Some(h.max(1)),
                },
                wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
            );
            t.create_view(&wgpu::TextureViewDescriptor::default())
        };
        let fallback_view = upload_tex(1, 1, &[255, 255, 255, 255]);
        let tex_views: Vec<wgpu::TextureView> = textures
            .iter()
            .map(|p| upload_tex(p.width, p.height, &p.rgba))
            .collect();

        // 4 档 wrap 采样器（同 E-0303 TEXS flags）。
        let samplers: [wgpu::Sampler; 4] = std::array::from_fn(|bits| {
            let mode = |b: usize| {
                if bits & b != 0 {
                    wgpu::AddressMode::Repeat
                } else {
                    wgpu::AddressMode::ClampToEdge
                }
            };
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("war3-particle2-sampler"),
                address_mode_u: mode(1),
                address_mode_v: mode(2),
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                ..Default::default()
            })
        });

        let mut pipe_map: HashMap<ParticlePipeKey, usize> = HashMap::new();
        let mut pipelines = Vec::new();
        let mut uniform_map: HashMap<ParticleUniformKey, usize> = HashMap::new();
        let mut uniform_keys = Vec::new();
        let mut uniform_buffers = Vec::new();
        let mut emitter_pipeline = Vec::with_capacity(system.emitters.len());
        let mut emitter_binds = Vec::with_capacity(system.emitters.len());

        for e in &system.emitters {
            let mode = e.desc.filter_mode.device_blend_mode();
            let pkey = ParticlePipeKey {
                device_blend_mode: mode,
                depth_write: e.desc.render_state_record() & 0x8 == 0,
            };
            let pidx = *pipe_map.entry(pkey).or_insert_with(|| {
                let idx = pipelines.len();
                pipelines.push((pkey, make_pipeline(pkey)));
                idx
            });
            emitter_pipeline.push(pidx);

            let ukey = ParticleUniformKey {
                device_blend_mode: mode,
                receives_fog: e.desc.receives_fog(),
            };
            let uidx = *uniform_map.entry(ukey).or_insert_with(|| {
                let idx = uniform_buffers.len();
                let buf = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("war3-particle2-uniform"),
                    size: PARTICLE_UNIFORM_BYTES as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let alpha_ref = ALPHA_REF_E0234[mode as usize] as f32 / 255.0;
                let data = particle_uniform_bytes(
                    &proj,
                    alpha_ref,
                    fog.as_ref(),
                    shading_on && fog.is_some() && ukey.receives_fog,
                );
                queue.write_buffer(&buf, 0, &data);
                uniform_keys.push(ukey);
                uniform_buffers.push(buf);
                idx
            });

            let view = e
                .desc
                .texture_slot
                .and_then(|s| tex_views.get(s))
                .unwrap_or(&fallback_view);
            let samp = &samplers[(e.desc.texture_wrap & 3) as usize];
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-particle2-bg"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform_buffers[uidx].as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(samp),
                    },
                ],
            });
            emitter_binds.push(bg);
        }

        let init_vcap = 256usize;
        let init_icap = 384usize;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-particle2-vb"),
            size: (init_vcap as u64) * PARTICLE_VERTEX_STRIDE,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-particle2-ib"),
            size: (init_icap as u64) * 4,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            system,
            device: device.clone(),
            queue: queue.clone(),
            pipelines,
            uniform_keys,
            uniform_buffers,
            emitter_pipeline,
            emitter_binds,
            vertex_buffer,
            vertex_cap: init_vcap,
            index_buffer,
            index_cap: init_icap,
            batches: Vec::new(),
            last_time_ms: None,
            proj,
            fog,
            shading_on,
        }
    }

    /// 同步投影矩阵与雾参数到全部档位 uniform。
    pub fn sync_uniforms(&mut self, proj: Mat4, fog: Option<SceneFog>, shading_on: bool) {
        self.proj = proj;
        self.fog = fog;
        self.shading_on = shading_on;
        for (i, ukey) in self.uniform_keys.iter().enumerate() {
            let alpha_ref = ALPHA_REF_E0234[ukey.device_blend_mode as usize] as f32 / 255.0;
            let data = particle_uniform_bytes(
                &self.proj,
                alpha_ref,
                self.fog.as_ref(),
                self.shading_on && self.fog.is_some() && ukey.receives_fog,
            );
            self.queue.write_buffer(&self.uniform_buffers[i], 0, &data);
        }
    }

    /// 按显式 `dt_secs` 步进全部发射器并上传视空间网格到 GPU 缓冲。
    pub fn step_and_upload(
        &mut self,
        dt_secs: f32,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        view_mat: &Mat4,
        lights: &[EngineLight],
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        self.system
            .step_all(dt_secs, t_abs_ms, seq_time, node_world_of);
        self.upload_frame(view_mat, lights);
    }

    /// 按帧钟自动计算 `dt` 并步进（首次调用 `dt=0`，后续按时间差步进，回绕或负差按 `dt=0` 守卫）。
    pub fn advance_to_ms(
        &mut self,
        now_ms: i64,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        view_mat: &Mat4,
        lights: &[EngineLight],
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        let dt_secs = match self.last_time_ms {
            Some(prev) if now_ms > prev => ((now_ms - prev) as f32) * 0.001,
            _ => 0.0,
        };
        self.last_time_ms = Some(now_ms);
        self.step_and_upload(dt_secs, t_abs_ms, seq_time, view_mat, lights, node_world_of);
    }

    /// 重置上次时间游标（预热结束或切换序列后对齐时刻）。
    pub fn reset_clock(&mut self, now_ms: i64) {
        self.last_time_ms = Some(now_ms);
    }

    /// 仅按当前存活粒子状态重建并上传本帧视空间网格（用于预热结束或相机变更后的重绘）。
    pub fn upload_frame(&mut self, view_mat: &Mat4, lights: &[EngineLight]) {
        let (verts, indices, batches) = self.system.build_frame(view_mat, lights, self.shading_on);
        if verts.len() > self.vertex_cap {
            self.vertex_cap = verts.len().next_power_of_two();
            self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-particle2-vb"),
                size: (self.vertex_cap as u64) * PARTICLE_VERTEX_STRIDE,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if indices.len() > self.index_cap {
            self.index_cap = indices.len().next_power_of_two();
            self.index_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-particle2-ib"),
                size: (self.index_cap as u64) * 4,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !verts.is_empty() {
            let mut vb_bytes = Vec::with_capacity(verts.len() * PARTICLE_VERTEX_STRIDE as usize);
            for v in &verts {
                for f in [
                    v.pos[0], v.pos[1], v.pos[2], v.uv[0], v.uv[1], v.color[0], v.color[1],
                    v.color[2], v.color[3],
                ] {
                    vb_bytes.extend_from_slice(&f.to_le_bytes());
                }
            }
            self.queue.write_buffer(&self.vertex_buffer, 0, &vb_bytes);
        }
        if !indices.is_empty() {
            let mut ib_bytes = Vec::with_capacity(indices.len() * 4);
            for &idx in &indices {
                ib_bytes.extend_from_slice(&idx.to_le_bytes());
            }
            self.queue.write_buffer(&self.index_buffer, 0, &ib_bytes);
        }
        self.batches = batches;
    }

    /// 在调用方已开启的 `RenderPass` 尾部绘制全部粒子批（共享模型深度缓冲）。
    ///
    /// 借用不绑 `RenderPass` 生命周期（wgpu 30 `set_pipeline`/`set_bind_group`
    /// 均不要求 pass 同寿）：世界场景逐实体宿主在同一 pass 内多对象发射。
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.batches.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for b in &self.batches {
            let p_idx = self.emitter_pipeline[b.emitter_index];
            pass.set_pipeline(&self.pipelines[p_idx].1);
            pass.set_bind_group(0, &self.emitter_binds[b.emitter_index], &[]);
            pass.draw_indexed(b.index_start..b.index_start + b.index_count, 0, 0..1);
        }
    }

    pub fn active_batch_count(&self) -> usize {
        self.batches.len()
    }
}
