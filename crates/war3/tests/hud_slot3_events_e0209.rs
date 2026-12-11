//! HUD 槽3 事件派发接线（真档语料）：命名帧绑定 + 事件→FrameTree 显隐 +
//! 状态快照。
//!
//! 绑定面只允许 slot55 命名帧（frames::slot55_anchors 偏移有据）；
//! 原始无名帧保持未绑（调用方显式喂帧）。显隐落 arena `flags_c` 位0
//! （E-0177 极性：`vt+0xd0`=置位隐 / `vt+0xd4`=清位显）。

use std::path::Path;

use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::hudframes::{
    AllianceResource, Slot3Action, Slot3FrameSlot, Slot3Outcome, Slot3Payload, Slot3StateBit,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

fn real_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

fn bound_runtime() -> HudRuntime {
    let session = real_session();
    match HudRuntime::bind(&session, HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    }
}

/// bind 期只绑 slot55 命名帧；原始偏移帧保持未绑。
#[test]
fn bind_resolves_named_slot3_frames_only() {
    let rt = bound_runtime();
    let ev = rt.slot3_events();
    for slot in [
        Slot3FrameSlot::MultiboardBackdrop,
        Slot3FrameSlot::MultiboardList,
        Slot3FrameSlot::ChatRadio0,
        Slot3FrameSlot::ChatRadio1,
        Slot3FrameSlot::ChatRadio2,
        Slot3FrameSlot::ChatRadio3,
        Slot3FrameSlot::ChatMenu,
        Slot3FrameSlot::AllianceUnits,
        Slot3FrameSlot::AllianceGold,
        Slot3FrameSlot::AllianceLumber,
    ] {
        assert!(ev.frame(slot).is_some(), "{slot:?} 应按名绑定");
        assert!(ev.frame(slot).is_some_and(|f| rt.arena().alive(f)));
    }
    for slot in [
        Slot3FrameSlot::ChatHistoryGate,
        Slot3FrameSlot::LogFrame,
        Slot3FrameSlot::TimerGate,
        Slot3FrameSlot::TimerSource,
        Slot3FrameSlot::ScriptFrame,
        Slot3FrameSlot::CinematicFrame,
        Slot3FrameSlot::QuestFrameA,
        Slot3FrameSlot::QuestFrameB,
        Slot3FrameSlot::MultiboardHost,
    ] {
        assert!(ev.frame(slot).is_none(), "{slot:?} 原始帧不得按名猜绑");
    }
}

/// Multiboard 折叠/展开：动作序 + arena 显隐位（帧树真实数据流）。
#[test]
fn multiboard_fold_expand_drives_arena_visibility() {
    let mut rt = bound_runtime();
    let backdrop = rt
        .slot3_events()
        .frame(Slot3FrameSlot::MultiboardBackdrop)
        .unwrap();
    let list = rt
        .slot3_events()
        .frame(Slot3FrameSlot::MultiboardList)
        .unwrap();
    assert_eq!(rt.arena().body(backdrop).flags_c & 1, 0);
    assert_eq!(rt.arena().body(list).flags_c & 1, 0);

    let out = rt.dispatch_slot3(
        "Multiboard",
        0x1a_0387,
        &Slot3Payload::Multiboard { fourcc_gate: true },
    );
    assert_eq!(
        out.actions()[0],
        Slot3Action::EmitReissue { evt: 0x1a_0388 }
    );
    assert!(out.actions().contains(&Slot3Action::FrameVisibility {
        frame: backdrop,
        shown: false
    }));
    assert!(out.actions().contains(&Slot3Action::FrameVisibility {
        frame: list,
        shown: false
    }));
    assert_eq!(rt.arena().body(backdrop).flags_c & 1, 1, "折叠=置位隐");
    assert_eq!(rt.arena().body(list).flags_c & 1, 1);
    assert_eq!(rt.slot3_event_state().multiboard_collapsed, Some(true));
    // 宿主原始帧未绑：宿主位不写（不猜绑）。
    assert_eq!(rt.slot3_event_state().multiboard_host_clip, None);
    assert!(out.pending().iter().any(|p| p.contains("宿主帧未绑定")));

    let out = rt.dispatch_slot3(
        "Multiboard",
        0x1a_0388,
        &Slot3Payload::Multiboard { fourcc_gate: true },
    );
    assert_eq!(
        out.actions()[0],
        Slot3Action::EmitReissue { evt: 0x1a_0387 }
    );
    assert_eq!(rt.arena().body(backdrop).flags_c & 1, 0, "展开=清位显");
    assert_eq!(rt.arena().body(list).flags_c & 1, 0);
    assert_eq!(rt.slot3_event_state().multiboard_collapsed, Some(false));
}

/// 聊天单选：真帧 ID 命中 → 选中下标 + 谓词位 + 菜单尾调。
#[test]
fn chat_radio_selection_on_real_frames() {
    let mut rt = bound_runtime();
    let radio3 = rt.slot3_events().frame(Slot3FrameSlot::ChatRadio3).unwrap();
    let menu = rt.slot3_events().frame(Slot3FrameSlot::ChatMenu).unwrap();

    let out = rt.dispatch_slot3(
        "ChatDialog",
        1,
        &Slot3Payload::FrameTarget { frame: radio3 },
    );
    assert!(matches!(out, Slot3Outcome::Handled { ret: 1, .. }));
    assert_eq!(rt.slot3_event_state().chat_selected, Some(3));
    assert_eq!(
        rt.slot3_event_state().chat_predicates,
        [false, false, false, true]
    );
    assert_eq!(
        out.actions().last(),
        Some(&Slot3Action::VtCall {
            frame: menu,
            vt: 0x10c,
            arg: None
        })
    );

    // 消息转发（kind/文本/附加域原样入动作）。
    let out = rt.dispatch_slot3(
        "ChatDialog",
        0,
        &Slot3Payload::ChatMessage {
            kind: 0x05,
            text: b"hi".to_vec(),
            extra: 0x7,
        },
    );
    assert_eq!(
        out.actions(),
        &[Slot3Action::ChatForward {
            kind: 0x05,
            text: b"hi".to_vec(),
            extra: 0x7
        }]
    );
}

/// Timer：原始帧 (+) 门塔显式喂帧 → 递减/显示动作；状态快照同步。
#[test]
fn timer_raw_frame_binding_counts_down() {
    let mut rt = bound_runtime();
    assert!(rt.bind_slot3_frame_by_name(Slot3FrameSlot::TimerGate, "TimerDialogValue"));
    rt.seed_slot3_timer(2.0);

    let out = rt.dispatch_slot3(
        "TimerDialog",
        0x1a_012d,
        &Slot3Payload::TimerTick {
            delta: 0.5,
            fourcc_gate: false,
        },
    );
    let after = 2.0f32 - 0.5f32;
    assert_eq!(rt.slot3_event_state().timer_remaining, after);
    assert_eq!(
        out.actions()[0],
        Slot3Action::TimerCount {
            from: 2.0,
            to: after
        }
    );
    assert!(matches!(
        out.actions()[1],
        Slot3Action::TimerDisplay { value, .. } if value == after
    ));
}

/// Alliance：真 GoldText 帧比较 → 资源 setter 实参；门由 evt0 开。
#[test]
fn alliance_gate_and_gold_delta_on_real_frames() {
    let mut rt = bound_runtime();
    let gold = rt
        .slot3_events()
        .frame(Slot3FrameSlot::AllianceGold)
        .unwrap();
    rt.seed_slot3_alliance(100, 50, 7, 3);

    // 门未开：直返 0。
    let out = rt.dispatch_slot3(
        "AllianceSlot",
        1,
        &Slot3Payload::AllianceDelta {
            frame: gold,
            flag: 1,
            cap_tenth: 10_000,
        },
    );
    assert!(matches!(out, Slot3Outcome::NoHandler { ret: 0, .. }));

    // evt0 开启门。
    let out = rt.dispatch_slot3(
        "AllianceSlot",
        0,
        &Slot3Payload::AllianceMode {
            flags: 0,
            predicate: true,
        },
    );
    assert!(out.actions().contains(&Slot3Action::StateBit {
        bit: Slot3StateBit::AllianceGate,
        value: 1
    }));
    assert!(rt.slot3_event_state().alliance.gate);

    let out = rt.dispatch_slot3(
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
}
