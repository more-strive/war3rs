//! MENU-SCROLL-W 验收套件（屏 8 行几何钉面＋`ListScrollBar` slot-72 改锚＋屏
//! 5/6/10/13/14 行几何钉面延伸；2026-12-15 菜单台账 R390）。
//! 任务记录 `.zcode/plans/menu-s8rows-slot72-w-20261215.md`「证据契约」的验收向量。
//!
//! 证据（全部在库，零新取证）：
//! - E-0169 增补（S9ROWS-EV）闭未决④：`CListBoxWar3` ctor 值站（四向内缩
//!   `0x3c570a3d`×4＝0.013125f、行高 `0x3ca3d70a`＝0.02f、行距增量 0）＋槽 72
//!   `FUN_6f28df10` 行锚公式（行 `SetPoint(TOPLEFT→容器 TOPLEFT, x=+0x204,
//!   y=−(+0x200+i×(+0x230+0)))`、`SetHeight(+0x230)`、`SetWidth(w−2×+0x204)`；
//!   容量 `(h−+0x208−+0x200)/(+0x230)` 截断）与滚动条写站（`SetHeight(h−顶−底)`＋
//!   `SetPoint(TOPRIGHT→容器 TOPRIGHT, −+0x20c, −+0x200)`）；
//! - E-0317③：`CMapList` 虚表继承 `CListBoxWar3` 槽 70/71/72/83/84（槽 72 布局体
//!   继承未覆写）＝屏 5/6/9/10/13/14 六屏共享 slot-72 布局；E-0316①；E-0320②③；
//!   E-0323④；
//! - E-0331 事实②：屏 8 slot55（`0x6f2bdd90`）按名建 `ListBoxWar3` 锚定
//!   `GameListContainer`（+0x1c8）＝屏 8 列表＝`CListBoxWar3` 族（e0331 L165
//!   SelectRow 槽 83）；
//! - E-0325 增补十一：z 序裁定＝背板→行帧→滚动条（SetPoint TOPRIGHT −`+0x20c`
//!   同源同值 0.013125f）＝滚动条画在高亮之上；E-0317 消费注记三（R378）＝高亮
//!   裁剪承载模式；
//! - E-0169 增补三（R400，2026-12-16 LISTLAYOUT-W 消费）：slot-71 行窗段行宽参
//!   定谳＝滚动条门后可见（`[sb+0xb0]&3==0`，count>cap）时行帧 SetWidth 收窄
//!   `w−2×+0x204−0.0165`（行右缘＝滚动条帧左缘，R378 恒裁剪承载在 active 支
//!   退化为恒等）；滚动条缺席或隐/禁时行帧全宽 `w−2×+0x204`（0x6f28e8ce-d6
//!   无滚动条支＝E-0317④ 行宽算式原形），高亮 SetAllPoints 无带可裁 ⇒ clip=None。
//! - 语料钉：`ListBoxWar3.fdf` `Frame "SCROLLBAR" "ListScrollBar"
//!   INHERITS WITHCHILDREN "StandardScrollBarTemplate"`，FDF 锚
//!   `SetPoint TOPRIGHT, "ListBoxWar3", TOPRIGHT, 0.0, 0.0`（≠slot-72 值 ⇒ 运行期
//!   改锚）；`StandardScrollBarTemplate Width 0.0165`。
//!
//! 覆盖：
//! - T0：常量位型＋滚动条帧名＋Game.dll 哈希门；
//! - T1（face ①）：屏 8 行锚公式/容量逐值＋行右缘 slot-71 收窄（增补三）＋高亮
//!   裁剪界＝滚动条帧左缘（active 支＝行右缘恒等）；
//! - T2（face ①）：屏 8 `ListScrollBar` slot-72 写站（子屏实例 SetHeight/SetPoint
//!   读回＋编译树模板宽位型）；
//! - T3（face ①）：屏 8 命中带＝四向内缩带（顶内缩空带不命中／行 0 中心命中）；
//! - T4（face ②）：屏 5/6/10/13/14 行几何＝同钉面公式＋clip=None（增补三 hidden
//!   支＝行帧全宽，1≤cap 滚动条隐藏）＋屏 5 命中带同式；
//! - T5（R394 face ②）：屏 8 滚轮路由（状态机/容量式与文件列表屏同源＋钳制）；
//! - T6（R394 face ①）：屏 5 `MapListBox` 子屏承载（背板＋滚动条节点＋slot-72
//!   写站读回）；
//! - T7（R399）：读数锚五屏回写钉值（R398 沿留①·e0320 增补二）＋slot-71 可见性
//!   门承载（R398 沿留②·e0169 增补二：count≤visible→HIDE／count>visible→SHOW）。
//!
//! 语料门：testdata 安装根缺席即 skip（带原因行，不静默）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::mapinfo::layout_e0331::ANCHOR_TOPRIGHT;
use war3::glue::mapinfo::COLOR_SEL_HIGHLIGHT_BG;
use war3::glue::maplist::{listbox_layout, LIST_BOX_INSET_UI, ROW_HEIGHT_UI, SCROLLBAR_WIDTH_UI};
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::{hex_lower, open_install_root_default, Sha256};
use war3::menuflow::lan::subscreen::{
    LanSubScreens, LIST_BOX_WAR3, LIST_SCROLL_BAR, MAP_LIST_BOX, MAP_LIST_SCROLL_BAR,
    SUBSCREEN_SPECS,
};
use war3::menuflow::lan::{LanGameEntry, LanJoinState};
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{layout_px_rects_with_widgets, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 宿主矩形 E-0005 800×600；`LayoutRect.c = [下, 左, 上, 右]`。
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
/// 菜单 UI 比例（800/0.8）。
const UI_SCALE: f32 = 1000.0;

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex_lower(&h.finalize())
}

struct Corpus {
    dfa: Dfa,
    faces: ValueFaces,
    compiler: TreeCompiler,
}

/// 生效 MPQ 链装载 FrameDef 语料（与 `menu_s9rows_consume_e0169` 同式）。
fn load_corpus() -> Option<Corpus> {
    let root_dir = Path::new(CORPUS);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).ok()?;
    assert_eq!(sha256_hex(&game_dll_bytes), GAME_DLL_SHA256);
    let pe = PeImage::parse(&game_dll_bytes).ok()?;
    let dfa = Dfa::from_pe(&pe).ok()?;
    let faces = ValueFaces::from_pe(&pe).ok()?;
    let toc = {
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file("UI\\FrameDef\\FrameDef.toc".as_bytes(), 0, &gamedir)
            .ok()?
        else {
            return None;
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0;
        while done < size {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .ok()?;
            assert!(n > 0);
            done += n;
        }
        String::from_utf8_lossy(&buf).into_owned()
    };
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = war3::fdf::tree::Definitions::load(paths, |p| {
        let fid = match chain.open_file(p.as_bytes(), 0, &gamedir) {
            Ok(OpenedFile::ArchiveHit {
                filerec: Some(fid), ..
            }) => fid,
            _ => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    p.to_string(),
                ));
            }
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0;
        while done < size {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
            assert!(n > 0);
            done += n;
        }
        Ok(buf)
    })
    .ok()?;
    let compiler = defs.compiler().ok()?;
    Some(Corpus {
        dfa,
        faces,
        compiler,
    })
}

/// 宿主屏树＋帧池（屏号→FDF 名走 `builders::builder`，与产品 15 屏构建同路）。
fn build_host_screen(corpus: &Corpus, screen: u8) -> Option<(FrameArena, FrameTree, FrameId)> {
    let name = builder(screen as usize)?.frame_def;
    let tree = corpus
        .compiler
        .build(name, &corpus.dfa, &corpus.faces)
        .ok()?;
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(screen, Some(&node)).ok()?;
    mgr.set_screen(screen, 0).ok()?;
    Some((mgr.arena, tree, FrameId(root)))
}

/// 布局表按帧名取像素矩形 `[x0, y0, x1, y1]`。
fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(fid, r)| (arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

/// 屏 8 房间条目合成器（`stat_decoded=true`＝Q8 门常开，行文本/角标承载成立）。
fn game_entries(n: usize) -> Vec<LanGameEntry> {
    (0..n)
        .map(|i| LanGameEntry {
            game_name: format!("Game{i}"),
            host_name: "Host".to_string(),
            map_path: format!("Maps\\Map{i}.w3x"),
            speed: 2,
            adv_flags: 0,
            game_type: 0,
            stat_decoded: true,
            current_players: 1,
            max_players: 8,
        })
        .collect()
}

// ─────────────────────────
// T0 身份门
// ─────────────────────────

#[test]
fn t0_identity_gates() {
    // 槽 72 ctor 值站位型（E-0169 增补 S9ROWS-EV Q1）。
    assert_eq!(
        LIST_BOX_INSET_UI.to_bits(),
        0x3c57_0a3d,
        "0.013125f 四向内缩"
    );
    assert_eq!(ROW_HEIGHT_UI.to_bits(), 0x3ca3_d70a, "0.02f 行高");
    // 滚动条帧宽（StandardScrollBarTemplate `Width 0.0165` 文本位型）。
    assert_eq!(SCROLLBAR_WIDTH_UI, 0.0165);
    // 滚动条帧名（ListBoxWar3.fdf `Frame "SCROLLBAR" "ListScrollBar"`）。
    assert_eq!(LIST_SCROLL_BAR, "ListScrollBar");
    assert_eq!(LIST_BOX_WAR3, "ListBoxWar3");
    // 读数锚五屏回写钉值（R398 沿留① 定谳·e0320 增补二：存站 0x6f2bfd27/
    // 0x6f2bcab0/0x6f2be126/0x6f2c0020/0x6f2bd2e0）。
    for (screen, off) in [
        (5u8, 0x2e0u32),
        (6, 0x32c),
        (10, 0x1c0),
        (13, 0x2ec),
        (14, 0x2ec),
    ] {
        let spec = SUBSCREEN_SPECS
            .iter()
            .find(|s| s.screen == screen)
            .unwrap_or_else(|| panic!("屏 {screen} 规格行缺席"));
        assert_eq!(spec.frame_def, MAP_LIST_BOX, "屏 {screen} 子屏＝MapListBox");
        assert_eq!(spec.host_field, off, "屏 {screen} MapListBox 读数锚");
    }
    // 选中高亮色（屏 8 行高亮＝CHighlightFrame 同色承载，vt[71] 面）。
    assert_eq!(COLOR_SEL_HIGHLIGHT_BG, 0x9900_00ff);
    // 语料 Game.dll 门（缺席 skip）。
    let root = Path::new(CORPUS);
    if root.is_dir() {
        let dll = std::fs::read(root.join("Game.dll")).expect("Game.dll");
        assert_eq!(sha256_hex(&dll), GAME_DLL_SHA256);
    } else {
        println!("SKIP t0 语料段：corpus missing ({CORPUS})");
    }
}

// ─────────────────────────
// T1（face ①）屏 8 行锚公式/容量/高亮裁剪界
// ─────────────────────────

#[test]
fn t1_screen8_row_anchor_capacity_and_clip() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t1: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 8).expect("屏 8 宿主树构建失败");
    let mut lj = LanJoinState::default();
    lj.games = game_entries(20);
    let ov = lj.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert!(!ov.map_list_rows.is_empty(), "可见行非空");
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, "GameListContainer").expect("GameListContainer 矩形");
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let row_h = ROW_HEIGHT_UI * UI_SCALE;
    // 容量＝(h−+0x208−+0x200)/(+0x230) 截断（语料 0.275 UI＝275px ⇒ 12）。
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(
        cap,
        (((lr[3] - lr[1] - 2.0 * inset) / row_h).floor() as usize),
        "容量＝槽 72 公式截断"
    );
    assert_eq!(
        cap, 12,
        "语料 GameListContainer 高 0.275 UI＝275px ⇒ 容量 12"
    );
    assert_eq!(
        ov.map_list_rows.len(),
        cap,
        "可见行数＝容量（20 局合成表被容量截断）"
    );
    // 高亮裁剪界＝滚动条帧左缘（与 scrollbar_placement_ui 代数恒等；E-0169 增补
    // 三 消费后 active 支行帧自身收窄到此缘 ⇒ 裁剪退化为行右缘恒等，保留作带缘
    // 文档；hidden 支见 T4 clip=None）。
    let expect_clip = lr[2] - (LIST_BOX_INSET_UI + SCROLLBAR_WIDTH_UI) * UI_SCALE;
    let h_ui = (lr[3] - lr[1]) / UI_SCALE;
    let (_sb_h, sb_x_off, _sb_y_off) = listbox_layout::scrollbar_placement_ui(h_ui);
    let sb_left = lr[2] + sb_x_off * UI_SCALE - SCROLLBAR_WIDTH_UI * UI_SCALE;
    assert!(
        close(expect_clip, sb_left),
        "裁剪界＝SetPoint(TOPRIGHT,−+0x20c) 派生的滚动条帧左缘"
    );
    for (k, row) in ov.map_list_rows.iter().enumerate() {
        // 2026-12-16 LISTLAYOUT-W（E-0169 增补三 行窗段消费）：20 局 > 容量 12 ⇒
        // slot-71 可见性门后滚动条可见（`[sb+0xb0]&3==0`）⇒ 行帧 SetWidth 收窄
        // `w−2×+0x204−0.0165`（站 0x6f28e8da/df/e3＋0x6f28e968），行右缘＝滚动条帧
        // 左缘；x/y/高仍＝槽 72 锚式。
        let expect = listbox_layout::row_rect_px_scrolled(lr, UI_SCALE, k, true);
        assert!(
            close(row.row_px[0], expect[0])
                && close(row.row_px[1], expect[1])
                && close(row.row_px[2], expect[2])
                && close(row.row_px[3], expect[3]),
            "行 {k} 锚公式：x/y/高＝槽 72 同式，右缘＝slot-71 行窗段收窄（增补三）"
        );
        assert!(close(row.row_px[0], lr[0] + inset), "行 x＝+0x204 内缩");
        assert!(
            close(row.row_px[2], lr[2] - inset - SCROLLBAR_WIDTH_UI * UI_SCALE),
            "行宽＝w−2×+0x204−滚动条帧宽（slot-71 行窗段收窄·增补三）"
        );
        assert!(close(row.row_px[3] - row.row_px[1], row_h), "行高＝+0x230");
        let clip = row.highlight_clip_x1_px.expect("屏 8 行携裁剪界");
        assert!(close(clip, expect_clip), "行 {k} 裁剪界＝滚动条帧左缘");
        assert!(
            close(clip, row.row_px[2]),
            "裁剪界＝行右缘恒等（行帧已收窄到滚动条帧左缘·增补三）"
        );
        // 行图标＝零宽占位（CListBoxItemWar3 无图标子帧＝E-0169 增补 Q1）。
        assert!(
            close(row.icon_px[0], row.icon_px[2]),
            "行 {k} 图标零宽（无图标子帧）"
        );
    }
    // 首行顶＝容器顶＋+0x200（首行顶内缩与四向 0.013125 同源）。
    assert!(
        close(ov.map_list_rows[0].row_px[1], lr[1] + inset),
        "首行顶＝容器顶＋0.013125f"
    );
}

// ─────────────────────────
// T2（face ①）屏 8 ListScrollBar slot-72 写站
// ─────────────────────────

#[test]
fn t2_screen8_scrollbar_slot72_placement() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t2: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 8).expect("屏 8 宿主树构建失败");
    let mut subs = LanSubScreens::build(8, &corpus.compiler, &corpus.dfa, &corpus.faces);
    let inst = subs.get_mut(LIST_BOX_WAR3).expect("屏 8 ListBoxWar3 子屏");
    // 编译树模板宽＝INHERITS WITHCHILDREN 链生效（ListBoxWar3.fdf 无 Width 覆写；
    // 引擎字段 float——f64→f32 回舍位型对拍）。
    {
        let node = inst
            .node(LIST_SCROLL_BAR)
            .map(|n| inst.tree.node(n).expect("节点在树").clone())
            .expect("ListScrollBar 节点");
        let w = node.layout.width.expect("模板 Width 在册");
        assert_eq!(
            (w as f32).to_bits(),
            SCROLLBAR_WIDTH_UI.to_bits(),
            "滚动条帧宽＝模板 0.0165"
        );
    }
    // slot-72 写站读回（refresh.rs 屏 8 臂同式：容器矩形＝GameListContainer）。
    let c = inst
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .expect("GameListContainer 矩形");
    let h_ui = (c[3] - c[1]) / UI_SCALE;
    let (h, x_off, y_off) = listbox_layout::scrollbar_placement_ui(h_ui);
    inst.set_height(LIST_SCROLL_BAR, h as f64);
    inst.set_point(
        LIST_SCROLL_BAR,
        ANCHOR_TOPRIGHT,
        ANCHOR_TOPRIGHT,
        LIST_BOX_WAR3,
        x_off as f64,
        y_off as f64,
    );
    let node = inst
        .node(LIST_SCROLL_BAR)
        .map(|n| inst.tree.node(n).expect("节点在树").clone())
        .expect("ListScrollBar 节点");
    assert_eq!(
        node.layout.height,
        Some((h_ui - 2.0 * 0.013125) as f64),
        "SetHeight(h−+0x208−+0x200) 落盘"
    );
    let pt = node
        .layout
        .points
        .iter()
        .find(|p| p.anchor_from == ANCHOR_TOPRIGHT)
        .expect("TOPRIGHT 槽锚写");
    assert_eq!(pt.name, LIST_BOX_WAR3, "相对帧＝容器（子屏根）");
    assert!(
        close(pt.x as f32, -0.013125) && close(pt.y as f32, -0.013125),
        "锚偏移取负（xorps −0.0，站 0x6f28dff6 同源同值）"
    );
}

// ─────────────────────────
// T3（face ①）屏 8 命中带＝四向内缩带
// ─────────────────────────

#[test]
fn t3_screen8_hit_band_inset() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t3: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 8).expect("屏 8 宿主树构建失败");
    let mut lj = LanJoinState::default();
    lj.games = game_entries(3);
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, "GameListContainer").unwrap();
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let row_h = ROW_HEIGHT_UI * UI_SCALE;
    // 顶内缩空带点击（y＝容器顶+内缩/2）不命中行。
    let y_strip = lr[1] + inset * 0.5;
    let _ = lj.handle_mouse_press_xy(
        &arena,
        &tree,
        root,
        HOST,
        war3::fdf::layout::UiScale::uniform(UI_SCALE),
        lr[0] + inset + 1.0,
        y_strip,
    );
    assert_eq!(lj.selected_game, None, "顶内缩空带点击不命中行");
    // 行 0 中心命中行 0。
    let _ = lj.handle_mouse_press_xy(
        &arena,
        &tree,
        root,
        HOST,
        war3::fdf::layout::UiScale::uniform(UI_SCALE),
        lr[0] + inset + 1.0,
        lr[1] + inset + row_h * 0.5,
    );
    assert_eq!(lj.selected_game, Some(0), "行 0 中心命中行 0");
}

// ─────────────────────────
// T4（face ②）屏 5/6/10/13/14 行几何＝同钉面＋裁剪 None 维持
// ─────────────────────────

#[test]
fn t4_filelist_screens_pinned_geometry_clip_none() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t4: corpus missing ({CORPUS})");
        return;
    };
    // (屏号, 装配形, 注入文件名——按屏过滤模式选扩展名)
    let cases: [(u8, bool, &str); 5] = [
        (5, false, "(2)MapA.w3m"), // Skirmish＝Maps 门
        (6, true, "Camp.w3n"),     // CustomCampaign＝Campaign 门
        (10, true, "Save.w3z"),    // LMLoad＝SignedReplay 门
        (13, true, "Rep.w3g"),     // ViewReplay＝Replay 门
        (14, true, "Save2.w3z"),   // LoadSaved＝SignedReplay 门
    ];
    for &(screen, file_list, fname) in &cases {
        let mut ml = if file_list {
            let mode = match screen {
                6 => war3::glue::maplist::FilterMode::Campaign,
                13 => war3::glue::maplist::FilterMode::Replay,
                _ => war3::glue::maplist::FilterMode::SignedReplay,
            };
            SkirmishMapListState::new_file_list(screen, mode, ".", None)
        } else {
            SkirmishMapListState::new(".")
        };
        ml.set_scan(Box::new(move |_| {
            Ok(vec![
                (fname.to_string(), false),
                ("b.ext".to_string(), false),
            ])
        }));
        ml.load_from_root();
        let (arena, tree, root) = build_host_screen(&corpus, screen)
            .unwrap_or_else(|| panic!("屏 {screen} 宿主树构建失败"));
        let ov = ml.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
        assert!(!ov.map_list_rows.is_empty(), "屏 {screen} 可见行非空");
        let base = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
        let lr = rect_of(&arena, &rects, ml.container_frame)
            .unwrap_or_else(|| panic!("屏 {screen} 容器矩形"));
        // hidden 前提钉值：过滤后单条目 ≤ 容量（slot-71 门后滚动条隐藏态）。
        let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
        assert!(
            ml.browser.row_count() <= cap,
            "屏 {screen} 单条目 {}≤容量 {cap}＝滚动条隐藏前提",
            ml.browser.row_count()
        );
        for (k, row) in ov.map_list_rows.iter().enumerate() {
            let expect = listbox_layout::row_rect_px(lr, UI_SCALE, k);
            assert!(
                close(row.row_px[0], expect[0])
                    && close(row.row_px[1], expect[1])
                    && close(row.row_px[2], expect[2])
                    && close(row.row_px[3], expect[3]),
                "屏 {screen} 行 {k}＝槽 72 同式"
            );
            // 2026-12-16 LISTLAYOUT-W（E-0169 增补三 行窗段消费）：单条目 ≤ 容量 ⇒
            // slot-71 门后滚动条隐藏（`[sb+0xb0]&3!=0`）⇒ 行帧全宽（0x6f28e8ce-d6
            // 无滚动条支）⇒ 高亮 SetAllPoints 全宽无带可裁 ⇒ clip=None（R390 前提
            // 在增补三 语义下复立；R394 恒裁剪承载就此精化）。
            assert!(
                row.highlight_clip_x1_px.is_none(),
                "屏 {screen} 行 {k} clip=None（1≤cap 滚动条隐藏＝无滚动条支全宽）"
            );
        }
    }
    // 屏 5 命中带同式（四向内缩：顶内缩带不命中／行 0 中心命中）。
    {
        let mut ml5 = SkirmishMapListState::new(".");
        ml5.set_scan(Box::new(|_| Ok(vec![("(2)MapA.w3m".to_string(), false)])));
        ml5.load_from_root();
        let (arena, tree, root) = build_host_screen(&corpus, 5).expect("屏 5 宿主树构建失败");
        let base = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
        let lr = rect_of(&arena, &rects, ml5.container_frame).expect("屏 5 容器矩形");
        let inset = LIST_BOX_INSET_UI * UI_SCALE;
        let row_h = ROW_HEIGHT_UI * UI_SCALE;
        let mut prefs = war3::prefs::RuntimePreferences::new();
        let y_strip = lr[1] + inset * 0.5;
        let _ = ml5.handle_click(
            &arena,
            &tree,
            root,
            HOST,
            UI_SCALE,
            lr[0] + inset + 1.0,
            y_strip,
            0,
            &mut prefs,
        );
        assert_eq!(
            ml5.browser.selected_row, None,
            "屏 5 顶内缩空带点击不命中行"
        );
        let _ = ml5.handle_click(
            &arena,
            &tree,
            root,
            HOST,
            UI_SCALE,
            lr[0] + inset + 1.0,
            lr[1] + inset + row_h * 0.5,
            0,
            &mut prefs,
        );
        assert_eq!(ml5.browser.selected_row, Some(0), "屏 5 行 0 中心命中行 0");
    }
}

// ─────────────────────────
// T5（R394 face ②）屏 8 滚轮路由
// ─────────────────────────

#[test]
fn t5_screen8_wheel_scroll_and_clamp() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t5: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 8).expect("屏 8 宿主树构建失败");
    let scale = war3::fdf::layout::UiScale::uniform(UI_SCALE);
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, "GameListContainer").expect("GameListContainer 矩形");
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(cap, 12, "语料容量 12");

    // 20 局：max＝20−12＝8；首态顶（first_visible=0）。
    let mut lj = LanJoinState::default();
    lj.games = game_entries(20);
    lj.handle_wheel_xy(&arena, &tree, root, HOST, scale, -120);
    assert_eq!(lj.first_visible, 1, "下滚一步（step=1，E-0322④ 滚轮臂族）");
    for _ in 0..10 {
        let _ = lj.handle_wheel_xy(&arena, &tree, root, HOST, scale, -120);
    }
    assert_eq!(
        lj.first_visible, 8,
        "钳制＝total−visible（20−12＝8，FUN_6f0ab3b0 钳制域）"
    );
    // 顶态上滚＝消费但位置不变。
    let mut lj2 = LanJoinState::default();
    lj2.games = game_entries(20);
    let consumed = lj2.handle_wheel_xy(&arena, &tree, root, HOST, scale, 120);
    assert!(consumed, "内容溢出时滚轮臂消费");
    assert_eq!(lj2.first_visible, 0, "顶态上滚位置不变");
    // 内容适配＝不消费（滚轮臂 `is_active` 门）。
    let mut lj3 = LanJoinState::default();
    lj3.games = game_entries(3);
    let consumed3 = lj3.handle_wheel_xy(&arena, &tree, root, HOST, scale, -120);
    assert!(!consumed3, "内容适配（3≤12）滚轮不消费");
}

// ─────────────────────────
// T6（R394 face ①）屏 5 MapListBox 子屏承载
// ─────────────────────────

#[test]
fn t6_screen5_listbox_subscreen_carrying() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t6: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 5).expect("屏 5 宿主树构建失败");
    let mut subs = LanSubScreens::build(5, &corpus.compiler, &corpus.dfa, &corpus.faces);
    let inst = subs.get_mut(MAP_LIST_BOX).expect("屏 5 MapListBox 子屏");
    // 树内两节点＝背板＋滚动条（MapListBox.fdf；E-0331 同构先例）。
    // 背板节点名＝编译实例父帧前缀重写形（FDF 源名 ListBoxBackdrop→编译树
    // MapListBoxBackdrop；2026-12-15 R394 探针机械对拍）。
    assert!(inst.node("MapListBoxBackdrop").is_some(), "背板节点在树");
    assert!(inst.node("MapListScrollBar").is_some(), "滚动条节点在树");
    // 模板宽位型（StandardScrollBarTemplate `Width 0.0165`）。
    {
        let node = inst
            .node(MAP_LIST_SCROLL_BAR)
            .map(|n| inst.tree.node(n).expect("节点在树").clone())
            .expect("MapListScrollBar 节点");
        let w = node.layout.width.expect("模板 Width 在册");
        assert_eq!(
            (w as f32).to_bits(),
            SCROLLBAR_WIDTH_UI.to_bits(),
            "滚动条帧宽＝模板 0.0165"
        );
    }
    // slot-72 写站读回（容器＝MapListContainer；refresh.rs 五屏臂同式）。
    let c = inst
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .expect("MapListContainer 矩形");
    let h_ui = (c[3] - c[1]) / UI_SCALE;
    let (h, x_off, y_off) = listbox_layout::scrollbar_placement_ui(h_ui);
    inst.set_height(MAP_LIST_SCROLL_BAR, h as f64);
    inst.set_point(
        MAP_LIST_SCROLL_BAR,
        ANCHOR_TOPRIGHT,
        ANCHOR_TOPRIGHT,
        MAP_LIST_BOX,
        x_off as f64,
        y_off as f64,
    );
    let node = inst
        .node(MAP_LIST_SCROLL_BAR)
        .map(|n| inst.tree.node(n).expect("节点在树").clone())
        .expect("MapListScrollBar 节点");
    // 引擎字段＝float——读回在 f32 域对拍（f64 文本精确解析与 f32 高差第 8 位）。
    let stored = node.layout.height.expect("SetHeight 落盘");
    assert!(close(stored as f32, h), "SetHeight(h−+0x208−+0x200) 落盘");
    let pt = node
        .layout
        .points
        .iter()
        .find(|p| p.anchor_from == ANCHOR_TOPRIGHT)
        .expect("TOPRIGHT 槽锚写");
    assert_eq!(pt.name, MAP_LIST_BOX, "相对帧＝容器（子屏根）");
    assert!(
        close(pt.x as f32, -0.013125) && close(pt.y as f32, -0.013125),
        "锚偏移取负（slot-72 同源同值）"
    );
}

// ─────────────────────────
// T7（R399）读数锚回写＋slot-71 可见性门
// ─────────────────────────

#[test]
fn t7_slot71_visibility_gate() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t7: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 5).expect("屏 5 宿主树构建失败");
    let mut subs = LanSubScreens::build(5, &corpus.compiler, &corpus.dfa, &corpus.faces);
    let inst = subs.get_mut(MAP_LIST_BOX).expect("屏 5 MapListBox 子屏");
    let c = inst
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .expect("MapListContainer 矩形");
    let h_ui = (c[3] - c[1]) / UI_SCALE;
    let cap = listbox_layout::visible_cap_ui(h_ui);
    // 屏 5 MapListContainer 高 0.13375 UI（Skirmish.fdf）⇒ cap＝⌊(133.75−26.25)/20⌋＝5。
    assert_eq!(
        cap, 5,
        "屏 5 容量钉值（slot-71 门 visible＝[+0x224] 同源读法）"
    );
    // 门语义（R398 沿留②·e0169 增补二：count ≤ visible → HIDE＝vt+0xd0 站
    // 0x6f28e7bf／count > visible → SHOW＝vt+0xd4 站 0x6f28e77a；本承载＝
    // 守卫位 show/hide 幂等形，refresh 写站每帧按 count/cap 施加）。
    inst.hide(MAP_LIST_SCROLL_BAR);
    assert!(
        !inst.is_visible(MAP_LIST_SCROLL_BAR),
        "count≤visible → HIDE（内容适配隐藏）"
    );
    inst.show(MAP_LIST_SCROLL_BAR);
    assert!(
        inst.is_visible(MAP_LIST_SCROLL_BAR),
        "count>visible → SHOW（溢出显条）"
    );
}
