//! 模型部件绘制、诊断过滤与多实例提交。

use crate::render::wgpu;

use super::pipeline::{uniform_bytes, INSTANCE_UNIFORM_STRIDE, UNIFORM_BYTES};
use super::{mat_mul, Mat4, Model3dRenderer, PartDepthState};

impl Model3dRenderer {
    /// 提交带刷新序开关（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；E-0274 事实④带内序）：`true`＝先画
    /// 逐趟带件（设备混合档 <2）再画距离带件（≥2），逐趟带带内按 TEXS 下标升序（同键登记序）。只给主菜单
    /// 背景模型渲染器开启（`menuflow/window.rs`）；缺省关＝登记序。
    pub fn set_queue_bands(&mut self, on: bool) {
        self.queue_bands = on;
    }

    /// 提交带刷新序开关当前值（审计面）。
    pub fn queue_bands(&self) -> bool {
        self.queue_bands
    }

    /// 逐部件深度/剔除态（审计面：管线状态的去重前逐部件投影；序＝部件序）。
    pub fn part_depth_states(&self) -> Vec<PartDepthState> {
        self.part_pipelines
            .iter()
            .map(|&i| self.pipelines[i].0.state)
            .collect()
    }

    /// 画进已给编码器（自开 pass；深度附着=调用方持有跨帧深度纹理视图；
    /// 部件序绘制=逐部件换绑+draw_indexed；绘制序＝登记序，或
    /// [`Self::set_queue_bands`] 开启时逐趟带件（带内按 TEXS 下标升序）先于距离带件）。**GEOA 绘制门**：帧字节=0 的
    /// 部件（活动序列+动画钟下 KGAO alpha 为 0）不进绘制集——
    /// [`crate::render::geoset_anim`]（菜单台账第 44 轮：角层模型把各屏幕
    /// 面板装在一件模型里靠可见度轨分屏显示，旧路径全量叠画致天空被压暗）。
    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
    ) {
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
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        let part_filter = self.diag_part_filter();
        // GEOA 绘制门（E-0274 ③④：帧字节≠0 才画）——逐部件按活动序列+
        // 动画钟求值；字节 0 的部件整体跳过（不进绘制集）。
        let mut skip: Vec<bool> = (0..self.part_ranges.len())
            .map(|i| {
                !self.geoset_alpha.visible(
                    i,
                    self.active_sequence,
                    self.anim_frame_ms,
                    &self.anim_globals,
                )
            })
            .collect();
        if let Some(f) = part_filter.as_ref() {
            for (i, s) in skip.iter_mut().enumerate() {
                if !f.contains(&i) {
                    *s = true;
                }
            }
        }
        // 绘制序（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；2026-11-28 M2 追刀⑥／⑦）：开关开＝先逐趟带件
        // （设备混合档 <2，带内按 TEXS 下标升序——E-0274 事实④比较器主键的文件域代理）后距离带件（≥2）；
        // 关＝登记序（角层／对局承载不变）。
        let order = if self.queue_bands {
            crate::render::drawpass::draw_order_bands_sorted(
                &self.part_modes,
                &skip,
                &self.part_tex_ids,
            )
        } else {
            crate::render::drawpass::draw_order_bands(&self.part_modes, &skip, false)
        };
        for i in order {
            pass.set_pipeline(&self.pipelines[self.part_pipelines[i]].1);
            pass.set_bind_group(0, &self.part_binds[i], &[0]);
            let range = self.part_ranges[i];
            pass.draw_indexed(range.0..range.1, 0, 0..1);
        }
        // E-0322 C4：PRE2 粒子在几何集之后同 pass 绘制，共享本模型深度缓冲。
        if let Some(p2) = &self.particles2 {
            if std::env::var_os("WAR3_NO_PARTICLES").is_none() {
                p2.draw(&mut pass);
            }
        }
    }

    /// 工程诊断钩子（环境变量，缺省全画=产品路径零影响）：按渲染器身份
    /// （部件数：18=菜单背景 `_exp`/79=TopLeft 角层/57=TopRight 角层）读取
    /// `WAR3_EXP_PART`/`WAR3_EXP_PART_TL`/`WAR3_EXP_PART_TR`——值为逗号分隔
    /// 部件下标白名单；`!a,b,…`=黑名单（其余全画）；空值=历史固定集
    /// {14,16,17}（E-0301 消费注记二穹顶实验兼容）。**身份门=E-0301 坑实录**
    /// （钩子设在本共用体、角层渲染器同函数——无门时部件二分被角层连带
    /// 污染）。只过滤发射，不改任何契约值。
    fn diag_part_filter(&self) -> Option<std::collections::HashSet<usize>> {
        let n = self.part_ranges.len();
        let key = match n {
            18 => "WAR3_EXP_PART",
            79 => "WAR3_EXP_PART_TL",
            57 => "WAR3_EXP_PART_TR",
            _ => return None,
        };
        let spec = std::env::var(key).ok()?;
        let set = |items: &[usize]| {
            items
                .iter()
                .copied()
                .collect::<std::collections::HashSet<usize>>()
        };
        if let Some(list) = spec.strip_prefix('!') {
            let excl = set(&list
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect::<Vec<_>>());
            return Some((0..n).filter(|i| !excl.contains(i)).collect());
        }
        if spec.trim().is_empty() {
            return Some(set(&[14, 16, 17]));
        }
        Some(set(&spec
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect::<Vec<_>>()))
    }

    /// 场景多实例绘制·uniform 段写入（pass 前——`queue.write_buffer` 序
    /// 先于提交执行；2026-11-18 场景实体驱动链刀）。
    ///
    /// 每实例一段（步长 [`INSTANCE_UNIFORM_STRIDE`]）：段内 112B 有效负载（[`UNIFORM_BYTES`]）
    /// =MVP（`view_proj×world`——[`mat_mul`] 同式组合）+tone 双 float+垫。
    /// 容量不足→实例缓冲与部件实例 bind group 重建（增长=需求与容量×2
    /// 取大）。
    pub fn write_instance_uniforms(&mut self, view_proj: &Mat4, worlds: &[Mat4]) {
        if worlds.is_empty() {
            return;
        }
        if worlds.len() > self.instance_capacity {
            let cap = worlds.len().max(self.instance_capacity * 2).max(16);
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-model3d-inst-ub"),
                size: INSTANCE_UNIFORM_STRIDE * cap as u64,
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::VERTEX
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let samplers = &self.samplers;
            self.instance_binds = self
                .part_tex_views
                .iter()
                .zip(&self.part_tex_wrap)
                .zip(&self.part_colors)
                .map(|((view, &wrap), color)| {
                    self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("war3-model3d-inst-bg"),
                        layout: &self.bgl,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                    buffer: &buf,
                                    offset: 0,
                                    size: Some(
                                        std::num::NonZero::new(UNIFORM_BYTES as u64)
                                            .expect("uniform 段有效负载"),
                                    ),
                                }),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::TextureView(view),
                            },
                            wgpu::BindGroupEntry {
                                binding: 2,
                                resource: wgpu::BindingResource::Sampler(
                                    &samplers[(wrap & 3) as usize],
                                ),
                            },
                            wgpu::BindGroupEntry {
                                binding: 3,
                                resource: color.as_entire_binding(),
                            },
                        ],
                    })
                })
                .collect();
            self.instance_uniforms = buf;
            self.instance_capacity = cap;
        }
        let mut bytes = Vec::with_capacity(worlds.len() * INSTANCE_UNIFORM_STRIDE as usize);
        // 实例路段内 `alpha_ref` 槽＝**哨兵 -1.0**（HUD-CONSOLEFIX 2026-12-14 R329）：uniform 段
        // 为实例共享、无逐部件位——逐部件的 alpha test 阈值由部件缓冲 `PartMat.ext.x` 承载
        // （`pipelines[..].alpha_ref()`，构造期写入），片元着色器取 `max(u.alpha_ref, part.ext.x)`
        // ＝本部件档位 ref（SHADER 注）。旧承载段内 0.0＝「近似恒过〔仅 a==0 丢弃〕」沿留注记，
        // 致 Transparent 件（档 1）实例路 alpha test 实际关闭；档 0 件现为引擎式禁用 alpha test。
        // 雾四元＝渲染器当前雾（E-0304；实例路构造缺省无雾）。
        for world in worlds {
            let mvp = mat_mul(view_proj, world);
            let seg = uniform_bytes(
                &mvp,
                self.tone_near,
                self.tone_far,
                INSTANCE_ALPHA_REF_SENTINEL,
                self.fog.as_ref(),
            );
            bytes.extend_from_slice(&seg);
            bytes.resize(
                bytes.len() + (INSTANCE_UNIFORM_STRIDE as usize - UNIFORM_BYTES),
                0,
            );
        }
        self.queue.write_buffer(&self.instance_uniforms, 0, &bytes);
    }

    /// 场景多实例绘制·pass 内发射（调用方持 pass——**跨渲染器单 pass**
    /// 保实例间深度交互；`count`=已写入段数，逐部件×逐实例 dynamic
    /// offset 绑定+单实例 draw）。登记序全部件一次发射（既有口径；两相
    /// 序见 [`Self::draw_instances_phase`]）。
    pub fn draw_instances<'p>(&self, pass: &mut wgpu::RenderPass<'p>, count: usize) {
        self.emit_instances(pass, count, None, None, None);
    }

    /// 场景多实例绘制·分相发射（HUD-CONSOLEFIX 2026-12-14 R329）：只发射归属
    /// [`DrawPhase`] 的部件（相内登记序）。调用方先对全部渲染器发
    /// [`DrawPhase::Pass`]、再对全部渲染器发 [`DrawPhase::Distance`]——
    /// 见 [`DrawPhase`] 文档。
    pub fn draw_instances_phase<'p>(
        &self,
        pass: &mut wgpu::RenderPass<'p>,
        count: usize,
        phase: DrawPhase,
    ) {
        self.emit_instances(pass, count, None, None, Some(phase));
    }

    /// 实例发射核（无姿态＝共享顶点缓冲全段；有姿态＝`vertex` 流＋单实例
    /// `instance` 段下标）。`phase`=None 全部件登记序；Some＝只发该相部件。
    ///
    /// **GEOA 绘制门**（hud-consolefix R329 沿留②兑现·E-0274 ③④ 与
    /// [`Self::render`] 同式同源）：帧字节=0 的部件（活动序列+动画钟下
    /// KGAO alpha 为 0）不进绘制集——渲染器上下文（`active_sequence`/
    /// `anim_frame_ms`/`anim_globals`）由调用方帧动画步
    /// （[`Self::render_animated`]）写入；世界实例路序列选择沿留（本门
    /// 只消费既有上下文，不引入逐实例序列）。
    pub(super) fn emit_instances<'p>(
        &self,
        pass: &mut wgpu::RenderPass<'p>,
        count: usize,
        vertex: Option<&wgpu::Buffer>,
        instance: Option<u32>,
        phase: Option<DrawPhase>,
    ) {
        if count == 0 || self.instance_binds.is_empty() {
            return;
        }
        match vertex {
            Some(v) => {
                pass.set_vertex_buffer(0, v.slice(..));
            }
            None => {
                pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            }
        }
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        // GEOA 门掩码（E-0274 ③④：帧字节≠0 才画；与 [`Self::render`]
        // 同一 [`crate::render::geoset_anim`] 单一源）。
        let skip: Vec<bool> = (0..self.part_ranges.len())
            .map(|i| {
                !self.geoset_alpha.visible(
                    i,
                    self.active_sequence,
                    self.anim_frame_ms,
                    &self.anim_globals,
                )
            })
            .collect();
        for (i, ((range, bind), &pipeline)) in self
            .part_ranges
            .iter()
            .zip(&self.instance_binds)
            .zip(&self.part_pipelines)
            .enumerate()
        {
            if phase.is_some_and(|p| self.part_phase(i) != p) || skip[i] {
                continue;
            }
            match instance {
                // 姿态实例：单实例单段（逐实例姿态顶点流；沿用非实例化管线）。
                Some(seg) => {
                    pass.set_pipeline(&self.pipelines[pipeline].1);
                    pass.set_bind_group(0, bind, &[(seg * INSTANCE_UNIFORM_STRIDE as u32)]);
                    pass.draw_indexed(range.0..range.1, 0, seg..seg + 1);
                }
                // 无姿态：实例化一次发射全段（次顶点流＝实例 uniform 缓冲，步长
                // 256B，段首 MVP；绘制序与逐实例循环逐项一致，uniform 偏移 0
                // 提供同渲染器等值的 tone/fog/alpha_ref）。
                None => {
                    pass.set_pipeline(&self.instanced_pipelines[pipeline].1);
                    pass.set_vertex_buffer(1, self.instance_uniforms.slice(..));
                    pass.set_bind_group(0, bind, &[0]);
                    pass.draw_indexed(range.0..range.1, 0, 0..count as u32);
                }
            }
        }
    }

    /// 部件 `i` 的提交相（`drawpass::submit_band` 单一源：设备混合档 <2＝逐趟带）。
    fn part_phase(&self, i: usize) -> DrawPhase {
        if crate::render::drawpass::submit_band(self.part_modes[i])
            == crate::render::drawpass::SubmitBand::Pass
        {
            DrawPhase::Pass
        } else {
            DrawPhase::Distance
        }
    }
}

/// 实例路段内 `alpha_ref` 槽哨兵（逐部件阈值见 `PartMat.ext.x`，`write_instance_uniforms` 注）。
const INSTANCE_ALPHA_REF_SENTINEL: f32 = -1.0;

/// 实例路绘制相（HUD-CONSOLEFIX 2026-12-14 R329）——部件归属＝E-0303 事实⑲
/// 提交分拣门（`FUN_6f1387e0`：设备混合档 `fmt < 2` 走逐趟带、否则距离带），
/// 单一源＝[`crate::render::drawpass::submit_band`]；相内＝登记序。
///
/// **跨渲染器两相序**（对局世界模型 pass）：全部渲染器的 [`DrawPhase::Pass`] 部件
/// 先于全部渲染器的 [`DrawPhase::Distance`] 部件。依据：距离带件（filter 2 与
/// 3..6）旗 bit3 置＝不写深度（事实㊽旗式）——若先于其后绘制的写深度件发射，会被
/// 在其后方的写深度件整体覆写（加色/半透面消失）；引擎逐模型内「逐趟带先于距离带」
/// （事实⑲＋E-0291 事实①刷新序）是同一约束。**不等价声明**：引擎跨对象的距离带
/// 带内序（E-0274 事实④ q2 键→视距²）未承载＝沿留，本相序只保证「写深度件先于
/// 不写深度件」这一必要序，不声明与原版逐像素同序。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawPhase {
    /// 逐趟带（设备混合档 0/1——不透明与 alpha 测试件）。
    Pass,
    /// 距离带（设备混合档 ≥2——alpha 混合/加色件，不写深度）。
    Distance,
}
