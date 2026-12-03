//! 英雄域 20 个已证 native 的 JASS 分发桥（E-0308 H1–H6 消费）。
//!
//! 三围读写臂（`GetHeroStr/Agi/Int`、`SetHeroStr/Agi/Int`、`CachePlayerHeroData`）的
//! 绿字扣回量自 E-0309 I5 消费（2026-12-02 I2-W）起接 [`TickExecCore::hero_attr_bonuses`]
//! （`Unit_CollectHeroBonuses@0x6f46f570` 遍历读数）——此前为 `HeroAttrBonuses::default()`。
//!
//! 覆盖 20 名已证英雄 native：
//! `IsHeroUnitId`、`AddHeroXP`、`GetHeroXP`、`SetHeroXP`、`SuspendHeroXP`、
//! `GetHeroLevel`、`SetHeroLevel`、`UnitStripHeroLevel`、
//! `GetHeroStr`、`GetHeroAgi`、`GetHeroInt`、`SetHeroStr`、`SetHeroAgi`、`SetHeroInt`、
//! `GetHeroSkillPoints`、`SelectHeroSkill`、`ReviveHero`、`ReviveHeroLoc`、
//! `CachePlayerHeroData`、`SetReservedLocalHeroButtons`。
//!
//! 增补（2026-12-03 HERO-ITEM-W 消费窗）：`GetHeroProperName` 入桥——E-0308 增补一
//! `U-H1` 闭合后按六门→`0x400` 栈缓冲→串返回体（`0x6f50b550`，Storm `#501/#503`
//! 语义、罗马/十进制后缀）落码，落到 [`crate::world_runtime::hero::proper_name`]；
//! 英雄族 native 覆盖 **21/21**。称谓分配器 `0x6f26c800` 的产品入口见
//! [`TickExecCore::hero_proper_name_alloc`]（英雄创建期调用，非 native 臂）。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, UnitRecord};
use crate::world_runtime::hero::attrs::{
    get_hero_agi, get_hero_int, get_hero_str, set_hero_agi, set_hero_int, set_hero_str,
    HeroDerivedTargets,
};
use crate::world_runtime::hero::proper_name::{
    allocate_for_type, buf_to_string, format_proper_name, proper_name_gates_pass, ProperNameGates,
    HERO_PROPER_NAME_BUF,
};
use crate::world_runtime::hero::revive::{
    cache_player_hero_data, revive_hero, ReviveGateContext, ReviveTraceEvent,
};
use crate::world_runtime::hero::skills::{
    get_hero_skill_points, select_hero_skill, SkillLearnOutcome,
};
use crate::world_runtime::hero::xp::{
    add_hero_xp, get_hero_level, get_hero_xp, set_hero_level, set_hero_xp, suspend_hero_xp,
    unit_strip_hero_level, AddXpOptions,
};
use crate::world_runtime::hero::{is_hero_unit_id, HERO_FLAG_DEAD, HERO_FLAG_ILLUSION};

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).map(|s| s.value != 0).unwrap_or(false)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(b: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: if b { 1 } else { 0 },
    }
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

/// 返回型 `S` 的 null 门槽（`null→0`；`GetHeroProperName` 六门任一不过时返之）。
#[inline]
fn string_null_slot() -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: 0,
    }
}

/// native 返回串：同内容字面量→其 id；否则结构化拒（同
/// `cache_hashtable_natives::STR_RESULT` 先例；`literal_string_id` 只查不插）。
fn string_result(core: &TickExecCore, name: &str, text: &str) -> Result<Slot, NativeUnsupported> {
    core.literal_string_id(text)
        .map(|id| Slot {
            kind: slot_kind::STRING,
            value: id as i32,
        })
        .ok_or_else(|| NativeUnsupported {
            name: name.to_string(),
            what: "GetHeroProperName 结果串不在字面量表内（引擎驻留体 0x6f1da520 恒等替身；活串 id 面未建模）",
            anchor: 0x6f1e_28d0,
        })
}

/// 统一 18 名 `Hunit` 英雄 native 前置门（E-0308 Q1）：
/// 非空且存在、未移除、`is_hero_unit_id`、非幻象（`flags_5c & 0x4000_0000 == 0`）、有 `HeroState`。
#[inline]
fn is_valid_hero_unit(u: &UnitRecord) -> bool {
    !u.removed
        && is_hero_unit_id(u.unit_id as u32)
        && (u.flags_5c & HERO_FLAG_ILLUSION) == 0
        && u.hero.is_some()
}

/// 分发 20 个已证英雄 native；非本域或 `GetHeroProperName` 返回 `None` 交由外层继续分派。
pub fn try_call_hero(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        // GetHeroProperName@0x6f1e28d0 (Hunit;)S：六门（E-0308 增补一 事实一）→
        // 栈缓冲 0x400 → 串返回体 0x6f50b550（事实二：#501/#503 语义、罗马/十进制
        // 后缀、缓冲截断）→ 驻留体 0x6f1da520（恒等替身）→ 返其串。
        "GetHeroProperName" => {
            let h = int_arg(args, 0);
            let Some(u) = core.units.get(&h).filter(|u| !u.removed) else {
                return Some(Ok(string_null_slot()));
            };
            let Some(hero) = u.hero.as_ref() else {
                return Some(Ok(string_null_slot()));
            };
            let gates = ProperNameGates {
                unit_resolved: true,
                record_present: true,
                record_tag_lgal: true,
                record_20_zero: true,
                // 门 ⑤ 未建模（`UnitRecord` 无 `[u+0x33]` 种族字节；见
                // `ProperNameGates::race_byte` 注）。
                race_byte: None,
                flags_5c: u.flags_5c,
            };
            if !proper_name_gates_pass(&gates) {
                return Some(Ok(string_null_slot()));
            }
            let type_id = u.unit_id as u32;
            let names = core.hero_constants.tables.profiles.proper_names(type_id);
            let buf = format_proper_name(
                Some(names),
                hero.proper_name_idx,
                hero.proper_name_suffix,
                HERO_PROPER_NAME_BUF,
            );
            let text = buf_to_string(&buf);
            Some(string_result(core, name, &text))
        }
        "IsHeroUnitId" => {
            let id = int_arg(args, 0) as u32;
            Some(Ok(bool_slot(is_hero_unit_id(id))))
        }
        "GetHeroXP" => {
            let h = int_arg(args, 0);
            let xp = core
                .units
                .get(&h)
                .filter(|u| is_valid_hero_unit(u))
                .and_then(|u| u.hero.as_ref())
                .map(get_hero_xp)
                .unwrap_or(0);
            Some(Ok(int_slot(xp)))
        }
        "GetHeroLevel" => {
            let h = int_arg(args, 0);
            let lv = core
                .units
                .get(&h)
                .filter(|u| is_valid_hero_unit(u))
                .and_then(|u| u.hero.as_ref())
                .map(get_hero_level)
                .unwrap_or(0);
            Some(Ok(int_slot(lv)))
        }
        "GetHeroSkillPoints" => {
            let h = int_arg(args, 0);
            let sp = core
                .units
                .get(&h)
                .filter(|u| is_valid_hero_unit(u))
                .and_then(|u| u.hero.as_ref())
                .map(get_hero_skill_points)
                .unwrap_or(0);
            Some(Ok(int_slot(sp)))
        }
        "SuspendHeroXP" => {
            let h = int_arg(args, 0);
            let flag = bool_arg(args, 1);
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                if let Some(hero) = u.hero.as_mut() {
                    suspend_hero_xp(hero, flag);
                }
            }
            Some(Ok(null_slot()))
        }
        "AddHeroXP" => {
            let h = int_arg(args, 0);
            let xp = int_arg(args, 1);
            let _show_eye_candy = bool_arg(args, 2);
            let tables = &core.hero_xp_tables;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                let learned = &u.hero_learned_abilities;
                if let Some(hero) = u.hero.as_mut() {
                    let res = add_hero_xp(hero, tables, xp as f32, AddXpOptions::jass(), learned);
                    for ev in res.emitted_events {
                        core.hero_event_log.push((h, ev));
                    }
                }
            }
            Some(Ok(null_slot()))
        }
        "SetHeroXP" => {
            let h = int_arg(args, 0);
            let new_xp = int_arg(args, 1);
            let _show_eye_candy = bool_arg(args, 2);
            let tables = &core.hero_xp_tables;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                let learned = &u.hero_learned_abilities;
                if let Some(hero) = u.hero.as_mut() {
                    let res = set_hero_xp(hero, tables, new_xp, learned);
                    for ev in res.emitted_events {
                        core.hero_event_log.push((h, ev));
                    }
                }
            }
            Some(Ok(null_slot()))
        }
        "SetHeroLevel" => {
            let h = int_arg(args, 0);
            let target_lv = int_arg(args, 1);
            let _show_eye_candy = bool_arg(args, 2);
            let tables = &core.hero_xp_tables;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                let learned = &u.hero_learned_abilities;
                if let Some(hero) = u.hero.as_mut() {
                    let res = set_hero_level(hero, tables, target_lv, learned);
                    for ev in res.emitted_events {
                        core.hero_event_log.push((h, ev));
                    }
                }
            }
            Some(Ok(null_slot()))
        }
        "UnitStripHeroLevel" => {
            let h = int_arg(args, 0);
            let count = int_arg(args, 1);
            let tables = &core.hero_xp_tables;
            let skip = core.hero_constants.hero_ability_level_skip;
            let ok = if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                let learned = &mut u.hero_learned_abilities;
                if let Some(hero) = u.hero.as_mut() {
                    unit_strip_hero_level(hero, tables, count, skip, learned)
                } else {
                    false
                }
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        "GetHeroStr" => {
            let h = int_arg(args, 0);
            let inc = bool_arg(args, 1);
            // 绿字扣回量＝Unit_CollectHeroBonuses 遍历读数（E-0309 I5 接线）。
            let bonuses = core.hero_attr_bonuses(h);
            let v = core
                .units
                .get(&h)
                .filter(|u| is_valid_hero_unit(u))
                .and_then(|u| u.hero.as_ref())
                .map(|hero| get_hero_str(hero, inc, bonuses))
                .unwrap_or(0);
            Some(Ok(int_slot(v)))
        }
        "GetHeroAgi" => {
            let h = int_arg(args, 0);
            let inc = bool_arg(args, 1);
            // 绿字扣回量＝Unit_CollectHeroBonuses 遍历读数（E-0309 I5 接线）。
            let bonuses = core.hero_attr_bonuses(h);
            let v = core
                .units
                .get(&h)
                .filter(|u| is_valid_hero_unit(u))
                .and_then(|u| u.hero.as_ref())
                .map(|hero| get_hero_agi(hero, inc, bonuses))
                .unwrap_or(0);
            Some(Ok(int_slot(v)))
        }
        "GetHeroInt" => {
            let h = int_arg(args, 0);
            let inc = bool_arg(args, 1);
            // 绿字扣回量＝Unit_CollectHeroBonuses 遍历读数（E-0309 I5 接线）。
            let bonuses = core.hero_attr_bonuses(h);
            let v = core
                .units
                .get(&h)
                .filter(|u| is_valid_hero_unit(u))
                .and_then(|u| u.hero.as_ref())
                .map(|hero| get_hero_int(hero, inc, bonuses))
                .unwrap_or(0);
            Some(Ok(int_slot(v)))
        }
        "SetHeroStr" => {
            let h = int_arg(args, 0);
            let val = int_arg(args, 1);
            let perm = bool_arg(args, 2);
            let bonuses = core.hero_attr_bonuses(h);
            let constants = &core.hero_constants;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                let is_dead = (u.flags_5c & HERO_FLAG_DEAD) != 0;
                if let Some(hero) = u.hero.as_mut() {
                    let mut targets = HeroDerivedTargets::default();
                    set_hero_str(
                        hero,
                        val,
                        perm,
                        bonuses,
                        constants,
                        1.0,
                        is_dead,
                        &mut targets,
                    );
                }
            }
            Some(Ok(null_slot()))
        }
        "SetHeroAgi" => {
            let h = int_arg(args, 0);
            let val = int_arg(args, 1);
            let perm = bool_arg(args, 2);
            let bonuses = core.hero_attr_bonuses(h);
            let constants = &core.hero_constants;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                if let Some(hero) = u.hero.as_mut() {
                    let mut targets = HeroDerivedTargets::default();
                    set_hero_agi(hero, val, perm, bonuses, constants, 1.0, &mut targets);
                }
            }
            Some(Ok(null_slot()))
        }
        "SetHeroInt" => {
            let h = int_arg(args, 0);
            let val = int_arg(args, 1);
            let perm = bool_arg(args, 2);
            let bonuses = core.hero_attr_bonuses(h);
            let constants = &core.hero_constants;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                if let Some(hero) = u.hero.as_mut() {
                    let mut targets = HeroDerivedTargets::default();
                    set_hero_int(hero, val, perm, bonuses, constants, 1.0, &mut targets);
                }
            }
            Some(Ok(null_slot()))
        }
        "SelectHeroSkill" => {
            let h = int_arg(args, 0);
            let abil_id = int_arg(args, 1) as u32;
            let skip = core.hero_constants.hero_ability_level_skip;
            if let Some(u) = core.units.get_mut(&h).filter(|u| is_valid_hero_unit(u)) {
                let learned = &mut u.hero_learned_abilities;
                if let Some(hero) = u.hero.as_mut() {
                    if let SkillLearnOutcome::Learned { emitted_events, .. } =
                        select_hero_skill(hero, abil_id, skip, learned, true)
                    {
                        for ev in emitted_events {
                            core.hero_event_log.push((h, ev));
                        }
                    }
                }
            }
            Some(Ok(null_slot()))
        }
        "ReviveHero" => {
            let h = int_arg(args, 0);
            let x = real_arg(args, 1);
            let y = real_arg(args, 2);
            let do_eyecandy = bool_arg(args, 3);
            let ok = run_revive_hero(core, h, x, y, do_eyecandy);
            Some(Ok(bool_slot(ok)))
        }
        "ReviveHeroLoc" => {
            let h = int_arg(args, 0);
            let loc = int_arg(args, 1);
            let do_eyecandy = bool_arg(args, 2);
            let ok = if let Some(l) = core.locations.get(&loc).copied() {
                run_revive_hero(core, h, l.x, l.y, do_eyecandy)
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        "CachePlayerHeroData" => {
            let player_slot = int_arg(args, 0);
            let mut heroes = Vec::new();
            for (&h, u) in &core.units {
                if u.owner == player_slot && is_valid_hero_unit(u) {
                    if let Some(hero) = u.hero.as_ref() {
                        let bonuses = core.hero_attr_bonuses(h);
                        let s = get_hero_str(hero, true, bonuses);
                        let i = get_hero_int(hero, true, bonuses);
                        let a = get_hero_agi(hero, true, bonuses);
                        heroes.push((
                            h as u32,
                            u.unit_id as u32,
                            get_hero_level(hero),
                            get_hero_xp(hero),
                            s,
                            i,
                            a,
                        ));
                    }
                }
            }
            let cache = core.player_hero_caches.entry(player_slot).or_default();
            let _ = cache_player_hero_data(cache, &heroes);
            Some(Ok(null_slot()))
        }
        "SetReservedLocalHeroButtons" => {
            core.reserved_local_hero_buttons = int_arg(args, 0);
            Some(Ok(null_slot()))
        }
        _ => None,
    }
}

fn run_revive_hero(core: &mut TickExecCore, h: i32, x: f32, y: f32, do_eyecandy: bool) -> bool {
    let food_ceiling = core.hero_constants.food_ceiling;
    let Some(u) = core.units.get(&h) else {
        return false;
    };
    if !is_valid_hero_unit(u) {
        return false;
    }
    let owner = u.owner;
    let Some(hero) = u.hero.as_ref() else {
        return false;
    };
    let mut ctx = ReviveGateContext {
        unit_handle: h,
        unit_id: u.unit_id as u32,
        flags_5c: u.flags_5c,
        queued_for_revive: hero.queued_for_revive,
        unit_food_used: hero.food_used,
        player_food_used: 0,
        food_ceiling,
        max_life: hero.max_life,
        mana0: hero.mana0,
    };
    let revivable = core.player_revivable_heroes.entry(owner).or_default();
    let mut trace = Vec::new();
    let Some(outcome) = revive_hero(
        &mut ctx,
        x,
        y,
        do_eyecandy,
        revivable,
        |px, py| (px, py),
        &mut trace,
    ) else {
        return false;
    };
    if let Some(u_mut) = core.units.get_mut(&h) {
        u_mut.x = outcome.x;
        u_mut.y = outcome.y;
        u_mut.flags_5c = ctx.flags_5c;
        u_mut.states.insert(0, outcome.life);
        u_mut.states.insert(2, outcome.mana);
    }
    for ev in trace {
        if let ReviveTraceEvent::Event(code) = ev {
            core.hero_event_log.push((h, code));
        }
    }
    true
}

impl TickExecCore {
    /// 称谓分配（`HeroProperName_Allocator@0x6f26c800`）的产品入口：按 `type_id`
    /// 取名数 `n`（`≤1` 不抽随机数），经最少使用优先＋随机起点＋顺延得
    /// `count[r]<<16 | r`，整体写入 `[heroData+0xe8]`（低 16＝名下标＝
    /// `proper_name_idx`、高 16＝递增后使用次数＝`proper_name_suffix`）。
    ///
    /// 调用站：英雄创建期（引擎分配器宿主 `mgr` 与调用站属 E-0308 `U-H7` 残余；
    /// 产品面由宿主在 `CreateUnit` 后显式调用）。
    pub fn hero_proper_name_alloc(&mut self, unit: i32, rand: u32) -> Option<(u16, u16)> {
        let type_id = self.units.get(&unit)?.unit_id as u32;
        let packed = allocate_for_type(&mut self.hero_constants.tables.profiles, type_id, rand)?;
        let hero = self.units.get_mut(&unit)?.hero.as_mut()?;
        hero.proper_name_idx = packed.0;
        hero.proper_name_suffix = packed.1;
        Some(packed)
    }
}
