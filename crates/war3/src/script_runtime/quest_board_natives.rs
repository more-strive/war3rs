//! 任务／排行榜／多面板 75 个 native 的 JASS 分发桥（E-0311 Q1–Q6 消费；2026-12-02 Q2-W
//! 写码窗，纯消费零新取证）。
//!
//! 归档表＝`evidence/summaries/e0311-quest-board-static.txt` §7（75＝Quest 21＋
//! Leaderboard 27＋Multiboard 27；DATA_PURE 31／DATA_UI 41／UI_ONLY 3）。`tick_exec`
//! 兜底臂不再对这 75 名返回 `TableUnsupported`。
//!
//! **统一 null 句柄门**（E-0311 Q4）：带句柄实参（`Hquest`/`Hquestitem`/`Hleaderboard`/
//! `Hmultiboard`/`Hmultiboarditem`/`Hplayer`）的 native 在句柄为 0／无效／已销毁
//! （`CAgent::vt+0x5c` 请求登记旗标已置——E-0292）时安全早退：void 静默、bool/int/
//! handle/string 返 0，唯 `LeaderboardGetPlayerIndex` 返 `-1`。
//!
//! **句柄域**：产品对象 id（1 起）＋分域基（不透明唯一身份，同 timer/hevent/group… 先例）。
//! **串域**：`S` 实参取字面量串表文本（编译器 symtab 快照——`set_literal_strings`）；运行期
//! 串堆 id 不达桥→结构化拒（禁静默错值）；null 串＝空串。返回串仅能回字面量同内容 id
//! （intern 表＝字面量串表同体，E-0211 增补R），否则结构化拒——禁静默 0 槽。
//! **TRIGSTR 展开**施加于归档表注明经 `0x6f1fba20` 的 11 名：`QuestSetTitle`/
//! `QuestSetDescription`/`QuestItemSetDescription`/`LeaderboardSetItemLabel`/
//! `MultiboardSetItemIcon`/`MultiboardSetItemValue`/`MultiboardSetTitleText`（首批 7 名）
//! 与 E-0311 增补一 Q7 真字节补接的 `LeaderboardAddItem`/`LeaderboardSetLabel`/
//! `MultiboardSetItemsValue`/`MultiboardSetItemsIcon`（QB4-* 4 组全过）；
//! `QuestSetIconPath` 保留原串（`0x6f0516f0`）。**队色**：`LeaderboardAddItem` 的缺省双色
//! ＝`0x6f3266a0(player_slot)` 玩家队色——读取体已入档（E-0311 增补一 U-QB-2：
//! `0x6f324c90` 校验后返 `&table[slot]`＝`[0x6fbe6194]+slot*4`），产品未接全局色表源，走
//! `TickExecCore::set_player_team_color` 显式供给面，未供给槽结构化拒。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use crate::world_runtime::quest_board::leaderboard::SortKey;
use crate::world_runtime::quest_board::pack_argb;
use crate::world_runtime::quest_board::quest::{
    FLAG_COMPLETED, FLAG_DISCOVERED, FLAG_ENABLED, FLAG_FAILED, FLAG_REQUIRED,
};

/// `Hquest` 句柄基。
pub const QUEST_HANDLE_BASE: i32 = 0xE200_0000_u32 as i32;
/// `Hquestitem` 句柄基。
pub const QUEST_ITEM_HANDLE_BASE: i32 = 0xE300_0000_u32 as i32;
/// `Hleaderboard` 句柄基。
pub const LEADERBOARD_HANDLE_BASE: i32 = 0xE400_0000_u32 as i32;
/// `Hmultiboard` 句柄基。
pub const MULTIBOARD_HANDLE_BASE: i32 = 0xE500_0000_u32 as i32;
/// `Hmultiboarditem` 句柄基。
pub const MULTIBOARD_ITEM_HANDLE_BASE: i32 = 0xE600_0000_u32 as i32;

const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";
const TEAM_COLOR: &str =
    "玩家队色全局表源未接线（FUN_6f3266a0 已入档＝[0x6fbe6194]+slot*4；该玩家槽未经 set_player_team_color 供给）";

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: v as i32,
    }
}

#[inline]
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

/// 返回型 `S` 的 null 门槽（`null→0`）。
#[inline]
fn string_null_slot() -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: 0,
    }
}

fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

/// 句柄→产品对象 id（分域基换算；id 0 不存在）。
fn id_of(handle: i32, base: i32) -> Option<u32> {
    u32::try_from(handle.wrapping_sub(base))
        .ok()
        .filter(|&id| id != 0)
}

/// 玩家句柄→槽（同 `tick_exec` 的 `PLAYER_HANDLE_BASE+slot` 判别口径）。
fn player_slot(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..0x1000).contains(&slot).then_some(slot)
}

/// 存活任务 id（存在且未登记销毁）。
fn quest_id(core: &TickExecCore, args: &[Slot], idx: usize) -> Option<u32> {
    let id = id_of(int_arg(args, idx), QUEST_HANDLE_BASE)?;
    core.quest_board()
        .quests
        .quest(id)
        .is_some_and(|q| !q.destroy_requested)
        .then_some(id)
}

fn quest_item_id(core: &TickExecCore, args: &[Slot], idx: usize) -> Option<u32> {
    let id = id_of(int_arg(args, idx), QUEST_ITEM_HANDLE_BASE)?;
    core.quest_board()
        .quests
        .item(id)
        .is_some_and(|q| !q.destroy_requested)
        .then_some(id)
}

fn leaderboard_id(core: &TickExecCore, args: &[Slot], idx: usize) -> Option<u32> {
    let id = id_of(int_arg(args, idx), LEADERBOARD_HANDLE_BASE)?;
    core.quest_board()
        .leaderboards
        .get(id)
        .is_some_and(|b| !b.destroy_requested)
        .then_some(id)
}

fn multiboard_id(core: &TickExecCore, args: &[Slot], idx: usize) -> Option<u32> {
    let id = id_of(int_arg(args, idx), MULTIBOARD_HANDLE_BASE)?;
    core.quest_board()
        .multiboards
        .get(id)
        .is_some_and(|b| !b.destroy_requested)
        .then_some(id)
}

fn multiboard_item_id(core: &TickExecCore, args: &[Slot], idx: usize) -> Option<u32> {
    let id = id_of(int_arg(args, idx), MULTIBOARD_ITEM_HANDLE_BASE)?;
    core.quest_board()
        .multiboards
        .item(id)
        .is_some_and(|b| !b.destroy_requested)
        .then_some(id)
}

/// `S` 实参取文本：字面量域→symtab 文本；运行期串 id／越界 id 不达桥→结构化拒；
/// null 串（非串型槽）＝空串。
fn text_arg(
    core: &TickExecCore,
    name: &str,
    args: &[Slot],
    idx: usize,
) -> Result<String, NativeUnsupported> {
    match args.get(idx) {
        None => Ok(String::new()),
        Some(s) if s.kind == slot_kind::STRING => core
            .literal_text(s.value)
            .map(str::to_string)
            .or_else(|| core.strings.get(s.value).map(str::to_string))
            .ok_or_else(|| unsupported(name, STR_UNREACHABLE)),
        Some(_) => Ok(String::new()),
    }
}

/// native 返回串（E-0211 增补R 内容寻址，2026-12-11 闭沿留）：同内容字面量
/// →其 id；未命中入 core 串堆。
fn string_result(
    core: &mut TickExecCore,
    name: &str,
    text: &str,
) -> Result<Slot, NativeUnsupported> {
    let _ = name;
    let value = match core.literal_string_id(text) {
        Some(id) => id as i32,
        None => core.strings.intern(text),
    };
    Ok(Slot {
        kind: slot_kind::STRING,
        value,
    })
}

/// 分发 75 个 native：`Ok(None)`＝非本域名（交外层继续分派）。
pub fn try_call_quest_board(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match dispatch(core, name, args) {
        Ok(Some(slot)) => Some(Ok(slot)),
        Ok(None) => None,
        Err(e) => Some(Err(e)),
    }
}

fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Option<Slot>, NativeUnsupported> {
    match name {
        // ══ Quest（21）══
        // CreateQuest@0x6f1de5f0
        "CreateQuest" => {
            return Ok(Some(handle_slot(
                QUEST_HANDLE_BASE.wrapping_add(core.quest_board_mut().create_quest() as i32),
            )))
        }
        // DestroyQuest@0x6f1df710
        "DestroyQuest" => {
            if let Some(q) = quest_id(core, args, 0) {
                core.quest_board_mut().quests.destroy_quest(q);
            }
            return Ok(Some(null_slot()));
        }
        // QuestCreateItem@0x6f1f2420（null→0）
        "QuestCreateItem" => {
            let item =
                quest_id(core, args, 0).and_then(|q| core.quest_board_mut().quests.create_item(q));
            return Ok(Some(handle_slot(
                item.map_or(0, |i| QUEST_ITEM_HANDLE_BASE.wrapping_add(i as i32)),
            )));
        }
        "QuestItemSetCompleted" => {
            if let Some(i) = quest_item_id(core, args, 0) {
                core.quest_board_mut()
                    .quests
                    .set_item_completed(i, bool_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "QuestItemSetDescription" => {
            if let Some(i) = quest_item_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().quests.set_item_description(i, &text);
            }
            return Ok(Some(null_slot()));
        }
        "IsQuestItemCompleted" => {
            return Ok(Some(bool_slot(
                quest_item_id(core, args, 0)
                    .is_some_and(|i| core.quest_board().quests.item_completed(i)),
            )));
        }
        "QuestSetIconPath" => {
            if let Some(q) = quest_id(core, args, 0) {
                let text = text_arg(core, name, args, 1)?;
                core.quest_board_mut().quests.set_icon_path(q, &text);
            }
            return Ok(Some(null_slot()));
        }
        "QuestSetDescription" => {
            if let Some(q) = quest_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().quests.set_description(q, &text);
            }
            return Ok(Some(null_slot()));
        }
        "QuestSetTitle" => {
            if let Some(q) = quest_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().quests.set_title(q, &text);
            }
            return Ok(Some(null_slot()));
        }
        "QuestSetCompleted" | "QuestSetRequired" | "QuestSetDiscovered" | "QuestSetFailed"
        | "QuestSetEnabled" => {
            let mask = quest_flag_mask(name);
            if let Some(q) = quest_id(core, args, 0) {
                core.quest_board_mut()
                    .quests
                    .set_flag(q, mask, bool_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "IsQuestCompleted" | "IsQuestRequired" | "IsQuestDiscovered" | "IsQuestFailed"
        | "IsQuestEnabled" => {
            let mask = quest_flag_mask(name);
            return Ok(Some(bool_slot(
                quest_id(core, args, 0).is_some_and(|q| core.quest_board().quests.flag(q, mask)),
            )));
        }
        // UI_ONLY：FlashQuestDialogButton@0x6f1e08a0／ForceQuestDialogUpdate@0x6f1e0e20
        "FlashQuestDialogButton" => {
            core.quest_board_mut().flash_quest_dialog_button();
            return Ok(Some(null_slot()));
        }
        "ForceQuestDialogUpdate" => {
            core.quest_board_mut().force_quest_dialog_update();
            return Ok(Some(null_slot()));
        }

        // ══ Leaderboard（27）══
        // CreateLeaderboard@0x6f1de310
        "CreateLeaderboard" => {
            return Ok(Some(handle_slot(LEADERBOARD_HANDLE_BASE.wrapping_add(
                core.quest_board_mut().leaderboards.create() as i32,
            ))))
        }
        // DestroyLeaderboard@0x6f1df6a0
        "DestroyLeaderboard" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().destroy_leaderboard(lb);
            }
            return Ok(Some(null_slot()));
        }
        "IsLeaderboardDisplayed" => {
            return Ok(Some(bool_slot(leaderboard_id(core, args, 0).is_some_and(
                |lb| {
                    core.quest_board()
                        .leaderboards
                        .get(lb)
                        .is_some_and(|b| b.displayed)
                },
            ))));
        }
        // LeaderboardAddItem@0x6f1efcf0：showIcon 恒 0、showLabel/Value 继承缺省、双色＝队色。
        "LeaderboardAddItem" => {
            if let (Some(lb), Some(slot)) =
                (leaderboard_id(core, args, 0), player_slot(int_arg(args, 3)))
            {
                let color = *core
                    .quest_board()
                    .team_colors
                    .get(&slot)
                    .ok_or_else(|| unsupported(name, TEAM_COLOR))?;
                let label = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().leaderboards.add_item(
                    lb,
                    &label,
                    int_arg(args, 2),
                    slot,
                    color,
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardClear" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.clear(lb);
            }
            return Ok(Some(null_slot()));
        }
        // LeaderboardDisplay@0x6f1efd70：本地玩家绑定门。
        "LeaderboardDisplay" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                let local = core.map_host().local_slot;
                core.quest_board_mut().leaderboard_display_local_gated(
                    lb,
                    bool_arg(args, 1),
                    local,
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardGetItemCount" => {
            return Ok(Some(int_slot(
                leaderboard_id(core, args, 0)
                    .and_then(|lb| core.quest_board().leaderboards.frame(lb))
                    .map_or(0, |f| f.items.len() as i32),
            )));
        }
        "LeaderboardGetLabelText" => {
            return Ok(Some(match leaderboard_id(core, args, 0) {
                Some(lb) => {
                    let text = core
                        .quest_board()
                        .leaderboards
                        .get(lb)
                        .map(|b| b.label.clone())
                        .unwrap_or_default();
                    string_result(core, name, &text)?
                }
                None => string_null_slot(),
            }));
        }
        // LeaderboardGetPlayerIndex@0x6f1efe40：未命中或 null→-1。
        "LeaderboardGetPlayerIndex" => {
            let idx = leaderboard_id(core, args, 0)
                .and_then(|lb| {
                    player_slot(int_arg(args, 1))
                        .and_then(|slot| core.quest_board().leaderboards.get_player_index(lb, slot))
                })
                .unwrap_or(-1);
            return Ok(Some(int_slot(idx)));
        }
        "LeaderboardHasPlayerItem" => {
            return Ok(Some(bool_slot(
                leaderboard_id(core, args, 0)
                    .and_then(|lb| {
                        player_slot(int_arg(args, 1)).and_then(|slot| {
                            core.quest_board().leaderboards.get_player_index(lb, slot)
                        })
                    })
                    .is_some_and(|idx| idx != -1),
            )));
        }
        "LeaderboardRemoveItem" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut()
                    .leaderboards
                    .remove_item(lb, int_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardRemovePlayerItem" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                if let Some(slot) = player_slot(int_arg(args, 1)) {
                    core.quest_board_mut()
                        .leaderboards
                        .remove_player_item(lb, slot);
                }
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetItemLabel" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 2)?);
                core.quest_board_mut()
                    .leaderboards
                    .set_item_label(lb, int_arg(args, 1), &text);
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetItemLabelColor" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.set_item_label_color(
                    lb,
                    int_arg(args, 1),
                    argb(args, 2),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetItemStyle" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.set_item_style(
                    lb,
                    int_arg(args, 1),
                    bool_arg(args, 2),
                    bool_arg(args, 3),
                    bool_arg(args, 4),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetItemValue" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.set_item_value(
                    lb,
                    int_arg(args, 1),
                    int_arg(args, 2),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetItemValueColor" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.set_item_value_color(
                    lb,
                    int_arg(args, 1),
                    argb(args, 2),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetLabel" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                let label = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().leaderboards.set_label(lb, &label);
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetLabelColor" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut()
                    .leaderboards
                    .set_label_color(lb, argb(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetSizeByItemCount" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut()
                    .leaderboards
                    .set_size_by_item_count(lb, int_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetStyle" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.set_style(
                    lb,
                    bool_arg(args, 1),
                    bool_arg(args, 2),
                    bool_arg(args, 3),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSetValueColor" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut()
                    .leaderboards
                    .set_value_color(lb, argb(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSortItemsByLabel" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.sort_items(
                    lb,
                    SortKey::Label,
                    bool_arg(args, 1),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSortItemsByPlayer" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.sort_items(
                    lb,
                    SortKey::Player,
                    bool_arg(args, 1),
                );
            }
            return Ok(Some(null_slot()));
        }
        "LeaderboardSortItemsByValue" => {
            if let Some(lb) = leaderboard_id(core, args, 0) {
                core.quest_board_mut().leaderboards.sort_items(
                    lb,
                    SortKey::Value,
                    bool_arg(args, 1),
                );
            }
            return Ok(Some(null_slot()));
        }
        // PlayerGetLeaderboard@0x6f1f1ea0／PlayerSetLeaderboard@0x6f1f1f00
        "PlayerGetLeaderboard" => {
            let bound = player_slot(int_arg(args, 0))
                .and_then(|slot| core.quest_board().player_leaderboard(slot));
            return Ok(Some(handle_slot(
                bound.map_or(0, |lb| LEADERBOARD_HANDLE_BASE.wrapping_add(lb as i32)),
            )));
        }
        "PlayerSetLeaderboard" => {
            if let (Some(slot), Some(lb)) =
                (player_slot(int_arg(args, 0)), leaderboard_id(core, args, 1))
            {
                let local = core.map_host().local_slot;
                core.quest_board_mut()
                    .player_set_leaderboard(slot, lb, local);
            }
            return Ok(Some(null_slot()));
        }
        _ => {}
    }
    dispatch_multiboard(core, name, args)
}

/// Multiboard 27 名（归档表 §7；句柄门同上）。
fn dispatch_multiboard(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Option<Slot>, NativeUnsupported> {
    match name {
        // CreateMultiboard@0x6f1de500
        "CreateMultiboard" => {
            return Ok(Some(handle_slot(
                MULTIBOARD_HANDLE_BASE
                    .wrapping_add(core.quest_board_mut().multiboards.create() as i32),
            )));
        }
        // DestroyMultiboard@0x6f1df6f0
        "DestroyMultiboard" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut().destroy_multiboard(mb);
            }
            return Ok(Some(null_slot()));
        }
        "IsMultiboardDisplayed" => {
            return Ok(Some(bool_slot(multiboard_id(core, args, 0).is_some_and(
                |mb| {
                    core.quest_board()
                        .multiboards
                        .get(mb)
                        .is_some_and(|b| b.displayed)
                },
            ))));
        }
        "IsMultiboardMinimized" => {
            return Ok(Some(bool_slot(multiboard_id(core, args, 0).is_some_and(
                |mb| {
                    core.quest_board()
                        .multiboards
                        .get(mb)
                        .is_some_and(|b| b.minimized)
                },
            ))));
        }
        "MultiboardClear" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut().multiboards.clear(mb);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardDisplay" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboard_display(mb, bool_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardGetColumnCount" => {
            return Ok(Some(int_slot(
                multiboard_id(core, args, 0)
                    .and_then(|mb| core.quest_board().multiboards.get(mb))
                    .map_or(0, |b| b.col_count),
            )));
        }
        // MultiboardGetItem@0x6f1f10a0：不校验 (row, col) 越界。
        "MultiboardGetItem" => {
            let item = multiboard_id(core, args, 0).and_then(|mb| {
                core.quest_board_mut().multiboards.create_item(
                    mb,
                    int_arg(args, 1),
                    int_arg(args, 2),
                )
            });
            return Ok(Some(handle_slot(item.map_or(0, |i| {
                MULTIBOARD_ITEM_HANDLE_BASE.wrapping_add(i as i32)
            }))));
        }
        "MultiboardGetRowCount" => {
            return Ok(Some(int_slot(
                multiboard_id(core, args, 0)
                    .and_then(|mb| core.quest_board().multiboards.get(mb))
                    .map_or(0, |b| b.row_count),
            )));
        }
        "MultiboardGetTitleText" => {
            return Ok(Some(match multiboard_id(core, args, 0) {
                Some(mb) => {
                    let text = core
                        .quest_board()
                        .multiboards
                        .get(mb)
                        .map(|b| b.title.clone())
                        .unwrap_or_default();
                    string_result(core, name, &text)?
                }
                None => string_null_slot(),
            }));
        }
        "MultiboardMinimize" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboard_minimize(mb, bool_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        // MultiboardReleaseItem@0x6f1f11c0：仅释代理句柄。
        "MultiboardReleaseItem" => {
            if let Some(item) = multiboard_item_id(core, args, 0) {
                core.quest_board_mut().multiboards.release_item(item);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetColumnCount" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_col_count(mb, int_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        // 单项 setter：经代理句柄查格（越界静默）；`MultiboardGetItem` 不校验越界。
        "MultiboardSetItemIcon" => {
            if let Some(item) = multiboard_item_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut()
                    .multiboards
                    .set_item_icon(item, &text);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemStyle" => {
            if let Some(item) = multiboard_item_id(core, args, 0) {
                core.quest_board_mut().multiboards.set_item_style(
                    item,
                    bool_arg(args, 1),
                    bool_arg(args, 2),
                );
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemValue" => {
            if let Some(item) = multiboard_item_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut()
                    .multiboards
                    .set_item_value(item, &text);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemValueColor" => {
            if let Some(item) = multiboard_item_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_item_value_color(item, argb(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemWidth" => {
            if let Some(item) = multiboard_item_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_item_width(item, real_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        // 批量 setter：更新缺省缓存并覆写全部现有格。
        "MultiboardSetItemsIcon" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().multiboards.set_items_icon(mb, &text);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemsStyle" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                let (show_value, show_icon) = (bool_arg(args, 1), bool_arg(args, 2));
                let store = &mut core.quest_board_mut().multiboards;
                store.set_items_show_value(mb, show_value);
                store.set_items_show_icon(mb, show_icon);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemsValue" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut()
                    .multiboards
                    .set_items_value(mb, &text);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemsValueColor" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_items_value_color(mb, argb(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetItemsWidth" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_items_width(mb, real_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetRowCount" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_row_count(mb, int_arg(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetTitleText" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                let text = core
                    .quest_board()
                    .resolve_wts(&text_arg(core, name, args, 1)?);
                core.quest_board_mut().multiboards.set_title(mb, &text);
            }
            return Ok(Some(null_slot()));
        }
        "MultiboardSetTitleTextColor" => {
            if let Some(mb) = multiboard_id(core, args, 0) {
                core.quest_board_mut()
                    .multiboards
                    .set_title_color(mb, argb(args, 1));
            }
            return Ok(Some(null_slot()));
        }
        // UI_ONLY：MultiboardSuppressDisplay@0x6f1f14d0
        "MultiboardSuppressDisplay" => {
            core.quest_board_mut()
                .multiboard_suppress_display(bool_arg(args, 0));
            return Ok(Some(null_slot()));
        }
        _ => {}
    }
    Ok(None)
}

/// `(red, green, blue, alpha)` 四整实参→ARGB8888（自 `idx` 起四元）。
fn argb(args: &[Slot], idx: usize) -> u32 {
    pack_argb(
        int_arg(args, idx),
        int_arg(args, idx + 1),
        int_arg(args, idx + 2),
        int_arg(args, idx + 3),
    )
}

fn quest_flag_mask(name: &str) -> u32 {
    match name {
        "QuestSetCompleted" | "IsQuestCompleted" => FLAG_COMPLETED,
        "QuestSetRequired" | "IsQuestRequired" => FLAG_REQUIRED,
        "QuestSetDiscovered" | "IsQuestDiscovered" => FLAG_DISCOVERED,
        "QuestSetFailed" | "IsQuestFailed" => FLAG_FAILED,
        _ => FLAG_ENABLED,
    }
}
