//! E-0315 选项页布局与通用表单控件消费刀验收套件（M15，2026-12-02）。
//!
//! 覆盖契约 C1–C5 与 `probe_e0315_options_widgets_emu.py` 64/64 Unicorn 真字节对拍向量：
//! - T1：C1 自适应文本宽高（`CTextFrame::sub[6/7]`）＋真语料 `OptionsMenu.fdf` 三子面板全控件矩形解算；
//! - T2：C2 `CCheckBox` 四态状态机与勾选高亮 quad 发射；
//! - T3：C3 `CSlider` 7 组真字节步进/钳制/Thumb 偏移逐位对拍＋真语料 Thumb 实移；
//! - T4：C4 `CPopupMenu`+`CMenu::Layout` 3 组向量＋`FUN_6f29be20` 显示模式匹配＋Options 11 下拉框填充；
//! - T5：C5 `CEditBox` 内缩/限长/编辑＋`COptionsConfirmDialog` 15s/1.0s 倒计时确认与超时自动回滚；
//! - T6：`menuflow` 真语料端到端 Options 全链（三 Tab 切换/表单鼠标点击拖拽/下拉/键入/确认弹窗）。

use std::collections::HashMap;
use std::path::Path;

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{text_extent_e0315, LayoutRect, TEXT_MIN_EXTENT, TEXT_ZERO_EPS};
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::widgets::{
    match_display_mode, CheckBoxState, CheckHighlightMode, ConfirmOutcome, DisplayModeEntry,
    EditBoxState, OptionsConfirmState, PopupMenuState, SliderLayout, SliderState,
    EVENT_CHECKBOX_CHANGED, EVENT_MENU_SELECTION_CHANGED, EVENT_SLIDER_CHANGED,
    OPTIONS_CONFIRM_COUNTDOWN_SECS,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::options_widgets::{OptionsWidgetEffect, OptionsWidgetsState};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{
    backdrop_background, emit_open_popup_overlay_after_text, layout_px_rects_with_widgets,
    walk_screen_with_widgets, SLOT9_GUARD_VISIBLE_MASK, SOLID_WHITE_TEX_KEY,
};

const HOST_W: f32 = 800.0;
const HOST_H: f32 = 600.0;
const UI_SCALE: f32 = HOST_W / 0.8;

fn host_rect() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, HOST_H, HOST_W],
    }
}

fn corpus_root() -> Option<std::path::PathBuf> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    p.is_dir().then_some(p)
}

fn read_mpq(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> Vec<u8> {
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = chain
        .open_file(name.as_bytes(), 0, gamedir)
        .expect("open_file")
    else {
        panic!("missing archive file {name}");
    };
    let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
    let mut buf = vec![0u8; size];
    let mut done = 0;
    while done < size {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .unwrap();
        assert!(n > 0);
        done += n;
    }
    buf
}

fn load_options_screen_corpus() -> Option<(
    TreeCompiler,
    FrameArena,
    war3::fdf::tree::FrameTree,
    war3::fdf::cframe::FrameId,
)> {
    let root_dir = corpus_root()?;
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = Path::new(opened.root.base());

    let toc = String::from_utf8_lossy(&read_mpq(&mut chain, gamedir, "UI\\FrameDef\\FrameDef.toc"))
        .into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    let game_dll = war3::pe::PeImage::parse(&game_dll_bytes).expect("parse Game.dll");
    let dfa = Dfa::from_pe(&game_dll).expect("dfa");
    let faces = ValueFaces::from_pe(&game_dll).expect("faces");

    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, gamedir, p))
    })
    .expect("Definitions::load");
    let compiler = defs.compiler().expect("Definitions::compiler");
    let tree = compiler
        .build("OptionsMenu", &dfa, &faces)
        .expect("build OptionsMenu");
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    arena.register_child_name("OptionsMenu", root);
    Some((compiler, arena, tree, root))
}

#[test]
fn t1_adaptive_text_and_options_three_panels_rects() {
    // T1a: 逐位对拍 probe_e0315 Q1-1a..1d
    assert_eq!(TEXT_ZERO_EPS.to_bits(), 0x3480_0000);
    assert_eq!(TEXT_MIN_EXTENT.to_bits(), 0x33d6_bf95);
    assert_eq!(
        text_extent_e0315(1.0, Some(0.25), Some(0.1875)).to_bits(),
        0.25f32.to_bits()
    );
    assert_eq!(
        text_extent_e0315(1.0, Some(0.0), None).to_bits(),
        0x33d6_bf95
    );
    assert_eq!(
        text_extent_e0315(1.0, None, Some(0.1875)).to_bits(),
        0.1875f32.to_bits()
    );
    assert_eq!(
        text_extent_e0315(1.0, Some(0.0), Some(0.0)).to_bits(),
        0x33d6_bf95
    );

    // T1b: 真语料 OptionsMenu.fdf 三面板下全部核心控件均可解出合法 800x600 矩形（闭 E-0289 未决④）
    let Some((defs, mut arena, tree, root)) = load_options_screen_corpus() else {
        return;
    };
    let mut prefs = RuntimePreferences::new();
    let resolve_str = |k: &str| {
        defs.strings()
            .ok()
            .and_then(|s| s.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    // 入场未选 tab（E-0016 ctor `[+0x16c]=3` × E-0167② `COptionsMenu::slot55` 三次 `vt+0xd0`）：
    // 三左子面板全带隐藏位，未选 tab 时不产生左子面板控件矩形、不发射编辑框文字叠层。
    assert_eq!(
        ow.active_tab, None,
        "assemble initial active_tab must be None"
    );
    for panel_name in ["GameplayPanel", "VideoPanel", "SoundPanel"] {
        let pfid = arena.find_child(panel_name).expect(panel_name);
        assert_ne!(
            arena.body(pfid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0,
            "{panel_name} must be hidden on initial Options entry"
        );
    }
    let init_ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    let init_rects: HashMap<_, _> =
        layout_px_rects_with_widgets(&arena, &tree, root, host_rect(), UI_SCALE, &init_ov)
            .into_iter()
            .collect();
    for hidden_ctrl in [
        "GameplayOptionsTitle",
        "VideoOptionsTitle",
        "SoundOptionsTitle",
    ] {
        let fid = arena.find_child(hidden_ctrl).expect(hidden_ctrl);
        assert!(
            !init_rects.contains_key(&fid),
            "initial entry must not lay out hidden panel control {hidden_ctrl}"
        );
    }
    assert!(
        init_ov.editbox_text.is_none(),
        "initial entry must not emit GamePortEditBox overlay while GameplayPanel is hidden"
    );

    let per_tab: [(u8, &[&str]); 3] = [
        (
            0,
            &[
                "GameplayOptionsTitle",
                "MouseScrollSlider",
                "MouseScrollDisableCheckBox",
                "KeyScrollSlider",
                "TooltipsCheckBox",
                "GamePortEditBox",
                "ChatSupportMenu",
            ],
        ),
        (
            1,
            &[
                "VideoOptionsTitle",
                "GammaSlider",
                "ResolutionMenu",
                "ModelDetailMenu",
                "TextureQualityMenu",
                "SpellFilterMenu",
            ],
        ),
        (
            2,
            &[
                "SoundOptionsTitle",
                "SoundCheckBox",
                "SoundVolumeSlider",
                "MusicCheckBox",
                "MusicVolumeSlider",
                "AmbientCheckBox",
                "ProviderMenu",
            ],
        ),
    ];

    for (tab, names) in per_tab {
        ow.sync_panel_visibility(&mut arena, tab);
        let overlay = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
        let rects: HashMap<_, _> =
            layout_px_rects_with_widgets(&arena, &tree, root, host_rect(), UI_SCALE, &overlay)
                .into_iter()
                .collect();
        for &name in names {
            let fid = arena
                .find_child(name)
                .unwrap_or_else(|| panic!("missing frame {name}"));
            let r = rects
                .get(&fid)
                .unwrap_or_else(|| panic!("tab {tab}: frame {name} layout unsolved!"));
            let w = r[2] - r[0];
            let h = r[3] - r[1];
            assert!(
                w > 0.0
                    && h > 0.0
                    && r[0] >= 0.0
                    && r[1] >= 0.0
                    && r[2] <= HOST_W + 1.0
                    && r[3] <= HOST_H + 1.0,
                "tab {tab} frame {name} out of bounds: {r:?}"
            );
        }
    }
}

#[test]
fn t2_checkbox_state_machine_and_highlight_quad_emit() {
    // 四态对拍 probe_e0315 Q2-1..4
    let mut cb = CheckBoxState::new(true, false);
    assert_eq!(cb.visible_highlight(), CheckHighlightMode::None);
    let ev1 = cb.click_toggle().expect("toggle 1");
    assert_eq!(ev1.key, EVENT_CHECKBOX_CHANGED);
    assert!(ev1.checked);
    assert_eq!(cb.visible_highlight(), CheckHighlightMode::Normal);

    let ev2 = cb.click_toggle().expect("toggle 2");
    assert_eq!(ev2.key, EVENT_CHECKBOX_CHANGED);
    assert!(!ev2.checked);
    assert_eq!(cb.visible_highlight(), CheckHighlightMode::None);

    let dis_checked = CheckBoxState::new(false, true);
    assert_eq!(
        dis_checked.visible_highlight(),
        CheckHighlightMode::Disabled
    );
    let dis_unchecked = CheckBoxState::new(false, false);
    assert_eq!(dis_unchecked.visible_highlight(), CheckHighlightMode::None);

    // 真语料渲染验证：SoundCheckBox 勾选时比未勾选多出 CheckBoxCheckHighlight quad
    let Some((defs, mut arena, tree, root)) = load_options_screen_corpus() else {
        return;
    };
    let mut prefs = RuntimePreferences::new();
    let resolve_str = |k: &str| {
        defs.strings()
            .ok()
            .and_then(|s| s.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    ow.sync_panel_visibility(&mut arena, 2); // SoundPanel
    let scb_fid = arena.find_child("SoundCheckBox").expect("SoundCheckBox");

    let mut ov_off = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    ov_off.checked_frames.remove(&scb_fid);
    let dl_off = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        host_rect(),
        UI_SCALE,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov_off),
    );

    let mut ov_on = ov_off;
    ov_on.checked_frames.insert(scb_fid);
    let dl_on = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        host_rect(),
        UI_SCALE,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov_on),
    );
    assert_eq!(
        dl_on.quads.len(),
        dl_off.quads.len() + 1,
        "checking SoundCheckBox must emit exactly 1 CheckBoxCheckHighlight quad"
    );
}

#[test]
fn t3_slider_unicorn_vectors_and_thumb_translation() {
    // 7 组来自 probe_e0315_options_widgets_emu.py 的真字节向量逐位对拍
    let vectors: [(&str, SliderLayout, f32, f32, f32, bool, f32, f32, f32, f32); 7] = [
        (
            "H-0%-clamp",
            SliderLayout::Horizontal,
            0.0,
            100.0,
            1.0,
            true,
            0.050,
            0.100,
            0.287,
            0.0,
        ),
        (
            "H-50%-step1",
            SliderLayout::Horizontal,
            0.0,
            100.0,
            1.0,
            true,
            0.100 + 0.5 * (0.287 - 0.016),
            0.100,
            0.287,
            50.0,
        ),
        (
            "H-37.6%-round",
            SliderLayout::Horizontal,
            0.0,
            100.0,
            1.0,
            true,
            0.100 + 0.376 * (0.287 - 0.016),
            0.100,
            0.287,
            38.0,
        ),
        (
            "H-100%-clamp",
            SliderLayout::Horizontal,
            0.0,
            100.0,
            1.0,
            true,
            0.500,
            0.100,
            0.287,
            100.0,
        ),
        (
            "H-unstepped",
            SliderLayout::Horizontal,
            0.0,
            100.0,
            1.0,
            false,
            0.100 + 0.333 * (0.287 - 0.016),
            0.100,
            0.287,
            33.3,
        ),
        (
            "H-neg-step5",
            SliderLayout::Horizontal,
            -50.0,
            50.0,
            5.0,
            true,
            0.100 + 0.22 * (0.287 - 0.016),
            0.100,
            0.287,
            -30.0,
        ),
        (
            "V-40%-step2",
            SliderLayout::Vertical,
            0.0,
            20.0,
            2.0,
            true,
            0.200 + 0.40 * (0.200 - 0.016),
            0.200,
            0.200,
            8.0,
        ),
    ];

    for (label, layout, min, max, step, stepped, coord, origin, sl_len, exp_val) in vectors {
        let mut sl = SliderState {
            layout,
            min,
            max,
            value: 0.0,
            step_size: step,
            stepped,
        };
        let ev = sl.set_value_from_coord(coord, origin, sl_len, 0.016);
        assert_eq!(ev.key, EVENT_SLIDER_CHANGED, "{label}");
        assert!(
            (ev.value - exp_val).abs() < 1e-4,
            "{label}: got {} exp {}",
            ev.value,
            exp_val
        );
        let off = sl.thumb_offset(sl_len, 0.016);
        let exp_off = (sl_len - 0.016) * ((ev.value - min) / (max - min));
        assert_eq!(off.to_bits(), exp_off.to_bits(), "{label} thumb_offset");
    }

    // 真语料：MouseScrollSlider 值从 0 → 50 → 100，Thumb 矩形左沿按比例平移
    let Some((defs, mut arena, tree, root)) = load_options_screen_corpus() else {
        return;
    };
    let mut prefs = RuntimePreferences::new();
    let resolve_str = |k: &str| {
        defs.strings()
            .ok()
            .and_then(|s| s.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    ow.sync_panel_visibility(&mut arena, 0);
    let sfid = arena.find_child("MouseScrollSlider").expect("slider");
    let thumb_fid = arena
        .children(sfid)
        .into_iter()
        .find(|c| arena.body(*c).fdf_name.as_deref() == Some("StandardThumbButtonTemplate"))
        .expect("thumb child");

    let mut xs = Vec::new();
    for val in [0.0f32, 50.0, 100.0] {
        ow.sliders.get_mut(&sfid).unwrap().3.set_value(val, false);
        let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
        let rects: HashMap<_, _> =
            layout_px_rects_with_widgets(&arena, &tree, root, host_rect(), UI_SCALE, &ov)
                .into_iter()
                .collect();
        let tr = rects.get(&thumb_fid).expect("thumb rect");
        xs.push(tr[0]);
    }
    assert!(
        xs[1] > xs[0] + 100.0 && xs[2] > xs[1] + 100.0,
        "thumb x={xs:?}"
    );
}

#[test]
fn t4_popup_menu_layout_display_mode_and_options_items() {
    // CMenu::Layout 3 组向量对拍 probe_e0315 Q4-1..3
    let mut pm = PopupMenuState::default();
    for t in ["Low", "Medium", "High"] {
        pm.add_item(t);
    }
    assert_eq!(pm.selected, Some(0));
    pm.open_menu(0.1775);
    let lay = pm.layout_menu(&[0.11, 0.21, 0.15]);
    assert_eq!(
        lay.height.to_bits(),
        (3.0f32 * 0.016 + 0.009 * 2.0).to_bits()
    );
    assert_eq!(lay.width.to_bits(), (0.21f32 + 0.009 * 2.0).to_bits());
    assert_eq!(lay.items[0].anchor_left, 0);
    assert_eq!(lay.items[0].offset_y.to_bits(), (-0.009f32).to_bits());
    assert_eq!(
        lay.items[2].offset_y.to_bits(),
        (-(2.0f32 * 0.016) - 0.009).to_bits()
    );

    pm.open_menu(0.300);
    let lay_min = pm.layout_menu(&[0.11, 0.21, 0.15]);
    assert_eq!(lay_min.width.to_bits(), 0.300f32.to_bits());

    pm.bottom_up = true;
    let lay_bu = pm.layout_menu(&[0.11, 0.21, 0.15]);
    assert_eq!(lay_bu.items[0].anchor_left, 6);
    assert_eq!(
        lay_bu.items[2].offset_y.to_bits(),
        (2.0f32 * 0.016 + 0.009).to_bits()
    );

    let ev = pm.pick_item(2).expect("selection changed");
    assert_eq!(ev.key, EVENT_MENU_SELECTION_CHANGED);
    assert_eq!(ev.index, 2);
    assert_eq!(pm.title_text(), "High");
    assert!(!pm.open);

    // FUN_6f29be20 显示模式匹配对拍 probe_e0315 Q4-4
    // （E-0337 事实③④勘正：第 4 维=p0 组维=偏好 id3 adapter——源行 p0 恒 0，
    // adapter≠0 零匹配；refresh 是去重择优维非匹配维，无近似回退。）
    let modes = [
        DisplayModeEntry {
            refresh: 60,
            width: 800,
            height: 600,
            bpp: 32,
        },
        DisplayModeEntry {
            refresh: 60,
            width: 1024,
            height: 768,
            bpp: 32,
        },
        DisplayModeEntry {
            refresh: 75,
            width: 1280,
            height: 1024,
            bpp: 32,
        },
    ];
    assert_eq!(match_display_mode(&modes, 1024, 768, 32, 0), Some(1));
    // refresh 非匹配维：1280x1024x32 在表（refresh 75）＝精确命中 Some(2)。
    assert_eq!(match_display_mode(&modes, 1280, 1024, 32, 0), Some(2));
    assert_eq!(match_display_mode(&modes, 1024, 768, 32, 1), None);

    // 真语料：Options 全部 11 个下拉框均已装填非空条目
    let Some((defs, mut arena, tree, _root)) = load_options_screen_corpus() else {
        return;
    };
    let mut prefs = RuntimePreferences::new();
    let resolve_str = |k: &str| {
        defs.strings()
            .ok()
            .and_then(|s| s.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    assert_eq!(ow.popups.len(), 11);
    // E6（E-0337 增补 R141 §③ 换接）：ChatSupportMenu 键面活读——缺省语料
    // （ChatFontCount=5 在档、ChatFontDisplayName<i> 三版本语料全无）＝空表
    // ＝原版缺省静态面（「默认的」存根撤除）；其余 10 下拉框均非空。
    for (name, _, _, st) in ow.popups.values() {
        if name == "ChatSupportMenu" {
            assert!(st.items.is_empty(), "ChatSupportMenu 缺省=空表（E6）");
            assert_eq!(st.selected, None, "空表零选中");
        } else {
            assert!(!st.items.is_empty(), "popup {name} has empty items!");
        }
    }
    let tex_items = ow
        .popups
        .values()
        .find(|(n, _, _, _)| n == "TextureQualityMenu")
        .unwrap()
        .3
        .items
        .len();
    assert_eq!(
        tex_items, 3,
        "TextureQualityMenu should have 3 static MenuItems"
    );
}

#[test]
fn t5_editbox_and_options_confirm_15s_countdown() {
    // CEditBox 内缩对拍 probe_e0315 Q5-2
    let mut eb = EditBoxState {
        border_size: 0.009,
        text_inset: [0.005, 0.004],
        ..Default::default()
    };
    let [ox, oy] = eb.text_clip_offset();
    assert_eq!(ox.to_bits(), (0.009f32 + 0.005).to_bits());
    assert_eq!(oy.to_bits(), (-0.009f32).to_bits());

    eb.set_max_chars(5);
    for c in "6112".chars() {
        assert!(eb.insert_char(c));
    }
    assert!(eb.insert_char('3'));
    assert!(
        !eb.insert_char('4'),
        "6th char must be rejected when max_chars=5"
    );
    assert_eq!(eb.text, "61123");
    assert!(eb.backspace());
    assert_eq!(eb.text, "6112");
    eb.move_left();
    assert!(eb.delete());
    assert_eq!(eb.text, "611");

    // COptionsConfirmDialog 15s 倒计时对拍 probe_e0315 Q5-1
    let mut dlg = OptionsConfirmState::default();
    dlg.open(0, 2, 10.0);
    assert!(dlg.open);
    assert_eq!(dlg.remaining_secs, OPTIONS_CONFIRM_COUNTDOWN_SECS);
    assert_eq!(dlg.pump(10.5), None);
    assert_eq!(
        dlg.pump(11.0),
        Some(ConfirmOutcome::Ticked { remaining: 14 })
    );
    assert_eq!(
        dlg.pump(24.0),
        Some(ConfirmOutcome::Ticked { remaining: 1 })
    );
    // 第 15 秒归零自动回滚到 previous_mode = 0
    assert_eq!(
        dlg.pump(25.0),
        Some(ConfirmOutcome::Reverted { restored_mode: 0 })
    );
    assert!(!dlg.open);

    // 确认路径提交 pending_mode
    dlg.open(0, 3, 30.0);
    assert_eq!(
        dlg.confirm(),
        Some(ConfirmOutcome::Confirmed { committed_mode: 3 })
    );
    assert!(!dlg.open);
    assert_eq!(dlg.previous_mode, 3);
}

#[test]
fn t6_options_widgets_end_to_end_interaction_and_scrim() {
    let Some((defs, mut arena, tree, root)) = load_options_screen_corpus() else {
        return;
    };
    let mut prefs = RuntimePreferences::new();
    let resolve_str = |k: &str| {
        defs.strings()
            .ok()
            .and_then(|s| s.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);

    // 1. GameplayPanel 点击 TooltipsCheckBox 与编辑 GamePortEditBox
    ow.sync_panel_visibility(&mut arena, 0);
    let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    let rects: HashMap<_, _> =
        layout_px_rects_with_widgets(&arena, &tree, root, host_rect(), UI_SCALE, &ov)
            .into_iter()
            .collect();
    let tt_fid = arena.find_child("TooltipsCheckBox").unwrap();
    let tt_r = rects[&tt_fid];
    let before = ow.checkbox_checked("TooltipsCheckBox").unwrap();
    let eff = ow
        .handle_mouse_press(
            &arena,
            &tree,
            root,
            host_rect(),
            UI_SCALE,
            (tt_r[0] + tt_r[2]) * 0.5,
            (tt_r[1] + tt_r[3]) * 0.5,
            0.0,
        )
        .expect("checkbox hit");
    assert_eq!(ow.checkbox_checked("TooltipsCheckBox").unwrap(), !before);
    assert!(matches!(
        eff[0],
        OptionsWidgetEffect::PrefEdited { pref_id: 0x2a, .. }
    ));

    let eb_fid = arena.find_child("GamePortEditBox").unwrap();
    let eb_r = rects[&eb_fid];
    let _ = ow.handle_mouse_press(
        &arena,
        &tree,
        root,
        host_rect(),
        UI_SCALE,
        (eb_r[0] + eb_r[2]) * 0.5,
        (eb_r[1] + eb_r[3]) * 0.5,
        0.0,
    );
    assert_eq!(ow.focused_editbox, Some(eb_fid));
    let _ = ow.handle_edit_key(0x202); // Backspace "6112" -> "611"
    let _ = ow.handle_char_input('9'); // -> "6119"
    assert_eq!(ow.editbox_text("GamePortEditBox"), Some("6119"));

    // 2. VideoPanel 展开 TextureQualityMenu → 选档 2 → 派生 miplevel=0, texcolordepth=32
    ow.sync_panel_visibility(&mut arena, 1);
    let tq_fid = arena.find_child("TextureQualityMenu").unwrap();
    let effs = ow.apply_popup_pick(tq_fid, 2, 1.0);
    assert!(effs.iter().any(|e| matches!(
        e,
        OptionsWidgetEffect::TextureQualityDerived {
            sel: 2,
            miplevel: 0,
            texcolordepth: 32
        }
    )));

    // 3. ResolutionMenu 选第 2 项 → 打开 15s 确认弹窗 + 发射 0xaa000000 暗幕 quad
    let res_fid = arena.find_child("ResolutionMenu").unwrap();
    let effs = ow.apply_popup_pick(res_fid, 2, 5.0);
    assert!(matches!(
        effs[0],
        OptionsWidgetEffect::ResolutionConfirmOpened {
            previous_mode: 0,
            pending_mode: 2
        }
    ));
    let ov_confirm = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    assert!(ov_confirm.confirm_scrim.is_some());
    let dl = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        host_rect(),
        UI_SCALE,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov_confirm),
    );
    assert!(
        dl.textures.iter().any(|t| t == SOLID_WHITE_TEX_KEY),
        "confirm scrim must emit SOLID_WHITE_TEX_KEY quad"
    );

    // 15 秒到期自动回滚到 mode 0
    let rev = ow.pump_confirm(20.0).expect("revert after 15s");
    assert_eq!(
        rev,
        OptionsWidgetEffect::ConfirmResolved(ConfirmOutcome::Reverted { restored_mode: 0 })
    );
    assert_eq!(ow.popup_selected("ResolutionMenu"), Some(0));
}
#[test]
fn t7_popup_menu_backdrop_face_resolution_and_emission() {
    // E-0315 契约 C4 背板面收口（2026-12-11 用户报障对版窗）：
    // 展开菜单背景＝CMenu 节点 `ControlBackdrop` 指向的**子 BACKDROP 帧**
    // （语料链：StandardPopupMenuMenuTemplate.ControlBackdrop＝
    // StandardPopupMenuMenuBackdropTemplate INHERITS
    // StandardBorderedButtonBackdropTemplate）——走查侧 `emit_backdrop`
    // 单源发射（E-0223②③④：背景片 Tile/Insets/调制＋边框九宫
    // CornerSize 0.016 分轴厚度/EdgeFile repeat）。旧「MENU 节点直读
    // Backdrop*」＝属性在子帧上恒缺席 ⇒ 整贴拉伸/实心深色错面废止。
    let Some((_defs, mut arena, tree, root)) = load_options_screen_corpus() else {
        return;
    };
    let mut prefs = RuntimePreferences::new();
    let resolve_str = |k: &str| k.to_string();
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    ow.sync_panel_visibility(&mut arena, 1); // Video 页

    // 语料锚（真语料树节点直读；模板属性经 INHERITS 展开在实例节点上）。
    let face_name = "StandardPopupMenuMenuBackdropTemplate";
    let face = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(face_name))
        .expect("语料含 StandardPopupMenuMenuBackdropTemplate");
    let prop_str = |n: &war3::fdf::tree::Node, k: &str| {
        n.properties
            .iter()
            .rev()
            .find(|p| p.name == k)
            .and_then(|p| p.values.first())
            .and_then(|v| match v {
                war3::fdf::Value::Str(s) => Some(s.clone()),
                _ => None,
            })
    };
    let prop_f32 = |n: &war3::fdf::tree::Node, k: &str| {
        n.properties
            .iter()
            .rev()
            .find(|p| p.name == k)
            .and_then(|p| p.values.first())
            .and_then(|v| match v {
                war3::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                _ => None,
            })
    };
    let bg = prop_str(face, "BackdropBackground").expect("BackdropBackground");
    assert!(
        bg.ends_with("GlueScreen-Button1-BackdropBackground.blp"),
        "平铺背景贴图 {bg:?}"
    );
    let edge = prop_str(face, "BackdropEdgeFile").expect("BackdropEdgeFile");
    assert!(
        edge.ends_with("GlueScreen-Button1-BorderedBackdropBorder.blp"),
        "九宫边贴图 {edge:?}"
    );
    assert_eq!(
        prop_f32(face, "BackdropCornerSize"),
        Some(0.016),
        "角尺寸（边厚，E-0223 勘误增补）"
    );
    assert_eq!(
        prop_f32(face, "BackdropBackgroundSize"),
        Some(0.032),
        "背景平铺 UV 基准（E-0223 勘误增补）"
    );
    let insets = face
        .properties
        .iter()
        .rev()
        .find(|p| p.name == "BackdropBackgroundInsets")
        .expect("BackdropBackgroundInsets");
    assert_eq!(insets.values.len(), 4);
    for v in &insets.values {
        match v {
            war3::fdf::Value::Num(s) => {
                assert_eq!(s.parse::<f32>().ok(), Some(0.004), "内缩 0.004x4")
            }
            _ => panic!("Insets 值形"),
        }
    }
    assert!(
        face.properties
            .iter()
            .any(|p| p.name == "BackdropTileBackground"),
        "背景平铺旗"
    );
    let flags = prop_str(face, "BackdropCornerFlags").expect("CornerFlags");
    assert_eq!(flags, "UL|UR|BL|BR|T|L|B|R", "八向角旗全启用");

    // MENU 实例节点：ControlBackdrop＝面帧名；自身无 BackdropBackground
    // （旧错读回归钉——从 MENU 节点直读恒缺席）。
    let menu = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("ResolutionPopupMenuMenu"))
        .expect("ResolutionPopupMenuMenu");
    assert_eq!(
        prop_str(menu, "ControlBackdrop").as_deref(),
        Some(face_name),
        "ControlBackdrop 指向背板面帧（E-0315 事实④）"
    );
    assert!(
        prop_str(menu, "BackdropBackground").is_none(),
        "MENU 节点无 BackdropBackground（旧读法恒缺席＝实心深色错面根因）"
    );

    // 展开 ResolutionMenu → 叠层携带背板面帧名。
    let res_fid = arena.find_child("ResolutionMenu").unwrap();
    {
        let (_, _, _, pm) = ow.popups.get_mut(&res_fid).expect("popup state");
        assert!(!pm.items.is_empty(), "分辨率菜单已装填（headless fixture）");
        pm.open_menu(0.1775);
    }
    ow.open_popup = Some(res_fid);
    let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    let popup = ov.open_popup.as_ref().expect("展开叠层在场");
    assert_eq!(
        popup.backdrop_frame.as_deref(),
        Some(face_name),
        "叠层携带 ControlBackdrop 面帧名"
    );
    let menu_px = popup.menu_px;

    // 走查发射＋后置站：展开菜单背板不再随走查段发射（置顶层后置站契约——
    // 背板必须画在屏文字发射段之后，2026-12-11 用户报障「下拉菜单没有把下面
    // 的选项盖住」修复），消费形＝walk 后调 `emit_open_popup_overlay_after_text`
    // 续接同一 DrawList（测试无文字发射段，续接后位置等价旧臂）。背景片
    // （四向内缩 4px＋平铺 UV）＋边框九宫 8 片；旧实心深色整贴面废止。
    let mut dl = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        host_rect(),
        UI_SCALE,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov),
    );
    emit_open_popup_overlay_after_text(
        &arena,
        &tree,
        root,
        host_rect(),
        UI_SCALE,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        &ov,
        &mut dl,
    );
    let idx_of = |suffix: &str| -> Vec<u32> {
        dl.textures
            .iter()
            .enumerate()
            .filter(|(_, t)| t.ends_with(suffix))
            .map(|(i, _)| i as u32)
            .collect()
    };
    let bg_idxs = idx_of("GlueScreen-Button1-BackdropBackground.blp");
    let edge_idxs = idx_of("GlueScreen-Button1-BorderedBackdropBorder.blp");
    assert!(!bg_idxs.is_empty(), "背景贴图入清单");
    assert!(!edge_idxs.is_empty(), "边贴图入清单");
    // 背景片按几何归属：同一背景贴图也挂在可见下拉按钮的 StandardButtonBackdrop
    // 绑定面上（语料同 BackdropBackground，仅边文件不同；菜单矩形与按钮背板盒
    // 重叠）——菜单背板的背景片＝帧矩形四向内缩 0.004 的唯一一片。
    let inset = |v: f32| v * UI_SCALE;
    let approx = |x: f32, y: f32| (x - y).abs() < 1e-3;
    let want = [
        menu_px[0] + inset(0.004),
        menu_px[1] + inset(0.004),
        menu_px[2] - inset(0.004),
        menu_px[3] - inset(0.004),
    ];
    let bg_quads: Vec<_> = dl
        .quads
        .iter()
        .filter(|q| {
            bg_idxs.contains(&q.texture)
                && approx(q.dst[0], want[0])
                && approx(q.dst[1], want[1])
                && approx(q.dst[2], want[2])
                && approx(q.dst[3], want[3])
        })
        .collect();
    assert_eq!(
        bg_quads.len(),
        1,
        "菜单矩形四向内缩 0.004 的背景片恰 1（E-0223 Insets 面）"
    );
    let b = bg_quads[0];
    assert!(
        b.uv[2] > 1.0 && b.uv[3] > 1.0,
        "背景 UV＝平铺倍数（{:.2}x{:.2}，Tile 模）",
        b.uv[2],
        b.uv[3]
    );
    let edge_quads = dl
        .quads
        .iter()
        .filter(|q| edge_idxs.contains(&q.texture))
        .filter(|q| {
            q.dst[0] >= menu_px[0] - 1.0
                && q.dst[1] >= menu_px[1] - 1.0
                && q.dst[2] <= menu_px[2] + 1.0
                && q.dst[3] <= menu_px[3] + 1.0
        })
        .count();
    assert_eq!(
        edge_quads, 8,
        "菜单矩形内边框九宫八片全启用（CornerFlags 八向）"
    );
    let solid_white_idx = dl
        .textures
        .iter()
        .position(|t| t == SOLID_WHITE_TEX_KEY)
        .map_or(u32::MAX, |i| i as u32);
    let solid = dl
        .quads
        .iter()
        .any(|q| q.texture == solid_white_idx && q.dst == menu_px);
    assert!(!solid, "旧「无面实心深色整贴」工程承载废止");
}
