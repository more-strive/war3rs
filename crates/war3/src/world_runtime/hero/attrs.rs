//! 英雄三围属性读写与 8 项衍生属性软浮点刷新（E-0308 H3 / Q3）。

use crate::world_runtime::hero::xp::{sf_round_to_i32, MiscGameHeroConstants};
use crate::world_runtime::hero::{HeroState, PrimaryAttr, HERO_ABIL_FLAG_MANA_REGEN};
use crate::world_runtime::softfloat::{int_to_f32, soft_add, soft_div, soft_mul, soft_sub};

/// 装备/光环能力通过 `CAbility vt+0x2d4` 汇总的绿字三围加成（E-0308 Q3 `0x6f46f570`）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HeroAttrBonuses {
    pub str_bonus: i32,
    pub agi_bonus: i32,
    pub int_bonus: i32,
}

/// 8 项衍生属性计算结果（与真字节 V4 逐位 0 ULP 对拍）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct HeroDerivedBonuses {
    pub primary_attack_bonus: f32,
    pub str_max_life_bonus: f32,
    pub str_life_regen_bonus: f32,
    pub agi_defense_bonus: f32,
    pub agi_attack_speed_bonus: f32,
    pub agi_move_speed_bonus: f32,
    pub int_max_mana_bonus: f32,
    pub int_mana_regen_bonus: f32,
}

/// 英雄衍生属性应用目标（承接 `CAbilityHero` 增量差值更新）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct HeroDerivedTargets {
    pub attack_bonus: i32,
    pub life: f32,
    pub max_life: f32,
    pub life_regen: f32,
    pub defense: f32,
    pub attack_speed: f32,
    pub move_speed: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub mana_regen: f32,
}

#[inline]
fn total_str(hero: &HeroState) -> i32 {
    hero.str_base_plus_bonus + (soft_mul(int_to_f32(hero.level_0based), hero.str_plus) as i32)
}

#[inline]
fn total_agi(hero: &HeroState) -> i32 {
    hero.agi_base_plus_bonus + (soft_mul(int_to_f32(hero.level_0based), hero.agi_plus) as i32)
}

#[inline]
fn total_int(hero: &HeroState) -> i32 {
    hero.int_base_plus_bonus + (soft_mul(int_to_f32(hero.level_0based), hero.int_plus) as i32)
}

/// `GetHeroStr @ 0x6f1e29d0`（E-0308 Q3）。
#[inline]
pub fn get_hero_str(hero: &HeroState, include_bonuses: bool, bonuses: HeroAttrBonuses) -> i32 {
    let t = total_str(hero);
    if include_bonuses {
        t
    } else {
        t - bonuses.str_bonus
    }
}

/// `GetHeroAgi @ 0x6f1e27b0`（E-0308 Q3）。
#[inline]
pub fn get_hero_agi(hero: &HeroState, include_bonuses: bool, bonuses: HeroAttrBonuses) -> i32 {
    let t = total_agi(hero);
    if include_bonuses {
        t
    } else {
        t - bonuses.agi_bonus
    }
}

/// `GetHeroInt @ 0x6f1e2810`（E-0308 Q3）。
#[inline]
pub fn get_hero_int(hero: &HeroState, include_bonuses: bool, bonuses: HeroAttrBonuses) -> i32 {
    let t = total_int(hero);
    if include_bonuses {
        t
    } else {
        t - bonuses.int_bonus
    }
}

/// 计算全部 8 项衍生属性（全用 E-0250 截断软浮点，E-0308 Q3 逐位 0 ULP）。
pub fn compute_derived_bonuses(
    hero: &HeroState,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
) -> HeroDerivedBonuses {
    let s = total_str(hero);
    let a = total_agi(hero);
    let i = total_int(hero);
    let prim_total = match hero.primary_attr {
        PrimaryAttr::Str => s,
        PrimaryAttr::Int => i,
        PrimaryAttr::Agi => a,
    };

    let sf_s = int_to_f32(s);
    let sf_a = int_to_f32(a);
    let sf_i = int_to_f32(i);
    let sf_p = int_to_f32(prim_total);

    HeroDerivedBonuses {
        primary_attack_bonus: soft_mul(c.str_attack_bonus, sf_p),
        str_max_life_bonus: soft_mul(soft_mul(c.str_hit_point_bonus, sf_s), player_handicap),
        str_life_regen_bonus: soft_mul(c.str_regen_bonus, sf_s),
        agi_defense_bonus: soft_add(soft_mul(c.agi_defense_bonus, sf_a), c.agi_defense_base),
        agi_attack_speed_bonus: soft_mul(c.agi_attack_speed_bonus, sf_a),
        agi_move_speed_bonus: soft_mul(c.agi_move_bonus, sf_a),
        int_max_mana_bonus: soft_mul(c.int_mana_bonus, sf_i),
        int_mana_regen_bonus: if (hero.abil_flags & HERO_ABIL_FLAG_MANA_REGEN) != 0 {
            soft_mul(c.int_regen_bonus, sf_i)
        } else {
            0.0
        },
    }
}

/// `Unit_ModifyMaxLife @ 0x6f633000`（`permanent=false -> mode=1` 保比；`permanent=true -> mode=2` 同幅且活体 HP≥1.0）。
pub fn modify_max_life(
    cur_life: &mut f32,
    max_life: &mut f32,
    delta: f32,
    permanent: bool,
    is_dead: bool,
) {
    let d = int_to_f32(sf_round_to_i32(delta));
    if d == 0.0 {
        return;
    }
    let min_life = if is_dead { 0.0 } else { 1.0 };
    if !permanent {
        let ratio = if *max_life > 0.0 {
            soft_div(*cur_life, *max_life)
        } else {
            0.0
        };
        *max_life = soft_add(*max_life, d);
        let next = int_to_f32(sf_round_to_i32(soft_mul(ratio, *max_life)));
        *cur_life = if next < min_life { min_life } else { next };
    } else if d >= 0.0 {
        *max_life = soft_add(*max_life, d);
        *cur_life = soft_add(*cur_life, d);
    } else {
        let next = soft_add(*cur_life, d);
        *cur_life = if next < min_life { min_life } else { next };
        *max_life = soft_add(*max_life, d);
    }
}

/// `Unit_ModifyMaxMana @ 0x6f652fa0`（`mode=1` 保比；`mode=2` 同幅且钳至 ≥0.0）。
pub fn modify_max_mana(cur_mana: &mut f32, max_mana: &mut f32, delta: f32, permanent: bool) {
    let d = int_to_f32(sf_round_to_i32(delta));
    if d == 0.0 {
        return;
    }
    if !permanent {
        let ratio = if *max_mana > 0.0 {
            soft_div(*cur_mana, *max_mana)
        } else {
            0.0
        };
        *max_mana = soft_add(*max_mana, d);
        *cur_mana = int_to_f32(sf_round_to_i32(soft_mul(ratio, *max_mana)));
    } else if d >= 0.0 {
        *max_mana = soft_add(*max_mana, d);
        *cur_mana = soft_add(*cur_mana, d);
    } else {
        let next = soft_add(*cur_mana, d);
        *cur_mana = if next < 0.0 { 0.0 } else { next };
        *max_mana = soft_add(*max_mana, d);
    }
}

/// 增量差值刷新全部 8 项衍生属性（`AHer_OnLevelChange_RefreshAll @ 0x6f50cfa0`）。
pub fn refresh_all_derived(
    hero: &mut HeroState,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
    permanent_life_mana: bool,
    is_dead: bool,
    targets: &mut HeroDerivedTargets,
) {
    let next = compute_derived_bonuses(hero, c, player_handicap);
    let old = hero.derived_cache;

    targets.attack_bonus += (next.primary_attack_bonus as i32) - (old.primary_attack as i32);
    modify_max_life(
        &mut targets.life,
        &mut targets.max_life,
        soft_sub(next.str_max_life_bonus, old.str_max_life),
        permanent_life_mana,
        is_dead,
    );
    targets.life_regen = next.str_life_regen_bonus;
    targets.defense = soft_add(
        targets.defense,
        soft_sub(next.agi_defense_bonus, old.agi_defense),
    );
    let next_aspd = soft_add(
        targets.attack_speed,
        soft_sub(next.agi_attack_speed_bonus, old.agi_attack_speed),
    );
    targets.attack_speed = if (next_aspd - 1.0).abs() < 0.001 {
        1.0
    } else {
        next_aspd
    };
    targets.move_speed = soft_add(
        targets.move_speed,
        soft_sub(next.agi_move_speed_bonus, old.agi_move_speed),
    );
    modify_max_mana(
        &mut targets.mana,
        &mut targets.max_mana,
        soft_sub(next.int_max_mana_bonus, old.int_max_mana),
        permanent_life_mana,
    );
    targets.mana_regen = next.int_mana_regen_bonus;

    hero.derived_cache.primary_attack = next.primary_attack_bonus;
    hero.derived_cache.str_max_life = next.str_max_life_bonus;
    hero.derived_cache.str_life_regen = next.str_life_regen_bonus;
    hero.derived_cache.agi_defense = next.agi_defense_bonus;
    hero.derived_cache.agi_attack_speed = next.agi_attack_speed_bonus;
    hero.derived_cache.agi_move_speed = next.agi_move_speed_bonus;
    hero.derived_cache.int_max_mana = next.int_max_mana_bonus;
    hero.derived_cache.int_mana_regen = next.int_mana_regen_bonus;
}

/// `SetHeroStr @ 0x6f1f5890`（保留绿字，`permanent` 透传为 `ModifyMaxLife` 的 `mode=2/1`）。
pub fn set_hero_str(
    hero: &mut HeroState,
    val: i32,
    permanent: bool,
    bonuses: HeroAttrBonuses,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
    is_dead: bool,
    targets: &mut HeroDerivedTargets,
) {
    let cur_base = get_hero_str(hero, false, bonuses);
    let delta = val - cur_base;
    hero.str_base_plus_bonus += delta;
    refresh_all_derived(hero, c, player_handicap, permanent, is_dead, targets);
}

/// `SetHeroAgi @ 0x6f1f5720`（保留绿字，**忽略 `permanent`**，E-0308 Q3 `0x6f509f90`）。
pub fn set_hero_agi(
    hero: &mut HeroState,
    val: i32,
    _permanent: bool,
    bonuses: HeroAttrBonuses,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
    targets: &mut HeroDerivedTargets,
) {
    let cur_base = get_hero_agi(hero, false, bonuses);
    let delta = val - cur_base;
    hero.agi_base_plus_bonus += delta;
    refresh_all_derived(hero, c, player_handicap, false, false, targets);
}

/// `SetHeroInt @ 0x6f1f5780`（保留绿字，`permanent` 透传为 `ModifyMaxMana` 的 `mode=2/1`）。
pub fn set_hero_int(
    hero: &mut HeroState,
    val: i32,
    permanent: bool,
    bonuses: HeroAttrBonuses,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
    targets: &mut HeroDerivedTargets,
) {
    let cur_base = get_hero_int(hero, false, bonuses);
    let delta = val - cur_base;
    hero.int_base_plus_bonus += delta;
    refresh_all_derived(hero, c, player_handicap, permanent, false, targets);
}

/// 物品／光环绿字注入（E-0308 Q3 存储模型＋E-0309 契约 I5 物品三围侧）：
/// `[+0x94]`／`[+0xa8]`／`AGILE[+0x7c]` 存的是 `base_plus_bonuses`（SLK 初值＋
/// `SetHero*` 增量＋装备绿字，不含升级成长）——`Unit_CollectHeroBonuses` 汇总
/// 而来的三围绿字增量 `delta` 直接加到三槽，并以含绿字的三围重算 8 项衍生缓存
/// （`compute_derived_bonuses`，E-0308 V4 公式 0 ULP）。
///
/// 边界：挂载站调用 `AHer_ModifyStr/Agi/Int` 的 `permanent` 实参未证（E-0309
/// 消费注记 U-I12）——本面不产最大生命/法力 `targets`（带 targets 的显式形见
/// [`apply_attr_bonus_delta_with_targets`]）。
pub fn apply_attr_bonus_delta(
    hero: &mut HeroState,
    delta: HeroAttrBonuses,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
) {
    hero.str_base_plus_bonus = hero.str_base_plus_bonus.wrapping_add(delta.str_bonus);
    hero.agi_base_plus_bonus = hero.agi_base_plus_bonus.wrapping_add(delta.agi_bonus);
    hero.int_base_plus_bonus = hero.int_base_plus_bonus.wrapping_add(delta.int_bonus);
    // 缓存刷新走 refresh_all_derived 的逐字段写（8 项＝含绿字三围的 compute 结果）；
    // targets 为临时件丢弃（permanent/is_dead 仅决定被丢弃 targets 的刷新形态）。
    refresh_all_derived(
        hero,
        c,
        player_handicap,
        false,
        false,
        &mut HeroDerivedTargets::default(),
    );
}

/// 绿字注入的显式 targets 形：三槽增量后走 [`refresh_all_derived`]（`permanent`／
/// `is_dead` 由调用方显式给定——决定最大生命/法力的 `mode=1/2` 刷新形态）。
pub fn apply_attr_bonus_delta_with_targets(
    hero: &mut HeroState,
    delta: HeroAttrBonuses,
    permanent: bool,
    is_dead: bool,
    c: &MiscGameHeroConstants,
    player_handicap: f32,
    targets: &mut HeroDerivedTargets,
) {
    hero.str_base_plus_bonus = hero.str_base_plus_bonus.wrapping_add(delta.str_bonus);
    hero.agi_base_plus_bonus = hero.agi_base_plus_bonus.wrapping_add(delta.agi_bonus);
    hero.int_base_plus_bonus = hero.int_base_plus_bonus.wrapping_add(delta.int_bonus);
    refresh_all_derived(hero, c, player_handicap, permanent, is_dead, targets);
}
