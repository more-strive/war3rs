//! menuflow 在窗·**托管菜单相位**（`MenuWindowPhase`；DOTA-START-W 2026-12-12，
//! 菜单台账 R202）。
//!
//! winit 0.30 每进程仅允许一个 `EventLoop`：经菜单交接进世界相位的在窗链路
//! 此前由菜单相位与世界相位各自建循环，世界相位第二次 `build()` 必返
//! `EventLoopError::RecreationAttempt`。本类型把在窗菜单相位做成可被组合根
//! 事件循环驱动的 [`ApplicationHandler`]——事件臂原样转发 [`MenuApp`]，相位
//! 边界由宿主按序驱动：
//!
//! 1. [`MenuWindowPhase::handoff_registered`]（Play 交接在案＝启动体尾 SetScreen(1)
//!    ＋世界启动面，E-0229 面2⑧）→ [`MenuWindowPhase::take_handoff`]（取走载荷；
//!    汇总行与 `MENU-EXIT outcome=play` 同一输出面）；
//! 2. 宿主在装载屏在屏期间执行世界装配（E-0338 G3-4 内联泵门帧维持的产品
//!    承载；停留泵 [`crate::menuflow::loading_hold::LoadingHold`] 由主帧每帧
//!    驱动）→ [`MenuWindowPhase::set_world_ready`]；
//! 3. [`MenuWindowPhase::handoff_released`] → [`MenuWindowPhase::take_window`]
//!    （释放 GFX、保留窗口句柄供世界相位复用——E-0012/E-0139：窗口/全屏启动
//!    时一次选定，菜单与对局同窗同模式）。
//!
//! 行为面零新证：全部为既有 [`MenuApp`] 的事件臂与 [`super::run_windowed`]
//! 的汇总输出面；本类型只承载「交接不退出循环」的相位边界。

use std::sync::Arc;
use std::time::Instant;

use super::*;
use crate::menuflow::PlayHandoff;
use winit::window::Window;

/// 托管形在窗菜单相位（事件循环由组合根持有）。
pub struct MenuWindowPhase {
    app: MenuApp,
    started: Instant,
    /// 汇总行只打印一次（交接取走时）。
    summary_printed: bool,
}

impl MenuWindowPhase {
    /// `started`＝装配起点（`SUMMARY elapsed_ms` 基准，与 [`super::run_windowed`]
    /// 同式：装配前取）。crate 内构造（外部经
    /// [`crate::menuflow::assemble_window_phase`]）。
    pub(crate) fn new(menu: MenuRuntime, cfg: &MenuConfig, started: Instant) -> Self {
        println!(
            "MODE menuflow=1 windowed=1 hosted=1 (winit event loop held by the composition root; budgets frames={:?} ms={:?})",
            cfg.budget_frames, cfg.budget_ms
        );
        Self {
            app: MenuApp::new(menu, cfg, true),
            started,
            summary_printed: false,
        }
    }

    /// Play 交接在案（装载屏停留中）。
    pub fn handoff_registered(&self) -> bool {
        self.app.handoff_hold
    }

    /// 交接放行：交接在案 ∧ 世界装配完成（宿主置位）。
    pub fn handoff_released(&self) -> bool {
        self.app.handoff_hold && self.app.world_ready
    }

    /// 取走交接载荷（只一次；`None`＝尚未登记或已取走）。首次调用打印在窗
    /// 菜单汇总行与 `MENU-EXIT outcome=play`（两形同一输出面；`exited=` 计入
    /// 相位结束）。
    pub fn take_handoff(&mut self) -> Option<PlayHandoff> {
        if !self.app.handoff_hold {
            return None;
        }
        let handoff = self.app.menu.play_handoff.take();
        if !self.summary_printed {
            self.summary_printed = true;
            print_window_summary(&mut self.app, self.started, true);
            if let Some(h) = &handoff {
                print_menu_exit_play(h);
            }
        }
        handoff
    }

    /// 世界装配完成读数（停留泵 case1 的会话装载查询输入＋交接放行门）。
    pub fn set_world_ready(&mut self) {
        self.app.world_ready = true;
    }

    /// Enter the shared loading phase for an explicit local map request.
    pub fn begin_loadfile(&mut self, map: String) -> bool {
        self.app.menu.loading_map_path_pending = Some(map);
        self.app.menu.switch_with_audio(1, "loadfile");
        self.app.handoff_hold = self.app.menu.loading_hold_on_screen();
        self.app.defer_loading_game_start = self.app.handoff_hold;
        self.app.handoff_hold
    }

    /// Deliver the GameStart budget pump after the local start reached its loading station.
    pub fn begin_loading_game_start(&mut self, slot: Option<i32>) -> bool {
        self.app.defer_loading_game_start = false;
        if let Some(slot) = slot {
            if !self.app.menu.loading_hold_on_screen() {
                return false;
            }
            let loading = self.app.menu.loading.as_mut().expect("loading screen on screen");
            loading.bind_completion_slot(slot);
            self.app.loading_hold.bind_local_session();
        }
        true
    }

    pub fn take_loading_completion(&mut self) -> Option<i32> {
        self.app.menu.loading.as_mut()?.take_completion_report()
    }

    /// Glue screen and screen audio exit from the local GameReady callback.
    pub fn clear_game_ready_screen(&mut self) {
        let menu = &mut self.app.menu;
        menu.rt.mgr.clear_glue_screen();
        menu.director.stop_screen_music();
    }

    /// 托管形下屏 1 装载屏已呈现帧数（LOADING-SCREEN-W R242：宿主据以确认装载屏已上屏
    /// 再分阶段推进世界装配，并在装配完满进度再呈现一帧后切入世界相位）。
    pub fn loading_frames_presented(&self) -> u64 {
        self.app.loading_frames_presented
    }

    /// 喂入 E-0238 进度时间片（世界装配每阶段后调用；`FUN_6f2b3590`→`FUN_6f2b4fd0` 单源）。
    pub fn pump_loading_progress(&mut self, slice: f32) {
        self.app.menu.pump_loading_progress(slice);
    }

    /// 将装载进度条推至满标度（装配完结前最后一帧呈现满进度条）。
    pub fn snap_loading_progress_full(&mut self) {
        self.app.menu.snap_loading_progress_full();
    }

    /// 请求窗口重绘一帧（分阶段装配每步之后驱动下一帧装载屏绘制）。
    pub fn request_redraw(&self) {
        if let Some(gfx) = self.app.gfx.as_ref() {
            gfx.window.request_redraw();
        }
    }

    /// 当前窗口内最近一次宿主光标位置，供释放窗口前读取。
    pub fn cursor_position(&self) -> Option<winit::dpi::PhysicalPosition<f64>> {
        let position = self.app.cursor_position?;
        let size = self.app.gfx.as_ref()?.window.inner_size();
        ((0.0..f64::from(size.width)).contains(&position.x)
            && (0.0..f64::from(size.height)).contains(&position.y))
        .then_some(position)
    }

    /// 相位切换：释放 GFX（与 [`MenuApp`] 的 `exiting` 清理同序），保留窗口
    /// 句柄交世界相位复用。`None`＝窗口未建（GFX 未就绪即交接——结构化缺席，
    /// 由宿主自建窗口）。
    pub fn take_window(&mut self) -> Option<Arc<Window>> {
        self.app.cursor_position = None;
        self.app.release_gfx()
    }

    /// E-0177 `FUN_6f391f50`: return from the world to ScoreScreen on the same window.
    pub fn show_match_score(&mut self, window: Arc<Window>, el: &ActiveEventLoop) {
        self.app.handoff_hold = false;
        self.app.defer_loading_game_start = false;
        self.app.world_ready = false;
        self.app.loading_frames_presented = 0;
        self.app.loading_hold = Default::default();
        self.app.last_hold_step = None;
        self.app.mods = Default::default();
        self.app.started = None;
        self.app.presented = 0;
        self.app.fps = Default::default();
        self.app.menu.fps_text = None;
        self.summary_printed = false;
        self.app.menu.lan_net.stop();
        let mgr = &mut self.app.menu.rt.mgr;
        if mgr.global_request == Some(crate::glue::cases::GAME_MODE_SENTINEL_IDLE) {
            mgr.write_global_request(crate::glue::ingame::screen::MAIN_MENU);
        }
        self.app.menu.switch_with_audio(
            crate::glue::ingame::screen::SCORE_SCREEN as u8,
            "match-score",
        );
        self.app.attach_window(window, el);
    }

    /// 菜单相位退出码（事件循环因关窗/退出链/预算/GPU 失败结束、且未发生交接
    /// 时）。汇总行与 `MENU-EXIT outcome=code` 在此补打——与
    /// [`super::run_windowed`] 循环退出后的输出面逐行等价（GPU 失败只出汇总行
    /// 不出 `MENU-EXIT`；交接在案时汇总行已由 [`Self::take_handoff`] 打印）。
    pub fn exit_code(&mut self) -> i32 {
        let errored = self.app.error;
        if !self.summary_printed {
            self.summary_printed = true;
            let phase_exited = self.app.exit_requested || self.app.menu.exit_requested;
            print_window_summary(&mut self.app, self.started, phase_exited);
            if !errored {
                println!("MENU-EXIT outcome=code");
            }
        }
        if errored {
            crate::menuflow::EXIT_GPU
        } else {
            crate::menuflow::EXIT_OK
        }
    }
}

impl MenuApp {
    /// 相位切换期的 GFX 释放（与 `exiting` 同序：先落 surface/device 所依赖
    /// 的管线与附着，最后落 GFX 壳自身；窗口 `Arc` 交出）。
    fn release_gfx(&mut self) -> Option<Arc<Window>> {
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
        self.gfx.take().map(|g| g.window)
    }
}

impl ApplicationHandler for MenuWindowPhase {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        ApplicationHandler::resumed(&mut self.app, el);
    }

    fn suspended(&mut self, el: &ActiveEventLoop) {
        ApplicationHandler::suspended(&mut self.app, el);
    }

    fn window_event(
        &mut self,
        el: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        ApplicationHandler::window_event(&mut self.app, el, window_id, event);
    }

    fn exiting(&mut self, el: &ActiveEventLoop) {
        ApplicationHandler::exiting(&mut self.app, el);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 退出链/关窗恒终止（两形同门；与改前 `exit_now` 逐位等价）。
    #[test]
    fn exit_chain_always_terminates() {
        for hosted in [false, true] {
            for handoff in [false, true] {
                for budget in [false, true] {
                    assert_eq!(
                        frame_exit_decision(hosted, true, budget, handoff),
                        FrameExit::Exit,
                        "退出链/关窗 (hosted={hosted} handoff={handoff} budget={budget})"
                    );
                }
            }
        }
    }

    /// Play 交接在案：非托管形＝终止（`run_windowed` 返回 `MenuExit::Play` 的
    /// 既有语义，预算命中亦同）；托管形＝装载屏停留、循环不退出（停留期诊断
    /// 预算不终止菜单相位）。
    #[test]
    fn handoff_terminates_unhosted_but_holds_when_hosted() {
        for budget in [false, true] {
            assert_eq!(
                frame_exit_decision(false, false, budget, true),
                FrameExit::Exit
            );
            assert_eq!(
                frame_exit_decision(true, false, budget, true),
                FrameExit::Hold
            );
        }
        assert_eq!(
            frame_exit_decision(false, false, false, false),
            FrameExit::Continue
        );
        assert_eq!(
            frame_exit_decision(true, false, false, false),
            FrameExit::Continue
        );
        // 无交接时预算命中＝终止（两形同门）。
        assert_eq!(
            frame_exit_decision(false, false, true, false),
            FrameExit::Exit
        );
        assert_eq!(
            frame_exit_decision(true, false, true, false),
            FrameExit::Exit
        );
    }
}
