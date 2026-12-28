//! WSIM 池域 (l) 伴队 → tick 域执行位接线验收（TICK-HOOK-W 纯消费写码窗，
//! 2026-12-12；零 REA job、零新 E-ID、零 War3.exe 启动/attach、
//! 零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV4·R230）」§WS12（泵
//! `FUN_6f02eef0` 699B／三中继壳／walker 族体／三 (l) 队身份表）＋§WS10
//! （七队列×走查宿主全景）＋§WS3（四族 walk/步进/fire 有序表）；族对体级定谳
//! ＝WS20（`0x6f034f90` 族1／`0x6f034fd0` 族3／`0x6f035010` 族2 四体字节同构）；
//! 泵产品面＝`world_sim_sub::async_idle::AsyncIdlePump`（R231 WSIM-W2）；
//! 本刀接线面＝`script_runtime::tick_exec::pool_fire`。期望值一律**机械
//! 取自在档常量表**（不手抄数值），钉值机械引用／消费窗零 REA job。
//!
//! 断言面：①lane→族执行位 join 三源逐值（[`pool_lane_exec`] 对
//! [`WS12_LANE_BODIES`]×[`WS3_FIRE_CHAIN`]×[`WS10_QUEUE_WALK_HOSTS`]×
//! [`FIRE_GATE_FAMILIES`]×[`TIMER_FAMILY_PAIRS`]）②handler 门 `[CGameUI+0x258]`
//! 拦截＝零泵步零边 ③池域 fire→tick 域记录＋journal 边（族2(l)/族3(l) 带
//! '(l)' 队身份）④族1(l) 零派发（跨队 seq 不许误配）⑤量子趟/尾段趟序
//! ⑥GameTick 泵不跨驱 (l) 队（两个时钟事件分立）⑦lane 暂停位直通。

use war3::script_runtime::compiler as compiler226;

use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::tick_exec::{
    pool_lane_exec, PoolFireExec, TickExecDomain, TriggerJournalOp, ASYNC_IDLE_L_QUEUE_ROWS,
    FAMILY_PAIR_ROW, POOL_FAMILY1_L_TARGET_DOMAIN_UNWIRED, POOL_LANE_FAMILY,
};
use war3::tick_consumers::{
    FamilyCallback, TimerNode, TIMER_FAMILY_PAIRS, WS10_MAIN_QUEUE_ROW_BY_FAMILY,
    WS10_QUEUE_WALK_HOSTS, WS3_FIRE_CHAIN,
};
use war3::world_runtime::world_sim_sub::async_idle::{AsyncIdlePumpInput, WS12_LANE_BODIES};
use war3::world_runtime::world_sim_sub::request_queue::FIRE_GATE_FAMILIES;

/// (l) 队 fire 节点（使能位 bit0 置、非周期、非分层——形状最小面）。
fn lane_node(due: f32, seq: u32) -> TimerNode {
    TimerNode {
        due_04: due,
        flags_010: 0,
        enabled_012: 1,
        seq_014: seq,
        callback: FamilyCallback::VtSlot18,
        period: 0.0,
        tier: None,
    }
}

/// 默认供给：门开、dt=10、量子推进量 5（两轮量子：钟 0→5→10）、三 lane 无条件。
fn pump_input() -> AsyncIdlePumpInput {
    AsyncIdlePumpInput {
        gate_mgr_3c_open: true,
        dt: 10.0,
        epoch_clock_advance: Some(5.0),
        lane_paused: [false; 3],
        lane_src_048: [0.0; 3],
    }
}

fn compile226(src: &str) -> compiler226::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    out
}

/// 装配（所有权件——program 租借形，jass_tick_exec 同构）。
struct Assembled226<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled226<'_> {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

fn assemble226(out: &compiler226::CompileOutput) -> Assembled226<'_> {
    let loaded =
        war3::jass::stream::load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned())
            .expect("装载遍");
    Assembled226 {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

/// lane→族执行位 join 三源逐值：walker 是族身份体、队列是 ECX 选择（§WS12
/// 定谳）⇒ (l) 队 fire 走同族弹环/同族 fire 门/同族派发槽；队身份取 §WS10
/// (l) 行（主队行+1）。
#[test]
fn h1_lane_exec_join_locked() {
    for lane in 0..POOL_LANE_FAMILY.len() {
        let exec = pool_lane_exec(lane).expect("lane0..2 恒有执行位");
        let family = POOL_LANE_FAMILY[lane] as usize;
        assert_eq!(exec.lane, lane as u8);
        assert_eq!(exec.family, family as u8);

        // ① 走查壳/walker/弹环/重基列＝WS12 同 lane 行。
        let (shell, walker, pop_loop, rebase, offset) = WS12_LANE_BODIES[lane];
        assert_eq!(
            (
                exec.walk_shell,
                exec.walker,
                exec.pop_loop,
                exec.rebase_body
            ),
            (shell, walker, pop_loop, rebase),
            "lane{lane} WS12 四列 join"
        );
        assert_eq!(exec.queue_offset, offset, "lane{lane} 队槽 join");

        // ② walker＝同族步进体、shell＝同族走查壳（WS3 族身份）。
        let (w_shell, w_step, w_fire) = WS3_FIRE_CHAIN[family];
        assert_eq!(
            (exec.walk_shell, exec.walker, exec.fire_body),
            (w_shell, w_step, w_fire),
            "lane{lane}=族{family} 三步锚 join（walker 族身份体）"
        );

        // ③ 弹环/重插臂/派发 vt 偏移＝FIRE_GATE_FAMILIES 同族行；fire 门＝同族。
        let gate = FIRE_GATE_FAMILIES[family];
        assert_eq!(exec.pop_loop, gate.pop_loop, "lane{lane} 弹环同族");
        assert_eq!(exec.rearm_arm, gate.reinsert_arm, "lane{lane} 重插臂同族");
        assert_eq!(exec.fire_gate, gate.fire_gate, "lane{lane} fire 门同族");
        assert_eq!(exec.fire_body, gate.fire_gate, "族 fire 体＝fire 门址");
        assert_eq!(
            exec.vt_dispatch_offset, gate.vt_dispatch_offset,
            "lane{lane} 派发槽同族"
        );

        // ④ 重基体＝TIMER_FAMILY_PAIRS 表（非族序排布——FAMILY_PAIR_ROW 映射）。
        let (_, pair_rebase) = TIMER_FAMILY_PAIRS[FAMILY_PAIR_ROW[family]];
        assert_eq!(exec.rebase_body, pair_rebase, "lane{lane} 重基体 join");

        // ⑤ 队身份＝WS10 (l) 行（＝主队行+1）。
        let row = ASYNC_IDLE_L_QUEUE_ROWS[lane];
        assert_eq!(row, WS10_MAIN_QUEUE_ROW_BY_FAMILY[family] + 1);
        let (name, slot, host) = WS10_QUEUE_WALK_HOSTS[row];
        assert_eq!((exec.queue_name, exec.queue_offset), (name, slot));
        assert!(name.contains("(l)"), "lane{lane} 队名带 (l)");
        assert!(host.contains("FUN_6f02eef0"), "lane{lane} 走查宿主＝泵");
        assert!(!exec.queue_name.is_empty());
    }
    assert!(pool_lane_exec(3).is_none(), "族4 无 (l) 伴队");
}

/// 族1(l)＝分发站同槽（`vt+0xc`），族2(l)/族3(l)＝`vt+0x48`；派发槽值机械
/// 取自在档表（0x0c/0x48）——本域只承载身份、不产生执行结论。
#[test]
fn h2_exec_shapes_per_lane() {
    assert_eq!(
        pool_lane_exec(0).map(|e| e.exec),
        Some(PoolFireExec::DispatchStation)
    );
    assert_eq!(
        pool_lane_exec(0).map(|e| e.vt_dispatch_offset),
        Some(0x0c),
        "族1 槽3"
    );
    for lane in [1usize, 2] {
        let exec = pool_lane_exec(lane).expect("lane 在档");
        assert_eq!(exec.exec, PoolFireExec::VtSlot48, "lane{lane} 槽18");
        assert_eq!(exec.vt_dispatch_offset, 0x48, "族2/3 槽18");
    }
    assert!(POOL_FAMILY1_L_TARGET_DOMAIN_UNWIRED.contains("no dispatch"));
}

/// handler 门 `[CGameUI+0x258]==0` 拦截＝泵零步进、零记录、零 journal 边
/// （域状态不动——与 `on_game_tick` 门关早退同形）。
#[test]
fn h3_258_gate_closed_zero_pump() {
    let mut domain = TickExecDomain::new();
    domain
        .core
        .async_idle_pump
        .lanes
        .insert(0, lane_node(1.0, 7));
    let before = domain.core.async_idle_pump.clone();
    let r = domain.on_async_idle_pump(false, pump_input());
    assert!(!r.cgameui_258_zero);
    assert!(r.fires.is_empty());
    assert_eq!(r.pump, Default::default(), "泵零步进");
    assert_eq!(
        domain.core.async_idle_pump, before,
        "泵域状态不动（节点未弹）"
    );
    assert!(domain.core.trigger_journal().is_empty(), "零 journal 边");
}

/// 池域 fire→tick 域执行位：三 (l) 队各一到期节点→记录逐字段（lane/族/队
/// 身份/fire 体/到期事实）＋journal `TimerFire`×3＋`FamilyDispatch`×2（族2(l)/
/// 族3(l) 带 '(l)' 队身份；族1(l) 无该边＝分发站面见 h5）。
#[test]
fn h4_pool_fire_records_and_journal() {
    let mut domain = TickExecDomain::new();
    for lane in 0..3usize {
        domain
            .core
            .async_idle_pump
            .lanes
            .insert(lane, lane_node(5.0, 70 + lane as u32));
    }
    let r = domain.on_async_idle_pump(true, pump_input());
    assert!(r.cgameui_258_zero);
    assert!(!r.pump.gate_blocked && !r.pump.quantum_advance_pending);
    assert_eq!(r.pump.quantum_walks.len(), 2, "钟 0→5→10 两轮量子");
    assert_eq!(r.fires.len(), 3, "三 (l) 队各一 fire");

    for (i, fire) in r.fires.iter().enumerate() {
        let exec = pool_lane_exec(i).expect("lane 在档");
        assert_eq!(fire.lane, exec.lane);
        assert_eq!(fire.family, exec.family);
        assert_eq!(fire.exec, exec.exec);
        assert_eq!(
            (fire.queue_name, fire.queue_offset),
            (exec.queue_name, exec.queue_offset),
            "记录队身份＝§WS10 (l) 行（主队/伴队由此列可分）"
        );
        assert_eq!(fire.fire_body, WS3_FIRE_CHAIN[i].2);
        assert_eq!(fire.node_seq, 70 + i as u32, "本队序号域原样");
        assert_eq!(fire.due, 5.0);
        assert!(
            !fire.rearmed && fire.freed_to_freelist,
            "非周期单发＝重臂否＋入自由链（fire_one 非周期支）"
        );
    }

    // journal：族 fire 边三（族序）＋派发执行位边两（族2/3 槽18，族1 无）。
    let mut timer_fires = Vec::new();
    let mut dispatch = Vec::new();
    for e in domain.core.trigger_journal() {
        match &e.op {
            TriggerJournalOp::TimerFire {
                family,
                node_seq,
                due,
                rearmed,
                freed,
            } => {
                assert_eq!(*due, 5.0);
                assert!(!*rearmed && *freed, "非周期单发入自由链");
                timer_fires.push((*family, *node_seq));
            }
            TriggerJournalOp::FamilyDispatch {
                family,
                walk_shell,
                step_body,
                fire_body,
                queue_name,
                queue_offset,
                shape: _,
            } => {
                let f = *family as usize;
                let exec = pool_lane_exec(f).expect("lane 在档");
                assert_eq!((*walk_shell, *step_body, *fire_body), WS3_FIRE_CHAIN[f]);
                assert_eq!(
                    (*queue_name, *queue_offset),
                    (exec.queue_name, exec.queue_offset)
                );
                assert_eq!(*queue_offset, exec.queue_offset);
                dispatch.push(*family);
            }
            other => panic!("(l) 队 fire 不应产生其它边：{other:?}"),
        }
    }
    assert_eq!(timer_fires, vec![(0, 70), (1, 71), (2, 72)]);
    assert_eq!(dispatch, vec![1, 2], "仅族2(l)/族3(l) 有派发槽边");
}

/// 族1(l) **零派发**：分发站点火目标域＝每队 seq→订阅者（引擎序号计数器在
/// 队列对象内），产品订阅表是主队单表——(l) 队 fire 只落到期边，不许产生
/// `Dispatched`/`ActionRun`/`TimerHandlerRun` 边（跨队 seq 撞值＝证据不支持
/// 的误配，禁伪造）。
#[test]
fn h5_family1_lane_zero_dispatch() {
    let mut domain = TickExecDomain::new();
    domain
        .core
        .async_idle_pump
        .lanes
        .insert(0, lane_node(5.0, 7));
    let r = domain.on_async_idle_pump(true, pump_input());
    assert_eq!(r.fires.len(), 1);
    assert_eq!(r.fires[0].exec, PoolFireExec::DispatchStation);
    assert_eq!(r.fires[0].family, 0);
    for e in domain.core.trigger_journal() {
        match &e.op {
            TriggerJournalOp::TimerFire { family, .. } => assert_eq!(*family, 0),
            other => panic!("族1(l) 只应有 TimerFire 边，实际：{other:?}"),
        }
    }
}

/// 量子趟与尾段趟序：钟已在 dt 上（量子循环 0 轮）时只剩尾段趟——fire 仍
/// 落记录与边（尾段 dt 主域，§WS12 泵形）。
#[test]
fn h6_tail_phase_drives_fires() {
    let mut domain = TickExecDomain::new();
    domain.core.async_idle_pump.epoch_clock_6fbb82d4 = 10.0;
    domain
        .core
        .async_idle_pump
        .lanes
        .insert(1, lane_node(9.0, 33));
    let r = domain.on_async_idle_pump(true, pump_input());
    assert_eq!(r.pump.quantum_walks.len(), 0, "钟==dt 不进量子循环");
    assert!(r.pump.quantum_walks.is_empty());
    assert_eq!(r.fires.len(), 1);
    assert_eq!((r.fires[0].lane, r.fires[0].family), (1, 1));
    assert_eq!(r.fires[0].node_seq, 33);
}

/// lane 暂停位直通（`[队+0x4c]&1` 读数供给）：暂停 lane 零 fire、同帧其它
/// lane 照走（步进核暂停支零弹零重基）。
#[test]
fn h7_lane_pause_is_per_lane() {
    let mut domain = TickExecDomain::new();
    for lane in 0..3usize {
        domain
            .core
            .async_idle_pump
            .lanes
            .insert(lane, lane_node(5.0, 10 + lane as u32));
    }
    let mut input = pump_input();
    input.lane_paused = [false, true, false];
    // 暂停 lane 的节点留堆：换值源/d t 不变也不该被弹。
    let r = domain.on_async_idle_pump(true, input);
    let lanes: Vec<u8> = r.fires.iter().map(|f| f.lane).collect();
    assert_eq!(lanes, vec![0, 2], "仅 lane0/lane2 fire");
    assert_eq!(
        domain.core.async_idle_pump.lanes.families[1].heap.len(),
        1,
        "暂停 lane 节点未弹（步进核暂停支零步进）"
    );
}

/// 两个时钟事件分立：GameTick 泵（`on_game_tick`）**不**跨驱 (l) 队泵——
/// (l) 队只在 AsyncIdle handler 链上走（E-0231 事实G/L：GameTick 门体
/// `FUN_6f02efc0` 只走四主队；泵 `FUN_6f02eef0` 的走查宿主是 AsyncIdle）。
#[test]
fn h8_game_tick_does_not_drive_pool_pump() {
    let src = "function noop takes nothing returns nothing\nendfunction\n";
    let out = compile226(src);
    let asm = assemble226(&out);
    let program = asm.program();
    let mut domain = TickExecDomain::new();
    domain
        .core
        .async_idle_pump
        .lanes
        .insert(0, lane_node(5.0, 7));
    let before = domain.core.async_idle_pump.clone();
    let report = domain.on_game_tick(&program, true, false, 10.0);
    assert!(report.fires.is_empty(), "主队四族无节点＝零 fire");
    assert_eq!(
        domain.core.async_idle_pump, before,
        "GameTick 泵不动 (l) 队（两时钟事件各持一域）"
    );
    assert!(
        domain
            .core
            .trigger_journal()
            .iter()
            .all(|e| matches!(e.op, TriggerJournalOp::Tick { .. })),
        "GameTick 帧只落 Tick 入口边"
    );
}
