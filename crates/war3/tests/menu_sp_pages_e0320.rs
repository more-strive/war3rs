//! E-0320 单人四子页共享列表与战役选择消费刀验收套件（M19，2026-12-02）。
//!
//! 逐项覆盖契约 C1–C3 与 `probe_e0320_sp_pages_emu.py` 33/33 Unicorn 真字节对拍向量：
//! - T1（C1）：`FUN_6f2910d0` 四模式目录根表＋`FUN_6f2a2070` Save 三分支（Multiplayer/Profile/WorldEdit）
//!   ＋`FUN_6f29e5b0` (`init_mode`) 设 `pref_id=0x4f` 禁写偏好与清子路径/深度；
//! - T2（C1/C2）：`load_mode_root` 在 `count<=1` 不自动选、在 `count>1` 自动选下标 1（覆盖
//!   mode1 `.w3z` / mode2 `.w3g` / mode3 `.w3n` 三模式过滤）；
//! - T3（C3）：`CampaignMenuState` `NORMAL`/`HARD` 2 项＋档案难度 `0/1/2/3→0/0/1/0`＋
//!   `CampaignListBox` 尺寸/锚点四浮点位型精确对拍；
//! - T4（C2 真语料）：`CustomCampaignMenu`/`ViewReplayScreen`/`LoadSavedGameScreen` 三屏真 FDF
//!   `FileListFrame` 矩形发现＋点选/双击目录/Backspace＋`walk_screen_with_widgets` 高亮与图标 quad 发射。

use std::path::Path;

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::glue::maplist::{
    campaign_difficulty_from_profile, mode_root_dir, CampaignMenuState, FilterMode,
    SkirmishMapBrowser, CAMPAIGN_DIFFICULTY_KEYS, CAMPAIGN_LIST_BOX_HEIGHT_UI,
    CAMPAIGN_LIST_BOX_OFFSET_UI, CAMPAIGN_LIST_BOX_WIDTH_UI, ENTRY_TYPE_CAMPAIGN,
    ENTRY_TYPE_PARENT_DIR, ENTRY_TYPE_REPLAY, ENTRY_TYPE_SIGNED, FILE_LIST_CONTAINER_FRAME,
    LIST_BOX_INSET_UI, PREF_ID_DOMAIN_MAX, ROW_HEIGHT_UI,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::maplist::{SkirmishMapClickOutcome, SkirmishMapListState};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{walk_screen_with_widgets, SOLID_WHITE_TEX_KEY};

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

fn load_screen_corpus(
    screen_name: &str,
) -> Option<(FrameArena, FrameTree, war3::fdf::cframe::FrameId)> {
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
    let tree = compiler.build(screen_name, &dfa, &faces).ok()?;
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    arena.register_child_name(screen_name, root);
    Some((arena, tree, root))
}

#[test]
fn t1_mode_root_dir_and_init_mode_reset() {
    // E-0320 Q1-E1..E6：四模式＋Save 三分支
    assert_eq!(mode_root_dir(FilterMode::Maps, None, false), "Maps\\");
    assert_eq!(
        mode_root_dir(FilterMode::SignedReplay, Some("Arthas"), true),
        "Save\\Multiplayer\\"
    );
    assert_eq!(
        mode_root_dir(FilterMode::SignedReplay, Some("Arthas"), false),
        "Save\\Arthas\\"
    );
    assert_eq!(
        mode_root_dir(FilterMode::SignedReplay, None, false),
        "Save\\WorldEdit\\"
    );
    assert_eq!(mode_root_dir(FilterMode::Replay, None, false), "Replay\\");
    assert_eq!(
        mode_root_dir(FilterMode::Campaign, None, false),
        "Campaigns\\"
    );

    // E-0320 Q2-S1/E1..E3：init_mode 设 pref_id=0x4f（禁写偏好）并清空旧子路径/深度
    let mut br = SkirmishMapBrowser::default();
    br.pref_id = 0x43;
    br.descend_token("StaleSub");
    assert_eq!(br.dir_depth, 1);

    br.init_mode(FilterMode::Replay, None, false);
    assert_eq!(br.filter_mode, FilterMode::Replay);
    assert_eq!(
        br.pref_id, PREF_ID_DOMAIN_MAX,
        "0x4f disables pref writeback"
    );
    assert_eq!(br.current_dir, "Replay\\");
    assert!(br.sub_path.is_empty());
    assert_eq!(br.dir_depth, 0);
    assert_eq!(br.total_added, 0);
    assert!(br.ready);

    // 确认 0x4f 下 select_row 不写偏好
    let mut prefs = RuntimePreferences::new();
    assert!(br.load_mode_root(
        &|_| Ok(vec![
            ("match1.w3g".to_string(), false),
            ("match2.w3g".to_string(), false),
        ]),
        true
    ));
    let _ = br.select_row(0, &mut prefs);
    assert_eq!(prefs.cached_text(PREF_ID_DOMAIN_MAX), None);
}

#[test]
fn t2_load_mode_root_auto_select_gate_and_three_filters() {
    // E-0320 Q3-S7：count <= 1 不自动选；count > 1 自动选下标 1
    let mut br = SkirmishMapBrowser::default();
    br.init_mode(FilterMode::Campaign, None, false);
    assert!(br.load_mode_root(
        &|_| Ok(vec![
            ("OnlyOne.w3n".to_string(), false),
            ("skip.txt".to_string(), false)
        ]),
        true
    ));
    assert_eq!(br.file_entries.len(), 1);
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_CAMPAIGN);
    assert_eq!(br.selected_row, None, "count==1 must NOT auto-select idx 1");

    // count == 2 -> 自动选下标 1
    assert!(br.load_mode_root(
        &|_| Ok(vec![
            ("Alpha.w3n".to_string(), false),
            ("Beta.w3n".to_string(), false),
        ]),
        true
    ));
    assert_eq!(br.selected_row, Some(1));
    assert_eq!(br.selected_path(), Some("Campaigns\\Beta.w3n"));

    // ViewReplay (mode 2)
    br.init_mode(FilterMode::Replay, None, false);
    assert!(br.load_mode_root(
        &|_| Ok(vec![
            ("a.w3g".to_string(), false),
            ("b.w3g".to_string(), false),
            ("c.w3m".to_string(), false),
        ]),
        true
    ));
    assert_eq!(br.file_entries.len(), 2);
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_REPLAY);
    assert_eq!(br.selected_row, Some(1));

    // LoadSaved (mode 1)
    br.init_mode(FilterMode::SignedReplay, Some("Arthas"), false);
    assert!(br.load_mode_root(
        &|_| Ok(vec![
            ("save1.w3z".to_string(), false),
            ("save2.w3z".to_string(), false),
        ]),
        true
    ));
    assert_eq!(br.file_entries.len(), 2);
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_SIGNED);
    assert_eq!(br.selected_path(), Some("Save\\Arthas\\save2.w3z"));
}

#[test]
fn t3_campaign_difficulty_and_layout_constants() {
    // E-0320 Q4-S1..S3 + Q4-E1..E4
    assert_eq!(CAMPAIGN_LIST_BOX_WIDTH_UI.to_bits(), 0x3e8f_5c29);
    assert_eq!(CAMPAIGN_LIST_BOX_HEIGHT_UI.to_bits(), 0x3ec0_0000);
    assert_eq!(CAMPAIGN_LIST_BOX_OFFSET_UI[0].to_bits(), 0xbc23_d70a);
    assert_eq!(CAMPAIGN_LIST_BOX_OFFSET_UI[1].to_bits(), 0x3c4c_cccd);
    assert_eq!(CAMPAIGN_DIFFICULTY_KEYS, ["NORMAL", "HARD"]);

    assert_eq!(campaign_difficulty_from_profile(0), 0);
    assert_eq!(campaign_difficulty_from_profile(1), 0);
    assert_eq!(campaign_difficulty_from_profile(2), 1);
    assert_eq!(campaign_difficulty_from_profile(3), 0);

    let mut st = CampaignMenuState::new(&|k| format!("STR_{k}"), 2);
    assert_eq!(st.difficulty.items, vec!["STR_NORMAL", "STR_HARD"]);
    assert_eq!(st.difficulty_index(), 1, "profile diff=2 -> HARD");
    st.sync_from_profile(1);
    assert_eq!(st.difficulty_index(), 0, "profile diff=1 -> NORMAL");
}

#[test]
fn t4_three_sp_file_list_screens_corpus_layout_click_and_overlay() {
    let host = LayoutRect {
        c: [0.0, 0.0, 768.0, 1024.0],
    };
    let ui_scale = 1024.0 / 0.8;

    let cases: [(&str, u8, FilterMode, &str, &str, &str); 3] = [
        (
            "CustomCampaignMenu",
            6,
            FilterMode::Campaign,
            "Campaigns",
            "MyCampaign.w3n",
            "icon-file.blp",
        ),
        (
            "ViewReplayScreen",
            13,
            FilterMode::Replay,
            "Replay",
            "LastReplay.w3g",
            "icon-file-melee.blp",
        ),
        (
            "LoadSavedGameScreen",
            14,
            FilterMode::SignedReplay,
            "Save/Default",
            "AutoSave.w3z",
            "icon-file.blp",
        ),
    ];

    for (fdf_name, screen_id, mode, root_prefix, file_name, expected_icon) in cases {
        let Some((arena, tree, root)) = load_screen_corpus(fdf_name) else {
            println!("SKIP t4 ({fdf_name}): corpus missing");
            return;
        };
        let mut ml = SkirmishMapListState::new_file_list(screen_id, mode, ".", Some("Default"));
        assert_eq!(ml.container_frame, FILE_LIST_CONTAINER_FRAME);
        assert_eq!(ml.ok_case, 0);

        let rp = root_prefix.to_string();
        let fnm = file_name.to_string();
        ml.set_scan(Box::new(move |rel: &str| {
            let norm = rel.replace('\\', "/").trim_end_matches('/').to_string();
            if norm == rp {
                Ok(vec![("SubFolder".to_string(), true), (fnm.clone(), false)])
            } else if norm == format!("{rp}/SubFolder") {
                Ok(vec![(fnm.clone(), false)])
            } else {
                Ok(Vec::new())
            }
        }));
        assert!(ml.load_from_root());
        assert_eq!(ml.browser.row_count(), 2, "{fdf_name}: dir + file");
        assert_eq!(
            ml.browser.selected_row,
            Some(1),
            "{fdf_name}: count>1 auto-selects idx 1"
        );

        // 真实 FDF 的 FileListFrame 矩形发现 + overlay 高亮与图标 quad 发射
        let list_rect = SkirmishMapListState::find_container_rect(
            &arena,
            &tree,
            root,
            host,
            ui_scale,
            FILE_LIST_CONTAINER_FRAME,
        )
        .unwrap_or_else(|| panic!("{fdf_name} must contain FileListFrame"));
        let overlay = ml.build_render_overlay(&arena, &tree, root, host, ui_scale);
        assert_eq!(overlay.map_list_rows.len(), 2, "{fdf_name} 2 visible rows");
        assert!(overlay.map_list_rows[1].selected);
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
        assert!(dl.textures.iter().any(|t| t == SOLID_WHITE_TEX_KEY));
        assert!(
            dl.textures
                .iter()
                .any(|t| t.to_ascii_lowercase().contains(expected_icon)),
            "{fdf_name} should emit {expected_icon}"
        );

        // 双击行 0 进入 SubFolder → Backspace 返回 → 双击行 1 触发 PlayFile(OK)
        let row_h = ROW_HEIGHT_UI * ui_scale;
        let cx = (list_rect[0] + list_rect[2]) * 0.5;
        // 槽 72 钉面行带（R379② 六屏几何延伸）：行 k 中心＝容器顶＋内缩＋row_h×(k+0.5)。
        let inset = LIST_BOX_INSET_UI * ui_scale;
        let cy0 = list_rect[1] + inset + row_h * 0.5;
        let cy1 = list_rect[1] + inset + row_h * 1.5;
        let mut prefs = RuntimePreferences::new();
        assert_eq!(
            ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy0, 1000, &mut prefs),
            SkirmishMapClickOutcome::Consumed
        );
        assert_eq!(
            ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy0, 1100, &mut prefs),
            SkirmishMapClickOutcome::Consumed
        );
        assert_eq!(ml.browser.dir_entries[0].entry_type, ENTRY_TYPE_PARENT_DIR);
        assert!(ml.handle_backspace(1500));
        assert_eq!(ml.browser.dir_depth, 0);
        assert_eq!(
            ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy1, 2000, &mut prefs),
            SkirmishMapClickOutcome::Consumed
        );
        assert_eq!(
            ml.handle_click(&arena, &tree, root, host, ui_scale, cx, cy1, 2100, &mut prefs),
            SkirmishMapClickOutcome::PlayFile
        );
    }
}
