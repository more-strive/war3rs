//! S0 活壳：winit 事件循环 + wgpu surface + present(clear) 空循环（接线层）。
//!
//! 决策面全部在 [`super::params`]/[`super::present`]/[`super::adapter`] 三个纯
//! 模块并由此单测覆盖（`render_e0131`）；本文件只做 winit/wgpu 接线。
//! **真机开窗路径（EventLoop 实跑、surface 实配置、帧实呈现）无法无头自动化**，
//! 未决登记见 `docs/evidence/e0131.md`，归 E-0107 harness 接管——本文件不含
//! 任何可无头断言的行为声明。
//!
//! 依赖注记（版本钉死见 `crates/war3/Cargo.toml` 注释）：wgpu 30 起适配器/设备
//! 请求为 Future（`request_adapter`/`enumerate_adapters`/`request_device`），
//! 原生同步桥用 pollster（wgpu 官方示例同款最小执行器）。

use std::sync::Arc;

use crate::prefs::RuntimePreferences;
use crate::render::adapter::select_adapter_index;
use crate::render::params::{
    derive_present_mode, derive_surface_config, derive_window_plan, read_display_truth,
    DisplayTruth, WindowMode, WindowPlan,
};
use crate::render::present::{LoopCommand, LoopEvent, PresentLoop};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowAttributes, WindowId};

/// 活壳失败原因（真机路径；无头面不产生）。
#[derive(Debug)]
pub enum ShellError {
    /// EventLoop/窗口系统创建失败。
    EventLoopCreationFailed,
    /// 主窗创建失败。
    WindowCreationFailed,
    /// 无可用适配器。
    NoAdapter,
    /// surface 创建失败。
    SurfaceCreationFailed,
    /// 逻辑设备创建失败。
    DeviceCreationFailed,
    /// surface 无可用格式/呈现模式/alpha 模式。
    SurfaceCapabilityEmpty,
    /// 呈现期 surface 异常（Lost/Outdated/Timeout/Occluded/Validation；等待
    /// Resized 事件驱动重配或下一拍重试）。
    SurfaceNotPresentable,
}

/// 清屏色（黑不透明）。
///
/// 原版行为声明（E-0233③ 注记锚刷新，2026-11-15）：引擎初始化链
/// FUN_6f028b50→FUN_6f0e3210→**FUN_6f0e3050 清屏 0xff000000**（E-0022/E-0142
/// 锚；E-0216⑦ 首帧时序在库）——黑不透明与本常量同值；绘制序=清屏→全屏
/// 背景层（模型面 Pending）→帧树 quads（E-0233③）。原「演示壳占位/未决」
/// 注记过时废止。
pub const CLEAR_COLOR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// 空循环演示壳入口：偏好域默认真值回放 + 窗口化支。
///
/// 注册表活后端未取证（E-0036 未决：hive/`Software\Blizzard Entertainment\`
/// 根前缀），此路径读到的 = E-0005 注册表 blob 默认对（已对真档逐项校验，
/// E-0036），即登记过的注册表基准真值；覆盖值注入路径见
/// [`crate::prefs::RuntimePreferences::load_from_registry`]。
/// 窗口化支为开发壳工位选择，**非原版默认分支声明**（分支选择器未决）。
pub fn run() -> Result<(), ShellError> {
    let mut prefs = RuntimePreferences::new();
    let truth = read_display_truth(&mut prefs);
    run_with_mode(WindowMode::Windowed, &truth)
}

/// 指定分支与真值运行（测试/后续接线用；真机路径）。
pub fn run_with_mode(mode: WindowMode, truth: &DisplayTruth) -> Result<(), ShellError> {
    run_with_mode_budget(mode, truth, RunBudget::default()).map(|_| ())
}

/// 真机运行预算（E-0107 harness 真机自动化面）：达到任一上限即优雅退出
/// （与 CloseRequested 同路径，`PresentLoop` 终态）。默认值 = 无预算
/// （与 [`run`] 相同的无限运行，直到用户关窗）。
///
/// 时间读取只发生在本预算面（活壳真机路径）；场景层禁时钟纪律不受影响
/// （`harness::scenario` 是脚本层，本类型属运行面）。
#[derive(Debug, Clone, Default)]
pub struct RunBudget {
    /// 呈现帧数上限（达到即退出；`None` = 不限）。
    pub max_frames: Option<u64>,
    /// 运行时长上限毫秒（窗口创建起算；`None` = 不限）。
    pub max_ms: Option<u64>,
}

/// 真机运行摘要（[`run_with_mode_budget`] 返回；E-0107 harness 消费）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSummary {
    /// 实际呈现成功的帧数（`PresentFrame` 执行成功计一拍；单调）。
    pub frames_presented: u64,
    /// 窗口创建→退出请求的实际时长毫秒。
    pub elapsed_ms: u64,
    /// 是否因达到预算退出（false = CloseRequested 关窗退出）。
    pub budget_reached: bool,
    /// 实际使用的适配器（gfx 未建立时 `None`）。
    pub adapter: Option<wgpu::AdapterInfo>,
}

/// 指定分支、真值与预算运行，返回摘要（真机自动化入口；E-0107）。
pub fn run_with_mode_budget(
    mode: WindowMode,
    truth: &DisplayTruth,
    budget: RunBudget,
) -> Result<RunSummary, ShellError> {
    run_with_mode_budget_and_content(mode, truth, budget, None)
}

/// S2 内容绘制钩子（E-0216 呈现环）：每帧 clear 后、submit 前调用，回调在
/// 同一 command encoder 上追加内容通道（Load 起始），参数=设备/队列/编码器/
/// surface 视图/当帧宽高。S0 空循环＝`None`（只 clear+present）。
///
/// 接线面（[`crate::render::frameui`] 的在窗呈现宿主）；真机像素对拍归
/// harness/K2 口径，本钩子只保证「clear → 内容 → present」顺序可用。
pub type ContentHook = Box<
    dyn FnMut(&wgpu::Device, &wgpu::Queue, &mut wgpu::CommandEncoder, &wgpu::TextureView, u32, u32),
>;

/// [`run_with_mode_budget`] 的带内容绘制变体（S2 在窗呈现入口）。
pub fn run_with_mode_budget_and_content(
    mode: WindowMode,
    truth: &DisplayTruth,
    budget: RunBudget,
    content: Option<ContentHook>,
) -> Result<RunSummary, ShellError> {
    let plan = derive_window_plan(truth, mode);
    let event_loop = EventLoop::builder()
        .build()
        .map_err(|_| ShellError::EventLoopCreationFailed)?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = S0App::new(plan);
    app.budget = budget;
    app.content = content;
    event_loop
        .run_app(&mut app)
        .map_err(|_| ShellError::EventLoopCreationFailed)?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(RunSummary {
            frames_presented: app.presented,
            elapsed_ms: app
                .started_at
                .map(|t| t.elapsed().as_millis() as u64)
                .unwrap_or(0),
            budget_reached: app.budget_reached,
            adapter: app.adapter_info,
        }),
    }
}

/// 活壳图形面（E-0107 重建侧 runner 同 crate 复用：`harness::render_runner`
/// 直接消费同一适配器三段请求/surface 配置/呈现路径，避免双份接线漂移）。
pub(crate) struct Gfx {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) format: wgpu::TextureFormat,
    pub(crate) present_mode: wgpu::PresentMode,
    pub(crate) alpha_mode: wgpu::CompositeAlphaMode,
    /// 实际选中的适配器信息（RunSummary 溯源位）。
    pub(crate) info: wgpu::AdapterInfo,
    /// 字段序即 drop 序：surface 先于 window 落（raw handle 生命周期）。
    pub(crate) window: Arc<Window>,
}

impl Gfx {
    pub(crate) fn new(window: Arc<Window>) -> Result<Self, ShellError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        // SurfaceTarget 的 blanket From 覆盖 Arc<Window>（HasWindowHandle +
        // HasDisplayHandle + Send/Sync）→ Surface<'static> 持有句柄，活壳另持
        // 同一 Arc 供 request_redraw/id。
        let surface = instance
            .create_surface(window.clone())
            .map_err(|_| ShellError::SurfaceCreationFailed)?;

        // ADR-0002 §3：优先软件适配器（force_fallback），失败回退枚举+策略，
        // 再回退兼容 surface 的常规请求。三段统一吃 [`select_adapter_index`]
        // 的策略面（枚举段）或 wgpu 原生强制位（fallback 段）。
        let adapter =
            match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::None,
                force_fallback_adapter: true,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })) {
                Ok(adapter) => Some(adapter),
                Err(_) => {
                    let adapters =
                        pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
                    let infos: Vec<wgpu::AdapterInfo> =
                        adapters.iter().map(|a| a.get_info()).collect();
                    let picked = select_adapter_index(&infos)
                        .filter(|&i| adapters[i].is_surface_supported(&surface))
                        .map(|i| adapters[i].clone());
                    match picked {
                        Some(adapter) => Some(adapter),
                        None => pollster::block_on(instance.request_adapter(
                            &wgpu::RequestAdapterOptions {
                                power_preference: wgpu::PowerPreference::None,
                                force_fallback_adapter: false,
                                compatible_surface: Some(&surface),
                                apply_limit_buckets: false,
                            },
                        ))
                        .ok(),
                    }
                }
            };
        let adapter = adapter.ok_or(ShellError::NoAdapter)?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("war3-s0-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
        }))
        .map_err(|_| ShellError::DeviceCreationFailed)?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.first().copied();
        let present_mode = derive_present_mode(&caps.present_modes);
        let alpha_mode = caps.alpha_modes.first().copied();
        let (format, present_mode, alpha_mode) = match (format, present_mode, alpha_mode) {
            (Some(f), Some(p), Some(a)) => (f, p, a),
            _ => return Err(ShellError::SurfaceCapabilityEmpty),
        };

        Ok(Self {
            device,
            queue,
            surface,
            format,
            present_mode,
            alpha_mode,
            info,
            window,
        })
    }

    /// 一帧：clear + present（S0 空循环唯一绘制动作）。
    pub(crate) fn render_clear(&mut self) -> Result<(), ShellError> {
        self.render_frame(&mut None)
    }

    /// 一帧：clear →（可选 S2 内容钩子）→ present。`content` 在 clear 通道
    /// 之后、submit 之前拿到同一 encoder 与 surface 视图（E-0216 呈现环：
    /// clear 后调用 DrawList 渲染再 present——FUN_6f175550 层回调序的接线面）。
    pub(crate) fn render_frame(
        &mut self,
        content: &mut Option<ContentHook>,
    ) -> Result<(), ShellError> {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            // 可用但与 surface 现配置不一致：本帧照常呈现，重配交 Resized 流程。
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Lost
            | wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                return Err(ShellError::SurfaceNotPresentable)
            }
        };
        let size = frame.texture.size();
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("war3-s0-present"),
            });
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-s0-clear"),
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
        }
        if let Some(hook) = content.as_mut() {
            hook(
                &self.device,
                &self.queue,
                &mut encoder,
                &view,
                size.width,
                size.height,
            );
        }
        self.queue.submit([encoder.finish()]);
        // wgpu 30：呈现入口 = Queue::present（按值消费 SurfaceTexture）；
        // view 借用先行释放再移交。
        drop(view);
        self.queue.present(frame);
        Ok(())
    }
}

struct S0App {
    plan: WindowPlan,
    attrs: Option<WindowAttributes>,
    gfx: Option<Gfx>,
    machine: PresentLoop,
    first_resume: bool,
    error: Option<ShellError>,
    /// 预算与计时（RunBudget 面；`started_at` 在窗口创建成功时落）。
    budget: RunBudget,
    started_at: Option<std::time::Instant>,
    presented: u64,
    budget_reached: bool,
    /// 适配器溯源位（独立于 `gfx`：exiting 先落 gfx，摘要仍可读）。
    adapter_info: Option<wgpu::AdapterInfo>,
    /// S2 内容绘制钩子（E-0216；`None`=S0 空循环）。
    content: Option<ContentHook>,
}

impl S0App {
    fn new(plan: WindowPlan) -> Self {
        let mut attrs = Window::default_attributes().with_title(plan.title);
        // E-0012 窗口化支 CW_USEDEFAULT×4：偏好宽高不经窗口化支初始尺寸，
        // 实际尺寸经 Resized 事件回流（plan.windowed_inner_size == None）。
        if let Some((w, h)) = plan.windowed_inner_size {
            attrs = attrs.with_inner_size(winit::dpi::LogicalSize::new(w, h));
        }
        Self {
            plan,
            attrs: Some(attrs),
            gfx: None,
            machine: PresentLoop::new(),
            first_resume: true,
            error: None,
            budget: RunBudget::default(),
            started_at: None,
            presented: 0,
            budget_reached: false,
            adapter_info: None,
            content: None,
        }
    }

    /// 预算判定（帧/时长任一达标即请求退出，优雅路径）。每帧呈现后与每
    /// 事件批次后各查一次，粒度=一帧/一批事件，不做高频定时器。
    fn check_budget(&mut self, event_loop: &ActiveEventLoop) {
        if self.budget_reached {
            return;
        }
        let frame_hit = self.budget.max_frames.is_some_and(|n| self.presented >= n);
        let time_hit = match (self.budget.max_ms, self.started_at) {
            (Some(ms), Some(t)) => t.elapsed().as_millis() as u64 >= ms,
            _ => false,
        };
        if frame_hit || time_hit {
            self.budget_reached = true;
            event_loop.exit();
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: ShellError) {
        self.error = Some(error);
        event_loop.exit();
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
                        // 无内容钩子＝S0 空循环原路径（render_clear）；
                        // 有钩子走 render_frame（clear → 内容 → present）。
                        let presented = if self.content.is_some() {
                            gfx.render_frame(&mut self.content)
                        } else {
                            gfx.render_clear()
                        };
                        match presented {
                            Ok(()) => {
                                self.presented += 1;
                                let follow = self.machine.on_event(LoopEvent::FramePresented);
                                self.execute_all(event_loop, follow);
                                self.check_budget(event_loop);
                            }
                            // 呈现失败：不吞帧号（FramePresented 不回填），
                            // 等待下一次 Redraw/Resized 重试。
                            Err(_) => {}
                        }
                    }
                }
                LoopCommand::Exit => event_loop.exit(),
            }
        }
    }

    /// 全屏支：按真值尺寸在当前显示器试探 VideoMode（E-0012 `FUN_6f0e7980`
    /// 「逐项比较→切换」原型；试探序细节未决，取同尺寸下最高刷新率的保守实现）。
    fn apply_fullscreen(&self, window: &Window, event_loop: &ActiveEventLoop) {
        if let Some((w, h)) = self.plan.fullscreen_size {
            let monitor = window
                .current_monitor()
                .or_else(|| event_loop.primary_monitor());
            if let Some(monitor) = monitor {
                let mode = monitor
                    .video_modes()
                    .filter(|m| m.size().width == w && m.size().height == h)
                    .max_by_key(|m| m.refresh_rate_millihertz())
                    .or_else(|| monitor.video_modes().next());
                if let Some(mode) = mode {
                    window.set_fullscreen(Some(Fullscreen::Exclusive(mode)));
                }
            }
        }
    }
}

impl ApplicationHandler for S0App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let event = if self.first_resume {
            self.first_resume = false;
            LoopEvent::Started
        } else {
            LoopEvent::Resumed
        };
        let commands = self.machine.on_event(event);
        if self.gfx.is_none() && !self.machine.is_exited() {
            let Some(attrs) = self.attrs.take() else {
                return;
            };
            match event_loop.create_window(attrs) {
                Ok(window) => {
                    self.apply_fullscreen(&window, event_loop);
                    match Gfx::new(Arc::new(window)) {
                        Ok(gfx) => {
                            self.started_at = Some(std::time::Instant::now());
                            self.adapter_info = Some(gfx.info.clone());
                            self.gfx = Some(gfx);
                        }
                        Err(error) => self.fail(event_loop, error),
                    }
                }
                Err(_) => self.fail(event_loop, ShellError::WindowCreationFailed),
            }
        }
        // surface 就绪后用窗口实际尺寸补一次尺寸回流（winit 首个 Resized 事件
        // 之前解除「未配置不可呈现」）；失败/无 surface 时命令面自然为空。
        let follow = match &self.gfx {
            Some(gfx) => {
                let size = gfx.window.inner_size();
                self.machine.on_event(LoopEvent::Resized {
                    width: size.width,
                    height: size.height,
                })
            }
            None => Vec::new(),
        };
        self.execute_all(event_loop, commands);
        self.execute_all(event_loop, follow);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        let commands = self.machine.on_event(LoopEvent::Suspended);
        debug_assert!(commands.is_empty());
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        // 只吃主窗事件（本壳单窗；未知窗口事件不进状态机）。
        if !self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id)
        {
            return;
        }
        let loop_event = match event {
            WindowEvent::CloseRequested => Some(LoopEvent::CloseRequested),
            WindowEvent::Resized(size) => Some(LoopEvent::Resized {
                width: size.width,
                height: size.height,
            }),
            WindowEvent::RedrawRequested => Some(LoopEvent::RedrawReady),
            _ => None,
        };
        if let Some(loop_event) = loop_event {
            let commands = self.machine.on_event(loop_event);
            self.execute_all(event_loop, commands);
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // 优雅关闭：先落 surface/device（raw handle 依赖窗口存活），再落窗口。
        if let Some(gfx) = self.gfx.take() {
            drop(gfx);
        }
    }
}
