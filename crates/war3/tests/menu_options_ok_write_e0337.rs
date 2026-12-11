//! E-0337 增补 R141 契约 E1–E7 消费刀锁套件（MENU-E0337-W，2026-12-09）。
//!
//! 覆盖：
//! - S1（E1＋E2 确认面）：确认 case 0x17 只提交索引——`committed_mode`＝所点
//!   项索引＝表行索引（恒等投影等价 `+0x264` 投影数组），确认后偏好 id0/1/2/4
//!   零写（原版 `FUN_6f2960d0` 只写 `[+0x1ec]`）；
//! - S2（E2 OK 面）：`options_ok` 分辨率投影行五连写 id0=w/id1=h/id2=bpp/
//!   id3=p0(adapter＝GDI 源行恒 0)/id4=refresh（`FUN_6f29b260` 形）＋尾广播
//!   `FUN_6f025550(0x50)`（`PrefSaveBroadcast`→全量落盘）；写集既有面沿守；
//! - S3（E6）：`chat_support_menu_items` 键面活读纯核（计数键＋逐键查无跳过
//!   ＝`FUN_6f299430/FUN_6f2a1f90/FUN_6f2a1fb0` 形）——缺省语料（计数在档、
//!   `ChatFontDisplayName<i>` 全无）＝空表＝原版缺省静态面；空表 `open_menu`
//!   no-op；带键语料装填＋偏好选择重同步（0x4e 装载=列表选择，E-0289⑤）；
//! - S4（E2 值源面）：`resolution_ok_row` 投影行五元组（id3 恒 0）＋空表缺席。

use std::path::Path;

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::font::misc_ui::MiscUiConfig;
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::widgets::ConfirmOutcome;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::options_widgets::{
    chat_support_menu_items, OptionsWidgetsState, DEFAULT_DISPLAY_MODES,
};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;

fn corpus_parts() -> Option<(
    TreeCompiler,
    FrameArena,
    war3::fdf::tree::FrameTree,
    war3::fdf::cframe::FrameId,
)> {
    let root_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = Path::new(opened.root.base());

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

    let toc = String::from_utf8_lossy(&read_mpq(&mut chain, gamedir, "UI\\FrameDef\\FrameDef.toc"))
        .into_owned();
    let paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    let mut paths: Vec<String> = paths;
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

/// S1（E1＋E2 确认面）：恒等投影提交＋确认零偏好写。
#[test]
fn s1_confirm_commits_index_only_zero_pref_write() {
    let Some((compiler, mut arena, tree, _root)) = corpus_parts() else {
        return;
    };
    let resolve_str = |k: &str| -> String {
        compiler
            .strings()
            .ok()
            .and_then(|sd| sd.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let mut prefs = RuntimePreferences::new();
    prefs.write_int(0, 800);
    prefs.write_int(1, 600);
    prefs.write_int(2, 32);
    prefs.write_int(3, 0);
    prefs.write_int(4, 60);
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    assert_eq!(ow.committed_mode, 0);

    // 点选第 3 项（1600x1200）→ 确认弹窗开。
    let res_fid = ow
        .popups
        .iter()
        .find(|(_, (n, _, _, _))| n == "ResolutionMenu")
        .map(|(fid, _)| *fid)
        .expect("ResolutionMenu state");
    let effects = ow.apply_popup_pick(res_fid, 3, 100.0);
    assert!(
        effects.iter().any(|e| matches!(
            e,
            war3::menuflow::options_widgets::OptionsWidgetEffect::ResolutionConfirmOpened {
                previous_mode: 0,
                pending_mode: 3
            }
        )),
        "确认弹窗开（prev=0 pending=3）"
    );
    // E2：确认前偏好保持原值（弹窗期零写）。
    assert_eq!(prefs.read_int(0), 800);
    assert_eq!(prefs.read_int(4), 60);

    // 确认（case 0x17）：只提交索引。
    let out = ow.confirm_resolution_ok().expect("confirm resolves");
    assert_eq!(
        out,
        war3::menuflow::options_widgets::OptionsWidgetEffect::ConfirmResolved(
            ConfirmOutcome::Confirmed { committed_mode: 3 }
        )
    );
    // E1：committed_mode＝所点项索引＝表行索引（恒等投影）。
    assert_eq!(ow.committed_mode, 3);
    // E2：确认后偏好 id0/1/2/4 零写（保持 800/600/32/60——偏好写入=OK 流）。
    assert_eq!(prefs.read_int(0), 800);
    assert_eq!(prefs.read_int(1), 600);
    assert_eq!(prefs.read_int(2), 32);
    assert_eq!(prefs.read_int(4), 60);
}

/// S2（E2 OK 面）：五连写＋尾广播；写集既有面沿守；无行时广播仍发。
#[test]
fn s2_options_ok_resolution_fivewrite_and_broadcast() {
    // 有行：ok_values id0..id4＝投影行镜像 → 五连写 + 广播。
    let mut rt = EventRuntime::new();
    for (id, v) in [(0u32, 1600), (1, 1200), (2, 32), (3, 0), (4, 60)] {
        rt.ok_values.insert(id, v);
    }
    // 既有写集面（E-0121④）：0x1a 在控件态 → OK 写集落盘沿守。
    rt.ok_values.insert(0x1a, 1);
    rt.options_ok();
    let has = |id: u32, v: i32| {
        rt.log.iter().any(
            |e| matches!(e, ActionEvent::PrefWritten { id: i, value } if *i == id && *value == v),
        )
    };
    assert!(has(0, 1600), "id0=w 五连写");
    assert!(has(1, 1200), "id1=h 五连写");
    assert!(has(2, 32), "id2=bpp 五连写");
    assert!(has(3, 0), "id3=p0(adapter) 五连写——GDI 源行恒 0");
    assert!(has(4, 60), "id4=refresh 五连写");
    assert!(has(0x1a, 1), "既有写集 id0x1a 沿守");
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::PrefSaveBroadcast)),
        "尾广播 PrefSaveBroadcast（FUN_6f025550(0x50)）"
    );
    // 广播序＝写站之后、音频/退场之前（R141 §⑤：写站→尾广播→FUN_6f29b6b0(2)）。
    let pos = |pred: &dyn Fn(&ActionEvent) -> bool| rt.log.iter().position(|e| pred(e)).unwrap();
    let last_write = pos(&|e| matches!(e, ActionEvent::PrefWritten { id: 0x1a, .. }));
    let bcast = pos(&|e| matches!(e, ActionEvent::PrefSaveBroadcast));
    let audio = pos(&|e| matches!(e, ActionEvent::AudioCall { .. }));
    assert!(last_write < bcast && bcast < audio, "写站→广播→音频 序");
    // 偏好缓存随写（save 面由 pump 消费 PrefWritten/PrefSaveBroadcast 边沿）。
    assert_eq!(rt.prefs.read_int(0), 1600);
    assert_eq!(rt.prefs.read_int(3), 0);
    assert_eq!(rt.prefs.read_int(4), 60);

    // 无行：ok_values 无 id0..id4 → 零五连写；广播仍无条件发（原版尾站恒调）。
    let mut rt2 = EventRuntime::new();
    rt2.options_ok();
    assert!(
        !rt2.log
            .iter()
            .any(|e| matches!(e, ActionEvent::PrefWritten { id: 0..=4, .. })),
        "无行零五连写（结构化缺席不猜测）"
    );
    assert!(
        rt2.log
            .iter()
            .any(|e| matches!(e, ActionEvent::PrefSaveBroadcast)),
        "广播无条件尾站"
    );
}

/// S3（E6）：键面活读纯核＋装配面空表承载＋带键语料装填与选择重同步。
#[test]
fn s3_chat_support_menu_live_read() {
    // 纯核：缺省语料形（计数 5 在档、逐键全无）→ 空表。
    let mut misc = MiscUiConfig::default();
    misc.chat_font_count = 5;
    assert!(chat_support_menu_items(&misc).is_empty(), "缺省语料=空表");
    // 纯核：带键 {0,2}，1 缺 → 查无跳过（FUN_6f2a1fb0 返 0 全跳形）。
    misc.chat_font_count = 3;
    misc.chat_font_display_names = vec![(0, "甲".to_string()), (2, "丙".to_string())];
    assert_eq!(
        chat_support_menu_items(&misc),
        vec!["甲".to_string(), "丙".to_string()]
    );
    // 纯核：计数 0 → 空。
    misc.chat_font_count = 0;
    assert!(chat_support_menu_items(&misc).is_empty());
    // 纯核：键索引超出计数域不取（逐 i∈0..count 查）。
    misc.chat_font_count = 1;
    misc.chat_font_display_names = vec![(0, "甲".to_string()), (5, "越界".to_string())];
    assert_eq!(chat_support_menu_items(&misc), vec!["甲".to_string()]);

    let Some((compiler, mut arena, tree, _root)) = corpus_parts() else {
        return;
    };
    let resolve_str = |k: &str| -> String {
        compiler
            .strings()
            .ok()
            .and_then(|sd| sd.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    // 装配面：缺省 misc_ui → 空表（存根撤除）；open_menu 空表 no-op＝原版死面。
    let mut prefs = RuntimePreferences::new();
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    ow.refill_chat_support_menu(&MiscUiConfig::default());
    assert_eq!(ow.popup_selected("ChatSupportMenu"), None);
    assert_eq!(ow.popup_title("ChatSupportMenu").as_deref(), Some(""));
    let cs_fid = ow
        .popups
        .iter()
        .find(|(_, (n, _, _, _))| n == "ChatSupportMenu")
        .map(|(fid, _)| *fid)
        .expect("ChatSupportMenu state");
    if let Some((_, _, _, pm)) = ow.popups.get_mut(&cs_fid) {
        pm.open_menu(0.1);
        assert!(!pm.open, "空表 open_menu no-op");
    }

    // 装配面：带键语料 → 装填＋偏好选择重同步（0x4e=1 → 选中第 2 项）。
    let mut prefs2 = RuntimePreferences::new();
    let mut ow2 = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs2, &resolve_str, None);
    let mut misc2 = MiscUiConfig::default();
    misc2.chat_font_count = 3;
    misc2.chat_font_display_names = vec![
        (0, "甲".to_string()),
        (1, "乙".to_string()),
        (2, "丙".to_string()),
    ];
    ow2.refill_chat_support_menu(&misc2);
    prefs2.write_int(0x4e, 1);
    ow2.sync_from_prefs(&mut prefs2);
    assert_eq!(ow2.popup_selected("ChatSupportMenu"), Some(1));
    assert_eq!(ow2.popup_title("ChatSupportMenu").as_deref(), Some("乙"));
}

/// S4（E2 值源面）：`resolution_ok_row` 投影行五元组＋空表缺席。
#[test]
fn s4_resolution_ok_row_projection() {
    let Some((compiler, mut arena, tree, _root)) = corpus_parts() else {
        return;
    };
    let resolve_str = |k: &str| -> String {
        compiler
            .strings()
            .ok()
            .and_then(|sd| sd.resolve(k).ok())
            .unwrap_or(k)
            .to_string()
    };
    let mut prefs = RuntimePreferences::new();
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve_str, None);
    // headless 兜底表 committed_mode=0 → [800,600,32,0,60]。
    assert_eq!(ow.resolution_ok_row(), Some([800, 600, 32, 0, 60]));
    ow.committed_mode = 4;
    assert_eq!(
        ow.resolution_ok_row(),
        Some([
            DEFAULT_DISPLAY_MODES[4].width as i32,
            DEFAULT_DISPLAY_MODES[4].height as i32,
            DEFAULT_DISPLAY_MODES[4].bpp as i32,
            0,
            DEFAULT_DISPLAY_MODES[4].refresh as i32
        ])
    );
    // 空表（宿主枚举空集兜底形）→ None（无行可写）。
    let mut prefs3 = RuntimePreferences::new();
    let ow3 = OptionsWidgetsState::assemble(
        &mut arena,
        &tree,
        &mut prefs3,
        &resolve_str,
        Some(Vec::new()),
    );
    assert_eq!(ow3.committed_mode, 0);
    assert_eq!(ow3.resolution_ok_row(), None);
}
