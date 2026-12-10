//! 屏 3/屏 4 按下焦点舞步推广 契约验收套件（MENU-FOCUS2-W，2026-12-10，R177；
//! E-0244④ 槽14 基座门＋E-0325 增补六事实㉓ 域B bit7 置位站普查＋E-0325 增补八①
//! 改派走查 消费；R174 CHATFOCUS-W 沿留「屏 3/4 空白处点击焦点面」清账刀）。
//!
//! - 权威面：`evidence/summaries/e0325i-kbdraw-ev.txt`（140/140 PASS；K9a/K9b
//!   CSlider/CScrollBar ctor `push 0x80` 站）＋`docs/evidence/e0325.md` 增补六事实㉓
//!   （槽43 试接 `0x6f0beed0` 体级＝域A bit0 缺省 1〔`0x6f0bde98`〕∧域B bit7 阻断；
//!   **bit7 置位站普查恰三类＝CSlider 拇指+滑条／CScrollBar inc+dec／屏 11
//!   ChatTextArea**——屏类无关静态链）＋`docs/evidence/e0244.md` 槽14 基座门焦点
//!   舞步段（屏根 CSimpleFrame/CScreenFrame 无舞步）＋`docs/evidence/e0169.md` 事实④
//!   （域B bit7=模态/锁定位·ctor 初始位；域A bit0=焦点位 ctor 缺省）。
//! - 勘正对象＝R169「屏 3/4 空白处点击焦点面」粗模型：屏 3 `handle_mouse_press_impl`
//!   非命中支 `blur_editbox()`／屏 4 `handle_press_at` 未命中支 `set_focused(false)`
//!   ＝与舞步证据相抵（空白处按下走屏根＝无舞步＝**零焦点写**，焦点保持）。命中
//!   注册控件（按钮/复选/下拉 ctor 无 bit7 站＝普查恰三类外）＝焦点移交→旧焦点
//!   槽44 失焦；命中改派旗控件（Slider 滑条+拇指／ScrollBar inc+dec）＝试接拒绝
//!   走改派路→查得帧移交（编辑框失焦方向同）。产品承载分两层：widget 层命中支
//!   （屏 3 `options_widgets` 三支）＋`consume_click` 注册控件命中支（屏 3/屏 4，
//!   相位近似＝槽14 按下舞步以 click 配对承载，单响等价）。
//! - TeamSetup 真控件族（屏 11）按下支＝`set_focused(false)` 粗模型**定谳对合**
//!   （按钮/下拉 ctor 无 bit7 站→试接接受→焦点移交→ChatEditBox 失焦；行为零改动
//!   ＝`lan.rs` 注记升级），由同域 `menu_chatroom_teamsetup_e0321` 回归守；屏 8
//!   LMJoin 空白失焦粗模型不在本窗屏域＝登记移交（`lan.rs` L206 未动）。
//! - 屏 4 `NewProfileEditBox`/三钮矩形＝ProfilePanel 自适应锚链（E-0315 C1），须
//!   真测叠层求解——屏 4 两向量 `#[cfg(feature = "fontraster")]` 段门（循
//!   `font_markup_e0111` 先例）；屏 3 向量默认档可跑。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读；真 MPQ 语料装配驱动产品缝。

use super::*;
use crate::menuflow::assemble::assemble_with_display_modes;
use crate::menuflow::{MenuConfig, PrefsStoreKind};
use std::path::{Path, PathBuf};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_KBDRAW_REL: &str = "evidence/summaries/e0325i-kbdraw-ev.txt";
const SUMMARY_KBDRAW_LEN: usize = 11_981;

fn repo_root() -> PathBuf {
    Path::new(ROOT).to_path_buf()
}

fn setup_screen(screen: u8) -> Option<MenuRuntime> {
    if !Path::new(CORPUS).join("War3.mpq").is_file() {
        println!("SKIP_ENV missing install corpus");
        return None;
    }
    let cfg = MenuConfig {
        datadir: Some(CORPUS.into()),
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut menu = assemble_with_display_modes(&cfg, || None).expect("assemble");
    menu.rt.mgr.current = Some(screen);
    Some(menu)
}

/// 带控件叠层布局矩形（px，y-down）——屏 3 须 `options_widgets` 叠层、屏 4 须
/// 真测叠层（E-0315 C1 ProfilePanel 锚链；R124 定谳），无叠层时控件矩形缺表。
fn widget_rects(menu: &mut MenuRuntime, screen: usize) -> Vec<([f32; 4], String)> {
    let slot = menu.slots[screen].as_ref().expect("槽装配在场");
    let ui = menu.ui_scale_xy();
    let ov = match screen {
        3 => menu
            .options_widgets
            .as_mut()
            .expect("options_widgets 在场")
            .build_render_overlay_xy(&menu.rt.mgr.arena, &slot.tree, slot.root, menu.host, ui),
        #[cfg(feature = "fontraster")]
        4 => {
            let mut ov = crate::render::WidgetRenderOverlay::adaptive(
                menu.text_measurer.as_ref().map(|mm| mm.handle().0),
            );
            if let Some(eb) = crate::menuflow::sp_profile::editbox_rect_px_xy(
                &menu.rt.mgr.arena,
                &slot.tree,
                slot.root,
                menu.host,
                ui,
                &ov,
            ) {
                let pb = menu.sp_profile.as_ref().expect("sp_profile 在场");
                ov.editbox_text = Some(pb.text_overlay_xy(eb, ui));
                ov.editbox_caret = pb.caret_overlay_xy(&slot.tree, eb, ui);
            }
            ov
        }
        // 非 fontraster 档（或其余屏值）＝无叠层（屏 4 向量 cfg 门内，本臂不服务）。
        _ => crate::render::WidgetRenderOverlay::adaptive(None),
    };
    crate::render::frameui::layout_px_rects_with_widgets_xy(
        &menu.rt.mgr.arena,
        &slot.tree,
        slot.root,
        menu.host,
        ui,
        &ov,
    )
    .into_iter()
    .map(|(id, r)| {
        (
            r,
            menu.rt
                .mgr
                .arena
                .body(id)
                .fdf_name
                .clone()
                .unwrap_or_default(),
        )
    })
    .collect()
}

fn named_rect(menu: &mut MenuRuntime, screen: usize, name: &str) -> [f32; 4] {
    widget_rects(menu, screen)
        .iter()
        .find_map(|&(r, ref n)| (n == name).then_some(r))
        .unwrap_or_else(|| panic!("{name} 布局矩形"))
}

fn center(r: [f32; 4]) -> (i32, i32) {
    (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32)
}

/// 空白点：排除屏根/背景全屏帧（CScreenFrame/CSimpleFrame＝舞步零焦点写本据，
/// 点击它们恰是「空白处」语义本体）后，取其余矩形 min 边界外推，并断言该点不在
/// 任一非全屏矩形内（widget 层与 `consume_click` 注册候选域双零命中）。
fn blank_point(menu: &mut MenuRuntime, screen: usize) -> (i32, i32) {
    let host_w = (menu.host.c[2] - menu.host.c[0]).max(1.0);
    let host_h = (menu.host.c[3] - menu.host.c[1]).max(1.0);
    let rects: Vec<[f32; 4]> = widget_rects(menu, screen)
        .into_iter()
        .filter(|&(r, _)| {
            let w = r[2] - r[0];
            let h = r[3] - r[1];
            !(w * h >= host_w * host_h * 0.95)
        })
        .map(|(r, _)| r)
        .collect();
    assert!(!rects.is_empty(), "{screen} 屏非全屏矩形非空");
    let (mut x0, mut y0) = (f32::MAX, f32::MAX);
    for &r in rects.iter() {
        x0 = x0.min(r[0]);
        y0 = y0.min(r[1]);
    }
    let bx = (x0 - 30.0).max(2.0);
    let by = (y0 - 30.0).max(2.0);
    for &r in rects.iter() {
        assert!(
            !(bx >= r[0] && bx <= r[2] && by >= r[1] && by <= r[3]),
            "空白点 ({bx},{by}) 落在矩形 {r:?} 内＝推点失效（语料变动时改用诊断读数钉点）"
        );
    }
    (bx as i32, by as i32)
}

// ─────────────────────────
// T0：证据身份钉（域B bit7 置位站普查＋槽43 试接体级＋域A ctor 缺省）
// ─────────────────────────

#[test]
fn t0_evidence_pins_bit7_station_census() {
    let root = repo_root();
    // e0325i 摘要（增补六；raw 纯 LF＝LF 同长）。
    let raw = std::fs::read(root.join(SUMMARY_KBDRAW_REL)).expect("e0325i-kbdraw-ev 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_KBDRAW_LEN, "摘要 11,981 B");
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 140, "140/140 PASS");
    assert!(
        sb.contains("K9a CSlider ctor push 0x80×2（拇指 0x6f0aaf41＋滑条自身 0x6f0aaf86）"),
        "CSlider ctor bit7 置位站锚"
    );
    assert!(
        sb.contains("K9b CScrollBar ctor push 0x80×2（inc/dec 每钮一次）"),
        "CScrollBar ctor bit7 置位站锚"
    );
    assert!(
        sb.contains("K6a 槽43=域A(1)∧域B(0x80) 双谓词"),
        "槽43 接受/改派双谓词锚"
    );
    // E-0325 详情档：事实㉓ 域缺省与 bit7 置位站恰三类（屏类无关静态链＝本刀推广依据）。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    assert!(
        e0325.contains("CControl 基 ctor `FUN_6f0bddc0`：`FUN_6f0be2d0(1)`（站 0x6f0bde98，**域A bit0 全控件缺省 1**）"),
        "域A bit0 ctor 缺省锚"
    );
    assert!(
        e0325.contains("**域B bit7 置位站三类：CSlider ctor 拇指（push 0x80 站 0x6f0aaf41）＋滑条自身（0x6f0aaf86）；CScrollBar ctor inc/dec 每钮一次（恰 2 站）；CTextArea ctor 零域B 写（FUN_6f0be300 零调用）**"),
        "bit7 置位站普查恰三类锚"
    );
    assert!(
        e0325.contains("谓词极性＝`(域&mask)==mask` 正极性"),
        "槽43 谓词极性锚"
    );
    // E-0244 详情档：槽14 基座门＝按下触发焦点舞步；屏根无舞步。
    let e0244 =
        std::fs::read_to_string(root.join("docs/evidence/e0244.md")).expect("e0244.md 应存在");
    assert!(
        e0244.contains("焦点舞步（**FUN_6f09cca0**"),
        "槽14 基座门焦点舞步锚"
    );
    assert!(
        e0244.contains("CSimpleFrame**：槽14=0x6f0b9b50"),
        "屏根 CSimpleFrame 槽14 rect 自测锚（空白处无舞步依据）"
    );
    // E-0169 详情档：域B bit7＝模态/锁定位·焦点获取阻断门。
    let e0169 =
        std::fs::read_to_string(root.join("docs/evidence/e0169.md")).expect("e0169.md 应存在");
    assert!(
        e0169.contains("bit7(0x80)=**模态/锁定位**（133 站：FUN_6f0bec20/0x6f0beed0 焦点获取阻断门；CSlider/CScrollBar ctor 初始位）"),
        "域B bit7 阻断门锚"
    );
}

// ─────────────────────────
// T1：屏 3 空白处按下＝零焦点写（焦点保持＋键入照常；勘正主体）
// ─────────────────────────

#[test]
fn t1_screen3_blank_press_keeps_focus_and_typing() {
    let Some(mut menu) = setup_screen(3) else {
        return;
    };
    menu.options_widgets
        .as_mut()
        .expect("options_widgets 装配在场")
        .sync_panel_visibility(&mut menu.rt.mgr.arena, 0);
    let eb = named_rect(&mut menu, 3, "GamePortEditBox");
    let (ex, ey) = center(eb);
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    {
        let ow = menu.options_widgets.as_ref().unwrap();
        assert!(ow.focused_editbox.is_some(), "编辑框命中＝舞步接受支获焦");
        assert!(ow.editbox_text("GamePortEditBox").is_some());
    }
    let (bx, by) = blank_point(&mut menu, 3);
    feed_button(&mut menu, InputOrigin::Host, 1, true, bx, by);
    feed_button(&mut menu, InputOrigin::Host, 1, false, bx, by);
    {
        let ow = menu.options_widgets.as_ref().unwrap();
        assert!(
            ow.focused_editbox.is_some(),
            "空白处按下＝屏根无舞步零焦点写⇒焦点保持（勘正 R169 粗模型 blur_editbox）"
        );
    }
    // 同构屏键入验证面：焦点保持⇒键入照常入框（Backspace/字符双臂）。
    let ch = menu
        .options_widgets
        .as_mut()
        .unwrap()
        .handle_char_input('7');
    assert!(ch.is_some(), "焦点保持⇒字符臂消费");
    let bk = menu
        .options_widgets
        .as_mut()
        .unwrap()
        .handle_edit_key(0x202);
    assert!(bk.is_some(), "焦点保持⇒Backspace 臂消费");
}

// ─────────────────────────
// T2：屏 3 注册按钮命中（consume_click 支）＝焦点移交→编辑框失焦（相位近似承载）
// ─────────────────────────

#[test]
fn t2_screen3_registered_button_click_blurs_editbox() {
    let Some(mut menu) = setup_screen(3) else {
        return;
    };
    menu.options_widgets
        .as_mut()
        .expect("options_widgets 装配在场")
        .sync_panel_visibility(&mut menu.rt.mgr.arena, 0);
    let eb = named_rect(&mut menu, 3, "GamePortEditBox");
    let (ex, ey) = center(eb);
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    assert!(
        menu.options_widgets
            .as_ref()
            .unwrap()
            .focused_editbox
            .is_some(),
        "前置：编辑框获焦就位"
    );
    let cancel = named_rect(&mut menu, 3, "CancelButton");
    let (cx, cy) = center(cancel);
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    feed_button(&mut menu, InputOrigin::Host, 1, false, cx, cy);
    {
        let ow = menu.options_widgets.as_ref().unwrap();
        assert!(
            ow.focused_editbox.is_none(),
            "CancelButton 命中＝consume_click 屏 3 支焦点移交承载→编辑框失焦（E-0169④ ctor 无 bit7 站⇒槽43 试接接受）"
        );
    }
}

// ─────────────────────────
// T3（fontraster 门）：屏 4 空白处按下＝零焦点写（焦点保持＋键入照常；勘正主体）
// ─────────────────────────

#[cfg(feature = "fontraster")]
#[test]
fn t3_screen4_blank_press_keeps_focus_and_typing() {
    let Some(mut menu) = setup_screen(4) else {
        return;
    };
    let slot = menu.slots[4].as_ref().expect("屏 4 槽装配在场");
    let overlay = crate::render::WidgetRenderOverlay::adaptive(
        menu.text_measurer.as_ref().map(|mm| mm.handle().0),
    );
    let eb = crate::menuflow::sp_profile::editbox_rect_px_xy(
        &menu.rt.mgr.arena,
        &slot.tree,
        slot.root,
        menu.host,
        menu.ui_scale_xy(),
        &overlay,
    )
    .expect("NewProfileEditBox 矩形（真测叠层求解）");
    let (ex, ey) = center(eb);
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    {
        let pb = menu.sp_profile.as_ref().unwrap();
        assert!(pb.edit.focused, "编辑框命中＝槽14 覆写接受支获焦");
        assert!(pb.edit.caret_visible, "弹层显隐＝光标帧显");
    }
    let (bx, by) = blank_point(&mut menu, 4);
    feed_button(&mut menu, InputOrigin::Host, 1, true, bx, by);
    feed_button(&mut menu, InputOrigin::Host, 1, false, bx, by);
    {
        let pb = menu.sp_profile.as_mut().unwrap();
        assert!(
            pb.edit.focused,
            "空白处按下＝屏根无舞步零焦点写⇒焦点保持（勘正 R169 粗模型 set_focused(false)）"
        );
        assert!(pb.edit.caret_visible, "焦点保持＝光标帧不被隐藏");
        assert!(pb.handle_char('x'), "焦点保持⇒键入照常");
        assert_eq!(pb.edit.text, "x", "键入落在 NewProfileEditBox");
    }
}

// ─────────────────────────
// T4（fontraster 门）：屏 4 AddProfileButton 命中（consume_click 支）＝焦点移交→编辑框失焦
// ─────────────────────────

#[cfg(feature = "fontraster")]
#[test]
fn t4_screen4_add_button_click_blurs_editbox() {
    let Some(mut menu) = setup_screen(4) else {
        return;
    };
    // 矩形两枚先行提取（slot 借用收口后再喂入——借用链不跨 feed_button）。
    let (ex, ey, ax, ay) = {
        let slot = menu.slots[4].as_ref().expect("屏 4 槽装配在场");
        let overlay = crate::render::WidgetRenderOverlay::adaptive(
            menu.text_measurer.as_ref().map(|mm| mm.handle().0),
        );
        let eb = crate::menuflow::sp_profile::editbox_rect_px_xy(
            &menu.rt.mgr.arena,
            &slot.tree,
            slot.root,
            menu.host,
            menu.ui_scale_xy(),
            &overlay,
        )
        .expect("NewProfileEditBox 矩形");
        // 注册按钮矩形＝consume_click 同源（layout_px_rects_with_widgets_xy＋真测叠层，
        // E-0315 C1 求解器面——R124 定谳：无叠层时三钮 RECT 缺表）。
        let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
            &menu.rt.mgr.arena,
            &slot.tree,
            slot.root,
            menu.host,
            menu.ui_scale_xy(),
            &overlay,
        );
        let add = rects
            .iter()
            .find_map(|&(id, r)| {
                (menu.rt.mgr.arena.body(id).fdf_name.as_deref() == Some("AddProfileButton"))
                    .then_some(r)
            })
            .expect("AddProfileButton 布局矩形（真测叠层）");
        let (ex, ey) = center(eb);
        let (ax, ay) = center(add);
        (ex, ey, ax, ay)
    };
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    assert!(
        menu.sp_profile.as_ref().unwrap().edit.focused,
        "前置：编辑框获焦就位"
    );
    feed_button(&mut menu, InputOrigin::Host, 1, true, ax, ay);
    feed_button(&mut menu, InputOrigin::Host, 1, false, ax, ay);
    {
        let pb = menu.sp_profile.as_ref().unwrap();
        assert!(
            !pb.edit.focused,
            "AddProfileButton 命中＝consume_click 屏 4 支焦点移交承载→编辑框失焦（E-0169④ ctor 无 bit7 站⇒槽43 试接接受）"
        );
    }
}
