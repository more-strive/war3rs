//! AI 经济/采集/建造/训练/升级/计数/费用/城镇/扩张 native 分派（AI4）。
//!
//! 真字节验收：`e0330-ai-natives-emu.txt` D01–D18。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::ai::economy as econ;
use crate::world_runtime::ai::tactical::place_building_gate;

use super::{
    bool_arg, bool_slot, current_ai_slot, handle_arg, int_arg, int_slot, null_slot, player_slot_of,
};

pub fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot: Slot = match name {
        // SetProduce (III)B：qty==0→1；循环 qty 次 AddProduce，任一失败短路返 0（D01–D03）。
        "SetProduce" => {
            let s = current_ai_slot(core);
            let qty = int_arg(args, 0);
            let unit = int_arg(args, 1);
            let town = int_arg(args, 2);
            let mut dispatched = 0i32;
            let ok = econ::set_produce(qty, || {
                // AddProduce 实际结果由世界层提供（`produce_fail_next` 注入失败点）；
                // 成功一次即记一次下发（元组＝(槽, unit, peon=0, town)，与
                // FillGuardPosts 的 AddProduce(unit,0,-1) 同形）。
                if core.ai.player(s).produce_fail_next {
                    false
                } else {
                    dispatched += 1;
                    true
                }
            });
            for _ in 0..dispatched {
                core.ai.produce_calls.push((s, unit, 0, town));
            }
            bool_slot(ok)
        }
        // SetUpgrade (I)B：派单后**恒返 false**（D04）。
        "SetUpgrade" => {
            let ok = econ::set_upgrade(|| true);
            bool_slot(ok)
        }
        // HarvestGold/HarvestWood (II)：peons<=0 早退；否则 AddHarvest(town, peons, is_gold)
        // （D05/D06）。
        "HarvestGold" | "HarvestWood" => {
            let town = int_arg(args, 0);
            let peons = int_arg(args, 1);
            let is_gold = name == "HarvestGold";
            if let Some((t, p, g)) = econ::harvest_gate(town, peons, is_gold) {
                if econ::add_harvest_town_ok(t) {
                    let s = current_ai_slot(core);
                    core.ai.player(s).harvest_flags.entry(0).or_insert(0);
                    core.ai.harvest_log.push((s, t, p, g));
                }
            }
            null_slot()
        }
        // ClearHarvestAI (): 采集位轮转 bit0→bit2、bit1→bit3（D07）。
        "ClearHarvestAI" => {
            let s = current_ai_slot(core);
            let rows = core.ai.player(s).clear_harvest_bits();
            core.ai.clear_harvest_log.extend(rows);
            null_slot()
        }
        // StopGathering (): 清 +0x2d0 bit0；城镇 0 空则登记首个活单位（世界层）。
        "StopGathering" => {
            let s = current_ai_slot(core);
            core.ai.player(s).stop_gathering();
            null_slot()
        }
        // GetUnitCount (I)I = CountQueued + tech(0x36)（D11）。
        "GetUnitCount" => {
            let s = current_ai_slot(core);
            let unit = int_arg(args, 0);
            let queued = core.ai.queued.get(&(s, unit)).copied().unwrap_or(0);
            let tech = core
                .ai
                .tech_count
                .get(&(s, unit, 0x36))
                .copied()
                .unwrap_or(0);
            int_slot(econ::unit_count(queued, tech))
        }
        // GetUnitCountDone (I)I = tech(0x30)（D12）。
        "GetUnitCountDone" => {
            let s = current_ai_slot(core);
            let unit = int_arg(args, 0);
            let tech = core
                .ai
                .tech_count
                .get(&(s, unit, 0x30))
                .copied()
                .unwrap_or(0);
            int_slot(econ::unit_count_done(tech))
        }
        // GetPlayerUnitTypeCount (Hplayer;I)I：玩家无效→0（D13）。
        "GetPlayerUnitTypeCount" => {
            let valid = player_slot_of(handle_arg(args, 0));
            let unit = int_arg(args, 1);
            let tech = valid
                .and_then(|s| core.ai.tech_count.get(&(s, unit, 0x36)).copied())
                .unwrap_or(0);
            int_slot(econ::player_unit_type_count(valid.is_some(), tech))
        }
        // GetTownUnitCount (IIB)I = CountQueued + CountTownUnits（Q3.3）。
        "GetTownUnitCount" => {
            let s = current_ai_slot(core);
            let unit = int_arg(args, 0);
            let town = int_arg(args, 1);
            let queued = core.ai.queued.get(&(s, unit)).copied().unwrap_or(0);
            let town_units = core
                .ai
                .town_unit_counts
                .get(&(s, town, unit))
                .copied()
                .unwrap_or(0);
            int_slot(econ::town_unit_count(queued, town_units))
        }
        // GetUnitGoldCost (I)I：英雄免费槽门（D08–D10）。
        "GetUnitGoldCost" => {
            let s = current_ai_slot(core);
            let unit = int_arg(args, 0) as u32;
            let free = core.ai.player(s).free_heroes;
            let gold = econ::unit_gold_cost_free(&core.ai.cost_book, free, unit);
            int_slot(gold)
        }
        // GetUnitWoodCost (I)I：同上（D08–D10）。
        "GetUnitWoodCost" => {
            let s = current_ai_slot(core);
            let unit = int_arg(args, 0) as u32;
            let free = core.ai.player(s).free_heroes;
            let wood = econ::unit_wood_cost_free(&core.ai.cost_book, free, unit);
            int_slot(wood)
        }
        // GetUnitBuildTime (I)I：英雄走祭坛复活（Q3.3）。
        "GetUnitBuildTime" => {
            let unit = int_arg(args, 0) as u32;
            let altar = bool_arg(args, 1);
            int_slot(econ::unit_build_time(&core.ai.cost_book, unit, altar))
        }
        // GetUpgradeLevel (I)I：已完成 + 在研 1（D14）。
        "GetUpgradeLevel" => {
            let id = int_arg(args, 0) as u32;
            int_slot(core.ai.upgrade_book.level(id))
        }
        // GetUpgradeGoldCost / GetUpgradeWoodCost：查 next_lvl = level+1（D14）。
        "GetUpgradeGoldCost" => {
            let id = int_arg(args, 0) as u32;
            int_slot(core.ai.upgrade_book.gold_cost(id))
        }
        "GetUpgradeWoodCost" => {
            let id = int_arg(args, 0) as u32;
            int_slot(core.ai.upgrade_book.wood_cost(id))
        }
        // TownHasHall (I)B：城镇 <= 3 且大厅存活（D15）。
        "TownHasHall" => {
            let town = int_arg(args, 0);
            if !econ::town_in_range(town) {
                bool_slot(false)
            } else {
                let s = current_ai_slot(core);
                let has = core
                    .ai
                    .player_if(s)
                    .and_then(|p| p.towns.get(&(town as usize)))
                    .and_then(|t| t.hall)
                    .is_some();
                bool_slot(has)
            }
        }
        // TownHasMine (I)B：城镇 <= 3 且主金矿存活（D16）。
        "TownHasMine" => {
            let town = int_arg(args, 0);
            if !econ::town_in_range(town) {
                bool_slot(false)
            } else {
                let s = current_ai_slot(core);
                let has = core
                    .ai
                    .player_if(s)
                    .and_then(|p| p.towns.get(&(town as usize)))
                    .and_then(|t| t.primary_mine)
                    .is_some();
                bool_slot(has)
            }
        }
        // GetMinesOwned (): 4 城 × 2 矿汇总（D17）。
        "GetMinesOwned" => int_slot(core.ai.mines_and_gold().0),
        // GetGoldOwned (): 同上金量汇总（D17）。
        "GetGoldOwned" => int_slot(core.ai.mines_and_gold().1),
        // TownWithMine (): 种族分流（D18）。
        "TownWithMine" => {
            let s = current_ai_slot(core);
            let race = core.ai.player_if(s).map_or(0, |p| p.race);
            let probes = core.ai.town_mine_probes(s);
            int_slot(econ::town_with_mine(race, &probes))
        }
        // GetNextExpansion (): 缓存 +0x19c 或 -1（U-AI1 部分；世界层评分）。
        "GetNextExpansion" => {
            let s = current_ai_slot(core);
            let v = core.ai.player_if(s).map_or(-1, |p| p.next_expansion_spot);
            int_slot(v)
        }
        // GetExpansionX / Y：无扩张返 -1（Q3.4）。
        "GetExpansionX" => int_slot(econ::expansion_xy(core.ai.expansion_spot).0),
        "GetExpansionY" => int_slot(econ::expansion_xy(core.ai.expansion_spot).1),
        // MergeUnits (IIII)B：门判定 → worker（AI8 在 tactical；此处兜门）。
        "MergeUnits" => {
            let s = current_ai_slot(core);
            let qty = int_arg(args, 0);
            let a = int_arg(args, 1);
            let b = int_arg(args, 2);
            let result = int_arg(args, 3);
            let cm = core.ai.count_merging.get(&s).copied().unwrap_or(0);
            let t_res = core
                .ai
                .tech_count
                .get(&(s, result, 0x36))
                .copied()
                .unwrap_or(0);
            let t_a = core.ai.tech_count.get(&(s, a, 0x30)).copied().unwrap_or(0);
            let t_b = core.ai.tech_count.get(&(s, b, 0x30)).copied().unwrap_or(0);
            bool_slot(
                crate::world_runtime::ai::tactical::merge_units_gate(cm, t_res, qty, t_a, t_b)
                    != crate::world_runtime::ai::MergeDecision::Insufficient,
            )
        }
        // Place-building gate helper (SetExpansion/set_campaign 面兜底)——
        // 这是 `0x6f8a06c0` 入口的 public 语义（D01）；由 AI6 正式分派在 tactical。
        _ => return None,
    };
    // `place_building_gate` 用于 tactical 面；此处保留引用避免未用警告。
    let _ = place_building_gate;
    Some(Ok(slot))
}
