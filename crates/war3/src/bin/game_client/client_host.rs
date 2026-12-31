//! 对局启动和 tick 所需的宿主读数、通知和计数。

use war3::tick_runtime::{HudRefreshCause, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::worldclock::ClockEvent;
use war3::worldstart::WorldStartHost;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum LocalGameReady {
    #[default]
    Inactive,
    Subscribed {
        clear_glue: bool,
    },
    AwaitingGlueExit,
    Active,
}

// ---------------------------------------------------------------------------
// 宿主钩实现（WorldStartHost + WorldTickHost；war3_game `BinHost` 同纪律）
// ---------------------------------------------------------------------------

/// 引擎外域读数的入口侧供给（读数显式给值+journal 落档由库承载；语义未证面
/// 不猜数值）。
#[derive(Debug, Clone)]
pub(super) struct ClientHost {
    /// JASS 会话门（FUN_6f7e3200 返 0 面；缺省=会话脚本面 Scanned）。
    pub(super) jass_gate: bool,
    /// 速率档实参（事实I：调用方显式给值）。
    pub(super) rate_tier: u32,
    /// 命令缓冲信用余额（每步 25ms，有限——PAUSED 回充形态要求有限否则 turn
    /// 环不退，tick_runtime 档头纪律；事实H 单机供给路未证=诊断供给）。
    pub(super) credit_grants: u32,
    /// GameTick 命令泵链通知计数。
    pub(super) game_ticks_pumped: usize,
    /// HUD 刷新通知计数（宿主契约面审计）。
    pub(super) hud_refreshes: usize,
    /// 脚本车道定时器域读数（`--timer-clock ts`）：门=开、[timer+0x48] 刷新
    /// 源=帧 ts 算术秒（供给策略声明见 USAGE/模块头；写方未证=E-0231 未决⑧
    /// ——显式输入非引擎语义断言）。正式本地对局缺省使用累计游戏时间。
    pub(super) timer_clock: bool,
    /// 族 +0x48 刷新读数当前值（帧前由入口逐帧供给）。
    pub(super) now_sec: f32,
    pub(super) local_game_ready: LocalGameReady,
}

impl ClientHost {
    pub(super) fn finish_menu_game_ready(
        &mut self,
        chain: &mut WorldEntryChain,
        clear_glue: impl FnOnce(),
    ) -> bool {
        if self.local_game_ready != LocalGameReady::AwaitingGlueExit {
            return false;
        }
        clear_glue();
        self.local_game_ready = LocalGameReady::Active;
        chain.register_tick_handlers();
        true
    }
}

impl WorldStartHost for ClientHost {
    // 会话门/世界初始化/切换清扫/0x104 门/地图集门=对局上下文位形读数
    // （war3_game `BinHost` 先例；真写方证据归 E-0231 域）。
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn world_init(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        self.jass_gate
    }
    fn rate_idx_param(&mut self) -> u32 {
        self.rate_tier
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for ClientHost {
    fn on_game_ready(&mut self, pump_slot: u8) -> bool {
        let LocalGameReady::Subscribed { clear_glue } = self.local_game_ready else {
            return false;
        };
        // E-0342 B1: 6f284c60 unsubscribes before testing event +0x10.
        self.local_game_ready = LocalGameReady::Inactive;
        if pump_slot != 0 {
            return false;
        }
        if clear_glue {
            self.local_game_ready = LocalGameReady::AwaitingGlueExit;
            return false;
        }
        self.local_game_ready = LocalGameReady::Active;
        true
    }
    fn use_unit_walk_for_point_orders(&self) -> bool {
        self.local_game_ready == LocalGameReady::Active
    }
    fn cgameui_present(&mut self) -> bool {
        self.local_game_ready == LocalGameReady::Active
    }
    fn cgameui_258_zero(&mut self) -> bool {
        // E-0193: CGameUI +0x258 starts at zero. The local pause/resume
        // writers still need their participant and UI state inputs.
        self.local_game_ready == LocalGameReady::Active
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        // E-0342 C2/D3: the manager initializes +0x3c to zero.
        self.local_game_ready == LocalGameReady::Active
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        // 有限信用：每步 25ms，余额尽=枯竭（缓冲断环冻结通路）。
        if self.credit_grants == 0 {
            return None;
        }
        self.credit_grants -= 1;
        Some(25)
    }
    fn command_pump(&mut self, _event: ClockEvent) {
        self.game_ticks_pumped += 1;
    }
    fn hud_refresh(&mut self, _cause: HudRefreshCause) {
        self.hud_refreshes += 1;
    }
    fn timer_gate_38(&mut self) -> bool {
        self.timer_clock || self.local_game_ready == LocalGameReady::Active
    }
    fn timer_game_tick_now(&mut self, game_ms: i32) -> f32 {
        if self.timer_clock {
            self.now_sec
        } else {
            // E-0342 C2/C3: the playing session's primary heap follows game time.
            game_ms as f32 / 1000.0
        }
    }
}
