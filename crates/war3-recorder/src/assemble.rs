//! 事实流装配（纯函数）：三线程收集的原始记录 → 排序编号 → 同构 schema bundle
//! → 落盘 JSON。schema 单一定义点在 `war3::harness`（双端 diff 同构前提）。

use std::path::Path;

use sha2::{Digest, Sha256};
use war3::harness::{
    bundle_to_json, CaptureBundle, EventPayload, EventRecord, FrameHash, JsonValue, PcmSegmentHash,
    SCHEMA_VERSION,
};

use crate::segmenter::RawSegment;

/// 一帧捕获的原始记录（编号由装配统一赋）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFrame {
    /// 捕获时刻（会话墙钟相对微秒）。
    pub t_us: u64,
    /// 帧到达绝对时标（UNIX epoch 微秒；会话钟原点线性映射，加法扩展）。
    pub arrival_epoch_us: Option<u64>,
    pub width: u32,
    pub height: u32,
    /// 帧打包像素字节 SHA-256（小写十六进制）。
    pub sha256: String,
}

/// 一条输入回执（编号无；事件流按 t_us 稳定排序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEvent {
    pub t_us: u64,
    pub payload: EventPayload,
}

/// 捕获元信息（写入 bundle.meta；diff 不消费，只作溯源）。
/// K2 标定期加法扩展（K2 §1）：帧节奏模式/节拍参数 + 会话钟绝对映射原点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureMeta {
    pub inject: String,
    pub full_frame: bool,
    pub window_class: String,
    pub window_found: bool,
    pub window_rect: Option<(i32, i32, i32, i32)>,
    pub pcm_segment_ms: u32,
    pub pcm_format: String,
    pub tail_ms: u64,
    pub capture_end_ms: u64,
    /// 帧采集节奏模式："arrival"（到达驱动=B 案，缺省）|"fixed_tick"（固定
    /// 节拍拉取=A 案）。
    pub frame_mode: String,
    /// A 案节拍分频（fps=刷新率/div）；B 案=None。
    pub frame_tick_div: Option<u32>,
    /// A 案节拍源刷新率（主显示当前模式，Hz）；B 案=None。
    pub frame_tick_refresh_hz: Option<u64>,
    /// A 案节拍周期微秒（div*1e6/refresh_hz）；B 案=None。
    pub frame_tick_period_us: Option<u64>,
    /// 会话钟原点绝对时刻（UNIX epoch 微秒）——所有 t_us/到达时标的线性
    /// 映射原点（加法扩展溯源字段）。
    pub clock_origin_epoch_us: u64,
    /// 会话钟 QPC 原点原始计数（与 qpc_freq 一起构成相对↔绝对换算规则）。
    pub clock_origin_qpc: i64,
    /// QPC 频率（每秒计数）。
    pub qpc_freq: u64,
}

/// 装配 bundle：三路原始记录各按 t_us 稳定排序、从 0 连续编号。
/// 稳定排序保留同刻线程内产出序（同刻相对序确定性）。
/// `environment`：环境清单（K2 §1 加法扩展；None=不附，既有行为）。
pub fn assemble_bundle(
    scenario_id: &str,
    side: &str,
    meta: &CaptureMeta,
    environment: Option<JsonValue>,
    mut frames: Vec<RawFrame>,
    mut segments: Vec<RawSegment>,
    mut events: Vec<RawEvent>,
) -> CaptureBundle {
    frames.sort_by_key(|f| f.t_us);
    segments.sort_by_key(|s| s.t_us);
    events.sort_by_key(|e| e.t_us);

    let frames = frames
        .into_iter()
        .enumerate()
        .map(|(i, f)| FrameHash {
            index: i as u32,
            t_us: f.t_us,
            arrival_epoch_us: f.arrival_epoch_us,
            width: f.width,
            height: f.height,
            sha256: f.sha256,
        })
        .collect();
    let pcm = segments
        .into_iter()
        .enumerate()
        .map(|(i, s)| PcmSegmentHash {
            index: i as u32,
            t_us: s.t_us,
            boundary_epoch_us: s.boundary_epoch_us,
            samples_per_channel: s.samples_per_channel,
            format: s.format,
            sha256: s.sha256,
        })
        .collect();
    let events = events
        .into_iter()
        .map(|e| EventRecord {
            t_us: e.t_us,
            payload: e.payload,
        })
        .collect();

    let rect = meta.window_rect;
    // meta 为 war3 harness JsonValue（内置严格 JSON 子集，键定序）；diff 不消费。
    // 加法扩展键：frame_mode/frame_tick_*/clock_origin_*（既有捕获无这些键，
    // 形状不变）。
    let mut meta_entries: Vec<(&str, JsonValue)> = vec![
        ("inject", JsonValue::Str(meta.inject.clone())),
        ("full_frame", JsonValue::Bool(meta.full_frame)),
        ("window_class", JsonValue::Str(meta.window_class.clone())),
        ("window_found", JsonValue::Bool(meta.window_found)),
        (
            "window_rect",
            match rect {
                Some((l, t, r, b)) => JsonValue::Array(
                    [
                        JsonValue::Int(l as i128),
                        JsonValue::Int(t as i128),
                        JsonValue::Int(r as i128),
                        JsonValue::Int(b as i128),
                    ]
                    .to_vec(),
                ),
                None => JsonValue::Null,
            },
        ),
        (
            "pcm_segment_ms",
            JsonValue::Int(meta.pcm_segment_ms as i128),
        ),
        ("pcm_format", JsonValue::Str(meta.pcm_format.clone())),
        ("tail_ms", JsonValue::Int(meta.tail_ms as i128)),
        (
            "capture_end_ms",
            JsonValue::Int(meta.capture_end_ms as i128),
        ),
        (
            "recorder_version",
            JsonValue::Str(env!("CARGO_PKG_VERSION").into()),
        ),
        ("frame_mode", JsonValue::Str(meta.frame_mode.clone())),
        (
            "clock_origin_epoch_us",
            JsonValue::Int(meta.clock_origin_epoch_us as i128),
        ),
        (
            "clock_origin_qpc",
            JsonValue::Int(meta.clock_origin_qpc as i128),
        ),
        ("qpc_freq", JsonValue::Int(meta.qpc_freq as i128)),
    ];
    if let Some(div) = meta.frame_tick_div {
        meta_entries.push(("frame_tick_div", JsonValue::Int(div as i128)));
    }
    if let Some(hz) = meta.frame_tick_refresh_hz {
        meta_entries.push(("frame_tick_refresh_hz", JsonValue::Int(hz as i128)));
    }
    if let Some(p) = meta.frame_tick_period_us {
        meta_entries.push(("frame_tick_period_us", JsonValue::Int(p as i128)));
    }
    let meta_value = JsonValue::Object(
        meta_entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    );
    CaptureBundle {
        schema_version: SCHEMA_VERSION,
        scenario: scenario_id.to_string(),
        side: side.to_string(),
        meta: meta_value,
        environment,
        frames,
        pcm,
        events,
    }
}

/// bundle 落盘：`<out_dir>/bundle.json`（目录不存在则递归创建；已存在同名文件
/// 拒绝覆盖——捕获产物唯一性纪律，重跑前显式删除）。
pub fn write_bundle(out_dir: &Path, bundle: &CaptureBundle) -> Result<std::path::PathBuf, String> {
    let dir = out_dir.to_path_buf();
    if dir.exists() && !dir.is_dir() {
        return Err(format!("输出路径已存在且不是目录：{}", dir.display()));
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建输出目录失败：{e}"))?;
    let path = dir.join("bundle.json");
    if path.exists() {
        return Err(format!("bundle 已存在，拒绝覆盖：{}", path.display()));
    }
    let text = bundle_to_json(bundle);
    std::fs::write(&path, text.as_bytes()).map_err(|e| format!("写 bundle 失败：{e}"))?;
    Ok(path)
}

/// 字节流 SHA-256（小写十六进制）——帧打包字节哈希入口。
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    crate::segmenter::hex_lower(&h.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use war3::harness::{
        bundle_to_json, diff_events, diff_frames, diff_pcm, parse_bundle_json, EventDiffConfig,
        FrameDiffConfig, PcmDiffConfig,
    };

    fn meta() -> CaptureMeta {
        CaptureMeta {
            inject: "sendinput".into(),
            full_frame: false,
            window_class: "Warcraft III".into(),
            window_found: true,
            window_rect: Some((0, 0, 800, 600)),
            pcm_segment_ms: 200,
            pcm_format: "f32le_48000_2".into(),
            tail_ms: 3000,
            capture_end_ms: 8000,
            frame_mode: "arrival".into(),
            frame_tick_div: None,
            frame_tick_refresh_hz: None,
            frame_tick_period_us: None,
            clock_origin_epoch_us: 1_760_000_000_000_000,
            clock_origin_qpc: 123_456,
            qpc_freq: 10_000_000,
        }
    }

    #[test]
    fn assemble_sorts_and_indexes() {
        let frames = vec![
            RawFrame {
                t_us: 30,
                arrival_epoch_us: Some(1_760_000_000_000_030),
                width: 8,
                height: 8,
                sha256: "cc".repeat(32),
            },
            RawFrame {
                t_us: 10,
                arrival_epoch_us: Some(1_760_000_000_000_010),
                width: 8,
                height: 8,
                sha256: "aa".repeat(32),
            },
            RawFrame {
                t_us: 20,
                arrival_epoch_us: Some(1_760_000_000_000_020),
                width: 8,
                height: 8,
                sha256: "bb".repeat(32),
            },
        ];
        let segs = vec![
            RawSegment {
                t_us: 100_000,
                start_sample: 9600,
                boundary_epoch_us: Some(1_760_000_000_100_000),
                samples_per_channel: 100,
                format: "f".into(),
                sha256: "d1".repeat(32),
            },
            RawSegment {
                t_us: 0,
                start_sample: 0,
                boundary_epoch_us: Some(1_760_000_000_000_000),
                samples_per_channel: 100,
                format: "f".into(),
                sha256: "d0".repeat(32),
            },
        ];
        let events = vec![
            RawEvent {
                t_us: 5,
                payload: EventPayload::KeyUp { vk: 9 },
            },
            RawEvent {
                t_us: 1,
                payload: EventPayload::KeyDown { vk: 9 },
            },
        ];
        let env = Some(war3::harness::json_object(vec![(
            "dpi_system",
            JsonValue::Int(120),
        )]));
        let b = assemble_bundle("sc", "original", &meta(), env, frames, segs, events);
        assert_eq!(
            b.frames
                .iter()
                .map(|f| f.sha256.as_str())
                .collect::<Vec<_>>(),
            ["aa".repeat(32), "bb".repeat(32), "cc".repeat(32)]
        );
        assert_eq!(b.frames[1].index, 1);
        // 可选加法字段逐值透传。
        assert_eq!(b.frames[0].arrival_epoch_us, Some(1_760_000_000_000_010));
        assert_eq!(b.pcm[0].boundary_epoch_us, Some(1_760_000_000_000_000));
        assert!(b.environment.is_some());
        assert_eq!(b.pcm[0].t_us, 0);
        assert_eq!(b.events[0].t_us, 1);
        // schema 往返（同构断言：war3 harness 可读回）。
        let text = bundle_to_json(&b);
        let back = parse_bundle_json(&text).unwrap();
        assert_eq!(b, back);
    }

    #[test]
    fn fixed_tick_meta_keys_present_arrival_keys_absent() {
        // A 案 meta：frame_tick_* 键出现。
        let mut m = meta();
        m.frame_mode = "fixed_tick".into();
        m.frame_tick_div = Some(2);
        m.frame_tick_refresh_hz = Some(60);
        m.frame_tick_period_us = Some(33_333);
        let b = assemble_bundle("sc", "original", &m, None, vec![], vec![], vec![]);
        let text = bundle_to_json(&b);
        assert!(text.contains("frame_tick_div"));
        assert!(text.contains("frame_tick_refresh_hz"));
        assert!(text.contains("frame_tick_period_us"));
        assert!(text.contains("fixed_tick"));
        // B 案 meta（缺省）：frame_tick_* 键不出现（加法缺省缺键）。
        let b2 = assemble_bundle("sc", "original", &meta(), None, vec![], vec![], vec![]);
        let text2 = bundle_to_json(&b2);
        assert!(!text2.contains("frame_tick_div"));
        assert!(text2.contains("arrival"));
        // environment=None → 顶层无该键。
        assert!(!text2.contains("\"environment\""));
    }

    #[test]
    fn bundle_feeds_diff_metrics() {
        // 同构闭环：assemble 产物直接喂三维 diff（自比对全过）。
        let frames = vec![RawFrame {
            t_us: 0,
            arrival_epoch_us: None,
            width: 4,
            height: 4,
            sha256: "aa".repeat(32),
        }];
        let b = assemble_bundle(
            "sc",
            "original",
            &meta(),
            None,
            frames.clone(),
            vec![],
            vec![],
        );
        let b2 = assemble_bundle("sc", "rebuild", &meta(), None, frames, vec![], vec![]);
        assert!(diff_frames(&b.frames, &b2.frames, FrameDiffConfig::default()).pass);
        assert!(diff_pcm(&b.pcm, &b2.pcm, PcmDiffConfig::default()).pass);
        assert!(
            diff_events(
                &b.events,
                &b2.events,
                &b.frames,
                &b2.frames,
                EventDiffConfig::default()
            )
            .pass
        );
    }

    #[test]
    fn sha256_hex_deterministic() {
        let a = sha256_hex(b"war3");
        let b = sha256_hex(b"war3");
        let c = sha256_hex(b"war4");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn write_refuses_overwrite() {
        let tmp = std::env::temp_dir().join(format!("war3rec-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let b = assemble_bundle("sc", "original", &meta(), None, vec![], vec![], vec![]);
        let p1 = write_bundle(&tmp, &b).unwrap();
        assert!(p1.ends_with("bundle.json"));
        assert!(write_bundle(&tmp, &b).is_err(), "拒绝覆盖");
        std::fs::remove_dir_all(&tmp).ok();
    }
}
