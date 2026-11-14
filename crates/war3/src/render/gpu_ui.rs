//! 2D UI DrawList 直接绘制路径（E-0216 呈现环的呈现宿主接线面，纯工程
//! 消费刀，零新取证）。
//!
//! **动机（消除的机械路径，非原版行为变更）**：此前的在窗呈现路径为
//! 「[`FramePipeline::render_list_to_rgba8`]（offscreen 光栅化+GPU→CPU
//! read back）→ [`crate::render::quad::upload_rgba8_mips`]（整帧 CPU→GPU
//! 重传）→ 全屏 blit」三段——每帧两次全屏 GPU↔CPU 往返+一次额外全屏
//! pass。原版呈现环（E-0216 事实④ `FUN_6f175550`：present 门→视口→层
//! 背景 quad→层回调〔`FUN_6f09be30` 在此挂入，渲染根槽9 逐帧绘制〕→
//! present）为**设备端直绘合成，无 CPU 回读重传**；本模块把 DrawList 的
//! 光栅化从「离屏→read back→重传→blit」改为「目标视图上单 pass 直绘」，
//! 呈现环机械形状与原版证据面对齐（绘制序/纹理/UV/颜色/裁剪语义全部由
//! DrawList 承载，本模块零语义改动——验收=与离屏路径逐位恒等）。
//!
//! 证据链（全部既有 E-ID，只读消费）：
//! - **E-0216 事实①④**：槽9 绘制序（DrawList 序=painter 序）+合成编排
//!   「clear→内容→present」顺序（[`crate::render::shell`] 的 ContentHook
//!   接线同形：clear pass 先行、内容 pass `LoadOp::Load` 追加）。
//! - **E-0135**：WARP 确定性面（ADR-0002 §3）+纹理上传件
//!   （`upload_rgba8_mips`）；本路径像素等价验收沿 S1 双 run 逐位口径。
//! - **E-0223⑤**：逐纹理 flags→采样器分流（经 [`FramePipeline::
//!   bind_groups_for`] 共用面，CLAMP_TO_EDGE/REPEAT 同形）。
//! - **E-0224 事实③**：每 quad 6 索引模板（0,1,2/0,2,3 两三角角序——
//!   `FUN_6f0d9180` 索引化尾的重建侧承载，[`assemble_quad_geometry`] 同
//!   角序）。
//!
//! **批量绘制语义（painter 序保持）**：同纹理连续 quad 经 [`texture_runs`]
//! 合并为一次 `draw_indexed`（段内/段间顺序均不变）——管线混合关闭
//! （S1 先例：UI quad 混合语义未取证）且无深度缓冲，顺序 draw 的结果与
//! 逐 quad 绘制逐位等价（等价性由测试双路径恒等断言承载）；纹理交替处
//! 换绑 bind group 即分段。u16 索引域单批上限 [`MAX_QUADS_PER_BATCH`]，
//! 超限自动切段。
//!
//! **资源策略（帧循环成本面）**：顶点/索引 buffer 为持久资源（容量不足
//! 时重建增长，帧间复用不重分配）；CPU 装配载荷与 LE 字节 staging 亦持久
//! 复用（[`assemble_quad_geometry_into`] 单点同源，稳态帧循环零堆分配）；
//! **空 DrawList 短路**（几何与 bind group 零创建，pass 结构保持——清屏/
//! Load 语义不变）；**runs 引用面惰性建组**（只为 [`texture_runs_into`] 段
//! 引用的纹理建 bind group，未引用表项零对象创建）；bind group 每帧按引用
//! 面重建（纹理集跨帧稳定时可缓存——wgpu Texture 无廉价稳定 id，缓存键
//! 设计未证面，登记沿留）；目标格式变化时管线按新格式重建（buffers 保留）。
//!
//! **限制/未决（不冒充）**：
//! 1. 过滤承载最近邻、混合关闭、无 z——与 FramePipeline 离屏面完全同款
//!    （E-0216/E-0135 既有工程选型，LINEAR/混合语义归后续像素锚重制刀）。
//! 2. 目标格式适配：管线按 view 格式创建；sRGB 变体目标的数值差异未
//!    消费（WARP 恒等验收在 Rgba8Unorm 同格式下成立，Bgra8Unorm 分量
//!    交换形状由测试断言承载；真机 surface 格式族归 TR-HARNESS）。
//! 3. draw call 合并只做「同纹理连续段」；跨纹理合并（texture array/
//!    binding array 一次 draw）未做——E-0216 层回调每次全树绘制的原版
//!    批组织（HGEOSET/HMATERIAL）静态面已证但重建侧未消费，归后续刀。

use crate::render::frameui::{
    assemble_quad_geometry_into, run_texture_indices_into, texture_runs_into, DrawList,
    FramePipeline, FrameRenderError, TextureRun,
};

/// 顶点字节（f32×8/顶点；容量复用承载面，刀B——`out` 清空后复用容量）。
fn fill_f32_le(values: &[f32], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(values.len() * 4);
    for f in values {
        out.extend_from_slice(&f.to_le_bytes());
    }
}

/// 索引字节（u16 LE；容量复用承载面，刀B）。
fn fill_u16_le(values: &[u16], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(values.len() * 2);
    for i in values {
        out.extend_from_slice(&i.to_le_bytes());
    }
}

/// 初始缓冲容量（256 quad：主菜单 DrawList 实测 8 quad 量级的裕量；
/// 增长策略=不足时按需 1.5×向上）。
const INITIAL_QUADS: usize = 256;

/// DrawList 直接绘制器（持久顶点/索引 buffer + 目标格式绑定的 FramePipeline）。
///
/// 生命周期：一个实例服务一个呈现循环（跨帧复用 buffer）；目标格式变化
/// （surface 重配）经 [`GpuUiRenderer::ensure_format`] 原地换管线（buffers
/// 与格式无关、保留）。
pub struct GpuUiRenderer {
    format: wgpu::TextureFormat,
    frame: FramePipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    /// 当前容量（字节；`write_buffer` 只写 [0, len)，残段不参与绘制）。
    vertex_capacity: u64,
    index_capacity: u64,
    /// CPU 装配 scratch（刀B：f32/u16 载荷+LE 字节 staging，帧间容量
    /// 复用——稳态帧循环零堆分配；算术与 [`assemble_quad_geometry`] 单点
    /// 同源，输出逐字节相等由测试承载）。
    scratch_verts: Vec<f32>,
    scratch_indices: Vec<u16>,
    scratch_vbytes: Vec<u8>,
    scratch_ibytes: Vec<u8>,
    /// 绘制段/引用面 scratch（刀C：runs 预计算+引用下标去重+稀疏绑定表，
    /// 帧间容量复用）。
    scratch_runs: Vec<TextureRun>,
    scratch_bind_indices: Vec<u32>,
    /// 稀疏绑定表（`textures.len()` 槽位；`Some`=本帧引用并建组，`None`=
    /// 未引用零创建——[`FramePipeline::draw_runs_into_pass`] 按槽取用）。
    scratch_binds: Vec<Option<wgpu::BindGroup>>,
}

impl GpuUiRenderer {
    /// 按目标格式创建（离屏 Rgba8Unorm 或 surface 格式；`queue` 传呈现循环
    /// 的队列——FramePipeline 构造面同签名）。
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let frame = FramePipeline::new(device, queue, format);
        let vertex_capacity = (INITIAL_QUADS * 4 * 32) as u64; // 4 顶点×32B/quad
        let index_capacity = (INITIAL_QUADS * 6 * 2) as u64;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-gpu-ui-vb"),
            size: vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-gpu-ui-ib"),
            size: index_capacity,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            format,
            frame,
            vertex_buffer,
            index_buffer,
            vertex_capacity,
            index_capacity,
            scratch_verts: Vec::new(),
            scratch_indices: Vec::new(),
            scratch_vbytes: Vec::new(),
            scratch_ibytes: Vec::new(),
            scratch_runs: Vec::new(),
            scratch_bind_indices: Vec::new(),
            scratch_binds: Vec::new(),
        }
    }

    /// 当前绑定的目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 目标格式变化时重建管线（surface 重配后调用；相同格式零动作）。
    /// buffers 与格式无关、保留。
    pub fn ensure_format(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) {
        if self.format != format {
            self.frame = FramePipeline::new(device, queue, format);
            self.format = format;
        }
    }

    /// 容量不足时重建增长（1.5×向上；空闲帧不缩容——呈现循环稳定性优先）。
    fn ensure_buffers(&mut self, device: &wgpu::Device, vertex_needed: u64, index_needed: u64) {
        if vertex_needed > self.vertex_capacity {
            self.vertex_capacity = (vertex_needed + vertex_needed / 2).max(64);
            self.vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-gpu-ui-vb"),
                size: self.vertex_capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if index_needed > self.index_capacity {
            self.index_capacity = (index_needed + index_needed / 2).max(64);
            self.index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-gpu-ui-ib"),
                size: self.index_capacity,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
    }

    /// 把 `list` 直接光栅化到 `view`（在 `encoder` 上追加一个 render pass；
    /// NDC 视口换算基准=view 纹理尺寸）。
    ///
    /// - `clear`：`Some(color)`＝本 pass 从清屏开始（独立目标）；`None`＝
    ///   `LoadOp::Load`（在已有内容上叠加——[`crate::render::shell`] 的
    ///   「clear→内容」两 pass 结构内容侧同形）。
    /// - `textures` 与 [`DrawList::textures`] 下标对应（经
    ///   [`crate::render::quad::upload_rgba8_mips`] 上传，纹理跨帧持久持有
    ///   时上传也只在纹理集变化时发生）。
    /// - `max_quads_per_batch`：单批 quad 上限（生产缺省
    ///   [`MAX_QUADS_PER_BATCH`]；测试小值注入验证分段等价）。
    ///
    /// 逐位等价承诺：同 `list`/`textures`/目标尺寸下，本方法输出 ==
    /// [`FramePipeline::render_list_to_rgba8`]（WARP 逐位口径，测试承载）。
    // wgpu 接线面参数即 API 形（设备/队列/编码器/视图/列表/纹理/清屏/分段
    // 上限），循 netcmd.rs 先例整函数 allow。
    #[allow(clippy::too_many_arguments)]
    pub fn render_list_to_view(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        list: &DrawList,
        textures: &[wgpu::Texture],
        clear: Option<wgpu::Color>,
        max_quads_per_batch: usize,
    ) -> Result<(), FrameRenderError> {
        let size = view.texture().size();
        // 空 DrawList 短路（资源生命周期刀A）：几何与 bind group 零创建，
        // pass 仍开（Load 保持 / Clear 生效）——与离屏路径「空列表=清屏帧」
        // 行为同形。像素契约：空列表不发生任何 draw，bind group 属「创建
        // 未绑定」对象，跳过创建与保留创建的输出帧逐位相同（测试承载：
        // 纹理表在场/缺席两态空列表字节全等）。
        let index_count: u32 = if list.quads.is_empty() {
            0
        } else {
            // 装配进持久 scratch（刀B：容量复用，稳态零堆分配；算术与
            // assemble_quad_geometry 单点同源）。
            assemble_quad_geometry_into(
                list,
                size.width as f32,
                size.height as f32,
                &mut self.scratch_verts,
                &mut self.scratch_indices,
            );
            self.ensure_buffers(
                device,
                (self.scratch_verts.len() * 4) as u64,
                (self.scratch_indices.len() * 2) as u64,
            );
            fill_f32_le(&self.scratch_verts, &mut self.scratch_vbytes);
            fill_u16_le(&self.scratch_indices, &mut self.scratch_ibytes);
            queue.write_buffer(&self.vertex_buffer, 0, &self.scratch_vbytes);
            queue.write_buffer(&self.index_buffer, 0, &self.scratch_ibytes);
            self.scratch_indices.len() as u32
        };
        if !list.quads.is_empty() {
            // 惰性建组（资源生命周期刀C）：runs 预计算一次（此前在
            // draw_runs_into_pass 内重复扫描）+只为 run 引用的纹理建 bind
            // group（未引用表项零对象创建）→稀疏绑定表。像素契约：未引用
            // 纹理的 bind group 属「创建未绑定」对象，不建不改变输出帧
            // （测试承载：部分引用 DrawList 直绘==离屏稠密建组逐位全等）。
            texture_runs_into(list, max_quads_per_batch, &mut self.scratch_runs);
            run_texture_indices_into(&self.scratch_runs, &mut self.scratch_bind_indices);
            let binds = self.frame.bind_groups_for_indices(
                device,
                list,
                textures,
                &self.scratch_bind_indices,
            )?;
            self.scratch_binds.clear();
            self.scratch_binds.resize(textures.len(), None);
            for (&idx, bg) in self.scratch_bind_indices.iter().zip(binds) {
                self.scratch_binds[idx as usize] = Some(bg);
            }
        } else {
            self.scratch_binds.clear();
        }
        let ops = match clear {
            Some(c) => wgpu::Operations {
                load: wgpu::LoadOp::Clear(c),
                store: wgpu::StoreOp::Store,
            },
            None => wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-gpu-ui-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.frame.draw_runs_into_pass(
                &mut pass,
                &self.scratch_runs,
                &self.scratch_binds,
                &self.vertex_buffer,
                &self.index_buffer,
                index_count,
            )?;
        }
        Ok(())
    }
}
