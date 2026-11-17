//! 运行时装配验收（运行时装配班 2026-11-14；E-0231 纯消费，零新取证）。
//!
//! 任务链全链可调：**GameSession（装载，WaitWorld）→
//! [`war3::runtime_host::GameHost::world_start`]（=world_runtime::
//! WorldRuntime::world_start，显式输入=旗标/隐藏实参/host 钩）→
//! SessionRuntime 九站（经 `world_runtime_mut` 显式驱动）→
//! worldclock::advance（经 `WorldRuntime::drive_tick` 别名桥单一源=
//! TickRuntime::drive 单一泵，**时间戳显式输入**）→ HUD 刷新
//! （`hud_frame`=HudRuntime 真接口）→ `GameHost::world_tick_frame` 记账**。
//!
//! 验收面（任务书口径）：
//! 1. **八态逐一**：NONE/JOINED/FAKED/PLAYING/PAUSING/PAUSED/存档暂停/复位——
//!    每态过站+帧驱动+状态/预算/派发断言（不止事件计数）；
//! 2. **Live 纪律**：逐帧 `session_phase==WaitWorld` 机械断言+`live_entry` 恒
//!    None+宿主相位机零触碰（模型态 WorldPhase 与 glue Phase 两域分立）；
//! 3. **时间戳显式**：journal `DriveIn.ts` 逐帧==调用方输入（无墙钟面）；
//! 4. **HUD 刷新=真 HudRuntime**：每帧 `hud_refreshed`+quad 数>0（语料门）；
//! 5. **阻塞面**：NotInGame/NoWorldRuntime/SessionExited/SpeedDenominatorZero
//!    （分母零=E-0231 未决⑨ 原版 #DE 位形，模型层拒绝状态零变更）+收尾整体
//!    释放+帧计数跨会话单调+正式域/旧接缝面并存计数分立；
//! 6. **world_start 失败面**：六短路点采样（WorldInit/SessionGate）+world_started
//!    翻回 false；
//! 7. **Pending/Unsupported 显式**（world_events 登记面）：世界模拟本体/JASS
//!    tick=Pending、单位移动/寻路/战斗伤害/AI=Unsupported（无证据不实现）。
//!
//! 语料缺失=显式 skip-with-reason（不静默绿）。

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use war3::game_session::{LoadPolicy, SessionCommand};
use war3::glue::ingame::Phase;
use war3::netsession::{self, state, SessionHost, DESCRIPTOR_DWORDS};
use war3::runtime_host::{
    GameHost, HostPhase, HostStartResult, ResumeMenuReport, TickConsumer, TickOutcome, TickRecord,
    WorldFrameBlocked, WorldStartError, WorldTickFrame,
};
use war3::tick_runtime::{HudRefreshCause, JournalOp, WorldTickHost};
use war3::world_events::{consumers_for, host_contracts, ConsumerStatus};
use war3::world_runtime::WorldPhase;
use war3::worldclock::{ClockEvent, RATE_TABLE};
use war3::worldstart::{WorldStartFailure, WorldStartHost};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 提取 Booty Bay 到临时盘（game_host_chain 同 fixture；缺语料=None→skip）。
fn extract_booty(tag: &str) -> Option<PathBuf> {
    let src = Path::new(INSTALL).join("war3.mpq");
    if !src.exists() {
        eprintln!("SKIP_ENV 缺基准语料 war3.mpq：{}", src.display());
        return None;
    }
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp: PathBuf = std::env::temp_dir().join(format!("runtime_assembly_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    Some(tmp)
}

/// 安装根在场门（Game.dll+四 MPQ；HUD 绑定前置）。
fn install_ready() -> bool {
    let base = Path::new(INSTALL);
    base.join("Game.dll").exists()
        && ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
            .iter()
            .all(|n| base.join(n).exists())
}

fn nz(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

/// 装配宿主（三 host 合一：WorldStartHost × WorldTickHost × SessionHost）。
///
/// 外域钩=显式脚本化（信用有限——防 PAUSED 回充臂不退环；走时数据全由
/// 调用方显式供给，无墙钟）。`full()`=worldstart 六门全开（编排成功形态）。
#[derive(Default)]
struct AssemblyHost {
    // worldstart 门
    world_init: bool,
    gate_flag: bool,
    session_switch: bool,
    gate_0x104: bool,
    mapset_ready: bool,
    jass_ok: bool,
    rate_param: u32,
    // tick 消费链
    credit: i32,
    grants_left: u32,
    grants_used: u32,
    hud_causes: Vec<HudRefreshCause>,
    pump_events: Vec<ClockEvent>,
    // 会话站
    can_pause: bool,
    save_events: Vec<(i32, u32, i32)>,
    counters_bumped: Vec<u8>,
    rejects: Vec<(i32, i32)>,
}

impl AssemblyHost {
    fn full() -> Self {
        AssemblyHost {
            world_init: true,
            gate_flag: true,
            session_switch: true,
            gate_0x104: true,
            mapset_ready: true,
            jass_ok: true,
            rate_param: 2,
            can_pause: true,
            credit: 25,
            grants_left: 64,
            ..AssemblyHost::default()
        }
    }
}

impl WorldStartHost for AssemblyHost {
    fn gate_flag(&mut self) -> bool {
        self.gate_flag
    }
    fn world_init(&mut self) -> bool {
        self.world_init
    }
    fn session_switch_reset(&mut self) -> bool {
        self.session_switch
    }
    fn gate_0x104(&mut self) -> bool {
        self.gate_0x104
    }
    fn mapset_ready(&mut self) -> bool {
        self.mapset_ready
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        self.jass_ok
    }
    fn rate_idx_param(&mut self) -> u32 {
        self.rate_param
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
}

impl WorldTickHost for AssemblyHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.grants_left == 0 {
            return None;
        }
        self.grants_left -= 1;
        self.grants_used += 1;
        Some(self.credit)
    }
    fn command_pump(&mut self, event: ClockEvent) {
        self.pump_events.push(event);
    }
    fn hud_refresh(&mut self, cause: HudRefreshCause) {
        self.hud_causes.push(cause);
    }
}

impl SessionHost for AssemblyHost {
    fn can_pause(&mut self, _who: u8) -> bool {
        self.can_pause
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.counters_bumped.push(who);
    }
    fn net_slot(&mut self, a: u8, _b: u32) -> u8 {
        a
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.save_events.push((slot, param, resumed));
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.rejects.push((from, to));
    }
}

/// Live 纪律逐帧断言（会话相位/进入登记/HUD 刷新）。
fn assert_live_discipline(host: &GameHost, frame: &WorldTickFrame) {
    assert_eq!(
        frame.session_phase,
        Phase::WaitWorld,
        "世界帧不得把 WaitWorld/模型态伪装成 Live（帧 {}）",
        frame.frame
    );
    let session = host.session().expect("InGame 会话在持");
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert!(
        session.live_entry().is_none(),
        "世界帧不得注入 LiveObservation"
    );
    assert!(
        frame.hud_refreshed,
        "HUD 刷新=HudRuntime 真接口（帧 {}）",
        frame.frame
    );
    assert!(frame.hud_quads > 0, "刷新帧应有 quad（帧 {}）", frame.frame);
}

/// ① 全链八态验收：NONE→JOINED→FAKED（slot 1）→STATE_3→PLAYING→PAUSING→
/// PAUSED→恢复→存档暂停→存档完成→复位；逐帧 Live 纪律+时间戳回显+时钟算术。
#[test]
fn formal_chain_states_live_discipline_timestamps() {
    let Some(booty) = extract_booty("chain") else {
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{INSTALL}");
        return;
    }
    let mut host = GameHost::new(INSTALL);
    match host.menu_loading_edge(&booty, LoadPolicy::default()) {
        HostStartResult::Started { phase, .. } => assert_eq!(phase, Phase::WaitWorld),
        other => panic!("Booty Bay 装载应 Started：{other:?}"),
    }
    assert_eq!(host.phase(), HostPhase::InGame);

    // 正式世界域接入（显式输入：3 槽〔slot0=链路/slot1=FAKED 面〕+本机槽 0）。
    host.attach_world_runtime(nz(3), 0);
    assert!(host.world_runtime().is_some());
    assert!(host.tick_runtime().is_some());
    assert_eq!(host.world_frames(), 0);

    let mut h = AssemblyHost::full();

    // F0（ts=0）：NONE+编排未过=WaitWorld 投影（走时门关早退）。
    let f0 = host.world_tick_frame(&mut h, 0).expect("F0");
    assert_eq!(f0.world_phase, WorldPhase::WaitWorld);
    assert!(!f0.drive.gate_open);
    assert_eq!(f0.drive.cause.game_ticks, 0);
    assert_live_discipline(&host, &f0);

    // 世界启动编排（显式输入=旗标/隐藏实参；速率档实参=2）。
    host.world_start(&mut h, true, 0xaa, 0xbb)
        .expect("world_start 全门放行");
    assert!(host.world_runtime().unwrap().world_started());
    assert_eq!(host.world_runtime().unwrap().clock.rate_idx_22a8, 2);
    assert_eq!(host.world_runtime().unwrap().clock.rate_scale_22ac, 1.0);

    // F1（ts=25）：**NONE** 态验收（编排过终门=WorldInitialized，走时门仍关）。
    {
        let rt = host.world_runtime().unwrap();
        assert_eq!(rt.session_gate_state(), state::NONE);
        assert_eq!(
            netsession::state_name(rt.session_gate_state()),
            "GAME_STATE_NONE"
        );
    }
    let f1 = host.world_tick_frame(&mut h, 25).expect("F1");
    assert_eq!(f1.world_phase, WorldPhase::WorldInitialized);
    assert!(!f1.drive.gate_open);
    assert_eq!(f1.drive.cause.game_ticks, 0);
    assert_live_discipline(&host, &f1);

    // **JOINED**（加入站 kind=1 full；描述符/网槽/加入旗写面）。
    let descriptor = [0x11u32; DESCRIPTOR_DWORDS];
    {
        let rt = host.world_runtime_mut().unwrap();
        assert!(rt
            .session
            .join(&mut h, 0, 1, true, &descriptor, 5, 0x1234)
            .expect("slot 0 在表"));
        let rec = &rt.session.records[0];
        assert_eq!(rec.state_0278, state::JOINED);
        assert_eq!(netsession::state_name(rec.state_0278), "GAME_STATE_JOINED");
        assert_eq!(rec.joined_0288, 1);
        assert_eq!(rec.flag_028c, 1);
        assert_eq!(rec.net_slot_02dc, 5, "网槽字节=host.net_slot(a,b) 回填");
    }
    // F2（ts=50）：JOINED<PLAYING=门关。
    let f2 = host.world_tick_frame(&mut h, 50).expect("F2");
    assert_eq!(f2.world_phase, WorldPhase::WorldInitialized);
    assert!(!f2.drive.gate_open);
    assert_live_discipline(&host, &f2);

    // **FAKED**（slot 1，NONE 门；slot 0 已 JOINED=伪玩家站拒绝面）。
    {
        let rt = host.world_runtime_mut().unwrap();
        assert!(rt
            .session
            .fake(&mut h, 1, &descriptor, 0x5678)
            .expect("slot 1 在表"));
        assert_eq!(rt.session.records[1].state_0278, state::FAKED);
        assert_eq!(
            netsession::state_name(rt.session.records[1].state_0278),
            "GAME_STATE_FAKED"
        );
        assert_eq!(rt.session.records[1].joined_0288, 1);
        assert!(!rt.session.fake(&mut h, 0, &descriptor, 0x5678).unwrap());
    }

    // STATE_3（JOINED→3）→ **PLAYING**（开跑站 kind=1：走时门由此打开）。
    {
        let rt = host.world_runtime_mut().unwrap();
        assert!(rt.session.on_event_state3(&mut h, 0, 1).unwrap());
        assert_eq!(rt.session.gate_state(), state::STATE_3);
        assert!(rt.session.on_event_playing(&mut h, 0, 1).unwrap());
        assert_eq!(rt.session.gate_state(), state::PLAYING);
        assert_eq!(
            netsession::state_name(rt.session.gate_state()),
            "GAME_STATE_PLAYING"
        );
        // 速度分子/分母=调用方显式给值（E-0231 未决⑨：写方未证）。
        rt.clock.speed_num_22b4 = 1;
        rt.clock.speed_den_22b8 = 1;
    }

    // F3（ts=75）：首个走时帧——prev_ts 仍 0（门关帧不更新）→delta=75→
    // 预算 75→3 turn×（RATE_TABLE[2]=5 子步）=15 GameTick；game_ms=75。
    let f3 = host.world_tick_frame(&mut h, 75).expect("F3");
    assert!(f3.drive.gate_open);
    assert_eq!(f3.drive.cause.game_ticks, 15, "3 turn × 5 子步");
    assert_eq!(f3.drive.top_up_grants, 3);
    assert_eq!(f3.world_phase, WorldPhase::Playing);
    assert_live_discipline(&host, &f3);
    {
        let clock = &host.world_runtime().unwrap().clock;
        assert_eq!(clock.budget_2250, 0);
        assert_eq!(clock.game_ms_1c70, 75);
        assert_eq!(clock.prev_ts_224c, 75);
        assert_eq!(clock.speed_22b0, 1.0, "自适应 den==0 支=1.0 档直传");
        assert_eq!(RATE_TABLE[clock.rate_idx_22a8.clamp(0, 2) as usize], 5);
    }

    // **PAUSING**（暂停站：可暂停门+发起者+计数支）。
    {
        let rt = host.world_runtime_mut().unwrap();
        assert!(rt.session.pause_request(&mut h, 0, 7, true).unwrap());
        let rec = &rt.session.records[0];
        assert_eq!(rec.state_0278, state::PAUSING);
        assert_eq!(netsession::state_name(rec.state_0278), "GAME_STATE_PAUSING");
        assert_eq!(rec.pauser_02dd, 7);
    }
    assert_eq!(h.counters_bumped, vec![7u8], "count 支=暂停计数 +1");

    // F4（ts=100）：PAUSING 走时至 turn 边界——泵内 5→6 回落经状态机落账。
    let f4 = host.world_tick_frame(&mut h, 100).expect("F4");
    assert_eq!(
        f4.drive.cause.game_ticks, 5,
        "PAUSING 期时钟照走（1 turn×5 子步）"
    );
    assert_eq!(f4.world_phase, WorldPhase::Paused);
    assert_live_discipline(&host, &f4);
    {
        let rt = host.world_runtime().unwrap();
        assert_eq!(rt.session_gate_state(), state::PAUSED);
        assert_eq!(
            netsession::state_name(rt.session_gate_state()),
            "GAME_STATE_PAUSED"
        );
        assert_eq!(rt.clock.game_ms_1c70, 100);
    }
    // turn 尾状态写回落 journal（5→6 经 SetGameState 合法转移）。
    {
        let ticks = host.tick_runtime().unwrap();
        let writes: Vec<&JournalOp> = ticks
            .journal()
            .iter()
            .map(|e| &e.op)
            .filter(|op| matches!(op, JournalOp::StateWriteTurnTail { .. }))
            .collect();
        assert_eq!(
            writes,
            vec![&JournalOp::StateWriteTurnTail {
                from: state::PAUSING,
                to: state::PAUSED,
            }]
        );
    }

    // F5（ts=125）：**PAUSED** 态走时——本机槽!=1 无回充臂=零 GameTick。
    let f5 = host.world_tick_frame(&mut h, 125).expect("F5");
    assert_eq!(f5.world_phase, WorldPhase::Paused);
    assert_eq!(f5.drive.cause.game_ticks, 0, "PAUSED 不派发 GameTick");
    assert!(!f5.drive.cause.idle_tick, "无子步毫秒=无 IdleTick");
    assert!(f5.drive.cause.async_idle, "真实帧增量照发 AsyncIdleTick");
    assert_live_discipline(&host, &f5);
    assert_eq!(
        host.world_runtime().unwrap().clock.game_ms_1c70,
        100,
        "PAUSED 帧游戏毫秒不动"
    );

    // 恢复站（PAUSED→PLAYING；发起者清 0xff）。
    {
        let rt = host.world_runtime_mut().unwrap();
        assert!(rt.session.unpause(&mut h, 0).unwrap());
        assert_eq!(rt.session.gate_state(), state::PLAYING);
        assert_eq!(rt.session.records[0].pauser_02dd, netsession::PAUSER_NONE);
    }

    // **存档暂停**（预算 8000ms+恢复旗；was_paused=0）→预算挡恢复→存档完成
    // （恢复旗→PLAYING+派发 SaveComplete）。
    {
        let rt = host.world_runtime_mut().unwrap();
        let was = rt.session.save_pause(&mut h, 0, 9).unwrap();
        assert_eq!(was, 0, "原未暂停");
        let rec = &rt.session.records[0];
        assert_eq!(rec.state_0278, state::PAUSING, "存档暂停=置 PAUSING");
        assert_eq!(rec.save_budget_02e0, netsession::SAVE_PAUSE_BUDGET_MS);
        assert_eq!(rec.resume_after_save_02e4, 1);
        assert_eq!(rec.pauser_02dd, 9);
        // 预算非零挡恢复站。
        assert!(!rt.session.unpause(&mut h, 0).unwrap(), "存档预算挡恢复");
        assert_eq!(rt.session.gate_state(), state::PAUSING);
        // 存档完成站：恢复旗非零→PLAYING+预算/旗清零+事件派发。
        rt.session.save_complete(&mut h, 0, 0x99).unwrap();
        let rec = &rt.session.records[0];
        assert_eq!(rec.state_0278, state::PLAYING);
        assert_eq!(rec.save_budget_02e0, 0);
        assert_eq!(rec.resume_after_save_02e4, 0);
        assert_eq!(rec.pauser_02dd, netsession::PAUSER_NONE);
    }
    assert_eq!(h.save_events, vec![(0, 0x99, 1)]);

    // **复位**（→NONE；prev_state 保存+域清扫；复位≠世界拆除）。
    {
        let rt = host.world_runtime_mut().unwrap();
        rt.session.reset(&mut h, 0).unwrap();
        let rec = &rt.session.records[0];
        assert_eq!(rec.state_0278, state::NONE);
        assert_eq!(rec.prev_state_027c, state::PLAYING, "复位前状态保存");
        assert_eq!(rec.cmd_buffer_0284, 0);
        assert_eq!(rec.joined_0288, 0);
        assert_eq!(rec.flag_028c, 0);
        assert_eq!(rec.net_slot_02dc, 0xff);
        assert_eq!(rec.pauser_02dd, netsession::PAUSER_NONE);
        assert_eq!(rec.save_budget_02e0, 0);
    }

    // F6（ts=150）：复位后门关（world_started 仍 true→WorldInitialized 投影）；
    // slot 1 FAKED 不在别名同步域（帧只同步 slot 0）。
    let f6 = host.world_tick_frame(&mut h, 150).expect("F6");
    assert_eq!(f6.world_phase, WorldPhase::WorldInitialized);
    assert!(!f6.drive.gate_open);
    assert_live_discipline(&host, &f6);
    assert_eq!(
        host.world_runtime().unwrap().session.records[1].state_0278,
        state::FAKED,
        "slot 1 不在 env↔slot0 别名域，帧驱动不触碰"
    );

    // 时间戳显式回显：journal DriveIn.ts 逐帧==调用方输入（无墙钟面）。
    let drive_ts: Vec<i32> = host
        .tick_runtime()
        .unwrap()
        .journal()
        .iter()
        .filter_map(|e| match e.op {
            JournalOp::DriveIn { ts, .. } => Some(ts),
            _ => None,
        })
        .collect();
    assert_eq!(drive_ts, vec![0, 25, 50, 75, 100, 125, 150]);

    // 公共操作后两份状态/缓冲副本恒一致（同一性桥不变量）。
    assert!(
        host.tick_runtime().unwrap().states_agree(),
        "clock/record 副本一致"
    );
    // HUD 刷新通知钩与刷新本体分离（每帧一通知，非渲染本体）。
    assert_eq!(h.hud_causes.len(), 7);
    assert_eq!(h.hud_causes[3].game_ticks, 15);
    // 旧接缝面零驱动（并存不互通：正式帧不进 world_ticks 计数）。
    assert_eq!(host.world_ticks(), 0);
    assert_eq!(host.world_frames(), 7);
}

/// ② 阻塞面+分母零+收尾释放+接缝并存：四拒绝态逐一+计数分立+跨会话单调。
#[test]
fn blocked_faces_den_zero_release_and_seam_coexistence() {
    let Some(booty) = extract_booty("blocked") else {
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{INSTALL}");
        return;
    }
    let mut host = GameHost::new(INSTALL);
    let mut h = AssemblyHost::full();

    // Menu 相位门（无会话即无世界域）。
    assert_eq!(
        host.world_tick_frame(&mut h, 0),
        Err(WorldFrameBlocked::NotInGame)
    );
    assert_eq!(
        host.world_start(&mut h, true, 0, 0),
        Err(WorldStartError::NotInGame)
    );

    // InGame 未接入=NoWorldRuntime。
    match host.menu_loading_edge(&booty, LoadPolicy::default()) {
        HostStartResult::Started { .. } => {}
        other => panic!("Booty Bay 装载应 Started：{other:?}"),
    }
    assert_eq!(
        host.world_tick_frame(&mut h, 0),
        Err(WorldFrameBlocked::NoWorldRuntime)
    );
    assert_eq!(
        host.world_start(&mut h, true, 0, 0),
        Err(WorldStartError::NoWorldRuntime)
    );

    // 接入+开跑（速度分母保持 CRT 零初值=分母零位形）。
    host.attach_world_runtime(nz(1), 0);
    {
        let rt = host.world_runtime_mut().unwrap();
        let descriptor = [0u32; DESCRIPTOR_DWORDS];
        rt.session
            .join(&mut h, 0, 1, true, &descriptor, 0, 0)
            .unwrap();
        rt.session.on_event_state3(&mut h, 0, 1).unwrap();
        rt.session.on_event_playing(&mut h, 0, 1).unwrap();
        rt.clock.speed_num_22b4 = 1;
        // speed_den_22b8 保持 0（E-0231 未决⑨：写方未证——不代写）。
    }
    assert_eq!(
        host.world_tick_frame(&mut h, 25),
        Err(WorldFrameBlocked::SpeedDenominatorZero)
    );
    {
        // 拒绝=状态零变更（预算/毫秒不动）。
        let clock = &host.world_runtime().unwrap().clock;
        assert_eq!(clock.budget_2250, 0);
        assert_eq!(clock.game_ms_1c70, 0);
        assert_eq!(host.world_frames(), 0);
    }

    // 显式补分母后走通。
    host.world_runtime_mut().unwrap().clock.speed_den_22b8 = 1;
    let f1 = host.world_tick_frame(&mut h, 25).expect("分母给值后走通");
    assert_eq!(f1.frame, 1);
    assert!(f1.drive.gate_open);

    // 旧接缝面并存（attach_world 伪实现；两计数分立互不串账）。
    struct ScriptedWorld;
    impl war3::runtime_host::WorldRuntime for ScriptedWorld {
        fn tick(&mut self, _snapshot: &war3::game_session::HudSnapshot) -> TickOutcome {
            TickOutcome::Advanced
        }
    }
    let seen = Rc::new(RefCell::new(Vec::new()));
    struct RecordingConsumer {
        seen: Rc<RefCell<Vec<TickRecord>>>,
    }
    impl TickConsumer for RecordingConsumer {
        fn consume(&mut self, record: &TickRecord) {
            self.seen.borrow_mut().push(record.clone());
        }
    }
    host.attach_world(Box::new(ScriptedWorld));
    host.attach_tick_consumer(Box::new(RecordingConsumer { seen: seen.clone() }));
    let seam = host.world_tick().expect("旧接缝面照常驱动");
    assert_eq!(
        seam,
        TickRecord {
            tick: 1,
            phase: Phase::WaitWorld,
            outcome: TickOutcome::Advanced,
        }
    );
    let formal = host.world_tick_frame(&mut h, 50).expect("正式帧照常驱动");
    assert_eq!(formal.frame, 2);
    assert_eq!(host.world_ticks(), 1, "接缝计数只计接缝 tick");
    assert_eq!(host.world_frames(), 2, "正式计数只计正式帧");

    // 退出终结：两面同拒。
    host.submit(SessionCommand::ExitToMenu).expect("退出命令");
    assert_eq!(
        host.world_tick_frame(&mut h, 75),
        Err(WorldFrameBlocked::SessionExited)
    );
    assert_eq!(
        host.world_tick(),
        Err(war3::runtime_host::WorldTickError::SessionExited)
    );

    // 收尾：两域整体释放；帧计数跨会话单调保留。
    let report: ResumeMenuReport = host.resume_menu().expect("收尾");
    assert!(report.world_released, "双域接入=收尾释放面为真");
    assert!(host.world_runtime().is_none());
    assert!(host.tick_runtime().is_none());
    assert!(!host.world_attached());
    assert_eq!(host.world_frames(), 2, "帧计数跨收尾单调保留");
    assert_eq!(host.world_ticks(), 1);

    // 二轮进入：正式域不复活（NoWorldRuntime）；重接入后帧计数续单调。
    match host.menu_loading_edge(&booty, LoadPolicy::default()) {
        HostStartResult::Started { .. } => {}
        other => panic!("Booty Bay 二轮装载应 Started：{other:?}"),
    }
    assert_eq!(
        host.world_tick_frame(&mut h, 100),
        Err(WorldFrameBlocked::NoWorldRuntime)
    );
    host.attach_world_runtime(nz(1), 0);
    let f3 = host.world_tick_frame(&mut h, 100).expect("重接入驱动");
    assert_eq!(f3.frame, 3, "帧序跨会话续单调（审计面）");
    assert_eq!(
        *seen.borrow(),
        vec![seam.clone()],
        "接缝消费方只见接缝 tick"
    );
}

/// ③ world_start 失败面：短路点透传+world_started 翻回 false。
#[test]
fn world_start_failure_faces() {
    let Some(booty) = extract_booty("wsfail") else {
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{INSTALL}");
        return;
    }
    let mut host = GameHost::new(INSTALL);
    match host.menu_loading_edge(&booty, LoadPolicy::default()) {
        HostStartResult::Started { .. } => {}
        other => panic!("Booty Bay 装载应 Started：{other:?}"),
    }
    host.attach_world_runtime(nz(1), 0);

    // 世界初始化返 0=WorldInit 短路（后续全部止步）。
    let mut h = AssemblyHost {
        world_init: false,
        ..AssemblyHost::full()
    };
    assert_eq!(
        host.world_start(&mut h, true, 0, 0),
        Err(WorldStartError::Failed(WorldStartFailure::WorldInit))
    );
    assert!(!host.world_runtime().unwrap().world_started());
    let f = host
        .world_tick_frame(&mut h, 0)
        .expect("失败后帧照常（门关）");
    assert_eq!(f.world_phase, WorldPhase::WaitWorld);

    // 会话门短路（world_init 过、gate_flag==0）。
    let mut h = AssemblyHost {
        gate_flag: false,
        ..AssemblyHost::full()
    };
    assert_eq!(
        host.world_start(&mut h, true, 0, 0),
        Err(WorldStartError::Failed(WorldStartFailure::SessionGate))
    );
    assert!(!host.world_runtime().unwrap().world_started());
}

/// ④ Pending/Unsupported 显式登记（world_events 静态面；无语料依赖）。
#[test]
fn world_events_registry_pending_unsupported_explicit() {
    let status_of = |key: u32, name: &str| {
        consumers_for(key)
            .iter()
            .find(|e| e.name == name)
            .unwrap_or_else(|| panic!("{name} 应在登记表"))
            .status
    };
    let gt = war3::worldclock::key::GAME_TICK;
    // Closed（本仓已可执行消费）。
    assert_eq!(
        status_of(gt, "record-chain-dispatch"),
        ConsumerStatus::Closed
    );
    assert_eq!(status_of(gt, "command-pump-chain"), ConsumerStatus::Closed);
    assert_eq!(
        status_of(gt, "session-state-turn-tail"),
        ConsumerStatus::Closed
    );
    // tick_exec 接线泵刀（20d48ef3）已把 JASS tick 执行域接为 Closed
    // （注册单一源=`world_events`；本断言曾与前者漂移，2026-11-16 勘正）。
    assert_eq!(status_of(gt, "jass-tick-execution"), ConsumerStatus::Closed);
    // Pending（消费方存在性已证、语义体未取——无可执行钩）。
    assert_eq!(
        status_of(gt, "world-simulation-body"),
        ConsumerStatus::Pending
    );
    // Pending（E-0250 消费刀 2026-11-17：证据面在档+执行模型在册，终边未全闭）。
    for name in ["unit-movement", "pathing"] {
        assert_eq!(
            status_of(gt, name),
            ConsumerStatus::Pending,
            "{name} 升 Pending"
        );
    }
    // Unsupported（无证据面——战斗伤害/AI 红线不实现）。
    for name in ["combat-damage", "ai"] {
        assert_eq!(
            status_of(gt, name),
            ConsumerStatus::Unsupported,
            "{name} 无证据不实现"
        );
    }
    // 宿主契约面（HUD 刷新通知=Closed；原版 HUD=渲染分链独立注记在档）。
    assert_eq!(
        host_contracts()
            .iter()
            .find(|e| e.name == "hud-refresh-notification")
            .expect("hud-refresh-notification 在档")
            .status,
        ConsumerStatus::Closed
    );
}
