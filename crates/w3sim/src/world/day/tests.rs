//! 昼夜时钟回归：推进率/夜界/绕回/跳变/哈希敏感/夜视选择。

use super::{DayCycle, START_HOUR, TICK_SECONDS};
use crate::entity::def;
use crate::Kind;

/// 推进率：480s 日 → 每 tick 0.0025 小时（24 × 0.05 / 480）
#[test]
fn per_tick_rate_is_day_length_truth() {
    let c = DayCycle::default();
    assert!((c.per_tick() - 24.0 * TICK_SECONDS / 480.0).abs() < 1e-9);
    assert_eq!(
        DayCycle { day_secs: 0.0, ..c }.per_tick(),
        0.0,
        "日长非正 = 静止"
    );
}

/// 夜界：18:00 起夜、06:00 天亮（边界含头不含尾）
#[test]
fn night_boundaries_follow_dawn_dusk() {
    let c = DayCycle::default();
    assert!(!c.is_night(17.99), "黄昏前一瞬仍是昼");
    assert!(c.is_night(18.0), "dusk 含头");
    assert!(c.is_night(23.9));
    assert!(c.is_night(0.0), "午夜为夜");
    assert!(c.is_night(5.99), "黎明前一瞬仍是夜");
    assert!(!c.is_night(6.0), "dawn 天亮");
    assert!(!c.is_night(12.0));
}

/// 世界钟推进：默认 8:00 起，200s（4000 tick）恰到 18:00 入夜；
/// 480s（9600 tick）绕回 8:00（+24h 整周期）
#[test]
fn clock_advances_and_wraps() {
    let mut w = crate::World::empty(crate::Arena::from_cells(4, 4, vec![1; 16]));
    assert!(
        (w.time_of_day - START_HOUR).abs() < 1e-6,
        "开局 8:00（假设档）"
    );
    for _ in 0..4000 {
        w.step();
    }
    // f32 定率累加在长程上有微小漂移（实测 4000 tick 偏 ~9e-4 小时 ≈
    // 0.04 游戏秒）——容差按游戏秒级取 0.01 小时
    assert!(
        (w.time_of_day - 18.0).abs() < 0.01,
        "200s 后到黄昏（±f32 累加误差，实际 {}）",
        w.time_of_day
    );
    w.step(); // 漂移可能停在 17.999——再走一拍必过黄昏线
    assert!(w.is_night(), "跨过 18:00 入夜");
    for _ in 0..5600 {
        w.step();
    }
    assert!(
        (w.time_of_day - START_HOUR).abs() < 0.01,
        "480s 整周期绕回 8:00（实际 {}）",
        w.time_of_day
    );
    assert!(!w.is_night());
}

/// 脚本跳变：set_time_of_day 规范到 0..24，入夜判定立即生效、哈希敏感
#[test]
fn set_time_of_day_jumps_clock_and_hash() {
    let mut a = crate::World::empty(crate::Arena::from_cells(4, 4, vec![1; 16]));
    let mut b = crate::World::empty(crate::Arena::from_cells(4, 4, vec![1; 16]));
    assert_eq!(a.hash(), b.hash(), "同基线");
    a.set_time_of_day(30.0);
    assert!((a.time_of_day - 6.0).abs() < 1e-6, "30h 绕回 6:00");
    assert!(!a.is_night(), "6:00 = 天亮（dawn 含头为昼）");
    a.set_time_of_day(18.0);
    assert!(a.is_night());
    assert_ne!(a.hash(), b.hash(), "钟位是世界状态（跳变 = 模拟输入）");
    b.set_time_of_day(18.0);
    assert_eq!(a.hash(), b.hash(), "同钟位恢复一致");
}

/// 周期参数换装：日长减半 → 推进率翻倍（misc 覆盖的消费面）
#[test]
fn day_cycle_swap_changes_rate() {
    let mut w = crate::World::empty(crate::Arena::from_cells(4, 4, vec![1; 16]));
    w.set_day_cycle(DayCycle {
        day_secs: 240.0,
        ..DayCycle::default()
    });
    let before = w.time_of_day;
    w.step();
    assert!(
        (w.time_of_day - (before + 0.005)).abs() < 1e-9,
        "240s 日 → 0.005 h/tick"
    );
}

/// 夜视选择：sight(night) 取 night_vision、昼取 base.vision（hfoo 口径
/// 1400/800——夜战雾收窄的数据面）
#[test]
fn sight_picks_night_vision_at_night() {
    let d = crate::UnitDefinition {
        type_id: 0,
        base: crate::Def {
            vision: 1400.0,
            ..def(Kind::Melee)
        },
        night_vision: 800.0,
        ..sightless_definition()
    };
    assert_eq!(d.sight(false), 1400.0, "昼用 base.vision");
    assert_eq!(d.sight(true), 800.0, "夜用 night_vision");
}

/// 最小可用定义（sight 测试只需视野两键——其余取内建摆件值）
fn sightless_definition() -> crate::UnitDefinition {
    crate::UnitDefinition {
        type_id: 0,
        base: def(Kind::Melee),
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 0,
        night_vision: 0.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: crate::AttackType::Normal,
        armor_type: crate::ArmorType::Medium,
        hp_regen: 0.0,
        mana_regen: 0.0,
    }
}
