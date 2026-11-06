//! PRD 暴击族（3.6 减免/PRD）：档位常数/判定/连败/倍率结算——自
//! `tests.rs` 迁出（体量门禁刀；attack_speed 同族目录）。

use super::*;

/// PRD 判定纯函数：档位常数（最近 5% 向上取档）、C×k 递增、触发归零、
/// 连败封顶、0 概率永不触发、100% 恒触发
#[test]
fn prd_roll_thresholds_and_streak_reset() {
    use super::super::{prd_c, prd_roll};
    // 25% 档：C = 0.08475 → k=1 阈值 84750 / k=2 阈值 169500
    assert_eq!(prd_c(0.25), 0.08475);
    assert_eq!(prd_c(0.22), 0.08475, "非整档向上取（22% → 25% 档）");
    assert_eq!(prd_c(0.2), 0.05570, "20% 档");
    assert_eq!(prd_c(1.0), 1.0, "100% 档");
    assert_eq!(prd_c(0.0), 0.0);
    // k=1：阈值边界（die 语义 1..=1e6）
    assert_eq!(prd_roll(84_750, 0.25, 0), (true, 0), "恰在阈值触发");
    assert_eq!(prd_roll(84_751, 0.25, 0), (false, 1), "阈值外连败 +1");
    // k=2（streak=1）：阈值翻倍——上把没中这把更容易
    assert_eq!(prd_roll(169_500, 0.25, 1), (true, 0), "连败后 k=2 阈值翻倍");
    assert_eq!(
        prd_roll(200_000, 0.25, 1),
        (false, 2),
        "k=2 阈值 169500 外连败 +1"
    );
    // 连败封顶
    // 深连败封顶：min(1, C·k) 到 1 —— 保底必触发（PRD 设计），u16 钳 1000 纯防御
    assert_eq!(
        prd_roll(1_000_000, 0.25, 1000),
        (true, 0),
        "C×k 封顶 1 = 保底"
    );
    // 极端档
    assert_eq!(prd_roll(1_000_000, 1.0, 0), (true, 0), "100% 恒触发");
    assert_eq!(prd_roll(1, 0.0, 0), (false, 1), "0 概率永不触发");
}

/// 暴击伤害：100% 档 ×2——出手掷中在减免前乘（0 甲 Normal×Unarmored
/// 基线 100 → 暴击 200）；无暴击画像单位行为逐位不变（掷骰不消耗）
#[test]
fn crit_doubles_damage_before_mitigation() {
    let mut w = combat_world();
    let a = spawn_fighter(&mut w, 0, (100.0, 256.0), AttackProfile::default());
    let b = spawn_mover(&mut w, 5, (300.0, 256.0), 0.0);
    // 攻击者挂 100% ×2 暴击（结构体更新语法，同掷骰专测先例）
    let mut def = fighter_def(0.0);
    def.base.crit = Some(crate::CritProfile {
        chance: 1.0,
        multiplier: 2.0,
    });
    let critter = w.spawn_defined_script(0, 150.0, 256.0, def);
    let _ = a;

    w.apply(Order::Attack {
        unit: critter,
        target: b,
    })
    .unwrap();
    let mut amounts = Vec::new();
    for _ in 0..80 {
        for ev in w.step() {
            if let SimEvent::Damage { amount, .. } = ev {
                amounts.push(amount);
            }
        }
    }
    assert!(!amounts.is_empty(), "攻击落地");
    assert!(
        amounts.iter().all(|&x| x == 200),
        "100% 暴击全 200（实测 {amounts:?}）"
    );
    assert_eq!(w.entity(b).unwrap().hp, 1000 - 200 * amounts.len() as u32);
    // streak 归零语义在纯函数测；此处补：连续暴击后 streak 保持 0
    assert_eq!(w.entity(critter).unwrap().crit_streak, 0);
}

/// 概率暴击双跑确定性：25% 档 ×3，两跑事件序列逐条相同（掷骰流 +
/// streak 演化同命令流必同序列——streak 不入哈希的纪律依据）
#[test]
fn probabilistic_crit_double_run_deterministic() {
    let run = || {
        let mut w = combat_world();
        let mut def = fighter_def(0.0);
        def.base.crit = Some(crate::CritProfile {
            chance: 0.25,
            multiplier: 3.0,
        });
        let a = w.spawn_defined_script(0, 100.0, 256.0, def);
        let b = spawn_mover(&mut w, 5, (300.0, 256.0), 0.0);
        w.apply(Order::Attack { unit: a, target: b }).unwrap();
        let mut amounts = Vec::new();
        for _ in 0..600 {
            for ev in w.step() {
                if let SimEvent::Damage { amount, .. } = ev {
                    amounts.push(amount);
                }
            }
        }
        (amounts, w.hash())
    };
    let (a1, h1) = run();
    let (a2, h2) = run();
    assert!(!a1.is_empty());
    assert!(
        a1.iter().all(|&x| x == 100 || x == 300),
        "伤害集合只含非暴击 100 / 暴击 300"
    );
    assert!(a1.contains(&300), "25% 档 600 tick 内必出暴击（固定种子）");
    assert_eq!(a1, a2, "两跑事件序列逐条同");
    assert_eq!(h1, h2, "两跑终局哈希同");
}
