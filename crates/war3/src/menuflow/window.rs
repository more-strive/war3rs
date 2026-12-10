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

impl Model3dState {
    /// 建态＋构造期初始姿态。序列钟 Reset 于本帧（last=`now_ms`），同帧首推进
    /// dt=0（E-0302 契约「首帧 dt=0」）；`prev`=重建前的钟——surface 重配/尺寸
    /// 变化只重建渲染器、不重置动画（区间相同即沿用）；`offset_ms`=工程诊断初相
    /// （menu_preview `--time-offset`，默认 0=契约缺省态）；`initial_sequence`=
    /// 构造期活动序列（E-0306 M9：角层＝请求队列头 [`Self::switch_sequence`] 的
    /// 承载侧；背景与其余路径恒 0=SEQS[0]，E-0302 裁定范围）。
    fn new(
        format: wgpu::TextureFormat,
        extent: [u32; 2],
        mut renderer: crate::render::Model3dRenderer,
        depth: wgpu::Texture,
        now_ms: u32,
        offset_ms: i64,
        prev: Option<crate::render::SeqClock>,
        initial_sequence: usize,
    ) -> Self {
        renderer.set_active_sequence(initial_sequence);
        // 序列钟随模型建：含逐全局序列累加钟（E-0302 第 57 轮契约 5——GLBS 时长表
        // 取自渲染器的 GEOA 表）。
        let clock = renderer.sequence_span().map(|span| match prev {
            Some(c) if c.span() == span => c,
            _ => crate::render::SeqClock::reset_at_phase_with_globals(
                span,
                i64::from(now_ms),
                offset_ms,
                renderer.global_sequences(),
            ),
        });
        match &clock {
            Some(c) => renderer.render_animated_in_sequence(c.frame_ms(), c.global_times()),
            None => renderer.render_animated(0.0),
        }
        Self {
            format,
            extent,
            renderer,
            depth,
            clock,
            last_particle_ms: None,
        }
    }

    /// 粒子帧间隔（秒，E-0322 C2）：首帧返回 `0.0`，此后为 `(now_ms - prev) * 0.001`。
    fn particle_dt_secs(&mut self, now_ms: u32) -> f32 {
        let dt = match self.last_particle_ms {
            Some(prev) if now_ms > prev => (now_ms - prev) as f32 * 0.001,
            _ => 0.0,
        };
        self.last_particle_ms = Some(now_ms);
        dt
    }

    /// 本帧动画时刻（E-0302）＝`(帧内时间, 区间起点＋帧内时间)`（整数毫秒）：有序列
    /// 钟=推进一帧（同一 delta 同步推进全局序列累加钟）；无 SEQS=旧裸时间承载
    /// （二者同值）。
    fn advance_anim(&mut self, now_ms: u32, offset_ms: f32) -> (i64, i64) {
        match &mut self.clock {
            Some(c) => {
                let s = c.advance(i64::from(now_ms));
                (s.frame_ms, s.t_abs_ms)
            }
            None => {
                let t = now_ms as f32 + offset_ms;
                (t as i64, t as i64)
            }
        }
    }

    /// 按本帧时刻推进渲染器动画。骨架蒙皮只在有骨架与绑定表时写；逐帧层动画（E-0303 契约 10 翻页轨的
    /// 有效纹理号，2026-11-28 M2 刀①）与 GEOA 可见度门不依赖骨架——无骨架模型同样推进（旧「无骨架不写」
    /// 的整函数早退会让这类模型的翻页与可见度停在构造期初值）。
    fn render_animated(&mut self, frame_ms: i64) {
        if let Some(c) = &self.clock {
            self.renderer
                .render_animated_in_sequence(frame_ms, c.global_times());
        } else {
            self.renderer.render_animated(frame_ms as f32);
        }
    }

    /// 切换活动序列并重置序列钟（E-0306 增补节 M9：角层按屏序列——模型置序
    /// `FUN_6f12fa70(模型, 序号, …)` 承载形，事实⑭⑮；切换后首帧 dt=0＝E-0302
    /// 回绕核「切换后首帧门」同向）。GEOA 门、骨架键范围与逐全局序列钟随
    /// 活动序列整体换轨；切换当帧即重写姿态（同 [`Self::new`] 构造期形）。
    fn switch_sequence(&mut self, seq: usize, now_ms: i64) {
        self.renderer.set_active_sequence(seq);
        if let Some(span) = self.renderer.sequence_span() {
            self.clock = Some(crate::render::SeqClock::reset_at_phase_with_globals(
                span,
                now_ms,
                0,
                self.renderer.global_sequences(),
            ));
        }
        // 切换当帧即写回最新序列的帧 alpha、翻页与蒙皮姿态（有/无骨架模型均走 animate，
        // 与 render_animated 口径一致——E-0307 事实⑦ 3）。
        match &self.clock {
            Some(c) => self
                .renderer
                .render_animated_in_sequence(c.frame_ms(), c.global_times()),
            None => self.renderer.render_animated(0.0),
        }
    }
}

// ---------------------------------------------------------------------------
// 背景 PRE2 粒子偏好应用态（E-0326 消费）
// ---------------------------------------------------------------------------

/// 菜单背景 PRE2 全局密度偏好的窗口侧应用态（E-0326 增补一 事实⑥⑦、
/// 消费注记二/三；E-0127 逐 id `0x0b`；E-0121 事实④ 写集/回滚集；
/// E-0272 增补·刀二 OK 差异检测 11 对 `+0x248↔0x0b`；E-0289 事实⑤ 装载
/// 只做列表选择 `FUN_6f0b41a0(v)`，无应用）。
///
/// 生效时机＝Options `Particles` 的 OK 确认边沿，且控件值相对进入 Options
/// 时的初值有差异（差异检测体语义：`FUN_6f023310(0x0b,…)` →
/// `FUN_6f76f700` → `FUN_6f19a2c0` 写全局密度 `0x6fb689ec`）。产品 OK 流
/// 不产生 `PrefApplied{0x0b}`（popup 选择 case=None 不入编辑通道，且
/// `0x0b` 不在 OK 写集/Cancel 回滚集）——故以 OK 流标记 `PrefWritten` 与
/// 同边沿 `DelayedWrite{screen:3,value:2}` 承载确认，以 `RollbackRead`/
/// `UiRefreshed` 标记 Cancel；临时编辑（仅写 `ok_values`/偏好缓存）零边沿
/// ⇒ 不改发射率。从未应用 ⇒ 渲染器保持全局初值
/// [`crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT`]（1.0f）。
pub struct BackgroundParticlesPref {
    /// 最近一次确认应用的分档值（None=从未应用）。
    applied: Option<i32>,
    /// Options 进入时的控件初值（OK 差异检测基准；`ScreenSwitched{to:3}` 快照）。
    baseline: Option<i32>,
    /// `rt.log` 消费游标（只处理新事件）。
    cursor: usize,
    confirm_since_edge: bool,
    cancel_since_edge: bool,
}

impl BackgroundParticlesPref {
    pub fn new(cursor: usize) -> Self {
        Self {
            applied: None,
            baseline: None,
            cursor,
            confirm_since_edge: false,
            cancel_since_edge: false,
        }
    }

    /// 最近一次确认应用的分档（None=从未应用）。
    pub fn applied(&self) -> Option<i32> {
        self.applied
    }

    /// 消费 `rt.log` 自游标起的增量事件，返回本帧新确认的应用分档
    /// （None=无应用）。`control_value`＝控件当前值（`ok_values[0x0b]`，
    /// 缺省回退偏好缓存）。
    pub fn observe(
        &mut self,
        log: &[evtrt::ActionEvent],
        control_value: Option<i32>,
    ) -> Option<i32> {
        let start = self.cursor.min(log.len());
        let mut newly = None;
        for ev in &log[start..] {
            match ev {
                evtrt::ActionEvent::ScreenSwitched { to: 3, .. } => {
                    self.baseline = control_value;
                }
                evtrt::ActionEvent::PrefWritten { .. } => {
                    self.confirm_since_edge = true;
                    self.cancel_since_edge = false;
                }
                evtrt::ActionEvent::RollbackRead { .. } | evtrt::ActionEvent::UiRefreshed => {
                    self.cancel_since_edge = true;
                    self.confirm_since_edge = false;
                }
                evtrt::ActionEvent::DelayedWrite {
                    screen: 3,
                    value: 2,
                } => {
                    let confirm = self.confirm_since_edge || !self.cancel_since_edge;
                    let cancelled = self.cancel_since_edge;
                    self.confirm_since_edge = false;
                    self.cancel_since_edge = false;
                    if confirm && !cancelled {
                        if let Some(v) = control_value {
                            // 差异检测：与进入 Options 时初值相同=无修改，不施加
                            // （E-0272 刀二 OK 流比较存储值语义）。
                            let changed = self.baseline != Some(v);
                            if changed && self.applied != Some(v) {
                                self.applied = Some(v);
                                newly = Some(v);
                            }
                        }
                    }
                    self.baseline = None;
                }
                _ => {}
            }
        }
        self.cursor = log.len();
        newly
    }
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
    adapter_label: String,
}

impl MenuApp {
    fn new(menu: MenuRuntime, cfg: &MenuConfig) -> Self {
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

    fn frame(&mut self, el: &ActiveEventLoop) {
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
        // 背景三层（全部胶合屏；E-0233 第 70 轮增补节事实⑤——原版构造后常显、SetScreen 不改）。
        let show_model = model_bg_layers_visible(self.menu.rt.mgr.current);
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
        // Play 交接（E-0229 面2⑧ 启动体尾=世界启动面）：请求在案=菜单相位
        // 终止条件（与退出链/预算同门）。
        let exit_now = self.exit_requested
            || self.menu.exit_requested
            || self.menu.play_handoff.is_some()
            || self.budget_hit();
        if exit_now {
            self.exit_requested = true;
            el.exit();
        } else {
            redraw_window.request_redraw();
        }
    }
}

/// 首帧回读落盘（呈现面原始字节零重排——通道序随呈现面格式，见行内
/// `DUMP-FRAME` 标注；menu_preview `--dump-frame` 同源诊断面）。
fn dump_frame_to(device: &wgpu::Device, queue: &wgpu::Queue, view: &wgpu::TextureView, path: &str) {
    let tex = view.texture();
    let w = tex.size().width;
    let h = tex.size().height;
    let bpr = (w * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("menuflow-dump"),
        size: bpr as u64 * h as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("menuflow-dump-enc"),
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("dump poll");
    let data = slice.get_mapped_range().expect("dump map");
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for row in 0..h as usize {
        let start = row * bpr as usize;
        out.extend_from_slice(&data[start..start + w as usize * 4]);
    }
    drop(data);
    readback.unmap();
    let mut hh = crate::loader::installroot::Sha256::new();
    hh.update(&out);
    let digest = crate::loader::installroot::hex_lower(&hh.finalize());
    // 通道序如实标注（第 43 轮勘误）：回读对象=呈现面纹理、零重排——
    // `Bgra8Unorm`/`Bgra8UnormSrgb` 面的字节序=B,G,R,A（窗口呈现面格式=
    // 「首个非 sRGB」选择，Intel/NVIDIA Vulkan 下即 Bgra8Unorm）；此前恒印
    // `rgba` 致读数脚本 R/B 对调。文件字节保持不变（历轮帧 sha256 与读数
    // 口径可比性维持），只改标签——通道语义以本标注为准。
    let channels = if matches!(
        tex.format(),
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
    ) {
        "bgra"
    } else {
        "rgba"
    };
    match std::fs::write(path, &out) {
        Ok(()) => println!(
            "DUMP-FRAME path={path} {w}x{h} {channels} bytes={} sha256={digest}",
            out.len()
        ),
        Err(e) => println!("DUMP-FRAME-ERROR path={path} detail={e:?}"),
    }
}

/// winit VK 映射（物理键码→VK；导航键=已证键面域 {0x09,0x0D,0x20,0x1B}，
/// 修饰键=0x10/0x11/0x12（E-0117 两段体入参侧）——读数喂入用，非键面）。
fn vk_of(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Tab => Some(0x09),
        KeyCode::Enter => Some(0x0D),
        KeyCode::Space => Some(0x20),
        KeyCode::Escape => Some(0x1B),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(0x10),
        KeyCode::ControlLeft | KeyCode::ControlRight => Some(0x11),
        KeyCode::AltLeft | KeyCode::AltRight => Some(0x12),
        _ => None,
    }
}

/// 文本编辑框与列表目录上行编辑键映射（CEditBox / CMapList 键码域，E-0315/E-0317/E-0325）。
/// 须在 `vk_of` 导航键早退门之前分发，否则字母/数字/Backspace/方向键会被截断。
fn edit_engine_key_of(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Escape => Some(0x200),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(0x201),
        KeyCode::Backspace => Some(0x202),
        KeyCode::ArrowLeft => Some(0x204),
        KeyCode::ArrowRight => Some(0x206),
        KeyCode::Delete => Some(0x209),
        KeyCode::Home => Some(0x20a),
        KeyCode::End => Some(0x20b),
        _ => None,
    }
}

/// 未路由键去重键（KeyCode 无序数值面——Debug 串做去重键）。
fn vk_of_unrouted(code: KeyCode) -> u32 {
    let s = format!("{code:?}");
    let mut h: u32 = 2166136261;
    for b in s.as_bytes() {
        h = h.wrapping_mul(16777619).wrapping_add(u32::from(*b));
    }
    h
}

/// 编辑框屏按下事件路由（屏 3 选项／屏 4 档案板／屏 8|11 LAN·聊天／屏 5|6|9|10|13|14
/// 文件列表）：已证编辑键先于 `vk_of` 导航门分发，消费即止（返回 `true`）；未消费返回
/// `false` 落回调用方导航尾（`vk_of`→`feed_face`）。多字符文本逐字全喂（consume-stop
/// 语义落在单字投递，E-0244① sink 链）。
///
/// 键码域=`edit_engine_key_of`（E-0174 D7 键码门表在档落码单源）；字符域=宿主文本逐码位
/// （E-0122b F5 case2 字符流形）；Ctrl/Alt 按住=字符域不放行（组合键不入编辑框）。
/// 屏 4 臂=C-SP4-KB（E-0315 收口注记五）：ESC `0x200` 由本函数过滤、保留给弹窗关闭/屏
/// 退回导航链（与屏 8|11 同形）。
pub(super) fn route_editbox_press(
    menu: &mut MenuRuntime,
    now: f64,
    mods: &InputReadings,
    code: KeyCode,
    text: Option<&str>,
) -> bool {
    menu.rt.set_timer_clock(now);
    match menu.rt.mgr.current {
        Some(3) => {
            if let Some(ek) = edit_engine_key_of(code) {
                if menu.feed_options_key(ek) {
                    return true;
                }
            }
            if !mods.ctrl && !mods.alt {
                if let Some(text) = text {
                    let mut consumed = false;
                    for ch in text.chars().filter(|c| !c.is_control()) {
                        if menu.feed_options_char(ch) {
                            consumed = true;
                        }
                    }
                    if consumed {
                        return true;
                    }
                }
            }
            false
        }
        Some(4) => {
            // C-SP4-KB（E-0315 收口注记五）：屏 4 档案板 `NewProfileEditBox` 键入——
            // `feed_profile_key`（槽 21 键表）／`feed_profile_char`（槽 20 插入形）为
            // runtime.rs R128 备接口。ESC (0x200) 保留给弹窗关闭/屏退回导航链。
            if let Some(ek) = edit_engine_key_of(code).filter(|&k| k != 0x200) {
                if menu.feed_profile_key(ek) {
                    return true;
                }
            }
            if !mods.ctrl && !mods.alt {
                if let Some(text) = text {
                    let mut consumed = false;
                    for ch in text.chars().filter(|c| !c.is_control()) {
                        if menu.feed_profile_char(ch) {
                            consumed = true;
                        }
                    }
                    if consumed {
                        return true;
                    }
                }
            }
            false
        }
        Some(8 | 11) => {
            // E-0325 C2/C5：LMJoin (8) PlayerNameEditBox 与 GameChatroom (11) ChatEditBox 键入。
            // ESC (0x200) 保留给下方弹窗关闭 / 屏退回导航链。
            if let Some(ek) = edit_engine_key_of(code).filter(|&k| k != 0x200) {
                if menu.feed_lan_key(ek) {
                    return true;
                }
            }
            if !mods.ctrl && !mods.alt {
                if let Some(text) = text {
                    let mut consumed = false;
                    for ch in text.chars().filter(|c| !c.is_control()) {
                        if menu.feed_lan_char(ch) {
                            consumed = true;
                        }
                    }
                    if consumed {
                        return true;
                    }
                }
            }
            false
        }
        Some(5 | 6 | 9 | 10 | 13 | 14) => {
            // E-0317/E-0320/E-0325：单人/局域网文件列表屏 Backspace → CMapList::vt[3] 目录上行。
            if code == KeyCode::Backspace {
                return menu.feed_skirmish_key(0x202);
            }
            false
        }
        _ => false,
    }
}

/// IME 提交文本路由：沿用现有字符域（逐码位过滤控制字符），扩 `Some(4)`（C-SP4-KB；
/// E-0244③ `0x40060068` 槽 24 OS 泵/IME 域→槽 20 OnChar 形）；无 Ctrl/Alt 门（提交文本
/// 已过组合域，与屏 3/8|11 既有 IME 臂同形）。
fn route_ime_commit(menu: &mut MenuRuntime, now: f64, text: &str) {
    menu.rt.set_timer_clock(now);
    match menu.rt.mgr.current {
        Some(3) => {
            for ch in text.chars().filter(|c| !c.is_control()) {
                let _ = menu.feed_options_char(ch);
            }
        }
        Some(4) => {
            // C-SP4-KB：屏 4 档案板 IME 提交＝case2 字符流形逐字（槽 20）。
            for ch in text.chars().filter(|c| !c.is_control()) {
                let _ = menu.feed_profile_char(ch);
            }
        }
        Some(8 | 11) => {
            for ch in text.chars().filter(|c| !c.is_control()) {
                let _ = menu.feed_lan_char(ch);
            }
        }
        _ => {}
    }
}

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
        self.tex_cache = None;
        self.compose = None;
        self.ui_target = None;
        self.final_tex = None;
        self.blit = None;
        self.blit_premult = None;
        self.gfx.take();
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
    let mut app = MenuApp::new(menu, cfg);
    if event_loop.run_app(&mut app).is_err() {
        println!("GPU-FAILED stage=window kind=event-loop-run");
        return super::MenuExit::Code(super::EXIT_GPU);
    }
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
        app.exit_requested || app.menu.exit_requested,
        app.budget_hit(),
        adapter
    );
    if app.error {
        return super::MenuExit::Code(super::EXIT_GPU);
    }
    // Play 交接面（启动体尾=世界启动；E-0229 面2⑧）：请求在案→移交世界
    // 相位（组合根 game_client 消费）。
    if let Some(handoff) = app.menu.play_handoff.take() {
        println!(
            "MENU-EXIT outcome=play map={} flags={:#x}",
            handoff.request.map_path.display(),
            handoff.request.flags
        );
        return super::MenuExit::Play(handoff);
    }
    println!("MENU-EXIT outcome=code");
    super::MenuExit::Code(super::EXIT_OK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_of_maps_menu_key_domain() {
        use winit::keyboard::KeyCode;
        assert_eq!(vk_of(KeyCode::Tab), Some(0x09));
        assert_eq!(vk_of(KeyCode::Enter), Some(0x0D));
        assert_eq!(vk_of(KeyCode::Space), Some(0x20));
        assert_eq!(vk_of(KeyCode::Escape), Some(0x1B));
        assert_eq!(vk_of(KeyCode::ShiftLeft), Some(0x10));
        assert_eq!(vk_of(KeyCode::ControlLeft), Some(0x11));
        assert_eq!(vk_of(KeyCode::AltLeft), Some(0x12));
        assert_eq!(vk_of(KeyCode::KeyA), None);
    }

    #[test]
    fn edit_engine_key_of_covers_edit_keys() {
        assert_eq!(edit_engine_key_of(KeyCode::Escape), Some(0x200));
        assert_eq!(edit_engine_key_of(KeyCode::Enter), Some(0x201));
        assert_eq!(edit_engine_key_of(KeyCode::NumpadEnter), Some(0x201));
        assert_eq!(edit_engine_key_of(KeyCode::Backspace), Some(0x202));
        assert_eq!(edit_engine_key_of(KeyCode::ArrowLeft), Some(0x204));
        assert_eq!(edit_engine_key_of(KeyCode::ArrowRight), Some(0x206));
        assert_eq!(edit_engine_key_of(KeyCode::Delete), Some(0x209));
        assert_eq!(edit_engine_key_of(KeyCode::Home), Some(0x20a));
        assert_eq!(edit_engine_key_of(KeyCode::End), Some(0x20b));
        assert_eq!(edit_engine_key_of(KeyCode::KeyA), None);
    }

    /// E-0233 第 70 轮事实⑤：三层帧写方只有构造与 ScoreScreen 退场族，SetScreen 不触 ⇒ 常规启动下全部胶合屏
    /// （屏描述符表 0x6fb69040 的屏号 0..=16）常显；无当前屏不画。旧承载 `[0, 2]` 作废。
    #[test]
    fn model_bg_layers_visible_on_every_glue_screen() {
        for s in 0..=16u8 {
            assert!(model_bg_layers_visible(Some(s)), "screen {s}");
        }
        assert!(
            model_bg_layers_visible(Some(255)),
            "屏域外的当前屏值同样有屏即画（写方与屏号无关）"
        );
        assert!(!model_bg_layers_visible(None), "无当前屏不画");
    }

    // ── 屏 4 `NewProfileEditBox` 窗口键入路由（SP4KB-W，C-SP4-KB；2026-12-10 R161）──
    // 驱动面＝`route_editbox_press`/`route_ime_commit`（window.rs 事件臂逐字委托的同一
    // 函数体＝Some(4) 分派真覆盖），非直调 runtime 接口；入场与聚焦走真实点击
    // （`mouse::feed_button`），助手生态与 runtime.rs sp4 形同源（E-0315 消费注记七）。

    const SP4WIN_TEST_CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    fn sp4win_corpus_ready() -> bool {
        std::path::Path::new(SP4WIN_TEST_CORPUS)
            .join("War3.mpq")
            .is_file()
    }

    fn sp4win_assemble() -> MenuRuntime {
        let cfg = crate::menuflow::MenuConfig {
            datadir: Some(SP4WIN_TEST_CORPUS.to_string()),
            prefs_store: crate::menuflow::PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        crate::menuflow::assemble::assemble(&cfg).expect("assemble")
    }

    fn sp4win_click(m: &mut MenuRuntime, x: i32, y: i32) {
        crate::menuflow::mouse::feed_button(
            m,
            crate::game_input::source::InputOrigin::Host,
            1,
            true,
            x,
            y,
        );
        crate::menuflow::mouse::feed_button(
            m,
            crate::game_input::source::InputOrigin::Host,
            1,
            false,
            x,
            y,
        );
    }

    /// 屏 2 点 `SinglePlayerButton` 走真实入场（延迟切换经泵；sp4_enter 同形）。
    fn sp4win_enter_screen4(m: &mut MenuRuntime) {
        let slot2 = m.slots[2].as_ref().expect("screen 2 slot");
        let rects2 = crate::render::frameui::layout_px_rects(
            &m.rt.mgr.arena,
            &slot2.tree,
            slot2.root,
            m.host,
            crate::menuflow::runtime::ui_scale_of(&m.host),
        );
        let (cx, cy) = rects2
            .iter()
            .rev()
            .find(|(fid, _)| {
                m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some("SinglePlayerButton")
            })
            .map(|(_, r)| (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32))
            .expect("SinglePlayerButton rect");
        sp4win_click(m, cx, cy);
        for step in 0..80u32 {
            if m.rt.mgr.current == Some(4) {
                break;
            }
            m.pump_case_timers(0.25 * (step as f64 + 1.0));
        }
        assert_eq!(m.rt.mgr.current, Some(4), "should enter screen 4");
        m.refresh();
    }

    /// 屏 4 布局矩形（`layout_px_rects_with_widgets` 真测叠层＝refresh/命中同一求解面，
    /// E-0315 消费注记七 C1 自适应族前提）。
    fn sp4win_rect(m: &MenuRuntime, name: &str) -> Option<[f32; 4]> {
        let slot = m.slots[4].as_ref().expect("screen 4 slot");
        #[cfg(feature = "fontraster")]
        let ov = crate::render::WidgetRenderOverlay::adaptive(
            m.text_measurer.as_ref().map(|mm| mm.handle().0),
        );
        #[cfg(not(feature = "fontraster"))]
        let ov = crate::render::WidgetRenderOverlay::adaptive(None);
        crate::render::frameui::layout_px_rects_with_widgets(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            &ov,
        )
        .iter()
        .rev()
        .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
        .map(|(_, r)| *r)
    }

    fn sp4win_edit(m: &MenuRuntime) -> &crate::glue::widgets::EditBoxState {
        &m.sp_profile.as_ref().expect("sp_profile").edit
    }

    fn sp4win_press(
        m: &mut MenuRuntime,
        code: winit::keyboard::KeyCode,
        text: Option<&str>,
    ) -> bool {
        route_editbox_press(m, 0.0, &InputReadings::default(), code, text)
    }

    /// T1/T2/T3/T4/T5/T6：屏 4 分派面向量组——字符逐字入框、槽 21 编辑键、
    /// Enter 0x201 登记读数、IME 逐字、Ctrl 门、失焦门、模态弹窗门。
    #[test]
    fn sp4win_screen4_keyboard_routes_typing_edit_keys_gates() {
        if !sp4win_corpus_ready() {
            println!("SKIP sp4win_screen4: corpus missing");
            return;
        }
        use winit::keyboard::KeyCode;
        let mut m = sp4win_assemble();
        assert_eq!(m.rt.mgr.current, Some(2));
        sp4win_enter_screen4(&mut m);

        // T5a 未聚焦：字符不入框（handle_char 未聚焦门），路由不消费。
        assert!(
            !sp4win_press(&mut m, KeyCode::KeyA, Some("a")),
            "未聚焦字符不消费"
        );
        assert_eq!(sp4win_edit(&m).text, "", "未聚焦零写入");

        // T1 点击编辑框获焦 → 字符域逐字入框。
        let r = sp4win_rect(&m, "NewProfileEditBox").expect("NewProfileEditBox 帧在场");
        let (cx, cy) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
        sp4win_click(&mut m, cx as i32, cy as i32);
        assert!(sp4win_edit(&m).focused, "框内按下＝获焦（E-0315 事实⑤）");
        for ch in "Hero".chars() {
            assert!(
                sp4win_press(&mut m, KeyCode::KeyH, Some(&ch.to_string())),
                "字符 {ch} 应消费"
            );
        }
        assert_eq!(sp4win_edit(&m).text, "Hero", "T1 字符逐字入框");

        // T2 编辑键（CEditBox 槽 21 键表）经路由消费即止。
        assert!(sp4win_press(&mut m, KeyCode::Backspace, None), "退格 0x202");
        assert_eq!(sp4win_edit(&m).text, "Her");
        assert!(sp4win_press(&mut m, KeyCode::ArrowLeft, None), "← 0x204");
        assert_eq!(sp4win_edit(&m).cursor, 2, "左移一字符");
        assert!(sp4win_press(&mut m, KeyCode::ArrowRight, None), "→ 0x206");
        assert_eq!(sp4win_edit(&m).cursor, 3, "右移还原");
        assert!(sp4win_press(&mut m, KeyCode::Home, None), "Home 0x20a");
        assert_eq!(sp4win_edit(&m).cursor, 0, "到首");
        assert!(sp4win_press(&mut m, KeyCode::ArrowRight, None), "→");
        assert!(sp4win_press(&mut m, KeyCode::Delete, None), "Delete 0x209");
        assert_eq!(sp4win_edit(&m).text, "Hr", "删 'e'（cursor 前向删）");
        assert_eq!(sp4win_edit(&m).cursor, 1, "删后 cursor 不动");
        assert!(sp4win_press(&mut m, KeyCode::End, None), "End 0x20b");
        assert_eq!(sp4win_edit(&m).cursor, 2, "到尾");
        assert!(
            !sp4win_press(&mut m, KeyCode::Delete, None),
            "cursor==len 时 Delete 零消费（delete() 空前向门）"
        );

        // T3 Enter＝0x201 登记读数（不派发 case——sp_profile 未决①口径），屏号不变。
        assert!(
            sp4win_press(&mut m, KeyCode::Enter, Some("\r")),
            "Enter 消费"
        );
        assert_eq!(
            m.sp_profile.as_ref().unwrap().last_enter_engine_key,
            Some(0x201),
            "0x201 登记读数"
        );
        assert_eq!(m.rt.mgr.current, Some(4), "Enter 不切屏（未决①不派发）");

        // T4 IME 提交（Some(4) 臂逐字；控制字符滤除形与屏 3/8|11 同）。
        route_ime_commit(&mut m, 0.0, "雷\u{0}神");
        assert_eq!(sp4win_edit(&m).text, "Hr雷神", "IME 逐字入框");

        // Ctrl 按住＝字符域不放行（字母无编辑键→落导航→unrouted 面）。
        let mut ctrl_mods = InputReadings::default();
        ctrl_mods.ctrl = true;
        assert!(
            !route_editbox_press(&mut m, 0.0, &ctrl_mods, KeyCode::KeyA, Some("a")),
            "Ctrl 按住字符域不放行"
        );
        assert_eq!(sp4win_edit(&m).text, "Hr雷神", "Ctrl 输入零写入");

        // T5b 框外点击＝零焦点写（焦点舞步形 MENU-FOCUS2-W：屏根按下无舞步＝焦点保持；
        // E-0325 增补六事实㉓ 域B bit7 置位站普查恰三类＝屏类无关静态链——旧「框外
        // 失焦」粗模型断言随 handle_press_at 舞步形改写作废）⇒键入照常消费。
        sp4win_click(&mut m, 8, 8);
        assert!(
            sp4win_edit(&m).focused,
            "框外按下＝零焦点写（焦点保持，R177 舞步形）"
        );
        assert!(
            sp4win_press(&mut m, KeyCode::KeyA, Some("a")),
            "焦点保持⇒字符照常消费"
        );
        assert_eq!(sp4win_edit(&m).text, "Hr雷神a", "键入照常入框");

        // T6 模态弹窗不消费（dialog_visible 门经路由面命中；menuflow.rs 同形开窗）。
        crate::menuflow::mouse::show_war3_dialog(&mut m, 1, "sp4win-modal", 5, None);
        assert!(crate::menuflow::mouse::dialog_blocks(&m), "弹窗在场");
        assert!(
            !sp4win_press(&mut m, KeyCode::KeyA, Some("a")),
            "模态字符不消费"
        );
        assert!(
            !sp4win_press(&mut m, KeyCode::Backspace, None),
            "模态编辑键不消费"
        );
        assert_eq!(
            sp4win_edit(&m).text,
            "Hr雷神a",
            "模态输入零写入（T5b 后基线）"
        );
    }

    /// T7：聚焦态 ESC 不被屏 4 臂吞（0x200 过滤＝C-SP4-KB 调用方保留），落既有导航尾
    /// （`vk_of`→`key_face`→`feed_face`）退回原导航屏。
    #[test]
    fn sp4win_screen4_escape_not_consumed_returns_to_navigation() {
        if !sp4win_corpus_ready() {
            println!("SKIP sp4win_screen4: corpus missing");
            return;
        }
        use winit::keyboard::KeyCode;
        let mut m = sp4win_assemble();
        sp4win_enter_screen4(&mut m);
        let r = sp4win_rect(&m, "NewProfileEditBox").expect("NewProfileEditBox 帧在场");
        sp4win_click(
            &mut m,
            ((r[0] + r[2]) * 0.5) as i32,
            ((r[1] + r[3]) * 0.5) as i32,
        );
        assert!(sp4win_edit(&m).focused, "聚焦态按 ESC");

        assert!(
            !sp4win_press(&mut m, KeyCode::Escape, Some("\u{1b}")),
            "ESC 0x200 被路由过滤＝不消费"
        );
        assert_eq!(sp4win_edit(&m).text, "", "ESC 不改变正文");

        // 导航尾＝window.rs 事件臂既有后段逐字（vk_of→key_face→feed_face）。
        let vk = vk_of(KeyCode::Escape).expect("ESC in vk_of");
        assert_eq!(vk, 0x1B, "E-0174 键码门：Escape→0x1B");
        let face = evtrt::key_face(vk);
        m.feed_face(face, &InputReadings::default());
        for step in 0..80u32 {
            if m.rt.mgr.current != Some(4) {
                break;
            }
            m.pump_case_timers(0.25 * (step as f64 + 1.0));
        }
        assert_eq!(m.rt.mgr.current, Some(2), "ESC 退回原导航（屏 4→2）");
    }
}
