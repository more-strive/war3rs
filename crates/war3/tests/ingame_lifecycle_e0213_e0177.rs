//! P2 刀B 验收：对局生命周期闭环相位机（装载 → 对局 → 暂停/恢复 → 退出 →
//! 结算 → 回主菜单）静态时序。
//!
//! 证据锚（全部在库，零新取证）：
//! - E-0213 面②/面四 + 刀19 编排契约（`camstate` HostModel 12 站）：暂停命令对
//!   0xa0001/0xa0002、状态字节 1/2、发送核、四暂停入口写 `CGameUI+0x25c=1`、
//!   引擎旗标 `+0x22bc` 翻转形、暂停冻结=平移 tick 门链静态锚；
//! - E-0167/E-0192（ESC 三 Panel）：MainPanel case0 `PauseButton` →
//!   `FUN_6f3a53b0` 切换钮 = 对局内暂停 UI 入口；
//! - E-0177/E-0196/E-0126（结算段）：GOM 三 case → 离场链 → `SetScreen(0xc)`
//!   结算屏 / SS 退场族 + `0x11` 哨兵 → 主菜单。
//!
//! 世界推进（Live 相位 tick 驱动）不在本刀：Live 只经 `world_start` 的既有
//! 时序模型断言进入，不驱动任何 tick。非法迁移/未证迁移（case0 NoAction 支、
//! case1 通道通知后的投递）显式拒绝或 Held，不猜。

use war3::camstate::{self, pause_vtables, WriteBase};
use war3::glue::cases;
use war3::glue::gameover::{self, ContinueRoute, QuitRoute, SettleStep, SettleTerminal};
use war3::glue::gameui;
use war3::glue::ingame::{
    self, screen, Lifecycle, Phase, SettleResult, Step, Violation, PAUSE_EMIT, RESUME_EMIT,
};
use war3::mapload::loadchain_flow::Branch;

/// 装载链到 WaitWorld（§13 实测时序的模型化前段：装载屏→构造→转 0x11）。
fn lifecycle_at_wait_world() -> Lifecycle {
    let mut lc = Lifecycle::new();
    lc.dispatch(Branch::Map).unwrap();
    lc.enter_loading().unwrap();
    lc.construct_ui().unwrap();
    lc.enter_no_screen().unwrap();
    assert_eq!(lc.phase(), Phase::WaitWorld);
    lc
}

/// 全链静态时序：装载 → 对局 → 暂停 → 恢复 → 退出 → 结算 → 回主菜单。
#[test]
fn full_chain_load_pause_resume_exit_settle_back() {
    let mut lc = lifecycle_at_wait_world();

    // 暂停 → 恢复（命令对发射，E-0213 面② 定案）。
    assert_eq!(lc.pause().unwrap(), PAUSE_EMIT);
    assert!(lc.paused());
    assert_eq!(lc.pause(), Err(Violation::AlreadyPaused));
    assert_eq!(lc.resume().unwrap(), RESUME_EMIT);
    assert!(!lc.paused());

    // 退出 → 结算（case2 离场链，入口默认 exit_flag=1 → SetScreen(0xc)）→ 回主菜单。
    lc.end_game().unwrap();
    assert_eq!(lc.phase(), Phase::Ending);
    assert_eq!(
        lc.gom_event(
            gameover::event::LEAVE,
            true,
            gameover::field::EXIT_FLAG_DEFAULT
        )
        .unwrap(),
        SettleResult::ScoreScreen
    );
    assert_eq!(lc.phase(), Phase::ScoreScreen);
    lc.return_to_menu().unwrap();
    assert_eq!(lc.phase(), Phase::BackToGlue);

    // 发射记录保序；迹 = 装载屏 → 无屏 → 结算屏 → 主菜单。
    assert_eq!(lc.pause_emits(), &[PAUSE_EMIT, RESUME_EMIT]);
    assert_eq!(
        lc.trace(),
        &[
            screen::LOADING,
            screen::NO_SCREEN,
            screen::SCORE_SCREEN,
            screen::MAIN_MENU
        ]
    );
    assert_eq!(lc.in_game_phase(), Some(Phase::WaitWorld));
}

/// 暂停/恢复守卫真值表（非法迁移显式拒绝）。
#[test]
fn pause_resume_guards_truth_table() {
    let mut lc = Lifecycle::new();
    assert_eq!(lc.pause(), Err(Violation::PauseNotInGame));
    lc.dispatch(Branch::Map).unwrap();
    lc.enter_loading().unwrap();
    assert_eq!(
        lc.pause(),
        Err(Violation::PauseNotInGame),
        "装载屏期非对局相位，不得发射暂停命令对"
    );
    lc.construct_ui().unwrap();
    lc.enter_no_screen().unwrap();
    assert_eq!(lc.resume(), Err(Violation::NotPaused));
    assert!(lc.pause().is_ok());
    assert_eq!(lc.pause(), Err(Violation::AlreadyPaused));
    assert!(lc.resume().is_ok());

    // Ending 相位（GOM 模态接管输入）不可再暂停。
    lc.end_game().unwrap();
    assert_eq!(lc.pause(), Err(Violation::PauseNotInGame));

    // 新增违例的 reason 全部非空（断言消息/日志可用）。
    for v in [
        Violation::PauseNotInGame,
        Violation::AlreadyPaused,
        Violation::NotPaused,
        Violation::GomNotEnding,
        Violation::UnknownGomCode,
    ] {
        assert!(!v.reason().is_empty(), "{v:?} reason 为空");
    }
}

/// 暂停入口锚交叉对合：ESC PauseButton → 切换钮 → 命令对 → 12 站编排契约。
#[test]
fn pause_entry_anchors_esc_button_toggle_and_hosts() {
    // ESC MainPanel case0 PauseButton 的处理器 = UI 切换钮（对局内暂停入口，
    // E-0167 A2-5 × E-0192 事实① × E-0213 面② 三源同址）。
    let c0 = cases::esc_main_case(0).expect("ESC_MAIN_CASES 缺 case0");
    assert_eq!(c0.handler_va, pause_vtables::FN_UI_TOGGLE);
    assert_eq!(c0.handler_va, camstate::TOGGLE.va);

    // 切换钮 +0x170 翻转二选一：0→暂停核，非 0→恢复核。
    assert_eq!(camstate::toggle_branch(0), pause_vtables::FN_SEND_PAUSE);
    assert_eq!(camstate::toggle_branch(1), pause_vtables::FN_SEND_UNPAUSE);

    // 命令对 canon（camstate 单一源）。
    assert_eq!(PAUSE_EMIT.cmd, camstate::CMD_PAUSE);
    assert_eq!(PAUSE_EMIT.cmd, 0xa0001);
    assert_eq!(RESUME_EMIT.cmd, camstate::CMD_UNPAUSE);
    assert_eq!(RESUME_EMIT.cmd, 0xa0002);
    assert_eq!(PAUSE_EMIT.state_byte, camstate::PAUSE_STATE_PAUSE);
    assert_eq!(RESUME_EMIT.state_byte, camstate::PAUSE_STATE_RESUME);
    assert_eq!(PAUSE_EMIT.send_core_va, 0x6f27df60);
    assert_eq!(RESUME_EMIT.send_core_va, 0x6f3496b0);

    // EscMenu 域四暂停入口：发送核=暂停核 + 写 CGameUI+0x25c=1（E-0213 宿主带）。
    assert_eq!(camstate::PAUSE_HOSTS.len(), 4);
    for h in camstate::PAUSE_HOSTS.iter() {
        assert_eq!(h.send_core, pause_vtables::FN_SEND_PAUSE, "{}", h.name);
        assert!(
            h.writes.contains(&(
                WriteBase::CGameUI,
                camstate::pause_flags::CGAMEUI_PAUSE_SENT,
                1
            )),
            "{} 缺 +0x25c=1 写站",
            h.name
        );
    }
    // 恢复四入口：发送核=恢复核。
    assert_eq!(camstate::RESUME_HOSTS.len(), 4);
    for h in camstate::RESUME_HOSTS.iter() {
        assert_eq!(h.send_core, pause_vtables::FN_SEND_UNPAUSE, "{}", h.name);
    }
    // 编排站全表 12（暂停四+会话带二+恢复四+中枢+切换钮）。
    assert_eq!(camstate::pause_family_hosts().count(), 12);

    // 引擎旗标 +0x22bc 翻转形 + 宿主域单一源对合。
    assert_eq!(camstate::pause_flag_flip(0), 1);
    assert_eq!(camstate::pause_flag_flip(1), 0);
    assert_eq!(
        gameui::domain::PAUSE_FLAG_A as u16,
        camstate::pause_flags::CGAMEUI_PAUSE_SENT
    );
    assert_eq!(
        gameui::domain::PAUSE_FLAG_B as u16,
        camstate::pause_flags::CGAMEUI_HUB_RESUME_GATE_B
    );
}

/// 结算段真值表：settle 与 continue_route/quit_route/leave_route 同源对合。
#[test]
fn gom_settlement_truth_table() {
    for decided in [false, true] {
        for exit_flag in [0u32, 1, 0x10] {
            // case0（continue）。
            let s = gameover::settle(gameover::event::CONTINUE, decided, exit_flag).unwrap();
            match gameover::continue_route(decided, exit_flag) {
                ContinueRoute::Leave => {
                    assert!(
                        matches!(s.steps, [SettleStep::Leave(_)]),
                        "decided={decided} exit_flag={exit_flag}"
                    );
                    assert_eq!(s.terminal == SettleTerminal::ScoreScreen, exit_flag != 0);
                    assert_eq!(s.terminal == SettleTerminal::BackToGlue, exit_flag == 0);
                    if let SettleStep::Leave(route) = s.steps[0] {
                        assert_eq!(route, gameover::leave_route(exit_flag));
                    }
                }
                ContinueRoute::ModalRestore => {
                    assert_eq!(s.steps, &[SettleStep::ModalRestore][..]);
                    assert_eq!(s.terminal, SettleTerminal::RestoreToGame);
                }
                ContinueRoute::NoAction => {
                    assert_eq!(s.steps, &[SettleStep::NoAction][..]);
                    assert_eq!(s.terminal, SettleTerminal::HoldNoAction);
                }
            }

            // case1（quit）：三按钮禁用恒为首步。
            let s = gameover::settle(gameover::event::QUIT, decided, exit_flag).unwrap();
            assert_eq!(s.steps[0], SettleStep::DisableButtons);
            match gameover::quit_route(decided) {
                QuitRoute::ChannelNotify => {
                    assert_eq!(
                        s.steps,
                        &[SettleStep::DisableButtons, SettleStep::ChannelNotify][..]
                    );
                    assert_eq!(s.terminal, SettleTerminal::HoldChannelNotify);
                }
                QuitRoute::Leave => {
                    assert!(
                        matches!(s.steps[1], SettleStep::Leave(_)),
                        "decided={decided} exit_flag={exit_flag}"
                    );
                    assert_eq!(s.terminal == SettleTerminal::ScoreScreen, exit_flag != 0);
                }
            }

            // case2（leave）：不看 decided，只按 exit_flag 分叉。
            let s = gameover::settle(gameover::event::LEAVE, decided, exit_flag).unwrap();
            assert!(matches!(s.steps, [SettleStep::Leave(_)]));
            assert_eq!(s.terminal == SettleTerminal::ScoreScreen, exit_flag != 0);
            assert_eq!(s.terminal == SettleTerminal::BackToGlue, exit_flag == 0);
            if let SettleStep::Leave(route) = s.steps[0] {
                assert_eq!(route, gameover::leave_route(exit_flag));
            }
        }
    }
    // 未知码如实 None（接收侧消费码全集 {0,1,2}）。
    assert_eq!(gameover::event::CONSUMED_CODES, [0, 1, 2]);
    assert!(gameover::settle(3, false, 1).is_none());
    assert!(gameover::settle(u32::MAX, true, 0).is_none());
}

/// case0 模态回退：回原对局相位（Live 实证），GOM 模态不经 SetScreen（迹不新增）；
/// 随后 quit 已分胜负支 Held（通道通知，投递方未证 E-0177 未决①），再显式
/// case2 完成离场——接收侧在档。
#[test]
fn gom_continue_restores_to_live_phase() {
    let mut lc = lifecycle_at_wait_world();
    lc.mark_objects_ready(true);
    lc.world_start().unwrap();
    assert_eq!(lc.phase(), Phase::Live);

    lc.end_game().unwrap();
    assert_eq!(
        lc.gom_event(gameover::event::CONTINUE, true, 0).unwrap(),
        SettleResult::RestoredToGame(Phase::Live)
    );
    assert_eq!(lc.phase(), Phase::Live);
    assert_eq!(lc.in_game_phase(), Some(Phase::Live));
    // GOM 属对局内模态：Ending 与回退都不记屏迹。
    assert_eq!(lc.trace().last(), Some(&screen::NO_SCREEN));

    // 二次离场：quit 已分胜负 → Held；case2 → 结算屏 → 主菜单。
    lc.end_game().unwrap();
    assert_eq!(
        lc.gom_event(gameover::event::QUIT, true, 1).unwrap(),
        SettleResult::Held(gameover::HELD_CHANNEL_NOTIFY)
    );
    assert_eq!(lc.phase(), Phase::Ending, "Held 不推相位");
    assert_eq!(
        lc.gom_event(gameover::event::QUIT, false, 1).unwrap(),
        SettleResult::ScoreScreen,
        "Held 后仍可由任一 case 重新驱动（模型不锁定）"
    );
    lc.return_to_menu().unwrap();
    assert_eq!(lc.phase(), Phase::BackToGlue);
}

/// GOM 事件守卫：非 Ending 相位拒绝；未知码拒绝。
#[test]
fn gom_requires_ending_and_known_code() {
    let mut lc = lifecycle_at_wait_world();
    assert_eq!(
        lc.gom_event(gameover::event::CONTINUE, false, 1),
        Err(Violation::GomNotEnding)
    );
    lc.end_game().unwrap();
    assert_eq!(lc.gom_event(3, false, 1), Err(Violation::UnknownGomCode));
    // NoAction 支：相位保持 Ending。
    assert_eq!(
        lc.gom_event(gameover::event::CONTINUE, true, 1).unwrap(),
        SettleResult::Held(gameover::HELD_NO_ACTION)
    );
    assert_eq!(lc.phase(), Phase::Ending);
}

/// 离场链 exit_flag==0 支：SS 退场族直收回主菜单，不经结算屏。
#[test]
fn ss_branch_back_to_glue_without_score_screen() {
    let mut lc = lifecycle_at_wait_world();
    lc.end_game().unwrap();
    assert_eq!(
        lc.gom_event(gameover::event::LEAVE, false, 0).unwrap(),
        SettleResult::BackToGlue
    );
    assert_eq!(lc.phase(), Phase::BackToGlue);
    assert_eq!(
        lc.trace(),
        &[screen::LOADING, screen::NO_SCREEN, screen::MAIN_MENU],
        "SS 支不落结算屏迹"
    );
    assert!(!lc.trace().contains(&screen::SCORE_SCREEN));
}

/// 暂停中允许触发离场（无「先恢复」证据，不设未证门）；离场链执行后
/// 暂停旗清零（模型簿记：glue 复位后对局旗域不可再读）。
#[test]
fn exit_while_paused_clears_flag_on_settle() {
    let mut lc = lifecycle_at_wait_world();
    lc.pause().unwrap();
    assert!(lc.paused());
    lc.end_game().unwrap();
    assert_eq!(
        lc.gom_event(gameover::event::LEAVE, false, 1).unwrap(),
        SettleResult::ScoreScreen
    );
    assert!(!lc.paused());
    lc.return_to_menu().unwrap();
    assert_eq!(lc.phase(), Phase::BackToGlue);
    assert_eq!(lc.pause_emits(), &[PAUSE_EMIT]);
}

/// 采样路径的暂停观测步（judge 口径旗翻转；非对局相位不派生）。
#[test]
fn pause_observed_from_samples() {
    let (mut lc, _) = ingame::replay_observed();
    assert_eq!(lc.phase(), Phase::WaitWorld);
    let mk = |paused| ingame::Sample {
        t_ms: 9000,
        screen_enum: screen::NO_SCREEN,
        ui_present: true,
        objects_ready: false,
        paused,
    };
    assert_eq!(lc.absorb(&mk(true)), vec![Step::PauseObserved]);
    assert!(lc.paused());
    assert_eq!(lc.absorb(&mk(false)), vec![Step::ResumeObserved]);
    assert!(!lc.paused());

    // 非对局相位（Glue）：旗值照记但不派生观测步（judge 的 paused 口径只在
    // InGame 结论下有意义）。
    let mut lc2 = Lifecycle::new();
    let s = ingame::Sample {
        t_ms: 1,
        screen_enum: screen::MAIN_MENU,
        ui_present: false,
        objects_ready: false,
        paused: true,
    };
    assert!(lc2.absorb(&s).is_empty());
    assert_eq!(lc2.phase(), Phase::Glue);
}

/// SS 退场族骨架与锚（E-0126 事实①③ + E-0177 链序引文/极性定案）。
#[test]
fn ss_exit_family_skeleton_anchors() {
    use gameover::ss_exit_family as f;
    use gameover::SsExitStep;
    assert_eq!(f::BODY_VA, gameover::targets::SS_EXIT_VA);
    assert_eq!(f::GUARD_GLOBAL_VA, 0x6fb6_9028);
    assert_eq!(f::GUARD_SENTINEL, gameover::NO_SCREEN_SENTINEL);
    assert_eq!(f::SENTINEL_WRITE, 0x11);
    assert_eq!(f::SENTINEL_WRITE, ingame::screen::NO_SCREEN);
    assert_eq!(f::SETSCREEN_VA, war3::glue::setscreen::SETSCREEN_VA);
    assert_eq!(f::SPRITE_REBUILD_VA, 0x6f2c_2d10);
    assert_eq!(f::GLUE_RESET_VA, gameover::targets::GLUE_RESET_VA);
    assert_eq!(f::SCREEN_FRAME_VA, gameover::targets::SCREEN_FRAME_VA);
    assert_eq!(f::PREF_LOAD_VA, 0x6f02_3e00);
    assert_eq!(f::PREF_APPLY_VA, 0x6f02_3310);
    assert_eq!(f::PREF_APPLY_ARGS, (0xc, 2));

    // 骨架四步线性序（E-0177 引文）；前后件四体并列登记（相对序未钉不猜位）。
    assert_eq!(
        gameover::SS_ORDER_SKELETON,
        [
            SsExitStep::AudioStop,
            SsExitStep::SpriteRebuild,
            SsExitStep::SetScreen,
            SsExitStep::WriteSentinel
        ]
    );
    assert_eq!(f::COMPANIONS.len(), 4);
    assert!(f::COMPANIONS.contains(&f::PREF_LOAD_VA));
    assert!(f::COMPANIONS.contains(&f::PREF_APPLY_VA));

    // SS 支离场链尾步 = 族步 + 0x11 哨兵（leave_route 单一源对合）。
    let ss = gameover::leave_route(0);
    assert_eq!(
        ss.last(),
        Some(&gameover::ExitStep::SsExitFamily {
            no_screen_sentinel: 0x11
        })
    );
}

/// 两种驱动路径同终态：显式三段链（game_session submit ExitToMenu 的底层序）
/// 与 GOM 结算段路径（gom_event）到达同一相位与屏迹。
#[test]
fn explicit_three_step_chain_matches_gom_path() {
    let mut a = lifecycle_at_wait_world();
    a.end_game().unwrap();
    a.enter_score_screen().unwrap();
    a.return_to_menu().unwrap();

    let mut b = lifecycle_at_wait_world();
    b.end_game().unwrap();
    b.gom_event(
        gameover::event::LEAVE,
        true,
        gameover::field::EXIT_FLAG_DEFAULT,
    )
    .unwrap();
    b.return_to_menu().unwrap();

    assert_eq!(a.phase(), b.phase());
    assert_eq!(a.trace(), b.trace());
    assert_eq!(a.phase(), Phase::BackToGlue);
}
