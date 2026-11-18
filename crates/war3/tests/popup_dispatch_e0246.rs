//! E-0246 回投路径与请求面接线消费验收（弹窗 UI 让面后的互补刀）。
//!
//! 范围（撞面让面记录：DialogWar3 UI 运行面=他窗 `dialog::face`
//! 〔06df993c/1f09a83e〕——本套件只验**互补面**）：
//! 1. 请求面 `display` 三态（E-0246 事实④：DialogChain/TextOnly/Unverified
//!    经 `GlueMgr::request_popup` 落 [`ExtEvent::PopupRequested`]）；
//! 2. 回投路径两跳（`popupface::response_site_at`→`response_dispatch`
//!    ——kind 站点约定令牌判别器；他窗明示沿留「回投→屏槽3 evtrt 直连」
//!    的前置原语面）；
//! 3. pageflow 弹窗台账（`DialogUiRecord` 生命周期重放 ×宿主方法真档组合）；
//! 4. DialogWar3.fdf 档位钉值（本窗侦查定案：基档==生效档——war3.mpq 与
//!    War3Patch.mpq 同哈希 b036b6b6…〔E-0007 行24 登记值〕；war3x/
//!    War3xLocal 不含——E-0243 事实④「War3Patch 副本逐字节一致」族同形）。

mod common;

use std::path::Path;

use war3::fdf::cframe::def_node_from_tree;
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::evtrt::EventRuntime;
use war3::glue::pageflow::{DialogUiRecord, PageFlow};
use war3::glue::popupface::{self, response_dispatch, response_site_at, DisplayLink};
use war3::glue::screenmgr::{ExtEvent, GlueMgr, ScreenEvent};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// DialogWar3.fdf 基档锚（E-0007 语料行 24；本窗实测 War3Patch 副本同哈希）。
const DIALOG_FDF_SHA256: &str = "b036b6b6ec2e02bafc0ce0a1ca6c128234abb269813ff016d3647c27b96ef452";
const DIALOG_FDF_PATH: &[u8] = b"UI\\FrameDef\\Glue\\DialogWar3.fdf";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 请求面 display 三态（E-0246 事实④钉值行；纯查表+事件落档）。
#[test]
fn request_popup_display_three_states() {
    let mut mgr = GlueMgr::new();
    // LMJ c0：DialogChain（FUN_6f29e8f0 回退族在档）。
    let lmj = mgr.request_popup(8, Some(0x00)).expect("LMJ c0 行");
    assert_eq!(lmj.display, DisplayLink::DialogChain);
    // VR c0：TextOnly（取串→strncpy→SetText 零弹窗——E-0246 勘正）。
    let vr = mgr.request_popup(13, Some(0x00)).expect("VR c0 行");
    assert_eq!(vr.display, DisplayLink::TextOnly);
    // Loading 非 case 通道：Unverified（后续链未逐体）。
    let loading = mgr.request_popup(1, None).expect("Loading 行");
    assert_eq!(loading.display, DisplayLink::Unverified);
    // 事件面同值落档（pageflow 重放输入单一源）。
    let displays: Vec<(u8, Option<u32>, DisplayLink)> = mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(ExtEvent::PopupRequested {
                screen,
                case,
                display,
                ..
            }) => Some((*screen, *case, *display)),
            _ => None,
        })
        .collect();
    assert_eq!(
        displays,
        vec![
            (8, Some(0x00), DisplayLink::DialogChain),
            (13, Some(0x00), DisplayLink::TextOnly),
            (1, None, DisplayLink::Unverified),
        ]
    );
    // Skirmish c0xb（FUN_6f29e8f0(0,0,0,4,1) 直接调用在档）同为 DialogChain。
    assert_eq!(
        mgr.request_popup(5, Some(0x0b)).unwrap().display,
        DisplayLink::DialogChain
    );
}

/// 回投路径两跳（孪生对同站点+逐 kind 分流；E-0126 事实⑦/E-0246 事实③）。
#[test]
fn response_dispatch_lattice() {
    let vr4 = response_site_at(13, 0x04).expect("VR4");
    let ls3 = response_site_at(14, 0x03).expect("LS3");
    assert_eq!(vr4.handler_va, ls3.handler_va, "孪生对两承载位同站点");
    assert_eq!(response_dispatch(vr4, 1).kind, "==1");
    assert_eq!(response_dispatch(vr4, 5).kind, "==5");
    assert_eq!(response_dispatch(vr4, 9).kind, "其他");
    let vr5 = response_site_at(13, 0x05).expect("VR5");
    assert_eq!(response_dispatch(vr5, 0).kind, "0/5", "表序：多值支先命中");
    assert_eq!(response_dispatch(vr5, 1).kind, "==1");
    // MM 0x15：==1 注册支 / 其余取串+显示支。
    let mm15 = response_site_at(2, 0x15).expect("MM 0x15");
    assert_eq!(response_dispatch(mm15, 1).action, "注册（无取串）");
    assert!(response_dispatch(mm15, 5).action.contains("FUN_6f29e8f0"));
    // MM 0x1c：==1 延迟切屏 8（与 pageflow 既有 LMJoin 目标同值域）。
    let mm1c = response_site_at(2, 0x1c).expect("MM 0x1c");
    assert!(response_dispatch(mm1c, 1)
        .action
        .contains("8 LocalMultiplayerJoin"));
    // 无响应行的承载位=None。
    assert!(response_site_at(2, 0x05).is_none());
    assert!(response_site_at(15, 0x2a).is_none());
}

/// 语料装载辅助（Game.dll 身份门+TOC 63+三模板；与 dialog_face 同口径）。
fn corpus() -> Option<(Dfa, ValueFaces, war3::fdf::tree::TreeCompiler)> {
    let game = std::fs::read(Path::new(INSTALL).join("Game.dll")).ok()?;
    assert_eq!(
        hex(&common::sha256(&game)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    let pe = PeImage::parse(&game).expect("PE");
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
    Some((dfa, faces, compiler))
}

/// pageflow 弹窗台账（popups.display+dialog 生命周期重放；真档 MM+单例组合）。
#[test]
fn pageflow_dialog_ledger_replay() {
    let Some((dfa, faces, compiler)) = corpus() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    let mm_name = war3::glue::pageface::page(2)
        .map(|p| p.fdf().to_owned())
        .expect("MM 页登记");
    let mm_node = {
        let t = compiler.build(&mm_name, &dfa, &faces).expect("MM 定义树");
        def_node_from_tree(&t, t.root())
    };
    let dlg_node = {
        let t = compiler
            .build("DialogWar3", &dfa, &faces)
            .expect("对话框树");
        def_node_from_tree(&t, t.root())
    };
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    rt.mgr.build_screen(2, Some(&mm_node)).expect("MM 构建");
    rt.mgr.switch_screen(2).expect("入场");
    rt.mgr.build_war3_dialog(&dlg_node).expect("单例懒建");
    // 请求（DialogChain 站点）→显示→关闭（回投在场）。
    let req = rt.mgr.request_popup(8, Some(0x00)).expect("LMJ c0 行");
    assert_eq!(req.display, DisplayLink::DialogChain);
    assert!(rt.mgr.show_war3_dialog(2, "继续吗？", 5, Some(2), 0.0));
    let (ev, callback) = rt.mgr.close_war3_dialog(9, 1);
    let ev = ev.expect("staging 回投");
    assert_eq!(callback, Some(2), "callback 屏=显示期钉定值");
    assert_eq!(ev.event_key, popupface::DIALOG_CLOSE_EVENT_KEY);

    let flow = PageFlow::of(&rt);
    // 请求台账携带 display（单一源）。
    assert_eq!(flow.popups.len(), 1);
    assert_eq!(flow.popups[0].display, DisplayLink::DialogChain);
    // 弹窗生命周期台账（显示→关闭序；非屏相位）。
    assert_eq!(
        flow.dialog,
        vec![
            DialogUiRecord::Shown {
                mode: 2,
                kind: 5,
                screen_hidden: true,
                callback: Some(2)
            },
            DialogUiRecord::Closed {
                kind: 5,
                payload: 9,
                replayed: true
            },
        ]
    );
}

/// DialogWar3.fdf 档位钉值（本窗侦查定案产品化：基档==生效档）。
#[test]
fn dialog_fdf_archive_placement() {
    let crypt = CryptTable::new();
    let base = Archive::open(&Path::new(INSTALL).join("war3.mpq"))
        .expect("war3.mpq")
        .read_file(&crypt, DIALOG_FDF_PATH)
        .expect("基档 DialogWar3.fdf");
    assert_eq!(hex(&common::sha256(&base)), DIALOG_FDF_SHA256);
    let text = String::from_utf8_lossy(&base);
    // 顶层几何锚（E-0007 行24：Height 0.2 / Width 0.35）+8 绑定名全声明
    // （E-0178 §A1 名字带序——名声明命中，同 slot55_ext 口径）。
    assert!(text.contains("Frame \"DIALOG\" \"DialogWar3\""));
    assert!(text.contains("Height 0.2"));
    assert!(text.contains("Width 0.35"));
    for name in [
        "DialogText",
        "DialogIcon",
        "DialogButtonOK",
        "DialogButtonYes",
        "DialogButtonNo",
        "DialogButtonOKBackdrop",
        "DialogButtonYesBackdrop",
        "DialogButtonNoBackdrop",
    ] {
        assert!(
            text.contains(&format!("\"{name}\"")),
            "绑定名 {name} 未声明"
        );
    }
    // 生效档链：War3Patch 副本逐字节一致；war3x 不含。
    let patch = Archive::open(&Path::new(INSTALL).join("War3Patch.mpq"))
        .expect("War3Patch.mpq")
        .read_file(&crypt, DIALOG_FDF_PATH)
        .expect("War3Patch 副本在场");
    assert_eq!(
        hex(&common::sha256(&patch)),
        DIALOG_FDF_SHA256,
        "基档==生效档（E-0243 事实④族同形）"
    );
    let war3x = Archive::open(&Path::new(INSTALL).join("war3x.mpq"))
        .expect("war3x.mpq")
        .read_file(&crypt, DIALOG_FDF_PATH);
    assert!(war3x.is_err(), "war3x 不含该档");
    if Path::new(INSTALL).join("War3xLocal.mpq").exists() {
        let local = Archive::open(&Path::new(INSTALL).join("War3xLocal.mpq"))
            .expect("War3xLocal.mpq")
            .read_file(&crypt, DIALOG_FDF_PATH);
        assert!(local.is_err(), "War3xLocal 不含该档");
    } else {
        eprintln!("skip-with-reason: War3xLocal.mpq 缺失（档位缺席断言跳过）");
    }
}
