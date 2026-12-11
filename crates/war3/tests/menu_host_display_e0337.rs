//! E-0337 选项页动态下拉数据源消费刀验收套件（OPTIONS-POPUPS-W，2026-12-09）。
//!
//! 覆盖契约 D1–D5（D6 聊天支持沿留面只断言现形）：
//! - T1：`finalize_mode_table` 门/去重/75Hz 择优/首现序（`FUN_6f026e90` 转录对拍）；
//! - T2：`resolution_menu_item_font_height` 恒覆写映射（`FUN_6f29570` 位型对拍）；
//! - T3：真语料装配端到端——ResolutionMenu 宿主表装填（>0x16 紧凑字号）、
//!   ProviderMenu 固定三项、ChatSupportMenu 键面活读（E6 换接：装配面零静态
//!   项，缺省语料＝空表）、选择 init 四元组（adapter 维）。

use std::path::Path;

use war3::devchain::backend::ModeRecord;
use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::widgets::DisplayModeEntry;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::host_display::finalize_mode_table;
use war3::menuflow::options_widgets::{
    resolution_menu_item_font_height, OptionsWidgetsState, DEFAULT_DISPLAY_MODES,
    PROVIDER_MENU_ITEMS,
};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;

fn mode(w: u32, h: u32, bpp: u32, freq: u32) -> ModeRecord {
    ModeRecord {
        adapter: 0,
        mode_idx: 0,
        w,
        h,
        bpp,
        freq,
    }
}

#[test]
fn t1_finalize_mode_table_gate_dedupe_and_order() {
    // 门（FUN_6f0e7b00）：bpp∉{16,32} 与宽<640 被拒。
    let rows = [
        mode(512, 384, 32, 60), // 宽 <640 → 拒
        mode(800, 600, 8, 60),  // bpp 8 → 拒
        mode(800, 600, 16, 60),
        mode(800, 600, 16, 85),  // 同键撞：|85−75|=10 < |60−75|=15 → 整行替换
        mode(800, 600, 16, 75),  // |75−75|=0 → 再替换
        mode(800, 600, 16, 100), // |100−75|=25 不严格小于 → 保留 75
        mode(1024, 768, 32, 0),  // freq 0：参与去重，|0−75|=75
        mode(1024, 768, 32, 70), // |70−75|=5 < 75 → 替换
        mode(640, 480, 32, 60),  // 宽=640（门边界 ≥0x280）→ 收
    ];
    let table = finalize_mode_table(&rows);
    // 首现序：800x600x16 → 1024x768x32 → 640x480x32；门拒行不占位。
    assert_eq!(table.len(), 3);
    assert_eq!(table[0].width, 800);
    assert_eq!(table[0].bpp, 16);
    assert_eq!(table[0].refresh, 75);
    assert_eq!(table[1].width, 1024);
    assert_eq!(table[1].refresh, 70);
    assert_eq!(table[2].width, 640);
    assert_eq!(table[2].refresh, 60);
    // 项名（FUN_6f28da40 "%dx%dx%d"）。
    assert_eq!(table[0].label(), "800x600x16");
    assert_eq!(table[1].label(), "1024x768x32");
}

#[test]
fn t2_resolution_menu_font_height_mapping() {
    // FUN_6f299570：同组行数 >0x16(22) → 0x3c03126f；否则 0x3c343958（位型直铸）。
    assert_eq!(resolution_menu_item_font_height(0).to_bits(), 0x3c34_3958);
    assert_eq!(resolution_menu_item_font_height(22).to_bits(), 0x3c34_3958);
    assert_eq!(resolution_menu_item_font_height(23).to_bits(), 0x3c03_126f);
    assert_eq!(resolution_menu_item_font_height(100).to_bits(), 0x3c03_126f);
}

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
    // OptionsMenu 模板依赖（E-0315 消费套件同式）：三模板库先于表载入。
    let paths_with_extras = {
        let mut p = paths;
        for extra in [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ] {
            p.push(extra.to_string());
        }
        p
    };
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    let game_dll = war3::pe::PeImage::parse(&game_dll_bytes).expect("parse Game.dll");
    let dfa = Dfa::from_pe(&game_dll).expect("dfa");
    let faces = ValueFaces::from_pe(&game_dll).expect("faces");
    let defs = Definitions::load(paths_with_extras, |p| {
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

/// 23 个 (宽,高,32,refresh) 源行（>0x16 触发紧凑档；含一个门拒行）。
fn synthetic_23_host_modes() -> Vec<DisplayModeEntry> {
    let rows: Vec<ModeRecord> = (0..23)
        .map(|i| mode(640 + 4 * i, 480 + 3 * i, 32, 60))
        .chain(std::iter::once(mode(512, 384, 8, 60)))
        .collect();
    finalize_mode_table(&rows)
}

#[test]
fn t3_assemble_dynamic_popup_sources_and_selection_init() {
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
    // 偏好 id 面（E-0337 事实③）：id0/1/2=宽高深，id3=adapter 组维。
    prefs.write_int(0, 700);
    prefs.write_int(1, 525);
    prefs.write_int(2, 32);
    prefs.write_int(3, 0);
    let host = synthetic_23_host_modes();
    assert_eq!(host.len(), 23); // 门拒行不入表
    let mut ow = OptionsWidgetsState::assemble(
        &mut arena,
        &tree,
        &mut prefs,
        &resolve_str,
        Some(host.clone()),
    );

    // D2：ResolutionMenu=宿主全表项名，行数 >0x16 → 紧凑字号位型。
    assert_eq!(ow.popup_selected("ResolutionMenu"), Some(15)); // (700,525,32)=表序 15
    assert_eq!(
        ow.popup_title("ResolutionMenu").as_deref(),
        Some("700x525x32")
    );
    let (_, _, _, res_st) = ow
        .popups
        .values()
        .find(|(n, _, _, _)| n == "ResolutionMenu")
        .expect("ResolutionMenu state")
        .clone();
    assert_eq!(res_st.items.len(), 23);
    assert_eq!(res_st.item_font_height.to_bits(), 0x3c03_126f);

    // D5：ProviderMenu 固定三项，偏好 0x17 缺省 2 → 选中 EAX2 项。
    assert_eq!(PROVIDER_MENU_ITEMS.len(), 3);
    assert_eq!(PROVIDER_MENU_ITEMS[0], "Dolby Surround");
    assert_eq!(PROVIDER_MENU_ITEMS[1], "Miles Emulated 3D");
    assert_eq!(PROVIDER_MENU_ITEMS[2], "Creative Labs EAX2 (tm)");
    assert_eq!(ow.popup_selected("ProviderMenu"), Some(2));

    // D6→E6（E-0337 增补 R141 §③ 换接）：装配面零静态项（「默认的」存根撤除
    // ——原版缺省静态面=空菜单：计数键 ChatFontCount=5 在档、逐键
    // ChatFontDisplayName<i> 三版本语料全无）；键面活读装填在
    // `refill_chat_support_menu`（装配侧 misc_ui 读数就绪后调用）。缺省空
    // misc_ui → 仍空表、open_menu no-op。
    assert_eq!(ow.popup_selected("ChatSupportMenu"), None);
    assert_eq!(ow.popup_title("ChatSupportMenu").as_deref(), Some(""));
    ow.refill_chat_support_menu(&war3::font::misc_ui::MiscUiConfig::default());
    assert_eq!(ow.popup_selected("ChatSupportMenu"), None);
    assert_eq!(ow.popup_title("ChatSupportMenu").as_deref(), Some(""));

    // D3：adapter≠0 → 零匹配保持选中 0（无近似回退）。
    let mut prefs2 = RuntimePreferences::new();
    prefs2.write_int(0, 700);
    prefs2.write_int(1, 519);
    prefs2.write_int(2, 32);
    prefs2.write_int(3, 1);
    let mut ow2 =
        OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs2, &resolve_str, Some(host));
    assert_eq!(ow2.popup_selected("ResolutionMenu"), Some(0));
    assert_eq!(ow2.committed_mode, 0);
}

#[test]
fn t4_assemble_headless_fallback_default_modes() {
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
    let (_, _, _, res_st) = ow
        .popups
        .values()
        .find(|(n, _, _, _)| n == "ResolutionMenu")
        .expect("ResolutionMenu state")
        .clone();
    assert_eq!(res_st.items.len(), DEFAULT_DISPLAY_MODES.len());
    assert_eq!(res_st.item_font_height.to_bits(), 0x3c34_3958);
}
