//! 回放计划：场景解析 + 时间线展开 + 捕获窗规划（纯函数，无 FFI）。

use war3::harness::{
    expand_timeline, parse_scenario_str, timeline_end_ms, Scenario, TimelineEvent,
};

/// 回放计划（确定性：全部字段来自场景声明与显式参数，无时钟/随机源）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub scenario: Scenario,
    /// 展开后的时间线事件（tap → down/up 对）。
    pub timeline: Vec<TimelineEvent>,
    /// 时间线终点毫秒。
    pub end_ms: u64,
    /// 捕获窗终点毫秒（end_ms + tail_ms）。
    pub capture_end_ms: u64,
}

/// 从场景 JSON 文本构建计划。
pub fn build_plan(scenario_text: &str, tail_ms: u64) -> Result<Plan, String> {
    let scenario = parse_scenario_str(scenario_text).map_err(|e| format!("场景解析失败：{e}"))?;
    let timeline = expand_timeline(&scenario);
    let end_ms = timeline_end_ms(&scenario);
    Ok(Plan {
        scenario,
        timeline,
        end_ms,
        capture_end_ms: end_ms + tail_ms,
    })
}

/// 人读计划文本（--plan-only 输出；测试断言用）。
pub fn plan_text(plan: &Plan) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "scenario: {} ({} steps, timeline {} events)\n",
        plan.scenario.id,
        plan.scenario.steps.len(),
        plan.timeline.len()
    ));
    out.push_str(&format!(
        "capture window: 0..{} ms (timeline end {} ms)\n",
        plan.capture_end_ms, plan.end_ms
    ));
    for (i, ev) in plan.timeline.iter().enumerate() {
        out.push_str(&format!(
            "  [{i:02}] t={}ms {}\n",
            ev.t_ms,
            payload_text(&ev.payload)
        ));
    }
    out
}

fn payload_text(p: &war3::harness::EventPayload) -> String {
    use war3::harness::EventPayload;
    match p {
        EventPayload::KeyDown { vk } => format!("key_down vk={vk:#04x}"),
        EventPayload::KeyUp { vk } => format!("key_up vk={vk:#04x}"),
        EventPayload::Mouse {
            button,
            x,
            y,
            phase,
        } => format!("mouse {:?} {} {} {:?}", button, x, y, phase),
        EventPayload::Checkpoint { id } => format!("checkpoint {id}"),
    }
}

/// 展开时间线的扁平形式（回放线程消费：时刻 + 载荷）。
pub fn plan_timeline(scenario: &Scenario) -> Vec<(u64, war3::harness::EventPayload)> {
    expand_timeline(scenario)
        .into_iter()
        .map(|ev| (ev.t_ms, ev.payload))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus_text() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evidence/harness/scenarios/menu-options-return.json"
        );
        std::fs::read_to_string(path).expect("首场景语料必须在库")
    }

    #[test]
    fn plan_from_corpus() {
        let plan = build_plan(&corpus_text(), 3000).unwrap();
        assert_eq!(plan.scenario.id, "menu-options-return");
        assert_eq!(plan.timeline.len(), 6, "3 tap → 6 事件");
        assert_eq!(plan.end_ms, 5060);
        assert_eq!(plan.capture_end_ms, 8060);
    }

    #[test]
    fn plan_text_lists_events_in_order() {
        let plan = build_plan(&corpus_text(), 1000).unwrap();
        let text = plan_text(&plan);
        assert!(text.contains("scenario: menu-options-return"));
        assert!(text.contains("key_down vk=0x09"));
        assert!(text.contains("key_up   vk=0x09") || text.contains("key_up"));
        assert!(text.contains("vk=0x1b"));
        // 事件按时间升序打印。
        let first = text.find("t=2000ms").expect("首事件行");
        let last = text.find("t=5060ms").expect("末事件行");
        assert!(first < last);
    }

    #[test]
    fn plan_rejects_bad_scenario() {
        let err = build_plan(
            r#"{"id":"x","steps":[{"t_ms":1,"input":{"key":{"vk":9}}}]}"#,
            10,
        )
        .unwrap_err();
        assert!(err.contains("场景解析失败"), "{err}");
    }
}
