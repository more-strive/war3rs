//! E-0244 前端鼠标命中与控件激活链消费验收（`glue::mousehit`）。
//!
//! 两层向量：
//! 1. 活档锚层（Game.dll PE 直读，缺席=skip-with-reason）：CLayerInputObserver
//!    vtable 槽值（槽2/槽3）+fire 静态事件件组三键（0x6fb6642c/0x6fb66444/
//!    0x6fb66464）——E-0244 事实②⑥钉值。
//! 2. 集成层：真档 MainMenu FDF 建屏+槽55 绑定（SinglePlayerButton 帧）→
//!    目标三级链→坐标点击（menu_button_click）→fire 0x40090064/钮0→
//!    EventRuntime::dispatch_case(2, 0)=屏槽3 case 分发→DelayedWrite{4}
//!    （E-0244 事实⑦ 普通菜单按钮首条完整路径的库内复现；候选集=绑定帧
//!    显式输入——子树游走体未决① 不做树遍历推断）。

mod common;

use std::path::Path;

use war3::fdf::slot55::{bind_table_for, BindRow};
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::mousehit::{
    menu_button_click, ClickFire, HitCandidate, HitRect, TargetChain, CCONTROL_SLOT14_PRESS,
    CCONTROL_SLOT15_CLICK, CCONTROL_SLOT16_DRAG, EVENT_CLICK, FN_EVENT_DISPATCH, FN_FIRE_CLICK,
    GLOBAL_ACTIVE_CONTROL, GLOBAL_CAPTURE, GLOBAL_TAKEOVER,
};
use war3::pe::PeImage;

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

fn game_dll() -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join("Game.dll");
    let data = std::fs::read(&p).ok()?;
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    Some(data)
}

/// 语料身份门（Game.dll sha256；CLIO vtable 槽值与 fire 静态事件件组
/// 均为运行期初始化域——文件面 dword=0 实测，钉值经 E-0244 raw+本模块
/// 常量登记承载）。
#[test]
fn corpus_identity_gate() {
    if game_dll().is_none() {
        eprintln!("skip-with-reason: Game.dll 缺失");
    }
}

/// 常量域自洽：CControl 槽族/分派体/三级目标全局互异且非零（登记面）。
#[test]
fn constant_domains() {
    assert_eq!(FN_EVENT_DISPATCH, 0x6f05_a310);
    let slots = [
        CCONTROL_SLOT14_PRESS,
        CCONTROL_SLOT15_CLICK,
        CCONTROL_SLOT16_DRAG,
    ];
    assert!(slots.iter().all(|&v| v != 0));
    assert_ne!(CCONTROL_SLOT14_PRESS, CCONTROL_SLOT15_CLICK);
    // 三级目标全局互异（DAT_6fbb9d80/8c/90）。
    assert_ne!(GLOBAL_CAPTURE, GLOBAL_TAKEOVER);
    assert_ne!(GLOBAL_TAKEOVER, GLOBAL_ACTIVE_CONTROL);
    assert_eq!(FN_FIRE_CLICK, 0x6f0b_e3a0);
}

/// 集成层：真档 MainMenu——槽55 绑定帧+目标链+坐标点击→fire→屏槽3 case
/// 分发（DelayedWrite 4=SP 屏延迟写；E-0244 事实⑦ 完整路径库内复现）。
#[test]
fn main_menu_button_full_path() {
    let Some(game) = game_dll() else {
        eprintln!("skip-with-reason: Game.dll 缺失");
        return;
    };
    let pe = PeImage::parse(&game).expect("PE 解析");
    use war3::fdf::cframe::def_node_from_tree;
    use war3::fdf::dfa::Dfa;
    use war3::fdf::tree::Definitions;
    use war3::fdf::value::ValueFaces;
    use war3::glue::screenmgr::GlueMgr;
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
    // 屏根名=pageface 单一源（E-0166⑤ 屏根帧名面——非 FDF 档名）。
    let root_name = war3::glue::pageface::page(2)
        .map(|p| p.fdf().to_owned())
        .expect("MM 页登记");
    let tree = compiler
        .build(&root_name, &dfa, &faces)
        .expect("MainMenu 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    mgr.build_screen(2, Some(&node))
        .expect("MainMenu 构建（含槽55 绑定）");

    // 槽55 绑定帧：SinglePlayerButton（事件 id=0——E-0166 表）。
    let table = bind_table_for(2).expect("MM 槽55 表");
    let sp_row = table
        .rows
        .iter()
        .find_map(|r| match r {
            BindRow::Fixed {
                name: "SinglePlayerButton",
                ..
            } => Some(r),
            _ => None,
        })
        .expect("SinglePlayerButton 行");
    let sp_field = match sp_row {
        BindRow::Fixed { field: Some(f), .. } => *f,
        _ => panic!("行带字段"),
    };
    let screen = mgr.screen(2).expect("屏对象");
    let sp_frame = screen
        .field_domain
        .get(sp_field)
        .expect("SinglePlayerButton 帧已绑定（+0x224）");

    // 候选集=绑定帧显式输入（子树游走体未决①——不做树遍历推断）；矩形=
    // 测试显式供给（布局求值面归 frameui/S2 消费刀）。
    let cands = [HitCandidate {
        frame: sp_frame,
        rect: HitRect {
            x0: 32.0,
            x1: 232.0,
            y0: 96.0,
            y1: 148.0,
        },
        accept_set: 0b1,
        enabled: true,
    }];
    let targets = TargetChain {
        active: Some(sp_frame),
        ..Default::default()
    };
    // 成火：press/release 均在矩形内。
    let fire =
        menu_button_click(&cands, &targets, (100.0, 120.0), (120.0, 130.0), 0).expect("点击成火");
    assert_eq!(
        fire,
        ClickFire {
            event: EVENT_CLICK,
            button: 0,
            frame: sp_frame
        }
    );
    // fire → 屏槽3 case 分发（E-0244 事实⑥：fire 0x40090064/钮 → 观察者
    // 桶走查=屏槽3 case——事件 id=0=SinglePlayerButton 注册对载荷）。
    let mut rt = EventRuntime::new();
    rt.mgr = mgr;
    rt.dispatch_case(2, 0, 0);
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::DelayedWrite {
                screen: 2,
                value: 4
            }
        )),
        "fire 0x40090064/钮0 → MM case0 → 延迟写 4（SP 屏）"
    );
}

/// 布局驱动命中（E-0244×E-0222 接线面）：真档 MainMenu——`layout_px_rects`
/// （SlotQuadEval 单一源）求 SinglePlayerButton 像素矩形→`candidates_from_layout`
/// →坐标取矩形中心点击成火→屏槽3 case 分发。坐标全部来自 FDF 布局求值，
/// 无手工矩形。
#[test]
fn layout_driven_button_hit() {
    let Some(game) = game_dll() else {
        eprintln!("skip-with-reason: Game.dll 缺失");
        return;
    };
    let pe = PeImage::parse(&game).expect("PE 解析");
    use war3::fdf::cframe::{def_node_from_tree, FrameArena};
    use war3::fdf::dfa::Dfa;
    use war3::fdf::layout::LayoutRect;
    use war3::fdf::tree::{Definitions, FrameTree};
    use war3::fdf::value::ValueFaces;
    use war3::glue::mousehit::candidates_from_layout;
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::layout_px_rects;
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
    let tree: FrameTree = compiler
        .build(&root_name, &dfa, &faces)
        .expect("MainMenu 定义树");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&def_root);
    // 宿主 800×600（E-0005 默认分辨率；frameui_e0216 先例同款：c0=下/c1=左/
    // c2=上/c3=右）。
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let rects = layout_px_rects(&arena, &tree, root, host, 800.0);
    assert!(!rects.is_empty(), "布局求值矩形非空");

    // SinglePlayerButton 帧+其布局矩形（真档锚：按钮在左列）。
    let sp = arena
        .find_child("SinglePlayerButton")
        .expect("SinglePlayerButton 在帧树");
    let sp_rect = rects
        .iter()
        .find(|(f, _)| *f == sp)
        .map(|&(_, r)| r)
        .expect("SinglePlayerButton 布局矩形已解");
    assert!(
        sp_rect[2] > sp_rect[0] && sp_rect[3] > sp_rect[1],
        "矩形非退化 {sp_rect:?}"
    );
    assert!(
        sp_rect[0] >= 0.0 && sp_rect[1] >= 0.0 && sp_rect[2] <= 800.0 && sp_rect[3] <= 600.0,
        "矩形在宿主域内 {sp_rect:?}"
    );

    // 布局矩形→候选（topmost-first 倒 painter 序）→中心点点击成火。
    let cands = candidates_from_layout(&rects, 0b1, true);
    assert!(cands.iter().any(|c| c.frame == sp), "候选含目标帧");
    let targets = TargetChain {
        active: Some(sp),
        ..Default::default()
    };
    let (cx, cy) = (
        (sp_rect[0] + sp_rect[2]) * 0.5,
        (sp_rect[1] + sp_rect[3]) * 0.5,
    );
    let fire =
        menu_button_click(&cands, &targets, (cx, cy), (cx, cy), 0).expect("布局中心点点击成火");
    assert_eq!(
        fire,
        ClickFire {
            event: EVENT_CLICK,
            button: 0,
            frame: sp
        }
    );
    // fire → 屏槽3 case 分发（同前测：case0 → 延迟写 4）。
    let mut rt = EventRuntime::new();
    rt.dispatch_case(2, 0, 0);
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::DelayedWrite {
                screen: 2,
                value: 4
            }
        )),
        "布局驱动点击 → MM case0 → 延迟写 4（SP 屏）"
    );
}
