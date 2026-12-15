//! 菜单、装载页和对局共用的在窗呈现路径。窗口交接复用句柄，各相位独立创建设备。
//! E-0012 / E-0139 为窗口与模式背景，E-0338 G3-4 的装载期重绘由调用方驱动。
//! 表面恢复是 wgpu 工程处理，不改变游戏装载门或推断原版设备恢复时序。

use std::sync::Arc;

use winit::window::Window;

use super::{derive_present_mode, derive_surface_config, select_adapter_index};

pub struct WindowGfx {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    configured: bool,
    surface: wgpu::Surface<'static>,
    pub format: wgpu::TextureFormat,
    present_mode: wgpu::PresentMode,
    pub alpha_mode: wgpu::CompositeAlphaMode,
    pub info: wgpu::AdapterInfo,
    pub window: Arc<Window>,
}

impl WindowGfx {
    pub fn new(window: Arc<Window>, label: &str) -> Result<Self, String> {
        let instance = crate::render::headless_instance();
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("create_surface: {e:?}"))?;
        // 适配器请求序（w45 窗口呈现缺陷窗定谳：2026-11-20 屏幕直拷+表面回读
        // 双证——WARP（Microsoft Basic Render Driver/Dx12）下呈现表面逐帧含
        // 完整 UI（--dump-frame 400k+ 彩色像素）而屏幕只见陈旧 3D+黑矩形，
        // =WARP→DWM 合成路径缺陷；ADR-0002 §3 的 WARP 确定性契约是**无头
        // 验收面**（「WARP 无头是验收面」，窗口呈现非逐位哈希域），在窗路径
        // 改硬适配器优先（呈现交互面），WARP 降为兜底（无独显机仍可窗）：
        // ①常规请求（硬适配器）→②枚举+select_adapter_index→③WARP 兜底。
        let adapter =
            match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::None,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })) {
                Ok(a) => Some(a),
                Err(_) => {
                    let adapters =
                        pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
                    let infos: Vec<wgpu::AdapterInfo> =
                        adapters.iter().map(|a| a.get_info()).collect();
                    select_adapter_index(&infos)
                        .filter(|&i| adapters[i].is_surface_supported(&surface))
                        .map(|i| adapters[i].clone())
                        .or_else(|| {
                            pollster::block_on(instance.request_adapter(
                                &wgpu::RequestAdapterOptions {
                                    power_preference: wgpu::PowerPreference::None,
                                    force_fallback_adapter: true,
                                    compatible_surface: Some(&surface),
                                    apply_limit_buckets: false,
                                },
                            ))
                            .ok()
                        })
                }
            };
        let adapter = adapter.ok_or_else(|| "no-adapter".to_string())?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some(label),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| format!("request_device: {e:?}"))?;
        let caps = surface.get_capabilities(&adapter);
        // 格式选择（w45 窗口呈现缺陷窗定谳）：**首个非 sRGB 格式优先**——2026-11-20
        // 本机 A/B 四象限实证（屏幕直拷 beige/gold UI 标记 + --dump-frame 表面回读
        // 双证）：Intel Arc 130T/Vulkan 下 sRGB swapchain（Bgra8UnormSrgb=枚举
        // 首列）呈现丢 UI pass 输出（3D 层在、按钮/文字全不可见），加 COPY_SRC
        // usage 或改非 sRGB 格式均恢复——取非 sRGB 为正解（帧缓冲无 gamma=原版
        // 固定管线口径，见 FramePipeline SHADER_FS_SRGB 档注；管线两变体都在，
        // 仅剩 sRGB 格式可用时自动落补偿变体）。
        let (format, present_mode, alpha_mode) = match (
            caps.formats.iter().copied().find(|f| !f.is_srgb()),
            derive_present_mode(&caps.present_modes),
            caps.alpha_modes.first().copied(),
        ) {
            (Some(f), Some(p), Some(a)) => (f, p, a),
            _ => match (
                caps.formats.first().copied(),
                derive_present_mode(&caps.present_modes),
                caps.alpha_modes.first().copied(),
            ) {
                (Some(f), Some(p), Some(a)) => (f, p, a),
                _ => return Err("surface-capability-empty".to_string()),
            },
        };
        Ok(WindowGfx {
            device,
            queue,
            configured: false,
            surface,
            format,
            present_mode,
            alpha_mode,
            info,
            window,
        })
    }

    /// 最小化不提交 1×1 占位配置。交接时若尚未拿到有效尺寸，首个非零帧补配。
    pub fn configure(&mut self, width: u32, height: u32) {
        self.configured = drawable(width, height);
        if !self.configured {
            return;
        }
        let mut config = derive_surface_config(
            width,
            height,
            self.format,
            self.present_mode,
            self.alpha_mode,
        );
        // w45 A/B：Intel Arc/Vulkan 的 UI pass 稳定呈现依赖 COPY_SRC，重配同样保留。
        config.usage |= wgpu::TextureUsages::COPY_SRC;
        self.surface.configure(&self.device, &config);
    }

    /// 暂不可画时不提交、不累计呈帧。重试交还事件循环，不能在同一回调里循环取帧。
    pub fn acquire(&mut self) -> Result<Option<wgpu::SurfaceTexture>, &'static str> {
        let size = self.window.inner_size();
        if !drawable(size.width, size.height) {
            self.configured = false;
            return Ok(None);
        }
        if !self.configured {
            self.configure(size.width, size.height);
        }
        let frame = self.surface.get_current_texture();
        let result = resolve_frame(frame, || self.configure(size.width, size.height))?;
        if result.is_none() {
            self.window.request_redraw();
        }
        Ok(result)
    }
}

fn drawable(width: u32, height: u32) -> bool {
    width != 0 && height != 0
}

fn resolve_frame(
    frame: wgpu::CurrentSurfaceTexture,
    reconfigure: impl FnOnce(),
) -> Result<Option<wgpu::SurfaceTexture>, &'static str> {
    use wgpu::CurrentSurfaceTexture::*;
    match frame {
        Success(frame) | Suboptimal(frame) => Ok(Some(frame)),
        Lost | Outdated => {
            reconfigure();
            Ok(None)
        }
        Timeout | Occluded => Ok(None),
        Validation => Err("surface-acquire-validation"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_extent_waits_for_restore() {
        for (w, h) in [(0, 0), (0, 600), (800, 0)] {
            assert!(!drawable(w, h));
        }
        assert!(drawable(800, 600));
    }

    #[test]
    fn transient_acquire_retries_without_a_present() {
        use wgpu::CurrentSurfaceTexture::*;
        for (status, expected) in [(Lost, 1), (Outdated, 1), (Timeout, 0), (Occluded, 0)] {
            let mut reconfigured = 0;
            let result = resolve_frame(status, || reconfigured += 1);
            assert!(matches!(result, Ok(None)));
            assert_eq!(reconfigured, expected);
        }
    }

    #[test]
    fn validation_is_fatal_not_a_redraw_loop() {
        let result = resolve_frame(wgpu::CurrentSurfaceTexture::Validation, || {
            panic!("reconfigured")
        });
        assert!(matches!(result, Err("surface-acquire-validation")));
    }
}
