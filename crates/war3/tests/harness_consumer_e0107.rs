//! E-0107 recorder 对拍消费方测试（TR-HARNESS 真机接线刀；feature=harness 门内）。
//!
//! 消费**真实在库捕获** `evidence/harness/captures/menu-options-return/
//! bundle.json`（E-0107 ⑤ 首跑产物，登记 sha256 `97007da3…54b3ef`）：
//! - schema 回读（harness::json 严格子集 + parse_bundle_json）；
//! - diff 三维指标对真捕获的可执行性（自比对=管线 sanity）；
//! - 失配定位能力（机械扰动副本）；
//! - 计划时间线 ↔ 捕获事件流的对拍事实（E-0107 ⑤ 登记的 <1ms 级偏差）。
//!
//! 断言全部机械事实（登记哈希/计数/偏差界），不含任何观感或验收宣称。

#![cfg(feature = "harness")]

use war3::harness::{
    diff_events, diff_frames, diff_pcm, expand_timeline, parse_bundle_json, parse_scenario_str,
    EventDiffConfig, FrameDiffConfig, PcmDiffConfig,
};
use war3::harness::{EventPayload, FrameHash, KeyPhase};

const CAPTURE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/harness/captures/menu-options-return/bundle.json"
);
const SCENARIO_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/harness/scenarios/menu-options-return.json"
);

fn load_capture() -> war3::harness::CaptureBundle {
    let text = std::fs::read_to_string(CAPTURE_PATH)
        .expect("在库捕获存在（E-0107 ⑤ 登记；缺失=语料被移动）");
    parse_bundle_json(&text).expect("登记捕获过严格 schema 回读")
}

/// 登记（E-0107 ⑤）机械事实：35 帧 / 41 PCM 段 / 6 事件 / side=original /
/// pcm_format=f32le_48000_2 / 段额 9600 样本 / 窗口矩形裁剪。
#[test]
fn consumer_real_bundle_schema_roundtrip_matches_registered_facts() {
    let b = load_capture();
    assert_eq!(b.schema_version, 1);
    assert_eq!(b.scenario, "menu-options-return");
    assert_eq!(b.side, "original");
    assert_eq!(b.frames.len(), 35, "E-0107 ⑤ 登记帧数");
    assert_eq!(b.pcm.len(), 41, "E-0107 ⑤ 登记 PCM 段数");
    assert_eq!(b.events.len(), 6, "E-0107 ⑤ 登记事件数");
    // 帧序号连续（稳定排序后从 0 连续编号）。
    for (i, f) in b.frames.iter().enumerate() {
        assert_eq!(f.index as usize, i);
        assert!(f.width > 0 && f.height > 0, "非 0×0 空哈希流（坑位沿守）");
    }
    // PCM 段格式/段额（登记 f32le_48000_2 / 9600 samples）。
    let first = &b.pcm[0];
    assert_eq!(first.format, "f32le_48000_2");
    assert_eq!(first.samples_per_channel, 9600);
    // 35/35 帧哈希互异（登记事实：菜单面连续动画——帧哈希验收口径标定输入）。
    let mut uniq: Vec<&str> = b.frames.iter().map(|f| f.sha256.as_str()).collect();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(uniq.len(), 35, "登记事实：帧哈希全互异（连续动画面）");
}

/// diff 三维指标对真捕获的可执行性：自比对（bundle vs 自身）三维全过。
#[test]
fn consumer_self_diff_executes_on_real_capture() {
    let b = load_capture();
    let fr = diff_frames(&b.frames, &b.frames, FrameDiffConfig::default());
    assert!(fr.pass, "{fr:?}");
    assert_eq!(fr.compared_pairs, 35);
    let pr = diff_pcm(&b.pcm, &b.pcm, PcmDiffConfig::default());
    assert!(pr.pass, "{pr:?}");
    assert_eq!(pr.aligned_pairs.len(), 41);
    let er = diff_events(
        &b.events,
        &b.events,
        &b.frames,
        &b.frames,
        EventDiffConfig::default(),
    );
    assert!(er.pass, "{er:?}");
    assert_eq!(er.mapped_pairs, 6, "全部事件映射到帧边界");
    assert_eq!(er.max_mapped_slip, Some(0), "自比对同帧边界");
}

/// 失配定位能力（机械扰动副本，非观感）：翻转一帧哈希→定位该序位；
/// 掉一段 PCM→unmatched 计数反映；事件跨帧边界平移→slip 报告。
#[test]
fn consumer_diff_locates_perturbations() {
    let b = load_capture();

    // 帧：翻转序位 7 的哈希（保持合法十六进制形状）。
    let mut perturbed_frame = |i: usize, sha: String| -> Vec<FrameHash> {
        let mut fs = b.frames.clone();
        fs[i].sha256 = sha;
        fs
    };
    let flipped = perturbed_frame(7, "f".repeat(64));
    let fr = diff_frames(&b.frames, &flipped, FrameDiffConfig::default());
    assert!(!fr.pass);
    assert_eq!(fr.first_mismatch_index, Some(7), "失配定位到扰动序位");
    // 游程坍缩口径：真捕获帧哈希全互异 → 坍缩前后两侧一致，扰动仍定位 7。
    let fr_c = diff_frames(
        &b.frames,
        &flipped,
        FrameDiffConfig {
            collapse_runs: true,
        },
    );
    assert!(!fr_c.pass);
    assert_eq!(fr_c.first_mismatch_index, Some(7));

    // PCM：左侧多出首段（右=左去首段）→「左多首段」形态机械事实：
    // 左首段无命中（unmatched_a=[0]）、右 40 段全部被后续对齐消耗
    // （unmatched_b 空）；段数不等 → pass 恒不成立（窗宽只影响对齐
    // 能力，不把缺段算成相等）。
    let pcm_shifted = &b.pcm[1..];
    for window in [0usize, 1] {
        let r = diff_pcm(
            &b.pcm,
            pcm_shifted,
            PcmDiffConfig {
                window_segments: window,
            },
        );
        assert!(!r.pass, "窗 {window} 下缺段不失等");
        assert_eq!(r.aligned_pairs.len(), 40, "窗 {window} 内其余 40 段对齐");
        assert_eq!(r.unmatched_a, vec![0]);
        assert!(r.unmatched_b.is_empty());
    }

    // 事件：把事件 0 平移 +300ms（跨越 ~220ms 帧距）→ 帧边界 slip ≥1。
    let mut evs = b.events.clone();
    evs[0].t_us += 300_000;
    let slipped = diff_events(
        &b.events,
        &evs,
        &b.frames,
        &b.frames,
        EventDiffConfig::default(),
    );
    assert!(!slipped.pass);
    assert!(
        slipped.max_mapped_slip.unwrap_or(0) >= 1,
        "跨帧边界平移报告 slip（帧序号差）"
    );
    let relaxed = diff_events(
        &b.events,
        &evs,
        &b.frames,
        &b.frames,
        EventDiffConfig { max_frame_slip: 2 },
    );
    assert!(relaxed.pass, "容差放宽后同一平移可过（接口可执行性）");
}

/// 计划时间线 ↔ 捕获事件流：载荷序列精确相等 + 每对 Δt 偏差
/// < 5000us（E-0107 ⑤ 登记「偏差 <1ms 级」的宽松机械界，防止漂移）。
#[test]
fn consumer_planned_timeline_matches_captured_event_payloads() {
    let b = load_capture();
    let scenario_text = std::fs::read_to_string(SCENARIO_PATH).expect("场景语料在库（E-0107 ①）");
    let scenario = parse_scenario_str(&scenario_text).expect("语料过严格解析");
    let planned = expand_timeline(&scenario);

    assert_eq!(planned.len(), 6, "3 tap 步展开 6 事件");
    assert_eq!(planned.len(), b.events.len());
    for (i, (p, c)) in planned.iter().zip(b.events.iter()).enumerate() {
        // 载荷精确相等（tap→down/up 对，vk 9/13/27）。
        let vk = match (&p.payload, &c.payload) {
            (EventPayload::KeyDown { vk: a }, EventPayload::KeyDown { vk: b }) if a == b => *a,
            (EventPayload::KeyUp { vk: a }, EventPayload::KeyUp { vk: b }) if a == b => *a,
            (a, b) => panic!("对位 {i} 载荷失配: {a:?} vs {b:?}"),
        };
        assert!([9u16, 13, 27].contains(&vk), "语料键集");
        // Δt：计划 t_ms → 场景原点即捕获起点（recorder 以会话原点起算）。
        let planned_us = p.t_ms * 1000;
        let dev = c.t_us.abs_diff(planned_us);
        assert!(dev < 5_000, "对位 {i} 偏差 {dev}us（登记 <1ms 级的宽松界）");
    }
}

/// 相位载荷面：捕获事件 down/up 交替（tap 展开语义在真捕获中的机械呈现）。
#[test]
fn consumer_captured_events_alternate_down_up() {
    let b = load_capture();
    let kinds: Vec<(&str, u16)> = b
        .events
        .iter()
        .map(|e| match &e.payload {
            EventPayload::KeyDown { vk } => ("down", *vk),
            EventPayload::KeyUp { vk } => ("up", *vk),
            _ => ("other", 0),
        })
        .collect();
    assert_eq!(kinds.len(), 6);
    for pair in kinds.chunks(2) {
        assert_eq!(pair[0].0, "down", "tap 展开先 down");
        assert_eq!(pair[1].0, "up", "tap 展开后 up");
        assert_eq!(pair[0].1, pair[1].1, "同 tap 的 down/up 同 vk");
    }
    // 键序：TAB(9) → RETURN(13) → ESC(27)。
    assert_eq!(kinds[0].1, 9);
    assert_eq!(kinds[2].1, 13);
    assert_eq!(kinds[4].1, 27);
    // KeyPhase 在此仅作导入防漂移（scenario/schema 公共类型面）。
    let _ = KeyPhase::Tap;
}
