//! 出生组装域：对象目录 → [`UnitInitialState`]（出生态/技能册/点值/
//! 静态货架种子）与攻击时序画像——spawn 消费的纯组装面（180 刀自
//! backend.rs 按职责拆出，§4.1 体量门禁）。

use w3jassvm::{AttributeBonusesWire, HeroSeed, UnitClassification, UnitInitialState};
use w3objdata::{id_lookup, UnitData};
use w3sim::AttackProfile;

use crate::definition::{attack_speed_factor, attribute_derived};
use crate::{PROJECTILE_SPEED_PER_TICK, TICK_SECONDS};

use super::WorldBackend;

/// 攻击时序画像组装（spawn 与成长换装共用）：攻击点/后摇 µs ÷ 攻速
/// 系数 → tick 量化（ADR-0005 同纪律：+0.5 舍入到 µs 再 div_ceil 半步）；
/// 远程挂弹道速度（Profile 段 Missilespeed 真值，hrif 1900/Hamg 900 语料
/// 锁；远程无键 → 引擎默认 1000 u/s 常量兜底假设档）。攻速系数（96 刀）
/// 同系数作用在攻击点/后摇——原版「动画加速」口径
pub(crate) fn attack_profile_for(data: &UnitData, bonuses: &AttributeBonusesWire) -> AttackProfile {
    let factor = attack_speed_factor(data, bonuses);
    let ap_micros = ((f64::from(data.attack_point) * 1_000_000.0) / factor + 0.5) as u64;
    let bs_micros = ((f64::from(data.backswing) * 1_000_000.0) / factor + 0.5) as u64;
    let projectile = if data.is_ranged {
        Some(
            data.projectile_speed
                .map_or(PROJECTILE_SPEED_PER_TICK, |v| v * TICK_SECONDS),
        )
    } else {
        None
    };
    AttackProfile {
        attack_point: ap_micros.div_ceil(50_000).min(u64::from(u32::MAX)) as u32,
        projectile,
        backswing_ticks: bs_micros.div_ceil(50_000).min(u64::from(u32::MAX)) as u32,
    }
}

impl WorldBackend {
    /// [`w3jassvm::SimBackend::unit_initial_state`] 的主体（trait 块一行
    /// 转发，见 backend.rs「一 type 一 trait 一 impl 块」约束）
    pub(crate) fn initial_state(&self, typeid: i32) -> Option<UnitInitialState> {
        let data = id_lookup(&self.units.units, &typeid.to_be_bytes())?;
        // 三围换算同点（与世界侧 definition 同式，防两侧漂移）：
        // MAX_LIFE/MAX_MANA 的 VM 读数包含加成
        let (hp_bonus, mp_bonus, _, _) = attribute_derived(data, &self.attr_bonuses);
        Some(UnitInitialState {
            // 三处目录/侧表查表走跨源机器（id_lookup——脚本/wire 小写 id
            // 对 "Hpal" 怪癖族目录键的 casing 回退，306 余量·另刀）
            native_abilities: id_lookup(&self.unit_abilities, &typeid.to_be_bytes())
                .map(|v| v.iter().map(|a| u32::from_be_bytes(*a) as i32).collect())
                .unwrap_or_default(),
            max_life: data.max_life.round() + hp_bonus as f32,
            max_mana: data.max_mana + mp_bonus as f32,
            initial_mana: data.initial_mana.min(data.max_mana) + mp_bonus as f32,
            class: UnitClassification {
                is_hero: data.is_hero,
                is_building: data.is_building,
                moves_ground: data.moves_ground,
                moves_flying: data.moves_flying,
                // 武器三态组装（172 刀半边的桥侧收口——d5ac6b9 落了结构与
                // objdata 列；此前字面量缺字段编不过，非可选拆分）
                attacks_melee: data.attacks_melee,
                attacks_ranged: data.attacks_ranged,
                // 武器目标位（targs 列 × weapsOn 门控已在 objdata 折算——
                // 桥直取真值，门控逻辑不在此层重复）
                attacks_flying: data.attacks_flying(),
                attacks_ground: data.attacks_ground(),
                // bit 布局与 objdata::units::CLASS_* 同值对应（1<<UNIT_TYPE 码）
                classes: data.classes,
            },
            point_value: data.point_value,
            // 静态货架出生种子（180 刀）：useu（Sellunits）数据侧目录
            // （157 刀 UnitCatalog.sales 的首个引擎消费）。数量 (1,1)
            // 假设档——SellLists 无数量列，DotA 语境英雄全图唯一
            stock_units: id_lookup(&self.units.sales, &typeid.to_be_bytes())
                .map(|s| {
                    s.units
                        .iter()
                        .map(|&u| (u32::from_be_bytes(u) as i32, 1, 1))
                        .collect()
                })
                .unwrap_or_default(),
            // 三围种子（3.5 提交 3）：基值四舍五入整型（GetHeroStr 读数）、
            // 成长 unreal 原值（VM 侧小数累加器保精）
            hero: data.is_hero.then_some(HeroSeed {
                str: data.hero_str.round() as i32,
                agi: data.hero_agi.round() as i32,
                int: data.hero_int.round() as i32,
                str_growth: data.hero_str_growth,
                agi_growth: data.hero_agi_growth,
                int_growth: data.hero_int_growth,
            }),
        })
    }
}
