//! R160 屏 3 生产路由回归。E-0337 D1/D2/E1–E3、E-0315④⑤、E-0334④。

use super::*;
use crate::devchain::backend::ModeRecord;
use crate::glue::evtrt::ActionEvent;
use crate::glue::widgets::DisplayModeEntry;
use crate::menuflow::assemble::assemble_with_display_modes;
use crate::menuflow::host_display::finalize_mode_table;
use crate::menuflow::{MenuConfig, PrefsStoreKind};
use crate::render::{layout_px_rects_with_widgets_xy, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn setup(modes: Option<Vec<DisplayModeEntry>>) -> Option<MenuRuntime> {
    if !std::path::Path::new(CORPUS).join("War3.mpq").is_file() {
        println!("SKIP_ENV missing install corpus");
        return None;
    }
    let cfg = MenuConfig {
        datadir: Some(CORPUS.into()),
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut menu = assemble_with_display_modes(&cfg, || modes).expect("assemble");
    let slot = menu.slots[2].as_ref().unwrap();
    let rects = layout_px_rects_xy(
        &menu.rt.mgr.arena,
        &slot.tree,
        slot.root,
        menu.host,
        menu.ui_scale_xy(),
    );
    let enter = center(named_rect(&menu.rt.mgr.arena, &rects, "OptionsButton").unwrap());
    click(&mut menu, enter);
    menu.pump_case_timers(2.0);
    assert_eq!(menu.rt.mgr.current, Some(3));
    Some(menu)
}

fn edge(menu: &mut MenuRuntime, (x, y): (i32, i32), down: bool) {
    feed_button(menu, InputOrigin::Host, 1, down, x, y);
}

fn click(menu: &mut MenuRuntime, point: (i32, i32)) {
    edge(menu, point, true);
    edge(menu, point, false);
}

fn center([x0, y0, x1, y1]: [f32; 4]) -> (i32, i32) {
    (((x0 + x1) * 0.5) as i32, ((y0 + y1) * 0.5) as i32)
}

fn named_rect(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(id, rect)| (arena.body(id).fdf_name.as_deref() == Some(name)).then_some(rect))
}

fn rect(menu: &mut MenuRuntime, name: &str) -> Option<[f32; 4]> {
    let scale = menu.ui_scale_xy();
    let ow = menu.options_widgets.as_mut().unwrap();
    let slot = menu.slots[3].as_ref().unwrap();
    let arena = &menu.rt.mgr.arena;
    let (tree, root, overlay) = if ow.confirm.open {
        (
            ow.confirm_tree.as_ref().unwrap(),
            ow.confirm_root.unwrap(),
            WidgetRenderOverlay::adaptive(ow.text_measurer.map(|h| h.0)),
        )
    } else {
        (
            &slot.tree,
            slot.root,
            ow.build_render_overlay_xy(arena, &slot.tree, slot.root, menu.host, scale),
        )
    };
    let rects = layout_px_rects_with_widgets_xy(arena, tree, root, menu.host, scale, &overlay);
    named_rect(arena, &rects, name)
}

fn click_named(menu: &mut MenuRuntime, name: &str) {
    let point = center(rect(menu, name).unwrap_or_else(|| panic!("{name} rect")));
    println!("resolution test click {name} at {point:?}");
    click(menu, point);
}

fn item(menu: &mut MenuRuntime, index: usize) -> (i32, i32) {
    let scale = menu.ui_scale_xy();
    let ow = menu.options_widgets.as_mut().unwrap();
    let slot = menu.slots[3].as_ref().unwrap();
    let popup = ow
        .build_render_overlay_xy(&menu.rt.mgr.arena, &slot.tree, slot.root, menu.host, scale)
        .open_popup
        .expect("visible popup");
    center(popup.item_px[index])
}

#[test]
fn menu_resolution_popup_e0337w_production_clicks_and_ok() {
    let row = |w, h, bpp, freq| ModeRecord {
        adapter: 0,
        mode_idx: 0,
        w,
        h,
        bpp,
        freq,
    };
    let rows = [
        row(800, 600, 16, 60),
        row(1024, 768, 32, 60),
        row(320, 240, 32, 75),
        row(1024, 768, 32, 75),
    ];
    let modes = finalize_mode_table(&rows);
    println!(
        "resolution test source rows={} projected={}",
        rows.len(),
        modes.len()
    );
    assert_eq!(modes.len(), 2);
    let Some(mut menu) = setup(Some(modes)) else {
        return;
    };
    assert!(rect(&mut menu, "ResolutionMenu").is_none());
    click_named(&mut menu, "VideoButton");
    let res = menu.rt.mgr.arena.find_child("ResolutionMenu").unwrap();
    let anim = menu.rt.mgr.arena.find_child("AnimQualityMenu").unwrap();
    let state = menu.options_widgets.as_ref().unwrap();
    assert_eq!(state.active_tab, Some(1));
    assert_eq!(state.popups[&res].3.items, ["800x600x16", "1024x768x32"]);

    let miss = (489, 236);
    click(&mut menu, miss);
    assert!(menu.options_widgets.as_ref().unwrap().open_popup.is_none());
    #[cfg(feature = "fontraster")]
    let anim_points = [(170, 236), (243, 236), (320, 236)];
    #[cfg(not(feature = "fontraster"))]
    let anim_points = [center(rect(&mut menu, "AnimQualityMenu").unwrap())];
    for point in anim_points {
        click(&mut menu, point);
        let state = menu.options_widgets.as_ref().unwrap();
        assert_eq!(state.open_popup, Some(anim), "R160 point {point:?}");
        assert_eq!(state.popups[&anim].3.items.len(), 3);
        assert!(!state.popups[&res].3.open);
        click(&mut menu, miss);
    }

    let title = center(rect(&mut menu, "ResolutionMenu").unwrap());
    let rejection_count = menu.tally.rejected;
    edge(&mut menu, title, true);
    assert!(menu.options_widgets.as_ref().unwrap().open_popup.is_none());
    edge(&mut menu, miss, false);
    assert!(menu.options_widgets.as_ref().unwrap().open_popup.is_none());
    assert_eq!(menu.tally.rejected, rejection_count);
    click(&mut menu, title);
    assert_eq!(menu.options_widgets.as_ref().unwrap().open_popup, Some(res));
    assert_eq!(menu.tally.rejected, rejection_count);

    let next = item(&mut menu, 1);
    click(&mut menu, next);
    assert!(menu.options_widgets.as_ref().unwrap().confirm.open);
    click_named(&mut menu, "ConfirmCancelButton");
    assert_eq!(
        menu.options_widgets
            .as_ref()
            .unwrap()
            .popup_selected("ResolutionMenu"),
        Some(0)
    );
    click(&mut menu, title);
    let next = item(&mut menu, 1);
    click(&mut menu, next);
    let before_confirm = menu.rt.log.len();
    click_named(&mut menu, "ConfirmOKButton");
    assert_eq!(menu.options_widgets.as_ref().unwrap().committed_mode, 1);
    assert_eq!(menu.tally.rejected, rejection_count);
    assert!(!menu.rt.log[before_confirm..]
        .iter()
        .any(|e| matches!(e, ActionEvent::PrefWritten { id: 0..=4, .. })));

    let before_ok = menu.rt.log.len();
    click_named(&mut menu, "OKButton");
    let events = &menu.rt.log[before_ok..];
    let broadcast = events
        .iter()
        .position(|e| matches!(e, ActionEvent::PrefSaveBroadcast))
        .unwrap();
    let writes: Vec<_> = events[..broadcast]
        .iter()
        .filter_map(|e| match e {
            ActionEvent::PrefWritten { id, value } if *id <= 4 => Some((*id, *value)),
            _ => None,
        })
        .collect();
    assert_eq!(writes, [(0, 1024), (1, 768), (2, 32), (3, 0), (4, 75)]);
}

#[test]
fn menu_resolution_popup_e0337w_unavailable_and_disabled() {
    for modes in [
        None,
        Some(Vec::new()),
        Some(finalize_mode_table(&[ModeRecord {
            adapter: 0,
            mode_idx: 0,
            w: 800,
            h: 600,
            bpp: 16,
            freq: 60,
        }])),
    ] {
        let empty = modes.as_ref().is_none_or(Vec::is_empty);
        let Some(mut menu) = setup(modes) else { return };
        let res = menu.rt.mgr.arena.find_child("ResolutionMenu").unwrap();
        click_named(&mut menu, "VideoButton");
        let title = center(rect(&mut menu, "ResolutionMenu").unwrap());
        let ow = menu.options_widgets.as_mut().unwrap();
        assert_eq!(ow.popups[&res].3.items.is_empty(), empty);
        if !empty {
            ow.popups.get_mut(&res).unwrap().3.enabled = false;
        }
        click(&mut menu, title);
        assert!(!menu.options_widgets.as_ref().unwrap().popups[&res].3.open);
        assert!(menu.options_widgets.as_ref().unwrap().open_popup.is_none());
        click_named(&mut menu, "GameplayButton");
        assert!(rect(&mut menu, "ResolutionMenu").is_none());
        click(&mut menu, title);
        assert!(menu.options_widgets.as_ref().unwrap().open_popup.is_none());
    }
}
