//! Frame3d 前置校验与固定序编码提交实现。

use super::*;
use crate::render::clip_volume::ClipVolume;

fn splat_frame_error(error: SplatPassError) -> Frame3dError {
    match error {
        SplatPassError::TextureMissing {
            layer,
            slot,
            texture,
        } => Frame3dError::SplatTextureMissing {
            layer,
            slot,
            texture,
        },
    }
}

impl Frame3d {
    /// 前置校验（纯 CPU，零 GPU 副作用——失败帧不建 encoder 不提交）。
    fn validate(
        &self,
        view: &wgpu::TextureView,
        frame: &RenderFrame<'_>,
    ) -> Result<(), Frame3dError> {
        let target = view.texture().format();
        if target != self.format {
            return Err(Frame3dError::TargetFormatMismatch {
                target,
                frame: self.format,
            });
        }
        match &frame.terrain {
            TerrainLayer::None => {}
            TerrainLayer::Diagnostic(t) => {
                if t.format() != self.format {
                    return Err(Frame3dError::LayerFormatMismatch {
                        layer: FrameLayer::Terrain,
                        pipeline: t.format(),
                        frame: self.format,
                    });
                }
                // 地形相机两态门（P2 线D D1）：相机管线必带帧相机；NDC 管线
                // 必不带（结构化拒，无隐式沿用/隐式丢弃）。
                match (t.has_camera(), frame.camera.is_some()) {
                    (true, false) => return Err(Frame3dError::TerrainCameraRequired),
                    (false, true) => return Err(Frame3dError::TerrainCameraUnsupported),
                    _ => {}
                }
            }
            TerrainLayer::Textured(t) => {
                if t.format() != self.format {
                    return Err(Frame3dError::LayerFormatMismatch {
                        layer: FrameLayer::Terrain,
                        pipeline: t.format(),
                        frame: self.format,
                    });
                }
                // 纹理化管线=NDC 验证面，无相机 uniform——带帧相机即结构化
                // 拒（相机承载=诊断相机变体，不混装）。
                if frame.camera.is_some() {
                    return Err(Frame3dError::TerrainTexturedCameraUnsupported);
                }
            }
            TerrainLayer::Overlay(t) => {
                if t.format() != self.format {
                    return Err(Frame3dError::LayerFormatMismatch {
                        layer: FrameLayer::Terrain,
                        pipeline: t.format(),
                        frame: self.format,
                    });
                }
                // 覆盖层=NDC 验证面（E-0298 子格域），无相机 uniform——
                // 带帧相机即结构化拒（相机承载=诊断相机变体，不混装）。
                if frame.camera.is_some() {
                    return Err(Frame3dError::TerrainOverlayCameraUnsupported);
                }
            }
            TerrainLayer::OverlayBlocks(t) => {
                if t.format() != self.format {
                    return Err(Frame3dError::LayerFormatMismatch {
                        layer: FrameLayer::Terrain,
                        pipeline: t.format(),
                        frame: self.format,
                    });
                }
                // 逐块带＝NDC 验证面（同 `Overlay`），无相机 uniform。
                if frame.camera.is_some() {
                    return Err(Frame3dError::TerrainOverlayCameraUnsupported);
                }
            }
            TerrainLayer::Geoset {
                ground,
                overlay,
                projection,
                water,
            } => {
                if ground.format() != self.format {
                    return Err(Frame3dError::LayerFormatMismatch {
                        layer: FrameLayer::Terrain,
                        pipeline: ground.format(),
                        frame: self.format,
                    });
                }
                if let Some(o) = overlay {
                    if o.format() != self.format {
                        return Err(Frame3dError::LayerFormatMismatch {
                            layer: FrameLayer::Terrain,
                            pipeline: o.format(),
                            frame: self.format,
                        });
                    }
                }
                if let Some(w) = water {
                    if w.format() != self.format {
                        return Err(Frame3dError::LayerFormatMismatch {
                            layer: FrameLayer::Terrain,
                            pipeline: w.format(),
                            frame: self.format,
                        });
                    }
                }
                if let Some(p) = projection {
                    if p.format() != self.format {
                        return Err(Frame3dError::LayerFormatMismatch {
                            layer: FrameLayer::Terrain,
                            pipeline: p.format(),
                            frame: self.format,
                        });
                    }
                }
                // 地面游程带矩阵=层自身 write_view_proj 承载——带帧相机即结构化拒。
                if frame.camera.is_some() {
                    return Err(Frame3dError::TerrainGeosetCameraUnsupported);
                }
            }
        }
        match &frame.model {
            // 帧契约要求模型层而渲染器缺席（装载失败上抛面）。
            ModelSlot::RequiredMissing => return Err(Frame3dError::ModelMissing),
            ModelSlot::Absent => {}
            ModelSlot::Attached(r) => {
                if r.format() != self.format {
                    return Err(Frame3dError::LayerFormatMismatch {
                        layer: FrameLayer::Model,
                        pipeline: r.format(),
                        frame: self.format,
                    });
                }
                if r.part_count() == 0 || r.draw_index_count() == 0 {
                    return Err(Frame3dError::ModelEmpty {
                        vertices: r.draw_vertex_count(),
                        indices: r.draw_index_count() as usize,
                    });
                }
                for (part, &slot) in r.part_texture_slots().iter().enumerate() {
                    if let Some(s) = slot {
                        if s >= r.texture_payload_count() {
                            return Err(Frame3dError::ModelTextureMissing { part, slot: s });
                        }
                    }
                }
            }
        }
        // HUD 纹理域前置复检（gpu_ui 绑定面同款检前置——编码期不再可
        // 失败，失败帧零部分编码）。
        for quad in &frame.hud.quads {
            if quad.texture as usize >= frame.hud_textures.len() {
                return Err(Frame3dError::HudTextureMissing {
                    index: quad.texture,
                });
            }
        }
        // 叠层 GPU 纹理前置检（开启 GPU pass 时缺纹理在编码前结构化拒绝，不白垫）。
        if let Some(s) = frame.splats.as_ref() {
            if let Some(gpu) = s.gpu.as_ref() {
                let sub = s.submission();
                for d in &sub.draws {
                    if gpu.find_texture(d.texture).is_none() {
                        return Err(Frame3dError::SplatTextureMissing {
                            layer: d.layer,
                            slot: d.slot,
                            texture: d.texture.clone(),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// 组合一帧（固定序三 pass，同一 encoder/同一目标视图）；返回
    /// `(encoder, outcome)` 由调用方决定追加（离屏 read back 拷贝）或直接
    /// 提交——[`Self::render_frame`] 为提交便捷面。
    pub fn encode_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        frame: RenderFrame<'_>,
        clear: wgpu::Color,
    ) -> Result<(wgpu::CommandEncoder, FrameOutcome), Frame3dError> {
        self.encode_impl(device, queue, view, frame, clear, |_| WindowedPose::Shared, None)
    }

    /// 组合一帧·逐实例姿态入口（E-0332 消费注记二；2026-12-05 UANIM-2）：`poses` 与
    /// `frame.world_models.draws` **平行同序**——`Some(PoseRef)`＝该实例顶点流取姿态缓冲
    /// （放置仍由实例 uniform 段承载），`None`／越出清单长度＝走共享顶点缓冲。每渲染器实例
    /// 分两段发射：无姿态件在前（[`crate::render::model3d::Model3dRenderer::draw_instances`]
    /// 既有面）、有姿态件在后；实例 uniform 段按该段序写入。`poses` 全 `None` 时与
    /// [`Self::encode_frame`] 命令流相同。
    pub fn encode_frame_posed(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        frame: RenderFrame<'_>,
        clear: wgpu::Color,
        poses: &[Option<PoseRef>],
    ) -> Result<(wgpu::CommandEncoder, FrameOutcome), Frame3dError> {
        self.encode_impl(
            device,
            queue,
            view,
            frame,
            clear,
            |index| {
                poses.get(index).and_then(Option::as_ref).map_or(WindowedPose::Shared, |pose| {
                    WindowedPose::Uploaded(pose.clone())
                })
            },
            None,
        )
    }

    /// 组合入口共体，姿态判定与绘制清单同序。
    fn encode_impl(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        mut frame: RenderFrame<'_>,
        clear: wgpu::Color,
        pose_for: impl Fn(usize) -> WindowedPose,
        terrain_clip: Option<&ClipVolume>,
    ) -> Result<(wgpu::CommandEncoder, FrameOutcome), Frame3dError> {
        self.validate(view, &frame)?;
        // 0xa0 叠层提交面（SPLAT-W3/W4/W5）：层在场即按全七站（19/3/8/17/4/7/21）同源出
        // 站序与逐槽提交/跳过记录；若 `splats.gpu` 为 `Some` 则在模型 pass 之后、HUD 之前
        // 执行 GPU 栅格化 pass（`splats: None` 零退化）。
        let splats_opt = frame.splats.take();
        let (splat_stations, splat_sub) = match splats_opt.as_ref() {
            Some(s) => {
                let stations = s.emission();
                let sub = s.submission_from(&stations);
                (stations, Some(sub))
            }
            None => (Vec::new(), None),
        };
        let (splat_draws, splat_skips): (Vec<SplatDrawSummary>, Vec<SplatDrawSkip>) = splat_sub
            .as_ref()
            .map(|sub| {
                (
                    sub.draws.iter().map(|d| d.summary()).collect(),
                    sub.skips.clone(),
                )
            })
            .unwrap_or_default();
        let has_splat_gpu = splats_opt.as_ref().is_some_and(|s| s.gpu.is_some())
            && splat_sub.as_ref().is_some_and(|sub| !sub.draws.is_empty());
        let projected_surface = match frame.terrain {
            TerrainLayer::Geoset {
                projection: Some(projection),
                water,
                ..
            } => Some((projection, water)),
            _ => None,
        };
        let mut outcome = FrameOutcome {
            terrain_drawn: match frame.terrain {
                TerrainLayer::None => false,
                TerrainLayer::OverlayBlocks(blocks) => !blocks.draw_order().is_empty(),
                _ => true,
            },
            terrain_textured: matches!(
                frame.terrain,
                TerrainLayer::Textured(_) | TerrainLayer::Geoset { .. }
            ),
            model_drawn: matches!(frame.model, ModelSlot::Attached(_)),
            hud_quads: frame.hud.quads.len(),
            anim_applied: None,
            world_model_instances: frame
                .world_models
                .as_ref()
                .map(|w| w.draws.len() as u32)
                .unwrap_or(0),
            world_material_draws: [0; 2],
            world_particle_batches: 0,
            splat_stations,
            splat_draws,
            splat_skips,
            splat_gpu_draws: 0,
        };
        let size = view.texture().size();
        let world_viewport = self.world_viewport.map(|rect| {
            crate::render::viewport_station::ViewportOutcome::for_frame(
                rect, size.width as f32, size.height as f32,
            )
        });
        let mut depth_initialized = false;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-frame3d-enc"),
        });
        // pass1 地形：恒 Clear 开帧（无地形=清屏空 pass——E-0216④
        // clear→内容同形）。
        {
            // 地形 pass 深度（R322 WATERDEPTH-W：增补十 A 节六位机位——
            // 地面 record=0 全生效＝DepthFunc LEQUAL＋DepthMask 写开；水体
            // 槽=bit3 记录→写关 test 开，见各管线深度态）。
            let size = view.texture().size();
            let depth = self.ensure_depth(device, size.width, size.height);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-frame3d-terrain-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(vp) = world_viewport {
                vp.apply(&mut pass, size.height as f32);
            }
            match frame.terrain {
                TerrainLayer::None => {}
                TerrainLayer::Diagnostic(t) => {
                    // 相机帧 uniform 逐帧写（validate 已守两态；queue 序=同
                    // encoder 提交前，draw 读新值——E-0254 每帧读点映射）。
                    if let Some(c) = frame.camera {
                        t.write_camera(queue, c).map_err(Frame3dError::Terrain)?;
                    }
                    t.draw(&mut pass, 0..t.index_count())
                        .map_err(Frame3dError::Terrain)?;
                }
                TerrainLayer::Textured(t) => {
                    t.draw(&mut pass, 0..t.index_count())
                        .map_err(Frame3dError::TerrainTextured)?;
                }
                // 覆盖层：逐桶序全绘制（桶序=引擎 FUN_6f712a6a0×≤20 序；
                // E-0298 装载态字节源消费）。
                TerrainLayer::Overlay(t) => {
                    t.draw_all(&mut pass);
                }
                // 逐块覆盖层带：按 `ctx+0x114` 带序发射已挂接块（E-0299 事实①
                // 逐块序；未挂接块＝本帧无绘制，不补空块）。
                TerrainLayer::OverlayBlocks(t) => {
                    t.draw_band(&mut pass);
                }
                // 地面游程带（E-0300 L7：FUN_6f7376e0 逐块逐条目发射序）→
                // 覆盖层叠于其上（E-0268 面② 四段序 ①→③）。
                TerrainLayer::Geoset {
                    ground,
                    overlay,
                    water,
                    ..
                } => {
                    match terrain_clip {
                        Some(clip) => ground.draw_visible(&mut pass, clip),
                        None => ground.draw_all(&mut pass),
                    }
                    .map_err(Frame3dError::TerrainGeoset)?;
                    if let Some(o) = overlay {
                        o.draw_all(&mut pass);
                    }
                    if projected_surface.is_none() {
                        if let Some(w) = water {
                            w.draw_slots(&mut pass, terrain_clip);
                        }
                    }
                }
            }
        }
        // 世界模型层（实体驱动多实例；2026-11-18 场景实体驱动链刀）：
        // ①动画面=每渲染器 CPU 蒙皮重写一次；②uniform 段写入（pass 前
        // queue 序）；③单 pass 逐渲染器发射（跨渲染器深度交互）——深度
        // 缓冲继承 pass1 地形结果（E-0268 面②/面⑤：原版帧内仅首帧清屏
        // 一次，地形与模型共享同一深度缓冲；运动模型仅与地形/同帧模型
        // 做 LEQUAL 深度测试，不得二次清 1.0）。
        // 每实体 PRE2 宿主（E-0326 增补二）先从层里取出——pass 内模型几何之后
        // 同深度缓冲发射（C4），借用不绑 pass 生命周期。
        let world_particles = frame.world_models.as_mut().and_then(|w| w.particles.take());
        if let Some(wm) = frame.world_models.as_mut() {
            let mut shared_bounds = Vec::new();
            if let Some(t) = wm.anim_ms {
                if terrain_clip.is_some() {
                    shared_bounds.extend(
                        wm.renderers
                            .iter_mut()
                            .map(|r| r.render_animated_bounded(t)),
                    );
                } else {
                    for r in wm.renderers.iter_mut() {
                        r.render_animated(t);
                    }
                }
                if outcome.anim_applied.is_none() {
                    outcome.anim_applied = Some(t);
                }
            }
            // 实例段序（E-0332 消费注记二）：无姿态列表＝绘制清单原序；有＝每渲染器先无姿态件、
            // 后有姿态件（姿态件的实例 uniform 段下标随之排段——`write_instance_uniforms` 段序同此）。
            let mut unposed: Vec<Vec<usize>> = vec![Vec::new(); wm.renderers.len()];
            let mut posed: Vec<Vec<(usize, PoseRef)>> = vec![Vec::new(); wm.renderers.len()];
            for (k, d) in wm.draws.iter().enumerate() {
                if d.renderer >= unposed.len() {
                    continue;
                }
                match pose_for(k) {
                    WindowedPose::Clipped => {
                        outcome.world_model_instances -= 1;
                        continue;
                    }
                    WindowedPose::Uploaded(p) if p.renderer == d.renderer => {
                        posed[d.renderer].push((k, p));
                    }
                    _ => {
                        if let Some(bounds) = shared_bounds.get(d.renderer) {
                            let mvp = crate::render::model3d::mat_mul(&wm.view_proj, &d.world);
                            if !ClipVolume::new(&mvp).intersects(*bounds) {
                                continue;
                            }
                        }
                        unposed[d.renderer].push(k);
                    }
                }
            }
            let mut per_renderer: Vec<usize> = vec![0; wm.renderers.len()];
            let mut worlds: Vec<Vec<crate::render::model3d::Mat4>> =
                vec![Vec::new(); wm.renderers.len()];
            for (r, w) in worlds.iter_mut().enumerate() {
                for &k in &unposed[r] {
                    w.push(wm.draws[k].world);
                }
                for &(k, _) in &posed[r] {
                    w.push(wm.draws[k].world);
                }
                per_renderer[r] = w.len();
            }
            for (r, w) in wm.renderers.iter_mut().zip(&worlds) {
                r.write_instance_uniforms(&wm.view_proj, w);
            }
            if terrain_clip.is_some() {
                outcome.world_model_instances = per_renderer.iter().sum::<usize>() as u32;
            }
            // Keep the particle pass even when every model's own geometry
            // was culled. Moving particles are not bounded by that geometry.
            if wm.draws.iter().any(|d| d.renderer < wm.renderers.len()) {
                let size = view.texture().size();
                let depth = self.ensure_depth(device, size.width, size.height);
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("war3-frame3d-worldmodels-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: depth,
                        depth_ops: Some(wgpu::Operations {
                            // 继承 pass1 地形深度（pass1 恒 Clear(1.0)+Store，
                            // 无地形时深度仍为 1.0）；清 1.0 会使模型丢失地形遮挡。
                            load: wgpu::LoadOp::Load,
                            store: if has_splat_gpu || projected_surface.is_some() {
                                wgpu::StoreOp::Store
                            } else {
                                wgpu::StoreOp::Discard
                            },
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                if let Some(vp) = world_viewport {
                    vp.apply(&mut pass, size.height as f32);
                }
                if has_splat_gpu {
                    depth_initialized = true;
                }
                // 两相序（HUD-CONSOLEFIX 2026-12-14 R329；`DrawPhase` 文档）：全部渲染器的
                // 逐趟带件（档 0/1，写深度）先于全部渲染器的距离带件（档 ≥2，不写深度）——
                // 相内＝渲染器登记序×实例段序（既有序不变）。PRE2 粒子仍在几何集之后。
                for (band, phase) in [
                    crate::render::model3d::DrawPhase::Pass,
                    crate::render::model3d::DrawPhase::Distance,
                ]
                .into_iter()
                .enumerate()
                {
                    for (r, (un, po)) in wm.renderers.iter().zip(unposed.iter().zip(&posed)) {
                        outcome.world_material_draws[band] +=
                            r.draw_instances_phase(&mut pass, un.len(), phase);
                        for (j, (_, pose)) in po.iter().enumerate() {
                            outcome.world_material_draws[band] += r.draw_pose_instance_phase(
                                &mut pass,
                                &pose.buffer,
                                (un.len() + j) as u32,
                                phase,
                            );
                        }
                    }
                }
                // E-0326 增补二：每实体 PRE2 粒子在模型几何集之后同 pass 发射
                // （共享深度缓冲；仅可见宿主，批数=本帧绘制观察面）。
                if let Some(p) = world_particles.as_ref() {
                    p.draw(&mut pass);
                    outcome.world_particle_batches = p.batch_count();
                }
            }
        }
        if let Some((projection, water)) = projected_surface {
            // E-0268 增补 A/B：19 → 2 → 3/8/17 → 14 → 4/7/21。
            let splats = if let (Some(gpu), Some(sub)) = (
                splats_opt.as_ref().and_then(|s| s.gpu.as_ref()),
                splat_sub.as_ref().filter(|sub| !sub.draws.is_empty()),
            ) {
                let splat_pass = self
                    .splat_pass
                    .get_or_insert_with(|| SplatGpuPass::new(device, self.format));
                let draws = splat_pass
                    .prepare(device, queue, &sub.draws, gpu)
                    .map_err(splat_frame_error)?;
                outcome.splat_gpu_draws = draws.len();
                let uber_end = sub
                    .draws
                    .partition_point(|d| d.layer == SplatStation::UberSplatClass4.layer());
                let ground_end = sub.draws.partition_point(|d| {
                    matches!(
                        SplatStation::from_layer(d.layer),
                        Some(
                            SplatStation::UberSplatClass4
                                | SplatStation::ShadowFallbackSub1
                                | SplatStation::MarkerClass2
                                | SplatStation::MarkerClass3
                        )
                    )
                });
                Some((splat_pass, draws, uber_end, ground_end))
            } else {
                None
            };
            let (_, _, depth) = self.depth.as_ref().expect("地形通道已建立深度缓存");
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-frame3d-projected-surface-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(vp) = world_viewport {
                vp.apply(&mut pass, size.height as f32);
            }
            if let Some((splat_pass, draws, uber_end, _)) = &splats {
                splat_pass.draw_prepared(&mut pass, &draws[..*uber_end]);
            }
            projection.draw_all(&mut pass);
            if let Some((splat_pass, draws, uber_end, ground_end)) = &splats {
                splat_pass.draw_prepared(&mut pass, &draws[*uber_end..*ground_end]);
            }
            if let Some(water) = water {
                water.draw_slots(&mut pass, terrain_clip);
            }
            if let Some((splat_pass, draws, _, ground_end)) = &splats {
                splat_pass.draw_prepared(&mut pass, &draws[*ground_end..]);
            }
        }
        // 动画面：绘制前重写顶点缓冲（时间值调用方供给；borrow 先 mut 后
        // shared，两相分立）。
        if let (ModelSlot::Attached(r), Some(t)) = (&mut frame.model, frame.model_anim_ms) {
            r.render_animated(t);
            outcome.anim_applied = Some(t);
        }
        // pass2 模型：Load + 深度清（renderer 既有 pass 面，depth store=Discard）。
        if let ModelSlot::Attached(r) = &frame.model {
            let size = view.texture().size();
            let depth = self.ensure_depth(device, size.width, size.height);
            r.render(&mut encoder, view, depth);
            depth_initialized = false;
        }
        // pass2.5 叠层 GPU 栅格化 pass（SPLAT-W5·E-0300 增补十五 §C/§E 契约 S-EV2-3）：
        // 仅当 `splats.gpu` 在场且存在合法提交时编码，`splats: None` / `gpu: None` 零退化。
        if has_splat_gpu && projected_surface.is_none() {
            if let (Some(s), Some(sub)) = (splats_opt.as_ref(), splat_sub.as_ref()) {
                if let Some(gpu) = s.gpu.as_ref() {
                    let size = view.texture().size();
                    let _ = self.ensure_depth(device, size.width, size.height);
                    let depth = self
                        .depth
                        .as_ref()
                        .map(|(_, _, v)| v)
                        .expect("深度缓存已在位");
                    let splat_pass = self
                        .splat_pass
                        .get_or_insert_with(|| SplatGpuPass::new(device, self.format));
                    splat_pass.world_viewport = world_viewport;
                    outcome.splat_gpu_draws = splat_pass
                        .encode(
                            device,
                            queue,
                            &mut encoder,
                            view,
                            depth,
                            depth_initialized,
                            &sub.draws,
                            gpu,
                        )
                        .map_err(splat_frame_error)?;
                }
            }
        }
        // pass3 HUD：Load 直绘（空列表短路，pass 结构保持）。前置检后
        // 绑定面不可达失败——兜底映射保留静态可断言面。
        self.ui
            .render_list_to_view(
                device,
                queue,
                &mut encoder,
                view,
                frame.hud,
                frame.hud_textures,
                None,
                MAX_QUADS_PER_BATCH,
            )
            .map_err(|e| match e {
                FrameRenderError::TextureMissing { index } => {
                    Frame3dError::HudTextureMissing { index }
                }
                FrameRenderError::MapFailed => {
                    Frame3dError::HudInternal("MapFailed 不在直绘编码路径（前置检后不可达）")
                }
            })?;
        Ok((encoder, outcome))
    }

    /// 组合并提交一帧（离屏验证面用 [`Self::encode_frame`] 自接管
    /// read back）。
    pub fn render_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        frame: RenderFrame<'_>,
        clear: wgpu::Color,
    ) -> Result<FrameOutcome, Frame3dError> {
        let (encoder, outcome) = self.encode_frame(device, queue, view, frame, clear)?;
        queue.submit(Some(encoder.finish()));
        Ok(outcome)
    }

    /// 组合并提交一帧·逐实例姿态入口（[`Self::encode_frame_posed`] 的提交便捷面）。
    pub fn render_frame_posed(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        frame: RenderFrame<'_>,
        clear: wgpu::Color,
        poses: &[Option<PoseRef>],
    ) -> Result<FrameOutcome, Frame3dError> {
        let (encoder, outcome) =
            self.encode_frame_posed(device, queue, view, frame, clear, poses)?;
        queue.submit(Some(encoder.finish()));
        Ok(outcome)
    }

    /// Windowed world frame. The caller supplies the exact clip matrix written
    /// to the ground and water uniforms. A missing live camera keeps the normal
    /// draw path used by load-time and diagnostic cameras.
    #[allow(clippy::too_many_arguments)]
    pub fn render_windowed_world(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        frame: RenderFrame<'_>,
        clear: wgpu::Color,
        poses: &[WindowedPose],
        terrain_view_proj: Option<&crate::render::model3d::Mat4>,
    ) -> Result<FrameOutcome, Frame3dError> {
        let clip = terrain_view_proj.map(ClipVolume::new);
        let (encoder, outcome) = self.encode_impl(
            device,
            queue,
            view,
            frame,
            clear,
            |index| poses.get(index).cloned().unwrap_or(WindowedPose::Shared),
            clip.as_ref(),
        )?;
        queue.submit(Some(encoder.finish()));
        Ok(outcome)
    }
}
