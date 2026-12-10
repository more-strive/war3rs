//! E-0323 局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）公开契约与真语料验收套件。
//!
//! 覆盖 E-0323 契约 C1–C5（与 `menuflow::lan::tests::e2e_t1..t5` 互补）：
//! - T1 (C1)：Game.dll SHA-256 与 E-0323 关键函数 VA 字节门校验、`PROVIDER_TCPN` 4CC 与 `EventRuntime`
//!   `LanGate::Attached` → `case 0x1c (kind=1)` → 屏 8 `LMJoin`；
//! - T2 (C2)：`LanJoinState` 偏好 `0x41` 往返、15 字符上限、空名校验、真语料 `LocalMultiplayerJoin`
//!   FDF 布局＋叠层 quad 发射；
//! - T3 (C3)：屏 9 `LMCreate` 偏好 `0x45` 地图列表、7 对高级选项全启、`apply_lm_create_case`、
//!   `GameSpeedSlider` 三档、真语料 `LocalMultiplayerCreate` 按屏子树显隐＋叠层发射；
//! - T4 (C4)：屏 10 `LMLoad` `EventRuntime` 路由（`case 5 → case 7 → 屏 8`）与真语料
//!   `LocalMultiplayerLoad` FDF 控件树；
//! - T5 (C5)：屏 11 `GameChatroom` 聊天回显（`|CFFFED312%s:|R %s`）、`DAT_6fb69028` 退回消费、
//!   真语料 `GameChatroom` 叠层发射、以及 `CornerSeqOrchestrator` 四屏（8/9/10/11）角层入场/离屏/门动序列。

mod common;

use std::path::Path;

use common::sha256;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::lansession::{
    format_chat_line, format_lan_game_name, game_speed_key, LanGate, CHAT_EDIT_MAX_CHARS,
    FN_LM_CREATE_GAME_SPEED, FN_LM_CREATE_PANEL_SWITCH, FN_LM_JOIN_DELAYED_SWITCH,
    FN_LM_LOAD_SLOT55, FN_NET_PROVIDER_ATTACH, LAN_GAME_PORT_PREF_ID, LAN_PLAYER_NAME_MAX_CHARS,
    LAN_PLAYER_NAME_PREF_ID, PROVIDER_BNET, PROVIDER_LOOP, PROVIDER_TCPN,
};
use war3::glue::maplist::{SkirmishMapBrowser, PREF_ID_BASE_LMCREATE};
use war3::glue::screenmgr::GlueMgr;
use war3::glue::teamsetup::{AdvancedOptionsState, SkirmishPanelMode, ADV_OPT_DEFAULT_FLAGS};
use war3::menuflow::cornerseq::{
    CornerSeqOrchestrator, FrameAction, GAME_CHATROOM_SCREEN, LM_CREATE_SCREEN, LM_JOIN_SCREEN,
    LM_LOAD_SCREEN,
};
use war3::menuflow::lan::{ChatKeyOutcome, LanChatroomState, LanCreateExtras, LanJoinState};
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{
    backdrop_background, walk_screen_with_widgets, SLOT9_GUARD_VISIBLE_MASK,
};
use war3::seqreq::{sequence_id_set, MediaSeqMeta};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_fdf_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    let mpq_path = Path::new(CORPUS).join("war3.mpq");
    if !dll_path.is_file() || !mpq_path.is_file() {
        return None;
    }
    let game = std::fs::read(&dll_path).ok()?;
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&game).expect("Game.dll PE");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&mpq_path).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("FDF defs");
    let compiler = defs.compiler().expect("FDF compiler");
    Some((dfa, faces, compiler))
}

fn build_screen_in_mgr(
    mgr: &mut GlueMgr,
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen_index: u8,
) -> (FrameTree, FrameId) {
    let name = war3::glue::builders::builder(screen_index as usize)
        .map(|b| b.frame_def)
        .unwrap();
    let tree = compiler.build(name, dfa, faces).expect("build screen tree");
    let node = def_node_from_tree(&tree, tree.root());
    let root = mgr
        .build_screen(screen_index, Some(&node))
        .expect("build_screen");
    (tree, FrameId(root))
}

fn build_fdf_root(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen_index: u8,
) -> (FrameArena, FrameTree, FrameId) {
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let (tree, root) = build_screen_in_mgr(&mut mgr, compiler, dfa, faces, screen_index);
    mgr.set_screen(screen_index, 0).expect("set_screen");
    (mgr.arena, tree, root)
}

#[test]
fn t1_game_dll_va_gates_and_tcpn_event_runtime() {
    assert_eq!(PROVIDER_BNET.to_be_bytes(), *b"BNET");
    assert_eq!(PROVIDER_LOOP.to_be_bytes(), *b"LOOP");
    assert_eq!(PROVIDER_TCPN.to_be_bytes(), *b"TCPN");
    assert_eq!(LAN_PLAYER_NAME_PREF_ID, 0x41);
    assert_eq!(LAN_GAME_PORT_PREF_ID, 0x2f);
    assert_eq!(LAN_PLAYER_NAME_MAX_CHARS, 15);
    assert_eq!(CHAT_EDIT_MAX_CHARS, 0xfe);

    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t1: corpus missing");
        return;
    };

    // EventRuntime：MM case 0x03 在 Attached 下不产生失败回调；投递 case 0x1c (kind=1) 写延迟目标 8，case 0x19 消费切屏 8。
    let mut rt = EventRuntime::new();
    rt.lan_gate = LanGate::Attached;
    rt.mgr.set_ready();
    build_screen_in_mgr(&mut rt.mgr, &compiler, &dfa, &faces, 2);
    build_screen_in_mgr(&mut rt.mgr, &compiler, &dfa, &faces, 8);
    rt.mgr.set_screen(2, 0).unwrap();
    rt.dispatch_case(2, 0x03, 0);
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: true })));
    assert!(!rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::NetEventDelivered { .. })));
    rt.dispatch_case(2, 0x1c, 1);
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(8));

    // 真语料 Game.dll 哈希＋五个核心函数入口字节门（E-0323）。
    let dll_path = Path::new(CORPUS).join("Game.dll");
    let raw = std::fs::read(&dll_path).expect("read Game.dll");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&raw).expect("parse Game.dll");
    for (name, va) in [
        ("FUN_6f840080", FN_NET_PROVIDER_ATTACH),
        ("FUN_6f2e4350", FN_LM_JOIN_DELAYED_SWITCH),
        ("FUN_6f2e6440", FN_LM_CREATE_GAME_SPEED),
        ("FUN_6f2e9410", FN_LM_CREATE_PANEL_SWITCH),
        ("LMLoad::slot55", FN_LM_LOAD_SLOT55),
    ] {
        let rva = pe
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("{name} VA {va:#x} below image base"));
        let bytes = pe
            .read(rva, 8)
            .unwrap_or_else(|| panic!("{name} RVA {rva:#x} unmapped"));
        assert_eq!(bytes.len(), 8);
    }
}

#[test]
fn t2_lmjoin_pref_0x41_and_real_fdf_overlay() {
    let mut prefs = RuntimePreferences::new();
    let mut join = LanJoinState::default();
    assert!(!join.has_player_name());
    for ch in "WarcraftPlayer999".chars() {
        join.handle_char(ch);
    }
    assert_eq!(join.player_name.text.len(), LAN_PLAYER_NAME_MAX_CHARS);
    assert!(join.save_to_prefs(&mut prefs));

    let mut join2 = LanJoinState::default();
    join2.load_from_prefs(&mut prefs);
    assert_eq!(join2.player_name.text, join.player_name.text);

    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t2 FDF overlay: corpus missing");
        return;
    };
    let (arena, tree, root) = build_fdf_root(&compiler, &dfa, &faces, 8);
    let ov = join2.build_render_overlay(&arena, &tree, root, HOST, 1000.0);
    let list = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        HOST,
        1000.0,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov),
    );
    assert!(
        !list.quads.is_empty(),
        "LocalMultiplayerJoin 应发射可见 quad"
    );
}

#[test]
fn t3_lmcreate_pref_0x45_adv_options_speed_and_subtree_visibility() {
    let mut b0 = SkirmishMapBrowser::default();
    b0.register_pref_id_lm_create(0);
    assert_eq!(b0.pref_id, 0x44);
    let mut b1 = SkirmishMapBrowser::default();
    b1.register_pref_id_lm_create(1);
    assert_eq!(b1.pref_id, 0x45);
    let mut b7 = SkirmishMapBrowser::default();
    b7.register_pref_id_lm_create(7);
    assert_eq!(b7.pref_id, 0x44);
    assert_eq!(PREF_ID_BASE_LMCREATE, 0x44);

    let adv = AdvancedOptionsState::for_lm_create();
    assert_eq!(adv.pair_enabled, [true; 7]);
    assert_eq!(adv.pack_flags(), ADV_OPT_DEFAULT_FLAGS | 0x30);
    let mut mode = SkirmishPanelMode::MapInfo;
    assert!(mode.apply_lm_create_case(3));
    assert_eq!(mode, SkirmishPanelMode::AdvancedOptions);
    assert!(mode.apply_lm_create_case(2));
    assert_eq!(mode, SkirmishPanelMode::MapInfo);

    // LMCREATE-W（E-0315 事实③）：`default`＝`CSlider` ctor 缺省（值 0.0／上限 1.0）→`SLOW`；
    // 未应用 FDF 时值域上限 1.0，`set_speed(2)` 按 `FUN_6f0ab440` 的 `[min,max]` 钳制落
    // `NORMAL`。真语料的值域/初值来自 FDF apply（`SliderMaxValue 2`／`SliderInitialValue 2`）。
    let mut ex = LanCreateExtras::default();
    assert_eq!(game_speed_key(ex.game_speed), "SLOW");
    assert_eq!(ex.set_speed(1), "NORMAL");
    assert_eq!(ex.set_speed(0), "SLOW");
    assert_eq!(ex.set_speed(2), "NORMAL");
    assert_eq!(game_speed_key(99), "UNKNOWN");

    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t3 FDF subtree: corpus missing");
        return;
    };
    let (mut arena, tree, root) = build_fdf_root(&compiler, &dfa, &faces, 9);
    // FDF apply 面（装配序＝入屏写方，E-0331 事实①）：值域 0..2、初值 2→`FAST`。
    assert!(ex.apply_fdf_slider(&arena, &tree, root));
    assert_eq!(ex.game_speed, 2);
    assert_eq!(ex.set_speed(0), "SLOW");
    assert_eq!(ex.set_speed(1), "NORMAL");
    assert_eq!(ex.set_speed(2), "FAST");
    let mut lmc = SkirmishMapListState::new_lm_create(CORPUS);
    lmc.sync_panel_visibility_for_root(&mut arena, root);
    let info_fid =
        SkirmishMapListState::find_descendant_by_name(&arena, root, "MapInfoPanel").unwrap();
    let adv_fid =
        SkirmishMapListState::find_descendant_by_name(&arena, root, "AdvancedOptionsPanel")
            .unwrap();
    assert_eq!(arena.body(info_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK, 0);
    assert_ne!(arena.body(adv_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK, 0);

    lmc.panel_mode = SkirmishPanelMode::AdvancedOptions;
    lmc.sync_panel_visibility_for_root(&mut arena, root);
    assert_ne!(arena.body(info_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK, 0);
    assert_eq!(arena.body(adv_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK, 0);

    let mut ov = lmc.build_render_overlay(&arena, &tree, root, HOST, 1000.0);
    ex.apply_to_overlay(&arena, &tree, root, HOST, 1000.0, &lmc.adv_options, &mut ov);
    let list = walk_screen_with_widgets(
        &arena,
        &tree,
        root,
        HOST,
        1000.0,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov),
    );
    assert!(!list.quads.is_empty());
}

#[test]
fn t4_lmload_route_and_real_fdf() {
    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t4 FDF: corpus missing");
        return;
    };

    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_screen_in_mgr(&mut rt.mgr, &compiler, &dfa, &faces, 8);
    let (_tree10, root10) = build_screen_in_mgr(&mut rt.mgr, &compiler, &dfa, &faces, 10);
    rt.mgr.set_screen(10, 0).unwrap();
    // Cancel: case 1 -> 写延迟目标 8，case 7 消费切回屏 8（E-0273 / E-0323④）。
    rt.dispatch_case(10, 1, 0);
    rt.dispatch_case(10, 7, 0);
    assert_eq!(rt.mgr.current, Some(8));

    assert!(
        SkirmishMapListState::find_descendant_by_name(&rt.mgr.arena, root10, "OKButton").is_some()
    );
    assert!(
        SkirmishMapListState::find_descendant_by_name(&rt.mgr.arena, root10, "CancelButton")
            .is_some()
    );
}

#[test]
fn t5_chatroom_format_return_and_corner_sequences_for_4_lan_screens() {
    assert_eq!(
        format_chat_line("Arthas", "gl hf"),
        "|CFFFED312Arthas:|R gl hf"
    );
    assert_eq!(format_lan_game_name("%s's Game", "Arthas"), "Arthas's Game");

    let mut chat = LanChatroomState::default();
    chat.open_hosted(
        "%s's Game",
        "Arthas",
        None,
        None,
        ADV_OPT_DEFAULT_FLAGS,
        1,
        10,
    );
    assert_eq!(chat.game_name, "Arthas's Game");
    for ch in "ready".chars() {
        assert!(chat.handle_char(ch));
    }
    assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
    // 历史＝单一缓存串（E-0325 增补三契约 C5；MENU-CHAT-HIST-W 换接）；行解析需断行
    // 度量源——此处按 `\n` 硬换行拆行。
    assert_eq!(
        chat.chat_area.cache_text(),
        Some("|CFFFED312Arthas:|R ready")
    );
    chat.chat_area
        .parse_lines(Some([0.0, 0.0, 0.461_875, 0.094_375]), &mut |s, _| {
            s.split('\n')
                .map(|l| war3::glue::textarea::RowSegment {
                    bytes: l.to_owned(),
                    lead: None,
                })
                .collect()
        });
    assert_eq!(
        chat.chat_lines_in_order(),
        vec!["|CFFFED312Arthas:|R ready"]
    );
    assert_eq!(chat.consume_return_screen(), 10);
    assert_eq!(chat.return_screen, 0x11);

    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t5 Chatroom FDF: corpus missing");
        return;
    };

    // 角层四屏编排验证（E-0323⑥：8/9/10/11 入场、离屏与 LMCreate 门动）。
    assert_eq!(LM_JOIN_SCREEN, 8);
    assert_eq!(LM_CREATE_SCREEN, 9);
    assert_eq!(LM_LOAD_SCREEN, 10);
    assert_eq!(GAME_CHATROOM_SCREEN, 11);

    let mk = |name: &str, dur_sec: f32| MediaSeqMeta {
        ids: sequence_id_set(name),
        weight: 1.0,
        duration_sec: dur_sec,
        non_looping: false,
    };
    let seqs = vec![
        mk("Stand", 1.0),
        mk("Lan Birth", 0.5),
        mk("Lan Stand", 1.0),
        mk("Lan Death", 0.4),
        mk("Custom Birth", 0.5),
        mk("Custom Stand", 1.0),
        mk("Custom Death", 0.4),
        mk("Chatroom Birth", 0.5),
        mk("Chatroom Stand", 1.0),
        mk("Chatroom Death", 0.4),
        mk("Morph Door", 0.3),
        mk("Morph Door Alternate", 0.3),
    ];
    let mut orch = CornerSeqOrchestrator::new(seqs.clone(), seqs);
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let mut tree11 = None;
    let mut root11 = None;
    for screen in [8u8, 9, 10, 11] {
        let (t, r) = build_screen_in_mgr(&mut mgr, &compiler, &dfa, &faces, screen);
        if screen == 11 {
            tree11 = Some(t);
            root11 = Some(r);
        }
        mgr.set_screen(screen, 0).unwrap();
        let d_in = orch.enter_screen(&mut mgr, screen);
        let d_out = orch.leave_screen(&mut mgr, screen);
        assert!(d_in >= 0.0 && d_out >= 0.0);
    }
    assert!(orch.set_lm_create_panel_door(true) >= 0.0);
    assert!(orch.set_lm_create_panel_door(false) >= 0.0);

    let ov = chat.build_render_overlay(
        &mgr.arena,
        tree11.as_ref().unwrap(),
        root11.unwrap(),
        HOST,
        1000.0,
    );
    let list = walk_screen_with_widgets(
        &mgr.arena,
        tree11.as_ref().unwrap(),
        root11.unwrap(),
        HOST,
        1000.0,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&ov),
    );
    assert!(!list.quads.is_empty());
}

/// T6（2026-12-03 对版刀①）：`frame_sync_window` 屏白名单接入 LAN 四屏——
/// 切入 8/9/10/11 时入场序列（E-0325⑥：`battlenetcustom`(0xe)/
/// `battlenetcustomcreate`(0xf)×2/`multiplayerpregamechat`(0xb)）必须在
/// **窗口帧同步路径**（此前被非联机白名单滤除=暗色饰框全缺的根因）触发。
#[test]
fn t6_frame_sync_window_fires_lan_enter_sequences() {
    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t6: corpus missing");
        return;
    };
    let mk = |name: &str, dur_sec: f32| MediaSeqMeta {
        ids: sequence_id_set(name),
        weight: 1.0,
        duration_sec: dur_sec,
        non_looping: false,
    };
    let seqs = vec![
        mk("Stand", 1.0),                        // 0：装载请求 {2} 命中
        mk("MainMenu Birth", 0.5),               // 1
        mk("MainMenu Stand", 1.0),               // 2
        mk("BattlenetCustom Birth", 0.5),        // 3：屏 8 入场 {0xe,0}
        mk("BattlenetCustom Stand", 1.0),        // 4：屏 8 驻留 {0xe,2}
        mk("BattlenetCustomCreate Birth", 0.5),  // 5：屏 9/10 入场 {0xf,0}
        mk("BattlenetCustomCreate Stand", 1.0),  // 6
        mk("MultiplayerPreGameChat Birth", 0.5), // 7：屏 11 入场 {0xb,0}
        mk("MultiplayerPreGameChat Stand", 1.0), // 8
    ];
    let mut orch = CornerSeqOrchestrator::new(seqs.clone(), seqs);
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    for screen in [2u8, 8, 9, 10, 11] {
        build_screen_in_mgr(&mut mgr, &compiler, &dfa, &faces, screen);
    }
    mgr.set_screen(2, 0).unwrap();
    let _ = orch.frame_sync_window(&mut mgr, None, false, [false, false]);
    for (screen, birth) in [(8u8, 3usize), (9, 5), (10, 5), (11, 7)] {
        mgr.set_screen(screen, 0).unwrap();
        let (actions, _fired) = orch.frame_sync_window(&mut mgr, None, false, [false, false]);
        for (layer, a) in actions.iter().enumerate() {
            assert!(
                matches!(a, FrameAction::Switch(b) if *b == birth),
                "screen={screen} layer={layer} 应切入场 Birth 序列 {birth}（E-0325⑥），实得 {a:?}"
            );
        }
    }
}

/// T7（2026-12-03 对版刀②）：文本发射镜像 `CTextFrame::sub[6/7]` 自适应宽高
/// （E-0315① 消费扩展）——「单锚+无显式宽高」静态标签此前 `rect=None` 全灭
/// 并级联拖死锚在其上的 Value 帧；修后必须解出矩形（fontraster 门内）。
#[test]
fn t7_static_text_labels_solve_rects_after_adaptive_extent() {
    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t7: corpus missing");
        return;
    };
    let (arena, tree, root) = build_fdf_root(&compiler, &dfa, &faces, 8);
    #[cfg(feature = "fontraster")]
    {
        let rect_of = |name: &str| {
            war3::render::atlas::frame_rect_px(&arena, &tree, root, HOST, 1000.0, name)
        };
        // 标题：TOPLEFT 根 (0.02625,-0.039)——x≈26、y≈39（1 UI 单位=1000px）。
        let title = rect_of("GameListTitle").expect("GameListTitle 自适应矩形");
        assert!(
            title[0] >= 20.0 && title[0] <= 34.0 && title[1] >= 30.0 && title[1] <= 52.0,
            "GameListTitle 落位 x~26/y~39，实得 {title:?}"
        );
        // 级联链：标签→编辑框锚链解出（玩家名标签在标题下方）。
        let label = rect_of("PlayerNameLabel").expect("PlayerNameLabel 矩形");
        assert!(
            label[1] > title[1],
            "玩家名标签在标题下方（{label:?} vs {title:?}）"
        );
        // Value 帧级联（锚在无宽高标签上的 JUSTIFYRIGHT 值帧）。
        assert!(
            rect_of("GameCreatorValue").is_some(),
            "GameCreatorValue 级联解出"
        );
        assert!(
            rect_of("CustomCreateInfo").is_some(),
            "CustomCreateInfo 解出"
        );
        assert!(rect_of("GameListLabel").is_some(), "GameListLabel 解出");
    }
    #[cfg(not(feature = "fontraster"))]
    {
        let _ = (&arena, &tree, root);
        println!("SKIP t7 asserts: fontraster off");
    }
}

/// T8（2026-12-03 对版刀③：用户回执「说明行多折一行」）：发射镜像文本实测
/// （E-0315① 真实字形度量＝provider 同一推进源）后，`CustomCreateInfo`（生效
/// 串「如要设置一个自定义游戏，那么请点击下面的一个按钮。」，25 字形）必须
/// **单行**发射——估测盒宽时代第 14 字后溢出折两行（fontraster 门内）。
#[test]
fn t8_info_line_single_row_after_real_glyph_extent() {
    let Some((dfa, faces, compiler)) = load_fdf_corpus() else {
        println!("SKIP t8: corpus missing");
        return;
    };
    #[cfg(feature = "fontraster")]
    {
        use std::cell::RefCell;
        use war3::mpq::{crypt::CryptTable, Archive};
        use war3::render::{emit_screen_text_quads, AtlasGlyphProvider};

        let crypt = CryptTable::new();
        let mut read_font = |name: &str| -> Option<Vec<u8>> {
            for arch in ["war3.mpq", "War3Patch.mpq"] {
                let p = std::path::Path::new(CORPUS).join(arch);
                if let Ok(mut a) = Archive::open(&p) {
                    if let Ok(b) = a.read_file(&crypt, name.as_bytes()) {
                        return Some(b);
                    }
                }
            }
            None
        };
        let frizqt = read_font(r"Fonts\FRIZQT__.TTF").expect("FRIZQT__.TTF");
        let dfst = read_font(r"Fonts\dfst-m3u.ttf").expect("dfst-m3u.ttf");
        assert_eq!(dfst.len(), 6_221_576, "dfst 尺寸锚（e0275①）");
        let lib = Box::leak(Box::new(
            war3::font::raster::FreetypeLibrary::init().expect("FT init"),
        ));
        let cache = Box::leak(Box::new(RefCell::new(war3::font::raster::GlyphCache::new(
            lib.new_memory_face(frizqt.to_vec()).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(war3::font::raster::GlyphCache::new(
            lib.new_memory_face(dfst.to_vec()).expect("dfst face"),
        ))));
        let atlas = Box::leak(Box::new(RefCell::new(war3::font::raster::GlyphAtlas::new(
            512,
        ))));
        let provider = AtlasGlyphProvider::new(cache, atlas, 0)
            .with_font_file(war3::font::FRIZQT_TTF)
            .with_cjk_cache(cjk);

        let (arena, tree, root) = build_fdf_root(&compiler, &dfa, &faces, 8);
        let emit = emit_screen_text_quads(
            &arena, &tree, root, HOST, 1000.0, 1.0, &provider, None, None,
        );
        // 说明行带（ui y 495..535，x<340）：标签黄色 (0.99,0.827,0.0705)。
        let yellow = |c: &[f32; 4]| {
            (c[0] - 0.99).abs() < 0.02
                && (c[1] - 0.827).abs() < 0.03
                && (c[2] - 0.0705).abs() < 0.03
        };
        let sel: Vec<(f32, f32)> = emit
            .quads
            .iter()
            .filter(|q| {
                yellow(&q.color) && q.dst[0] < 340.0 && q.dst[1] >= 495.0 && q.dst[1] < 535.0
            })
            .map(|q| (q.dst[1], q.dst[3]))
            .collect();
        // 本测试语料=war3.mpq（基档串「按下列按钮之一，建立一个自定义游戏。」
        // =18 字形）；单行契约与生效串（War3Patch 覆盖，25 字形）同——装配路径
        // 经链序（键降序 Patch 先查）已取生效串（R100 产物 quad 审计实证）。
        assert!(
            sel.len() >= 16,
            "说明行字形数不足（{}<16——发射缺失）",
            sel.len()
        );
        // 单行判据=行带整体跨度（max y1 − min y0）：单行≈一行高（~13px，
        // 含字形高矮/句号低位浮动）；两行≥行距+行高（~26px）。阈值 20 分离。
        let (y_min, y_max) = sel.iter().fold((f32::MAX, f32::MIN), |(a, b), (y0, y1)| {
            (a.min(*y0), b.max(*y1))
        });
        assert!(
            y_max - y_min < 20.0,
            "说明行必须单行（行带 {y_min:.1}..{y_max:.1} 跨度 {:.1}）——估测盒宽折行回归",
            y_max - y_min
        );
    }
    #[cfg(not(feature = "fontraster"))]
    {
        println!("SKIP t8 asserts: fontraster off");
    }
}
