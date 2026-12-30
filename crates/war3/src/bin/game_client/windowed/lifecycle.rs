//! winit 窗口创建、同窗交接与资源释放。

use std::sync::Arc;
use std::time::Instant;

use war3::devchain::backend::{nearest_mode, ModePrefs, ModeRecord};
use war3::render::window_gfx::WindowGfx;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Fullscreen, Window};

use super::{ClientApp, WallCadence, WindowSource};

/// 全屏支试探（E-0139 选择器命中时调用）：主显示器 VideoMode 枚举 →
/// `ModeRecord`（adapter=0 枚举面恒主适配器）→ `nearest_mode` 最近邻匹配
/// （FUN_6f027960 转录）→ 独占全屏。枚举面空/零匹配=结构化回落窗口化
/// （零匹配失败路径=E-0139 adapter 硬谓词同族）。真机实测归 TR-HARNESS。
fn apply_fullscreen(window: &Window, event_loop: &ActiveEventLoop, prefs: &ModePrefs) {
    let Some(monitor) = event_loop.primary_monitor() else {
        println!("FULLSCREEN-FALLBACK reason=no-primary-monitor");
        return;
    };
    let modes: Vec<winit::monitor::VideoModeHandle> = monitor.video_modes().collect();
    let records: Vec<ModeRecord> = modes
        .iter()
        .enumerate()
        .map(|(i, m)| ModeRecord {
            adapter: 0,
            mode_idx: i as u32,
            w: m.size().width,
            h: m.size().height,
            bpp: u32::from(m.bit_depth()),
            freq: m.refresh_rate_millihertz() / 1000,
        })
        .collect();
    match nearest_mode(true, prefs, &records) {
        Some(war3::devchain::backend::ModeChoice::Fullscreen(i)) => {
            let m = &modes[i];
            println!(
                "FULLSCREEN-MODE w={} h={} freq_mhz={} bpp={} record={}",
                m.size().width,
                m.size().height,
                m.refresh_rate_millihertz(),
                m.bit_depth(),
                i
            );
            window.set_fullscreen(Some(Fullscreen::Exclusive(m.clone())));
        }
        _ => println!(
            "FULLSCREEN-FALLBACK reason=no-nearest-match records={}",
            records.len()
        ),
    }
}

impl ApplicationHandler for ClientApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let Some(source) = self.window.take() else {
            return;
        };
        // 窗口化支 CW_USEDEFAULT×4（E-0012）：偏好宽高不经窗口化支初始尺寸。
        // 复用支（经菜单托管交接）：沿用菜单窗口句柄——位置/尺寸/离屏态不变。
        let window: Arc<Window> = match source {
            WindowSource::Create(attrs) => match event_loop.create_window(attrs) {
                Ok(w) => Arc::new(w),
                Err(e) => {
                    self.fail(event_loop, format!("create_window: {e:?}"));
                    return;
                }
            },
            WindowSource::Reuse {
                window: reused,
                cursor_position,
            } => {
                if let Some(position) = cursor_position {
                    self.input.set_cursor_position(position.x, position.y);
                    let (x, y) = (position.x as f32, position.y as f32);
                    self.match_menu.set_cursor_position(x, y);
                    self.mouse_pan.on_cursor_moved(x, y);
                }
                println!(
                    "WINDOW-REUSED w={} h={} (经在窗菜单相位交接：同一事件循环同一窗口，E-0012/E-0139 同窗同模式)",
                    reused.inner_size().width,
                    reused.inner_size().height
                );
                reused
            }
        };
        // 窗口化支 CW_USEDEFAULT×4（E-0012）：偏好宽高不经窗口化支初始尺寸。
        // 全屏支（E-0139 选择器命中）：VideoMode 枚举→最近邻匹配→独占全屏
        // （真机验证归 TR-HARNESS；枚举面空/零匹配=结构化回落窗口化）。
        if let Some(prefs) = self.mode_prefs.clone() {
            apply_fullscreen(&window, event_loop, &prefs);
        }
        match WindowGfx::new(window, "game-client-device") {
            Ok(mut gfx) => {
                let size = gfx.window.inner_size();
                gfx.configure(size.width, size.height);
                self.hud.resize_viewport(size.width, size.height);
                self.adapter_label = format!("{:?}", gfx.info);
                self.started.get_or_insert_with(Instant::now);
                self.cadence = WallCadence::new();
                gfx.window.request_redraw();
                self.gfx = Some(gfx);
            }
            Err(e) => self.fail(event_loop, e),
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {}

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        self.handle_window_event(event_loop, window_id, event);
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // 优雅关闭：先落 surface/device（raw handle 依赖窗口存活），再落窗口。
        self.gfx.take();
        self.frame3d.take();
        self.gpu_textures.take();
        self.geoset_gpu.take();
        self.world_gpu.take();
        self.unit_pose.take();
    }
}
