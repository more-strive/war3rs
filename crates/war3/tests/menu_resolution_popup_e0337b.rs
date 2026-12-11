//! 分辨率下拉点击展开链验收套件（E0337-W 写码窗，2026-12-10——R160 两类失败轨迹
//! 复现与修复验收：轨迹一＝点击点在控件矩形外→路由报告 miss；轨迹二＝命中控件
//! 但下拉未展开）。
//!
//! 证据面：E-0315 事实④（`CPopupMenu` slot3 接标题按钮 0x40090064→`OpenMenu
//! 0x6f0b4020`＝写 `menu->min_width(+0x20c)=this.GetWidth()` 并 Show；选中索引
//! **变更**才发 0x40130064；命中域＝CPopupMenu 控件矩形＝标题按钮 SetAllPoints
//! ——可见蓝底 `ResolutionBackdrop` 0.256×0.053 是装饰帧非控件）；E-0337 事实①
//! ／契约 D2（`FUN_6f299570` 装填＝全表投影；`OpenMenu` 门 `!enabled ||
//! items.is_empty()`）；E-0334 事实④（项帧几何＝`CMenu::Layout`）。R160 两类
//! 失败轨迹登记＝`.zcode/plans/menu-pkg-w12-20261210.md`「未决项2」。
//!
//! 契约 R1–R4（本刀落码验收面；空表/禁用面板沿守在档契约）：
//! - R1（合法表＋Video 页）：控件矩形中心按下→`open_popup` 置位＋`pm.open`＋
//!   items=表行数；展开叠层在位（R142 读数可达面）。
//! - R2（展开后点项）：**异于当前选中**的首项按下→`ResolutionConfirmOpened`＋
//!   15s 确认弹窗开（选中未变项＝无 0x40130064＝VisualOnly，E-0315④）；确认
//!   开态下任意按下＝模态拦截。
//! - R3（取消回滚）：确认弹窗 Cancel→选中回滚 `committed_mode`（E-0315④/
//!   E-0337 E3 既有承载零改）。
//! - R4（空表与隐藏面板）：`Some(vec![])` 装填→控件命中被消费（Some）但
//!   `pm.open` 恒 false＝`open_menu` 空 items 门；tab=None 全隐→同点返 None
//!   （落常规路由域＝注册控件无 popup 名→R160 轨迹一 miss 形）。
//!
//! 默认档（无 fontraster）：全件。消费窗零 REA job、零 War3.exe。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::screenmgr::GlueMgr;
use war3::glue::widgets::{ConfirmOutcome, DisplayModeEntry};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::options_widgets::{OptionsWidgetEffect, OptionsWidgetsState};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;
use war3::render::frameui::layout_px_rects_with_widgets_xy;

mod common;
use common::sha256;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const HOST_W: f32 = 800.0;
const HOST_H: f32 = 600.0;
/// menuflow 同值（`HOST_W/0.8`）：FDF 相对值×1000=像素。
const UI_SCALE: f32 = HOST_W / 0.8;

fn host_rect() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, HOST_H, HOST_W],
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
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

fn load_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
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

fn build_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
) -> (FrameArena, war3::fdf::tree::FrameTree, FrameId) {
    let tree = compiler
        .build(builder(3).expect("builder").frame_def, dfa, faces)
        .expect("build OptionsMenu tree");
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(3, Some(&node)).expect("build_screen");
    mgr.set_screen(3, 0).expect("set_screen");
    (mgr.arena, tree, FrameId(root))
}

/// 已知注入模式表（7 行合法 GDI 形——与 `finalize_mode_table` 产物域同构；
/// R1–R4 复现向量；不含缺省偏好 (800,600,16) 组合以钉「无命中→选中 0」分支）。
fn known_table() -> Vec<DisplayModeEntry> {
    [
        (640, 480, 32, 60),
        (800, 600, 32, 60),
        (800, 600, 24, 75),
        (1024, 768, 32, 70),
        (1280, 960, 32, 60),
        (1280, 1024, 32, 85),
        (1600, 1200, 32, 60),
    ]
    .into_iter()
    .map(|(w, h, bpp, refresh)| DisplayModeEntry {
        width: w,
        height: h,
        bpp,
        refresh,
    })
    .collect()
}

/// 装配屏 3＋面板显隐（`tab`）＋已知表；返回状态体。
fn assemble_with_tab(
    host_modes: Option<Vec<DisplayModeEntry>>,
    tab: Option<u8>,
    prefs_setup: impl FnOnce(&mut RuntimePreferences),
) -> Option<(
    FrameArena,
    war3::fdf::tree::FrameTree,
    FrameId,
    OptionsWidgetsState,
)> {
    let (dfa, faces, compiler) = load_corpus()?;
    let (mut arena, tree, root) = build_screen(&compiler, &dfa, &faces);
    let resolve = |k: &str| k.to_string();
    let mut prefs = RuntimePreferences::new();
    prefs_setup(&mut prefs);
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, host_modes);
    match tab {
        Some(t) => ow.sync_panel_visibility(&mut arena, t),
        None => ow.sync_active_tab(&mut arena, None),
    }
    Some((arena, tree, root, ow))
}

fn rect_of(rects: &[(FrameId, [f32; 4])], fid: FrameId) -> Option<[f32; 4]> {
    rects.iter().find(|(f, _)| *f == fid).map(|(_, r)| *r)
}

fn center(r: [f32; 4]) -> (f32, f32) {
    ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
}

/// R1＋R2：合法表→Video 页→控件矩形中心按下→展开→异选首项按下→确认弹窗开
/// ＝R142 弹窗读数可达面（展开叠层出项矩形）。
#[test]
fn r1_r2_valid_table_click_opens_and_pick_confirms() {
    let Some((mut arena, tree, root, mut ow)) =
        assemble_with_tab(Some(known_table()), Some(1), |_| {})
    else {
        return;
    };
    let res_fid = arena
        .find_child("ResolutionMenu")
        .expect("ResolutionMenu 帧");
    // 源模式行数＝items 数（D2 全表投影）；缺省偏好 (800,600,16) 无四元组命中
    // （表内该行 bpp=32）→选中 0（D3 无近似回退）。
    let (_, _, _, res_pm) = ow
        .popups
        .get(&res_fid)
        .expect("ResolutionMenu state")
        .clone();
    assert_eq!(res_pm.items.len(), 7, "D2 全表投影 items=表行数");
    assert_eq!(ow.popup_selected("ResolutionMenu"), Some(0));

    // 点击前矩形（与产品点击路径同一求值面）。
    let ov0 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let rects0 = layout_px_rects_with_widgets_xy(
        &arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        &ov0,
    );
    let pr = rect_of(&rects0, res_fid).expect("ResolutionMenu 控件矩形（Video 页可见）");
    let (cx, cy) = center(pr);

    // R1：控件矩形中心按下＝slot3 标题按钮→OpenMenu。
    let effects = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            cx,
            cy,
            100.0,
        )
        .expect("控件内按下被 options_widgets 消费");
    assert!(
        matches!(effects[..], [OptionsWidgetEffect::VisualOnly]),
        "展开按下＝VisualOnly，实得 {effects:?}"
    );
    let (_, _, _, pm) = ow.popups.get(&res_fid).expect("state").clone();
    assert!(
        pm.open,
        "R1：open_menu 置 open（items={} 非空）",
        pm.items.len()
    );
    assert_eq!(ow.open_popup, Some(res_fid), "R1：open_popup 置位");

    // 展开叠层在位（refresh 同款叠层构建——R142 读数可达面）。
    let ov1 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let opened = ov1.open_popup.expect("R1：展开叠层在位");
    assert_eq!(opened.popup_frame, res_fid);
    assert_eq!(opened.item_px.len(), 7, "逐项矩形=7 行");

    // R2：第 2 项（表行 1 ≠ 选中 0）按下→ResolutionConfirmOpened＋确认弹窗。
    let (ix, iy) = center(opened.item_px[1]);
    let effects = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            ix,
            iy,
            101.0,
        )
        .expect("菜单项按下被消费");
    assert_eq!(
        effects,
        vec![OptionsWidgetEffect::ResolutionConfirmOpened {
            previous_mode: 0,
            pending_mode: 1
        }],
        "R2：异选点项→确认弹窗开（E-0315④ case 0xd 形）"
    );
    assert!(ow.confirm.open, "R2：15s 确认弹窗开");

    // 确认开态下任意按下＝模态拦截（Some(空)）。
    let effects = ow.handle_mouse_press_xy(
        &mut arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        ix,
        iy,
        102.0,
    );
    assert!(effects.is_some(), "确认弹窗开＝模态拦截");
}

/// R2b：点击**当前选中项**＝选中未变→无 0x40130064（E-0315④）→VisualOnly、
/// 菜单收起、确认弹窗不开。
#[test]
fn r2b_pick_same_item_is_visual_only() {
    let Some((mut arena, tree, root, mut ow)) =
        assemble_with_tab(Some(known_table()), Some(1), |_| {})
    else {
        return;
    };
    let res_fid = arena.find_child("ResolutionMenu").expect("帧");
    let ov0 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let rects0 = layout_px_rects_with_widgets_xy(
        &arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        &ov0,
    );
    let pr = rect_of(&rects0, res_fid).expect("控件矩形");
    let (cx, cy) = center(pr);
    let _ = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            cx,
            cy,
            100.0,
        )
        .expect("展开");
    let ov1 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let opened = ov1.open_popup.expect("展开叠层");
    let (ix, iy) = center(opened.item_px[0]); // 选中项 0
    let effects = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            ix,
            iy,
            101.0,
        )
        .expect("同选点项被消费");
    assert_eq!(
        effects,
        vec![OptionsWidgetEffect::VisualOnly],
        "选中未变＝无事件"
    );
    assert!(!ow.confirm.open, "确认弹窗不开");
    assert_eq!(ow.open_popup, None, "菜单已收起");
}

/// R3：确认弹窗 Cancel→选中回滚（E-0315④/E-0337 E3 既有承载）。
#[test]
fn r3_confirm_cancel_rolls_back_selection() {
    let Some((mut arena, tree, root, mut ow)) =
        assemble_with_tab(Some(known_table()), Some(1), |p| {
            // 偏好四元组命中表第 3 行 (1024,768,32,70)：选择 init=3（D3）。
            p.write_int(0, 1024);
            p.write_int(1, 768);
            p.write_int(2, 32);
            p.write_int(3, 0);
        })
    else {
        return;
    };
    assert_eq!(
        ow.popup_selected("ResolutionMenu"),
        Some(3),
        "D3 四元组命中行 3"
    );
    assert_eq!(ow.committed_mode, 3);

    let res_fid = arena.find_child("ResolutionMenu").expect("帧");
    let ov0 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let rects0 = layout_px_rects_with_widgets_xy(
        &arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        &ov0,
    );
    let pr = rect_of(&rects0, res_fid).expect("控件矩形");
    let (cx, cy) = center(pr);
    let _ = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            cx,
            cy,
            100.0,
        )
        .expect("展开");
    let ov1 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let opened = ov1.open_popup.expect("展开叠层");
    let (ix, iy) = center(opened.item_px[1]); // 表行 1 ≠ 选中 3
    let effects = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            ix,
            iy,
            101.0,
        )
        .expect("选项");
    assert_eq!(
        effects,
        vec![OptionsWidgetEffect::ResolutionConfirmOpened {
            previous_mode: 3,
            pending_mode: 1
        }]
    );
    // 取消→回滚选中 3（E3）。
    let out = ow.confirm_resolution_cancel().expect("cancel");
    assert_eq!(
        out,
        OptionsWidgetEffect::ConfirmResolved(ConfirmOutcome::Reverted { restored_mode: 3 })
    );
    assert_eq!(ow.popup_selected("ResolutionMenu"), Some(3), "回滚选中");
    assert_eq!(ow.committed_mode, 3, "回滚 committed");
    assert!(!ow.confirm.open);
}

/// R4：空表→控件命中被消费但 `pm.open` 恒 false＝`open_menu` 空 items 门
/// （E-0337 D2 结构化缺席；R160 轨迹二同形）；tab=None 全隐→同点返 None
/// （R160 轨迹一 miss 形——常规路由域无 popup 注册名）。
#[test]
fn r4_empty_table_and_hidden_panel_contract() {
    // 空表：命中消费、不展开。
    let Some((mut arena, tree, root, mut ow)) =
        assemble_with_tab(Some(Vec::new()), Some(1), |_| {})
    else {
        return;
    };
    let res_fid = arena.find_child("ResolutionMenu").expect("帧");
    let (_, _, _, pm) = ow.popups.get(&res_fid).expect("state").clone();
    assert!(pm.items.is_empty(), "空表装填＝零项");
    let ov0 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let rects0 = layout_px_rects_with_widgets_xy(
        &arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        &ov0,
    );
    let pr = rect_of(&rects0, res_fid).expect("控件矩形仍解出");
    let (cx, cy) = center(pr);
    let effects = ow
        .handle_mouse_press_xy(
            &mut arena,
            &tree,
            root,
            host_rect(),
            UiScale::uniform(UI_SCALE),
            cx,
            cy,
            100.0,
        )
        .expect("空表下控件命中仍被消费");
    assert!(matches!(effects[..], [OptionsWidgetEffect::VisualOnly]));
    assert_eq!(ow.open_popup, None, "空表：open_menu 门拒＝不展开");
    assert!(!pm.open);

    // 隐藏面板（tab=None 全隐）：同点返 None→常规路由域 miss。
    let Some((mut arena2, tree2, root2, mut ow2)) =
        assemble_with_tab(Some(known_table()), None, |_| {})
    else {
        return;
    };
    let got = ow2.handle_mouse_press_xy(
        &mut arena2,
        &tree2,
        root2,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        cx,
        cy,
        100.0,
    );
    assert!(got.is_none(), "全隐面板＝无矩形＝None（落常规路由域）");
}

/// R5：控件矩形域外（可见蓝底内）→返 None（R160 轨迹一原样——
/// `ResolutionBackdrop` 0.256×0.053 是装饰帧，控件 0.1775×0.025，E-0315 语料）。
#[test]
fn r5_outside_control_rect_falls_through() {
    let Some((mut arena, tree, root, mut ow)) =
        assemble_with_tab(Some(known_table()), Some(1), |_| {})
    else {
        return;
    };
    let res_fid = arena.find_child("ResolutionMenu").expect("帧");
    let ov0 =
        ow.build_render_overlay_xy(&arena, &tree, root, host_rect(), UiScale::uniform(UI_SCALE));
    let rects0 = layout_px_rects_with_widgets_xy(
        &arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        &ov0,
    );
    let pr = rect_of(&rects0, res_fid).expect("控件矩形");
    // 控件右沿外一点（语料蓝底半宽 0.256−0.1775 的一半 ≈ 39px 处）。
    let probe_x = pr[2] + 20.0;
    let cy = (pr[1] + pr[3]) / 2.0;
    let got = ow.handle_mouse_press_xy(
        &mut arena,
        &tree,
        root,
        host_rect(),
        UiScale::uniform(UI_SCALE),
        probe_x,
        cy,
        100.0,
    );
    assert!(got.is_none(), "控件矩形外＝None（落常规路由域）");
}
