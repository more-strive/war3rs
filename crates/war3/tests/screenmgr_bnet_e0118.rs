//! BattleNetMainFrame（屏 15）扩入支持域的导航与对合（E-0118 消费刀，
//! 2026-11-14 Glue 扩屏班刀1；零新取证）。
//!
//! 六面证据核对落点（与 screenmgr `BNET_MAIN_BATCH` doc 逐面对应）：
//! - builder：[`builders::BUILDERS`] [15] 行；
//! - 根 FDF 名：`BattleNetMainFrame`（E-0124 顶层帧册；本文件合成树只做
//!   名/种类面，真档树归 preview_pack/font_atlas 数据驱动面）；
//! - case：E-0118 Main 26 路（handler 单源 [`bnet::MAIN_CASES`] ×
//!   [`cases::BNET_MAIN_CASES`] 语义 join——本文件 ① 钉死）；
//! - 输入：E-0102 [15] 注册对 9 名+direct 2（① 跨表）；
//! - 音频槽：真档描述符（④ corpus 门）；
//! - 返回路径：case 0x19 handler=SetScreen 本体 × E-0063 CALLERS host
//!   0x6f2d0db0 行 `esi+0x168`（③ ExitSwitchArmed 断言）。
//!
//! 姊妹屏 16 BattleNetChatroom 返回路径未闭合（E-0063 20 调用点零
//! host=0x6f2d0270 行）——③ 负断言钉住其仍在支持域外。

mod common;

use common::sha256;
use std::path::Path;
use war3::audio::{AudioDirector, LoopFrameState, NameResolver};
use war3::fdf::cframe::DefNode;
use war3::glue::bnet;
use war3::glue::cases;
use war3::glue::events;
use war3::glue::screenmgr::{self, BuildError, ExtEvent, GlueMgr, RouteError, ScreenEvent};
use war3::glue::setscreen;
use war3::glue::Screens;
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

/// Game.dll 活档（哈希门）；缺失 → None（skip-with-reason，循 ext 先例）。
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

/// 恒 miss 解析器（音频编排面只断言事件族，槽名内容物不断言——版本化名
/// 解析真档面归 ext ⑨/preview_pack）。
struct MissResolver;
impl NameResolver for MissResolver {
    fn resolve(&self, _name: &str) -> Option<String> {
        None
    }
}

/// BN Main 合成树（E-0102 [15] 注册对 9 名，GLUETEXTBUTTON；种类面循
/// ext_defs 先例——真档 BattleNetMain.fdf 树归数据驱动面）。
fn bnet_main_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        name: None,
        tree_id: None,
        children: [
            "TOSButton",
            "NewAccountButton",
            "ChangePasswordButton",
            "ChangeEmailButton",
            "LogonButton",
            "AgreeButton",
            "DisagreeButton",
            "OKButton",
            "CancelButton",
        ]
        .iter()
        .map(|n| DefNode {
            fdf_kind: Some("GLUETEXTBUTTON".to_string()),
            name: Some((*n).to_string()),
            tree_id: None,
            children: vec![],
        })
        .collect(),
    }
}

fn ext_events(m: &GlueMgr) -> Vec<&ExtEvent> {
    m.log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect()
}

// ─────────────────────────
// ① case 表三源对合（E-0118 × E-0102 × E-0063）
// ─────────────────────────

/// 26 行 join 单源 + code 集 == E-0102 Known 集 + Fdf 名集 == 注册对 9 名 +
/// 三处跨常量同体锚（SetScreen/CONTROLSET_LEAVE/CLICK_SOUND）+ 分发体三源同址。
#[test]
fn bnet_main_table_cross_checks() {
    // handler 单源 join：逐行 handler/code 与 bnet::MAIN_CASES 同源。
    assert_eq!(cases::BNET_MAIN_CASES.len(), bnet::MAIN_CASES.len());
    for (row, src) in cases::BNET_MAIN_CASES.iter().zip(bnet::MAIN_CASES.iter()) {
        assert_eq!(row.code, src.case_id);
        assert_eq!(
            row.handler_va, src.handler,
            "case {:#x} handler 应单源来自 bnet::MAIN_CASES",
            row.code
        );
    }
    // code 集 == E-0102 Known 集（26 号 {0..0x19} 全等）。
    let known = match &events::SCREEN_SLOT3_CASES[15] {
        events::Slot3Cases::Known(k) => k.to_vec(),
        other => panic!("屏 15 应为 Known case 集：{other:?}"),
    };
    let mut codes: Vec<u32> = cases::BNET_MAIN_CASES.iter().map(|r| r.code).collect();
    codes.sort_unstable();
    assert_eq!(codes, known, "BN Main case 集 ↔ E-0102 Known 集全等");

    // Fdf 源名集 == 注册对 9 名（E-0102 [15] Named 形）。
    let mut fdf_names: Vec<&str> = cases::BNET_MAIN_CASES
        .iter()
        .filter_map(|r| match r.source {
            cases::CaseSource::Fdf(n) => Some(n),
            _ => None,
        })
        .collect();
    fdf_names.sort_unstable();
    let mut reg_names: Vec<&str> = events::SCREEN_EVENTS[15]
        .registrations
        .iter()
        .filter(|r| r.form == events::RegForm::Named)
        .map(|r| r.name)
        .collect();
    reg_names.sort_unstable();
    assert_eq!(fdf_names, reg_names, "Fdf 源名 ↔ 注册对 Named 集");

    // 跨常量同体锚。
    let exit = cases::bnet_main_case(cases::BNET_MAIN_EXIT_CASE).expect("case 0x19 在表");
    assert_eq!(exit.handler_va, cases::FN_SETSCREEN);
    assert_eq!(exit.handler_va, setscreen::SETSCREEN_VA);
    assert_eq!(
        cases::bnet_main_case(0x14).unwrap().handler_va,
        cases::FN_CONTROLSET_LEAVE,
        "case 0x14 handler=FN_CONTROLSET_LEAVE 同体（E-0123 常量族）"
    );
    // case 0xf：handler=FUN_6f2cf880，FN_CLICK_SOUND 是其体内 callee（摘要注记
    // 口径——非 handler 本体）。
    assert_eq!(cases::bnet_main_case(0x0f).unwrap().handler_va, 0x6f2c_f880);

    // 分发体三源同址：cases ↔ bnet ↔ events。
    assert_eq!(cases::DISPATCH_BNET_MAIN, bnet::MAIN_SLOT3);
    assert_eq!(
        cases::DISPATCH_BNET_MAIN,
        events::SCREEN_EVENTS[15].slot3_va
    );
    // E-0063 CALLERS 行：host=分发体 → esi+0x168（返回路径 ECX 字段）。
    let caller = setscreen::CALLERS
        .iter()
        .find(|c| c.host_va == cases::DISPATCH_BNET_MAIN)
        .expect("CALLERS 应有 BN Main 分发体行");
    assert_eq!(
        caller.arg,
        setscreen::ArgSource::ObjectField {
            base: setscreen::BaseReg::Esi,
            offset: cases::BNET_MAIN_EXIT_FIELD,
        }
    );
}

// ─────────────────────────
// ② 构建门 + headless 导航（MM → 15 → case 路由 → 模型级返回）
// ─────────────────────────

/// 工厂链构建：CBattleNetMain、9 控件族子帧、槽55 未对表（E-0166 只对
/// MM/SP/SS——名绑定承载）；SetScreen 两步模型导航 MM→15；case 路由四族
/// （Cancel 非切屏/退场路武装/表内负断言/越界号）。
#[test]
fn bnet_main_build_and_navigation() {
    let mut m = GlueMgr::new();
    assert_eq!(
        m.build_screen(15, Some(&bnet_main_defs())),
        Err(BuildError::NotReady),
        "门未开显式拒"
    );
    m.set_ready();
    // MM 最小空树（本测导航面，不测 MM 绑定面）。
    let empty = DefNode {
        fdf_kind: None,
        name: None,
        tree_id: None,
        children: vec![],
    };
    m.build_screen(2, Some(&empty)).expect("MM 构建");
    let root = m
        .build_screen(15, Some(&bnet_main_defs()))
        .expect("BN Main 构建");
    let s = m.screen(15).unwrap();
    assert_eq!(s.class, "CBattleNetMain");
    assert_eq!(s.object_size, 0x2a8, "E-0013 分配大小");
    assert_eq!(s.controls.len(), 9, "9 名对 GLUETEXTBUTTON 派生表路由");
    assert_eq!(s.field_domain.bound_count(), 0, "槽55 未对表屏=名绑定承载");
    assert!(
        s.name_bindings.iter().any(|(n, _)| n == "LogonButton"),
        "名绑定在册"
    );
    // 屏根名建入（线B 面）：BattleNetMainFrame 可查。
    assert!(m.arena.find_child("BattleNetMainFrame").is_some());
    let _ = root;

    // 导航：MM → 15（SetScreen 两步模型；引擎侧入场=BN 网关链后 SetScreen，
    // 模型以显式切屏承载）。先把 MM 设为当前屏，15 的切换才有旧屏卸载位。
    m.set_screen(2, 0).expect("首屏 MM");
    m.set_screen(15, 0).expect("切 15");
    assert_eq!(m.current, Some(15));
    assert!(m.screen(2).unwrap().unloaded, "旧屏 MM 卸载位");

    // case 0x11 CancelButton：焦点+FUN_6f09dd80（非切屏——E-0118）。
    m.route_case(15, 0x11).expect("Cancel 路由");
    assert_eq!(m.current, Some(15), "Cancel 不切屏");
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::CaseRouted {
            screen: 15,
            code: 0x11,
            ..
        })
    ));

    // case 0x19 退场路：handler==FN_SETSCREEN 行 → ExitSwitchArmed（E-0063
    // esi+0x168 字段驱动，切战役屏；静态不定值不切屏）。
    m.route_case(15, 0x19).expect("退场路路由");
    assert_eq!(m.current, Some(15), "字段驱动目标静态不定值——模型不切屏");
    assert!(matches!(
        ext_events(&m).last(),
        Some(ExtEvent::ExitSwitchArmed {
            screen: 15,
            code: 0x19,
            arg_field: Some(0x168)
        })
    ));

    // 表内负断言：26 case 全扫零 GameModeWrite/LeaveFlagSet/DirectSwitch
    // （E-0123/E-0126 写点与离场结构表无 BN 行——路由面自然不产生，非原版
    // 行为断言）。
    for row in cases::BNET_MAIN_CASES.iter() {
        let before = m.log.len();
        m.route_case(15, row.code).expect("表内 case 全可路由");
        for e in &m.log[before..] {
            if let ScreenEvent::Ext(x) = e {
                assert!(
                    !matches!(
                        x,
                        ExtEvent::GameModeWrite { .. }
                            | ExtEvent::LeaveFlagSet { .. }
                            | ExtEvent::DirectSwitch { .. }
                    ),
                    "case {:#x} 不应产生写点/离场/直切事件（表内无 BN 行）",
                    row.code
                );
            }
        }
    }

    // 越界号：26 路=在案全集 → 0x1a 显式 UnknownCase。
    assert_eq!(
        m.route_case(15, 0x1a),
        Err(RouteError::UnknownCase {
            screen: 15,
            code: 0x1a
        })
    );

    // 模型级返回：set_screen(2) 回主菜单（引擎侧退场=case 0x19 字段驱动；
    // 模型的 SetScreen 本体即其消费原语——两步承载同既有口径）。
    m.set_screen(2, 0).expect("模型级返回 MM");
    assert_eq!(m.current, Some(2));
    assert!(m.screen(15).unwrap().unloaded, "BN Main 卸载位");
}

// ─────────────────────────
// ③ 域闭合与 16 屏沿留负断言
// ─────────────────────────

/// 15 入三表（支持/路由/批次）；16 仍三表外（返回路径未闭合，不随刀）。
#[test]
fn bnet_main_domain_and_chatroom_left_out() {
    assert_eq!(screenmgr::BNET_MAIN_BATCH, [15]);
    assert!(screenmgr::SUPPORTED_SCREENS.contains(&15));
    assert!(screenmgr::ROUTE_SCREENS.contains(&15));
    assert!(!screenmgr::UNSUPPORTED_SCREENS.contains(&15));
    // case 查表覆盖（≠ EXTENDED_BATCH 别名的独立表达）。
    assert!(screenmgr::case_for_screen(15, 0x00).is_some());
    // 16 BattleNetChatroom：构建门/路由门双拒 + 零查表（E-0063 无 0x6f2d0270
    // 宿主行——返回路径未闭合）。
    assert!(screenmgr::UNSUPPORTED_SCREENS.contains(&16));
    assert!(!screenmgr::ROUTE_SCREENS.contains(&16));
    assert_eq!(screenmgr::case_for_screen(16, 0x00), None);
    let mut m = GlueMgr::new();
    m.set_ready();
    assert_eq!(
        m.build_screen(
            16,
            Some(&DefNode {
                fdf_kind: None,
                name: None,
                tree_id: None,
                children: vec![]
            })
        ),
        Err(BuildError::UnimplementedScreen(16))
    );
    assert_eq!(
        m.route_case(16, 0x00),
        Err(RouteError::ScreenUnsupported(16))
    );
    // E-0118 Chatroom 表在 bnet 产品面在库（8+3 空）——本刀不消费到路由面。
    assert_eq!(bnet::CHATROOM_CASES.len(), 8);
    assert_eq!(bnet::CHATROOM_EMPTY_CASES, [9, 0xa, 0xb]);
}

// ─────────────────────────
// ④ 音频槽与过渡接线（真档 corpus 门；NullBackend 编排面）
// ─────────────────────────

/// 描述符主屏族（audio_slot≥0）+ 过渡 2→15 双侧音频事件（离屏停/入场编排；
/// 槽名内容物不断言——MissResolver 下恒 NoVariant，与 SS 空串槽同形承载）。
#[test]
fn bnet_main_audio_slot_and_transition() {
    let Some(data) = game_dll() else {
        return;
    };
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let pe = Box::leak(Box::new(PeImage::parse(leaked).expect("PE 解析")));
    let screens = Screens::parse(pe).expect("描述符表解析");
    // 主屏族 0..0x10 有槽（E-0008）；音频 -1 族在 17..23。
    let desc = screens.descriptor(15).expect("描述符 [15]");
    assert!(desc.audio_slot >= 0, "BN Main 主屏族有音频槽");
    assert_eq!(desc.title, "BattleNetMainFrame");
    assert!(screens.audio_for(15).is_some());

    let mut dir = AudioDirector {
        backend: war3::audio::RecordingBackend::new(),
        resolver: MissResolver,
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
    };
    let mut m = GlueMgr::new();
    m.set_ready();
    let empty = DefNode {
        fdf_kind: None,
        name: None,
        tree_id: None,
        children: vec![],
    };
    m.build_screen(2, Some(&empty)).expect("MM");
    m.build_screen(15, Some(&bnet_main_defs()))
        .expect("BN Main");
    // 首屏入场（current=None → 无离屏停）后过渡 2→15。
    m.set_screen_with_audio(2, 0, &mut dir, &screens, 1, 0, 0)
        .expect("首屏 MM 入场");
    let calls_before_15 = dir.backend.calls.len();
    let out = m
        .set_screen_with_audio(15, 0, &mut dir, &screens, 1, 0, 0)
        .expect("过渡 2→15");
    assert_eq!(m.current, Some(15));
    let evs = ext_events(&m);
    // 过渡事件序（E-0273 事实③证序——2026-11-18 收口：FUN_6f2e6520 体内无
    // 前置离屏停，音频=工厂成功后单段目标屏槽处理）：首屏入场 AudioEntered{2}
    // 在前 → BN Main 入场 AudioEntered{15} 在尾（AudioLeft 已随旧假设移除）。
    let entered2 = evs
        .iter()
        .position(|e| matches!(e, ExtEvent::AudioEntered { screen: 2, .. }))
        .expect("AudioEntered{2} 在案");
    let entered15 = evs
        .iter()
        .position(|e| matches!(e, ExtEvent::AudioEntered { screen: 15, .. }))
        .expect("AudioEntered{15} 在案");
    assert!(entered2 < entered15, "首屏入场事件在前");
    assert!(
        matches!(evs.last(), Some(ExtEvent::SetScreenTail)),
        "尾调用 FUN_6f2b4880 事件殿后（E-0273 证序；15 槽无循环帧名→非早退）"
    );
    match evs.get(entered15) {
        Some(ExtEvent::AudioEntered {
            screen: 15,
            outcome,
        }) => {
            // BN Main 槽（真档 E-0029）：屏乐名=空串常量 + 循环帧名
            // GlueScreenBnetLoop。E-0273 raw 空串语义：`*名==' '` ⇒ 不查找
            // 不停不播（Some("") 映射 None→NoMusic）——与有名查找 miss
            // （NoVariant→补停）分离；MissResolver 下循环帧臂解析 miss 零播。
            assert_eq!(*outcome, war3::audio::ScreenMusicOutcome::NoMusic);
        }
        other => panic!("AudioEntered 缺席：{other:?}"),
    }
    assert!(out.is_some(), "有槽屏入屏编排执行（-1 停支不达——15 有槽）");
    // 空串槽名=不停（区分于有名查找 miss 补停 FUN_6f33d870——E-0273 raw；
    // 首屏 2 GlueMusic 有名 miss 补停在前=新证序，本过渡段零 Stop）。
    assert!(
        !dir.backend.calls[calls_before_15..]
            .iter()
            .any(|c| matches!(c, war3::audio::BackendCall::Stop(_))),
        "空串屏乐名不停（raw：`*名==' '` 支无停无播）"
    );
}
