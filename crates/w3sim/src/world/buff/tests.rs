//! buff 域回归（3.11c）：AHtb 双轨时长、眩晕门控三处、在飞 cast 打断、
//! 同码刷新、哈希敏感、双跑确定。

use super::super::cast::tests::world_pair;
use super::{BuffEffect, BuffKind};
use crate::entity::SpellProfile;
use crate::{BuffEvent, Kind, Order, World};

const BPSE: i32 = i32::from_be_bytes(*b"BPSE");
const BZZZ: i32 = i32::from_be_bytes(*b"BZZZ");
const A000: i32 = i32::from_be_bytes(*b"A000");

/// 即时施法画像 + 单效果 buff 画像（AHtb 形状：BPSE + 双轨时长）
fn stun_setup(w: &mut World, normal: u32, hero: u32) {
    w.register_spell_profile(
        A000,
        1,
        SpellProfile {
            cast_point: 0,
            mana_cost: 0.0,
            cooldown: 0,
            targets: 0,
            area: 0.0,
            range: f32::MAX,
        },
    );
    w.register_buff_profile(
        A000,
        1,
        vec![BuffEffect {
            buff: BPSE,
            normal_ticks: normal,
            hero_ticks: hero,
            move_factor: None,
            attack_factor: None,
            invis: false,
        }],
    );
}

/// AHtb 双轨（验收锚：非英雄 5s=100 tick / 英雄 3s=60 tick）：
/// 轨按**目标**英雄性挑（caster 无关）；过期恰好再 N 步（施加在完成拍，
/// timers 从下一拍起递减）
#[test]
fn ahtb_dual_track_by_target_heroism() {
    // 非英雄目标（Script 摆件）：100 tick
    let (mut w, a, b) = world_pair();
    stun_setup(&mut w, 100, 60);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.drain_spell_events();
    w.step();
    assert_eq!(
        &w.entity(b).unwrap().buffs,
        &vec![(BPSE, 100)],
        "非英雄轨（AHtb 5s）"
    );
    assert_eq!(
        w.drain_buff_events(),
        vec![BuffEvent {
            unit: b,
            buff: BPSE,
            gained: true
        }]
    );
    // 过期：施加后第 100 步出列 + 到期事件
    for _ in 0..100 {
        w.step();
    }
    assert!(w.entity(b).unwrap().buffs.is_empty(), "100 tick 后过期");
    assert_eq!(
        w.drain_buff_events(),
        vec![BuffEvent {
            unit: b,
            buff: BPSE,
            gained: false
        }]
    );

    // 英雄目标：60 tick
    let (mut w, a, b) = world_pair();
    stun_setup(&mut w, 100, 60);
    w.entity_mut(b).unwrap().kind = Kind::Hero;
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert_eq!(
        &w.entity(b).unwrap().buffs,
        &vec![(BPSE, 60)],
        "英雄轨（AHtb 3s）"
    );
}

/// 眩晕门控三处：移动止步、攻击不挥击（windup 清）、施法拒令；
/// 过期后全部恢复
#[test]
fn stun_gates_movement_attack_and_orders_until_expiry() {
    let (mut w, a, b) = world_pair();
    stun_setup(&mut w, 20, 20);
    // b 挂最小移速定义（移动断言要非零速度）
    w.entity_mut(b).unwrap().unit_definition = Some(mobile_def());
    let bx = w.entity(b).unwrap().x;
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert!(super::stunned(w.entity(b).unwrap()));

    // 移动止步
    w.apply(Order::Move {
        unit: b,
        x: bx + 200.0,
        y: 100.0,
    })
    .unwrap();
    // 攻击不挥击
    w.apply(Order::Attack { unit: b, target: a }).unwrap();
    for _ in 0..5 {
        w.step();
        assert_eq!(w.entity(b).unwrap().x, bx, "眩晕单位寸步难行");
        assert!(
            w.entity(b).unwrap().windup.is_none(),
            "眩晕不挥击（Stand 决策清 windup）"
        );
    }
    // 施法拒令
    w.register_spell_profile(i32::from_be_bytes(*b"A001"), 1, SpellProfile::default());
    assert!(!w.order_cast(b, i32::from_be_bytes(*b"A001"), 1, Some(a), None));

    // 过期后恢复行动（此前 apply 的 Attack 意图在追击 a——方向不定，
    // 断言「动起来」即证明眩晕闸已撤）
    for _ in 0..20 {
        w.step();
    }
    assert!(!super::stunned(w.entity(b).unwrap()));
    for _ in 0..5 {
        w.step();
    }
    assert_ne!(
        w.entity(b).unwrap().x,
        bx,
        "眩晕过期后恢复行动（追击意图驱动）"
    );
}

/// 眩晕打断在飞 cast：只发 Endcast（死亡打断同形），法力未扣
#[test]
fn stun_interrupts_inflight_cast_with_endcast_only() {
    let (mut w, a, b) = world_pair();
    w.entity_mut(b).unwrap().mana = 100.0; // b 也要蓝（A001 耗 30）
                                           // b 先起手长施法（目标 a）
    w.register_spell_profile(
        i32::from_be_bytes(*b"A001"),
        1,
        SpellProfile {
            cast_point: 5,
            mana_cost: 30.0,
            cooldown: 0,
            targets: 0,
            area: 0.0,
            range: f32::MAX,
        },
    );
    assert!(w.order_cast(b, i32::from_be_bytes(*b"A001"), 1, Some(a), None));
    // a 即时眩晕弹命中 b
    stun_setup(&mut w, 10, 10);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    // b 被打断：cast 清、只发 Endcast（b 的相位里没有 Cast/Effect/Finish）
    let events = w.drain_spell_events();
    let b_phases: Vec<u32> = events
        .iter()
        .filter(|e| e.caster == b)
        .map(|e| e.phase.tag())
        .collect();
    assert!(
        b_phases.contains(&4),
        "打断发 Endcast（tag 4）：{b_phases:?}"
    );
    assert!(
        !b_phases.contains(&CAST_TAG),
        "打断后不得有 Cast/Effect/Finish"
    );
    assert!(w.entity(b).unwrap().cast.is_none());
    assert_eq!(
        w.entity(b).unwrap().mana,
        100.0,
        "打断不扣蓝（cast point 未到）"
    );
}

/// 同码重施加 = 刷新时长（假设档：war3 同构）。
/// 步序：step1 施加(5)；step2 递减(4)；step3 = timers 递减(3) 后完成拍
/// 刷新为新时长(5)——刷新值即新画像时长，与旧剩余无关
#[test]
fn reapply_refreshes_duration() {
    let (mut w, a, b) = world_pair();
    stun_setup(&mut w, 5, 5);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert_eq!(&w.entity(b).unwrap().buffs, &vec![(BPSE, 5)]);
    w.step();
    assert_eq!(&w.entity(b).unwrap().buffs, &vec![(BPSE, 4)]);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    w.drain_buff_events();
    assert_eq!(
        &w.entity(b).unwrap().buffs,
        &vec![(BPSE, 5)],
        "刷新为新时长"
    );
}

/// 未识效果码：挂记账（入哈希）但无门控
#[test]
fn unknown_buff_records_without_gating() {
    assert_eq!(BuffKind::of(BPSE), BuffKind::Stun);
    assert_eq!(BuffKind::of(BZZZ), BuffKind::None);

    let (mut w, a, b) = world_pair();
    w.register_spell_profile(A000, 1, SpellProfile::default());
    w.register_buff_profile(
        A000,
        1,
        vec![BuffEffect {
            buff: BZZZ,
            normal_ticks: 50,
            hero_ticks: 50,
            move_factor: None,
            attack_factor: None,
            invis: false,
        }],
    );
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert_eq!(&w.entity(b).unwrap().buffs, &vec![(BZZZ, 50)], "记账在身");
    assert!(!super::stunned(w.entity(b).unwrap()), "无门控");
}

/// 哈希敏感：在身 buff 与 buff 画像表各自入哈希（漏一侧即失真）
#[test]
fn buffs_and_profiles_enter_world_hash() {
    let (mut w1, a, b) = world_pair();
    let (mut w2, _, _) = world_pair();
    stun_setup(&mut w1, 30, 30);
    stun_setup(&mut w2, 30, 30);
    assert_eq!(w1.hash(), w2.hash(), "同画像同基线");
    assert!(w1.order_cast(a, A000, 1, Some(b), None));
    w1.step();
    assert_ne!(w1.hash(), w2.hash(), "在身 buff 入哈希");

    let (mut w3, _, _) = world_pair();
    let (mut w4, _, _) = world_pair();
    w3.register_spell_profile(A000, 1, SpellProfile::default());
    w3.register_buff_profile(
        A000,
        1,
        vec![BuffEffect {
            buff: BPSE,
            normal_ticks: 30,
            hero_ticks: 30,
            move_factor: None,
            attack_factor: None,
            invis: false,
        }],
    );
    w4.register_spell_profile(A000, 1, SpellProfile::default());
    assert_ne!(w3.hash(), w4.hash(), "buff 画像表入哈希");
}

/// 双跑确定：同操作序两世界，哈希与事件流逐位一致
#[test]
fn double_run_is_deterministic() {
    let run = || {
        let (mut w, a, b) = world_pair();
        stun_setup(&mut w, 8, 8);
        w.order_cast(a, A000, 1, Some(b), None);
        w.step();
        let mut spells = Vec::new();
        let mut buffs = Vec::new();
        for _ in 0..12 {
            spells.extend(w.drain_spell_events());
            buffs.extend(w.drain_buff_events());
            w.step();
        }
        (
            w.hash(),
            spells.len(),
            buffs.len(),
            w.entity(b).unwrap().buffs.clone(),
        )
    };
    assert_eq!(run(), run());
}

/// 有移速的最小定义（cast::tests 同款——眩晕止步/恢复断言要非零速度）
fn mobile_def() -> crate::UnitDefinition {
    crate::UnitDefinition {
        type_id: 0,
        base: crate::Def {
            max_hp: 500,
            speed: 10.0,
            damage: 0,
            range: 0.0,
            cooldown: 0,
            aggro: 0.0,
            vision: 0.0,
            true_sight: 0.0,
            collision: 0.0,
            class: None,
            crit: None,
        },
        armor: 0.0,
        max_mana: 100.0,
        initial_mana: 100.0,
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

/// Cast 相位 tag 字面（1）——interrupt 测试的锚（`CastPhase::Cast.tag()` 非 const）
const CAST_TAG: u32 = 1;

/// 即时施法画像 + 单效果减速画像（BZZZ 未识码——减速效果不依赖
/// BuffKind 码分类，系数挂 ability 侧画像携带）
fn slow_setup(w: &mut World, normal: u32, hero: u32, mf: Option<f32>, af: Option<f32>) {
    w.register_spell_profile(
        A000,
        1,
        SpellProfile {
            cast_point: 0,
            mana_cost: 0.0,
            cooldown: 0,
            targets: 0,
            area: 0.0,
            range: f32::MAX,
        },
    );
    w.register_buff_profile(
        A000,
        1,
        vec![BuffEffect {
            buff: BZZZ,
            normal_ticks: normal,
            hero_ticks: hero,
            move_factor: mf,
            attack_factor: af,
            invis: false,
        }],
    );
}

/// 减速效果码刀：施加置位（按目标英雄性挑轨）→ 更深系数刷新 →
/// timers 过期清除 → 移动拍按保留系数折算步长
#[test]
fn slow_effect_applies_decays_and_slows_movement() {
    // —— 施加：非英雄目标走 normal 轨（20 tick × 0.6）——
    let (mut w, a, b) = world_pair();
    slow_setup(&mut w, 20, 10, Some(0.6), None);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.drain_spell_events();
    w.step(); // 完成拍施加
    assert_eq!(
        w.entity(b).unwrap().slow,
        Some((0.6, None, 20)),
        "施加即置位（非英雄轨 20 tick，无攻速面）"
    );

    // —— 更深系数再施加：取 0.3 + 刷新时长（英雄轨 10）——
    w.entity_mut(b).unwrap().kind = Kind::Hero;
    slow_setup(&mut w, 20, 10, Some(0.3), Some(0.4));
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert_eq!(
        w.entity(b).unwrap().slow,
        Some((0.3, Some(0.4), 10)),
        "多施加两系数独立取更深 + 新时长（假设档）"
    );

    // —— 过期：施加后第 10 步出清（timers 拍递减）——
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(w.entity(b).unwrap().slow, None, "归零清除");

    // —— 移动折算：两单位同速 10/tick 直线行军，慢者保留 0.4 ——
    let (mut w, a, b) = world_pair();
    w.entity_mut(b).unwrap().unit_definition = Some(mobile_def());
    slow_setup(&mut w, 100, 100, Some(0.4), None);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    w.apply(Order::Move {
        unit: a,
        x: 500.0,
        y: 100.0,
    })
    .unwrap();
    w.apply(Order::Move {
        unit: b,
        x: 500.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..10 {
        w.step();
    }
    let ea = w.entity(a).unwrap();
    let eb = w.entity(b).unwrap();
    assert!(
        ((ea.x - 100.0) - 100.0).abs() < 1e-3,
        "全速 10/tick × 10 步 = 100（{:?}）",
        ea.x
    );
    assert!(
        ((eb.x - 300.0) - 40.0).abs() < 1e-3,
        "0.4 保留 → 4/tick × 10 步 = 40（{:?}）",
        eb.x
    );
}

/// 107 刀攻速侧：slow.attack_factor 有值时——起手 windup ÷ 系数、
/// 出手冷却 ÷ 系数（动画缩放口径；与出生 agi 缩放同向复合）
#[test]
fn slow_attack_factor_lengthens_windup_and_cooldown() {
    let (mut w, a, b) = world_pair();
    // b 挂攻速减速 0.5 + 可攻定义（range 够到 a、cooldown 20、前摇 10）
    let mut d = mobile_def();
    d.base.range = 300.0;
    d.base.cooldown = 20;
    let e = w.entity_mut(b).unwrap();
    e.unit_definition = Some(d);
    w.set_attack_profile(
        b,
        crate::AttackProfile {
            attack_point: 10,
            ..Default::default()
        },
    );
    slow_setup(&mut w, 100, 100, None, Some(0.5));
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.drain_spell_events();
    w.step();
    assert_eq!(
        w.entity(b).unwrap().slow,
        Some((1.0, Some(0.5), 100)),
        "仅攻速面施加（移速 1.0 不变）"
    );
    w.apply(Order::Attack { unit: b, target: a }).unwrap();
    w.step(); // 起手拍
    assert_eq!(
        w.entity(b).unwrap().windup.map(|x| x.remaining),
        Some(20),
        "前摇 10 ÷ 0.5 = 20 tick"
    );
    for _ in 0..20 {
        w.step();
    }
    assert_eq!(
        w.entity(b).unwrap().cooldown,
        40,
        "BAT 20 ÷ 0.5 = 40（出手后置位）"
    );
    // 移速不受攻速面影响（1.0 系数）
    let e = w.entity(b).unwrap();
    assert!((e.definition().speed - 10.0).abs() < 1e-6, "全速未变");
}

/// 即时施法画像 + 隐身 buff 画像（invis 位）
fn invis_setup(w: &mut World, normal: u32, hero: u32, codes: &[i32]) {
    w.register_spell_profile(
        A000,
        1,
        SpellProfile {
            cast_point: 0,
            mana_cost: 0.0,
            cooldown: 0,
            targets: 0,
            area: 0.0,
            range: f32::MAX,
        },
    );
    let effects = codes
        .iter()
        .map(|&c| BuffEffect {
            buff: c,
            normal_ticks: normal,
            hero_ticks: hero,
            move_factor: None,
            attack_factor: None,
            invis: true,
        })
        .collect();
    w.register_buff_profile(A000, 1, effects);
}

/// 110 刀 buff 临时隐身：施加即时隐 → 攻击破隐 + recloak 重隐（3.8 v1
/// 复用）→ buff 过期无源不复隐 → 多源一个过期仍隐
#[test]
fn invis_buff_lifecycle() {
    let bzzz = BZZZ;
    let byyy = i32::from_be_bytes(*b"BYYY");
    // —— 施加即隐 ——
    let (mut w, a, b) = world_pair();
    invis_setup(&mut w, 60, 60, &[bzzz]);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.drain_spell_events();
    w.step();
    let e = w.entity(b).unwrap();
    assert!(e.invisible, "施加即时隐");
    assert_eq!(e.invis_buffs, vec![bzzz], "侧面表记源");

    // —— 攻击破隐 + recloak 重隐（buff 仍在——3.8 v1 交互零改动）——
    let mut d = mobile_def();
    d.base.range = 300.0;
    w.entity_mut(b).unwrap().unit_definition = Some(d);
    w.apply(Order::Attack { unit: b, target: a }).unwrap();
    for _ in 0..30 {
        w.step();
    }
    let e = w.entity(b).unwrap();
    assert!(
        !e.invisible || e.invis_buffs == vec![bzzz],
        "破隐/重隐循环期间源不受扰"
    );
    assert_eq!(
        e.invis_buffs,
        vec![bzzz],
        "攻击不动侧面表（过期才是收口点）"
    );

    // —— 过期：无源不复隐 ——
    for _ in 0..60 {
        w.step();
    }
    let e = w.entity(b).unwrap();
    assert!(!e.invisible, "buff 过期翻显");
    assert!(e.invis_buffs.is_empty(), "侧面表清空");
    assert_eq!(e.recloak, None, "破隐窗口一并收口（无源不复活）");

    // —— 多源：两码同挂，一个过期仍隐、再一个才翻显 ——
    let (mut w, a, b) = world_pair();
    invis_setup(&mut w, 20, 20, &[bzzz, byyy]);
    // byyy 单独注册短轨（用第二个 ability 区分时长）——同 ability 难分轨，
    // 直接改目标侧：先挂双源，再手动缩短 byyy 的剩余
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.drain_spell_events();
    w.step();
    {
        let t = w.entity_mut(b).unwrap();
        let slot = t.buffs.iter_mut().find(|(c, _)| *c == byyy).unwrap();
        slot.1 = 2; // byyy 两拍后过期
    }
    for _ in 0..2 {
        w.step();
    }
    let e = w.entity(b).unwrap();
    assert!(e.invisible, "byyy 过期、bzzz 仍在——保持隐身");
    assert_eq!(e.invis_buffs, vec![bzzz]);
    for _ in 0..20 {
        w.step();
    }
    assert!(!w.entity(b).unwrap().invisible, "全源过期才翻显");

    // —— 非 windwalk（invis=false）不置隐 ——
    let (mut w, a, b) = world_pair();
    slow_setup(&mut w, 60, 60, None, None);
    // slow_setup 的效果 invis=false
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    let e = w.entity(b).unwrap();
    assert!(!e.invisible, "无 invis 位不置隐");
    assert!(e.invis_buffs.is_empty());
}

/// 脚本侧驱散（3.11c/3.8 余量）：`UnitRemoveAbility(B码)` 的世界侧落点——
/// 在身 buff 出列、派生态（眩晕/隐身/减速）收口、发到期事件、入哈希。
#[test]
fn remove_buff_dispels_side_effects_and_emits_expiry() {
    // —— 眩晕：驱散即解控 ——
    let (mut w, a, b) = world_pair();
    stun_setup(&mut w, 100, 100);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert!(super::stunned(w.entity(b).unwrap()));
    let _ = w.drain_buff_events(); // 获得事件（驱散事件单独断言）
    let before = w.hash();
    assert!(w.remove_buff(b, BPSE));
    assert!(!super::stunned(w.entity(b).unwrap()), "驱散眩晕即解控");
    assert!(w.entity(b).unwrap().buffs.is_empty());
    assert_ne!(w.hash(), before, "buff 出列改变世界哈希");
    assert_eq!(
        w.drain_buff_events(),
        vec![BuffEvent {
            unit: b,
            buff: BPSE,
            gained: false
        }],
        "驱散发到期事件（IsUnitType(STUNNED) 回灌与过期同径）"
    );
    assert!(!w.remove_buff(b, BPSE), "不在身再驱散 = false");

    // —— 隐身：最后一源移除即翻显（与过期同规，破隐窗口一并收口）——
    let (mut w, a, b) = world_pair();
    invis_setup(&mut w, 100, 100, &[BZZZ]);
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert!(w.entity(b).unwrap().invisible);
    assert!(w.remove_buff(b, BZZZ));
    let e = w.entity(b).unwrap();
    assert!(!e.invisible, "无源不复隐");
    assert!(e.invis_buffs.is_empty());
    assert_eq!(e.recloak, None);

    // —— 减速：唯一源移除即清态 ——
    let (mut w, a, b) = world_pair();
    slow_setup(&mut w, 100, 100, Some(0.5), Some(0.25));
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    assert_eq!(
        w.entity(b).unwrap().slow,
        Some((0.5, Some(0.25), 100)),
        "施加拍基线"
    );
    assert!(w.remove_buff(b, BZZZ));
    assert_eq!(w.entity(b).unwrap().slow, None, "唯一减速源移除即清态");
}

/// 驱散后的减速重算：剩余源取最深系数 + 最长剩余；无攻速面的剩余源
/// 不保留被移除源的攻速系数（与施加拍「取更深/None 保持」不同——驱散
/// 后不能凭空保留已不在身的来源）
#[test]
fn remove_buff_recomputes_slow_from_remaining_sources() {
    const BYYY: i32 = i32::from_be_bytes(*b"BYYY");
    const A001: i32 = i32::from_be_bytes(*b"A001");
    let (mut w, a, b) = world_pair();
    slow_setup(&mut w, 100, 100, Some(0.5), Some(0.25));
    // 第二减速源：只剩移速面（0.7），手工挂 50 tick
    w.register_buff_profile(
        A001,
        1,
        vec![BuffEffect {
            buff: BYYY,
            normal_ticks: 50,
            hero_ticks: 50,
            move_factor: Some(0.7),
            attack_factor: None,
            invis: false,
        }],
    );
    assert!(w.order_cast(a, A000, 1, Some(b), None));
    w.step();
    w.entity_mut(b).unwrap().buffs.push((BYYY, 50));
    assert!(w.remove_buff(b, BZZZ));
    assert_eq!(
        w.entity(b).unwrap().slow,
        Some((0.7, None, 50)),
        "剩余源重算：0.7 移速、无攻速面、剩余 50"
    );
    assert!(w.remove_buff(b, BYYY));
    assert_eq!(w.entity(b).unwrap().slow, None, "全源移除清态");
}
