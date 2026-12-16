//! TeamSetup/PlayerSlot·槽位点击与悬停交互（`menuflow::lan::teamsetup_ui::press`，
//! 2026-12-11 自 `teamsetup_ui.rs` 外移；E-0321/E-0329⑤/E-0264③ 消费面）。

use super::popup::{apply_popup_selection, build_popup};
use super::*;

/// 屏 11 `TeamSetup` 槽位交互（鼠标按下）：先命中展开中的下拉菜单，否则命中槽位内 5 组控件。
#[allow(clippy::too_many_arguments)]
pub fn handle_teamsetup_press(
    ui: &mut TeamSetupUiState,
    slots: &mut [SlotRecord9B],
    ts_px: [f32; 4],
    host: LayoutRect,
    ui_scale: f32,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    x: f32,
    y: f32,
) -> Option<(usize, SlotMutation)> {
    handle_teamsetup_press_xy(
        ui,
        slots,
        ts_px,
        host,
        UiScale::uniform(ui_scale),
        is_host,
        my_pid,
        host_player,
        player_names,
        adv_flags,
        meta,
        x,
        y,
    )
}

/// 分轴定标版 [`handle_teamsetup_press`]。
#[allow(clippy::too_many_arguments)]
pub fn handle_teamsetup_press_xy(
    ui: &mut TeamSetupUiState,
    slots: &mut [SlotRecord9B],
    ts_px: [f32; 4],
    host: LayoutRect,
    ui_scale: UiScale,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    x: f32,
    y: f32,
) -> Option<(usize, SlotMutation)> {
    // `FUN_6f29eac0` 翻向门比较域＝宿主**高度**（E-0321 增补 Q3：`btn.bottom − popup_h > 0`
    // 〔y-up UI 坐标，原点＝屏底〕⇒ 向下弹出；px-down 等价形＝按钮底沿+menu_h ≤ host 高。
    // `LayoutRect.c=[下,左,上,右]`：`c[2]−c[0]`＝上−下＝高度域。R392 曾误读 c 约定
    // （把它当宽度勘正成 c[3]＝右沿）——R393 勘正回退，原承载正确）。
    let host_h_px = (host.c[2] - host.c[0]).max(1.0);
    // 1. 已有展开的下拉菜单：优先消费点击（选一项或点外部关闭）。
    if let Some(popup) = ui.active_popup.take() {
        if point_in_rect(popup.menu_px, x, y) {
            if let Some(pick) = popup.item_pxs.iter().position(|r| point_in_rect(*r, x, y)) {
                let mut_res = apply_popup_selection(slots, &popup, pick, is_host, my_pid, meta);
                return Some((popup.slot_idx, mut_res));
            }
            return Some((popup.slot_idx, SlotMutation::VisualOnly));
        }
        // 点外部仅关闭菜单（若落在容器内其他控件上不直接连开，避免误触发）
        if point_in_rect(ts_px, x, y) {
            return Some((popup.slot_idx, SlotMutation::VisualOnly));
        }
        return None;
    }

    if !point_in_rect(ts_px, x, y) {
        return None;
    }
    let template = ui.template.as_ref()?;
    let layout = compute_teamsetup_layout_xy(ts_px, ui_scale, slots, meta, &ui.strings);
    let hit_row = layout
        .rows
        .iter()
        .find(|r| point_in_rect(r.rect_px, x, y))?;
    let slot_idx = hit_row.slot_idx;
    let rec = slots.get(slot_idx)?;
    let prep = prepare_slot_row(
        template,
        slot_idx,
        rec,
        slots.len(),
        is_host,
        my_pid,
        host_player,
        player_names,
        adv_flags,
        meta,
        &ui.strings,
    );
    let row_rr = SubScreenInstance::root_rect(hit_row.rect_px, host);
    let mut ov = WidgetRenderOverlay::adaptive(None);
    ov.runtime_text = prep.runtime_text.clone();
    let rects =
        layout_px_rects_with_widgets_xy(&prep.arena, &prep.tree, prep.root, row_rr, ui_scale, &ov);

    // 5 组控件顺序检测：名称 / 种族 / 队伍 / 颜色 / 残障
    let controls: [(&str, PlayerSlotControl, SlotPopupKind, bool); 5] = [
        (
            "NameMenu",
            PlayerSlotControl::Name,
            SlotPopupKind::Name,
            true,
        ),
        (
            "RaceMenu",
            PlayerSlotControl::Race,
            SlotPopupKind::Race,
            prep.other_visible,
        ),
        (
            "TeamButton",
            PlayerSlotControl::Team,
            SlotPopupKind::Team,
            prep.other_visible,
        ),
        (
            "ColorButton",
            PlayerSlotControl::Color,
            SlotPopupKind::Color,
            prep.other_visible,
        ),
        (
            "HandicapMenu",
            PlayerSlotControl::Handicap,
            SlotPopupKind::Handicap,
            prep.other_visible,
        ),
    ];

    for (fname, ctrl, kind, vis) in controls {
        if !vis || (prep.enable_mask & ctrl.enable_bit()) == 0 {
            continue;
        }
        // 内嵌 `CMenu` 族：模板样式缺席＝结构化缺席，不展开（无证据几何不走工程回退菜单）。
        let cmenu_style = kind
            .cmenu_control()
            .and_then(|control| ui.cmenu_styles.get(control));
        if kind.is_cmenu() && cmenu_style.is_none() {
            continue;
        }
        let Some(local_r) = rects.iter().find_map(|&(fid, r)| {
            (prep.arena.body(fid).fdf_name.as_deref() == Some(fname)).then_some(r)
        }) else {
            continue;
        };
        let btn_px = [
            local_r[0] + hit_row.rect_px[0],
            local_r[1] + hit_row.rect_px[1],
            local_r[2] + hit_row.rect_px[0],
            local_r[3] + hit_row.rect_px[1],
        ];
        if point_in_rect(btn_px, x, y) {
            // 弹窗展开＝弹窗优先消费指针（E-0287 增补 P ② 渲染面：标题悬停清空）。
            ui.hovered_header = None;
            ui.active_popup = Some(build_popup(
                slot_idx,
                kind,
                btn_px,
                ui_scale,
                host_h_px,
                slots.len(),
                adv_flags,
                meta,
                &ui.strings,
                rec,
                cmenu_style,
            ));
            return Some((slot_idx, SlotMutation::VisualOnly));
        }
    }

    Some((slot_idx, SlotMutation::VisualOnly))
}

/// 展开下拉菜单项悬停推进（`menu_px` 内→命中项下标、外→`None`；变更返回 true）。
fn update_popup_hover(popup: &mut ActiveSlotPopup, x: f32, y: f32) -> bool {
    let next = if point_in_rect(popup.menu_px, x, y) {
        popup.item_pxs.iter().position(|r| point_in_rect(*r, x, y))
    } else {
        None
    };
    if popup.hover_idx != next {
        popup.hover_idx = next;
        true
    } else {
        false
    }
}

/// 屏 11 鼠标移动：更新展开下拉菜单的悬停项（返回是否需要重绘）。
pub fn handle_teamsetup_hover(ui: &mut TeamSetupUiState, x: f32, y: f32) -> bool {
    let Some(popup) = ui.active_popup.as_mut() else {
        return false;
    };
    update_popup_hover(popup, x, y)
}

/// 屏 11 鼠标移动·几何版：展开下拉菜单项悬停＋自定义势力标题悬停（E-0287 增补 P
/// 定谳②：鼠标落在标题矩形内→高亮色 `0xffffffff`、离开→主色 `0xfffed312`——
/// slot66 态门＝旗标块 0x200 HIGHLIGHTONMOUSEOVER ∧ 域A 0x10 悬停，禁用支优先于
/// 高亮支；标题悬停态由 [`TeamSetupUiState::hovered_header`] 承载、`composite_teamsetup`
/// 渲染消费 [`TEAMSETUP_HEADER_STYLE::text_color`]）。
///
/// 弹窗展开时弹窗优先消费（项悬停照旧、标题悬停清空）；`ts_px` 缺席（模板未装载/
/// 容器矩形未解）＝无标题可悬停。返回任一悬停态变更（需重绘）。
pub fn handle_teamsetup_hover_xy(
    ui: &mut TeamSetupUiState,
    slots: &[SlotRecord9B],
    ts_px: Option<[f32; 4]>,
    ui_scale: UiScale,
    meta: Option<&MapLobbyMeta>,
    x: f32,
    y: f32,
) -> bool {
    let mut changed = false;
    if let Some(popup) = ui.active_popup.as_mut() {
        changed |= update_popup_hover(popup, x, y);
    }
    // 标题悬停：弹窗展开时清空（弹窗优先消费指针）；否则按分组布局标题矩形命中
    // team 值（标准布局 headers 空＝无标题；容器外直接跳过布局求值）。
    let next_header = if ui.active_popup.is_some() {
        None
    } else {
        ts_px.and_then(|rect| {
            if !point_in_rect(rect, x, y) {
                return None;
            }
            compute_teamsetup_layout_xy(rect, ui_scale, slots, meta, &ui.strings)
                .headers
                .iter()
                .find(|h| point_in_rect(h.rect_px, x, y))
                .map(|h| h.team)
        })
    };
    if ui.hovered_header != next_header {
        ui.hovered_header = next_header;
        changed = true;
    }
    changed
}
