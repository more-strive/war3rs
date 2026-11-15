//! 模型 3D 首点灯（E-0235 刀2·消费面：主菜单全屏背景层几何呈现）。
//!
//! **工程承载声明（未证处不实现——沿留登记）**：
//! - 静态绑定姿态：GEOS 顶点=绑定空间原值直绘（蒙皮站 FUN_6f0f1370 已证
//!   =骨矩阵 CPU 变换，动画/骨骼链消费=后续刀）。
//! - 相机=CAMS[0]（E-0189 契约=模型相机节点；fov/far 语义未逐域=f32 原值
//!   承载：fov=垂直视场弧度工程假设、far=尾字段 35000 当远裁剪承载）。
//! - PTYP=4→GL_TRIANGLE_STRIP（语料全档恒 4；E-0234 PrimKind 表同域）——
//!   CPU 展开条带为三角形，绕序未证=关剔除。
//! - 深度灰阶着色：**零外观声明**（geoset↔material 配对机制未证=不绑
//!   纹理；近亮远暗雾形 ramp）——材质配对/灯光/动画=③班。
//!
//! 证据：E-0235 事实③（GEOS 线格式）+提交站 FUN_6f0f1370（顶点/法线数组
//! 路径+GNDX 字节索引蒙皮实证）+E-0234 PrimKind 表。

use std::borrow::Cow;

use crate::model::Camera;
use crate::model::MdlxModel;
use crate::render::wgpu;

/// 展开后的三角网格（全 geoset 合批；条带→三角形 CPU 展开）。
pub struct ModelMesh {
    pub vertices: Vec<[f32; 3]>,
    /// 展开后的三角形索引（u32；每 geoset 基偏移折算）。
    pub indices: Vec<u32>,
}

impl ModelMesh {
    /// 从解析产物构建（PTYP==4 条带展开；其他型按三角列表承载=未证沿留
    /// 登记，语料无出现）。
    pub fn build(model: &MdlxModel) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for gs in &model.geosets {
            if gs.positions.is_empty() || gs.indices.is_empty() {
                continue;
            }
            let base = vertices.len() as u32;
            vertices.extend_from_slice(&gs.positions);
            let strip = gs.primitive_types.first().map(|&t| t == 4).unwrap_or(false);
            if strip {
                for i in 0..gs.indices.len().saturating_sub(2) {
                    indices.extend_from_slice(&[
                        base + u32::from(gs.indices[i]),
                        base + u32::from(gs.indices[i + 1]),
                        base + u32::from(gs.indices[i + 2]),
                    ]);
                }
            } else {
                for tri in gs.indices.chunks_exact(3) {
                    indices.extend_from_slice(&[
                        base + u32::from(tri[0]),
                        base + u32::from(tri[1]),
                        base + u32::from(tri[2]),
                    ]);
                }
            }
        }
        Self { vertices, indices }
    }
}

/// 列主序 4×4（wgpu uniform 布局）。
pub type Mat4 = [f32; 16];

pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[c * 4 + r] = a[r] * b[c * 4]
                + a[4 + r] * b[c * 4 + 1]
                + a[8 + r] * b[c * 4 + 2]
                + a[12 + r] * b[c * 4 + 3];
        }
    }
    out
}

/// 透视（OpenGL 裁剪空间约定；fov=垂直弧度）。
pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov / 2.0).tan();
    let nf = 1.0 / (near - far);
    [
        f / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        f,
        0.0,
        0.0,
        0.0,
        0.0,
        (far + near) * nf,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * nf,
        0.0,
    ]
}

/// lookAt（Z 轴向上=war3 模型空间）。
pub fn look_at_z_up(eye: [f32; 3], at: [f32; 3]) -> Mat4 {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let zax = norm(sub(eye, at));
    let xax = norm(cross([0.0, 0.0, 1.0], zax));
    let yax = cross(zax, xax);
    [
        xax[0],
        yax[0],
        zax[0],
        0.0,
        xax[1],
        yax[1],
        zax[1],
        0.0,
        xax[2],
        yax[2],
        zax[2],
        0.0,
        -(xax[0] * eye[0] + xax[1] * eye[1] + xax[2] * eye[2]),
        -(yax[0] * eye[0] + yax[1] * eye[1] + yax[2] * eye[2]),
        -(zax[0] * eye[0] + zax[1] * eye[1] + zax[2] * eye[2]),
        1.0,
    ]
}

/// 相机参数（CAMS[0] 消费形；fov/far 工程承载见模块头）。
pub struct SceneCamera {
    pub eye: [f32; 3],
    pub at: [f32; 3],
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

impl SceneCamera {
    pub fn from_first(cam: &Camera) -> Self {
        Self {
            eye: cam.position,
            at: cam.target,
            fov: if cam.fov > 0.0 { cam.fov } else { 0.54 },
            near: 1.0,
            far: if cam.unknown_f32 > 0.0 {
                cam.unknown_f32
            } else {
                35000.0
            },
        }
    }
}

const SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4f,
    tone_near: f32,
    tone_far: f32,
    _pad: vec2f,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) depth: f32,
};

@vertex
fn vs(@location(0) position: vec3f) -> VsOut {
    var out: VsOut;
    let clip = u.mvp * vec4f(position, 1.0);
    out.pos = clip;
    out.depth = clip.w;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    // 深度灰阶 ramp（零外观声明：近 0.88 远 0.06）。
    let t = clamp((in.depth - u.tone_near) / max(u.tone_far - u.tone_near, 1.0), 0.0, 1.0);
    let v = 0.88 - t * 0.82;
    return vec4f(v, v, v, 1.0);
}
"#;

/// 模型 3D 首点灯渲染器（几何深度着色；模块头工程承载声明）。
pub struct Model3dRenderer {
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

impl Model3dRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-model3d"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-model3d-bgl"),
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
        let pll = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-model3d-pll"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-model3d-pipeline"),
            layout: Some(&pll),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x3,
                        offset: 0,
                        shader_location: 0,
                    }],
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None, // 绕序未证=关剔除（模块头声明）
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let vertex_buffer = device.create_buffer_init(
            queue,
            "war3-model3d-vb",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &bytemesh(&mesh.vertices),
        );
        let index_buffer = device.create_buffer_init(
            queue,
            "war3-model3d-ib",
            wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            &mesh_indices(&mesh.indices),
        );
        let mvp = mat_mul(
            &perspective(camera.fov, 800.0 / 600.0, camera.near, camera.far),
            &look_at_z_up(camera.eye, camera.at),
        );
        let mut udata = Vec::new();
        for f in mvp {
            udata.extend_from_slice(&f.to_le_bytes());
        }
        // 结构体对齐：mat4x4f(64)+f32×2+pad(8)=80。
        udata.extend_from_slice(&camera.near.to_le_bytes());
        udata.extend_from_slice(&camera.far.to_le_bytes());
        udata.extend_from_slice(&[0u8; 8]);
        let uniforms = device.create_buffer_init(
            queue,
            "war3-model3d-ub",
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            &udata,
        );
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-model3d-bg"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        Self {
            pipeline,
            bgl,
            vertex_buffer,
            index_buffer,
            index_count: mesh.indices.len() as u32,
            uniforms,
            bind,
        }
    }

    /// 画进已给编码器（自开 pass；深度附着=调用方持有跨帧深度纹理视图）。
    pub fn render(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
    ) {
        let _ = device;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("war3-model3d-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
    }
}

fn bytemesh(v: &[[f32; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 12);
    for p in v {
        for c in p {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    out
}

fn mesh_indices(i: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(i.len() * 4);
    for n in i {
        out.extend_from_slice(&n.to_le_bytes());
    }
    out
}

// buffer 创建便捷（wgpu 30 无 init 工具面时手写双段）。
trait BufferInit {
    fn create_buffer_init(
        &self,
        queue: &wgpu::Queue,
        label: &str,
        usage: wgpu::BufferUsages,
        data: &[u8],
    ) -> wgpu::Buffer;
}

impl BufferInit for wgpu::Device {
    fn create_buffer_init(
        &self,
        queue: &wgpu::Queue,
        label: &str,
        usage: wgpu::BufferUsages,
        data: &[u8],
    ) -> wgpu::Buffer {
        let buf = self.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: data.len().max(1) as u64,
            usage,
            mapped_at_creation: false,
        });
        if !data.is_empty() {
            queue.write_buffer(&buf, 0, data);
        }
        buf
    }
}

// bgl 持有面（渲染器存活期布局引用）——字段保留供扩展。
impl Model3dRenderer {
    #[allow(dead_code)]
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.bgl
    }
}
