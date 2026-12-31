//! E-0231 世界 tick 消费链场景向量（刀4：tick 输入→状态变化可审计链；刀6
//! 扩：三事件下游消费者=事实G 接线）。
//!
//! 消费证据：docs/evidence/e0231.md 事实C/D/F+增补段（时钟泵/状态机/turn
//! 边界）+事实G（三键 handler 注册站/idle 累加器域/定时器管理器域四步/
//! 信用闭环——刀6 执行三态表更新建议）；E-0213 面二/三（暂停旗标层/基址
//! 链）；E-0210 事实②④（命令泵链/缓冲门）；E-0229 §⑥⑦（通道键族与开战
//! 链语境）。模块经 `#[path]` 双编译（沿刀4 形态；lib 面消费=world_entry
//! 侧套件）。

// 双编译域吞锚面未消费项的 dead_code（ClockEvent::key/vtable/kind_tag、
// RECORD_STRIDE/state_name/fake=刀3 档面项，本套件不消费；源文件归属
// 他窗在途，勿跨窗改）。
#[allow(dead_code)]
#[path = "../src/netsession.rs"]
mod netsession;
// 双编译域吞族布局锚常量未消费项的 dead_code（TIMER_FAMILY_STRIDE/
// OFFSETS/ARRAY_SLOT/PTR_SLOT=z 轮文档面锚，本套件仅消费 PAIRS——lib 面
// 消费方=jass_tick_exec 套件）。
#[allow(dead_code)]
#[path = "../src/tick_consumers/mod.rs"]
mod tick_consumers;
// 双编译域吞锚面未消费项的 dead_code（ObserverDispatch/ObserverSaveArm
// journal 变体=world_entry 侧套件消费；WorldTickHost 读数默认法+刀9/10
// note_observer_* 记账法本套件不调用——lib 面零告警，沿 netsession/worldclock
// 同型 allow 先例）。
#[allow(dead_code)]
#[path = "../src/tick_runtime.rs"]
mod tick_runtime;
// 双编译域吞源侧三态档未消费项的 dead_code（trigger_sources=刀16 新面，
// 本套件钉消费侧三态；源侧钉死面=trigger_journal 套件）。
#[allow(dead_code)]
#[path = "../src/world_events.rs"]
mod world_events;
#[allow(dead_code)]
#[path = "../src/worldclock.rs"]
mod worldclock;
// 双编译域吞（TIMER-W2 2026-12-07）：tick_consumers 步进域核消费
// `crate::world_runtime` 路径（softfloat=math::softfloat 迁移转发壳；
// WALKER_TOL_BITS=ε 单源 0x3556bf95）——独立根补两分支桩
// （math/softfloat.rs 零 crate 依赖、motion_values 仅 super::softfloat）；
// lib 面单编译不受影响。
#[allow(dead_code)]
mod math {
    #[path = "../../src/math/softfloat.rs"]
    pub mod softfloat;
}
#[allow(dead_code)]
mod world_runtime {
    #[path = "../../src/world_runtime/motion_values.rs"]
    pub mod motion_values;
    #[path = "../../src/world_runtime/softfloat.rs"]
    pub mod softfloat;
}

use netsession::state;
use tick_runtime::{HudRefreshCause, JournalOp, TickRuntime, WorldTickHost, JASS_SESSION_HOOK};
use war3::script_runtime;
use world_events::{consumers_for, host_contracts, ConsumerStatus};
use worldclock::{ClockEvent, PAYLOAD_SCALE, RATE_TABLE, SUB_COUNTER_MOD, SUB_MS, TURN_MS};

/// 记录型宿主：命令缓冲信用按序发放（耗尽=None=记录链枯竭）；钩面计数
/// 为宿主生命周期累计（跨 drive 不清）。刀6 增：事实G 消费者门读数字段
/// （默认全关=引擎缺席位形）。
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
    // ── 事实G 消费者门读数（显式供给面） ──
    cgameui: bool,
    timer_now: f32,
    timer_paused: bool,
    second_hop: bool,
    gate_258: bool,
    gate_3c: bool,
    gate_38: bool,
    word_028: u16,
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
    fn cgameui_present(&mut self) -> bool {
        self.cgameui
    }
    fn idle_second_hop_armed(&mut self) -> bool {
        self.second_hop
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.gate_258
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.gate_3c
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.timer_now
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.timer_paused
    }
    fn timer_gate_38(&mut self) -> bool {
        self.gate_38
    }
    fn game_word_028(&mut self) -> u16 {
        self.word_028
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

/// 链级直供形 `apply_pause_flag`（刀8）：before/after 由持久源（链侧
/// world.clock）计算——草稿滞后位形下极性仍以直供值为准（自读自翻会得出
/// 相反极性），journal 落档+副本对齐。
#[test]
fn apply_pause_flag_takes_chain_supplied_polarity() {
    let mut rt = make_playing();
    // 草稿滞后模拟：时钟副本置 1（模拟上一帧残留），持久源视角 before=0。
    rt.clock.paused_22bc = 1;
    rt.apply_pause_flag(0, 1);
    assert_eq!(rt.pause_flag(), 1);
    // 自读自翻形在此位形会得 0（1→0）——直供形以持久源极性为准。
    rt.apply_pause_flag(1, 0);
    assert_eq!(rt.pause_flag(), 0);
    let ops = ops(&rt);
    assert_eq!(
        ops[ops.len() - 2..],
        [
            JournalOp::PauseFlagFlip {
                before: 0,
                after: 1
            },
            JournalOp::PauseFlagFlip {
                before: 1,
                after: 0
            },
        ]
    );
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

    // 挂点执行面=Closed（tick_exec 接线泵刀）：登记档钉死；本运行时零车道
    // 侧依赖——无车道宿主不产生 ScriptTick 边（执行域归 world_entry 车道）。
    let entry = consumers_for(worldclock::key::GAME_TICK)
        .iter()
        .find(|e| e.name == "jass-tick-execution")
        .unwrap();
    assert_eq!(entry.status, ConsumerStatus::Closed);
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
            ("jass-tick-execution", ConsumerStatus::Closed),
            // E-0250 消费刀（2026-11-17）：证据面在档+执行模型在册，终边未全闭。
            ("unit-movement", ConsumerStatus::Pending),
            ("pathing", ConsumerStatus::Pending),
            ("combat-damage", ConsumerStatus::Unsupported),
            ("ai", ConsumerStatus::Unsupported),
        ]
    );
    assert_eq!(
        names_status(worldclock::key::IDLE_TICK),
        vec![
            ("record-chain-dispatch", ConsumerStatus::Closed),
            ("idle-observers", ConsumerStatus::Closed), // 刀6：三态表建议执行
        ]
    );
    assert_eq!(
        names_status(worldclock::key::ASYNC_IDLE_TICK),
        vec![
            ("record-chain-dispatch", ConsumerStatus::Closed),
            ("idle-observers", ConsumerStatus::Closed), // 刀6：三态表建议执行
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
    // 刀9：+observer-station-dispatch；刀10：+observer-save-arm——4 条全 Closed。
    assert_eq!(contracts.len(), 4);
    assert!(contracts.iter().all(|e| e.status == ConsumerStatus::Closed));
    assert!(contracts
        .iter()
        .any(|e| e.name == "hud-refresh-notification"));
    assert!(contracts
        .iter()
        .any(|e| e.name == "observer-station-dispatch"));
    assert!(contracts.iter().any(|e| e.name == "observer-save-arm"));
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

// ===== 刀6：三事件下游消费者（E-0231 事实G；三态表更新建议执行面） =====

/// 三键 handler 表钉死（FUN_6f3551a0 注册站三连；键单一源=worldclock::key）。
#[test]
fn three_key_handler_table_pinned() {
    assert_eq!(
        tick_consumers::THREE_KEY_HANDLERS,
        [
            (worldclock::key::GAME_TICK, 0x6f34d430),
            (worldclock::key::IDLE_TICK, 0x6f34d440),
            (worldclock::key::ASYNC_IDLE_TICK, 0x6f34d3d0),
        ]
    );
    assert_eq!(tick_consumers::va::FN_HANDLER_STATION, 0x6f3551a0);
    assert_eq!(tick_consumers::va::FN_CHANNEL_REGISTER, 0x6f30ed20);
    assert_eq!(tick_consumers::va::FN_CHANNEL_UNREGISTER, 0x6f30f9a0);
    // GameTick 下游四步+族对锚（事实G raw u）。
    assert_eq!(
        tick_consumers::TIMER_FOUR_STEPS,
        [
            (0x6f0325c0, 0x6f036e70),
            (0x6f032600, 0x6f036fb0),
            (0x6f0325e0, 0x6f036f10),
            (0x6f032620, 0x6f037050),
        ]
    );
    assert_eq!(tick_consumers::TIMER_FAMILY_PAIRS.len(), 4);
}

/// 未注册=handler 链零 journal 边（注册站=显式动作——默认安静，既有审计
/// 序不变）；注册后逐事件进 handler 链。
#[test]
fn handler_registration_gates_downstream() {
    let mut rt = make_playing();
    let mut host = DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: true,
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    // 未注册：无 HandlerChain/下游边（EventDispatched/CommandPumpFrame 既有面）。
    assert!(ops(&rt)
        .iter()
        .all(|o| !matches!(o, JournalOp::HandlerChain { .. })));

    // 注册站（journal 登记站 VA）→ 同帧全链出现。
    rt.clear_journal();
    rt.register_tick_handlers();
    let mut host2 = DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: true,
        ..Default::default()
    };
    rt.drive(&mut host2, 50);
    let j = ops(&rt);
    assert_eq!(
        j[0],
        JournalOp::HandlersRegistered {
            station_va: 0x6f3551a0
        }
    );
    // 每 GameTick 子步：HandlerChain→TimerDomainTap；Idle/AsyncIdle：HandlerChain
    // →IdleDownstream/AsyncDownstream（CGameUI 在场门开）。
    let handler_edges = j
        .iter()
        .filter(|o| matches!(o, JournalOp::HandlerChain { .. }))
        .count();
    assert_eq!(handler_edges, 5); // 3 GameTick + Idle + AsyncIdle
    assert!(j.contains(&JournalOp::TimerDomainTap { gate_open: true }));
    assert!(j.iter().any(|o| matches!(
        o,
        JournalOp::IdleDownstream {
            second_hop: false,
            ..
        }
    )));
    assert!(j
        .iter()
        .any(|o| matches!(o, JournalOp::AsyncDownstream { .. })));

    // 注销站：后续帧零 handler 边。
    rt.unregister_tick_handlers();
    rt.clear_journal();
    let mut host3 = DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: true,
        ..Default::default()
    };
    rt.drive(&mut host3, 75);
    assert!(ops(&rt)
        .iter()
        .all(|o| !matches!(o, JournalOp::HandlerChain { .. })));
}

/// CGameUI 缺席位形：idle handler 头段 getter 门挡——HandlerChain 边在
/// （handler 已进）但无 IdleDownstream/AsyncDownstream（累积不发生）。
#[test]
fn idle_consumers_require_cgameui() {
    let mut rt = make_playing();
    rt.register_tick_handlers();
    let mut host = DriveHost {
        credits: vec![25],
        cgameui: false, // FUN_6f34f3a0 getter 门：无 CGameUI
        gate_38: true,
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    let j = ops(&rt);
    assert!(j
        .iter()
        .any(|o| matches!(o, JournalOp::HandlerChain { .. })));
    assert!(j.iter().all(|o| !matches!(
        o,
        JournalOp::IdleDownstream { .. } | JournalOp::AsyncDownstream { .. }
    )));
    assert_eq!(rt.consumers.idle_ui.idle_secs_238, 0.0);
    assert_eq!(rt.consumers.idle_ui.async_secs_23c, 0.0);
}

/// Idle/AsyncIdle 累加器域（Closed）：载荷秒累加 0x238/0x23c；0x384 超 3.0
/// →3s 周期回调（FUN_6f36ffb0）+清零；到期批处理门开→expiry_batch 边。
#[test]
fn idle_accumulators_and_three_sec_callback() {
    let mut rt = make_playing();
    rt.register_tick_handlers();
    // 帧 1：25ms 帧（Idle=0.015s/Async=0.025s）——远未到 3s。
    let mut host = DriveHost {
        credits: vec![25],
        cgameui: true,
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    assert!((rt.consumers.idle_ui.idle_secs_238 - 0.015).abs() < 1e-5);
    assert!((rt.consumers.idle_ui.async_secs_23c - 0.025).abs() < 1e-5);
    assert!((rt.consumers.idle_ui.period_accum_384 - 0.025).abs() < 1e-5);
    assert_eq!(rt.consumers.idle_ui.three_sec_callbacks, 0);

    // 帧 2：Async 2.0s → 0x384=2.025 < 3.0（不触发；预算只累不耗=无信用）。
    let mut host2 = DriveHost {
        cgameui: true,
        ..Default::default()
    };
    rt.drive(&mut host2, 2025); // delta 2000ms
    assert!((rt.consumers.idle_ui.period_accum_384 - 2.025).abs() < 1e-5);
    assert_eq!(rt.consumers.idle_ui.three_sec_callbacks, 0);

    // 帧 3：Async 1.5s → 0x384=3.525 > 3.0 触发回调+清零；批处理门开
    // （[CGameUI+0x258]==0 ∧ [管理器+0x3c]==0）→FUN_6f02eef0 形状边。
    let mut host3 = DriveHost {
        cgameui: true,
        gate_258: true,
        gate_3c: true,
        word_028: 0x1234,
        ..Default::default()
    };
    rt.drive(&mut host3, 3525); // delta 1500ms
    assert_eq!(rt.consumers.idle_ui.three_sec_callbacks, 1);
    assert_eq!(rt.consumers.idle_ui.period_accum_384, 0.0);
    let j = ops(&rt);
    let async_edges: Vec<_> = j
        .iter()
        .filter_map(|o| match o {
            JournalOp::AsyncDownstream {
                three_sec_cb,
                expiry_batch,
                ..
            } => Some((*three_sec_cb, *expiry_batch)),
            _ => None,
        })
        .collect();
    assert!(async_edges.contains(&(true, true)));
    // 批处理门关的帧：expiry_batch=false（两读数合取门）。
    let mut host3b = DriveHost {
        cgameui: true,
        gate_258: false,
        gate_3c: true,
        ..Default::default()
    };
    rt.drive(&mut host3b, 3526);
    assert!(ops(&rt).iter().any(|o| matches!(
        o,
        JournalOp::AsyncDownstream {
            expiry_batch: false,
            ..
        }
    )));
    // Idle 二跳（FUN_6f175cf0()==1 读数）：armed 时 second_hop=true
    // （IdleTick 需 turn 消耗——本帧供信用一发）。
    let mut host4 = DriveHost {
        credits: vec![25],
        cgameui: true,
        second_hop: true,
        ..Default::default()
    };
    rt.drive(&mut host4, 3550);
    assert!(ops(&rt).iter().any(|o| matches!(
        o,
        JournalOp::IdleDownstream {
            second_hop: true,
            ..
        }
    )));
}

/// GameTick 下游=定时器管理器域登记（收窄 Pending）：门开=步进形状计数、
/// 门关=拦截计数；**两侧都不触碰任何状态域**（红线：族对业务不实现，
/// Pending 项不得借下游翻 Playing/可玩）。
#[test]
fn timer_domain_tap_is_registration_only() {
    let mut rt = make_playing();
    rt.register_tick_handlers();
    let mut host = DriveHost {
        credits: vec![25; 2],
        cgameui: true,
        gate_38: false, // [DAT_6fbb82bc+0x38]!=0：FUN_6f02efc0 拦
        ..Default::default()
    };
    rt.drive(&mut host, 25); // 3 子步全拦
    assert_eq!(rt.consumers.timer_tap.gate_blocks, 3);
    assert_eq!(rt.consumers.timer_tap.gate_passes, 0);
    assert_eq!(rt.consumers.timer_tap.step_shapes, 0);

    rt.clear_journal();
    let mut host2 = DriveHost {
        credits: vec![25; 2],
        cgameui: true,
        gate_38: true,
        ..Default::default()
    };
    rt.drive(&mut host2, 50); // 3 子步全放行
    assert_eq!(rt.consumers.timer_tap.gate_passes, 3);
    assert_eq!(rt.consumers.timer_tap.step_shapes, 12); // 3×(4 walker+4 步进体)
                                                        // 红线：下游零行为——GAME_STATE/预算/记录不被定时器域写动。
    assert_eq!(rt.record.state_0278, state::PLAYING);
    assert!(rt.states_agree());
    // 门关帧也零状态变更。
    assert_eq!(rt.consumers.timer_tap.gate_blocks, 3);
}

/// 信用语义注记（事实H 闭环）：`command_chain_step` 钩文档承载「泵消费字节
/// 数」直供语义；登记档 GAME_TICK 消费项沿三态表更新建议——world-simulation-
/// body 收窄（链全通至四步）+jass-tick 落点定位。
#[test]
fn registry_reflects_fact_g_updates() {
    let gt = consumers_for(worldclock::key::GAME_TICK);
    let wsb = gt
        .iter()
        .find(|e| e.name == "world-simulation-body")
        .unwrap();
    assert_eq!(wsb.status, ConsumerStatus::Pending);
    assert!(wsb.chain.contains("FUN_6f34d430"), "链收窄至 handler 桩");
    assert!(wsb.chain.contains("6f037050"), "四步锚在档");
    let jass = gt.iter().find(|e| e.name == "jass-tick-execution").unwrap();
    assert_eq!(jass.status, ConsumerStatus::Closed);
    assert!(jass.chain.contains("0x80204"), "TimerEvent 键落点在档");
    for key in [worldclock::key::IDLE_TICK, worldclock::key::ASYNC_IDLE_TICK] {
        let io = consumers_for(key)
            .iter()
            .find(|e| e.name == "idle-observers")
            .unwrap();
        assert_eq!(io.status, ConsumerStatus::Closed, "三态表建议：idle→Closed");
    }
}

// ===== 刀11：定时器管理器域形状模型（事实J） =====

use tick_consumers::{FamilyCallback, TimerDomain, TimerNode};

fn node(due: f32, seq: u32, periodic: bool, enabled: bool, cb: FamilyCallback) -> TimerNode {
    TimerNode {
        due_04: due,
        flags_010: if periodic { 0x1 } else { 0 },
        enabled_012: if enabled { 1 } else { 0 },
        seq_014: seq,
        callback: cb,
        period: 2.0,
        tier: None,
    }
}

/// 最小堆序：键=due float 平键按 seq；fire 形状=使能门/周期重臂/单发回收。
#[test]
fn timer_domain_heap_order_and_fire_shapes() {
    let mut d = TimerDomain::default();
    // 平键 tiebreak：due=1.0 三节点，seq 2/0/1 插入乱序 → 弹出序 0,1,2。
    d.insert(
        0,
        node(1.0, 2, false, true, FamilyCallback::DispatchStation),
    );
    d.insert(0, node(0.5, 9, false, true, FamilyCallback::Direct));
    d.insert(0, node(1.0, 0, false, true, FamilyCallback::VtSlot18));
    d.insert(0, node(1.0, 1, false, true, FamilyCallback::VtSlot18));
    let r = d.step_family(0, false, 1.0);
    assert_eq!(r.fired.len(), 4, "全部到期");
    // 序：due 0.5 先（seq9 但键小）→平键 1.0 按 seq 0,1,2。
    // TIMER-W2 勘误波及（E-0231 增补（TIMER-ELAPSED-EV）emu T6c）：推进支
    // 尾写余差 cand−值源（此处对齐步 cand=src → ε 冲零=+0.0f）——旧读
    // 「[0x40]=[0x48]」退役。
    assert_eq!(
        d.families[0].now_040.to_bits(),
        0,
        "推进支尾=余差 0（冲零位形）"
    );
    assert_eq!(d.families[0].tick_count_044, 1);
    assert_eq!(d.free_list_count, 4, "单发全回收");
    assert_eq!(d.fires, 4);

    // 周期重臂＋G1 主链重基（TIMER-EV2 ② emu E6 ＋ TIMER-EV4 G1 EM2）：
    // 首帧（src=2.0 推进支）收割① fire 后重臂 due=soft_add(1.0,2.0)=3.0，随即
    // 挂接 rebase_family(2.0) 平移至 soft_sub(3.0,2.0)=1.0、now_040=0.0、epoch=1。
    let mut d2 = TimerDomain::default();
    d2.insert(1, node(1.0, 0, true, true, FamilyCallback::DispatchStation));
    let r = d2.step_family(1, false, 2.0);
    assert_eq!(r.fired.len(), 1);
    assert!(r.fired[0].rearmed && !r.fired[0].freed_to_freelist);
    assert_eq!(d2.families[1].heap.len(), 1, "重臂重插");
    assert_eq!(
        d2.families[1].heap[0].due_04, 1.0,
        "G1 重基平移：重臂 due 3.0 − 值源 2.0 = 1.0（新纪元相对域守恒）"
    );
    assert_eq!(d2.free_list_count, 0);
    // 下一拍（src=4.0）：dt=2.0→cand=2.0<4.0 空转支，基=cand 2.0≥重基后 due 1.0
    // 即于 t=3.0 语义窗如期触发并重臂至 3.0（旧未重基时因 due 仍滞留 3.0 而假延迟
    // 一帧）；再一拍（src=6.0）cand=4.0≥3.0 续发。
    let r = d2.step_family(1, false, 4.0);
    assert_eq!(r.fired.len(), 1, "G1：空转支 cand=2.0≥重基后 due 1.0 到期");
    let r = d2.step_family(1, false, 6.0);
    assert_eq!(r.fired.len(), 1, "G1：cand=4.0≥重臂 due 3.0 续发");

    // 使能门不过：不 fire、不回收（回收位形未证不猜）。
    let mut d3 = TimerDomain::default();
    d3.insert(0, node(0.0, 0, false, false, FamilyCallback::Direct));
    let r = d3.step_family(0, false, 1.0);
    assert_eq!(r.fired.len(), 1);
    assert_eq!(r.fired[0].callback, None);
    assert_eq!(d3.fires, 0);
    assert_eq!(d3.free_list_count, 0);

    // 暂停位门：零步进零 fire、+0x40 不写（T6a——TIMER-W2 勘误退役旧读
    // 「推进照走」）。
    let mut d4 = TimerDomain::default();
    d4.insert(0, node(0.0, 0, false, true, FamilyCallback::Direct));
    let r = d4.step_family(0, true, 1.0);
    assert!(r.fired.is_empty());
    assert_eq!(d4.families[0].now_040, 0.0, "T6a：暂停帧 +0x40 不写");
    // TIMER-W4 F1 翻面（TIMER-EV3 ③ EM2＋T6 pair2）：暂停帧零重基 tick。
    assert_eq!(d4.families[0].tick_count_044, 0, "暂停帧零累加");
    // 解除后一拍全到期（dt=值源刷新差=0 → 空转支；fire 阈值=值源沿守）。
    let r = d4.step_family(0, false, 1.0);
    assert_eq!(r.fired.len(), 1);
}

/// 帧驱动集成：handler 注册+读数供给（值源 now）→ GameTick 子步四族步进 →
/// journal TimerFired 边（族1=分发站形状旗/周期重臂/族4 直调回收）。
#[test]
fn timer_domain_fires_through_game_tick_dispatch() {
    let mut rt = make_playing();
    rt.register_tick_handlers();
    // 注入：族0 分发站周期（due 0.0≤now 必到期）；族3 直调单发；族1 使能关。
    rt.consumers
        .timer_domain
        .insert(0, node(0.0, 0, true, true, FamilyCallback::DispatchStation));
    rt.consumers
        .timer_domain
        .insert(3, node(0.0, 0, false, true, FamilyCallback::Direct));
    rt.consumers
        .timer_domain
        .insert(1, node(0.0, 0, false, false, FamilyCallback::VtSlot18));

    let mut host = DriveHost {
        credits: vec![25],
        gate_38: true,
        timer_now: 0.075,
        ..Default::default()
    };
    let rep = rt.drive(&mut host, 25);
    assert_eq!(rep.cause.game_ticks, 3, "信用 25 → 一 turn 三子步");
    let fired: Vec<&JournalOp> = rt
        .journal()
        .iter()
        .map(|e| &e.op)
        .filter(|op| matches!(op, JournalOp::TimerFired { .. }))
        .collect();
    // 值源 now 恒 0.075：族0 周期节点首子步 fire 后重臂 due=soft_add(旧 due
    // 0.0, period 2.0)=2.0>cand 不再到期（恰 1 次——TIMER-EV2 ② emu E6 形，
    // 旧 threshold+period=2.075 退役）；族3 单发首子步回收（1 次）；族1 使能
    // 关=拦截零边。
    assert_eq!(
        fired.len(),
        2,
        "族0（周期重臂×1）+族3（单发回收×1）；族1 拦截不落边"
    );
    match fired[0] {
        JournalOp::TimerFired {
            family,
            rearmed,
            freed_to_freelist,
            dispatch_station_shape,
        } => {
            assert_eq!(*family, 0);
            assert!(*rearmed && !freed_to_freelist);
            assert!(dispatch_station_shape, "族1=分发站调用形状旗");
        }
        other => panic!("应 TimerFired，得 {other:?}"),
    }
    match fired[1] {
        JournalOp::TimerFired {
            family,
            rearmed,
            freed_to_freelist,
            dispatch_station_shape,
        } => {
            assert_eq!(*family, 3);
            assert!(!*rearmed && *freed_to_freelist, "单发回收");
            assert!(!dispatch_station_shape, "族4=直调形状");
        }
        other => panic!("应 TimerFired，得 {other:?}"),
    }
    // 域状态：重臂节点在堆（首子步为推进支 src=0.075→重臂 soft_add(0,2.0)=2.0 后
    // 经 G1 rebase_family(0.075) 平移为 soft_sub(2.0, 0.075)）；自由链 1。
    assert_eq!(rt.consumers.timer_domain.families[0].heap.len(), 1);
    assert_eq!(
        rt.consumers.timer_domain.families[0].heap[0].due_04,
        math::softfloat::soft_sub(2.0, 0.075),
        "G1 重基平移：重臂 due=soft_sub(soft_add(0.0,2.0), 0.075)"
    );
    assert_eq!(rt.consumers.timer_domain.free_list_count, 1);
}

// ===== 刀12：Timer native 注册/读回面（事实K——CreateTimer/TimerStart/
// GetExpiredTimer/TimerGetElapsed/DestroyTimer 五体；形状级零 VM） =====

/// native 表锚：五行 VA=事实K 地址对合互锁（jass::native_table 主带行——
/// 与 tick_consumers 注册面同源）。
#[test]
fn timer_native_table_anchor_e0231() {
    let expect: &[(&str, &str, u32)] = &[
        ("CreateTimer", "()Htimer;", 0x6f1d_eab0),
        ("GetExpiredTimer", "()Htimer;", 0x6f1e_2410),
        ("DestroyTimer", "(Htimer;)V", 0x6f1d_f790),
        ("TimerGetElapsed", "(Htimer;)R", 0x6f1f_8f50),
        ("TimerStart", "(Htimer;RBC)V", 0x6f1f_8fe0),
    ];
    for (name, sig, va) in expect {
        let e = war3::jass::native_table::native(name).unwrap_or_else(|| panic!("{name} 在表"));
        assert_eq!(e.fn_va, *va, "{name} fn_va=事实K 地址");
        assert_eq!(e.sig, *sig, "{name} 签名");
        assert!(!e.ai_only, "{name}=主带行");
    }
}

/// CreateTimer 注册形状（类型 1 句柄注册——与 GetExpiredTimer 重注册
/// 类型 0 对偶）+DestroyTimer 槽23 共享形状（E-0292 勘正：PrRelation
/// 延迟关系解除请求登记体，非销毁体）。
#[test]
fn timer_create_destroy_faces_e0231() {
    let c = tick_consumers::create_timer_e0231(0x1004);
    assert!(c.generator_slot7 && c.refcount_inc && c.handle_registered_type_1);
    assert!(c.balanced_release, "计数平衡释放（尾段）");
    assert_eq!(c.handle, 0x1004, "注册产物句柄透传");
    let d = tick_consumers::destroy_timer_e0231();
    assert!(
        d.shared_slot23_relation_request,
        "vt+0x5c 槽23 共享 PrRelation 请求登记（Destroy* 家族同槽——E-0292 勘正）"
    );
}

/// TimerStart 四步注册真值：惰建门两态+自订阅键（=TriggerRegisterTimerEvent
/// 同键 0x80204——与 trigger_events_e0211.rs:145 的 KEY_TIMER_EVENT 锁传递
/// 对合）+注册产物节点（族1/DispatchStation、due=soft_add(now,钳后 dur)＝
/// 两通道同体 0x6f0430d0〔E-0264 增补十二〕、periodic=bit0）。
#[test]
fn timer_start_registration_face_e0231() {
    let first = tick_consumers::timer_start_e0231(10.0, 2.0, true, 7, false, false);
    assert!(first.lazy_init_040, "①[timer+0x40]==0→惰建");
    assert!(first.jass_handler_registered, "②FUN_6f1f5650(handlerFunc)");
    assert!(first.engine_schedule_044, "③[timer+0x44](timeout,1)");
    assert_eq!(
        first.self_subscription_key,
        tick_consumers::TIMER_SELF_SUBSCRIPTION_KEY_E0231
    );
    assert_eq!(tick_consumers::TIMER_SELF_SUBSCRIPTION_KEY_E0231, 0x80204);
    let n = first.node;
    assert_eq!(n.due_04, 12.0, "due=now+timeout");
    assert_eq!(n.flags_010, 0x1, "periodic=bit0（bit16 在队未证不落码）");
    assert_eq!(n.enabled_012, 1);
    assert_eq!(n.seq_014, 7);
    assert_eq!(n.period, 2.0);
    assert_eq!(
        n.callback,
        tick_consumers::FamilyCallback::DispatchStation,
        "族1=分发站调用形状"
    );
    let again = tick_consumers::timer_start_e0231(10.0, 2.0, false, 8, true, false);
    assert!(!again.lazy_init_040, "已初始化→惰建步不触发");
    assert_eq!(again.node.flags_010, 0, "单发");
    assert_eq!(again.node.due_04, 12.0);
}

/// GetExpiredTimer 双路：到期上下文（重注册类型 0）/会话参槽 5（解析门→
/// 槽值或 0）。
#[test]
fn timer_get_expired_dual_path_e0231() {
    use tick_consumers::GetExpiredTimerOutcome;
    assert_eq!(
        tick_consumers::get_expired_timer_e0231(Some(0x1004), 0, false),
        GetExpiredTimerOutcome::ExpiredContext {
            timer: 0x1004,
            reregistered: true,
        },
        "FUN_6f1e5d70 到期域非 0→[结果+0x20]+FUN_6f2651d0(esi,0) 重注册"
    );
    assert_eq!(
        tick_consumers::get_expired_timer_e0231(None, 0x1004, true),
        GetExpiredTimerOutcome::SessionSlot5 { value: 0x1004 },
        "域 0→FUN_6f26b670(ctx,5) 槽读+解析门过→槽值"
    );
    assert_eq!(
        tick_consumers::get_expired_timer_e0231(None, 0x1004, false),
        GetExpiredTimerOutcome::SessionSlot5 { value: 0 },
        "解析门拒→0"
    );
    // TimerGetElapsed 门面：解析值透传（真核已落 tick_exec::native::timers
    // ——E-0231 增补（JGAP-EV）Q3；本面只锁「解析门→out」门形，断言不动）。
    assert_eq!(
        tick_consumers::timer_get_elapsed_e0231(Some(3.5)),
        Some(3.5)
    );
    assert_eq!(tick_consumers::timer_get_elapsed_e0231(None), None);
}

/// 端到端：TimerStart 注册产物入族1（模型 families[0]）→drive→TimerFired
/// 分发站形状边（JASS 定时器执行=骑 GameTick 四族——无独立执行站）。
#[test]
fn timer_start_face_feeds_domain_fire_e0231() {
    let mut rt = make_playing();
    rt.register_tick_handlers();
    let face = tick_consumers::timer_start_e0231(0.0, 0.0, false, 1, false, false);
    rt.consumers.timer_domain.insert(0, face.node);
    let mut host = DriveHost {
        credits: vec![25],
        gate_38: true,
        timer_now: 0.075,
        ..Default::default()
    };
    let rep = rt.drive(&mut host, 25);
    assert_eq!(rep.cause.game_ticks, 3, "信用 25→一 turn 三子步");
    let fired: Vec<&JournalOp> = rt
        .journal()
        .iter()
        .map(|e| &e.op)
        .filter(|op| matches!(op, JournalOp::TimerFired { .. }))
        .collect();
    assert_eq!(fired.len(), 1, "due 0.0≤now 单发恰一次");
    match fired[0] {
        JournalOp::TimerFired {
            family,
            rearmed,
            dispatch_station_shape,
            ..
        } => {
            assert_eq!(*family, 0, "族1（0 基索引 0）");
            assert!(!*rearmed, "单发不重臂");
            assert!(dispatch_station_shape, "JASS 定时器 fire=分发站调用形状");
        }
        other => panic!("应 TimerFired，得 {other:?}"),
    }
    // 单发回收：自由链 +1、堆空。
    assert_eq!(rt.consumers.timer_domain.free_list_count, 1);
    assert!(rt.consumers.timer_domain.families[0].heap.is_empty());
}

// ===== 三键订阅生命周期（E-0342 增补 B1；显式站序回归，不自动接线） =====

fn handler_key_counts(j: &[JournalOp]) -> (usize, usize, usize) {
    let (mut game, mut idle, mut async_idle) = (0, 0, 0);
    for op in j {
        if let JournalOp::HandlerChain { key, .. } = op {
            match *key {
                k if k == worldclock::key::GAME_TICK => game += 1,
                k if k == worldclock::key::IDLE_TICK => idle += 1,
                k if k == worldclock::key::ASYNC_IDLE_TICK => async_idle += 1,
                _ => {}
            }
        }
    }
    (game, idle, async_idle)
}

fn dispatched_keys(j: &[JournalOp]) -> Vec<u32> {
    j.iter()
        .filter_map(|op| match op {
            JournalOp::EventDispatched { event } => Some(event.key()),
            _ => None,
        })
        .collect()
}

fn turn_host() -> DriveHost {
    DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: true,
        ..Default::default()
    }
}

/// 原版站序（E-0342 增补 B1 asm 极性定谳）：
/// - 注册（ECX=1）仅 `FUN_6f284b10`/`FUN_6f284c60`（`0x4009007f` 一次性回调，
///   在自注销、事件门与 `FUN_6f2ee6b0(1)` 会话复位之后）；
/// - 注销（ECX=0）在 `FUN_6f1c1f20`（开战提交 `FUN_6f1c2330` 内/拆除
///   `FUN_6f1c1cb0`）与 `FUN_6f1c2a10`（终止提交）。
/// 产品无 `0x4009007f` 通道/两提交映射，本测以显式调用复现次序：区分事件
/// 已发（EventDispatched 恒在）与消费者实收（HandlerChain/下游边），并锁
/// 重复调用与早退保持语义。
#[test]
fn three_key_subscription_lifecycle_order_and_repeat_calls() {
    use tick_consumers::va::{
        FN_HANDLER_ASYNC_IDLE, FN_HANDLER_GAME_TICK, FN_HANDLER_IDLE,
    };
    let mut rt = make_playing();

    // 0) 未注册（默认）：三键事件照发，消费者零收到。
    let mut host = turn_host();
    rt.drive(&mut host, 25);
    let j = ops(&rt);
    let dispatched = dispatched_keys(&j);
    for k in [
        worldclock::key::GAME_TICK,
        worldclock::key::IDLE_TICK,
        worldclock::key::ASYNC_IDLE_TICK,
    ] {
        assert!(dispatched.contains(&k), "未注册时事件仍入记录链：{k:#x}");
    }
    assert_eq!(handler_key_counts(&j), (0, 0, 0));
    assert!(j.iter().all(|o| !matches!(
        o,
        JournalOp::TimerDomainTap { .. }
            | JournalOp::IdleDownstream { .. }
            | JournalOp::AsyncDownstream { .. }
    )));

    // 1) 注册站（模拟 0x4009007f 一次性回调 ECX=1）：三键表就位；重复调用
    //    逐次落档、状态保持、不产生重复 handler。
    rt.clear_journal();
    rt.register_tick_handlers();
    rt.register_tick_handlers();
    assert!(rt.consumers.handlers_registered);
    assert_eq!(
        ops(&rt)
            .iter()
            .filter(|o| matches!(
                o,
                JournalOp::HandlersRegistered {
                    station_va: 0x6f3551a0
                }
            ))
            .count(),
        2,
        "重复注册保留逐次站记录（ECX=1 三连每次执行）"
    );
    assert_eq!(
        rt.consumers.handler_for(worldclock::key::GAME_TICK),
        Some(FN_HANDLER_GAME_TICK)
    );
    assert_eq!(
        rt.consumers.handler_for(worldclock::key::IDLE_TICK),
        Some(FN_HANDLER_IDLE)
    );
    assert_eq!(
        rt.consumers.handler_for(worldclock::key::ASYNC_IDLE_TICK),
        Some(FN_HANDLER_ASYNC_IDLE)
    );
    let mut host = turn_host();
    rt.drive(&mut host, 50);
    let j = ops(&rt);
    assert_eq!(handler_key_counts(&j), (3, 1, 1));
    assert!(j
        .iter()
        .any(|o| matches!(o, JournalOp::TimerDomainTap { gate_open: true })));
    assert!(j
        .iter()
        .any(|o| matches!(o, JournalOp::IdleDownstream { .. })));
    assert!(j
        .iter()
        .any(|o| matches!(o, JournalOp::AsyncDownstream { .. })));

    // 2) 开战提交 FUN_6f1c2330→FUN_6f1c1f20 注销（ECX=0）：事件照发、消费者
    //    零收到；重复注销逐次落档且状态保持 false。
    rt.clear_journal();
    rt.unregister_tick_handlers();
    rt.unregister_tick_handlers();
    assert!(!rt.consumers.handlers_registered);
    assert_eq!(
        ops(&rt)
            .iter()
            .filter(|o| matches!(
                o,
                JournalOp::HandlersUnregistered {
                    station_va: 0x6f3551a0
                }
            ))
            .count(),
        2,
        "重复注销保留逐次站记录（ECX=0 三连每次执行）"
    );
    assert_eq!(rt.consumers.handler_for(worldclock::key::GAME_TICK), None);
    let mut host = turn_host();
    rt.drive(&mut host, 75);
    let j = ops(&rt);
    let dispatched = dispatched_keys(&j);
    for k in [
        worldclock::key::GAME_TICK,
        worldclock::key::IDLE_TICK,
        worldclock::key::ASYNC_IDLE_TICK,
    ] {
        assert!(dispatched.contains(&k), "注销后事件仍入记录链：{k:#x}");
    }
    assert_eq!(handler_key_counts(&j), (0, 0, 0));
    assert!(j.iter().all(|o| !matches!(
        o,
        JournalOp::TimerDomainTap { .. }
            | JournalOp::IdleDownstream { .. }
            | JournalOp::AsyncDownstream { .. }
    )));
    assert!(!rt.consumers.handlers_registered);

    // 3) 重挂（已证回调再次 ECX=1，如暂停/ESC 恢复 UI 站）：恢复三键下游。
    rt.clear_journal();
    rt.register_tick_handlers();
    let mut host = turn_host();
    rt.drive(&mut host, 100);
    assert_eq!(handler_key_counts(&ops(&rt)), (3, 1, 1));

    // 4) 终止提交 FUN_6f1c2a10 注销（ECX=0）：再次零下游，事件照发。
    rt.clear_journal();
    rt.unregister_tick_handlers();
    let mut host = turn_host();
    rt.drive(&mut host, 125);
    let j = ops(&rt);
    let dispatched = dispatched_keys(&j);
    for k in [
        worldclock::key::GAME_TICK,
        worldclock::key::IDLE_TICK,
        worldclock::key::ASYNC_IDLE_TICK,
    ] {
        assert!(dispatched.contains(&k));
    }
    assert_eq!(handler_key_counts(&j), (0, 0, 0));
    assert!(!rt.consumers.handlers_registered);

    // 5) 早退保持：走时门关闭帧（reset 后）不翻转订阅态。
    rt.register_tick_handlers();
    let mut settle = DriveHost::default();
    rt.reset(&mut settle);
    assert!(rt.consumers.handlers_registered);
    let rep = rt.drive(&mut settle, 150);
    assert!(!rep.gate_open);
    assert!(rt.consumers.handlers_registered);
    assert_eq!(
        rt.consumers.handler_for(worldclock::key::GAME_TICK),
        Some(FN_HANDLER_GAME_TICK)
    );
}

/// 原版 `[mgr+0x38]==0`/`[mgr+0x3c]==0` 零开极性（E-0342 C2/D3/E1）与产品
/// `timer_gate_38()`/`timer_batch_gate_3c()` bool 参数核对（bool=「读数为 0」
/// 谓词：true=开、false=关），并锁定 Idle/AsyncIdle 与主定时器的独立消费：
/// 主门关只拦 GameTick tap，不拦 idle 下游；Async 批处理门独立于主门。
#[test]
fn idle_async_consumers_independent_of_main_timer_gate_polarity() {
    let mut rt = make_playing();
    rt.register_tick_handlers();

    // 主定时器门关（gate_38=false=原版读非 0 门闭），CGameUI 门开：
    // 三键 handler 链均到，GameTick 三次 tap 均 gate_open=false；
    // Idle/AsyncIdle 下游独立照常消费，Async 批处理门开（gate_258∧gate_3c）。
    let mut host = DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: false,
        gate_3c: true,
        gate_258: true,
        ..Default::default()
    };
    rt.drive(&mut host, 25);
    let j = ops(&rt);
    assert_eq!(handler_key_counts(&j), (3, 1, 1));
    let taps: Vec<bool> = j
        .iter()
        .filter_map(|o| match o {
            JournalOp::TimerDomainTap { gate_open } => Some(*gate_open),
            _ => None,
        })
        .collect();
    assert_eq!(taps, vec![false, false, false], "gate_38=false → 三次 tap 均拦");
    assert!(j
        .iter()
        .any(|o| matches!(o, JournalOp::IdleDownstream { .. })));
    assert!(j.iter().any(|o| matches!(
        o,
        JournalOp::AsyncDownstream {
            expiry_batch: true,
            ..
        }
    )));
    assert!(rt.consumers.idle_ui.idle_secs_238 > 0.0);
    assert!(rt.consumers.idle_ui.async_secs_23c > 0.0);

    // 主定时器门开（gate_38=true=原版读 0 门开）而 Async 批处理门关
    // （gate_3c=false）：GameTick 三次 tap 放行，Async 批处理被独立拦下。
    rt.clear_journal();
    let mut host2 = DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: true,
        gate_3c: false,
        gate_258: true,
        ..Default::default()
    };
    rt.drive(&mut host2, 50);
    let j2 = ops(&rt);
    let taps2: Vec<bool> = j2
        .iter()
        .filter_map(|o| match o {
            JournalOp::TimerDomainTap { gate_open } => Some(*gate_open),
            _ => None,
        })
        .collect();
    assert_eq!(taps2, vec![true, true, true], "gate_38=true → 三次 tap 放行");
    assert!(j2
        .iter()
        .any(|o| matches!(o, JournalOp::IdleDownstream { .. })));
    assert!(j2.iter().any(|o| matches!(
        o,
        JournalOp::AsyncDownstream {
            expiry_batch: false,
            ..
        }
    )));

    // gate_3c 门开但 CGameUI+0x258 非 0 门关：expiry_batch 仍 false（合取门）。
    rt.clear_journal();
    let mut host3 = DriveHost {
        credits: vec![25],
        cgameui: true,
        gate_38: true,
        gate_3c: true,
        gate_258: false,
        ..Default::default()
    };
    rt.drive(&mut host3, 75);
    let j3 = ops(&rt);
    assert!(j3.iter().any(|o| matches!(
        o,
        JournalOp::AsyncDownstream {
            expiry_batch: false,
            ..
        }
    )));
    assert!(j3
        .iter()
        .any(|o| matches!(o, JournalOp::IdleDownstream { .. })));
    assert_eq!(handler_key_counts(&j3), (3, 1, 1));
}
