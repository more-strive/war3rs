//! w3e → 地形绘制输入·GPU 执行面（E-0212 刀15 消费；wgpu 绘制输入+离屏
//! 字节级验证）。
//!
//! 证据链（全部既有 E-ID，零新取证）：
//! - **E-0212 刀15 定谳**（`docs/evidence/e0212.md` 增补段）：v≥11 tile=7B
//!   逐字段引擎处置（ground14=rec[0]/rec3 位重构/level nibble/byte9/byte10）
//!   ——本层把 [`super::terrain_mesh`] 的结构化绘制输入升为 wgpu 顶点 wire
//!   format（字段原样承载，**无 UV/无颜色/无纹理槽**——链路未证不占位）。
//! - **E-0212 事实A9 × E-0231 事实A**：世界初始化站 `.w3e` 走查
//!   （FUN_6f76e960→FUN_6f72f180）——地形数据消费时点；本层为其绘制输入
//!   执行面（**离屏验证**），非对局呈现接线。
//! - **E-0135 / ADR-0002 §3+审定点②**：无头验证走 WARP 软件适配器
//!   （`DeviceType::Cpu`）确定性面；字节级稳定性＝双 run 逐位相等 + CPU
//!   oracle 全帧对拍——诊断编码器内建共享（GPU 帧==CPU 编码帧 ⇔ 传输面
//!   〔打包/顶点拉取/光栅覆盖/read back〕全链无漂移）。
//!
//! 工程绑定（原版未证处，不冒充原版行为；与 mesh 层绑定同源）：
//! 1. **顶点 wire format**：`TerrainVertex`→16B LE/顶点（f32×2 格点坐标 +
//!    u16×2 + u8×3 已证属性 + 1B 填充——wgpu 顶点 stride 须 4 对齐；填充
//!    字节恒 0 不承载语义）。布局声明与字节打包由测试锁死同源。
//! 2. **NDC 归一化**：格点坐标→NDC `x/w×2−1, 1−y/h×2`（顶行在上，与 UI
//!    quad 面 NDC 约定同形）；**相机/世界比例未取证**——不投影不缩放不
//!    翻轴（mesh 层工程绑定 3 的 GPU 侧延续）。
//! 3. **诊断编码（验证面，非地形视觉）**：离屏验证目标＝每格 2 像素宽
//!    （`diagnostic_target_size`=2w×h）；左半像素 RGBA=(ground14 低 8 位,
//!    ground14 高 6 位, rec3_flags, level_nibble)、右半=(byte9, byte10, 0,
//!    0xFF)——全部已证字段过 GPU 传输的机械编码（S1 合成向量惯例，
//!    render_direct_e0216 program_texture 同源纪律），**不是原版地形外观**。
//! 4. 无剔除（绕序未证）、无深度（Z/高度未证——顶点无 Z，byte9/byte10
//!    渲染语义未取证不作高度）、无混合（与 UI 直绘面同款工程选型）。
//!
//! 证据边界（Pending 登记＝任务记录 `.zcode/plans/plan-terrain-render-
//! 20261114.md` 未决段，不添加默认视觉行为）：纹理链路（ground 下标→纹理
//! 文件→UV）、层级组织（cliff/water 分层）、裁剪、相机投影、法线/光照
//! （依赖高度域，全未取证）。本层不宣称 3D 对局渲染——交付边界＝
//! **证据约束的 wgpu 绘制输入 + 离屏字节级验证面**。
//!
//! 失败面（全部可测试，提交前显式拒绝）：空格网/空顶点/空索引
//! （`EmptyTerrain`）、索引越界（GPU 越界＝设备验证错误/未定义，CPU 侧
//! 先拒）、绘制范围越界、离屏格式失配（验证面＝Rgba8Unorm）。

use crate::render::terrain_mesh::{TerrainMesh, TerrainVertex};

/// 顶点 wire format stride（字节；工程绑定 1：15B 字段 + 1B 填充＝16，
/// 4 对齐）。
pub const TERRAIN_GPU_VERTEX_STRIDE: usize = 16;

/// 顶点属性表（偏移由 wgpu 按格式尺寸累计：0/8/10/12/13/14——与
/// [`pack_terrain_vertices_into`] 打包偏移同源，测试锁死）。
const VERTEX_ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x2, // (x, y) 格点坐标
    1 => Uint16,    // ground14
    2 => Uint16,    // rec3_flags
    3 => Uint8,     // level_nibble
    4 => Uint8,     // byte9
    5 => Uint8      // byte10
];

/// 顶点 wire format 布局声明（stride=16/顶点步进；与打包函数同源）。
pub fn terrain_gpu_vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: TERRAIN_GPU_VERTEX_STRIDE as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &VERTEX_ATTRS,
    }
}

/// 顶点字节打包（LE，16B/顶点；`out` 清空后复用容量——gpu_ui fill_*_le
/// 同款承载面）。
pub fn pack_terrain_vertices_into(verts: &[TerrainVertex], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(verts.len() * TERRAIN_GPU_VERTEX_STRIDE);
    for v in verts {
        out.extend_from_slice(&v.x.to_le_bytes());
        out.extend_from_slice(&v.y.to_le_bytes());
        out.extend_from_slice(&v.ground14.to_le_bytes());
        out.extend_from_slice(&v.rec3_flags.to_le_bytes());
        out.push(v.level_nibble);
        out.push(v.byte9);
        out.push(v.byte10);
        out.push(0); // 填充（工程绑定 1）：恒 0，不承载语义。
    }
}

/// 顶点字节打包（返回值版；与 `_into` 版单点同源）。
pub fn pack_terrain_vertices(verts: &[TerrainVertex]) -> Vec<u8> {
    let mut out = Vec::new();
    pack_terrain_vertices_into(verts, &mut out);
    out
}

/// GPU 提交前校验错误面（每变体锚定违反的不变量）。
#[derive(Debug, Clone, PartialEq)]
pub enum TerrainGpuError {
    /// 格网宽或高为 0（mesh 构建面已拦，防御复检——手构 mesh 可绕过）。
    DimsZero { width: u32, height: u32 },
    /// 顶点或索引为空（无绘制内容；「空地形失败面」）。
    EmptyTerrain { vertices: usize, indices: usize },
    /// 索引指向不存在的顶点（GPU 越界＝设备验证错误/未定义，CPU 侧先拒）。
    IndexOutOfRange { index: u32, vertex_count: usize },
    /// 绘制范围超出索引缓冲（`TerrainGpu::draw` 面防越界）。
    DrawRangeExceeded { end: u32, index_count: u32 },
    /// 离屏验证面格式失配（管线格式≠Rgba8Unorm 目标）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}

impl std::fmt::Display for TerrainGpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DimsZero { width, height } => {
                write!(f, "格网为空 w={width} h={height}")
            }
            Self::EmptyTerrain { vertices, indices } => {
                write!(f, "空地形 vertices={vertices} indices={indices}")
            }
            Self::IndexOutOfRange {
                index,
                vertex_count,
            } => {
                write!(f, "索引 {index} 越界（顶点数 {vertex_count}）")
            }
            Self::DrawRangeExceeded { end, index_count } => {
                write!(f, "绘制范围终点 {end} 超出索引数 {index_count}")
            }
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "离屏验证面格式失配：管线 {pipeline:?}≠目标 {target:?}")
            }
            Self::MapFailed => write!(f, "read back 映射失败"),
        }
    }
}

impl std::error::Error for TerrainGpuError {}

/// GPU 提交前校验（纯函数，无设备依赖）：格网非零、顶点/索引非空、索引
/// 域封闭。[`TerrainGpu::new`] 与 [`TerrainGpu::draw`] 的失败面前置。
pub fn validate_terrain_mesh_for_gpu(mesh: &TerrainMesh) -> Result<(), TerrainGpuError> {
    if mesh.width == 0 || mesh.height == 0 {
        return Err(TerrainGpuError::DimsZero {
            width: mesh.width,
            height: mesh.height,
        });
    }
    if mesh.vertices.is_empty() || mesh.indices.is_empty() {
        return Err(TerrainGpuError::EmptyTerrain {
            vertices: mesh.vertices.len(),
            indices: mesh.indices.len(),
        });
    }
    for &i in &mesh.indices {
        if i as usize >= mesh.vertices.len() {
            return Err(TerrainGpuError::IndexOutOfRange {
                index: i,
                vertex_count: mesh.vertices.len(),
            });
        }
    }
    Ok(())
}

/// 诊断编码目标尺寸（工程绑定 3：每格 2 像素宽——左/右半分别承载两组
/// 已证字段，六字段全量过 GPU 传输）。
pub fn diagnostic_target_size(width: u32, height: u32) -> (u32, u32) {
    (width * 2, height)
}

/// 诊断编码 CPU 侧镜像（工程绑定 3；与 WGSL `fs` 逐值同源，测试锁死）：
/// 左半像素＝(ground14 低 8 位, ground14 高 6 位, rec3_flags, level_nibble)、
/// 右半＝(byte9, byte10, 0, 0xFF)。验证面编码，非地形视觉。
pub fn diagnostic_encode_pixel(v: &TerrainVertex, right_half: bool) -> [u8; 4] {
    if right_half {
        [v.byte9, v.byte10, 0, 0xFF]
    } else {
        [
            (v.ground14 & 0xFF) as u8,
            ((v.ground14 >> 8) & 0x3F) as u8,
            v.rec3_flags as u8,
            v.level_nibble,
        ]
    }
}

const SHADER_SRC: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    // 格点坐标（插值承载——fragment 以 x 的小数部分分左/右半像素）。
    @location(0) grid: vec2f,
    @location(1) @interpolate(flat) ground14: u32,
    @location(2) @interpolate(flat) rec3_flags: u32,
    @location(3) @interpolate(flat) level_nibble: u32,
    @location(4) @interpolate(flat) byte9: u32,
    @location(5) @interpolate(flat) byte10: u32,
};

// 格网宽高（uniform；NDC 归一化＝工程绑定 2）。
@group(0) @binding(0) var<uniform> grid_dims: vec2u;

@vertex
fn vs(
    @location(0) grid: vec2f,
    @location(1) ground14: u32,
    @location(2) rec3_flags: u32,
    @location(3) level_nibble: u32,
    @location(4) byte9: u32,
    @location(5) byte10: u32,
) -> VsOut {
    let w = f32(grid_dims.x);
    let h = f32(grid_dims.y);
    var out: VsOut;
    out.pos = vec4f(grid.x / w * 2.0 - 1.0, 1.0 - grid.y / h * 2.0, 0.0, 1.0);
    out.grid = grid;
    out.ground14 = ground14;
    out.rec3_flags = rec3_flags;
    out.level_nibble = level_nibble;
    out.byte9 = byte9;
    out.byte10 = byte10;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let local = in.grid.x - floor(in.grid.x);
    if (local < 0.5) {
        return vec4f(
            f32(in.ground14 & 0xFFu),
            f32((in.ground14 >> 8u) & 0x3Fu),
            f32(in.rec3_flags),
            f32(in.level_nibble),
        ) / 255.0;
    }
    return vec4f(f32(in.byte9), f32(in.byte10), 0.0, 255.0) / 255.0;
}
"#;

/// 地形 GPU 绘制资源（诊断管线+顶点/索引/尺寸 uniform；离屏验证面）。
///
/// 一个实例服务一个 mesh（缓冲随 mesh 建）；对局呈现接线（地形 pass 插入
/// 呈现环）归后续集成窗——前置＝纹理链路取证闭合（任务记录未决段）。
pub struct TerrainGpu {
    pipeline: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    dims_bind: wgpu::BindGroup,
    grid_w: u32,
    grid_h: u32,
    index_count: u32,
}

impl TerrainGpu {
    /// 按目标格式创建（离屏验证面用 `Rgba8Unorm`；`format` 参数沿
    /// BlitPipeline/FramePipeline 同签名惯例，未来 surface 集成免改）。
    /// 提交前校验失败即拒（[`validate_terrain_mesh_for_gpu`] 同错误面）。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mesh: &TerrainMesh,
        format: wgpu::TextureFormat,
    ) -> Result<Self, TerrainGpuError> {
        validate_terrain_mesh_for_gpu(mesh)?;
        let vbytes = pack_terrain_vertices(&mesh.vertices);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-gpu-vb"),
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
            label: Some("war3-terrain-gpu-ib"),
            size: ibytes.len() as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&index_buffer, 0, &ibytes);
        // 格网尺寸 uniform（vec2u；NDC 归一化入参——不携带相机语义）。
        let mut dims_bytes = [0u8; 8];
        dims_bytes[0..4].copy_from_slice(&mesh.width.to_le_bytes());
        dims_bytes[4..8].copy_from_slice(&mesh.height.to_le_bytes());
        let dims_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-gpu-dims"),
            size: 8,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&dims_buffer, 0, &dims_bytes);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-terrain-gpu-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(SHADER_SRC)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-terrain-gpu-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(8),
                },
                count: None,
            }],
        });
        let dims_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-terrain-gpu-dims-bg"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &dims_buffer,
                    offset: 0,
                    size: None,
                }),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-terrain-gpu-pl"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-terrain-gpu-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(terrain_gpu_vertex_layout())],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None, // 无混合（工程绑定 4）
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            // 无剔除：绕序未证（相机/轴向未取证，不引入背面剔除假设）。
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None, // 无深度（Z/高度未证）
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Ok(Self {
            pipeline,
            format,
            vertex_buffer,
            index_buffer,
            dims_bind,
            grid_w: mesh.width,
            grid_h: mesh.height,
            index_count: mesh.indices.len() as u32,
        })
    }

    /// 管线目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 格网宽高（构造时 mesh 头域）。
    pub fn grid_dims(&self) -> (u32, u32) {
        (self.grid_w, self.grid_h)
    }

    /// 索引数（`draw` 范围域上界）。
    pub fn index_count(&self) -> u32 {
        self.index_count
    }

    /// 在 `pass` 上绘制索引范围（范围域校验：终点超出索引数即拒；空范围
    /// ＝零 draw 合法空操作）。
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        range: std::ops::Range<u32>,
    ) -> Result<(), TerrainGpuError> {
        if range.end > self.index_count {
            return Err(TerrainGpuError::DrawRangeExceeded {
                end: range.end,
                index_count: self.index_count,
            });
        }
        if range.is_empty() {
            return Ok(());
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.dims_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(range, 0, 0..1);
        Ok(())
    }

    /// 离屏整帧验证（诊断目标=2w×h Rgba8Unorm；read back 行主序字节，
    /// 顶行在前）。逐位稳定性口径：同 mesh 双 run 字节全等 + CPU oracle
    /// （[`diagnostic_encode_pixel`]）全帧对拍（WARP 确定性面）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        clear: wgpu::Color,
    ) -> Result<Vec<u8>, TerrainGpuError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(TerrainGpuError::FormatMismatch {
                pipeline: self.format,
                target: wgpu::TextureFormat::Rgba8Unorm,
            });
        }
        let (w, h) = diagnostic_target_size(self.grid_w, self.grid_h);
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-terrain-gpu-offscreen"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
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
            label: Some("war3-terrain-gpu-offscreen-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-terrain-gpu-offscreen-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.draw(&mut pass, 0..self.index_count)?;
        }
        let bytes_per_row = w * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-gpu-readback"),
            size: (padded as u64) * h as u64,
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
                width: w,
                height: h,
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
            .map_err(|_| TerrainGpuError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| TerrainGpuError::MapFailed)?;
        // 去行填充：取每行前 bytes_per_row 字节（render_direct read_target 同款）。
        let mut out = Vec::with_capacity((bytes_per_row * h) as usize);
        for row in 0..h as usize {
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

    fn vertex(x: f32, y: f32, ground: u16, rec3: u16, level: u8, b9: u8, b10: u8) -> TerrainVertex {
        TerrainVertex {
            x,
            y,
            ground14: ground,
            rec3_flags: rec3,
            level_nibble: level,
            byte9: b9,
            byte10: b10,
        }
    }

    /// 打包字节向量（已知值→逐字节；布局声明偏移与打包同源锁死）。
    #[test]
    fn wire_format_pack_bytes() {
        let v = vertex(2.0, 3.0, 0x2ABC, 0x00C2, 0x5, 0x11, 0x22);
        let bytes = pack_terrain_vertices(&[v]);
        assert_eq!(bytes.len(), TERRAIN_GPU_VERTEX_STRIDE);
        let mut want = Vec::new();
        want.extend_from_slice(&2.0f32.to_le_bytes()); // x @0
        want.extend_from_slice(&3.0f32.to_le_bytes()); // y @4
        want.extend_from_slice(&0x2ABCu16.to_le_bytes()); // ground14 @8
        want.extend_from_slice(&0x00C2u16.to_le_bytes()); // rec3_flags @10
        want.push(0x5); // level_nibble @12
        want.push(0x11); // byte9 @13
        want.push(0x22); // byte10 @14
        want.push(0); // 填充 @15（恒 0）
        assert_eq!(bytes, want);
        // `_into` 版同源 + 复用无残留（长→短）。
        let mut scratch = Vec::new();
        pack_terrain_vertices_into(&[v, v], &mut scratch);
        assert_eq!(scratch.len(), 2 * TERRAIN_GPU_VERTEX_STRIDE);
        pack_terrain_vertices_into(&[v], &mut scratch);
        assert_eq!(scratch, want);
    }

    /// 布局声明（stride/偏移/格式）== 打包偏移（GPU 声明与 CPU wire format
    /// 防漂移锁）。
    #[test]
    fn layout_matches_packing() {
        let layout = terrain_gpu_vertex_layout();
        assert_eq!(layout.array_stride, TERRAIN_GPU_VERTEX_STRIDE as u64);
        assert_eq!(layout.step_mode, wgpu::VertexStepMode::Vertex);
        let offsets: [u64; 6] = layout
            .attributes
            .iter()
            .map(|a| a.offset)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert_eq!(offsets, [0, 8, 10, 12, 13, 14]);
        let formats: Vec<wgpu::VertexFormat> = layout.attributes.iter().map(|a| a.format).collect();
        assert_eq!(
            formats,
            vec![
                wgpu::VertexFormat::Float32x2,
                wgpu::VertexFormat::Uint16,
                wgpu::VertexFormat::Uint16,
                wgpu::VertexFormat::Uint8,
                wgpu::VertexFormat::Uint8,
                wgpu::VertexFormat::Uint8,
            ]
        );
    }

    /// 校验失败面（纯函数无设备）：格网 0/空顶点/空索引/索引越界。
    #[test]
    fn validation_error_faces() {
        let mesh = |w: u32, h: u32, verts: usize, indices: Vec<u32>| TerrainMesh {
            layout: crate::render::terrain_mesh::TileLayout::RowMajor,
            width: w,
            height: h,
            vertices: vec![vertex(0.0, 0.0, 1, 0, 0, 0, 0); verts],
            indices,
        };
        assert_eq!(
            validate_terrain_mesh_for_gpu(&mesh(0, 4, 4, vec![0])),
            Err(TerrainGpuError::DimsZero {
                width: 0,
                height: 4
            })
        );
        assert_eq!(
            validate_terrain_mesh_for_gpu(&mesh(2, 2, 0, vec![0, 1, 2])),
            Err(TerrainGpuError::EmptyTerrain {
                vertices: 0,
                indices: 3
            })
        );
        assert_eq!(
            validate_terrain_mesh_for_gpu(&mesh(2, 2, 4, vec![])),
            Err(TerrainGpuError::EmptyTerrain {
                vertices: 4,
                indices: 0
            })
        );
        assert_eq!(
            validate_terrain_mesh_for_gpu(&mesh(2, 2, 4, vec![0, 1, 2, 99])),
            Err(TerrainGpuError::IndexOutOfRange {
                index: 99,
                vertex_count: 4
            })
        );
        // 良构网格通过。
        let ok = TerrainMesh {
            layout: crate::render::terrain_mesh::TileLayout::RowMajor,
            width: 1,
            height: 1,
            vertices: vec![vertex(0.0, 0.0, 1, 0, 0, 0, 0); 4],
            indices: vec![0, 1, 2, 0, 2, 3],
        };
        assert_eq!(validate_terrain_mesh_for_gpu(&ok), Ok(()));
    }

    /// 诊断编码向量（左/右半通道承载；ground14 14 位拆分域）。
    #[test]
    fn diagnostic_encoder_vectors() {
        let v = vertex(0.0, 0.0, 0x2ABC, 0xC2, 0x5, 0x11, 0x22);
        // 左半：ground14 低 8 位=0xBC、高 6 位=0x2A、rec3=0xC2、level=0x5。
        assert_eq!(diagnostic_encode_pixel(&v, false), [0xBC, 0x2A, 0xC2, 0x05]);
        // 右半：byte9/byte10 + (0, 0xFF) 哨兵。
        assert_eq!(diagnostic_encode_pixel(&v, true), [0x11, 0x22, 0x00, 0xFF]);
        // ground14 高 2 位（14 位域外）不进编码（>0x3FFF 截断域由 mesh 构造
        // 不变量保证；编码机械取 6 位）。
        let hi = vertex(0.0, 0.0, 0x7FFF, 0, 0, 0, 0);
        assert_eq!(diagnostic_encode_pixel(&hi, false)[0], 0xFF);
        assert_eq!(diagnostic_encode_pixel(&hi, false)[1], 0x3F);
    }

    /// 诊断目标尺寸（每格 2 像素宽；语料锚 193×97→386×97）。
    #[test]
    fn diagnostic_target_dims() {
        assert_eq!(diagnostic_target_size(193, 97), (386, 97));
        assert_eq!(diagnostic_target_size(1, 1), (2, 1));
    }
}
