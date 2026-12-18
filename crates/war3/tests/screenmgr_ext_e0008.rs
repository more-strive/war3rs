//! 屏幕扩展+音频接线刀（P1 前端实装班续班·线三）证据检查：screenmgr 扩屏段
//! + SetScreen 过渡音频接线（纯消费，零新 E-ID 起）。
//!
//! 消费 E-ID：E-0008（SetScreen 状态机+24 屏枚举+描述符/音频槽表锚）、
//! E-0029/E-0129（屏→音频描述符表+AudioDirector enter_screen/leave_screen
//! 编排面+SetScreen 体已证音频锚四件）、E-0063（SetScreen 20 调用点/退场路
//! 字段驱动形态）、E-0123（Skirmish/Campaign/CustomCampaign/LMCreate 四屏 51
//! case+模式全局三写点+离场旗标分档）、E-0125（LMJoin/GameChatroom 33 case
//! +两屏不写模式全局负断言）、E-0126（ViewReplay/LoadSaved/ScoreScreen 36
//! 事件+模式全局第四写点族+SS 0x11 哨兵+Cancel 直切族参数 4）、E-0064（RTTI
//! 类名/槽30 入场 id/按钮锚）、E-0166（SS 槽55 三元组表+生效档差异）、
//! E-0102/E-0108（注册对/控件族派生表）。真档语料
//! `testdata/WarcraftIIIFrozenThrone`，动前核哈希；语料缺失 skip-with-reason。
//!
//! **屏根名建入段**（2026-11-13 P1 续三班线B：屏根名登记缺位修复刀追加测，
//! ⑩/⑪ 节）：E-0166⑤ 建入端 FUN_6f09fee0 锚语义消费——build_screen 屏根
//! 帧名库内默认建入（支持域全表断言+真档锚定链对拍：建屏→根名可查→SetPoint
//! 锚定屏根名帧可解析出 quad）+ DirectSwitch 音频序盘点沿留（见
//! screenmgr.rs 追加段头注记，零行为改动）。

mod common;

use common::sha256;
use std::path::Path;
use war3::audio::{
    AudioDirector, BackendCall, LoopFrameState, NameResolver, RecordingBackend,
    ScreenMusicOutcome,
};
use war3::fdf::cframe::{def_node_from_tree, DefNode, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, SlotQuadEval};
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::cases;
use war3::glue::events::{self, SubsetCheck};
use war3::glue::screenmgr::{self, BuildError, ExtEvent, GlueMgr, RouteError};
use war3::glue::Screens;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::{backdrop_background, walk_screen};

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

/// Game.dll 活档（哈希门）；缺失 → None（skip-with-reason 合法，任务书口径）。
fn game_dll() -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join("Game.dll");
    if !p.exists() {
        eprintln!("skip-with-reason: 真档缺失 {p:?}（语料未就位）");
        return None;
    }
    let data = std::fs::read(&p).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    Some(data)
}

/// E-0029 描述符表（真档 Game.dll；'static 泄漏承载，循 audio_backend 先例）。
fn screens() -> Screens<'static> {
    let Some(data) = game_dll() else {
        panic!("Game.dll 在场性已由调用方保证")
    };
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let pe = Box::leak(Box::new(PeImage::parse(leaked).expect("PE 解析")));
    Screens::parse(pe).expect("描述符表解析")
}

/// 真档注册表绑定（War3Patch.mpq war3skins 安装后只读流；循 audio_backend 先例）。
fn patch_resolver() -> impl Fn(&str) -> Option<String> {
    let mut archive =
        Archive::open(&Path::new(INSTALL).join("War3Patch.mpq")).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let skins = archive
        .read_file(&crypt, b"UI\\war3skins.txt")
        .expect("patch war3skins.txt 抽取");
    let mut flow = war3::assetflow::AssetFlow::open(&[Path::new(INSTALL).join("War3Patch.mpq")])
        .expect("开源");
    flow.install_skins_content(&skins);
    move |name: &str| flow.resolve_hit(name).ok()
}

fn recording_director<R: NameResolver>(resolver: R) -> AudioDirector<RecordingBackend, R> {
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver,
        // 位字＝进程单源（承载形乙·audio 台账轮 82）；本套件只读初值门（无字值
        // 变化，免串行闸）。进程初值即全开——构造零置字。
        master_flags: war3::audio::category::WordView,
        master_alt_gate: true,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: true,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    }
}

/// 真档 FDF 语料（基档 war3.mpq：FrameDef.toc 63 项+三模板档；p1_menu_chain
/// 先例。生效档勘正见 E-0166 ⑥——本文件断言面按基档在案名如实区分）。
fn corpus() -> Option<(TreeCompiler, Dfa, ValueFaces, Definitions)> {
    let game = game_dll()?;
    let mpq_path = Path::new(INSTALL).join("war3.mpq");
    if !mpq_path.exists() {
        eprintln!("skip-with-reason: war3.mpq 缺失（语料未就位）");
        return None;
    }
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
    assert_eq!(defs.sources().len(), 66);
    let compiler = defs.compiler().expect("编译器");
    Some((compiler, dfa, faces, defs))
}

/// 合成定义树（帧名+类型对；类型按 E-0108 派生表路由域）。
fn defs(frames: &[(&str, &str)]) -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None, // 屏根由工厂建；子树挂屏根
        name: None,
        children: frames
            .iter()
            .map(|(n, k)| DefNode {
                fdf_kind: Some((*k).to_string()),
                tree_id: None,
                name: Some((*n).to_string()),
                children: vec![],
            })
            .collect(),
    }
}

const BTN: &str = "GLUETEXTBUTTON";

/// 首批屏合成树（E-0166 ①/② 名集；与 screenmgr.rs 内文件测试同形）。
fn first_batch_defs(index: u8) -> DefNode {
    match index {
        2 => defs(&[
            ("WarCraftIIILogo", "SPRITE"),
            ("RealmSelect", "FRAME"),
            ("ControlLayer", "FRAME"),
            ("SinglePlayerButton", BTN),
            ("BattleNetButton", BTN),
            ("LocalAreaNetworkButton", BTN),
            ("OptionsButton", BTN),
            ("CreditsButton", BTN),
            ("ExitButton", BTN),
            ("RealmSelectOKButton", BTN),
            ("RealmSelectCancelButton", BTN),
            ("RealmButton", "GLUEBUTTON"),
            ("RealmListContainer", "FRAME"),
        ]),
        4 => defs(&[
            ("CancelButton", BTN),
            ("CampaignButton", BTN),
            ("LoadSavedButton", BTN),
            ("ViewReplayButton", BTN),
            ("SkirmishButton", BTN),
            ("CustomCampaignButton", BTN),
            ("AddProfileButton", BTN),
            ("DeleteProfileButton", BTN),
            ("SelectProfileButton", BTN),
        ]),
        _ => panic!("首批屏 {index} 未备树"),
    }
}

/// 各扩屏合成树（帧名=各屏 case 表 Fdf 注册行名；SS 行=E-0166 ③ 实名域抽子）。
fn ext_defs(index: u8) -> DefNode {
    match index {
        5 => defs(&[
            ("AdvancedOptionsButton", BTN),
            ("MapInfoButton", BTN),
            ("PlayGameButton", BTN),
            ("CancelButton", BTN),
        ]),
        6 => defs(&[("OKButton", BTN), ("CancelButton", BTN)]),
        7 => defs(&[("BackButton", BTN)]),
        8 => defs(&[
            ("CreateButton", BTN),
            ("LoadButton", BTN),
            ("JoinButton", BTN),
            ("CancelButton", BTN),
        ]),
        9 => defs(&[
            ("PlayButton", BTN),
            ("CancelButton", BTN),
            ("AdvancedOptionsButton", BTN),
            ("MapInfoButton", BTN),
        ]),
        11 => defs(&[("StartGameButton", BTN), ("CancelButton", BTN)]),
        12 => defs(&[
            ("ScoreScreenOkButton", BTN),
            ("ScoreScreenElapsedTimeValue", "TEXT"),
        ]),
        13 => defs(&[("OKButton", BTN), ("CancelButton", BTN)]),
        14 => defs(&[("OKButton", BTN), ("CancelButton", BTN)]),
        _ => panic!("非扩屏段屏 {index}"),
    }
}

/// 就绪+九屏全构建的管理器（合成树）。
fn ready_mgr_with_ext_screens() -> GlueMgr {
    let mut m = GlueMgr::new();
    m.set_ready();
    for i in screenmgr::EXTENDED_BATCH {
        m.build_screen(i, Some(&ext_defs(i)))
            .unwrap_or_else(|e| panic!("屏 {i} 构建：{e:?}"));
    }
    m
}

/// 提取扩屏段事件。
fn ext_events(m: &GlueMgr) -> Vec<&ExtEvent> {
    m.log
        .iter()
        .filter_map(|e| match e {
            war3::glue::screenmgr::ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect()
}

// ─────────────────────────
// ① 扩屏构建门与工厂链（E-0008 枚举 × E-0064 RTTI × 既有工厂链）
// ─────────────────────────

#[test]
fn ext_gate_and_factory_chain() {
    let mut m = GlueMgr::new();
    // 门未开 → NotReady（扩屏段同守既有就绪门）。
    assert_eq!(
        m.build_screen(5, Some(&ext_defs(5))),
        Err(BuildError::NotReady)
    );
    m.set_ready();
    // 九屏逐屏构建（既有工厂链：惰性解析→构建器→FDF 装载→槽55/名绑定）。
    let expect_class: [(u8, &str); 9] = [
        (5, "CSkirmish"),
        (6, "CCustomCampaignMenu"),
        (7, "CCampaignMenu"),
        (8, "CLocalMultiplayerJoin"),
        (9, "CLocalMultiplayerCreate"),
        (11, "CGameChatroom"),
        (12, "CScoreScreen"),
        (13, "CViewReplayScreen"),
        (14, "CLoadSavedGameScreen"),
    ];
    for (i, class) in expect_class {
        m.build_screen(i, Some(&ext_defs(i)))
            .unwrap_or_else(|e| panic!("屏 {i} 构建：{e:?}"));
        let s = m.screen(i).expect("屏对象在册");
        assert_eq!(s.class, class, "屏 {i} RTTI 类名（E-0064 主表）");
        assert_eq!(s.index, i);
    }
    let built: Vec<(u8, &str)> = m
        .log
        .iter()
        .filter_map(|e| match e {
            war3::glue::screenmgr::ScreenEvent::ScreenBuilt { index, class, .. } => {
                Some((*index, *class))
            }
            _ => None,
        })
        .collect();
    assert_eq!(built.len(), 9, "九屏 ScreenBuilt 事件");
    // 槽55 字段域：SS（12）E-0166 表+扩屏八页 E-0243 扩表（2026-11-17 消费
    // 刀接入——合成树名稀疏，命中数按树内容；对表在案=装载通道激活，逐屏
    // 绑定语义归 tests/slot55_ext_e0243.rs 真档面）。
    for i in [5u8, 6, 7, 8, 9, 11, 13, 14] {
        let s = m.screen(i).unwrap();
        assert!(
            war3::fdf::slot55::bind_table_for(i).is_some(),
            "屏 {i} E-0243 扩表在案"
        );
        assert!(
            !s.name_bindings.is_empty(),
            "屏 {i} 名绑定在册（装载通道仍在）"
        );
    }
    let ss = m.screen(12).unwrap();
    assert_eq!(
        ss.field_domain.bound_count(),
        2,
        "SS 合成树两实名均绑（ScoreScreenOkButton +0x278 / ElapsedTimeValue +0x28c，E-0166 ③）"
    );
    // 未扩屏仍显式拒绝：16 BNChatroom（返回路径未闭合）/ 17
    // QuickReplayDialog / 18 QuickReplayConfirmDialog。10 LMLoad 已随
    // 2026-11-18 E-0270/E-0271 消费刀扩入（LM_LOAD_BATCH）。
    for i in [16u8, 17, 18] {
        assert_eq!(
            m.build_screen(i, Some(&ext_defs(5))),
            Err(BuildError::UnimplementedScreen(i)),
            "屏 {i} 在扩屏段外（无已产品化 case 语义表或返回路径锚）"
        );
    }
}

// ─────────────────────────
// ② case 路由形状保真（消费 glue::cases 既有表）
// ─────────────────────────

#[test]
fn ext_case_routing_shape_fidelity() {
    let mut m = ready_mgr_with_ext_screens();
    // 每屏代表性分支：路由事件四字段必须逐字段等于 cases 查询表行（形状级
    // 如实承载：handler=0/Partial/summary 原样）。
    let reps: [(u8, u32); 14] = [
        (5, 0x09),  // AdvancedOptionsButton（Fdf；76B 轻量未决⑤形状）
        (5, 0x0b),  // PlayGameButton（Fdf）
        (5, 0x08),  // Partial 形状级（体 499B 语义未开）
        (6, 0x00),  // OKButton
        (6, 0x02),  // 地图选择列表（地图认证图标族）
        (7, 0x00),  // BackButton（inline handler 0）
        (7, 0x08),  // 难度分支
        (8, 0x02),  // JoinButton
        (9, 0x00),  // PlayButton
        (11, 0x00), // StartGameButton
        (11, 0x12), // 网络/会话注销
        (12, 0x00), // Tab0（Direct 原语形）
        (13, 0x00), // OKButton
        (14, 0x00), // OKButton
    ];
    for (screen, code) in reps {
        m.route_case(screen, code)
            .unwrap_or_else(|e| panic!("路由 {screen}#{code}：{e:?}"));
    }
    let routed: Vec<(u8, u32, u32, cases::Confidence)> = ext_events(&m)
        .into_iter()
        .filter_map(|e| match e {
            ExtEvent::CaseRouted {
                screen,
                code,
                handler_va,
                confidence,
                ..
            } => Some((*screen, *code, *handler_va, *confidence)),
            _ => None,
        })
        .collect();
    assert_eq!(routed.len(), reps.len());
    for (screen, code) in reps {
        let entry = screenmgr::case_for_screen(screen, code).expect("cases 表行在案");
        let hit = routed
            .iter()
            .find(|(s, c, _, _)| s == &screen && c == &code)
            .expect("路由事件在册");
        let (_, _, va, conf) = hit;
        assert_eq!(va, &entry.handler_va, "{screen}#{code} handler_va 原样");
        assert_eq!(conf, &entry.confidence, "{screen}#{code} confidence 原样");
    }
    // 锚值直对（表常量消费面）：
    let (_, _, va11_12, _) = routed
        .iter()
        .find(|(s, c, _, _)| s == &11 && c == &0x12)
        .expect("chatroom c12");
    assert_eq!(*va11_12, cases::FN_NET_LOGOUT);
    let (_, _, va7_8, _) = routed
        .iter()
        .find(|(s, c, _, _)| s == &7 && c == &0x08)
        .expect("campaign c8");
    assert_eq!(*va7_8, cases::CAMPAIGN_DIFFICULTY_GATE);
    let (_, _, va5_9, _) = routed
        .iter()
        .find(|(s, c, _, _)| s == &5 && c == &0x09)
        .expect("skirmish c9");
    assert_eq!(*va5_9, cases::FN_ADV_OPTIONS_SKIRMISH);
    // 表外 case 显式错（各屏 case 集=摘要在案全集）。
    assert_eq!(
        m.route_case(5, 0x0f),
        Err(RouteError::UnknownCase {
            screen: 5,
            code: 0x0f
        })
    );
    // 首批屏不经扩屏 case 表（MainMenu 路由=既有延迟/全局请求面——查表 None）。
    assert_eq!(
        m.route_case(2, 0x00),
        Err(RouteError::UnknownCase {
            screen: 2,
            code: 0x00
        })
    );
}

// ─────────────────────────
// ③ 离场旗标与游戏模式全局写（E-0123 结构表 + E-0126 第四写点族）
// ─────────────────────────

#[test]
fn ext_leave_flags_and_game_mode_writes() {
    // Skirmish case1：轻退场 |=1（LEAVE_FLAG_CASES 命中）。
    let mut m = ready_mgr_with_ext_screens();
    m.route_case(5, 0x01).unwrap();
    assert_eq!(m.leave_flag, 1, "轻退场位面 |=1");
    assert!(m.suspend, "位0 同步 SUSPEND 布尔面");
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::LeaveFlagSet {
            screen: 5,
            code: 1,
            kind: cases::LeaveKind::Light
        })
    ));
    assert_eq!(m.global_request, None, "Skirmish 无模式写点");

    // LMCreate case7：轻退场共形对（与 Skirmish case1 同 handler）。
    let mut m = ready_mgr_with_ext_screens();
    m.route_case(9, 0x07).unwrap();
    assert_eq!(m.leave_flag, 1);
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::LeaveFlagSet {
            screen: 9,
            kind: cases::LeaveKind::Light,
            ..
        })
    ));

    // Campaign case0x10：全清 |=0xffff + 模式全局 7（行内序：旗先、模式写后）。
    let mut m = ready_mgr_with_ext_screens();
    m.route_case(7, 0x10).unwrap();
    assert_eq!(m.leave_flag, 0xffff, "全清位面 |=0xffff");
    assert!(m.suspend);
    assert_eq!(m.global_request, Some(7), "E-0123 Campaign case0x10=7");
    let evs = ext_events(&m);
    let flag_pos = evs
        .iter()
        .position(|e| matches!(e, ExtEvent::LeaveFlagSet { screen: 7, .. }))
        .expect("旗标事件");
    let mode_pos = evs
        .iter()
        .position(|e| {
            matches!(
                e,
                ExtEvent::GameModeWrite {
                    screen: 7,
                    value: 7,
                    ..
                }
            )
        })
        .expect("模式写事件");
    assert!(flag_pos < mode_pos, "行内序：|=0xffff 全清 → DAT=7");

    // CustomCampaign case5：装载准备模式 4（结构旗标表无此行——行内 |=1 形状
    // 留 CaseRouted summary 原样，不冒充结构行）。
    let mut m = ready_mgr_with_ext_screens();
    m.route_case(6, 0x05).unwrap();
    assert_eq!(m.global_request, Some(4), "E-0123 CustomCampaign case5=4");
    assert_eq!(m.leave_flag, 0, "结构表 (6,5) 无行——旗标面不动");
    // CustomCampaign case6：结构旗标行（Light）。
    m.route_case(6, 0x06).unwrap();
    assert_eq!(m.leave_flag, 1);

    // E-0126 第四写点族：VR case6=4 / LS case5=4。
    let mut m = ready_mgr_with_ext_screens();
    m.route_case(13, 0x06).unwrap();
    assert_eq!(m.global_request, Some(4), "E-0126 VR case6=4");
    m.route_case(14, 0x05).unwrap();
    assert_eq!(m.global_request, Some(4), "E-0126 LS case5=4");

    // E-0125 负断言（全 case 扫描）：LMJoin/GameChatroom 两屏均不写模式全局。
    let mut m = ready_mgr_with_ext_screens();
    for c in cases::LM_JOIN_CASES.iter().map(|c| c.code) {
        m.route_case(8, c).unwrap();
    }
    for c in cases::GAME_CHATROOM_CASES.iter().map(|c| c.code) {
        m.route_case(11, c).unwrap();
    }
    assert_eq!(
        m.global_request, None,
        "E-0125 事实①：对战房两屏不写模式全局"
    );
    assert!(
        !ext_events(&m)
            .iter()
            .any(|e| matches!(e, ExtEvent::GameModeWrite { .. })),
        "结构表负断言的事件面承载"
    );
}

// ─────────────────────────
// ④ 退场语义（Cancel 直切族 / 退场路武装 / SS 0x11 哨兵）
// ─────────────────────────

#[test]
fn ext_exit_semantics() {
    // VR/LS Cancel 直切族：参数 4=SinglePlayerMenu（已证目标；实际切屏）。
    let mut m = ready_mgr_with_ext_screens();
    m.build_screen(4, Some(&first_batch_defs(4)))
        .unwrap_or_else(|e| panic!("SP 构建：{e:?}"));
    m.set_screen(13, 0).unwrap();
    m.route_case(13, 0x01).unwrap();
    // DirectSwitch 登记+switch_to 生命周期序随后（E-0273——尾件 Ext=非 0xc
    // 特殊分支形状；DirectSwitch 本体在序内）。
    assert!(ext_events(&m).iter().any(|e| matches!(
        e,
        ExtEvent::DirectSwitch {
            screen: 13,
            target: 4
        }
    )));
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::NonScoreSpecialBranch { target: 4 })
    ));
    assert_eq!(m.current, Some(4), "VR Cancel → SinglePlayerMenu");
    assert!(m.screen(13).unwrap().unloaded, "旧屏 slot54 卸载位");
    m.set_screen(14, 0).unwrap();
    m.route_case(14, 0x01).unwrap();
    assert_eq!(m.current, Some(4), "LS Cancel → SinglePlayerMenu");
    // Skirmish Cancel 直切族（e0286b 体级）：case0x0c=FUN_6f2c8cd0→
    // FUN_6f2e45e0(4)——同值目标 4（+0x270 槽直切族第四员）。
    m.set_screen(5, 0).unwrap();
    m.route_case(5, 0x0c).unwrap();
    assert!(ext_events(&m).iter().any(|e| matches!(
        e,
        ExtEvent::DirectSwitch {
            screen: 5,
            target: 4
        }
    )));
    assert_eq!(m.current, Some(4), "Skirmish Cancel → SinglePlayerMenu");
    // 目标未构建 → 显式错（两步模型：构建→切换；直切路同守）。
    let mut m2 = ready_mgr_with_ext_screens();
    assert_eq!(
        m2.route_case(13, 0x01),
        Err(RouteError::ScreenUnsupported(4))
    );
    let mut m3 = ready_mgr_with_ext_screens();
    assert_eq!(
        m3.route_case(5, 0x0c),
        Err(RouteError::ScreenUnsupported(4)),
        "Skirmish Cancel 目标未构建同守"
    );

    // 退场路武装（handler==FN_SETSCREEN 行）：目标=字段驱动（E-0063 变量点），
    // 静态不定值不切屏——只登武装事件+CALLERS 字段偏移。
    let armed_expect: [(u8, u32, Option<u32>); 6] = [
        (5, 0x03, Some(0x270)),  // Skirmish（分发体同址 esi+0x270）
        (6, 0x09, None),         // CustomCampaign（分发体无同址调用点行，表如实）
        (8, 0x0d, Some(0x17c)),  // LMJoin（esi+0x17c）
        (9, 0x0a, Some(0x174)),  // LMCreate（esi+0x174）
        (13, 0x0a, Some(0x174)), // ViewReplay（esi+0x174）
        (14, 0x09, Some(0x174)), // LoadSaved（esi+0x174）
    ];
    for (screen, code, field) in armed_expect {
        let mut m = ready_mgr_with_ext_screens();
        m.route_case(screen, code).unwrap();
        assert!(
            matches!(
                ext_events(&m).last(),
                Some(ExtEvent::ExitSwitchArmed {
                    screen: s,
                    code: c,
                    arg_field: f,
                }) if *s == screen && *c == code && *f == field
            ),
            "{screen}#{code} 退场路武装（arg_field={field:?}）"
        );
        assert_eq!(
            m.current, None,
            "{screen}#{code} 静态不定值不切屏（不猜 E-0063 变量点目标）"
        );
    }

    // SS 退场哨兵（E-0126 事实①）：guard !=0x11 → 写 0x11；再路由 → 阻断。
    let mut m = ready_mgr_with_ext_screens();
    m.route_case(14, 0x05).unwrap(); // 全局=4（对局模式）
    m.route_case(12, 0x0d).unwrap();
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::ExitSentinelWritten {
            screen: 12,
            value: 0x11
        })
    ));
    assert_eq!(
        m.global_request,
        Some(cases::GAME_MODE_SENTINEL_IDLE),
        "退场族写 0x11 空闲/退出哨兵"
    );
    m.route_case(12, 0x0d).unwrap();
    assert!(
        matches!(
            ext_events(&m).last(),
            Some(ExtEvent::ExitSentinelGuardBlocked { screen: 12 })
        ),
        "重入门 guard：全局已 0x11 → 阻断"
    );
    assert_eq!(
        m.global_request,
        Some(cases::GAME_MODE_SENTINEL_IDLE),
        "阻断路不再写"
    );
}

// ─────────────────────────
// ⑤ 跨表一致性（cases 表 ↔ events case 集，扩屏九屏全量）
// ─────────────────────────

#[test]
fn ext_cross_table_consistency() {
    let tables: [(usize, &[cases::CaseEntry]); 9] = [
        (5, &cases::SKIRMISH_CASES),
        (6, &cases::CUSTOM_CAMPAIGN_CASES),
        (7, &cases::CAMPAIGN_CASES),
        (8, &cases::LM_JOIN_CASES),
        (9, &cases::LM_CREATE_CASES),
        (11, &cases::GAME_CHATROOM_CASES),
        (12, &cases::SCORE_SCREEN_CASES),
        (13, &cases::VIEW_REPLAY_CASES),
        (14, &cases::LOAD_SAVED_CASES),
    ];
    for (idx, table) in tables {
        let mut codes: Vec<u32> = table.iter().map(|c| c.code).collect();
        codes.sort_unstable();
        let events::Slot3Cases::Known(known) =
            events::slot3_cases(idx).unwrap_or_else(|| panic!("屏 {idx} case 集在案"))
        else {
            panic!("屏 {idx} 应为 Known case 集（E-0102 C 节）");
        };
        let mut known: Vec<u32> = known.to_vec();
        known.sort_unstable();
        assert_eq!(codes, known, "屏 {idx} cases 表 ↔ events Known 集全等");
        assert_eq!(
            events::registered_subset_of_cases(idx),
            SubsetCheck::Subset,
            "屏 {idx} 注册⊆case（E-0102 核心断言产品面）"
        );
    }
    // 扩屏段与支持门跨表：EXTENDED_BATCH 每屏在 SUPPORTED_SCREENS 且有路由表。
    for i in screenmgr::EXTENDED_BATCH {
        assert!(screenmgr::SUPPORTED_SCREENS.contains(&i));
    }
    assert_eq!(
        screenmgr::SUPPORTED_SCREENS.len(),
        screenmgr::FIRST_BATCH.len()
            + screenmgr::EXTENDED_BATCH.len()
            + screenmgr::LOADING_BATCH.len()
            + screenmgr::BNET_MAIN_BATCH.len()
            + screenmgr::LM_LOAD_BATCH.len()
    );
}

// ─────────────────────────
// ⑥ SS 槽55 真档语料对拍（E-0166 ③ 表；基档语料）
// ─────────────────────────

#[test]
fn ext_score_screen_slot55_corpus() {
    let Some((compiler, dfa, faces, _defs)) = corpus() else {
        return;
    };
    // ScoreScreenFrame 定义树（真档；BUILDERS[12].frame_def）。
    let tree = compiler
        .build("ScoreScreenFrame", &dfa, &faces)
        .expect("ScoreScreenFrame 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut m = GlueMgr::new();
    m.set_ready();
    let _root = m.build_screen(12, Some(&node)).expect("SS 构建");
    let s = m.screen(12).expect("屏对象");
    // E-0166 ⑥：基档（war3.mpq）缺 Local 生效档新增名
    // {ScoreScreenTeamColorButton(+0x27c)/TeamColorBackdrop(非字段)}——
    // TeamColorButton 如实 NameMiss 不绑。**实测注记**：TabTextSelected(+0x258)
    // 在基档语料树可解析（E-0166 ⑥ 明示基档 73 计数受 `Frame"TEXT"` 无空格
    // 声明漏计影响——该名基档在案与漏计注记自洽；「Local 增」表述为勘误候选，
    // 本测按基档语料实况断言）。
    assert_eq!(
        s.field_domain.get(0x27c),
        None,
        "基档缺 TeamColorButton（E-0166 ⑥）"
    );
    assert!(
        s.field_domain.get(0x258).is_some(),
        "TabTextSelected 基档语料可解析（E-0166 ⑥ 漏计注记自洽）"
    );
    // 基档在案名抽查（E-0166 ③ 表行）：固定名族+三 Loop 族首尾。
    let spot: [(&str, u32); 11] = [
        ("ScoreScreenPageTab", 0x24c),
        ("ScoreScreenBackground", 0x250),
        ("ScoreScreenTeamsButton", 0x1f4),
        ("ScoreScreenTabTextSelected", 0x258),
        ("ScoreScreenSaveReplayButton", 0x280),
        ("ScoreScreenReplaySavedButton", 0x284),
        ("ScoreScreenOkButton", 0x278),
        ("ScoreScreenElapsedTimeValue", 0x28c),
        ("ScoreScreenTabButton0", 0x1b8),
        ("ScoreScreen5ColumnButton0", 0x1cc),
        ("ScoreScreen4ColumnButton3", 0x1e4 + 3 * 4),
    ];
    for (name, off) in spot {
        let frame = m
            .arena
            .find_child(name)
            .unwrap_or_else(|| panic!("{name} 名注册缺失"));
        assert_eq!(
            s.field_domain.get(off),
            Some(frame),
            "{name} → +{off:#x}（E-0166 ③）"
        );
    }
    // 界算：固定行 9 中基档 8 绑（仅 TeamColorButton miss）+
    // Loop 4+5+4=13 → 字段域 21。
    assert_eq!(
        s.field_domain.bound_count(),
        21,
        "E-0166 ③ 表基档绑定界（32 条含非 FDF 行；FDF 通道基档=21）"
    );
    // 槽55 列族注册通道：列族 5..9 双注册（5Column/4Column 同事件基值）——
    // 事件面由 bind_table 产出 Slot55Bind 事件，抽查列族首项事件号 5。
    let has_col5 = m.log.iter().any(|e| {
        matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::Slot55Bind {
                screen: 12,
                event: war3::fdf::slot55::BindEvent::EventRegistered { event: 5, .. }
            }
        )
    });
    assert!(has_col5, "列族事件基值 5 在册（E-0166 ③ 列族双注册）");
    // 构建后 case 路由照常（真档树上路由表消费）。
    m.route_case(12, 0x00).unwrap();
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::CaseRouted {
            screen: 12,
            code: 0,
            ..
        })
    ));
}

// ─────────────────────────
// ⑦ Skirmish 真档语料对拍（E-0064 事实④ 四按钮锚 + 派生表路由）
// ─────────────────────────

#[test]
fn ext_skirmish_corpus_build_and_route() {
    let Some((compiler, dfa, faces, _defs)) = corpus() else {
        return;
    };
    let tree = compiler
        .build("Skirmish", &dfa, &faces)
        .expect("Skirmish 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut m = GlueMgr::new();
    m.set_ready();
    let root = m.build_screen(5, Some(&node)).expect("Skirmish 构建");
    let s = m.screen(5).expect("屏对象");
    // E-0102 Skirmish 注册对四按钮（E-0064 事实④ Skirmish 4 锚）全在名绑定。
    for name in [
        "AdvancedOptionsButton",
        "MapInfoButton",
        "PlayGameButton",
        "CancelButton",
    ] {
        assert!(
            s.name_bindings.iter().any(|(n, _)| n == name),
            "{name} 名绑定在册（E-0102 Skirmish 注册对）"
        );
    }
    // 控件族派生表路由：四注册按钮走 GLUE 族（E-0108 派生表兜底）。
    const REG_BUTTONS: [&str; 4] = [
        "AdvancedOptionsButton",
        "MapInfoButton",
        "PlayGameButton",
        "CancelButton",
    ];
    let control_names: Vec<&str> = s
        .controls
        .iter()
        .filter_map(|(id, _)| m.arena.body(*id).fdf_name.as_deref())
        .filter(|n| REG_BUTTONS.contains(n))
        .collect();
    assert_eq!(
        control_names.len(),
        4,
        "四注册按钮全走派生表路由（实际 {control_names:?}）"
    );
    // 运行时父链：任一按钮沿结构父上溯必达屏根（E-0017 运行时帧树）。
    let play = m
        .arena
        .find_child("PlayGameButton")
        .expect("PlayGameButton");
    let mut walk = m.arena.body(play).parent;
    let mut reached = false;
    while let Some(a) = walk {
        if a.0 == root {
            reached = true;
        }
        walk = m.arena.body(a).parent;
    }
    assert!(reached, "PlayGameButton 父链上溯达屏根");
    // 真档树上 case 路由（Play=0x0b 开始游戏主路）+ 退场武装。
    m.route_case(5, 0x0b).unwrap();
    // w37 R3：Play 追加装载入口请求事件（CaseRouted 先行既定序——新事件
    // 为尾；两事件同时在案）。
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::LoadEntryRequested {
            screen: 5,
            code: 0x0b,
        })
    ));
    assert!(ext_events(&m).iter().any(|e| matches!(
        e,
        ExtEvent::CaseRouted {
            screen: 5,
            code: 0x0b,
            ..
        }
    )));
    m.route_case(5, 0x03).unwrap();
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::ExitSwitchArmed {
            screen: 5,
            arg_field: Some(0x270),
            ..
        })
    ));
}

// ─────────────────────────
// ⑧ SetScreen 过渡音频接线（E-0029 描述符消费 × AudioDirector 编排）
// ─────────────────────────

#[test]
fn ext_audio_transition_wiring() {
    let Some(_) = game_dll() else { return };
    let screens = screens();
    let mut dir = recording_director(patch_resolver());
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(2, Some(&first_batch_defs(2)))
        .expect("MM 构建");
    m.build_screen(5, Some(&ext_defs(5)))
        .expect("Skirmish 构建");
    m.build_screen(12, Some(&ext_defs(12))).expect("SS 构建");

    // 首屏入场（leaving=None）：无离屏停；入屏编排=屏乐 Stream → 循环帧 Sample
    // （E-0029 屏 2 槽 {GlueMusic, GlueScreenLoop}；patch 注册表真键值——
    // E-0129 绑定声明：GlueMusic_V1→War3XMainScreen.mp3 双变体、
    // GlueScreenLoop_V1→ExpansionGlueScreenWind）。
    let out = m
        .set_screen_with_audio(2, 0, &mut dir, &screens, 1, 0, 0)
        .expect("首屏过渡");
    assert_eq!(out, Some(ScreenMusicOutcome::Played));
    assert!(dir.session_present, "会话交接（SESSION_STORE 形）");
    assert_eq!(m.current, Some(2));
    match dir.backend.calls.as_slice() {
        [BackendCall::Play(r1, _), BackendCall::Play(r2, h2)] => {
            assert_eq!(r1.channel, war3::audio::PlayChannel::Stream);
            assert_eq!(r1.name, "Sound\\Music\\mp3Music\\War3XMainScreen.mp3");
            assert_eq!(r2.channel, war3::audio::PlayChannel::Sample);
            assert_eq!(r2.name, "ExpansionGlueScreenWind");
            assert!(r2.looping && r2.volume == 0.0 && r2.flags == 0x408);
            assert_eq!(dir.loop_frame.handle, *h2, "循环帧懒建柄落位");
        }
        other => panic!("首屏入场调用序：{other:?}"),
    }
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::AudioEntered {
            screen: 2,
            outcome: ScreenMusicOutcome::Played
        })
    ));

    // 屏间过渡（2→5）——E-0273 事实③证序（2026-11-18 收口）：FUN_6f2e6520
    // 体内**无前置离屏停**（旧 leave_screen 三停序随假设移除）；音频=工厂
    // 成功后目标屏单段槽处理：enter_screen（Stream→Sample；循环帧臂内含
    // 旧柄停=事实⑥内序）。屏 5 槽名与屏 2 同 {GlueMusic, GlueScreenLoop}
    // （E-0029 17 槽表）。
    let old_loop = dir.loop_frame.handle;
    m.set_screen_with_audio(5, 0, &mut dir, &screens, 1, 0, 0)
        .expect("过渡 2→5");
    assert_eq!(m.current, Some(5));
    assert_eq!(
        dir.backend.calls.len(),
        5,
        "2 播（首屏）+ 旧循环柄停 + 2 播"
    );
    match &dir.backend.calls[2..] {
        // enter_screen 内序（E-0129 ④→⑥）：屏乐 Stream 播先 → 循环帧臂
        // （旧柄停→新柄零音量播）。
        [BackendCall::Play(r4, _), BackendCall::Stop(s1), BackendCall::Play(r5, h5)] => {
            assert_eq!(r4.channel, war3::audio::PlayChannel::Stream);
            assert_eq!(
                r4.name, "Sound\\Music\\mp3Music\\War3XMainScreen.mp3",
                "屏 5 槽名 GlueMusic 与屏 2 同槽名族（E-0029）"
            );
            assert_eq!(
                s1,
                &war3::audio::StopScope::Handle(old_loop),
                "循环帧臂内旧柄停（enter_screen 事实⑥内序）"
            );
            assert_eq!(r5.channel, war3::audio::PlayChannel::Sample);
            assert_eq!(dir.loop_frame.handle, *h5);
        }
        other => panic!("过渡 2→5 调用序：{other:?}"),
    }
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::AudioEntered {
            screen: 5,
            outcome: ScreenMusicOutcome::Played
        })
    ));

    // 过渡 5→12（SS 槽 {"",""}——E-0273 raw 空串语义：`*名=='\0'` ⇒ 不查找
    // 不停不播〔Some("") 映射 None〕→ NoMusic；与有名查找 miss（NULL→补停）
    // 分离）。
    let out = m
        .set_screen_with_audio(12, 0, &mut dir, &screens, 1, 0, 0)
        .expect("过渡 5→12");
    assert_eq!(out, Some(ScreenMusicOutcome::NoMusic));
    assert_eq!(dir.backend.calls.len(), 5, "空串槽名零调用（不停不播）");
    assert!(dir.session_present, "会话旗先置（编排头部）");

    // 同屏重入：体首守卫不过——整段跳过（零事件零音频）。
    let out = m
        .set_screen_with_audio(12, 0, &mut dir, &screens, 1, 0, 0)
        .expect("同屏重入");
    assert_eq!(out, None, "同屏无编排");
    assert_eq!(dir.backend.calls.len(), 5, "零新调用");
    assert_eq!(m.current, Some(12));

    // 目标未构建 → 工厂失败面（E-0273 证序：旧屏卸载先行+哨兵 0x11+报错
    // 串；音频槽不到达=零音频副作用）。
    assert_eq!(
        m.set_screen_with_audio(10, 0, &mut dir, &screens, 1, 0, 0),
        Err(BuildError::UnimplementedScreen(10))
    );
    assert_eq!(dir.backend.calls.len(), 5, "失败路零音频副作用");
    assert_eq!(
        m.current, None,
        "工厂失败=mgr+0x180=0x11 哨兵态（旧屏已卸）"
    );
    assert!(
        m.screen(12).unwrap().unloaded,
        "失败序旧屏卸载先行（原版序）"
    );

    // 音频 -1 槽（E-0008 对话框族）：描述符消费面 audio_for=None（接线面
    // AudioAbsent 分支在档；支持门内无 -1 屏——纯表消费断言）。
    assert!(screens.audio_for(17).is_none());
    assert!(screens.audio_for(18).is_none());
}

// ─────────────────────────
// ⑨ 接线时序假设注记的静态承载（E-0129 SetScreen 体已证锚四件）
// ─────────────────────────

#[test]
fn ext_audio_anchor_constants_e0129() {
    // SetScreen 体音频消费锚（E-0129 事实④⑥⑩ callers 命中 SetScreen——
    // 常量面对照；接线面的编排函数链全部消费这些 pub 锚）。
    use war3::audio::chain;
    assert_eq!(chain::SCREEN_MUSIC_LOOKUP, 0x6f33_b540);
    assert_eq!(chain::LOOP_FRAME, 0x6f2a_fb60);
    assert_eq!(chain::SESSION_STORE, 0x6f33_92c0);
    assert_eq!(chain::SESSION_INIT, 0x6f2c_2720);
    // SS 退场族锚（E-0126 事实①③：音频停先于 SetScreen 的已证内序宿主）。
    assert_eq!(cases::FN_SS_EXIT_FAMILY, 0x6f2e_2790);
    assert_eq!(screenmgr::targets::SETSCREEN, cases::FN_SETSCREEN);
}

// ─────────────────────────
// ⑩ 屏根名建入（2026-11-13 P1 续三班线B：屏根名登记缺位修复刀——当时 13 屏，现 14）
// ─────────────────────────

/// 支持域全屏根名断言（14 屏）：SUPPORTED_SCREENS 每屏 build 后屏根 FDF 名即入名字
/// 注册表（库内默认行为——E-0166⑤ 建入端 FUN_6f09fee0 锚语义，建入注记见
/// screenmgr.rs build_screen）。bin 装配面既有同名补登记步（menu_preview.rs
/// 装配序）重复建入幂等无害：同名覆盖=同帧映射不变，仅 arena 日志多一条
/// NameRegistered（登记面如实）。
#[test]
fn screen_root_names_registered_all_supported() {
    // 支持域根名全表字面锚（E-0008 枚举序 × BUILDERS.frame_def 交叉核对；
    // Loading 列于表尾以免插入序打乱既有逐行对照）。
    const EXPECT: [(u8, &str); 16] = [
        (0, "Title"),
        (2, "MainMenuFrame"),
        (3, "OptionsMenu"),
        (4, "SinglePlayerMenu"),
        (5, "Skirmish"),
        (6, "CustomCampaignMenu"),
        (7, "CampaignMenu"),
        (8, "LocalMultiplayerJoin"),
        (9, "LocalMultiplayerCreate"),
        (11, "GameChatroom"),
        (12, "ScoreScreenFrame"),
        (13, "ViewReplayScreen"),
        (14, "LoadSavedGameScreen"),
        // P2 纵向一刀·窗 1 补口：装载屏此前两清单皆漏，现入支持域。
        (1, "Loading"),
        // 2026-11-14 Glue 扩屏班刀1：BN 主屏六面证据闭合扩入（E-0118）。
        (15, "BattleNetMainFrame"),
        // 2026-11-18 E-0270/E-0271 消费刀：LMLoad 六面闭合扩入（E-0273⑥ D1）。
        (10, "LocalMultiplayerLoad"),
    ];
    // 支持门=全表（16 屏一一对应）。
    assert_eq!(screenmgr::SUPPORTED_SCREENS.len(), EXPECT.len());
    for (i, name) in EXPECT {
        assert!(screenmgr::SUPPORTED_SCREENS.contains(&i), "屏 {i} 在支持门");
        assert_eq!(
            war3::glue::builders::builder(i as usize)
                .expect("支持屏构建器在表")
                .frame_def,
            name,
            "屏 {i} 构建器 frame_def=根名全表锚"
        );
    }
    // 逐屏构建（空子树——本测只断言根名登记面；子树对拍=既有各测）。
    let empty = DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![],
    };
    let mut m = GlueMgr::new();
    m.set_ready();
    for (i, name) in EXPECT {
        let defs_arg = if i == 0 { None } else { Some(&empty) };
        let root = m
            .build_screen(i, defs_arg)
            .unwrap_or_else(|e| panic!("屏 {i} 构建：{e:?}"));
        assert_eq!(
            m.arena.find_child(name),
            Some(FrameId(root)),
            "屏 {i} 根名 {name} 库内已建入（find_child 纯查命中，无需 bin 补登记）"
        );
    }
    // bin 装配序同名补登记重复建入：映射不变（幂等无害）。
    let mm_root = m.screen(2).unwrap().frame;
    m.arena.register_child_name("MainMenuFrame", mm_root);
    assert_eq!(m.arena.find_child("MainMenuFrame"), Some(mm_root));
    // 根名建入不旁生其他映射（空子树无子名）。
    assert_eq!(m.arena.find_child("SinglePlayerButton"), None);
}

// ─────────────────────────
// ⑪ 屏根名锚定链真档对拍（preview_runtime_e0008_e0094 真档链路先例；语料门）
// ─────────────────────────

/// 建屏→屏根名可查→真档树 SetPoint 锚定屏根名的帧族在案→锚定帧布局求值
/// 命中/缺位两形态对拍→walk_screen 出 quad。
///
/// 缺位机制承载：SetPoint 锚目标按名字解矩形（render LayoutSolver
/// `rect_of_name`→[`war3::fdf::cframe::FrameArena::find_child`]），名字注册
/// 缺位=相对帧求值哨兵落穿→该帧 quad=None（呈现空 quads 面——视觉班线D
/// 发现项）；修复后 find_child 命中屏根名可解析。
#[test]
fn screen_root_name_anchor_chain_real_corpus() {
    let Some((compiler, dfa, faces, _defs)) = corpus() else {
        return;
    };
    let tree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .expect("MM 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut m = GlueMgr::new();
    m.set_ready();
    let root = m.build_screen(2, Some(&node)).expect("MM 构建");
    let root_id = FrameId(root);
    // ① 建屏→屏根名可查（库内默认建入；无 bin 补登记步）。
    assert_eq!(m.arena.find_child("MainMenuFrame"), Some(root_id));
    // ② 真档语料事实：SetPoint 锚定屏根名的帧族在案。
    let anchored: Vec<&str> = tree
        .nodes()
        .iter()
        .filter(|n| n.layout.points.iter().any(|p| p.name == "MainMenuFrame"))
        .filter_map(|n| n.name.as_deref())
        .collect();
    assert!(
        !anchored.is_empty(),
        "真档 MainMenuFrame 树存在锚定屏根名的 SetPoint 帧族（实际 {anchored:?}）"
    );
    // ③ 锚定帧布局求值两形态对拍（全点均锚定屏根名的帧=求值精确可控：
    // 屏根矩形=宿主矩形〔walk_screen 根矩形同源〕）。命中形（修复后
    // find_child 路径）出 quad；缺位形（修复前形态）=哨兵落穿 None。
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let scale = 800.0;
    let discriminating: Vec<&str> = tree
        .nodes()
        .iter()
        .filter(|n| {
            !n.layout.points.is_empty() && n.layout.points.iter().all(|p| p.name == "MainMenuFrame")
        })
        .filter(|n| {
            let miss = SlotQuadEval::from_layout_inputs(&n.layout, scale, |_| None).solve();
            let hit = SlotQuadEval::from_layout_inputs(&n.layout, scale, |name| {
                (name == "MainMenuFrame").then_some(host)
            })
            .solve();
            miss.is_none() && hit.is_some()
        })
        .filter_map(|n| n.name.as_deref())
        .collect();
    assert!(
        !discriminating.is_empty(),
        "真档树存在全点锚定屏根名且命中/缺位两形态可判别的帧（实际 {discriminating:?}；锚定族={anchored:?}）"
    );
    // ④ 链路出 quad：walk_screen（E-0216 装配序）真档树求值非空。
    let list = walk_screen(&m.arena, &tree, root_id, host, scale, |n| {
        backdrop_background(n).map(str::to_owned)
    });
    assert!(
        !list.quads.is_empty(),
        "屏根名锚定链真档求值出 quad（缺位修复后）"
    );
}
