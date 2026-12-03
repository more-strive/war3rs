//! 标志位（16 枚 `CAiPlayer+0x2d0` ＋ 5 枚 `CAiCaptain+0x6c`）、英雄回调与基础查询（AI3/AI5）。
//!
//! 真字节验收：`e0330-ai-natives-emu.txt` C01–C22、D19–D26。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::ai::captain::{AiCaptain, CaptainSide};
use crate::world_runtime::ai::player::{AiPlayerState, FLAG_BITS};
use crate::world_runtime::ai::tactical::{
    hero_id, hero_level_ai, is_towered, unit_alive, unit_invis,
};

use super::{bool_arg, bool_slot, current_ai_slot, handle_arg, int_arg, int_slot, null_slot};

/// 15 枚简单 `+0x2d0` 位开关（C01–C15）：名 → `FLAG_BITS` 下标。
const SIMPLE_FLAG_SETTERS: [(&str, usize); 15] = [
    ("SetNewHeroes", 1),
    ("SetHeroesFlee", 2),
    ("SetUnitsFlee", 3),
    ("SetGroupsFlee", 4),
    ("SetSlowChopping", 5),
    ("SetCaptainChanges", 6),
    ("GroupTimedLife", 7),
    ("SetTargetHeroes", 8),
    ("SetHeroesTakeItems", 9),
    ("SetPeonsRepair", 10),
    ("SetIgnoreInjured", 11),
    ("SetWatchMegaTargets", 12),
    ("SetRandomPaths", 16),
    ("SetDefendPlayer", 17),
    ("SetHeroesBuyItems", 18),
];

pub fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    // 15 枚简单位开关先查（含 SetTargetHeroes 的 CAiUnit 联动）。
    if let Some(&(_, bit_idx)) = SIMPLE_FLAG_SETTERS.iter().find(|(n, _)| *n == name) {
        // C17：`g_curAiThread == null` 时 SetNewHeroes 静默 no-op（不建 CAiPlayer）。
        if name == "SetNewHeroes" && core.ai.current_slot.is_none() {
            return Some(Ok(null_slot()));
        }
        let s = current_ai_slot(core);
        let bit = FLAG_BITS[bit_idx];
        let on = bool_arg(args, 0);
        core.ai.player(s).set_flag(bit, on);
        return Some(Ok(null_slot()));
    }

    let slot: Slot = match name {
        // SetReplacementCount (I)：+0x1d4（C18）；空线程 no-op（C17）。
        "SetReplacementCount" => {
            if core.ai.current_slot.is_none() {
                return Some(Ok(null_slot()));
            }
            let s = current_ai_slot(core);
            core.ai.player(s).set_replacement_count(int_arg(args, 0));
            null_slot()
        }
        // SetHeroLevels (C)：+0x40（C19）。
        "SetHeroLevels" => {
            let s = current_ai_slot(core);
            core.ai
                .player(s)
                .set_hero_levels(args.first().map_or(0, |v| v.value as u32));
            null_slot()
        }
        // SetSmartArtillery (B)：**双队长**同置 0x800（C20）。
        "SetSmartArtillery" => {
            core.ai.set_smart_artillery(bool_arg(args, 0));
            null_slot()
        }
        // DisablePathing（仅 Attack 队长 0x4000；C21）。
        "DisablePathing" => {
            core.ai.attack_captain.disable_pathing();
            null_slot()
        }
        // SetAmphibious（仅 Attack 队长 0x8000；C22）。
        "SetAmphibious" => {
            core.ai.attack_captain.set_amphibious();
            null_slot()
        }
        // SetAllianceTarget (Hunit)：+0x2a0；广播盟友槽由世界层负责。
        "SetAllianceTarget" => {
            let s = current_ai_slot(core);
            let u = handle_arg(args, 0);
            core.ai
                .player(s)
                .set_alliance_target(if u == 0 { None } else { Some(u) });
            null_slot()
        }
        // GetAllianceTarget (): 返回 +0x2a0 或 null。
        "GetAllianceTarget" => {
            let s = current_ai_slot(core);
            let h = core.ai.player(s).alliance_target.unwrap_or(0);
            super::handle_slot(h)
        }
        // GetHeroId（变形中返原始 4CC；E-0330 Q4.3）。
        "GetHeroId" => {
            let s = current_ai_slot(core);
            let p = core.ai.player(s);
            let (cur_type, morph, orig) = (p.cur_hero_fourcc, p.morph_matches, p.original_hero);
            int_slot(hero_id(cur_type, morph, orig) as i32)
        }
        // GetHeroLevelAI = lvl + 2 - pts（D26）。
        "GetHeroLevelAI" => {
            let s = current_ai_slot(core);
            let p = core.ai.player(s);
            int_slot(hero_level_ai(p.hero_level, p.unspent_skill_pts))
        }
        // UnitAlive (Hunit)：句柄有效且 [unit+0x5c]&0x100 == 0（D19）。
        "UnitAlive" => {
            let h = handle_arg(args, 0);
            let valid = h != 0 && core.units.contains_key(&h);
            let flags = core.units.get(&h).map_or(0, |r| r.flags_5c);
            bool_slot(unit_alive(valid, flags))
        }
        // UnitInvis (Hunit)：视野可见核取反（世界层供给）。
        "UnitInvis" => {
            let visible = core
                .ai
                .visibility_probe
                .get(&handle_arg(args, 0))
                .copied()
                .unwrap_or(true);
            bool_slot(unit_invis(visible))
        }
        // IsTowered (Hunit)：半径 1200 内可攻建筑 >= 2（世界层供给计数）。
        "IsTowered" => {
            let n = core
                .ai
                .tower_probe
                .get(&handle_arg(args, 0))
                .copied()
                .unwrap_or(0);
            bool_slot(is_towered(n))
        }
        // TownThreatened (): +0x164 非空（D23）。
        "TownThreatened" => {
            let s = current_ai_slot(core);
            bool_slot(core.ai.player(s).town_threatened.is_some())
        }
        // CaptainIsFull (): +0x6c bit0（D20/D21）。
        "CaptainIsFull" => bool_slot(core.ai.attack_captain.is_full()),
        // CaptainRetreating (): +0x6c bit1（D21）。
        "CaptainRetreating" => bool_slot(core.ai.attack_captain.retreating()),
        // CaptainIsEmpty (): +0xbc == 0（D20）。
        "CaptainIsEmpty" => bool_slot(core.ai.attack_captain.is_empty()),
        // CaptainGroupSize (): +0xbc（D20/D21）。
        "CaptainGroupSize" => int_slot(core.ai.attack_captain.group_size()),
        // CaptainInCombat (B)：按 attack 选队长判 +0x114/+0x120（D22）。
        "CaptainInCombat" => {
            let side = CaptainSide::from_attack_flag(bool_arg(args, 0));
            let cap = captain_for(core, side);
            bool_slot(cap.in_combat(side))
        }
        // CaptainAtGoal (): 阶段外回城判定（无真字节向量；与 go_home 同源状态）。
        "CaptainAtGoal" => bool_slot(core.ai.attack_captain.current_order == 0xD0012),
        // CaptainReadiness / CaptainReadinessHP：**等价**（忽略 mana；D24/D25）。
        "CaptainReadiness" | "CaptainReadinessHP" => {
            let c = &core.ai.attack_captain;
            int_slot(AiCaptain::readiness_hp(
                &c.unit_hp,
                &c.hero_hp,
                c.desired,
                c.group_size,
            ))
        }
        // CaptainReadinessMa：只看法力（D24）。
        "CaptainReadinessMa" => {
            let c = &core.ai.attack_captain;
            int_slot(AiCaptain::readiness_mana(&c.unit_mana, &c.hero_mana))
        }
        _ => return None,
    };
    Some(Ok(slot))
}

/// 按 side 取队长只读视图。
fn captain_for(core: &TickExecCore, side: CaptainSide) -> &AiCaptain {
    match side {
        CaptainSide::Attack => &core.ai.attack_captain,
        CaptainSide::Defense => &core.ai.defense_captain,
    }
}

/// 供测试/宿主：给玩家状态补齐英雄回调字段（AI 英雄系统事件回调接线面）。
pub fn set_hero_callback(
    p: &mut AiPlayerState,
    cur_hero_fourcc: u32,
    hero_level: i32,
    unspent_skill_pts: i32,
    morph_matches: bool,
    original_hero: u32,
) {
    p.cur_hero_fourcc = cur_hero_fourcc;
    p.hero_level = hero_level;
    p.unspent_skill_pts = unspent_skill_pts;
    p.morph_matches = morph_matches;
    p.original_hero = original_hero;
}
