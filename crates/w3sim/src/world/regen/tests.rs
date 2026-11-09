//! 回复拍单测：HP 累加器保真 / MP 直累加上限 / 死亡与零速率零漂移。
//! 实体直接构造（resolve 只吃实体向量，无世界耦合）

use super::*;

fn entity(def: Option<crate::UnitDefinition>) -> Entity {
    Entity {
        illusion: false,
        illus_life: None,
        illus_dmg_mult: 0.0,
        morph: None,
        id: 1,
        kind: crate::Kind::Script,
        unit_definition: def,
        team: 0,
        owner: None,
        x: 0.0,
        y: 0.0,
        hp: 10,
        invulnerable: false,
        life_offset: 0.0,
        goal: None,
        path: Vec::new(),
        attack: None,
        attack_destructible: None,
        auto_acquire: false,
        hold: None,
        patrol: None,
        cooldown: 0,
        profile: crate::AttackProfile::default(),
        backswing: 0,
        windup: None,
        invisible: false,
        recloak: None,
        mana: 0.0,
        regen_acc: 0.0,
        cast: None,
        ability_cds: Vec::new(),
        buffs: Vec::new(),
        invis_buffs: Vec::new(),
        slow: None,
        speed_bonus: 0.0,
        equip_stat: crate::EquipStatBonus::default(),
        equip_applied: crate::EquipStatBonus::default(),
        attack_speed_bonus: 0.0,
        crit_streak: 0,
        order_queue: Vec::new(),
    }
}

fn definition(hp_regen: f32, mana_regen: f32, max_hp: u32, max_mana: f32) -> crate::UnitDefinition {
    crate::UnitDefinition {
        hp_regen,
        mana_regen,
        ..definition_zero(max_hp, max_mana)
    }
}

/// 数值面取零基线（血量/法力上限可调）——回复两速率由调用处覆写
fn definition_zero(max_hp: u32, max_mana: f32) -> crate::UnitDefinition {
    crate::UnitDefinition {
        type_id: 0,
        base: crate::Def {
            max_hp,
            speed: 0.0,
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
        max_mana,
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

#[test]
fn mana_regen_accumulates_and_caps_at_max() {
    // Hamg×DotA misc 口径：19 智 × 0.04/s = 0.76/s → 每 tick 0.038
    let mut es = [entity(Some(definition(0.0, 0.038, 100, 100.0)))];
    es[0].mana = 0.0;
    for _ in 0..20 {
        resolve(&mut es, &BTreeSet::new(), false);
    }
    assert!((es[0].mana - 0.76).abs() < 1e-4, "20 tick = 1 秒 × 0.76");
    for _ in 0..20_000 {
        resolve(&mut es, &BTreeSet::new(), false);
    }
    assert_eq!(es[0].mana, 100.0, "上限钳制（不回卷）");
}

#[test]
fn hp_regen_fractional_accumulator_carries_remainder() {
    // 速率 0.021/tick（14 力 × 0.03/s 量化）：逐拍 floor 会永久丢回复
    let mut es = [entity(Some(definition(0.021, 0.0, 13, 0.0)))];
    es[0].hp = 10;
    for _ in 0..47 {
        resolve(&mut es, &BTreeSet::new(), false);
    }
    assert_eq!(es[0].hp, 10, "47×0.021 = 0.987 < 1：尚无整滴");
    assert!((es[0].regen_acc - 0.987).abs() < 1e-4, "余数保真在累加器");
    resolve(&mut es, &BTreeSet::new(), false);
    assert_eq!(es[0].hp, 11, "第 48 拍攒整落 1");
    assert!(es[0].regen_acc < 0.021, "落整后继扣（1.008-1）");
    // 上限钳制：满血后累加器冻结
    for _ in 0..10_000 {
        resolve(&mut es, &BTreeSet::new(), false);
    }
    assert_eq!(es[0].hp, 13, "max_hp 钳制");
}

#[test]
fn dead_units_and_zero_rates_do_not_regen() {
    // 死亡（hp=0）不自愈——尸体在清理拍移除前保持死态
    let mut dead = entity(Some(definition(10.0, 10.0, 100, 100.0)));
    dead.hp = 0;
    let mut alive_zero = entity(Some(definition_zero(100, 100.0)));
    alive_zero.hp = 10;
    alive_zero.mana = 10.0;
    let builtin = entity(None); // 内置简化图：无定义
    let mut es = [dead, alive_zero, builtin];
    for _ in 0..100 {
        resolve(&mut es, &BTreeSet::new(), false);
    }
    assert_eq!(es[0].hp, 0, "尸体不回复");
    assert_eq!(
        (es[1].hp, es[1].mana, es[1].regen_acc),
        (10, 10.0, 0.0),
        "零速率零漂移"
    );
    assert_eq!((es[2].hp, es[2].mana), (10, 0.0), "无定义单位零漂移");
}

/// 夜门（158 刀）：RegenType=night 登记的实体昼不回复、夜回复——
/// 侧表判门只作用于 HP（mana 无时段门）
#[test]
fn night_regen_units_heal_only_at_night() {
    let mut w = crate::World::empty(crate::Arena::from_cells(8, 8, vec![1; 64]));
    let id = w.spawn_script(0, 10.0, 10.0);
    let mut def = definition_zero(100, 100.0);
    def.hp_regen = 0.5; // 每 tick 0.5：两拍 1 点
    def.mana_regen = 0.5;
    w.entity_mut(id).unwrap().unit_definition = Some(def);
    w.entity_mut(id).unwrap().hp = 10;
    w.entity_mut(id).unwrap().mana = 0.0;
    w.set_night_regen(id);
    assert!(w.is_night_regen(id));

    // 昼（8:00 起）：HP 不涨（门）；mana 照涨（无时段门）
    w.set_time_of_day(8.0);
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(w.entity(id).unwrap().hp, 10, "昼：夜型单位不回 HP");
    assert!(w.entity(id).unwrap().mana > 0.0, "mana 无时段门");

    // 夜：HP 回复恢复
    w.set_time_of_day(19.0);
    for _ in 0..10 {
        w.step();
    }
    assert!(w.entity(id).unwrap().hp > 10, "夜：回复生效");

    // 未登记同定义：昼也回（对照组）
    let id2 = w.spawn_script(0, 20.0, 10.0);
    w.entity_mut(id2).unwrap().unit_definition = Some(def);
    w.entity_mut(id2).unwrap().hp = 10;
    w.set_time_of_day(8.0);
    for _ in 0..10 {
        w.step();
    }
    assert!(w.entity(id2).unwrap().hp > 10, "未登记：昼恢复");
}

/// 渐回真值窗·HOT 拍单测：tick 数学（320×115/320=+115 精确）/刷新重置/
/// 死亡跳过（摘除主径在清理拍，本拍防御跳过不递减……如实递减语义以
/// 桥 e2e 为准——本测只锁纯拍面）
#[test]
fn heal_over_time_tick_math_and_expiry() {
    use crate::world::HealOverTime;
    let def = definition_zero(500, 0.0);
    let mut e = entity(Some(def));
    e.hp = 100;
    let mut hots = BTreeMap::new();
    hots.insert(
        e.id,
        HealOverTime {
            ticks_left: 320,
            per_tick: 115.0 / 320.0,
        },
    );
    let mut entities = vec![e];
    // 320 拍：总量恰 +115（23/64 每拍二进制精确——无浮点漂移）
    for _ in 0..320 {
        resolve_heal_over_time(&mut entities, &mut hots);
    }
    let life = entities[0].life();
    assert!((life - 215.0).abs() < 0.01, "渐回满程 +115（100 → {life}）");
    assert!(hots.is_empty(), "期满摘除");
    // 刷新语义（世界侧 apply 重置）在 world tests——本测不涉世界
}

/// 死亡跳过+摘除：死单位不治疗，条目即拍摘除（与清理拍双径冗余无害
/// ——两径先到先清，幂等）
#[test]
fn heal_over_time_skips_dead() {
    use crate::world::HealOverTime;
    let def = definition_zero(500, 0.0);
    let mut e = entity(Some(def));
    e.hp = 0; // 死
    let mut hots = BTreeMap::new();
    hots.insert(
        e.id,
        HealOverTime {
            ticks_left: 320,
            per_tick: 0.359375,
        },
    );
    let mut entities = vec![e];
    resolve_heal_over_time(&mut entities, &mut hots);
    assert!(hots.is_empty(), "死亡即摘除（防御径）");
    assert_eq!(entities[0].life(), 0.0, "死单位不治疗");
}
