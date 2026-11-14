//! E-0231 世界运行时结构向量（三模型装配验收：WaitWorld→WorldInitialized→
//! Playing/Paused 相位链 × world_start 失败面 × env↔slot0 记录别名同步 ×
//! 走时门=SetGameState 写方 × 分母零显式拒绝）。
//!
//! 消费证据：docs/evidence/e0231.md 事实A/D/F+raw e0231i/j/k（别名关系=
//! 九站 `base=*(*(FUN_6f04efb0()+0x10)+8)` 与时钟泵 env 同链、走时门 [env+0x278]
//! =slot0 记录 +0x278；速度分子/分母与暂停旗标 0x22bc 写方未证——测试显式置位
//! 为 fixture，不冒充引擎初值）。相位=派生投影（世界初始化与开跑站先后序静态
//! 未闭，见 world_runtime 档头）。

use std::num::NonZeroUsize;

use war3::netsession::{state, SessionHost, DESCRIPTOR_DWORDS};
use war3::session_runtime::SlotAccessError;
use war3::world_runtime::{AdvanceBlocked, RuntimeHost, WorldPhase, WorldRuntime};
use war3::worldclock::{ClockEvent, ClockHost, WorldClock, STATE_PAUSED, STATE_PAUSING};
use war3::worldstart::{WorldStartFailure, WorldStartHost};

/// 合并 host：worldstart 门开关 + 时钟事件记录 + 会话站记录。
#[derive(Default)]
struct RecHost {
    // worldstart 门
    world_init: bool,
    gate_flag: bool,
    session_switch: bool,
    gate_0x104: bool,
    mapset_ready: bool,
    jass_ok: bool,
    rate_param: u32,
    teardowns: usize,
    // 时钟
    events: Vec<ClockEvent>,
    top_up_grant: bool,
    // 会话
    can_pause: bool,
    rejects: Vec<(i32, i32)>,
    save_events: Vec<(i32, u32, i32)>,
}

impl RecHost {
    /// 全门放行（编排成功形态）。
    fn full() -> Self {
        RecHost {
            world_init: true,
            gate_flag: true,
            session_switch: true,
            gate_0x104: true,
            mapset_ready: true,
            jass_ok: true,
            rate_param: 2,
            can_pause: true,
            ..RecHost::default()
        }
    }
}

impl WorldStartHost for RecHost {
    fn teardown_existing(&mut self, _game: &mut war3::worldstart::GameObject) {
        self.teardowns += 1;
    }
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
        true // 会话+0x34|=8 支（成功写面断言用）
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

impl ClockHost for RecHost {
    fn top_up_command_buffer(&mut self, clock: &mut WorldClock) -> bool {
        if self.top_up_grant {
            clock.cmd_buffer_0284 += 50;
            true
        } else {
            false
        }
    }
    fn dispatch(&mut self, _clock: &WorldClock, event: ClockEvent) {
        self.events.push(event);
    }
}

impl SessionHost for RecHost {
    fn can_pause(&mut self, _who: u8) -> bool {
        self.can_pause
    }
    fn net_slot(&mut self, a: u8, _b: u32) -> u8 {
        a
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.rejects.push((from, to));
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.save_events.push((slot, param, resumed));
    }
}

/// RuntimeHost 合并标记编译面（实现三 trait 即满足）。
#[test]
fn runtime_host_marker_compiles() {
    fn assert_runtime_host<H: RuntimeHost>(_: &H) {}
    assert_runtime_host(&RecHost::full());
}

fn nz(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

fn game_ticks(events: &[ClockEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, ClockEvent::GameTick { .. }))
        .count()
}

/// 运行时基线：2 槽（slot0=env 同体记录）、本机槽 1（跳过自适应支；PAUSED
/// 回充臂开）。
fn mk_rt() -> WorldRuntime {
    WorldRuntime::new(nz(2), 1)
}

/// fixture：速度 1/1（分子分母写方未证=显式给值）+ slot0 缓冲。
fn prime_clock(rt: &mut WorldRuntime, buffer: i32) {
    rt.clock.speed_num_22b4 = 1;
    rt.clock.speed_den_22b8 = 1;
    rt.session.records[0].cmd_buffer_0284 = buffer;
}

/// F3 转移站链 NONE→JOINED→STATE_3→PLAYING（开跑站走时门打开的唯一合法链）。
fn open_gate(rt: &mut WorldRuntime, h: &mut RecHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    rt.session.join(h, 0, 1, true, &desc, 1, 7).unwrap();
    rt.session.on_event_state3(h, 0, 1).unwrap();
    rt.session.on_event_playing(h, 0, 1).unwrap();
    assert_eq!(rt.session_gate_state(), state::PLAYING);
    assert!(rt.clock_gate_open());
}

/// R1 相位链：WaitWorld（门关早退）→ world_start 成功=WorldInitialized+成功写面
/// → 状态机链开走时门=Playing → 暂停=PAUSING（仍 Playing 投影）→ turn 边界
/// PAUSED → 恢复回 Playing。
#[test]
fn r1_phase_chain() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    // WaitWorld：走时门关 → 早退（时间戳不更新，零事件）。
    assert_eq!(rt.phase(), WorldPhase::WaitWorld);
    assert!(!rt.world_started());
    assert!(rt.advance(&mut h, 100).unwrap());
    assert!(h.events.is_empty());
    assert_eq!(rt.clock.prev_ts_224c, 0, "早退先于时间戳更新");

    // world_start 成功：WorldInitialized + 第 12 段速率档施加 + 尾体成功写面。
    rt.world_start(&mut h, true, 0xaa, 0xbb).unwrap();
    assert_eq!(rt.phase(), WorldPhase::WorldInitialized);
    assert!(rt.world_started());
    assert_eq!(rt.clock.rate_idx_22a8, 2, "FUN_6f30f6e0 clamp(min(2,2))");
    assert_eq!(rt.clock.rate_scale_22ac, 1.0);
    let g = &rt.game;
    assert_eq!(g.running_03e0, 1);
    assert_eq!(g.started_0324, 1);
    assert_eq!(g.flag_03dc, 1);
    assert_eq!(g.flag_03e4, 0);
    assert_eq!(g.timer_03e8, 0, "尾体 3 计时域清零");
    assert_ne!(g.session.flags_0038 & 0x80000, 0, "旗标位 0x80000 写入");
    assert_ne!(g.session.flags_0034 & 8, 0, "probe_0210a0 支 |=8");
    assert_eq!(h.teardowns, 0, "首次启动无拆除");

    // 门未开：GAME_STATE=NONE <4，advance 仍零事件。
    assert!(!rt.clock_gate_open());
    rt.advance(&mut h, 150).unwrap();
    assert!(h.events.is_empty());

    // 状态机链开走时门。
    open_gate(&mut rt, &mut h);
    assert_eq!(rt.phase(), WorldPhase::Playing);

    // 走时：Δ100 → 4 turns×5 子步=20 GameTick；别名回写（缓冲消耗落 slot0 记录）。
    prime_clock(&mut rt, 1000);
    rt.advance(&mut h, 100).unwrap();
    assert_eq!(game_ticks(&h.events), 20);
    assert_eq!(rt.clock.game_ms_1c70, 100);
    assert_eq!(
        rt.session.records[0].cmd_buffer_0284, 900,
        "命令缓冲消耗回写 slot0 记录"
    );

    // 暂停：PLAYING→PAUSING（投影仍 Playing，原版 PAUSING 期时钟照走）。
    assert!(rt.session.pause_request(&mut h, 0, 3, true).unwrap());
    assert_eq!(rt.session.records[0].state_0278, STATE_PAUSING);
    assert_eq!(rt.session.records[0].pauser_02dd, 3);
    assert_eq!(rt.phase(), WorldPhase::Playing);
    // turn 边界：首 turn 派发后置 PAUSED；后续 turn 本机槽 1 回充净零，
    // 环靠缓冲枯竭退出（900-25×36=0）。
    rt.advance(&mut h, 200).unwrap();
    assert_eq!(game_ticks(&h.events), 25, "仅 PAUSING 首 turn 派发 5 子步");
    assert_eq!(rt.session.records[0].state_0278, STATE_PAUSED);
    assert_eq!(rt.phase(), WorldPhase::Paused);
    assert_eq!(rt.session.records[0].cmd_buffer_0284, 0);

    // PAUSED：预算续积但缓冲枯竭 → 无 GameTick。
    rt.advance(&mut h, 300).unwrap();
    assert_eq!(game_ticks(&h.events), 25);
    assert_eq!(rt.phase(), WorldPhase::Paused);

    // 恢复：unpause → PLAYING（4←6 合法）→ 再走时。
    assert!(rt.session.unpause(&mut h, 0).unwrap());
    assert_eq!(rt.session.records[0].pauser_02dd, 0xff);
    assert_eq!(rt.phase(), WorldPhase::Playing);
    prime_clock(&mut rt, 5000);
    rt.advance(&mut h, 400).unwrap(); // Δ100 → 预算 175+100=275 → 11 turns×5 子步
    assert_eq!(game_ticks(&h.events), 25 + 55);
    assert_eq!(rt.clock.game_ms_1c70, 400);
}

/// R2 world_start 失败面：六短路点逐一（结构化 Err；已执行段状态写保留）。
#[test]
fn r2_world_start_failure_faces() {
    let cases: [(&str, fn(&mut RecHost), WorldStartFailure); 6] = [
        (
            "world_init",
            |h| h.world_init = false,
            WorldStartFailure::WorldInit,
        ),
        (
            "gate_flag",
            |h| h.gate_flag = false,
            WorldStartFailure::SessionGate,
        ),
        (
            "session_switch",
            |h| h.session_switch = false,
            WorldStartFailure::SessionSwitch,
        ),
        (
            "gate_0x104",
            |h| h.gate_0x104 = false,
            WorldStartFailure::Gate0x104,
        ),
        (
            "mapset_ready",
            |h| h.mapset_ready = false,
            WorldStartFailure::MapsetNotReady,
        ),
        (
            "jass_ok",
            |h| h.jass_ok = false,
            WorldStartFailure::JassSession,
        ),
    ];
    for (name, break_gate, want) in cases {
        let mut rt = mk_rt();
        let mut h = RecHost::full();
        break_gate(&mut h);
        assert_eq!(
            rt.world_start(&mut h, true, 0, 0),
            Err(want),
            "失败面 {name}"
        );
        assert_eq!(rt.phase(), WorldPhase::WaitWorld);
        assert!(!rt.world_started());
        assert_eq!(rt.game.running_03e0, 1, "{name}：段 2 运行旗先于各门写入");
    }
    // gate_0x104 失败时旗标位已先写（第 9 段先于第 10 段门）。
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    h.gate_0x104 = false;
    rt.world_start(&mut h, true, 0, 0).unwrap_err();
    assert_ne!(rt.game.session.flags_0038 & 0x80000, 0);
}

/// R3 别名同步：env 副本以会话记录为准（走时门/缓冲都从 slot0 记录取值）；
/// PAUSING→PAUSED 泵内直写回落记录。
#[test]
fn r3_alias_sync_session_authoritative() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    rt.world_start(&mut h, true, 0, 0).unwrap();
    open_gate(&mut rt, &mut h);
    prime_clock(&mut rt, 60);
    // 陈旧时钟副本（门/缓冲）不得影响：advance 入口被记录覆写。
    rt.clock.state_0278 = 0;
    rt.clock.cmd_buffer_0284 = 999_999;
    rt.advance(&mut h, 100).unwrap();
    assert_eq!(game_ticks(&h.events), 10, "4 turns 中前 2 有缓冲（60ms）");
    assert_eq!(rt.session.records[0].cmd_buffer_0284, 10, "枯竭断环保留 10");
    // PAUSING→PAUSED 泵内 SetGameState(6) 直写回记录。
    assert!(rt.session.pause_request(&mut h, 0, 1, false).unwrap());
    rt.clock.budget_2250 = 25; // 非 alias 域，直接 fixture
    rt.session.records[0].cmd_buffer_0284 = 25;
    rt.advance(&mut h, 100).unwrap(); // Δ0（prev=100）
    assert_eq!(rt.session.records[0].state_0278, STATE_PAUSED);
    assert_eq!(rt.session.records[0].pauser_02dd, 1);
}

/// R4 分母零拒绝（模型层前置，非原版返回值）：门开+未暂停+den==0 → Err 零变更；
/// 暂停旗标挡住除法 → Ok；门关 → Ok（早退）。
#[test]
fn r4_advance_den_zero() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    rt.world_start(&mut h, true, 0, 0).unwrap();
    open_gate(&mut rt, &mut h);
    assert_eq!(
        rt.advance(&mut h, 100),
        Err(AdvanceBlocked::SpeedDenominatorZero)
    );
    assert_eq!(rt.clock.prev_ts_224c, 0, "拒绝零变更");
    assert!(h.events.is_empty());
    // paused_22bc=1：除法被累加门挡下 → 可推进（仅 AsyncIdle）。
    rt.clock.paused_22bc = 1;
    assert!(rt.advance(&mut h, 100).unwrap());
    assert!(h
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::AsyncIdleTick { .. })));
    assert_eq!(rt.clock.paused_22bc, 1, "运行时不写 0x22bc（写方未证）");
    // 门关：den==0 也 Ok（早退先于除法）。
    let mut rt2 = mk_rt();
    let mut h2 = RecHost::full();
    rt2.world_start(&mut h2, true, 0, 0).unwrap();
    assert!(rt2.advance(&mut h2, 100).unwrap());
}

/// R5 暂停旗标 [env+0x22bc] 阻断累加（独立于状态机层；运行时不写它）。
#[test]
fn r5_paused_22bc_blocks_accumulation() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    rt.world_start(&mut h, true, 0, 0).unwrap();
    open_gate(&mut rt, &mut h);
    prime_clock(&mut rt, 0);
    rt.clock.paused_22bc = 1;
    rt.advance(&mut h, 100).unwrap();
    assert_eq!(rt.clock.budget_2250, 0);
    assert_eq!(game_ticks(&h.events), 0);
}

/// R6 存档暂停/完成循环：预算 8000 挡恢复；完成后恢复 PLAYING+派发
/// CNetEventSaveComplete（键 0x40090096 经 host）。
#[test]
fn r6_save_pause_cycle() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    rt.world_start(&mut h, true, 0, 0).unwrap();
    open_gate(&mut rt, &mut h);
    assert_eq!(rt.session.save_pause(&mut h, 0, 2).unwrap(), 0, "原未暂停");
    let rec = &rt.session.records[0];
    assert_eq!(rec.state_0278, STATE_PAUSING);
    assert_eq!(rec.save_budget_02e0, 8000);
    assert_eq!(rec.resume_after_save_02e4, 1);
    assert!(!rt.session.unpause(&mut h, 0).unwrap(), "存档预算挡恢复");
    rt.session.save_complete(&mut h, 0, 0x42).unwrap();
    let rec = &rt.session.records[0];
    assert_eq!(rec.state_0278, state::PLAYING, "恢复旗→置 PLAYING");
    assert_eq!(rec.pauser_02dd, 0xff);
    assert_eq!(rec.save_budget_02e0, 0);
    assert_eq!(rec.resume_after_save_02e4, 0);
    assert_eq!(h.save_events, vec![(0, 0x42, 1)]);
    assert_eq!(war3::netsession::va::KEY_SAVE_COMPLETE, 0x40090096);
}

/// R7 转移合法性与槽位选址：开跑站只对 {3,5,6} 合法（NONE/JOINED/FAKED 拒绝记
/// 日志）；表外槽=SlotAccessError。
#[test]
fn r7_start_station_legality_and_slot_bounds() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    rt.world_start(&mut h, true, 0, 0).unwrap();
    // NONE 直接开跑：SetGameState(4) 拒绝（站体恒返 true）。
    assert!(rt.session.on_event_playing(&mut h, 0, 1).unwrap());
    assert_eq!(rt.session_gate_state(), state::NONE);
    assert_eq!(h.rejects, vec![(state::NONE, state::PLAYING)]);
    // FAKED 支同样拒。
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(rt.session.fake(&mut h, 0, &desc, 0).unwrap());
    assert_eq!(rt.session_gate_state(), state::FAKED);
    h.rejects.clear();
    assert!(rt.session.on_event_playing(&mut h, 0, 1).unwrap());
    assert_eq!(rt.session_gate_state(), state::FAKED);
    assert_eq!(h.rejects, vec![(state::FAKED, state::PLAYING)]);
    // 合法链 JOINED→STATE_3→PLAYING。
    rt.session.reset(&mut h, 0).unwrap();
    open_gate(&mut rt, &mut h);
    assert_eq!(
        h.rejects,
        vec![(state::FAKED, state::PLAYING)],
        "合法链零新拒绝"
    );
    // 槽位选址。
    assert_eq!(
        rt.session.on_event_playing(&mut h, 5, 1),
        Err(SlotAccessError { slot: 5, slots: 2 })
    );
    assert_eq!(
        rt.session.record(1).map(|r| r.state_0278),
        Ok(state::NONE),
        "slot1 记录独立（stride 0x304）"
    );
    // 本机槽=1：终局冲刷门输入=local_state 取 slot1 记录（asm 0x6f30ff3a），
    // 与走时门（slot0=PLAYING）分立——本测试 slot1 未走链故 NONE。
    assert_eq!(rt.session.local_state(), Some(state::NONE));
    let mut rt2 = mk_rt();
    rt2.session.local_slot_0610 = 9; // 表外
    assert_eq!(rt2.session.local_state(), None);
}

/// R8 复位→WorldInitialized：复位≠世界拆除（对象仍在场）；走时门随 NONE 关闭。
#[test]
fn r8_reset_back_to_initialized() {
    let mut rt = mk_rt();
    let mut h = RecHost::full();
    rt.world_start(&mut h, true, 0, 0).unwrap();
    open_gate(&mut rt, &mut h);
    prime_clock(&mut rt, 100);
    rt.session.reset(&mut h, 0).unwrap();
    let rec = &rt.session.records[0];
    assert_eq!(rec.state_0278, state::NONE);
    assert_eq!(rec.prev_state_027c, state::PLAYING, "复位存原状态");
    assert_eq!(rec.pauser_02dd, 0xff);
    assert_eq!(rt.phase(), WorldPhase::WorldInitialized, "复位≠拆除");
    assert!(rt.world_started());
    rt.advance(&mut h, 200).unwrap();
    assert_eq!(game_ticks(&h.events), 0, "门关零派发");
}
