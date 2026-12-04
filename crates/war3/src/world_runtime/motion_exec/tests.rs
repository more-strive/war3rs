use super::*;

fn cells(step_gate: f32, tail_window: f32) -> MotionCells {
    MotionCells {
        zero_cell: 0.0,
        step_gate,
        tail_window,
        cap_subtrahend: 0.0,
        quantum: 1.0,
    }
}

#[test]
fn step_compose_velocity_vector_and_out_a() {
    // delta=(3,4,0)/speed=5：dist=5、OUT_C=1、inv≈1、OUT_B=(3,4)（速度
    // 向量幅值=speed）；t=tail·p5=1、OUT_A={5·1·1, 0−5}。
    let c = cells(1.0, 1.0);
    let s = step_compose([3.0, 4.0, 0.0], 5.0, 1.0, &c);
    assert!(!s.zero_arm);
    // 容差=软浮点截断+rcp 插值固有误差量级（非 IEEE 精确）。
    assert!((s.out_c - 1.0).abs() < 1e-4, "OUT_C={}", s.out_c);
    assert!((s.out_b[0] - 3.0).abs() < 1e-3 && (s.out_b[1] - 4.0).abs() < 1e-3);
    let mag = soft_sqrt(soft_add(
        soft_mul(s.out_b[0], s.out_b[0]),
        soft_mul(s.out_b[1], s.out_b[1]),
    ));
    assert!((mag - 5.0).abs() < 1e-3, "|OUT_B|={mag}");
    assert!((s.out_a[0] - 5.0).abs() < 1e-3, "OUT_A[0]={}", s.out_a[0]);
    assert!((s.out_a[1] - -5.0).abs() < 1e-3, "OUT_A[1]={}", s.out_a[1]);
}

#[test]
fn step_compose_zero_arms() {
    let c = cells(1.0, 1.0);
    // 门 1：zero_cell ≥ speed（speed=0）→零臂全输出=零元值。
    let z = cells_zero_cell();
    let s = step_compose([3.0, 4.0, 0.0], 0.0, 1.0, &z);
    assert!(s.zero_arm);
    assert_eq!(s.out_b, [0.125; 2], "零臂输出=零元运行期值非字面 0");
    assert_eq!(s.out_c, 0.125);
    // 门 2：speed²·gate > dist2 →零臂。
    let s2 = step_compose([3.0, 4.0, 0.0], 5.0, 1.0, &cells(100.0, 1.0));
    assert!(s2.zero_arm);
    // NaN speed：两门均不入零臂（COMISS 正向式）照算。
    let s3 = step_compose([3.0, 4.0, 0.0], f32::NAN, 1.0, &c);
    assert!(!s3.zero_arm, "NaN 不入零臂");
}

fn cells_zero_cell() -> MotionCells {
    MotionCells {
        zero_cell: 0.125,
        step_gate: 1.0,
        tail_window: 1.0,
        cap_subtrahend: 0.0,
        quantum: 1.0,
    }
}

#[test]
fn clamp_two_level_min() {
    let c = cells(1.0, 1.0);
    // min(min(OUT_C, next_due−sub), p4)。
    assert_eq!(clamp_step(5.0, 10.0, &c, 100.0), 5.0);
    assert_eq!(clamp_step(5.0, 3.0, &c, 100.0), 3.0, "第一层 cap");
    assert_eq!(clamp_step(5.0, 10.0, &c, 2.0), 2.0, "第二层 p4");
    // cap 经软减（cap_subtrahend 参与软算术）。
    let c2 = MotionCells {
        cap_subtrahend: 1.0,
        ..c
    };
    assert_eq!(clamp_step(5.0, 4.0, &c2, 100.0), 3.0);
}

#[test]
fn provider_syn_extrapolation_and_resolve() {
    // 锚差 0（|v|<1e-4 冲零）+帧差 10·rate 0.5 → syn=5；对解=base+vel·5。
    let node = ClockNode {
        anchor: 10.0,
        anchor_frame: 100,
        rate: 0.5,
    };
    let prov = MotionProvider::new(10.0, 90, [0.0, 0.0], [2.0, 3.0]);
    let c = cells(1.0, 1.0);
    let syn = prov.syn(&node, &c);
    assert!((syn - 5.0).abs() < 1e-4, "syn={syn}");
    let pos = prov.resolve(syn);
    assert!((pos[0] - 10.0).abs() < 1e-3 && (pos[1] - 15.0).abs() < 1e-3);
    // 帧相等且锚差 ≥1e-4 → v=锚差保留。
    let prov2 = MotionProvider::new(9.0, 100, [0.0, 0.0], [0.0, 0.0]);
    let syn2 = prov2.syn(&node, &c);
    assert!((syn2 - 1.0).abs() < 1e-4);
}

#[test]
fn affine_write_drift_and_delta() {
    let node = ClockNode {
        anchor: 0.0,
        anchor_frame: 0,
        rate: 0.0,
    };
    let c = cells(1.0, 1.0);
    let mut prov = MotionProvider::new(0.0, 0, [1.0, 2.0], [2.0, 3.0]);
    // 同锚同帧 → syn 冲零 → 漂移 0；pos += delta。
    let np = prov.affine_write([0.5, 0.5], &node, &c, true);
    assert_eq!(np, [1.5, 2.5]);
    assert_eq!(prov.writes.len(), 1);
    assert!(prov.writes[0].notified);
    assert_eq!(prov.writes[0].drift, [0.0, 0.0]);
}

#[test]
fn re_arm_floor_serial_and_old_flag() {
    let mut q = MotionQueue::default();
    let i0 = q.re_arm(None, 7, 0.0);
    // t=0 → t'=1e-4 下限；due=last+1e-4。
    assert!((q.entries[i0].due - 1.0e-4).abs() < 1e-9);
    assert_eq!(q.entries[i0].serial, 1);
    assert_eq!(q.entries[i0].flags, ENTRY_FLAG);
    assert_eq!(q.next_due, q.entries[i0].due);
    // 重臂：旧条目 |=0x10000；serial 递增。
    q.last = 10.0;
    let i1 = q.re_arm(Some(i0), 7, 5.0);
    assert_eq!(q.entries[i0].flags, ENTRY_FLAG | REARM_OLD_FLAG);
    assert_eq!(q.entries[i1].serial, 2);
    assert!((q.entries[i1].due - 15.0).abs() < 1e-4);
    // NaN t：CMOVA 不取 → t'=NaN 照传（soft_add NaN 传播）。
    let i2 = q.re_arm(None, 7, f32::NAN);
    assert!(q.entries[i2].due.is_nan());
}

#[test]
fn walk_pause_due_and_carry_flush() {
    let c = cells(1.0, 1.0);
    // 暂停门。
    let mut q = MotionQueue {
        flags_4c: 1,
        ..Default::default()
    };
    q.re_arm(None, 1, 1.0);
    assert!(q.walk(100.0, &c).is_empty());
    // 未到期：last=now 零派发。
    let mut q = MotionQueue::default();
    q.re_arm(None, 1, 10.0);
    assert!(q.walk(5.0, &c).is_empty());
    assert!((q.last - 5.0).abs() < 1e-5);
    // 到期：弹发+carry（now−due 保留）+帧计数++。
    let mut q = MotionQueue::default();
    q.re_arm(None, 42, 10.0);
    let fired = q.walk(12.0, &c);
    assert_eq!(fired.len(), 1);
    assert_eq!(fired[0].comp, 42);
    assert_eq!(fired[0].flags & ENTRY_FLAG, 0, "0351a0 弹出清 bit17");
    assert!((q.last - 2.0).abs() < 1e-4, "carry=now−due");
    assert!(q.entries.is_empty());
    assert_eq!(q.next_due, f32::MAX);
    assert_eq!(q.frame_44, 1, "035010 时同步帧计数++");
    // 冲零：|carry−zero|<2.13e-6 → carry=零元。
    let mut q = MotionQueue::default();
    q.re_arm(None, 42, 10.0);
    let _ = q.walk(10.0 + 1.0e-9, &c);
    assert_eq!(q.last, 0.0, "容差内冲零");
}

#[test]
fn walk_pop_set_and_resync() {
    // 同 due 双条目同批弹出；余项 due 重定基（−fired_due）+帧计数++。
    let c = cells(1.0, 1.0);
    let mut q = MotionQueue::default();
    let _a = q.re_arm(None, 1, 10.0); // due=10 serial=1
    let _b = q.re_arm(None, 2, 10.0); // due=10 serial=2（t′=1e-4→due≈10+1e-4 实为软加）
    let _d = q.re_arm(None, 3, 10.0); // 顶三连
    let fired = q.walk(10.5, &c);
    // 三条目 due 均 ≤ now（10、10+1e-4、10+2e-4）→全弹（软加截断下同批）。
    assert_eq!(fired.len(), 3);
    assert!(q.entries.is_empty());
    // 余项重定基场景：due 20 的条目在 due 10 批发后剩 → 20−10=10。
    let mut q = MotionQueue::default();
    q.re_arm(None, 1, 10.0);
    q.last = 10.0; // 手工对齐基时，再造 due=20 条目。
    let _ = q.re_arm(None, 2, 10.0);
    assert!((q.entries[1].due - 20.0).abs() < 1e-4);
    let fired = q.walk(0.5, &c); // now=10.5 → 顶 due 10 到期
    assert_eq!(fired.len(), 1);
    assert!((q.next_due - 10.0).abs() < 1e-4, "余项 20−10 重定基");
    assert!((q.last - 0.5).abs() < 1e-4, "carry=10.5−10");
    assert_eq!(q.frame_44, 1);
}

#[test]
fn dispatch_gate_outcomes() {
    // 新条目（0x20000）：bit16 清→Fired。
    let fresh = QueueEntry {
        due: 1.0,
        interval: 1.0,
        serial: 1,
        comp: 1,
        argc: 0,
        flags: ENTRY_FLAG,
        slot: EntrySlot::Timer,
    };
    assert_eq!(dispatch_outcome(&fresh), DispatchOutcome::Fired);
    // 重臂旧条目（|=0x10000）：bit16 置→SuppressedOld（重臂=派发抑制）。
    let old = QueueEntry {
        flags: ENTRY_FLAG | REARM_OLD_FLAG,
        ..fresh
    };
    assert_eq!(dispatch_outcome(&old), DispatchOutcome::SuppressedOld);
    // bit0 置（周期位）∧bit16 清→重插臂 FUN_6f0364c0（增补四已转录）。
    let periodic = QueueEntry {
        flags: ENTRY_FLAG | 1,
        ..fresh
    };
    assert_eq!(dispatch_outcome(&periodic), DispatchOutcome::FiredReinsert);
}

#[test]
fn pump_quantum_chopping_and_tail() {
    let c = MotionCells {
        zero_cell: 0.0,
        step_gate: 1.0,
        tail_window: 1.0,
        cap_subtrahend: 0.0,
        quantum: 0.1,
    };
    // 宿主门非零→整泵跳过。
    let j = pump_due_batches(1, 1.0, &c, &mut []);
    assert_eq!(j, vec![PumpStep::GateSkip]);
    // t=0.25·quantum=0.025<0.1：快环零轮+尾段 0.025。
    let mut q1 = MotionQueue::default();
    let mut q2 = MotionQueue::default();
    q1.re_arm(None, 1, 0.02);
    let j = pump_due_batches(0, 0.025, &c, &mut [&mut q1, &mut q2]);
    assert_eq!(
        j,
        vec![PumpStep::TailRemainder(vec![1, 0])],
        "0.025<quantum：JBE 快环零轮直入尾段"
    );
    // t=0.25：两轮量子（0.1/0.1）+尾段 0.05；队内 due=0.02 条目首轮即弹。
    let mut q1 = MotionQueue::default();
    q1.re_arm(None, 1, 0.02);
    let j = pump_due_batches(0, 0.25, &c, &mut [&mut q1]);
    assert_eq!(j.len(), 3);
    assert_eq!(j[0], PumpStep::QuantumRound(vec![1]));
    assert_eq!(j[1], PumpStep::QuantumRound(vec![0]));
    assert_eq!(j[2], PumpStep::TailRemainder(vec![0]));
    // 余量 < 零元（JC 正向式）→零动作行。
    let c_neg = MotionCells {
        zero_cell: 0.1,
        quantum: 0.05,
        ..c
    };
    let j = pump_due_batches(0, 0.06, &c_neg, &mut []);
    assert_eq!(
        j,
        vec![PumpStep::QuantumRound(vec![]), PumpStep::TailBelowZero]
    );
}

#[test]
fn apply_step_snap_path_via_zero_arm() {
    // 零臂（门 2）→OUT_B=零元 →|v|=0 →|v|−zero|=0<吸附阈 →吸附臂落点=
    // 目标点；快照/重臂/速度装位/清位全序走通。
    let c = cells(1_000.0, 1.0);
    let node = ClockNode {
        anchor: 0.0,
        anchor_frame: 0,
        rate: 0.0,
    };
    let mut comp = MotionComp::default();
    let mut prov = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
    let mut queue = MotionQueue::default();
    let args = ApplyArgs {
        opx: 0.0,
        speed: 5.0,
        target: [3.0, 4.0, 0.0],
        p4: 1.0,
        p5: 1.0,
        comp_id: 9,
    };
    let out = apply_step(&mut comp, &mut prov, &mut queue, &node, &args, &c);
    assert!(out.step.zero_arm);
    assert!(prov.writes.iter().any(|w| w.notified), "吸附臂 bf00 通知位");
    let landed = prov.pos;
    assert!(
        (landed[0] - 3.0).abs() < 1e-3 && (landed[1] - 4.0).abs() < 1e-3,
        "吸附落点=目标 {landed:?}"
    );
    // 零臂 |v|=0 不过角度门（比 |v|）→角度槽=零元。
    assert_eq!(comp.angle, c.zero_cell, "零臂 v² 不过角度门");
    assert_eq!(comp.state_30 & 2, 0, "尾 e4f0 清位");
    assert!(matches!(out.journal.last(), Some(ApplyStep::StateOff)));
    // 三连确定性写（增补四 C5）：三槽 FLT_MAX 位型。
    let trio = out
        .journal
        .iter()
        .find_map(|s| match s {
            ApplyStep::LimitsInstalled { cap, c4, c8 } => Some((*cap, *c4, *c8)),
            _ => None,
        })
        .expect("三连 journal 行");
    assert_eq!(trio, (0x7f7f_ffff, 0x7f7f_ffff, 0x7f7f_ffff));
    assert_eq!(prov.cap_88.to_bits(), 0x7f7f_ffff);
    assert_eq!(prov.lim_c4.to_bits(), 0x7f7f_ffff);
    assert_eq!(prov.lim_c8.to_bits(), 0x7f7f_ffff);
    // 重臂以夹取 t：零臂 OUT_C=0 → t=min(0,cap,p4)=0 → t'=1e-4 下限。
    let timer = queue
        .entry_by_serial(comp.timer_entry.unwrap())
        .expect("comp+0x1c 条目在队");
    assert!((timer.due - 1.0e-4).abs() < 1e-9);
    // 速度装位：OUT_B=零元 → vel 装零元。
    assert_eq!(prov.vel, [c.zero_cell; 2]);
    // 首施加无预步（comp+0x1c 空）：无后续请求条目。
    assert!(comp.sched_entry.is_none());
    assert_eq!(queue.entries.len(), 1);
}

// 适用范围（增补五事实 AD）：下列步进核用例验证的是「弹道／驱动体的运动
// 步进核」的转录，不是引擎单位行走的还原口径。
#[test]
fn apply_step_projectile_path_and_clamp() {
    // 投射直线步进：OUT_B=(60,80)、|v|=100、夹取双层生效、角度主臂。
    let c = cells(1.0, 1.0);
    let node = ClockNode {
        anchor: 0.0,
        anchor_frame: 0,
        rate: 0.0,
    };
    let mut comp = MotionComp::default();
    let mut prov = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
    let mut queue = MotionQueue {
        next_due: 3.0,
        ..Default::default()
    };
    let args = ApplyArgs {
        opx: 0.0,
        speed: 100.0,
        target: [300.0, 400.0, 0.0],
        p4: 1000.0,
        p5: 1.0,
        comp_id: 1,
    };
    let out = apply_step(&mut comp, &mut prov, &mut queue, &node, &args, &c);
    assert!(!out.step.zero_arm);
    assert!((out.clamped_t - 3.0).abs() < 1e-4, "cap=next_due−sub 夹取");
    assert!(
        (comp.v_magnitude - 100.0).abs() < 0.2,
        "|v|={}",
        comp.v_magnitude
    );
    // 角度主臂（增补四 C3）：OUT_B≈(60,80)→acos(0.6)≈0.9272952（表插值
    // 精度内），y>0 不折叠。
    assert!(
        (comp.angle - 0.927_295_2).abs() < 1e-4,
        "angle={}",
        comp.angle
    );
    // 非吸附：|v|−0=100 ≥ 吸附阈 →无 bf00 写。
    assert!(!prov.writes.iter().any(|w| w.notified));
    // 速度装位=OUT_B。
    assert!(
        (prov.vel[0] - comp.out_b[0]).abs() < 1e-3 && (prov.vel[1] - comp.out_b[1]).abs() < 1e-3
    );
    // 重臂 due=last(0)+min(5,3,1000)=3。
    let e = queue
        .entry_by_serial(comp.timer_entry.unwrap())
        .expect("comp+0x1c 条目在队");
    assert!((e.due - 3.0).abs() < 1e-4);
    assert!((e.interval - 3.0).abs() < 1e-4, "条目 +0x08 t′=夹取后 t");
}
