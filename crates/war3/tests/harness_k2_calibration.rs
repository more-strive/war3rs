//! K2 终裁断言口径测试（2026-11-12 用户拍板「按建议通过」，P0 跑完班）。
//!
//! 消费**受控重采矩阵 10 份在库捕获** `evidence/harness/captures/k2cal-20261112/`
//! （noesc×5+主场景×5，全部 rc=0；MANIFEST.txt 登记 10 份 bundle sha256）：
//! - 每份过 [`check_k2_bundle`]：EVENTS 精确序列全等 + 帧数/PCM 段数计数窗口；
//! - 跨跑事件载荷序列两两全等（20 对，K2 终裁第一验收维的机械复现）；
//! - 帧哈希/PCM 段哈希**不设断言**（K2 终裁：本屏族判死——受控矩阵跨跑
//!   LCS=1 / 0/41 全互异，k2-calibration-20261112.md §2/§3 数据；转静态屏
//!   场景后置标定）。
//!
//! 依据链：K2 裁决=进标定期（k2-20261112.md §9）→ 受控矩阵+定标档
//! （k2-calibration-20261112.md §4 建议表）→ 用户终裁 2026-11-12 深夜。

#![cfg(feature = "harness")]

use war3::harness::calibration::{check_k2_bundle, expected_event_sequence};
use war3::harness::parse_bundle_json;

/// 捕获批次根：默认 = 11-12 受控矩阵 10 份对照（行为与 K2 终裁时一致）；
/// 他机新批次回灌用 `WAR3_K2_CAPTURES=<批次目录>` 覆盖，口径见
/// `evidence/harness/remote-pkg/README.md` §6。只换数据来源，不改断言。
fn base_dir() -> String {
    std::env::var("WAR3_K2_CAPTURES").unwrap_or_else(|_| {
        format!(
            "{}/../../evidence/harness/captures/k2cal-20261112",
            env!("CARGO_MANIFEST_DIR")
        )
    })
}

fn load_run(name: &str) -> war3::harness::CaptureBundle {
    let p = format!("{}/{name}/bundle.json", base_dir());
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("受控矩阵捕获存在（{name}；缺失=语料被移动）：{e}"));
    parse_bundle_json(&text).unwrap_or_else(|e| panic!("{name} 过严格 schema 回读：{e}"))
}

fn runs(scenario: &str) -> Vec<war3::harness::CaptureBundle> {
    (1..=5)
        .map(|i| load_run(&format!("{scenario}-r{i}")))
        .collect()
}

/// 每份捕获过 K2 终裁断言（EVENTS 序列 + 帧/段窗口）——10/10 必须 Pass。
#[test]
fn k2_verdict_all_ten_runs_pass() {
    for scenario in ["menu-options-return-noesc", "menu-options-return"] {
        for b in runs(scenario) {
            for (item, outcome) in check_k2_bundle(&b) {
                match outcome {
                    war3::harness::calibration::CheckOutcome::Pass => {}
                    war3::harness::calibration::CheckOutcome::Fail(msg) => {
                        panic!("{} {} 不达 K2 终裁口径：{}", b.scenario, item, msg)
                    }
                }
            }
        }
    }
}

/// 跨跑事件载荷序列两两全等（每场景 10 对 ×2=20 对；K2 第一验收维复现）。
#[test]
fn k2_verdict_event_sequences_pairwise_equal() {
    for scenario in ["menu-options-return-noesc", "menu-options-return"] {
        let rs = runs(scenario);
        let seqs: Vec<Vec<war3::harness::EventPayload>> = rs
            .iter()
            .map(|b| b.events.iter().map(|e| e.payload.clone()).collect())
            .collect();
        for i in 0..seqs.len() {
            for j in i + 1..seqs.len() {
                assert_eq!(
                    seqs[i],
                    seqs[j],
                    "{scenario} r{} vs r{} 事件载荷序必须全等（K2 终裁第一验收维）",
                    i + 1,
                    j + 1
                );
            }
        }
        // 且等于口径登记的期望序。
        let exp = expected_event_sequence(scenario).expect("两场景均已登记期望序");
        for (i, s) in seqs.iter().enumerate() {
            assert_eq!(
                s.len(),
                exp.len(),
                "{scenario} r{} 事件数与期望序不符",
                i + 1
            );
            for (a, b) in s.iter().zip(exp.iter()) {
                assert_eq!(a, b, "{scenario} r{} 载荷不等", i + 1);
            }
        }
    }
}

/// 窗口语义自检：登记表覆盖两场景；未知场景必须显式 Fail（不静默放行）。
#[test]
fn k2_verdict_unknown_scenario_fails_explicitly() {
    let text = std::fs::read_to_string(format!(
        "{}/menu-options-return-noesc-r1/bundle.json",
        base_dir()
    ))
    .expect("r1 在库");
    let mut b = parse_bundle_json(&text).expect("schema");
    b.scenario = "not-a-scenario".into();
    let outcomes = check_k2_bundle(&b);
    assert!(outcomes.iter().any(|(item, o)| {
        *item == "scenario-registered"
            && matches!(o, war3::harness::calibration::CheckOutcome::Fail(_))
    }));
}
