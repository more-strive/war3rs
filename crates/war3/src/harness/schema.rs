//! E-0107 捕获事实流 schema：帧哈希 / PCM 段哈希 / 事件记录（ADR-0001 §决策 2/3）。
//!
//! 同构纪律：schema 单一定义点在本模块。原版侧 recorder（`crates/war3-recorder`）
//! 产出与重建侧 runner（后续刀）产出都序列化为同一形状，经 [`parse_bundle_json`]
//! 回读后交 `diff`（`crate::harness::diff`）运行——双端 diff 可执行的前提即此同构。
//!
//! JSON 形状（`schema_version` 恒 [`SCHEMA_VERSION`]，不符即拒绝）：
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "scenario": "menu-options-return",
//!   "side": "original",
//!   "meta": { "capture 配置记录，diff 不消费" },
//!   "frames": [
//!     { "index": 0, "t_us": 1234, "width": 800, "height": 600,
//!       "sha256": "64 位十六进制小写" }
//!   ],
//!   "pcm": [
//!     { "index": 0, "t_us": 0, "samples_per_channel": 9600,
//!       "format": "f32le_48000_2", "sha256": "…" }
//!   ],
//!   "events": [
//!     { "t_us": 2000123,
//!       "payload": { "kind": "key_down", "vk": 13 } }
//!   ]
//! }
//! ```
//!
//! 时钟域约定：
//! - 帧/事件 `t_us` = 捕获会话开始的墙钟相对微秒（QPC 单调原点）。
//! - PCM 段 `t_us` = 样本钟位置（累计每声道样本数换算微秒），与墙钟无关；
//!   音频对齐窗口（`diff::PcmDiffConfig::window_segments`）按段序号计，
//!   不跨钟域。

use std::collections::BTreeMap;

use super::json::{parse as json_parse, JsonValue};
use super::scenario::{KeyPhase, MouseButton, ScenarioError};

/// 当前 schema 版本。
pub const SCHEMA_VERSION: u32 = 1;

/// 一帧捕获的逐位哈希记录。哈希对象 = 打包后逐行像素字节（去行距），仅作哈希源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameHash {
    /// 会话内时间序号（按 `t_us` 升序重排后从 0 连续编号）。
    pub index: u32,
    /// 捕获时刻（会话墙钟相对微秒）。
    pub t_us: u64,
    pub width: u32,
    pub height: u32,
    /// 帧内容 SHA-256（小写十六进制）。
    pub sha256: String,
}

/// 一段 PCM 的哈希记录（滑窗对齐单元）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmSegmentHash {
    /// 时间序号（按 `t_us` 升序重排后连续编号）。
    pub index: u32,
    /// 段首样本钟位置（微秒）。
    pub t_us: u64,
    /// 本段每声道样本数（部分尾段允许小于段额）。
    pub samples_per_channel: u32,
    /// 混音格式标识（如 `"f32le_48000_2"`），双端一致才可比。
    pub format: String,
    /// 段原始 PCM 字节 SHA-256（静音段按全零字节计，见 recorder 约定）。
    pub sha256: String,
}

/// 事件载荷（输入回执/检查点）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventPayload {
    KeyDown {
        vk: u16,
    },
    KeyUp {
        vk: u16,
    },
    Mouse {
        button: MouseButton,
        x: i32,
        y: i32,
        phase: KeyPhase,
    },
    /// 检查点到达（runner 侧语义；recorder 首版只回执输入）。
    Checkpoint {
        id: String,
    },
}

impl EventPayload {
    /// 载荷种类名（报告可读面；序列相等判定用派生 `PartialEq`，不用此串）。
    pub fn kind_name(&self) -> &'static str {
        match self {
            EventPayload::KeyDown { .. } => "key_down",
            EventPayload::KeyUp { .. } => "key_up",
            EventPayload::Mouse { .. } => "mouse",
            EventPayload::Checkpoint { .. } => "checkpoint",
        }
    }
}

/// 一条事件记录（时间戳 + 载荷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    /// 事件时刻（会话墙钟相对微秒）。
    pub t_us: u64,
    pub payload: EventPayload,
}

/// 一次捕获的完整事实流。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureBundle {
    pub schema_version: u32,
    /// 场景 id（与 `Scenario::id` 对应）。
    pub scenario: String,
    /// 捕获方标识（`"original"` / `"rebuild"`；diff 不依赖取值）。
    pub side: String,
    /// 捕获配置记录（裁剪/格式/参数等；diff 不消费，只作溯源）。
    pub meta: JsonValue,
    pub frames: Vec<FrameHash>,
    pub pcm: Vec<PcmSegmentHash>,
    pub events: Vec<EventRecord>,
}

/// schema 错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError {
    pub at: String,
    pub message: String,
}

impl SchemaError {
    fn new(at: impl Into<String>, message: impl Into<String>) -> Self {
        SchemaError {
            at: at.into(),
            message: message.into(),
        }
    }
}

impl core::fmt::Display for SchemaError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "bundle schema error at {}: {}", self.at, self.message)
    }
}

impl From<ScenarioError> for SchemaError {
    fn from(e: ScenarioError) -> Self {
        SchemaError {
            at: e.at,
            message: e.message,
        }
    }
}

/// 构造对象值（键定序；装配侧便利入口）。
pub fn json_object(entries: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

/// 序列化为 JSON 字符串（键序确定）。
pub fn bundle_to_json(bundle: &CaptureBundle) -> String {
    let v = bundle_to_value(bundle);
    v.to_json_string()
}

fn bundle_to_value(b: &CaptureBundle) -> JsonValue {
    JsonValue::Object(BTreeMap::from([
        (
            "schema_version".into(),
            JsonValue::Int(b.schema_version as i128),
        ),
        ("scenario".into(), JsonValue::Str(b.scenario.clone())),
        ("side".into(), JsonValue::Str(b.side.clone())),
        ("meta".into(), b.meta.clone()),
        (
            "frames".into(),
            JsonValue::Array(
                b.frames
                    .iter()
                    .map(|f| {
                        JsonValue::Object(BTreeMap::from([
                            ("index".into(), JsonValue::Int(f.index as i128)),
                            ("t_us".into(), JsonValue::Int(f.t_us as i128)),
                            ("width".into(), JsonValue::Int(f.width as i128)),
                            ("height".into(), JsonValue::Int(f.height as i128)),
                            ("sha256".into(), JsonValue::Str(f.sha256.clone())),
                        ]))
                    })
                    .collect(),
            ),
        ),
        (
            "pcm".into(),
            JsonValue::Array(
                b.pcm
                    .iter()
                    .map(|p| {
                        JsonValue::Object(BTreeMap::from([
                            ("index".into(), JsonValue::Int(p.index as i128)),
                            ("t_us".into(), JsonValue::Int(p.t_us as i128)),
                            (
                                "samples_per_channel".into(),
                                JsonValue::Int(p.samples_per_channel as i128),
                            ),
                            ("format".into(), JsonValue::Str(p.format.clone())),
                            ("sha256".into(), JsonValue::Str(p.sha256.clone())),
                        ]))
                    })
                    .collect(),
            ),
        ),
        (
            "events".into(),
            JsonValue::Array(
                b.events
                    .iter()
                    .map(|e| {
                        JsonValue::Object(BTreeMap::from([
                            ("t_us".into(), JsonValue::Int(e.t_us as i128)),
                            ("payload".into(), payload_to_value(&e.payload)),
                        ]))
                    })
                    .collect(),
            ),
        ),
    ]))
}

fn payload_to_value(p: &EventPayload) -> JsonValue {
    match p {
        EventPayload::KeyDown { vk } => json_object(vec![
            ("kind", JsonValue::Str("key_down".into())),
            ("vk", JsonValue::Int(*vk as i128)),
        ]),
        EventPayload::KeyUp { vk } => json_object(vec![
            ("kind", JsonValue::Str("key_up".into())),
            ("vk", JsonValue::Int(*vk as i128)),
        ]),
        EventPayload::Mouse {
            button,
            x,
            y,
            phase,
        } => json_object(vec![
            ("kind", JsonValue::Str("mouse".into())),
            (
                "button",
                JsonValue::Str(
                    match button {
                        MouseButton::Left => "left",
                        MouseButton::Right => "right",
                        MouseButton::Middle => "middle",
                    }
                    .into(),
                ),
            ),
            ("x", JsonValue::Int(*x as i128)),
            ("y", JsonValue::Int(*y as i128)),
            (
                "phase",
                JsonValue::Str(
                    match phase {
                        KeyPhase::Down => "down",
                        KeyPhase::Up => "up",
                        KeyPhase::Tap => "tap",
                    }
                    .into(),
                ),
            ),
        ]),
        EventPayload::Checkpoint { id } => json_object(vec![
            ("kind", JsonValue::Str("checkpoint".into())),
            ("id", JsonValue::Str(id.clone())),
        ]),
    }
}

/// 从字符串解析事实流（严格：schema 版本/未知字段/哈希十六进制全部校验）。
pub fn parse_bundle_json(text: &str) -> Result<CaptureBundle, SchemaError> {
    let v = json_parse(text).map_err(|e| SchemaError::new("json", e.to_string()))?;
    parse_bundle_value(&v)
}

/// 从 JSON 值解析事实流。
pub fn parse_bundle_value(v: &JsonValue) -> Result<CaptureBundle, SchemaError> {
    let obj = v
        .object()
        .ok_or_else(|| SchemaError::new("bundle", "必须是 JSON 对象"))?;
    allow_keys(
        obj,
        "bundle",
        &[
            "schema_version",
            "scenario",
            "side",
            "meta",
            "frames",
            "pcm",
            "events",
        ],
    )?;

    let version = obj
        .get("schema_version")
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| SchemaError::new("schema_version", "必须是非负整数"))?;
    if version != SCHEMA_VERSION as u64 {
        return Err(SchemaError::new(
            "schema_version",
            format!("期望 {SCHEMA_VERSION}，得 {version}"),
        ));
    }
    let scenario = string_field(obj, "bundle", "scenario")?;
    let side = string_field(obj, "bundle", "side")?;
    let meta = obj.get("meta").cloned().unwrap_or(JsonValue::Null);

    let frames = parse_frames(
        obj.get("frames")
            .ok_or_else(|| SchemaError::new("frames", "缺少 frames 数组"))?,
    )?;
    let pcm = parse_pcm(
        obj.get("pcm")
            .ok_or_else(|| SchemaError::new("pcm", "缺少 pcm 数组"))?,
    )?;
    let events = parse_events(
        obj.get("events")
            .ok_or_else(|| SchemaError::new("events", "缺少 events 数组"))?,
    )?;

    Ok(CaptureBundle {
        schema_version: version as u32,
        scenario,
        side,
        meta,
        frames,
        pcm,
        events,
    })
}

fn parse_frames(v: &JsonValue) -> Result<Vec<FrameHash>, SchemaError> {
    let arr = v
        .array()
        .ok_or_else(|| SchemaError::new("frames", "必须是数组"))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, fv) in arr.iter().enumerate() {
        let at = format!("frames[{i}]");
        let o = as_object(fv, &at)?;
        allow_keys(o, &at, &["index", "t_us", "width", "height", "sha256"])?;
        out.push(FrameHash {
            index: u32_field(o.get("index"), &format!("{at}.index"))?,
            t_us: u64_field(o.get("t_us"), &format!("{at}.t_us"))?,
            width: u32_field(o.get("width"), &format!("{at}.width"))?,
            height: u32_field(o.get("height"), &format!("{at}.height"))?,
            sha256: sha256_field(o.get("sha256"), &format!("{at}.sha256"))?,
        });
    }
    Ok(out)
}

fn parse_pcm(v: &JsonValue) -> Result<Vec<PcmSegmentHash>, SchemaError> {
    let arr = v
        .array()
        .ok_or_else(|| SchemaError::new("pcm", "必须是数组"))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, pv) in arr.iter().enumerate() {
        let at = format!("pcm[{i}]");
        let o = as_object(pv, &at)?;
        allow_keys(
            o,
            &at,
            &["index", "t_us", "samples_per_channel", "format", "sha256"],
        )?;
        out.push(PcmSegmentHash {
            index: u32_field(o.get("index"), &format!("{at}.index"))?,
            t_us: u64_field(o.get("t_us"), &format!("{at}.t_us"))?,
            samples_per_channel: u32_field(
                o.get("samples_per_channel"),
                &format!("{at}.samples_per_channel"),
            )?,
            format: string_field(o, &at, "format")?,
            sha256: sha256_field(o.get("sha256"), &format!("{at}.sha256"))?,
        });
    }
    Ok(out)
}

fn parse_events(v: &JsonValue) -> Result<Vec<EventRecord>, SchemaError> {
    let arr = v
        .array()
        .ok_or_else(|| SchemaError::new("events", "必须是数组"))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, ev) in arr.iter().enumerate() {
        let at = format!("events[{i}]");
        let o = as_object(ev, &at)?;
        allow_keys(o, &at, &["t_us", "payload"])?;
        let t_us = u64_field(o.get("t_us"), &format!("{at}.t_us"))?;
        let payload = parse_payload(
            o.get("payload")
                .ok_or_else(|| SchemaError::new(format!("{at}.payload"), "缺少 payload"))?,
            &format!("{at}.payload"),
        )?;
        out.push(EventRecord { t_us, payload });
    }
    Ok(out)
}

fn parse_payload(v: &JsonValue, at: &str) -> Result<EventPayload, SchemaError> {
    let o = as_object(v, at)?;
    let kind = string_field(o, at, "kind")?;
    match kind.as_str() {
        "key_down" | "key_up" => {
            allow_keys(o, at, &["kind", "vk"])?;
            let vk = u16_field(o.get("vk"), &format!("{at}.vk"))?;
            if kind == "key_down" {
                Ok(EventPayload::KeyDown { vk })
            } else {
                Ok(EventPayload::KeyUp { vk })
            }
        }
        "mouse" => {
            allow_keys(o, at, &["kind", "button", "x", "y", "phase"])?;
            let button = match string_field(o, at, "button")?.as_str() {
                "left" => MouseButton::Left,
                "right" => MouseButton::Right,
                "middle" => MouseButton::Middle,
                s => {
                    return Err(SchemaError::new(
                        format!("{at}.button"),
                        format!("未知按键 {s:?}"),
                    ))
                }
            };
            let x = i32_field(o.get("x"), &format!("{at}.x"))?;
            let y = i32_field(o.get("y"), &format!("{at}.y"))?;
            let phase = match string_field(o, at, "phase")?.as_str() {
                "down" => KeyPhase::Down,
                "up" => KeyPhase::Up,
                "tap" => KeyPhase::Tap,
                s => {
                    return Err(SchemaError::new(
                        format!("{at}.phase"),
                        format!("未知相位 {s:?}"),
                    ))
                }
            };
            Ok(EventPayload::Mouse {
                button,
                x,
                y,
                phase,
            })
        }
        "checkpoint" => {
            allow_keys(o, at, &["kind", "id"])?;
            Ok(EventPayload::Checkpoint {
                id: string_field(o, at, "id")?,
            })
        }
        s => Err(SchemaError::new(
            format!("{at}.kind"),
            format!("未知事件种类 {s:?}"),
        )),
    }
}

// ── 字段取数助手 ──

fn as_object<'a>(
    v: &'a JsonValue,
    at: &str,
) -> Result<&'a BTreeMap<String, JsonValue>, SchemaError> {
    v.object()
        .ok_or_else(|| SchemaError::new(at, "必须是 JSON 对象"))
}

fn allow_keys(
    obj: &BTreeMap<String, JsonValue>,
    at: &str,
    allowed: &[&str],
) -> Result<(), SchemaError> {
    for k in obj.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(SchemaError::new(at, format!("未知字段 {k:?}")));
        }
    }
    Ok(())
}

fn string_field(
    obj: &BTreeMap<String, JsonValue>,
    at: &str,
    key: &str,
) -> Result<String, SchemaError> {
    match obj.get(key) {
        Some(JsonValue::Str(s)) => Ok(s.clone()),
        _ => Err(SchemaError::new(format!("{at}.{key}"), "必须是字符串")),
    }
}

fn u64_field(v: Option<&JsonValue>, at: &str) -> Result<u64, SchemaError> {
    v.and_then(JsonValue::as_u64)
        .ok_or_else(|| SchemaError::new(at, "必须是非负整数"))
}

fn u32_field(v: Option<&JsonValue>, at: &str) -> Result<u32, SchemaError> {
    u64_field(v, at).and_then(|x| u32::try_from(x).map_err(|_| SchemaError::new(at, "超出 u32 域")))
}

fn u16_field(v: Option<&JsonValue>, at: &str) -> Result<u16, SchemaError> {
    u64_field(v, at).and_then(|x| u16::try_from(x).map_err(|_| SchemaError::new(at, "超出 u16 域")))
}

fn i32_field(v: Option<&JsonValue>, at: &str) -> Result<i32, SchemaError> {
    v.and_then(JsonValue::as_i64)
        .ok_or_else(|| SchemaError::new(at, "必须是整数"))
        .and_then(|x| i32::try_from(x).map_err(|_| SchemaError::new(at, "超出 i32 域")))
}

fn sha256_field(v: Option<&JsonValue>, at: &str) -> Result<String, SchemaError> {
    let s = match v {
        Some(JsonValue::Str(s)) => s,
        _ => return Err(SchemaError::new(at, "必须是字符串")),
    };
    if s.len() != 64
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(SchemaError::new(at, "必须是 64 位小写十六进制（SHA-256）"));
    }
    Ok(s.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bundle() -> CaptureBundle {
        CaptureBundle {
            schema_version: SCHEMA_VERSION,
            scenario: "s".into(),
            side: "original".into(),
            meta: json_object(vec![("inject", JsonValue::Str("sendinput".into()))]),
            frames: vec![FrameHash {
                index: 0,
                t_us: 10,
                width: 8,
                height: 8,
                sha256: "a".repeat(64),
            }],
            pcm: vec![PcmSegmentHash {
                index: 0,
                t_us: 0,
                samples_per_channel: 100,
                format: "f32le_48000_2".into(),
                sha256: "b".repeat(64),
            }],
            events: vec![
                EventRecord {
                    t_us: 5,
                    payload: EventPayload::KeyDown { vk: 13 },
                },
                EventRecord {
                    t_us: 7,
                    payload: EventPayload::Mouse {
                        button: MouseButton::Left,
                        x: 1,
                        y: 2,
                        phase: KeyPhase::Tap,
                    },
                },
                EventRecord {
                    t_us: 9,
                    payload: EventPayload::Checkpoint { id: "c".into() },
                },
            ],
        }
    }

    #[test]
    fn bundle_roundtrip() {
        let b = sample_bundle();
        let text = bundle_to_json(&b);
        let back = parse_bundle_json(&text).unwrap();
        assert_eq!(b, back);
    }

    #[test]
    fn rejects_wrong_version() {
        let mut b = sample_bundle();
        b.schema_version = 99;
        let err = parse_bundle_json(&bundle_to_json(&b)).unwrap_err();
        assert!(err.message.contains("期望 1"), "{}", err);
    }

    #[test]
    fn rejects_bad_sha_len() {
        let mut b = sample_bundle();
        b.frames[0].sha256 = "zz".into();
        let err = parse_bundle_json(&bundle_to_json(&b)).unwrap_err();
        assert!(err.message.contains("十六进制"), "{}", err);
    }

    #[test]
    fn rejects_unknown_event_kind() {
        let b = sample_bundle();
        let mut text = bundle_to_json(&b);
        text = text.replace("\"key_down\"", "\"key_sideways\"");
        assert!(parse_bundle_json(&text).is_err());
    }
}
