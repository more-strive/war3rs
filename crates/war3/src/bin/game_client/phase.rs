//! game_client 相位壳（DOTA-START-W 2026-12-12，菜单台账 R202）：**唯一 winit
//! 事件循环**上承载「在窗菜单相位 → 装载屏停留 → 世界窗口相位」。
//!
//! 缺陷面（用户报障「点击 dota 的开始游戏…也没有进入游戏」的根因，纯工程
//! 缺陷、非行为面）：经菜单交接进世界的在窗链路此前由菜单相位与世界相位各
//! 自 `EventLoop::builder().build()`；winit 0.30.13 每进程仅允许一个事件循环，
//! 世界相位第二次建循环必返 `EventLoopError::RecreationAttempt` ⇒
//! `GPU-FAILED stage=event-loop` ⇒ 退出码 5（发布包 `afedef6d` 本机离屏复现
//! `.local/dota-start-20261212/lan-a.log`）。此前 R185/R190/LMLOAD 的 e2e 均为
//! lib 内断言、不建窗，该链路在真机上从未跑通。
//!
//! 相位序（原版对应面全部在库，零新取证）：
//! 1. **菜单相位**＝`menuflow::MenuWindowPhase`（事件臂原样转发；Play 交接在案
//!    ＝启动体尾 SetScreen(1)＋世界启动面，E-0229 面2⑧——托管形不退出循环）；
//! 2. **装载屏停留**：交接登记于装载屏首帧呈现之后；本壳在 `about_to_wait`
//!    取走交接载荷→创建 [`WorldAssemblyStepper`] 分 10 阶段单线程增量装配，每
//!    阶段之间返回事件循环重绘并 present 屏 1 装载屏（`LoadingBackground`＋
//!    `LoadingBar` MDX＋地图 `.w3i`/`.wts` 文本），喂入 E-0238 实测时间片驱动
//!    `LoadingProgress`（E-0338 G3-4「世界启动/初始化链内联周期调泵门＝单线程
//!    增量帧维持」的产品承载；LOADING-SCREEN-W R242 消除了此前同步阻塞无重绘
//!    导致的黑窗体验；E-0271④ case1/case2 停留泵由主帧每帧驱动）→装配完成并
//!    推满进度条呈出满条帧→`set_world_ready`；
//!    **装配完成且满条帧呈出即放行交接，不加任何人为最短停留**（装载屏拆除条件
//!    静态未证＝E-0238 未决⑤／E-0338 未决8 运行期时序，沿留）；
//! 3. **世界窗口相位**：复用菜单窗口句柄（E-0012/E-0139 窗口/全屏启动时一次
//!    选定，菜单与对局同窗同模式），GFX 在新 `Instance` 上重建。

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use war3::loadsrc::progress::SLICE_START;
use war3::menuflow::MenuWindowPhase;
use war3::render::WINDOW_TITLE;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::Window;

use super::cli::Args;
use super::windowed::{client_app, finish_windowed, print_windowed_mode, ClientApp, WindowSource};
use super::world_build::{WorldAssemblyStep, WorldAssemblyStepper, WorldLaunch};
use super::{menu_config, resolve_handoff, EXIT_GPU, EXIT_WORLD};

/// 当前相位。
enum Phase {
    /// 在窗菜单相位（含装载屏停留期）。
    Menu(MenuWindowPhase),
    /// 世界窗口相位。
    World(ClientApp),
}

/// 相位壳应用（`run_app` 的唯一 `ApplicationHandler`）。
struct PhaseApp {
    phase: Phase,
    suspended_menu: Option<MenuWindowPhase>,
    args: Args,
    root: PathBuf,
    started: Instant,
    /// 交接载荷已取走（只取一次；汇总行与 `MENU-EXIT outcome=play` 在此刻）。
    handoff_taken: bool,
    /// 分阶段世界装配状态机（LOADING-SCREEN-W R242；每帧推进一步后还给事件循环重绘装载屏）。
    stepper: Option<WorldAssemblyStepper>,
    /// 世界装配计时起点。
    assembly_started: Option<Instant>,
    /// 上一次装配推进时的装载屏已呈帧数（确保两阶段间至少呈出一帧装载屏）。
    last_step_frame: u64,
    /// 装配完成并推满进度条时的装载屏已呈帧数（确认满条帧呈出后放行切相位）。
    full_ready_frame: Option<u64>,
    /// 世界启动产物（装配成功后待相位切换）。
    world: Option<WorldLaunch>,
    /// 世界装配失败码（结构化行已打印；循环退出后的进程返回码）。
    launch_failed: Option<i32>,
}

impl PhaseApp {
    fn new(phase: Phase, args: Args, root: PathBuf, started: Instant) -> Self {
        Self {
            phase,
            suspended_menu: None,
            args,
            root,
            started,
            handoff_taken: false,
            stepper: None,
            assembly_started: None,
            last_step_frame: 0,
            full_ready_frame: None,
            world: None,
            launch_failed: None,
        }
    }

    /// 菜单相位推进一拍（事件批次之后）：交接取走→分阶段增量装配＋装载屏重绘→满条放行→切相位。
    fn advance_menu(&mut self, el: &ActiveEventLoop) {
        let Phase::Menu(menu) = &mut self.phase else {
            return;
        };
        if menu.handoff_registered() && !self.handoff_taken {
            self.handoff_taken = true;
            let Some(mut handoff) = menu.take_handoff() else {
                return;
            };
            let map = resolve_handoff(&self.root, &mut handoff);
            self.assembly_started = Some(Instant::now());
            self.stepper = Some(
                WorldAssemblyStepper::new(
                    self.args.clone(),
                    self.root.clone(),
                    map,
                    Some(handoff),
                    true,
                )
                .with_menu_loading_screen(),
            );
            menu.pump_loading_progress(SLICE_START);
            self.last_step_frame = menu.loading_frames_presented();
            menu.request_redraw();
            if self.last_step_frame > 0 {
                return;
            }
        }
        if self.stepper.is_some() {
            let presented = menu.loading_frames_presented();
            if presented > 0 && presented <= self.last_step_frame {
                menu.request_redraw();
                return;
            }
            let step_res = self.stepper.as_mut().expect("上行已判").step();
            match step_res {
                Ok(WorldAssemblyStep::InProgress { stage, slice }) => {
                    menu.pump_loading_progress(slice);
                    println!(
                        "PHASE world-assembly-step stage={stage} slice={slice} presented={presented} (E-0338 G3-4 增量帧维持＋E-0238 时间片)"
                    );
                    self.last_step_frame = presented;
                    menu.request_redraw();
                    return;
                }
                Ok(WorldAssemblyStep::Ready(world)) => {
                    let elapsed = self
                        .assembly_started
                        .map(|t| t.elapsed().as_millis())
                        .unwrap_or(0);
                    println!(
                        "PHASE world-assembled elapsed_ms={elapsed} (分阶段增量装配；E-0338 G3-4 内联泵门＋E-0238 时间片)"
                    );
                    self.stepper = None;
                    let slot = world.local_loading.as_ref().map(|_| {
                        world.driver.chain().world().session.local_slot_0610
                    });
                    if !menu.begin_loading_game_start(slot) && presented > 0 {
                        println!("WORLD-ENTRY-FAILED kind=local-loading-screen");
                        self.launch_failed = Some(EXIT_WORLD);
                        el.exit();
                        return;
                    }
                    self.world = Some(world);
                    menu.snap_loading_progress_full();
                    self.full_ready_frame = Some(presented);
                    if presented != 0 {
                        menu.request_redraw();
                        return;
                    }
                }
                Err(code) => {
                    self.stepper = None;
                    self.launch_failed = Some(code);
                    el.exit();
                    return;
                }
            }
        }
        if let Some(world) = self.world.as_mut() {
            if self.full_ready_frame.is_some_and(|frame| {
                frame != 0 && menu.loading_frames_presented() <= frame
            }) {
                menu.request_redraw();
                return;
            }
            if world.local_loading.is_some() {
                let custom = world.local_loading.as_ref().is_some_and(|loading| loading.custom_screen);
                let report = if menu.loading_frames_presented() == 0 && !custom {
                    super::local_match::LocalMatchLoading::synchronous_report(&world.driver)
                } else {
                    menu.take_loading_completion()
                };
                let Some(slot) = report else {
                    menu.request_redraw();
                    return;
                };
                if !world.submit_loading_completion(slot) {
                    println!("WORLD-ENTRY-FAILED kind=local-loading-report");
                    self.launch_failed = Some(EXIT_WORLD);
                    el.exit();
                    return;
                }
                let ready = world
                    .driver
                    .push_frame(war3::frame_driver::FrameInput::tick(0));
                let registered = ready.game_state == war3::netsession::state::PLAYING
                    && world.driver.act(|chain, host| {
                        host.finish_menu_game_ready(chain, || menu.clear_game_ready_screen())
                    });
                if !registered {
                    println!("WORLD-ENTRY-FAILED kind=0x1c-ready-frame");
                    self.launch_failed = Some(EXIT_WORLD);
                    el.exit();
                    return;
                }
            }
            menu.set_world_ready();
        }
        if menu.handoff_released() && self.world.is_some() {
            let cursor_position = menu.cursor_position();
            let window = menu.take_window();
            // 菜单窗口开启了 IME（menuflow 在窗 handler）；世界窗口缺省不允许
            // IME——复用句柄时复位到世界相位原状。
            if let Some(w) = &window {
                w.set_ime_allowed(false);
            } else {
                // GFX 未就绪即交接（窗口缺席）——结构化行，世界相位自建窗口。
                println!(
                    "PHASE-HANDOFF window=absent reason=menu-gfx-not-ready (世界相位自建窗口)"
                );
            }
            let world = self.world.take().expect("handoff_released ⇒ 装配产物在案");
            print_windowed_mode(&self.args, world.mode_prefs.as_ref());
            let mut app = client_app(
                world,
                &self.args,
                phase_window_source(window, cursor_position),
            );
            println!("PHASE-HANDOFF menu->world (同一事件循环同一窗口；E-0012/E-0139 同窗同模式)");
            // 世界窗口 GFX 就绪（surface/device/configure；全屏支同原入口）。
            ApplicationHandler::resumed(&mut app, el);
            if let Phase::Menu(menu) = std::mem::replace(&mut self.phase, Phase::World(app)) {
                self.suspended_menu = Some(menu);
            }
        }
    }

    fn advance_world(&mut self, el: &ActiveEventLoop) {
        let Phase::World(world) = &mut self.phase else {
            return;
        };
        if !world.should_return_to_menu() {
            return;
        }
        let Some(window) = world.window_handle() else {
            return;
        };
        let code = finish_windowed(world, self.started);
        if code != 0 {
            self.launch_failed = Some(code);
            el.exit();
            return;
        }
        let menu = match self.suspended_menu.take() {
            Some(menu) => menu,
            None => match war3::menuflow::assemble_window_phase(&menu_config(&self.args)) {
                Ok(menu) => menu,
                Err(code) => {
                    self.launch_failed = Some(code);
                    el.exit();
                    return;
                }
            },
        };
        self.handoff_taken = false;
        self.assembly_started = None;
        self.last_step_frame = 0;
        self.full_ready_frame = None;
        self.started = Instant::now();
        drop(std::mem::replace(&mut self.phase, Phase::Menu(menu)));
        if let Phase::Menu(menu) = &mut self.phase {
            println!("PHASE-HANDOFF world->score (same window and event loop)");
            menu.show_match_score(window, el);
        }
    }

    /// 循环退出后的进程返回码。
    fn exit_code(&mut self) -> i32 {
        if let Some(code) = self.launch_failed {
            return code;
        }
        let started = self.started;
        match &mut self.phase {
            Phase::Menu(menu) => menu.exit_code(),
            Phase::World(world) => finish_windowed(world, started),
        }
    }
}

/// 相位交接的窗口来源：菜单窗口句柄在案＝复用；缺席＝自建（世界窗口缺省
/// 属性，与 `--map` 直进窗口模式同形）。
fn phase_window_source(
    window: Option<Arc<Window>>,
    cursor_position: Option<winit::dpi::PhysicalPosition<f64>>,
) -> WindowSource {
    match window {
        Some(window) => WindowSource::Reuse {
            window,
            cursor_position,
        },
        None => WindowSource::Create(
            winit::window::Window::default_attributes().with_title(WINDOW_TITLE),
        ),
    }
}

impl ApplicationHandler for PhaseApp {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        match &mut self.phase {
            Phase::Menu(menu) => ApplicationHandler::resumed(menu, el),
            Phase::World(world) => ApplicationHandler::resumed(world, el),
        }
    }

    fn suspended(&mut self, el: &ActiveEventLoop) {
        match &mut self.phase {
            Phase::Menu(menu) => ApplicationHandler::suspended(menu, el),
            Phase::World(world) => ApplicationHandler::suspended(world, el),
        }
    }

    fn window_event(
        &mut self,
        el: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match &mut self.phase {
            Phase::Menu(menu) => {
                ApplicationHandler::window_event(menu, el, window_id, event);
            }
            Phase::World(world) => {
                ApplicationHandler::window_event(world, el, window_id, event);
            }
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // 关窗、预算耗尽或 GPU 失败已请求退出时，不再装配下一阶段或创建新设备。
        if !el.exiting() {
            match self.phase {
                Phase::Menu(_) => self.advance_menu(el),
                Phase::World(_) => self.advance_world(el),
            }
        }
    }

    fn exiting(&mut self, el: &ActiveEventLoop) {
        match &mut self.phase {
            Phase::Menu(menu) => ApplicationHandler::exiting(menu, el),
            Phase::World(world) => ApplicationHandler::exiting(world, el),
        }
    }
}

/// 经在窗菜单相位进世界的总入口（`--map` 缺席∧非无头）。**本进程唯一一次**
/// `EventLoop::builder().build()`。
pub(super) fn run_windowed_menu(args: Args, root: PathBuf, started: Instant) -> i32 {
    let cfg = menu_config(&args);
    let menu = match war3::menuflow::assemble_window_phase(&cfg) {
        Ok(m) => m,
        Err(code) => return code,
    };
    run_phase(PhaseApp::new(Phase::Menu(menu), args, root, started))
}

pub(super) fn run_windowed_loadfile(
    args: Args,
    root: PathBuf,
    map: String,
    started: Instant,
) -> i32 {
    let mut stepper = WorldAssemblyStepper::new(
        args.clone(),
        root.clone(),
        map.clone(),
        None,
        false,
    );
    match stepper.step() {
        Ok(_) => {}
        Err(code) => return code,
    }
    if !stepper.custom_local_loading() {
        return match super::world_build::finish_synchronous(stepper) {
            Ok(launch) => run_windowed_world(launch, args, root, started),
            Err(code) => code,
        };
    }
    let cfg = menu_config(&args);
    let mut menu = match war3::menuflow::assemble_window_phase(&cfg) {
        Ok(menu) => menu,
        Err(code) => return code,
    };
    if !menu.begin_loadfile(map) {
        println!("WORLD-ENTRY-FAILED kind=local-loading-screen");
        return EXIT_WORLD;
    }
    let mut app = PhaseApp::new(Phase::Menu(menu), args, root, started);
    app.handoff_taken = true;
    app.assembly_started = Some(Instant::now());
    app.stepper = Some(stepper.with_menu_loading_screen());
    run_phase(app)
}

pub(super) fn run_windowed_world(
    launch: WorldLaunch,
    args: Args,
    root: PathBuf,
    started: Instant,
) -> i32 {
    print_windowed_mode(&args, launch.mode_prefs.as_ref());
    let world = client_app(launch, &args, phase_window_source(None, None));
    run_phase(PhaseApp::new(Phase::World(world), args, root, started))
}

fn run_phase(mut app: PhaseApp) -> i32 {
    let event_loop = match EventLoop::builder().build() {
        Ok(el) => el,
        Err(e) => {
            println!("GPU-FAILED stage=event-loop kind={e:?}");
            return EXIT_GPU;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    if let Err(e) = event_loop.run_app(&mut app) {
        println!("GPU-FAILED stage=run_app kind={e:?}");
        return EXIT_GPU;
    }
    app.exit_code()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 窗口来源折算：句柄在案＝复用；缺席＝自建（两支互斥）。
    #[test]
    fn window_source_reuses_handle_or_creates() {
        assert!(matches!(
            phase_window_source(None, Some(winit::dpi::PhysicalPosition::new(12.0, 34.0))),
            WindowSource::Create(_)
        ));
    }
}
