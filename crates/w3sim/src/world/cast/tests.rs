//! 施法拍回归：五闸受令、相位序列、法力/冷却/打断、生根、哈希敏感。

use crate::entity::{CastPhase, SpellProfile};
use crate::{Arena, Order, World};

/// 空竞技场 + 两个手工实体（世界直接编排——施法拍只关心实体/画像/事件）
pub(crate) fn world_pair() -> (World, crate::EntityId, crate::EntityId) {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let a = w.spawn_script(0, 100.0, 100.0);
    let b = w.spawn_script(5, 300.0, 100.0);
    // 手工喂状态：施法者有蓝、双方可打（碰撞 0 互不阻挡）；挂最小定义
    // （摆件速度 0——生根后的恢复行军要有移速才可断言）
    let e = w.entity_mut(a).unwrap();
    e.mana = 100.0;
    e.unit_definition = Some(mobile_def());
    (w, a, b)
}

/// 有移速的最小定义（速度 10/tick、近战数值无关本测）
pub(crate) fn mobile_def() -> crate::UnitDefinition {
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

fn profile(cast_point: u32, mana: f32, cd: u32, range: f32) -> SpellProfile {
    SpellProfile {
        cast_point,
        mana_cost: mana,
        cooldown: cd,
        range,
        targets: 0,
        area: 0.0,
    }
}

fn phases(w: &mut World) -> Vec<CastPhase> {
    w.drain_spell_events()
        .into_iter()
        .map(|e| e.phase)
        .collect()
}

#[test]
fn instant_cast_lifecycle_five_phases_in_order() {
    let (mut w, a, b) = world_pair();
    w.register_spell_profile(0x4142_4344, 1, profile(0, 30.0, 10, 500.0));
    assert!(w.order_cast(a, 0x41424344, 1, Some(b), None));
    // 受令即发 Channel
    assert_eq!(phases(&mut w), vec![CastPhase::Channel]);
    // 即时施法：下一 step 完成（Cast→Effect→Finish→Endcast 同拍依序）
    w.step();
    assert_eq!(
        phases(&mut w),
        vec![
            CastPhase::Cast,
            CastPhase::Effect,
            CastPhase::Finish,
            CastPhase::Endcast
        ]
    );
    // 扣蓝落在 cast point
    assert!((w.entity(a).unwrap().mana - 70.0).abs() < 1e-4);
    assert!(w.entity(a).unwrap().cast.is_none());
}

#[test]
fn cast_point_delays_completion_only() {
    let (mut w, a, b) = world_pair();
    w.register_spell_profile(0x4142_4344, 1, profile(3, 0.0, 0, 500.0));
    assert!(w.order_cast(a, 0x41424344, 1, Some(b), None));
    assert_eq!(phases(&mut w), vec![CastPhase::Channel]);
    for k in 1..=2 {
        w.step();
        assert!(
            phases(&mut w).is_empty(),
            "cast point 3：第 {k} tick 不该完成"
        );
    }
    w.step(); // 第 3 拍完成（对齐攻击 windup：point N → 第 N 拍出手）
    assert_eq!(phases(&mut w).len(), 4, "cast point 3：第 3 拍四相位");
}

#[test]
fn gates_reject_bad_orders() {
    let (mut w, a, b) = world_pair();
    let ab = 0x4142_4344;
    w.register_spell_profile(ab, 1, profile(0, 30.0, 10, 500.0));
    // 未注册等级 → 缺席画像：免费无冷却不限射程（无数据不限制）
    assert!(w.order_cast(a, 0x4E4F_5051, 9, None, None));
    w.step();
    let _ = phases(&mut w);
    // 法力不足
    w.entity_mut(a).unwrap().mana = 10.0;
    assert!(!w.order_cast(a, ab, 1, Some(b), None), "法力不足应拒");
    w.entity_mut(a).unwrap().mana = 100.0;
    // 施法中不受理新令（长施 5 拍探针，随后冲完再续后续闸）
    w.register_spell_profile(ab, 2, profile(5, 0.0, 0, 500.0));
    assert!(w.order_cast(a, ab, 2, Some(b), None));
    assert!(!w.order_cast(a, ab, 1, Some(b), None), "施法中应拒");
    for _ in 0..5 {
        w.step();
        let _ = phases(&mut w);
    }
    // 目标亡 → 拒
    w.entity_mut(b).unwrap().hp = 0;
    assert!(!w.order_cast(a, ab, 1, Some(b), None), "目标亡应拒");
    // 射程外 → 拒（b 在 200 距离，画像射程 100）
    w.entity_mut(b).unwrap().hp = 100;
    w.register_spell_profile(ab, 3, profile(0, 0.0, 0, 100.0));
    assert!(!w.order_cast(a, ab, 3, Some(b), None), "射程外应拒");
    // 冷却中 → 拒；冷却过 → 收
    assert!(w.order_cast(a, ab, 3, None, None));
    w.step();
    let _ = phases(&mut w); // ab@3 即时无冷却——换有冷却画像验证冷却闸
    w.register_spell_profile(0x5152_5354, 1, profile(0, 0.0, 5, 9999.0));
    assert!(w.order_cast(a, 0x51525354, 1, Some(b), None));
    w.step();
    let _ = phases(&mut w);
    assert!(!w.order_cast(a, 0x51525354, 1, Some(b), None), "冷却中应拒");
    for _ in 0..5 {
        w.step();
        let _ = phases(&mut w);
    }
    assert!(
        w.order_cast(a, 0x51525354, 1, Some(b), None),
        "冷却过后应收"
    );
}

#[test]
fn death_mid_cast_emits_endcast_only() {
    let (mut w, a, b) = world_pair();
    w.register_spell_profile(0x4142_4344, 1, profile(4, 30.0, 0, 500.0));
    assert!(w.order_cast(a, 0x41424344, 1, Some(b), None));
    assert_eq!(phases(&mut w), vec![CastPhase::Channel]);
    w.entity_mut(a).unwrap().hp = 0; // cast point 中阵亡
    w.step();
    let ev = w.drain_spell_events();
    assert_eq!(
        ev.iter().map(|e| e.phase).collect::<Vec<_>>(),
        vec![CastPhase::Endcast]
    );
    // 不扣蓝不起冷（未到 cast point）：事件携带的 mana_after 即世界侧快照
    assert!((ev[0].mana_after - 100.0).abs() < 1e-4);
}

#[test]
fn caster_rooted_during_cast_point() {
    let (mut w, a, _b) = world_pair();
    w.register_spell_profile(0x4142_4344, 1, profile(6, 0.0, 0, 500.0));
    assert!(w.order_cast(a, 0x41424344, 1, None, None));
    let _ = phases(&mut w);
    // 给个显式移动目标：施法期间不得动（windup 同款生根闸）
    assert!(w
        .apply(Order::Move {
            unit: a,
            x: 500.0,
            y: 500.0
        })
        .is_ok());
    for _ in 0..3 {
        w.step();
        let _ = phases(&mut w);
        assert_eq!(w.entity(a).unwrap().x, 100.0, "施法中应生根");
    }
    for _ in 0..5 {
        w.step(); // 第 6 拍完成；完成拍内移动闸已过——自第 7 拍起恢复行军
    }
    let _ = phases(&mut w);
    assert!(w.entity(a).unwrap().x > 100.0, "施法结束后应恢复行军");
}

#[test]
fn mana_and_cast_state_enter_world_hash() {
    let (w1, a, _b) = world_pair();
    let mut w2 = {
        let (w, a2, b2) = world_pair();
        assert_eq!((a, _b), (a2, b2));
        w
    };
    // 同初始世界：哈希一致
    assert_eq!(w1.hash(), w2.hash());
    // 只差法力 → 哈希不同（模拟输入纪律）
    let base = w1.hash();
    w2.entity_mut(a).unwrap().mana = 50.0;
    assert_ne!(base, w2.hash());
    // 施法态与技能冷却同理
    w2.entity_mut(a).unwrap().mana = 100.0;
    w2.entity_mut(a).unwrap().ability_cds.push((0x4142_4344, 7));
    assert_ne!(base, w2.hash());
    w2.entity_mut(a).unwrap().ability_cds.clear();
    w2.entity_mut(a).unwrap().cast = Some(crate::Cast {
        ability: 0x41424344,
        level: 1,
        target: None,
        x: 0.0,
        y: 0.0,
        remaining: 2,
    });
    assert_ne!(base, w2.hash());
}

#[test]
fn double_run_is_deterministic() {
    let run = || {
        let (mut w, a, b) = world_pair();
        w.register_spell_profile(0x4142_4344, 1, profile(2, 25.0, 4, 500.0));
        assert!(w.order_cast(a, 0x41424344, 1, Some(b), None));
        for _ in 0..10 {
            w.step();
        }
        (w.hash(), w.drain_spell_events())
    };
    assert_eq!(run(), run());
}

/// 玩家路径（`Order::Cast` → `apply`）：进状态机、五闸拒绝同码、点施法越界
/// 与 `order_cast` 直调同一语义——命令流/录像由此与桥路径等义
#[test]
fn cast_order_reaches_state_machine_and_rejects_uniformly() {
    // 目标在射程内 → 受理并进入施法态
    let (mut w, a, b) = world_pair();
    w.register_spell_profile(42, 1, profile(0, 20.0, 30, 400.0));
    w.apply(Order::Cast {
        unit: a,
        ability: 42,
        level: 1,
        target: Some(b),
        x: 0.0,
        y: 0.0,
    })
    .expect("射程内目标应受理");
    assert!(w.entity(a).unwrap().cast.is_some(), "施法态应已建立");

    // 施法中再下令 → 同一个执行期码（施法中/冷却/缺蓝/超距对客户端同形，
    // 分类即免费侦察：见 ApplyError::CastRejected 注）
    assert_eq!(
        w.apply(Order::Cast {
            unit: a,
            ability: 42,
            level: 1,
            target: Some(b),
            x: 0.0,
            y: 0.0,
        }),
        Err(crate::ApplyError::CastRejected)
    );

    // 射程外（画像射程 10）→ 同码
    let (mut w2, a2, b2) = world_pair();
    w2.register_spell_profile(42, 1, profile(0, 0.0, 0, 10.0));
    assert_eq!(
        w2.apply(Order::Cast {
            unit: a2,
            ability: 42,
            level: 1,
            target: Some(b2),
            x: 0.0,
            y: 0.0,
        }),
        Err(crate::ApplyError::CastRejected)
    );

    // 点施法：界外 = OutOfBounds；场内仍须满足施法距离。
    assert_eq!(
        w2.apply(Order::Cast {
            unit: a2,
            ability: 42,
            level: 1,
            target: None,
            x: 1.0e6,
            y: 1.0e6,
        }),
        Err(crate::ApplyError::OutOfBounds)
    );
    assert_eq!(
        w2.apply(Order::Cast {
            unit: a2,
            ability: 42,
            level: 1,
            target: None,
            x: 120.0,
            y: 120.0,
        }),
        Err(crate::ApplyError::CastRejected)
    );
    assert!(w2.entity(a2).unwrap().cast.is_none());
    w2.apply(Order::Cast {
        unit: a2,
        ability: 42,
        level: 1,
        target: None,
        x: 105.0,
        y: 100.0,
    })
    .expect("场内且射程内点施法应受理");
    assert!(w2.entity(a2).unwrap().cast.is_some());
}

/// 目标语表闸·队伍面（112 刀 v1）：enemy 位拒友、ally 位拒敌、
/// 双位放行、0 不限制、自身目标恒过（假设档）
#[test]
fn targets_gate_team_plane() {
    const ENEMY: u32 = 1 << 7;
    const ALLY: u32 = 1 << 2;
    let mut prof = profile(0, 0.0, 0, f32::MAX);
    let a000 = i32::from_be_bytes(*b"A000");

    // 敌技（enemy）打友拒 / 打敌过
    let (mut w, a, b) = world_pair();
    prof.targets = ENEMY;
    w.register_spell_profile(a000, 1, prof);
    // b 是友方（同队 5 → 东队）？world_pair: a=team0(spawn 0)、b=team via
    // spawn(5) → 东队 1。a 施 b = 异队 ✓；同队对照用第二个东队单位
    assert!(
        w.order_cast(b, a000, 1, Some(a), None),
        "东队 b 施西队 a（敌）过"
    );
    w.drain_spell_events();
    for _ in 0..5 {
        w.step();
    } // 等 cast 结束（即时也走一拍）
    let d = w.spawn_script(0, 500.0, 100.0);
    assert!(
        !w.order_cast(a, a000, 1, Some(d), None),
        "enemy 位：同队目标拒"
    );

    // 友技（ally）打敌拒 / 打友过 / 自身过
    let (mut w, a, b) = world_pair();
    prof.targets = ALLY;
    w.register_spell_profile(a000, 1, prof);
    assert!(!w.order_cast(a, a000, 1, Some(b), None), "ally 位：异队拒");
    let d = w.spawn_script(0, 500.0, 100.0);
    assert!(w.order_cast(a, a000, 1, Some(d), None), "ally 位：同队过");
    w.drain_spell_events();
    for _ in 0..5 {
        w.step();
    }
    assert!(
        w.order_cast(a, a000, 1, Some(a), None),
        "自身恒过（假设档）"
    );

    // 双位 + 0 不限制
    let (mut w, a, b) = world_pair();
    prof.targets = ENEMY | ALLY;
    w.register_spell_profile(a000, 1, prof);
    assert!(w.order_cast(a, a000, 1, Some(b), None), "enemy|ally：敌过");
    w.drain_spell_events();
    for _ in 0..5 {
        w.step();
    }
    let d = w.spawn_script(0, 500.0, 100.0);
    assert!(w.order_cast(a, a000, 1, Some(d), None), "enemy|ally：友过");
    w.drain_spell_events();
    for _ in 0..5 {
        w.step();
    }
    prof.targets = 0;
    w.register_spell_profile(a000, 1, prof);
    assert!(w.order_cast(a, a000, 1, Some(b), None), "0 = 不限制");
}

/// targets 分类位地基刀：分类位闸只做正位约束（词表要求才检查），
/// 无目录数据（class=None）不限制。队伍位与分类位叠加时先过队伍闸。
#[test]
fn class_bits_gate_targeted_casts() {
    use crate::entity::{
        TARGET_AIR, TARGET_ANCIENT, TARGET_GROUND, TARGET_HERO, TARGET_NONHERO, TARGET_STRUCTURE,
    };
    use crate::UnitClass;

    const ENEMY: u32 = 1 << 7;

    let (mut w, a, b) = world_pair();
    let ground = Some(UnitClass {
        moves_ground: true,
        ..UnitClass::default()
    });
    let mut d = mobile_def();
    d.base.class = ground;
    w.entity_mut(b).unwrap().unit_definition = Some(d);

    let mut p = profile(0, 0.0, 0, 500.0);
    let ab = 0x4142_4344;
    p.targets = ENEMY | TARGET_AIR;
    w.register_spell_profile(ab, 2, p);
    assert!(
        !w.order_cast(a, ab, 2, Some(b), None),
        "air-only 拒地面单位"
    );

    p.targets = ENEMY | TARGET_GROUND;
    w.register_spell_profile(ab, 3, p);
    assert!(w.order_cast(a, ab, 3, Some(b), None), "ground 收地面单位");
    w.step();
    let _ = w.drain_spell_events();

    p.targets = ENEMY | TARGET_HERO;
    w.register_spell_profile(ab, 4, p);
    assert!(!w.order_cast(a, ab, 4, Some(b), None), "hero-only 拒非英雄");

    p.targets = ENEMY | TARGET_NONHERO;
    w.register_spell_profile(ab, 5, p);
    assert!(w.order_cast(a, ab, 5, Some(b), None), "nonhero 收非英雄");
    w.step();
    let _ = w.drain_spell_events();

    p.targets = ENEMY | TARGET_STRUCTURE;
    w.register_spell_profile(ab, 6, p);
    assert!(!w.order_cast(a, ab, 6, Some(b), None), "structure 拒非建筑");

    // 建筑位：is_building 置位后过
    let mut d = mobile_def();
    d.base.class = Some(UnitClass {
        is_building: true,
        ..UnitClass::default()
    });
    w.entity_mut(b).unwrap().unit_definition = Some(d);
    assert!(w.order_cast(a, ab, 6, Some(b), None), "structure 收建筑");
    w.step();
    let _ = w.drain_spell_events();

    // ancient 位 = 逗号分类表 bit19
    let mut d = mobile_def();
    d.base.class = Some(UnitClass {
        bits: 1 << 19,
        ..UnitClass::default()
    });
    w.entity_mut(b).unwrap().unit_definition = Some(d);
    p.targets = ENEMY | TARGET_ANCIENT;
    w.register_spell_profile(ab, 7, p);
    assert!(
        w.order_cast(a, ab, 7, Some(b), None),
        "ancient 收 ancient 位"
    );
    w.step();
    let _ = w.drain_spell_events();

    // 无目录数据：class=None → 分类闸不限制（诚实降级）
    w.entity_mut(b).unwrap().unit_definition = Some(mobile_def());
    p.targets = ENEMY | TARGET_AIR;
    w.register_spell_profile(ab, 8, p);
    assert!(
        w.order_cast(a, ab, 8, Some(b), None),
        "class=None：缺数据不限制"
    );
}

/// AoE buff 施加（126 刀）：area > 0 以施法点为心（无目标施法 = 施法者
/// 位）、targets 队伍过滤（无队伍位 → 敌方，AItb 尘语料锚）、半径平方
/// 比较；Bdet 落身即 `is_revealed`。
#[test]
fn aoe_buff_lands_on_enemies_in_radius_only() {
    const ALLY: u32 = 1 << 2;
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let caster = w.spawn_script(0, 100.0, 100.0);
    let enemy_in = w.spawn_script(5, 200.0, 100.0); // 距施法者 100
    let enemy_out = w.spawn_script(6, 800.0, 100.0); // 距 700
    let ally_in = w.spawn_script(1, 150.0, 100.0); // 同队距 50

    let ab = i32::from_be_bytes(*b"AItb");
    let mut p = profile(0, 0.0, 0, f32::MAX);
    p.area = 150.0;
    w.register_spell_profile(ab, 1, p);
    w.register_buff_profile(
        ab,
        1,
        vec![crate::BuffEffect {
            buff: crate::BUFF_DETECTED,
            normal_ticks: 240,
            hero_ticks: 240,
            move_factor: None,
            attack_factor: None,
            invis: false,
        }],
    );
    assert!(w.order_cast(caster, ab, 1, None, None), "无目标施法");
    w.step();
    let _ = w.drain_spell_events();
    assert_eq!(
        w.entity(enemy_in).unwrap().buffs,
        vec![(crate::BUFF_DETECTED, 240)],
        "半径内敌方中 Bdet（12s = 240 tick）"
    );
    assert!(w.entity(enemy_in).unwrap().is_revealed(), "Bdet → 已显形");
    assert!(w.entity(enemy_out).unwrap().buffs.is_empty(), "半径外不中");
    assert!(
        w.entity(ally_in).unwrap().buffs.is_empty(),
        "无队伍位 → 敌方：友军不中（尘语料锚）"
    );

    // ally 位 AoE：画像带 ally → 反向只中友军
    let al = i32::from_be_bytes(*b"A0AL");
    let bzzz = i32::from_be_bytes(*b"BZZZ");
    let mut q = profile(0, 0.0, 0, f32::MAX);
    q.area = 150.0;
    q.targets = ALLY;
    w.register_spell_profile(al, 1, q);
    w.register_buff_profile(
        al,
        1,
        vec![crate::BuffEffect {
            buff: bzzz,
            normal_ticks: 10,
            hero_ticks: 10,
            move_factor: None,
            attack_factor: None,
            invis: false,
        }],
    );
    assert!(w.order_cast(caster, al, 1, None, None));
    w.step();
    let _ = w.drain_spell_events();
    assert_eq!(
        w.entity(ally_in).unwrap().buffs,
        vec![(bzzz, 10)],
        "ally 位：友军中"
    );
    assert!(
        w.entity(enemy_in).unwrap().buffs.len() == 1,
        "ally 位：敌方不追加（仅旧 Bdet）"
    );
}

/// 目标施法 + area：AoE 以**目标位置**为心（不是施法者位）——目标与
/// 目标身边单位都中、施法者身边不沾
#[test]
fn aoe_buff_centers_on_target_position() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let caster = w.spawn_script(0, 100.0, 100.0);
    let target = w.spawn_script(5, 500.0, 100.0); // 距施法者 400
    let bystander = w.spawn_script(6, 600.0, 100.0); // 距目标 100
    let near_caster = w.spawn_script(7, 200.0, 100.0); // 距目标 300

    let ab = i32::from_be_bytes(*b"AItb");
    let bdet = crate::BUFF_DETECTED;
    let mut p = profile(0, 0.0, 0, f32::MAX);
    p.area = 150.0;
    w.register_spell_profile(ab, 1, p);
    w.register_buff_profile(
        ab,
        1,
        vec![crate::BuffEffect {
            buff: bdet,
            normal_ticks: 240,
            hero_ticks: 240,
            move_factor: None,
            attack_factor: None,
            invis: false,
        }],
    );
    assert!(w.order_cast(caster, ab, 1, Some(target), None), "目标施法");
    w.step();
    let _ = w.drain_spell_events();
    assert_eq!(
        w.entity(target).unwrap().buffs,
        vec![(bdet, 240)],
        "显式目标中（半径含目标位）"
    );
    assert!(
        w.entity(bystander).unwrap().buffs.contains(&(bdet, 240)),
        "目标身边单位中（以目标为心）"
    );
    assert!(
        w.entity(near_caster).unwrap().buffs.is_empty(),
        "施法者身边不沾（非以施法者为心）"
    );
}
