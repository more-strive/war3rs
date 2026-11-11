//! E-0107 输入脚本层：场景 JSON 解析与确定性时间线类型（ADR-0001 §决策 1）。
//!
//! 确定性纪律（ADR-0001）：禁随机源、禁时钟读取——时间只存在于声明值 `t_ms`
//! （场景相对主轴的绝对毫秒）与 `hold_ms`（tap 按住时长）中。解析是纯函数，
//! 非法输入显式报错，不回退默认行为。
//!
//! 场景 JSON 形状：
//!
//! ```json
//! {
//!   "id": "menu-options-return",
//!   "description": "……",
//!   "steps": [
//!     { "t_ms": 2000,
//!       "input": { "key": { "vk": 9, "phase": "tap", "hold_ms": 60 } },
//!       "expect_checkpoint": null,
//!       "note": "证据推论标注，不参与 diff" }
//!   ]
//! }
//! ```
//!
//! - `vk`：公开 Win32 `VK_*` 值（十进制 JSON 数字，域 1..=0xFF）。
//! - `input` 键：`{"key": {…}}` 或 `{"mouse": {…}}`，二选一。
//! - `phase`：`"down"` / `"up"` / `"tap"`；`hold_ms` 仅 `tap` 有效（缺省
//!   [`DEFAULT_TAP_HOLD_MS`]），`down`/`up` 出现 `hold_ms` 即报错。
//! - `t_ms` 全程严格递增（同一毫秒多事件的顺序不定，禁）。
//! - 未知字段一律报错（语料笔误保护），不静默忽略。
//! - `mouse.x/y` 为屏幕坐标（原版侧回放口径），允许负值（多显示器虚拟屏）。

use std::collections::BTreeMap;

/// `tap` 缺省按住时长（毫秒）。公开常量：语料可显式覆盖，缺省值单点定义。
pub const DEFAULT_TAP_HOLD_MS: u64 = 50;

/// 按键相位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyPhase {
    Down,
    Up,
    Tap,
}

/// 鼠标按键（公开 Win32 三键；X 按键不进首版）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// 键盘输入声明。`hold_ms` 仅 [`KeyPhase::Tap`] 有意义，其余相位恒 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInput {
    pub vk: u16,
    pub phase: KeyPhase,
    pub hold_ms: u64,
}

/// 鼠标输入声明（屏幕坐标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseInput {
    pub button: MouseButton,
    pub x: i32,
    pub y: i32,
    pub phase: KeyPhase,
    pub hold_ms: u64,
}

/// 单步输入动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputAction {
    Key(KeyInput),
    Mouse(MouseInput),
}

/// 时间线一步：`{t_ms, input, expect_checkpoint?, note?}`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub t_ms: u64,
    pub input: InputAction,
    /// 检查点 id（期望事实，首版语料不写：无运行时证据不立断言）。
    pub expect_checkpoint: Option<String>,
    /// 证据推论标注（人读，不参与 diff、不做行为断言）。
    pub note: Option<String>,
}

/// 场景：确定性输入时间线。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub id: String,
    pub description: String,
    pub steps: Vec<Step>,
}

/// 解析错误（定位 + 原因，显式返回）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioError {
    pub at: String,
    pub message: String,
}

impl ScenarioError {
    fn new(at: impl Into<String>, message: impl Into<String>) -> Self {
        ScenarioError {
            at: at.into(),
            message: message.into(),
        }
    }
}

impl core::fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "scenario error at {}: {}", self.at, self.message)
    }
}

/// 从字符串解析场景（JSON 语法错误也归一为 [`ScenarioError`]）。
pub fn parse_scenario_str(text: &str) -> Result<Scenario, ScenarioError> {
    let value = super::json::parse(text).map_err(|e| ScenarioError::new("json", e.to_string()))?;
    parse_scenario_value(&value)
}

/// 从 JSON 值解析场景。
pub fn parse_scenario_value(v: &super::json::JsonValue) -> Result<Scenario, ScenarioError> {
    let obj = as_object(v, "scenario")?;
    allow_keys(obj, "scenario", &["id", "description", "steps"])?;

    let id = string_field(obj, "scenario", "id")?;
    let description = match obj.get("description") {
        Some(super::json::JsonValue::Str(s)) => s.clone(),
        Some(_) => return Err(ScenarioError::new("scenario.description", "必须是字符串")),
        None => String::new(),
    };

    let mut steps = Vec::new();
    let arr = obj
        .get("steps")
        .and_then(|s| s.array())
        .ok_or_else(|| ScenarioError::new("scenario.steps", "缺少 steps 数组"))?;
    let mut prev_t: Option<u64> = None;
    for (i, sv) in arr.iter().enumerate() {
        let step = parse_step(sv, i)?;
        if let Some(p) = prev_t {
            if step.t_ms <= p {
                return Err(ScenarioError::new(
                    format!("steps[{i}].t_ms"),
                    format!("t_ms 必须严格递增（前一值 {p}，本值 {}）", step.t_ms),
                ));
            }
        }
        prev_t = Some(step.t_ms);
        steps.push(step);
    }

    Ok(Scenario {
        id,
        description,
        steps,
    })
}

fn parse_step(v: &super::json::JsonValue, i: usize) -> Result<Step, ScenarioError> {
    let at = format!("steps[{i}]");
    let obj = as_object(v, &at)?;
    allow_keys(obj, &at, &["t_ms", "input", "expect_checkpoint", "note"])?;

    let t_ms = obj
        .get("t_ms")
        .ok_or_else(|| ScenarioError::new(format!("{at}.t_ms"), "缺少 t_ms"))?;
    let t_ms = t_ms
        .as_u64()
        .ok_or_else(|| ScenarioError::new(format!("{at}.t_ms"), "必须是非负整数"))?;

    let input_v = obj
        .get("input")
        .ok_or_else(|| ScenarioError::new(format!("{at}.input"), "缺少 input"))?;
    let input = parse_input(input_v, &at)?;

    let expect_checkpoint = match obj.get("expect_checkpoint") {
        None | Some(super::json::JsonValue::Null) => None,
        Some(super::json::JsonValue::Str(s)) => Some(s.clone()),
        Some(_) => {
            return Err(ScenarioError::new(
                format!("{at}.expect_checkpoint"),
                "必须是字符串或 null",
            ))
        }
    };
    let note = match obj.get("note") {
        None | Some(super::json::JsonValue::Null) => None,
        Some(super::json::JsonValue::Str(s)) => Some(s.clone()),
        Some(_) => {
            return Err(ScenarioError::new(
                format!("{at}.note"),
                "必须是字符串或 null",
            ))
        }
    };

    Ok(Step {
        t_ms,
        input,
        expect_checkpoint,
        note,
    })
}

fn parse_input(v: &super::json::JsonValue, at: &str) -> Result<InputAction, ScenarioError> {
    let obj = as_object(v, &format!("{at}.input"))?;
    allow_keys(obj, &format!("{at}.input"), &["key", "mouse"])?;
    let has_key = obj.contains_key("key");
    let has_mouse = obj.contains_key("mouse");
    if has_key == has_mouse {
        return Err(ScenarioError::new(
            format!("{at}.input"),
            "key 与 mouse 必须二选一",
        ));
    }
    if has_key {
        Ok(InputAction::Key(parse_key(
            &obj["key"],
            &format!("{at}.input.key"),
        )?))
    } else {
        Ok(InputAction::Mouse(parse_mouse(
            &obj["mouse"],
            &format!("{at}.input.mouse"),
        )?))
    }
}

fn parse_key(v: &super::json::JsonValue, at: &str) -> Result<KeyInput, ScenarioError> {
    let obj = as_object(v, at)?;
    allow_keys(obj, at, &["vk", "phase", "hold_ms"])?;
    let vk = obj
        .get("vk")
        .ok_or_else(|| ScenarioError::new(format!("{at}.vk"), "缺少 vk"))?;
    let vk = vk
        .as_u64()
        .ok_or_else(|| ScenarioError::new(format!("{at}.vk"), "必须是非负整数"))?;
    if vk == 0 || vk > 0xFF {
        return Err(ScenarioError::new(
            format!("{at}.vk"),
            format!("超出公开 VK 值域 1..=0xFF（得 {vk:#x}）"),
        ));
    }
    let phase = parse_phase(obj.get("phase"), at)?;
    let hold_ms = parse_hold_ms(obj.get("hold_ms"), at, phase)?;
    Ok(KeyInput {
        vk: vk as u16,
        phase,
        hold_ms,
    })
}

fn parse_mouse(v: &super::json::JsonValue, at: &str) -> Result<MouseInput, ScenarioError> {
    let obj = as_object(v, at)?;
    allow_keys(obj, at, &["button", "x", "y", "phase", "hold_ms"])?;
    let button = obj
        .get("button")
        .ok_or_else(|| ScenarioError::new(format!("{at}.button"), "缺少 button"))?;
    let button = match button.as_str() {
        Some("left") => MouseButton::Left,
        Some("right") => MouseButton::Right,
        Some("middle") => MouseButton::Middle,
        _ => {
            return Err(ScenarioError::new(
                format!("{at}.button"),
                "必须是 left/right/middle",
            ))
        }
    };
    let x = int_i32_field(obj.get("x"), format!("{at}.x"))?;
    let y = int_i32_field(obj.get("y"), format!("{at}.y"))?;
    let phase = parse_phase(obj.get("phase"), at)?;
    let hold_ms = parse_hold_ms(obj.get("hold_ms"), at, phase)?;
    Ok(MouseInput {
        button,
        x,
        y,
        phase,
        hold_ms,
    })
}

fn parse_phase(v: Option<&super::json::JsonValue>, at: &str) -> Result<KeyPhase, ScenarioError> {
    match v.and_then(super::json::JsonValue::as_str) {
        Some("down") => Ok(KeyPhase::Down),
        Some("up") => Ok(KeyPhase::Up),
        Some("tap") => Ok(KeyPhase::Tap),
        _ => Err(ScenarioError::new(
            format!("{at}.phase"),
            "必须是 down/up/tap",
        )),
    }
}

/// `tap` 可省 hold_ms（取缺省）或显式给出；`down`/`up` 不得携带。
fn parse_hold_ms(
    v: Option<&super::json::JsonValue>,
    at: &str,
    phase: KeyPhase,
) -> Result<u64, ScenarioError> {
    match (phase, v) {
        (KeyPhase::Tap, None) => Ok(DEFAULT_TAP_HOLD_MS),
        // n.as_u64() 失败即非整数/负数，同口径报错。
        (KeyPhase::Tap, Some(n)) => n
            .as_u64()
            .ok_or_else(|| ScenarioError::new(format!("{at}.hold_ms"), "必须是非负整数")),
        (_, Some(_)) => Err(ScenarioError::new(
            format!("{at}.hold_ms"),
            "仅 tap 相位可携带 hold_ms",
        )),
        (_, None) => Ok(0),
    }
}

// ── 值取数助手 ──

fn as_object<'a>(
    v: &'a super::json::JsonValue,
    at: &str,
) -> Result<&'a BTreeMap<String, super::json::JsonValue>, ScenarioError> {
    v.object()
        .ok_or_else(|| ScenarioError::new(at, "必须是 JSON 对象"))
}

fn allow_keys(
    obj: &BTreeMap<String, super::json::JsonValue>,
    at: &str,
    allowed: &[&str],
) -> Result<(), ScenarioError> {
    for k in obj.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(ScenarioError::new(
                at,
                format!("未知字段 {k:?}（允许：{allowed:?}）"),
            ));
        }
    }
    Ok(())
}

fn string_field(
    obj: &BTreeMap<String, super::json::JsonValue>,
    at: &str,
    key: &str,
) -> Result<String, ScenarioError> {
    match obj.get(key) {
        Some(super::json::JsonValue::Str(s)) => Ok(s.clone()),
        _ => Err(ScenarioError::new(format!("{at}.{key}"), "必须是字符串")),
    }
}

fn int_i32_field(v: Option<&super::json::JsonValue>, at: String) -> Result<i32, ScenarioError> {
    let x = v
        .and_then(super::json::JsonValue::as_i64)
        .ok_or_else(|| ScenarioError::new(at.clone(), "必须是整数（i32 域）"))?;
    if x < i32::MIN as i64 || x > i32::MAX as i64 {
        return Err(ScenarioError::new(at, "超出 i32 值域"));
    }
    Ok(x as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_key_tap() {
        let sc = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":1,"input":{"key":{"vk":9,"phase":"tap"}}}]}"#,
        )
        .unwrap();
        assert_eq!(sc.id, "t");
        assert_eq!(sc.steps.len(), 1);
        assert_eq!(
            sc.steps[0].input,
            InputAction::Key(KeyInput {
                vk: 9,
                phase: KeyPhase::Tap,
                hold_ms: DEFAULT_TAP_HOLD_MS
            })
        );
    }

    #[test]
    fn rejects_unknown_field() {
        let err = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":1,"input":{"key":{"vk":9,"phase":"tap"}},"extra":1}]}"#,
        )
        .unwrap_err();
        assert!(err.message.contains("未知字段"), "{err}");
    }

    #[test]
    fn rejects_nonincreasing_tms() {
        let err = parse_scenario_str(
            r#"{"id":"t","steps":[
                {"t_ms":10,"input":{"key":{"vk":9,"phase":"tap"}}},
                {"t_ms":10,"input":{"key":{"vk":13,"phase":"tap"}}}]}"#,
        )
        .unwrap_err();
        assert!(err.message.contains("严格递增"), "{err}");
    }

    #[test]
    fn rejects_hold_ms_on_down() {
        let err = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":1,"input":{"key":{"vk":9,"phase":"down","hold_ms":5}}}]}"#,
        )
        .unwrap_err();
        assert!(err.message.contains("仅 tap"), "{err}");
    }

    #[test]
    fn rejects_vk_out_of_range() {
        let err = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":1,"input":{"key":{"vk":256,"phase":"tap"}}}]}"#,
        )
        .unwrap_err();
        assert!(err.message.contains("VK 值域"), "{err}");
    }

    #[test]
    fn mouse_step_parses() {
        let sc = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":5,"input":{"mouse":{"button":"left","x":100,"y":-3,"phase":"tap","hold_ms":10}}}]}"#,
        )
        .unwrap();
        assert_eq!(
            sc.steps[0].input,
            InputAction::Mouse(MouseInput {
                button: MouseButton::Left,
                x: 100,
                y: -3,
                phase: KeyPhase::Tap,
                hold_ms: 10
            })
        );
    }

    #[test]
    fn checkpoint_and_note_roundtrip() {
        let sc = parse_scenario_str(
            r#"{"id":"t","description":"d","steps":[{"t_ms":1,"input":{"key":{"vk":27,"phase":"down"}},"expect_checkpoint":"a","note":"n"}]}"#,
        )
        .unwrap();
        assert_eq!(sc.steps[0].expect_checkpoint.as_deref(), Some("a"));
        assert_eq!(sc.steps[0].note.as_deref(), Some("n"));
    }
}
