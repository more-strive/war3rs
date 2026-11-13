//! E-0107 harness 首版集成测试（feature `harness` 门内；默认套不受影响）。
//!
//! 覆盖：首场景语料解析 + 时间线展开、schema 双端同构（JSON 往返）、
//! diff 三维指标在合成序列上的可执行性（真实双端 diff 留 K2 后）。
//! 语料路径：仓库内 `evidence/harness/scenarios/menu-options-return.json`。

#![cfg(feature = "harness")]

use war3::harness::{
    bundle_to_json, diff_events, diff_frames, diff_pcm, expand_timeline, parse_bundle_json,
    parse_scenario_str, timeline_end_ms, EventDiffConfig, EventPayload, FrameDiffConfig, FrameHash,
    InputAction, PcmDiffConfig, PcmSegmentHash,
};

fn corpus_path() -> String {
    format!(
        "{}/../../evidence/harness/scenarios/menu-options-return.json",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn load_corpus() -> war3::harness::Scenario {
    let text = std::fs::read_to_string(corpus_path())
        .expect("语料 evidence/harness/scenarios/menu-options-return.json 必须在库");
    parse_scenario_str(&text).expect("首场景语料必须可解析")
}

/// 首场景语料：结构合法 + 键盘序列（TAB/RETURN/ESC 候选）确定性。
#[test]
fn corpus_menu_options_return_parses() {
    let sc = load_corpus();
    assert_eq!(sc.id, "menu-options-return");
    assert_eq!(sc.steps.len(), 3);
    // 全键盘序列（E-0094/E-0072/E-0101 依据；无鼠标步）。
    for (i, s) in sc.steps.iter().enumerate() {
        assert!(
            matches!(s.input, InputAction::Key(_)),
            "step {i} 非键盘输入"
        );
        assert!(s.t_ms > 0);
        if i > 0 {
            assert!(s.t_ms > sc.steps[i - 1].t_ms, "t_ms 必须严格递增");
        }
    }
    // 首版不立验收断言：语料不得携带检查点（无运行时证据）。
    for s in &sc.steps {
        assert!(
            s.expect_checkpoint.is_none(),
            "首版语料不写检查点断言（E-0107 未决项）"
        );
    }
    let vks: Vec<u16> = sc
        .steps
        .iter()
        .map(|s| match s.input {
            InputAction::Key(k) => k.vk,
            InputAction::Mouse(_) => unreachable!(),
        })
        .collect();
    assert_eq!(vks, vec![9, 13, 27], "公开 VK 值：TAB/RETURN/ESC");
}

/// 语料展开：tap → down/up 对；时间线终点 = 末 tap up。
#[test]
fn corpus_expands_deterministically() {
    let sc = load_corpus();
    let tl = expand_timeline(&sc);
    assert_eq!(tl.len(), 6, "3 tap → 6 事件");
    for pair in tl.chunks(2) {
        assert!(matches!(pair[0].payload, EventPayload::KeyDown { .. }));
        assert!(matches!(pair[1].payload, EventPayload::KeyUp { .. }));
        assert!(pair[1].t_ms >= pair[0].t_ms);
    }
    assert_eq!(timeline_end_ms(&sc), 5000 + 60);
}

/// schema 同构：合成事实流 JSON 往返 + diff 函数直接消费往返产物。
#[test]
fn bundle_roundtrip_and_diff_consumption() {
    let mk_frame = |i: u32, t: u64, sha: String| FrameHash {
        index: i,
        t_us: t,
        width: 800,
        height: 600,
        sha256: sha,
        arrival_epoch_us: None,
    };
    let a = war3::harness::CaptureBundle {
        schema_version: war3::harness::SCHEMA_VERSION,
        scenario: "synthetic".into(),
        side: "original".into(),
        meta: war3::harness::json_object(vec![(
            "note",
            war3::harness::JsonValue::Str("合成序列".into()),
        )]),
        environment: None,
        frames: vec![
            mk_frame(0, 0, "a".repeat(64)),
            mk_frame(1, 16_000, "b".repeat(64)),
        ],
        pcm: vec![PcmSegmentHash {
            index: 0,
            t_us: 0,
            samples_per_channel: 9600,
            format: "f32le_48000_2".into(),
            sha256: "c".repeat(64),
            boundary_epoch_us: None,
        }],
        events: vec![war3::harness::EventRecord {
            t_us: 1_000,
            payload: EventPayload::KeyDown { vk: 13 },
        }],
    };
    let text = bundle_to_json(&a);
    let b = parse_bundle_json(&text).expect("往返必须可解析");
    assert_eq!(a, b);

    // diff 函数消费同构 schema：自比对全过。
    assert!(diff_frames(&b.frames, &b.frames, FrameDiffConfig::default()).pass);
    assert!(diff_pcm(&b.pcm, &b.pcm, PcmDiffConfig::default()).pass);
    assert!(
        diff_events(
            &b.events,
            &b.events,
            &b.frames,
            &b.frames,
            EventDiffConfig::default()
        )
        .pass
    );
}

/// diff 帧维度（合成）：单哈希差/计数差/游程坍缩三态。
#[test]
fn diff_frames_synthetic() {
    let mk = |i: u32, t: u64, sha: &str| FrameHash {
        index: i,
        t_us: t,
        width: 4,
        height: 4,
        sha256: sha.into(),
        arrival_epoch_us: None,
    };
    let a = vec![mk(0, 0, "aa"), mk(1, 5, "aa"), mk(2, 10, "bb")];
    let b = vec![mk(0, 0, "aa"), mk(1, 10, "cc")];
    let strict = diff_frames(&a, &b, FrameDiffConfig::default());
    assert!(!strict.pass);
    assert_eq!(strict.first_mismatch_index, Some(1));
    let collapsed = diff_frames(
        &a,
        &b,
        FrameDiffConfig {
            collapse_runs: true,
        },
    );
    // a 坍缩 = [aa, bb]；b 已无游程 = [aa, cc] → 首差仍在序位 1。
    assert!(!collapsed.pass);
    assert_eq!(collapsed.a_count, 2);
    assert_eq!(collapsed.b_count, 2);

    let same = vec![mk(0, 9, "aa")];
    assert!(diff_frames(&same, &same, FrameDiffConfig::default()).pass);
}

/// diff 音频维度（合成）：窗口=接口参数；窗口 0 严格同位。
#[test]
fn diff_pcm_synthetic_window_is_interface_param() {
    let mk = |i: u32, sha: &str| PcmSegmentHash {
        index: i,
        t_us: i as u64,
        samples_per_channel: 100,
        format: "f32le_48000_2".into(),
        sha256: sha.into(),
        boundary_epoch_us: None,
    };
    // b 前移一段（多出开头段）：窗口 1 内对齐。
    let a = vec![mk(0, "x"), mk(1, "y")];
    let b = vec![mk(0, "s"), mk(1, "x"), mk(2, "y")];
    assert!(!diff_pcm(&a, &b, PcmDiffConfig::default()).pass);
    let r = diff_pcm(&a, &b, PcmDiffConfig { window_segments: 1 });
    assert!(r.pass);
    assert_eq!(r.aligned_pairs, vec![(0, 1), (1, 2)]);
}

/// diff 事件维度（合成）：帧边界量化 + 滑限 0 缺省。
#[test]
fn diff_events_synthetic_frame_boundary() {
    let mk_frame = |i: u32, t: u64| FrameHash {
        index: i,
        t_us: t,
        width: 4,
        height: 4,
        sha256: format!("f{i}"),
        arrival_epoch_us: None,
    };
    let frames = vec![mk_frame(0, 0), mk_frame(1, 16_667)];
    let ev = |t: u64, vk: u16| war3::harness::EventRecord {
        t_us: t,
        payload: EventPayload::KeyDown { vk },
    };
    // 同帧边界内（10ms vs 15ms，皆 <16.667ms）。
    let r = diff_events(
        &[ev(10_000, 13)],
        &[ev(15_000, 13)],
        &frames,
        &frames,
        EventDiffConfig::default(),
    );
    assert!(r.pass, "{r:?}");
    // 跨帧边界（15ms vs 20ms）→ slip 1，缺省限 0 失败。
    let r2 = diff_events(
        &[ev(15_000, 13)],
        &[ev(20_000, 13)],
        &frames,
        &frames,
        EventDiffConfig::default(),
    );
    assert!(!r2.pass);
    assert_eq!(r2.max_mapped_slip, Some(1));
}
