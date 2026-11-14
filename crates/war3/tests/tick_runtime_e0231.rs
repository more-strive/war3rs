//! E-0231 世界 tick 消费链场景向量（刀4：tick 输入→状态变化可审计链）。
//!
//! 消费证据：docs/evidence/e0231.md 事实C/D/F+增补段（时钟泵/状态机/turn
//! 边界）；E-0213 面二/三（暂停旗标层/基址链）；E-0210 事实②④（命令泵
//! 链/缓冲门）；E-0229 §⑥⑦（通道键族与开战链语境）。模块经 `#[path]`
//! 双编译（lib.rs 归属约束未接线；worldclock/netsession/world_events 同挂）。

// 双编译域吞锚面未消费项的 dead_code（ClockEvent::key/vtable/kind_tag、
// RECORD_STRIDE/state_name/fake=刀3 档面项，本套件不消费；源文件归属
// 他窗在途，勿跨窗改）。
#[allow(dead_code)]
#[path = "../src/netsession.rs"]
mod netsession;
#[path = "../src/tick_runtime.rs"]
mod tick_runtime;
#[path = "../src/world_events.rs"]
mod world_events;
#[allow(dead_code)]
#[path = "../src/worldclock.rs"]
mod worldclock;

use netsession::state;
use tick_runtime::{HudRefreshCause, JournalOp, TickRuntime, WorldTickHost, JASS_SESSION_HOOK};
use world_events::{consumers_for, host_contracts, ConsumerStatus};
use worldclock::{ClockEvent, PAYLOAD_SCALE, RATE_TABLE, SUB_COUNTER_MOD, SUB_MS, TURN_MS};

/// 记录型宿主：命令缓冲信用按序发放（耗尽=None=记录链枯竭）；钩面计数
/// 为宿主生命周期累计（跨 drive 不清）。
#[derive(Default)]
struct DriveHost {
    credits: Vec<i32>,
    granted: usize,
    pump_frames: Vec<ClockEvent>,
    hud: Vec<HudRefreshCause>,
    saves: Vec<(i32, u32, i32)>,
    rejects: Vec<(i32, i32)>,
    counter_bumps: Vec<u8>,
    can_pause: bool,
}

impl WorldTickHost for DriveHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        let c = self.credits.get(self.granted).copied();
        if c.is_some() {
            self.granted += 1;
        }
        c
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        self.can_pause
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.counter_bumps.push(who);
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.saves.push((slot, param, resumed));
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.rejects.push((from, to));
    }
    fn command_pump(&mut self, event: ClockEvent) {
        self.pump_frames.push(event);
    }
    fn hud_refresh(&mut self, cause: HudRefreshCause) {
        self.hud.push(cause);
    }
}

/// 到位 PLAYING 的运行时：合法转移序 NONE→JOINED→3→PLAYING（站全走，
/// journal 留站记录），速度分子/分母=宿主初始化（写方未证=模块头注记），
/// 本机槽=1。
fn make_playing() -> TickRuntime {
    let mut rt = TickRuntime::new();
    let mut setup = DriveHost::default();
    rt.join(
        &mut setup,
        1,
        true,
        &[0u32; netsession::DESCRIPTOR_DWORDS],
        1,
        0,
    );
    rt.on_event_state3(&mut setup, 1);
    rt.on_event_playing(&mut setup, 1);
    rt.clock.speed_num_22b4 = 1;
    rt.clock.speed_den_22b8 = 1;
    rt.clock.local_slot_0610 = 1; // E-0231 未决⑧：本机槽=显式输入
    rt
}

fn gt(payload: f32) -> ClockEvent {
    ClockEvent::GameTick { payload }
}

fn secs(ms: i32) -> f32 {
    ((ms.unsigned_abs() as f64) as f32) * PAYLOAD_SCALE
}

fn ops(rt: &TickRuntime) -> Vec<JournalOp> {
    rt.journal().iter().map(|e| e.op).collect()
}

fn dispatched_count(rt: &TickRuntime) -> usize {
    ops(rt)
        .iter()
        .filter(|o| matches!(o, JournalOp::EventDispatched { .. }))
        .count()
}

/// 开跑门序：NONE 拒绝直开跑（非法转移）→ 合法序开门；门关帧 HUD 照发。
#[test]
fn gate_opens_through_station_sequence() {
    let mut rt = TickRuntime::new();
    let mut host = DriveHost::default();

    // NONE→PLAYING 非法：开跑站空过（journal before==after），走时门不开。
    assert!(rt.on_event_playing(&mut host, 1));
    assert_eq!(rt.record.state_0278, state::NONE);
    assert_eq!(host.rejects, vec![(state::NONE, state::PLAYING)]);
    let rep = rt.drive(&mut host, 10);
    assert!(!rep.gate_open);
    assert_eq!(
        ops(&rt)[1..4],
        [
            JournalOp::DriveIn {
                ts: 10,
                state: 0,
                budget: 0,
                buffer: 0,
            },
            JournalOp::GateClosed { state: 0 },
            JournalOp::HudRefresh {
                cause: HudRefreshCause::default(),
            },
        ]
    );
    // 门关帧 HUD 契照样发（每 drive 一发，非走时门函数）。
    assert_eq!(host.hud, vec![HudRefreshCause::default()]);

    // 合法序开门。
    rt.join(
        &mut host,
        1,
        true,
        &[0u32; netsession::DESCRIPTOR_DWORDS],
        1,
        0,
    );
    rt.on_event_state3(&mut host, 1);
    rt.on_event_playing(&mut host, 1);
    assert_eq!(rt.record.state_0278, state::PLAYING);
    rt.clock.speed_num_22b4 = 1;
    rt.clock.speed_den_22b8 = 1;
    rt.clock.local_slot_0610 = 1;
    let rep = rt.drive(&mut host, 10);
    assert!(rep.gate_open);
    assert!(rt.states_agree());
}

/// 首 turn 全链：25ms turn/5ms 子步×3（速率表 idx 0）、缓冲 25/25、
/// journal 逐边可审计；状态不变（PLAYING 态无 turn 尾写）。
#[test]
fn first_turn_chain_substeps_and_journal() {
    let mut rt = make_playing();
    let mut host = DriveHost {
        credits: vec![25],
        ..Default::default()
    };

    let rep = rt.drive(&mut host, 25);
    assert!(rep.gate_open);
    assert_eq!(
        rep.cause,
        HudRefreshCause {
            game_ticks: 3,
            idle_tick: true,
            async_idle: true,
        }
    );
    assert_eq!(rep.top_up_grants, 1);

    // 25ms 恰一 turn；速率 idx 0 → RATE_TABLE[0]=3 子步 × 5ms。
    assert_eq!(RATE_TABLE[0], 3);
    assert_eq!(TURN_MS, 25);
    assert_eq!(SUB_MS, 5);
    assert_eq!(rt.clock.game_ms_1c70, 15);
    assert_eq!(rt.clock.sub_counter_22c0, 15);
    // 缓冲 25 补 25 耗 25 → 0；预算 25 累加 25 耗 25 → 0。
    assert_eq!(rt.record.cmd_buffer_0284, 0);
    assert_eq!(rt.clock.budget_2250, 0);
    assert!(rt.states_agree());

    // 事件面：三 GameTick 各入泵链一次，Idle(15ms)+AsyncIdle(25ms) 恰两发。
    assert_eq!(host.pump_frames.len(), 3);
    assert_eq!(dispatched_count(&rt), 5);

    assert_eq!(
        ops(&rt)[4..],
        vec![
            JournalOp::BufferTopUp {
                credit: 25,
                buffer_after: 25,
            },
            JournalOp::EventDispatched { event: gt(0.0) },
            JournalOp::CommandPumpFrame { event: gt(0.0) },
            JournalOp::EventDispatched { event: gt(0.0) },
            JournalOp::CommandPumpFrame { event: gt(0.0) },
            JournalOp::EventDispatched { event: gt(0.0) },
            JournalOp::CommandPumpFrame { event: gt(0.0) },
            JournalOp::EventDispatched {
                event: ClockEvent::IdleTick { seconds: secs(15) },
            },
            JournalOp::EventDispatched {
                event: ClockEvent::AsyncIdleTick { seconds: secs(25) },
            },
            JournalOp::HudRefresh {
                cause: HudRefreshCause {
                    game_ticks: 3,
                    idle_tick: true,
                    async_idle: true,
                },
            },
        ]
    );
    // seq 单调。
    let seqs: Vec<u32> = rt.journal().iter().map(|e| e.seq).collect();
    assert_eq!(seqs, (1..=14u32).collect::<Vec<u32>>());
}

/// **核心**：tick 输入→会话状态变化——暂停站置 PAUSING 后，下一 turn
/// 内仍派发（暂停在 turn 边界生效），turn 尾时钟写 PAUSED 经状态机回落
/// 到记录（5→6，journal StateWriteTurnTail）。
#[test]
fn turn_boundary_pausing_to_paused() {
    let mut rt = make_playing();
    let mut host = DriveHost {
        credits: vec![25, 25],
        can_pause: true,
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    rt.clear_journal();
    host.hud.clear();

    // 暂停站：PLAYING→PAUSING，发起者字节+计数。
    assert!(rt.pause_request(&mut host, 2, true));
    assert_eq!(rt.record.state_0278, state::PAUSING);
    assert_eq!(rt.record.pauser_02dd, 2);
    assert_eq!(host.counter_bumps, vec![2]);
    assert_eq!(
        ops(&rt),
        vec![JournalOp::Station {
            va: 0x6f30d880,
            name: "pause",
            before: 4,
            after: 5,
        }]
    );

    // 下一 turn：PAUSING 臂照派 3 子步；turn 尾 5→6 回落记录。
    let rep = rt.drive(&mut host, 50);
    assert_eq!(rep.cause.game_ticks, 3);
    assert_eq!(rt.record.state_0278, state::PAUSED);
    assert_eq!(rt.clock.state_0278, state::PAUSED);
    // turn 尾写不触发起者域（恢复站才清 0xff）。
    assert_eq!(rt.record.pauser_02dd, 2);
    let j = ops(&rt);
    let tail = j.len() - 2;
    assert_eq!(
        (&j[2..tail], &j[tail]),
        (
            &[
                JournalOp::BufferTopUp {
                    credit: 25,
                    buffer_after: 25,
                },
                JournalOp::EventDispatched { event: gt(0.0) },
                JournalOp::CommandPumpFrame { event: gt(0.0) },
                JournalOp::EventDispatched { event: gt(0.0) },
                JournalOp::CommandPumpFrame { event: gt(0.0) },
                JournalOp::EventDispatched { event: gt(0.0) },
                JournalOp::CommandPumpFrame { event: gt(0.0) },
                JournalOp::EventDispatched {
                    event: ClockEvent::IdleTick { seconds: secs(15) },
                },
                JournalOp::EventDispatched {
                    event: ClockEvent::AsyncIdleTick { seconds: secs(25) },
                },
            ][..],
            &JournalOp::StateWriteTurnTail { from: 5, to: 6 }
        )
    );
    assert!(rt.states_agree());

    // 恢复站：6→4，发起者清 0xff。
    assert!(rt.unpause(&mut host));
    assert_eq!(rt.record.state_0278, state::PLAYING);
    assert_eq!(rt.record.pauser_02dd, netsession::PAUSER_NONE);
}

/// PAUSED 态分野（状态 6 两臂）：本机槽==1 净零回充+枯竭退出；槽!=1
/// 纯耗尽——两臂都不派发。
#[test]
fn paused_branches_local_slot() {
    // 槽==1：turn 净零（耗 25 回 25），环靠缓冲枯竭退出。
    let mut rt = make_playing();
    let mut host = DriveHost {
        credits: vec![25, 25],
        can_pause: true,
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    rt.pause_request(&mut host, 1, false);
    rt.drive(&mut host, 50); // → PAUSED
    rt.clear_journal();
    let game_ms_before = rt.clock.game_ms_1c70;

    let rep = rt.drive(&mut host, 75);
    assert_eq!(rep.cause.game_ticks, 0);
    assert!(!rep.cause.idle_tick);
    assert!(rep.cause.async_idle);
    assert_eq!(rt.clock.budget_2250, 25); // 累加 25、耗 25、回充 25=净 25
    assert_eq!(rt.clock.game_ms_1c70, game_ms_before);
    assert!(ops(&rt).contains(&JournalOp::BufferDepleted));
    assert_eq!(rt.record.state_0278, state::PAUSED);

    // 槽!=1（例 2）：只耗不回充，预算排空（泵帧计数=宿主累计，取增量）。
    let mut rt2 = make_playing();
    rt2.clock.local_slot_0610 = 2;
    let mut host2 = DriveHost {
        credits: vec![25; 4],
        can_pause: true,
        ..Default::default()
    };
    rt2.drive(&mut host2, 25);
    rt2.pause_request(&mut host2, 1, false);
    rt2.drive(&mut host2, 50); // → PAUSED
    let pumps_before = host2.pump_frames.len();
    let rep2 = rt2.drive(&mut host2, 100); // delta 50 → 预算 50 → 两 turn 排空
    assert_eq!(rep2.cause.game_ticks, 0);
    assert_eq!(rt2.clock.budget_2250, 0);
    assert_eq!(host2.pump_frames.len(), pumps_before);
    assert_eq!(rep2.top_up_grants, 2);
}

/// 暂停旗标层（+0x22bc，FUN_6f30eb20）：只阻断预算累加——flag 置位帧
/// 零累加零派发；翻转回零后恢复（与状态机并行的另一层，E-0231 勘正③）。
#[test]
fn pause_flag_blocks_accumulation() {
    let mut rt = make_playing();
    let mut host = DriveHost::default();

    rt.flip_pause_flag();
    assert_eq!(rt.pause_flag(), 1);
    let rep = rt.drive(&mut host, 100);
    assert_eq!(rt.clock.budget_2250, 0);
    assert_eq!(rep.cause.game_ticks, 0);
    // 预算<25 → turn 环不入，AsyncIdle 照发（delta≠0）。
    assert!(rep.cause.async_idle);
    assert_eq!(
        ops(&rt)[3..5],
        [
            JournalOp::PauseFlagFlip {
                before: 0,
                after: 1,
            },
            JournalOp::DriveIn {
                ts: 100,
                state: 4,
                budget: 0,
                buffer: 0,
            },
        ]
    );

    rt.flip_pause_flag();
    assert_eq!(rt.pause_flag(), 0);
    let mut host2 = DriveHost {
        credits: vec![25],
        ..Default::default()
    };
    let rep = rt.drive(&mut host2, 125);
    assert_eq!(rt.clock.budget_2250, 0); // 25 累加后当 turn 耗尽
    assert_eq!(rep.cause.game_ticks, 3);
}

/// 存档暂停族：预算 8000 挡恢复站；存档完成按恢复旗回 PLAYING 并派发
/// CNetEventSaveComplete（宿主钩可审计）。
#[test]
fn save_pause_budget_and_complete() {
    let mut rt = make_playing();
    let mut host = DriveHost {
        can_pause: true,
        ..Default::default()
    };

    assert_eq!(rt.save_pause(&mut host, 1), 0); // 原未暂停
    assert_eq!(rt.record.state_0278, state::PAUSING);
    assert_eq!(rt.record.save_budget_02e0, netsession::SAVE_PAUSE_BUDGET_MS);
    assert_eq!(rt.record.save_budget_02e0, 8000);
    assert_eq!(rt.record.resume_after_save_02e4, 1);

    // 预算非零：恢复站挡回，状态不动（journal before==after）。
    assert!(!rt.unpause(&mut host));
    assert_eq!(rt.record.state_0278, state::PAUSING);
    assert!(ops(&rt).contains(&JournalOp::Station {
        va: 0x6f30d910,
        name: "unpause",
        before: 5,
        after: 5
    }));

    // 存档完成：恢复旗置位 → 回 PLAYING+清域+派发事件（0,7,1）。
    rt.save_complete(&mut host, 0, 7);
    assert_eq!(rt.record.state_0278, state::PLAYING);
    assert_eq!(rt.record.pauser_02dd, netsession::PAUSER_NONE);
    assert_eq!(rt.record.save_budget_02e0, 0);
    assert_eq!(host.saves, vec![(0, 7, 1)]);
    assert!(rt.states_agree());
}

/// 命令缓冲枯竭=实际冻结通路：无信用帧预算只累不耗；信用恢复后补跑。
#[test]
fn buffer_depletion_freezes_and_resumes() {
    let mut rt = make_playing();
    let mut host = DriveHost::default();

    let rep = rt.drive(&mut host, 100);
    assert_eq!(rep.cause.game_ticks, 0);
    assert_eq!(rt.clock.budget_2250, 100); // 累加等待
    assert!(ops(&rt).contains(&JournalOp::BufferDepleted));

    // 零 delta 帧：预算在、链仍枯竭 → 依旧冻结。
    let rep = rt.drive(&mut host, 100);
    assert_eq!(rt.clock.budget_2250, 100);
    assert_eq!(rep.cause.game_ticks, 0);
    assert!(!rep.cause.async_idle); // delta 0 → AsyncIdle 不发

    // 信用恢复：5 turn 排空预算 125（余 100+25），15 子步。
    let mut host2 = DriveHost {
        credits: vec![25; 5],
        ..Default::default()
    };
    let rep = rt.drive(&mut host2, 125);
    assert_eq!(rep.cause.game_ticks, 15);
    assert_eq!(rt.clock.budget_2250, 0);
    assert_eq!(rep.top_up_grants, 5);
    assert_eq!(rt.record.cmd_buffer_0284, 0);
}

/// 子计数 250 环：17 turn=51 子步 → game_ms 255、子计数 250→255→5
/// （>250 减 250 的原版推进形）。
#[test]
fn subcounter_ring_250() {
    assert_eq!(SUB_COUNTER_MOD, 250);
    let mut rt = make_playing();
    let mut host = DriveHost {
        credits: vec![25; 17],
        ..Default::default()
    };
    let rep = rt.drive(&mut host, 17 * 25);
    assert_eq!(rep.cause.game_ticks, 51);
    assert_eq!(rt.clock.game_ms_1c70, 255);
    assert_eq!(rt.clock.sub_counter_22c0, 5); // 50 子步到 250，51 步 255−250=5
                                              // Idle 载荷=本趟子步合计 255ms，恰一发。
    assert_eq!(
        ops(&rt)
            .iter()
            .filter(|o| {
                matches!(
                    o,
                    JournalOp::EventDispatched {
                        event: ClockEvent::IdleTick { .. },
                        ..
                    }
                )
            })
            .count(),
        1
    );
}

/// HUD 契约与 JASS 挂点登记：每 drive 一发（含门关帧）；挂点登记可查询
/// 可审计，无执行面（Pending 不承载钩）。
#[test]
fn hud_contract_and_script_hook_registration() {
    let mut rt = make_playing();
    rt.set_script_hook(JASS_SESSION_HOOK);
    assert_eq!(rt.script_hook, Some(JASS_SESSION_HOOK));
    assert_eq!(world_events::va::FN_JASS_SESSION, 0x6f7e3200);
    assert_eq!(
        ops(&rt).last(),
        Some(&JournalOp::ScriptHookRegistered {
            session_va: 0x6f7e3200,
        })
    );

    // 两帧各一发；成因随帧变化。
    let mut host = DriveHost {
        credits: vec![25, 25],
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    rt.drive(&mut host, 50);
    assert_eq!(host.hud.len(), 2);
    assert_eq!(host.hud[0].game_ticks, 3);
    assert_eq!(host.hud[1].game_ticks, 3);

    // 挂点执行面=Pending：登记档钉死；驱 tick 不新增任何 Script 类 journal 边。
    let entry = consumers_for(worldclock::key::GAME_TICK)
        .iter()
        .find(|e| e.name == "jass-tick-execution")
        .unwrap();
    assert_eq!(entry.status, ConsumerStatus::Pending);
    assert_eq!(
        ops(&rt)
            .iter()
            .filter(|o| matches!(o, JournalOp::ScriptHookRegistered { .. }))
            .count(),
        1
    );
}

/// 消费方登记档钉死（Closed/Pending/Unsupported 全集）。
#[test]
fn consumer_registry_pinned() {
    let names_status = |key: u32| -> Vec<(&'static str, ConsumerStatus)> {
        consumers_for(key)
            .iter()
            .map(|e| (e.name, e.status))
            .collect()
    };
    assert_eq!(
        names_status(worldclock::key::GAME_TICK),
        vec![
            ("record-chain-dispatch", ConsumerStatus::Closed),
            ("command-pump-chain", ConsumerStatus::Closed),
            ("session-state-turn-tail", ConsumerStatus::Closed),
            ("world-simulation-body", ConsumerStatus::Pending),
            ("jass-tick-execution", ConsumerStatus::Pending),
            ("unit-movement", ConsumerStatus::Unsupported),
            ("pathing", ConsumerStatus::Unsupported),
            ("combat-damage", ConsumerStatus::Unsupported),
            ("ai", ConsumerStatus::Unsupported),
        ]
    );
    assert_eq!(
        names_status(worldclock::key::IDLE_TICK),
        vec![
            ("record-chain-dispatch", ConsumerStatus::Closed),
            ("idle-observers", ConsumerStatus::Pending),
        ]
    );
    assert_eq!(
        names_status(worldclock::key::ASYNC_IDLE_TICK),
        vec![
            ("record-chain-dispatch", ConsumerStatus::Closed),
            ("idle-observers", ConsumerStatus::Pending),
        ]
    );
    assert_eq!(
        names_status(netsession::va::KEY_SAVE_COMPLETE),
        vec![
            ("record-chain-dispatch", ConsumerStatus::Closed),
            ("save-flow-observer", ConsumerStatus::Pending),
        ]
    );
    assert_eq!(consumers_for(0x4009_0000), &[]);

    let contracts = host_contracts();
    assert_eq!(contracts.len(), 2);
    assert!(contracts.iter().all(|e| e.status == ConsumerStatus::Closed));
    assert!(contracts
        .iter()
        .any(|e| e.name == "hud-refresh-notification"));
    // 每条登记都带证据出处（可追溯下限）。
    for key in [
        worldclock::key::GAME_TICK,
        worldclock::key::IDLE_TICK,
        worldclock::key::ASYNC_IDLE_TICK,
        netsession::va::KEY_SAVE_COMPLETE,
    ] {
        for e in consumers_for(key) {
            assert!(!e.evidence.is_empty(), "{key:#x} {}", e.name);
        }
    }
}

/// 复位站收口：回 NONE 后走时门关、后续 drive 早退。
#[test]
fn reset_closes_gate() {
    let mut rt = make_playing();
    let mut host = DriveHost {
        credits: vec![25],
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    rt.reset(&mut host);
    assert_eq!(rt.record.state_0278, state::NONE);
    assert_eq!(rt.record.prev_state_027c, state::PLAYING);
    let rep = rt.drive(&mut host, 50);
    assert!(!rep.gate_open);
    assert!(ops(&rt).contains(&JournalOp::GateClosed { state: 0 }));
    assert!(rt.states_agree());
}
