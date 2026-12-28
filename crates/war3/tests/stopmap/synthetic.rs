//! 规则自检（合成条目）：盘点实跑里恒不出现的停点规则在这里逐条过一遍——实跑测不到的
//! 分支不留未测代码（规则错了，等真停点出现时表就漏）。覆盖：VM 出口码≠1（T-EXIT）／
//! T-ERR／T-NOTFOUND／T-REJ／T-EVAL＋分发站例程结局／世界钟六规则／单位命令四规则＋
//! 接单结局／站路由七结局／分发事件三结局／带戳输入拒面／编译期界外清单两类／〈init〉链
//! 结局／引导站／命令泵错误／语料闭包行；以及源内排序（帧→源→seq）。
//!
//! 只断言规则给到的 (源, 规则, 类别) 与首现帧，不断言拒因文本（文本随实现演进）。

use war3::game_input::{
    InputClass, InputOrigin, ModifierSnapshot, StampDisposition, StampedAuditRow,
};
use war3::jass::{
    EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_ERROR, EXIT_FUNC_NOT_FOUND, EXIT_OP_LIMIT,
};
use war3::netcmd::chain::{ChainEvent, ChainEventOutcome, ChainStation};
use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::script_runtime::trigger_events::{self, DispatchOutcome};
use war3::tick_runtime::JournalOp;
use war3::world_entry::{ChainRoute, ChainRouteOutcome};
use war3::world_runtime::ai::drive::{AiUnitFailure, DriveNote, DrivePhase, ThreadDisposition};
use war3::world_runtime::motion_chain::MotionChainRow;
use war3::world_runtime::unit_orders::OrderIntake;

use super::dump::{F_COMPILE, F_CONFIG, F_GATE, F_WORLD};
use super::select::{self, Names};
use war3::script_runtime::compiler::CompileUnsupported;

type Key = (&'static str, &'static str, &'static str);

fn exit(code: u32) -> VmExit {
    VmExit {
        code,
        return_value: None,
        dispatched: 7,
    }
}

fn names() -> Names<'static> {
    Names {
        entry_name: &|_| None,
        unit_owner: &|_| None,
    }
}

fn key(s: Option<select::StopRow>) -> Option<Key> {
    s.map(|s| (s.source, s.rule, s.family))
}

#[test]
fn stopmap_rules_on_synthetic_entries() {
    let names = names();
    let bad = || VmError::NativeUnsupported {
        name: "Foo".into(),
        what: "未取证",
        anchor: 0x6f1f_2020,
    };

    // ── 触发器事件 journal ──
    for (code, want) in [
        (EXIT_COMPLETED, None),
        (
            EXIT_OP_LIMIT,
            Some(("trigger-journal", "T-EXIT", "Pending")),
        ),
        (
            EXIT_FUNC_NOT_FOUND,
            Some(("trigger-journal", "T-EXIT", "native")),
        ),
        (EXIT_ERROR, Some(("trigger-journal", "T-EXIT", "结构化拒"))),
        (
            EXIT_DIV_BY_ZERO,
            Some(("trigger-journal", "T-EXIT", "结构化拒")),
        ),
        (9, Some(("trigger-journal", "T-EXIT", "Unsupported"))),
    ] {
        for op in [
            TriggerJournalOp::HostRun {
                name: "main".into(),
                ran: true,
                outcome: Some(Ok(exit(code))),
            },
            TriggerJournalOp::ActionRun {
                entry: 3,
                outcome: Ok(exit(code)),
            },
            // 条件叶逐条调码行（E-0211 增补Z）——与动作行同两规则。
            TriggerJournalOp::ConditionRun {
                trigger: 1,
                entry: 3,
                outcome: Ok(exit(code)),
            },
            TriggerJournalOp::TimerHandlerRun {
                handle: 5,
                entry: 3,
                outcome: Ok(exit(code)),
            },
            TriggerJournalOp::ForGroupMemberRun {
                group: 1,
                entry: 3,
                member: 9,
                outcome: Ok(exit(code)),
            },
        ] {
            assert_eq!(key(select::trigger(1, 0, 25, &op, &names)), want, "{op:?}");
        }
    }
    for op in [
        TriggerJournalOp::HostRun {
            name: "main".into(),
            ran: true,
            outcome: Some(Err(bad())),
        },
        TriggerJournalOp::ActionRun {
            entry: 3,
            outcome: Err(bad()),
        },
        TriggerJournalOp::ConditionRun {
            trigger: 1,
            entry: 3,
            outcome: Err(bad()),
        },
        TriggerJournalOp::TimerHandlerRun {
            handle: 5,
            entry: 3,
            outcome: Err(bad()),
        },
        TriggerJournalOp::ForGroupMemberRun {
            group: 1,
            entry: 3,
            member: 9,
            outcome: Err(bad()),
        },
    ] {
        let s = select::trigger(1, 0, 25, &op, &names).expect("Err＝停点");
        assert_eq!(
            (s.source, s.rule, s.family),
            ("trigger-journal", "T-ERR", "结构化拒")
        );
        assert_eq!((s.name.as_str(), s.anchor.as_str()), ("Foo", "0x6f1f2020"));
    }
    let s = select::trigger(
        1,
        0,
        25,
        &TriggerJournalOp::HostRun {
            name: "nope".into(),
            ran: false,
            outcome: None,
        },
        &names,
    )
    .expect("ran=false＝停点");
    assert_eq!(
        (s.rule, s.family, s.context.as_str()),
        ("T-NOTFOUND", "native", "HostRun:nope")
    );
    let s = select::trigger(
        1,
        0,
        25,
        &TriggerJournalOp::RegistrationRejected {
            native: "TriggerRegisterTimerEvent",
            va: 0x6f1f_2020,
        },
        &names,
    )
    .expect("注册拒＝停点");
    assert_eq!((s.rule, s.family), ("T-REJ", "结构化拒"));
    for (outcome, rule) in [
        (
            DispatchOutcome::EvalBlocked {
                what: "P②",
                anchor: 0x6f27_9170,
            },
            "T-EVAL",
        ),
        (DispatchOutcome::TriggerNotResolved, ""),
        (DispatchOutcome::Disabled, ""),
        (DispatchOutcome::PendingDecrement { remaining: 1 }, ""),
        (DispatchOutcome::SourceInvalid, ""),
        (
            DispatchOutcome::Fired(trigger_events::FireReport {
                eval_count_058: 1,
                kind_gate_open: true,
                evaluated: true,
                eval_passed: true,
                exec_count_05c: 1,
                actions_queued: 0,
            }),
            "",
        ),
    ] {
        let got = key(select::trigger(
            1,
            0,
            25,
            &TriggerJournalOp::Dispatched {
                trigger: 4,
                key: 0x80200,
                outcome,
            },
            &names,
        ));
        assert_eq!(
            got,
            (!rule.is_empty()).then_some(("trigger-journal", "T-EVAL", "结构化拒")),
            "{outcome:?}"
        );
    }

    // ── 世界钟 journal ──
    for (op, want) in [
        (
            JournalOp::BufferDepleted,
            Some(("tick-journal", "K-DEPLETED", "Pending")),
        ),
        (
            JournalOp::GateClosed { state: 2 },
            Some(("tick-journal", "K-GATE", "Pending")),
        ),
        (
            JournalOp::StateMirrorConflict {
                clock: 3,
                record: 2,
            },
            Some(("tick-journal", "K-CONFLICT", "结构化拒")),
        ),
        (
            JournalOp::TimerDomainTap { gate_open: false },
            Some(("tick-journal", "K-TIMERGATE", "Pending")),
        ),
        (JournalOp::TimerDomainTap { gate_open: true }, None),
        (JournalOp::ScriptHookRegistered { session_va: 1 }, None),
        (JournalOp::HandlersRegistered { station_va: 1 }, None),
        (JournalOp::HandlersUnregistered { station_va: 1 }, None),
        (
            JournalOp::PauseFlagFlip {
                before: 0,
                after: 1,
            },
            None,
        ),
        (JournalOp::StateWriteTurnTail { from: 1, to: 2 }, None),
    ] {
        assert_eq!(key(select::tick(1, 0, 25, &op)), want, "{op:?}");
    }
    for (proceed, called, accepted, is_stop) in [
        (false, false, false, true),
        (true, true, false, true),
        (true, false, false, false),
        (true, true, true, false),
    ] {
        let got = key(select::tick(
            1,
            0,
            25,
            &JournalOp::ObserverDispatch {
                subcode: 1,
                sender: 0xff,
                body_ran: false,
                proceed,
                judgment: 0,
                station_called: called,
                station_accepted: accepted,
                state_before: 0,
                state_after: 0,
            },
        ));
        assert_eq!(
            got,
            is_stop.then_some(("tick-journal", "K-OBSERVER", "结构化拒")),
            "proceed:{proceed} called:{called} accepted:{accepted}"
        );
    }
    // ObserverSaveArm：proceed=false＝停点。
    for (proceed, is_stop) in [(false, true), (true, false)] {
        let got = key(select::tick(
            1,
            0,
            25,
            &JournalOp::ObserverSaveArm {
                sender: 0,
                proceed,
                save_pause_ret: 0,
                fallback_ui_pause: false,
                timer_emission: false,
                session_gate_104: false,
                sender_bookkeeping: false,
                state_before: 0,
                state_after: 0,
            },
        ));
        assert_eq!(
            got,
            is_stop.then_some(("tick-journal", "K-SAVEARM", "结构化拒")),
            "proceed:{proceed}"
        );
    }

    // ── 单位命令 journal ──
    let owner_of = |_: u32| Some(3i32);
    for (outcome, want) in [
        (
            OrderIntake::Rejected(0xb8),
            Some(("unit-orders", "U-INTAKE", "结构化拒")),
        ),
        (
            OrderIntake::OwnerSupportUnclosed,
            Some(("unit-orders", "U-INTAKE", "Pending")),
        ),
        (OrderIntake::Accepted, None),
    ] {
        let row = MotionChainRow::Intake {
            unit: 7,
            point_intake: true,
            order_id: 0x10,
            outcome: outcome.clone(),
        };
        let s = select::unit_order(0, 0, 25, &row, &owner_of);
        assert_eq!(key(s.clone()), want, "{outcome:?}");
        if let Some(s) = s {
            assert_eq!(s.player, "3", "玩家列由实体号回填");
        }
    }
    for (row, want) in [
        (
            MotionChainRow::CantPath {
                unit: 7,
                fallback: [0.0, 0.0],
            },
            Some(("unit-orders", "U-CANTPATH", "命令")),
        ),
        (
            MotionChainRow::ZeroSpeedHeld {
                unit: 7,
                order_id: 1,
            },
            Some(("unit-orders", "U-ZEROSPEED", "Pending")),
        ),
        (
            MotionChainRow::TargetCorrected {
                unit: 7,
                from: [0.0, 0.0],
                to: [1.0, 1.0],
                gave_up: true,
            },
            Some(("unit-orders", "U-GAVEUP", "命令")),
        ),
        (
            MotionChainRow::TargetCorrected {
                unit: 7,
                from: [0.0, 0.0],
                to: [1.0, 1.0],
                gave_up: false,
            },
            None,
        ),
        (MotionChainRow::SuppressedOld { unit: 7 }, None),
    ] {
        assert_eq!(
            key(select::unit_order(0, 0, 25, &row, &owner_of)),
            want,
            "{row:?}"
        );
    }

    // ── 记录流站路由 ──
    for (outcome, is_stop) in [
        (ChainRouteOutcome::Unsupported, true),
        (ChainRouteOutcome::ParseError { len: 2 }, true),
        (ChainRouteOutcome::JoinParamsMissing, true),
        (ChainRouteOutcome::SlotError, true),
        (
            ChainRouteOutcome::Join {
                full: true,
                accepted: false,
            },
            true,
        ),
        (
            ChainRouteOutcome::Join {
                full: true,
                accepted: true,
            },
            false,
        ),
        (
            ChainRouteOutcome::State3 {
                accepted: false,
                world_start_queued: false,
            },
            true,
        ),
        (
            ChainRouteOutcome::State3 {
                accepted: true,
                world_start_queued: true,
            },
            false,
        ),
        (ChainRouteOutcome::Playing { accepted: false }, true),
        (ChainRouteOutcome::Playing { accepted: true }, false),
    ] {
        let r = ChainRoute {
            frame: 0x1b,
            class: None,
            kind: Some(1),
            slot: 0,
            outcome,
            state_before: 0,
            state_after: 0,
        };
        assert_eq!(
            key(select::route(0, 0, 25, &r)),
            is_stop.then_some(("chain-routes", "R-ROUTE", "命令")),
            "{outcome:?}"
        );
    }

    // ── 记录流分发事件 ──
    for (outcome, want) in [
        (ChainEventOutcome::Station(ChainStation::State3), None),
        (
            ChainEventOutcome::Unsupported,
            Some(("chain-events", "E-EVENT", "Unsupported")),
        ),
        (
            ChainEventOutcome::ParseError { len: 2 },
            Some(("chain-events", "E-EVENT", "结构化拒")),
        ),
    ] {
        let ev = ChainEvent {
            frame: 0x1c,
            class: None,
            event_key: None,
            record_slot: 0,
            pump_slot: 0,
            kind: Some(1),
            event_flags: 0,
            outcome,
            segment_b: None,
        };
        assert_eq!(key(select::event(0, 0, 25, &ev)), want, "{outcome:?}");
    }

    // ── 带戳输入 ──
    for (disposition, is_stop) in [
        (StampDisposition::CommandOutbound { outbound_seq: 1 }, false),
        (StampDisposition::OutboundRejected, true),
        (StampDisposition::SessionRejected, true),
        (StampDisposition::PanQueued, false),
        (StampDisposition::PanFrozen, false),
        (StampDisposition::Noted, false),
        (
            StampDisposition::FocusEffects {
                keyboard_mirror_cleared: false,
            },
            false,
        ),
    ] {
        let row = StampedAuditRow {
            seq: 1,
            ts_ms: 0,
            origin: InputOrigin::Host,
            class: InputClass::Mouse,
            modifiers: ModifierSnapshot::default(),
            pump_seq: 0,
            disposition,
        };
        assert_eq!(
            key(select::stamp(0, 0, 25, &row)),
            is_stop.then_some(("input-stamps", "I-STAMP", "结构化拒")),
            "{disposition:?}"
        );
    }

    // ── 不落 journal 的停点源 ──
    assert!(select::compile_outer(
        0,
        &CompileUnsupported {
            line: 99,
            what: select::COMPILE_DECL_NOTE,
            anchor: 1,
            detail: "native ConvertRace takes …".into(),
        }
    )
    .is_none());
    let s = select::compile_outer(
        3,
        &CompileUnsupported {
            line: 5,
            what: "函数体含界外构造",
            anchor: 0x6f7e_9130,
            detail: "function Foo".into(),
        },
    )
    .expect("界外构造＝停点");
    assert_eq!(
        (s.source, s.rule, s.family, s.frame, s.seq),
        ("compiler", "C-OUTER", "Unsupported", F_COMPILE, 3)
    );
    for (outcome, want) in [
        (Ok(exit(EXIT_COMPLETED)), None),
        (
            Ok(exit(EXIT_OP_LIMIT)),
            Some(("boot-init", "T-INIT", "Pending")),
        ),
        (Err(bad()), Some(("boot-init", "T-INIT", "结构化拒"))),
    ] {
        let s = select::init_chain(2, &outcome);
        assert_eq!(key(s.clone()), want, "{outcome:?}");
        if let Some(s) = s {
            assert_eq!((s.frame, s.seq), (F_CONFIG, 2));
        }
    }
    let s = select::boot("B-WORLD", "begin_world 返 Err".into());
    assert_eq!(
        (s.source, s.rule, s.family, s.frame),
        ("boot", "B-WORLD", "结构化拒", F_WORLD)
    );
    let s = select::boot("B-GATE", "未全过".into());
    assert_eq!((s.rule, s.frame), ("B-GATE", F_GATE));
    assert!(select::pump_error(5, 0).is_none());
    let s = select::pump_error(5, 3).expect("泵错误＝停点");
    assert_eq!(
        (s.source, s.rule, s.family, s.frame, s.ts_ms),
        ("chain-pump", "P-PUMPERR", "结构化拒", 5, 150)
    );
    let s = select::corpus_no_launch(-2, "语料事实".into());
    assert_eq!(
        (s.source, s.rule, s.family),
        ("corpus", "C-NOLAUNCH", "Pending")
    );

    // ── AI 线程驱动注记（cd3edf96 起；审计读数不入触发器 journal；每条都是停点） ──
    for (note, want) in [
        (
            DriveNote::ScriptSourceUnavailable { slot: 1 },
            Some(("ai-drive", "D-NOTE", "Pending")),
        ),
        (
            DriveNote::UnitFailed {
                slot: 1,
                failure: AiUnitFailure::NameUnavailable,
            },
            Some(("ai-drive", "D-NOTE", "结构化拒")),
        ),
        (
            DriveNote::VmError {
                slot: 1,
                thread: 0,
                phase: DrivePhase::Main,
                error: VmError::NativeUnknown { name: "Foo".into() },
            },
            Some(("ai-drive", "D-NOTE", "native")),
        ),
        (
            // 返回码 2／3 现为已实现（排定时），停点族＝「已实现」。
            DriveNote::ThreadStep {
                slot: 1,
                thread: 1,
                code: EXIT_OP_LIMIT,
                disposition: ThreadDisposition::OpLimitYield { secs: 1.0 },
            },
            Some(("ai-drive", "D-NOTE", "已实现")),
        ),
        (
            DriveNote::ThreadStep {
                slot: 1,
                thread: 0,
                code: war3::jass::EXIT_SUSPEND,
                disposition: ThreadDisposition::Suspended { secs: 2.5 },
            },
            Some(("ai-drive", "D-NOTE", "已实现")),
        ),
        (
            DriveNote::ThreadStep {
                slot: 1,
                thread: 0,
                code: war3::jass::EXIT_COMPLETED,
                disposition: ThreadDisposition::Idle {
                    code: war3::jass::EXIT_COMPLETED,
                },
            },
            Some(("ai-drive", "D-NOTE", "已实现")),
        ),
    ] {
        let s = select::drive_note(0, 3, 100, &note);
        assert_eq!(key(Some(s.clone())), want, "{note:?}");
        assert_eq!((s.player.as_str(), s.frame), ("1", 3), "{note:?}");
    }

    // ── 源内排序（帧号→源名次→seq）编译→引导→〈init〉链→语料→触发器→命令泵→单位命令→站路由→
    //    分发事件→带戳输入→世界钟→AI 快照）──
    let ev = ChainEvent {
        frame: 0x1c,
        class: None,
        event_key: None,
        record_slot: 0,
        pump_slot: 0,
        kind: Some(1),
        event_flags: 0,
        outcome: ChainEventOutcome::Unsupported,
        segment_b: None,
    };
    let stamp = StampedAuditRow {
        seq: 1,
        ts_ms: 0,
        origin: InputOrigin::Host,
        class: InputClass::Mouse,
        modifiers: ModifierSnapshot::default(),
        pump_seq: 0,
        disposition: StampDisposition::OutboundRejected,
    };
    let mut rows = vec![
        select::tick(0, 0, 25, &JournalOp::BufferDepleted).unwrap(),
        select::stamp(0, 0, 25, &stamp).unwrap(),
        select::event(0, 0, 25, &ev).unwrap(),
        select::route(
            0,
            0,
            25,
            &ChainRoute {
                frame: 0x1b,
                class: None,
                kind: None,
                slot: 9,
                outcome: ChainRouteOutcome::SlotError,
                state_before: 0,
                state_after: 0,
            },
        )
        .unwrap(),
        select::unit_order(
            0,
            0,
            25,
            &MotionChainRow::CantPath {
                unit: 7,
                fallback: [0.0, 0.0],
            },
            &owner_of,
        )
        .unwrap(),
        select::pump_error(0, 1).unwrap(),
        select::trigger(
            0,
            0,
            25,
            &TriggerJournalOp::HostRun {
                name: "x".into(),
                ran: false,
                outcome: None,
            },
            &names,
        )
        .unwrap(),
        select::corpus_no_launch(0, String::new()),
    ];
    rows.sort_by_key(select::order_key);
    let sources: Vec<&str> = rows.iter().map(|r| r.source).collect();
    assert_eq!(
        sources,
        [
            "corpus",
            "trigger-journal",
            "chain-pump",
            "unit-orders",
            "chain-routes",
            "chain-events",
            "input-stamps",
            "tick-journal",
        ],
        "同帧源序须按 order_key 的名次"
    );
    // 引导站按站序（编译 -6 →〈init〉链 -4 → 开跑站链 -1），且排在一切真帧之前。
    let mut boot_rows = vec![
        select::boot("B-GATE", String::new()),
        select::init_chain(0, &Ok(exit(EXIT_OP_LIMIT))).unwrap(),
        select::compile_outer(
            0,
            &CompileUnsupported {
                line: 1,
                what: "全局初值表达式",
                anchor: 1,
                detail: String::new(),
            },
        )
        .unwrap(),
    ];
    boot_rows.sort_by_key(select::order_key);
    let boot_sources: Vec<&str> = boot_rows.iter().map(|r| r.source).collect();
    assert_eq!(
        boot_sources,
        ["compiler", "boot-init", "boot"],
        "引导站按站序"
    );
    assert!(
        select::order_key(&boot_rows[2]) < select::order_key(&rows[0]),
        "引导站排在一切真帧之前"
    );
}
