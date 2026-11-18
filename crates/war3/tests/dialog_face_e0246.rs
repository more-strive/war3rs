//! E-0246 弹窗 UI 帧树构建消费验收（`dialog::face`——DialogWar3 单例面）。
//!
//! 真档层（缺席=skip-with-reason）：war3.mpq `UI\FrameDef\Glue\DialogWar3.fdf`
//! （E-0007 语料行 24/E-0178 装配锚）构建→8 绑定名全解析（E-0178 §A1
//! 守卫面的语料侧）→模式显隐（三 ButtonBackdrop 帧 flags_c 低 2 位）→
//! `layout_px_rects` 行走反映显隐（隐藏帧出表——E-0216 守卫位消费侧闭环）。
//! 宿主层：GlueMgr 弹窗宿主（懒建+显示期当前屏隐藏〔[0x5f] 模型〕+关闭
//! 屏恢复+staging 回投门）×MM 屏真档组合。

mod common;

use std::path::Path;

use war3::dialog::face::{DialogClosedEvent, DialogWar3Face};
use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::layout_px_rects;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档 DialogWar3 帧树（FrameDef.toc 63 项含 Glue\DialogWar3.fdf+三模板）。
fn dialog_arena() -> Option<(FrameTree, FrameArena, Dfa, ValueFaces)> {
    let game_path = Path::new(INSTALL).join("Game.dll");
    let game = std::fs::read(&game_path).ok()?;
    assert_eq!(
        hex(&common::sha256(&game)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    let pe = PeImage::parse(&game).expect("PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).ok()?;
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .ok()?;
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .ok()?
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
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler.build("DialogWar3", &dfa, &faces).expect("定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    arena.build_from_defs(&node);
    Some((tree, arena, dfa, faces))
}

/// 8 绑定名全解析+模式显隐+行走反映（真档全链）。
#[test]
fn real_dialog_war3_assemble_and_mode_visibility() {
    let Some((tree, mut arena, dfa, faces)) = dialog_arena() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    let root = arena.find_child("DialogWar3").expect("DialogWar3 根在树");
    // 8 绑定名全解析（E-0178 §A1 守卫面的语料侧：零缺失）。
    let mut face = DialogWar3Face::assemble(&arena).expect("装配（8 名全解析）");
    for slot in 0..8 {
        assert!(face.field(slot).is_some(), "槽 {slot} 绑定在案");
    }
    // 宿主 800×600（先例同款）。
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let rects_of = |arena: &FrameArena| -> Vec<war3::fdf::cframe::FrameId> {
        layout_px_rects(arena, &tree, root, host, 800.0)
            .into_iter()
            .map(|(f, _)| f)
            .collect()
    };
    // 模式 2（question）：A（OKBackdrop）隐、B/C（Yes/No Backdrop）显。
    face.show(&mut arena, 2, "继续吗？", 1, true, 0.0);
    assert_eq!(
        face.mode_template(),
        Some("ui\\widgets\\glues\\dialogbox-question.blp")
    );
    let rects = rects_of(&arena);
    let okb = arena.find_child("DialogButtonOKBackdrop").unwrap();
    let yesb = arena.find_child("DialogButtonYesBackdrop").unwrap();
    let nob = arena.find_child("DialogButtonNoBackdrop").unwrap();
    assert!(!rects.contains(&okb), "模式 2：OKBackdrop 出行走（隐藏）");
    assert!(rects.contains(&yesb), "模式 2：YesBackdrop 在行走（显示）");
    assert!(rects.contains(&nob), "模式 2：NoBackdrop 在行走（显示）");
    // 模式 0（message）：反向。
    face.show(&mut arena, 0, "消息", 0, true, 0.0);
    assert_eq!(
        face.mode_template(),
        Some("ui\\widgets\\glues\\dialogbox-message.blp")
    );
    let rects = rects_of(&arena);
    assert!(rects.contains(&okb), "模式 0：OKBackdrop 在行走（显示）");
    assert!(!rects.contains(&yesb), "模式 0：YesBackdrop 出行走（隐藏）");
    // 模态谓词（模式 3=error 复用模板）。
    face.show(&mut arena, 3, "错误", 5, true, 0.0);
    assert_eq!(
        face.mode_template(),
        Some("ui\\widgets\\glues\\dialogbox-error.blp")
    );
    assert!(face.is_modal(0));
    // 关闭回投：staging 键 0x40090064；kind=显示期保存令牌（[0x5d]=5）、
    // payload=关闭位 ECX（E-0272 刀三——两域分离承载）。
    let ev = face.close(7, 1).expect("回投");
    assert_eq!(
        ev,
        DialogClosedEvent {
            kind: 5,
            payload: 7,
            event_key: 0x4009_0064
        }
    );
    let _ = (&dfa, &faces);
}

/// 宿主层：GlueMgr 弹窗宿主接线（懒建→显示〔当前屏隐藏+[0x5f]〕→重复显
/// 示拒→关闭〔屏恢复+staging 回投〕→再关闭 None）×真档 MM 组合。
#[test]
fn host_show_close_with_screen_restore() {
    let Some(game) = std::fs::read(Path::new(INSTALL).join("Game.dll")).ok() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    let pe = PeImage::parse(&game).expect("PE 解析");
    use war3::fdf::cframe::def_node_from_tree;
    use war3::fdf::dfa::Dfa;
    use war3::fdf::tree::Definitions;
    use war3::fdf::value::ValueFaces;
    use war3::glue::screenmgr::{ExtEvent, GlueMgr};
    use war3::mpq::{crypt::CryptTable, Archive};
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("TOC");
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
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    // MM 屏（当前屏）+DialogWar3 单例（懒建输入=定义树投影）。
    let mm_name = war3::glue::pageface::page(2)
        .map(|p| p.fdf().to_owned())
        .expect("MM 页登记");
    let mm_tree = compiler.build(&mm_name, &dfa, &faces).expect("MM 定义树");
    let mm_node = def_node_from_tree(&mm_tree, mm_tree.root());
    let dlg_tree = compiler
        .build("DialogWar3", &dfa, &faces)
        .expect("对话框定义树");
    let dlg_node = def_node_from_tree(&dlg_tree, dlg_tree.root());

    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    mgr.build_screen(2, Some(&mm_node))
        .expect("MM 构建（含槽55 绑定）");
    mgr.switch_screen(2).expect("入场 MM");
    mgr.build_war3_dialog(&dlg_node)
        .expect("单例懒建（8 查名+守卫）");
    let mm_root = mgr.screen(2).expect("屏对象").frame;
    assert_eq!(mgr.arena.body(mm_root).visible_gate_bits(), 0, "入场可见");

    // 显示：MM 隐藏（[0x5f] 模型）+DialogShown 落档。
    assert!(
        mgr.show_war3_dialog(2, "继续吗？", 5, Some(2), 0.0),
        "显示成功（callback=MM——显示期钉定）"
    );
    assert_ne!(mgr.arena.body(mm_root).visible_gate_bits(), 0, "当前屏隐藏");
    assert!(mgr.dialog_screen_hidden, "[0x5f] 记录位");
    assert!(mgr.war3_dialog.as_ref().expect("单例").is_visible());
    assert!(
        mgr.log.iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::Ext(ExtEvent::DialogShown {
                mode: 2,
                kind: 5,
                screen_hidden: true,
                callback: Some(2)
            })
        )),
        "DialogShown 落档"
    );
    // 重复显示=拒（可见门）。
    assert!(!mgr.show_war3_dialog(0, "x", 0, Some(2), 0.0), "重复显示拒");

    // 关闭：屏恢复（先于回投）+staging 回投（kind=[0x5d] 令牌 5、payload=ECX 9）
    // +callback 屏取回（显示期钉定值）+DialogClosed 落档。
    let (ev, callback) = mgr.close_war3_dialog(9, 1);
    let ev = ev.expect("staging 回投（callback∧flag≠0）");
    assert_eq!(callback, Some(2), "callback 屏=显示期钉定");
    assert_eq!(ev.kind, 5);
    assert_eq!(ev.payload, 9);
    assert_eq!(ev.event_key, 0x4009_0064);
    assert_eq!(mgr.arena.body(mm_root).visible_gate_bits(), 0, "屏恢复");
    assert!(!mgr.dialog_screen_hidden);
    assert!(
        mgr.log.iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::Ext(ExtEvent::DialogClosed {
                kind: 5,
                payload: 9,
                replayed: true
            })
        )),
        "DialogClosed 落档"
    );
    // 未显示再关=None（二次关闭=可见门拒——一次关闭恰一次回投）。
    assert!(mgr.close_war3_dialog(5, 1).0.is_none());
}
