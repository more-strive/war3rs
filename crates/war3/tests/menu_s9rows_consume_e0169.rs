//! S9ROWS-W 验收套件（屏 9 列表行渲染与地图信息区消费；2026-12-07 菜单台账 R122）。
//! 任务记录 `.zcode/plans/menu-s9rows-consume-20261207.md`「证据契约」C1–C7 的验收向量。
//!
//! 证据（全部在库，零新取证）：
//! - E-0169 增补（S9ROWS-EV）闭未决④：`CListBoxWar3` ctor 值站（四向内缩 `0x3c570a3d`×4
//!   ＝0.013125f、行高 `0x3ca3d70a`＝0.02f、行距增量 0）＋槽 72 `FUN_6f28df10` 行锚公式
//!   （`SetPoint(TOPLEFT→容器 TOPLEFT, x=+0x204, y=−(+0x200+i×(+0x230+0)))`、容量
//!   `(h−+0x208−+0x200)/(+0x230)`、滚动条 `SetHeight(h−顶−底)`＋`SetPoint(TOPRIGHT,
//!   −+0x20c, −+0x200)`）；
//! - E-0317 增补（S9ROWS-EV）补事实④：行子件构造（图标 `3 LEFT→行 3 LEFT` 偏
//!   `(0.005, 0.001)`、0.019f 见方、7 项表；显示名 `3 LEFT→图标 5 RIGHT` 偏 `(0.005, 0)`、
//!   影 `±0.002f`；角标 `4 CENTER→图标 4 CENTER`、主色 `0xFFFCD211`、影 `±0.001f`；
//!   两高亮框＝CHighlightFrame 纯色——选中 `0x990000ff`、次级 `0x228888ff`、无纹理负结论）
//!   ＋闭未决②：auth kind 选站（表 `0x6f97b954`={0,1,3,4}、kind==2＝不在表＝无图标）；
//! - E-0316 增补（S9ROWS-EV）闭未决2 半边：`FUN_6f76dfc0` 提取体（缓存 `0x6fbee080`/
//!   门旗 0x4000 二次门/0x7c 字节拷贝；装载内环沿留＝w3i 名承载）；
//! - E-0331 增补（S9ROWS-EV）闭未决 b：`FUN_6f2a23d0` 全式（max_lines=(int)(A/B)、
//!   空格折行、行 0→空/1→整串、min 取前 N、逐行 0x200B、无省略号；A=[pane+0x180] 屏 9
//!   ＝0.10625）。
//!
//! 原版文件数据锚（直读生效 MPQ 链，sha256 钉身份）＋证据摘要 blob 锚：
//! - `evidence/summaries/s9rows-ev-static.txt`（129/129 PASS，sha256 `2d6e89df…8499`）。
//!
//! 语料门：testdata 安装根缺席即 skip（带原因行，不静默）。
//!
//! 覆盖：
//! - T0：Game.dll 哈希门＋摘要 blob 锚＋ctor 值站字节恒等；
//! - T1（C1）：屏 9 行锚公式（行矩形/容量逐值）＋屏 5 同钉面对合（2026-12-15
//!   R379 沿留② 六屏几何延伸；屏 5 行子件钉面＝屏 9 专属门维持 None）；
//! - T2（C2）：行子件几何（图标/文本距/角标金/影位移）与角标显隐 type 门；
//! - T3（C3）：屏 9 行标题＝显示名提取（w3i 名/失败回落/缓存命中只装载一次）＋命中行带内缩；
//! - T4（C4）：auth kind 分支（表四值贴图/kind==2 无图标/顶行 shift 两态）；
//! - T5（C5）：介绍折行截断向量（A=0 原样/单行整串/折行截断/0x200 上限/无省略号）；
//! - T6（C1）：滚动条 slot 72 写站（子屏实例 SetHeight/SetPoint 读回）；
//! - T7（2026-12-15 用户报障消费＋2026-12-16 LISTLAYOUT-W 增补三 行窗段精化）：
//!   选中高亮右界随滚动条可见性分流——active 支（count>cap，`[sb+0xb0]&3==0`）
//!   行帧 SetWidth 收窄到滚动条帧左缘（0x6f28e8da/df/e3＋0x6f28e968）⇒ 裁剪界
//!   =行右缘恒等；hidden 支（count≤cap）行帧全宽（0x6f28e8ce-d6 无滚动条支）⇒
//!   高亮 SetAllPoints 全宽无带可裁 ⇒ clip=None（R394 恒裁剪承载就此精化）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::mapinfo::layout_e0331::{
    top_row_writes, MapInfoPaneLayout, ANCHOR_TOPRIGHT, AUTH_STATUS_NO_ICON, TOP_ROW_ICON_GAP,
};
use war3::glue::mapinfo::{
    argb_to_rgba_f32, auth_icon_for_kind, map_desc_display_text, MapInfoDisplay, AUTH_ICON_TABLE,
    AUTH_KIND_UNKNOWN_DEFAULT, COLOR_ROW_BADGE, COLOR_ROW_HIGHLIGHT_SECONDARY,
    COLOR_ROW_TEXT_SHADOW, COLOR_SEL_HIGHLIGHT_BG, MAP_DESC_LINE_CAP_BYTES, MAX_PLAYERS_ICON_TABLE,
    ROW_BADGE_SHADOW_OFFSET_UI, ROW_ICON_TABLE, ROW_NAME_SHADOW_OFFSET_UI,
};
use war3::glue::maplist::{
    listbox_layout, listbox_row_icon_rect_px, LIST_BOX_INSET_UI, LIST_BOX_ROW_GAP_UI,
    MAP_LIST_CONTAINER_FRAME, ROW_HEIGHT_UI, ROW_ITEM_ICON_OFFSET_UI, ROW_ITEM_ICON_SIZE_UI,
    ROW_ITEM_ICON_Y_OFFSET_UI, ROW_ITEM_TEXT_GAP_UI, SCROLLBAR_WIDTH_UI,
};
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::{hex_lower, open_install_root_default, Sha256};
use war3::menuflow::lan::mapinfo_pane::sync_map_info_pane;
use war3::menuflow::lan::subscreen::{LanSubScreens, MAP_INFO_PANE, MAP_LIST_BOX};
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{
    layout_px_rects_with_widgets, shadow_offset_e0234, WidgetRenderOverlay,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// `evidence/summaries/s9rows-ev-static.txt`（129/129 PASS）HEAD blob 锚。
const S9ROWS_SUMMARY_REL: &str = "evidence/summaries/s9rows-ev-static.txt";
const S9ROWS_SUMMARY_SHA256: &str =
    "2d6e89df97cd1f4f7d4549d4cd7b46189352b773b9355eba79cdd2003e3b8499";
/// 宿主矩形 E-0005 800×600；`LayoutRect.c = [下, 左, 上, 右]`。
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
/// 菜单 UI 比例（`runtime::UI_SCALE`＝800/0.8；库内常量 crate 私有，此处同值承载）。
const UI_SCALE: f32 = 1000.0;

// ─────────────────────────
// 哈希助手（库内 FIPS 180-4 转录复用——`war3::loader::installroot::Sha256`＋`hex_lower`；
// 套件内不手抄 K 表）
// ─────────────────────────
fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex_lower(&h.finalize())
}

/// 共享文档口径＝「从 `git show HEAD:path` 出发」（工作树副本受 autocrlf 影响）。
fn summary_blob_sha(rel: &str) -> String {
    let out = std::process::Command::new("git")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["show", &format!("HEAD:{rel}")])
        .output()
        .expect("git show 摘要 blob");
    assert!(out.status.success(), "git show HEAD:{rel} 失败");
    sha256_hex(&out.stdout)
}

struct Corpus {
    dfa: Dfa,
    faces: ValueFaces,
    compiler: TreeCompiler,
}

/// 生效 MPQ 链（与产品 `assemble` 同一 `Definitions::load` 路）装载 FrameDef 语料。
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
    let defs = Definitions::load(paths, |p| {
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

/// 构造最小合法 v25 `.w3i` 字节（可配地图名；骨架与 `menu_maplist_ui_e0317` 合成器同式）。
fn synthetic_w3i_v25_named(name: &str) -> Vec<u8> {
    let mut b = Vec::new();
    let push_u32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    let push_cstr = |v: &mut Vec<u8>, s: &str| {
        v.extend_from_slice(s.as_bytes());
        v.push(0);
    };
    push_u32(&mut b, 25); // version
    push_u32(&mut b, 1); // lead a
    push_u32(&mut b, 6052); // lead b
    push_cstr(&mut b, name); // cstr_08 map name
    push_cstr(&mut b, "Blizzard"); // cstr_a6 author
    push_cstr(&mut b, "Classic melee map."); // cstr_107 desc
    push_cstr(&mut b, "2-4"); // cstr_75 suggested players
    for _ in 0..8 {
        push_u32(&mut b, 0);
    }
    for _ in 0..4 {
        push_u32(&mut b, 0);
    }
    push_u32(&mut b, 128);
    push_u32(&mut b, 128);
    push_u32(&mut b, 0x4);
    b.push(b'L');
    push_u32(&mut b, 0);
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_u32(&mut b, 0);
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    push_cstr(&mut b, "");
    for _ in 0..5 {
        push_u32(&mut b, 0);
    }
    push_u32(&mut b, 0);
    push_cstr(&mut b, "");
    b.push(0);
    push_u32(&mut b, 0);
    push_u32(&mut b, 3);
    for &(id, ptype) in &[(0u32, 1u32), (1u32, 1u32), (2u32, 2u32)] {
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
    // forces 段（W3I_SEGMENTS_FULL）：1 force、无 flag 词、2 玩家引用
    push_u32(&mut b, 1);
    push_u32(&mut b, 0);
    push_u32(&mut b, 2);
    push_u32(&mut b, 0);
    push_u32(&mut b, 1);
    // upgrade/tech 段
    push_u32(&mut b, 0);
    push_u32(&mut b, 0);
    push_u32(&mut b, 0);
    b
}

/// 屏 9 列表态：合成扫描（1 目录＋n 地图）＋可配 w3i 装载器（计次）。
struct ListFixture {
    ml: SkirmishMapListState,
}

impl ListFixture {
    /// `names`＝地图文件名表（全部 `Maps\\` 下 type 0）；`w3i_names`＝文件名→w3i 地图名
    ///（缺席＝装载失败承载）。
    fn new(
        w3i_names: Vec<(&'static str, &'static str)>,
    ) -> (Self, std::rc::Rc<std::cell::Cell<usize>>) {
        let loads = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let mut ml = SkirmishMapListState::new_lm_create(".");
        let loads2 = std::rc::Rc::clone(&loads);
        let table: std::collections::HashMap<String, String> = w3i_names
            .into_iter()
            .map(|(f, n)| (f.to_string(), n.to_string()))
            .collect();
        ml.set_w3i_loader(Box::new(move |rel: &str| {
            loads2.set(loads2.get() + 1);
            let fname = rel.rsplit(['\\', '/']).next().unwrap_or(rel);
            table.get(fname).map(|n| synthetic_w3i_v25_named(n))
        }));
        // 懒装载改直载：注入扫描后 `load_from_root`（屏 9 入场装载产品路＝偏好 0x45 或
        // Maps 根；测试承载走 Maps 根枚举面）。
        ml.set_scan(Box::new(|_rel: &str| {
            Ok(vec![
                ("ATemple.w3x".to_string(), false),
                ("BOther.w3x".to_string(), false),
                ("Broken.w3x".to_string(), false),
                ("Sub".to_string(), true),
            ])
        }));
        (Self { ml }, loads)
    }
}

// ─────────────────────────
// T0 身份门
// ─────────────────────────

#[test]
fn t0_identity_gates() {
    // ctor 值站字节恒等（E-0169 增补 S9ROWS-EV Q1：站 0x6f288ab0/b55/b5f/b69/b73/b7d/b87/b91）。
    assert_eq!(
        LIST_BOX_INSET_UI.to_bits(),
        0x3c57_0a3d,
        "0.013125f 四向内缩"
    );
    assert_eq!(ROW_HEIGHT_UI.to_bits(), 0x3ca3_d70a, "0.02f 行高");
    assert_eq!(LIST_BOX_ROW_GAP_UI.to_bits(), 0, "行距增量 0");
    // 行子件几何钉值（E-0317 增补 S9ROWS-EV Q7）。
    assert_eq!(ROW_ITEM_ICON_OFFSET_UI, 0.005);
    assert_eq!(ROW_ITEM_ICON_Y_OFFSET_UI, 0.001);
    assert_eq!(ROW_ITEM_ICON_SIZE_UI, 0.019);
    assert_eq!(ROW_ITEM_TEXT_GAP_UI, 0.005);
    // 色与影钉值。
    assert_eq!(COLOR_SEL_HIGHLIGHT_BG, 0x9900_00ff);
    assert_eq!(COLOR_ROW_HIGHLIGHT_SECONDARY, 0x2288_88ff, "次级高亮框新钉");
    assert_eq!(COLOR_ROW_BADGE, 0xfffc_d211, "角标主色金");
    assert_eq!(COLOR_ROW_TEXT_SHADOW, 0xff00_0000, "行子件影色");
    assert_eq!(ROW_NAME_SHADOW_OFFSET_UI, [0.002, -0.002]);
    assert_eq!(ROW_BADGE_SHADOW_OFFSET_UI, [0.001, -0.001]);
    // 影换算（E-0234① 承载；y-up→屏幕 y-down 翻转由消费方完成）。
    assert_eq!(
        shadow_offset_e0234(ROW_NAME_SHADOW_OFFSET_UI, UI_SCALE),
        [2.0, -2.0]
    );
    assert_eq!(
        shadow_offset_e0234(ROW_BADGE_SHADOW_OFFSET_UI, UI_SCALE),
        [1.0, -1.0]
    );
    // 证据摘要 blob 锚（共享文档 HEAD 口径）。
    assert_eq!(
        summary_blob_sha(S9ROWS_SUMMARY_REL),
        S9ROWS_SUMMARY_SHA256,
        "s9rows-ev-static.txt 摘要 sha256"
    );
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
// T1（C1）行锚公式与容量
// ─────────────────────────

#[test]
fn t1_row_anchor_formula_and_capacity() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t1: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let (mut fx, _loads) = ListFixture::new(vec![
        ("ATemple.w3x", "Lost Temple"),
        ("BOther.w3x", "Other Name"),
        ("Broken.w3x", "Broken"),
    ]);
    fx.ml.load_from_root();
    let ov = fx
        .ml
        .build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert!(!ov.map_list_rows.is_empty(), "可见行非空");
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, MAP_LIST_CONTAINER_FRAME).expect("MapListContainer 矩形");
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let row_h = ROW_HEIGHT_UI * UI_SCALE;
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(
        cap,
        (((lr[3] - lr[1] - 2.0 * inset) / row_h).floor() as usize),
        "容量＝(h−+0x208−+0x200)/(+0x230) 截断"
    );
    // 800×600 下 MapListContainer 高 0.29 UI＝290px ⇒ 容量 = ⌊(290−26.25)/20⌋ = 13。
    assert_eq!(cap, 13, "语料容器高的钉值容量");
    assert!(
        ov.map_list_rows.len() <= cap,
        "可见行数不超容量（{}≤{cap}）",
        ov.map_list_rows.len()
    );
    for (k, row) in ov.map_list_rows.iter().enumerate() {
        let expect = listbox_layout::row_rect_px(lr, UI_SCALE, k);
        assert!(
            close(row.row_px[0], expect[0])
                && close(row.row_px[1], expect[1])
                && close(row.row_px[2], expect[2])
                && close(row.row_px[3], expect[3]),
            "行 {k} 锚公式：SetPoint(TOPLEFT→容器 TOPLEFT, x=+0x204, y=+0x200+i×(+0x230+0))"
        );
        assert!(close(row.row_px[0], lr[0] + inset), "行 x＝+0x204 内缩");
        assert!(close(row.row_px[2], lr[2] - inset), "行宽＝w−2×+0x204");
        assert!(close(row.row_px[3] - row.row_px[1], row_h), "行高＝+0x230");
        if k > 0 {
            assert!(
                close(row.row_px[1] - ov.map_list_rows[k - 1].row_px[1], row_h),
                "行距步长＝+0x230++0x234（=0.02f+0）"
            );
        }
    }
    // 首行顶＝容器顶＋+0x200（Q2：首行顶内缩与四向 0.013125 同源）。
    assert!(
        close(ov.map_list_rows[0].row_px[1], lr[1] + inset),
        "首行顶＝容器顶＋0.013125f"
    );
    // 屏 5 行几何＝同钉面（2026-12-15 R379 沿留② 延伸：六屏共享 `CMapList` 槽 72
    // 布局＝E-0317③ 继承未覆写）；行子件钉面（文本距/角标色）＝屏 9 专属门维持。
    let mut ml5 = SkirmishMapListState::new(".");
    ml5.set_scan(Box::new(|_| Ok(vec![("(2)MapA.w3m".to_string(), false)])));
    ml5.load_from_root();
    let (arena5, tree5, root5) = build_host_screen(&corpus, 5).expect("屏 5 宿主树构建失败");
    let ov5 = ml5.build_render_overlay(&arena5, &tree5, root5, HOST, UI_SCALE);
    let rects5 = layout_px_rects_with_widgets(&arena5, &tree5, root5, HOST, UI_SCALE, &base);
    let lr5 = rect_of(&arena5, &rects5, ml5.container_frame).expect("屏 5 容器矩形");
    let row5 = ov5.map_list_rows.first().expect("屏 5 行");
    let expect5 = listbox_layout::row_rect_px(lr5, UI_SCALE, 0);
    assert!(
        close(row5.row_px[0], expect5[0])
            && close(row5.row_px[1], expect5[1])
            && close(row5.row_px[2], expect5[2])
            && close(row5.row_px[3], expect5[3]),
        "屏 5 行锚＝槽 72 同式（行 x＝+0x204、首行顶＝容器顶++0x200）"
    );
    assert!(
        close(row5.row_px[0], lr5[0] + inset),
        "屏 5 行 x＝+0x204 内缩"
    );
    assert_eq!(row5.text_pad_px, None, "屏 5 文本距＝屏 9 专属门维持 None");
    assert_eq!(
        row5.badge_color, None,
        "屏 5 角标色＝屏 9 专属门维持 None（发射站白）"
    );
}

// ─────────────────────────
// T2（C2）行子件几何
// ─────────────────────────

#[test]
fn t2_row_subwidgets_pinned_geometry() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t2: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let (mut fx, _loads) = ListFixture::new(vec![("ATemple.w3x", "Lost Temple")]);
    fx.ml.load_from_root();
    let ov = fx
        .ml
        .build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    let row = ov
        .map_list_rows
        .iter()
        .find(|r| r.text == "Lost Temple")
        .expect("Lost Temple 行");
    // 图标矩形（`3 MIDDLELEFT→3 MIDDLELEFT` 偏 (0.005, 0.001)＋0.019f 见方）。
    let expect_icon = listbox_row_icon_rect_px(row.row_px, UI_SCALE);
    let cy = (row.row_px[1] + row.row_px[3]) * 0.5 - ROW_ITEM_ICON_Y_OFFSET_UI * UI_SCALE;
    let half = ROW_ITEM_ICON_SIZE_UI * UI_SCALE * 0.5;
    let left = row.row_px[0] + ROW_ITEM_ICON_OFFSET_UI * UI_SCALE;
    assert!(
        close(expect_icon[0], left)
            && close(expect_icon[1], cy - half)
            && close(expect_icon[2], left + ROW_ITEM_ICON_SIZE_UI * UI_SCALE)
            && close(expect_icon[3], cy + half)
    );
    for (k, v) in expect_icon.iter().enumerate() {
        assert!(close(row.icon_px[k], *v), "图标矩形分量 {k}");
    }
    // 图标贴图＝7 项表 type 0（对战地图）。
    assert_eq!(row.icon_tex, ROW_ICON_TABLE[0], "行图标 7 项表");
    // 文本距＝图标右沿＋0.005f（`3 LEFT→图标 5 RIGHT`）。
    assert_eq!(
        row.text_pad_px,
        Some(ROW_ITEM_TEXT_GAP_UI * UI_SCALE),
        "文本距钉值 0.005f×ui_scale"
    );
    // 角标＝金 0xFFFCD211（FUN_6f0aa210 主色站）；显隐门 type∈{0,1} 已消费，
    // **数值源沿留**（`entry+0x254` 的地图头填充体不在已登记证据——产品 players=0 承载）。
    assert_eq!(
        row.badge,
        Some("0".to_string()),
        "角标承载＝entry.players（值源沿留）"
    );
    assert_eq!(
        row.badge_color,
        Some(argb_to_rgba_f32(COLOR_ROW_BADGE)),
        "角标色＝0xFFFCD211 RGBA"
    );
    // 影位移（E-0234① 换算＋y 翻转＝屏幕系）。
    let d = shadow_offset_e0234(ROW_NAME_SHADOW_OFFSET_UI, UI_SCALE);
    assert_eq!(row.text_shadow_delta_px, Some([d[0], -d[1]]));
    let db = shadow_offset_e0234(ROW_BADGE_SHADOW_OFFSET_UI, UI_SCALE);
    assert_eq!(row.badge_shadow_delta_px, Some([db[0], -db[1]]));
    // 目录行：无角标（type 5 显隐门）、标题原样。
    let dir_row = ov
        .map_list_rows
        .iter()
        .find(|r| r.text == "Sub")
        .expect("目录行");
    assert_eq!(dir_row.badge, None, "目录行无玩家数角标（type∉{{0,1}}）");
    assert_eq!(
        dir_row.badge_color,
        Some(argb_to_rgba_f32(COLOR_ROW_BADGE)),
        "钉面行子件字段＝屏 9 全行（显隐由 badge None 承载）"
    );
    // 选中高亮色＝0x990000ff（vt[71] 面）。
    let (mut fx2, _loads2) = ListFixture::new(vec![("ATemple.w3x", "Lost Temple")]);
    fx2.ml.load_from_root();
    let mut prefs2 = war3::prefs::RuntimePreferences::new();
    fx2.ml.browser.select_row(0, &mut prefs2);
    let ov2 = fx2
        .ml
        .build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    let sel = ov2.map_list_rows.first().expect("选中行");
    assert!(sel.selected);
    assert_eq!(
        sel.sel_bg_color,
        argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG),
        "选中底框 CHighlightFrame 纯色 0x990000ff（无纹理负结论）"
    );
}

// ─────────────────────────
// T3（C3）显示名提取与命中行带
// ─────────────────────────

#[test]
fn t3_display_name_titles_cache_and_hit_band() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t3: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let (mut fx, loads) = ListFixture::new(vec![
        ("ATemple.w3x", "Lost Temple"),
        ("BOther.w3x", "Other Name"),
        // Broken.w3x＝装载失败承载（回落 title 去目录文件名）。
    ]);
    fx.ml.load_from_root();
    let ov = fx
        .ml
        .build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    let texts: Vec<&str> = ov.map_list_rows.iter().map(|r| r.text.as_str()).collect();
    assert!(texts.contains(&"Lost Temple"), "A 行标题＝w3i 显示名");
    assert!(texts.contains(&"Other Name"), "B 行标题＝w3i 显示名");
    assert!(
        texts.contains(&"Broken.w3x"),
        "装载失败行＝回落承载（去目录文件名）"
    );
    let first_pass_loads = loads.get();
    // 第二次叠层：成功提取走缓存命中（装载闭包不再被调——FnOnce 语义下计次不增）。
    let ov2 = fx
        .ml
        .build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(
        ov2.map_list_rows
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>(),
        texts,
        "二次叠层行标题逐值同"
    );
    assert!(
        loads.get() <= first_pass_loads + 1,
        "缓存命中面：成功提取不逐帧重装（计次 {}→{}）",
        first_pass_loads,
        loads.get()
    );
    // 命中行带（屏 9＝顶/底内缩）：容器顶内缩带（<13.125px）不命中行；行 0 中心命中行 0。
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, MAP_LIST_CONTAINER_FRAME).unwrap();
    let mut prefs = war3::prefs::RuntimePreferences::new();
    fx.ml.browser.select_row(2, &mut prefs);
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let y_strip = lr[1] + inset * 0.5;
    let before = fx.ml.browser.selected_row;
    let _ = fx.ml.handle_click(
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
    assert_eq!(fx.ml.browser.selected_row, before, "顶内缩空带点击不命中行");
    let row_h = ROW_HEIGHT_UI * UI_SCALE;
    let _ = fx.ml.handle_click(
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
    assert_eq!(fx.ml.browser.selected_row, Some(0), "行 0 中心命中行 0");
}

// ─────────────────────────
// T4（C4）auth kind 分支
// ─────────────────────────

#[test]
fn t4_auth_kind_branch() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t4: corpus missing ({CORPUS})");
        return;
    };
    let _ = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let subs = LanSubScreens::build(9, &corpus.compiler, &corpus.dfa, &corpus.faces);
    let st = MapInfoPaneLayout::for_screen(9);
    let rr = LayoutRect {
        c: [0.0, 0.0, 280.0, 260.0],
    };
    let resolve = |k: &str| k.to_string();
    let display = |kind: u32, auth_icon: Option<&'static str>| MapInfoDisplay {
        map_name: "TestMap".to_string(),
        max_players: "2".to_string(),
        suggested_players: "2".to_string(),
        map_size: "128×128".to_string(),
        map_tileset: "Ashenvale".to_string(),
        map_desc: "d".to_string(),
        max_players_icon: Some(MAX_PLAYERS_ICON_TABLE[0]),
        auth_icon,
        is_fallback: false,
        auth_kind: kind,
        w3i_flags: Some(0),
        minimap_source: war3::glue::mapinfo::MinimapPreviewSource::Cleared,
    };
    let mut subs = subs;
    let sync = |subs: &mut LanSubScreens, d: &MapInfoDisplay| {
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        sync_map_info_pane(inst, &st, rr, UI_SCALE, Some(d), &resolve);
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        (
            inst.is_visible("AuthIcon"),
            inst.text_of("MapNameValue").to_string(),
        )
    };
    // 表内 kind：0/1/3/4 → 对应贴图且 AuthIcon 显示。
    for (kind, tex) in AUTH_ICON_TABLE {
        let d = display(kind, auth_icon_for_kind(kind));
        let (visible, _) = sync(&mut subs, &d);
        assert!(visible, "kind={kind} 表内 → AuthIcon 显示");
        let inst = subs.get(MAP_INFO_PANE).unwrap();
        let bg = war3::render::frameui::backdrop_background(
            inst.node("AuthIcon")
                .map(|n| inst.tree.node(n).expect("节点"))
                .expect("AuthIcon 节点"),
        );
        assert_eq!(bg, Some(tex), "kind={kind} 贴图＝表 0x6f97b954");
    }
    // kind==2＝不在表＝无图标（隐藏）。
    let d2 = display(2, auth_icon_for_kind(2));
    assert_eq!(d2.auth_icon, None, "kind 2 表线性搜不命中");
    let (visible, _) = sync(&mut subs, &d2);
    assert!(!visible, "kind==2 → AuthIcon 隐藏");
    // 缺省＝显式 Unknown 3（kind 值源沿留声明）。
    let mut d3 = display(3, auth_icon_for_kind(3));
    assert_eq!(d3.auth_kind, AUTH_KIND_UNKNOWN_DEFAULT);
    d3.auth_icon = Some(AUTH_ICON_TABLE[2].1);
    // 顶行 shift 两态（真字节：kind!=2 有 0.5 乘、kind==2 无——E-0331 Q9/E-0317⑤）。
    let w_mp = 0.019;
    let w_auth = 0.019;
    let w_name = 0.05;
    let gap_row = 0.002;
    let shift_present = top_row_writes(false, w_mp, w_name, 3, w_auth, gap_row);
    let shift_absent = top_row_writes(false, w_mp, w_name, AUTH_STATUS_NO_ICON, w_auth, gap_row);
    let half_base = (w_mp + TOP_ROW_ICON_GAP + w_name) * 0.5;
    let px =
        |w: &[war3::glue::mapinfo::layout_e0331::PaneWrite]| match w.iter().find_map(|p| match p {
            war3::glue::mapinfo::layout_e0331::PaneWrite::SetPoint { x, .. } => Some(*x),
            _ => None,
        }) {
            Some(x) => x,
            None => panic!("无锚写"),
        };
    assert!(
        close(
            px(&shift_present),
            -(w_auth + TOP_ROW_ICON_GAP) * 0.5 - half_base
        ),
        "kind!=2：shift＝0.5×(w_认证+gap)+half_base"
    );
    assert!(
        close(px(&shift_absent), -(w_auth + TOP_ROW_ICON_GAP) - half_base),
        "kind==2：shift 无 0.5 乘（真字节无 mulss）"
    );
}

// ─────────────────────────
// T5（C5）介绍折行截断
// ─────────────────────────

#[test]
fn t5_map_desc_wrap_vectors() {
    // 度量承载：字符数估测（1 字＝1 UI）。
    let measure = |s: &str| s.chars().count() as f32;
    // A==0（屏 8/11 未写）⇒ SStrCopy 原样拷入支。
    assert_eq!(
        map_desc_display_text("raw text", 0.0, 0.01, 10.0, &measure),
        "raw text"
    );
    // 单词不折行 ⇒ 行数 1 ⇒ 整串。
    assert_eq!(
        map_desc_display_text("single", 0.10625, 0.01, 10.0, &measure),
        "single"
    );
    // 多词折行：宽 10 ⇒ "aa bb cc"（+" dd"=11>10 断）、"dd ee" ⇒ 2 行；max_lines=(int)(0.03/0.01)=3 ⇒ 全收。
    let wrapped = map_desc_display_text("aa bb cc dd ee", 0.03, 0.01, 10.0, &measure);
    assert_eq!(wrapped, "aa bb cc\ndd ee", "折行拼接（'\\n' 分隔承载）");
    // 截断：max_lines=(int)(0.01/0.01)=1 ⇒ 取前 1 行；无省略号（负结论）。
    let capped = map_desc_display_text("aa bb cc dd ee", 0.01, 0.01, 10.0, &measure);
    assert_eq!(capped, "aa bb cc");
    assert!(
        !capped.contains('…'),
        "无省略号（FUN_6f2a23d0 零 FUN_6f2a2540 调用）"
    );
    // max_lines=0（A<B，折行数 2）⇒ N=min(2,0)=0 ⇒ 空串（行数 1 整串支不适用）。
    assert_eq!(
        map_desc_display_text("aa bb cc dd ee", 0.005, 0.01, 10.0, &measure),
        ""
    );
    // 行数 1 整串支优先于 max_lines（全式：行数 1→整串，无 min 门）。
    assert_eq!(
        map_desc_display_text("aa bb", 0.005, 0.01, 10.0, &measure),
        "aa bb"
    );
    // 空串 ⇒ 折行数 0 ⇒ 空串。
    assert_eq!(map_desc_display_text("", 0.10625, 0.01, 10.0, &measure), "");
    // 逐行 0x200 字节上限（FUN_6f120634 拷入 0x200 局部——折行数≥2 支；行数 1 整串支无上限）。
    let long = format!("s {}", "w".repeat(0x300));
    let out = map_desc_display_text(&long, 0.10625, 0.01, 10.0, &measure);
    let lines: Vec<&str> = out.split('\n').collect();
    assert!(lines.len() >= 2, "超宽词独占一行 ⇒ 折行数≥2");
    for (k, line) in lines.iter().enumerate() {
        assert!(
            line.len() <= MAP_DESC_LINE_CAP_BYTES,
            "第 {k} 行 0x200B 上限（{}≤{:#x}）",
            line.len(),
            MAP_DESC_LINE_CAP_BYTES
        );
    }
    assert_eq!(lines[0], "s");
    // 屏 9 A 钉值：max_lines=(int)(0.10625/0.01)=10（60 词宽 30 折 12 行 → 取前 10）。
    let words: Vec<&str> = (0..60).map(|_| "abcd").collect();
    let text = words.join(" ");
    let out9 = map_desc_display_text(&text, 0.10625, 0.01, 30.0, &measure);
    assert_eq!(out9.split('\n').count(), 10, "屏 9 A=0.10625 ⇒ 最多 10 行");
}

// ─────────────────────────
// T6（C1）滚动条 slot 72 写站
// ─────────────────────────

#[test]
fn t6_scrollbar_slot72_placement() {
    // 纯核：SetHeight(h−+0x208−+0x200)、SetPoint(2 TOPRIGHT→容器 TOPRIGHT, −+0x20c, −+0x200)。
    let (h, x, y) = listbox_layout::scrollbar_placement_ui(0.29);
    assert!(close(h, 0.29 - 2.0 * 0.013125), "滚动条高＝h−顶−底");
    assert!(
        close(x, -0.013125) && close(y, -0.013125),
        "锚偏移取负（xorps −0.0）"
    );
    // 子屏实例写站读回（语料门内）。
    let Some(corpus) = load_corpus() else {
        println!("SKIP t6 子屏段: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let mut subs = LanSubScreens::build(9, &corpus.compiler, &corpus.dfa, &corpus.faces);
    let inst = subs.get_mut(MAP_LIST_BOX).expect("屏 9 MapListBox 子屏");
    let c = inst
        .container_px(&arena, &tree, root, HOST, UI_SCALE)
        .expect("容器矩形");
    let h_ui = (c[3] - c[1]) / UI_SCALE;
    let (h, x_off, y_off) = listbox_layout::scrollbar_placement_ui(h_ui);
    inst.set_height("MapListScrollBar", h as f64);
    inst.set_point(
        "MapListScrollBar",
        ANCHOR_TOPRIGHT,
        ANCHOR_TOPRIGHT,
        MAP_LIST_BOX,
        x_off as f64,
        y_off as f64,
    );
    let node = inst
        .node("MapListScrollBar")
        .map(|n| inst.tree.node(n).expect("节点在树").clone())
        .expect("MapListScrollBar 节点");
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
    assert_eq!(pt.name, MAP_LIST_BOX, "相对帧＝容器（子屏根）");
    assert!(close(pt.x as f32, -0.013125) && close(pt.y as f32, -0.013125));
}

// ─────────────────────────
// T7（2026-12-15 用户报障消费＋2026-12-16 LISTLAYOUT-W 增补三 行窗段精化）
// 选中高亮右界随滚动条可见性分流
//
// 证据链（全部在库）：
// - 高亮＝CHighlightFrame `SetAllPoints` 铺满行帧（E-0317④ 补事实④）⇒ 高亮带＝行带；
// - **slot-71 行窗段行宽参定谳（E-0169 增补三·raw e277e L93-103/117-119）**：
//   滚动条门后可见（`[sb+0xb0]&3==0`＝count>visible，增补二 SHOW 支）时行帧
//   SetWidth 收窄 `w−2×+0x204−0.0165`（站 0x6f28e8da/df/e3＋0x6f28e968）＝行右缘
//   ＝滚动条帧左缘（R378「行带减滚动条帧带」承载在 active 支退化为恒等）；
//   滚动条缺席或隐/禁时行帧全宽 `w−2×+0x204`（0x6f28e8ce-d6 无滚动条支＝
//   E-0317④ 行宽算式原形）⇒ 高亮全宽无带可裁 ⇒ clip=None（R394 恒裁剪承载
//   在 hidden 支就此撤除）；
// - 子帧排序键＝`+0xa8`＝CLayer 构造第三参升序、同键按创建序（E-0233/E-0304/
//   E-0325 增补七事实㉔）＝active 支行帧收窄后与滚动条帧带零重叠（R378 z 序
//   前提随之失效，历史注记保留于 2026-12-15 台账 R378/R390）。
// ─────────────────────────

#[test]
fn t7_highlight_clip_at_scrollbar_frame_band() {
    // 常量位型钉值（语料 `Width 0.0165` 文本经 f32 解析的位型）。
    assert_eq!(SCROLLBAR_WIDTH_UI, 0.0165);
    let Some(corpus) = load_corpus() else {
        println!("SKIP t7: corpus missing ({CORPUS})");
        return;
    };

    // 语料编译实例宽：INHERITS WITHCHILDREN 链生效（MapListBox.fdf 无 Width 覆写）。
    {
        let mut subs = LanSubScreens::build(9, &corpus.compiler, &corpus.dfa, &corpus.faces);
        let inst = subs.get_mut(MAP_LIST_BOX).expect("屏 9 MapListBox 子屏");
        let node = inst
            .node("MapListScrollBar")
            .map(|n| inst.tree.node(n).expect("节点在树").clone())
            .expect("MapListScrollBar 节点");
        // 语料树宽＝f64 文本精确解析（0.0165f64）；引擎字段＝float（f32 域）——
        // 位型对拍在 f32 域（f64→f32 回舍位型恒等）。
        let w = node.layout.width.expect("模板 Width 在册");
        assert_eq!(
            (w as f32).to_bits(),
            SCROLLBAR_WIDTH_UI.to_bits(),
            "滚动条帧宽＝模板 0.0165"
        );
    }

    // 屏 9 hidden 支：1 ≤ cap13 ⇒ slot-71 门后滚动条隐藏 ⇒ 行帧全宽＋clip=None。
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let (mut fx, _loads) = ListFixture::new(vec![("ATemple.w3x", "Lost Temple")]);
    fx.ml.load_from_root();
    // 显式选首行（count>1 自动选 idx=1；高亮发射态由 selected 行承载）。
    let mut prefs = war3::prefs::RuntimePreferences::new();
    fx.ml.browser.select_row(0, &mut prefs);
    let ov = fx
        .ml
        .build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert!(!ov.map_list_rows.is_empty(), "可见行非空");
    assert!(ov.map_list_rows[0].selected, "首行选中＝高亮发射态");
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, MAP_LIST_CONTAINER_FRAME).expect("MapListContainer 矩形");
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(cap, 13, "屏 9 容量钉值 13（hidden/active 前提）");
    for (k, row) in ov.map_list_rows.iter().enumerate() {
        assert!(
            close(row.row_px[2], lr[2] - LIST_BOX_INSET_UI * UI_SCALE),
            "hidden 行 {k} 右缘＝容器右−+0x204（0x6f28e8ce-d6 全宽原形）"
        );
        assert!(
            row.highlight_clip_x1_px.is_none(),
            "hidden 行 {k} clip=None（高亮 SetAllPoints 全宽无带可裁）"
        );
    }

    // 屏 9 active 支：16 > cap13 ⇒ slot-71 门后滚动条可见 ⇒ 行帧收窄到滚动条帧
    // 左缘（0x6f28e8da/df/e3＋0x6f28e968）⇒ 裁剪界＝行右缘恒等（带缘文档保留）。
    let mut ml16 = SkirmishMapListState::new_lm_create(".");
    ml16.set_scan(Box::new(|_| {
        Ok((0..16).map(|i| (format!("M{i:02}.w3x"), false)).collect())
    }));
    ml16.load_from_root();
    let ov16 = ml16.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov16.map_list_rows.len(), cap, "active 支行数＝容量 13");
    let expect_clip = lr[2] - (LIST_BOX_INSET_UI + SCROLLBAR_WIDTH_UI) * UI_SCALE;
    let h_ui = (lr[3] - lr[1]) / UI_SCALE;
    let (_sb_h, sb_x_off, _sb_y_off) = listbox_layout::scrollbar_placement_ui(h_ui);
    let sb_left = lr[2] + sb_x_off * UI_SCALE - SCROLLBAR_WIDTH_UI * UI_SCALE;
    assert!(
        close(expect_clip, sb_left),
        "裁剪界＝SetPoint(TOPRIGHT,−+0x20c) 派生的滚动条帧左缘"
    );
    for (k, row) in ov16.map_list_rows.iter().enumerate() {
        assert!(
            close(row.row_px[2], expect_clip),
            "active 行 {k} 右缘＝滚动条帧左缘（slot-71 行窗段收窄·增补三）"
        );
        let clip = row.highlight_clip_x1_px.expect("active 行携裁剪界");
        assert!(
            close(clip, expect_clip),
            "active 行 {k} 裁剪界＝容器右−(+0x204+0.0165)×scale"
        );
        assert!(
            close(clip, row.row_px[2]),
            "active 行 {k} 裁剪界＝行右缘恒等（行帧已收窄）"
        );
    }

    // 屏 5 hidden 支：1 ≤ cap5 ⇒ 行帧全宽＋clip=None（R394 恒裁剪承载撤除）。
    let mut ml5 = SkirmishMapListState::new(".");
    ml5.set_scan(Box::new(|_| Ok(vec![("(2)MapA.w3m".to_string(), false)])));
    ml5.load_from_root();
    let (arena5, tree5, root5) = build_host_screen(&corpus, 5).expect("屏 5 宿主树构建失败");
    let ov5 = ml5.build_render_overlay(&arena5, &tree5, root5, HOST, UI_SCALE);
    let rects5 = layout_px_rects_with_widgets(&arena5, &tree5, root5, HOST, UI_SCALE, &base);
    let lr5 = rect_of(&arena5, &rects5, ml5.container_frame).expect("屏 5 容器矩形");
    for row5 in &ov5.map_list_rows {
        assert!(
            close(row5.row_px[2], lr5[2] - LIST_BOX_INSET_UI * UI_SCALE),
            "屏 5 hidden 行右缘＝全宽原形"
        );
        assert!(
            row5.highlight_clip_x1_px.is_none(),
            "屏 5 hidden clip=None（1≤cap5 滚动条隐藏）"
        );
    }
}
