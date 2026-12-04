use super::*;

#[test]
fn missing_inputs_cover_seam_gaps() {
    // 缺口清单锚词机械核对（证据 VA/域随文案演进即红，提示同步）。
    let joined = MISSING_INPUTS.join("\n");
    assert!(joined.contains("FUN_6f14cd40"), "时间戳源（未决②）");
    assert!(joined.contains("0x22b4"), "速度分子分母（事实I）");
    assert!(joined.contains("FUN_6f310900"), "开跑站触发源（新沿留）");
    assert!(joined.contains("Live"), "观测门纪律");
    assert!(joined.contains("未决①"), "世界模拟本体");
    assert!(
        joined.contains("FUN_6f30df40"),
        "观察者读数（分发体门 ae 定谳）"
    );
    assert!(joined.contains("6f30e090"), "Save 臂读数（刀10 五钩）");
    assert!(
        joined.contains("解禁"),
        "fire→站/Save 臂链已接（事实L 解禁注记在档）"
    );
    assert!(
        joined.contains("TimerDomainTap") || joined.contains("定时器域"),
        "定时器域形状面（事实J 建模后读数/注册缺口）"
    );
    assert!(joined.contains("JASS tick"), "JASS tick 落点（E-0211 M②）");
    assert!(!joined.is_empty());
}

#[test]
fn playability_never_true_while_pending_unsupported() {
    let audit = PlayabilityAudit {
        game_tick_consumers: world_events::consumers_for(crate::worldclock::key::GAME_TICK),
        missing_inputs: MISSING_INPUTS,
    };
    assert_eq!(
        audit.status_of("world-simulation-body"),
        Some(ConsumerStatus::Pending)
    );
    for name in ["combat-damage", "ai"] {
        assert_eq!(audit.status_of(name), Some(ConsumerStatus::Unsupported));
    }
    // E-0250 消费刀（2026-11-17）：unit-movement/pathing 升 Pending（证据
    // 面在档+执行模型在册；可玩性缺口仍在册）。
    for name in ["unit-movement", "pathing"] {
        assert_eq!(audit.status_of(name), Some(ConsumerStatus::Pending));
    }
    assert!(!audit.playable(), "缺口在册即不可玩");
}
