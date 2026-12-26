//! E-0231 世界时钟泵模型场景向量（FUN_6f30ff00 转录验收）。
//!
//! 消费证据：docs/evidence/e0231.md 事实D+增补段（raw e0231i 汇编全量定谳 ftol 操作数
//! 与子步循环递减；e0231i2 常量钉值）；体全文=out-20261112152312-e2219h（E-0219）。
//! 模块经 lib 正式面消费（2026-11-14 运行时班起；此前 `#[path]` 双编译）。

use war3::worldclock;

use worldclock::{advance, set_rate_tier, ClockEvent, ClockHost, WorldClock};

/// 记录型 host：默认=「无记录可补」世界（top_up 恒 false）。
#[derive(Default)]
struct RecHost {
    events: Vec<ClockEvent>,
    walks: usize,
    provider_pumps: usize,
    outbound_flushes: usize,
    top_up_calls: usize,
    /// 每 50ms 补给命令缓冲并返回 true（FUN_6f310f20 有记录可补给形态）。
    top_up_grant: bool,
    slot_result: i32,
    factor_override: Option<i32>,
    payload: f32,
    /// now_wall 顺序答案（耗尽后恒返末值）。
    walls: Vec<u32>,
    wall_reads: usize,
}

impl ClockHost for RecHost {
    fn walk_records(&mut self, _clock: &mut WorldClock) {
        self.walks += 1;
    }
    fn slot_result(&mut self, _clock: &mut WorldClock) -> i32 {
        self.slot_result
    }
    fn provider_pump(&mut self, _clock: &mut WorldClock) {
        self.provider_pumps += 1;
    }
    fn outbound_flush(&mut self, _clock: &mut WorldClock) {
        self.outbound_flushes += 1;
    }
    fn top_up_command_buffer(&mut self, clock: &mut WorldClock) -> bool {
        self.top_up_calls += 1;
        if self.top_up_grant {
            clock.cmd_buffer_0284 += 50;
            true
        } else {
            false
        }
    }
    fn rate_factor(&mut self, _clock: &mut WorldClock) -> i32 {
        self.factor_override.unwrap_or(1)
    }
    fn game_tick_payload(&self, _clock: &WorldClock) -> f32 {
        self.payload
    }
    fn now_wall(&mut self, _clock: &mut WorldClock) -> u32 {
        let v = *self.walls.get(self.wall_reads).unwrap_or(&0);
        self.wall_reads += 1;
        v
    }
    fn dispatch(&mut self, _clock: &WorldClock, event: ClockEvent) {
        self.events.push(event);
    }
}

/// 走时基线：状态 4、本机槽 1（跳过自适应支→增量=带符号 Δ）、1/1 速度、速率档 2（=5 子步）、缓冲充足。
fn running() -> WorldClock {
    WorldClock {
        state_0278: 4,
        local_slot_0610: 1,
        speed_num_22b4: 1,
        speed_den_22b8: 1,
        rate_idx_22a8: 2,
        cmd_buffer_0284: 100_000,
        prev_ts_224c: 0,
        ..Default::default()
    }
}

fn game_ticks(events: &[ClockEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, ClockEvent::GameTick { .. }))
        .count()
}

/// T1 走时门：状态 <4 早退——仅记录链走查与终局冲刷门可达，时间戳/预算/事件零变化。
#[test]
fn t1_state_gate_below_running() {
    let mut c = running();
    c.state_0278 = 3;
    let mut h = RecHost::default();
    assert!(advance(&mut c, &mut h, 100));
    assert_eq!(h.walks, 1);
    assert_eq!(
        c.prev_ts_224c, 0,
        "早退先于时间戳更新（0x6f30ff55 门在 ff7e 之前）"
    );
    assert_eq!(c.budget_2250, 0);
    assert!(h.events.is_empty());

    // 终局冲刷门在走时门之前：子状态 2∧本槽结果 ≥4 时即便状态 3 也触发。
    let mut h2 = RecHost {
        slot_result: 5,
        ..Default::default()
    };
    c.sub_state_0614 = 2;
    advance(&mut c, &mut h2, 100);
    assert_eq!(h2.outbound_flushes, 1);
    let mut h3 = RecHost {
        slot_result: 3,
        ..Default::default()
    };
    advance(&mut c, &mut h3, 100);
    assert_eq!(h3.outbound_flushes, 0);
}

/// T2 首帧门：置位时本次增量清零并清位；后续帧恢复正常增量。
#[test]
fn t2_first_frame_gate() {
    let mut c = running();
    c.first_frame_2248 = 1;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 100);
    assert_eq!(c.first_frame_2248, 0);
    assert_eq!(c.budget_2250, 0);
    assert_eq!(c.prev_ts_224c, 100);
    assert!(
        h.events.is_empty(),
        "Δ=0 → 无 AsyncIdleTick；预算 0 无 turn"
    );

    advance(&mut c, &mut h, 150);
    assert_eq!(c.budget_2250, 0, "50ms → 2 turns 恰耗尽");
    assert_eq!(game_ticks(&h.events), 10);
    assert!(h
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::AsyncIdleTick { seconds } if *seconds == 0.05)));
}

/// T3 基础累加与 tick 计数：Δ100→预算 100→4 turns×5 子步；事件键/vtable/种类位全对。
#[test]
fn t3_accumulate_and_turns() {
    let mut c = running();
    let mut h = RecHost {
        payload: 1.5,
        ..Default::default()
    };
    assert!(advance(&mut c, &mut h, 100));
    assert_eq!(c.budget_2250, 0);
    assert_eq!(c.game_ms_1c70, 100);
    assert_eq!(c.sub_counter_22c0, 100);
    assert_eq!(c.cmd_buffer_0284, 100_000 - 100);
    assert_eq!(game_ticks(&h.events), 20);
    assert!(h.events.iter().all(|e| match e {
        ClockEvent::GameTick { payload } => *payload == 1.5,
        ClockEvent::IdleTick { .. } | ClockEvent::AsyncIdleTick { .. } => true,
    }));
    assert_eq!(h.provider_pumps, 1, "走时门过后每驱一次提供者泵钩");
    let idle = h.events.iter().filter_map(|e| match e {
        ClockEvent::IdleTick { seconds } => Some(*seconds),
        _ => None,
    });
    assert_eq!(idle.collect::<Vec<_>>(), vec![0.1]);
    let async_idle = h.events.iter().filter_map(|e| match e {
        ClockEvent::AsyncIdleTick { seconds } => Some(*seconds),
        _ => None,
    });
    assert_eq!(async_idle.collect::<Vec<_>>(), vec![0.1]);
    // 事件三联（键/vtable/种类位）对 0x40090092/93/94 族。
    assert_eq!(ClockEvent::GameTick { payload: 0.0 }.key(), 0x40090092);
    assert_eq!(ClockEvent::IdleTick { seconds: 0.0 }.key(), 0x40090093);
    assert_eq!(ClockEvent::AsyncIdleTick { seconds: 0.0 }.key(), 0x40090094);
    assert_eq!(ClockEvent::GameTick { payload: 0.0 }.vtable(), 0x6f986aa0);
    assert_eq!(ClockEvent::IdleTick { seconds: 0.0 }.vtable(), 0x6f986aac);
    assert_eq!(
        ClockEvent::AsyncIdleTick { seconds: 0.0 }.vtable(),
        0x6f986ab8
    );
    assert_eq!(ClockEvent::GameTick { payload: 0.0 }.kind_tag(), 0);
    assert_eq!(ClockEvent::IdleTick { seconds: 0.0 }.kind_tag(), 1);
    assert_eq!(ClockEvent::AsyncIdleTick { seconds: 0.0 }.kind_tag(), 2);
}

/// T4 暂停三面：门只阻断累加（a）；不阻断存量消耗（b，转录怪趣）；实际冻结经命令缓冲
/// 枯竭间接达成（c）——E-0231 事实D 暂停语义新发现，两支路都如实建模。
#[test]
fn t4_pause_three_facets() {
    // (a) 阻断累加：Δ100 不入预算（对照非暂停将得 120）。
    let mut c = running();
    c.paused_22bc = 1;
    c.budget_2250 = 20; // <25：不进 turn 环，隔离纯累加面
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 100);
    assert_eq!(c.budget_2250, 20, "暂停：Δ100 被累加门挡下");
    assert!(!h
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::GameTick { .. } | ClockEvent::IdleTick { .. })));
    assert!(h
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::AsyncIdleTick { seconds } if *seconds == 0.1)));

    // (a') 非暂停对照：同参数预算 20+100=120 → 4 turns → 余 20。
    let mut c1 = running();
    c1.budget_2250 = 20;
    let mut h1 = RecHost::default();
    advance(&mut c1, &mut h1, 100);
    assert_eq!(c1.budget_2250, 20);
    assert_eq!(game_ticks(&h1.events), 20);

    // (b) 存量消耗不被门挡：暂停+预算 50+Δ0 → 2 turns 照跑。
    let mut c2 = running();
    c2.paused_22bc = 1;
    c2.budget_2250 = 50;
    let mut h2 = RecHost::default();
    advance(&mut c2, &mut h2, 0);
    assert_eq!(c2.budget_2250, 0);
    assert_eq!(game_ticks(&h2.events), 10);

    // (c) 实际冻结通路：暂停+缓冲枯竭+无补给 → 环即断，预算保留。
    let mut c3 = running();
    c3.paused_22bc = 1;
    c3.budget_2250 = 50;
    c3.cmd_buffer_0284 = 0;
    let mut h3 = RecHost::default();
    advance(&mut c3, &mut h3, 0);
    assert_eq!(c3.budget_2250, 50);
    assert!(h3.events.is_empty());
    assert_eq!(h3.top_up_calls, 1, "缓冲 <25 → 补给一次失败即断环");
}

/// T5 速度七档：自适应选档+|Δ|×速度缩放（汇编定谳）；非自适应支带符号 Δ 直传；
/// 负预算经无符号 cap 变 4000（原版怪癖如实转录）。
#[test]
fn t5_speed_table_paths() {
    // 自适应：denom=10, A=100, 预算 0, Δ20 → idx=clamp(((100+0-0-15-20)/10)+3,0,6)=6 → 4.0×|20|=80。
    let mut c = WorldClock {
        state_0278: 4,
        local_slot_0610: 0,
        speed_num_22b4: 1,
        speed_den_22b8: 1,
        rate_idx_22a8: 2,
        cmd_buffer_0284: 100_000,
        adaptive_2258: 10,
        adapt_a_225c: 100,
        busy_counters: [1, 0, 0, 0, 0],
        ..Default::default()
    };
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 20);
    assert_eq!(c.speed_22b0.to_bits(), 0x4080_0000, "七档表 idx6=4.0");
    assert_eq!(c.budget_2250, 5, "80 累加→3 turns→余 5");

    // 自适应 denom=0：恒 1.0 档，Δ直传（带符号）。
    let mut c2 = running();
    c2.local_slot_0610 = 0;
    c2.busy_counters = [1, 0, 0, 0, 0];
    let mut h2 = RecHost::default();
    advance(&mut c2, &mut h2, 30);
    assert_eq!(c2.speed_22b0.to_bits(), 0x3F80_0000);
    assert_eq!(c2.budget_2250, 5, "Δ30→1 turn→余 5");

    // 非零槽（跳过自适应支）负 Δ：带符号直传 → 预算 −20 → 无符号 cap → 4000。
    let mut c3 = running();
    c3.prev_ts_224c = 100;
    c3.cmd_buffer_0284 = 0; // 断环：只验 cap，不跑 160 turns
    let mut h3 = RecHost::default();
    advance(&mut c3, &mut h3, 80);
    assert_eq!(
        c3.budget_2250, 4000,
        "负预算经 unsigned min 变 4000（怪癖）"
    );
    assert!(!h3
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::GameTick { .. } | ClockEvent::IdleTick { .. })));
    assert!(h3.events.iter().any(
        |e| matches!(e, ClockEvent::AsyncIdleTick { seconds } if (*seconds - 0.02).abs() < 1e-6)
    ));

    // 自适应支负 Δ 取绝对值（|Δ|×速度，非带符号）。
    let mut c4 = WorldClock {
        state_0278: 4,
        local_slot_0610: 0,
        speed_num_22b4: 1,
        speed_den_22b8: 1,
        cmd_buffer_0284: 0,
        adaptive_2258: 10,
        adapt_a_225c: 100,
        busy_counters: [1, 0, 0, 0, 0],
        prev_ts_224c: 100,
        ..Default::default()
    };
    let mut h4 = RecHost::default();
    advance(&mut c4, &mut h4, 80); // Δ=−20：|−20|×4.0=80（idx 同 T5 首例）
    assert_eq!(c4.budget_2250, 80, "自适应支 |Δ| 缩放+断环保留预算");
}

/// T6 看门狗：分子 >1 时启用；墙钟差 >200ms 清预算；分子 1 不启用。
#[test]
fn t6_watchdog() {
    let mut c = running();
    c.speed_num_22b4 = 2;
    c.budget_2250 = 100;
    let mut h = RecHost {
        walls: vec![0, 1000],
        ..Default::default()
    };
    advance(&mut c, &mut h, 0);
    assert_eq!(
        game_ticks(&h.events),
        5,
        "首 turn 后看门狗触发→预算清零断环"
    );
    assert_eq!(c.budget_2250, 0);
    assert_eq!(h.wall_reads, 2);

    let mut c2 = running();
    c2.budget_2250 = 100;
    let mut h2 = RecHost::default();
    advance(&mut c2, &mut h2, 0);
    assert_eq!(h2.wall_reads, 0, "分子 1 看门狗不启用（无墙钟读）");
    assert_eq!(game_ticks(&h2.events), 20);
}

/// T7 PAUSING→PAUSED（E-0231 F1/F4）：turn 尾置 PAUSED；后续 turn 走 PAUSED 回充臂
/// （槽==1 净零），环靠缓冲枯竭退出——暂停在 turn 边界生效。
#[test]
fn t7_pausing_to_paused_at_turn_boundary() {
    let mut c = running();
    c.state_0278 = 5;
    c.budget_2250 = 50;
    c.cmd_buffer_0284 = 50;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 0);
    assert_eq!(c.state_0278, 6, "首 turn 尾 FUN_6f312740(PAUSED) 直写");
    assert_eq!(game_ticks(&h.events), 5, "仅 PAUSING 态 turn 派发");
    assert_eq!(c.budget_2250, 25, "次 turn 回充净零后缓冲枯竭断环");
    assert_eq!(c.cmd_buffer_0284, 0);
}

/// T8 状态 6：本机槽==1 预算回充（净零）→环靠缓冲枯竭退出；槽≠1 则照常耗尽。
#[test]
fn t8_state6_refund() {
    let mut c = running();
    c.state_0278 = 6;
    c.local_slot_0610 = 1;
    c.budget_2250 = 100;
    c.cmd_buffer_0284 = 100;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 0);
    assert_eq!(c.budget_2250, 100, "回充净零：预算不动");
    assert_eq!(c.cmd_buffer_0284, 0);
    assert!(h.events.is_empty(), "状态 6 不派发 GameTick/IdleTick");

    let mut c2 = running();
    c2.state_0278 = 6;
    c2.local_slot_0610 = 0; // 回充门关
    c2.budget_2250 = 100;
    c2.cmd_buffer_0284 = 100_000;
    let mut h2 = RecHost::default();
    advance(&mut c2, &mut h2, 0);
    assert_eq!(c2.budget_2250, 0);
    assert!(h2.events.is_empty());
}

/// T9 子计数环 250 与速率因子：60 子步→300ms→子计数 50；因子 2/0 两形态。
#[test]
fn t9_sub_counter_wrap_and_factor() {
    let mut c = running();
    c.rate_idx_22a8 = 0; // 速率 3
    c.budget_2250 = 500; // 20 turns ×3 = 60 子步
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 0);
    assert_eq!(c.sub_counter_22c0, 50, "300 mod 250（>250 减 250 形）");
    assert_eq!(c.game_ms_1c70, 300);
    assert!(h.events.iter().any(|e| matches!(
        e,
        ClockEvent::IdleTick { seconds } if (seconds - 0.3).abs() < 1e-6
    )));

    let mut c2 = running();
    c2.rate_idx_22a8 = 1; // 速率 4 ×因子 2 = 8 子步/turn
    c2.budget_2250 = 25;
    let mut h2 = RecHost {
        factor_override: Some(2),
        ..Default::default()
    };
    advance(&mut c2, &mut h2, 0);
    assert_eq!(game_ticks(&h2.events), 8);
    assert!(h2.events.iter().any(|e| matches!(
        e,
        ClockEvent::IdleTick { seconds } if (seconds - 0.04).abs() < 1e-6
    )));

    let mut c3 = running();
    c3.budget_2250 = 25;
    let mut h3 = RecHost {
        factor_override: Some(0),
        ..Default::default()
    };
    advance(&mut c3, &mut h3, 0);
    assert_eq!(c3.budget_2250, 0, "rate=0 仍耗 turn 预算");
    assert!(!h3
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::GameTick { .. } | ClockEvent::IdleTick { .. })));
}

/// T10 命令缓冲补给环：枯竭时逐次补给至 ≥25 或失败断环；补给调用数=枯竭 turn 数。
#[test]
fn t10_command_buffer_topup_loop() {
    let mut c = running();
    c.budget_2250 = 100;
    c.cmd_buffer_0284 = 0;
    let mut h = RecHost {
        top_up_grant: true,
        ..Default::default()
    };
    advance(&mut c, &mut h, 0);
    assert_eq!(h.top_up_calls, 2, "turn1/turn3 枯竭各补给一次（每次 +50）");
    assert_eq!(game_ticks(&h.events), 20);
    assert_eq!(c.cmd_buffer_0284, 0, "4×25 消耗恰尽");
}

/// T11 自适应两支（asm 0x6f30ffd8..0x6f310003 极性定谳，勘正先转录）：空闲域
/// A/B 任一非零且五计数和==0 → 速度 0、增量 0；**全零默认 env**（A=B=和=0）→
/// 选档支 denom==0 路径=恒 1.0 档、带符号 Δ 直传（增量照常入预算）。
#[test]
fn t11_adaptive_idle_vs_default() {
    // 空闲支：A 非零（或 B 非零）且和==0 → 速度 0、预算不动。
    let mut c = running();
    c.local_slot_0610 = 0;
    c.busy_a_02ec = 1;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 50);
    assert_eq!(c.speed_22b0.to_bits(), 0);
    assert_eq!(c.budget_2250, 0);
    assert!(!h
        .events
        .iter()
        .any(|e| matches!(e, ClockEvent::GameTick { .. } | ClockEvent::IdleTick { .. })));
    let mut c = running();
    c.local_slot_0610 = 0;
    c.busy_b_02f4 = 1;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 50);
    assert_eq!(c.speed_22b0.to_bits(), 0);

    // 全零默认：选档支+denom==0 → 1.0 档、Δ直传 → 预算 50 → 2 turns。
    let mut c = running();
    c.local_slot_0610 = 0;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 50);
    assert_eq!(c.speed_22b0.to_bits(), 0x3F80_0000, "denom==0 支恒 1.0");
    assert_eq!(c.budget_2250, 0, "50ms → 2 turns 恰耗尽");
    assert_eq!(game_ticks(&h.events), 10);
}

/// T12 常量自洽（位精确钉值=E-0231 增补段 raw e0231i/i2）。
#[test]
fn t12_constants_bit_exact() {
    let want: [u32; 7] = [
        0x3E80_0000,
        0x3ECC_CCCD,
        0x3F2B_851F,
        0x3F80_0000,
        0x3FC0_0000,
        0x4020_0000,
        0x4080_0000,
    ];
    assert_eq!(
        worldclock::SPEED_TABLE
            .iter()
            .map(|f| f.to_bits())
            .collect::<Vec<_>>(),
        want
    );
    assert_eq!(worldclock::RATE_TABLE, [3, 4, 5]);
    assert_eq!(worldclock::PAYLOAD_SCALE.to_bits(), 0x3A83_126F);
    assert_eq!(worldclock::TURN_MS, 25);
    assert_eq!(worldclock::BUDGET_CAP, 4000);
    assert_eq!(worldclock::WATCHDOG_MS, 200);
    assert_eq!(worldclock::SUB_COUNTER_MOD, 250);
    assert_eq!(worldclock::va::FN_CLOCK_PUMP, 0x6f30ff00);
    assert_eq!(worldclock::va::SPEED_TABLE, 0x6f987f14);
    assert_eq!(worldclock::va::RATE_TABLE, 0x6fb69460);
    assert_eq!(worldclock::va::ABS_PARTNER_TABLE, 0x6f9517c0);
    assert_eq!(worldclock::va::PAYLOAD_SCALE, 0x6f956678);
    assert_eq!(worldclock::va::GAME_TICK_PAYLOAD_GLOBAL, 0x6fbe56e0);
    assert_eq!(worldclock::field::STATE, 0x278);
    assert_eq!(worldclock::field::BUDGET, 0x2250);
    assert_eq!(worldclock::field::GAME_MS, 0x1c70);
    assert_eq!(worldclock::key::GAME_TICK, 0x40090092);
}

/// T13 速率档写方 FUN_6f30f6e0（体=e0231a raw）：min(ECX,2) clamp+恒等掩码+
/// [0x22a8]=idx、[0x22ac]=|速率表[idx]|/5.0（f64 除收窄）。
#[test]
fn t13_set_rate_tier() {
    let mk = |ecx: u32| {
        let mut c = WorldClock::default();
        set_rate_tier(&mut c, ecx);
        c
    };
    let c = mk(0);
    assert_eq!(c.rate_idx_22a8, 0);
    assert_eq!(
        c.rate_scale_22ac.to_bits(),
        ((3.0f64 / 5.0) as f32).to_bits()
    );
    let c = mk(1);
    assert_eq!(c.rate_idx_22a8, 1);
    assert_eq!(c.rate_scale_22ac, 0.8);
    let c = mk(7); // clamp 2
    assert_eq!(c.rate_idx_22a8, 2);
    assert_eq!(c.rate_scale_22ac, 1.0);
    assert_eq!(worldclock::field::RATE_SCALE, 0x22ac);
}

/// T14 0x1c→GameState 4 来源契约＋走时门输入域误配（E-0342 增补 D/R665 写码契约表）。
///
/// 原版 PLAYING(4) 唯一生产上游＝NetClient 全员装载链（`6f859e60` 全员
/// `[rec+0x80]&1`→`6f850780`→EvtSched 槽 0x18→`6f30b8c0`→`6f30b940(0x1c)`
/// →`6f310900`→`6f312740(4)`；非 `env+0x614` 流路）。缺 0x1c 的 0..3 态
/// 与越界误配 7 态均不得派发 GameTick / 推进 game_ms；仅 4 态门开。
#[test]
fn t14_game_ready_gate_source_contract_and_state_mismatches() {
    const PLAYING: i32 = 4;
    assert_eq!(worldclock::STATE_PLAYING, PLAYING);

    // 误配域：缺 0x1c（0..3）与负值——走时门早退，时间戳/预算/游戏 ms/事件零变。
    for st in [i32::MIN, -1, 0, 1, 2, 3] {
        let mut c = running();
        c.state_0278 = st;
        let mut h = RecHost::default();
        assert!(advance(&mut c, &mut h, 100));
        assert_eq!(c.prev_ts_224c, 0, "state={st}: 走时门早退");
        assert_eq!(c.budget_2250, 0, "state={st}: 预算不累");
        assert_eq!(c.game_ms_1c70, 0, "state={st}: 游戏 ms 不增");
        assert!(
            h.events.iter().all(|e| !matches!(
                e,
                ClockEvent::GameTick { .. } | ClockEvent::IdleTick { .. }
            )),
            "state={st}: 无走时 tick"
        );
    }

    // 越界误配态 7：过门域分支但非 PLAYING/PAUSING——不派发 GameTick、game_ms 不增。
    let mut c = running();
    c.state_0278 = 7;
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 100);
    assert_eq!(c.game_ms_1c70, 0, "state=7: 游戏 ms 不增");
    assert_eq!(game_ticks(&h.events), 0, "state=7: 无 GameTick");

    // 正配：PLAYING=4 门开 → 100ms = 4 turn × 5 子步 = 20 GameTick，game_ms=100。
    let mut c = running();
    let mut h = RecHost::default();
    advance(&mut c, &mut h, 100);
    assert_eq!(c.game_ms_1c70, 100);
    assert_eq!(game_ticks(&h.events), 20);
}
