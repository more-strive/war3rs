//! E-0250 接单与未闭合执行验收：成功接单不伪装运动成功。
//! 输入=显式单位/速度/订单；预期=记录及返码匹配事实A/J/K，
//! R-UC/R-UM 未闭分支全部 Pending，位置及写链零变化。
use war3::netcmd::{decode_payload, WireValue};
use war3::world_order::UnitOrder;
use war3::world_runtime::unit_orders::*;

fn gate() -> StepperInputs {
    StepperInputs {
        speed: 100.0,
        param4: 0.25,
        dt_sq_gate: 0.0625,
        mgr_step_cap: 10.0,
    }
}
fn runtime(speed: f32) -> UnitCommandRuntime {
    let mut rt = UnitCommandRuntime::new();
    rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, speed, 25.0, 0.0);
    rt
}
#[test]
fn move_then_stop_or_hold_remains_pending_without_position_writes() {
    for order in [ORDER_STOP, ORDER_HOLD] {
        let mut rt = runtime(100.0);
        assert_eq!(
            rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]),
            vec![(1, OrderIntake::Accepted)]
        );
        assert_eq!(
            rt.tick(&gate()),
            vec![(1, MovementPending::StepComposition)]
        );
        assert_eq!(
            rt.consume_immediate_command(order, &[1]),
            vec![(1, OrderIntake::Accepted)]
        );
        for _ in 0..3 {
            assert_eq!(rt.tick(&gate()), vec![(1, MovementPending::OrderExecution)]);
        }
        assert_eq!(rt.position(1), Some([25.0, 0.0]));
        assert!(rt.journal().iter().any(|r| matches!(
            r,
            UnitCmdJournalRow::ExecutionPending {
                reason: MovementPending::OrderExecution,
                ..
            }
        )));
    }
}
#[test]
fn zero_speed_never_teleports() {
    for speed in [0.0, -1.0] {
        let mut rt = runtime(speed);
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
        assert_eq!(
            rt.tick(&gate()),
            vec![(1, MovementPending::ZeroSpeedScheduling)]
        );
        assert_eq!(rt.position(1), Some([25.0, 0.0]));
    }
}
#[test]
fn wire_decodes_into_intake_but_execution_stays_pending() {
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
    assert_eq!(
        rt.tick(&gate()),
        vec![(1, MovementPending::StepComposition)]
    );
    assert_eq!(rt.position(1), Some([25.0, 0.0]));
}
#[test]
fn rejected_order_does_not_schedule_execution() {
    let mut rt = runtime(100.0);
    assert_eq!(
        rt.consume_point_command(0xd999, 0.0, 0.0, &[1]),
        vec![(1, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED))]
    );
    assert!(rt.tick(&gate()).is_empty());
    assert_eq!(rt.order_of(1).unwrap().current_id, ORDER_NONE);
    assert_eq!(rt.position(1), Some([25.0, 0.0]));
}
#[test]
fn explicit_position_write_primitive_preserves_order() {
    let mut provider = PositionProvider::new(1.0, 2.0);
    let event = provider.write([3.0, 4.0], true);
    assert_eq!(event.old, [1.0, 2.0]);
    assert_eq!(event.new, [3.0, 4.0]);
    assert!(event.notified);
    assert_eq!(provider.writes, vec![event]);
    assert_eq!(provider.pending, [3.0, 4.0]);
    assert_eq!(
        provider.current,
        [1.0, 2.0],
        "R-UC-4 未闭，不伪造现行位同步"
    );
    let silent = provider.write([5.0, 6.0], false);
    assert!(!silent.notified);
    assert_eq!(provider.writes, vec![event, silent]);
}
#[test]
fn finite_clamp_members_follow_comparisons() {
    assert_eq!(clamp_step_time(1.0, 10.0, 0.25), 0.25);
    assert_eq!(clamp_step_time(1.0, 0.1, 0.25), 0.1);
    assert_eq!(clamp_step_time(0.05, 10.0, 0.25), 0.05);
}
