//! E-0322 验收套件（M21 纯消费写码窗）：
//! - T1：真实 MPQ `UI\War3Skins.txt` → `CampaignFile_V0`/`CampaignFile_V1` 与 `CampaignStrings*.txt` 装载/紧凑下标/3D 背景；
//! - T2：64 位解锁位掩码、新档案初值、`FUN_6f2eac70`/`FUN_6f2eb500` 两级列表与 `FUN_6f2c09e0` 难度回写；
//! - T3：CustomCampaign `.w3f` 二进制解析器（v1/v0/v2 拒）与 `CampaignInfoPane` 字段联动；
//! - T4：`CListBoxWar3` 反向滚动条、滚轮步进、选中行对齐与末项置底（对标 Unicorn Q4-E2..E5）；
//! - T5：真语料 FDF（`Skirmish.fdf` + `CustomCampaignMenu.fdf`）+ `CampaignRuntimeState` + `SkirmishMapListState`
//!   滚轮/槽 71 反向滚动条/叠加行偏移 + 屏 6 `.w3f` `CampaignInfoPane` 与 `DifficultyPanel` 显隐联调。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::glue::campaign::{
    build_campaign_select_items, build_mission_select_items, profile_campaign_section,
    CampaignCatalog, CampaignProgress, War3SkinsLookup, DEFAULT_LOCKED_INITIAL_MASK,
    DEFAULT_OPEN_INITIAL_MASK, ITEM_TYPE_CAMPAIGN, ITEM_TYPE_CINEMATIC, ITEM_TYPE_MISSION_MAP,
    ITEM_TYPE_MODEL_CINEMATIC, ITEM_TYPE_SEPARATOR, WAR3_SKINS_PATH,
};
use war3::glue::maplist::FilterMode;
use war3::glue::scroll::ListScrollState;
use war3::glue::w3f::{
    parse_w3f_bytes, CampaignInfoDisplay, W3fMinimapSource,
    CUSTOM_CAMPAIGN_AUTH_ICON_AUTHENTICATED, CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::campaign::CampaignRuntimeState;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::SLOT9_GUARD_VISIBLE_MASK;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn open_corpus_chain() -> (ArchiveChain, PathBuf) {
    let root_dir = Path::new(CORPUS);
    let gamedir_str = format!(
        "{}\\",
        root_dir
            .canonicalize()
            .expect("canonicalize corpus")
            .to_string_lossy()
    );
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).expect("open install root");
    let gamedir = PathBuf::from(opened.root.base());
    (chain, gamedir)
}

fn read_mpq(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> Vec<u8> {
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = chain
        .open_file(name.as_bytes(), 0, gamedir)
        .unwrap_or_else(|e| panic!("open_file {name}: {e:?}"))
    else {
        panic!("missing archive file {name}");
    };
    let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
    let mut buf = vec![0u8; size];
    let mut done = 0;
    while done < size {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .expect("read_file chunk");
        assert!(n > 0);
        done += n;
    }
    buf
}

fn read_mpq_text(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> String {
    String::from_utf8_lossy(&read_mpq(chain, gamedir, name)).into_owned()
}

fn build_sample_w3f(version: u32, flags: u32) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&version.to_le_bytes());
    b.extend_from_slice(&7u32.to_le_bytes());
    b.extend_from_slice(&6059u32.to_le_bytes());
    b.extend_from_slice(b"Founding of Durotar\0");
    b.extend_from_slice(b"Normal\0");
    b.extend_from_slice(b"Blizzard Entertainment\0");
    b.extend_from_slice(b"Lead Rexxar across Kalimdor.\0");
    b.extend_from_slice(&flags.to_le_bytes());
    b.extend_from_slice(&3i32.to_le_bytes());
    b.extend_from_slice(b"CustomBg.mdx\0");
    b.extend_from_slice(b"MinimapMap.w3x\0");
    b.extend_from_slice(&2i32.to_le_bytes());
    b.extend_from_slice(b"AmbSound.mp3\0");
    if version >= 1 {
        b.extend_from_slice(&1i32.to_le_bytes());
        b.extend_from_slice(&100.0f32.to_le_bytes());
        b.extend_from_slice(&2500.0f32.to_le_bytes());
        b.extend_from_slice(&0.25f32.to_le_bytes());
        b.extend_from_slice(&0xff33_6699u32.to_le_bytes());
        b.extend_from_slice(&1i32.to_le_bytes());
    }
    b.extend_from_slice(&2i32.to_le_bytes());
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(b"Act I\0To Tame a Land\0OrcX01.w3x\0");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(b"Act II\0Old Hatreds\0OrcX02.w3x\0");
    b.extend_from_slice(&1i32.to_le_bytes());
    b.push(1);
    b.extend_from_slice(b"OrcX01.w3x\0");
    b
}

#[test]
fn t1_real_mpq_war3skins_and_campaign_strings_v0_v1() {
    let (mut chain, gamedir) = open_corpus_chain();
    let skins = War3SkinsLookup::parse(&read_mpq_text(&mut chain, &gamedir, WAR3_SKINS_PATH));
    assert_eq!(skins.campaign_file(0), Some(r"UI\CampaignStrings.txt"));
    assert_eq!(skins.campaign_file(1), Some(r"UI\CampaignStrings_exp.txt"));

    let roc = CampaignCatalog::parse(&read_mpq_text(
        &mut chain,
        &gamedir,
        skins.campaign_file(0).unwrap(),
    ));
    assert_eq!(roc.campaigns.len(), 5);
    assert_eq!(roc.section_name(0), Some("Tutorial"));
    assert_eq!(roc.section_name(1), Some("Human"));
    assert_eq!(roc.section_name(4), Some("NightElf"));

    let tft = CampaignCatalog::parse(&read_mpq_text(
        &mut chain,
        &gamedir,
        skins.campaign_file(1).unwrap(),
    ));
    // TFT raw_list 含 5 处空串分隔符，共 9 项，紧凑表 4 项
    assert_eq!(tft.raw_list.len(), 9);
    assert_eq!(tft.campaigns.len(), 4);
    assert_eq!(tft.section_name(0), Some("NightElf"));
    assert_eq!(tft.section_name(1), Some("Human"));
    assert_eq!(tft.section_name(2), Some("Undead"));
    assert_eq!(tft.section_name(3), Some("Orc"));
    assert_eq!(tft.section_name(4), None);

    // FUN_6f2b0070 忽略大小写反查紧凑下标
    assert_eq!(tft.find_compact_index("nightelf"), 0);
    assert_eq!(tft.find_compact_index("ORC"), 3);
    assert_eq!(tft.find_compact_index("Undead"), 2);
    assert_eq!(tft.find_compact_index("NoSuch"), 0);
    assert_eq!(tft.find_compact_index(""), 0);

    // FUN_6f2affd0 / FUN_6f2aff30
    assert!(tft.has_open_cinematic(0));
    assert!(!tft.has_end_cinematic(0));
    assert!(!tft.has_open_cinematic(2));
    assert!(tft.has_end_cinematic(2));

    // FUN_6f2ce650 Background "%s_V%d" 映射 4 战役 3D 背景模型
    assert_eq!(
        tft.resolve_background_model(0, 1, &skins),
        Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl")
    );
    assert_eq!(
        tft.resolve_background_model(1, 1, &skins),
        Some(r"UI\Glues\SinglePlayer\Alliance_Exp\Alliance_Exp.mdl")
    );
    assert_eq!(
        tft.resolve_background_model(2, 1, &skins),
        Some(r"UI\Glues\SinglePlayer\Undead3D_Exp\Undead3D_Exp.mdl")
    );
    assert_eq!(
        tft.resolve_background_model(3, 1, &skins),
        Some(r"UI\Glues\SinglePlayer\Orc_Exp\Orc_Exp.mdl")
    );

    // Orc Mission1 尾带 ,1 自动解锁；Undead Mission13 为 .mdl 模型过场 (type=4)
    assert!(tft.campaigns[3].missions[1].default_unlocked);
    assert_eq!(
        tft.campaigns[2].missions[13].item_type,
        ITEM_TYPE_MODEL_CINEMATIC
    );
    assert_eq!(
        tft.campaigns[0].missions[0].item_type,
        ITEM_TYPE_MISSION_MAP
    );
}

#[test]
fn t2_campaign_64bit_unlock_masks_lists_and_difficulty_writeback() {
    let (mut chain, gamedir) = open_corpus_chain();
    let skins = War3SkinsLookup::parse(&read_mpq_text(&mut chain, &gamedir, WAR3_SKINS_PATH));
    let tft = CampaignCatalog::parse(&read_mpq_text(
        &mut chain,
        &gamedir,
        skins.campaign_file(1).unwrap(),
    ));

    assert_eq!(profile_campaign_section(0), "Campaign");
    assert_eq!(profile_campaign_section(1), "Campaign1");

    let mut prog = CampaignProgress::new_for_profile("Arthas", 1, &tft);
    assert_eq!(prog.section_name, "Campaign1");
    assert_eq!(prog.difficulty, 1);
    assert_eq!(prog.tutorial_cleared, 0);
    assert_eq!(prog.show_screen, 0);
    // DefaultOpen: NightElf(0)=1, Human(1)=0, Undead(2)=0, Orc(3)=1
    assert_eq!(prog.mask(0), DEFAULT_OPEN_INITIAL_MASK);
    assert_eq!(prog.mask(1), DEFAULT_LOCKED_INITIAL_MASK);
    assert_eq!(prog.mask(2), DEFAULT_LOCKED_INITIAL_MASK);
    assert_eq!(prog.mask(3), DEFAULT_OPEN_INITIAL_MASK);

    // 位查询与写位（含 high word bit 35 与 oob 64→false）
    assert!(prog.is_campaign_unlocked(0));
    assert!(!prog.is_campaign_unlocked(1));
    assert!(prog.is_open_cinematic_visible(0));
    assert!(!prog.is_end_cinematic_visible(0));
    assert!(!prog.is_open_cinematic_played(0));
    assert!(prog.is_mission0_autostart(0));
    assert!(prog.is_mission_unlocked(0, 0));
    assert!(!prog.is_mission_unlocked(0, 1));

    prog.set_campaign_unlocked(1, true);
    prog.set_mission_unlocked(0, 35, true);
    prog.set_open_cinematic_played(0, true);
    prog.set_mission0_autostart(0, false);
    assert!(prog.is_campaign_unlocked(1));
    assert!(prog.is_mission_unlocked(0, 35));
    assert!(!prog.is_mission_unlocked(0, 64));
    assert_eq!(prog.mask(0), 0xD000_0008_0000_0001);

    // FUN_6f2eac70 战役列表（含空串分隔符与解锁门）
    let camp_items = build_campaign_select_items(&tft, &prog);
    let visible_camps: Vec<&str> = camp_items
        .iter()
        .filter(|i| i.item_type == ITEM_TYPE_CAMPAIGN)
        .map(|i| i.target.as_str())
        .collect();
    assert_eq!(visible_camps, vec!["NightElf", "Human", "Orc"]);
    assert!(camp_items
        .iter()
        .any(|i| i.item_type == ITEM_TYPE_SEPARATOR));

    // FUN_6f2eb500 任务列表：Orc 自动解锁 Mission1 (default_unlocked=1)；NightElf 显 OpenCinematic + Mission0
    let (_h, _n, ne_missions) =
        build_mission_select_items(&tft, &mut prog, "NightElf").expect("NE missions");
    assert_eq!(ne_missions.len(), 2);
    assert_eq!(ne_missions[0].item_type, ITEM_TYPE_CINEMATIC);
    assert_eq!(ne_missions[1].item_type, ITEM_TYPE_MISSION_MAP);

    assert!(!prog.is_mission_unlocked(3, 1));
    let (_h, _n, orc_missions) =
        build_mission_select_items(&tft, &mut prog, "Orc").expect("Orc missions");
    assert!(prog.is_mission_unlocked(3, 1)); // FUN_6f22b930 自动置位
    assert_eq!(orc_missions.len(), 2);

    // FUN_6f2c09e0 难度回写 + 自定义战役门 + TutorialCleared
    assert_eq!(prog.resolve_difficulty_and_writeback(None, 0, 9), 1);
    assert_eq!(prog.difficulty, 1);
    assert_eq!(prog.resolve_difficulty_and_writeback(None, 1, 9), 2);
    assert_eq!(prog.difficulty, 2);
    assert_eq!(prog.resolve_difficulty_and_writeback(None, 2, 9), 3);
    assert_eq!(prog.difficulty, 3);
    assert_eq!(prog.resolve_difficulty_and_writeback(None, 99, 9), 1);
    assert_eq!(prog.difficulty, 1);
    assert_eq!(
        prog.resolve_difficulty_and_writeback(Some(r"Campaigns\Demo.w3n"), 1, 2),
        2
    );
    assert_eq!(prog.difficulty, 1); // 自定义战役分支不覆写官方难度
    prog.set_tutorial_cleared(true);
    assert_eq!(prog.tutorial_cleared, 1);
}

#[test]
fn t3_w3f_binary_parser_and_campaign_info_pane() {
    let v1 = parse_w3f_bytes(&build_sample_w3f(1, 0x05), 2).expect("v1 ok");
    assert_eq!(v1.save_count, 7);
    assert_eq!(v1.editor_version, 6059);
    assert_eq!(v1.name, "Founding of Durotar");
    assert_eq!(v1.author, "Blizzard Entertainment");
    assert_eq!(v1.buttons.len(), 2);
    assert_eq!(v1.maps.len(), 1);
    assert_eq!(v1.fog.fog_style, 1);
    assert_eq!(v1.fog.fog_z_start, 100.0);
    assert_eq!(v1.fog.fog_z_end, 2500.0);

    // flags=5 (bit0=variable diff, bit2=nested archive minimap), Blizzard 签名
    let disp_var = CampaignInfoDisplay::from_w3f(&v1, true, &|k| format!("UI:{k}"));
    assert_eq!(disp_var.auth_icon, CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD);
    assert_eq!(disp_var.difficulty_text, "UI:VARIABLE");
    assert!(disp_var.show_difficulty_panel);
    assert_eq!(disp_var.difficulty_select_idx, Some(1));
    assert_eq!(disp_var.num_missions, 2);
    assert_eq!(
        disp_var.minimap_source,
        W3fMinimapSource::NestedMapArchive("MinimapMap.w3x".into())
    );

    // flags=0 (固定难度, 直接贴图), 非 Blizzard 签名
    let v1_fixed = parse_w3f_bytes(&build_sample_w3f(1, 0x00), 2).expect("v1 fixed ok");
    let disp_fix = CampaignInfoDisplay::from_w3f(&v1_fixed, false, &|k| format!("UI:{k}"));
    assert_eq!(disp_fix.auth_icon, CUSTOM_CAMPAIGN_AUTH_ICON_AUTHENTICATED);
    assert_eq!(disp_fix.difficulty_text, "Normal");
    assert!(!disp_fix.show_difficulty_panel);
    assert_eq!(disp_fix.difficulty_select_idx, None);
    assert_eq!(
        disp_fix.minimap_source,
        W3fMinimapSource::DirectTexture("MinimapMap.w3x".into())
    );

    // v0 回退 fog_style=-1, cursor_race=0；v2 拒绝
    let v0 = parse_w3f_bytes(&build_sample_w3f(0, 0), 1).expect("v0 ok");
    assert_eq!(v0.fog.fog_style, -1);
    assert_eq!(v0.fog.cursor_race, 0);
    assert!(parse_w3f_bytes(&build_sample_w3f(2, 0), 2).is_none());
}

#[test]
fn t4_listbox_reversed_scrollbar_wheel_and_align() {
    let mut s = ListScrollState::new();
    s.sync_window(25, 15);
    assert!(s.is_active());
    assert_eq!((s.max, s.cur, s.first_visible()), (10.0, 10.0, 0));

    // 上滚钳制、下滚 3 次、上滚 1 次
    assert!(s.handle_wheel(120));
    assert_eq!((s.cur, s.first_visible()), (10.0, 0));
    for _ in 0..3 {
        assert!(s.handle_wheel(-120));
    }
    assert_eq!((s.cur, s.first_visible()), (7.0, 3));
    assert!(s.handle_wheel(120));
    assert_eq!((s.cur, s.first_visible()), (8.0, 2));

    // 选中行对齐（视野内/上方/下方）
    s.set_value(6.0, false); // first=4, vis 4..=18
    s.align_selected(10);
    assert_eq!(s.cur, 6.0);
    s.align_selected(2);
    assert_eq!((s.cur, s.first_visible()), (8.0, 2));
    s.align_selected(22);
    assert_eq!((s.cur, s.first_visible()), (2.0, 8));

    // 末项置底
    assert_eq!(s.scroll_to_bottom_and_select_last(), Some(24));
    assert_eq!((s.cur, s.first_visible()), (0.0, 10));

    // 行数缩回可见范围内自动隐藏并复位
    s.sync_window(10, 15);
    assert!(!s.is_active());
    assert_eq!(s.first_visible(), 0);
}

#[test]
fn t5_real_fdf_campaign_rt_wheel_scroll_and_custom_w3f_overlay() {
    let (mut chain, gamedir) = open_corpus_chain();

    // 1) CampaignRuntimeState 真 MPQ 装配与 3D 背景路径联动
    let skins_txt = read_mpq_text(&mut chain, &gamedir, WAR3_SKINS_PATH);
    let skins = War3SkinsLookup::parse(&skins_txt);
    let camp_txt = read_mpq_text(&mut chain, &gamedir, skins.campaign_file(1).unwrap());
    let mut crt = CampaignRuntimeState::from_mpq_texts(&skins_txt, &camp_txt, 1, "Default");
    assert_eq!(crt.catalog.campaigns.len(), 4);
    assert_eq!(
        crt.active_background_model.as_deref(),
        Some(r"UI\Glues\SinglePlayer\NightElf_Exp\NightElf_Exp.mdl")
    );
    assert!(crt.enter_campaign("Orc"));
    assert_eq!(
        crt.active_background_model.as_deref(),
        Some(r"UI\Glues\SinglePlayer\Orc_Exp\Orc_Exp.mdl")
    );
    assert_eq!(crt.select_difficulty_and_writeback(1), 2);

    // 2) 编译真实 Skirmish.fdf 与 CustomCampaignMenu.fdf
    let game_dll = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    let pe = PeImage::parse(&game_dll).expect("PeImage");
    let dfa = Dfa::from_pe(&pe).expect("Dfa");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let toc_raw = read_mpq(&mut chain, &gamedir, r"UI\FrameDef\FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc_raw)
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    for extra in [
        r"UI\FrameDef\Glue\StandardTemplates.fdf",
        r"UI\FrameDef\UI\EscMenuTemplates.fdf",
        r"UI\FrameDef\Glue\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.into());
    }
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
    })
    .expect("Definitions::load");
    let compiler = defs.compiler().expect("compiler");

    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let ui_scale = 800.0f32 / 0.8;

    // 2a) 屏 5 Skirmish 真 FDF + 30 张合成地图：验证滚轮步进、first_visible 与叠加渲染行偏移
    let sk_tree: FrameTree = compiler.build("Skirmish", &dfa, &faces).expect("Skirmish");
    let sk_dnode = def_node_from_tree(&sk_tree, sk_tree.root());
    let mut sk_arena = FrameArena::new();
    let sk_root = sk_arena.build_from_defs(&sk_dnode);
    sk_arena.register_child_name("Skirmish", sk_root);
    let mut ml = SkirmishMapListState::new(PathBuf::from(&gamedir));
    ml.set_scan(Box::new(|_| {
        Ok((0..30)
            .map(|i| (format!("Map_{i:02}.w3x"), false))
            .collect())
    }));
    ml.browser.load_dir(r"Maps\Test", &*ml.scan);
    ml.loaded = true;
    assert!(ml.handle_wheel(&sk_arena, &sk_tree, sk_root, host, ui_scale, -120));
    assert!(ml.handle_wheel(&sk_arena, &sk_tree, sk_root, host, ui_scale, -120));
    assert_eq!(ml.first_visible, 2);
    assert!(ml.scroll.is_active());
    let ov = ml.build_render_overlay(&sk_arena, &sk_tree, sk_root, host, ui_scale);
    assert!(!ov.map_list_rows.is_empty());
    assert_eq!(ov.map_list_rows[0].text, "Map_02.w3x");
    // 上滚回到第 1 行
    assert!(ml.handle_wheel(&sk_arena, &sk_tree, sk_root, host, ui_scale, 120));
    assert_eq!(ml.first_visible, 1);

    // 2b) 屏 6 CustomCampaignMenu 真 FDF + .w3f 信息面板与 DifficultyPanel 显隐
    let cc_tree: FrameTree = compiler
        .build("CustomCampaignMenu", &dfa, &faces)
        .expect("CustomCampaignMenu");
    let cc_dnode = def_node_from_tree(&cc_tree, cc_tree.root());
    let mut cc_arena = FrameArena::new();
    let cc_root = cc_arena.build_from_defs(&cc_dnode);
    cc_arena.register_child_name("CustomCampaignMenu", cc_root);
    let mut cc =
        SkirmishMapListState::new_file_list(6, FilterMode::Campaign, PathBuf::from(&gamedir), None);
    cc.set_scan(Box::new(|_| {
        Ok(vec![("SubDir".into(), true), ("Durotar.w3n".into(), false)])
    }));
    cc.set_w3f_loader(Box::new(|_| Some(build_sample_w3f(1, 0x05))));
    cc.custom_campaign_blizzard_auth = true;
    cc.load_from_root();
    let info = cc
        .custom_campaign_info
        .as_ref()
        .expect("w3f parsed on selection");
    assert_eq!(info.name, "Founding of Durotar");
    assert_eq!(info.num_missions, 2);
    assert!(info.show_difficulty_panel);
    assert_eq!(info.difficulty_select_idx, Some(1));
    assert_eq!(info.auth_icon, CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD);
    cc.sync_custom_campaign_difficulty_panel(&mut cc_arena);
    if let Some(fid) = cc_arena.find_child("DifficultyPanel") {
        assert_eq!(
            cc_arena.body(fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0,
            "flags&1=1 时 DifficultyPanel 应可见"
        );
    }
    let cc_ov = cc.build_render_overlay(&cc_arena, &cc_tree, cc_root, host, ui_scale);
    assert!(
        cc_ov
            .map_info_icons
            .iter()
            .any(|q| q.tex == CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD),
        "AuthIcon 应使用 Blizzard 认证图标"
    );
}
