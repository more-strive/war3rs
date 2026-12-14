//! menuflow 在窗·MenuApp 主帧方法（`impl MenuApp` 分文件承载，2026-12-11 自 `window.rs` 外移；
//! 单个 `frame` 方法整段随迁，函数体零改动）。

use super::*;

impl MenuApp {
    pub(super) fn frame(&mut self, el: &ActiveEventLoop) {
        // 墙钟定时器泵（E-0270 事实⑤「消费指引」×E-0170）：主帧循环以真实推进墙钟
        // 弹出 `deadline <= now` 的 CEventTimer；早于画面装配运行，切屏结果当帧生效。
        let now_secs = self.wall_clock_secs();
        self.menu.pump_case_timers(now_secs);
        // 背景 PRE2 粒子偏好应用（E-0326 消费）：只在 Options OK 确认边沿施加
        // （差异检测体语义，E-0272 刀二）；临时编辑与 Cancel 不改变发射率。
        // 控件值源=`ok_values[0x0b]`（Options 装载初值 E-0289⑤ / popup 选择），
        // 缺省回退偏好缓存。
        let particles_ctl = self
            .menu
            .rt
            .ok_values
            .get(&crate::prefs::PARTICLES_PREF_ID)
            .copied()
            .or_else(|| {
                self.menu
                    .rt
                    .prefs
                    .cached_int(crate::prefs::PARTICLES_PREF_ID)
            });
        if let Some(v) = self
            .particles_pref
            .observe(&self.menu.rt.log, particles_ctl)
        {
            if let Some(st) = &mut self.model3d {
                st.renderer.apply_particles_pref(v);
            }
            println!(
                "MENU-PARTICLES-PREF-APPLIED id=0x0b value={v} scale={:.3} (E-0326 消费：Options OK 确认边沿)",
                crate::prefs::particles_scale(v),
            );
        }
        // 本帧背景相机诊断值（--dump-frame 落盘行旁印；工程诊断面——函数级
        // 声明：3D 段与落盘站分属不同作用域）。
        let mut bg_cam_diag: Option<(f32, [f32; 3], [f32; 3], f32, f32, f32)> = None;
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        // 最小化跳帧（winit 最小化报 0×0；0 尺寸 surface 不能附着——直接
        // 不呈现，恢复后 Resized 正常重配再续）。
        let client_size = gfx.window.inner_size();
        if client_size.width == 0 || client_size.height == 0 {
            return;
        }
        let redraw_window = gfx.window.clone();
        let frame = match gfx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                // 最大化/还原/切换显示器时 swapchain 可能先于或滞后于 Resized 过期；
                // 按当前物理客户区尺寸重配表面并同步宿主矩形后请求重绘。
                let (w, h) = clamp_surface_extent(client_size.width, client_size.height);
                let mut config =
                    derive_surface_config(w, h, gfx.format, gfx.present_mode, gfx.alpha_mode);
                config.usage |= wgpu::TextureUsages::COPY_SRC;
                gfx.surface.configure(&gfx.device, &config);
                self.menu.resize_host(w, h);
                redraw_window.request_redraw();
                return;
            }
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        // 离屏合成附着（w45 定谳承载，见字段注记）：内容 pass 全落此处，
        // swapchain 只收单 blit pass。
        let surface_extent = {
            let sz = frame.texture.size();
            [sz.width, sz.height]
        };
        // 确保 UI 宿主矩形与本帧实际 swapchain 物理像素严格同源（防止最大化瞬态尺寸脱节）。
        let cur_host_w = (self.menu.host.c[3] - self.menu.host.c[1]).round() as u32;
        let cur_host_h = (self.menu.host.c[2] - self.menu.host.c[0]).round() as u32;
        if cur_host_w != surface_extent[0] || cur_host_h != surface_extent[1] {
            self.menu.resize_host(surface_extent[0], surface_extent[1]);
        }
        if self
            .compose
            .as_ref()
            .is_none_or(|(_, ext)| *ext != surface_extent)
        {
            let tex = gfx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("menuflow-compose"),
                size: wgpu::Extent3d {
                    width: surface_extent[0],
                    height: surface_extent[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            self.compose = Some((tex, surface_extent));
        }
        // w48：UI 独立附着+终合成附着（同尺寸同格式；见字段注记）。
        for slot in [&mut self.ui_target, &mut self.final_tex] {
            if slot.as_ref().is_none_or(|(_, ext)| *ext != surface_extent) {
                let tex = gfx.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("menuflow-ui-target"),
                    size: wgpu::Extent3d {
                        width: surface_extent[0],
                        height: surface_extent[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                *slot = Some((tex, surface_extent));
            }
        }
        let compose_tex = self.compose.as_ref().expect("上行刚建").0.clone();
        let compose_view = compose_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let ui_tex = self.ui_target.as_ref().expect("上行刚建").0.clone();
        let ui_tex_view = ui_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let final_tex = self.final_tex.as_ref().expect("上行刚建").0.clone();
        let mut encoder = gfx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("menuflow-frame"),
            });
        // 绘制序（E-0233③，目标=离屏合成附着）：清屏 0xff000000〔黑不透明〕
        // →〔三层精灵帧背景=Background 层模型面〕→帧树 quads（按钮面/边框/
        // 文字）→单 blit pass 上屏。
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("menuflow-clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &compose_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        // 屏 1 `CLoading` 装载屏 3D 精灵路（LOADING-SCREEN-W R242，E-0165 增补事实③＋
        // E-0238 事实①②③＋E-0304 事实㊳）：`LoadingBackground` 铺满 UI 正交域 [0,0.8]×[0,0.6]，
        // `LoadingBar` 按 FDF `SetPoint BOTTOMLEFT 0.0, 0.0025` 叠加，每帧经 `LoadingProgress`
        // 推进 `LoadBar.mdx` `Birth` 序列（KGSC 缩放轨）。屏 1 不绘制主菜单 3D 背景与角层。
        let on_loading_screen =
            self.menu.rt.mgr.current == Some(1) && self.menu.loading_visual.is_some();
        if on_loading_screen {
            let fmt = wgpu::TextureFormat::Rgba8Unorm;
            let extent = surface_extent;
            let now_ms: u32 = self
                .started
                .map(|s| s.elapsed().as_millis() as u32)
                .unwrap_or(0);
            if let Some(vis) = self.menu.loading_visual.as_mut() {
                let epoch = vis.asset_epoch;
                let placeholder = crate::render::SceneCamera {
                    eye: [0.0, 0.0, 499.0],
                    at: [0.0, 0.0, 0.0],
                    fov: 0.54,
                    near: 1.0,
                    far: 500.0,
                };
                // 1) LoadingBackground (+0x188)
                if let Some(bg) = vis.background.as_ref() {
                    let need_bg = match &self.loading_bg_3d {
                        Some((ep, st)) => *ep != epoch || st.format != fmt || st.extent != extent,
                        None => true,
                    };
                    if need_bg {
                        let mut renderer = crate::render::Model3dRenderer::with_menu_skeleton(
                            &gfx.device,
                            &gfx.queue,
                            fmt,
                            &bg.mesh,
                            &placeholder,
                            &bg.textures,
                            bg.skeleton.clone(),
                            bg.vertex_nodes.clone(),
                        );
                        let ortho = crate::render::ndc_z_unit_range(&crate::render::ortho_e0233(
                            0.0, 0.8, 0.0, 0.6, 500.0, -500.0,
                        ));
                        renderer.set_view_proj(&ortho, 1.0, 2.0);
                        let depth = gfx.device.create_texture(&wgpu::TextureDescriptor {
                            label: Some("menuflow-loading-bg-depth"),
                            size: wgpu::Extent3d {
                                width: extent[0],
                                height: extent[1],
                                depth_or_array_layers: 1,
                            },
                            mip_level_count: 1,
                            sample_count: 1,
                            dimension: wgpu::TextureDimension::D2,
                            format: wgpu::TextureFormat::Depth24Plus,
                            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                            view_formats: &[],
                        });
                        self.loading_bg_3d = Some((
                            epoch,
                            Model3dState::new(fmt, extent, renderer, depth, now_ms, 0, None, 0),
                        ));
                    }
                    if let Some((_, st)) = self.loading_bg_3d.as_mut() {
                        st.renderer.render_animated_in_sequence(0, &[]);
                        let dv = st
                            .depth
                            .create_view(&wgpu::TextureViewDescriptor::default());
                        st.renderer.render(&mut encoder, &compose_view, &dv);
                    }
                }
                // 2) LoadingBar (+0x18c) —— E-0238 补间推进 Birth 序列
                if let Some(bar) = vis.bar.as_ref() {
                    let need_bar = match &self.loading_bar_3d {
                        Some((ep, st)) => *ep != epoch || st.format != fmt || st.extent != extent,
                        None => true,
                    };
                    if need_bar {
                        let mut renderer = crate::render::Model3dRenderer::with_menu_skeleton(
                            &gfx.device,
                            &gfx.queue,
                            fmt,
                            &bar.mesh,
                            &placeholder,
                            &bar.textures,
                            bar.skeleton.clone(),
                            bar.vertex_nodes.clone(),
                        );
                        let y_off = super::super::loading_visual::LOADING_BAR_OFFSET_Y_UI;
                        let ortho = crate::render::ndc_z_unit_range(&crate::render::ortho_e0233(
                            0.0,
                            0.8,
                            -y_off,
                            0.6 - y_off,
                            500.0,
                            -500.0,
                        ));
                        renderer.set_view_proj(&ortho, 1.0, 2.0);
                        let depth = gfx.device.create_texture(&wgpu::TextureDescriptor {
                            label: Some("menuflow-loading-bar-depth"),
                            size: wgpu::Extent3d {
                                width: extent[0],
                                height: extent[1],
                                depth_or_array_layers: 1,
                            },
                            mip_level_count: 1,
                            sample_count: 1,
                            dimension: wgpu::TextureDimension::D2,
                            format: wgpu::TextureFormat::Depth24Plus,
                            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                            view_formats: &[],
                        });
                        self.loading_bar_3d = Some((
                            epoch,
                            Model3dState::new(fmt, extent, renderer, depth, now_ms, 0, None, 0),
                        ));
                    }
                    let bar_ms = vis.step_bar_frame_ms();
                    if let Some((_, st)) = self.loading_bar_3d.as_mut() {
                        st.renderer.render_animated_in_sequence(bar_ms, &[]);
                        let dv = st
                            .depth
                            .create_view(&wgpu::TextureViewDescriptor::default());
                        st.renderer.render(&mut encoder, &compose_view, &dv);
                    }
                }
            }
        }
        // 背景三层（全部胶合屏；E-0233 第 70 轮增补节事实⑤——原版构造后常显、SetScreen 不改；
        // 屏 1 由上方 `LoadingBackground`/`LoadingBar` 精灵接管）。
        let show_model = !on_loading_screen && model_bg_layers_visible(self.menu.rt.mgr.current);
        if show_model && self.menu.model_bg.is_some() {
            // 全局帧钟（E-0302 事实⑤：呈现环每帧写一次）：本帧毫秒值，背景与角层
            // 各模型实例的序列钟共用（未绘制的帧不推进＝引擎经绘制路径推进）。
            let now_ms: u32 = self
                .started
                .map(|s| s.elapsed().as_millis() as u32)
                .unwrap_or(0);
            // 内容侧格式恒 Rgba8Unorm（合成附着）；尺寸跟合成附着。
            let fmt = wgpu::TextureFormat::Rgba8Unorm;
            let extent = surface_extent;
            let need = match &self.model3d {
                Some(st) => st.format != fmt || st.extent != extent,
                None => true,
            };
            if need {
                let mesh = self
                    .menu
                    .model_mesh
                    .as_ref()
                    .expect("model_mesh 与 model_bg 同生（装配段成对建立）");
                let cam = match self.menu.model_bg.as_ref().unwrap().cameras.first() {
                    Some(c) => crate::render::SceneCamera::from_first(c),
                    None => crate::render::SceneCamera {
                        eye: [0.0, -1000.0, 400.0],
                        at: [0.0, 0.0, 0.0],
                        fov: 0.54,
                        near: 1.0,
                        far: 35000.0,
                    },
                };
                let mut renderer = crate::render::Model3dRenderer::with_menu_skeleton(
                    &gfx.device,
                    &gfx.queue,
                    fmt,
                    mesh,
                    &cam,
                    &self.menu.model_textures,
                    self.menu.model_skeleton.clone(),
                    self.menu.model_vertex_nodes.clone(),
                );
                // 提交带刷新序（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；2026-11-28 M2 追刀⑥）：原版背景模型
                // 走提交带——刷新时先画逐趟带件（混合档 <2）再画距离带件（加色等）。只给背景渲染器开启；
                // 角层模型的带路径未证，保持登记序。带内序（逐趟带比较器主键＝纹理对象指针）未承载。
                renderer.set_queue_bands(true);
                // E-0304 增补四契约 v4：背景模型批光照＋雾（只给背景渲染器——角层带路径与对局实体路径未证）。
                // 灯表＝模型 LITE（菜单构造建表）；雾＝`UI\MiscData.txt` `[MenuZFog]` 第 SPRITE_LAYER_VERSION 组
                // （装配期读入；档缺席＝有灯无雾）。逐部件光照/雾门按渲染态记录旗（加色件与 Unfogged 件关雾）。
                renderer.set_scene_shading(self.menu.model_fog);
                // E-0322 C4：挂载背景模型 PRE2 粒子系统（与模型几何集共享深度缓冲）。
                if let Some(p2) = &self.menu.model_particles2 {
                    renderer.attach_particles2(p2.clone(), &self.menu.model_particle2_textures);
                }
                // E-0326 消费：首挂/重建按最近确认档恢复（None=从未应用，保持全局初值 1.0f）。
                if let Some(v) = self.particles_pref.applied() {
                    renderer.apply_particles_pref(v);
                }
                let depth = gfx.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("menuflow-model3d-depth"),
                    size: wgpu::Extent3d {
                        width: extent[0],
                        height: extent[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Depth24Plus,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                });
                let prev_clock = self.model3d.as_ref().and_then(|st| st.clock.clone());
                let is_fresh = prev_clock.is_none();
                // 建态含序列钟 Reset（同帧首推进 dt=0）与构造期初始姿态；重建
                // 沿用旧钟（重配不重置动画）。背景恒 SEQS[0]（E-0302 裁定范围）。
                let mut st = Model3dState::new(
                    fmt,
                    extent,
                    renderer,
                    depth,
                    now_ms,
                    self.time_offset_ms,
                    prev_clock,
                    0,
                );
                // 若诊断期指定 `--time-offset > 0`，按固定 50ms 步长预热粒子至目标稳态时刻
                // （最多预热 10s，覆盖菜单最长粒子寿命 6–8s；默认 offset=0 不预热、首帧 dt=0 不变）。
                if is_fresh && self.time_offset_ms > 0 && st.renderer.particles2().is_some() {
                    let warm_ms = self.time_offset_ms.min(10_000);
                    let start_phase = self.time_offset_ms - warm_ms;
                    if let Some(span) = st.renderer.sequence_span() {
                        let mut wclock = crate::render::SeqClock::reset_at_phase_with_globals(
                            span,
                            0,
                            start_phase,
                            st.renderer.global_sequences(),
                        );
                        let cam_node = self.menu.model_bg.as_ref().and_then(|m| m.cameras.first());
                        let step_ms = 50i64;
                        let mut elapsed = 0i64;
                        while elapsed < warm_ms {
                            let step = (warm_ms - elapsed).min(step_ms);
                            elapsed += step;
                            let s = wclock.advance(elapsed);
                            if let Some(cn) = cam_node {
                                let (c, _) = crate::render::SceneCamera::animated_from(
                                    cn,
                                    s.t_abs_ms as f32,
                                );
                                st.renderer
                                    .set_facing(crate::render::anima::Facing::camera(c.eye, c.at));
                            }
                            st.renderer
                                .render_animated_in_sequence(s.frame_ms, wclock.global_times());
                            st.renderer.step_particles2_cpu(step as f32 * 0.001);
                        }
                    }
                }
                self.model3d = Some(st);
            }
            // 本帧背景相机诊断值（--dump-frame 落盘行旁印；工程诊断面）。
            let layer_vis = self
                .corner_orch
                .as_ref()
                .map(|o| o.layer_visible())
                .unwrap_or([true, true, true]);
            if layer_vis[crate::menuflow::cornerseq::LAYER_BACKGROUND as usize] {
                if let Some(st) = &mut self.model3d {
                    // 动画时刻（E-0302 时钟契约）：序列钟推进一帧——`(帧内时间,
                    // 区间起点＋帧内时间)`；首帧 dt=0，`--time-offset`=序列钟初相。
                    // 相机键轨与骨架轨吃同一绝对轴时刻，采样时刻恒在 SEQS[0] 内
                    // （菜单态恒 Stand，E-0302 事实④）；骨架轨经 E-0302 第 57 轮采样核
                    // （逐序列键范围＋全局序列累加钟，同帧 delta 同步推进）；相机键轨沿旧整轨
                    // 采样——引擎运行期采样路见 E-0302 第 59 轮事实㉒（`FUN_6f77d460` 是 TXAN
                    // 旋转轨采样体、非相机轨；带渲染路逐相机体 `FUN_6f77cdd0` 体级未对拍＝第 62 轮
                    // 未决 13），Stand 内现行承载与引擎逐时刻等价（同档 K 节语料对合）；无 SEQS
                    // 的模型走旧裸时间承载。
                    let (t, t_abs) = st.advance_anim(now_ms, self.time_offset_ms as f32);
                    // 背景相机键轨逐帧采样（E-0276 相机面消费·w30 刀8：KCTR/
                    // KTTR 经 [`SceneCamera::animated_from`]——MainMenu3d/
                    // _exp 相机轨锚 lt1×13/14+lt3×32；零相机模型不进此面）。
                    // E-0295⑦ 勘正注记：原版背景相机支（FUN_6f76f9b0）=
                    // FUN_6f190160→FUN_6f190210 相机透视装配——**背景投影=透视
                    // ×相机基**；「背景正交×相机复合」候选就此撤回。**w46 消费
                    // 刀**：fov 修正式已接线（set_camera→bg_camera_mvp_e0295——
                    // 公式面 E-0297⑤+fov 单位域 E-0297⑱ 双闭；旧注「未决③」
                    // 随 w42 收口作废）。
                    if let Some(cam_node) =
                        self.menu.model_bg.as_ref().and_then(|m| m.cameras.first())
                    {
                        let (cam, _face) =
                            crate::render::SceneCamera::animated_from(cam_node, t_abs as f32);
                        // aspect=本帧 surface 宽/高（E-0295⑮ 帧 rect 运行期值
                        // ——2026-12-04 拉伸跟随：旧恒 800/600 致背景 3D 在
                        // 非 4:3 窗口下不随窗口缩放〔与 FDF 域分叉〕）。
                        st.renderer
                            .set_camera(&cam, extent[0] as f32 / extent[1] as f32);
                        // 看板参考向量（E-0302 第 59 轮修订契约 9、第 62 轮增补 9）：引擎每帧取同一相机对象的
                        // 轨 #7／#8 之差（模型根空间）；产品以本帧相机对（eye／at）交入，`c＝normalize(at−eye)`。
                        st.renderer
                            .set_facing(crate::render::anima::Facing::camera(cam.eye, cam.at));
                        bg_cam_diag = Some((t as f32, cam.eye, cam.at, cam.fov, cam.near, cam.far));
                    } else {
                        // 无 CAMS 的背景模型：缺省参考向量 (0,0,−1)（第 62 轮事实㉘）。
                        st.renderer
                            .set_facing(crate::render::anima::Facing::no_camera());
                    }
                    let dt_secs = st.particle_dt_secs(now_ms);
                    st.render_animated(t);
                    st.renderer.step_particles2(dt_secs);
                    let dv = st
                        .depth
                        .create_view(&wgpu::TextureViewDescriptor::default());
                    st.renderer.render(&mut encoder, &compose_view, &dv);
                }
            }
            // 角层模型带（E-0277 C 级绘制序第二段：Background→角层→帧树；
            // 深度共享面未证——每层独立 depth=工程承载注记，不冒充已证序）。
            let fmt = wgpu::TextureFormat::Rgba8Unorm;
            let extent = surface_extent;
            let need_rebuild = self.corner3d.len() != self.menu.corner_models.len()
                || self
                    .corner3d
                    .iter()
                    .zip(self.menu.corner_models.iter())
                    .any(|((_, st), _)| st.format != fmt || st.extent != extent);
            if need_rebuild {
                // 重建前的序列钟（层序与区间不变即沿用——重配不重置动画）。
                let prev_clocks: Vec<Option<crate::render::SeqClock>> = self
                    .corner3d
                    .iter()
                    .map(|(_, st)| st.clock.clone())
                    .collect();
                self.corner3d.clear();
                for (cm_index, cm) in self.menu.corner_models.iter().enumerate() {
                    // 角层=b_band 层正交路（E-0233① 收口：band 帧矩形=
                    // SetAllPoints 满屏+E-0216④ 层遍历——**2026-12-01 E-0306
                    // 勘误落定（M9 消费刀已改述）**：角层坐标域＝屏矩形 UI 域
                    // x∈[0,0.8]、y∈[0,0.6]（事实②：G[01] x∈[0.785,0.800] 贴
                    // 屏幕右缘；旧注「authored x/y∈[0,1] 归一化域+
                    // ortho(0,1,0,1,0,500)」作废——e0233 消费注记四勘误落定）；
                    // z 行＝引擎帧站投影 `ortho(0,0.8,0,0.6,500,−500)`（NDC
                    // z=−z/500、模型 z≈498 最近——E-0304 增补六 事实㊳；合成站
                    // (rect,0,500) 被帧站覆盖）＋`ndc_z_unit_range`（wgpu [0,1]
                    // 裁剪体适配，bg 路同面注记）。构造相机仅占位（ortho 随即
                    // 覆写 uniform）。
                    let placeholder = crate::render::SceneCamera {
                        eye: [0.0, 0.0, 499.0],
                        at: [0.0, 0.0, 0.0],
                        fov: 0.54,
                        near: 1.0,
                        far: 500.0,
                    };
                    let mut renderer = crate::render::Model3dRenderer::with_menu_skeleton(
                        &gfx.device,
                        &gfx.queue,
                        fmt,
                        &cm.mesh,
                        &placeholder,
                        &cm.textures,
                        cm.skeleton.clone(),
                        cm.vertex_nodes.clone(),
                    );
                    let band_ortho = crate::render::ndc_z_unit_range(&crate::render::ortho_e0233(
                        0.0, 0.8, 0.0, 0.6, 500.0, -500.0,
                    ));
                    renderer.set_view_proj(&band_ortho, 1.0, 2.0);
                    println!(
                        "CORNER-ORTHO layer={} z=[500,-500]→NDC−z/500 domain=[0,0.8]x[0,0.6] UI (E-0306 契约 5＋E-0304 事实㊳ 帧站 z 行＋E-0233 勘误落定；tone=E-0274③ 调制恒等缺省承载)",
                        cm.layer.base_name()
                    );
                    let depth = gfx.device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("menuflow-corner3d-depth"),
                        size: wgpu::Extent3d {
                            width: extent[0],
                            height: extent[1],
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Depth24Plus,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    });
                    // 建态含序列钟 Reset（同帧首推进 dt=0）与构造期初始姿态；
                    // 构造期活动序列＝按屏序列编排器的当前队头（E-0306 M12——
                    // 装载请求 Stand 或既有队列态；重建不重置队列面）。
                    let layer_id = if cm_index == 0 {
                        crate::menuflow::cornerseq::LAYER_TOP_LEFT
                    } else {
                        crate::menuflow::cornerseq::LAYER_TOP_RIGHT
                    };
                    let initial_seq = self
                        .corner_orch
                        .as_ref()
                        .and_then(|o| o.current_seq(layer_id))
                        .unwrap_or(0);
                    self.corner3d.push((
                        cm.layer,
                        Model3dState::new(
                            fmt,
                            extent,
                            renderer,
                            depth,
                            now_ms,
                            self.time_offset_ms,
                            prev_clocks.get(cm_index).cloned().flatten(),
                            initial_seq,
                        ),
                    ));
                }
            }
            // 全非联机 8 屏角层序列每帧同步（E-0306 增补二 M12 消费刀）：
            // ① 8 屏入场/离开 Campaign 升角层；② Options Tab / MainMenu RealmSel 子面板沿；
            // ③ 队头播完接续推进与 CGlueMgr 接续门检查。
            let corner_actions = if let Some(orch) = self.corner_orch.as_mut() {
                let ended = [
                    self.corner3d
                        .first()
                        .and_then(|(_, st)| st.clock.as_ref().map(|c| c.ended()))
                        .unwrap_or(false),
                    self.corner3d
                        .get(1)
                        .and_then(|(_, st)| st.clock.as_ref().map(|c| c.ended()))
                        .unwrap_or(false),
                ];
                let options_tab = self.menu.rt.tab_seq.selected_tab;
                let realm_visible =
                    !crate::glue::evtrt::realmselect::is_hidden(&self.menu.rt.mgr.arena)
                        .unwrap_or(true);
                let (actions, _fired) = orch.frame_sync_window(
                    &mut self.menu.rt.mgr,
                    options_tab,
                    realm_visible,
                    ended,
                );
                actions
            } else {
                [
                    crate::menuflow::cornerseq::FrameAction::Keep,
                    crate::menuflow::cornerseq::FrameAction::Keep,
                ]
            };
            let layer_vis = self
                .corner_orch
                .as_ref()
                .map(|o| o.layer_visible())
                .unwrap_or([true, true, true]);
            for (cm_index, (_, st)) in self.corner3d.iter_mut().enumerate() {
                if let Some(crate::menuflow::cornerseq::FrameAction::Switch(next)) =
                    corner_actions.get(cm_index).copied()
                {
                    st.switch_sequence(next, i64::from(now_ms));
                }
                let vis_slot = if cm_index == 0 {
                    crate::menuflow::cornerseq::LAYER_TOP_LEFT as usize
                } else {
                    crate::menuflow::cornerseq::LAYER_TOP_RIGHT as usize
                };
                if !layer_vis[vis_slot] {
                    continue;
                }
                // 动画时刻（E-0302）：各角层模型实例各持序列钟，与背景共用本帧帧钟。
                // 看板参考向量：角层模型无 CAMS ⇒ 构造缺省 (0,0,−1)（第 62 轮事实㉘；语料角层无位组／
                // 0x40 旗标节点，本项对画面无影响）。
                let (t, _) = st.advance_anim(now_ms, self.time_offset_ms as f32);
                st.render_animated(t);
                let dv = st
                    .depth
                    .create_view(&wgpu::TextureViewDescriptor::default());
                st.renderer.render(&mut encoder, &compose_view, &dv);
            }
        }
        // 呈现载体=REFRESH-FRAME 合成物（当前屏+弹窗层合并）。
        if let Some(frame_vis) = self.menu.frame.as_ref() {
            if self.tex_epoch != self.menu.visual_epoch || self.tex_cache.is_none() {
                let texs: Vec<wgpu::Texture> = frame_vis
                    .payloads
                    .iter()
                    .map(|(w, h, p)| {
                        upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                    })
                    .collect();
                self.tex_cache = Some(texs);
                self.tex_epoch = self.menu.visual_epoch;
            }
            // UI 直绘目标=**独立附着**（w48 定谳架构：UI pass 不画进 3D
            // 已画过的 compose——透明清屏进 ui_tex，等价已验证稳定的
            // render_list_to_rgba8 面）。
            let ui = self.ui.get_or_insert_with(|| {
                GpuUiRenderer::new(&gfx.device, &gfx.queue, wgpu::TextureFormat::Rgba8Unorm)
            });
            // 纹理 epoch 边界（E-0216 刀D）：REFRESH-FRAME 推进即 bump——
            // GpuUiRenderer 纹理缓存按 epoch 失效重建。
            ui.set_texture_epoch(self.menu.visual_epoch);
            // 提交带审计行（E-0234）。
            const FINISH_GATE_FLAG_504_20: bool = false;
            let audit = submit_audit_e0234(&frame_vis.list, FINISH_GATE_FLAG_504_20);
            let cur = self.menu.rt.mgr.current.map(|c| c as u32);
            println!(
                "SUBMIT-AUDIT screen={} quads={} textures={} runs={} draws={} prims={} calls={} gl-finish-gate={} texture-epoch={:?}",
                cur.map(|n| n.to_string()).unwrap_or_else(|| "-".into()),
                frame_vis.list.quads.len(),
                frame_vis.list.textures.len(),
                audit.runs.len(),
                audit.stats.draw_acc_05c,
                audit.stats.prims_acc_060,
                audit.stats.calls_064,
                if FINISH_GATE_FLAG_504_20 {
                    "closed"
                } else {
                    "open"
                },
                ui.texture_epoch(),
            );
            let texs = self.tex_cache.as_ref().expect("上行刚建");
            if let Err(e) = ui.render_list_to_view(
                &gfx.device,
                &gfx.queue,
                &mut encoder,
                &ui_tex_view,
                &frame_vis.list,
                texs,
                Some(wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                }),
                MAX_QUADS_PER_BATCH,
            ) {
                println!("GPU-FAILED stage=content kind=gpu-ui-direct detail={e:?}");
                self.error = true;
                el.exit();
                return;
            }
        }
        // 终合成（w48 架构）：final = compose（不透明 blit）→ ui_tex（预乘
        // blit——UI 在透明清屏内已按 (SrcAlpha, OneMinus_SRC_ALPHA) 混合=α
        // 预乘形，(One, OneMinusSrcAlpha) 合成=与直接画底代数等价）。
        {
            let final_view = final_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let blit_opaque = crate::render::BlitPipeline::new(
                &gfx.device,
                &gfx.queue,
                wgpu::TextureFormat::Rgba8Unorm,
            );
            self.blit_premult.get_or_insert_with(|| {
                crate::render::BlitPipeline::with_blend(
                    &gfx.device,
                    &gfx.queue,
                    wgpu::TextureFormat::Rgba8Unorm,
                )
            });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("menuflow-final-3d"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &final_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                blit_opaque.blit_into_pass(&gfx.device, &compose_tex, &mut pass);
            }
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("menuflow-final-ui"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &final_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                self.blit_premult
                    .as_ref()
                    .expect("上行刚建")
                    .blit_into_pass(&gfx.device, &ui_tex, &mut pass);
            }
        }
        // 上屏（w45 定谳承载）：**终合成附着**经单 blit pass 落 swapchain——
        // swapchain 每帧只过一个 pass。blit 管线按 surface 格式缓存。
        let surface_format = view.texture().format();
        if self.blit.as_ref().is_none_or(|(f, _)| *f != surface_format) {
            self.blit = Some((
                surface_format,
                crate::render::BlitPipeline::new(&gfx.device, &gfx.queue, surface_format),
            ));
        }
        let mut blit_enc = encoder;
        {
            let mut pass = blit_enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("menuflow-present-blit"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.blit.as_ref().expect("上行刚建").1.blit_into_pass(
                &gfx.device,
                &final_tex,
                &mut pass,
            );
        }
        gfx.queue.submit([blit_enc.finish()]);
        // --dump-frame：逐屏首帧呈现纹理回读落盘（工程诊断面；首帧锚不变）。
        // 落盘行旁印本帧动画 t 与背景相机实值（--time-offset 对拍判读用）。
        if let Some(path) = self.dump_frame.clone() {
            let screen = self.menu.rt.mgr.current.unwrap_or(u8::MAX);
            if self.dumped_screens.insert(screen) {
                dump_frame_to(&gfx.device, &gfx.queue, &view, &format!("{path}.s{screen}"));
                if let Some((t, eye, at, fov, near, far)) = bg_cam_diag {
                    println!(
                        "DUMP-CAM t={:.1}ms eye=({:.2},{:.2},{:.2}) at=({:.2},{:.2},{:.2}) fov={:.5} near={:.1} far={:.1}",
                        t, eye[0], eye[1], eye[2], at[0], at[1], at[2], fov, near, far
                    );
                }
            }
        }
        drop(view);
        gfx.queue.present(frame);
        // 呈现后排空（w45 定谳实证面）：每帧 present 后 Wait 排空——本机
        // Intel Arc/Vulkan 无排空样本呈现内容数秒后衰减（late-check 离屏
        // 复渲染 beige 20199→1；tex 逐纹理审计对照=带排空运行纹理全程
        // 可采）；与「离屏合成+单 blit 上屏」叠加后 5/5 全程稳定。60fps
        // 呈现循环成本可承受（菜单相位空闲占比高）。
        let _ = gfx.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
        self.presented += 1;
        // 局域网网络泵（E-0325 增补一 C7）：每帧非阻塞轮询 UDP 发现与 TCP 大厅同步。
        self.menu.pump_lan_net();
        // FPS 帧（用户裁定 2026-11-20：原版 1.27.0.52240 菜单默认左下角显示
        // FPS——窗口层每秒更新文本并驱动 refresh，帧发射在 refresh() 单源；
        // 控制台行=同刻结构化记录）。
        {
            let now = Instant::now();
            let fire = match self.fps_report {
                None => true,
                Some((t, _)) => now.duration_since(t).as_millis() >= 1000,
            };
            if fire {
                if let Some((t, n0)) = self.fps_report.replace((now, self.presented)) {
                    let dt = now.duration_since(t).as_secs_f64();
                    if dt > 0.0 {
                        let rate = (self.presented - n0) as f64 / dt;
                        self.menu.fps_text = Some(format!("FPS: {rate:.0}"));
                        self.menu.refresh();
                        println!("FPS rate={rate:.1} presented={}", self.presented);
                    }
                }
            }
        }
        // Play 交接（E-0229 面2⑧ 启动体尾=世界启动面）：退出链/预算恒为终止
        // 条件；交接在案＝非托管形的终止条件／托管形的装载屏停留（DOTA-START-W
        // 2026-12-12，菜单台账 R202；E-0338 G3-4 内联泵门帧维持的产品承载）。
        // 托管形下宿主取走交接载荷后 `handoff_hold` 位保持——停留持续到相位切换。
        let exit_now = self.exit_requested || self.menu.exit_requested;
        match frame_exit_decision(
            self.hosted,
            exit_now,
            self.budget_hit(),
            self.menu.play_handoff.is_some() || self.handoff_hold,
        ) {
            FrameExit::Exit => {
                self.exit_requested = true;
                el.exit();
            }
            FrameExit::Hold => {
                self.handoff_hold = true;
                // 装载屏停留泵（E-0271④ case1/case2＋E-0287 增补二 事实⑮；
                // `now`＝墙钟秒，与 `+0x1ec` 同域）。世界装配由宿主在停留期
                // 分阶段执行并喂入 E-0238 时间片，完成后置 `world_ready`。
                if self.menu.loading_hold_on_screen() {
                    self.loading_frames_presented += 1;
                    let step =
                        self.loading_hold
                            .pump(&mut self.menu, now_secs as f32, self.world_ready);
                    if self.last_hold_step != Some(step) {
                        self.last_hold_step = Some(step);
                        let world_ready = self.world_ready;
                        println!(
                            "LOADING-HOLD step={step:?} world_ready={world_ready} now={now_secs:.3} (E-0271④／EV2 事实⑮；E-0338 G3-4 内联泵门)"
                        );
                    }
                }
                redraw_window.request_redraw();
            }
            FrameExit::Continue => redraw_window.request_redraw(),
        }
    }
}
