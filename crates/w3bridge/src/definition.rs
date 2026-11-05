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
//!
//! **regen/攻速三键**（96 刀）：StrRegenBonus/IntRegenBonus → 每秒回复率
//! × TICK 量化进 `hp_regen`/`mana_regen`（世界回复拍消费，HP 小数余数
//! 由 sim 侧累加器保真）；AgiAttackSpeedBonus → [`attack_speed_factor`]
//! 同系数缩放冷却/攻击点/后摇。出生时三围烘焙——升级成长跟随（派生
//! 同步链）是后续刀，此前攻速/回复不随等级变

use w3jassvm::AttributeBonusesWire;
use w3objdata::{ArmorKind, AttackKind, UnitData};
use w3sim::{ArmorType, AttackType, Def, UnitClass, UnitDefinition};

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

/// 攻速系数（96 刀，AgiAttackSpeedBonus 消费）：1 + 敏捷×加成键
/// （英雄门控，非英雄恒 1.0）。冷却/攻击点/后摇**同系数**缩放——原版
/// 「攻速加成 = 动画加速」口径（**假设档**记此，待真机探针）；下限 0.2 =
/// 原版攻速加成 −80% 地板（防御坏数据的非语料护栏）
pub(crate) fn attack_speed_factor(data: &UnitData, bonuses: &AttributeBonusesWire) -> f64 {
    if data.is_hero {
        f64::max(
            1.0 + f64::from(data.hero_agi * bonuses.agi_attack_speed),
            0.2,
        )
    } else {
        1.0
    }
}

pub(crate) fn definition(
    type_id: i32,
    data: &UnitData,
    bonuses: &AttributeBonusesWire,
) -> UnitDefinition {
    let (hp_bonus, mp_bonus, armor_bonus, speed_bonus) = attribute_derived(data, bonuses);
    let (min, max) = data.damage_range();
    // BAT 随攻速系数缩短（µs 域先除后量化，div_ceil 半步纪律不变）
    let factor = attack_speed_factor(data, bonuses);
    let attack_micros = (f64::from(data.attack_interval) * 1_000_000.0 / factor + 0.5) as u64;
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
            // 分类位（targets 分类位地基刀）：与 unit_initial_state 的 VM
            // 分类同源（UnitData 单点事实源），世界侧施法闸消费
            // 暴击（本刀）：装配归 backend（abilList 查表，true_sight 同款）
            crit: None,
            class: Some(UnitClass {
                is_hero: data.is_hero,
                is_building: data.is_building,
                moves_ground: data.moves_ground,
                moves_flying: data.moves_flying,
                bits: data.classes,
            }),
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
        // 回复速率（96 刀三围率 + 本刀基值换真值；regen 拍消费）：
        // 基值 = UnitBalance 的 uhpr/umpr（探针实证 hfoo 0.25/s、DotA 图内
        // 古树 etol/unpl 3/s、英雄 mana 基线 0.01/s），regenType=none 清零
        // （hhou 实证；night/blight 时段门未接线按恒开记假设档）；英雄另加
        // 三围率（96 刀公式漏了基线——「基值 + str/int×加成」的修正）。
        // 每秒率 × TICK 量化为每 tick（ADR-0005 纪律——模拟层 tick 原生）
        hp_regen: (data.hp_regen * data.regen_type.hp_factor()
            + if data.is_hero {
                data.hero_str * bonuses.str_regen
            } else {
                0.0
            })
            * TICK_SECONDS,
        mana_regen: (data.mana_regen
            + if data.is_hero {
                data.hero_int * bonuses.int_regen
            } else {
                0.0
            })
            * TICK_SECONDS,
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
