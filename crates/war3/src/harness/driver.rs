//! E-0107 重建侧 runner 骨架：场景驱动器 trait + 确定性时间线展开（ADR-0001 §决策 3）。
//!
//! 骨架边界：本刀交付驱动接口与时间线展开纯函数；真跑渲染端的 runner
//! 实现随 S0 渲染端后接（ADR-0001 §后果）。展开函数对 recorder（原版侧
//! 回放计划）与重建 runner 共用，保证两端同一时间线语义。

use super::scenario::{KeyPhase, Scenario};
use super::schema::{CaptureBundle, EventPayload};

/// 场景驱动器：按确定性输入时间线驱动一端（原版 recorder 或重建 runner），
/// 产出同构事实流。实现不读随机源；时间推进方式由实现自定（墙钟/虚拟钟），
/// 但同一实现内必须单调。
pub trait ScenarioRunner {
    /// 执行场景，返回捕获事实流。
    fn run(&mut self, scenario: &Scenario) -> Result<CaptureBundle, HarnessError>;

    /// 捕获方标识（写入 `CaptureBundle::side`）。
    fn side(&self) -> &'static str;
}

/// harness 统一错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HarnessError {
    Scenario(super::scenario::ScenarioError),
    Schema(super::schema::SchemaError),
    Runner(String),
}

impl core::fmt::Display for HarnessError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            HarnessError::Scenario(e) => write!(f, "scenario: {e}"),
            HarnessError::Schema(e) => write!(f, "schema: {e}"),
            HarnessError::Runner(m) => write!(f, "runner: {m}"),
        }
    }
}

impl From<super::scenario::ScenarioError> for HarnessError {
    fn from(e: super::scenario::ScenarioError) -> Self {
        HarnessError::Scenario(e)
    }
}

impl From<super::schema::SchemaError> for HarnessError {
    fn from(e: super::schema::SchemaError) -> Self {
        HarnessError::Schema(e)
    }
}

/// 展开后的时间线事件（送端视角）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineEvent {
    /// 事件时刻（场景毫秒主轴）。
    pub t_ms: u64,
    pub payload: EventPayload,
}

/// 把场景展开为有序时间线事件（两端共用语义）。
///
/// 规则（全序确定性）：
/// - `tap` → `down@(t)` + `up@(t + hold_ms)` 两事件；
/// - `down`/`up` → 单事件；
/// - 同一时刻多事件时，保持「步序 × 展开序」（稳定排序，不重排同刻元素）。
///
/// `EventPayload` 的毫秒域值取 `u16/i32` 声明值；鼠标 tap 事件载荷相位记
/// `Tap`（区分 tap/down 声明，diff 按载荷全等）。
pub fn expand_timeline(scenario: &Scenario) -> Vec<TimelineEvent> {
    let mut out = Vec::new();
    for step in &scenario.steps {
        match step.input {
            super::scenario::InputAction::Key(k) => match k.phase {
                KeyPhase::Down => out.push(TimelineEvent {
                    t_ms: step.t_ms,
                    payload: EventPayload::KeyDown { vk: k.vk },
                }),
                KeyPhase::Up => out.push(TimelineEvent {
                    t_ms: step.t_ms,
                    payload: EventPayload::KeyUp { vk: k.vk },
                }),
                KeyPhase::Tap => {
                    out.push(TimelineEvent {
                        t_ms: step.t_ms,
                        payload: EventPayload::KeyDown { vk: k.vk },
                    });
                    out.push(TimelineEvent {
                        t_ms: step.t_ms + k.hold_ms,
                        payload: EventPayload::KeyUp { vk: k.vk },
                    });
                }
            },
            super::scenario::InputAction::Mouse(m) => {
                let payload_for = |phase| EventPayload::Mouse {
                    button: m.button,
                    x: m.x,
                    y: m.y,
                    phase,
                };
                match m.phase {
                    KeyPhase::Down => out.push(TimelineEvent {
                        t_ms: step.t_ms,
                        payload: payload_for(KeyPhase::Down),
                    }),
                    KeyPhase::Up => out.push(TimelineEvent {
                        t_ms: step.t_ms,
                        payload: payload_for(KeyPhase::Up),
                    }),
                    KeyPhase::Tap => {
                        out.push(TimelineEvent {
                            t_ms: step.t_ms,
                            payload: payload_for(KeyPhase::Down),
                        });
                        out.push(TimelineEvent {
                            t_ms: step.t_ms + m.hold_ms,
                            payload: payload_for(KeyPhase::Up),
                        });
                    }
                }
            }
        }
    }
    // 场景层已保证步序 t_ms 严格递增；tap 的 up 可能与后续步同刻——
    // 稳定排序按展开生成序保持（先生成的排前）。
    out.sort_by_key(|e| e.t_ms);
    out
}

/// 场景时间线终点（末事件时刻，毫秒）——捕获窗口长度的规划输入。
pub fn timeline_end_ms(scenario: &Scenario) -> u64 {
    expand_timeline(scenario)
        .last()
        .map(|e| e.t_ms)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::scenario::{parse_scenario_str, InputAction, MouseButton};

    #[test]
    fn tap_expands_to_down_up() {
        let sc = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":100,"input":{"key":{"vk":9,"phase":"tap","hold_ms":40}}}]}"#,
        )
        .unwrap();
        let tl = expand_timeline(&sc);
        assert_eq!(tl.len(), 2);
        assert_eq!(tl[0].t_ms, 100);
        assert_eq!(tl[0].payload, EventPayload::KeyDown { vk: 9 });
        assert_eq!(tl[1].t_ms, 140);
        assert_eq!(tl[1].payload, EventPayload::KeyUp { vk: 9 });
        assert_eq!(timeline_end_ms(&sc), 140);
    }

    #[test]
    fn tap_up_lands_after_later_step_when_colliding() {
        // 步0 tap up 在 100+40=140；步1 在 140——同刻保持展开序（up 先于步1 down）。
        let sc = parse_scenario_str(
            r#"{"id":"t","steps":[
                {"t_ms":100,"input":{"key":{"vk":9,"phase":"tap","hold_ms":40}}},
                {"t_ms":140,"input":{"key":{"vk":13,"phase":"down"}}}]}"#,
        )
        .unwrap();
        let tl = expand_timeline(&sc);
        assert_eq!(tl.len(), 3);
        assert_eq!(
            tl[1],
            TimelineEvent {
                t_ms: 140,
                payload: EventPayload::KeyUp { vk: 9 }
            }
        );
        assert_eq!(
            tl[2],
            TimelineEvent {
                t_ms: 140,
                payload: EventPayload::KeyDown { vk: 13 }
            }
        );
    }

    #[test]
    fn empty_scenario_end_zero() {
        let sc = parse_scenario_str(r#"{"id":"t","steps":[]}"#).unwrap();
        assert!(expand_timeline(&sc).is_empty());
        assert_eq!(timeline_end_ms(&sc), 0);
    }

    #[test]
    fn mouse_tap_expands() {
        let sc = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":0,"input":{"mouse":{"button":"left","x":1,"y":2,"phase":"tap","hold_ms":30}}}]}"#,
        )
        .unwrap();
        let tl = expand_timeline(&sc);
        assert_eq!(tl.len(), 2);
        assert!(matches!(
            tl[0].payload,
            EventPayload::Mouse {
                button: MouseButton::Left,
                phase: KeyPhase::Down,
                ..
            }
        ));
        assert!(matches!(
            tl[1].payload,
            EventPayload::Mouse {
                phase: KeyPhase::Up,
                ..
            }
        ));
    }

    #[test]
    fn input_action_assert_helper() {
        // 防御性锚：InputAction/KeyPhase 在断言里可用（供外部测试沿用）。
        let sc = parse_scenario_str(
            r#"{"id":"t","steps":[{"t_ms":1,"input":{"key":{"vk":27,"phase":"up"}}}]}"#,
        )
        .unwrap();
        assert!(matches!(sc.steps[0].input, InputAction::Key(_)));
    }
}
