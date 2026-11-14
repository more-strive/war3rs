use super::loadchain_flow::*;

#[test]
fn classify_three_branches() {
    assert_eq!(classify(b""), Branch::Idle);
    assert_eq!(classify(b"D:\\x\\replay.w3g"), Branch::Replay);
    assert_eq!(classify(b"(8)Battleground.w3m"), Branch::Map);
    assert_eq!(classify(b"dota.w3x"), Branch::Map);
}

#[test]
fn replay_suffix_is_w3g() {
    // E-0228 未决⑤闭合锚：尾缀=".w3g"（零桥直读 2e773367）。
    assert_eq!(REPLAY_SUFFIX, b".w3g");
}

#[test]
fn request_flag_macro() {
    // FUN_6f2876a0：0x1000000<<(bit&0x1f)；bit=1 → 0x2000000。
    assert_eq!(request_flags(0, 1), 0x0200_0000);
    assert_eq!(request_flags(0x8000, 0), 0x0100_8000);
    // bit 超界折叠 &0x1f。
    assert_eq!(request_flags(0, 33), request_flags(0, 1));
}

#[test]
fn core_fold_matches_pseudo() {
    // FUN_6f1c60a0：((x&0x20)<<2 | (x&0x40)) << 0xe。
    assert_eq!(core_flag_fold(0x20), 0x80 << 0xe);
    assert_eq!(core_flag_fold(0x40), 0x40 << 0xe);
    assert_eq!(core_flag_fold(0x60), 0xc0 << 0xe);
    assert_eq!(core_flag_fold(0x0f), 0);
}

#[test]
fn flow_map_branch_puts_flag_then_request() {
    let steps = run_flow(b"(8)Battleground.w3m", true, 1);
    assert_eq!(
        steps,
        vec![
            FlowStep::ClearStaging,
            FlowStep::ProbeMapFormat,
            FlowStep::SetMapFlag,
            FlowStep::IssueRequest { flags: 0x0200_0000 },
        ]
    );
}

#[test]
fn flow_probe_fail_stops_after_clear() {
    // 探测失败：止于清零（E-0228 空 .w3g 观察同形；不置 0x8000 不发起）。
    let steps = run_flow(b"empty.w3x", false, 1);
    assert_eq!(steps, vec![FlowStep::ClearStaging]);
}

#[test]
fn flow_replay_branch_clears_after_ok_state() {
    let steps = run_flow(b"r.w3g", true, 1);
    assert_eq!(
        steps,
        vec![
            FlowStep::LoadReplayScreen,
            FlowStep::SetReplayOkState,
            FlowStep::ClearStaging,
        ]
    );
}

#[test]
fn flow_idle_noop() {
    assert_eq!(run_flow(b"", true, 1), vec![]);
}

#[test]
fn container_suffix_routing() {
    assert_eq!(container_kind(b"a.w3m"), Some(ContainerKind::W3m));
    assert_eq!(container_kind(b"a.W3X"), None); // 引擎尾缀判定大小写敏感口径（E-0039 509 直比）
    assert_eq!(container_kind(b"a.w3n"), Some(ContainerKind::W3n));
    assert_eq!(container_kind(b"a.w3z"), None);
}

#[test]
fn core_sequence_order() {
    // 装载核序：rotate → sha1 → common.j → blizzard.j → 旗标折叠。
    assert_eq!(
        core_sequence(),
        vec![
            CoreStep::RotateChecksums,
            CoreStep::Sha1Checksums,
            CoreStep::ScriptLoadCommonJ,
            CoreStep::ScriptLoadBlizzardJ,
            CoreStep::FoldSessionFlags,
        ]
    );
}

#[test]
fn gates_fail_closed() {
    // 锚①②：失败面一律返空/假。
    assert_eq!(session_gate(0, b"x", |_| false), None);
    assert_eq!(session_gate(0x200, b"x", |_| true), Some(()));
    assert!(!start_gate(b"", |_| true));
    assert!(!start_gate(b"p", |_| false));
    assert!(start_gate(b"p", |_| true));
}

#[test]
fn constants_match_evidence() {
    assert_eq!(MAP_FLAG_BIT, 0x8000);
    assert_eq!(WORLD_START_FLAG, 0x0008_0000);
    assert_eq!(SESSION_GATE_BIT, 0x200);
    assert_eq!(TEST_PHASE_MARKER, b"WorldEdit");
    assert_eq!(REPLAY_OK_STATE, (1, 0, 0));
}
