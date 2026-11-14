use super::*;

#[test]
fn slot_table_complete_and_ordered() {
    assert_eq!(SLOTS.len(), 11);
    for (i, s) in SLOTS.iter().enumerate() {
        assert_eq!(s.index, i);
        assert_eq!(slot(i), Some(s));
    }
    assert_eq!(slot(11), None);
    assert_eq!(slot(3).unwrap().va, targets::SLOT3_VA);
    assert_eq!(slot(9).unwrap().role, SlotRole::OnActivate);
    assert_eq!(slot(10).unwrap().role, SlotRole::OnDeactivate);
    // 11 槽 VA 互异。
    for i in 0..SLOTS.len() {
        for j in (i + 1)..SLOTS.len() {
            assert_ne!(SLOTS[i].va, SLOTS[j].va, "槽 {i} 与 {j} VA 重复");
        }
    }
}

#[test]
fn ctor_registration_pairs() {
    assert_eq!(CTOR_REGISTRATIONS.len(), 2);
    assert_eq!(CTOR_REGISTRATIONS[0].key, event::CONFIRM_KEY);
    assert_eq!(CTOR_REGISTRATIONS[0].payload, event::CONTINUE);
    assert_eq!(CTOR_REGISTRATIONS[1].key, event::CANCEL_KEY);
    assert_eq!(CTOR_REGISTRATIONS[1].payload, event::QUIT);
    // 入口默认离场去向旗=1。
    assert_eq!(field::EXIT_FLAG_DEFAULT, 1);
}

#[test]
fn continue_route_truth_table() {
    use ContinueRoute::*;
    assert_eq!(continue_route(false, 1), Leave);
    assert_eq!(continue_route(false, 0), Leave);
    assert_eq!(continue_route(true, 0), ModalRestore);
    assert_eq!(continue_route(true, 1), NoAction);
}

#[test]
fn quit_route_truth_table() {
    assert_eq!(quit_route(true), QuitRoute::ChannelNotify);
    assert_eq!(quit_route(false), QuitRoute::Leave);
}

#[test]
fn leave_route_branches() {
    let score = leave_route(1);
    assert_eq!(score.len(), 5);
    assert_eq!(
        score[0],
        ExitStep::UnregisterCategory {
            key: LEAVE_CATEGORY_KEY
        }
    );
    assert_eq!(score[1], ExitStep::GlueReset { arg: 0 });
    assert_eq!(score[2], ExitStep::ShowScreenFrame);
    assert_eq!(
        score[3],
        ExitStep::SetScreen {
            screen: SCORE_SCREEN_ENUM
        }
    );
    assert_eq!(score[4], ExitStep::TailTeardown);

    let ss = leave_route(0);
    assert_eq!(ss.len(), 4);
    assert_eq!(
        ss[3],
        ExitStep::SsExitFamily {
            no_screen_sentinel: NO_SCREEN_SENTINEL
        }
    );
    assert_eq!(NO_SCREEN_SENTINEL, 0x11);
    assert_eq!(SCORE_SCREEN_ENUM, 12);
    assert_eq!(LEAVE_CATEGORY_KEY, 0x4009_0081);
}

#[test]
fn replay_exit_has_no_result_dialog() {
    assert_eq!(REPLAY_EXIT.len(), 6);
    assert_eq!(REPLAY_EXIT[0], ReplayExitStep::DirectSetScreen);
    assert_eq!(
        REPLAY_EXIT[4],
        ReplayExitStep::UnregisterEvent {
            key: REPLAY_UNREGISTER_KEY
        }
    );
    assert_eq!(REPLAY_EXIT[5], ReplayExitStep::CGameUiTeardown);
    assert_eq!(REPLAY_UNREGISTER_KEY, 0x80259);
}

#[test]
fn button_bindings_and_text_slot() {
    assert_eq!(GRD_BUTTONS.len(), 3);
    assert_eq!(
        button_binding("GameResultContinueButton").unwrap().wire,
        ButtonWire::Confirm
    );
    assert_eq!(
        button_binding("GameResultRestartButton").unwrap().wire,
        ButtonWire::DirectCode(0)
    );
    assert_eq!(
        button_binding("GameResultQuitButton").unwrap().wire,
        ButtonWire::Cancel
    );
    assert_eq!(
        button_binding("GameResultContinueButton")
            .unwrap()
            .field_off,
        0x170
    );
    assert_eq!(
        button_binding("GameResultRestartButton").unwrap().field_off,
        0x174
    );
    assert_eq!(
        button_binding("GameResultQuitButton").unwrap().field_off,
        0x178
    );
    assert!(button_binding("NoSuchButton").is_none());
    assert_eq!(GRD_TEXT.name, "GameResultText");
    assert_eq!(GRD_TEXT.name_va, 0x6f99_0dd0);
    assert_eq!(GRD_TEXT.field_off, 0x16c);
}

#[test]
fn variant_table_and_height() {
    assert_eq!(variant(0), Some(Variant::ContinueOnly));
    assert_eq!(variant(1), Some(Variant::RestartOnly));
    assert_eq!(variant(2), Some(Variant::ContinueAndRestart));
    assert_eq!(variant(3), Some(Variant::QuitOnly));
    assert_eq!(variant(4), None);

    let v0 = variant_visibility(Variant::ContinueOnly);
    assert!(v0.continue_button && !v0.restart_button && v0.quit_button);
    let v3 = variant_visibility(Variant::QuitOnly);
    assert!(!v3.continue_button && !v3.restart_button && v3.quit_button);

    assert!((dialog_height(false, false) - 0.112).abs() < 1e-6);
    assert!((dialog_height(true, false) - 0.512).abs() < 1e-6);
    assert!((dialog_height(false, true) - 0.512).abs() < 1e-6);
    assert!((dialog_height(true, true) - 0.912).abs() < 1e-6);
}

#[test]
fn e0196_inner_body_anchors() {
    assert_eq!(inner::DOMAIN_QUERY_BYTES, 105);
    assert_eq!(inner::REANCHOR_FIRST_VA, 0x6f0b_cca0);
    // 重锚壳与高度重排版（参数 1）是同一体的两个调用点，参数不同。
    assert_eq!(inner::REANCHOR_RELAYOUT_ARG, 0);
    assert_ne!(inner::REANCHOR_RELAYOUT_ARG, 1);
    assert_eq!(inner::INPUT_STATE_LOADER_VA, 0x6f0b_9550);
    assert_eq!(inner::INPUT_STATE_GROUP, 4);
    assert_eq!(inner::INPUT_STATE_CALLS_IN_SHOW, 4);
    assert_eq!(inner::METRIC_QUERY_VA, 0x6f09_9980);
    assert_eq!(inner::SHOW_ASSEMBLY_BYTES, 783);
    assert_eq!(inner::SHOW_ASSEMBLY_SITE_FILE, "CGameUI.cpp");
    assert_eq!(inner::SHOW_ASSEMBLY_SITE_LINE, 0x18f6);
    // 五体 VA 互异。
    let vas = [
        inner::DOMAIN_QUERY_VA,
        inner::REANCHOR_VA,
        inner::INPUT_STATE_VA,
        inner::GETTER_FRONT_VA,
        inner::SHOW_ASSEMBLY_VA,
    ];
    for i in 0..vas.len() {
        for j in (i + 1)..vas.len() {
            assert_ne!(vas[i], vas[j], "内层体 {i} 与 {j} VA 重复");
        }
    }
}

#[test]
fn e0196_anchor_bind_stations() {
    assert_eq!(ANCHOR_BINDS.len(), 2);
    let grd = ANCHOR_BINDS[0];
    assert_eq!(grd.body_va, targets::GRD_SLOT55_VA);
    assert_eq!(grd.slot, 4);
    assert_eq!(grd.anchor_off, crate::glue::gameui::domain::FRAME_ANCHOR);
    assert!((grd.ratio - 0.108).abs() < 1e-6);
    let show = ANCHOR_BINDS[1];
    assert_eq!(show.body_va, inner::SHOW_ASSEMBLY_VA);
    assert_eq!(show.slot, 8);
    assert_eq!(show.anchor_off, inner::SHOW_ANCHOR_OFF);
    assert!((show.ratio - 0.1625).abs() < 1e-6);
    // 同原语不同站点：组号/比例不重复。
    assert_ne!(grd.slot, show.slot);
    assert_ne!(grd.ratio, show.ratio);
}

#[test]
fn e0196_result_code_and_query_core() {
    assert_eq!(result_code::FORWARD_BYTES, 160);
    assert_eq!(
        result_code::SOURCE_VA,
        crate::fdf::slot55::loading_targets::OBSERVER_COUNT
    );
    assert_eq!(
        event::CONSUMED_CODES,
        [event::CONTINUE, event::QUIT, event::LEAVE]
    );
    assert_eq!(observer_query::CORE_BYTES, 1482);
    assert_eq!(observer_query::SHELL_VA, 0x6f05_66d0);
    assert_eq!(observer_query::PREFIX_VA, 0x6f04_d1f0);
    assert_ne!(observer_query::CORE_VA, observer_query::SHELL_VA);
}

#[test]
fn e0196_text_sites_are_inline_in_variant_body() {
    assert_eq!(GAMEOVER_TEXT_SITES.len(), 2);
    assert_eq!(GAMEOVER_TEXT_SITES[0].key, GAMEOVER_DISCONNECTED);
    assert_eq!(GAMEOVER_TEXT_SITES[0].push_site, 0x6f3b_30f2);
    assert_eq!(GAMEOVER_TEXT_SITES[1].key, GAMEOVER_NEUTRAL);
    assert_eq!(GAMEOVER_TEXT_SITES[1].push_site, 0x6f3b_30f7);
    // 两站 5B 相邻（各一条 push imm32），同宿主体内。
    assert_eq!(
        GAMEOVER_TEXT_SITES[1].push_site - GAMEOVER_TEXT_SITES[0].push_site,
        5
    );
    assert_eq!(GAMEOVER_TEXT_HOST_VA, targets::VARIANT_BODY_VA);
    assert_eq!(GAMEOVER_TEXT_HOST_BYTES, 294);
    for s in GAMEOVER_TEXT_SITES {
        assert!(s.push_site > GAMEOVER_TEXT_HOST_VA);
        assert!(s.push_site < GAMEOVER_TEXT_HOST_VA + GAMEOVER_TEXT_HOST_BYTES);
    }
    assert_eq!(GAMEOVER_FORMAT_ORDINAL, 578);
}

#[test]
fn polarity_and_identity() {
    assert_eq!(frame_vt::SHOW, 0xd4);
    assert_eq!(frame_vt::HIDE, 0xd0);
    assert_eq!(RTTI_NAME, ".?AVCGameOverMenu@@");
    assert_eq!(GRD_RTTI_NAME, ".?AVCGameResultDialog@@");
    assert_eq!(targets::OBJECT_SIZE, 0x18b);
    assert_eq!(targets::GRD_OBJECT_SIZE, 0x17c);
    assert_eq!(HOST_DOMAIN_OFF, 0x22c);
}
