use super::{FireKind, Scheduler};
use crate::{ExecErrorKind, Handle, Interp};

#[test]
fn periodic_deadlines_are_exact_for_two_hours_at_twenty_hz() {
    let mut sched = Scheduler::new();
    sched.add_timer(Handle(1));
    sched.timer_start(Handle(1), 0.1, true, Some("tick".into()));
    for tick in 1..=144_000 {
        let jobs = sched.advance(0.05);
        assert_eq!(jobs.len(), usize::from(tick % 2 == 0), "tick {tick}");
    }
    assert_eq!(sched.game_time(), 7200.0);
    assert_eq!(sched.timer_remaining(Handle(1)), 0.1);
}

#[test]
fn timer_and_delayed_damage_share_integer_deadlines_and_arm_order() {
    let mut sched = Scheduler::new();
    sched.add_timer(Handle(1));
    sched.timer_start(Handle(1), 0.3, false, Some("before".into()));
    sched.arm_damage(0.3, Handle(9), 0.0, 0.0, 1.0, 5.0);
    sched.add_internal_timer(Handle(2), Handle(3), 0.3, false);
    for _ in 0..5 {
        assert!(sched.advance(0.05).is_empty());
    }
    let jobs = sched.advance(0.05);
    assert_eq!(jobs.len(), 3);
    assert!(matches!(
        jobs[0].kind,
        FireKind::Handler {
            timer: Handle(1),
            ..
        }
    ));
    assert!(matches!(
        jobs[1].kind,
        FireKind::Damage {
            source: Handle(9),
            ..
        }
    ));
    assert!(matches!(
        jobs[2].kind,
        FireKind::Trigger {
            trigger: Handle(3),
            ..
        }
    ));
    assert!(sched.advance(0.05).is_empty());
}

#[test]
fn pause_and_resume_keep_decimal_deadlines_exact() {
    let mut sched = Scheduler::new();
    sched.add_timer(Handle(1));
    sched.timer_start(Handle(1), 0.3, false, Some("tick".into()));
    assert!(sched.advance(0.1).is_empty());
    sched.pause_timer(Handle(1));
    for _ in 0..200 {
        assert!(sched.advance(0.05).is_empty());
    }
    assert_eq!(sched.timer_elapsed(Handle(1)), 0.1);
    assert_eq!(sched.timer_remaining(Handle(1)), 0.2);
    sched.resume_timer(Handle(1));
    for _ in 0..3 {
        assert!(sched.advance(0.05).is_empty());
    }
    assert_eq!(sched.advance(0.05).len(), 1);
    assert_eq!(sched.timer_elapsed(Handle(1)), 0.3);
    assert_eq!(sched.timer_remaining(Handle(1)), 0.0);
    sched.timer_start(Handle(1), 0.1, false, Some("rearmed".into()));
    assert!(sched.advance(0.05).is_empty());
    assert_eq!(sched.advance(0.05).len(), 1);
    assert_eq!(sched.timer_timeout(Handle(1)), 0.1);
}

#[test]
fn invalid_host_step_does_not_advance_or_fire_and_zero_still_pumps() {
    let script = w3jass::parse(concat!(
        "native CreateTimer takes nothing returns timer\n",
        "native TimerStart takes timer t, real d, boolean p, code c returns nothing\n",
        "globals\ninteger fired = 0\nendglobals\n",
        "function hit takes nothing returns nothing\nset fired = fired + 1\nendfunction\n",
        "function main takes nothing returns nothing\n",
        "call TimerStart(CreateTimer(), 0.0, false, function hit)\nendfunction\n"
    ))
    .unwrap();
    let units = [script];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    vm.call("main").unwrap();
    let before = vm.global_snapshot();
    for dt in [-0.1, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            vm.advance_clock(dt).unwrap_err().kind,
            ExecErrorKind::InvalidTimeStep
        );
        assert_eq!(vm.game_time(), 0.0);
        assert_eq!(vm.global_snapshot(), before);
    }
    vm.advance_clock(0.0).unwrap();
    assert_eq!(vm.global("fired"), Some(&crate::Value::Int(1)));
}
