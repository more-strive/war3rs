//! 记录流开战链验收（E-0231 刀15·纯消费）：FUN_6f3098d0 走查分发 → 四站
//! 路由 → 0x1b GameStart 真输入 → 世界启动 → 链级 Live → GameTick 开跑。
//!
//! 证据（在库，零新取证）：
//! - E-0231 增补（取证班廿一·ao-aq）：记录流走查体全域（EDI=泵旗?本机槽:0、
//!   段 B 门 `[env+EDI*0x304+0x278]`、解析标志 0x100 → `[env+0x610]=1`）、跳表
//!   0x6f30acd0 四站在档（0x10/0x15/0x1b/0x1c）、包装体类键 0x4009007e/
//!   0x4009007f、时钟泵走时门 `[env+0x278]`；
//! - E-0231 事实F（CNetSession 状态机 NONE→JOINED→3→PLAYING）、事实D（25ms
//!   turn/5ms 子步/RATE_TABLE[0]=3）；
//! - E-0213 面②（暂停命令对与 GAME_STATE 两层分立）；E-0210/E-0219（链记录）；
//! - E-0212/E-0228（Booty Bay 真档装载链）；E-0206/E-0104（Live 观测纪律）。
//!
//! **边界**：站体槽恒 0（回调实参字面 0，事件 +0x10 泵槽仅审计）；join 描述符
//! 0x2e dword=显式接缝（事件 +0x34 布局未证）；状态 tag=观测读数（未观测不
//! 造值）；写内存/注入类动作不经本链；`playable` 恒假（世界模拟本体 Pending）。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::camstate::{STATE_TAG_NONE, STATE_TAG_POOL};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::glue::ingame::Phase;
use war3::live_state::{ChainLiveError, ObservationSource};
use war3::netcmd::{
    station_of, ChainDispatchEnv, ChainEventOutcome, ChainRecord, ChainStation, CommandPump,
    CommandRecordChain, PumpMode, EVENT_FLAG_PARSED, EVENT_KEY_READY, EVENT_KEY_START,
};
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::tick_runtime::WorldTickHost;
use war3::world_entry::{ChainJoin, ChainRouteOutcome, ChainStartError, WorldEntryChain};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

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
    let tmp = std::env::temp_dir().join(format!("chain_live_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

fn chain_join() -> ChainJoin {
    ChainJoin {
        descriptor: [0u32; DESCRIPTOR_DWORDS],
        net_a: 1,
        net_b: 7,
    }
}

/// 事件载荷首 dword=kind（1=各站回调入参）。
fn kind_bytes(kind: u32) -> Vec<u8> {
    kind.to_le_bytes().to_vec()
}

#[derive(Default)]
struct FullHost {
    game_ticks_seen: usize,
    deny_world_init: bool,
}

impl WorldStartHost for FullHost {
    fn world_init(&mut self) -> bool {
        !self.deny_world_init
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

impl WorldTickHost for FullHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks_seen += 1;
    }
}

fn pump() -> CommandPump {
    CommandPump::new(PumpMode::Gated)
}

// ===== 面一：走查表面（clamp/类名/类键/载荷<4=解析失败/余帧 Unsupported） =====

#[test]
fn dispatch_surface_clamp_names_keys_and_parse_forms() {
    // 分发字节 clamp：>=0x40 → 0x32（走查前归一）。
    let rec = ChainRecord::new(0x41, kind_bytes(1), 0, false);
    assert_eq!(rec.frame, 0x32);
    assert_eq!(station_of(rec.frame), None);
    assert_eq!(war3::netcmd::frame_class(rec.frame), None);

    // 四站在档；余帧 Unsupported。
    assert_eq!(station_of(0x10), Some(ChainStation::Join { full: true }));
    assert_eq!(station_of(0x15), Some(ChainStation::Join { full: false }));
    assert_eq!(station_of(0x1b), Some(ChainStation::State3));
    assert_eq!(station_of(0x1c), Some(ChainStation::State4));
    assert_eq!(station_of(0x1e), None);
    assert_eq!(
        war3::netcmd::frame_class(0x1b),
        Some("CNetEventGameStart"),
        "跳表块类名串"
    );
    assert_eq!(war3::netcmd::event_key(0x1b), Some(EVENT_KEY_START));
    assert_eq!(war3::netcmd::event_key(0x1c), Some(EVENT_KEY_READY));
    assert_eq!(war3::netcmd::event_key(0x10), None, "类键仅 0x1b/0x1c 在档");

    // 分发：非泵记录 EDI=0；泵记录 EDI=本机槽（链 push=头插，逐条步进
    // 避序反转——到位序由 world_entry 帧前走查单条承载）。
    let mut chain = CommandRecordChain::new();
    let mut pm = pump();
    chain.push(ChainRecord::new(0x1b, kind_bytes(1), 0, false));
    let e0 = chain
        .step(&mut pm, 1, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    assert_eq!(e0.pump_slot, 0);
    assert_eq!(e0.kind, Some(1));
    assert_eq!(e0.event_key, Some(EVENT_KEY_START));
    assert_eq!(e0.outcome, ChainEventOutcome::Station(ChainStation::State3));
    chain.push(ChainRecord::new(0x1c, kind_bytes(1), 0, true));
    let e1 = chain
        .step(&mut pm, 1, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    assert_eq!(e1.pump_slot, 1, "泵旗标 ? 本机槽 : 0");
    assert_eq!(e1.outcome, ChainEventOutcome::Station(ChainStation::State4));

    // 载荷<4 字节=kind 缺席：解析失败站形，不回调（无站请求）。
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(0x1b, vec![1, 0, 0], 0, false));
    let r = chain.step(&mut pm, 1, &|k| k).unwrap().unwrap();
    let e = r.chain_event.unwrap();
    assert_eq!(e.kind, None);
    assert_eq!(e.outcome, ChainEventOutcome::ParseError { len: 3 });

    // 未建模帧：载荷足额也为 Unsupported（不猜站）。
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(0x22, kind_bytes(1), 0, false));
    let r = chain.step(&mut pm, 1, &|k| k).unwrap().unwrap();
    let e = r.chain_event.unwrap();
    assert_eq!(e.kind, Some(1));
    assert_eq!(e.outcome, ChainEventOutcome::Unsupported);
    assert_eq!(e.class, None, "类名仅四站在档");
}

// ===== 面二：段 B（latch/门/tag/执行条件） =====

#[test]
fn segment_b_latch_gates_and_dispatch_slot_flip() {
    let mut chain = CommandRecordChain::new();
    let mut pm = pump();
    let states = [0u32, 0u32];
    let env = ChainDispatchEnv {
        slot_states: &states,
        state_tag: None,
    };

    // 0x10 解析标志 0x100 + 段 B 门开（槽 0 NONE）→ latch。
    chain.push(ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED));
    let e = chain
        .step_gated(&mut pm, 1, &env, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    let b = e.segment_b.unwrap();
    assert!(b.executed, "EDI=0==[0x610] 初值 0");
    assert_eq!(b.gate_state, 0);
    assert!(b.gate_open);
    assert!(b.latched);
    assert_eq!(e.pump_slot, 1, "latch 当轮分发包槽随改 1");
    assert_eq!(chain.latch_0610(), 1);
    assert_eq!(chain.take_latch_0610(), Some(1));
    assert_eq!(chain.take_latch_0610(), None, "latch 只排空一次");

    // latch 后同帧再入 0x10（非泵）：EDI=0 != 1 → 段 B 不执行。
    chain.push(ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED));
    let e = chain
        .step_gated(&mut pm, 1, &env, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    let b = e.segment_b.unwrap();
    assert!(!b.executed);
    assert!(!b.latched, "段 B 不执行不 latch");
    assert_eq!(e.pump_slot, 0);
    assert_eq!(chain.latch_0610(), 1);

    // 0x1b 泵记录（EDI=本机槽 1==latch）→ 段 B 执行，门 ==1 开。
    let states = [0u32, 1u32];
    let env = ChainDispatchEnv {
        slot_states: &states,
        state_tag: None,
    };
    chain.push(ChainRecord::new(0x1b, kind_bytes(1), 0, true));
    let e = chain
        .step_gated(&mut pm, 1, &env, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    let b = e.segment_b.unwrap();
    assert!(b.executed);
    assert_eq!(b.gate_state, 1);
    assert!(b.gate_open, "0x1b 门 ==1");
    assert!(!b.latched, "latch 仅 0x10/0x15");
    assert_eq!(e.pump_slot, 1);

    // 0x1b 非泵（EDI=0 != latch）：段 B 不执行；门读数仍透出槽 0 值。
    chain.push(ChainRecord::new(0x1b, kind_bytes(1), 0, false));
    let e = chain
        .step_gated(&mut pm, 1, &env, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    let b = e.segment_b.unwrap();
    assert!(!b.executed);
    assert_eq!(b.gate_state, 0);
    assert!(!b.gate_open);
    assert_eq!(e.pump_slot, 0);

    // 门关（槽 0 已 JOINED ≥1）→ 不 latch。
    let mut chain = CommandRecordChain::new();
    let states = [1u32, 0u32];
    let env = ChainDispatchEnv {
        slot_states: &states,
        state_tag: None,
    };
    chain.push(ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED));
    let e = chain
        .step_gated(&mut pm, 1, &env, &|k| k)
        .unwrap()
        .unwrap()
        .chain_event
        .unwrap();
    let b = e.segment_b.unwrap();
    assert!(b.executed);
    assert!(!b.gate_open, "0x10/0x15 门 <1");
    assert!(!b.latched);
    assert_eq!(chain.latch_0610(), 0);
}

#[test]
fn segment_b_tag_reading_none_pool_alive() {
    for (tag, want) in [
        (Some(STATE_TAG_NONE), Some(0u8)),
        (Some(STATE_TAG_POOL), Some(0)),
        (Some(0x1234_5678), Some(1)),
        (None, None),
    ] {
        let mut chain = CommandRecordChain::new();
        let mut pm = pump();
        let states = [0u32];
        let env = ChainDispatchEnv {
            slot_states: &states,
            state_tag: tag,
        };
        chain.push(
            ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED),
        );
        let e = chain
            .step_gated(&mut pm, 1, &env, &|k| k)
            .unwrap()
            .unwrap()
            .chain_event
            .unwrap();
        assert_eq!(e.segment_b.unwrap().tag_alive, want, "tag={tag:?}");
    }
}

// ===== 面三：记录流 → Live 端到端（Booty Bay 真档） =====

#[test]
fn record_stream_reaches_live_and_game_tick_runs() {
    let mut chain = mk_chain("e2e");
    let mut host = FullHost::default();
    chain.set_chain_join(chain_join());
    assert_eq!(chain.in_game_0610(), 0);
    assert_eq!(chain.session().phase(), Phase::WaitWorld);

    // 帧 0：0x10 GameCreate（解析标志 0x100）→ join 站 + latch。
    chain.push_command_record(
        ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED),
    );
    chain.frame(&mut host, 0).unwrap();
    let routes = chain.chain_routes();
    assert_eq!(routes.len(), 1);
    assert_eq!(
        routes[0].outcome,
        ChainRouteOutcome::Join {
            full: true,
            accepted: true
        }
    );
    assert_eq!(routes[0].state_before, state::NONE);
    assert_eq!(routes[0].state_after, state::JOINED);
    assert_eq!(routes[0].slot, 1, "事件 +0x10 泵槽（latch 轮改 1；审计）");
    assert_eq!(chain.in_game_0610(), 1, "latch 落会话域");
    assert_eq!(chain.world().session.local_slot_0610, 1);
    assert!(
        chain.world_start_requests() == 0,
        "GameCreate 不请求世界启动"
    );
    // 世界与 Live 两域均未动。
    assert!(!chain.world().world_started());
    assert_eq!(chain.session().phase(), Phase::WaitWorld);

    // 帧 1：0x1b GameStart → 状态 3 站 + 世界启动请求入队。
    chain.push_command_record(ChainRecord::new(0x1b, kind_bytes(1), 0, false));
    chain.frame(&mut host, 25).unwrap();
    let routes = chain.chain_routes();
    let last = routes.last().unwrap();
    assert_eq!(
        last.outcome,
        ChainRouteOutcome::State3 {
            accepted: true,
            world_start_queued: true
        }
    );
    assert_eq!(last.state_before, state::JOINED);
    assert_eq!(last.state_after, state::STATE_3);
    assert_eq!(chain.world_start_requests(), 1);
    // 两段式第二段未跑：世界尚未启动。
    assert!(!chain.world().world_started());
    assert_eq!(chain.session().phase(), Phase::WaitWorld);

    // 显式服务（帧末调用形状）：begin_world + 链级 Live。
    let rec = chain
        .service_world_start_request(&mut host, true, 0, 0)
        .expect("0x1b 已入队")
        .expect("全门放行应过 Live 门");
    assert_eq!(rec.observation.t_ms, 25);
    assert!(rec.world_initialized);
    assert_eq!(rec.observation.in_game_0610, 1);
    assert_eq!(rec.observation.state_tag, None, "未观测不造值");
    assert_eq!(rec.live.source, ObservationSource::ChainGameStart);
    assert_eq!(rec.live.state_tag, None);
    assert_eq!(rec.session_phase_before, Phase::WaitWorld);
    assert_eq!(chain.session().phase(), Phase::Live);
    assert!(chain.world().world_started());
    assert!(chain.world_start_requests() == 0);
    // 走时门未开（状态 3 < PLAYING）——Live ≠ 时钟开跑。
    assert!(!chain.world().clock_gate_open());

    // 游戏已初始化时，缺记录、截断记录与非 kind=1 都不能打开走时门。
    let drive = chain.frame(&mut host, 25).unwrap();
    assert!(!drive.gate_open);
    assert_eq!(drive.cause.game_ticks, 0);
    assert_eq!(chain.chain_routes().len(), 2);
    chain.push_command_record(ChainRecord::new(0x1c, vec![1, 0, 0], 0, false));
    let drive = chain.frame(&mut host, 25).unwrap();
    let bad = chain.chain_routes()[2];
    assert_eq!(bad.outcome, ChainRouteOutcome::ParseError { len: 3 });
    assert_eq!(bad.kind, None);
    assert_eq!(bad.state_before, state::STATE_3);
    assert_eq!(bad.state_after, state::STATE_3);
    assert!(!drive.gate_open);
    assert_eq!(drive.cause.game_ticks, 0);
    assert_eq!(chain.ticks().clock.game_ms_1c70, 0);

    chain.push_command_record(ChainRecord::new(0x1c, kind_bytes(2), 0, false));
    let drive = chain.frame(&mut host, 25).unwrap();
    let wrong_kind = chain.chain_routes()[3];
    assert_eq!(
        wrong_kind.outcome,
        ChainRouteOutcome::Playing { accepted: true }
    );
    assert_eq!(wrong_kind.kind, Some(2));
    assert_eq!(wrong_kind.state_before, state::STATE_3);
    assert_eq!(wrong_kind.state_after, state::STATE_3);
    assert!(!drive.gate_open);
    assert_eq!(drive.cause.game_ticks, 0);
    assert_eq!(chain.ticks().clock.game_ms_1c70, 0);

    // 帧 2：0x1c GameReady → 开跑站 → PLAYING（走时门开）。
    chain.push_command_record(ChainRecord::new(0x1c, kind_bytes(1), 0, false));
    chain.frame(&mut host, 50).unwrap();
    let routes = chain.chain_routes();
    let last = routes.last().unwrap();
    assert_eq!(last.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert_eq!(last.state_before, state::STATE_3);
    assert_eq!(last.state_after, state::PLAYING);
    assert_eq!(last.class, Some("CNetEventGameReady"));
    assert!(chain.world().clock_gate_open());
    assert_eq!(chain.world().session_gate_state(), state::PLAYING);
    assert!(
        chain.world_start_requests() == 0,
        "GameReady 不请求世界启动"
    );

    // 帧 3：门开首帧——prev_ts 只在走时门内更新，故 delta=75（0→75）：
    // 3 turn×RATE_TABLE[0]=3 子步（每 turn 信用补足 25）。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let drive = chain.frame(&mut host, 75).unwrap();
    assert!(drive.gate_open);
    assert_eq!(drive.cause.game_ticks, 9);
    assert_eq!(host.game_ticks_seen, 9, "GameTick 泵通知（E-0219 链钩）");
    assert!(chain.ticks().clock.game_ms_1c70 > 0);
    assert_eq!(chain.chain_routes().len(), 5, "后续帧不重复消费已摘记录");

    chain.push_command_record(ChainRecord::new(0x1c, kind_bytes(1), 0, false));
    chain.frame(&mut host, 100).unwrap();
    assert_eq!(chain.chain_routes().len(), 6, "新入队的重复记录仍走消费站");
    let duplicate = chain.chain_routes().last().unwrap();
    assert_eq!(duplicate.frame, 0x1c);
    assert_eq!(duplicate.state_before, state::PLAYING);
    assert_eq!(duplicate.state_after, state::PLAYING);
    assert_eq!(chain.world_start_requests(), 0);
    // Pending 缺口恒假：真实对局不可玩声明不因 Live/帧推进翻真。
    assert!(!chain.playability().playable());
}

/// 帧内 0x15（GameJoin !full）同走 join 站；0x10/0x15 两形只差 full 旗标。
#[test]
fn game_join_frame_routes_full_false() {
    let mut chain = mk_chain("join15");
    let mut host = FullHost::default();
    chain.set_chain_join(chain_join());
    chain.push_command_record(ChainRecord::new(0x15, kind_bytes(1), 0, false));
    chain.frame(&mut host, 0).unwrap();
    let r = chain.chain_routes()[0];
    assert_eq!(
        r.outcome,
        ChainRouteOutcome::Join {
            full: false,
            accepted: true
        }
    );
    assert_eq!(r.state_after, state::JOINED);
}

// ===== 面四：结构化拒（参数接缝/未 latch/tag 死/世界启动失败） =====

/// join 参数接缝缺席：站体不调、状态零变更、latch 照落（段 B 独立于站体）。
#[test]
fn missing_join_params_refuses_without_state_change() {
    let mut chain = mk_chain("nojoin");
    let mut host = FullHost::default();
    chain.push_command_record(
        ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED),
    );
    chain.frame(&mut host, 0).unwrap();
    let r = chain.chain_routes()[0];
    assert_eq!(r.outcome, ChainRouteOutcome::JoinParamsMissing);
    assert_eq!(r.state_before, state::NONE);
    assert_eq!(r.state_after, state::NONE);
    assert_eq!(chain.in_game_0610(), 1);
}

/// 未 latch（无 0x10 解析标志）：世界照常启动（引擎世界启动不要求 +0x610），
/// Live 门结构化拒 NotInGameMode{0}——世界已初始化事实独立透出。
#[test]
fn no_latch_world_starts_but_live_refused() {
    let mut chain = mk_chain("nolatch");
    let mut host = FullHost::default();
    chain.set_chain_join(chain_join());
    chain.push_command_record(ChainRecord::new(0x1b, kind_bytes(1), 0, false));
    chain.frame(&mut host, 0).unwrap();
    assert_eq!(chain.in_game_0610(), 0);
    assert_eq!(chain.world_start_requests(), 1);
    match chain
        .service_world_start_request(&mut host, true, 0, 0)
        .unwrap()
    {
        Err(ChainStartError::Live(ChainLiveError::NotInGameMode { value })) => {
            assert_eq!(value, 0);
        }
        other => panic!("应 NotInGameMode 拒，得 {other:?}"),
    }
    assert!(chain.world().world_started(), "世界启动与 Live 正交");
    assert_eq!(chain.session().phase(), Phase::WaitWorld);
}

/// tag 已观测且为拆除态（NONE/POOL）：Live 门拒，世界仍已初始化。
#[test]
fn dead_state_tag_refuses_live() {
    for tag in [STATE_TAG_NONE, STATE_TAG_POOL] {
        let mut chain = mk_chain("tagdead");
        let mut host = FullHost::default();
        chain.set_chain_join(chain_join());
        chain.set_state_tag_reading(Some(tag));
        chain.push_command_record(
            ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED),
        );
        chain.frame(&mut host, 0).unwrap();
        chain.push_command_record(ChainRecord::new(0x1b, kind_bytes(1), 0, false));
        chain.frame(&mut host, 25).unwrap();
        match chain
            .service_world_start_request(&mut host, true, 0, 0)
            .unwrap()
        {
            Err(ChainStartError::Live(ChainLiveError::StateTagNotAlive { tag: got })) => {
                assert_eq!(got, tag);
            }
            other => panic!("应 StateTagNotAlive 拒，得 {other:?}"),
        }
        assert!(chain.world().world_started());
        assert_eq!(chain.session().phase(), Phase::WaitWorld);
    }
}

/// 世界启动失败（六短路点之一）：Entry 错误透传，Live 不尝试（世界未初始化）。
#[test]
fn world_start_failure_surfaces_entry_error() {
    let mut chain = mk_chain("wf");
    let mut host = FullHost {
        deny_world_init: true,
        ..Default::default()
    };
    chain.set_chain_join(chain_join());
    chain.push_command_record(
        ChainRecord::new(0x10, kind_bytes(1), 0, false).with_event_flags(EVENT_FLAG_PARSED),
    );
    chain.frame(&mut host, 0).unwrap();
    chain.push_command_record(ChainRecord::new(0x1b, kind_bytes(1), 0, false));
    chain.frame(&mut host, 25).unwrap();
    match chain
        .service_world_start_request(&mut host, true, 0, 0)
        .unwrap()
    {
        Err(ChainStartError::Entry(_)) => {}
        other => panic!("应 Entry 失败透传，得 {other:?}"),
    }
    assert!(!chain.world().world_started());
    assert_eq!(chain.session().phase(), Phase::WaitWorld);
    assert_eq!(chain.session().live_entry().map(|e| e.source), None);
}

// ===== 面五：正式 bin 记录流冒烟（--net-stream --chain-join 双跑同输出） =====

/// 正式 headless 入口：Booty Bay 真档 + 三行记录流（0x10/0x1b/0x1c）+ 帧末
/// 服务世界启动 → Live → GameTick；同输入双跑 stdout 逐字节相等。
#[test]
fn bin_net_stream_reaches_live_deterministically() {
    let map = booty_path("netstream");
    let stream = std::env::temp_dir().join("chain_live_e0231_stream.txt");
    std::fs::write(
        &stream,
        "# frame pump slot [flags] data —— 三站记录流（Booty Bay 真档）\n\
         frame=10 pump=0 slot=0 flags=100 data=01000000\n\
         frame=1b pump=0 slot=0 data=01000000\n\
         frame=1c pump=0 slot=0 data=01000000\n",
    )
    .expect("记录流写盘");
    let exe = env!("CARGO_BIN_EXE_war3_game");
    let run = || {
        let out = std::process::Command::new(exe)
            .arg("--map")
            .arg(&map)
            .arg("--frames")
            .arg("6")
            .arg("--net-stream")
            .arg(&stream)
            .arg("--chain-join")
            .output()
            .expect("bin 启动");
        assert!(out.status.success(), "bin 应 exit 0：{:?}", out.status);
        String::from_utf8(out.stdout).expect("stdout UTF-8")
    };
    let first = run();
    let second = run();
    let _ = std::fs::remove_file(&map);
    let _ = std::fs::remove_file(&stream);
    assert_eq!(first, second, "双跑 stdout 逐字节相等（无墙钟确定性）");
    assert!(
        first.starts_with("map=Booty Bay "),
        "装载成功行：{}",
        first.lines().next().unwrap_or("")
    );
    assert!(
        first.contains("chain-join: descriptor=zero-seam net_a=1 net_b=7"),
        "join 参数接缝披露（非引擎真值）"
    );
    assert!(
        first.lines().any(|l| l.starts_with("world-start ts=25")),
        "0x1b 帧末消费世界启动：{first}"
    );
    assert!(
        first
            .lines()
            .any(|l| l.starts_with("world-start ts=25") && l.contains("src=记录流开战链")),
        "Live 来源=记录流开战链"
    );
    assert!(
        first.contains("sess=Live"),
        "帧报告会话相位进入 Live（非外部观测注入）"
    );
    assert!(
        first
            .lines()
            .any(|l| l.contains("chain: records=3 routes=3 latch=1") && l.contains("记录流开战链")),
        "链汇总：{first}"
    );
    assert!(
        first.lines().any(|l| l.contains("playable=false")),
        "Pending 缺口在册恒假"
    );
}
