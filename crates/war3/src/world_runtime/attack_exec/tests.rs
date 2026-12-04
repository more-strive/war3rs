use super::*;

fn draws(v: u64) -> impl Iterator<Item = u64> {
    std::iter::repeat(v)
}

#[test]
fn dice_roll_direct_and_bounds() {
    // draw=0xFFFFFFFF（≈1.0）：每骰=(0xFFFFFFFF×sides)>>32=sides−1
    // （sides 2^32 边界内）——3d2 恒 3（=3×(2−1)）。
    let mut d = draws(0xFFFF_FFFF);
    assert_eq!(dice_roll(3, 2, &mut d), DiceRoll::Direct(3));
    // draw=0：恒 0。
    let mut z = draws(0);
    assert_eq!(dice_roll(3, 6, &mut z), DiceRoll::Direct(0));
    // 值域：V2 [0, dice*(sides-1)]。
    let mut half = draws(0x8000_0000);
    let r = dice_roll(2, 10, &mut half);
    assert!(matches!(r, DiceRoll::Direct(v) if (0..=2 * 9).contains(&v)));
    // >16：结构化臂。
    let mut d17 = draws(0);
    assert_eq!(
        dice_roll(17, 6, &mut d17),
        DiceRoll::NormalApproxUnclosed { dice: 17, sides: 6 }
    );
}

#[test]
fn damage_roll_formula_and_bogus() {
    // base×(roll+plus)：roll=5、plus=2、base=1 → 7。
    let mut d = std::iter::once(0x8000_0000_0000_0000u64 >> 32).chain(draws(0));
    // 供 1 骰：draw 高 32=0x80000000 → 1d6=(0x80000000×6)>>32=3。
    let mut one = draws(0x8000_0000_0000_0000u64 >> 32 | 0);
    let _ = &mut one;
    let mut dd = std::iter::repeat(0x8000_0000);
    let r = damage_roll(1, 6, 2.0, 1.0, &mut dd);
    assert!(
        matches!(r, RollOutcome::Rolled(v) if (v - 5.0).abs() < 1e-3),
        "{r:?}"
    );
    // dice≤0：BogusZero。
    let mut z = draws(0);
    assert_eq!(damage_roll(0, 6, 1.0, 1.0, &mut z), RollOutcome::BogusZero);
    let _ = &mut d;
}

#[test]
fn get_damage_amount_clamps_negative() {
    // roll=0+plus=−5 → 负值归零。
    let mut z = draws(0);
    let r = get_damage_amount(
        &WeaponRollParams {
            dice: 1,
            sides: 6,
            plus: -5.0,
        },
        1.0,
        &mut z,
    );
    assert_eq!(r, RollOutcome::Rolled(0.0));
    // flags 两态。
    assert_eq!(damage_flags(false), 0x100);
    assert_eq!(damage_flags(true), 0x180);
}

#[test]
fn evasion_best_rate_and_gate() {
    // 链空=不闪避。
    assert!(!evasion_check(&[]));
    // best-rate 更新：rate 0.3（gate false）>rate 0.1（gate true）——
    // bestAb=0.3 者 → EvadeAttack false=不闪避。
    let abs = [
        EvasionAbility {
            rate: 0.1,
            evade_attack: Some(true),
        },
        EvasionAbility {
            rate: 0.3,
            evade_attack: Some(false),
        },
    ];
    assert!(!evasion_check(&abs), "best-rate 能力 gate 败");
    // 顺序反转同判（best 与序无关）。
    let rev: Vec<_> = abs.iter().rev().copied().collect();
    assert!(!evasion_check(&rev));
    // 双门零率能力（V5 锚：`[0xf]<1`/队空→率 0.0 永不闪避）不参选。
    let gated = [
        EvasionAbility {
            rate: 0.0,
            evade_attack: Some(true),
        },
        EvasionAbility {
            rate: 0.2,
            evade_attack: Some(true),
        },
    ];
    assert!(evasion_check(&gated), "best=0.2 者 gate 过");
}

#[test]
fn missed_three_sources() {
    // ①闪避命中即 true。
    assert!(missed(true, false, false, 10.0, 10.0));
    // ②第二判定。
    assert!(missed(false, true, false, 10.0, 10.0));
    // ③随机门+高低地：门开且 h1<h2。
    assert!(missed(false, false, true, 5.0, 9.0));
    assert!(!missed(false, false, true, 9.0, 5.0), "高地攻低地不 miss");
    assert!(!missed(false, false, false, 5.0, 9.0), "随机门关");
    // 全败=false。
    assert!(!missed(false, false, false, 10.0, 10.0));
}

#[test]
fn seven_slot_contract_pinned() {
    // V1：三同体+四覆写（攻击≠移动）。
    assert_eq!(seven_slots::ORDER_ID_GETTER, 0x6f3f_68c0);
    assert_ne!(seven_slots::ATTACK_POINT_PUSH, 0x6f5e_2f00);
    assert_ne!(seven_slots::ATTACK_IMMEDIATE_PUSH, 0x6f5e_2f80);
    assert_ne!(seven_slots::ATTACK_POINT_SET, 0x6f5d_e360);
    assert_ne!(seven_slots::ATTACK_IMMEDIATE_SET, 0x6f5d_e320);
    assert_eq!(VT_CABILITY_ATTACK, 0x6f9a_ddbc);
}
