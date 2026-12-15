//! E-0317 Skirmish MapListBox 行渲染·点击导航·MapInfoPane 消费刀验收套件（M18，2026-12-02）。
//!
//! 逐项覆盖契约 C1–C4 与 `probe_e0317_maplist_ui_emu.py` 38/38 Unicorn 真字节对拍向量：
//! - T1（C1）：三屏偏好基址（Skirmish `0x42`/LMCreate `0x44`/BNCreate `0x46`）＋
//!   `FUN_6f29b820` 自动装载命中与失败回落选首非目录项；
//! - T2（C2）：`CMapListBoxItem` 7 项行图标表、角标显隐（仅 `type∈{0,1}`）、四色规则、
//!   聚焦选中金字 `0xffffcc00`、文本可用宽 `0.30 - 0.02 - 0.015 = 0.265`；
//! - T3（C3）：`FUN_6f292200` 五态谓词、双击跳表 0..6、`FUN_6f292190` 目录上行深度 0/1/2、
//!   行命中测试边界；
//! - T4（C4）：`CMapInfoPane` `set_map_path`＋200ms 防抖门（t=1200 抑/t=1201 触发）＋`clear`
//!   ＋`.w3i` 解析成功与 `UNKNOWNMAP_*` 回退＋图标表；
//! - T5（屏 5 端到端）：语料 Skirmish 屏装配→合成树装载→点击 `MapListContainer` 选行→
//!   `MapInfoPane` 填充与高亮/图标 quad 发射→双击进入子目录→Backspace 返回上级→双击地图 Play。

use std::path::Path;

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::glue::mapinfo::{
    argb_to_rgba_f32, auth_icon_for_kind, bare_map_filename, hit_test_row, map_size_label,
    parse_map_info_from_w3i_bytes, parse_map_info_from_w3i_bytes_with_table,
    row_avail_text_width_ui, row_badge_text, row_base_text_color, row_effective_text_color,
    row_icon_for_type, tileset_label, MapInfoPaneState, WorldEditLookupTable, AUTH_ICON_TABLE,
    COLOR_ROW_TEXT_FOCUSED_SEL, COLOR_ROW_TEXT_NORMAL, COLOR_ROW_TEXT_PARENT_DIR,
    COLOR_ROW_TEXT_VER_MISMATCH, COLOR_SEL_HIGHLIGHT_BG, MAPINFO_DEBOUNCE_MS,
    MAX_PLAYERS_ICON_TABLE, ROW_ICON_TABLE, UNKNOWNMAP_DESCRIPTION, UNKNOWNMAP_MAPSIZE,
    UNKNOWNMAP_PLAYERCOUNT, UNKNOWNMAP_SUGGESTEDPLAYERS, UNKNOWNMAP_TILESET,
};
use war3::glue::maplist::{
    MapEntry, MapListDoubleClickAction, SkirmishMapBrowser, ENTRY_TYPE_DIR, ENTRY_TYPE_MAP,
    ENTRY_TYPE_MAP_UMS, ENTRY_TYPE_PARENT_DIR, LIST_BOX_INSET_UI, MAP_LIST_CONTAINER_FRAME,
    PREF_ID_BASE, PREF_ID_BASE_BNCREATE, PREF_ID_BASE_LMCREATE, ROW_HEIGHT_UI,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::maplist::{SkirmishMapClickOutcome, SkirmishMapListState};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{walk_screen_with_widgets, SOLID_WHITE_TEX_KEY};

fn make_entry(entry_type: u32, title: &str, players: u32, ver_a: i32, ver_b: i32) -> MapEntry {
    MapEntry {
        entry_type,
        name: format!(r"Maps\FrozenThrone\{title}"),
        title: title.to_string(),
        alt: title.to_string(),
        players,
        size_low: 0,
        size_high: 0,
        ver_a,
        ver_b,
    }
}

/// 构造最小合法 v25 `.w3i` 字节（满足 `parse_w3i_info`：地图名/描述/建议人数/尺寸 128×128/地貌 L/2 名人类玩家/Melee 旗）。
fn synthetic_w3i_v25() -> Vec<u8> {
    let mut b = Vec::new();
    let push_u32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    let push_cstr = |v: &mut Vec<u8>, s: &str| {
        v.extend_from_slice(s.as_bytes());
        v.push(0);
    };
    push_u32(&mut b, 25); // version
    push_u32(&mut b, 1); // lead a
    push_u32(&mut b, 6052); // lead b
    push_cstr(&mut b, "Lost Temple"); // cstr_08 map name
    push_cstr(&mut b, "Blizzard"); // cstr_a6 author
    push_cstr(&mut b, "Classic 4-player melee map."); // cstr_107 desc
    push_cstr(&mut b, "2-4"); // cstr_75 suggested players
                              // 4 camera bounds (8 u32)
    for _ in 0..8 {
        push_u32(&mut b, 0);
    }
    // pre_414 (4 u32, ver > 13)
    for _ in 0..4 {
        push_u32(&mut b, 0);
    }
    // pre_408 (w=128, h=128 -> area=16384 -> Medium)
    push_u32(&mut b, 128);
    push_u32(&mut b, 128);
    // flags: Melee bit 0x4
    push_u32(&mut b, 0x4);
    // byte_444: tileset 'L' (Lordaeron Summer)
    b.push(b'L');
    // ver > 9 && ver > 16 -> u32_448 + 4 cstrs
    push_u32(&mut b, 0);
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    // ver > 23 -> u32_1e44 + 4 cstrs
    push_u32(&mut b, 0);
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    // ver >= 25 -> seg3840 (5 u32) + u32_3854 + cstr_3858 + byte_3878 + u32_3879
    for _ in 0..5 {
        push_u32(&mut b, 0);
    }
    push_u32(&mut b, 0);
    push_cstr(&mut b, "");
    b.push(0);
    push_u32(&mut b, 0);
    // players segment: 3 entries (2 human fields_a[1]==1, 1 computer fields_a[1]==2)
    push_u32(&mut b, 3);
    for &(id, ptype) in &[(0u32, 1u32), (1, 1), (2, 2)] {
        push_u32(&mut b, id);
        push_u32(&mut b, ptype);
        push_u32(&mut b, 1);
        push_u32(&mut b, 0);
        push_cstr(&mut b, "Player");
        push_u32(&mut b, 0);
        push_u32(&mut b, 0);
        push_u32(&mut b, 0);
        push_u32(&mut b, 0);
    }
    b
}

#[test]
fn t1_pref_id_bases_and_autoload_fallback() {
    // E-0317 Q1-S1..S3：三屏偏好基址
    assert_eq!(PREF_ID_BASE, 0x42, "Skirmish pref base = 0x42");
    assert_eq!(PREF_ID_BASE_LMCREATE, 0x44, "LMCreate pref base = 0x44");
    assert_eq!(PREF_ID_BASE_BNCREATE, 0x46, "BNCreate pref base = 0x46");

    let mut br = SkirmishMapBrowser::default();
    br.register_pref_id(0);
    assert_eq!(br.pref_id, 0x42);
    br.register_pref_id(1);
    assert_eq!(br.pref_id, 0x43);

    // E-0317 Q1-E2：偏好未命中 → 跳过 type=6/5，选中首条非目录项（row 2）并置滚动脏标
    br.dir_entries
        .push(make_entry(ENTRY_TYPE_PARENT_DIR, "..", 0, -1, -1));
    br.dir_entries
        .push(make_entry(ENTRY_TYPE_DIR, "SubDir", 0, -1, -1));
    br.file_entries
        .push(make_entry(ENTRY_TYPE_MAP, "(4)LostTemple.w3x", 4, -1, -1));
    let mut prefs = RuntimePreferences::new(); // pref 0x43 为空 → 走回落
    let ok = br.autoload_or_fallback(&mut prefs, &|_| Ok(Vec::new()));
    assert!(ok);
    assert_eq!(br.selected_row, Some(2));
    assert_eq!(br.selected, Some(0));
    assert!(br.scroll_dirty);
}

#[test]
fn t2_row_render_icons_colors_badge_and_avail_width() {
    // E-0317 Q4-S1：7 项行图标表逐项对拍
    assert_eq!(ROW_ICON_TABLE.len(), 7);
    assert_eq!(
        row_icon_for_type(0),
        r"ui\widgets\glues\icon-file-melee.blp"
    );
    assert_eq!(row_icon_for_type(1), r"ui\widgets\glues\icon-file-ums.blp");
    assert_eq!(
        row_icon_for_type(2),
        r"ui\widgets\glues\icon-file-melee.blp"
    );
    assert_eq!(row_icon_for_type(3), r"ui\widgets\glues\icon-file.blp");
    assert_eq!(row_icon_for_type(4), r"ui\widgets\glues\icon-file.blp");
    assert_eq!(row_icon_for_type(5), r"ui\widgets\glues\icon-folder.blp");
    assert_eq!(row_icon_for_type(6), r"ui\widgets\glues\icon-folder-up.blp");

    // E-0317 Q4-S2：五色常量
    assert_eq!(COLOR_SEL_HIGHLIGHT_BG, 0x9900_00ff);
    assert_eq!(COLOR_ROW_TEXT_NORMAL, 0xffff_ffff);
    assert_eq!(COLOR_ROW_TEXT_FOCUSED_SEL, 0xffff_cc00);
    assert_eq!(COLOR_ROW_TEXT_PARENT_DIR, 0xffaa_aaaa);
    assert_eq!(COLOR_ROW_TEXT_VER_MISMATCH, 0xff66_6666);
    let bg = argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG);
    assert!((bg[2] - 1.0).abs() < 1e-6 && (bg[3] - 0x99 as f32 / 255.0).abs() < 1e-6);

    // E-0317 Q4-E1：可用文本宽 = 0.30 - 0.02 - 0.015 = 0.265
    let avail = row_avail_text_width_ui(0.30, 0.02);
    assert!((avail - 0.265).abs() < 1e-6, "got {avail}");

    // E-0317 Q4-E1..E7：角标显隐＋四色规则＋聚焦金字
    let e0 = make_entry(ENTRY_TYPE_MAP, "(4)LostTemple", 4, -1, -1);
    let e1 = make_entry(ENTRY_TYPE_MAP_UMS, "DotA", 10, 0x1b, -1);
    let e5 = make_entry(ENTRY_TYPE_DIR, "FrozenThrone", 0, -1, -1);
    let e6 = make_entry(ENTRY_TYPE_PARENT_DIR, "..", 0, -1, -1);
    let ev = make_entry(ENTRY_TYPE_MAP, "RoCOnly", 8, 0x1a, -1);

    assert_eq!(row_badge_text(&e0), Some("4".to_string()));
    assert_eq!(row_badge_text(&e1), Some("10".to_string()));
    assert_eq!(row_badge_text(&e5), None);
    assert_eq!(row_badge_text(&e6), None);

    assert_eq!(row_base_text_color(&e0, true), COLOR_ROW_TEXT_NORMAL);
    assert_eq!(row_base_text_color(&e1, true), COLOR_ROW_TEXT_NORMAL);
    assert_eq!(row_base_text_color(&e6, true), COLOR_ROW_TEXT_PARENT_DIR);
    assert_eq!(row_base_text_color(&ev, true), COLOR_ROW_TEXT_VER_MISMATCH);
    assert_eq!(
        row_effective_text_color(&e0, true, true, true),
        COLOR_ROW_TEXT_FOCUSED_SEL
    );
    assert_eq!(
        row_effective_text_color(&e0, true, false, true),
        COLOR_ROW_TEXT_NORMAL
    );
    assert_eq!(
        row_effective_text_color(&e0, false, true, true),
        COLOR_ROW_TEXT_NORMAL
    );
}

#[test]
fn t3_predicate_double_click_dir_up_and_row_hit_test() {
    // E-0317 Q2-E1..E5 + Q3-E1..E8
    let mut br = SkirmishMapBrowser::default();
    assert!(!br.has_valid_map_selection());

    br.dir_entries
        .push(make_entry(ENTRY_TYPE_PARENT_DIR, "..", 0, -1, -1));
    br.dir_entries
        .push(make_entry(ENTRY_TYPE_DIR, "FrozenThrone", 0, -1, -1));
    br.file_entries
        .push(make_entry(ENTRY_TYPE_MAP, "(4)LostTemple.w3x", 4, -1, -1));

    let mut prefs = RuntimePreferences::new();
    br.pref_id = 0x43;

    // 选 type=6 (..) → 无效地图选中、双击=DirUp
    assert_eq!(br.select_row(0, &mut prefs), None);
    assert!(!br.has_valid_map_selection());
    assert_eq!(br.double_click_action(), MapListDoubleClickAction::DirUp);

    // 选 type=5 (目录) → 无效地图选中、双击=DescendDir
    assert_eq!(br.select_row(1, &mut prefs), None);
    assert!(!br.has_valid_map_selection());
    assert_eq!(
        br.double_click_action(),
        MapListDoubleClickAction::DescendDir("FrozenThrone".to_string())
    );

    // 选 type=0 (地图) → 有效选中、回写 0x43、双击=PlayFile
    let p = br.select_row(2, &mut prefs).expect("file path");
    assert!(p.ends_with("(4)LostTemple.w3x"));
    assert!(br.has_valid_map_selection());
    assert_eq!(prefs.cached_text(0x43), Some(p.as_str()));
    assert_eq!(br.double_click_action(), MapListDoubleClickAction::PlayFile);

    // dir_up 深度 0/1/2
    assert!(!br.dir_up(), "depth=0 early return");
    br.descend_token("FrozenThrone");
    br.descend_token("Scenario");
    assert_eq!(br.dir_depth, 2);
    assert_eq!(br.sub_path, "FrozenThrone\\Scenario\\");
    assert!(br.dir_up());
    assert_eq!(br.dir_depth, 1);
    assert_eq!(br.sub_path, "FrozenThrone\\");
    assert!(br.dir_up());
    assert_eq!(br.dir_depth, 0);
    assert_eq!(br.sub_path, "");

    // 行命中测试
    let rect = [100.0, 200.0, 400.0, 500.0];
    assert_eq!(hit_test_row(rect, 20.0, 0, 5, 150.0, 205.0), Some(0));
    assert_eq!(hit_test_row(rect, 20.0, 0, 5, 150.0, 245.0), Some(2));
    assert_eq!(hit_test_row(rect, 20.0, 1, 5, 150.0, 245.0), Some(3));
    assert_eq!(hit_test_row(rect, 20.0, 0, 2, 150.0, 250.0), None);
    assert_eq!(hit_test_row(rect, 20.0, 0, 5, 50.0, 205.0), None);
}

#[test]
fn t4_map_info_pane_debounce_clear_and_w3i_parse_fallback() {
    // E-0317 Q5-S1/S2：图标表核对
    assert_eq!(
        MAX_PLAYERS_ICON_TABLE[0],
        r"ui\widgets\glues\icon-file-melee.blp"
    );
    assert_eq!(
        MAX_PLAYERS_ICON_TABLE[1],
        r"ui\widgets\glues\icon-file-ums.blp"
    );
    assert_eq!(AUTH_ICON_TABLE.len(), 4);
    assert_eq!(
        auth_icon_for_kind(1),
        Some(r"ui\widgets\glues\Icon-Map-Blizzard.blp")
    );
    assert_eq!(auth_icon_for_kind(2), None);

    // E-0317 Q5-E1..E3：200ms 防抖门（t=1200 抑，t=1201 触发）
    let mut pane = MapInfoPaneState {
        last_set_ms: 950,
        ..Default::default()
    };
    pane.set_map_path(r"Maps\FrozenThrone\(4)LostTemple.w3x", 1000);
    assert_eq!(pane.last_set_ms, 1000);
    assert!(pane.dirty);
    let w3i = synthetic_w3i_v25();
    let table = WorldEditLookupTable::parse(
        "[MapSizes]\nNumSizes=3\nSize00=4096,WESTRING_TINY\nSize01=9216,WESTRING_SMALL\nSize02=16384,WESTRING_MED\n\n[TileSets]\nL=WESTRING_TS_L\n",
        "[WorldEditStrings]\nWESTRING_MED=\"Medium\"\nWESTRING_TS_L=\"Lordaeron Summer\"\n",
    );
    let loader =
        |p: &str| parse_map_info_from_w3i_bytes_with_table(p, Some(&w3i), Some(&table), None);
    assert!(
        !pane.tick(1000 + MAPINFO_DEBOUNCE_MS, &loader),
        "t=1200 suppressed"
    );
    assert!(
        pane.tick(1000 + MAPINFO_DEBOUNCE_MS + 1, &loader),
        "t=1201 fires"
    );
    let disp = pane.display.as_ref().expect("display loaded");
    assert!(!disp.is_fallback);
    assert_eq!(disp.map_name, "Lost Temple");
    assert_eq!(disp.max_players, "2");
    assert_eq!(disp.suggested_players, "2-4");
    assert_eq!(disp.map_size, "Medium");
    assert_eq!(disp.map_tileset, "Lordaeron Summer");
    assert_eq!(disp.map_desc, "Classic 4-player melee map.");
    assert_eq!(disp.max_players_icon, Some(MAX_PLAYERS_ICON_TABLE[0]));
    assert!(pane.team_setup_visible);

    // E-0317 Q5-E4：Clear 清路径＋显示态＋隐藏 TeamSetup
    pane.clear();
    assert!(pane.pending_path.is_empty());
    assert!(pane.active_path.is_empty());
    assert!(pane.display.is_none());
    assert!(!pane.team_setup_visible);

    // 无 .w3i 回退：裸文件名＋5 项 UNKNOWNMAP_*＋图标隐藏
    let fb = parse_map_info_from_w3i_bytes(r"Maps\FrozenThrone\(4)LostTemple.w3x", None);
    assert!(fb.is_fallback);
    assert_eq!(fb.map_name, "(4)LostTemple");
    assert_eq!(fb.max_players, UNKNOWNMAP_PLAYERCOUNT);
    assert_eq!(fb.suggested_players, UNKNOWNMAP_SUGGESTEDPLAYERS);
    assert_eq!(fb.map_size, UNKNOWNMAP_MAPSIZE);
    assert_eq!(fb.map_tileset, UNKNOWNMAP_TILESET);
    assert_eq!(fb.map_desc, UNKNOWNMAP_DESCRIPTION);
    assert!(fb.max_players_icon.is_none());
    assert!(fb.auth_icon.is_none());

    assert_eq!(bare_map_filename(r"Maps\a\Test.w3m"), "Test");
    assert_eq!(map_size_label(64, 64, Some(&table)), "WESTRING_TINY");
    assert_eq!(tileset_label(b'L', Some(&table)), "Lordaeron Summer");
    assert_eq!(map_size_label(64, 64, None), "WESTRING_UNKNOWN");
    assert_eq!(tileset_label(b'W', None), "WESTRING_UNKNOWN");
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

fn load_skirmish_screen_corpus() -> Option<(FrameArena, FrameTree, war3::fdf::cframe::FrameId)> {
    let root_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !root_dir.is_dir() {
        return None;
    }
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
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).ok()?;
    let game_dll = war3::pe::PeImage::parse(&game_dll_bytes).ok()?;
    let dfa = Dfa::from_pe(&game_dll).ok()?;
    let faces = ValueFaces::from_pe(&game_dll).ok()?;
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, gamedir, p))
    })
    .ok()?;
    let compiler = defs.compiler().ok()?;
    let tree = compiler.build("Skirmish", &dfa, &faces).ok()?;
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    arena.register_child_name("Skirmish", root);
    Some((arena, tree, root))
}

#[test]
fn t5_skirmish_e2e_click_select_descend_backspace_overlay_and_dblclick_play() {
    let Some((arena, tree, root)) = load_skirmish_screen_corpus() else {
        println!("SKIP t5: corpus missing");
        return;
    };
    let host = LayoutRect {
        c: [0.0, 0.0, 768.0, 1024.0],
    };
    let ui_scale = 1024.0 / 0.8;

    let mut ml = SkirmishMapListState::new(".");
    let w3i_bytes = synthetic_w3i_v25();
    ml.set_scan(Box::new(|rel: &str| {
        let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
        if norm == "Maps" {
            Ok(vec![
                ("FrozenThrone".to_string(), true),
                ("(2)RootMap.w3m".to_string(), false),
            ])
        } else if norm == "Maps/FrozenThrone" {
            Ok(vec![
                ("Scenario".to_string(), true),
                ("(4)LostTemple.w3x".to_string(), false),
                ("(8)ScorchedEarth.w3x".to_string(), false),
            ])
        } else if norm == "Maps/FrozenThrone/Scenario" {
            Ok(vec![("(6)Custom.w3x".to_string(), false)])
        } else {
            Ok(Vec::new())
        }
    }));
    ml.set_w3i_loader(Box::new(move |rel: &str| {
        if rel.contains("LostTemple") {
            Some(w3i_bytes.clone())
        } else {
            None
        }
    }));
    ml.set_world_edit_table(WorldEditLookupTable::parse(
        "[MapSizes]\nNumSizes=3\nSize00=4096,WESTRING_TINY\nSize01=9216,WESTRING_SMALL\nSize02=16384,WESTRING_MED\n\n[TileSets]\nL=WESTRING_TS_L\n",
        "[WorldEditStrings]\nWESTRING_MED=\"Medium\"\nWESTRING_TS_L=\"Lordaeron Summer\"\n",
    ));

    // 先种 TFT 偏好 0x43 → 首入场装载
    let mut prefs = RuntimePreferences::new();
    prefs.write_text(0x43, Some(r"Maps\FrozenThrone\(8)ScorchedEarth.w3x"));
    assert!(ml.load_from_pref(&mut prefs));
    assert_eq!(ml.browser.dir_entries.len(), 1, "Scenario dir");
    assert_eq!(ml.browser.file_entries.len(), 2, "2 maps");
    assert!(ml.map_info.display.as_ref().expect("display").is_fallback);

    // 查真实语料 Skirmish.fdf 的 MapListContainer 矩形
    let list_rect = SkirmishMapListState::find_container_rect(
        &arena,
        &tree,
        root,
        host,
        ui_scale,
        MAP_LIST_CONTAINER_FRAME,
    )
    .expect("MapListContainer rect");
    let row_h = ROW_HEIGHT_UI * ui_scale;
    let cx = (list_rect[0] + list_rect[2]) * 0.5;
    // 槽 72 钉面行带（R379② 六屏几何延伸）：行 k 中心＝容器顶＋内缩＋row_h×(k+0.5)。
    let inset = LIST_BOX_INSET_UI * ui_scale;

    // 单击行 1 = (4)LostTemple.w3x → 写回 0x43；距上次装载(t=201)已 >200ms 故首跳立载（FUN_6f2e74c0 真语义）
    let cy_row1 = list_rect[1] + inset + row_h * 1.5;
    assert_eq!(
        ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy_row1, 1000, &mut prefs),
        SkirmishMapClickOutcome::Consumed
    );
    assert!(
        ml.tick_map_info(1000),
        "quiet-period first click loads immediately"
    );
    assert_eq!(
        ml.selected_map_path(),
        Some(r"Maps\FrozenThrone\(4)LostTemple.w3x")
    );
    let disp = ml.map_info.display.as_ref().expect("w3i loaded");
    assert_eq!(disp.map_name, "Lost Temple");
    assert_eq!(disp.map_size, "Medium");
    assert_eq!(disp.max_players, "2");

    // 200ms 内快速连点行 2（ScorchedEarth，t=1050 <= 1000+200）→ 防抖抑制至 t=1251
    let cy_row2_init = list_rect[1] + inset + row_h * 2.5;
    assert_eq!(
        ml.handle_click(
            &arena,
            &tree,
            root,
            host,
            ui_scale,
            cx,
            cy_row2_init,
            1050,
            &mut prefs
        ),
        SkirmishMapClickOutcome::Consumed
    );
    assert!(
        !ml.tick_map_info(1250),
        "rapid click within 200ms suppressed at 1050+200"
    );
    assert!(ml.tick_map_info(1251), "fires at 1050+201");
    // 切回行 1 以验后续 overlay（距 1251 > 200ms → t=1500 立载）
    assert_eq!(
        ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy_row1, 1500, &mut prefs),
        SkirmishMapClickOutcome::Consumed
    );
    assert!(ml.tick_map_info(1500));

    // 经 walk_screen_with_widgets 核对选中高亮＋行图标＋MapInfoPane 图标 quad 发射
    let overlay = ml.build_render_overlay(&arena, &tree, root, host, ui_scale);
    assert_eq!(overlay.map_list_rows.len(), 3);
    assert!(overlay.map_list_rows[1].selected);
    assert!(!overlay.map_info_icons.is_empty());
    let dl = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        host,
        ui_scale,
        &|_: &war3::fdf::tree::Node| None,
        &[],
        None,
        Some(&overlay),
    );
    assert!(
        dl.textures.iter().any(|t| t == SOLID_WHITE_TEX_KEY),
        "selection highlight quad emitted"
    );
    assert!(
        dl.textures
            .iter()
            .any(|t| t.to_ascii_lowercase().contains("icon-file-melee.blp")),
        "melee map row icon emitted"
    );
    assert!(
        dl.textures
            .iter()
            .any(|t| t.to_ascii_lowercase().contains("icon-folder.blp")),
        "folder row icon emitted"
    );

    // 双击行 0（Scenario 目录）→ 下行进入 Scenario 并带 ".." 上级项＋清空 MapInfoPane
    let cy_row0 = list_rect[1] + inset + row_h * 0.5;
    assert_eq!(
        ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy_row0, 2000, &mut prefs),
        SkirmishMapClickOutcome::Consumed
    );
    assert_eq!(
        ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy_row0, 2100, &mut prefs),
        SkirmishMapClickOutcome::Consumed
    );
    assert_eq!(ml.browser.sub_path, "FrozenThrone\\Scenario\\");
    assert_eq!(ml.browser.dir_entries[0].entry_type, ENTRY_TYPE_PARENT_DIR);
    assert_eq!(ml.browser.file_entries.len(), 1);
    assert!(!ml.map_info.team_setup_visible);

    // Backspace → 返回 FrozenThrone 目录
    assert!(ml.handle_backspace(2500));
    assert_eq!(ml.browser.sub_path, "FrozenThrone\\");

    // 双击行 2（(4)LostTemple.w3x：dir_entries=[.., Scenario]）→ 返回 PlayFile
    let cy_row2 = list_rect[1] + inset + row_h * 2.5;
    assert_eq!(
        ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy_row2, 3000, &mut prefs),
        SkirmishMapClickOutcome::Consumed
    );
    assert_eq!(
        ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy_row2, 3100, &mut prefs),
        SkirmishMapClickOutcome::PlayFile
    );
}
