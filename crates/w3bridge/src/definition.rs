//! objdata → w3sim 换算域：`UnitData`（世界单位/秒）→ `UnitDefinition`
//! （模拟每 tick 数值）。伤害 = 下限 + 骰子（模拟侧原版 PRNG 逐骰真分布）；
//! 减免（攻击×护甲类型表 + 护甲值公式）在模拟侧 impact 时刻结算。
//! 枚举映射是双 crate 同值集的桥（classify 分类位格局）。
//!
//! **三围换算**（3.5，75 刀数据半边的消费面）：英雄派生数值 = 平衡表
//! 基值 + 三围 × misc 加成键（[`attribute_derived`]——`definition` 与
//! `unit_initial_state` 同点共用，防世界/VM 两侧漂移）。**假设档**：
//! 取整 round；AgiMoveBonus 单位 = 绝对值 u/s（原版/DotA 均为 0，无语料）；
//! 原版缺省五键（引擎底表本机 MPQ 缺席）

use w3jassvm::AttributeBonusesWire;
use w3objdata::{ArmorKind, AttackKind, UnitData};
use w3sim::{ArmorType, AttackType, Def, UnitDefinition};

use crate::TICK_SECONDS;

/// 三围 → 派生数值加成（英雄门控；非英雄全零）。返回
/// (HP 加成, MP 加成, 护甲加成, 移速加成 u/s)
pub(crate) fn attribute_derived(
    data: &UnitData,
    bonuses: &AttributeBonusesWire,
) -> (u32, u32, f32, f32) {
    if !data.is_hero {
        return (0, 0, 0.0, 0.0);
    }
    (
        (data.hero_str * bonuses.str_hit_point).round().max(0.0) as u32,
        (data.hero_int * bonuses.int_mana).round().max(0.0) as u32,
        bonuses.agi_defense_base + data.hero_agi * bonuses.agi_defense_bonus,
        data.hero_agi * bonuses.agi_move,
    )
}

pub(crate) fn definition(
    type_id: i32,
    data: &UnitData,
    bonuses: &AttributeBonusesWire,
) -> UnitDefinition {
    let (hp_bonus, mp_bonus, armor_bonus, speed_bonus) = attribute_derived(data, bonuses);
    let (min, max) = data.damage_range();
    let attack_micros = (f64::from(data.attack_interval) * 1_000_000.0 + 0.5) as u64;
    UnitDefinition {
        type_id,
        base: Def {
            max_hp: data.max_life.round() as u32 + hp_bonus,
            speed: (data.move_speed + speed_bonus) * TICK_SECONDS,
            damage: min as u32,
            range: data.attack_range,
            cooldown: attack_micros.div_ceil(50_000).min(u64::from(u32::MAX)) as u32,
            aggro: data.acquisition_range,
            vision: data.day_vision,
            true_sight: 0.0,
            // ucol 真值（第四十刀数据侧 → 七十一刀桥腿闭缝）：UnitUI.slk
            // collisionSize，运行时按 collision::tiered 量化成方形档位
            collision: data.collision_size,
        },
        armor: data.armor + armor_bonus,
        max_mana: data.max_mana + mp_bonus as f32,
        // 出生法力随上限同步加（war3：智力加成同时加当前/上限），先钳再加
        initial_mana: data.initial_mana.min(data.max_mana) + mp_bonus as f32,
        damage_max: max as u32,
        night_vision: data.night_vision,
        damage_dice: data.damage_dice.floor().max(0.0) as u32,
        damage_sides: data.damage_sides.floor().max(0.0) as u32,
        attack_type: map_attack(data.attack_type),
        armor_type: map_armor(data.armor_type),
    }
}

fn map_attack(k: AttackKind) -> AttackType {
    match k {
        AttackKind::Normal => AttackType::Normal,
        AttackKind::Piercing => AttackType::Piercing,
        AttackKind::Siege => AttackType::Siege,
        AttackKind::Magic => AttackType::Magic,
        AttackKind::Chaos => AttackType::Chaos,
        AttackKind::Hero => AttackType::Hero,
        AttackKind::Spell => AttackType::Spell,
    }
}

fn map_armor(k: ArmorKind) -> ArmorType {
    match k {
        ArmorKind::Light => ArmorType::Light,
        ArmorKind::Medium => ArmorType::Medium,
        ArmorKind::Heavy => ArmorType::Heavy,
        ArmorKind::Fortified => ArmorType::Fortified,
        ArmorKind::Hero => ArmorType::Hero,
        ArmorKind::Unarmored => ArmorType::Unarmored,
        ArmorKind::Divine => ArmorType::Divine,
    }
}
