//! 英雄经验表、升级与降级（E-0308 H2 / Q2）。

use std::collections::BTreeMap;

use crate::world_runtime::hero::skills::get_skill_req_hero_level;
use crate::world_runtime::hero::tables::DomainTables;
use crate::world_runtime::hero::HeroState;
use crate::world_runtime::softfloat::{int_to_f32, soft_add, soft_div, soft_mul, soft_sub};

/// `EVENT_PLAYER_HERO_LEVEL` (`0x80229`, E-0308 Q2)。
pub const HERO_EVENT_PLAYER_LEVEL: u32 = 0x0008_0229;
/// `EVENT_UNIT_HERO_LEVEL` (`0x8024e`, E-0308 Q2)。
pub const HERO_EVENT_UNIT_LEVEL: u32 = 0x0008_024e;

/// `FUN_6f054060` 软浮点四舍五入（`floor(x + 0.5)` 截断语义，E-0308 Q2/Q3）。
#[inline]
pub fn sf_round_to_i32(x: f32) -> i32 {
    if x >= 0.0 {
        soft_add(x, 0.5) as i32
    } else {
        let f = soft_sub(x, 0.5);
        f as i32
    }
}

/// `Units\MiscGame.txt`（支持 `war3mapMisc.txt` 覆盖）中的英雄常量集（E-0308 Q2/Q3/Q4）。
#[derive(Debug, Clone, PartialEq)]
pub struct MiscGameHeroConstants {
    pub max_hero_level: usize,
    pub max_unit_level: usize,
    pub need_hero_xp: Vec<i32>,
    pub need_hero_xp_formula_a: f32,
    pub need_hero_xp_formula_b: f32,
    pub need_hero_xp_formula_c: f32,
    pub grant_hero_xp: Vec<i32>,
    pub grant_hero_xp_formula_a: f32,
    pub grant_hero_xp_formula_b: f32,
    pub grant_hero_xp_formula_c: f32,
    pub hero_factor_xp: Vec<i32>,
    pub grant_normal_xp: Vec<i32>,
    pub grant_normal_xp_formula_a: f32,
    pub grant_normal_xp_formula_b: f32,
    pub grant_normal_xp_formula_c: f32,
    pub str_attack_bonus: f32,
    pub str_hit_point_bonus: f32,
    pub str_regen_bonus: f32,
    pub agi_defense_bonus: f32,
    pub agi_defense_base: f32,
    pub agi_attack_speed_bonus: f32,
    pub agi_move_bonus: f32,
    pub int_mana_bonus: f32,
    pub int_regen_bonus: f32,
    pub hero_ability_level_skip: u32,
    pub food_ceiling: i32,
    /// 域表容器（E-0308 增补二 H12 Profile 缓存／H9 `xpFactor` 取值面；E-0309
    /// `CItemDB` 与商店实例）。承载于本常量集内部的理由见
    /// [`crate::world_runtime::hero::tables`] 模块头注（`tick_exec.rs` 零触碰约束）。
    pub tables: DomainTables,
}

impl Default for MiscGameHeroConstants {
    /// War3Patch.mpq 生效 `Units\MiscGame.txt` 的默认常量值（E-0308 Q2/Q3/Q4/Q5）。
    fn default() -> Self {
        Self {
            max_hero_level: 10,
            max_unit_level: 20,
            need_hero_xp: vec![200],
            need_hero_xp_formula_a: 1.0,
            need_hero_xp_formula_b: 100.0,
            need_hero_xp_formula_c: 0.0,
            grant_hero_xp: vec![100, 120, 160, 220, 300],
            grant_hero_xp_formula_a: 1.0,
            grant_hero_xp_formula_b: 0.0,
            grant_hero_xp_formula_c: 100.0,
            hero_factor_xp: vec![80, 70, 60, 50, 0],
            grant_normal_xp: vec![25],
            grant_normal_xp_formula_a: 1.0,
            grant_normal_xp_formula_b: 5.0,
            grant_normal_xp_formula_c: 5.0,
            str_attack_bonus: 1.0,
            str_hit_point_bonus: 25.0,
            str_regen_bonus: 0.05,
            agi_defense_bonus: 0.30,
            agi_defense_base: -2.0,
            agi_attack_speed_bonus: 0.02,
            agi_move_bonus: 0.0,
            int_mana_bonus: 15.0,
            int_regen_bonus: 0.05,
            hero_ability_level_skip: 2,
            food_ceiling: 100,
            tables: DomainTables::new(),
        }
    }
}

impl MiscGameHeroConstants {
    /// 解析 `Units\MiscGame.txt` 并叠加可选的 `war3mapMisc.txt`（覆盖优先，E-0308 Q2）。
    pub fn parse_misc_text(base_text: &str, map_override: Option<&str>) -> Self {
        let mut out = Self::default();
        out.apply_ini_text(base_text);
        if let Some(ov) = map_override {
            out.apply_ini_text(ov);
        }
        out
    }

    fn apply_ini_text(&mut self, text: &str) {
        let mut in_misc = false;
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_misc = line[1..line.len() - 1].eq_ignore_ascii_case("Misc");
                continue;
            }
            if !in_misc {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            let parse_i32_list = |s: &str| -> Vec<i32> {
                s.split(',')
                    .filter_map(|p| p.trim().parse::<i32>().ok())
                    .collect()
            };
            if key.eq_ignore_ascii_case("MaxHeroLevel") {
                if let Ok(n) = val.parse::<usize>() {
                    if n >= 1 {
                        self.max_hero_level = n;
                    }
                }
            } else if key.eq_ignore_ascii_case("MaxUnitLevel") {
                if let Ok(n) = val.parse::<usize>() {
                    if n >= 1 {
                        self.max_unit_level = n;
                    }
                }
            } else if key.eq_ignore_ascii_case("NeedHeroXP") {
                let list = parse_i32_list(val);
                if !list.is_empty() {
                    self.need_hero_xp = list;
                }
            } else if key.eq_ignore_ascii_case("NeedHeroXPFormulaA") {
                if let Ok(f) = val.parse::<f32>() {
                    self.need_hero_xp_formula_a = f;
                }
            } else if key.eq_ignore_ascii_case("NeedHeroXPFormulaB") {
                if let Ok(f) = val.parse::<f32>() {
                    self.need_hero_xp_formula_b = f;
                }
            } else if key.eq_ignore_ascii_case("NeedHeroXPFormulaC") {
                if let Ok(f) = val.parse::<f32>() {
                    self.need_hero_xp_formula_c = f;
                }
            } else if key.eq_ignore_ascii_case("GrantHeroXP") {
                let list = parse_i32_list(val);
                if !list.is_empty() {
                    self.grant_hero_xp = list;
                }
            } else if key.eq_ignore_ascii_case("GrantHeroXPFormulaA") {
                if let Ok(f) = val.parse::<f32>() {
                    self.grant_hero_xp_formula_a = f;
                }
            } else if key.eq_ignore_ascii_case("GrantHeroXPFormulaB") {
                if let Ok(f) = val.parse::<f32>() {
                    self.grant_hero_xp_formula_b = f;
                }
            } else if key.eq_ignore_ascii_case("GrantHeroXPFormulaC") {
                if let Ok(f) = val.parse::<f32>() {
                    self.grant_hero_xp_formula_c = f;
                }
            } else if key.eq_ignore_ascii_case("HeroFactorXP") {
                let list = parse_i32_list(val);
                if !list.is_empty() {
                    self.hero_factor_xp = list;
                }
            } else if key.eq_ignore_ascii_case("GrantNormalXP") {
                let list = parse_i32_list(val);
                if !list.is_empty() {
                    self.grant_normal_xp = list;
                }
            } else if key.eq_ignore_ascii_case("GrantNormalXPFormulaA") {
                if let Ok(f) = val.parse::<f32>() {
                    self.grant_normal_xp_formula_a = f;
                }
            } else if key.eq_ignore_ascii_case("GrantNormalXPFormulaB") {
                if let Ok(f) = val.parse::<f32>() {
                    self.grant_normal_xp_formula_b = f;
                }
            } else if key.eq_ignore_ascii_case("GrantNormalXPFormulaC") {
                if let Ok(f) = val.parse::<f32>() {
                    self.grant_normal_xp_formula_c = f;
                }
            } else if key.eq_ignore_ascii_case("StrAttackBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.str_attack_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("StrHitPointBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.str_hit_point_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("StrRegenBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.str_regen_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("AgiDefenseBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.agi_defense_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("AgiDefenseBase") {
                if let Ok(f) = val.parse::<f32>() {
                    self.agi_defense_base = f;
                }
            } else if key.eq_ignore_ascii_case("AgiAttackSpeedBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.agi_attack_speed_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("AgiMoveBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.agi_move_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("IntManaBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.int_mana_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("IntRegenBonus") {
                if let Ok(f) = val.parse::<f32>() {
                    self.int_regen_bonus = f;
                }
            } else if key.eq_ignore_ascii_case("HeroAbilityLevelSkip") {
                if let Ok(n) = val.parse::<u32>() {
                    self.hero_ability_level_skip = n;
                }
            } else if key.eq_ignore_ascii_case("FoodCeiling") {
                if let Ok(n) = val.parse::<i32>() {
                    self.food_ceiling = n;
                }
            }
        }
    }
}

/// 英雄/普通单位 XP 阈值与系数表（`MiscInit_XPTables @ 0x6f02adb0`，E-0308 Q2）。
#[derive(Debug, Clone, PartialEq)]
pub struct HeroXpTables {
    pub max_hero_level: usize,
    pub max_unit_level: usize,
    pub need_hero_xp: Vec<i32>,
    pub grant_hero_xp: Vec<i32>,
    pub hero_factor_xp: Vec<f32>,
    pub grant_normal_xp: Vec<i32>,
}

impl Default for HeroXpTables {
    fn default() -> Self {
        Self::from_constants(&MiscGameHeroConstants::default())
    }
}

impl HeroXpTables {
    /// 用 E-0250 软浮点截断原语构建四张 XP 表（与真字节 V2 逐位一致）。
    pub fn from_constants(c: &MiscGameHeroConstants) -> Self {
        let max_h = c.max_hero_level.max(1);
        let max_u = c.max_unit_level.max(1);

        // 1) NeedHeroXP: x = i + 2; 末项覆写为倒数第二项
        let mut need_hero_xp = vec![0_i32; max_h];
        let k_need = c.need_hero_xp.len().min(max_h);
        for i in 0..k_need {
            need_hero_xp[i] = c.need_hero_xp[i];
        }
        let mut prev = int_to_f32(if k_need > 0 {
            need_hero_xp[k_need - 1]
        } else {
            0
        });
        for i in k_need..max_h {
            let term_a = soft_mul(c.need_hero_xp_formula_a, prev);
            let term_b = soft_mul(c.need_hero_xp_formula_b, int_to_f32((i + 2) as i32));
            prev = soft_add(soft_add(term_a, term_b), c.need_hero_xp_formula_c);
            need_hero_xp[i] = prev as i32;
        }
        if max_h > 1 {
            need_hero_xp[max_h - 1] = need_hero_xp[max_h - 2];
        }

        // 2) GrantHeroXP: x = i + 1
        let mut grant_hero_xp = vec![0_i32; max_h];
        let k_grant = c.grant_hero_xp.len().min(max_h);
        for i in 0..k_grant {
            grant_hero_xp[i] = c.grant_hero_xp[i];
        }
        let mut prev_g = int_to_f32(if k_grant > 0 {
            grant_hero_xp[k_grant - 1]
        } else {
            0
        });
        for i in k_grant..max_h {
            let term_a = soft_mul(c.grant_hero_xp_formula_a, prev_g);
            let term_b = soft_mul(c.grant_hero_xp_formula_b, int_to_f32((i + 1) as i32));
            prev_g = soft_add(soft_add(term_a, term_b), c.grant_hero_xp_formula_c);
            grant_hero_xp[i] = prev_g as i32;
        }

        // 3) HeroFactorXP: 除以 100.0f，超出项复制最后一项
        let mut hero_factor_xp = vec![0.0_f32; max_h];
        let k_fac = c.hero_factor_xp.len().min(max_h);
        let hundred = int_to_f32(100);
        for i in 0..k_fac {
            hero_factor_xp[i] = soft_div(int_to_f32(c.hero_factor_xp[i]), hundred);
        }
        let last_fac = if k_fac > 0 {
            hero_factor_xp[k_fac - 1]
        } else {
            0.0
        };
        for item in hero_factor_xp.iter_mut().skip(k_fac) {
            *item = last_fac;
        }

        // 4) GrantNormalXP: x = i + 1
        let mut grant_normal_xp = vec![0_i32; max_u];
        let k_norm = c.grant_normal_xp.len().min(max_u);
        for i in 0..k_norm {
            grant_normal_xp[i] = c.grant_normal_xp[i];
        }
        let mut prev_n = int_to_f32(if k_norm > 0 {
            grant_normal_xp[k_norm - 1]
        } else {
            0
        });
        for i in k_norm..max_u {
            let term_a = soft_mul(c.grant_normal_xp_formula_a, prev_n);
            let term_b = soft_mul(c.grant_normal_xp_formula_b, int_to_f32((i + 1) as i32));
            prev_n = soft_add(soft_add(term_a, term_b), c.grant_normal_xp_formula_c);
            grant_normal_xp[i] = prev_n as i32;
        }

        Self {
            max_hero_level: max_h,
            max_unit_level: max_u,
            need_hero_xp,
            grant_hero_xp,
            hero_factor_xp,
            grant_normal_xp,
        }
    }
}

/// `AHer_GetLevelNeedXP @ 0x6f50b460`：`idx = clamp(arg - 1, 0, MaxHeroLevel - 1)`。
#[inline]
pub fn get_level_need_xp(tables: &HeroXpTables, arg: i32) -> i32 {
    let max_idx = tables.need_hero_xp.len().saturating_sub(1) as i32;
    let idx = (arg - 1).clamp(0, max_idx) as usize;
    tables.need_hero_xp[idx]
}

/// `AddHeroXP` 通道选项（E-0308 Q2：`JASS` 通道三旗为 0）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct AddXpOptions {
    pub apply_player_xp_rate: bool,
    pub player_xp_rate: f32,
    pub apply_creep_factor: bool,
}

impl AddXpOptions {
    pub const fn jass() -> Self {
        Self {
            apply_player_xp_rate: false,
            player_xp_rate: 1.0,
            apply_creep_factor: false,
        }
    }
}

/// `AddHeroXP` 返回的副作用记录。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AddXpResult {
    pub leveled_up: bool,
    pub levels_gained: i32,
    pub emitted_events: Vec<u32>,
}

#[inline]
pub fn get_hero_xp(hero: &HeroState) -> i32 {
    hero.xp
}

#[inline]
pub fn get_hero_level(hero: &HeroState) -> i32 {
    hero.level_0based + 1
}

#[inline]
pub fn suspend_hero_xp(hero: &mut HeroState, flag: bool) {
    hero.suspend_xp = flag;
}

/// `AHer_AddHeroXP @ 0x6f50a9d0`（E-0308 H2/Q2）。
pub fn add_hero_xp(
    hero: &mut HeroState,
    tables: &HeroXpTables,
    raw_xp: f32,
    opts: AddXpOptions,
    learned_abilities: &BTreeMap<u32, u32>,
) -> AddXpResult {
    let mut res = AddXpResult::default();
    if raw_xp <= 0.0 || hero.suspend_xp {
        return res;
    }

    let mut xp = raw_xp;
    if opts.apply_player_xp_rate {
        xp = soft_mul(xp, opts.player_xp_rate);
    }

    let max_lv0 = (tables.max_hero_level as i32) - 1;
    if !opts.apply_creep_factor {
        hero.xp = hero.xp.saturating_add(sf_round_to_i32(xp));
    } else {
        // 野怪跨级折算循环（真字节 V3 对拍）
        let mut rem = xp;
        let mut cur_xp_f = int_to_f32(hero.xp);
        let mut lv0 = hero.level_0based;
        while rem > 0.0 && lv0 < max_lv0 {
            let fac = tables.hero_factor_xp[lv0.clamp(0, max_lv0) as usize];
            if fac <= 0.0 {
                break;
            }
            let need = int_to_f32(get_level_need_xp(tables, lv0 + 1));
            let gained = soft_mul(rem, fac);
            let next_xp = soft_add(cur_xp_f, gained);
            if next_xp >= need {
                let to_next = soft_sub(need, cur_xp_f);
                let consumed = soft_div(to_next, fac);
                rem = soft_sub(rem, consumed);
                cur_xp_f = need;
                lv0 += 1;
            } else {
                cur_xp_f = next_xp;
                rem = 0.0;
            }
        }
        hero.xp = sf_round_to_i32(cur_xp_f);
    }

    // 升级循环
    let mut gained_levels = 0_i32;
    while hero.level_0based < max_lv0 && hero.xp >= get_level_need_xp(tables, hero.level_0based + 1)
    {
        hero.level_0based += 1;
        hero.skill_points += 1;
        gained_levels += 1;
    }

    // 满级 XP 封顶
    if hero.level_0based >= max_lv0 {
        hero.xp = get_level_need_xp(tables, hero.level_0based + 1);
    }

    if gained_levels > 0 {
        // 技能点上限截断（仅当英雄配置了可学技能槽时执行，空槽表时保持不归零）
        let max_spendable: i32 = hero
            .ability_slots
            .iter()
            .filter(|s| s.ability_id != 0)
            .map(|s| {
                let cur = learned_abilities.get(&s.ability_id).copied().unwrap_or(0);
                s.max_level.saturating_sub(cur) as i32
            })
            .sum();
        if hero.ability_slots.iter().any(|s| s.ability_id != 0) && hero.skill_points > max_spendable
        {
            hero.skill_points = max_spendable;
        }
        res.leveled_up = true;
        res.levels_gained = gained_levels;
        res.emitted_events = vec![HERO_EVENT_PLAYER_LEVEL, HERO_EVENT_UNIT_LEVEL];
    }

    res
}

/// `SetHeroXP @ 0x6f1f58f0`（只升不降，E-0308 Q2）。
pub fn set_hero_xp(
    hero: &mut HeroState,
    tables: &HeroXpTables,
    new_xp: i32,
    learned_abilities: &BTreeMap<u32, u32>,
) -> AddXpResult {
    let diff = new_xp - hero.xp;
    if diff <= 0 {
        return AddXpResult::default();
    }
    add_hero_xp(
        hero,
        tables,
        int_to_f32(diff),
        AddXpOptions::jass(),
        learned_abilities,
    )
}

/// `SetHeroLevel @ 0x6f1f57e0`（含 Lv1 0 XP 传 `target=1` 升 Lv2 200 XP 原版怪癖，E-0308 Q2）。
pub fn set_hero_level(
    hero: &mut HeroState,
    tables: &HeroXpTables,
    target_level: i32,
    learned_abilities: &BTreeMap<u32, u32>,
) -> AddXpResult {
    let cur_lv = get_hero_level(hero);
    if target_level < 1 || cur_lv > target_level {
        return AddXpResult::default();
    }
    let diff = get_level_need_xp(tables, target_level - 1) - hero.xp;
    if diff <= 0 {
        return AddXpResult::default();
    }
    add_hero_xp(
        hero,
        tables,
        int_to_f32(diff),
        AddXpOptions::jass(),
        learned_abilities,
    )
}

/// `UnitStripHeroLevel @ 0x6f1fb370` → `0x6f50df50` → `0x6f50dd30`（4 步降级与技能回收，E-0308 Q2）。
pub fn unit_strip_hero_level(
    hero: &mut HeroState,
    tables: &HeroXpTables,
    how_many_levels: i32,
    default_level_skip: u32,
    learned_abilities: &mut BTreeMap<u32, u32>,
) -> bool {
    if how_many_levels <= 0 || (hero.level_0based == 0 && hero.skill_points == 0) {
        return false;
    }
    let n = how_many_levels.min(hero.level_0based + 1);
    let mut stripped_any_level = false;
    for _ in 0..n {
        if !strip_one_level(hero, tables, default_level_skip, learned_abilities) {
            break;
        }
        stripped_any_level = true;
    }
    stripped_any_level
}

fn strip_one_level(
    hero: &mut HeroState,
    tables: &HeroXpTables,
    default_level_skip: u32,
    learned_abilities: &mut BTreeMap<u32, u32>,
) -> bool {
    if hero.level_0based == 0 {
        hero.xp = 0;
        return false;
    }
    hero.level_0based -= 1;
    let new_lv = (hero.level_0based + 1) as u32;

    // 步骤 3：遍历 5 技能槽，退级直到 req(slot, lv-1) <= new_lv
    let mut stripped_skill = false;
    for slot_idx in 0..5 {
        let abil_id = hero.ability_slots[slot_idx].ability_id;
        if abil_id == 0 {
            continue;
        }
        let Some(&cur_lv) = learned_abilities.get(&abil_id) else {
            continue;
        };
        let mut lv = cur_lv;
        while lv > 0
            && get_skill_req_hero_level(hero, slot_idx, lv - 1, default_level_skip) > new_lv
        {
            lv -= 1;
            stripped_skill = true;
        }
        if lv == 0 {
            learned_abilities.remove(&abil_id);
        } else if lv != cur_lv {
            learned_abilities.insert(abil_id, lv);
        }
    }

    // 步骤 4：若无技能因门槛退级，则优先扣 1 点未用技能点，否则降当前等级最高的首个已学技能
    if !stripped_skill {
        if hero.skill_points > 0 {
            hero.skill_points -= 1;
        } else {
            let mut best_slot: Option<(u32, u32)> = None;
            for slot in &hero.ability_slots {
                if slot.ability_id == 0 {
                    continue;
                }
                if let Some(&lv) = learned_abilities.get(&slot.ability_id) {
                    if lv > 0 && best_slot.map_or(true, |(_, best_lv)| lv > best_lv) {
                        best_slot = Some((slot.ability_id, lv));
                    }
                }
            }
            if let Some((abil_id, lv)) = best_slot {
                if lv <= 1 {
                    learned_abilities.remove(&abil_id);
                } else {
                    learned_abilities.insert(abil_id, lv - 1);
                }
            }
        }
    }

    // 步骤 5：重置 XP（不发射 HERO_LEVEL 事件）
    hero.xp = if hero.level_0based == 0 {
        0
    } else {
        get_level_need_xp(tables, hero.level_0based)
    };
    true
}
