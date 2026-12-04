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
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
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
        for world in worlds {
            let mvp = mat_mul(view_proj, world);
            // 段内 alpha_ref=0.0 承载（多实例段无逐部件位——alpha 测试在
            // 实例路=近似恒过〔仅 a==0 丢弃〕；逐部件 alpha_ref=实例段
            // 扩展面沿留注记）。雾四元＝渲染器当前雾（E-0304；实例路构造缺省无雾）。
            let seg = uniform_bytes(&mvp, self.tone_near, self.tone_far, 0.0, self.fog.as_ref());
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
    /// offset 绑定+单实例 draw）。
    pub fn draw_instances<'p>(&self, pass: &mut wgpu::RenderPass<'p>, count: usize) {
        if count == 0 || self.instance_binds.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for ((range, bind), &pipeline) in self
            .part_ranges
            .iter()
            .zip(&self.instance_binds)
            .zip(&self.part_pipelines)
        {
            pass.set_pipeline(&self.pipelines[pipeline].1);
            for i in 0..count as u32 {
                pass.set_bind_group(0, bind, &[(i * INSTANCE_UNIFORM_STRIDE as u32)]);
                pass.draw_indexed(range.0..range.1, 0, i..i + 1);
            }
        }
    }
}
