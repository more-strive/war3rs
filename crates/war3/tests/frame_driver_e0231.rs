//! 主链帧驱动验收（2026-11-16 主链帧驱动班，纯消费零新取证）：
//! `frame_driver` 的 headless 确定性持续帧驱动——固定序五步/连续多帧/
//! 暂停恢复/退出/时间倒退/分母零/站边界投影/Live 纪律。
//!
//! 证据（在库）：
//! - E-0231：事实A（begin_world）/事实C（时间戳显式输入）/事实D（时钟泵
//!   25ms turn×5ms 子步×RATE_TABLE[0]=3；预算 cap 无符号 min 怪癖——**负
//!   预算经 cap 变 4000**，时间倒退帧按机械转录断言不修复）/事实F（九站
//!   状态机：NONE/JOINED/STATE_3/PLAYING/PAUSING/PAUSED）/事实H（信用闭环）/
//!   事实I①（ctor 速度 1/1）；
//! - E-0212/E-0228（装载链，Booty Bay 真档语料）；E-0213 面②（暂停命令对
//!   两层分立：输入泵会话镜像≠GAME_STATE 状态机）；E-0210/E-0219（命令泵
//!   门面/记录链批文法）；E-0206/E-0104（Live 观测纪律）。
//!
//! **边界声明**：驱动证明的是工程主链（多帧连续消费+固定序+可审计 journal）
//! ——不宣称可玩（playability 恒假断言）、不把 WaitWorld 变 Live（逐帧
//! session_phase 锚）、PAUSED 本机槽 1 回充形态用**有限信用**宿主（无限
//! 信用 turn 环不退——tick_runtime 档头纪律）。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::frame_driver::{fixed_cadence, FrameDriver, FrameInput, FrameStep, OutboxFlushSpec};
use war3::game_input::source::SourcedInput;
use war3::game_input::{BusLedgerRow, InputEvent, KeyKind, PanReadings, ACTIVATE_GATE_OPEN};
use war3::game_session::{self, CommandResult, LoadPolicy, SessionCommand, StartOutcome};
use war3::glue::ingame::Phase;
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::tick_runtime::{HudRefreshCause, JournalOp, WorldTickHost};
use war3::world_entry::{ChainPhase, FrameBlocked};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（world_entry_e0231 同法；序号
/// 唯一路径防并行互踩）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("frame_driver_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 装载完成的会话（Booty Bay；LoadSession 全链=驱动上游）。
fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 有限信用宿主（PAUSED 本机槽 1 回充形态要求信用有限否则 turn 环不退）；
/// worldstart 全门放行（rate=0 档=RATE_TABLE[0] 3 子步/turn）。
struct FiniteHost {
    credit: u32,
    game_ticks_seen: usize,
}

impl FiniteHost {
    fn new(credit: u32) -> Self {
        FiniteHost {
            credit,
            game_ticks_seen: 0,
        }
    }
}

impl WorldStartHost for FiniteHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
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
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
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

impl WorldTickHost for FiniteHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks_seen += 1;
    }
}

/// 驱动器（2 槽、本机槽 1——跳过自适应支；world_entry 测试同基线）。
fn mk_driver(tag: &str, credit: u32) -> FrameDriver<FiniteHost> {
    let chain = war3::world_entry::WorldEntryChain::new(
        loaded_session(tag),
        NonZeroUsize::new(2).unwrap(),
        1,
    );
    FrameDriver::new(chain, FiniteHost::new(credit))
}

/// 世界启动+F3 开跑站链（显式注入；触发源已闭合=记录流 0x1c GameReady 类键 0x4009007f〔E-0231 沿留闭环〕）+命令缓冲
/// 初值 25（首 turn 免补给）。
fn setup_playing(tag: &str, credit: u32) -> FrameDriver<FiniteHost> {
    let mut driver = mk_driver(tag, credit);
    let desc = [0u32; DESCRIPTOR_DWORDS];
    driver.act(|chain, host| {
        chain.begin_world(host, true, 0, 0).expect("全门放行过终门");
        chain
            .net_join(host, 0, 1, true, &desc, 1, 7)
            .expect("加入站");
        chain.net_event_state3(host, 0, 1).expect("状态 3 站");
        chain.net_event_playing(host, 0, 1).expect("开跑站");
    });
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    driver
}

// ===== 面一：单帧固定序（门关位形） =====

/// 一帧（走时门未开）：五步固定序机械断言+journal 单行+两域分立锚
/// （session_phase=WaitWorld——Live 观测注入前恒然）。
#[test]
fn one_frame_gate_closed_fixed_order() {
    let mut driver = mk_driver("one", 8);
    let report = driver.push_frame(FrameInput::tick(10));

    assert_eq!(report.frame, 1);
    assert_eq!(driver.frames(), 1);
    assert_eq!(driver.reports().len(), 1);
    // 门关位形：世界编排未过终门、走时门关（NONE）。
    assert_eq!(report.chain_phase_before, ChainPhase::WaitWorld);
    assert_eq!(report.chain_phase_after, ChainPhase::WaitWorld);
    assert_eq!(report.game_state, state::NONE);
    assert_eq!(report.game_ms, 0);
    assert_eq!(report.session_phase, Phase::WaitWorld, "Live 纪律锚");
    assert!(report.blocked.is_none());

    // 固定序五步（机械对合）。
    let expected = vec![
        FrameStep::InputsCollected { count: 0 },
        FrameStep::CommandPumped { outbound: None },
        FrameStep::WorldTickDriven {
            drive: Some(war3::tick_runtime::DriveReport {
                gate_open: false,
                cause: HudRefreshCause::default(),
                top_up_grants: 0,
            }),
        },
        FrameStep::HudUpdated {
            game_state: state::NONE,
            game_ms: 0,
        },
        FrameStep::RenderNotified,
    ];
    assert_eq!(report.steps, expected, "固定序=模块头契约");
}

// ===== 面二：十帧连续驱动（PLAYING 确定性） =====

/// 开跑后 10 帧固定节拍（25ms 步）：每帧 1 turn×3 子步、game_ms 确定性
/// 累积 150、journal 逐帧单调、WaitWorld 全程不变、playability 恒假
/// （Pending 不随帧数翻真）。
#[test]
fn ten_frames_playing_deterministic() {
    let mut driver = setup_playing("ten", 64);
    let first = driver.run(fixed_cadence(25, 25, 10));

    assert_eq!(first, 0);
    assert_eq!(driver.reports().len(), 10);
    for (i, r) in driver.reports().iter().enumerate() {
        assert_eq!(r.frame, (i + 1) as u64, "帧序单调");
        assert_eq!(r.game_state, state::PLAYING);
        assert_eq!(r.chain_phase_before, ChainPhase::Playing);
        assert_eq!(r.chain_phase_after, ChainPhase::Playing);
        assert_eq!(
            r.session_phase,
            Phase::WaitWorld,
            "两域分立：世界 Playing≠Live"
        );
        assert_eq!(r.drive.as_ref().unwrap().cause.game_ticks, 3, "3 子步/turn");
        assert!(r.drive.as_ref().unwrap().cause.idle_tick);
        assert!(r.drive.as_ref().unwrap().cause.async_idle);
        assert!(r.blocked.is_none());
    }
    // 首帧缓冲 25 初值免补给；后续帧每帧 1 次信用补给。
    assert_eq!(driver.reports()[0].drive.unwrap().top_up_grants, 0);
    assert!(driver.reports()[1..]
        .iter()
        .all(|r| r.drive.unwrap().top_up_grants == 1));
    // HUD 面投影：游戏毫秒=10 帧×3 子步×5ms。
    assert_eq!(driver.reports()[9].game_ms, 150);
    assert_eq!(driver.chain().world().clock.game_ms_1c70, 150);
    // 命令泵消费通知（GameTick 下游链钩）=30。
    assert_eq!(driver.host().game_ticks_seen, 30);
    // Pending 保留：世界模拟本体在册缺口不随驱动翻真。
    assert!(!driver.chain().playability().playable(), "不可玩缺口在册");
    assert!(driver.chain().session().live_entry().is_none());
}

// ===== 面三：暂停/恢复边界（PAUSING→turn 边界→PAUSED→恢复站） =====

/// 暂停站→PAUSING（投影 Playing，turn 边界前时钟照走）→带预算帧推进至
/// PAUSED（game_state 5→6 边界在逐帧报告可观察）→PAUSED 冻结（有限信用
/// 回充形态）→恢复站回 PLAYING 继续走时。
#[test]
fn pause_resume_boundaries() {
    let mut driver = setup_playing("pause", 6);

    // F1（ts=25）：缓冲初值 25 → 3 子步；预算归零。
    let f1 = driver.push_frame(FrameInput::tick(25));
    assert_eq!(f1.drive.unwrap().cause.game_ticks, 3);
    assert_eq!(f1.game_state, state::PLAYING);

    // 暂停站 → PAUSING（5）。
    driver
        .act(|chain, host| chain.pause_station(host, 0, 1, true))
        .expect("暂停站受理");
    // F2（ts=25，delta 0）：零预算无 turn——**PAUSING 边界在报告可见**
    // （turn 边界前时钟照走=E-0231 勘正③ 的可观察面）。
    let f2 = driver.push_frame(FrameInput::tick(25));
    assert_eq!(f2.game_state, state::PAUSING, "PAUSING 边界投影");
    assert_eq!(
        f2.chain_phase_after,
        ChainPhase::Playing,
        "PAUSING 归 Playing"
    );
    assert_eq!(f2.drive.unwrap().cause.game_ticks, 0, "零预算零子步");

    // F3（ts=50）：预算 25 → PAUSING 臂照派 3 子步，turn 尾 5→6。
    let f3 = driver.push_frame(FrameInput::tick(50));
    assert_eq!(
        f3.drive.unwrap().cause.game_ticks,
        3,
        "暂停在 turn 边界生效"
    );
    assert_eq!(f3.game_state, state::PAUSED, "PAUSED 边界投影");
    assert_eq!(f3.chain_phase_after, ChainPhase::Paused);
    assert!(driver
        .chain()
        .ticks()
        .journal()
        .iter()
        .any(|e| matches!(e.op, JournalOp::StateWriteTurnTail { from: 5, to: 6 })));

    // F4（ts=75，PAUSED）：本机槽 1 回充形态——turn 净零、信用枯竭退出、
    // game_ms 冻结（PAUSED 边界的机械语义）。
    let game_ms_frozen = f3.game_ms;
    let f4 = driver.push_frame(FrameInput::tick(75));
    assert_eq!(f4.game_state, state::PAUSED);
    assert_eq!(f4.chain_phase_after, ChainPhase::Paused);
    assert_eq!(f4.drive.unwrap().cause.game_ticks, 0, "PAUSED 零子步");
    assert_eq!(f4.game_ms, game_ms_frozen, "PAUSED 游戏毫秒冻结");

    // 恢复站 → PLAYING（4）；信用补给显式恢复后续帧走时。
    driver
        .act(|chain, host| chain.unpause_station(host, 0))
        .expect("恢复站受理");
    driver.host_mut().credit = 2;
    // F5（ts=100）：预算 25（F4 残留）+25=50 → 2 turns × 3 子步。
    let f5 = driver.push_frame(FrameInput::tick(100));
    assert_eq!(f5.game_state, state::PLAYING, "恢复边界投影");
    assert_eq!(f5.chain_phase_after, ChainPhase::Playing);
    assert_eq!(f5.drive.unwrap().cause.game_ticks, 6);
    assert_eq!(f5.game_ms, game_ms_frozen + 30, "恢复后走时恢复");
}

// ===== 面四：退出边界（帧拒绝仍落档） =====

/// 退出链（ExitToMenu 三段）→ Exited；后续帧结构化拒绝（SessionExited）
/// 但**照常落档不中断驱动循环**——退出边界由 chain_phase 判定。
#[test]
fn exit_boundary_rejects_but_journals() {
    let mut driver = setup_playing("exit", 8);
    driver.push_frame(FrameInput::tick(25));

    // 退出提交（显式动作面；离场三段 E-0177）。
    let phases = driver.act(|chain, _host| chain.session_mut().submit(SessionCommand::ExitToMenu));
    match phases {
        CommandResult::Exited(p) => assert_eq!(
            p,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
        ),
        other => panic!("应 Exited，得 {other:?}"),
    }
    assert_eq!(driver.chain().chain_phase(), ChainPhase::Exited);

    // 拒绝帧×2：五步照走（③为拒绝面）、journal 连续、帧序单调。
    for ts in [50, 75] {
        let r = driver.push_frame(FrameInput::tick(ts));
        assert_eq!(r.blocked, Some(FrameBlocked::SessionExited));
        assert!(r.drive.is_none());
        assert_eq!(r.chain_phase_after, ChainPhase::Exited);
        assert_eq!(
            r.steps[2],
            FrameStep::WorldTickDriven { drive: None },
            "拒绝面在固定序 trace 内"
        );
        assert_eq!(r.session_phase, Phase::BackToGlue, "会话域离场终态");
    }
    assert_eq!(driver.reports().len(), 3);
    assert_eq!(driver.reports()[2].frame, 3);
}

// ===== 面五：时间倒退（负 delta 位形机械转录） =====

/// 时间倒退帧（ts 100→50）：delta=-50 → 预算 -50 → **cap 无符号 min 怪癖
/// 变 4000**（E-0231 事实D 原版形态如实转录，不修复）→ 160 turns×3 子步
/// 一次补发；prev_ts 回写 50。断言全部=时钟泵机械对合值。
#[test]
fn time_regression_transcribed_mechanically() {
    let mut driver = setup_playing("regress", 200);

    // F1（ts=100）：预算 100 → 4 turns（缓冲初值 25 → 1 免补给+3 补给）。
    let f1 = driver.push_frame(FrameInput::tick(100));
    assert_eq!(f1.drive.unwrap().cause.game_ticks, 12);
    assert_eq!(f1.game_ms, 60);

    // F2（ts=50，倒退 50ms）。
    let f2 = driver.push_frame(FrameInput::tick(50));
    assert!(
        f2.blocked.is_none(),
        "负 delta 是合法位形（机械转录非错误）"
    );
    let drive = f2.drive.unwrap();
    // cap 怪癖：-50 预算 → 4000 → 160 turns × 3 子步 = 480。
    assert_eq!(
        drive.cause.game_ticks, 480,
        "负预算 cap 4000 一次补发 160 turns"
    );
    assert_eq!(
        driver.chain().world().clock.budget_2250,
        0,
        "160 turns 后预算归零（每 turn 25）"
    );
    assert_eq!(f2.game_ms, 60 + 480 * 5, "游戏毫秒按子步累积");
    // prev_ts 回写=倒退后时戳（后续 delta 以 50 为基）。
    assert_eq!(driver.chain().world().clock.prev_ts_224c, 50);
    // AsyncIdle 成因旗（|delta|≠0）。
    assert!(drive.cause.async_idle);

    // F3（ts=75，正步恢复）：以 50 为基 delta 25 → 正常 1 turn。
    let f3 = driver.push_frame(FrameInput::tick(75));
    assert_eq!(f3.drive.unwrap().cause.game_ticks, 3);
}

// ===== 面六：分母为零（结构化拒绝+状态零变更） =====

/// 速度分母 [env+0x22b8]==0（门开且未暂停=E-0231 未决⑨ #DE 位形）：帧
/// 结构化拒绝 SpeedDenominatorZero、状态零变更、恢复 1 后继续走时。
#[test]
fn zero_denominator_rejected_state_unchanged() {
    let mut driver = setup_playing("denzero", 8);
    driver.push_frame(FrameInput::tick(25));
    let before = (
        driver.chain().world().clock.budget_2250,
        driver.chain().world().clock.game_ms_1c70,
        driver.chain().world().clock.prev_ts_224c,
        driver.chain().world().session_gate_state(),
    );

    // 显式改零（写方三站已定谳=事实I；装载期初值面未接=调用方显式置位）。
    driver.chain_mut().world_mut().clock.speed_den_22b8 = 0;
    let r = driver.push_frame(FrameInput::tick(50));
    assert_eq!(r.blocked, Some(FrameBlocked::SpeedDenominatorZero));
    assert!(r.drive.is_none());
    assert_eq!(r.game_state, state::PLAYING, "HUD 面照投影（拒绝不吞帧）");

    // 状态零变更（拒绝在别名同步前——E-0231 未决⑨守卫语义）。
    let after = (
        driver.chain().world().clock.budget_2250,
        driver.chain().world().clock.game_ms_1c70,
        driver.chain().world().clock.prev_ts_224c,
        driver.chain().world().session_gate_state(),
    );
    assert_eq!(before, after, "拒绝帧状态零变更");

    // 恢复分母 1 → 后续帧正常走时（同 ts 重放=delta 25）。
    driver.chain_mut().world_mut().clock.speed_den_22b8 = 1;
    let r3 = driver.push_frame(FrameInput::tick(50));
    assert!(r3.blocked.is_none());
    assert_eq!(r3.drive.unwrap().cause.game_ticks, 3);
}

// ===== 面七：站边界逐态投影（NONE→JOINED→STATE_3→PLAYING） =====

/// GAME_STATE 边界序列逐帧投影：NONE(0)→JOINED(1)→[begin_world]→
/// STATE_3(3)→PLAYING(4)，每边界一帧报告+chain_phase 联动；全程
/// session_phase 恒 WaitWorld（两域分立总锚）。
#[test]
fn station_boundaries_projected_in_reports() {
    let mut driver = mk_driver("bounds", 64);
    let desc = [0u32; DESCRIPTOR_DWORDS];

    // NONE：装载完成未过任何站。
    let r1 = driver.push_frame(FrameInput::tick(10));
    assert_eq!(r1.game_state, state::NONE);
    assert_eq!(r1.chain_phase_after, ChainPhase::WaitWorld);

    // JOINED：加入站后（世界未初始化 → 投影仍 WaitWorld）。
    driver
        .act(|chain, host| chain.net_join(host, 0, 1, true, &desc, 1, 7))
        .expect("加入站");
    let r2 = driver.push_frame(FrameInput::tick(20));
    assert_eq!(r2.game_state, state::JOINED, "JOINED 边界投影");
    assert_eq!(r2.chain_phase_after, ChainPhase::WaitWorld);
    assert!(!r2.drive.unwrap().gate_open, "走时门仍关（1<4）");

    // 世界初始化（接缝①）→ WorldInitialized（GAME_STATE 仍 JOINED）。
    driver
        .act(|chain, host| chain.begin_world(host, true, 0, 0))
        .expect("过终门");
    let r3 = driver.push_frame(FrameInput::tick(30));
    assert_eq!(r3.game_state, state::JOINED);
    assert_eq!(r3.chain_phase_after, ChainPhase::WorldInitialized);

    // STATE_3：状态 3 站后（无专名态）。
    driver
        .act(|chain, host| chain.net_event_state3(host, 0, 1))
        .expect("状态 3 站");
    let r4 = driver.push_frame(FrameInput::tick(40));
    assert_eq!(r4.game_state, state::STATE_3, "STATE_3 边界投影");
    assert_eq!(r4.chain_phase_after, ChainPhase::WorldInitialized);
    assert!(!r4.drive.unwrap().gate_open);

    // PLAYING：开跑站=走时门开。
    driver
        .act(|chain, host| chain.net_event_playing(host, 0, 1))
        .expect("开跑站");
    let r5 = driver.push_frame(FrameInput::tick(50));
    assert_eq!(r5.game_state, state::PLAYING, "PLAYING 边界投影");
    assert_eq!(r5.chain_phase_after, ChainPhase::Playing);
    assert!(r5.drive.unwrap().gate_open);
    // 门开首帧：预算 50（prev_ts=0 基）→ 2 turns×3 子步（缓冲 0 双补给）。
    assert_eq!(r5.drive.unwrap().cause.game_ticks, 6);

    // 边界序列总锚+Live 纪律总锚。
    let states: Vec<i32> = driver.reports().iter().map(|r| r.game_state).collect();
    assert_eq!(states, vec![0, 1, 1, 3, 4]);
    assert!(
        driver
            .reports()
            .iter()
            .all(|r| r.session_phase == Phase::WaitWorld),
        "全程 WaitWorld：驱动不触碰会话相位机"
    );
}

// ===== 面八：输入采集+命令泵（①②步语义面） =====

/// 单帧内输入采集（pan 钳制入暂存+Space press/release 激活链→暂停命令对
/// 提交+出站镜像）与命令泵装配（出站缓冲→链记录摘要）——①②步产物的
/// 机械断言（总线 ledger 单一审计面）。
#[test]
fn inputs_collected_and_command_pump_outbound() {
    let mut driver = setup_playing("inputs", 8);
    let pan = InputEvent::CameraPanTick {
        x: 3000.0,
        y: -6000.0,
        readings: PanReadings {
            pan_enabled: true,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    };
    let frame = FrameInput::tick(25)
        .with_inputs(vec![
            SourcedInput::host(pan),
            SourcedInput::win32_key(0x20, KeyKind::Press, ACTIVATE_GATE_OPEN),
            SourcedInput::win32_key(0x20, KeyKind::Release, ACTIVATE_GATE_OPEN),
        ])
        .with_outbox_flush(OutboxFlushSpec {
            frame: 0x1e,
            sender_key: 0,
            sender: 1,
            pump_flag: true,
        });
    let report = driver.push_frame(frame);

    // ①输入采集：3 条（pan 钳制入暂存+press 登记+release 激活提交）。
    assert_eq!(report.steps[0], FrameStep::InputsCollected { count: 3 });
    let ledger = driver.chain().input_bus().ledger();
    assert_eq!(
        ledger.len(),
        3,
        "总线三行：PanQueued+KeyDown 记录+OutboundEnqueued"
    );
    assert!(matches!(ledger[0], BusLedgerRow::PanQueued { .. }));
    assert!(matches!(ledger[2], BusLedgerRow::OutboundEnqueued { .. }));
    // 会话暂停镜像置起（E-0213 面②：会话域命令对——与 GAME_STATE 分立）。
    assert!(driver.chain().session().lifecycle().paused());
    assert_eq!(
        report.game_state,
        state::PLAYING,
        "暂停命令对不写 GAME_STATE（两层分立）"
    );

    // ②命令泵：出站缓冲 1 条（Pause 镜像）→ 链记录摘要。
    let outbound = match report.steps[1] {
        FrameStep::CommandPumped { outbound } => outbound,
        other => panic!("应 CommandPumped，得 {other:?}"),
    };
    let digest = outbound.expect("出站非空应装配为链记录");
    assert_eq!(digest.frame, 0x1e);
    assert_eq!(digest.slot, 1, "sender=1 归一直传");
    assert!(digest.pump_flag);
    assert!(digest.len > 0, "载荷含 Pause 批次链");

    // ③世界驱动不受影响（PLAYING 帧照走）。
    assert_eq!(report.drive.unwrap().cause.game_ticks, 3);
}

// ===== 三键订阅生命周期交叉验证（E-0342 增补 B1；不自动接线缺口回归） =====

/// 世界初始化成功、0x1c GameReady 记录到达、暂停命令与任意帧开始均不得统一
/// 当注册（注册只在 0x4009007f 一次性回调 `FUN_6f284b10/6f284c60`，产品未
/// 承载该通道）；开战/终止提交注销（`FUN_6f1c1f20`/`FUN_6f1c2a10`）亦无产品
/// 自动映射，显式注册/注销保持重复调用逐次落档语义；退出/拒绝帧早退不改
/// 订阅态。
#[test]
fn three_key_subscription_chain_sites_pause_and_early_exits() {
    let mut driver = mk_driver("subs", 64);
    let desc = [0u32; DESCRIPTOR_DWORDS];

    // 世界初始化成功 + 前置站：不自动注册。
    driver.act(|chain, host| {
        chain.begin_world(host, true, 0, 0).expect("世界启动");
        chain
            .net_join(host, 0, 1, true, &desc, 1, 7)
            .expect("加入站");
        chain.net_event_state3(host, 0, 1).expect("状态 3 站");
    });
    assert_eq!(
        driver.chain().world().session_gate_state(),
        state::STATE_3
    );
    assert!(
        !driver.chain().ticks().consumers.handlers_registered,
        "世界初始化成功不得当注册"
    );

    // 0x1c GameReady 记录到达（记录流产品面）→ state 4；不自动注册。
    driver.act(|chain, _| {
        chain.push_command_record(war3::world_entry::local_ready::game_ready_record());
    });
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    let f1 = driver.push_frame(FrameInput::tick(25));
    assert_eq!(f1.game_state, state::PLAYING);
    assert!(
        !driver.chain().ticks().consumers.handlers_registered,
        "0x1c 到达不得统一当注册"
    );

    // 显式注册（模拟 0x4009007f 回调 ECX=1 站）：同帧事件已发且消费者实收
    // 三键 handler 链（GameTick×3 子步 + Idle + AsyncIdle）。
    driver.act(|chain, _| chain.register_tick_handlers());
    let mark = driver.chain().ticks().journal().len();
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    let f2 = driver.push_frame(FrameInput::tick(50));
    assert_eq!(f2.game_state, state::PLAYING);
    let game_ticks = f2.drive.as_ref().unwrap().cause.game_ticks as usize;
    assert!(game_ticks > 0, "注册后帧内确有 GameTick");
    let tail = &driver.chain().ticks().journal()[mark..];
    let key_count = |key: u32| {
        tail.iter()
            .filter(|e| matches!(e.op, JournalOp::HandlerChain { key: k, .. } if k == key))
            .count()
    };
    assert_eq!(key_count(0x40090092), game_ticks, "每 GameTick 实收 handler 链");
    assert!(key_count(0x40090093) >= 1, "Idle handler 实收");
    assert!(key_count(0x40090094) >= 1, "AsyncIdle handler 实收");
    assert!(tail.iter().any(|e| matches!(
        e.op,
        JournalOp::EventDispatched { event } if event.key() == 0x40090092
    )));
    assert!(
        tail.iter()
            .any(|e| matches!(e.op, JournalOp::TimerDomainTap { .. })),
        "GameTick 进定时器 tap（默认 host 门关=gate_open false）"
    );

    // 开战提交注销（模拟 FUN_6f1c1f20 ECX=0）：后续帧事件照发、消费者零收到。
    driver.act(|chain, _| chain.unregister_tick_handlers());
    let mark = driver.chain().ticks().journal().len();
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    let f3 = driver.push_frame(FrameInput::tick(75));
    assert_eq!(f3.game_state, state::PLAYING);
    let tail = &driver.chain().ticks().journal()[mark..];
    for key in [0x40090092u32, 0x40090093, 0x40090094] {
        assert!(
            tail.iter().any(|e| matches!(
                e.op,
                JournalOp::EventDispatched { event } if event.key() == key
            )),
            "注销后事件仍入记录链：{key:#x}"
        );
    }
    assert!(!tail
        .iter()
        .any(|e| matches!(e.op, JournalOp::HandlerChain { .. })));
    assert!(!tail
        .iter()
        .any(|e| matches!(e.op, JournalOp::TimerDomainTap { .. })));
    assert!(!tail
        .iter()
        .any(|e| matches!(e.op, JournalOp::IdleDownstream { .. })));
    assert!(!tail
        .iter()
        .any(|e| matches!(e.op, JournalOp::AsyncDownstream { .. })));

    // 暂停命令（Space 激活链→会话命令对）不得当注册：未注册态保持 false。
    let pan = InputEvent::CameraPanTick {
        x: 0.0,
        y: 0.0,
        readings: PanReadings {
            pan_enabled: true,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    };
    let pause_frame = FrameInput::tick(100).with_inputs(vec![
        SourcedInput::host(pan),
        SourcedInput::win32_key(0x20, KeyKind::Press, ACTIVATE_GATE_OPEN),
        SourcedInput::win32_key(0x20, KeyKind::Release, ACTIVATE_GATE_OPEN),
    ]);
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    let _ = driver.push_frame(pause_frame);
    assert!(
        !driver.chain().ticks().consumers.handlers_registered,
        "暂停命令不得当注册"
    );

    // 已证回调重挂（重复调用保留逐次落档）：注册两次→状态 true、站记录累计
    // 3 条（首注册 1 + 重挂 2）；后续帧三键下游恢复。
    driver.act(|chain, _| {
        chain.register_tick_handlers();
        chain.register_tick_handlers();
    });
    assert!(driver.chain().ticks().consumers.handlers_registered);
    assert_eq!(
        driver
            .chain()
            .ticks()
            .journal()
            .iter()
            .filter(|e| matches!(
                e.op,
                JournalOp::HandlersRegistered {
                    station_va: 0x6f3551a0
                }
            ))
            .count(),
        3,
        "重复注册逐次落档（不去重）"
    );
    let mark = driver.chain().ticks().journal().len();
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    let f5 = driver.push_frame(FrameInput::tick(125));
    let game_ticks5 = f5.drive.as_ref().unwrap().cause.game_ticks as usize;
    let tail = &driver.chain().ticks().journal()[mark..];
    assert_eq!(
        tail.iter()
            .filter(|e| matches!(e.op, JournalOp::HandlerChain { key, .. } if key == 0x40090092))
            .count(),
        game_ticks5,
        "重挂后三键下游恢复"
    );
    assert!(game_ticks5 > 0);

    // 退出链：终止提交 FUN_6f1c2a10 无产品自动映射——ExitToMenu 不翻转
    // 订阅态；拒绝帧早退保持当前态；显式注销（模拟 ECX=0）后保持 false，
    // 重复注销逐次落档。
    let phases = driver.act(|chain, _host| chain.session_mut().submit(SessionCommand::ExitToMenu));
    assert!(matches!(phases, CommandResult::Exited(_)));
    assert!(
        driver.chain().ticks().consumers.handlers_registered,
        "退出链无自动注销映射（缺口登记；显式动作保持状态）"
    );
    let blocked = driver.push_frame(FrameInput::tick(150));
    assert_eq!(blocked.blocked, Some(FrameBlocked::SessionExited));
    assert!(
        driver.chain().ticks().consumers.handlers_registered,
        "早退拒绝帧不改订阅态"
    );
    driver.act(|chain, _| {
        chain.unregister_tick_handlers();
        chain.unregister_tick_handlers();
    });
    assert!(!driver.chain().ticks().consumers.handlers_registered);
    assert_eq!(
        driver
            .chain()
            .ticks()
            .journal()
            .iter()
            .filter(|e| matches!(
                e.op,
                JournalOp::HandlersUnregistered {
                    station_va: 0x6f3551a0
                }
            ))
            .count(),
        3,
        "注销站逐次落档：开战提交 1 + 终止提交重调 2"
    );
    let blocked2 = driver.push_frame(FrameInput::tick(175));
    assert_eq!(blocked2.blocked, Some(FrameBlocked::SessionExited));
    assert!(!driver.chain().ticks().consumers.handlers_registered);
}

// ===== 面九：正式 bin 冒烟（war3_game 双跑同输出） =====

/// 正式 headless 入口实跑：Booty Bay 真档 → begin_world → --open-gate 显式
/// 三站 → 6 帧固定节拍 → exit 0+summary 行；同输入双跑 stdout 逐字节相等
/// （preview_pack_e0216 同口径——确定性是 driver 的交付面）。
#[test]
fn bin_smoke_deterministic_double_run() {
    let map = booty_path("binsmoke");
    let exe = env!("CARGO_BIN_EXE_war3_game");
    let run = || {
        let out = std::process::Command::new(exe)
            .arg("--map")
            .arg(&map)
            .arg("--frames")
            .arg("6")
            .arg("--open-gate")
            .arg("--credit")
            .arg("100")
            .output()
            .expect("bin 启动");
        assert!(out.status.success(), "bin 应 exit 0：{:?}", out.status);
        String::from_utf8(out.stdout).expect("stdout UTF-8")
    };
    let first = run();
    let second = run();
    let _ = std::fs::remove_file(&map);
    assert_eq!(first, second, "双跑 stdout 逐字节相等（无墙钟确定性）");
    assert!(
        first.starts_with("map=Booty Bay "),
        "装载成功行：{}",
        first.lines().next().unwrap_or("")
    );
    assert!(
        first.lines().any(|l| l.contains("game_ticks_pumped=15")),
        "6 帧=首帧 delta 0 零子步+5 帧×3 子步：{}",
        first.lines().last().unwrap_or("")
    );
    assert!(
        first.lines().any(|l| l.contains("playable=false")),
        "Pending 缺口在册恒假"
    );
}
