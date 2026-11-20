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
//! 合并为一次 `draw_indexed`（段内/段间顺序均不变）——**逐段按
//! [`DrawList::texture_modes`] 选管**（mode 0 不透明无混合/mode 2 BLEND
//! 档 2——同纹理连续段同 mode，E-0223 批记录同构）且无深度缓冲，顺序
//! draw 的结果与逐 quad 绘制逐位等价（等价性由测试双路径恒等断言
//! 承载）；纹理交替处换绑 bind group 即分段。u16 索引域单批上限
//! [`MAX_QUADS_PER_BATCH`]，超限自动切段。
//!
//! **资源策略（帧循环成本面）**：顶点/索引 buffer 为持久资源（容量不足
//! 时重建增长，帧间复用不重分配）；CPU 装配载荷与 LE 字节 staging 亦持久
//! 复用（[`assemble_quad_geometry_into`] 单点同源，稳态帧循环零堆分配）；
//! **空 DrawList 短路**（几何与 bind group 零创建，pass 结构保持——清屏/
//! Load 语义不变）；**runs 引用面惰性建组**（只为 [`texture_runs_into`] 段
//! 引用的纹理建 bind group，未引用表项零对象创建）；**跨帧 bind group 缓存
//! 可选启用**（[`GpuUiRenderer::set_texture_epoch`] 的 epoch 显式契约——
//! wgpu Texture 无对象身份（30 实测仅 `Debug+Clone`），跨帧键由调用方以
//! epoch 值担保，换值即全清；未启用=逐帧惰性建组）；目标格式变化时管线
//! **按格式缓存复用/新建**（A→B→A 回环零重建；buffers 保留，bind 缓存
//! 失效）。
//!
//! **限制/未决（不冒充）**：
//! 1. 过滤=LINEAR+`&0x10` 单层禁 mip（E-0223⑤ UI 生产端契约，经
//!    [`crate::render::texture::ui_sampler_descriptor`] 与 FramePipeline
//!    离屏面单源）；**混合=逐纹理 AlphaMode 消费**（E-0223⑤ 语义×
//!    E-0234 表对档 2——`texture_modes` 携带，空表=全不透明旧行为；
//!    flush 体 setter 残余=E-0223 未决⑤a 有界链登记）；无 z 沿留。
//! 2. 目标格式适配：管线按 view 格式创建；**sRGB 变体=写侧 encode 抵消
//!    变体**（shader 先逆传递再让硬件 encode——原版固定管线无帧缓冲
//!    gamma，E-0022/E-0106 状态面；gamma=显示 ramp E-0175 设备面）；
//!    WARP 实测逐通道有界偏差 ≤1/255（写侧 encode 非标准逆式精确反函数，
//!    逐位全等不成立），有界锚由 render_direct_e0216 承载；Bgra8Unorm
//!    分量交换形状锚同套件；真机 surface 格式族归 TR-HARNESS。
//! 3. draw call 合并只做「同纹理连续段」；跨纹理合并（texture array/
//!    binding array 一次 draw）未做——E-0216 层回调每次全树绘制的原版
//!    批组织（HGEOSET/HMATERIAL）静态面已证但重建侧未消费，归后续刀。

use crate::render::frameui::{
    assemble_quad_geometry_into, run_texture_indices_into, texture_runs_into, DrawList,
    FramePipeline, FrameRenderError, TextureRun,
};
use crate::render::texture::UI_TEXTURE_FLAGS_BASE;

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

/// 按格式管线缓存上限（刀E；surface 格式集小，FIFO 弃最旧足够）。
const MAX_FORMAT_CACHE: usize = 4;

/// 缓存条目（刀D）：flags 参与 key——同下标同纹理对象在不同 flags（采样
/// 器分流）下分别成组；`bind` 持有纹理视图的设备端引用（调用方销毁纹理
/// 表项时须换 epoch 失效以释放）。
#[derive(Clone)]
struct CachedBind {
    flags: u8,
    bind: wgpu::BindGroup,
}

/// DrawList 直接绘制器（持久顶点/索引 buffer + 目标格式绑定的 FramePipeline）。
///
/// 生命周期：一个实例服务一个呈现循环（跨帧复用 buffer）；目标格式变化
/// （surface 重配）经 [`GpuUiRenderer::ensure_format`] 原地换管线（buffers
/// 与格式无关、保留；旧管线按格式缓存，回环复用见刀E 注记）。
pub struct GpuUiRenderer {
    format: wgpu::TextureFormat,
    frame: FramePipeline,
    /// 按格式缓存的备用管线（刀E：A→B→A 回环复用，surface 重配抖动面
    /// 零重建——shader/BGL/管线布局/双采样器全链免重编；FIFO 上限
    /// [`MAX_FORMAT_CACHE`] 弃最旧）。
    frame_cache: Vec<(wgpu::TextureFormat, FramePipeline)>,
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
    /// 跨帧 bind group 缓存（刀D，epoch 显式契约；`None` 槽=未缓存）。
    /// 键=纹理下标+flags（flags 变化自动按新键重建）；整个缓存归属单一
    /// epoch——[`GpuUiRenderer::set_texture_epoch`] 换值即全清。
    bind_cache: Vec<Option<CachedBind>>,
    cache_epoch: Option<u64>,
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
            frame_cache: Vec::new(),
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
            bind_cache: Vec::new(),
            cache_epoch: None,
        }
    }

    /// 当前绑定的目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 目标格式变化时换管线（surface 重配后调用；相同格式零动作）。
    /// buffers 与格式无关、保留；**旧管线入按格式缓存**（刀E：A→B→A 回环
    /// 复用——shader 模块/BGL/管线布局/双采样器全链免重编，FIFO 上限
    /// [`MAX_FORMAT_CACHE`]）；**跨帧 bind group 缓存一并失效**（刀D：缓存
    /// 条目绑定旧管线的 bind group layout，换管线后不可复用——含从缓存
    /// 换回的旧管线实例，一律全清不冒险）。像素契约：同格式 FramePipeline
    /// 为确定性同参配置（同 shader 源/同 BGL 条目/同采样器描述符），缓存
    /// 实例与新建实例绘制行为等价（测试承载：回环后帧==全新渲染器帧）。
    pub fn ensure_format(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) {
        if self.format == format {
            return;
        }
        let cached = self
            .frame_cache
            .iter()
            .position(|(f, _)| *f == format)
            .map(|i| self.frame_cache.swap_remove(i).1);
        let new_frame = match cached {
            Some(frame) => frame,
            None => FramePipeline::new(device, queue, format),
        };
        let old = std::mem::replace(&mut self.frame, new_frame);
        self.frame_cache.push((self.format, old));
        if self.frame_cache.len() > MAX_FORMAT_CACHE {
            self.frame_cache.remove(0);
        }
        self.format = format;
        self.bind_cache.clear();
    }

    /// 启用/推进跨帧 bind group 缓存的纹理 epoch（资源生命周期刀D）。
    ///
    /// **epoch 契约（调用方保证，wgpu Texture 无对象身份故须显式——wgpu 30
    /// 实测 `Texture` 仅 `Debug+Clone`，无 `Hash`/`PartialEq`/`global_id`）**：
    /// 同一 epoch 值下，`render_list_to_view` 的 `textures` 表**内容不变**
    /// （同对象、同序、同上传内容）；纹理表任何变化（换对象/重排/销毁/
    /// 重写指向新用途）必须先以**新 epoch 值**调用本方法（换值即全清缓存，
    /// 单调递增非硬要求）。表长变化另设硬前置守卫：长度不符即全清（防御
    /// 契约违反的最小可观察面）。
    ///
    /// 违反契约（换表不换 epoch）＝陈旧 bind group（像素错乱/设备端纹理
    /// 泄漏）。缓存条目持有纹理视图引用：销毁纹理前换 epoch 释放。
    /// flags 变化不需换 epoch（键含 flags，自动按新键重建）。
    pub fn set_texture_epoch(&mut self, epoch: u64) {
        if self.cache_epoch != Some(epoch) {
            self.bind_cache.clear();
            self.cache_epoch = Some(epoch);
        }
    }

    /// 关闭跨帧缓存（清空缓存，回到刀C 逐帧惰性建组路径）。
    pub fn disable_texture_cache(&mut self) {
        self.bind_cache.clear();
        self.cache_epoch = None;
    }

    /// 当前纹理 epoch（`None`=缓存关闭；观察面，测试/日志用）。
    pub fn texture_epoch(&self) -> Option<u64> {
        self.cache_epoch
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
        // 格式配对防御（debug 断言面）：目标纹理格式须与管线格式一致
        // （surface 重配后忘调 ensure_format 时，此处先于 wgpu 校验器给出
        // 可读信号；发布档交 wgpu 设备校验兜底）。
        debug_assert_eq!(
            view.texture().format(),
            self.format,
            "目标视图格式与渲染器管线格式不一致（surface 重配后须先 ensure_format）"
        );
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
            // 建组两路（刀C/刀D）：缓存开=跨帧命中（键=下标+flags，同
            // BindGroupLayout 下内容等价→输出帧逐位相同）；关=逐帧惰性。
            // 等价测试承载：同 epoch 二帧〔二帧全命中〕+换表换 epoch〔失效
            // 正确性〕+flags 键〔同对象同 epoch 换 flags 自动重建〕。
            if self.cache_epoch.is_some() {
                // 硬前置守卫：表长不符即全清（契约违反的最小可观察面）。
                if self.bind_cache.len() != textures.len() {
                    self.bind_cache.clear();
                    self.bind_cache.resize(textures.len(), None);
                }
                for &i in &self.scratch_bind_indices {
                    // 越界先检（与逐帧路径同错误面；防 bind_cache 越界索引）。
                    if i as usize >= textures.len() {
                        return Err(FrameRenderError::TextureMissing { index: i });
                    }
                    let flags = list
                        .texture_flags
                        .get(i as usize)
                        .copied()
                        .unwrap_or(UI_TEXTURE_FLAGS_BASE);
                    let hit = matches!(&self.bind_cache[i as usize], Some(e) if e.flags == flags);
                    if !hit {
                        let bind =
                            self.frame
                                .bind_group_for_texture(device, &textures[i as usize], flags);
                        self.bind_cache[i as usize] = Some(CachedBind { flags, bind });
                    }
                }
                // 散布稀疏表（BindGroup=设备端 Arc 克隆，零新对象）。
                self.scratch_binds.clear();
                self.scratch_binds.resize(textures.len(), None);
                for &i in &self.scratch_bind_indices {
                    self.scratch_binds[i as usize] =
                        self.bind_cache[i as usize].as_ref().map(|e| e.bind.clone());
                }
            } else {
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
            }
        } else {
            // 空 DrawList：runs 一并清空（stale-runs 防御——index_count=0 的
            // 早退已保证零绘制，此处闭合「空列表不持有可绘制段」契约，防后续
            // 维护改早退条件时陈旧段误绘；输出逐位不变）。
            self.scratch_runs.clear();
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
                &list.texture_modes,
            )?;
        }
        Ok(())
    }
}
