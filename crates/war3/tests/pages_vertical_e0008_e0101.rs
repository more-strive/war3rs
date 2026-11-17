//! P1 页面纵向班·刀3——优先级 1-2 干线与失败路径纵向集成对拍
//! （Title→Loading→MainMenu→SP→Skirmish/Options；VR/LS 失败路径）。
//!
//! 纯消费零新 REA job。消费证据：E-0008/E-0059③（构建/工厂链/SetScreen）、
//! E-0010/E-0116（FrameDef 语料）、E-0165（Loading 槽55 对表/零 case 口径）、
//! E-0166（MM 槽55 字段域）、E-0102/E-0136（注册对）、E-0114/E-0121
//! （MM case/延迟切屏闭环）、E-0122②⑤（SP 模式族+0x1a 消费）、E-0123⑤
//! （Skirmish Play/Cancel）、E-0126③⑤（VR Cancel 直切/OK 失败面）、
//! E-0029/E-0129（音频槽/过渡编排）、E-0101⑥（鼠标命中面=Pending 边界）、
//! `glue::pageface`/`glue::popupface`（刀1/刀2 登记面）。
//!
//! 纵向口径（任务八面）：每条干线逐页断言——资源/帧树（build_screen 成功+
//! 槽55 对表）、焦点/输入（键盘 fire→case 链）、音频（audio_for 槽值+过渡
//! 事件）、返回路径（延迟消费/直切/哨兵）、失败路径（弹窗请求登记行在场+
//! 显示面 Pending 不冒充）。语料 `testdata/WarcraftIIIFrozenThrone`，动前核
//! 哈希（War3.exe `487622df…`/Game.dll `e04d1716…`）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::slot55;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::cases;
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::pageface::{self, FaceState};
use war3::glue::popupface::{self, DisplayLink, PopupDomain};
use war3::glue::screenmgr::{self, ExtEvent, RouteError, ScreenEvent};
use war3::glue::Screens;
use war3::mpq::{crypt::CryptTable, Archive};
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

fn assert_hash(path: &str, expect: &str) -> Vec<u8> {
    let p = Path::new(INSTALL).join(path);
    assert!(p.exists(), "缺基准目标 {path}");
    let data = std::fs::read(&p).expect("读取失败");
    assert_eq!(hex(&sha256(&data)), expect, "{path} 哈希与登记不符");
    data
}

/// FDF 语料（基档 war3.mpq：TOC 63 项+三模板；p1_menu_chain 同口径）。
fn corpus() -> (Dfa, ValueFaces, TreeCompiler, Definitions, Vec<u8>) {
    let game = assert_hash("Game.dll", GAME_DLL_SHA256);
    let pe = PeImage::parse(&game).expect("Game.dll PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 63, "E-0010 TOC identity");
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
    (dfa, faces, compiler, defs, game)
}

/// 构建一屏（FDF 通道）并注册进事件运行时。
fn build_fdf_screen(
    rt: &mut EventRuntime,
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    index: u8,
) -> FrameId {
    let name = pageface::page(index)
        .map(|p| p.fdf().to_owned())
        .unwrap_or_default();
    let tree = compiler
        .build(&name, dfa, faces)
        .unwrap_or_else(|e| panic!("屏 {index}（{name}）定义树：{e:?}"));
    let node = def_node_from_tree(&tree, tree.root());
    let root = rt
        .mgr
        .build_screen(index, Some(&node))
        .unwrap_or_else(|e| panic!("屏 {index} 构建：{e:?}"));
    rt.register_screen(index, FrameId(root))
        .unwrap_or_else(|e| panic!("屏 {index} 注册：{e:?}"));
    FrameId(root)
}

/// (屏, case) → case 表行（屏 2/4 走各自查询函数；5..15 走 route 查表）。
fn case_entry(screen: u8, case: u32) -> Option<war3::glue::cases::CaseEntry> {
    match screen {
        2 => cases::main_menu_case(case),
        3 => cases::options_menu_case(case),
        4 => cases::single_player_case(case),
        _ => screenmgr::route::case_for_screen(screen, case),
    }
}

fn ext_events(rt: &EventRuntime) -> Vec<&ExtEvent> {
    rt.mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect()
}

// ── leg A：登记面机器闭合（无语料）──

/// popupface 调用点 ↔ cases 表 handler VA 逐行互证（单源不复制）。
#[test]
fn leg_a_popupface_case_table_coherence() {
    let expected: [(u8, u32, u32); 8] = [
        (2, 0x05, 0x6f2c_dac0), // Credits 失败
        (2, 0x11, 0x6f2f_1000), // 查询+格式化
        (2, 0x15, 0x6f2d_3c80), // kind 分流
        (2, 0x1c, 0x6f2c_c960), // LMJoin kind!=1
        (4, 0x07, cases::PROFILE_ADD_HANDLER),
        (4, 0x08, cases::PROFILE_DELETE_HANDLER),
        (5, 0x0b, 0x6f2d_a110),  // Skirmish Play
        (13, 0x00, 0x6f2c_d490), // VR OK 装载失败
    ];
    for (screen, case, va) in expected {
        let row = popupface::requests_for_screen(screen)
            .find(|s| s.case == Some(case))
            .unwrap_or_else(|| panic!("屏 {screen} case {case:#x} 弹窗行缺席"));
        assert_eq!(row.domain, PopupDomain::Screen(screen));
        let entry = case_entry(screen, case)
            .unwrap_or_else(|| panic!("屏 {screen} case {case:#x} 无 case 表行"));
        assert_eq!(
            entry.handler_va, va,
            "屏 {screen} case {case:#x} handler 与 cases 表不同址"
        );
    }
    // 屏域请求行数（pageface 失败面声明的机器复核）。
    let counts: [(u8, usize); 5] = [(2, 6), (3, 1), (4, 2), (5, 1), (13, 1)];
    for (screen, n) in counts {
        assert_eq!(
            popupface::requests_for_screen(screen).count(),
            n,
            "屏 {screen} 弹窗请求行数"
        );
    }
    // 响应孪生对承载位（VR/LS case 对）。
    let confirm = popupface::RESPONSE_SITES
        .iter()
        .find(|s| s.sites.contains(&(13, 0x04)))
        .expect("VR4 响应行");
    assert!(confirm.sites.contains(&(14, 0x03)), "LS3 孪生位");
}

// ── leg B：优先级 1——Title → Loading → MainMenu ──

#[test]
fn leg_b_title_loading_main_menu() {
    let (dfa, faces, compiler, _defs, game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    // Title：纯代码屏（无 FDF 通道——E-0102⑦/E-0059 双证）。
    rt.mgr.build_screen(0, None).expect("Title 构建");
    // Loading/MM：FDF 通道+注册。
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 1);
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 2);

    // 逐页八面断言（pageface 登记 + 关键面值）。
    for i in [0u8, 1, 2] {
        let p = pageface::page(i).unwrap_or_else(|| panic!("页 {i} 登记"));
        assert!(matches!(p.resource, FaceState::Closed { .. }));
        assert!(matches!(p.hit_area, FaceState::Pending { .. }));
    }
    // Loading：槽55 对表在档（E-0165）+ 零 case 屏=证据事实（路由拒）。
    assert!(slot55::bind_table_for(1).is_some(), "E-0165 Loading 对表");
    assert!(
        matches!(rt.mgr.route_case(1, 0), Err(RouteError::UnknownCase { .. })),
        "Loading 零 case（E-0102 屏表 [1]）"
    );
    // 音频槽（E-0029 槽表）：Title 槽 0 音乐=NULL 串；MM=GlueMusic+GlueScreenLoop。
    let pe = PeImage::parse(&game).expect("Game.dll PE");
    let screens = Screens::parse(&pe).expect("描述符+音频槽表");
    let t = screens.audio_for(0).expect("Title 音频槽行");
    assert_eq!(t.music, None, "Title 槽 0 音乐=NULL（§2c.1 行0）");
    let m = screens.audio_for(2).expect("MM 音频槽行");
    assert_eq!(m.music, Some("GlueMusic"));
    assert_eq!(m.loop_frame, Some("GlueScreenLoop"));

    // 干线：入场 Title（boot 链形：构造初值→当前屏 0）→ case1 → SetScreen(2)。
    rt.mgr.switch_screen(0).expect("入场 Title");
    rt.dispatch_case(0, 1, 0);
    assert_eq!(rt.mgr.current, Some(2), "Title→MainMenu");
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::ScreenSwitched {
                from: Some(0),
                to: 2
            }
        )),
        "ScreenSwitched 事件在档"
    );
    // MM 槽55 字段域（E-0166：FDF 通道 12——与 p1_menu_chain 同锚）。
    assert_eq!(rt.mgr.screen(2).unwrap().field_domain.bound_count(), 12);
}

// ── leg C：优先级 2——SP→Skirmish 干线 + Options OK 回环 ──

#[test]
fn leg_c_single_player_skirmish_options() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [2u8, 4, 5] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(2).expect("入场 MM");

    // MM case0（SinglePlayerButton fire→case0→延迟写 4）→ case0x19 消费→SP。
    rt.click_control(2, "SinglePlayerButton");
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::DelayedWrite {
                screen: 2,
                value: 4
            }
        )),
        "MM case0 → +0x250=4（E-0114/E-0121）"
    );
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(4), "case0x19 消费→SP");

    // SP case3（SkirmishButton→模式 id 5 字段写）→ case0x1a 消费→Skirmish。
    rt.click_control(4, "SkirmishButton");
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::ModeSelected { id: 5 })),
        "SP case3 → 模式 5（E-0122②）"
    );
    rt.dispatch_case(4, cases::SP_EXIT_CASE, 0);
    assert_eq!(
        rt.mgr.current,
        Some(5),
        "case0x1a 消费→Skirmish（模式 id=屏枚举）"
    );
    assert!(
        ext_events(&rt)
            .iter()
            .any(|e| matches!(e, ExtEvent::LeaveFlagSet { screen: 4, .. })),
        "SP 退场 |=1（E-0122⑤）"
    );

    // Skirmish：Play（case0x0b 路由+失败面弹窗行）与 Cancel（case0x0c）。
    rt.mgr.route_case(5, 0x0b).expect("Skirmish Play 路由");
    assert!(
        ext_events(&rt).iter().any(|e| matches!(
            e,
            ExtEvent::CaseRouted {
                screen: 5,
                code: 0x0b,
                ..
            }
        )),
        "Play CaseRouted（E-0123⑤/E-0229 面2）"
    );
    let play_popup = popupface::requests_for_screen(5)
        .find(|s| s.case == Some(0x0b))
        .expect("Play 失败面弹窗行");
    assert_eq!(
        play_popup.buffer_size,
        Some(0x200),
        "E-0229⑤ Play 失败取串站缓冲容量"
    );
    rt.mgr.route_case(5, 0x0c).expect("Skirmish Cancel 路由");

    // Options OK 回环（独立干线）：MM case4→3→OK（case3）→case0x16 消费→2。
    let mut rt2 = EventRuntime::new();
    rt2.mgr.set_ready();
    for i in [2u8, 3] {
        build_fdf_screen(&mut rt2, &compiler, &dfa, &faces, i);
    }
    rt2.mgr.switch_screen(2).expect("入场 MM");
    rt2.click_control(2, "OptionsButton");
    rt2.dispatch_case(2, 0x19, 0);
    assert_eq!(rt2.mgr.current, Some(3), "case4→延迟 3→消费→Options");
    rt2.click_control(3, "OKButton");
    assert!(
        rt2.mgr.log.iter().any(|e| matches!(
            e,
            ScreenEvent::DelayedWrite {
                screen: 3,
                value: 2,
                ..
            }
        )),
        "OK 流 +0x180=2（E-0121②）"
    );
    rt2.dispatch_case(3, 0x16, 0);
    assert_eq!(rt2.mgr.current, Some(2), "case0x16 消费→回 MM");
}

// ── leg D：失败/返回路径——VR 装载失败面 + Cancel 直切族 ──

#[test]
fn leg_d_vr_ls_failure_and_cancel_paths() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [4u8, 13, 14] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(4).expect("入场 SP");
    // VR OK 失败路径（E-0126⑤：路由闭合+弹窗请求行；显示面=Pending 不冒充）。
    rt.mgr.route_case(13, 0x00).expect("VR case0 路由");
    let routed_va = ext_events(&rt)
        .iter()
        .find_map(|e| match e {
            ExtEvent::CaseRouted {
                screen: 13,
                code: 0,
                handler_va,
                ..
            } => Some(*handler_va),
            _ => None,
        })
        .expect("VR case0 CaseRouted");
    assert_eq!(routed_va, 0x6f2c_d490, "VR OK handler");
    let vr_popup = popupface::requests_for_screen(13)
        .find(|s| s.case == Some(0))
        .expect("VR OK 失败取串站行");
    // VR c0 勘正（E-0246 §B/D5）：size=None（PUSH 0x10 跨分支提升变体）+
    // 显示链=TextOnly（取串→strncpy 屏字段→SetText 零弹窗环节）。
    assert_eq!(vr_popup.buffer_size, None);
    assert_eq!(vr_popup.display, DisplayLink::TextOnly);
    // 显示面边界（popupface DISPLAY_UI_RESIDUALS 声明——UI 运行面已落
    // dialog::face，沿留子面结构化承载不冒充闭合）。
    assert!(popupface::DISPLAY_UI_RESIDUALS.contains("E-0246"));

    // Cancel 直切族（VR case1/LS case1 → SP 屏 4；E-0126③）。
    rt.mgr.route_case(13, 0x01).expect("VR Cancel 直切");
    assert_eq!(rt.mgr.current, Some(4), "VR Cancel→4");
    assert!(
        ext_events(&rt).iter().any(|e| matches!(
            e,
            ExtEvent::DirectSwitch {
                screen: 13,
                target: 4
            }
        )),
        "DirectSwitch 事件"
    );
    rt.mgr.switch_screen(13).expect("回 VR（装配两步承载）");
    rt.mgr.route_case(14, 0x01).expect("LS Cancel 直切");
    assert_eq!(rt.mgr.current, Some(4), "LS Cancel→4");
}

// ── leg E：MM 延迟写前置序（FUN_6f2e4470 内序执行形状）──

#[test]
fn leg_e_delayed_write_preamble() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 2);
    rt.mgr.switch_screen(2).expect("入场 MM");
    // case0（SinglePlayerButton 面）触发延迟写：守卫开 → 前置序
    // （注销×4+音频 fire 0x17）→ 写 +0x250=4（E-0121② 内序）。
    rt.dispatch_case(2, 0x00, 0);
    let pre: Vec<&ScreenEvent> = rt
        .mgr
        .log
        .iter()
        .filter(|e| matches!(e, ScreenEvent::DelayedPreamble { .. }))
        .collect();
    assert_eq!(pre.len(), 1, "前置序恰一次");
    assert!(
        matches!(
            pre[0],
            ScreenEvent::DelayedPreamble {
                screen: 2,
                unregisters: 4,
                audio_fire_event: 0x17
            }
        ),
        "注销×4+音频 fire 0x17（E-0121②）"
    );
    // 次序：前置序先于 DelayedWrite 落档。
    let pos_pre = rt
        .mgr
        .log
        .iter()
        .position(|e| matches!(e, ScreenEvent::DelayedPreamble { .. }))
        .unwrap();
    let pos_write = rt
        .mgr
        .log
        .iter()
        .position(|e| {
            matches!(
                e,
                ScreenEvent::DelayedWrite {
                    screen: 2,
                    value: 4,
                    ..
                }
            )
        })
        .unwrap();
    assert!(pos_pre < pos_write, "前置序先于写字段");
}
