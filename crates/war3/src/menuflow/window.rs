//! menuflow 在窗运行（winit 事件循环 + GpuUiRenderer 直绘 + 背景模型 +
//! 提交带审计；game_client/menu.rs 与 menu_preview.rs 窗口胶水的合并单一源）。

use std::sync::Arc;
use std::time::Instant;

use super::mouse;
use super::runtime::{opt_u8, InputReadings, MenuRuntime};
use super::{MenuConfig, HOST_H, HOST_W};
use crate::game_input::source::{host_mouse_button, HostMouseButton, InputOrigin, NormalizedInput};
use crate::glue::evtrt;
use crate::render::frameui::submit_audit_e0234;
use crate::render::shell::CLEAR_COLOR;
use crate::render::{
    clamp_surface_extent, derive_present_mode, derive_surface_config, pollster,
    select_adapter_index, upload_rgba8_mips, wgpu, GpuUiRenderer, MAX_QUADS_PER_BATCH,
    WINDOW_TITLE,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

// ── 子模块注记：在窗运行按职责分文件承载（2026-12-11 第三轮拆分班）——model（背景模型动画态 impl）、
// particles（背景 PRE2 粒子偏好应用态）、frame（MenuApp 主帧方法，单函数整段）、keys（首帧回读落盘/键码映射/编辑框按键路由/IME 提交）、
// handler（winit ApplicationHandler 事件臂）；GFX 适配壳、MenuApp 结构/构造/预算、在窗入口留根；
// 对外路径经再导出零变更（route_editbox_press 保 pub(in crate::menuflow)）。
// phase（DOTA-START-W 2026-12-12，菜单台账 R202）＝托管菜单相位 MenuWindowPhase：事件循环由组合根持有
// （winit 每进程仅一循环——经菜单交接进世界相位的在窗链路），事件臂原样转发 MenuApp，Play 交接在案＝
// 装载屏停留不退出循环（frame_exit_decision）；run_windowed 自建循环的非托管形行为不变 ──
mod frame;
mod handler;
mod keys;
mod model;
mod particles;
mod phase;

pub(in crate::menuflow) use keys::route_editbox_press;
use keys::*;
pub use particles::BackgroundParticlesPref;
pub use phase::MenuWindowPhase;

/// 背景三层（Background／TopLeft／TopRight 模型带）是否随当前屏绘制（E-0233 第 70 轮增补节事实⑤，2026-11-30 M4
/// 消费）：原版三层帧的显隐只有两个写方——CGlueMgr 构造（无 `-loadfile` 即显示）与 ScoreScreen 退场族
/// `FUN_6f2e2790`（当前屏≠7 即显示）；`SetScreen` 与各屏代码都不触三层帧 ⇒ 常规启动下三层在**全部胶合屏**
/// 常显，CGlueMgr 槽 11 的绘制门只看 Background 帧在场、与屏号无关。产品不建模 `-loadfile` 启动的隐藏与
/// 退场族的逐屏显隐（`FUN_6f2e2790` 进入时序未证——E-0233 消费注记的仍阻塞分支），故有当前屏即显示。
/// 旧承载「只在 Title(0)／MainMenu(2) 渲染，其余屏背景=FDF 帧树 Backdrop」（E-0233① 消费期）作废：
/// 选项页首帧 91.8% 纯黑即该承载差（原版选项页 FDF 无满屏不透明底板）。
fn model_bg_layers_visible(current: Option<u8>) -> bool {
    current.is_some()
}

// ---------------------------------------------------------------------------
// 窗口 GFX（三段适配器请求：硬适配器优先→枚举选择→WARP 兜底——w45 定谳
// 注记见 window_gfx 档内；无头验收面仍 WARP〔ADR-0002 §3〕两域分离）
// ---------------------------------------------------------------------------

pub(super) struct WindowGfx {
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) format: wgpu::TextureFormat,
    pub(super) present_mode: wgpu::PresentMode,
    pub(super) alpha_mode: wgpu::CompositeAlphaMode,
    pub(super) info: wgpu::AdapterInfo,
    pub(super) window: Arc<Window>,
}

pub(super) fn window_gfx(window: Arc<Window>) -> Result<WindowGfx, String> {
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
    let adapter = match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
        apply_limit_buckets: false,
    })) {
        Ok(a) => Some(a),
        Err(_) => {
            let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
            let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|a| a.get_info()).collect();
            select_adapter_index(&infos)
                .filter(|&i| adapters[i].is_surface_supported(&surface))
                .map(|i| adapters[i].clone())
                .or_else(|| {
                    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::None,
                        force_fallback_adapter: true,
                        compatible_surface: Some(&surface),
                        apply_limit_buckets: false,
                    }))
                    .ok()
                })
        }
    };
    let adapter = adapter.ok_or_else(|| "no-adapter".to_string())?;
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("menuflow-device"),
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
        surface,
        format,
        present_mode,
        alpha_mode,
        info,
        window,
    })
}

// ---------------------------------------------------------------------------
// 在窗应用
// ---------------------------------------------------------------------------

/// 背景层 3D 渲染态（格式/尺寸跟踪=surface 重配重建；2026-11-18 实跑勘误：
/// 最小化→1×1 重配后旧 800×600 深度附着与新色附着尺寸不符=wgpu 校验 panic
/// ——尺寸面与格式面同跟踪，两界任一变化即重建）。
struct Model3dState {
    format: wgpu::TextureFormat,
    extent: [u32; 2],
    renderer: crate::render::Model3dRenderer,
    depth: wgpu::Texture,
    /// 序列钟（E-0302 时钟契约：恒 SEQS[0]／「区间起点＋帧内时间」／循环真模
    /// 回绕／非循环钳尾）；None=模型无 SEQS，走旧裸时间承载。
    clock: Option<crate::render::SeqClock>,
    /// 上次粒子步进帧钟（毫秒；首次推进 `dt=0`，此后按帧间隔推进，E-0322 C2）。
    last_particle_ms: Option<u32>,
}

struct MenuApp {
    menu: MenuRuntime,
    gfx: Option<WindowGfx>,
    ui: Option<GpuUiRenderer>,
    /// 当前帧 GPU 纹理缓存（`visual_epoch` 失效键——REFRESH-FRAME 推进即
    /// 全量重上传；菜单规模帧内可承受）。
    tex_cache: Option<Vec<wgpu::Texture>>,
    tex_epoch: u64,
    attrs: Option<winit::window::WindowAttributes>,
    presented: u64,
    started: Option<Instant>,
    budget_frames: Option<u64>,
    budget_ms: Option<u64>,
    error: bool,
    /// 退出链触发（MM case0xc/0xd——承载声明见 menuflow.rs 档头）。
    exit_requested: bool,
    /// 修饰键按下态（E-0117 两段体入参侧读数；winit 按下态显式喂入）。
    mods: InputReadings,
    /// 未路由键去重集（Debug 串退化哈希）。
    unrouted_seen: std::collections::HashSet<u32>,
    /// `--dump-frame` 落盘目标（工程诊断面；w45 呈现缺陷窗起=逐屏首帧
    /// 回读：每屏首帧落 `<path>.s<screen>`——首帧位级确定性锚（验收档真机
    /// 项 2）不变，另增切屏后首帧供窗口路径对拍）。
    dump_frame: Option<String>,
    dumped_screens: std::collections::HashSet<u8>,
    /// 动画时钟常量偏移毫秒（`--time-offset` 工程诊断面——同相位对拍；E-0302
    /// 起=序列钟初相〔SEQS[0] 帧内时间，经回绕核折进区间〕；0=默认路径=契约
    /// 缺省态）。整数域=序列钟输入原形。
    time_offset_ms: i64,
    /// 上次 FPS 报告（时刻, presented 计数）——1s 节流（左下角 FPS 帧
    /// 文本更新驱动）。
    fps_report: Option<(Instant, u64)>,
    /// 离屏合成附着（w45 起：清屏+3D；**w48 定谳起 UI 不再画入**——本机
    /// 实测「UI pass 画进已被 3D 画过的目标必丢、同代码画独立目标即成」
    /// 〔--dump-frame 分层：compose gold=0 vs 全新管线独立目标 74518 全量〕，
    /// 3D 与 UI 分离目标+预乘合成。格式恒 Rgba8Unorm，尺寸跟 surface）。
    compose: Option<(wgpu::Texture, [u32; 2])>,
    /// UI 独立附着（透明清屏收 UI pass——等价 render_list_to_rgba8 面，
    /// 已验证稳定；内容为 α 预乘形）。
    ui_target: Option<(wgpu::Texture, [u32; 2])>,
    /// 终合成附着（3D 不透明 blit + UI 预乘 blit 两 pass；swapchain 每帧
    /// 只见它的单 blit）。
    final_tex: Option<(wgpu::Texture, [u32; 2])>,
    /// 上屏 blit 管线（不透明；surface 格式键缓存）。
    blit: Option<(wgpu::TextureFormat, crate::render::BlitPipeline)>,
    /// 预乘合成 blit 管线（终合成附着格式 Rgba8Unorm 固定，一次建）。
    blit_premult: Option<crate::render::BlitPipeline>,
    /// 背景层 3D 渲染态。
    model3d: Option<Model3dState>,
    /// 背景 PRE2 粒子偏好应用态（E-0326 消费：Options OK 确认边沿施加，
    /// 重建按已应用档恢复；临时编辑/Cancel 零变化）。
    particles_pref: BackgroundParticlesPref,
    /// 角层 3D 渲染态带（TopLeft→TopRight 声明序——E-0277 C 级绘制序
    /// 「Background→角层模型带→帧树」的消费端；与 menu.corner_models
    /// 同序对位）。
    corner3d: Vec<(crate::glue::spritelayers::GlueSpriteLayerId, Model3dState)>,
    /// 全非联机 8 屏三层角层序列编排器（E-0306 增补二 M12 消费刀：装载请求 {2} 旗 0＋
    /// 8 非联机核心屏入场/子面板/退场＋三层显隐＋接续门；渲染态重建不重置——序列面独立于 surface 生命周期）。
    corner_orch: Option<crate::menuflow::cornerseq::CornerSeqOrchestrator>,
    /// 适配器标签（SUMMARY 行）。
    adapter_label: String,
    /// **托管形**（DOTA-START-W 2026-12-12，菜单台账 R202）：事件循环由组合根
    /// 持有（winit 0.30 每进程仅一 `EventLoop`——菜单相位与世界相位共用）。
    /// 托管形下 Play 交接在案＝装载屏停留，不退出循环（见 [`frame_exit_decision`]）。
    hosted: bool,
    /// 交接在案（停留中）。`menu.play_handoff` 可被宿主取走，本位保持到
    /// 相位切换——装载屏停留泵的驱动门。
    handoff_hold: bool,
    /// 世界装配完成读数（宿主置位）：case1 的会话装载查询输入＋交接放行门。
    world_ready: bool,
    /// 装载屏停留泵状态（[`crate::menuflow::loading_hold::LoadingHold`]）。
    loading_hold: crate::menuflow::loading_hold::LoadingHold,
    /// 上次停留泵读数（变化才打印——逐帧面抑制）。
    last_hold_step: Option<crate::menuflow::loading_hold::LoadingHoldStep>,
    /// 屏 1 `LoadingBackground` MDX 3D 渲染态（`(asset_epoch, state)`；LOADING-SCREEN-W R242）。
    loading_bg_3d: Option<(u64, Model3dState)>,
    /// 屏 1 `LoadingBar` MDX 3D 渲染态（`(asset_epoch, state)`；E-0238 进度链驱动 `Birth` 序列）。
    loading_bar_3d: Option<(u64, Model3dState)>,
    /// 托管形下屏 1 装载屏已呈现的帧数（宿主据以确认首帧已上屏后再分阶段推进世界装配）。
    loading_frames_presented: u64,
}

/// 主帧尾退出判定（DOTA-START-W；E-0229 面2⑧ 启动体尾=世界启动面的交接门）。
///
/// - 非托管形（[`run_windowed`] 自建循环、不接世界相位）：行为与既有完全一致
///   ——退出链/关窗/预算/交接在案任一即退出循环，由 [`run_windowed`] 返回
///   [`super::MenuExit::Play`] 或退出码；
/// - 托管形（[`MenuWindowPhase`]）：交接在案＝装载屏停留（E-0338 G3-4 内联
///   泵门帧维持的产品承载），循环不退出，世界装配由宿主在停留期执行。停留期
///   的 `--ms/--frames` 预算不终止菜单相位（诊断预算由世界窗口相位自其起点
///   另行计时）——与既有「预算命中后仍交接进世界」的净效果一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FrameExit {
    /// 继续跑帧。
    Continue,
    /// 退出事件循环（退出链/关窗/预算；非托管形另含 Play 交接）。
    Exit,
    /// 托管形 Play 交接在案：装载屏停留。
    Hold,
}

fn frame_exit_decision(
    hosted: bool,
    exit_requested: bool,
    budget_hit: bool,
    handoff: bool,
) -> FrameExit {
    if exit_requested {
        return FrameExit::Exit;
    }
    if handoff {
        return if hosted {
            FrameExit::Hold
        } else {
            FrameExit::Exit
        };
    }
    if budget_hit {
        FrameExit::Exit
    } else {
        FrameExit::Continue
    }
}

impl MenuApp {
    /// `hosted`＝托管形（见字段注记与 [`frame_exit_decision`]）。
    fn new(menu: MenuRuntime, cfg: &MenuConfig, hosted: bool) -> Self {
        // 物理像素窗（E-0235 增补·定标面勘误①：LogicalSize 在缩放 DPI 下得
        // 1000×750 物理 surface 而内容按 800×600 像素空间不缩放绘制=L 形黑带；
        // 原版=DPI 无感知物理像素窗）。
        let attrs = winit::window::Window::default_attributes()
            .with_title(WINDOW_TITLE)
            .with_inner_size(winit::dpi::PhysicalSize::new(
                f64::from(HOST_W),
                f64::from(HOST_H),
            ));
        let corner_orch = if menu.corner_models.len() >= 2 {
            Some(crate::menuflow::cornerseq::CornerSeqOrchestrator::new(
                menu.corner_models[0].seq_meta.clone(),
                menu.corner_models[1].seq_meta.clone(),
            ))
        } else {
            None
        };
        let particles_cursor = menu.rt.log.len();
        MenuApp {
            menu,
            gfx: None,
            ui: None,
            tex_cache: None,
            tex_epoch: 0,
            attrs: Some(attrs),
            presented: 0,
            started: None,
            budget_frames: cfg.budget_frames,
            budget_ms: cfg.budget_ms,
            error: false,
            exit_requested: false,
            mods: InputReadings::default(),
            unrouted_seen: std::collections::HashSet::new(),
            dump_frame: cfg.dump_frame.clone(),
            dumped_screens: std::collections::HashSet::new(),
            time_offset_ms: cfg.time_offset_ms.min(i64::MAX as u64) as i64,
            fps_report: None,
            compose: None,
            ui_target: None,
            final_tex: None,
            blit: None,
            blit_premult: None,
            model3d: None,
            particles_pref: BackgroundParticlesPref::new(particles_cursor),
            corner3d: Vec::new(),
            corner_orch,
            adapter_label: "none".to_string(),
            hosted,
            handoff_hold: false,
            world_ready: false,
            loading_hold: crate::menuflow::loading_hold::LoadingHold::default(),
            last_hold_step: None,
            loading_bg_3d: None,
            loading_bar_3d: None,
            loading_frames_presented: 0,
        }
    }

    fn wall_clock_secs(&self) -> f64 {
        self.started
            .map(|s| s.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }

    fn budget_hit(&self) -> bool {
        let frame_hit = self.budget_frames.is_some_and(|n| self.presented >= n);
        let ms_hit = match (self.budget_ms, self.started) {
            (Some(ms), Some(t)) => t.elapsed().as_millis() as u64 >= ms,
            _ => false,
        };
        frame_hit || ms_hit
    }
}
/// 在窗菜单运行入口（winit 事件循环+预算；返回 [`super::MenuExit`]——退出
/// 链/预算/关窗=码 0，GPU 失败码 5，Play 请求在案=移交世界相位）。
pub(super) fn run_windowed(
    menu: MenuRuntime,
    cfg: &MenuConfig,
    started: Instant,
) -> super::MenuExit {
    println!(
        "MODE menuflow=1 windowed=1 (winit event loop + GpuUiRenderer direct; budgets frames={:?} ms={:?})",
        cfg.budget_frames, cfg.budget_ms
    );
    let event_loop = match EventLoop::builder().build() {
        Ok(el) => el,
        Err(e) => {
            println!("GPU-FAILED stage=event-loop kind={e:?}");
            return super::MenuExit::Code(super::EXIT_GPU);
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = MenuApp::new(menu, cfg, false);
    if event_loop.run_app(&mut app).is_err() {
        println!("GPU-FAILED stage=window kind=event-loop-run");
        return super::MenuExit::Code(super::EXIT_GPU);
    }
    let phase_exited = app.exit_requested || app.menu.exit_requested;
    print_window_summary(&mut app, started, phase_exited);
    if app.error {
        return super::MenuExit::Code(super::EXIT_GPU);
    }
    // Play 交接面（启动体尾=世界启动；E-0229 面2⑧）：请求在案→移交世界
    // 相位（组合根 game_client 消费）。
    if let Some(handoff) = app.menu.play_handoff.take() {
        print_menu_exit_play(&handoff);
        return super::MenuExit::Play(handoff);
    }
    println!("MENU-EXIT outcome=code");
    super::MenuExit::Code(super::EXIT_OK)
}

/// 在窗菜单汇总行（[`run_windowed`] 与托管形 [`MenuWindowPhase`] 同一输出面：
/// 音频调用序／`SCREENSET`／`MOUSE-TALLY`／`SUMMARY`）。`phase_exited`＝菜单
/// 相位是否因终止条件结束（两形的 Play 交接均计入）。
fn print_window_summary(app: &mut MenuApp, started: Instant, phase_exited: bool) {
    let adapter = app.adapter_label.clone();
    app.menu.print_audio_calls();
    println!(
        "SCREENSET final-current={}",
        opt_u8(app.menu.rt.mgr.current)
    );
    let t = app.menu.tally;
    println!(
        "MOUSE-TALLY moves={} presses={} clicks_in={} fired={} rejected={} wheel={}",
        t.moves, t.presses, t.clicks_in, t.fired, t.rejected, t.wheel
    );
    println!(
        "SUMMARY presented={} elapsed_ms={} exited={} budget_hit={} adapter={}",
        app.presented,
        started.elapsed().as_millis(),
        phase_exited,
        app.budget_hit(),
        adapter
    );
}

/// `MENU-EXIT outcome=play` 结构化行（交接面；两形同一输出）。
fn print_menu_exit_play(handoff: &super::PlayHandoff) {
    println!(
        "MENU-EXIT outcome=play map={} flags={:#x}",
        handoff.request.map_path.display(),
        handoff.request.flags
    );
}

#[cfg(test)]
mod tests;
