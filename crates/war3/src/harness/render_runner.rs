//! E-0107 重建侧真机 [`ScenarioRunner`]：scenario 时间线驱动 render 面
//! （feature = `harness-render`；TR-HARNESS 真机接线刀）。
//!
//! 边界（不伪造清单，2026-11-12）：
//! - 驱动的渲染面 = S0 present(clear) 演示壳（[`crate::render::shell`]）——
//!   重建侧尚无菜单屏内容（S2 帧树渲染未落），帧内容与原版菜单面**必然**
//!   不同；对拍报告如实记录失配，**不构成任何还原度结论**（K2 材料口径）。
//! - 输入时间线只记录驱动回执（`EventRecord`），S0 壳无输入消费面——回执
//!   证明「时间线按墙钟推进」，不证明输入「生效」。
//! - PCM 维度恒空（重建侧无音频面）：schema 缺席 = 如实记录缺席，
//!   `diff_pcm` 对空侧按「双侧非空才可比」语义产出报告。
//! - 帧哈希来源 = 离屏同构回读（同一 [`CLEAR_COLOR`] 清屏 pass 渲染到
//!   RENDER_ATTACHMENT|COPY_SRC 离屏纹理后 CPU 回读），**非 surface 像素
//!   截取**（wgpu surface 纹理无 COPY_SRC 保证）；与呈现帧同 pass 语义，
//!   差异=离屏/换链，登记为观察边界。
//! - 窗口 0×0（最小化）时不产帧哈希——e0107 ⑤「0×0 空哈希流」坑位沿守。

use std::sync::Arc;
use std::time::Instant;

use sha2::{Digest, Sha256};

use super::driver::{
    expand_timeline, timeline_end_ms, HarnessError, ScenarioRunner, TimelineEvent,
};
use super::scenario::Scenario;
use super::schema::{json_object, CaptureBundle, EventPayload, EventRecord, FrameHash};
use crate::harness::json::JsonValue;
use crate::prefs::RuntimePreferences;
use crate::render::params::{
    derive_surface_config, derive_window_plan, read_display_truth, WindowMode,
};
use crate::render::present::{LoopCommand, LoopEvent, PresentLoop};
use crate::render::shell::{Gfx, ShellError, CLEAR_COLOR};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

/// 重建侧 runner 配置。
#[derive(Debug, Clone)]
pub struct RenderRunnerConfig {
    /// 窗口分支（开发壳工位选择，非原版默认分支声明）。
    pub mode: WindowMode,
    /// 末事件后的收尾捕获窗毫秒（对齐 recorder `--tail-ms` 语义）。
    pub tail_ms: u64,
    /// 帧哈希最小间隔毫秒（离屏回读有停顿成本，按 recorder 有效采样节奏
    /// ~200ms 取缺省；0 = 每呈现帧都哈希）。
    pub hash_interval_ms: u64,
}

impl Default for RenderRunnerConfig {
    fn default() -> Self {
        RenderRunnerConfig {
            mode: WindowMode::Windowed,
            tail_ms: 3000,
            hash_interval_ms: 200,
        }
    }
}

/// 重建侧真机 runner（S0 演示壳驱动）。
#[derive(Debug, Clone, Default)]
pub struct RenderRunner {
    pub config: RenderRunnerConfig,
}

impl ScenarioRunner for RenderRunner {
    fn side(&self) -> &'static str {
        "rebuild-s0-shell"
    }

    fn run(&mut self, scenario: &Scenario) -> Result<CaptureBundle, HarnessError> {
        let timeline = expand_timeline(scenario);
        let capture_end_ms = timeline_end_ms(scenario) + self.config.tail_ms;

        let mut prefs = RuntimePreferences::new();
        let truth = read_display_truth(&mut prefs);
        let plan = derive_window_plan(&truth, self.config.mode);

        let event_loop = EventLoop::builder()
            .build()
            .map_err(|_| HarnessError::Runner("EventLoop 创建失败".into()))?;
        event_loop.set_control_flow(ControlFlow::Poll);
        let mut app = RunnerApp::new(plan, timeline, capture_end_ms, self.config.clone());
        event_loop
            .run_app(&mut app)
            .map_err(|e| HarnessError::Runner(format!("事件循环错误: {e}")))?;

        match app.error {
            Some(e) => Err(HarnessError::Runner(format!("壳错误: {e:?}"))),
            None => Ok(app.bundle(&scenario.id, self.side())),
        }
    }
}

/// 离屏清屏回读：与呈现帧同一 clear pass 语义（RENDER_ATTACHMENT|COPY_SRC
/// 离屏纹理 → 256B 行对齐拷贝 → CPU 去行填充）。返回 RGBA8 像素字节。
fn clear_readback_rgba8(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, ShellError> {
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("war3-harness-offscreen"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("war3-harness-offscreen-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("war3-harness-offscreen-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.create_view(&wgpu::TextureViewDescriptor::default()),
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
    let bytes_per_row = width * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("war3-harness-readback"),
        size: (padded as u64) * height as u64,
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
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|_| ShellError::DeviceCreationFailed)?;
    let data = readback
        .get_mapped_range(..)
        .map_err(|_| ShellError::DeviceCreationFailed)?;
    let mut out = Vec::with_capacity((bytes_per_row * height) as usize);
    for row in 0..height {
        let start = (row * padded) as usize;
        out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
    }
    drop(data);
    readback.unmap();
    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

struct RunnerApp {
    attrs: Option<WindowAttributes>,
    gfx: Option<Gfx>,
    machine: PresentLoop,
    /// 场景时间线（剩余待回执事件，按 t_ms 升序）。
    timeline: Vec<TimelineEvent>,
    /// 捕获窗终点（墙钟毫秒，自会话原点）。
    capture_end_ms: u64,
    config: RenderRunnerConfig,
    started_at: Option<Instant>,
    last_hash: Option<Instant>,
    frames: Vec<FrameHash>,
    events: Vec<EventRecord>,
    window_size: (u32, u32),
    error: Option<ShellError>,
}

impl RunnerApp {
    fn new(
        plan: crate::render::params::WindowPlan,
        timeline: Vec<TimelineEvent>,
        capture_end_ms: u64,
        config: RenderRunnerConfig,
    ) -> Self {
        let mut attrs = Window::default_attributes().with_title(plan.title);
        if let Some((w, h)) = plan.windowed_inner_size {
            attrs = attrs.with_inner_size(winit::dpi::LogicalSize::new(w, h));
        }
        RunnerApp {
            attrs: Some(attrs),
            gfx: None,
            machine: PresentLoop::new(),
            timeline,
            capture_end_ms,
            config,
            started_at: None,
            last_hash: None,
            frames: Vec::new(),
            events: Vec::new(),
            window_size: (0, 0),
            error: None,
        }
    }

    fn elapsed_us(&self) -> u64 {
        self.started_at
            .map(|t| t.elapsed().as_micros() as u64)
            .unwrap_or(0)
    }

    fn elapsed_ms(&self) -> u64 {
        self.elapsed_us() / 1000
    }

    /// 到期时间线事件回执（S0 壳无输入消费面——回执=驱动时刻记录）。
    fn record_due_events(&mut self) {
        let now_ms = self.elapsed_ms();
        while let Some(ev) = self.timeline.first() {
            if ev.t_ms > now_ms {
                break;
            }
            let ev = self.timeline.remove(0);
            self.events.push(EventRecord {
                t_us: self.elapsed_us(),
                payload: ev.payload.clone(),
            });
        }
    }

    /// 帧哈希（离屏同构回读；0×0 窗口跳过——坑位沿守；节奏受
    /// `hash_interval_ms` 约束）。
    fn hash_frame(&mut self) {
        if self.window_size.0 == 0 || self.window_size.1 == 0 {
            return;
        }
        if let (Some(last), interval) = (self.last_hash, self.config.hash_interval_ms) {
            if interval > 0 && (last.elapsed().as_millis() as u64) < interval {
                return;
            }
        }
        let Some(gfx) = &self.gfx else { return };
        let (w, h) = self.window_size;
        match clear_readback_rgba8(&gfx.device, &gfx.queue, w, h) {
            Ok(bytes) => {
                self.frames.push(FrameHash {
                    index: self.frames.len() as u32,
                    t_us: self.elapsed_us(),
                    width: w,
                    height: h,
                    sha256: sha256_hex(&bytes),
                    // 加法扩展（可选）：重建侧 runner 不采绝对到达时标（离屏
                    // 回读非复制层交付，锚语义不同），保持 None 不猜。
                    arrival_epoch_us: None,
                });
                self.last_hash = Some(Instant::now());
            }
            Err(_) => {} // 回读失败跳过本拍，等待下一节奏
        }
    }

    fn capture_done(&self) -> bool {
        self.machine.is_exited() || self.elapsed_ms() >= self.capture_end_ms
    }

    fn execute_all(&mut self, event_loop: &ActiveEventLoop, commands: Vec<LoopCommand>) {
        for command in commands {
            match command {
                LoopCommand::RequestRedraw => {
                    if let Some(gfx) = &self.gfx {
                        gfx.window.request_redraw();
                    }
                }
                LoopCommand::ReconfigureSurface { width, height } => {
                    if let Some(gfx) = &mut self.gfx {
                        let config = derive_surface_config(
                            width,
                            height,
                            gfx.format,
                            gfx.present_mode,
                            gfx.alpha_mode,
                        );
                        gfx.surface.configure(&gfx.device, &config);
                    }
                }
                LoopCommand::PresentFrame { frame_index: _ } => {
                    if let Some(gfx) = &mut self.gfx {
                        if gfx.render_clear().is_ok() {
                            self.record_due_events();
                            self.hash_frame();
                            let follow = self.machine.on_event(LoopEvent::FramePresented);
                            self.execute_all(event_loop, follow);
                        }
                    }
                    if self.capture_done() && !self.machine.is_exited() {
                        // 捕获窗到点：走状态机优雅关闭路径（与 CloseRequested 同路）。
                        let cmds = self.machine.on_event(LoopEvent::CloseRequested);
                        self.execute_all(event_loop, cmds);
                        return;
                    }
                }
                LoopCommand::Exit => event_loop.exit(),
            }
        }
    }

    fn bundle(&self, scenario_id: &str, side: &str) -> CaptureBundle {
        let (fw, fh) = self.window_size;
        let adapter = self
            .gfx
            .as_ref()
            .map(|g| g.info.name.clone())
            .unwrap_or_default();
        let meta = json_object(vec![
            ("mode", JsonValue::Str(format!("{:?}", self.config.mode))),
            ("tail_ms", JsonValue::Int(self.config.tail_ms as i128)),
            (
                "hash_interval_ms",
                JsonValue::Int(self.config.hash_interval_ms as i128),
            ),
            (
                "frames_presented",
                JsonValue::Int(self.machine.frame_index() as i128),
            ),
            (
                "window_size",
                json_object(vec![
                    ("width", JsonValue::Int(fw as i128)),
                    ("height", JsonValue::Int(fh as i128)),
                ]),
            ),
            ("adapter", JsonValue::Str(adapter)),
            (
                "frame_source",
                JsonValue::Str("offscreen-clear-readback".into()),
            ),
            (
                "pcm_note",
                JsonValue::Str("重建侧无音频面（S0 演示壳），PCM 维度如实缺席".into()),
            ),
        ]);
        CaptureBundle {
            schema_version: super::schema::SCHEMA_VERSION,
            scenario: scenario_id.to_string(),
            side: side.to_string(),
            meta,
            // 加法扩展（可选）：重建侧 runner 环境清单未采（离屏演示壳非
            // recorder 采集面），保持 None 不猜。
            environment: None,
            frames: self.frames.clone(),
            pcm: Vec::new(),
            events: self.events.clone(),
        }
    }
}

impl ApplicationHandler for RunnerApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_none() && !self.machine.is_exited() {
            let Some(attrs) = self.attrs.take() else {
                return;
            };
            match event_loop.create_window(attrs) {
                Ok(window) => match Gfx::new(Arc::new(window)) {
                    Ok(gfx) => {
                        let size = gfx.window.inner_size();
                        self.window_size = (size.width, size.height);
                        self.started_at = Some(Instant::now());
                        self.gfx = Some(gfx);
                        // 首个 Resized 回流（解除未配置不可呈现）。
                        let cmds = self.machine.on_event(LoopEvent::Started);
                        let follow = self.machine.on_event(LoopEvent::Resized {
                            width: size.width,
                            height: size.height,
                        });
                        self.execute_all(event_loop, cmds);
                        self.execute_all(event_loop, follow);
                        return;
                    }
                    Err(error) => {
                        self.error = Some(error);
                        event_loop.exit();
                    }
                },
                Err(_) => {
                    self.error = Some(ShellError::WindowCreationFailed);
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if !self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id)
        {
            return;
        }
        let loop_event = match event {
            WindowEvent::CloseRequested => Some(LoopEvent::CloseRequested),
            WindowEvent::Resized(size) => {
                self.window_size = (size.width, size.height);
                Some(LoopEvent::Resized {
                    width: size.width,
                    height: size.height,
                })
            }
            WindowEvent::RedrawRequested => Some(LoopEvent::RedrawReady),
            _ => None,
        };
        if let Some(loop_event) = loop_event {
            let commands = self.machine.on_event(loop_event);
            self.execute_all(event_loop, commands);
        }
        if !self.machine.is_exited() {
            self.record_due_events();
            if self.capture_done() {
                let cmds = self.machine.on_event(LoopEvent::CloseRequested);
                self.execute_all(event_loop, cmds);
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gfx) = self.gfx.take() {
            drop(gfx);
        }
    }
}

// 防漂移锚：EventPayload 供 timeline→bundle 载荷直接复用（trait 全序确定性）。
const _: fn(&EventPayload) -> &'static str = EventPayload::kind_name;
