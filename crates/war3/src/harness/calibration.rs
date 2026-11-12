//! K2 终裁断言口径（2026-11-12 用户拍板「按建议通过」，P0 跑完班）。
//!
//! 依据：`evidence/harness/k2-calibration-20261112.md` §4 建议表 + 受控重采
//! 矩阵 10 跑数据（noesc×5+主场景×5，全部 rc=0，同机 60Hz/DPI120 冷启动）。
//! 口径三件：
//! 1. **EVENTS=精确序列全等**——载荷序列（`EventPayload` 派生 `PartialEq`）
//!    逐项相等是本屏族第一验收维（受控矩阵 20 对两两全等，含跨组）；
//! 2. **FRAMES/PCM=计数窗口**——帧数/段数落在受控矩阵观测极差窗内
//!    （noesc 帧 [296,418]、主场景帧 [135,464]、PCM 段 27±1/41）；
//! 3. **帧哈希/PCM 段哈希断言在本屏族判死**（K2 终裁）——跨跑帧哈希 LCS=1、
//!    PCM 段哈希 0/41 全互异，受控会话（同机同刷新率冷启动）不能消除=
//!    主菜单 3D 背景实时渲染的内容非确定性；哈希断言转归静态屏场景后置
//!    标定（k2-calibration-20261112.md §6），本模块**不设**任何哈希相等断言。

use super::schema::{CaptureBundle, EventPayload};

/// 单场景的 K2 断言窗口。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct K2Window {
    /// 帧数窗口（含端点；受控矩阵观测极差）。
    pub frames: (usize, usize),
    /// PCM 段数窗口（含端点）。
    pub pcm_segments: (usize, usize),
}

/// K2 终裁窗口表（场景 id → 窗口）。数据支撑：k2cal-20261112 矩阵。
pub const K2_WINDOWS: &[(&str, K2Window)] = &[
    (
        "menu-options-return-noesc",
        K2Window {
            frames: (296, 418),
            pcm_segments: (26, 27),
        },
    ),
    (
        "menu-options-return",
        K2Window {
            frames: (135, 464),
            pcm_segments: (41, 41),
        },
    ),
];

/// 期望事件载荷序列（场景 id → 载荷序）。来源=场景语料步序的 tap 展开
/// （down+up 对；TAB=9/RETURN=13/ESC=27），与 recorder 回执形态一致
/// （受控矩阵 10 跑逐跑全等的事实序）。
pub fn expected_event_sequence(scenario: &str) -> Option<Vec<EventPayload>> {
    let keys: &[u16] = match scenario {
        "menu-options-return-noesc" => &[9, 13],
        "menu-options-return" => &[9, 13, 27],
        _ => return None,
    };
    Some(
        keys.iter()
            .flat_map(|vk| {
                [
                    EventPayload::KeyDown { vk: *vk },
                    EventPayload::KeyUp { vk: *vk },
                ]
            })
            .collect(),
    )
}

/// 单项检查结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    Pass,
    Fail(String),
}

/// 对一份捕获执行 K2 终裁断言（EVENTS 精确序列 + 帧/段计数窗口）。
///
/// 未登记窗口的场景返回 `Fail`（不猜、不静默放行）。
pub fn check_k2_bundle(bundle: &CaptureBundle) -> Vec<(&'static str, CheckOutcome)> {
    let mut out = Vec::new();
    let window = K2_WINDOWS
        .iter()
        .find(|(id, _)| *id == bundle.scenario)
        .map(|(_, w)| *w);
    match window {
        None => out.push((
            "scenario-registered",
            CheckOutcome::Fail(format!("scenario {} 无 K2 窗口登记", bundle.scenario)),
        )),
        Some(w) => {
            let n = bundle.frames.len();
            out.push((
                "frames-window",
                if n >= w.frames.0 && n <= w.frames.1 {
                    CheckOutcome::Pass
                } else {
                    CheckOutcome::Fail(format!("frames={n} ∉ [{}, {}]", w.frames.0, w.frames.1))
                },
            ));
            let p = bundle.pcm.len();
            out.push((
                "pcm-window",
                if p >= w.pcm_segments.0 && p <= w.pcm_segments.1 {
                    CheckOutcome::Pass
                } else {
                    CheckOutcome::Fail(format!(
                        "pcm={p} ∉ [{}, {}]",
                        w.pcm_segments.0, w.pcm_segments.1
                    ))
                },
            ));
        }
    }
    let expected = expected_event_sequence(&bundle.scenario);
    let got: Vec<&EventPayload> = bundle.events.iter().map(|e| &e.payload).collect();
    let events_outcome = match expected {
        None => CheckOutcome::Fail(format!("scenario {} 无期望事件序登记", bundle.scenario)),
        Some(exp) => {
            let eq = got.len() == exp.len() && got.iter().zip(exp.iter()).all(|(a, b)| *a == b);
            if eq {
                CheckOutcome::Pass
            } else {
                let first_diff = got
                    .iter()
                    .zip(exp.iter())
                    .position(|(a, b)| *a != b)
                    .unwrap_or(got.len().min(exp.len()));
                CheckOutcome::Fail(format!(
                    "事件载荷序不等（期望 {} 项/实得 {} 项；首异位 {}）",
                    exp.len(),
                    got.len(),
                    first_diff
                ))
            }
        }
    };
    out.push(("events-sequence", events_outcome));
    out
}
