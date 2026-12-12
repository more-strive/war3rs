// 适用范围（增补五事实 AD）：下列链级用例验证的是「弹道／驱动体运动步进
// 核在单位输入上自洽」，不是引擎单位行走的还原口径。
use super::super::unit_orders::UnitOrderMasks;
use super::*;

fn cells(p4: f32, quantum: f32) -> MotionChainCells {
    MotionChainCells {
        motion: MotionCells {
            zero_cell: 0.0,
            // 门 2 乘子=Δt² 候选（DAT_6fbc6a48 运行期值）：0.25 即
            // reach=speed·0.5s；本组测试目标与逐段剩余均 >reach=主臂全程。
            step_gate: 0.25,
            tail_window: 1.0,
            cap_subtrahend: 0.0,
            quantum,
        },
        p4,
        p5: 1.0,
        // 地图域：下界 −1e9、上界未供给、余量 0 ⇒ 钳制恒等。
        map_lo_x: -1.0e9,
        map_lo_y: -1.0e9,
        map_hi_x: None,
        map_hi_y: None,
        map_margin: 0.0,
    }
}

fn approx(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() < eps
}

#[test]
fn map_domain_clamp_two_sided() {
    // FUN_6f02f150（增补五 C11）：每轴 v∈[下界, 上界−余量]；界内原值。
    let mut c = cells(1.0, 0.05);
    c.map_lo_x = -100.0;
    c.map_lo_y = -200.0;
    c.map_hi_x = Some(1000.0);
    c.map_hi_y = Some(2000.0);
    assert_eq!(map_domain_clamp([-150.0, 0.0], &c), [-100.0, 0.0]);
    assert_eq!(map_domain_clamp([0.0, -250.0], &c), [0.0, -200.0]);
    // 余量位形：上界减余量、界内原值（R35「界内两轴各减余量」读法作废）。
    c.map_margin = 1.0;
    assert_eq!(map_domain_clamp([50.0, -250.0], &c), [50.0, -200.0]);
    assert_eq!(map_domain_clamp([1000.0, 2000.0], &c), [999.0, 1999.0]);
    // 上界未供给：该轴只钳下界。
    c.map_hi_x = None;
    assert_eq!(map_domain_clamp([1000.0, 2000.0], &c), [1000.0, 1999.0]);
}

#[test]
fn straight_line_frame_positions_and_arrival() {
    // V-M1：dist=500/speed=100→OUT_C=5s；p4=1s；dt=0.05。
    //
    // 再施加节拍（增补五 C16 后＝逐帧；asm 推导——fba0 头的预步惰建
    // 'e~jp'〔due=last+1e-4〕，同一调用尾的重臂被 `[queue+0x48]−夹取减数`
    // 钳到 1e-4 ⇒ 下一帧 'e~jp'〔第二支：摘 +0x20 槽〕与定时条目〔预步〕
    // 先后到期，周而复始）。零臂 reach=speed·√step_gate=50：进入 reach 的
    // 首帧吸附到目标。（R35「p4 整秒检查、t=5.00 到达」是 +0x20 槽永不摘
    // 的旧承载——勘正候选 18。）前提仍是产品的再施加承载（引擎再施加来路
    // ＝弹道更新体，节拍未证）。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 300.0, 400.0, &[1]);
    // 装载即首施加：位置=0（vel 装位≈(60,80)，软浮点截断容差）。
    assert_eq!(rt.position(1), Some([0.0, 0.0]));
    let v0 = rt.velocity(1).unwrap();
    assert!(
        approx(v0[0], 60.0, 1e-2) && approx(v0[1], 80.0, 1e-2),
        "vel={v0:?}"
    );
    let dt = 0.05f32;
    let mut arrival_t = None;
    for i in 1..=120 {
        rt.drive(0, dt);
        let t = i as f32 * dt;
        let p = rt.position(1).unwrap();
        let landed = approx(p[0], 300.0, 1e-3) && approx(p[1], 400.0, 1e-3);
        if landed && rt.velocity(1) == Some([0.0, 0.0]) {
            arrival_t = Some(t);
            break;
        }
        // 在途：位置=起点+方向·速度·t（容差 2.0）。
        let expect = [100.0 * t * 0.6, 100.0 * t * 0.8];
        assert!(
            approx(p[0], expect[0], 2.0) && approx(p[1], expect[1], 2.0),
            "t={t} p={p:?} expect={expect:?}"
        );
    }
    // 到达帧＝剩余距离落入 reach 的首帧：t∈[5−reach/speed, 5]=[4.5, 5.0]。
    let arrival_t = arrival_t.expect("未到达");
    assert!(
        arrival_t >= 4.5 - dt / 2.0 && arrival_t <= 5.0 + dt / 2.0,
        "到达帧 t={arrival_t}"
    );
    // 吸附把逐帧再锚定的软浮点累积漂移收敛到精确目标。
    let arrived = rt.position(1).unwrap();
    assert_eq!(arrived, [300.0, 400.0], "吸附落点={arrived:?}");
    rt.drive(0, dt);
    assert_eq!(rt.velocity(1), Some([0.0, 0.0]));
    assert!(rt
        .journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::ArrivalDetached { .. })));
    // 到达后 drive 零位移。
    for _ in 0..10 {
        rt.drive(0, dt);
    }
    assert_eq!(rt.position(1), Some(arrived), "到达后位置冻结");
    // 0xd019c 事件序：装载无发射体（引擎=装载族直调 6f6b6700→773bf0
    // 尾发射——同发）；到期施加每发一发。
    let emits = rt
        .journal()
        .iter()
        .filter(|r| matches!(r, MotionChainRow::MotionEventEmitted { .. }))
        .count();
    assert!(emits >= 2, "事件数={emits}");
}

#[test]
fn stop_halts_via_reset_station() {
    // V-M5：中途 0xd0004〔注册表 stop——WSIM-EV13 勘正〕→死亡门活臂受理+复位站→位置冻结。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
    for _ in 0..10 {
        rt.drive(0, 0.05);
    }
    let before = rt.position(1).unwrap();
    assert!(before[0] > 0.0);
    let out = rt.consume_immediate_command(ORDER_STOP, &[1]);
    assert_eq!(out, vec![(1, OrderIntake::Accepted)]);
    assert_eq!(rt.velocity(1), Some([0.0, 0.0]), "复位站清零");
    for _ in 0..10 {
        rt.drive(0, 0.05);
    }
    assert_eq!(rt.position(1), Some(before), "停止后冻结");
    assert!(rt
        .journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::ResetStation { .. })));
}

#[test]
fn pause_gate_and_resume() {
    // V-M6：queue+0x4c bit0→零点火零位移；清位恢复。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
    rt.set_paused(true);
    let p0 = rt.position(1).unwrap();
    for _ in 0..20 {
        rt.drive(0, 0.05);
    }
    assert_eq!(rt.position(1), Some(p0), "暂停=冻结");
    rt.set_paused(false);
    for _ in 0..10 {
        rt.drive(0, 0.05);
    }
    assert!(rt.position(1).unwrap()[0] > p0[0] + 10.0, "恢复后前进");
}

#[test]
fn reorder_suppresses_old_entry() {
    // V-M4：中途新点单→旧条目 |=0x10000 抑制→转向新目标。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
    for _ in 0..6 {
        rt.drive(0, 0.05);
    }
    // 重下令（反向）。
    rt.consume_point_command(ORDER_MOVE, -1000.0, 0.0, &[1]);
    let v = rt.velocity(1).unwrap();
    assert!(v[0] < 0.0, "转向：vx={v:?}");
    for _ in 0..20 {
        rt.drive(0, 0.05);
    }
    // 旧条目抑制行存在。
    assert!(rt
        .journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::SuppressedOld { .. })));
    let p = rt.position(1).unwrap();
    assert!(p[0] < 0.0, "回撤：p={p:?}");
}

#[test]
fn removal_stops_and_freezes() {
    // V-M7：复位+条目移除+drive 零效。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
    for _ in 0..6 {
        rt.drive(0, 0.05);
    }
    let before = rt.position(1).unwrap();
    rt.remove_unit(1);
    for _ in 0..20 {
        rt.drive(0, 0.05);
    }
    assert_eq!(rt.position(1), Some(before), "移除后冻结");
    assert_eq!(rt.velocity(1), Some([0.0, 0.0]));
    // 移除后新单：接单面照常（记录域），执行零效。
    let out = rt.consume_point_command(ORDER_MOVE, 500.0, 0.0, &[1]);
    assert_eq!(out, vec![(1, OrderIntake::Accepted)]);
    for _ in 0..10 {
        rt.drive(0, 0.05);
    }
    assert_eq!(rt.position(1), Some(before), "移除单位不再移动");
}

#[test]
fn target_correction_and_cantpath_rows() {
    // V-M2/V-M3：修正闭包显式供给（环回退产品面）。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    // 障碍：目标被改写到 (50,0)。
    rt.consume_point_command_with_probe(ORDER_MOVE, 300.0, 0.0, &[1], &mut |_, p| {
        if p == [300.0, 0.0] {
            ([60.0, 0.0], false)
        } else {
            (p, false)
        }
    });
    let v = rt.velocity(1).unwrap();
    assert!(
        approx(v[0], 100.0, 1e-2) && approx(v[1], 0.0, 1e-2),
        "朝修正点 v={v:?}"
    );
    assert!(rt
        .journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::TargetCorrected { .. })));
    // 不可达：放弃站→CantPath 行+回退点施加。
    rt.attach_unit(2, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.consume_point_command_with_probe(ORDER_MOVE, 999.0, 0.0, &[2], &mut |_, p| (p, true));
    assert!(rt
        .journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::CantPath { .. })));
}

#[test]
fn two_units_share_queue_without_cross_talk() {
    // 多单位共队：条目互不串扰（索引复原+按 comp 脱离）。逐帧再施加节拍
    // （见 V-M1 注）下各员在剩余距离落入各自 reach 的首帧到达：员 1
    // reach=100·0.5=50（t≈0.5s 到站）、员 2 reach=50·0.5=25（t≈1.3s 到站）
    // ——t=1.0s 时员 1 已到、员 2 仍在途。
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells(1.0, 0.05));
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
    rt.attach_unit(2, UnitOrderMasks::open(1, 1), 0, 50.0, 10.0, 0.0);
    rt.consume_point_command(ORDER_MOVE, 100.0, 0.0, &[1]);
    rt.consume_point_command(ORDER_MOVE, 100.0, 0.0, &[2]);
    for _ in 0..20 {
        rt.drive(0, 0.05);
    }
    let p1 = rt.position(1).unwrap();
    let p2 = rt.position(2).unwrap();
    // 单位 1 速度 100 先到 (100,0)；单位 2 速度 50 在途中（t=1.0：10+50）。
    assert!(
        approx(p1[0], 100.0, 1.0) && approx(p1[1], 0.0, 1.0),
        "p1={p1:?}"
    );
    assert!(approx(p2[0], 10.0 + 50.0 * 1.0, 2.0), "p2={p2:?}");
    // 单位 2 继续到站。
    for _ in 0..20 {
        rt.drive(0, 0.05);
    }
    let p2 = rt.position(2).unwrap();
    assert!(approx(p2[0], 100.0, 1.0), "p2 到站={p2:?}");
}
