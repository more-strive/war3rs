//! TeamSetup/PlayerSlot·势力排布计算/权限上下文/观战旗（`menuflow::lan::teamsetup_ui::layout`，
//! 2026-12-11 自 `teamsetup_ui.rs` 外移；E-0321 增补 Q2/E-0273 消费面）。

use super::*;

/// 按 `FUN_6f2998f0`（E-0321 增补 Q2）计算 `TeamSetupContainer` 内的全部势力标题与槽位行像素矩形。
pub fn compute_teamsetup_layout(
    ts_px: [f32; 4],
    ui_scale: f32,
    slots: &[SlotRecord9B],
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> TeamSetupLayout {
    compute_teamsetup_layout_xy(ts_px, UiScale::uniform(ui_scale), slots, meta, strings)
}

/// 分轴定标版 [`compute_teamsetup_layout`]（行高/标题高/纵向起算偏移均走 `ui_scale.y`）。
pub fn compute_teamsetup_layout_xy(
    ts_px: [f32; 4],
    ui_scale: UiScale,
    slots: &[SlotRecord9B],
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> TeamSetupLayout {
    let mut out = TeamSetupLayout::default();
    let is_custom = meta.is_some_and(|m| m.is_custom_forces);
    let row_h = (TEAMSETUP_ROW_HEIGHT_UI * ui_scale.y).max(16.0);
    let hdr_h =
        ((CHATROOM_HEADER_FONT_HEIGHT_UI + TEAMSETUP_HEADER_HEIGHT_PAD_UI) * ui_scale.y).max(12.0);

    if !is_custom {
        // 标准自由分组：y = -0.0025f 起逐槽向下堆叠（屏幕像素系 y 向下为正）。
        let mut y = ts_px[1] + (-TEAMSETUP_Y_START_STANDARD_UI) * ui_scale.y;
        for (idx, _) in slots.iter().enumerate() {
            if y + row_h > ts_px[3] + 2.0 {
                break;
            }
            out.rows.push(SlotRowLayout {
                slot_idx: idx,
                rect_px: [ts_px[0], y, ts_px[2], y + row_h],
            });
            y += row_h;
        }
    } else {
        // 自定义势力分组：team = 0..=12 分组，非空组前先放金色势力标题再放槽位行。
        let mut y = (ts_px[1] - TEAMSETUP_Y_START_CUSTOM_UI * ui_scale.y).max(ts_px[1]);
        let force_names = meta.map(|m| m.force_names.as_slice()).unwrap_or(&[]);
        for team in 0..=TEAM_OBSERVER_SENTINEL {
            let group: Vec<usize> = slots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| (s.team == team).then_some(i))
                .collect();
            if group.is_empty() {
                continue;
            }
            if y + hdr_h > ts_px[3] + 2.0 {
                break;
            }
            let title = if team == TEAM_OBSERVER_SENTINEL {
                strings.colon_observers.clone()
            } else if let Some(fname) = force_names.get(team as usize).filter(|s| !s.is_empty()) {
                fname.clone()
            } else {
                strings.format_team_header(team as u32 + 1)
            };
            out.headers.push(HeaderLayout {
                rect_px: [ts_px[0], y, ts_px[2], y + hdr_h],
                text: title,
            });
            y += hdr_h;
            for idx in group {
                if y + row_h > ts_px[3] + 2.0 {
                    break;
                }
                out.rows.push(SlotRowLayout {
                    slot_idx: idx,
                    rect_px: [ts_px[0], y, ts_px[2], y + row_h],
                });
                y += row_h;
            }
        }
    }
    out
}

/// 构造单条槽位的权限上下文（`FUN_6f282960` 输入，E-0329 Q5）。
pub fn build_perm_ctx(
    slot_idx: usize,
    slot_count: usize,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
) -> SlotPermissionContext {
    let is_custom_forces = meta.is_some_and(|m| m.is_custom_forces);
    let slot_fixed_player = meta
        .and_then(|m| m.slot_fixed_player.get(slot_idx).copied())
        .unwrap_or(false);
    SlotPermissionContext {
        valid: true,
        slot_count,
        allow_edit: true,
        is_custom_forces,
        is_random_races: (adv_flags & 0x40000) != 0,
        slot_fixed_player,
    }
}

/// 观战者/裁判模式判定（`adv_flags` 来自 `FUN_6f2c1510` ObserversMenu 0/1/2；E-0321 Q1-E8）：
/// `0x30`=无观战、`0x20`=观战者、`0x400000`=裁判。返回 `(has_obs, is_referee)`。
pub fn observers_from_adv_flags(adv_flags: u32) -> (bool, bool) {
    if (adv_flags & 0x400000) != 0 {
        (true, true)
    } else if (adv_flags & 0x30) == 0x20 {
        (true, false)
    } else {
        (false, false)
    }
}
