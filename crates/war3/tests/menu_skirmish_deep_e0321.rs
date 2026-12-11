//! E-0321 Skirmish 深层三子面板全链消费刀验收套件（M20，2026-12-02）。
//!
//! 逐项覆盖契约 C1–C4 与 `probe_e0321_skirmish_deep_emu.py` 30/30 Unicorn 真字节对拍向量：
//! - T1（C1）：`AdvancedOptionsState` 7 对精确帧名、默认旗标 `0x648`、Skirmish 禁用 3/5、
//!   `FUN_6f2c1510` 5 CheckBox + 3 Observers + 4 Visibility 逐位打包、Skirmish case 9/10 面板切换；
//! - T2（C2）：`SlotRecord9B` 9 字节槽记录带解码、普通槽 vs 观战槽 `team==0x0c` 清隐三连、
//!   三 setter 精化（Download/Team/Color）、`race_menu_index`、`handicap_menu_index`、`team_popup_entries`；
//! - T3（C3）：真语料生效 MPQ 链直读 `UI\WorldEditData.txt`＋`UI\WorldEditGameStrings.txt`，
//!   验证 `[MapSizes]` 面积分级与超界 `WESTRING_UNKNOWN` 及 `[TileSets]` 全部地形字母解析；
//! - T4（C4）：`MinimapImage` 预览解析优先级（`path=None` 清空、`MAP_HIDE_MINIMAP(flags&1)` 强制占位、
//!   `war3mapPreview.tga` > `war3mapMap.blp` > 占位）及真语料 `Skirmish.fdf` 叠层 quad 发射。

use std::path::Path;

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::glue::mapinfo::{
    parse_map_info_from_w3i_bytes_with_table, resolve_minimap_preview, MinimapPreviewSource,
    WorldEditLookupTable, MAP_FLAG_HIDE_MINIMAP, MINIMAP_UNKNOWN_TEX,
    WORLDEDIT_RUNTIME_CONFIG_FILES,
};
use war3::glue::teamsetup::{
    format_download_progress, format_team_label, handicap_menu_index, is_valid_color,
    race_menu_index, team_popup_entries, AdvancedOptionsState, SkirmishPanelMode, SlotRecord9B,
    ADV_OPT_DEFAULT_FLAGS, ADV_OPT_PAIRS, PS_TEN_FRAME_NAMES, TEAM_OBSERVER_SENTINEL,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::prefs::RuntimePreferences;
use war3::render::frameui::walk_screen_with_widgets;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn open_corpus_chain() -> Option<(ArchiveChain, std::path::PathBuf)> {
    let root_dir = Path::new(CORPUS);
    if !root_dir.join("Game.dll").is_file() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = std::path::PathBuf::from(opened.root.base());
    Some((chain, gamedir))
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

fn synthetic_w3i_v25_with_flags(flags: u32) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&25u32.to_le_bytes()); // format 25 (TFT)
    b.extend_from_slice(&1u32.to_le_bytes()); // saves
    b.extend_from_slice(&6059u32.to_le_bytes()); // editor version
    b.extend_from_slice(b"Echo Isles\0");
    b.extend_from_slice(b"Blizzard\0");
    b.extend_from_slice(b"1v1 melee map.\0");
    b.extend_from_slice(b"2\0");
    for _ in 0..8 {
        b.extend_from_slice(&0.0f32.to_le_bytes());
    }
    for _ in 0..4 {
        b.extend_from_slice(&0u32.to_le_bytes());
    }
    b.extend_from_slice(&96u32.to_le_bytes()); // width = 96
    b.extend_from_slice(&96u32.to_le_bytes()); // height = 96 -> area 9216
    b.extend_from_slice(&flags.to_le_bytes());
    b.push(b'N'); // tileset = Northrend
    b.extend_from_slice(&(-1i32).to_le_bytes());
    b.extend_from_slice(b"\0\0\0\0");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(b"\0\0\0\0");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0.0f32.to_le_bytes());
    b.extend_from_slice(&0.0f32.to_le_bytes());
    b.extend_from_slice(&0.0f32.to_le_bytes());
    b.extend_from_slice(&[0u8; 4]);
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(b"\0\0");
    b.push(0u8);
    b.extend_from_slice(&[0u8; 4]);
    // 2 human players
    b.extend_from_slice(&2u32.to_le_bytes());
    for pid in 0..2u32 {
        b.extend_from_slice(&pid.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes()); // human
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(format!("Player {}\0", pid + 1).as_bytes());
        b.extend_from_slice(&0.0f32.to_le_bytes());
        b.extend_from_slice(&0.0f32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
    }
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b
}

#[test]
fn t1_advanced_options_state_flags_and_panel_switch() {
    // E-0321 Q1-E4/E5: 7 对精确帧名 + 默认旗标 0x648 + Skirmish 禁用 3/5
    assert_eq!(ADV_OPT_PAIRS.len(), 7);
    assert_eq!(ADV_OPT_PAIRS[0], ("LockTeamsLabel", "LockTeamsCheckBox"));
    assert_eq!(ADV_OPT_PAIRS[5], ("ObserversLabel", "ObserversMenu"));
    assert_eq!(
        ADV_OPT_PAIRS[6],
        ("MapVisibilityLabel", "MapVisibilityMenu")
    );
    assert_eq!(ADV_OPT_DEFAULT_FLAGS, 0x0648);

    let mut sk = AdvancedOptionsState::for_skirmish();
    assert!(sk.lock_teams);
    assert!(sk.teams_together);
    assert!(!sk.adv_shared_control);
    assert!(!sk.random_races);
    assert!(!sk.random_hero);
    assert_eq!(sk.observers_menu, 0);
    assert_eq!(sk.map_visibility_menu, 0);
    assert!(
        !sk.pair_enabled[3],
        "Skirmish disables RandomRaces (pair 3)"
    );
    assert!(!sk.pair_enabled[5], "Skirmish disables Observers (pair 5)");
    assert!(sk.pair_enabled[0] && sk.pair_enabled[6]);
    assert!(!sk.set_pair_enabled(7, false), "idx=7 out of bounds");

    // E-0321 Q1-E6..E9: 旗标打包器 FUN_6f2c1510 全组合对拍
    let s = AdvancedOptionsState::from_flags(0);
    assert_eq!(s.pack_flags(), 0x38, "all off + obs=0(0x30) + vis=0(0x8)");

    let setters: [(fn(&mut AdvancedOptionsState), u32); 5] = [
        (|x| x.lock_teams = true, 0x0600),
        (|x| x.teams_together = true, 0x0040),
        (|x| x.adv_shared_control = true, 0x0001_0000),
        (|x| x.random_races = true, 0x0004_0000),
        (|x| x.random_hero = true, 0x0002_0000),
    ];
    for (set_fn, expect_bit) in setters {
        let mut t = AdvancedOptionsState::from_flags(0);
        t.observers_menu = 99;
        t.map_visibility_menu = 99;
        set_fn(&mut t);
        assert_eq!(t.pack_flags(), expect_bit);
    }

    // ObserversMenu 0/1/2 -> 0x30/0x20/0x400000; MapVisibilityMenu 0/1/2/3 -> 8/1/2/4
    for (v, bit) in [(0, 0x30), (1, 0x20), (2, 0x0040_0000)] {
        let mut t = AdvancedOptionsState::from_flags(0);
        t.observers_menu = v;
        t.map_visibility_menu = 99;
        assert_eq!(t.pack_flags(), bit);
    }
    for (v, bit) in [(0, 0x8), (1, 0x1), (2, 0x2), (3, 0x4)] {
        let mut t = AdvancedOptionsState::from_flags(0);
        t.observers_menu = 99;
        t.map_visibility_menu = v;
        assert_eq!(t.pack_flags(), bit);
    }

    // E-0321 Q1-E1..E3: Skirmish 面板切换状态机 (case 9 -> MapInfo 0, case 10 -> AdvOpt 1)
    let mut mode = SkirmishPanelMode::default();
    assert_eq!(mode, SkirmishPanelMode::MapInfo);
    assert!(!mode.apply_skirmish_case(9), "same mode early return");
    assert!(mode.apply_skirmish_case(10));
    assert_eq!(mode, SkirmishPanelMode::AdvancedOptions);
    assert!(!mode.apply_skirmish_case(10), "same mode early return");
    assert!(mode.apply_skirmish_case(9));
    assert_eq!(mode, SkirmishPanelMode::MapInfo);
}

#[test]
fn t2_slot_record_9b_refined_setters_and_observer_popup() {
    // E-0321 Q2-S1: PlayerSlot 10 帧名与偏移
    assert_eq!(PS_TEN_FRAME_NAMES.len(), 10);
    assert_eq!(PS_TEN_FRAME_NAMES[0], ("DownloadValue", 0x19c));
    assert_eq!(PS_TEN_FRAME_NAMES[9], ("HandicapMenu", 0x1c0));

    // E-0321 Q2-E1/E2: 普通 9B 槽 vs 观战槽 (team == 0x0c)
    let raw = [1u8, 100, 2, 1, 3, 5, 8, 2, 80];
    let rec = SlotRecord9B::decode(raw);
    assert_eq!(rec.encode(), raw);
    assert_eq!(rec.player_id, 1);
    assert_eq!(rec.download_percent, 100);
    assert_eq!(rec.slot_status, 2);
    assert_eq!(rec.is_computer, 1);
    assert_eq!(rec.team, 3);
    assert_eq!(rec.color, 5);
    assert_eq!(rec.race, 8);
    assert_eq!(rec.ai_difficulty, 2);
    assert_eq!(rec.handicap, 80);
    assert!(!rec.is_observer_slot());

    let obs = SlotRecord9B::decode([2, 0xff, 2, 0, TEAM_OBSERVER_SENTINEL, 0, 1, 1, 100]);
    assert!(obs.is_observer_slot());

    // E-0321 Q2-E3: DownloadValue setter (FUN_6f29c5d0)
    assert_eq!(format_download_progress(0xff), "FILEPROGRESS_UNKNOWN");
    assert_eq!(format_download_progress(0xfe), "FILEPROGRESS_ERROR");
    assert_eq!(format_download_progress(42), "42");
    assert_eq!(format_download_progress(100), "");

    // E-0321 Q2-E4: Team setter (FUN_6f29d1c0)
    assert_eq!(
        format_team_label(0, 4, "TEAM", false).as_deref(),
        Some("TEAM 1")
    );
    assert_eq!(
        format_team_label(3, 4, "TEAM", false).as_deref(),
        Some("TEAM 4")
    );
    assert_eq!(format_team_label(4, 4, "TEAM", false), None);
    assert_eq!(
        format_team_label(TEAM_OBSERVER_SENTINEL, 4, "TEAM", false).as_deref(),
        Some("OBSERVER")
    );
    assert_eq!(
        format_team_label(TEAM_OBSERVER_SENTINEL, 4, "TEAM", true).as_deref(),
        Some("REFEREE")
    );

    // E-0321 Q2-E5..E7: Race / Handicap / Color
    let race_got: Vec<usize> = [1, 2, 4, 8, 0x20, 0x41, 0x48, 0]
        .into_iter()
        .map(race_menu_index)
        .collect();
    assert_eq!(race_got, vec![1, 2, 4, 3, 0, 1, 3, 0]);

    let hc_got: Vec<usize> = [100, 99, 90, 89, 80, 79, 70, 69, 60, 59, 50, 0]
        .into_iter()
        .map(handicap_menu_index)
        .collect();
    assert_eq!(hc_got, vec![0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5]);

    assert!(is_valid_color(0) && is_valid_color(11) && !is_valid_color(12));

    // E-0321 Q2-S2: FUN_6f29eac0 观战门下拉条目
    assert_eq!(
        team_popup_entries(2, "TEAM", false, false),
        vec!["TEAM 1", "TEAM 2"]
    );
    assert_eq!(
        team_popup_entries(2, "TEAM", true, false),
        vec!["TEAM 1", "TEAM 2", "OBSERVER"]
    );
    assert_eq!(
        team_popup_entries(2, "TEAM", true, true),
        vec!["TEAM 1", "TEAM 2", "REFEREE"]
    );
}

#[test]
fn t3_real_corpus_worldedit_data_and_strings_lookup() {
    assert_eq!(
        WORLDEDIT_RUNTIME_CONFIG_FILES,
        [
            r"UI\MiscData.txt",
            r"UI\WorldEditData.txt",
            r"UI\WorldEditGameStrings.txt",
        ]
    );
    let Some((mut chain, gamedir)) = open_corpus_chain() else {
        eprintln!("SKIP t3: corpus not present at {CORPUS}");
        return;
    };
    let we_data_bytes = read_mpq(&mut chain, &gamedir, r"UI\WorldEditData.txt");
    let we_str_bytes = read_mpq(&mut chain, &gamedir, r"UI\WorldEditGameStrings.txt");
    let table = WorldEditLookupTable::parse(
        &String::from_utf8_lossy(&we_data_bytes),
        &String::from_utf8_lossy(&we_str_bytes),
    );
    assert!(
        table.map_sizes.len() >= 5,
        "real [MapSizes] must have >=5 tiers, got {}",
        table.map_sizes.len()
    );
    assert!(
        table.tilesets.len() >= 12,
        "real [TileSets] must have >=12 tilesets, got {}",
        table.tilesets.len()
    );

    // 验证展开后不再残留未展开 WESTRING_MAPSIZE_* / WESTRING_TILESET_* 键名
    let small = table.lookup_map_size(96, 96);
    let med = table.lookup_map_size(128, 128);
    let huge = table.lookup_map_size(1024, 1024);
    assert!(
        !small.is_empty() && !small.starts_with("WESTRING_"),
        "small={small}"
    );
    assert!(
        !med.is_empty() && !med.starts_with("WESTRING_"),
        "med={med}"
    );
    assert_eq!(huge, table.unknown_label, "overflow -> WESTRING_UNKNOWN");

    for &code in b"LAFWNCYVOKJIZGDXB" {
        let ts = table.lookup_tileset(code);
        assert!(
            !ts.is_empty() && !ts.starts_with("WESTRING_"),
            "tileset '{}' resolved to {:?}",
            code as char,
            ts
        );
    }

    // 真实表驱动 parse_map_info_from_w3i_bytes_with_table
    let w3i = synthetic_w3i_v25_with_flags(0x4);
    let disp = parse_map_info_from_w3i_bytes_with_table(
        r"Maps\FrozenThrone\(2)EchoIsles.w3x",
        Some(&w3i),
        Some(&table),
        None,
    );
    assert_eq!(disp.map_size, small);
    assert_eq!(disp.map_tileset, table.lookup_tileset(b'N'));
}

#[test]
fn t4_minimap_preview_priority_and_skirmish_overlay_quad() {
    // E-0321 Q3-E3..E6: 4 路优先级
    assert_eq!(
        resolve_minimap_preview(None, None, false, &|_| true),
        MinimapPreviewSource::Cleared
    );
    assert_eq!(
        resolve_minimap_preview(
            Some(r"Maps\Test.w3x"),
            Some(MAP_FLAG_HIDE_MINIMAP),
            false,
            &|_| true
        ),
        MinimapPreviewSource::UnknownPlaceholder
    );
    assert_eq!(
        resolve_minimap_preview(Some(r"Maps\Test.w3x"), Some(0), true, &|_| true),
        MinimapPreviewSource::UnknownPlaceholder
    );
    assert_eq!(
        resolve_minimap_preview(Some(r"Maps\Test.w3x"), Some(0), false, &|e| {
            e == "war3mapPreview.tga" || e == "war3mapMap.blp"
        }),
        MinimapPreviewSource::MapArchiveEntry("war3mapPreview.tga")
    );
    assert_eq!(
        resolve_minimap_preview(Some(r"Maps\Test.w3x"), Some(0), false, &|e| {
            e == "war3mapMap.blp"
        }),
        MinimapPreviewSource::MapArchiveEntry("war3mapMap.blp")
    );
    assert_eq!(
        resolve_minimap_preview(Some(r"Maps\Test.w3x"), Some(0), false, &|_| false),
        MinimapPreviewSource::UnknownPlaceholder
    );
    assert_eq!(
        MinimapPreviewSource::UnknownPlaceholder.placeholder_tex(),
        Some(MINIMAP_UNKNOWN_TEX)
    );

    // 真语料 Skirmish 屏验证 Minimap-Unknown.blp 叠层发射
    let Some((mut chain, gamedir)) = open_corpus_chain() else {
        eprintln!("SKIP t4 overlay: corpus not present");
        return;
    };
    let toc = String::from_utf8_lossy(&read_mpq(
        &mut chain,
        &gamedir,
        "UI\\FrameDef\\FrameDef.toc",
    ))
    .into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let game_dll = std::fs::read(gamedir.join("Game.dll")).expect("Game.dll");
    let pe = PeImage::parse(&game_dll).expect("PE");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
    })
    .expect("Definitions::load");
    let compiler = defs.compiler().expect("compiler");
    let tree: FrameTree = compiler
        .build("Skirmish", &dfa, &faces)
        .expect("Skirmish FDF");
    let mut arena = FrameArena::new();
    let root_id = arena.build_from_defs(&def_node_from_tree(&tree, tree.root()));
    arena.register_child_name("Skirmish", root_id);

    let mut ml = SkirmishMapListState::new(&gamedir);
    ml.set_scan(Box::new(|_| {
        Ok(vec![("(2)EchoIsles.w3x".to_string(), false)])
    }));
    // 设置 MAP_HIDE_MINIMAP 旗标使 MinimapImage 必落占位贴图
    let w3i_hidden = synthetic_w3i_v25_with_flags(MAP_FLAG_HIDE_MINIMAP | 0x4);
    ml.set_w3i_loader(Box::new(move |_| Some(w3i_hidden.clone())));
    let mut prefs = RuntimePreferences::new();
    assert!(prefs.write_text(0x43, Some(r"Maps\(2)EchoIsles.w3x")));
    assert!(ml.load_from_pref(&mut prefs));

    let host = LayoutRect {
        c: [0.0, 0.0, 768.0, 1024.0],
    };
    let ui_scale = 1024.0 / 0.8;
    let overlay = ml.build_render_overlay(&arena, &tree, root_id, host, ui_scale);
    assert!(
        overlay
            .map_info_icons
            .iter()
            .any(|ic| ic.tex == MINIMAP_UNKNOWN_TEX),
        "MapInfoPane overlay must emit Minimap-Unknown.blp quad when MAP_HIDE_MINIMAP is set"
    );
    let draw = walk_screen_with_widgets(
        &arena,
        &tree,
        root_id,
        host,
        ui_scale,
        &|_: &war3::fdf::tree::Node| None,
        &[],
        None,
        Some(&overlay),
    );
    assert!(
        draw.textures.iter().any(|t| t == MINIMAP_UNKNOWN_TEX),
        "DrawList must reference Minimap-Unknown.blp"
    );
}
