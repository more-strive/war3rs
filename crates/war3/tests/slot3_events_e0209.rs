//! 槽3 事件派发运行期（纯模型）：事件序列 + 状态快照验收。
//!
//! 证据=docs/evidence/e0209.md ③/刀17/G 增补；伪码体=
//! evidence/summaries/e0209d17-arm-bodies.txt [0]..[18] 与
//! e0209-hud-cases.txt 分发器表。断言面=动作序（伪码直写/直调序）+
//! 副作用状态；未取证体只允许出现在 pending、不得产生自创动作。

use war3::fdf::cframe::{FrameArena, FrameId};
use war3::hudframes::{
    AllianceResource, Slot3Action, Slot3EventRuntime, Slot3FrameSlot, Slot3GlobalSlot,
    Slot3Outcome, Slot3Payload, Slot3StateBit, TimerValueSource, CHAT_HISTORY_VFTABLE, LOG_VFTABLE,
    PREV2_CALL_RESULT, PREV_CALL_RESULT,
};

fn new_frame(a: &mut FrameArena) -> FrameId {
    a.frame_new(None, 0, 0, 0, 0, None)
}

fn call(va: u32, args: [i32; 5], argc: u8) -> Slot3Action {
    Slot3Action::Call { va, args, argc }
}

fn vt(frame: FrameId, vt: u32, arg: Option<i32>) -> Slot3Action {
    Slot3Action::VtCall { frame, vt, arg }
}

/// Alliance 绘制对 `6f324ad0(0,0,0,1)`+`6f0a62a0(ret,0,0,0,1)` ×2。
fn paint_pair() -> Vec<Slot3Action> {
    let mut v = Vec::new();
    for _ in 0..2 {
        v.push(call(0x6f32_4ad0, [0, 0, 0, 1, 0], 4));
        v.push(call(0x6f0a_62a0, [PREV_CALL_RESULT, 0, 0, 0, 1], 5));
    }
    v
}

/// Multiboard 公共绘制段。
fn multiboard_paint() -> Vec<Slot3Action> {
    vec![
        call(0x6f0b_e5a0, [0; 5], 2),
        call(0x6f32_4ad0, [0; 5], 1),
        call(0x6f32_4ad0, [0xff, 0, PREV_CALL_RESULT, 0, 0], 3),
        call(
            0x6f0a_62a0,
            [PREV_CALL_RESULT, 0xff, 0, PREV2_CALL_RESULT, 0],
            5,
        ),
    ]
}

fn multiboard_tail(collapsed: bool) -> Vec<Slot3Action> {
    vec![
        call(0x6f02_3e00, [0; 5], 0),
        call(0x6f02_5a70, [0x3c, (!collapsed) as i32, 0, 0, 0], 2),
        call(0x6f3c_0140, [0; 5], 0),
    ]
}

// ─────────────────────────
// AllianceSlot
// ─────────────────────────

#[test]
fn alliance_gate_open_close_sequence() {
    let mut arena = FrameArena::new();
    let units = new_frame(&mut arena);
    let gold = new_frame(&mut arena);
    let lumber = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::AllianceUnits, units);
    rt.bind(Slot3FrameSlot::AllianceGold, gold);
    rt.bind(Slot3FrameSlot::AllianceLumber, lumber);

    // 开启：flags 无门位 + 0x20 谓词真。
    let out = rt.dispatch(
        "AllianceSlot",
        0,
        &Slot3Payload::AllianceMode {
            flags: 0,
            predicate: true,
        },
    );
    let mut expect = vec![vt(units, 0x10c, Some(1))];
    expect.extend(paint_pair());
    expect.push(vt(gold, 0x10c, Some(1)));
    expect.push(vt(lumber, 0x10c, Some(1)));
    expect.push(Slot3Action::StateBit {
        bit: Slot3StateBit::AllianceGate,
        value: 1,
    });
    assert_eq!(out.actions(), expect.as_slice());
    assert!(matches!(
        out,
        Slot3Outcome::Handled {
            handler: 0x6f39_ed80,
            ret: 1,
            ..
        }
    ));
    assert!(rt.state().alliance.gate);
    assert!(!out.pending().is_empty(), "全局读/绘制体应记 pending");

    // 关闭（谓词真→含 0x20 谓词关闭尾调）。
    let out = rt.dispatch(
        "AllianceSlot",
        3,
        &Slot3Payload::AllianceMode {
            flags: 0x100,
            predicate: true,
        },
    );
    let mut expect = vec![
        call(0x6f0b_f2f0, [0x20, 0, 0, 0, 0], 1),
        call(0x6f0a_c320, [0; 5], 0),
        vt(units, 0x10c, Some(0)),
        call(0x6f38_f820, [0; 5], 0),
    ];
    expect.extend(paint_pair());
    expect.push(vt(gold, 0x10c, Some(0)));
    expect.push(vt(lumber, 0x10c, Some(0)));
    expect.push(Slot3Action::StateBit {
        bit: Slot3StateBit::AllianceGate,
        value: 0,
    });
    assert_eq!(out.actions(), expect.as_slice());
    assert!(!rt.state().alliance.gate);

    // 关闭（谓词假→无 0x20 谓词尾调）。
    let out = rt.dispatch(
        "AllianceSlot",
        0,
        &Slot3Payload::AllianceMode {
            flags: 0x200,
            predicate: false,
        },
    );
    assert_eq!(
        out.actions()[0],
        vt(units, 0x10c, Some(0)),
        "谓词假时首动作=Units 关"
    );
}

#[test]
fn alliance_delta_sign_source_cap_and_underflow() {
    let mut arena = FrameArena::new();
    let gold = new_frame(&mut arena);
    let lumber = new_frame(&mut arena);
    let stranger = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::AllianceGold, gold);
    rt.bind(Slot3FrameSlot::AllianceLumber, lumber);
    rt.seed_alliance(100, 50, 7, 3);
    rt.state_mut().alliance.gate = true;

    // evt1：flag==1 → +金；flag!=1 → -金。
    let out = rt.dispatch(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: gold,
            flag: 1,
            cap_tenth: 10_000,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::AllianceSetter {
            resource: AllianceResource::Gold,
            delta: 7
        }]
    );
    let out = rt.dispatch(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: gold,
            flag: 0,
            cap_tenth: 10_000,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::AllianceSetter {
            resource: AllianceResource::Gold,
            delta: -7
        }]
    );
    // evt2：flag>0 即正向；源切 +0x16c（source_b）。
    rt.state_mut().alliance.source_selector_b = true;
    let out = rt.dispatch(
        "AllianceSlot",
        2,
        &Slot3Payload::AllianceDelta {
            frame: lumber,
            flag: 5,
            cap_tenth: 10_000,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::AllianceSetter {
            resource: AllianceResource::Lumber,
            delta: 3
        }]
    );
    rt.state_mut().alliance.source_selector_b = false;

    // 下溢：acc+delta<0 → setter(-acc)。
    rt.seed_alliance(2, 50, 7, 3);
    let out = rt.dispatch(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: gold,
            flag: 0,
            cap_tenth: 10_000,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::AllianceSetter {
            resource: AllianceResource::Gold,
            delta: -2
        }]
    );
    // 上界：cap/10 < acc+delta → delta=cap-acc（cap_tenth 已十分位）。
    rt.seed_alliance(48, 50, 7, 3);
    let out = rt.dispatch(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: gold,
            flag: 1,
            cap_tenth: 50,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::AllianceSetter {
            resource: AllianceResource::Gold,
            delta: 2
        }]
    );
    // 帧不命中 Gold/Lumber → 直返 0。
    let out = rt.dispatch(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: stranger,
            flag: 1,
            cap_tenth: 0,
        },
    );
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 0, .. }));
    // 门关 → 直返 0。
    rt.state_mut().alliance.gate = false;
    let out = rt.dispatch(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: gold,
            flag: 1,
            cap_tenth: 0,
        },
    );
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 0, .. }));
}

// ─────────────────────────
// ChatDialog / LogDialog
// ─────────────────────────

#[test]
fn chat_radio_selection_and_menu_tail() {
    let mut arena = FrameArena::new();
    let radios: Vec<FrameId> = (0..4).map(|_| new_frame(&mut arena)).collect();
    let menu = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    for (i, slot) in [
        Slot3FrameSlot::ChatRadio0,
        Slot3FrameSlot::ChatRadio1,
        Slot3FrameSlot::ChatRadio2,
        Slot3FrameSlot::ChatRadio3,
    ]
    .into_iter()
    .enumerate()
    {
        rt.bind(slot, radios[i]);
    }
    rt.bind(Slot3FrameSlot::ChatMenu, menu);

    let out = rt.dispatch(
        "ChatDialog",
        1,
        &Slot3Payload::FrameTarget { frame: radios[2] },
    );
    assert_eq!(
        out.actions(),
        &[
            Slot3Action::Predicate {
                index: 0,
                on: false
            },
            Slot3Action::Predicate {
                index: 1,
                on: false
            },
            Slot3Action::Predicate { index: 2, on: true },
            Slot3Action::ChatIndex { index: 2 },
            Slot3Action::Predicate {
                index: 3,
                on: false
            },
            vt(menu, 0x10c, None),
        ]
    );
    assert_eq!(rt.state().chat_selected, Some(2));
    assert_eq!(rt.state().chat_predicates, [false, false, true, false]);

    // 未命中任何单选帧：谓词全清，选中下标保持（伪码仅命中时写 +0x1a0）。
    let out = rt.dispatch("ChatDialog", 1, &Slot3Payload::FrameTarget { frame: menu });
    assert_eq!(rt.state().chat_predicates, [false; 4]);
    assert_eq!(rt.state().chat_selected, Some(2));
    assert!(!out
        .actions()
        .iter()
        .any(|a| matches!(a, Slot3Action::ChatIndex { .. })));
}

#[test]
fn chat_message_forward_and_history_slot() {
    let mut arena = FrameArena::new();
    let history = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::ChatHistoryGate, history);

    let out = rt.dispatch(
        "ChatDialog",
        0,
        &Slot3Payload::ChatMessage {
            kind: 0x05,
            text: b"[All] hi".to_vec(),
            extra: 0x99,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::ChatForward {
            kind: 0x05,
            text: b"[All] hi".to_vec(),
            extra: 0x99
        }]
    );

    let out = rt.dispatch("ChatDialog", 2, &Slot3Payload::Scalar { value: 0xdead });
    assert_eq!(
        out.actions(),
        &[
            Slot3Action::GlobalSlot {
                slot: Slot3GlobalSlot::ChatHistoryValue,
                value: 0xdead
            },
            vt(history, 0xc, Some(CHAT_HISTORY_VFTABLE as i32)),
        ]
    );
    assert_eq!(rt.state().chat_history_value, 0xdead);

    // 帧未绑：无动作、pending 记录（原始帧不猜绑）。
    let mut rt = Slot3EventRuntime::new();
    let out = rt.dispatch("ChatDialog", 2, &Slot3Payload::Scalar { value: 1 });
    assert!(out.actions().is_empty());
    assert!(!out.pending().is_empty());

    // 越界事件：直返 1 无动作。
    let out = rt.dispatch("ChatDialog", 4, &Slot3Payload::None);
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 1, .. }));
}

#[test]
fn log_dialog_global_slot() {
    let mut arena = FrameArena::new();
    let log = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::LogFrame, log);

    let out = rt.dispatch("LogDialog", 0, &Slot3Payload::Scalar { value: 7 });
    assert_eq!(
        out.actions(),
        &[
            Slot3Action::GlobalSlot {
                slot: Slot3GlobalSlot::LogValue,
                value: 7
            },
            vt(log, 0xc, Some(LOG_VFTABLE as i32)),
        ]
    );
    assert_eq!(rt.state().log_value, 7);
    let out = rt.dispatch("LogDialog", 1, &Slot3Payload::None);
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 1, .. }));
}

// ─────────────────────────
// TimerDialog
// ─────────────────────────

#[test]
fn timer_tick_decrement_counter_eval_and_zero() {
    let mut arena = FrameArena::new();
    let gate = new_frame(&mut arena);
    let source = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::TimerGate, gate);
    rt.bind(Slot3FrameSlot::TimerSource, source);
    rt.seed_timer(10.0);

    let out = rt.dispatch(
        "TimerDialog",
        0x1a_012d,
        &Slot3Payload::TimerTick {
            delta: 0.4,
            fourcc_gate: false,
        },
    );
    let after = 10.0f32 - 0.4f32;
    assert_eq!(
        out.actions(),
        &[
            Slot3Action::TimerCount {
                from: 10.0,
                to: after
            },
            Slot3Action::TimerDisplay {
                value: after,
                source: TimerValueSource::Counter
            },
        ]
    );
    assert_eq!(rt.state().timer_remaining, after);

    // 第二轮递减从新值起算。
    let out = rt.dispatch(
        "TimerDialog",
        0x1a_012d,
        &Slot3Payload::TimerTick {
            delta: 0.4,
            fourcc_gate: false,
        },
    );
    let again = after - 0.4f32;
    assert_eq!(
        out.actions()[0],
        Slot3Action::TimerCount {
            from: after,
            to: again
        }
    );

    // 四码外部取值支（+0x198 未绑、+0x194 在）：只记取值调用+pending。
    rt.unbind(Slot3FrameSlot::TimerGate);
    let out = rt.dispatch(
        "TimerDialog",
        0x1a_012d,
        &Slot3Payload::TimerTick {
            delta: 0.4,
            fourcc_gate: true,
        },
    );
    assert_eq!(out.actions(), &[call(0x6f21_5560, [0; 5], 0)]);
    assert!(!out.pending().is_empty());

    // 兜底支：显示常量 0。
    let mut rt = Slot3EventRuntime::new();
    let out = rt.dispatch(
        "TimerDialog",
        0x1a_012d,
        &Slot3Payload::TimerTick {
            delta: 1.0,
            fourcc_gate: false,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::TimerDisplay {
            value: 0.0,
            source: TimerValueSource::Zero
        }]
    );
}

// ─────────────────────────
// Multiboard
// ─────────────────────────

#[test]
fn multiboard_fold_expand_action_order_and_state() {
    let mut arena = FrameArena::new();
    let backdrop = new_frame(&mut arena);
    let list = new_frame(&mut arena);
    let host = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::MultiboardBackdrop, backdrop);
    rt.bind(Slot3FrameSlot::MultiboardList, list);
    rt.bind(Slot3FrameSlot::MultiboardHost, host);

    let out = rt.dispatch(
        "Multiboard",
        0x1a_0387,
        &Slot3Payload::Multiboard { fourcc_gate: true },
    );
    let mut expect = vec![
        Slot3Action::EmitReissue { evt: 0x1a_0388 },
        Slot3Action::FrameVisibility {
            frame: backdrop,
            shown: false,
        },
        Slot3Action::FrameVisibility {
            frame: list,
            shown: false,
        },
    ];
    expect.extend(multiboard_paint());
    expect.push(Slot3Action::StateBit {
        bit: Slot3StateBit::MultiboardCollapsed,
        value: 1,
    });
    expect.push(Slot3Action::HostClip { value: 1 });
    expect.extend(multiboard_tail(true));
    assert_eq!(out.actions(), expect.as_slice());
    assert_eq!(rt.state().multiboard_collapsed, Some(true));
    assert_eq!(rt.state().multiboard_host_clip, Some(1));

    let out = rt.dispatch(
        "Multiboard",
        0x1a_0388,
        &Slot3Payload::Multiboard { fourcc_gate: true },
    );
    let mut expect = vec![Slot3Action::EmitReissue { evt: 0x1a_0387 }];
    expect.extend(multiboard_paint());
    expect.push(Slot3Action::FrameVisibility {
        frame: backdrop,
        shown: true,
    });
    expect.push(Slot3Action::FrameVisibility {
        frame: list,
        shown: true,
    });
    expect.push(Slot3Action::StateBit {
        bit: Slot3StateBit::MultiboardCollapsed,
        value: 0,
    });
    expect.push(Slot3Action::HostClip { value: 0 });
    expect.extend(multiboard_tail(false));
    assert_eq!(out.actions(), expect.as_slice());
    assert_eq!(rt.state().multiboard_collapsed, Some(false));
    assert_eq!(rt.state().multiboard_host_clip, Some(0));

    // 四码不中：宿主位不写（pending 只因未绑宿主时记——此处宿主在绑）。
    let out = rt.dispatch(
        "Multiboard",
        0x1a_0387,
        &Slot3Payload::Multiboard { fourcc_gate: false },
    );
    assert!(!out
        .actions()
        .iter()
        .any(|a| matches!(a, Slot3Action::HostClip { .. })));
    let _ = host;
}

#[test]
fn multiboard_rebuild_gate() {
    let mut rt = Slot3EventRuntime::new();
    let out = rt.dispatch(
        "Multiboard",
        0x1a_0389,
        &Slot3Payload::MultiboardRebuild { gate: true },
    );
    assert_eq!(
        out.actions(),
        &[call(0x6f3c_0140, [0; 5], 0), call(0x6f77_1125, [0; 5], 0)]
    );
    assert!(!out.pending().is_empty());

    let out = rt.dispatch(
        "Multiboard",
        0x1a_0389,
        &Slot3Payload::MultiboardRebuild { gate: false },
    );
    assert_eq!(out.actions(), &[call(0x6f77_1125, [0; 5], 0)]);
}

// ─────────────────────────
// QuestDialog
// ─────────────────────────

#[test]
fn quest_open_close_mirror_and_frames() {
    let mut arena = FrameArena::new();
    let a = new_frame(&mut arena);
    let b = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::QuestFrameA, a);
    rt.bind(Slot3FrameSlot::QuestFrameB, b);

    let out = rt.dispatch(
        "QuestDialog",
        0x1a_00ca,
        &Slot3Payload::Quest { found: true },
    );
    assert_eq!(
        out.actions(),
        &[
            call(0x6f3b_ef50, [0; 5], 0),
            call(0x6f3b_ef50, [0; 5], 0),
            Slot3Action::QuestMirrorArg { arg: 0 },
            vt(a, 0x12c, None),
            vt(b, 0x12c, None),
        ]
    );
    assert!(matches!(
        out,
        Slot3Outcome::Handled {
            handler: 0x6f3a_4a40,
            ..
        }
    ));
    assert!(out.pending().iter().any(|p| p.contains("+0x4c")));

    let out = rt.dispatch(
        "QuestDialog",
        0x1a_00c9,
        &Slot3Payload::Quest { found: false },
    );
    assert_eq!(out.actions()[2], Slot3Action::QuestMirrorArg { arg: 1 });
    assert!(matches!(
        out,
        Slot3Outcome::Handled {
            handler: 0x6f3a_5230,
            ..
        }
    ));
    assert!(!out.pending().iter().any(|p| p.contains("+0x4c")));
}

#[test]
fn quest_item_click_and_key_codes() {
    let mut rt = Slot3EventRuntime::new();
    let out = rt.dispatch("QuestDialog", 8, &Slot3Payload::None);
    assert_eq!(
        out.actions(),
        &[
            Slot3Action::StackCEvent { code: 0x1a_00cb },
            Slot3Action::VtDispatch { vt: 0x10 }
        ]
    );

    let out = rt.dispatch(
        "QuestDialog",
        0x4006_0064,
        &Slot3Payload::Key { code: 0x200 },
    );
    assert_eq!(
        out.actions(),
        &[
            call(0x6f33_b500, [0; 5], 0),
            call(0x6f34_f3a0, [0; 5], 0),
            call(0x6f35_6e50, [0; 5], 0),
        ]
    );
    let out = rt.dispatch(
        "QuestDialog",
        0x4006_0064,
        &Slot3Payload::Key { code: 0x201 },
    );
    assert_eq!(
        out.actions(),
        &[
            call(0x6f33_b500, [0; 5], 0),
            Slot3Action::StackCEvent { code: 0x1a_00cb },
            Slot3Action::VtDispatch { vt: 0x10 },
        ]
    );
    let out = rt.dispatch(
        "QuestDialog",
        0x4006_0064,
        &Slot3Payload::Key { code: 0x55 },
    );
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 0, .. }));
}

// ─────────────────────────
// ScriptDialog / CinematicPanel
// ─────────────────────────

#[test]
fn script_item_range_gate_and_delegation() {
    let mut arena = FrameArena::new();
    let script_frame = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::ScriptFrame, script_frame);

    let out = rt.dispatch(
        "ScriptDialog",
        0xf_0103 + 5,
        &Slot3Payload::Script { fourcc_gate: true },
    );
    assert_eq!(
        out.actions(),
        &[
            Slot3Action::ScriptItemIndex { index: 5 },
            Slot3Action::VtDispatch { vt: 0xd0 },
            call(0x6f34_f3a0, [0; 5], 0),
            call(0x6f35_6e50, [0; 5], 0),
        ]
    );
    assert_eq!(rt.state().script_item_index, Some(5));
    assert!(matches!(
        out,
        Slot3Outcome::Handled {
            handler: 0x6f39_efe0,
            ..
        }
    ));

    // 四码不中：不写项下标，其余序不变。
    let out = rt.dispatch(
        "ScriptDialog",
        0xf_0103 + 6,
        &Slot3Payload::Script { fourcc_gate: false },
    );
    assert!(!out
        .actions()
        .iter()
        .any(|a| matches!(a, Slot3Action::ScriptItemIndex { .. })));
    assert_eq!(rt.state().script_item_index, Some(5));

    // 区间外：转基类分发器。
    let out = rt.dispatch(
        "ScriptDialog",
        0xf_0103 + 0xc,
        &Slot3Payload::Script { fourcc_gate: true },
    );
    assert!(matches!(
        out,
        Slot3Outcome::Delegated {
            to: 0x6f0a_c020,
            ..
        }
    ));
    let out = rt.dispatch(
        "ScriptDialog",
        0xf_0103 - 1,
        &Slot3Payload::Script { fourcc_gate: true },
    );
    assert!(matches!(out, Slot3Outcome::Delegated { .. }));
}

#[test]
fn cinematic_events() {
    let mut arena = FrameArena::new();
    let frame = new_frame(&mut arena);
    let mut rt = Slot3EventRuntime::new();
    rt.bind(Slot3FrameSlot::CinematicFrame, frame);

    let out = rt.dispatch("CinematicPanel", 0, &Slot3Payload::None);
    assert_eq!(out.actions(), &[call(0x6f39_2740, [0; 5], 0)]);
    let out = rt.dispatch("CinematicPanel", 1, &Slot3Payload::None);
    assert_eq!(
        out.actions(),
        &[call(0x6f3a_fbb0, [frame.0 as i32, 0, 0, 0, 0], 3)]
    );
    let out = rt.dispatch("CinematicPanel", 2, &Slot3Payload::None);
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 1, .. }));
}

#[test]
fn non_owned_class_is_not_dispatched() {
    let mut rt = Slot3EventRuntime::new();
    let out = rt.dispatch("TimerDialog", 0x1a_012d, &Slot3Payload::None);
    assert!(matches!(out, Slot3Outcome::Handled { .. }));
    let out = rt.dispatch("ConsoleUI", 0, &Slot3Payload::None);
    assert!(matches!(out, Slot3Outcome::NotOwned { .. }));
    assert!(out.actions().is_empty());
}
