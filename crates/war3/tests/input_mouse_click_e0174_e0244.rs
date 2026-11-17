//! 窗口鼠标→页面动作闭环验收（E-0174 归一化面 × E-0244 命中/激活链 ×
//! E-0222 布局求值 × E-0166 槽55 注册对——`game_input::route` 鼠标臂+
//! `apply_page_mouse_click` 消费面）。
//!
//! 两层向量：
//! 1. 模型层：press→release→click 同钮链/边沿断裂拒绝/会话相位注记/
//!    掩码形状注记/push_winit_mouse 入环往返。
//! 2. 真档层：MainMenu 建屏+槽55 绑定+布局求值矩形→winit 鼠标 press/
//!    release 于 SinglePlayerButton 真实矩形中心→路由→投递→fire→
//!    dispatch_case(2,0)→DelayedWrite{2,4}——窗口鼠标到页面动作全链。

mod common;

use std::path::Path;

use war3::fdf::cframe::def_node_from_tree;
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::game_input::route::{
    apply_page_mouse_click, InputRouter, RouteContext, RoutePhase, Routed,
};
use war3::game_input::source::{host_mouse_button, HostMouseButton, InputOrigin, NormalizedInput};
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::screenmgr::GlueMgr;
use war3::input_ring::InputRing;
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

fn page_ctx() -> RouteContext<'static> {
    RouteContext {
        phase: RoutePhase::Page,
        gate: Default::default(),
        nav: None,
        esc_route: None,
    }
}

/// 模型层：同钮链/断裂拒绝/会话注记/掩码形状/入环往返。
#[test]
fn router_mouse_edges() {
    let mut router = InputRouter::new();
    let ctx = page_ctx();
    // press→release→click 同钮链（press 坐标随行）。
    let press = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: host_mouse_button(HostMouseButton::Left, true, 100, 120),
        },
        &ctx,
    );
    assert!(matches!(
        press.routed,
        Routed::PageMousePress {
            btn: 0,
            x: 100,
            y: 120
        }
    ));
    let click = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: host_mouse_button(HostMouseButton::Left, false, 120, 130),
        },
        &ctx,
    );
    assert!(matches!(
        click.routed,
        Routed::PageMouseClick {
            btn: 0,
            press: (100, 120),
            release: (120, 130)
        }
    ));
    // 释放无按下=拒绝（同钮校验路由层前半）。
    let broken = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: host_mouse_button(HostMouseButton::Right, false, 1, 1),
        },
        &ctx,
    );
    assert!(matches!(
        broken.routed,
        Routed::Rejected(war3::game_input::route::RouteReject::MouseReleaseWithoutPress { btn: 2 })
    ));
    // 会话相位=注记（无命令面）。
    let session_ctx = RouteContext {
        phase: RoutePhase::Session,
        ..page_ctx()
    };
    let noted = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: host_mouse_button(HostMouseButton::Left, true, 5, 5),
        },
        &session_ctx,
    );
    assert!(matches!(noted.routed, Routed::Noted { .. }));
    // 掩码门后非单比特=形状注记（直接构造 NormalizedInput::MouseButton）。
    let shaped = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: NormalizedInput::MouseButton {
                mask: 0b11,
                pressed: true,
                x: 0,
                y: 0,
            },
        },
        &ctx,
    );
    assert!(matches!(shaped.routed, Routed::Noted { .. }));
    // push_winit_mouse 入环往返（掩码门单一源经 host_mouse_button）。
    let mut ring = InputRing::new();
    ring.push_winit_mouse(HostMouseButton::Left, true, 7, 8);
    let entries = ring.drain_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].origin, InputOrigin::Winit);
    assert!(matches!(
        entries[0].normalized,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x: 7,
            y: 8
        }
    ));
}

/// 真档层：MM 全链——winit 鼠标→路由→投递→fire→case 分发→延迟写 4。
#[test]
fn main_menu_window_mouse_to_screen_action() {
    let game_path = Path::new(INSTALL).join("Game.dll");
    let Ok(game) = std::fs::read(&game_path) else {
        eprintln!("skip-with-reason: Game.dll 缺失");
        return;
    };
    assert_eq!(
        hex(&common::sha256(&game)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    let pe = PeImage::parse(&game).expect("PE 解析");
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
    let root_name = war3::glue::pageface::page(2)
        .map(|p| p.fdf().to_owned())
        .expect("MM 页登记");
    let tree: FrameTree = compiler.build(&root_name, &dfa, &faces).expect("MM 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    rt.mgr
        .build_screen(2, Some(&node))
        .expect("MM 构建（含槽55 绑定）");
    rt.mgr.switch_screen(2).expect("入场 MM");
    let mm_root = rt.mgr.screen(2).expect("屏对象").frame;

    // 布局求值矩形（SlotQuadEval 单一源）。
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let rects = layout_px_rects(&rt.mgr.arena, &tree, mm_root, host, 800.0);
    let sp = rt
        .mgr
        .arena
        .find_child("SinglePlayerButton")
        .expect("按钮在帧树");
    let sp_rect = rects
        .iter()
        .find(|(f, _)| *f == sp)
        .map(|&(_, r)| r)
        .expect("按钮布局矩形");
    let (cx, cy) = (
        ((sp_rect[0] + sp_rect[2]) * 0.5) as i32,
        ((sp_rect[1] + sp_rect[3]) * 0.5) as i32,
    );

    // winit 鼠标 press/release 于真实矩形中心→路由。
    let mut ring = InputRing::new();
    ring.push_winit_mouse(HostMouseButton::Left, true, cx, cy);
    ring.push_winit_mouse(HostMouseButton::Left, false, cx + 2, cy + 1);
    let mut router = InputRouter::new();
    let ctx = page_ctx();
    let records = router.route_all(ring.drain_entries(), &ctx);
    assert_eq!(records.len(), 2);
    assert!(matches!(records[0].routed, Routed::PageMousePress { .. }));
    let click_rec = &records[1];

    // 投递：fire+case 分发（SinglePlayerButton 事件 id=0）。
    let outcome = apply_page_mouse_click(&mut rt, click_rec, &rects, true).expect("点击成火+投递");
    assert_eq!(outcome.fire.frame, sp);
    assert_eq!(outcome.fire.button, 0);
    assert_eq!(outcome.screen, 2);
    assert_eq!(outcome.case_dispatched, Some(0), "槽55 注册事件 id=0");
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::DelayedWrite {
                screen: 2,
                value: 4
            }
        )),
        "窗口鼠标 → fire 0x40090064/钮0 → MM case0 → 延迟写 4（SP 屏）"
    );

    // 出矩形点击=零投递（拖出面）。
    let mut ring2 = InputRing::new();
    ring2.push_winit_mouse(HostMouseButton::Left, true, cx, cy);
    ring2.push_winit_mouse(HostMouseButton::Left, false, 900, 900);
    let mut router2 = InputRouter::new();
    let recs2 = router2.route_all(ring2.drain_entries(), &ctx);
    assert!(apply_page_mouse_click(&mut rt, &recs2[1], &rects, true).is_none());
    let _ = GlueMgr::new(); // 引用占位（GlueMgr 已在 rt 内消费）
}
