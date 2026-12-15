//! E-0331 局域网/创建游戏子屏三件实例化＋`CMapInfoPane` 布局验收套件（LAN-SUBSCREEN-W，2026-12-03）。
//!
//! 覆盖 E-0331 契约 C1–C3 与增补节 C2′/C3′/C4（纯消费面；证据＝`docs/evidence/e0331.md` 及其增补节）：
//! - T1：E-0331 探针摘要＋增补摘要 blob sha256 锚＋Game.dll 哈希门；
//! - T2–T7 (C1)：屏 8/9/11 各三件子屏实例化——(FrameDef, 容器, 槽 55 字段) 表、根矩形＝容器矩形、
//!   容器闭式值、帧名不相交、宿主面板隐藏门、绘制平移；
//! - T8–T10 (C3)：屏 9 `AdvancedOptionsPane` 七对序／声明序几何／勾选态与子屏命中域；
//! - T11–T14 (C2)：`CMapInfoPane` ctor／slot55 初始化写／`Layout`／对放置体逐句转录、落码几何闭式值、
//!   门与首对语义、显示快照同步；
//! - T15–T16 (C2′)：`LoadMapInfo` 顶行定位逐句转录与落码几何；
//! - T17–T18 (C3′)：`CAdvancedOptionsDisplay::SetFlags` 10 键表与落码显隐／文本；
//! - T19 (C4)：屏 8 选中房间联动状态机（清空体→速度／地图路径后缀门／防抖装载）。
//!
//! 刷新期运行时接线（子屏合成、屏 9/11/8 同步）的端到端断言在库内
//! `menuflow::lan::subscreen::tests`／`menuflow::lan::lmjoin_summary::tests`。
//!
//! 语料门：testdata 安装根缺席即 skip（带原因行，不静默）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::screenmgr::GlueMgr;
use war3::glue::teamsetup::ADV_OPT_PAIRS;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::subscreen::{
    LanSubScreens, SubScreenInstance, ADV_OPTIONS_DISPLAY, ADV_OPTIONS_PANE, LIST_BOX_WAR3,
    MAP_INFO_PANE, MAP_LIST_BOX, SUBSCREEN_SPECS, TEAM_SETUP,
};
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::render::frameui::{
    backdrop_background, walk_screen_with_widgets, WidgetRenderOverlay, SLOT9_GUARD_VISIBLE_MASK,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// `evidence/summaries/e0331-lan-subscreens.txt`（21/21 PASS）HEAD blob 锚。
const SUMMARY_REL: &str = "evidence/summaries/e0331-lan-subscreens.txt";
const SUMMARY_SHA256: &str = "9e68e1bfea45de3ec74884f1d04aa77189c3a17342a32c9d28533f4c29f21385";
/// 增补摘要 `evidence/summaries/e0331-mapinfo-layout-stmts.txt`（44/44 PASS；Q1–Q11 零桥逐句）HEAD blob 锚。
const SUPPLEMENT_REL: &str = "evidence/summaries/e0331-mapinfo-layout-stmts.txt";
const SUPPLEMENT_SHA256: &str = "99a18a3a75e588af1ce123117d8a7aab4a7a83b1361d9013dcc5b20c2bba1d84";
/// 宿主矩形 E-0005 800×600；`LayoutRect.c = [下, 左, 上, 右]`。
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
/// 菜单 UI 比例（`runtime::UI_SCALE`＝800/0.8；库内常量 crate 私有，此处同值承载）。
const UI_SCALE: f32 = 1000.0;

// ─────────────────────────
// 最小 sha256（套件内自带，不依赖其他窗口在途的 tests/common）
// ─────────────────────────
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(word.try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 共享文档口径＝「从 `git show HEAD:path` 出发」（工作树副本受 autocrlf 影响，哈希随之漂移）。
fn summary_blob(rel: &str) -> Vec<u8> {
    let out = std::process::Command::new("git")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["show", &format!("HEAD:{rel}")])
        .output()
        .expect("git show 摘要 blob");
    assert!(out.status.success(), "git show HEAD:{rel} 失败");
    out.stdout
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

/// 生效 MPQ 链（与产品 `assemble` 同一 `Definitions::load` 路）装载 FrameDef 语料。
fn load_effective_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
    let root_dir = Path::new(CORPUS);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).ok()?;
    assert_eq!(hex(&sha256(&game_dll_bytes)), GAME_DLL_SHA256);
    let pe = war3::pe::PeImage::parse(&game_dll_bytes).ok()?;
    let dfa = Dfa::from_pe(&pe).ok()?;
    let faces = ValueFaces::from_pe(&pe).ok()?;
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
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
    })
    .ok()?;
    let compiler = defs.compiler().ok()?;
    Some((dfa, faces, compiler))
}

/// 宿主屏树＋帧池（屏号→FDF 名走 `builders::builder`，与产品 15 屏构建同路）。
fn build_host_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen: u8,
) -> Option<(FrameArena, FrameTree, FrameId)> {
    let name = builder(screen as usize)?.frame_def;
    let tree = compiler.build(name, dfa, faces).ok()?;
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(screen, Some(&node)).ok()?;
    mgr.set_screen(screen, 0).ok()?;
    Some((mgr.arena, tree, FrameId(root)))
}

fn adaptive_overlay() -> WidgetRenderOverlay<'static> {
    WidgetRenderOverlay {
        enable_adaptive_text: true,
        ..Default::default()
    }
}

fn tree_names(tree: &FrameTree) -> Vec<&str> {
    tree.nodes()
        .iter()
        .filter_map(|n| n.name.as_deref())
        .collect()
}

/// 三屏三件 (FrameDef, 容器, 槽 55 字段)——E-0331 事实①②＋E-0243 字段表。
const EXPECTED: [(u8, [(&str, &str, u32); 3]); 3] = [
    (
        8,
        [
            (LIST_BOX_WAR3, "GameListContainer", 0x1c8),
            (MAP_INFO_PANE, "MapInfoPaneContainer", 0x1d0),
            (ADV_OPTIONS_DISPLAY, "AdvancedOptionsContainer", 0x1e0),
        ],
    ),
    (
        9,
        [
            (MAP_LIST_BOX, "MapListContainer", 0x1e0),
            (MAP_INFO_PANE, "MapInfoPaneContainer", 0x1ec),
            (ADV_OPTIONS_PANE, "AdvancedOptionsPaneContainer", 0x1f8),
        ],
    ),
    (
        11,
        [
            (TEAM_SETUP, "TeamSetupContainer", 0x1f8),
            (MAP_INFO_PANE, "MapInfoPaneContainer", 0x20c),
            (ADV_OPTIONS_DISPLAY, "AdvancedOptionsContainer", 0x21c),
        ],
    ),
];

#[test]
fn t1_summary_sha256_anchor_and_game_dll_gate() {
    let blob = summary_blob(SUMMARY_REL);
    assert_eq!(hex(&sha256(&blob)), SUMMARY_SHA256);
    let text = String::from_utf8_lossy(&blob).into_owned();
    for token in ["21/21", "PASS"] {
        assert!(text.contains(token), "摘要缺 {token}");
    }
    // 增补摘要（C2′/C3′/C4 消费的证据源）：HEAD blob sha256 锚。
    let blob = summary_blob(SUPPLEMENT_REL);
    assert_eq!(hex(&sha256(&blob)), SUPPLEMENT_SHA256);
    let text = String::from_utf8_lossy(&blob).into_owned();
    for token in ["44/44", "Q11 FUN_6f2a2540", "statString", "shift_x"] {
        assert!(text.contains(token), "增补摘要缺 {token}");
    }
    let dll = std::fs::read(Path::new(CORPUS).join("Game.dll")).expect("Game.dll");
    assert_eq!(hex(&sha256(&dll)), GAME_DLL_SHA256);
}

#[test]
fn t2_c1_three_screens_three_subscreens_instantiated() {
    // 规格表＝九行（屏 8/9/11 三屏三件，E-0331 事实①②＋E-0243 字段表）＋R394
    // 五屏单件扩展（屏 5/6/10/13/14 各一件 MAP_LIST_BOX）＝14 行。
    assert_eq!(SUBSCREEN_SPECS.len(), 14);
    for (screen, rows) in EXPECTED {
        let specs = LanSubScreens::specs(screen);
        assert_eq!(specs.len(), 3, "屏 {screen} 应有三件规格");
        for (spec, (fd, c, off)) in specs.iter().zip(rows) {
            assert_eq!(spec.screen, screen);
            assert_eq!(spec.frame_def, fd);
            assert_eq!(spec.container, c);
            assert_eq!(spec.host_field, off);
        }
    }

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t2: install root corpus missing ({CORPUS})");
        return;
    };
    for (screen, rows) in EXPECTED {
        let subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        assert!(
            subs.missing.is_empty(),
            "屏 {screen} 子屏 FrameDef 编译失败：{:?}",
            subs.missing
        );
        assert_eq!(subs.screen, screen);
        assert_eq!(subs.items.len(), 3, "屏 {screen} 应实例化三件子屏");
        for (inst, (fd, c, off)) in subs.items.iter().zip(rows) {
            assert_eq!(inst.frame_def(), fd);
            assert_eq!(inst.container(), c);
            assert_eq!(inst.host_field(), off);
            // 根帧＝FrameDef 根名（FUN_6f0909c0(name) 工厂产物的根）。
            assert_eq!(inst.arena.body(inst.root).fdf_name.as_deref(), Some(fd));
            assert_eq!(
                inst.tree
                    .node(inst.tree.root())
                    .and_then(|n| n.name.as_deref()),
                Some(fd)
            );
            assert!(subs.get(fd).is_some(), "按 FrameDef 名应能取回实例 {fd}");
        }
    }
}

#[test]
fn t3_c1_subscreen_root_rect_equals_host_container_rect() {
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t3: install root corpus missing ({CORPUS})");
        return;
    };
    for (screen, rows) in EXPECTED {
        let Some((arena, tree, root)) = build_host_screen(&compiler, &dfa, &faces, screen) else {
            panic!("屏 {screen} 宿主树构建失败");
        };
        let subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        assert_eq!(subs.items.len(), 3);
        for (inst, (_, container, _)) in subs.items.iter().zip(rows) {
            assert_eq!(inst.container(), container);
            let c = inst
                .container_px(&arena, &tree, root, HOST, UI_SCALE)
                .unwrap_or_else(|| panic!("屏 {screen} 容器 {container} 未解"));
            // 与宿主树独立求值对拍：容器帧像素矩形逐分量相等。
            let expect = SkirmishMapListState::find_container_rect(
                &arena, &tree, root, HOST, UI_SCALE, container,
            )
            .unwrap();
            assert_eq!(c, expect, "屏 {screen} {container}");
            // 根矩形＝容器矩形（E-0140：以容器帧矩形为相对源），往返无损。
            let rr = SubScreenInstance::root_rect(c, HOST);
            assert_eq!(
                [rr.c[1], HOST.c[2] - rr.c[2], rr.c[3], HOST.c[2] - rr.c[0]],
                c,
                "屏 {screen} {container} 根矩形↔像素矩形往返"
            );
        }
    }
}

#[test]
fn t4_c1_container_closed_form_rects() {
    // UI×1000、800×600；仅依赖根矩形锚的容器有闭式值（FDF 手算＋数值脚本对拍）。
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t4: install root corpus missing ({CORPUS})");
        return;
    };
    let cases: [(u8, &str, &str, [f32; 4]); 6] = [
        (
            8,
            MAP_INFO_PANE,
            "MapInfoPaneContainer",
            [483.4375, 37.5, 755.3125, 260.625],
        ),
        (
            9,
            MAP_INFO_PANE,
            "MapInfoPaneContainer",
            [483.4375, 37.5, 755.3125, 360.625],
        ),
        (
            9,
            ADV_OPTIONS_PANE,
            "AdvancedOptionsPaneContainer",
            [483.4375, 37.5, 755.3125, 360.625],
        ),
        (
            11,
            TEAM_SETUP,
            "TeamSetupContainer",
            [15.0, 31.875, 478.75, 421.875],
        ),
        (
            11,
            MAP_INFO_PANE,
            "MapInfoPaneContainer",
            [540.0, 56.25, 774.375, 281.25],
        ),
        (
            11,
            ADV_OPTIONS_DISPLAY,
            "AdvancedOptionsContainer",
            [540.0, 289.25, 774.375, 414.25],
        ),
    ];
    for (screen, fd, container, expect) in cases {
        let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, screen)
            .unwrap_or_else(|| panic!("屏 {screen} 宿主树构建失败"));
        let subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        let inst = subs.get(fd).unwrap();
        let c = inst
            .container_px(&arena, &tree, root, HOST, UI_SCALE)
            .unwrap_or_else(|| panic!("屏 {screen} {container} 未解"));
        for k in 0..4 {
            assert!(
                (c[k] - expect[k]).abs() < 0.01,
                "屏 {screen} {container}[{k}] 得 {:.4} 期望 {:.4}",
                c[k],
                expect[k]
            );
        }
    }
}

#[test]
fn t5_c1_subscreen_frame_names_disjoint_with_host_tree() {
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t5: install root corpus missing ({CORPUS})");
        return;
    };
    for (screen, _) in EXPECTED {
        let Some((_, tree, _)) = build_host_screen(&compiler, &dfa, &faces, screen) else {
            panic!("屏 {screen} 宿主树构建失败");
        };
        let host = tree_names(&tree);
        let subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        for name in subs.frame_names() {
            assert!(
                !host.contains(&name),
                "屏 {screen} 子屏帧名 {name} 与宿主屏树同名（会重复发射/串线）"
            );
        }
    }
}

#[test]
fn t6_c1_hidden_host_panel_gates_subscreen() {
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t6: install root corpus missing ({CORPUS})");
        return;
    };
    let (mut arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, 9)
        .unwrap_or_else(|| panic!("屏 9 宿主树构建失败"));
    let subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let info = subs.get(MAP_INFO_PANE).unwrap();
    let adv = subs.get(ADV_OPTIONS_PANE).unwrap();
    assert!(info
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .is_some());
    assert!(adv
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .is_some());

    // E-0321 C1：屏 9 初始隐藏 AdvancedOptionsPanel（MapInfoPanel 保持可见）。
    let adv_panel =
        SkirmishMapListState::find_descendant_by_name(&arena, root, "AdvancedOptionsPanel")
            .unwrap();
    arena.body_mut(adv_panel).flags_c |= SLOT9_GUARD_VISIBLE_MASK;
    assert!(adv
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .is_none());
    assert!(info
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .is_some());

    arena.body_mut(adv_panel).flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
    assert!(adv
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .is_some());
}

#[test]
fn t7_c1_draw_subscreen_shifts_quads_to_screen_space() {
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t7: install root corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, 9)
        .unwrap_or_else(|| panic!("屏 9 宿主树构建失败"));
    let subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let adv = subs.get(ADV_OPTIONS_PANE).unwrap();
    let c = adv
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .unwrap();
    let rr = SubScreenInstance::root_rect(c, HOST);
    let widgets = adaptive_overlay();
    let list = war3::menuflow::lan::subscreen::draw_subscreen(
        adv,
        rr,
        [c[0], c[1]],
        UI_SCALE,
        &widgets,
        None,
    );
    assert!(
        !list.quads.is_empty(),
        "AdvancedOptionsPane 子屏应发射背板 quad"
    );
    // 与容器相对系发射对拍：平移后每个 quad 恰偏移容器原点。
    let rel = walk_screen_with_widgets(
        &adv.arena,
        &adv.tree,
        adv.root,
        rr,
        UI_SCALE,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        None,
        Some(&widgets),
    );
    assert_eq!(list.quads.len(), rel.quads.len());
    assert_eq!(list.textures, rel.textures);
    for (s, r) in list.quads.iter().zip(rel.quads.iter()) {
        assert_eq!(s.texture, r.texture);
        for k in 0..4 {
            let want = r.dst[k] + if k % 2 == 0 { c[0] } else { c[1] };
            assert!((s.dst[k] - want).abs() < 1e-3);
        }
    }
    // 容器内（屏像素系）至少有一个 quad 落在容器矩形之内。
    assert!(list
        .quads
        .iter()
        .any(|q| q.dst[0] >= c[0] - 0.01 && q.dst[1] >= c[1] - 0.01 && q.dst[2] <= c[2] + 0.01));
}

// ─────────────────────────
// C3 高级选项七对布局
// ─────────────────────────

/// 编译树前序帧名序（声明序）。
fn preorder_names(tree: &FrameTree) -> Vec<&str> {
    fn go<'a>(tree: &'a FrameTree, id: war3::fdf::tree::NodeId, out: &mut Vec<&'a str>) {
        let Some(n) = tree.node(id) else { return };
        if let Some(name) = n.name.as_deref() {
            out.push(name);
        }
        for &c in &n.children {
            go(tree, c, out);
        }
    }
    let mut out = Vec::new();
    go(tree, tree.root(), &mut out);
    out
}

/// 从声明序里滤出 `names` 的相对序（模板继承可能插入额外帧，只看相对序）。
fn relative_order<'a>(declared: &[&str], names: &[&'a str]) -> Vec<&'a str> {
    let mut want: Vec<&str> = names.to_vec();
    want.retain(|n| declared.contains(n));
    want
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn t8_c3_seven_pair_order_matches_adv_opt_pairs() {
    // E-0331 事实⑥：七对 (标签, 值/控件) 序＝`FUN_6f2b4730` 跳表 0..6＝`ADV_OPT_PAIRS`。
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t8: install root corpus missing ({CORPUS})");
        return;
    };
    let labels: Vec<&str> = ADV_OPT_PAIRS.iter().map(|p| p.0).collect();
    let controls: Vec<&str> = ADV_OPT_PAIRS.iter().map(|p| p.1).collect();
    let values: [&str; 7] = [
        "LockTeamsValue",
        "TeamsTogetherValue",
        "AdvSharedControlValue",
        "RandomRacesValue",
        "RandomHeroValue",
        "ObserversValue",
        "MapVisibilityValue",
    ];
    for screen in [8u8, 11] {
        let subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        let inst = subs.get(ADV_OPTIONS_DISPLAY).unwrap();
        let declared = preorder_names(&inst.tree);
        assert_eq!(
            relative_order(&declared, &labels),
            labels,
            "屏 {screen} AdvancedOptionsDisplay 标签声明序"
        );
        assert_eq!(
            relative_order(&declared, &values),
            values,
            "屏 {screen} AdvancedOptionsDisplay 值声明序"
        );
    }
    let subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let inst = subs.get(ADV_OPTIONS_PANE).unwrap();
    let declared = preorder_names(&inst.tree);
    assert_eq!(
        relative_order(&declared, &labels),
        labels,
        "屏 9 标签声明序"
    );
    assert_eq!(
        relative_order(&declared, &controls),
        controls,
        "屏 9 控件声明序"
    );
}

#[test]
fn t9_c3_advanced_options_display_chain_geometry() {
    // FDF：标题 TOPLEFT/TOPRIGHT←根 (0,0)；第 k 对标签 TOPLEFT/TOPRIGHT←第 k−1 标签 BOTTOM
    // (0,−0.002)；值 SetAllPoints＝标签矩形。
    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t9: install root corpus missing ({CORPUS})");
        return;
    };
    for screen in [8u8, 11] {
        let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, screen)
            .unwrap_or_else(|| panic!("屏 {screen} 宿主树构建失败"));
        let subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        let inst = subs.get(ADV_OPTIONS_DISPLAY).unwrap();
        let c = inst
            .container_px(&arena, &tree, root, HOST, UI_SCALE)
            .unwrap_or_else(|| panic!("屏 {screen} AdvancedOptionsContainer 未解"));
        let rr = SubScreenInstance::root_rect(c, HOST);
        let rects = inst.rects(rr, UI_SCALE, &adaptive_overlay());
        let title = inst.rect_of(&rects, "AdvancedOptionsTitleLabel").unwrap();
        assert!(
            close(title[0], 0.0) && close(title[1], 0.0),
            "标题贴子屏根左上"
        );
        assert!(close(title[2], c[2] - c[0]), "标题横贯子屏根宽");
        let mut prev_bottom = title[3];
        for (label, _) in ADV_OPT_PAIRS {
            let l = inst
                .rect_of(&rects, label)
                .unwrap_or_else(|| panic!("{label} 未解"));
            assert!(
                close(l[1] - prev_bottom, 2.0),
                "屏 {screen} {label} top 应=上一行 bottom+2px（0.002）：得 {:.3}",
                l[1] - prev_bottom
            );
            assert!(close(l[0], 0.0) && close(l[2], c[2] - c[0]));
            prev_bottom = l[3];
        }
        // 值帧 SetAllPoints＝标签矩形。
        for (label, _) in ADV_OPT_PAIRS {
            let value = format!("{}Value", label.trim_end_matches("Label"));
            let l = inst.rect_of(&rects, label).unwrap();
            if let Some(v) = inst.rect_of(&rects, &value) {
                assert_eq!(l, v, "屏 {screen} {value} 应与 {label} 同矩形");
            }
        }
    }
}

#[test]
fn t10_c3_lmcreate_pane_checked_state_and_hit_testing() {
    use war3::glue::teamsetup::AdvancedOptionsState;
    use war3::menuflow::lan::subscreen::draw_subscreen;
    use war3::menuflow::lan::LanCreateExtras;

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t10: install root corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, 9)
        .unwrap_or_else(|| panic!("屏 9 宿主树构建失败"));
    let mut ex = LanCreateExtras::default();
    ex.subscreens = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let inst = ex.subscreens.get(ADV_OPTIONS_PANE).unwrap();
    let c = inst
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .unwrap();
    let rr = SubScreenInstance::root_rect(c, HOST);

    // 声明序几何：标签 0 top=根 top+30px(0.03)、逐行 −0.008；控件右沿=根右沿−4px(0.004)。
    let widgets = adaptive_overlay();
    let rects = inst.rects(rr, UI_SCALE, &widgets);
    let first = inst.rect_of(&rects, ADV_OPT_PAIRS[0].0).unwrap();
    assert!(
        close(first[1], 30.0),
        "LockTeamsLabel top 应=30px：得 {:.3}",
        first[1]
    );
    let mut prev = first;
    for (label, _) in ADV_OPT_PAIRS.iter().skip(1) {
        let l = inst.rect_of(&rects, label).unwrap();
        assert!(
            close(l[1] - prev[3], 8.0),
            "{label} top 应=上一标签 bottom+8px：得 {:.3}",
            l[1] - prev[3]
        );
        prev = l;
    }
    let mut prev_opt: Option<[f32; 4]> = None;
    for (_, ctrl) in ADV_OPT_PAIRS.iter() {
        let r = inst
            .rect_of(&rects, ctrl)
            .unwrap_or_else(|| panic!("{ctrl} 未解"));
        assert!(
            close(r[2], c[2] - c[0] - 4.0),
            "{ctrl} 右沿应=根右沿−4px：得 {:.3} 期望 {:.3}",
            r[2],
            c[2] - c[0] - 4.0
        );
        if let Some(p) = prev_opt {
            assert!(
                close(r[1] - p[3], 8.0),
                "{ctrl} top 应=上一控件 bottom+8px：得 {:.3}",
                r[1] - p[3]
            );
        }
        prev_opt = Some(r);
    }

    // 勾选态帧集：缺省 0x648 ⇒ LockTeams/TeamsTogether 两帧，句柄在子屏池内。
    let adv = AdvancedOptionsState::for_lm_create();
    let checked = ex.adv_checked_frames(&adv);
    let mut checked_names: Vec<&str> = checked
        .iter()
        .filter_map(|fid| inst.arena.body(*fid).fdf_name.as_deref())
        .collect();
    checked_names.sort();
    assert_eq!(
        checked_names,
        ["LockTeamsCheckBox", "TeamsTogetherCheckBox"]
    );
    let none = ex.adv_checked_frames(&AdvancedOptionsState::from_flags(0));
    assert!(none.is_empty());
    let draw = |checked: &std::collections::HashSet<FrameId>| {
        let ov = WidgetRenderOverlay {
            enable_adaptive_text: true,
            checked_frames: checked.clone(),
            ..Default::default()
        };
        draw_subscreen(inst, rr, [c[0], c[1]], UI_SCALE, &ov, None)
            .quads
            .len()
    };
    assert!(
        draw(&checked) > draw(&none),
        "已勾选复选框应叠加勾选高亮 quad"
    );

    // 命中：控件矩形中心点击翻转对应位；面板隐藏（adv_visible=false）或点在容器外不命中。
    // （命中域数据先取成拥有值，再对 `ex` 取可变借用。）
    let centers: Vec<(&'static str, f32, f32)> = {
        let screen_rects = inst.screen_rects(&arena, &tree, root, HOST, UI_SCALE, &widgets);
        ADV_OPT_PAIRS
            .iter()
            .map(|(_, ctrl)| {
                let r = inst.rect_of(&screen_rects, ctrl).unwrap();
                (*ctrl, (r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5)
            })
            .collect()
    };
    let mut adv = AdvancedOptionsState::for_lm_create();
    for (ctrl, x, y) in &centers {
        let before = adv.pack_flags();
        assert!(
            ex.handle_mouse_press(&arena, &tree, root, HOST, UI_SCALE, *x, *y, true, &mut adv),
            "{ctrl} 中心点击应命中"
        );
        assert_ne!(adv.pack_flags(), before, "{ctrl} 点击后旗标应变化");
    }
    let (_, x, y) = centers[0];
    let flags = adv.pack_flags();
    assert!(!ex.handle_mouse_press(&arena, &tree, root, HOST, UI_SCALE, x, y, false, &mut adv));
    assert_eq!(adv.pack_flags(), flags, "面板隐藏时不得命中");
    assert!(
        !ex.handle_mouse_press(&arena, &tree, root, HOST, UI_SCALE, 400.0, 300.0, true, &mut adv)
    );
    assert_eq!(adv.pack_flags(), flags, "容器外点击不得改旗标");
}

// ─────────────────────────
// C2 CMapInfoPane 布局（Layout 0x6f2b3f50／对放置体 0x6f2de920／ctor／slot55 初始化写）
// ─────────────────────────

use pane::{PaneAnchor, PaneFrame, PaneWrite};
use war3::glue::mapinfo::layout_e0331 as pane;

/// 屏 8/9/11 的 `CMapInfoPane` 对象字段（ctor＋slot55 初始化写）。
fn pane_state(screen: u8) -> pane::MapInfoPaneLayout {
    let mut st = pane::MapInfoPaneLayout::CTOR;
    assert!(
        st.apply_slot55_init(screen),
        "屏 {screen} 应有 slot55 初始化写"
    );
    st
}

fn sp(frame: PaneFrame, slot: usize, id: usize, relative: PaneAnchor, x: f32, y: f32) -> PaneWrite {
    PaneWrite::SetPoint {
        frame,
        slot,
        id,
        relative,
        x,
        y,
    }
}

fn sw(frame: PaneFrame, width: f32) -> PaneWrite {
    PaneWrite::SetWidth { frame, width }
}

#[test]
fn t11_c2_pane_state_and_layout_writes_transcription() {
    // ctor 0x6f2a8090：+0x3a0=0。
    let st = pane::MapInfoPaneLayout::CTOR;
    assert!(st.vertical, "[+0x184]=1 纵排门");
    assert_eq!(st.offset_180, 0.0);
    assert_eq!(st.show_bits, 0xffff);
    assert!(!st.dirty);
    assert!((st.row_gap - 0.002).abs() < 1e-7);
    assert_eq!(PaneFrame::MinimapImage.field(), 0x3cc);
    assert_eq!(PaneFrame::MapDescValue.field(), 0x3f0);
    assert_eq!(PaneFrame::AuthIcon.name(), "AuthIcon");
    assert_eq!(pane::MapInfoPaneLayout::default(), st);

    // CMapInfoPane::slot55（0x6f2be7a0，@0x6f2be943）四屏均置脏（屏级尾写之前的公共步）。
    let mut pane55 = pane::MapInfoPaneLayout::CTOR;
    pane55.apply_pane_slot55_init();
    assert!(pane55.dirty, "CMapInfoPane::slot55 置 [+0x3a0]=1");
    assert!(pane55.tick_wants_layout());
    assert_eq!(pane55.show_bits, 0xffff, "公共步不碰 +0x194");

    // 屏级 slot55 尾写：屏 8/11 清位 7＋重复置脏；屏 5/9 只写 +0x180（脏态留自公共步）。
    let s8 = pane_state(8);
    assert_eq!(s8.show_bits, 0xff7f);
    assert!(s8.dirty);
    assert_eq!(pane::MapInfoPaneLayout::for_screen(8), s8);
    assert_eq!(pane::MapInfoPaneLayout::for_screen(11), s8);
    let s9 = pane_state(9);
    assert_eq!(s9.show_bits, 0xffff);
    assert!(
        (s9.offset_180 - 0.10625).abs() < 1e-7,
        "屏 9 [+0x180]=0.10625f（MapDescValue 多行截断最大高）"
    );
    let s9 = pane::MapInfoPaneLayout::for_screen(9);
    assert!(
        s9.dirty,
        "屏 9 构造尾同为脏态（CMapInfoPane::slot55 公共步）"
    );
    let mut s5 = pane::MapInfoPaneLayout::CTOR;
    assert!(s5.apply_slot55_init(5));
    assert!((s5.offset_180 - 0.0625).abs() < 1e-7);
    let mut other = pane::MapInfoPaneLayout::CTOR;
    assert!(!other.apply_slot55_init(3));
    assert!(
        !pane::MapInfoPaneLayout::for_screen(3).dirty,
        "非实例化屏＝ctor 态"
    );

    // Layout 逐句：屏 8（纵排、描述对隐藏）。根矩形宽 0.271875（UI 域）。
    let w = 0.271875f32;
    let expect8 = vec![
        PaneWrite::Show(PaneFrame::MapNameValue),
        PaneWrite::Show(PaneFrame::AuthIcon),
        PaneWrite::Show(PaneFrame::MaxPlayersIcon),
        PaneWrite::ClearPoints(PaneFrame::MinimapImage),
        sp(
            PaneFrame::MinimapImage,
            1,
            1,
            PaneAnchor::Pane,
            0.0,
            -0.0325,
        ),
        PaneWrite::ClearPoints(PaneFrame::SuggestedPlayersLabel),
        PaneWrite::Show(PaneFrame::SuggestedPlayersLabel),
        PaneWrite::Show(PaneFrame::SuggestedPlayersValue),
        sw(PaneFrame::SuggestedPlayersLabel, w),
        sw(PaneFrame::SuggestedPlayersValue, w),
        sp(
            PaneFrame::SuggestedPlayersLabel,
            1,
            7,
            PaneAnchor::Frame(PaneFrame::MinimapImageBackdrop),
            0.0,
            0.0115,
        ),
        PaneWrite::ClearPoints(PaneFrame::MapSizeLabel),
        PaneWrite::Show(PaneFrame::MapSizeLabel),
        PaneWrite::Show(PaneFrame::MapSizeValue),
        sw(PaneFrame::MapSizeLabel, w),
        sw(PaneFrame::MapSizeValue, w),
        sp(
            PaneFrame::MapSizeLabel,
            1,
            7,
            PaneAnchor::Frame(PaneFrame::SuggestedPlayersLabel),
            0.0,
            -0.002,
        ),
        PaneWrite::ClearPoints(PaneFrame::MapTilesetLabel),
        PaneWrite::Show(PaneFrame::MapTilesetLabel),
        PaneWrite::Show(PaneFrame::MapTilesetValue),
        sw(PaneFrame::MapTilesetLabel, w),
        sw(PaneFrame::MapTilesetValue, w),
        sp(
            PaneFrame::MapTilesetLabel,
            1,
            7,
            PaneAnchor::Frame(PaneFrame::MapSizeLabel),
            0.0,
            -0.002,
        ),
        PaneWrite::ClearPoints(PaneFrame::MapDescLabel),
        PaneWrite::Hide(PaneFrame::MapDescLabel),
        PaneWrite::Hide(PaneFrame::MapDescValue),
    ];
    assert_eq!(pane::layout_writes(&s8, true, w, 0.13125), expect8);
    // 根矩形取不到＝空序列。
    assert!(pane::layout_writes(&s8, false, w, 0.13125).is_empty());

    // 屏 9（四对全显）：描述对＝值先显，行距 ×4.0，锚链挂在 MapTilesetLabel。
    let w9 = pane::layout_writes(&s9, true, w, 0.13125);
    let tail: Vec<PaneWrite> = w9[expect8.len() - 3..].to_vec();
    assert_eq!(
        tail,
        vec![
            PaneWrite::ClearPoints(PaneFrame::MapDescLabel),
            PaneWrite::Show(PaneFrame::MapDescValue),
            PaneWrite::Show(PaneFrame::MapDescLabel),
            sw(PaneFrame::MapDescLabel, w),
            sw(PaneFrame::MapDescValue, w),
            sp(
                PaneFrame::MapDescLabel,
                1,
                7,
                PaneAnchor::Frame(PaneFrame::MapTilesetLabel),
                0.0,
                -0.008,
            ),
        ]
    );

    // 横排支（+0x184==0，仅 BattleNet 面板）：小地图靠左、首行在小地图右侧、宽 = 宽−外廓−0.0375。
    let mut h = pane::MapInfoPaneLayout::CTOR;
    h.vertical = false;
    let wh = pane::layout_writes(&h, true, w, 0.13125);
    let wl = w - 0.13125 - 0.0375;
    assert_eq!(wh[3], PaneWrite::ClearPoints(PaneFrame::MinimapImage));
    assert_eq!(
        wh[4],
        sp(
            PaneFrame::MinimapImage,
            0,
            0,
            PaneAnchor::Pane,
            0.025,
            -0.0325
        )
    );
    assert_eq!(wh[8], sw(PaneFrame::SuggestedPlayersLabel, wl));
    assert_eq!(
        wh[10],
        sp(
            PaneFrame::SuggestedPlayersLabel,
            0,
            2,
            PaneAnchor::Frame(PaneFrame::MinimapImage),
            0.0125,
            0.0
        )
    );
    assert_eq!(
        wh[16],
        sp(
            PaneFrame::MapSizeLabel,
            1,
            7,
            PaneAnchor::Frame(PaneFrame::SuggestedPlayersLabel),
            0.0,
            -0.002
        )
    );
}

#[test]
fn t12_c2_pane_applied_geometry() {
    use war3::menuflow::lan::mapinfo_pane::apply_pane_writes;

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t12: install root corpus missing ({CORPUS})");
        return;
    };
    // 闭式值（FDF 手算＋数值脚本对拍；屏像素系）。
    let cases: [(u8, [f32; 4], [f32; 4], [f32; 2], [f32; 2]); 3] = [
        // (屏, MinimapImage, MinimapImageBackdrop, (首行 left, top), (首行 right, 宽))
        (
            8,
            [553.75, 70.0, 685.0, 201.25],
            [527.8125, 41.7875, 710.9375, 224.9125],
            [483.4375, 213.4125],
            [755.3125, 271.875],
        ),
        (
            9,
            [553.75, 70.0, 685.0, 201.25],
            [527.8125, 41.7875, 710.9375, 224.9125],
            [483.4375, 213.4125],
            [755.3125, 271.875],
        ),
        (
            11,
            [591.5625, 88.75, 722.8125, 220.0],
            [565.625, 60.5375, 748.75, 243.6625],
            [540.0, 232.1625],
            [774.375, 234.375],
        ),
    ];
    for (screen, minimap, backdrop, first_lt, first_rw) in cases {
        let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, screen)
            .unwrap_or_else(|| panic!("屏 {screen} 宿主树构建失败"));
        let mut subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        let c = inst
            .container_px(&arena, &tree, root, HOST, UI_SCALE)
            .unwrap_or_else(|| panic!("屏 {screen} MapInfoPaneContainer 未解"));
        let st = pane_state(screen);
        let width_ui = (c[2] - c[0]) / UI_SCALE;
        apply_pane_writes(inst, &pane::layout_writes(&st, true, width_ui, 0.13125));
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        let rects = inst.screen_rects(&arena, &tree, root, HOST, UI_SCALE, &adaptive_overlay());
        let get = |name: &str| {
            inst.rect_of(&rects, name)
                .unwrap_or_else(|| panic!("屏 {screen} {name} 未解"))
        };
        let close4 = |name: &str, want: [f32; 4]| {
            let got = get(name);
            for k in 0..4 {
                assert!(
                    close(got[k], want[k]),
                    "屏 {screen} {name}[{k}] 得 {:.4} 期望 {:.4}",
                    got[k],
                    want[k]
                );
            }
        };
        close4("MinimapImage", minimap);
        close4("MinimapImageBackdrop", backdrop);
        let l1 = get("SuggestedPlayersLabel");
        assert!(
            close(l1[0], first_lt[0]) && close(l1[1], first_lt[1]),
            "屏 {screen} 首行 left/top 得 {:.4}/{:.4} 期望 {:.4}/{:.4}",
            l1[0],
            l1[1],
            first_lt[0],
            first_lt[1]
        );
        assert!(
            close(l1[2], first_rw[0]) && close(l1[2] - l1[0], first_rw[1]),
            "屏 {screen} 首行 right/宽 得 {:.4}/{:.4}",
            l1[2],
            l1[2] - l1[0]
        );
        let l2 = get("MapSizeLabel");
        let l3 = get("MapTilesetLabel");
        assert!(
            close(l2[1] - l1[3], 2.0) && close(l3[1] - l2[3], 2.0),
            "屏 {screen} 行链：top=上一行 bottom+2px（0.002），得 {:.3}/{:.3}",
            l2[1] - l1[3],
            l3[1] - l2[3]
        );
        // 值帧：FDF TOPLEFT←标签 TOPLEFT (0,0)，宽同标签（Layout 写 w1）。
        for label in ["SuggestedPlayersLabel", "MapSizeLabel", "MapTilesetLabel"] {
            let l = get(label);
            let vname = format!("{}Value", label.trim_end_matches("Label"));
            let v = get(&vname);
            for k in 0..3 {
                assert!(
                    close(v[k], l[k]),
                    "屏 {screen} {vname}[{k}] 应与标签同位同宽"
                );
            }
        }
        if screen == 9 {
            let d = get("MapDescLabel");
            let dv = get("MapDescValue");
            assert!(
                close(d[1] - l3[3], 8.0),
                "屏 9 MapDescLabel top 应=MapTilesetLabel bottom+8px：得 {:.3}",
                d[1] - l3[3]
            );
            assert!(
                close(dv[1] - d[3], 2.0),
                "屏 9 MapDescValue top 应=MapDescLabel bottom+2px：得 {:.3}",
                dv[1] - d[3]
            );
        } else {
            assert!(
                inst.rect_of(&rects, "MapDescLabel").is_none(),
                "屏 {screen} 描述对应隐藏"
            );
            assert!(
                inst.rect_of(&rects, "MapDescValue").is_none(),
                "屏 {screen} 描述对应隐藏"
            );
            assert!(!inst.is_visible("MapDescLabel"));
        }
    }
}

#[test]
fn t13_c2_pane_gates_and_first_pair_semantics() {
    use war3::menuflow::lan::mapinfo_pane::apply_pane_writes;

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t13: install root corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, 9)
        .unwrap_or_else(|| panic!("屏 9 宿主树构建失败"));
    let mut subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let c = subs
        .get(MAP_INFO_PANE)
        .unwrap()
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .unwrap();
    let width_ui = (c[2] - c[0]) / UI_SCALE;
    let widgets = adaptive_overlay();
    let solve = |subs: &mut LanSubScreens, st: &pane::MapInfoPaneLayout| {
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        apply_pane_writes(inst, &pane::layout_writes(st, true, width_ui, 0.13125));
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        inst.screen_rects(&arena, &tree, root, HOST, UI_SCALE, &widgets)
    };

    // 五门全关：四对与图标/地图名三帧全隐（小地图仍定位）。
    let mut st = pane::MapInfoPaneLayout::CTOR;
    st.show_bits = 0;
    let rects = solve(&mut subs, &st);
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    assert!(inst.rect_of(&rects, "MinimapImage").is_some());
    for name in [
        "SuggestedPlayersLabel",
        "SuggestedPlayersValue",
        "MapSizeLabel",
        "MapSizeValue",
        "MapTilesetLabel",
        "MapTilesetValue",
        "MapDescLabel",
        "MapDescValue",
        "MapNameValue",
    ] {
        assert!(inst.rect_of(&rects, name).is_none(), "{name} 应隐藏");
    }

    // 仅地图尺寸对可见：它成为「首放置对」——挂盖图下沿上方 0.0115，而不是 −0.002。
    let mut st = pane::MapInfoPaneLayout::CTOR;
    st.show_bits = pane::SHOW_BIT_MAP_SIZE;
    let rects = solve(&mut subs, &st);
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    let bd = inst.rect_of(&rects, "MinimapImageBackdrop").unwrap();
    let l = inst.rect_of(&rects, "MapSizeLabel").unwrap();
    assert!(
        close(bd[3] - l[1], 11.5),
        "首放置对 top 应=盖图 bottom−11.5px：得 {:.3}",
        bd[3] - l[1]
    );
    assert!(inst.rect_of(&rects, "SuggestedPlayersLabel").is_none());
    assert!(inst.rect_of(&rects, "MapTilesetLabel").is_none());

    // 恢复全显：四对全解（写序列幂等，可每刷新幕重放）。
    let st = pane::MapInfoPaneLayout::CTOR;
    for _ in 0..3 {
        let rects = solve(&mut subs, &st);
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        for name in [
            "SuggestedPlayersLabel",
            "MapSizeLabel",
            "MapTilesetLabel",
            "MapDescLabel",
        ] {
            assert!(inst.rect_of(&rects, name).is_some(), "{name} 应可见");
        }
        let l1 = inst.rect_of(&rects, "SuggestedPlayersLabel").unwrap();
        assert!(close(bd[3] - l1[1], 11.5), "重放后首行位置不变");
    }
}

#[test]
fn t14_c2_pane_sync_display_texts_and_minimap_overlay() {
    use war3::glue::mapinfo::{
        MapInfoDisplay, MinimapPreviewSource, UNKNOWNMAP_DESCRIPTION, UNKNOWNMAP_SUGGESTEDPLAYERS,
    };
    use war3::menuflow::lan::mapinfo_pane::sync_map_info_pane;

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t14: install root corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, 9)
        .unwrap_or_else(|| panic!("屏 9 宿主树构建失败"));
    let mut subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let c = subs
        .get(MAP_INFO_PANE)
        .unwrap()
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .unwrap();
    let st = pane_state(9);
    let strings: std::collections::HashMap<&str, &str> = [
        (UNKNOWNMAP_SUGGESTEDPLAYERS, "?"),
        (
            UNKNOWNMAP_DESCRIPTION,
            "无法在你的计算机中找到这个地图的文件。",
        ),
    ]
    .into_iter()
    .collect();
    let resolve = |k: &str| strings.get(k).copied().unwrap_or(k).to_string();

    // 无地图（display=None）：布局照落、值帧文本全空、不产生叠层。
    {
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        let ov = sync_map_info_pane(
            inst,
            &st,
            SubScreenInstance::root_rect(c, HOST),
            UI_SCALE,
            None,
            &resolve,
        );
        assert!(ov.is_empty());
    }
    {
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        assert_eq!(inst.text_of("MapNameValue"), "");
        assert_eq!(inst.text_of("MapDescValue"), "");
    }

    // 回退快照（UNKNOWNMAP_* 键经 UI 串表展开）＋占位小地图。
    let disp = MapInfoDisplay {
        map_name: "TestMap".to_string(),
        max_players: "?".to_string(),
        suggested_players: UNKNOWNMAP_SUGGESTEDPLAYERS.to_string(),
        map_size: "128×128".to_string(),
        map_tileset: "Lordaeron Summer".to_string(),
        map_desc: UNKNOWNMAP_DESCRIPTION.to_string(),
        max_players_icon: None,
        auth_icon: None,
        is_fallback: true,
        auth_kind: war3::glue::mapinfo::AUTH_KIND_UNKNOWN_DEFAULT,
        w3i_flags: None,
        minimap_source: MinimapPreviewSource::UnknownPlaceholder,
    };
    let ov = {
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        sync_map_info_pane(
            inst,
            &st,
            SubScreenInstance::root_rect(c, HOST),
            UI_SCALE,
            Some(&disp),
            &resolve,
        )
    };
    {
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        assert_eq!(inst.text_of("MapNameValue"), "TestMap");
        assert_eq!(inst.text_of("MaxPlayersValue"), "?");
        assert_eq!(inst.text_of("SuggestedPlayersValue"), "?");
        assert_eq!(inst.text_of("MapSizeValue"), "128×128");
        assert_eq!(inst.text_of("MapTilesetValue"), "Lordaeron Summer");
        assert_eq!(
            inst.text_of("MapDescValue"),
            "无法在你的计算机中找到这个地图的文件。"
        );
    }
    // 小地图占位贴图叠层落在 MinimapImage 帧矩形（容器相对像素系）。
    let mm = ov
        .iter()
        .find(|i| i.tex == war3::glue::mapinfo::MINIMAP_UNKNOWN_TEX)
        .unwrap_or_else(|| panic!("应有占位小地图叠层：{:?}", ov));
    let rects = {
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        inst.rects(
            SubScreenInstance::root_rect(c, HOST),
            UI_SCALE,
            &adaptive_overlay(),
        )
    };
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    let mm_rect = inst.rect_of(&rects, "MinimapImage").unwrap();
    assert_eq!(mm.dst_px, mm_rect);
    assert!(
        close(mm.dst_px[0] + c[0], 553.75) && close(mm.dst_px[1] + c[1], 70.0),
        "MinimapImage 屏像素位"
    );
}

// ─────────────────────────
// C2′ 顶行定位（LoadMapInfo 0x6f2b3c95..0x6f2b3ecc；E-0331 增补 Q9）
// ─────────────────────────

#[test]
fn t15_c2_top_row_writes_transcription() {
    use pane::{top_row_writes, AUTH_STATUS_NO_ICON, TOP_ROW_ICON_GAP};
    assert_eq!(AUTH_STATUS_NO_ICON, 2, "[ebp-0x3db4]==2 ⇒ 无认证图标");
    assert!((TOP_ROW_ICON_GAP - 0.0025).abs() < 1e-9, "0x3b23d70a");

    // 空名门（0x6f2b3c95 je 0x6f2b3eb0）：只隐两图标，不写锚。
    assert_eq!(
        top_row_writes(true, 0.01875, 0.05005, 3, 0.01875, 0.002),
        vec![
            PaneWrite::Hide(PaneFrame::AuthIcon),
            PaneWrite::Hide(PaneFrame::MaxPlayersIcon),
        ]
    );

    // 唯一锚写（0x6f2b3ddb）：槽 0 TOPLEFT ↔ 根锚 1 TOP，x=−shift，y=−[+0x3ac]。
    fn anchor_of(w: &[PaneWrite]) -> (f32, f32) {
        assert_eq!(
            w.len(),
            3,
            "非空名分支＝AuthIcon 显/隐＋锚写＋MaxPlayersIcon 显"
        );
        match w[1] {
            PaneWrite::SetPoint {
                frame,
                slot,
                id,
                relative: PaneAnchor::Pane,
                x,
                y,
            } => {
                assert_eq!(frame, PaneFrame::MaxPlayersIcon);
                assert_eq!((slot, id), (0, 1));
                (x, y)
            }
            ref other => panic!("顶行唯一锚写应为 SetPoint：{other:?}"),
        }
    }

    // 有认证图标：shift = 0.5×(w_auth+0.0025) + 0.5×(w_mp+0.0025+w_name) ＝ 0.046275
    // （float32 仿真对拍：屏 9 容器中心 619.375 − 46.275 ＝ 图标左沿 573.1）。
    let w = top_row_writes(false, 0.01875, 0.05005, 3, 0.01875, 0.002);
    assert_eq!(w[0], PaneWrite::Show(PaneFrame::AuthIcon));
    assert_eq!(w[2], PaneWrite::Show(PaneFrame::MaxPlayersIcon));
    let (x, y) = anchor_of(&w);
    assert!(
        (x * 1000.0 + 46.275).abs() < 1e-3,
        "x=−shift：{}",
        x * 1000.0
    );
    assert!((y + 0.002).abs() < 1e-9, "y=−[+0x3ac]");

    // 无认证图标（状态 2）：shift = (w_auth+0.0025) + half_base——真字节无 0.5 乘，如实转录
    // （＝ 0.0569；行心左偏 (w_auth+0.0025)/2 ＝ 10.625px，不臆改为居中）。
    let w = top_row_writes(false, 0.01875, 0.05005, AUTH_STATUS_NO_ICON, 0.01875, 0.002);
    assert_eq!(w[0], PaneWrite::Hide(PaneFrame::AuthIcon));
    assert_eq!(w[2], PaneWrite::Show(PaneFrame::MaxPlayersIcon));
    let (x, _) = anchor_of(&w);
    assert!((x * 1000.0 + 56.9).abs() < 1e-3, "x=−shift：{}", x * 1000.0);
}

#[test]
fn t16_c2_top_row_applied_geometry() {
    use war3::glue::mapinfo::{
        MapInfoDisplay, MinimapPreviewSource, AUTH_ICON_TABLE, MAX_PLAYERS_ICON_TABLE,
    };
    use war3::menuflow::lan::mapinfo_pane::sync_map_info_pane;

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t16: install root corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, 9)
        .unwrap_or_else(|| panic!("屏 9 宿主树构建失败"));
    let mut subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let c = subs
        .get(MAP_INFO_PANE)
        .unwrap()
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .unwrap();
    let st = pane_state(9);
    let rr = SubScreenInstance::root_rect(c, HOST);
    let resolve = |k: &str| k.to_string();
    // 名 "TestMap"（7 ASCII，`StandardInfoTextTemplate` 字高 0.013）→ 估测串宽 0.013×0.55×7。
    let display = |name: &str, auth: bool, fallback: bool| MapInfoDisplay {
        map_name: name.to_string(),
        max_players: "2".to_string(),
        suggested_players: "2".to_string(),
        map_size: "128×128".to_string(),
        map_tileset: "Ashenvale".to_string(),
        map_desc: "d".to_string(),
        max_players_icon: (!fallback).then_some(MAX_PLAYERS_ICON_TABLE[0]),
        auth_icon: auth.then_some(AUTH_ICON_TABLE[2].1),
        is_fallback: fallback,
        auth_kind: war3::glue::mapinfo::AUTH_KIND_UNKNOWN_DEFAULT,
        w3i_flags: Some(0),
        minimap_source: MinimapPreviewSource::Cleared,
    };
    // 同步后的子屏屏像素布局表。
    let solve = |subs: &mut LanSubScreens, disp: Option<&MapInfoDisplay>| {
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        sync_map_info_pane(inst, &st, rr, UI_SCALE, disp, &resolve);
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        inst.screen_rects(&arena, &tree, root, HOST, UI_SCALE, &adaptive_overlay())
    };
    let center = (c[0] + c[2]) * 0.5;
    assert!(close(center, 619.375), "屏 9 MapInfoPaneContainer 水平中心");

    // 有认证图标：图标 top=容器 top+2px；名/认证图标沿 FDF 静态链右挂 2.5px；整行以容器中心居中。
    let rects = solve(&mut subs, Some(&display("TestMap", true, false)));
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    let icon = inst.rect_of(&rects, "MaxPlayersIcon").unwrap();
    let name = inst.rect_of(&rects, "MapNameValue").unwrap();
    let auth = inst.rect_of(&rects, "AuthIcon").unwrap();
    let players = inst.rect_of(&rects, "MaxPlayersValue").unwrap();
    for (k, want) in [573.1, 39.5, 591.85, 58.25].into_iter().enumerate() {
        assert!(
            close(icon[k], want),
            "MaxPlayersIcon[{k}] 得 {} 期望 {want}",
            icon[k]
        );
    }
    assert!(
        close(name[0], 594.35) && close(name[2], 644.4),
        "MapNameValue x {name:?}"
    );
    assert!(
        close(auth[0], 646.9) && close(auth[2], 665.65),
        "AuthIcon x {auth:?}"
    );
    assert!(
        close((icon[0] + auth[2]) * 0.5, center),
        "行心＝容器中心：{} vs {center}",
        (icon[0] + auth[2]) * 0.5
    );
    for (a, b) in [(icon, name), (name, auth)] {
        assert!(
            close(b[0] - a[2], 2.5) && close((a[1] + a[3]) * 0.5, (b[1] + b[3]) * 0.5),
            "静态链 LEFT←RIGHT (0.0025, 0)：{a:?} → {b:?}"
        );
    }
    // `MaxPlayersValue`：CENTER←图标 CENTER (0,0)，无声明宽高（帧大小＝自适应文本尺寸，非图标尺寸）。
    assert!(
        close((players[0] + players[2]) * 0.5, (icon[0] + icon[2]) * 0.5)
            && close((players[1] + players[3]) * 0.5, (icon[1] + icon[3]) * 0.5),
        "MaxPlayersValue 中心＝图标中心：{players:?}"
    );

    // 无认证图标：AuthIcon 隐藏；shift 无 0.5 乘 → 图标左沿 562.475（行心左偏 10.625px）。
    let rects = solve(&mut subs, Some(&display("TestMap", false, false)));
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    assert!(
        inst.rect_of(&rects, "AuthIcon").is_none(),
        "AuthIcon 应隐藏"
    );
    let icon = inst.rect_of(&rects, "MaxPlayersIcon").unwrap();
    let name = inst.rect_of(&rects, "MapNameValue").unwrap();
    assert!(
        close(icon[0], 562.475) && close(icon[2], 581.225),
        "图标 {icon:?}"
    );
    assert!(
        close(name[0], 583.725) && close(name[2], 633.775),
        "名 {name:?}"
    );

    // 回退支（地图头/归档解析失败早退）：隐两图标、不动锚——帧有状态，上一次定位留下的锚
    // 原样保留（`LoadMapInfo` 体内无清锚，早退更在唯一锚写之前）。
    let rects = solve(&mut subs, Some(&display("Fallback", false, true)));
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    assert!(
        inst.rect_of(&rects, "MaxPlayersIcon").is_none(),
        "回退支隐藏 MaxPlayersIcon"
    );
    assert!(
        inst.rect_of(&rects, "AuthIcon").is_none(),
        "回退支隐藏 AuthIcon"
    );
    assert!(!inst.is_visible("MaxPlayersIcon") && !inst.is_visible("AuthIcon"));
    let name = inst.rect_of(&rects, "MapNameValue").unwrap();
    assert!(
        close(name[0], 583.725),
        "裸文件名沿留存的锚链落位：{name:?}"
    );

    // 全新实例首装即回退：从未定位 ⇒ 图标无锚、静态链不解。
    let mut fresh = LanSubScreens::build(9, &compiler, &dfa, &faces);
    let rects = solve(&mut fresh, Some(&display("Fallback", false, true)));
    let inst = fresh.get(MAP_INFO_PANE).unwrap();
    assert!(
        inst.rect_of(&rects, "MaxPlayersIcon").is_none(),
        "回退支不定位顶行"
    );
    assert!(
        inst.rect_of(&rects, "MapNameValue").is_none(),
        "静态链随图标未定位而不解"
    );
    assert!(!inst.is_visible("MaxPlayersIcon") && !inst.is_visible("AuthIcon"));
    assert_eq!(inst.text_of("MapNameValue"), "Fallback");

    // 清空（display=None）：不调 LoadMapInfo，保持无锚；地图名文本空。
    let rects = solve(&mut subs, None);
    let inst = subs.get(MAP_INFO_PANE).unwrap();
    assert!(inst.rect_of(&rects, "MaxPlayersIcon").is_none());
    assert_eq!(inst.text_of("MapNameValue"), "");
}

// ─────────────────────────
// C3′ 高级选项双面区分（CAdvancedOptionsDisplay::SetFlags 0x6f2e7510；E-0331 增补 Q6）
// ─────────────────────────

#[test]
fn t17_c3_adv_options_display_set_flags_keys() {
    use war3::glue::lansession::advopt_display::{
        set_flags_text_keys, ADV_DISPLAY_VALUE_FIELDS, ADV_DISPLAY_VALUE_FRAMES,
    };
    use war3::glue::teamsetup::{AdvancedOptionsState, ADV_OPT_DEFAULT_FLAGS};

    // slot55 0x6f2b70a0 只绑 7 个 *Value 帧（+0x168..+0x180）。
    assert_eq!(
        ADV_DISPLAY_VALUE_FRAMES,
        [
            "LockTeamsValue",
            "TeamsTogetherValue",
            "AdvSharedControlValue",
            "RandomRacesValue",
            "RandomHeroValue",
            "ObserversValue",
            "MapVisibilityValue",
        ]
    );
    assert_eq!(
        ADV_DISPLAY_VALUE_FIELDS,
        [0x168, 0x16c, 0x170, 0x174, 0x178, 0x17c, 0x180]
    );

    // 默认旗标 0x648 ⇒ 隐藏整板。
    assert_eq!(ADV_OPT_DEFAULT_FLAGS, 0x648);
    assert_eq!(set_flags_text_keys(ADV_OPT_DEFAULT_FLAGS), None);

    // 逐位表（Q6 SetFlags 0x6f2e754c..）：全开。
    assert_eq!(
        set_flags_text_keys(0x600 | 0x40 | 0x10000 | 0x40000 | 0x20000 | 0x30 | 0x1),
        Some([
            "YES",
            "YES",
            "YES",
            "YES",
            "YES",
            "FULL_OBSERVERS",
            "HIDE_TERRAIN",
        ])
    );
    // LockTeams 需 0x600 双位同置；单 0x200 ⇒ NO。
    assert_eq!(set_flags_text_keys(0x200 | 0x40).unwrap()[0], "NO");
    assert_eq!(set_flags_text_keys(0x400 | 0x40).unwrap()[0], "NO");
    // 观战：0x30→满员；0x20→失败后；否则 0x400000→裁判；否则无。
    assert_eq!(set_flags_text_keys(0x10).unwrap()[5], "NO_OBSERVERS");
    assert_eq!(set_flags_text_keys(0x20).unwrap()[5], "OBSERVERS_ON_DEFEAT");
    assert_eq!(set_flags_text_keys(0x30).unwrap()[5], "FULL_OBSERVERS");
    assert_eq!(set_flags_text_keys(0x400_000).unwrap()[5], "REFEREES");
    assert_eq!(
        set_flags_text_keys(0x400_000 | 0x20).unwrap()[5],
        "OBSERVERS_ON_DEFEAT"
    );
    // 可见度：0x1→隐藏地形；0x4→总是可见；0x2→探测过；否则默认。
    assert_eq!(set_flags_text_keys(0x10).unwrap()[6], "DEFAULT");
    assert_eq!(set_flags_text_keys(0x1).unwrap()[6], "HIDE_TERRAIN");
    assert_eq!(set_flags_text_keys(0x4).unwrap()[6], "ALWAYS_VISIBLE");
    assert_eq!(set_flags_text_keys(0x2).unwrap()[6], "MAP_EXPLORED");
    assert_eq!(set_flags_text_keys(0x1 | 0x4).unwrap()[6], "HIDE_TERRAIN");
    assert_eq!(set_flags_text_keys(0x4 | 0x2).unwrap()[6], "ALWAYS_VISIBLE");

    // 与屏 9 `CAdvancedOptionsPane` 旗标打包器（E-0321①）对接：取消「锁定队伍」后的默认局
    // （默认态的观察者菜单 0 打包 `0x30`、可见度菜单 0 打包 `0x8`）。
    let mut st = AdvancedOptionsState::default();
    st.lock_teams = false;
    let flags = st.pack_flags();
    assert_eq!(flags, 0x78);
    assert_eq!(
        set_flags_text_keys(flags),
        Some(["NO", "YES", "NO", "NO", "NO", "FULL_OBSERVERS", "DEFAULT",])
    );
}

#[test]
fn t18_c3_adv_options_display_applied_visibility_and_texts() {
    use war3::glue::lansession::advopt_display::ADV_DISPLAY_VALUE_FRAMES;
    use war3::glue::teamsetup::AdvancedOptionsState;
    use war3::menuflow::lan::advopt_display::sync_adv_options_display;
    use war3::menuflow::lan::subscreen::draw_subscreen;

    let Some((dfa, faces, compiler)) = load_effective_corpus() else {
        println!("SKIP t18: install root corpus missing ({CORPUS})");
        return;
    };
    let strings: std::collections::HashMap<&str, &str> = [
        ("YES", "是的"),
        ("NO", "没有"),
        ("FULL_OBSERVERS", "观看者人数已满"),
        ("OBSERVERS_ON_DEFEAT", "观看者"),
        ("REFEREES", "裁判"),
        ("NO_OBSERVERS", "没有观看者"),
        ("HIDE_TERRAIN", "隐藏地形"),
        ("ALWAYS_VISIBLE", "总是可见的"),
        ("MAP_EXPLORED", "探测过的地图"),
        ("DEFAULT", "默认的"),
    ]
    .into_iter()
    .collect();
    let resolve = |k: &str| strings.get(k).copied().unwrap_or(k).to_string();

    for screen in [8u8, 11] {
        let (arena, tree, root) = build_host_screen(&compiler, &dfa, &faces, screen)
            .unwrap_or_else(|| panic!("屏 {screen} 宿主树构建失败"));
        let mut subs = LanSubScreens::build(screen, &compiler, &dfa, &faces);
        let c = subs
            .get(ADV_OPTIONS_DISPLAY)
            .unwrap()
            .container_px(&arena, &tree, root, HOST, UI_SCALE)
            .unwrap_or_else(|| panic!("屏 {screen} AdvancedOptionsContainer 未解"));
        let rr = SubScreenInstance::root_rect(c, HOST);

        // 清空（FUN_6f2b15c0 → Clear 0x6f2b1520＝vt+0xd0）：根隐藏，不入布局表、零 quad。
        sync_adv_options_display(subs.get_mut(ADV_OPTIONS_DISPLAY).unwrap(), None, &resolve);
        let inst = subs.get(ADV_OPTIONS_DISPLAY).unwrap();
        assert!(
            !inst.is_visible(ADV_OPTIONS_DISPLAY),
            "屏 {screen} Clear 后应隐藏"
        );
        assert!(inst.rects(rr, UI_SCALE, &adaptive_overlay()).is_empty());
        assert_eq!(
            draw_subscreen(inst, rr, [c[0], c[1]], UI_SCALE, &adaptive_overlay(), None)
                .quads
                .len(),
            0
        );

        // 默认旗标 0x648（SetFlags 0x6f2e752c）：隐藏整板并返回。
        sync_adv_options_display(
            subs.get_mut(ADV_OPTIONS_DISPLAY).unwrap(),
            Some(0x648),
            &resolve,
        );
        assert!(!subs
            .get(ADV_OPTIONS_DISPLAY)
            .unwrap()
            .is_visible(ADV_OPTIONS_DISPLAY));

        // 非默认：先显示整板，再按 10 键表填 7 值帧。
        let mut st = AdvancedOptionsState::default();
        st.lock_teams = false;
        sync_adv_options_display(
            subs.get_mut(ADV_OPTIONS_DISPLAY).unwrap(),
            Some(st.pack_flags()),
            &resolve,
        );
        let inst = subs.get(ADV_OPTIONS_DISPLAY).unwrap();
        assert!(
            inst.is_visible(ADV_OPTIONS_DISPLAY),
            "屏 {screen} 非默认旗标应显示"
        );
        let texts: Vec<String> = ADV_DISPLAY_VALUE_FRAMES
            .iter()
            .map(|f| inst.text_of(f).to_string())
            .collect();
        assert_eq!(
            texts,
            [
                "没有",
                "是的",
                "没有",
                "没有",
                "没有",
                "观看者人数已满",
                "默认的"
            ]
            .map(String::from)
        );
        // 无观察者/无裁判（`0x30`、`0x400000` 全清）⇒ `NO_OBSERVERS`。
        sync_adv_options_display(
            subs.get_mut(ADV_OPTIONS_DISPLAY).unwrap(),
            Some(0x10),
            &resolve,
        );
        let inst = subs.get(ADV_OPTIONS_DISPLAY).unwrap();
        assert_eq!(inst.text_of("ObserversValue"), "没有观看者");
        let rects = inst.screen_rects(&arena, &tree, root, HOST, UI_SCALE, &adaptive_overlay());
        for f in ADV_DISPLAY_VALUE_FRAMES {
            let r = inst
                .rect_of(&rects, f)
                .unwrap_or_else(|| panic!("屏 {screen} {f} 未解"));
            assert!(
                r[2] - r[0] > 100.0,
                "屏 {screen} {f} 应随标签横贯容器：{r:?}"
            );
        }

        // 全开旗标。
        sync_adv_options_display(
            subs.get_mut(ADV_OPTIONS_DISPLAY).unwrap(),
            Some(0x600 | 0x40 | 0x10000 | 0x40000 | 0x20000 | 0x30 | 0x1),
            &resolve,
        );
        let inst = subs.get(ADV_OPTIONS_DISPLAY).unwrap();
        let texts: Vec<&str> = ADV_DISPLAY_VALUE_FRAMES
            .iter()
            .map(|f| inst.text_of(f))
            .collect();
        assert_eq!(
            texts,
            [
                "是的",
                "是的",
                "是的",
                "是的",
                "是的",
                "观看者人数已满",
                "隐藏地形"
            ]
        );
    }
}

// ─────────────────────────
// C4 屏 8 选中房间联动（LMJoin case 4 `0x6f2dbd00`；E-0331 增补 Q8/Q10/Q11）
// ─────────────────────────

#[test]
fn t19_c4_lmjoin_selection_summary_state_machine() {
    use war3::glue::lansession::lmjoin_sel_e0331::{
        cstr_capped, map_path_accepted, STAT_CREATOR_CAP, STAT_MAP_PATH_CAP,
    };
    use war3::menuflow::lan::lmjoin_summary::sync_selection_summary;
    use war3::menuflow::lan::{LanGameEntry, LanJoinState};

    // statString cstr 缓冲上限（Q10：`map_path` cap 0x36、`creator` cap 0x10）与后缀门（Q8b）。
    assert_eq!(STAT_MAP_PATH_CAP, 0x36);
    assert_eq!(STAT_CREATOR_CAP, 0x10);
    assert_eq!(
        cstr_capped("0123456789ABCDEF", STAT_CREATOR_CAP),
        "0123456789ABCDE"
    );
    assert_eq!(
        cstr_capped(&format!("{}.w3x", "p".repeat(80)), STAT_MAP_PATH_CAP).len(),
        STAT_MAP_PATH_CAP - 1
    );
    assert!(map_path_accepted("Maps\\Download\\(2)Circle.w3m", false));
    assert!(
        map_path_accepted("Maps\\A.W3X", true),
        "TFT 收 .w3x（大小写不敏感）"
    );
    assert!(!map_path_accepted("Maps\\A.W3X", false), "非 TFT 不收 .w3x");
    assert!(!map_path_accepted("Maps\\save.w3z", true));
    assert!(!map_path_accepted("Maps\\a.w3m.bak", true));

    let mut lj = LanJoinState::default();
    let game =
        |host: &str, path: &str, speed: u8, adv_flags: u32, stat_decoded: bool| LanGameEntry {
            game_name: "G".to_string(),
            host_name: host.to_string(),
            map_path: path.to_string(),
            speed,
            adv_flags,
            game_type: 1,
            stat_decoded,
            current_players: 1,
            max_players: 2,
        };
    let default_flags = war3::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS;
    // 选中未变化不联动。
    assert!(!sync_selection_summary(&mut lj, 0));
    lj.games = vec![
        game(
            "Thrall",
            "Maps\\Download\\TestMap.w3x",
            0,
            default_flags,
            true,
        ),
        // 创建者 16 字节（截到 15）；`.w3z` 被后缀门拒；非默认旗标（TeamsTogether 关）。
        game(
            "LongNameIs15char",
            "Maps\\save.w3z",
            2,
            default_flags & !0x40,
            true,
        ),
        // statString 解码失败条目（Q8 早退支：四件保持清空）。
        game("Broken", "Maps\\x.w3m", 1, 0x40, false),
    ];

    // 选中 0：清空体 → 填四件；地图路径经后缀门进 200ms 防抖态；默认旗标 ⇒ SetFlags(0x648)。
    lj.selected_game = Some(0);
    assert!(sync_selection_summary(&mut lj, 5));
    assert_eq!(lj.game_creator, "Thrall");
    assert_eq!(lj.game_speed_key, Some("SLOW"));
    assert_eq!(lj.adv_display_flags, default_flags, "默认旗标条目原值传递");
    assert_eq!(lj.map_info.pending_path, "Maps\\Download\\TestMap.w3x");
    assert!(lj.map_info.dirty);
    assert!(!lj.map_info.tick(100, &|_| panic!("未过防抖期不得装载")));
    // 到期装载：无该图 ⇒ `LoadMapInfo` 回退快照（裸文件名＋UNKNOWNMAP_*）。
    assert!(lj.map_info.tick(305, &|p| {
        war3::glue::mapinfo::parse_map_info_from_w3i_bytes(p, None)
    }));
    let d = lj.map_info.display.as_ref().unwrap();
    assert!(d.is_fallback);
    assert_eq!(d.map_name, "TestMap");
    assert_eq!(d.max_players, war3::glue::mapinfo::UNKNOWNMAP_PLAYERCOUNT);
    assert!(
        !sync_selection_summary(&mut lj, 400),
        "选中未变化不重复联动"
    );

    // 切到 1：先清空再填；`.w3z` 被后缀门拒 ⇒ 不置路径、显示保持清空；速度 2 ⇒ `FAST`；
    // 创建者 16 字节按 statString 缓冲上限截到 15；非默认旗标原值传 SetFlags（Q10a：与速度分立）。
    lj.selected_game = Some(1);
    assert!(sync_selection_summary(&mut lj, 500));
    assert_eq!(lj.game_creator, "LongNameIs15cha");
    assert_eq!(lj.game_speed_key, Some("FAST"));
    assert_eq!(lj.adv_display_flags, default_flags & !0x40);
    assert!(lj.map_info.display.is_none());
    assert!(!lj.map_info.dirty);
    assert_eq!(lj.map_info.pending_path, "");

    // 切到 2（解码失败）：Q8 早退支 ⇒ 四件保持清空（SetFlags 回默认旗标=隐藏态输入）。
    lj.selected_game = Some(2);
    assert!(sync_selection_summary(&mut lj, 550));
    assert_eq!(lj.game_creator, "");
    assert_eq!(lj.game_speed_key, None);
    assert_eq!(lj.adv_display_flags, default_flags);
    assert!(lj.map_info.display.is_none());

    // 清选中：只清不填。
    lj.selected_game = None;
    assert!(sync_selection_summary(&mut lj, 600));
    assert_eq!(lj.game_creator, "");
    assert_eq!(lj.game_speed_key, None);
    assert!(lj.map_info.display.is_none());

    // Q10b：slots_total 过 `1..=16` 合法门，越界即解码体早退（同清空）。
    lj.games.push(LanGameEntry {
        max_players: 17,
        ..game("Full", "Maps\\x.w3m", 1, default_flags, true)
    });
    lj.selected_game = Some(3);
    assert!(sync_selection_summary(&mut lj, 650));
    assert_eq!(lj.game_creator, "", "slots_total=17 ⇒ 合法门早退保持清空");
    assert_eq!(lj.game_speed_key, None);
    assert!(lj.map_info.pending_path.is_empty());
}
