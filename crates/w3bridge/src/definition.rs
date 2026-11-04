//! objdata → w3sim 换算域：`UnitData`（世界单位/秒）→ `UnitDefinition`
//! （模拟每 tick 数值）。伤害 = 下限 + 骰子（模拟侧原版 PRNG 逐骰真分布）；
//! 减免（攻击×护甲类型表 + 护甲值公式）在模拟侧 impact 时刻结算。
//! 枚举映射是双 crate 同值集的桥（classify 分类位格局）。

use w3objdata::{ArmorKind, AttackKind, UnitData};
use w3sim::{ArmorType, AttackType, Def, UnitDefinition};

use crate::TICK_SECONDS;

pub(crate) fn definition(type_id: i32, data: &UnitData) -> UnitDefinition {
    let (min, max) = data.damage_range();
    let attack_micros = (f64::from(data.attack_interval) * 1_000_000.0 + 0.5) as u64;
    UnitDefinition {
        type_id,
        base: Def {
            max_hp: data.max_life.round() as u32,
            speed: data.move_speed * TICK_SECONDS,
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
        armor: data.armor,
        max_mana: data.max_mana,
        initial_mana: data.initial_mana.min(data.max_mana),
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
