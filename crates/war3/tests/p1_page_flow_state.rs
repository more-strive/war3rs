//! P1 页面纵向班·刀3——七页机械状态转换测试（Title/Loading/MainMenu/
//! SinglePlayer/LocalMultiplayerJoin/LocalMultiplayerCreate/Options）。
//!
//! 口径：每页驱动既有运行期原语（构建→注册→入屏→事件），再用
//! [`PageFlow`] 从 `mgr.log` 重放相位轨迹，逐页断言
//! ①轨迹落在证据闭合的转换上（`flow.clean()`，表外转换=违规）；
//! ②返回/失败面只走已证去向，未证分支停在 `Armed` 或结构化 Unsupported；
//! ③11 面（资源/FrameTree/文本/按钮/焦点/命中/输入/声音/状态机/返回/失败）
//! 逐面有登记，鼠标命中面保持 Pending 不冒充。
//!
//! 纯消费零新 REA job。证据：E-0008/E-0059③/E-0101/E-0102/E-0114/E-0118/
//! E-0120/E-0121/E-0122/E-0123/E-0125/E-0126/E-0165/E-0166/E-0167/E-0190/
//! E-0193/E-0194。语料 `testdata/WarcraftIIIFrozenThrone`（动前核哈希：
//! Game.dll `e04d1716…`）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::cases;
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::pageface::{self, FaceState};
use war3::glue::pageflow::{PageFlow, PagePhase};
use war3::glue::popupface::{self, DisplayLink};
use war3::glue::screenmgr::{self, BuildError, ExtEvent, RouteError, ScreenEvent};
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

/// FDF 语料（war3.mpq TOC 63 项+三模板；与 pages_vertical 同口径）。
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

/// 构建+注册一屏（FDF 通道；屏名与注册名均取单一源）。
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

/// 重放并断言零违规（每页测试的统一收尾）。
fn assert_clean(rt: &EventRuntime) -> PageFlow {
    let flow = PageFlow::of(rt);
    assert!(flow.clean(), "表外相位转换：{:?}", flow.violations);
    flow
}

// ─────────────────────────
// 0 Title
// ─────────────────────────

/// Title：构造首屏→事件 1 切 MainMenu；无返回/失败面（结构化 Unsupported）。
#[test]
fn page_title_state_machine() {
    let (dfa, faces, compiler, _defs, game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    rt.mgr.build_screen(0, None).expect("Title 纯代码屏构建");
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 2);

    rt.mgr.switch_screen(0).expect("入场 Title");
    assert_eq!(rt.mgr.current, Some(0));
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(0), PagePhase::Active);
    assert_eq!(
        flow.trajectory(0),
        vec![PagePhase::Absent, PagePhase::Built, PagePhase::Active],
        "Title 无注册相位（注册表空）"
    );

    // 事件 1 → SetScreen(2)（E-0126⑩）。
    rt.dispatch_case(0, 1, 0);
    assert_eq!(rt.mgr.current, Some(2), "Title→MainMenu");
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(0), PagePhase::Exited);
    assert_eq!(flow.phase(2), PagePhase::Active);

    // 资源/声音面：Title 无 FDF、音频槽 0 音乐=NULL（E-0008/E-0029）。
    let pe = PeImage::parse(&game).expect("Game.dll PE");
    let screens = Screens::parse(&pe).expect("描述符+音频槽表");
    assert_eq!(screens.audio_for(0).expect("Title 音频槽").music, None);

    // 返回/失败面：无路径（Unsupported 登记在表，不在代码里猜）。
    let p = pageface::page(0).expect("Title 页登记");
    assert!(matches!(
        p.flow().return_path,
        FaceState::Unsupported { .. }
    ));
    assert_eq!(PageFlow::unsupported(0).count(), 1);
}

// ─────────────────────────
// 1 Loading
// ─────────────────────────

/// Loading：零按钮零 case；入屏→（装载完成）切对局；失败面=装载态门弹窗
/// 请求 0x80（显示链 Unsupported）。
#[test]
fn page_loading_state_machine() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let root = build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 1);
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 2);
    assert_eq!(rt.mgr.arena.find_child("Loading"), Some(root), "屏根名建入");

    rt.mgr.switch_screen(1).expect("入场 Loading");
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(1), PagePhase::Active);
    assert_eq!(
        flow.trajectory(1),
        vec![PagePhase::Absent, PagePhase::Built, PagePhase::Active],
        "Loading 注册表空（E-0102[1]）——无注册相位"
    );
    // 状态机面：零 case（路由拒）+ 槽55 对表在档（E-0165）。
    assert!(matches!(
        rt.mgr.route_case(1, 0),
        Err(RouteError::UnknownCase { screen: 1, .. })
    ));
    assert!(war3::fdf::slot55::bind_table_for(1).is_some());
    assert_eq!(rt.mgr.screen(1).unwrap().field_domain.bound_count(), 13);

    // 失败面：装载态门 setter 取串站（缓冲容量 0x80 在档；UI 运行面已落
    // dialog::face——沿留未决=DISPLAY_UI_RESIDUALS）。
    let req = rt.mgr.request_popup(1, None).expect("Loading 取串站行");
    assert_eq!(req.buffer_size, Some(0x80));
    assert!(ext_events(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::PopupRequested {
            screen: 1,
            case: None,
            buffer_size: Some(0x80),
            ..
        }
    )));
    assert!(popupface::DISPLAY_UI_RESIDUALS.contains("E-0246"));

    // 装载完成 → 屏 2（本模型只承载 glue 侧切屏；对局交接归 P2/E-0212）。
    rt.mgr.switch_screen(2).expect("装载完成切 MainMenu");
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(1), PagePhase::Exited);
    assert_eq!(PageFlow::unsupported(1).count(), 2);
}

// ─────────────────────────
// 2 MainMenu
// ─────────────────────────

/// MainMenu：按钮→延迟写→case0x19 消费的往返（SP/Options 两目标）、
/// 退出链、弹窗请求（窗型 0x200/0x100）。
#[test]
fn page_main_menu_state_machine() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [2u8, 3, 4] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(2).expect("入场 MM");
    // 按钮面：注册对名逐名在帧树（E-0102[2] 8 名对）。
    for name in [
        "SinglePlayerButton",
        "BattleNetButton",
        "LocalAreaNetworkButton",
        "OptionsButton",
        "CreditsButton",
        "ExitButton",
        "RealmSelectOKButton",
        "RealmSelectCancelButton",
    ] {
        assert!(
            rt.screens[2].as_ref().unwrap().node(name).is_some(),
            "MM 注册控件 {name} 不在帧树"
        );
    }
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(2), PagePhase::Active);
    assert!(
        flow.trajectory(2).contains(&PagePhase::Registered),
        "注册相位在轨迹"
    );

    // SinglePlayerButton → case0 → +0x250=4（Armed）→ case0x19 消费 → SP。
    rt.click_control(2, "SinglePlayerButton");
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::DelayedWrite {
            screen: 2,
            value: 4
        }
    )));
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(2), PagePhase::Armed, "延迟写后悬置");

    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(4));
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(2), PagePhase::Exited);
    assert_eq!(flow.phase(4), PagePhase::Active);

    // 返回 MM（再入=Exited→Active）→ OptionsButton → case4 → 延迟 3 → 消费。
    rt.mgr.switch_screen(2).expect("回 MM");
    assert_eq!(assert_clean(&rt).phase(2), PagePhase::Active);
    rt.click_control(2, "OptionsButton");
    assert_eq!(assert_clean(&rt).phase(2), PagePhase::Armed);
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(3));

    // 退出链 case0xc（形状级：ExitRequested，不切屏）。
    rt.mgr.switch_screen(2).expect("回 MM");
    rt.dispatch_case(2, 0x0c, 0);
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::ExitRequested { .. })));
    assert_eq!(rt.mgr.current, Some(2), "退出链不改变本模型当前屏");

    // 失败面：Credits 装载失败 0x200 / kind 分流 0x100（显示链 Unsupported）。
    assert_eq!(
        rt.mgr.request_popup(2, Some(0x05)).map(|r| r.buffer_size),
        Some(Some(0x200))
    );
    assert_eq!(
        rt.mgr.request_popup(2, Some(0x15)).map(|r| r.buffer_size),
        Some(Some(0x100))
    );
    assert_eq!(
        rt.mgr.request_popup(2, Some(0x00)).map(|r| r.buffer_size),
        None,
        "case0 无站点行"
    );
    assert_clean(&rt);
    assert_eq!(PageFlow::unsupported(2).count(), 2);
}

// ─────────────────────────
// 4 SinglePlayer
// ─────────────────────────

/// SinglePlayer：五模式按钮→模式字段→case0x1a 消费；Cancel（模式 2）回 MM；
/// 未写字段=FieldUnset（构造初值不猜）；档案弹窗 0x200。
#[test]
fn page_single_player_state_machine() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [2u8, 4, 5] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(4).expect("入场 SP");
    for name in [
        "CancelButton",
        "CampaignButton",
        "LoadSavedButton",
        "ViewReplayButton",
        "SkirmishButton",
        "AddProfileButton",
        "DeleteProfileButton",
        "SelectProfileButton",
    ] {
        assert!(
            rt.screens[4].as_ref().unwrap().node(name).is_some(),
            "SP 注册控件 {name} 不在帧树"
        );
    }
    // CustomCampaignButton 只在 War3xLocal 生效档增补（E-0166② 44 声明）；
    // 基档 war3.mpq 缺席 → 注册序 NameMissed（证据事实，不补造帧）。
    assert!(
        rt.screens[4]
            .as_ref()
            .unwrap()
            .node("CustomCampaignButton")
            .is_none(),
        "基档无 CustomCampaignButton"
    );
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::NameMissed { screen: 4, name } if name == "CustomCampaignButton"
    )));

    // SkirmishButton → 模式 5 → Armed → case0x1a 消费 → Skirmish。
    rt.click_control(4, "SkirmishButton");
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::ModeSelected { id: 5 })));
    assert_eq!(assert_clean(&rt).phase(4), PagePhase::Armed);
    rt.dispatch_case(4, cases::SP_EXIT_CASE, 0);
    assert_eq!(rt.mgr.current, Some(5), "模式 id=目标屏枚举");
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(4), PagePhase::Exited);
    assert!(ext_events(&rt)
        .iter()
        .any(|e| matches!(e, ExtEvent::LeaveFlagSet { screen: 4, .. })));

    // 回 SP 后 Cancel（模式 2）→ 回 MM。
    rt.mgr.switch_screen(4).expect("回 SP");
    rt.click_control(4, "CancelButton");
    rt.dispatch_case(4, cases::SP_EXIT_CASE, 0);
    assert_eq!(rt.mgr.current, Some(2), "Cancel→MainMenu");

    // 未写字段：FieldUnset（构造初值未证）；相位不变、零违规。
    let mut fresh = EventRuntime::new();
    fresh.mgr.set_ready();
    build_fdf_screen(&mut fresh, &compiler, &dfa, &faces, 4);
    fresh.mgr.switch_screen(4).expect("入场 SP");
    assert_eq!(
        fresh.mgr.consume_delayed_single_player(),
        Err(BuildError::FieldUnset {
            screen: 4,
            field: cases::MODE_ID_FIELD
        })
    );
    let flow = assert_clean(&fresh);
    assert_eq!(flow.phase(4), PagePhase::Active, "未消费=留屏");

    // 档案失败面：添加上限/删除确认两行（窗型 0x200）。
    assert_eq!(
        rt.mgr.request_popup(4, Some(0x07)).map(|r| r.buffer_size),
        Some(Some(0x200))
    );
    assert_eq!(
        rt.mgr.request_popup(4, Some(0x08)).map(|r| r.buffer_size),
        Some(Some(0x200))
    );
    assert_eq!(PageFlow::unsupported(4).count(), 1);
}

// ─────────────────────────
// 3 Options（Settings）
// ─────────────────────────

/// Options：三 tab 相位（0xf/0x12/0x11）+ OK/Cancel 同目标延迟写 2 + ESC=Cancel
/// 同体；设备族弹窗请求 0x200。
#[test]
fn page_options_state_machine() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [2u8, 3] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(3).expect("入场 Options");
    for name in [
        "GameplayButton",
        "VideoButton",
        "SoundButton",
        "OKButton",
        "CancelButton",
    ] {
        assert!(
            rt.screens[3].as_ref().unwrap().node(name).is_some(),
            "Options 注册控件 {name} 不在帧树"
        );
    }

    // tab 三段序：选择→0xf→0x12→0x11（相位即槽3 case，E-0167②）。
    rt.click_control(3, "GameplayButton");
    for phase in [0x0f_u32, 0x12, 0x11] {
        rt.dispatch_case(3, phase, 0);
    }
    assert_eq!(rt.tab_seq.current, Some(0), "三段序完成");
    assert_eq!(
        assert_clean(&rt).phase(3),
        PagePhase::Active,
        "tab 切换不是屏相位"
    );

    // OK：写偏好+延迟 +0x180=2（Armed）→ case0x16 消费 → MM。
    rt.click_control(3, "OKButton");
    assert!(rt.mgr.log.iter().any(|e| matches!(
        e,
        ScreenEvent::DelayedWrite {
            screen: 3,
            value: 2,
            ..
        }
    )));
    assert_eq!(assert_clean(&rt).phase(3), PagePhase::Armed);
    rt.dispatch_case(3, 0x16, 0);
    assert_eq!(rt.mgr.current, Some(2));
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(3), PagePhase::Exited);
    assert!(flow.trajectory(3).contains(&PagePhase::Armed));

    // Cancel：回滚读+同目标延迟写 2（E-0121④）；ESC=Cancel 同体（E-0167⑥）。
    rt.mgr.switch_screen(3).expect("回 Options");
    rt.click_control(3, "CancelButton");
    assert!(rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::RollbackRead { .. })));
    assert_eq!(assert_clean(&rt).phase(3), PagePhase::Armed);
    rt.dispatch_case(3, 0x16, 0);
    assert_eq!(rt.mgr.current, Some(2), "Cancel 与 OK 同目标");

    // 设备判定取串站（槽11 渲染覆写，非 case 通道）：缓冲容量 0x200。
    assert_eq!(
        rt.mgr.request_popup(3, None).map(|r| r.buffer_size),
        Some(Some(0x200))
    );
    assert_eq!(PageFlow::unsupported(3).count(), 1);
}

// ─────────────────────────
// 8 LocalMultiplayerJoin
// ─────────────────────────

/// LMJoin：退场路武装（目标字段驱动→停 Armed）；Create/Load 的装载准备路
/// 无 SetScreen 证据=结构化 Unsupported（不切屏）；弹窗窗型不可辨。
#[test]
fn page_lm_join_state_machine() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [8u8, 9] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(8).expect("入场 LMJoin");
    for name in ["CreateButton", "LoadButton", "JoinButton", "CancelButton"] {
        assert!(
            rt.screens[8].as_ref().unwrap().node(name).is_some(),
            "LMJoin 注册控件 {name} 不在帧树"
        );
    }
    assert_eq!(assert_clean(&rt).phase(8), PagePhase::Active);

    // 退场路 case0x0d：|=1+SetScreen（目标=字段驱动）→ ExitSwitchArmed。
    rt.mgr.route_case(8, 0x0d).expect("case0x0d 路由");
    assert!(ext_events(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::ExitSwitchArmed {
            screen: 8,
            code: 0x0d,
            ..
        }
    )));
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(8), PagePhase::Armed, "目标未证=停 Armed");
    assert_eq!(rt.mgr.current, Some(8), "武装不切屏");
    // |=1 为该 case 体 inline 形（E-0125 行文「退场路 |=1+FUN_6f2e6520」），
    // 不并入 E-0123 的 LEAVE_FLAG_CASES 8 项表——按行文断言，不伪写旗标。
    assert!(ext_events(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::CaseRouted {
            screen: 8,
            code: 0x0d,
            summary,
            ..
        } if summary.contains("|=1")
    )));

    // Create(case0)/Load(case1)/Cancel(case3)：装载准备族，无 SetScreen 行。
    for code in [0x00u32, 0x01, 0x03] {
        rt.mgr.route_case(8, code).expect("装载准备路路由");
        assert_eq!(rt.mgr.current, Some(8), "case {code:#x} 不切屏（未证目标）");
    }
    assert!(ext_events(&rt)
        .iter()
        .any(|e| matches!(e, ExtEvent::CaseRouted { code: 0x00, .. })));

    // 失败面：Create 路取串站（E-0246 §B/F1 补齐三元组——0x200/
    // NETERROR_NOPLAYERNAMESPECIFIED+DialogChain 显示链关联）。
    let req = rt
        .mgr
        .request_popup(8, Some(0x00))
        .expect("Create 取串站行");
    assert_eq!(req.buffer_size, Some(0x200), "E-0246 钉值");
    assert_eq!(
        req.display,
        DisplayLink::DialogChain,
        "请求面携带显示链关联"
    );
    assert!(ext_events(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::PopupRequested {
            screen: 8,
            case: Some(0x00),
            buffer_size: Some(0x200),
            display: DisplayLink::DialogChain,
        }
    )));
    assert_eq!(
        popupface::outcome_at(8, Some(0x00)).map(|s| s.display),
        Some(DisplayLink::DialogChain)
    );
    assert_clean(&rt);
    assert_eq!(PageFlow::unsupported(8).count(), 2);
}

// ─────────────────────────
// 9 LocalMultiplayerCreate
// ─────────────────────────

/// LMCreate：Cancel case1=FUN_6f2e42f0(8) 直切 LMJoin（唯一已证返回目标）；
/// 退场旗标 0x07/0x0a（0x0a 同时武装 SetScreen）；Play/弹窗=Unsupported。
#[test]
fn page_lm_create_state_machine() {
    let (dfa, faces, compiler, _defs, _game) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for i in [9u8, 8] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, i);
    }
    rt.mgr.switch_screen(9).expect("入场 LMCreate");
    for name in [
        "PlayButton",
        "CancelButton",
        "AdvancedOptionsButton",
        "MapInfoButton",
    ] {
        assert!(
            rt.screens[9].as_ref().unwrap().node(name).is_some(),
            "LMCreate 注册控件 {name} 不在帧树"
        );
    }

    // Cancel：参数 8=LocalMultiplayerJoin（单源常量与构建器名对合）。
    assert_eq!(
        screenmgr::route::LM_CREATE_CANCEL_TARGET,
        8,
        "直切实参=屏枚举"
    );
    assert_eq!(
        war3::glue::builders::builder(8).map(|b| b.frame_def),
        Some("LocalMultiplayerJoin")
    );
    rt.mgr.route_case(9, 0x01).expect("Cancel 直切");
    assert_eq!(rt.mgr.current, Some(8), "Cancel→LMJoin");
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(9), PagePhase::Exited);
    assert_eq!(flow.phase(8), PagePhase::Active);

    // 回 LMCreate：case7 只置轻退场旗标（不武装、不切屏）。
    rt.mgr.switch_screen(9).expect("回 LMCreate");
    rt.mgr.route_case(9, 0x07).expect("case7 路由");
    assert_eq!(assert_clean(&rt).phase(9), PagePhase::Active);
    assert!(rt.mgr.leave_flag & 1 != 0);

    // case0x0a：旗标+SetScreen（目标字段驱动）→ Armed，不切屏。
    rt.mgr.route_case(9, 0x0a).expect("case0x0a 路由");
    assert_eq!(assert_clean(&rt).phase(9), PagePhase::Armed);
    assert_eq!(rt.mgr.current, Some(9));

    // Play/弹窗：Unsupported（Play 归 P3；LMC c4 站 size 未录→buffer=None）。
    rt.mgr.route_case(9, 0x00).expect("Play 路由");
    assert_eq!(rt.mgr.current, Some(9), "Play 不在此模型切屏");
    assert_eq!(
        rt.mgr.request_popup(9, Some(0x04)).map(|r| r.buffer_size),
        Some(None),
        "case4 站 size 未录（key=SLOW——E-0246 §B）"
    );
    assert_eq!(
        rt.mgr.request_popup(9, Some(0x06)).map(|r| r.buffer_size),
        Some(Some(0x200)),
        "case6=0x200/NETERROR_DEFAULTERROR+ERROR_ID_GAMENOTFOUND（E-0246 §B）"
    );
    assert_clean(&rt);
    assert_eq!(PageFlow::unsupported(9).count(), 2);
}

// ─────────────────────────
// 11 面闭合 + 失败/返回面聚合
// ─────────────────────────

/// 任务七页：11 面逐面有登记；按钮/状态机面闭合；命中面 Pending；
/// 每页至少一条 Unsupported 分支。
#[test]
fn task_pages_eleven_faces_closed() {
    for screen in [0u8, 1, 2, 3, 4, 8, 9] {
        let page = pageface::page(screen).unwrap_or_else(|| panic!("屏 {screen} 页登记"));
        let faces = page.faces();
        assert_eq!(faces.len(), 11);
        for (name, state) in faces {
            match state {
                FaceState::Pending { blocker, hole } => {
                    assert!(
                        !blocker.is_empty() && !hole.is_empty(),
                        "屏 {screen} {name}"
                    )
                }
                FaceState::Closed { surface, evidence } => {
                    assert!(
                        !surface.is_empty() && !evidence.is_empty(),
                        "屏 {screen} {name}"
                    )
                }
                FaceState::Unsupported { reason } => {
                    assert!(!reason.is_empty(), "屏 {screen} {name}")
                }
            }
        }
        assert!(
            matches!(page.hit_area, FaceState::Pending { .. }),
            "屏 {screen} 命中面必须 Pending（E-0101 未决⑥）"
        );
        assert!(matches!(page.flow().buttons, FaceState::Closed { .. }));
        assert!(matches!(
            page.flow().state_machine,
            FaceState::Closed { .. }
        ));
        assert!(PageFlow::unsupported(screen).count() > 0);
    }
    // 页集与支持域全等（工具面不漂移）。
    let mut pages: Vec<u8> = pageface::PAGES.iter().map(|p| p.screen).collect();
    pages.sort_unstable();
    assert_eq!(pages, screenmgr::SUPPORTED_SCREENS.to_vec());
}

/// 失败/返回面：无行=不报请求；显示链保持 Unsupported；路由拒不在支持域的屏。
#[test]
fn failure_and_return_are_structured() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    // 无弹窗行的 case 不产生请求事件（不把 None 解释成「已处理」）。
    let before = rt.mgr.log.len();
    assert_eq!(rt.mgr.request_popup(2, Some(0x00)), None);
    assert_eq!(rt.mgr.log.len(), before, "无行零副作用");
    // 未支持屏（16 BNChatroom/17 QuickReplayDialog）路由显式拒绝
    // （10 LMLoad 已扩入支持域——E-0270/E-0271 消费刀）。
    assert_eq!(
        rt.mgr.route_case(16, 0x00),
        Err(RouteError::ScreenUnsupported(16))
    );
    assert_eq!(
        rt.mgr.route_case(17, 0x00),
        Err(RouteError::ScreenUnsupported(17))
    );
    // 弹窗 UI 面=已落 dialog::face（运行面）+沿留未决结构化声明（四子面）。
    assert!(popupface::DISPLAY_UI_RESIDUALS.contains("E-0246"));
    assert!(popupface::DISPLAY_UI_RESIDUALS.contains("未决①"));
    assert!(popupface::DISPLAY_UI_RESIDUALS.contains("未决⑤"));
    // LMJoin Create 屏切换与 LMCreate Play 分支逐条登记（不是注释）。
    for screen in [8u8, 9] {
        assert!(PageFlow::unsupported(screen)
            .any(|b| b.branch.contains("屏切换") || b.branch.contains("Play")));
    }
}
