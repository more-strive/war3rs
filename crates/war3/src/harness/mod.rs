//! E-0107 动态验证 harness 首版（feature `harness`，默认关；ADR-0001 §工程落点）。
//!
//! 双端捕获 harness 的重建侧 + 共用层：同一确定性输入脚本分别驱动原版
//! （`war3-recorder` 外部回放）与重建程序，导出同构事实流，以程序化 diff
//! 为验收面（禁止视觉判断；帧/音频仅作哈希源）。
//!
//! 结构：
//! - [`json`]：内置严格 JSON 值类型 + 解析/序列化（不引第三方 JSON 库——
//!   serde_json 的 `PartialEq<Value> for usize` 等实现会随 feature 统一污染
//!   workspace 其他测试目标的名字解析推理，E-0103 实证；同 mpq/fdf 手写口径）；
//! - [`scenario`]：输入脚本层——场景 JSON 解析与确定性时间线类型（禁随机源）；
//! - [`schema`]：捕获事实流 schema（FrameHash/PcmSegmentHash/EventRecord，
//!   与 recorder 产出同构——diff 可执行前提）；
//! - [`driver`]：`ScenarioRunner` 驱动器 trait + 时间线展开（两端共用语义；
//!   真跑渲染端 runner 随 S0 后接）；
//! - [`diff`]：三维指标纯函数——帧逐位哈希（UI 面从严）/ PCM 滑窗对齐
//!   （宽度=接口参数，标定前不写音频验收断言）/ 事件精确序列 + 帧级 Δt
//!   （K1 五裁决口径）。
//!
//! 首场景语料：`evidence/harness/scenarios/menu-options-return.json`
//! （主菜单→选项页→返回；输入序列依据 E-0072 TAB 焦点遍历 + E-0094 激活
//! type 集 {6,10,0x10,0x14} + E-0101 槽7 激活=活动控件切换推导）。

pub mod calibration;
pub mod diff;
pub mod driver;
pub mod json;
pub mod scenario;
pub mod schema;

// 重建侧真机 runner（对拍消费方）只在 harness-render 门内（sha2 依赖）；
// harness 本体维持零依赖门（E-0107 首版纪律）。
#[cfg(feature = "harness-render")]
pub mod render_runner;
#[cfg(feature = "harness-render")]
pub use render_runner::{RenderRunner, RenderRunnerConfig};

pub use diff::{
    collapse_frame_runs, diff_events, diff_frames, diff_pcm, EventDiffConfig, EventDiffReport,
    FrameDiffConfig, FrameDiffReport, PcmDiffConfig, PcmDiffReport,
};
pub use driver::{expand_timeline, timeline_end_ms, HarnessError, ScenarioRunner, TimelineEvent};
pub use json::{parse as json_parse, JsonError, JsonValue};
pub use scenario::{
    parse_scenario_str, parse_scenario_value, InputAction, KeyInput, KeyPhase, MouseButton,
    MouseInput, Scenario, ScenarioError, Step, DEFAULT_TAP_HOLD_MS,
};
pub use schema::json_object;
pub use schema::{
    bundle_to_json, parse_bundle_json, parse_bundle_value, CaptureBundle, EventPayload,
    EventRecord, FrameHash, PcmSegmentHash, SchemaError, SCHEMA_VERSION,
};
