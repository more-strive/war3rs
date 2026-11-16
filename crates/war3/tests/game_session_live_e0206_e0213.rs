//! GameSession WaitWorld→Live 观测门验收（2026-11-14 会话窗·纯消费零新取证）。
//!
//! 证据（在库）：
//! - E-0213 面三（canon=camstate）：`+0x610==1` 在局判定（FUN_6f30e9a0）、
//!   `+0x2288` 状态 tag「对局活」（FUN_6f30e910：!=NONE ∧ !=POOL）；
//! - E-0193/E-0184/E-0213 面②：三对象域（镜头+0x254/小地图+0x3bc/
//!   quickpos+0x24c）——`glue::gameui::judge` `objects_ready` 口径，
//!   [`Lifecycle::world_start`] 进入转移单一源（glue::ingame 既有契约）；
//! - E-0206 末增补/E-0104 增补：本机断点纪律——「构造完成→世界计时」断点
//!   原因本机不可读；「环翻转=世界推进」判据证伪（本机上限=构造级=WaitWorld）
//!   ⇒ Live 只能外部观测注入（他机探针/可见对照/用户证言），本机自观测拒绝；
//! - E-0213 面②：暂停/恢复命令对（Live 相位合法窗=Phase::is_in_game）；
//! - E-0177/E-0126：离场链（Live 起点可退：Ending→结算屏→回主菜单）。
//!
//! **边界声明（禁止事项对齐）**：本文件注入的 [`LiveObservation`] 是
//! **契约验收输入**（观测门的拒绝/接受真值表），不是真实对局进入条件的
//! 宣称，也不是真实游戏运行——会话在 Live 相位除簿记（相位史/来源记录/
//! 暂停旗镜像/命令对发射）外零世界推进内容。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::path::{Path, PathBuf};

use war3::camstate;
use war3::game_session::{self, LoadPolicy, StartOutcome, Transition};
use war3::glue::ingame::{Phase, Sample, Step, PAUSE_EMIT, RESUME_EMIT};
use war3::live_state::{enter_live, evaluate, LiveEntryError, LiveObservation, ObservationSource};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（与 game_session_e0212 同法）。
fn booty_path(tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("game_session_live_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn started_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 合法观测（他机探针来源；tag=0 非 NONE/POOL 即活）。
fn ok_obs() -> LiveObservation {
    LiveObservation {
        t_ms: 6000,
        source: ObservationSource::OtherMachineProbe,
        objects_ready: true,
        in_game_mode: true,
        state_tag: 0,
    }
}

fn in_game_sample(paused: bool) -> Sample {
    Sample {
        t_ms: 6200,
        screen_enum: war3::glue::ingame::screen::NO_SCREEN,
        ui_present: true,
        objects_ready: true,
        paused,
    }
}

/// WaitWorld→Live 全链：门通过→相位/相位史/转换/登记四簿记。
#[test]
fn wait_world_to_live_happy_path() {
    let mut session = started_session("live");
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert!(session.live_entry().is_none());

    let rec = session
        .advance_to_live(ok_obs())
        .expect("合法外部观测应进入 Live");
    assert_eq!(rec.source, ObservationSource::OtherMachineProbe);
    assert_eq!(rec.t_ms, 6000);
    assert_eq!(session.phase(), Phase::Live);
    assert_eq!(
        session.phase_history(),
        &[Phase::Glue, Phase::Loading, Phase::WaitWorld, Phase::Live]
    );
    // 转换记录收口：末条=Phase(Live)；进入登记留存（来源/时戳/tag 审计面）。
    assert_eq!(
        session.transitions().last(),
        Some(&Transition::Phase(Phase::Live))
    );
    let entry = session.live_entry().expect("进入登记应留存");
    assert_eq!((entry.source, entry.t_ms), (rec.source, rec.t_ms));
    assert_eq!(entry.state_tag, Some(ok_obs().state_tag));
    // HUD 投影：Live→无屏哨兵（对局期正常终态）、未暂停。
    let hud = session.hud_snapshot();
    assert_eq!(hud.phase, Phase::Live);
    assert_eq!(hud.screen_enum, war3::glue::ingame::screen::NO_SCREEN);
    assert!(!hud.paused);
}

/// 来源纪律：本机/模型自观测一票否决（E-0206 断点+E-0104 判据证伪）。
#[test]
fn headless_self_source_refused() {
    let mut session = started_session("self");
    let mut obs = ok_obs();
    obs.source = ObservationSource::HeadlessSelf;
    let err = session.advance_to_live(obs).expect_err("自观测必须拒绝");
    assert_eq!(err, LiveEntryError::HeadlessSelfSource);
    assert!(err.reason().contains("E-0206"));
    // 拒后无残留：相位/相位史/登记三面零动。
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert!(!session.phase_history().contains(&Phase::Live));
    assert!(session.live_entry().is_none());
    // 采样路径也不得自推断：objects_ready 采样 + HeadlessSelf 观测仍拒。
    session.absorb_sample(&in_game_sample(false));
    assert_eq!(session.phase(), Phase::WaitWorld, "采样不推 Live（口径）");
    assert!(matches!(
        session.advance_to_live(obs),
        Err(LiveEntryError::HeadlessSelfSource)
    ));
}

/// 观测字段真值表：三判据逐一拒，全真过（门=纯函数，直接对 evaluate）。
#[test]
fn observation_fields_truth_table() {
    let mut obs = ok_obs();
    obs.objects_ready = false;
    assert_eq!(evaluate(&obs), Err(LiveEntryError::ObjectsNotReady));
    let mut obs = ok_obs();
    obs.in_game_mode = false;
    assert_eq!(evaluate(&obs), Err(LiveEntryError::NotInGameMode));
    for tag in [camstate::STATE_TAG_NONE, camstate::STATE_TAG_POOL] {
        let mut obs = ok_obs();
        obs.state_tag = tag;
        assert_eq!(
            evaluate(&obs),
            Err(LiveEntryError::StateTagNotAlive { tag })
        );
    }
    // 会话面同表：字段失败拒后相位不动。
    let mut session = started_session("fields");
    let mut obs = ok_obs();
    obs.objects_ready = false;
    assert!(matches!(
        session.advance_to_live(obs),
        Err(LiveEntryError::ObjectsNotReady)
    ));
    assert_eq!(session.phase(), Phase::WaitWorld);
}

/// 已 Live 不得重复进入（world_start 的 NotWaitWorld 兜底透传）。
#[test]
fn double_live_rejected() {
    let mut session = started_session("dbl");
    session.advance_to_live(ok_obs()).unwrap();
    let err = session.advance_to_live(ok_obs()).expect_err("已 Live 须拒");
    assert!(matches!(err, LiveEntryError::PhaseMachine(_)));
    assert!(err.reason().contains("WaitWorld"));
    // 相位史只有一条 Live；登记不被覆盖。
    assert_eq!(
        session
            .phase_history()
            .iter()
            .filter(|p| **p == Phase::Live)
            .count(),
        1
    );
}

/// Live 相位暂停/恢复命令对（合法窗=对局相位；发射三元组 canon 对合）。
#[test]
fn pause_resume_in_live() {
    let mut session = started_session("pause");
    session.advance_to_live(ok_obs()).unwrap();
    assert!(session.phase().is_in_game());

    match session.submit(game_session::SessionCommand::Pause) {
        game_session::CommandResult::Emitted(e) => assert_eq!(e, PAUSE_EMIT),
        other => panic!("应 Emitted，得 {other:?}"),
    }
    assert!(session.hud_snapshot().paused);
    match session.submit(game_session::SessionCommand::Pause) {
        game_session::CommandResult::Rejected(r) => assert!(r.contains("已暂停")),
        other => panic!("应 Rejected，得 {other:?}"),
    }
    match session.submit(game_session::SessionCommand::Unpause) {
        game_session::CommandResult::Emitted(e) => assert_eq!(e, RESUME_EMIT),
        other => panic!("应 Emitted，得 {other:?}"),
    }
    assert!(!session.hud_snapshot().paused);
    match session.submit(game_session::SessionCommand::Unpause) {
        game_session::CommandResult::Rejected(r) => assert!(r.contains("未暂停")),
        other => panic!("应 Rejected，得 {other:?}"),
    }
    // 发射记录全录保序（显式 API 路径）。
    assert_eq!(
        session.lifecycle().pause_emits(),
        &[PAUSE_EMIT, RESUME_EMIT]
    );
}

/// 双轨语义：显式发射翻旗后，同向采样不派生翻转观测步。
#[test]
fn explicit_emit_dominates_same_direction_sample() {
    let mut session = started_session("dual");
    session.advance_to_live(ok_obs()).unwrap();
    assert!(matches!(
        session.submit(game_session::SessionCommand::Pause),
        game_session::CommandResult::Emitted(_)
    ));
    // 同向采样（paused=true）：无翻转可观测，不派生 PauseObserved。
    let steps = session.absorb_sample(&in_game_sample(true));
    assert!(!steps.contains(&Step::PauseObserved), "同向采样零翻转步");
    // 反向采样（paused=false）：观测到恢复——双轨语义（观测不发射）。
    let steps = session.absorb_sample(&in_game_sample(false));
    assert!(steps.contains(&Step::ResumeObserved));
    assert!(
        !session.lifecycle().pause_emits().is_empty(),
        "发射记录不受采样影响"
    );
    assert_eq!(session.lifecycle().pause_emits().len(), 1);
}

/// Live 起点退出：离场三段全链 + 终态簿记。
#[test]
fn exit_from_live() {
    let mut session = started_session("exit");
    session.advance_to_live(ok_obs()).unwrap();
    match session.submit(game_session::SessionCommand::ExitToMenu) {
        game_session::CommandResult::Exited(phases) => {
            assert_eq!(
                phases,
                vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
            );
        }
        other => panic!("应 Exited，得 {other:?}"),
    }
    assert_eq!(session.phase(), Phase::BackToGlue);
    assert_eq!(
        session.exit_state(),
        Some(game_session::ExitState::BackToGlue)
    );
    let hud = session.hud_snapshot();
    assert!(hud.exited);
    assert_eq!(hud.screen_enum, war3::glue::ingame::screen::MAIN_MENU);
    assert_eq!(
        *session.lifecycle().trace().last().unwrap(),
        war3::glue::ingame::screen::MAIN_MENU
    );
    // 退出后 Live 不可再注入（相位机 NotWaitWorld）。
    assert!(matches!(
        session.advance_to_live(ok_obs()),
        Err(LiveEntryError::PhaseMachine(_))
    ));
}

/// 裸相位机对照：enter_live 与会话面同一门（单一源不并轨的机械对合）。
#[test]
fn lifecycle_and_session_share_single_gate() {
    let (mut lc, _) = war3::glue::ingame::replay_observed();
    let rec = enter_live(&mut lc, ok_obs()).expect("裸相位机同门应过");
    assert_eq!(lc.phase(), Phase::Live);
    assert_eq!(rec.source, ObservationSource::OtherMachineProbe);
    // 用户证言/可见对照来源同过门。
    for src in [
        ObservationSource::VisibleCounterpart,
        ObservationSource::UserAttestation,
    ] {
        let mut obs = ok_obs();
        obs.source = src;
        assert!(evaluate(&obs).is_ok(), "{src:?} 应可置入");
    }
}
