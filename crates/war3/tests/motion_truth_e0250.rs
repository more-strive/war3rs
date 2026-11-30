//! E-0250 增补四「落码契约 C1..C10」消费验收（B2 写码窗，2026-11-26；纯消费
//! 零新 job）。
//!
//! 证据＝`docs/evidence/e0250.md` 增补四（事实U..Y）＋判读摘要
//! `evidence/summaries/e0250e-cells-dispatch.txt`；asm 权威＝
//! `evidence/summaries/e0250e-bodies-asm.txt`。V-C1..V-C10 与供给层向量的期望
//! 值出自契约节「落码契约」与摘要七节；acos 核的独立 oracle（只照 asm 写的
//! 位级模型，抽样逐位对拍）见 `motion_angle` 模块内测试。
//!
//! 勘正候选（asm 权威，写码照 asm）：C5 三连写的是 provider 的
//! +0x88/+0xc4/+0xc8（非 comp）；ce30 非冲零支在 `cap≤零元` 时**清**节点
//! bit29（摘要只记了置位一支）。
//!
//! 产品承载注记：`FUN_6f773bf0` 实参装配（五连 ÷2⁵ 缩放＋宿主原点减）只转录
//! 于 `motion_supply::dispatch_plan`；链仍以世界单位显式供给直入（E-0284 G1
//! 既定口径）——链级向量因此用世界单位坐标。
//!
//! 2026-11-30（E-0250 增补五消费，B4 写码窗）：地图域钳制改按 asm
//! `FUN_6f02f150`（每轴 `clamp(v, 下界, 上界−余量)`，C11）；ce30 超限支写缩放后
//! 速度（C15）；vt+0x48 第二支不以 `[entry+0x1c]` 为对象指针（C16）——三处的
//! 旧期望是 R35 的读法／未闭承载，随契约改。
//!
//! **适用范围**（增补五事实 AD，勘正候选 15）：本文件对拍的步进核与 0xd019c
//! 到期链＝弹道／驱动体的运动步进，不是引擎单位行走的还原口径。

use war3::world_runtime::motion_chain::{
    map_domain_clamp, MotionChainCells, MotionChainRow, UnitCommandRuntime,
};
use war3::world_runtime::motion_dispatch::{
    prestep_f9d0, reset_station_vt0c, state_4f0, vt48_dispatch, ListenerRecord, PrestepOutcome,
    Vt48Outcome, COMP_FLAG_RESET_MARK, COMP_FLAG_STATE, COMP_VFTABLE, COMP_VT_48,
    ENTRY_FLAG_IN_HEAP, ENTRY_FLAG_SUPPRESS, FN_DISPATCH_COMP, FN_REINSERT_COMP, KEY_FOLLOW_UP_EJP,
};
use war3::world_runtime::motion_exec::{
    apply_step, clamp_step, dispatch_outcome, pump_due_batches, step_compose, ApplyArgs, ApplyStep,
    ClockNode, DispatchOutcome, EntrySlot, MotionCells, MotionComp, MotionProvider, MotionQueue,
    PumpStep, QueueEntry, FLUSH_EPS,
};
use war3::world_runtime::motion_provider::{AccelOutcome, NODE_FLAG_BIT29};
use war3::world_runtime::motion_scale::scale_to_cap;
use war3::world_runtime::motion_supply::{
    bind_target_6b8b20, bounce_target_4aa0, bounce_update_route, closer_wins_6b3750,
    comp_of_sub_773b90, deferred_cb_arg, dispatch_plan, enum_query_scan, loader_cb_arg,
    mixed_speed, order_record_44150, wrapper_valid_667a80, BindOutcome, BounceUpdateRoute,
    ClosestCandidate, CompSourceView, DispatchInputs, DispatchPlan, EnumQueryRecord, Fba0Args,
    Fde0Call, ResolvedView, AGILE_TAG,
};
use war3::world_runtime::motion_values::{
    thunk_float, thunk_step_gate, CELL_CAP_SUBTRAHEND_BITS, CELL_MAP_MARGIN_BITS, CELL_P4_BITS,
    CELL_QUANTUM_BITS, CELL_STEP_GATE_BITS, CELL_TAIL_WINDOW_BITS, CELL_ZERO_CELL_BITS,
    FLT_MAX_CELL_BITS, IEEE_0_01F_BITS, INIT_SLOTS, INIT_TERM_TABLE_BEGIN, INIT_TERM_TABLE_END,
    INIT_THUNKS, SNAP_EPS_BITS, WALKER_TOL_BITS,
};
use war3::world_runtime::softfloat::{soft_add, soft_mul, soft_sub};
use war3::world_runtime::unit_orders::{UnitOrderMasks, ORDER_MOVE};

const ZERO_NODE: ClockNode = ClockNode {
    anchor: 0.0,
    anchor_frame: 0,
    rate: 0.0,
};

fn flt_max() -> f32 {
    f32::from_bits(FLT_MAX_CELL_BITS)
}

fn approx(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() < eps
}

// ===== C1 cell 静态初值 =====

/// V-C1：七位型逐一相等＝各初始化器 thunk 的写入值；thunk 体复现；thunk 落在
/// `_initterm` 表内。
#[test]
fn c1_cell_static_init_bits() {
    let m = MotionCells::default();
    assert_eq!(m.zero_cell.to_bits(), CELL_ZERO_CELL_BITS, "Float(0)");
    assert_eq!(m.step_gate.to_bits(), CELL_STEP_GATE_BITS, "软除(1,100)");
    assert_eq!(m.tail_window.to_bits(), CELL_TAIL_WINDOW_BITS, "Float(−4)");
    assert_eq!(
        m.cap_subtrahend.to_bits(),
        CELL_CAP_SUBTRAHEND_BITS,
        "Float(1)"
    );
    assert_eq!(m.quantum.to_bits(), CELL_QUANTUM_BITS, "Float(299)");
    let c = MotionChainCells::default();
    assert_eq!(c.map_margin.to_bits(), CELL_MAP_MARGIN_BITS, "Float(32)");
    assert_eq!(c.p4.to_bits(), CELL_P4_BITS, "Float(60)");
    // 步进门乘子≠IEEE 0.01f（高 1 ulp）。
    assert_ne!(CELL_STEP_GATE_BITS, IEEE_0_01F_BITS);
    assert_eq!(CELL_STEP_GATE_BITS, IEEE_0_01F_BITS + 1);
    // thunk 体复现：Float(int) 构造器 FUN_6f053b90、软除 FUN_6f052af0。
    assert_eq!(thunk_float(0x12b).to_bits(), CELL_QUANTUM_BITS);
    assert_eq!(thunk_float(0x20).to_bits(), CELL_MAP_MARGIN_BITS);
    assert_eq!(thunk_float(0x3c).to_bits(), CELL_P4_BITS);
    assert_eq!(thunk_float(1).to_bits(), CELL_CAP_SUBTRAHEND_BITS);
    assert_eq!(thunk_float(-4).to_bits(), CELL_TAIL_WINDOW_BITS);
    assert_eq!(thunk_float(0).to_bits(), CELL_ZERO_CELL_BITS);
    assert_eq!(thunk_step_gate().to_bits(), CELL_STEP_GATE_BITS);
    // 七 thunk 的指针槽均在初始化器函数指针表 [0x6f94eb54,0x6f950a94) 内；
    // 表内序号（0 基）＝2000−机器产物「自本项向后含 N 项」
    // （e0250e-cells-scan.txt）：1971/1970/1946/1944/1915/1739/1738。
    // 注：判读表把 *p4 记作序号 55——按其指针槽 0x6f94ec34 应为 56（勘正候选）。
    let expected_index = [29u32, 30, 54, 56, 85, 261, 262];
    for ((slot, thunk), index) in INIT_SLOTS.iter().zip(INIT_THUNKS).zip(expected_index) {
        assert!(
            INIT_TERM_TABLE_BEGIN <= *slot && *slot < INIT_TERM_TABLE_END,
            "指针槽 {slot:#010x} 不在 _initterm 表内"
        );
        assert_eq!(
            (slot - INIT_TERM_TABLE_BEGIN) / 4,
            index,
            "thunk {thunk:#010x} 的表内序号"
        );
    }
}

/// V-C1b：步进门 2 的 1 ulp 决定可达门——引擎乘子→零臂；IEEE 0.01f→非零臂。
/// 中间位型对拍产品软乘：`g2=0x452A4D71／0x452A4D70`、`d2=0x452A4D70`。
#[test]
fn c1b_step_gate_one_ulp_decides_reach_gate() {
    let cells = MotionCells::default();
    let d2 = soft_add(soft_mul(52.2, 52.2), soft_mul(0.0, 0.0));
    assert_eq!(d2.to_bits(), 0x452a_4d70, "dist² 对拍");
    let speed_sq = soft_mul(522.0, 522.0);
    let g_engine = soft_mul(speed_sq, cells.step_gate);
    let g_ieee = soft_mul(speed_sq, f32::from_bits(IEEE_0_01F_BITS));
    assert_eq!(g_engine.to_bits(), 0x452a_4d71, "引擎乘子的 speed²·gate");
    assert_eq!(g_ieee.to_bits(), 0x452a_4d70, "IEEE 0.01f 的 speed²·gate");
    assert!(
        step_compose([52.2, 0.0, 0.0], 522.0, 1.0, &cells).zero_arm,
        "g2>d2 → 零臂"
    );
    let ieee = MotionCells {
        step_gate: f32::from_bits(IEEE_0_01F_BITS),
        ..cells
    };
    assert!(
        !step_compose([52.2, 0.0, 0.0], 522.0, 1.0, &ieee).zero_arm,
        "g2==d2 → 严格大于不成立 → 主臂"
    );
}

/// V-C1c：尾乘窗静态初值 −4——`OUT_A≈{−20,+20}`（t=−4·p5；旧缺省 0 给
/// {0,0}）。契约记 `{−20.0,+20.0}` 是理想值：[0]=t·speed·inv 经软开方与 rcp
/// 插值，产品给 −19.999733（同既有 `step_compose` 测试的 1e-3 容差口径）；
/// [1]=dz·inv−t·speed 精确。
#[test]
fn c1c_out_a_uses_tail_window() {
    let cells = MotionCells::default();
    let s = step_compose([3.0, 4.0, 0.0], 5.0, 1.0, &cells);
    assert!(!s.zero_arm);
    assert!(approx(s.out_a[0], -20.0, 1e-3), "OUT_A[0]={}", s.out_a[0]);
    assert_eq!(s.out_a[1], 20.0);
    let old = MotionCells {
        tail_window: 0.0,
        ..cells
    };
    assert_eq!(
        step_compose([3.0, 4.0, 0.0], 5.0, 1.0, &old).out_a,
        [0.0, 0.0]
    );
}

/// V-C1d：泵步长 299——t=300→量子 1 轮＋尾段 1.0；t=200→零量子轮。
#[test]
fn c1d_pump_quantum_rounds() {
    let cells = MotionCells::default();
    let j = pump_due_batches(0, 300.0, &cells, &mut []);
    assert_eq!(
        j,
        vec![
            PumpStep::QuantumRound(vec![]),
            PumpStep::TailRemainder(vec![])
        ],
        "300>299 切一轮，余 1.0 走尾段"
    );
    let j = pump_due_batches(0, 200.0, &cells, &mut []);
    assert_eq!(j, vec![PumpStep::TailRemainder(vec![])]);
    let j = pump_due_batches(0, 299.0, &cells, &mut []);
    assert_eq!(j, vec![PumpStep::TailRemainder(vec![])], "t==quantum 不切");
}

/// V-C1e：夹取减数 1.0——`clamp_step(5, next_due=3)`=2.0；p4=60 不夹。
#[test]
fn c1e_clamp_subtracts_cap_subtrahend() {
    let cells = MotionCells::default();
    let p4 = f32::from_bits(CELL_P4_BITS);
    assert_eq!(clamp_step(5.0, 3.0, &cells, p4), 2.0);
    assert_eq!(clamp_step(5.0, 10.0, &cells, p4), 5.0);
    assert_eq!(clamp_step(70.0, f32::MAX, &cells, p4), p4, "第二层 p4=60");
}

// ===== C2 常量勘正 =====

/// V-C2：walker 冲零容差 8e-7（旧 2.133e-6）；吸附阈 0.001（旧 9.7656e-4）。
#[test]
fn c2_walker_tolerance_and_snap_epsilon() {
    let cells = MotionCells::default();
    assert_eq!(WALKER_TOL_BITS, 0x3556_bf95);
    assert_eq!(SNAP_EPS_BITS, 0x3a83_126f);
    let tol = f32::from_bits(WALKER_TOL_BITS);
    let ulp1 = 1.192_092_9e-7;
    assert!(
        tol > 5.0 * ulp1 && tol < 8.0 * ulp1,
        "8.00000009e-07 落在 5..8 ulp 间"
    );
    // due=1.0、carry=5 ulp（5.96e-7）<8e-7 → 冲零。
    let mut q = MotionQueue::default();
    q.re_arm(None, 42, 1.0);
    assert_eq!(
        q.walk(f32::from_bits(1.0f32.to_bits() + 5), &cells).len(),
        1
    );
    assert_eq!(q.last, cells.zero_cell, "carry=5ulp 冲零");
    // carry=8 ulp（9.54e-7）>8e-7 → 保留（旧容差 2.133e-6 会冲零）。
    let mut q = MotionQueue::default();
    q.re_arm(None, 42, 1.0);
    q.walk(f32::from_bits(1.0f32.to_bits() + 8), &cells);
    assert_eq!(q.last.to_bits(), 0x3580_0000, "carry=8ulp=2^-20 保留");

    // 吸附：dist=1 ⇒ |v|≈speed；9.9e-4 → 吸附（旧阈 9.7656e-4 不吸附）。
    let snap = |speed: f32| {
        let mut comp = MotionComp::default();
        let mut prov = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
        let mut queue = MotionQueue::default();
        let args = ApplyArgs {
            opx: 0.0,
            speed,
            target: [1.0, 0.0, 0.0],
            p4: flt_max(),
            p5: 1.0,
            comp_id: 1,
        };
        let out = apply_step(&mut comp, &mut prov, &mut queue, &ZERO_NODE, &args, &cells);
        (out.snapped, comp.v_magnitude)
    };
    let (s1, mag1) = snap(9.9e-4);
    assert!(s1, "|v|={mag1:e} < 1e-3 → 吸附");
    assert!(mag1 > 9.7656e-4, "旧阈 9.7656e-4 下不吸附：|v|={mag1:e}");
    let (s2, mag2) = snap(1.05e-3);
    assert!(!s2, "|v|={mag2:e} ≥ 1e-3 → 不吸附");
}

// ===== C4 ce30 全式 / C5 三连 =====

/// V-C4：增量→v²→冲零支（清速＋节点 bit29 清）／非冲零（bit29 随 cap）／
/// 超限缩放（增补五 C15：`FUN_6f10c3c0` 写缩放后速度）／flag 通知。
#[test]
fn c4_ce30_full_formula() {
    let cells = MotionCells::default();
    // 冲零支：delta=−v → v²=0 → vel={零元}、节点 bit29 清、flag=1 记 vt+0x50。
    let mut p = MotionProvider::new(0.0, 0, [1.0, 2.0], [3.0, 4.0]);
    p.cap_88 = flt_max();
    p.node_flags_40 = NODE_FLAG_BIT29;
    assert_eq!(
        p.accel_increment([-3.0, -4.0], true, &cells),
        AccelOutcome::FlushedToZero
    );
    assert_eq!(p.vel, [cells.zero_cell; 2]);
    assert_eq!(p.node_flags_40 & NODE_FLAG_BIT29, 0);
    assert_eq!(p.vt50_notify_count, 1);
    assert_eq!(p.pos, [1.0, 2.0], "ce30 不写位置");
    // 非冲零、cap>零元 → bit29 置；flag=0 不通知。
    assert_eq!(
        p.accel_increment([1.0, 0.0], false, &cells),
        AccelOutcome::WithinCap
    );
    assert_eq!(p.node_flags_40, NODE_FLAG_BIT29);
    assert_eq!(p.vt50_notify_count, 1);
    // 非冲零、cap≤零元 且速度非零 → speed>cap 入缩放支（C15）：k=0·rcp(·)=0 →
    // 速度缩到零；旗位照写：bit29 清（asm 0x6f10cf1d `jbe 0x6f10cecc`）。
    p.cap_88 = cells.zero_cell;
    p.node_flags_40 = NODE_FLAG_BIT29;
    assert_eq!(
        p.accel_increment([0.5, 0.0], false, &cells),
        AccelOutcome::ScaledToCap
    );
    assert_eq!(p.vel, [cells.zero_cell; 2], "cap=零元：缩放后速度＝零");
    assert_eq!(p.node_flags_40, 0, "cap≤零元→清 bit29");
    // 超限：speed>cap → FUN_6f10c3c0：v'=v·(cap·rcp(|v|))，与缩放支位级相等。
    p.cap_88 = 1.0;
    assert_eq!(
        p.accel_increment([5.0, 0.0], false, &cells),
        AccelOutcome::ScaledToCap
    );
    assert_eq!(
        p.vel.map(f32::to_bits),
        scale_to_cap([5.0, 0.0], 1.0).scaled.map(f32::to_bits),
        "缩放后速度"
    );
    assert_eq!(p.node_flags_40, NODE_FLAG_BIT29, "cap>零元 → bit29 置");
    // bf30＝先再锚定（仿射写行、无通知位）再 ce30。
    let mut q = MotionProvider::new(0.0, 0, [10.0, 20.0], [0.0, 0.0]);
    q.cap_88 = flt_max();
    let (out, base) = q.reanchor_accel([2.0, -1.0], false, &ZERO_NODE, &cells);
    assert_eq!(out, AccelOutcome::WithinCap);
    assert_eq!(base, [10.0, 20.0]);
    assert_eq!(q.writes.len(), 1);
    assert!(!q.writes[0].notified);
    assert_eq!(q.vel, [2.0, -1.0]);
    // 6c690：[prov+0x88]=cap；|v|>cap → bf30({零元,零元},0)＝再锚定＋零增量
    // ce30——零增量本身不清速度，ce30 的 `speed>cap` 支把速度缩放到上限
    // （增补五 C15；摘要五.2「清速度」=勘正候选）。
    let mut r = MotionProvider::new(0.0, 0, [5.0, 0.0], [3.0, 4.0]);
    let exceeded = r.set_cap_6c690(4.0, &ZERO_NODE, &cells);
    assert!(exceeded.exceeded);
    assert_eq!(exceeded.accel, Some(AccelOutcome::ScaledToCap));
    assert_eq!(
        r.vel.map(f32::to_bits),
        scale_to_cap([3.0, 4.0], 4.0).scaled.map(f32::to_bits),
        "缩放到上限"
    );
    assert_eq!(r.cap_88, 4.0);
    assert_eq!(r.node_flags_40, NODE_FLAG_BIT29, "cap>零元 → bit29 置");
    assert_eq!(r.vt50_notify_count, 0, "flag=0");
    assert_eq!(r.writes.len(), 1, "bf30 先再锚定");
    // |v|<cap → 不触发。（不取 |v|==cap：软开方为近似式，sqrt(25) 非精确 5，
    // 等值边界在本算术族不可靠。）
    let mut r = MotionProvider::new(0.0, 0, [0.0, 0.0], [3.0, 0.0]);
    assert!(!r.set_cap_6c690(4.0, &ZERO_NODE, &cells).exceeded);
    assert_eq!(r.vel, [3.0, 0.0]);
    assert!(r.writes.is_empty());
}

/// V-C5：三连确定性写——provider 三槽＝FLT_MAX 位型；journal 无超限行；
/// 装位尾段 bf30(&delta,1) 记一次 vt+0x50 通知。
#[test]
fn c5_trio_writes_provider_limits() {
    let cells = MotionCells::default();
    let mut comp = MotionComp::default();
    let mut prov = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
    let mut queue = MotionQueue::default();
    let args = ApplyArgs {
        opx: 0.0,
        speed: 100.0,
        target: [300.0, 400.0, 0.0],
        p4: f32::from_bits(CELL_P4_BITS),
        p5: 1.0,
        comp_id: 1,
    };
    let out = apply_step(&mut comp, &mut prov, &mut queue, &ZERO_NODE, &args, &cells);
    let trio: Vec<_> = out
        .journal
        .iter()
        .filter_map(|s| match s {
            ApplyStep::LimitsInstalled { cap, c4, c8 } => Some((*cap, *c4, *c8)),
            _ => None,
        })
        .collect();
    assert_eq!(trio, vec![(0x7f7f_ffff, 0x7f7f_ffff, 0x7f7f_ffff)]);
    assert!(
        out.journal
            .iter()
            .all(|s| !matches!(s, ApplyStep::CapExceeded)),
        "cap=FLT_MAX 对有限速度不触发 6c690 超限支"
    );
    assert_eq!(FLT_MAX_CELL_BITS, 0x7f7f_ffff);
    assert_eq!(prov.cap_88.to_bits(), FLT_MAX_CELL_BITS, "[prov+0x88]");
    assert_eq!(prov.lim_c4.to_bits(), FLT_MAX_CELL_BITS, "[prov+0xc4]");
    assert_eq!(prov.lim_c8.to_bits(), FLT_MAX_CELL_BITS, "[prov+0xc8]");
    // 首施加无预步：仅装位一次 vt+0x50 通知。
    assert_eq!(prov.vt50_notify_count, 1);
    assert!(out
        .journal
        .iter()
        .any(|s| matches!(s, ApplyStep::VelocityNotify)));
    assert!(
        approx(prov.vel[0], comp.out_b[0], 1e-3) && approx(prov.vel[1], comp.out_b[1], 1e-3),
        "vel=OUT_B"
    );
}

// ===== C6 vt+0x48 目标体 =====

/// V-C6：定时条目→预步（旧条目置抑制位、comp+0x1c 清、速度清零、惰建后续
/// 请求）；'e~jp' 条目到期→第二支（摘 comp+0x20 槽＋以条目 +0x1c 为事件码，
/// 增补五 C16）；监听者在场→一次通知记录。
#[test]
fn c6_vt48_dispatch_target() {
    let cells = MotionCells::default();
    // comp+0x1c 持有的定时条目到期（due=last(10)+5，走 5 秒）。
    let mut q = MotionQueue::default();
    q.last = 10.0;
    let mut comp = MotionComp::default();
    let s = q.re_arm_timer(None, 7, 5.0);
    comp.timer_entry = Some(s);
    let fired = q.walk(5.0, &cells);
    assert_eq!(fired.len(), 1);
    assert_eq!(fired[0].serial, s);
    assert_eq!(q.last, cells.zero_cell, "carry=15−15 冲零");
    let mut prov = MotionProvider::new(10.0, 3, [0.0, 0.0], [2.0, 0.0]);
    let outcome = vt48_dispatch(
        &fired[0],
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ClockNode {
            anchor: 15.0,
            anchor_frame: 9,
            rate: 0.0,
        },
        &cells,
    );
    let Vt48Outcome::Prestep(pre) = outcome else {
        panic!("定时条目走预步：{outcome:?}")
    };
    assert!(pre.ran && pre.detached, "门过、旧条目摘链");
    assert!(!pre.reset_mark_state_on, "复位标未置：不走 e4f0(1,0,0)");
    assert!(pre.provider_present);
    assert_eq!(
        pre.accel.map(|(a, _)| a),
        Some(AccelOutcome::FlushedToZero),
        "bf30(delta=负速度,1) 速度清零"
    );
    assert_eq!(comp.timer_entry, None, "comp+0x1c 清");
    assert_eq!(prov.vel, [0.0; 2]);
    assert_eq!(prov.vt50_notify_count, 1);
    // 再锚定：基点(0,0)+vel(2,0)·syn(15−10)= (10,0)；锚帧←时钟头快照（C10）。
    assert_eq!(pre.accel.map(|(_, b)| b), Some([10.0, 0.0]));
    assert_eq!((prov.anchor, prov.frame), (15.0, 9));
    // 惰建后续请求：FUN_6f11df40(comp,&零元,'e~jp')。
    let fs = pre.follow_up_created.expect("comp+0x20 空→惰建");
    assert_eq!(comp.sched_entry, Some(fs));
    let e = q.entry_by_serial(fs).expect("后续请求条目在队");
    assert_eq!(e.slot, EntrySlot::Sched);
    assert_eq!(e.argc, KEY_FOLLOW_UP_EJP);
    assert_eq!(e.comp, 7);
    assert_eq!(e.interval, FLUSH_EPS, "t′=max(零元,1e-4)");
    assert_eq!(e.due, soft_add(q.last, FLUSH_EPS), "due=软加(last,t′)");
    assert_eq!(e.flags, ENTRY_FLAG_IN_HEAP);

    // 'e~jp' 条目到期（增补五 C16）：第二支不以 [entry+0x1c] 为对象指针——
    // FUN_6f11e040（ECX 仍=comp）摘 comp+0x20 槽（该条目已被 walker 弹出，抑制
    // 位标记落在池节点）；监听者缺席→不通知；通知不写位。
    let s2 = q.re_arm_timer(None, 7, 5.0);
    comp.timer_entry = Some(s2);
    let fired2 = q.walk(0.025, &cells);
    assert_eq!(fired2.len(), 1, "弹环只弹 due≤首弹键者：定时条目留队");
    assert_eq!(fired2[0].serial, fs);
    let writes_before = prov.writes.len();
    let out_sched = vt48_dispatch(
        &fired2[0],
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    assert_eq!(
        out_sched,
        Vt48Outcome::DetachNotify {
            detached: Some(fs),
            notify: None,
        }
    );
    assert_eq!(prov.writes.len(), writes_before, "通知不写位");
    assert_eq!(comp.timer_entry, Some(s2), "定时槽不动");
    assert_eq!(comp.sched_entry, None, "+0x20 槽经 FUN_6f11e040 清");
    // 时同步：留队定时条目 due 重定基。
    let t2 = q.entry_by_serial(s2).expect("定时条目在队");
    assert_eq!(t2.due, soft_sub(5.0, soft_add(0.0, FLUSH_EPS)));
    // 定时条目到期：预步；+0x20 已被上一支摘空→惰建新的后续请求。
    let fired3 = q.walk(5.0, &cells);
    assert_eq!(fired3.len(), 1);
    assert_eq!(fired3[0].serial, s2);
    let out_timer = vt48_dispatch(
        &fired3[0],
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    let Vt48Outcome::Prestep(pre3) = out_timer else {
        panic!("定时条目走预步：{out_timer:?}")
    };
    let fs2 = pre3.follow_up_created.expect("+0x20 已空→惰建");
    assert_ne!(fs2, fs);
    assert_eq!(
        pre3,
        PrestepOutcome {
            ran: true,
            detached: true,
            reset_mark_state_on: false,
            provider_present: true,
            accel: Some((AccelOutcome::FlushedToZero, [10.0, 0.0])),
            follow_up_created: Some(fs2),
        }
    );

    // 第二支遇在队的 +0x20 条目（非定时条目到期）：摘链（|=0x10000、+0x20 清）
    // ＋监听者通知。记录首两字取自 this（comp+0xc/+0x10），码=条目 +0x1c。
    comp.word_c = 0x11;
    comp.word_10 = 0x22;
    let entry = QueueEntry {
        due: 1.0,
        interval: 1.0,
        serial: 999,
        comp: 7,
        argc: 9,
        flags: ENTRY_FLAG_IN_HEAP,
        slot: EntrySlot::Sched,
    };
    // 监听者缺席：摘链、不通知。
    let out_none = vt48_dispatch(
        &entry,
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    assert_eq!(
        out_none,
        Vt48Outcome::DetachNotify {
            detached: Some(fs2),
            notify: None,
        }
    );
    assert_eq!(comp.sched_entry, None);
    assert!(
        q.entry_by_serial(fs2)
            .is_some_and(|e| e.flags & ENTRY_FLAG_SUPPRESS != 0),
        "在队条目被置抑制位"
    );
    // 监听者在场：一条记录（八字段＝事实AE.2；+0x20=0 为 asm 写站）。
    let s4 = q.request_follow_up(7, 0.0, KEY_FOLLOW_UP_EJP);
    comp.sched_entry = Some(s4);
    prov.listener_present = true;
    let out_some = vt48_dispatch(
        &entry,
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    assert_eq!(
        out_some,
        Vt48Outcome::DetachNotify {
            detached: Some(s4),
            notify: Some(ListenerRecord {
                comp_word_c: 0x11,
                comp_word_10: 0x22,
                code: 9,
                provider_present: true,
                zero_10_14: [0, 0],
                zero_20: 0,
                neg1_24_28: [u32::MAX; 2],
            }),
        }
    );
    assert_eq!(prov.listener_notify_count, 1);

    // 复位标置位：预步走 e4f0(1,0,0) → +0x30|=2；provider 缺席时不 bf30。
    let mut comp3 = MotionComp::default();
    comp3.state_30 = COMP_FLAG_RESET_MARK;
    let s5 = q.re_arm_timer(None, 7, 5.0);
    comp3.timer_entry = Some(s5);
    let pre3 = prestep_f9d0(7, &mut comp3, None, &mut q, &ZERO_NODE, &cells);
    assert!(pre3.ran && pre3.reset_mark_state_on && !pre3.provider_present);
    assert_eq!(pre3.accel, None);
    assert_eq!(comp3.state_30, COMP_FLAG_RESET_MARK | COMP_FLAG_STATE);
    assert!(
        q.entry_by_serial(s5)
            .is_some_and(|e| e.flags & ENTRY_FLAG_SUPPRESS != 0),
        "在队旧条目被置抑制位"
    );
    // 门不过：comp+0x1c 空→全空结局（fba0 首施加）。
    let mut comp4 = MotionComp::default();
    let pre4 = prestep_f9d0(7, &mut comp4, None, &mut q, &ZERO_NODE, &cells);
    assert_eq!(pre4, PrestepOutcome::default());
    assert!(comp4.sched_entry.is_none(), "门不过不惰建");
}

// ===== C7 重插臂 / C8 条目布局 / C9 复位站 / C10 锚帧同步 =====

/// V-C7：重插臂 FUN_6f0364c0——`due′=软加(last,t′)`、
/// `flags=(flags&~0x10000)|0x20000`、重新入堆。
#[test]
fn c7_reinsert_arm() {
    assert_eq!(FN_DISPATCH_COMP, 0x6f03_7140);
    assert_eq!(FN_REINSERT_COMP, 0x6f03_64c0);
    let mut q = MotionQueue::default();
    q.last = 4.0;
    let mut e = QueueEntry {
        due: 0.0,
        interval: 2.5,
        serial: 3,
        comp: 1,
        argc: 0,
        flags: ENTRY_FLAG_SUPPRESS | 1,
        slot: EntrySlot::Timer,
    };
    // 派发三态门不变（FUN_6f037140≡037190）：bit16 置=抑制；bit0 置∧bit16 清
    // →派发后重插。
    assert_eq!(dispatch_outcome(&e), DispatchOutcome::SuppressedOld);
    e.flags = 1;
    assert_eq!(dispatch_outcome(&e), DispatchOutcome::FiredReinsert);
    e.flags = ENTRY_FLAG_SUPPRESS | 1;
    let due = q.reinsert_364c0(&mut e);
    assert_eq!(due, soft_add(4.0, 2.5));
    assert_eq!(due, 6.5);
    assert_eq!(e.flags, ENTRY_FLAG_IN_HEAP | 1);
    assert_eq!(q.entry_by_serial(3).map(|x| x.due), Some(6.5));
    assert_eq!(q.next_due, 6.5);
}

/// V-C8：条目布局——定时条目 `+0x08=t′`、`+0x1c=0`；后续请求条目
/// `+0x1c=键`；堆序 (due,序号)。
#[test]
fn c8_entry_layout() {
    let mut q = MotionQueue::default();
    q.last = 2.0;
    let idx = q.re_arm(None, 5, 3.0);
    let e = q.entries[idx];
    assert_eq!((e.interval, e.argc, e.slot), (3.0, 0, EntrySlot::Timer));
    assert_eq!(e.due, soft_add(2.0, 3.0));
    assert_eq!(e.serial, 1);
    let fs = q.request_follow_up(5, 0.0, KEY_FOLLOW_UP_EJP);
    let f = q.entry_by_serial(fs).unwrap();
    assert_eq!(
        (f.serial, f.argc, f.slot),
        (2, KEY_FOLLOW_UP_EJP, EntrySlot::Sched)
    );
    assert_eq!(f.interval, FLUSH_EPS, "t′=max(零元 0,1e-4)");
    assert_eq!(
        q.entries[0].serial, fs,
        "(due,序号) 堆序：后续请求条目排在前"
    );
    // 重臂以 serial 标旧：在队旧条目置抑制位，新条目序号递增。
    let s = q.re_arm_timer(Some(fs), 5, 1.0);
    assert_eq!(
        q.entry_by_serial(fs).map(|x| x.flags & ENTRY_FLAG_SUPPRESS),
        Some(ENTRY_FLAG_SUPPRESS)
    );
    assert_eq!(s, 3);
    // 已弹出（不在队）的旧 serial：池节点语义零效果。
    let s2 = q.re_arm_timer(Some(7777), 5, 1.0);
    assert_eq!(s2, 4);
    assert!(q.entry_by_serial(7777).is_none());
}

/// V-C9：复位站 vt+0x0c FUN_6f11f730 全式；e4f0 两向。
#[test]
fn c9_reset_station_vt0c() {
    assert_eq!(COMP_VFTABLE, 0x6f96_0af8);
    assert_eq!(COMP_VT_48, 0x6f12_0440);
    let mut comp = MotionComp::default();
    comp.out_a = [13.0, 14.0];
    comp.out_b = [1.0, 2.0];
    comp.cur_mirror = [3.0, 4.0];
    comp.z_basis = 5.0;
    comp.z_target = 6.0;
    comp.v_magnitude = 7.0;
    comp.angle = 8.0;
    comp.snap_slots = [9.0, 10.0];
    comp.anchor_current = [1.0f32.to_bits(); 2];
    comp.p4_mirror = 11.0;
    comp.speed_mirror = 12.0;
    comp.state_30 = COMP_FLAG_STATE;
    let out = reset_station_vt0c(&mut comp, 0.25);
    assert!(out.callee_6f11e080_invoked && out.reset_mark_set);
    assert_eq!(comp.out_b, [0.0; 2], "+0x50/+0x54=0");
    assert_eq!(comp.cur_mirror, [0.0; 2], "+0x40/+0x44=其拷贝");
    assert_eq!(comp.z_basis, 0.0, "+0x48=0");
    assert_eq!(comp.z_target, 0.25, "+0x4c=零元");
    assert_eq!(comp.v_magnitude, 0.25, "+0x58=零元");
    assert_eq!(comp.angle, 0.25, "+0x5c=零元");
    assert_eq!(comp.snap_slots, [0.25, 0.0], "+0x60=零元、+0x64=0");
    assert_eq!(comp.anchor_current, [u32::MAX; 2], "+0x6c/+0x68=−1");
    assert_eq!(comp.p4_mirror, 0.25, "+0x78=零元");
    assert_eq!(comp.speed_mirror, 0.25, "+0x74=零元");
    assert_eq!(comp.out_a, [13.0, 14.0], "+0x38/+0x3c 不动");
    assert_eq!(
        comp.state_30,
        COMP_FLAG_STATE | COMP_FLAG_RESET_MARK,
        "[this+0x30]|=0x40000"
    );
    // e4f0：on=1 置位（按标志摘链）；on=0 只清 bit1。
    let mut q = MotionQueue::default();
    let mut comp = MotionComp::default();
    let t = q.re_arm_timer(None, 1, 1.0);
    comp.timer_entry = Some(t);
    let f = q.request_follow_up(1, 0.0, KEY_FOLLOW_UP_EJP);
    comp.sched_entry = Some(f);
    state_4f0(&mut comp, true, false, false, &mut q);
    assert_eq!(comp.state_30 & COMP_FLAG_STATE, COMP_FLAG_STATE);
    assert_eq!((comp.timer_entry, comp.sched_entry), (Some(t), Some(f)));
    state_4f0(&mut comp, true, true, true, &mut q);
    assert_eq!((comp.timer_entry, comp.sched_entry), (None, None));
    assert_eq!(
        (
            q.entry_by_serial(t).map(|e| e.flags & ENTRY_FLAG_SUPPRESS),
            q.entry_by_serial(f).map(|e| e.flags & ENTRY_FLAG_SUPPRESS)
        ),
        (Some(ENTRY_FLAG_SUPPRESS), Some(ENTRY_FLAG_SUPPRESS))
    );
    state_4f0(&mut comp, false, false, false, &mut q);
    assert_eq!(comp.state_30 & COMP_FLAG_STATE, 0);
}

/// C10：仿射写尾 FUN_6f10d7e0→6f108e40——锚/帧←时钟头快照 {last,帧}。
#[test]
fn c10_affine_write_syncs_anchor_frame() {
    let cells = MotionCells::default();
    let node = ClockNode {
        anchor: 12.5,
        anchor_frame: 77,
        rate: 0.0,
    };
    let mut p = MotionProvider::new(0.0, 0, [1.0, 0.0], [0.0, 0.0]);
    p.affine_write([1.0, 0.0], &node, &cells, true);
    assert_eq!((p.anchor, p.frame), (12.5, 77));
    assert_eq!(p.pos, [2.0, 0.0]);
    // 外插读随之成立：时钟头走到 13.5 → syn=1 → 对解=基点+vel·1。
    let later = ClockNode {
        anchor: 13.5,
        anchor_frame: 77,
        rate: 0.0,
    };
    p.vel = [2.0, 0.0];
    assert_eq!(p.syn(&later, &cells), 1.0);
    assert_eq!(p.resolve(1.0), [4.0, 0.0]);
    // 再写一次→锚帧再同步，syn 归零元。
    p.affine_write([0.0, 0.0], &later, &cells, false);
    assert_eq!((p.anchor, p.frame), (13.5, 77));
    assert_eq!(p.syn(&later, &cells), cells.zero_cell);
}

// ===== 供给层（事实X） =====

fn view(tag: u32, flag_20: u32, rec: u32) -> ResolvedView {
    ResolvedView {
        tag_0c: tag,
        flag_20,
        record_54: rec,
        anchor_14_18: [7, 8],
    }
}

#[test]
fn supply_route_and_resolution_gates() {
    // FUN_6f6afb60 头部门：bit1 置且两高位清→主路；其余→vt+0xBC 延迟体。
    assert_eq!(
        bounce_update_route(0x2),
        BounceUpdateRoute::RetargetMainPath
    );
    for f in [
        0x0u32,
        0x2000_0000,
        0x2000_0002,
        0x1000_0000,
        0x1000_0002,
        0x3000_0002,
    ] {
        assert_eq!(
            bounce_update_route(f),
            BounceUpdateRoute::DeferredBody,
            "flags={f:#x}"
        );
    }
    // FUN_6f6b4aa0：两字按位与全 1（即两字皆 0xffffffff）→0，且不解析。
    let mut resolved = false;
    assert_eq!(
        bounce_target_4aa0([0xffff_ffff, 0xffff_ffff], |_| {
            resolved = true;
            Some(view(0, 0, 0))
        }),
        None
    );
    assert!(!resolved);
    assert_eq!(
        bounce_target_4aa0([1, 2], |_| Some(view(0, 0, 0x55))),
        Some(0x55)
    );
    // FUN_6f044150：空／[o+0x20]≠0→0；否则 [o+0x54]。
    assert_eq!(order_record_44150([1, 2], |_| None), None);
    assert_eq!(order_record_44150([1, 2], |_| Some(view(0, 1, 0x55))), None);
    assert_eq!(
        order_record_44150([1, 2], |_| Some(view(0, 0, 0x55))),
        Some(0x55)
    );
    // FUN_6f667a80：包装有效性五门。
    let agile = Some(view(AGILE_TAG, 0, 0));
    assert!(wrapper_valid_667a80(true, agile, 5, 5, 0));
    assert!(!wrapper_valid_667a80(false, agile, 5, 5, 0), "this 空");
    assert!(!wrapper_valid_667a80(true, None, 5, 5, 0), "解析空");
    assert!(
        !wrapper_valid_667a80(true, Some(view(0, 0, 0)), 5, 5, 0),
        "标签非 AGILE"
    );
    assert!(
        !wrapper_valid_667a80(true, Some(view(0, 1, 0)), 5, 5, 0),
        "[o+0x20]≠0"
    );
    assert!(!wrapper_valid_667a80(true, agile, 5, 6, 0), "vt[0x1c]≠期望");
    assert!(
        !wrapper_valid_667a80(true, agile, 5, 5, 0x100),
        "[this+0x5c]&0x100"
    );
    // FUN_6f6b8b20：pair 空→只调 6b12e0；AGILE→锚对；否则 −1/−1。
    assert_eq!(
        bind_target_6b8b20(None, |_| unreachable!()),
        BindOutcome {
            callee_6b12e0_invoked: true,
            attach_6356a0_invoked: false,
            anchor_a0_a4: None,
        }
    );
    assert_eq!(
        bind_target_6b8b20(Some([1, 2]), |_| Some(view(AGILE_TAG, 0, 0))).anchor_a0_a4,
        Some([7, 8])
    );
    assert_eq!(
        bind_target_6b8b20(Some([1, 2]), |_| Some(view(0, 0, 0))).anchor_a0_a4,
        Some([u32::MAX; 2])
    );
    assert_eq!(
        bind_target_6b8b20(Some([1, 2]), |_| None).anchor_a0_a4,
        Some([u32::MAX; 2])
    );
    // FUN_6f773b90：[X+0xb8]==0→无 comp；否则 *(*(X+0xa8))。
    let x = |word_b8: u32| CompSourceView {
        word_b8,
        comp: 0x99,
    };
    assert_eq!(comp_of_sub_773b90([1, 2], |_| None), None);
    assert_eq!(comp_of_sub_773b90([1, 2], |_| Some(x(0))), None);
    assert_eq!(comp_of_sub_773b90([1, 2], |_| Some(x(1))), Some(0x99));
    // 装载族/延迟体的 cb 实参门。
    assert_eq!(loader_cb_arg(true, 0xAB), Some(0xAB));
    assert_eq!(loader_cb_arg(false, 0xAB), None);
    assert_eq!(deferred_cb_arg(true, 0xCD), 0xCD);
    assert_eq!(deferred_cb_arg(false, 0xCD), 0);
}

#[test]
fn supply_closer_wins_and_enum_query() {
    // FUN_6f6b3750：r==0→不改；best_dist>out→更近者胜；恒返回 1。
    let mut cand = ClosestCandidate::init(0x40, [100.0, 200.0], 0xABC);
    assert_eq!(cand.best_dist.to_bits(), FLT_MAX_CELL_BITS);
    assert!(closer_wins_6b3750(&mut cand, 0x40, |_, _, _| (0, 0.0)));
    assert_eq!(
        (cand.best, cand.best_dist),
        (0, f32::from_bits(FLT_MAX_CELL_BITS))
    );
    assert!(closer_wins_6b3750(&mut cand, 0x51, |key, x, y| {
        assert_eq!((key, x, y), (0xABC, 100.0, 200.0));
        (0x77, 30.0)
    }));
    assert_eq!((cand.best, cand.best_dist), (0x51, 30.0));
    assert!(closer_wins_6b3750(&mut cand, 0x52, |_, _, _| (0x78, 30.0)));
    assert_eq!(cand.best, 0x51, "best_dist>out 才换（相等不换）");
    // FUN_6f661060：记录写方序列＋可变参扫描。
    let rec = EnumQueryRecord::init(None, 0x1000, true);
    assert_eq!(rec.callback, 0x6f67_1fb0);
    assert_eq!(rec.ctx, 0x1000);
    assert_eq!(rec.word_08, u32::MAX);
    assert_eq!(rec.word_0c, 0xffff);
    assert_eq!(rec.words_10_14, [0; 2]);
    assert_eq!(rec.word_30, u32::MAX);
    assert_eq!(rec.words_34_4c, [0; 5]);
    assert_eq!(rec.word_38, 0x118);
    assert_eq!(rec.word_44, u32::MAX);
    assert_eq!(rec.words_50_54, [FLT_MAX_CELL_BITS; 2]);
    assert_eq!(rec.word_58, 0x80);
    assert_eq!(rec.word_5c, 1);
    let rec = EnumQueryRecord::init(Some(0x6f6b_3750), 7, false);
    assert_eq!((rec.callback, rec.word_5c), (0x6f6b_3750, 0));
    let scan = enum_query_scan(&[0x1f, 9, 0x40, 0x6fb5_9478]);
    assert_eq!((scan.skipped, scan.tag), (2, Some(0x40)));
    let scan = enum_query_scan(&[9, 0x1f]);
    assert_eq!((scan.skipped, scan.tag), (2, None));
}

#[test]
fn supply_dispatch_plan_two_arms() {
    let inp = DispatchInputs {
        order_point: [100.0, 200.0, 300.0],
        target: [300.0, 400.0, 270.0],
        speed: 270.0,
        key: 0xd019c,
        p5: 1.0,
        p4_cell: f32::from_bits(CELL_P4_BITS),
        cb: None,
        host6c: 100.0,
        host70: 100.0,
    };
    // 臂 1（cb==0）：p1=clamp(订单点 x)、p2=clamp(speed)、
    // p3={clamp(x−h6c), clamp(y−h70), clamp(速度′)}——clamp=÷2⁵。
    let plan = dispatch_plan(&inp, |p| p, |_| [0, 0], |_| None);
    assert_eq!(
        plan,
        DispatchPlan::Direct(Fba0Args {
            p1: 100.0 / 32.0,
            p2: 270.0 / 32.0,
            p3: [(300.0 - 100.0) / 32.0, (400.0 - 100.0) / 32.0, 270.0 / 32.0],
            p4: f32::from_bits(CELL_P4_BITS),
            p5: 1.0,
        })
    );
    // 地图域钳制（FUN_6f02f150）在装配前施加于目标 x/y。
    let plan = dispatch_plan(&inp, |p| [p[0] - 32.0, p[1]], |_| [0, 0], |_| None);
    assert_eq!(
        plan,
        DispatchPlan::Direct(Fba0Args {
            p1: 100.0 / 32.0,
            p2: 270.0 / 32.0,
            p3: [(268.0 - 100.0) / 32.0, 300.0 / 32.0, 270.0 / 32.0],
            p4: f32::from_bits(CELL_P4_BITS),
            p5: 1.0,
        })
    );
    // 臂 2（cb≠0）：跟随 cb 句柄对解析出的对象；v9=clamp(速度′)。
    let inp2 = DispatchInputs {
        cb: Some(0xBEEF),
        ..inp
    };
    let plan = dispatch_plan(
        &inp2,
        |p| p,
        |cb| {
            assert_eq!(cb, 0xBEEF);
            [0x11, 0x22]
        },
        |pair| {
            assert_eq!(pair, [0x11, 0x22]);
            Some(0x77)
        },
    );
    assert_eq!(
        plan,
        DispatchPlan::FollowResolved {
            p1: 100.0 / 32.0,
            p2: 270.0 / 32.0,
            v9: 270.0 / 32.0,
            p4: f32::from_bits(CELL_P4_BITS),
            p5: 1.0,
            call: Fde0Call {
                resolved: Some(0x77)
            },
        }
    );
    assert_eq!(mixed_speed(270.0, 0.0), 270.0);
}

// ===== 链级：缺省 cell（零 set_cells） =====

/// 链级（零 `set_cells`）：缺省 cell＝引擎静态初值——定时条目直指到达时刻
/// （p4=60 不夹），到达点＝订单点（地图域钳制 `FUN_6f02f150` 界内不变——
/// 增补五 C11；R35「两轴各减余量」读法作废）。
#[test]
fn chain_default_cells_straight_line_arrival() {
    let mut rt = UnitCommandRuntime::new();
    let cells = *rt.cells();
    assert_eq!(cells.p4.to_bits(), CELL_P4_BITS);
    assert_eq!(cells.map_margin.to_bits(), CELL_MAP_MARGIN_BITS);
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 270.0, 100.0, 100.0);
    rt.consume_point_command(ORDER_MOVE, 1000.0, 100.0, &[1]);
    let start = [100.0f32, 100.0];
    // 缺省地图域＝下界 (0,0)、上界未供给：订单点 (1000,100) 在域内。
    let arrival = [1000.0f32, 100.0];
    let d = [arrival[0] - start[0], arrival[1] - start[1]];
    let dist = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let eta = dist / 270.0;
    assert!(approx(eta, 3.333, 1e-3), "dist/speed={eta}");
    let dir = [d[0] / dist, d[1] / dist];
    let mut arrived = false;
    let mut max_err = 0.0f32;
    for i in 1..=400 {
        rt.drive(0, 0.025);
        let t = rt.world_t();
        let p = rt.position(1).unwrap();
        if approx(p[0], arrival[0], 1e-2) && approx(p[1], arrival[1], 1e-2) {
            assert_eq!(rt.velocity(1), Some([0.0; 2]));
            arrived = true;
            break;
        }
        let expect = [start[0] + dir[0] * 270.0 * t, start[1] + dir[1] * 270.0 * t];
        let err = ((p[0] - expect[0]).powi(2) + (p[1] - expect[1]).powi(2)).sqrt();
        max_err = max_err.max(err);
        assert!(err < 2.0, "i={i} t={t} p={p:?} expect={expect:?}");
    }
    assert!(arrived, "未到达：{:?}", rt.position(1));
    assert!(max_err < 1.0, "逐帧最大偏差={max_err}");
    for _ in 0..5 {
        rt.drive(0, 0.025);
    }
    let p = rt.position(1).unwrap();
    assert!(
        approx(p[0], arrival[0], 1e-2) && approx(p[1], arrival[1], 1e-2),
        "冻结：{p:?}"
    );
    let journal = rt.journal();
    let has = |f: &dyn Fn(&MotionChainRow) -> bool| journal.iter().any(|r| f(r));
    // 首次（也是唯一一次）到期＝到达帧：定时条目直指到达。
    let fires: Vec<f32> = journal
        .iter()
        .filter_map(|r| match r {
            MotionChainRow::DueFired { world_t, .. } => Some(*world_t),
            _ => None,
        })
        .collect();
    assert_eq!(fires.len(), 1, "仅到达帧一次点火");
    assert!(
        approx(fires[0], eta, 0.03),
        "点火时刻={} eta={eta}",
        fires[0]
    );
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::DueTargetPrestep {
            follow_up: Some(_),
            ..
        }
    )));
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::ArrivalDetached { .. }
    )));
    // 到达后后续请求条目到期：第二支摘 comp+0x20 槽（监听者缺席不通知）；位置
    // 已冻结（增补五 C16）。
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::DueSchedDetachNotify {
            unit: 1,
            code: KEY_FOLLOW_UP_EJP,
            detached: Some(_),
            notify: None,
        }
    )));
    assert_eq!(rt.sched_entry_of(1), None, "+0x20 槽经 FUN_6f11e040 摘");
    assert!(rt.timer_entry_of(1).is_none(), "+0x1c 清");
}

/// 链级（夹具 p4=1.0 使定时条目中途到期）：首次到期惰建后续请求条目并
/// 参与 `[queue+0x48]` 夹取（1e-4 重臂）；每条后续请求到期走第二支（摘槽＋
/// 通知，增补五 C16），下一次预步再惰建；位置链全程连续。
#[test]
fn chain_midflight_fire_creates_follow_up_entry() {
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(MotionChainCells {
        p4: 1.0,
        p5: 1.0,
        map_lo_x: -1.0e9,
        map_lo_y: -1.0e9,
        map_margin: 0.0,
        ..Default::default()
    });
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 500.0, 0.0, &[1]);
    assert!(rt.sched_entry_of(1).is_none(), "装载首施加无预步：+0x20 空");
    let mut max_err = 0.0f32;
    let mut arrived = false;
    for i in 1..=300 {
        rt.drive(0, 0.025);
        let t = rt.world_t();
        let p = rt.position(1).unwrap();
        if approx(p[0], 500.0, 1e-2) && rt.velocity(1) == Some([0.0; 2]) {
            arrived = true;
            break;
        }
        let err = (p[0] - 100.0 * t).abs();
        max_err = max_err.max(err);
        assert!(err < 2.0 && p[1].abs() < 1e-3, "i={i} t={t} p={p:?}");
    }
    assert!(arrived);
    assert!(max_err < 1.0, "逐帧最大偏差={max_err}");
    let journal = rt.journal();
    let count = |f: &dyn Fn(&MotionChainRow) -> bool| journal.iter().filter(|r| f(r)).count();
    let created = count(&|r| {
        matches!(
            r,
            MotionChainRow::DueTargetPrestep {
                follow_up: Some(_),
                ..
            }
        )
    });
    let presteps = count(&|r| matches!(r, MotionChainRow::DueTargetPrestep { .. }));
    // C16 后：每条后续请求到期即被第二支摘槽，下一次预步遇 +0x20 空槽再惰建
    // （R35「仅首次惰建」是槽永不摘的旧承载）。
    assert_eq!(created, presteps, "每次预步惰建一条后续请求");
    assert!(presteps >= 3, "中途多次到期：{presteps}");
    let notify_rows = count(&|r| {
        matches!(
            r,
            MotionChainRow::DueSchedDetachNotify {
                code: KEY_FOLLOW_UP_EJP,
                ..
            }
        )
    });
    // 每条后续请求在下一帧到期走第二支（摘槽＋通知）；到达帧那次预步惰建的
    // 一条随到达冻结留队（其后不再 drive）。
    assert_eq!(notify_rows + 1, presteps, "到期一次摘一次");
    assert!(rt.sched_entry_of(1).is_some(), "到达帧惰建的一条仍在队");
}

// ===== 地图域钳制（增补五 C11：FUN_6f02f150＝每轴 clamp(v, 下界, 上界−余量)） =====

#[test]
fn map_clamp_is_two_sided_with_margin() {
    let c = MotionChainCells::default();
    assert_eq!(
        c.map_margin.to_bits(),
        CELL_MAP_MARGIN_BITS,
        "余量静态初值 32.0"
    );
    assert_eq!((c.map_hi_x, c.map_hi_y), (None, None), "缺省：上界未供给");
    // 缺省＝下界 (0,0)、上界未供给：界内不变（R35「界内两轴各减余量」读法
    // 作废）；负坐标钳到下界 0（未供给＝非引擎值）。
    assert_eq!(map_domain_clamp([500.0, 700.0], &c), [500.0, 700.0]);
    assert_eq!(map_domain_clamp([-500.0, -700.0], &c), [0.0, 0.0]);
    // 供给 Booty Bay 矩形：域内不变、域外钳到 [下界, 上界−32]。
    let supplied = MotionChainCells {
        map_lo_x: -12544.0,
        map_lo_y: -6400.0,
        map_hi_x: Some(12032.0),
        map_hi_y: Some(5888.0),
        ..c
    };
    assert_eq!(
        map_domain_clamp([-500.0, -700.0], &supplied),
        [-500.0, -700.0]
    );
    assert_eq!(
        map_domain_clamp([-20000.0, 20000.0], &supplied),
        [-12544.0, 5856.0]
    );
    assert_eq!(
        map_domain_clamp([20000.0, -20000.0], &supplied),
        [12000.0, -6400.0]
    );
}
