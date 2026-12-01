//! 英雄技能点与学习技能（E-0308 H4 / Q4）。

use std::collections::BTreeMap;

use crate::world_runtime::hero::xp::get_hero_level;
use crate::world_runtime::hero::HeroState;

/// `EVENT_PLAYER_HERO_SKILL` (`0x8022a`, E-0308 Q4)。
pub const HERO_EVENT_PLAYER_SKILL: u32 = 0x0008_022a;
/// `EVENT_UNIT_HERO_SKILL` (`0x8024f`, E-0308 Q4)。
pub const HERO_EVENT_UNIT_SKILL: u32 = 0x0008_024f;

/// 巫妖冰甲旧码别名 `'AUfa'` (`0x41556661`) → `'AUfu'` (`0x41556675`)（E-0308 Q4 `0x6f50bd70`）。
pub const HERO_SKILL_ALIAS_AUFA: u32 = 0x4155_6661;
pub const HERO_SKILL_TARGET_AUFU: u32 = 0x4155_6675;

/// `SelectHeroSkill` 执行结果（对应 `0x6f50bd70` 各分支与诊断码）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillLearnOutcome {
    /// 成功学习或升级。
    Learned {
        resolved_ability_id: u32,
        new_level: u32,
        emitted_events: Vec<u32>,
    },
    /// 无可用技能点（`0x6f50a7e0(code=0)`）。
    NoSkillPoints,
    /// `ability_id == 0`（`0x6f50a7e0(code=2)`）。
    ZeroAbilityId,
    /// 不在英雄 5 槽可学列表中（`0x6f50a7e0(code=1)`）。
    UnknownAbility,
    /// 已达最大等级或等级/科技前置未满足（静默返回）。
    Blocked,
}

/// `GetHeroSkillPoints @ 0x6f1e2970`。
#[inline]
pub fn get_hero_skill_points(hero: &HeroState) -> i32 {
    hero.skill_points
}

/// `AHer_GetSkillReqHeroLevel @ 0x6f50c880`：
/// `req_hero_level(slot, cur_abil_level_0based) = req_level + (level_skip ?: default_level_skip) * cur_abil_level_0based`。
#[inline]
pub fn get_skill_req_hero_level(
    hero: &HeroState,
    slot_idx: usize,
    cur_abil_level_0based: u32,
    default_level_skip: u32,
) -> u32 {
    let slot = hero.ability_slots[slot_idx];
    let skip = if slot.level_skip != 0 {
        slot.level_skip
    } else {
        default_level_skip
    };
    slot.req_level
        .saturating_add(skip.saturating_mul(cur_abil_level_0based))
}

/// `AHer_CanLearnSkill @ 0x6f50b5e0`（科技前置由宿主布尔 `tech_unlocked` 显式供给）。
pub fn can_learn_skill(
    hero: &HeroState,
    slot_idx: usize,
    default_level_skip: u32,
    learned_abilities: &BTreeMap<u32, u32>,
    tech_unlocked: bool,
) -> bool {
    if !tech_unlocked {
        return false;
    }
    let slot = hero.ability_slots[slot_idx];
    if slot.ability_id == 0 {
        return false;
    }
    let cur_lv = learned_abilities
        .get(&slot.ability_id)
        .copied()
        .unwrap_or(0);
    if cur_lv >= slot.max_level {
        return false;
    }
    let hero_lv = get_hero_level(hero).max(0) as u32;
    let req = get_skill_req_hero_level(hero, slot_idx, cur_lv, default_level_skip);
    hero_lv >= req
}

/// `SelectHeroSkill @ 0x6f1f3cb0` → `0x6f66ee80` → `AHer_LearnSkill @ 0x6f50bd70`（E-0308 H4）。
pub fn select_hero_skill(
    hero: &mut HeroState,
    ability_id: u32,
    default_level_skip: u32,
    learned_abilities: &mut BTreeMap<u32, u32>,
    tech_unlocked: bool,
) -> SkillLearnOutcome {
    if ability_id == 0 {
        return SkillLearnOutcome::ZeroAbilityId;
    }
    if hero.skill_points <= 0 {
        return SkillLearnOutcome::NoSkillPoints;
    }

    // 5 槽匹配（含 'AUfa' -> 'AUfu' 别名）
    let mut matched_slot: Option<usize> = None;
    for (idx, slot) in hero.ability_slots.iter().enumerate() {
        if slot.ability_id == 0 {
            continue;
        }
        if slot.ability_id == ability_id
            || (ability_id == HERO_SKILL_ALIAS_AUFA && slot.ability_id == HERO_SKILL_TARGET_AUFU)
        {
            matched_slot = Some(idx);
            break;
        }
    }
    let Some(slot_idx) = matched_slot else {
        return SkillLearnOutcome::UnknownAbility;
    };

    if !can_learn_skill(
        hero,
        slot_idx,
        default_level_skip,
        learned_abilities,
        tech_unlocked,
    ) {
        return SkillLearnOutcome::Blocked;
    }

    let resolved_id = hero.ability_slots[slot_idx].ability_id;
    let new_lv = learned_abilities.get(&resolved_id).copied().unwrap_or(0) + 1;
    learned_abilities.insert(resolved_id, new_lv);
    hero.skill_points -= 1;

    SkillLearnOutcome::Learned {
        resolved_ability_id: resolved_id,
        new_level: new_lv,
        emitted_events: vec![HERO_EVENT_PLAYER_SKILL, HERO_EVENT_UNIT_SKILL],
    }
}
