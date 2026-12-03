//! M4 科技升级 4 名（E-0328 §5.1＋在档 E-0256 §七伪码；入口 VA 取静态摘要 §1
//! 名表；状态体＝[`crate::world_runtime::misc_ui_flow::tech_upgrade`]）。
//!
//! 已研究等级的单一真相＝`TickExecCore.tech_levels`（`GetPlayerTechResearched`
//! 读侧同表）；计数体＝`FUN_6f215f40` 递归（节点 `[+0x28]`＝已研究等级，依赖表/
//! 第二族走宿主注入的 `typed_children`/`typed_second_family`）。

use super::{bool_arg, handle_arg, int_arg, int_slot, null_slot, player_slot};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::misc_ui_flow::tech_upgrade::tech_count_flags;

pub(super) fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        // 0x6f1da190：玩家解析门→while(remaining>0 && 未满){等级+1}。
        "AddPlayerTechResearched" => {
            if let Some(p) = player_slot(handle_arg(args, 0)) {
                let (tech, levels) = (int_arg(args, 1), int_arg(args, 2));
                core.misc_ui_flow
                    .tech
                    .add_researched(&mut core.tech_levels, p, tech, levels);
            }
            null_slot()
        }
        // 0x6f1f6440：cur=计数(0x10)，delta>0 才尾调 Add（严格单调递增）。
        "SetPlayerTechResearched" => {
            if let Some(p) = player_slot(handle_arg(args, 0)) {
                let (tech, set_to) = (int_arg(args, 1), int_arg(args, 2));
                let cur = core.tech_tree_count(p, tech, tech_count_flags(true));
                core.misc_ui_flow
                    .tech
                    .set_researched(&mut core.tech_levels, cur, p, tech, set_to);
            }
            null_slot()
        }
        // 0x6f1e4190：flags=(specificOnly?0:8)|0x10 → 递归计数。
        "GetPlayerTechCount" => {
            let v = player_slot(handle_arg(args, 0))
                .map(|p| {
                    core.tech_tree_count(p, int_arg(args, 1), tech_count_flags(bool_arg(args, 2)))
                })
                .unwrap_or(0);
            int_slot(v)
        }
        // 0x6f1fb2d0：单位解析门→无符号 min(pct,100) → 0x6f471b90。
        "UnitSetUpgradeProgress" => {
            let h = handle_arg(args, 0);
            if h != 0 && core.units.contains_key(&h) {
                core.misc_ui_flow
                    .tech
                    .set_upgrade_progress(h, int_arg(args, 1));
            }
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}
