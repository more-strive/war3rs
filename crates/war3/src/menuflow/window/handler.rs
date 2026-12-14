//! menuflow 在窗·winit `ApplicationHandler` 事件臂（`impl ApplicationHandler for MenuApp`，
//! 2026-12-11 自 `window.rs` 外移）。

use super::*;

impl ApplicationHandler for MenuApp {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let Some(attrs) = self.attrs.take() else {
            return;
        };
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                println!("GPU-FAILED stage=window kind=create_window detail={e:?}");
                self.error = true;
                el.exit();
                return;
            }
        };
        match window_gfx(window) {
            Ok(gfx) => {
                let init = gfx.window.inner_size();
                let (req_w, req_h) = if init.width > 0 && init.height > 0 {
                    (init.width, init.height)
                } else {
                    (HOST_W.max(1), HOST_H.max(1))
                };
                let (w, h) = clamp_surface_extent(req_w, req_h);
                let mut config =
                    derive_surface_config(w, h, gfx.format, gfx.present_mode, gfx.alpha_mode);
                // COPY_SRC 恒开（w45 窗口呈现缺陷窗定谳）：本机 A/B 实证
                // （Intel Arc 130T/Vulkan，2026-11-20）——swapchain 图像带
                // COPY_SRC usage 时呈现稳定含 UI pass 输出（4/4 屏幕直拷
                // 绿），不带时 sRGB 恒丢 UI（3/3 红）且非 sRGB 亦偶丢（1/3
                // 绿）=usage 集改变驱动呈现同步路径；--dump-frame 回读本需
                // COPY_SRC，恒开即诊断门与呈现共用一配置。
                config.usage |= wgpu::TextureUsages::COPY_SRC;
                gfx.surface.configure(&gfx.device, &config);
                // 宿主域对齐建窗配置（clamp 后值；缺省 800×600 与装配值同——
                // 适配器上限 clamp 场景下布局与渲染域一致，Resized 同源）。
                self.menu.resize_host(w, h);
                self.started.get_or_insert_with(Instant::now);
                self.adapter_label = format!(
                    "{} ({:?}, {:?})",
                    gfx.info.name, gfx.info.device_type, gfx.info.backend
                );
                println!(
                    "WINDOW ok {w}x{h} adapter={} ({:?}, {:?}) surface={:?} alpha-mode={:?}",
                    gfx.info.name,
                    gfx.info.device_type,
                    gfx.info.backend,
                    gfx.format,
                    gfx.alpha_mode
                );
                gfx.window.set_ime_allowed(true);
                gfx.window.request_redraw();
                self.gfx = Some(gfx);
            }
            Err(e) => {
                println!("GPU-FAILED stage=window kind={e}");
                self.error = true;
                el.exit();
            }
        }
    }

    fn suspended(&mut self, _el: &ActiveEventLoop) {}

    fn window_event(
        &mut self,
        el: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let own = self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id);
        if !own {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.exit_requested = true;
                el.exit();
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 {
                    // 最小化报 0×0：不缩到 1×1 也不重排宿主，还原后 Resized 正常恢复。
                    return;
                }
                if let Some(gfx) = self.gfx.as_mut() {
                    let (w, h) = clamp_surface_extent(size.width, size.height);
                    let mut config =
                        derive_surface_config(w, h, gfx.format, gfx.present_mode, gfx.alpha_mode);
                    // COPY_SRC 恒开（w45 定谳注记见 resumed 处；重配两路同源）。
                    config.usage |= wgpu::TextureUsages::COPY_SRC;
                    gfx.surface.configure(&gfx.device, &config);
                    // 深度附着随 surface 尺寸变化在帧路径按 `st.extent != extent` 自动重建，
                    // 保留 `prev_clock` 防止最大化/拉伸重置 3D 菜单动画。
                    // 布局跟随：宿主矩形/鼠标钳制域随客户区物理像素更新并单源按分轴定标
                    // `(W/0.8, H/0.6)` 重走（E-0297 / E-0313）。
                    self.menu.resize_host(w, h);
                    gfx.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                match (code, event.state) {
                    (KeyCode::ShiftLeft | KeyCode::ShiftRight, ElementState::Pressed) => {
                        self.mods.shift = true;
                        return;
                    }
                    (KeyCode::ShiftLeft | KeyCode::ShiftRight, ElementState::Released) => {
                        self.mods.shift = false;
                        return;
                    }
                    (KeyCode::ControlLeft | KeyCode::ControlRight, ElementState::Pressed) => {
                        self.mods.ctrl = true;
                        return;
                    }
                    (KeyCode::ControlLeft | KeyCode::ControlRight, ElementState::Released) => {
                        self.mods.ctrl = false;
                        return;
                    }
                    (KeyCode::AltLeft | KeyCode::AltRight, ElementState::Pressed) => {
                        self.mods.alt = true;
                        return;
                    }
                    (KeyCode::AltLeft | KeyCode::AltRight, ElementState::Released) => {
                        self.mods.alt = false;
                        return;
                    }
                    _ => {}
                }
                if event.state == ElementState::Pressed {
                    let now = self.wall_clock_secs();
                    // 编辑框与文件列表目录上行键必须先于 `vk_of` 导航门分发，
                    // 否则字母/数字/Backspace/方向键会被 `vk_of` 拦截丢弃。
                    // 消费即止；未消费落回下方导航尾（`vk_of`→`feed_face`）。
                    if route_editbox_press(
                        &mut self.menu,
                        now,
                        &self.mods,
                        code,
                        event.text.as_deref(),
                    ) {
                        return;
                    }
                }
                let Some(vk) = vk_of(code) else {
                    if event.state == ElementState::Pressed
                        && self.unrouted_seen.insert(vk_of_unrouted(code))
                    {
                        println!(
                            "UNROUTED-KEY face=unrouted (E-0102 口径：不在库键不造) code={code:?}"
                        );
                    }
                    return;
                };
                if event.state == ElementState::Pressed {
                    let face = evtrt::key_face(vk);
                    self.menu.feed_face(face, &self.mods);
                    if self.menu.exit_requested {
                        self.exit_requested = true;
                        el.exit();
                    }
                }
            }
            WindowEvent::Ime(winit::event::Ime::Commit(text)) => {
                let now = self.wall_clock_secs();
                route_ime_commit(&mut self.menu, now, &text);
            }
            WindowEvent::CursorMoved { position, .. } => {
                // 物理像素=客户域（缺省 800×600、随拉伸=resized_host 更新后的
                // 客户域；引擎坐标=客户域像素——E-0174 D7 读侧；case9 视口钳制
                // 在鼠标面内）。
                mouse::feed_move(
                    &mut self.menu,
                    true,
                    position.x as i32,
                    position.y as i32,
                    false,
                );
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let Some((x, y)) = self.menu.cursor else {
                    println!("MOUSE-REJECT reason=no-cursor-yet (指针未入窗——丢弃)");
                    return;
                };
                let pressed = state == ElementState::Pressed;
                let button = match button {
                    winit::event::MouseButton::Left => HostMouseButton::Left,
                    winit::event::MouseButton::Right => HostMouseButton::Right,
                    winit::event::MouseButton::Middle => HostMouseButton::Middle,
                    winit::event::MouseButton::Other(b) => {
                        println!("MOUSE-REJECT button={b:?} reason=host-unmapped (winit 他键不造)");
                        return;
                    }
                    winit::event::MouseButton::Back => HostMouseButton::X1,
                    winit::event::MouseButton::Forward => HostMouseButton::X2,
                };
                // winit 键事件→归一化（host_mouse_button 掩码门单一源）→
                // 鼠标面（E-0174 路由→E-0244 命中链）。
                let norm = host_mouse_button(button, pressed, x as i32, y as i32);
                let NormalizedInput::MouseButton {
                    mask,
                    pressed,
                    x,
                    y,
                } = norm
                else {
                    unreachable!("host_mouse_button 恒产 MouseButton");
                };
                let now = self.wall_clock_secs();
                self.menu.rt.set_timer_clock(now);
                mouse::feed_button(&mut self.menu, InputOrigin::Winit, mask, pressed, x, y);
                if self.menu.exit_requested {
                    self.exit_requested = true;
                    el.exit();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, dy) => (0.0, dy * 120.0),
                    winit::event::MouseScrollDelta::PixelDelta(p) => (0.0, p.y as f32),
                };
                mouse::feed_wheel(&mut self.menu, x as i32, y as i32);
            }
            WindowEvent::Focused(false) => {
                // WM_ACTIVATE→按钮掩码清（E-0174 D7 已证效果；路由边沿链
                // 同步复位=工程承载注记）。
                mouse::feed_focus_lost(&mut self.menu);
            }
            WindowEvent::RedrawRequested => self.frame(el),
            _ => {}
        }
    }

    fn exiting(&mut self, _el: &ActiveEventLoop) {
        // 优雅关闭：先落 surface/device（raw handle 依赖窗口存活），再落窗口。
        self.ui.take();
        self.model3d.take();
        self.corner3d.clear();
        self.loading_bg_3d.take();
        self.loading_bar_3d.take();
        self.tex_cache = None;
        self.compose = None;
        self.ui_target = None;
        self.final_tex = None;
        self.blit = None;
        self.blit_premult = None;
        self.gfx.take();
    }
}
