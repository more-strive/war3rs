//! TeamSetup/PlayerSlot·弹出菜单构造与选择应用（`menuflow::lan::teamsetup_ui::popup`，
//! 2026-12-11 自 `teamsetup_ui.rs` 外移；`FUN_6f29eac0` 上下翻向门消费面）。

use super::*;

/// 构造展开菜单几何与条目列表（两族分型，见 [`PopupFace`]）：
/// - **`CTeamColorMenu` 族**（队伍/颜色，`cmenu == None`）：条目与几何按 `FUN_6f29eac0`
///   （E-0321 增补 Q3；E-0287 事实② 槽55 浮点域终值）。
/// - **内嵌 `CMenu` 族**（名称/种族/残障，`cmenu == Some`）：条目→`PopupMenuState.items`，
///   `open_menu(钮宽)` 写 `menu->min_width`（`CPopupMenu::OpenMenu` `0x6f0b4020`，E-0315
///   事实④），几何＝`CMenu::Layout`（`0x6f0b3430`：`H = n×MenuItemHeight + 2×MenuBorder`、
///   `W = max(min_width, 最宽项 + 2×MenuBorder)`、项锚 `x=+border`/`y=-(i×item_height+border)`）。
///   模板样式经 [`SlotCMenuStyle::from_tree`] 取自 `PlayerSlot.fdf`（语料
///   `StandardPopupMenuMenuTemplate`：`MenuItemHeight 0.014`/`MenuBorder 0.009`）。
///   `cmenu` 缺席时调用方不得进入（结构化缺席，不开工程回退菜单）。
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
    rec: &SlotRecord9B,
    cmenu: Option<&SlotCMenuStyle>,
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
            let (mut has_obs, mut is_referee) = observers_from_adv_flags(adv_flags);
            // `FUN_6f298ec0`（TeamButton 点击体）：槽态 `[+0x184]∈{2,3,4}`（电脑三档）时
            // 观战两参清零后再进 `FUN_6f29eac0`（`param_5==0` ⇒ 观战/裁判项不追加）；
            // 其余槽态取 `[+0x170]`（has_obs）/`[+0x16c]`（is_referee）。旧承载对电脑槽
            // 恒追加观战项（2026-12-14 勘正）。
            if (2..=4).contains(&name_menu_encode(
                rec.slot_status,
                rec.is_computer,
                rec.ai_difficulty,
            )) {
                has_obs = false;
                is_referee = false;
            }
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
    // `FUN_6f29eac0` 上下翻向门（E-0321 增补 Q3）：`btn.bottom − popup_h > 0`（y-up UI 坐标，
    // 原点＝屏底）⇒ 向下弹出（TOP(1)→BOTTOM(7)），否则向上翻折（BOTTOM(7)→TOP(1)）。
    // px-down 等价形＝`按钮底沿+menu_h ≤ host 高`（`host_h_px`＝host.c[2]−c[0]＝高度域；
    // `LayoutRect.c=[下,左,上,右]`）。内嵌 `CMenu` 族近屏底的翻折体未取证（沿留登记）——
    // 同一门形作工程承载。R392 曾误读 c 约定改用 c[3]（右沿＝宽度域）＝R393 勘正回退。
    let flip_y0 = |menu_h: f32| {
        if btn_px[3] + menu_h <= host_h_px {
            btn_px[3]
        } else {
            (btn_px[1] - menu_h).max(0.0)
        }
    };

    let (menu_px, item_pxs, face) = match cmenu {
        Some(style) => {
            let mut st = style.menu.clone();
            st.items = labels.clone();
            st.open_menu((btn_px[2] - btn_px[0]) / ui_scale.x);
            let ml = st.layout_menu(&st.estimated_item_widths_ui());
            let menu_w = ml.width * ui_scale.x;
            let y0 = flip_y0(ml.height * ui_scale.y);
            let menu_px = [
                btn_px[0],
                y0,
                btn_px[0] + menu_w,
                y0 + ml.height * ui_scale.y,
            ];
            // 项锚 `TOPLEFT→TOPLEFT`、偏移 `(x=+border, y=-(i×item_height+border))`（UI 域 y
            // 向上为正 ⇒ 像素 y-down 取负）；项宽＝菜单宽 − 2×border（`TOPRIGHT` 同锚）。
            let item_pxs = ml
                .items
                .iter()
                .map(|it| {
                    [
                        menu_px[0] + it.offset_x * ui_scale.x,
                        menu_px[1] - it.offset_y * ui_scale.y,
                        menu_px[2] - it.offset_x * ui_scale.x,
                        menu_px[1] - it.offset_y * ui_scale.y + it.height * ui_scale.y,
                    ]
                })
                .collect();
            let face = PopupFace::CMenu(PopupCMenuFace {
                backdrop_frame: style.backdrop_frame.clone(),
                highlight_argb: st.highlight_argb,
                item_font_height: st.item_font_height,
            });
            (menu_px, item_pxs, face)
        }
        None => {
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
            // 宽＝触发按钮矩形宽（`FUN_6f29eac0`：矩形取到则 `FUN_6f0bd960(right−left)`，
            // 取不到才回退 `0.08f` `0x6f97b484`——E-0321 增补 Q3）。旧承载写成
            // `max(钮宽, 0.08)` 把回退值当下限：颜色钮宽 0.04 的弹窗被撑到 0.08
            // （2026-12-14 勘正）。
            let btn_w = btn_px[2] - btn_px[0];
            let menu_w = if btn_w > 0.0 {
                btn_w
            } else {
                TEAMCOLOR_MENU_FALLBACK_WIDTH_UI * ui_scale.x
            };
            let menu_h = teamcolor_menu_height_ui(n as u32) * ui_scale.y;

            let y0 = flip_y0(menu_h);
            let menu_px = [btn_px[0], y0, btn_px[0] + menu_w, y0 + menu_h];
            let mut item_pxs = Vec::with_capacity(n);
            for i in 0..n {
                let iy0 = y0 + pad_top + i as f32 * (item_h + item_gap);
                item_pxs.push([menu_px[0] + pad_x, iy0, menu_px[2] - pad_x, iy0 + item_h]);
            }
            (
                menu_px,
                item_pxs,
                PopupFace::TeamColor(PopupTeamColorFace {
                    backdrop_frame: Some(TEAMCOLOR_MENU_BACKDROP_FRAME.to_string()),
                }),
            )
        }
    };

    ActiveSlotPopup {
        slot_idx,
        kind,
        menu_px,
        item_pxs,
        labels,
        color_indices,
        team_values,
        hover_idx: None,
        face,
    }
}

/// 将用户选中的下拉菜单项写入 `slots[slot_idx]` 并返回同步动作。
///
/// Team 支＝`apply_team_change` 原语（E-0321 增补 Q3 队伍申请链零桥定谳：自定义势力＝槽位重派
/// ＋势力槽数守恒；标准势力＝rec[4] 直写；原版整笔拒绝＝`VisualOnly` 零变化）。
pub(super) fn apply_popup_selection(
    slots: &mut [SlotRecord9B],
    popup: &ActiveSlotPopup,
    pick: usize,
    is_host: bool,
    my_pid: u8,
    meta: Option<&MapLobbyMeta>,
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
            let layout_custom = meta.is_some_and(|m| m.is_custom_forces);
            // 建模简化：.w3i flags&0x40 同源供排布（[+0x28]&1）/权限（&2）两位＝登记沿留。
            let perm_custom = layout_custom;
            let fixed: &[bool] = meta.map(|m| m.slot_fixed_player.as_slice()).unwrap_or(&[]);
            if !crate::glue::teamsetup::apply_team_change(
                slots,
                popup.slot_idx,
                new_team,
                layout_custom,
                perm_custom,
                fixed,
            ) {
                // 原版整笔拒绝（无目标槽/固定槽/电脑转观战 bail）＝零变化。
                return SlotMutation::VisualOnly;
            }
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
