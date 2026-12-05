//! M1 选择族 10 名（E-0328 §2.1；入口 VA 取静态摘要 §1 名表）。
//!
//! `ClearSelection 0x6f1db310`、`EnableDragSelect 0x6f1dff40`、`EnablePreSelect
//! 0x6f1dffd0`、`EnableSelect 0x6f1dfff0`、`ForceCampaignSelectScreen 0x6f1e0ca0`、
//! `GetPlayerSelectable 0x6f1e3fc0`、`GroupEnumUnitsSelected 0x6f1e6bf0`、
//! `IsUnitSelected 0x6f1e8c40`、`SelectUnit 0x6f1f3d10`、`SyncSelections 0x6f1f88a0`。
//! 状态体＝[`crate::world_runtime::misc_ui_flow::selection`]。

use super::{bool_arg, bool_slot, handle_arg, local_slot, null_slot, player_slot, unsupported};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{
    FilterVerdict, GroupEnumStation, GroupFinish, GroupRecord, TickExecCore,
};
use crate::world_runtime::misc_ui_flow::selection::SelectionState;

pub(super) fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        // 取本地玩家 [CGameState+0x28] 的 [player+0x34]，清空当前选集并通知刷新。
        "ClearSelection" => {
            let local = local_slot(core);
            core.misc_ui_flow.selection.clear_selection(local);
            null_slot()
        }
        // 写 [+0x290/+0x294]，state==0 取消框选。
        "EnableDragSelect" => {
            let (state, ui) = (handle_arg(args, 0), handle_arg(args, 1));
            core.misc_ui_flow.selection.enable_drag_select(state, ui);
            null_slot()
        }
        // 写 [+0x298/+0x29c]，ui==0 清预选高亮。
        "EnablePreSelect" => {
            let (state, ui) = (handle_arg(args, 0), handle_arg(args, 1));
            core.misc_ui_flow.selection.enable_pre_select(state, ui);
            null_slot()
        }
        // 写 [+0x2a0/+0x2a4]，state==0 清选并刷新。
        "EnableSelect" => {
            let local = local_slot(core);
            let (state, ui) = (handle_arg(args, 0), handle_arg(args, 1));
            core.misc_ui_flow.selection.enable_select(local, state, ui);
            null_slot()
        }
        // 0x6f1cbf80([CGameState+0x338])：+0x334=1、禁小地图滤镜按钮、复位友军色
        // 偏好 0x38=0、调 DoNotSaveReplay、[0x6fb69028]=7；再 0x6f2f00d0(-1)
        // （[0x6fb69018]=-1）与 [0x6fb69028]=7（菜单切屏信号只落状态）。
        "ForceCampaignSelectScreen" => {
            let st = core.misc_ui_flow_mut();
            st.selection.force_campaign_select_screen();
            st.cine_ui.minimap_filter_buttons = [0, 0];
            st.minimap.ally_color_filter = Some(0);
            st.flow.no_save_replay += 1;
            null_slot()
        }
        // ([player+0x25c] >> 6) & 1；null 返 0。
        "GetPlayerSelectable" => {
            let h = handle_arg(args, 0);
            let flags = player_slot(h)
                .and_then(|s| core.map_host.players_state.get(&s))
                .map(|r| r.race_flags);
            bool_slot(SelectionState::player_selectable(player_slot(h), flags))
        }
        // 枚举 player 同步选表经 filter 填入 group。过滤式经 is-a `bExp` 门
        // （E-0211 增补Z C7／Z6——原生体 0x6f1e6bf0 内联同序槽 7）：null／不可达／
        // 非 bExp 族＝置空全收；无叶复合式臂内精确求值（假＝空组重建）；含叶＝
        // 逐候选压槽 7 同步调 JASS 过滤函数——VM 在场走续体通道（E-0211 增补Z U1
        // 闭合）、不在场＝结构化拒（拒位在外壳首位）。
        "GroupEnumUnitsSelected" => {
            let g = handle_arg(args, 0);
            let p = handle_arg(args, 1);
            let filter = handle_arg(args, 2);
            let selected = |core: &mut TickExecCore| -> Vec<i32> {
                player_slot(p).map_or_else(Vec::new, |slot| {
                    core.misc_ui_flow.selection.selected_units(slot)
                })
            };
            let members = match core.filter_in_arm(filter) {
                FilterVerdict::Blocked(e) => return Some(Err(unsupported(name, e.what))),
                FilterVerdict::PerCandidate => {
                    let candidates = selected(core);
                    return Some(core.enum_start_in_arm(
                        Box::new(GroupEnumStation::new(
                            "GroupEnumUnitsSelected",
                            crate::jass::native("GroupEnumUnitsSelected").map_or(0, |e| e.fn_va),
                            g,
                            GroupFinish::Selected,
                        )),
                        filter,
                        candidates,
                    ));
                }
                FilterVerdict::Once(pass) => {
                    let members = selected(core);
                    if pass {
                        members
                    } else {
                        Vec::new()
                    }
                }
            };
            if player_slot(p).is_some() && core.groups.contains_key(&g) {
                core.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
            }
            null_slot()
        }
        // 先同步表；未命中且非联机/录像回放再查本地表（0x6f30e910()==0）。
        "IsUnitSelected" => {
            let unit = handle_arg(args, 0);
            let not_networked = core.session_not_networked();
            bool_slot(player_slot(handle_arg(args, 1)).is_some_and(|s| {
                core.misc_ui_flow
                    .selection
                    .is_unit_selected(s, unit, not_networked)
            }))
        }
        // 句柄/+agl 存活门→本地玩家 CSelectionWar3 加/减选（12 上限+可选旗门），
        // 两支末尾 Realize(0)+0x6f3599f0(0)。
        "SelectUnit" => {
            let unit = handle_arg(args, 0);
            let select = bool_arg(args, 1);
            let alive = unit != 0 && core.units.get(&unit).is_some_and(|r| !r.removed);
            let selectable = core.unit_selectable_flag(unit);
            let local = local_slot(core);
            core.misc_ui_flow
                .selection
                .select_unit(local, unit, select, alive, selectable);
            null_slot()
        }
        // 0..11 槽 Realize(0) 落定 + 挂起一帧。
        "SyncSelections" => {
            core.misc_ui_flow.selection.sync_selections();
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}
