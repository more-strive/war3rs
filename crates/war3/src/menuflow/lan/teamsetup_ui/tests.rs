//! 内嵌 `CMenu` 弹窗合成发射结构测（库内测——`composite_teamsetup` 为 `pub(in crate::menuflow)`；
//! 2026-12-14 用户报障「下拉的 options 不对」修复窗）。
//!
//! 断言面（期望值＝语料模板属性×`backdrop_border_pieces_xy` 证据式现场重算，不取实现输出）：
//! - 背板＝`StandardPopupMenuMenuBackdropTemplate`（INHERITS `StandardBorderedButtonBackdropTemplate`：
//!   平铺背景 `GlueScreen-Button1-BackdropBackground.blp`／`BackdropBackgroundSize 0.032`／
//!   `BackdropBackgroundInsets 0.004`／`BackdropCornerSize 0.016`／`BackdropEdgeFile`
//!   `GlueScreen-Button1-BorderedBackdropBorder.blp`）——1 背景片＋八边片（T·B 90° 旋 UV）；
//! - 悬停高亮＝仅文字色通道（项 `+0x240/+0x244` 子件色恒 0 ⇒ 无悬停条，E-0334 事实④/C11）；
//! - 项文字：rest 白／悬停项＝`MenuTextHighlightColor`（`0.99 0.827 0.0705 1.0`⇒`0xFFFCD211`）；
//! - 层序：弹窗背板在全部行绘制之后、项文字之前（置顶层）。
//! - `CTeamColorMenu` 族背板＝`TeamColorMenuBackdrop`（同模板）。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::*;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};

const BG_SUFFIX: &str = "GlueScreen-Button1-BackdropBackground.blp";
const EDGE_SUFFIX: &str = "GlueScreen-Button1-BorderedBackdropBorder.blp";

fn read_mpq(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> std::io::Result<Vec<u8>> {
    let fid = match chain.open_file(name.as_bytes(), 0, gamedir) {
        Ok(crate::mpq::chain::OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        }) => fid,
        _ => return Err(std::io::Error::new(std::io::ErrorKind::NotFound, name)),
    };
    let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
    let mut buf = vec![0u8; size];
    let mut done = 0;
    while done < size {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .unwrap();
        if n == 0 {
            break;
        }
        done += n;
    }
    Ok(buf)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn rect_near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b.iter()).all(|(x, y)| near(*x, *y))
}

fn tex_index(list: &DrawList, suffix: &str) -> Option<usize> {
    list.textures.iter().position(|t| t.ends_with(suffix))
}

/// 在绘制表中核出弹窗背板九片（1 背景片＋八边片），返回背景片下标。
fn assert_backdrop(list: &DrawList, menu_px: [f32; 4]) -> usize {
    let bg_idx = tex_index(list, BG_SUFFIX).expect("背板背景贴图应在位");
    let edge_idx = tex_index(list, EDGE_SUFFIX).expect("背板边贴图应在位");
    assert_ne!(bg_idx, edge_idx);
    // 模板：CornerSize 0.016／BackgroundSize 0.032／Insets 0.004（UI 域×定标 1000）。
    let corner_px = 0.016 * 1000.0;
    let inset_px = 0.004 * 1000.0;
    let tile_px = 0.032 * 1000.0;
    let bg_dst = [
        menu_px[0] + inset_px,
        menu_px[1] + inset_px,
        menu_px[2] - inset_px,
        menu_px[3] - inset_px,
    ];
    let bg_uv = [
        0.0,
        0.0,
        (menu_px[2] - menu_px[0]) / tile_px,
        (menu_px[3] - menu_px[1]) / tile_px,
    ];
    let bg_hits: Vec<usize> = list
        .quads
        .iter()
        .enumerate()
        .filter(|(_, q)| q.texture == bg_idx as u32 && rect_near(q.dst, bg_dst))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        bg_hits.len(),
        1,
        "弹窗背景片应恰一片（平铺 UV、Insets 内缩）"
    );
    let bg = &list.quads[bg_hits[0]];
    assert!(
        rect_near(bg.uv, bg_uv),
        "背景片平铺 UV {:?}≠{bg_uv:?}",
        bg.uv
    );
    assert!(bg.color.iter().zip([1.0f32; 4]).all(|(a, b)| near(*a, b)));

    let pieces = crate::render::frameui::backdrop_border_pieces_xy(
        menu_px, corner_px, corner_px, true, false,
    );
    for piece in &pieces {
        let hits: Vec<&DrawQuad> = list
            .quads
            .iter()
            .filter(|q| q.texture == edge_idx as u32 && rect_near(q.dst, piece.dst))
            .collect();
        assert_eq!(
            hits.len(),
            1,
            "边片 {:?} 应恰一片 {:?}",
            piece.piece,
            piece.dst
        );
        assert!(rect_near(hits[0].uv, piece.uv), "边片 {:?} UV", piece.piece);
        // T·B 90° 旋转 UV（`uv_corners` 在位）；其余片无四角 UV。
        assert_eq!(
            hits[0].uv_corners.is_some(),
            piece.uv_corners.is_some(),
            "边片 {:?} uv_corners 在位性",
            piece.piece
        );
        if let (Some(a), Some(b)) = (hits[0].uv_corners, piece.uv_corners) {
            for pa in a.iter().zip(b.iter()) {
                assert!(near(pa.0[0], pa.1[0]) && near(pa.0[1], pa.1[1]));
            }
        }
    }
    bg_hits[0]
}

/// 装配真语料夹具（字体＋FDF 编译器＋屏 11 `TeamSetupContainer` 矩形）。
struct Scene {
    chain: ArchiveChain,
    gamedir: PathBuf,
    font: FontFace,
    game: FrameTree,
    game_arena: FrameArena,
    game_root: FrameId,
    ts_px: [f32; 4],
    chat: crate::menuflow::lan::LanChatroomState,
}

fn open_scene() -> Option<Scene> {
    let root = Path::new(CORPUS);
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP: 语料根缺席 ({CORPUS})");
        return None;
    }
    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = crate::loader::installroot::open_install_root_default(&gamedir_str, &mut chain)
        .expect("打开安装根");
    let gamedir = PathBuf::from(opened.root.base());
    let font = {
        let mut read = |name: &str| read_mpq(&mut chain, &gamedir, name);
        crate::menuflow::assemble::font::assemble_font_reads(&mut read).expect("font")
    };
    let toc = String::from_utf8_lossy(
        &read_mpq(&mut chain, &gamedir, "UI\\FrameDef\\FrameDef.toc").unwrap(),
    )
    .into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = crate::fdf::tree::Definitions::load(paths, |p| read_mpq(&mut chain, &gamedir, p))
        .expect("FDF");
    let compiler = defs.compiler().expect("compiler");
    let game_dll = std::fs::read(gamedir.join("Game.dll")).unwrap();
    let pe = crate::pe::PeImage::parse(&game_dll).unwrap();
    let dfa = crate::fdf::dfa::Dfa::from_pe(&pe).unwrap();
    let faces = crate::fdf::value::ValueFaces::from_pe(&pe).unwrap();
    let game = compiler
        .build("GameChatroom", &dfa, &faces)
        .expect("GameChatroom");
    let game_def = def_node_from_tree(&game, game.root());
    let mut game_arena = FrameArena::new();
    let game_root = game_arena.build_from_defs(&game_def);
    let strings = compiler.strings().expect("串域");
    let resolve = |k: &str| {
        strings
            .resolve(k)
            .map(str::to_string)
            .unwrap_or_else(|_| k.to_string())
    };
    let mut chat = crate::menuflow::lan::LanChatroomState::default();
    chat.teamsetup_ui = TeamSetupUiState::build(&compiler, &dfa, &faces, &resolve);
    assert!(chat.teamsetup_ui.template.is_some());
    assert!(
        chat.teamsetup_ui.teamcolor_menu.is_some(),
        "TeamColorMenu 模板须编译"
    );
    chat.open_hosted("%s's Game", "玩家测试", None, None, 0x648, 1, 8);
    chat.slots[1].slot_status = 0;
    let ov = WidgetRenderOverlay::default();
    let rects = layout_px_rects_with_widgets_xy(
        &game_arena,
        &game,
        game_root,
        HOST,
        UiScale::from_host(&HOST),
        &ov,
    );
    let ts_px = rects
        .iter()
        .find_map(|&(fid, r)| {
            (game_arena.body(fid).fdf_name.as_deref() == Some("TeamSetupContainer")).then_some(r)
        })
        .expect("TeamSetupContainer");
    Some(Scene {
        chain,
        gamedir,
        font,
        game,
        game_arena,
        game_root,
        ts_px,
        chat,
    })
}

/// 点击宿主像素坐标并返回展开弹窗的下标（`active_popup` 在位）。
fn press(scene: &mut Scene, x: f32, y: f32) {
    let (handled, mut_kind) = scene.chat.handle_mouse_press_ex(
        &scene.game_arena,
        &scene.game,
        scene.game_root,
        HOST,
        1000.0,
        x,
        y,
    );
    assert!(handled);
    assert_eq!(mut_kind, Some(SlotMutation::VisualOnly));
    assert!(
        scene.chat.teamsetup_ui.active_popup.is_some(),
        "点击应展开弹窗"
    );
}

fn composite(scene: &mut Scene) -> (crate::menuflow::runtime::FrameVisual, [f32; 4]) {
    let ui = &scene.chat.teamsetup_ui;
    let menu_px = ui.active_popup.as_ref().expect("弹窗应展开").menu_px;
    let names: BTreeMap<u8, String> = BTreeMap::new();
    let mut cache: HashMap<String, TexturePayload> = HashMap::new();
    let mut frame = crate::menuflow::runtime::FrameVisual::default();
    let rows = composite_teamsetup(
        ui,
        &scene.chat.slots,
        scene.ts_px,
        HOST,
        true,
        1,
        "玩家测试",
        &names,
        scene.chat.adv_flags,
        scene.chat.map_lobby_meta.as_ref(),
        &mut cache,
        &mut scene.chain,
        &scene.gamedir,
        Some(&scene.font),
        None,
        &mut frame,
    );
    assert_eq!(rows, 2);
    (frame, menu_px)
}

/// 内嵌 `CMenu` 族（NameMenu 5 项）：背板九片＝模板证据式；无悬停条；项文字白／悬停金；置顶层序。
#[test]
fn cmenu_popup_backdrop_pieces_and_item_text_colours() {
    let Some(mut scene) = open_scene() else {
        return;
    };
    let rows = compute_teamsetup_layout_xy(
        scene.ts_px,
        UiScale::from_host(&HOST),
        &scene.chat.slots,
        None,
        &scene.chat.teamsetup_ui.strings,
    );
    let row1 = rows.rows[1].rect_px;
    // NameMenu＝行内首个下拉钮（宽 0.178125，左沿贴 DownloadValue 右沿 +0.0035）。
    let name_btn = control_rect(
        scene.chat.teamsetup_ui.template.as_ref().unwrap(),
        row1,
        "NameMenu",
    );
    press(
        &mut scene,
        (name_btn[0] + name_btn[2]) * 0.5,
        (name_btn[1] + name_btn[3]) * 0.5,
    );
    let (popup_menu, item_pxs, labels_n) = {
        let p = scene.chat.teamsetup_ui.active_popup.as_mut().unwrap();
        assert!(matches!(p.face, PopupFace::CMenu(_)));
        assert_eq!(p.kind, SlotPopupKind::Name);
        p.hover_idx = Some(3);
        (p.menu_px, p.item_pxs.clone(), p.labels.len())
    };
    let (frame, menu_px) = composite(&mut scene);
    assert_eq!(menu_px, popup_menu);
    let list = &frame.list;

    // 1. 背板九片。
    let bg_at = assert_backdrop(list, menu_px);

    // 2. 无悬停条：无实心白 quad 落在任何条目矩形上（子件色恒 0）。
    if let Some(solid) = tex_index(list, crate::render::frameui::SOLID_WHITE_TEX_KEY) {
        for q in &list.quads {
            if q.texture == solid as u32 {
                for ir in &item_pxs {
                    assert!(!rect_near(q.dst, *ir), "CMenu 族不得发悬停条 {:?}", q.dst);
                }
            }
        }
    }
    // 负钉：旧手搓承载（整贴拉伸背景 alpha 0.96）不再出现。
    assert!(!list.quads.iter().any(|q| {
        near(q.color[3], 0.96) && q.dst[0] >= popup_menu[0] - 1.0 && q.dst[0] <= popup_menu[2] + 1.0
    }));

    // 3. 项文字：atlas 页 quad；条目 3 悬停＝高亮色，其余白。
    let page_idxs: Vec<usize> = list
        .textures
        .iter()
        .enumerate()
        .filter(|(_, t)| t.starts_with("atlas://teamsetup/popup/page"))
        .map(|(i, _)| i)
        .collect();
    assert!(!page_idxs.is_empty(), "弹窗项文字应出字");
    let mut per_item = vec![0usize; labels_n];
    let mut first_glyph = usize::MAX;
    for (i, q) in list.quads.iter().enumerate() {
        if !page_idxs.contains(&(q.texture as usize)) {
            continue;
        }
        let cy = (q.dst[1] + q.dst[3]) * 0.5;
        let cx = (q.dst[0] + q.dst[2]) * 0.5;
        let Some(item) = item_pxs.iter().position(|r| {
            cy >= r[1] - 0.5 && cy <= r[3] + 0.5 && cx >= r[0] - 0.5 && cx <= r[2] + 0.5
        }) else {
            panic!("弹窗字形应落在某条目矩形内 {:?}", q.dst);
        };
        per_item[item] += 1;
        first_glyph = first_glyph.min(i);
        let want = if item == 3 {
            [
                0xFC as f32 / 255.0,
                0xD2 as f32 / 255.0,
                0x11 as f32 / 255.0,
                1.0,
            ]
        } else {
            [1.0; 4]
        };
        for (a, b) in q.color.iter().zip(want.iter()) {
            assert!(
                (a - b).abs() < 1e-4,
                "条目 {item} 文字色 {:?}≠{want:?}",
                q.color
            );
        }
    }
    assert!(per_item.iter().all(|&n| n > 0), "五项均应出字 {per_item:?}");

    // 4. 层序：背景片起至表尾全部落在弹窗矩形内（背景 1＋边 8＋字形）＝弹窗置顶层，
    //    全部行绘制（可与弹窗共用同两张背板贴图）在其前。
    assert!(first_glyph > bg_at);
    for (i, q) in list.quads.iter().enumerate().skip(bg_at) {
        assert!(
            q.dst[0] >= popup_menu[0] - 1e-3
                && q.dst[1] >= popup_menu[1] - 1e-3
                && q.dst[2] <= popup_menu[2] + 1e-3
                && q.dst[3] <= popup_menu[3] + 1e-3,
            "下标 {i} 应属弹窗置顶层 {:?}∉{:?}",
            q.dst,
            popup_menu
        );
    }
}

/// `CTeamColorMenu` 族（TeamButton）：背板＝`TeamColorMenuBackdrop`（同模板九片）。
#[test]
fn teamcolor_popup_backdrop_uses_teamcolor_menu_face() {
    let Some(mut scene) = open_scene() else {
        return;
    };
    let rows = compute_teamsetup_layout_xy(
        scene.ts_px,
        UiScale::from_host(&HOST),
        &scene.chat.slots,
        None,
        &scene.chat.teamsetup_ui.strings,
    );
    let row0 = rows.rows[0].rect_px;
    let team_btn = control_rect(
        scene.chat.teamsetup_ui.template.as_ref().unwrap(),
        row0,
        "TeamButton",
    );
    press(
        &mut scene,
        (team_btn[0] + team_btn[2]) * 0.5,
        (team_btn[1] + team_btn[3]) * 0.5,
    );
    assert!(matches!(
        scene.chat.teamsetup_ui.active_popup.as_ref().unwrap().face,
        PopupFace::TeamColor(_)
    ));
    let (frame, menu_px) = composite(&mut scene);
    assert_backdrop(&frame.list, menu_px);
}

/// `PlayerSlot` 模板子帧在宿主像素空间的矩形（`row`＝行矩形，`name`＝控件帧名）。
fn control_rect(template: &FrameTree, row: [f32; 4], name: &str) -> [f32; 4] {
    let p_def = def_node_from_tree(template, template.root());
    let mut p_arena = FrameArena::new();
    let p_root = p_arena.build_from_defs(&p_def);
    let ov = WidgetRenderOverlay::default();
    let p_rects = layout_px_rects_with_widgets_xy(
        &p_arena,
        template,
        p_root,
        SubScreenInstance::root_rect(row, HOST),
        UiScale::from_host(&HOST),
        &ov,
    );
    let r = p_rects
        .iter()
        .find_map(|&(fid, r)| (p_arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
        .unwrap_or_else(|| panic!("PlayerSlot 应含 {name}"));
    [row[0] + r[0], row[1] + r[1], row[0] + r[2], row[1] + r[3]]
}

/// `FUN_6f29eac0` 翻向门比较域（E-0321 增补 Q3）：`btn.bottom−popup_h>0`〔y-up，原点＝屏底〕
/// ⇒ 向下弹出；否则向上翻折。px-down 等价形＝按钮底沿+menu_h ≤ host 高。
/// `LayoutRect.c=[下,左,上,右]`：HOST=[0,0,600,800]＝宽 800×高 600（R393 勘正回退——
/// R392 曾误读 c 约定把比较域改成 c[3]＝右沿＝宽度域，本测按正确域重钉）。
#[test]
fn teamcolor_popup_flip_gate_downward_fits_host_height() {
    let Some(scene) = open_scene() else {
        return;
    };
    let ui_scale = UiScale::from_host(&HOST);
    // 双队 meta：菜单 2 项（无观战项，adv_flags=0x648 无观察者位）≈59.3px 高。
    let meta = crate::glue::mapinfo::MapLobbyMeta {
        is_custom_forces: false,
        fixed_player_settings: false,
        force_names: Vec::new(),
        initial_slots: Vec::new(),
        slot_fixed_player: Vec::new(),
        team_count: 2,
    };
    // 向下支：按钮底沿 530（530+menu_h≈589.3 ≤ host 高 600）＝菜单顶沿贴按钮底沿。
    let down = super::popup::build_popup(
        0,
        SlotPopupKind::Team,
        [100.0, 500.0, 150.0, 530.0],
        ui_scale,
        (HOST.c[2] - HOST.c[0]).max(1.0),
        8,
        0x648,
        Some(&meta),
        &scene.chat.teamsetup_ui.strings,
        &scene.chat.slots[0],
        None,
    );
    assert!(
        (down.menu_px[1] - 530.0).abs() < 1e-3,
        "向下支＝菜单顶沿贴按钮底沿 menu={:?}",
        down.menu_px
    );
    // 向上支：按钮底沿 590（590+menu_h≈649.3 > 600）＝菜单底沿贴按钮顶沿 560。
    let up = super::popup::build_popup(
        0,
        SlotPopupKind::Team,
        [100.0, 560.0, 150.0, 590.0],
        ui_scale,
        (HOST.c[2] - HOST.c[0]).max(1.0),
        8,
        0x648,
        Some(&meta),
        &scene.chat.teamsetup_ui.strings,
        &scene.chat.slots[0],
        None,
    );
    assert!(
        (up.menu_px[3] - 560.0).abs() < 1e-3,
        "向上支＝菜单底沿贴按钮顶沿 menu={:?}",
        up.menu_px
    );
    assert!(up.menu_px[1] < 560.0, "菜单整体在按钮上方");
}

use crate::glue::teamsetup::TEAMSETUP_HEADER_HIGHLIGHT_ARGB;

/// 势力标题悬停色/影偏 composite 对拍（E-0287 增补 L 事实㊿＋增补 P 定谳②；TEAMHDR-W
/// R430）：非悬停＝主色金 `0xfffed312`＋影色黑 `0xff000000`（影 quad=主 quad 平移
/// `(+1,+1)`px＝影偏 (+0.001,−0.001)×定标 1000 半元舍入〔E-0234① 单源换算〕）；悬停标题＝高亮白
/// `0xffffffff`、其余标题仍金（slot66 态门 0x200 HIGHLIGHTONMOUSEOVER ∧ 域A 0x10）。
#[test]
fn teamsetup_header_hover_colors_and_shadow_e0287p() {
    let Some(mut scene) = open_scene() else {
        return;
    };
    scene.chat.map_lobby_meta = Some(crate::glue::mapinfo::MapLobbyMeta {
        is_custom_forces: true,
        fixed_player_settings: false,
        force_names: vec!["近卫军团".to_string(), "天灾军团".to_string()],
        initial_slots: scene.chat.slots.clone(),
        slot_fixed_player: vec![false; scene.chat.slots.len()],
        team_count: 2,
    });
    let ui_scale = UiScale::from_host(&HOST);
    let layout = compute_teamsetup_layout_xy(
        scene.ts_px,
        ui_scale,
        &scene.chat.slots,
        scene.chat.map_lobby_meta.as_ref(),
        &scene.chat.teamsetup_ui.strings,
    );
    assert_eq!(layout.headers.len(), 2, "双势力标题");
    let hdr0 = layout.headers[0].rect_px;
    let hdr1 = layout.headers[1].rect_px;

    let gold = argb_to_rgba_f32(TEAMSETUP_HEADER_COLOR_ARGB);
    let white = argb_to_rgba_f32(TEAMSETUP_HEADER_HIGHLIGHT_ARGB);
    let black = [0.0f32, 0.0, 0.0, 1.0];

    // 合成并收集标题字形页 quad（`atlas://teamsetup/hdr/*`＝composite 步骤 2 专用键）。
    let render = |scene: &mut Scene| -> Vec<DrawQuad> {
        let ui = &scene.chat.teamsetup_ui;
        let names: BTreeMap<u8, String> = BTreeMap::new();
        let mut cache: HashMap<String, TexturePayload> = HashMap::new();
        let mut frame = crate::menuflow::runtime::FrameVisual::default();
        composite_teamsetup(
            ui,
            &scene.chat.slots,
            scene.ts_px,
            HOST,
            true,
            1,
            "玩家测试",
            &names,
            scene.chat.adv_flags,
            scene.chat.map_lobby_meta.as_ref(),
            &mut cache,
            &mut scene.chain,
            &scene.gamedir,
            Some(&scene.font),
            None,
            &mut frame,
        );
        let tex = frame
            .list
            .textures
            .iter()
            .position(|t| t.starts_with("atlas://teamsetup/hdr/"))
            .expect("标题字形页应在位") as u32;
        frame
            .list
            .quads
            .iter()
            .filter(|q| q.texture == tex)
            .copied()
            .collect()
    };

    // 非悬停：双标题主色金＋影黑；影 quad＝某主 quad 平移 (+1,+1)px（容差 1e-3）。
    let quads = render(&mut scene);
    assert!(!quads.is_empty(), "标题字形 quad 应非空");
    let mains: Vec<&DrawQuad> = quads.iter().filter(|q| q.color == gold).collect();
    let shadows: Vec<&DrawQuad> = quads.iter().filter(|q| q.color == black).collect();
    assert!(!mains.is_empty(), "主色金 quad 应在位");
    assert!(!shadows.is_empty(), "影色黑 quad 应在位");
    assert!(
        quads
            .iter()
            .all(|q| q.color == gold || q.color == white || q.color == black),
        "标题页 quad 色域＝{{金,白,影黑}}"
    );
    let gold_origins: Vec<[f32; 2]> = mains.iter().map(|q| [q.dst[0], q.dst[1]]).collect();
    for s in &shadows {
        let hit = gold_origins
            .iter()
            .any(|g| (s.dst[0] - g[0] - 1.0).abs() < 1e-3 && (s.dst[1] - g[1] - 1.0).abs() < 1e-3);
        assert!(hit, "影 quad {:?} 应为主 quad +(+1,+1)px 平移副本", s.dst);
    }
    // 主色金分布：标题 0 与标题 1 矩形内各有字形（双标题均金）。
    for (i, hdr) in [hdr0, hdr1].iter().enumerate() {
        assert!(
            mains
                .iter()
                .any(|q| { q.dst[1] >= hdr[1] - 2.0 && q.dst[3] <= hdr[3] + 2.0 }),
            "标题{i} 主色金应在位"
        );
    }

    // 悬停标题 0：白取代金（slot66 真支高亮色），标题 1 仍金。
    scene.chat.teamsetup_ui.hovered_header = Some(0);
    let quads = render(&mut scene);
    let in_h0 = |q: &DrawQuad| q.dst[1] >= hdr0[1] - 2.0 && q.dst[3] <= hdr0[3] + 2.0;
    let in_h1 = |q: &DrawQuad| q.dst[1] >= hdr1[1] - 2.0 && q.dst[3] <= hdr1[3] + 2.0;
    assert!(
        quads.iter().any(|q| q.color == white && in_h0(q)),
        "悬停标题 0＝高亮白应在位"
    );
    assert!(
        !quads.iter().any(|q| q.color == gold && in_h0(q)),
        "悬停标题 0 不再金色"
    );
    assert!(
        quads.iter().any(|q| q.color == gold && in_h1(q)),
        "非悬停标题 1 仍金色"
    );
    assert!(
        quads.iter().any(|q| q.color == black),
        "影色不随悬停变化（E-0287 事实㊿ 影色 0xff000000 恒黑）"
    );
}

#[test]
fn small_lobby_keeps_player_slots_and_team_headers_scaled() {
    let Some(scene) = open_scene() else {
        return;
    };
    let meta = crate::glue::mapinfo::MapLobbyMeta {
        is_custom_forces: true,
        fixed_player_settings: false,
        force_names: vec!["Team 1".into(), "Team 2".into()],
        initial_slots: scene.chat.slots.clone(),
        slot_fixed_player: vec![false; scene.chat.slots.len()],
        team_count: 2,
    };
    let layout = |ratio: f32| {
        compute_teamsetup_layout_xy(
            scene.ts_px.map(|v| v * ratio),
            UiScale::from_size(800.0 * ratio, 600.0 * ratio),
            &scene.chat.slots,
            Some(&meta),
            &scene.chat.teamsetup_ui.strings,
        )
    };
    let base = layout(1.0);
    let small = layout(0.6);
    assert!(!base.rows.is_empty() && !base.headers.is_empty());
    assert_eq!(small.rows.len(), base.rows.len());
    assert_eq!(small.headers.len(), base.headers.len());
    for (large, small) in base.rows.iter().zip(&small.rows) {
        assert!(rect_near(large.rect_px.map(|v| v * 0.6), small.rect_px));
    }
    for (large, small) in base.headers.iter().zip(&small.headers) {
        assert!(rect_near(large.rect_px.map(|v| v * 0.6), small.rect_px));
    }
}

/// 势力标题影色不受 `|c` 色码污染（2026-12-18 用户报障「重影文字」回归钉；DotA 真语料
/// w3i 势力名 `"|c00ff0303The Sentinel|r"`／`"|c0020c000The Scourge|r"`，解析档
/// .local/creategame-parity-20261206/dota-w3i.txt）：主 pass 逐字形取色码色（红/绿），
/// 影拷贝＝E-0234① 单源 shadow_quads_e0234 强制影色黑——影 quad 恒黑、与主 quad
/// 一一平移对、页内色域恰 {色码色, 黑}。
#[test]
fn teamsetup_header_shadow_color_ignores_markup_codes() {
    let Some(mut scene) = open_scene() else {
        return;
    };
    scene.chat.map_lobby_meta = Some(crate::glue::mapinfo::MapLobbyMeta {
        is_custom_forces: true,
        fixed_player_settings: false,
        force_names: vec![
            "|c00ff0303The Sentinel|r".to_string(),
            "|c0020c000The Scourge|r".to_string(),
        ],
        initial_slots: scene.chat.slots.clone(),
        slot_fixed_player: vec![false; scene.chat.slots.len()],
        team_count: 2,
    });
    let ui_scale = UiScale::from_host(&HOST);
    let layout = compute_teamsetup_layout_xy(
        scene.ts_px,
        ui_scale,
        &scene.chat.slots,
        scene.chat.map_lobby_meta.as_ref(),
        &scene.chat.teamsetup_ui.strings,
    );
    assert!(layout.headers.len() >= 1, "双势力标题");
    let black = argb_to_rgba_f32(crate::glue::teamsetup::TEAMSETUP_HEADER_SHADOW_ARGB);
    let sentinel_red = argb_to_rgba_f32(0xffff_0303);
    let scourge_green = argb_to_rgba_f32(0xff20_c000);
    let mut cache: HashMap<String, TexturePayload> = HashMap::new();
    let mut frame = crate::menuflow::runtime::FrameVisual::default();
    let names: BTreeMap<u8, String> = BTreeMap::new();
    composite_teamsetup(
        &scene.chat.teamsetup_ui,
        &scene.chat.slots,
        scene.ts_px,
        HOST,
        true,
        1,
        "玩家测试",
        &names,
        scene.chat.adv_flags,
        scene.chat.map_lobby_meta.as_ref(),
        &mut cache,
        &mut scene.chain,
        &scene.gamedir,
        Some(&scene.font),
        None,
        &mut frame,
    );
    let tex = frame
        .list
        .textures
        .iter()
        .position(|t| t.starts_with("atlas://teamsetup/hdr/"))
        .expect("标题字形页应在位") as u32;
    let quads: Vec<DrawQuad> = frame
        .list
        .quads
        .iter()
        .filter(|q| q.texture == tex)
        .copied()
        .collect();
    assert!(!quads.is_empty(), "标题字形 quad 应非空");
    let mains: Vec<&DrawQuad> = quads
        .iter()
        .filter(|q| q.color == sentinel_red || q.color == scourge_green)
        .collect();
    let shadows: Vec<&DrawQuad> = quads.iter().filter(|q| q.color == black).collect();
    assert!(
        !mains.is_empty(),
        "色码主色（红/绿）字形应在位——色码被 markup 消费"
    );
    assert!(!shadows.is_empty(), "影色黑 quad 应在位");
    assert_eq!(
        shadows.len(),
        mains.len(),
        "影拷贝与主字形一一对应（每字形一影）"
    );
    // 色＝位置双闸：影 quad＝某主 quad 平移 (+dx,+dy)（scale 1000 半元舍入＝(+1,+1)），
    // 且页内不得出现其它色（重影缺陷形＝影位出现色码色）。
    for s in &shadows {
        let hit = mains.iter().any(|m| {
            (s.dst[0] - m.dst[0] - 1.0).abs() < 1e-3 && (s.dst[1] - m.dst[1] - 1.0).abs() < 1e-3
        });
        assert!(hit, "影 quad {:?} 应为某主 quad 的 (+1,+1) 平移", s.dst);
    }
    assert!(
        quads
            .iter()
            .all(|q| q.color == sentinel_red || q.color == scourge_green || q.color == black),
        "标题页色域＝{{色码红, 色码绿, 影黑}}——影位不得出现色码色（重影缺陷形）"
    );
}
