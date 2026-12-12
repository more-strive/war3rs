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
//!    取走交接载荷→同步执行世界装配（E-0338 G3-4「世界启动/初始化链内联周期
//!    调泵门＝单线程增量帧维持」的产品承载——装配期间装载屏保持在场；
//!    E-0271④ case1/case2 停留泵由主帧每帧驱动）→`set_world_ready`；
//!    **世界装配完成即放行交接，不加任何人为最短停留**（装载屏拆除条件的
//!    静态证据未给＝E-0238 未决⑤／E-0338 未决8 运行期时序，沿留）；
//! 3. **世界窗口相位**：复用菜单窗口句柄（E-0012/E-0139 窗口/全屏启动时一次
//!    选定，菜单与对局同窗同模式），GFX 在新 `Instance` 上重建。
//!
//! 已知差距（如实登记，不冒充原版形）：世界装配为同步段——装配期间不重绘
//! （原版＝内联泵门逐站重绘）；停留时长＝产品世界装配耗时。

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use war3::menuflow::MenuWindowPhase;
use war3::render::WINDOW_TITLE;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::Window;

use super::cli::Args;
use super::windowed::{client_app, finish_windowed, print_windowed_mode, ClientApp, WindowSource};
use super::world_build::{launch_world, WorldLaunch};
use super::{menu_config, resolve_handoff, EXIT_GPU};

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
    args: Args,
    root: PathBuf,
    started: Instant,
    /// 交接载荷已取走（只取一次；汇总行与 `MENU-EXIT outcome=play` 在此刻）。
    handoff_taken: bool,
    /// 世界启动产物（装配成功后待相位切换）。
    world: Option<WorldLaunch>,
    /// 世界装配失败码（结构化行已打印；循环退出后的进程返回码）。
    launch_failed: Option<i32>,
}

impl PhaseApp {
    fn new(menu: MenuWindowPhase, args: Args, root: PathBuf, started: Instant) -> Self {
        Self {
            phase: Phase::Menu(menu),
            args,
            root,
            started,
            handoff_taken: false,
            world: None,
            launch_failed: None,
        }
    }

    /// 菜单相位推进一拍（事件批次之后）：交接取走→世界装配→放行→切相位。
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
            let world_launch_t0 = Instant::now();
            match launch_world(&self.args, &self.root, &map, Some(handoff), true) {
                Ok(world) => {
                    println!(
                        "PHASE world-assembled elapsed_ms={} (装载屏在场期同步装配；E-0338 G3-4 内联泵门的产品承载)",
                        world_launch_t0.elapsed().as_millis()
                    );
                    self.world = Some(world);
                    menu.set_world_ready();
                }
                Err(code) => {
                    self.launch_failed = Some(code);
                    el.exit();
                }
            }
        }
        if menu.handoff_released() && self.world.is_some() {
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
            let mut app = client_app(world, &self.args, phase_window_source(window));
            println!("PHASE-HANDOFF menu->world (同一事件循环同一窗口；E-0012/E-0139 同窗同模式)");
            // 世界窗口 GFX 就绪（surface/device/configure；全屏支同原入口）。
            ApplicationHandler::resumed(&mut app, el);
            self.phase = Phase::World(app);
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
fn phase_window_source(window: Option<Arc<Window>>) -> WindowSource {
    match window {
        Some(reused) => WindowSource::Reuse(reused),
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
        self.advance_menu(el);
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
    let event_loop = match EventLoop::builder().build() {
        Ok(el) => el,
        Err(e) => {
            println!("GPU-FAILED stage=event-loop kind={e:?}");
            return EXIT_GPU;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = PhaseApp::new(menu, args, root, started);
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
        assert!(matches!(phase_window_source(None), WindowSource::Create(_)));
    }
}
