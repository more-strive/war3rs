//! E-0250 接单与执行链验收（2026-11-18 移动窗升级版）。
//! 输入=显式单位/速度/订单；预期=记录及返码匹配事实A/J/K；
//! 执行链已接线（motion_chain）：受点单→装载首施加→vel 装位；
//! 零/负速=门 1 零臂（vel=零元、位置不动）；stop=复位站停走；
//! 拒单=零调度零位移；wire 解码→接单直通。
//!
//! 适用范围（E-0250 增补五事实 AD）：接单面（订单记录／推入三型）是单位侧
//! 已证面；装载后的步进核＝弹道／驱动体的运动步进，不是单位行走的还原口径。
use war3::netcmd::{decode_payload, WireValue};
use war3::world_order::UnitOrder;
use war3::world_runtime::motion_chain::{MotionChainCells, MotionChainRow, UnitCommandRuntime};
use war3::world_runtime::motion_exec::MotionCells;
use war3::world_runtime::unit_orders::*;

fn cells() -> MotionChainCells {
    MotionChainCells {
        motion: MotionCells {
            zero_cell: 0.0,
            step_gate: 0.25,
            tail_window: 1.0,
            cap_subtrahend: 0.0,
            quantum: 0.05,
        },
        p4: 1.0,
        p5: 1.0,
        // 地图域：下界 −1e9、上界未供给、余量 0 ⇒ 钳制恒等。
        map_lo_x: -1.0e9,
        map_lo_y: -1.0e9,
        map_hi_x: None,
        map_hi_y: None,
        map_margin: 0.0,
    }
}

fn runtime(speed: f32) -> UnitCommandRuntime {
    let mut rt = UnitCommandRuntime::new();
    rt.set_cells(cells());
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, speed, 25.0, 0.0);
    rt
}

#[test]
fn move_then_stop_or_hold_halts_or_records() {
    // stop：move 后 0xd0004〔注册表 stop——WSIM-EV13 勘正〕→死亡门活臂+复位站停走（位置冻结）。
    let mut rt = runtime(100.0);
    assert_eq!(
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]),
        vec![(1, OrderIntake::Accepted)]
    );
    for _ in 0..4 {
        rt.drive(0, 0.05);
    }
    let before = rt.position(1).unwrap();
    assert!(before[0] > 25.0, "已前进：{before:?}");
    assert_eq!(
        rt.consume_immediate_command(ORDER_STOP, &[1]),
        vec![(1, OrderIntake::Accepted)]
    );
    for _ in 0..4 {
        rt.drive(0, 0.05);
    }
    assert_eq!(rt.position(1), Some(before), "stop 后冻结");
    assert_eq!(rt.velocity(1), Some([0.0, 0.0]));

    // hold：0xd0019〔注册表 holdposition——WSIM-EV13 勘误升格〕→立即集受理（写记录）+停走（G3 行为带未档——复位站
    // 承载；记录点残留=引擎写方未证不代清）。
    let mut rt = runtime(100.0);
    rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
    for _ in 0..4 {
        rt.drive(0, 0.05);
    }
    let before = rt.position(1).unwrap();
    assert_eq!(
        rt.consume_immediate_command(ORDER_HOLD, &[1]),
        vec![(1, OrderIntake::Accepted)]
    );
    assert_eq!(rt.order_of(1).unwrap().current_id, ORDER_HOLD);
    assert_eq!(rt.velocity(1), Some([0.0, 0.0]), "hold 停走");
    for _ in 0..4 {
        rt.drive(0, 0.05);
    }
    assert_eq!(rt.position(1), Some(before), "hold 后冻结");
}

#[test]
fn zero_speed_never_teleports() {
    // 门 1 零臂：零/负速→OUT_B=零元→vel 装零、位置恒定（V8/V9）。
    for speed in [0.0, -1.0] {
        let mut rt = runtime(speed);
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
        assert_eq!(rt.velocity(1), Some([0.0, 0.0]), "零臂 vel=零元");
        for _ in 0..4 {
            rt.drive(0, 0.05);
        }
        assert_eq!(rt.position(1), Some([25.0, 0.0]));
    }
}

#[test]
fn wire_decodes_into_intake_and_loads() {
    let order = UnitOrder::point_order(ORDER_MOVE, 10.0, 20.0);
    let bytes = order.encode().unwrap();
    assert_eq!(bytes.len(), 22);
    let values = decode_payload(0x11, &bytes).unwrap();
    let [WireValue::Word(_), WireValue::Dword(id), WireValue::Dword(x), WireValue::Dword(y), ..] =
        values.as_slice()
    else {
        panic!("22B wire fields")
    };
    let mut rt = runtime(100.0);
    assert_eq!(
        rt.consume_point_command(*id, f32::from_bits(*x), f32::from_bits(*y), &[1]),
        vec![(1, OrderIntake::Accepted)]
    );
    assert_eq!(rt.order_of(1).unwrap().point, Some([10.0, 20.0]));
    // 装载即首施加：vel 朝 (10,20) 方向幅值=速度（dist≈32>reach 50？——
    // dist=√(15²+20²)=25<reach(50)→门 2 零臂→吸附落点。改远目标验证
    // 装载方向）。
    let mut rt2 = runtime(100.0);
    rt2.consume_point_command(ORDER_MOVE, 25.0 + 3000.0, 4000.0, &[1]);
    let v = rt2.velocity(1).unwrap();
    assert!(v[0] > 0.0 && v[1] > 0.0 && (v[0] * v[0] + v[1] * v[1]).sqrt() > 99.0);
    assert!(rt2
        .journal()
        .iter()
        .any(|r| matches!(r, MotionChainRow::LoaderApplied { .. })));
}

#[test]
fn rejected_order_does_not_schedule_execution() {
    let mut rt = runtime(100.0);
    assert_eq!(
        rt.consume_point_command(0xd999, 0.0, 0.0, &[1]),
        vec![(1, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED))]
    );
    for _ in 0..4 {
        rt.drive(0, 0.05);
    }
    assert!(rt.queue().entries.is_empty(), "零调度");
    assert_eq!(rt.order_of(1).unwrap().current_id, ORDER_NONE);
    assert_eq!(rt.position(1), Some([25.0, 0.0]));
}

#[test]
fn position_single_source_faces_agree() {
    // 位置单一源：同一时刻三读面（当前/显式时刻/世界帧）一致。
    let mut rt = runtime(100.0);
    rt.consume_point_command(ORDER_MOVE, 1025.0, 0.0, &[1]);
    for _ in 0..6 {
        rt.drive(0, 0.05);
    }
    let t = rt.world_t();
    let a = rt.position(1).unwrap();
    let b = rt.position_at(1, t).unwrap();
    assert_eq!(a, b);
    let v = rt.velocity(1).unwrap();
    // 外插一致性：t±dt 的位置差=±vel·dt。
    let later = rt.position_at(1, t + 0.1).unwrap();
    assert!((later[0] - a[0] - v[0] * 0.1).abs() < 1e-2);
}

#[test]
fn clamp_follows_asm_two_level_min() {
    // unit_orders::clamp_step_time 已并入 motion_exec::clamp_step 单一源
    // （同证据：两层 min；NaN 边缘=COMISS/CMOVA/JBE 正向式）。
    use war3::world_runtime::motion_exec::clamp_step;
    let cells = MotionCells {
        zero_cell: 0.0,
        cap_subtrahend: 0.0,
        ..cells().motion
    };
    assert_eq!(clamp_step(1.0, 10.0, &cells, 0.25), 0.25);
    assert_eq!(clamp_step(1.0, 0.1, &cells, 0.25), 0.1);
    assert_eq!(clamp_step(0.05, 10.0, &cells, 0.25), 0.05);
    // NaN 不夹取第一段（COMISS unordered→JBE skip）。
    assert!(clamp_step(f32::NAN, 10.0, &cells, 0.25).is_nan());
}
