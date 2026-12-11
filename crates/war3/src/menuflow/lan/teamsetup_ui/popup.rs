//! TeamSetup/PlayerSlot·弹出菜单构造与选择应用（`menuflow::lan::teamsetup_ui::popup`，
//! 2026-12-11 自 `teamsetup_ui.rs` 外移；`FUN_6f29eac0` 上下翻向门消费面）。

use super::*;

/// 按 `FUN_6f29eac0`（E-0321 增补 Q3）构造展开菜单几何与条目列表。
#[allow(clippy::too_many_arguments)]
pub(super) fn build_popup(
    slot_idx: usize,
    kind: SlotPopupKind,
    btn_px: [f32; 4],
    ui_scale: UiScale,
    host_h_px: f32,
    slot_count: usize,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> ActiveSlotPopup {
    let mut labels = Vec::new();
    let mut color_indices = Vec::new();
    let mut team_values = Vec::new();

    match kind {
        SlotPopupKind::Name => {
            labels.extend(strings.name_items.iter().cloned());
        }
        SlotPopupKind::Race => {
            labels.extend(strings.race_items.iter().cloned());
        }
        SlotPopupKind::Team => {
            let team_count = meta
                .map(|m| m.team_count)
                .unwrap_or_else(|| slot_count.clamp(2, 12) as u8)
                .clamp(1, 12);
            let (has_obs, is_referee) = observers_from_adv_flags(adv_flags);
            for t in 0..team_count {
                labels.push(format!("{} {}", strings.team, t as u32 + 1));
                team_values.push(t);
            }
            if has_obs {
                labels.push(if is_referee {
                    strings.referee.clone()
                } else {
                    strings.observer.clone()
                });
                team_values.push(TEAM_OBSERVER_SENTINEL);
            }
        }
        SlotPopupKind::Color => {
            for c in 0..12u8 {
                color_indices.push(c);
            }
        }
        SlotPopupKind::Handicap => {
            labels.extend(HANDICAP_MENU_LABELS.iter().map(|s| (*s).to_string()));
        }
    }

    let n = if kind == SlotPopupKind::Color {
        color_indices.len()
    } else {
        labels.len()
    };
    // 纵向几何＝`CTeamColorMenu` 槽55 浮点域终值（E-0287 事实②×E-0321 增补 Q3 高度式；
    // SP-STATION-W R195 换接）：条目高 `[+0x230]`=0.013、间距 `[+0x234]`=0、上内缩
    // `[+0x208]`=0.008。旧承载 0.020/0.006 为工程值——0.020 是 `CListBoxWar3` **基类**
    // ctor 缺省行高（E-0169⑦）非派生类覆写，且 `.max(16.0)` 下限会把 13px 顶回 16px
    // ＝已移除。UI 域→像素＝乘 `ui_scale.y`（高度式单源在 glue，不在像素域重算）。
    let item_h = TEAMCOLOR_MENU_ITEM_HEIGHT_UI * ui_scale.y;
    let item_gap = TEAMCOLOR_MENU_ITEM_GAP_UI * ui_scale.y;
    // 横向内缩＝工程值（`+0x204/+0x20c` 消费站未取证，见 `POPUP_PAD_X_UI` 注记）。
    let pad_x = (POPUP_PAD_X_UI * ui_scale.x).max(4.0);
    let pad_top = TEAMCOLOR_MENU_PAD_208_UI * ui_scale.y;
    let menu_w = (btn_px[2] - btn_px[0]).max(TEAMCOLOR_MENU_FALLBACK_WIDTH_UI * ui_scale.x);
    let menu_h = teamcolor_menu_height_ui(n as u32) * ui_scale.y;

    // `FUN_6f29eac0` 上下翻向门：按钮底沿下方容得下则向下展开，否则向上翻折。
    let y0 = if btn_px[3] + menu_h <= host_h_px {
        btn_px[3]
    } else {
        (btn_px[1] - menu_h).max(0.0)
    };
    let menu_px = [btn_px[0], y0, btn_px[0] + menu_w, y0 + menu_h];
    let mut item_pxs = Vec::with_capacity(n);
    for i in 0..n {
        let iy0 = y0 + pad_top + i as f32 * (item_h + item_gap);
        item_pxs.push([menu_px[0] + pad_x, iy0, menu_px[2] - pad_x, iy0 + item_h]);
    }

    ActiveSlotPopup {
        slot_idx,
        kind,
        menu_px,
        item_pxs,
        labels,
        color_indices,
        team_values,
        hover_idx: None,
    }
}

/// 将用户选中的下拉菜单项写入 `slots[slot_idx]` 并返回同步动作。
pub(super) fn apply_popup_selection(
    slots: &mut [SlotRecord9B],
    popup: &ActiveSlotPopup,
    pick: usize,
    is_host: bool,
    my_pid: u8,
) -> SlotMutation {
    let Some(rec) = slots.get_mut(popup.slot_idx) else {
        return SlotMutation::VisualOnly;
    };
    let is_local =
        rec.slot_status == 2 && rec.is_computer == 0 && rec.player_id == my_pid && my_pid != 0;

    match popup.kind {
        SlotPopupKind::Name => {
            if !is_host || is_local {
                return SlotMutation::VisualOnly;
            }
            let (status, is_comp, ai_diff) = name_menu_decode(pick as i32);
            rec.slot_status = status;
            rec.is_computer = is_comp;
            rec.ai_difficulty = ai_diff;
            rec.player_id = 0;
            rec.download_percent = 100;
            SlotMutation::HostChanged
        }
        SlotPopupKind::Race => {
            let selectable_bit = rec.race & 0x40;
            let new_race = (race_code_of_option(pick as u32) as u8) | selectable_bit;
            rec.race = new_race;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_RACE_CHANGE,
                    value: new_race,
                }
            }
        }
        SlotPopupKind::Team => {
            let Some(&new_team) = popup.team_values.get(pick) else {
                return SlotMutation::VisualOnly;
            };
            rec.team = new_team;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_TEAM_CHANGE,
                    value: new_team,
                }
            }
        }
        SlotPopupKind::Color => {
            let Some(&new_color) = popup.color_indices.get(pick) else {
                return SlotMutation::VisualOnly;
            };
            rec.color = new_color;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_COLOR_CHANGE,
                    value: new_color,
                }
            }
        }
        SlotPopupKind::Handicap => {
            let new_hp = handicap_of_option(pick as u32) as u8;
            rec.handicap = new_hp;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_HANDICAP_CHANGE,
                    value: new_hp,
                }
            }
        }
    }
}
