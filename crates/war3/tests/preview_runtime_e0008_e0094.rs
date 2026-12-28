//! 主菜单预览包运行期交互整合证据检查（主菜单视觉闭合班·线D消费刀；新文件
//! 不并既有套件）。全部消费 2026-11-13 已落库面，零新取证零新 E-ID。
//!
//! 消费 E-ID：
//! - E-0008/E-0059/E-0063/E-0166（glue::screenmgr 运行期：SetScreen 状态机/
//!   工厂链/槽55/支持域 14 屏）+ E-0123/E-0125/E-0126（扩屏 case 路由与退场
//!   语义族：离场旗标/模式全局写/退场路武装/Cancel 直切/SS 0x11 哨兵）；
//! - E-0094/E-0117/E-0169/E-0101/E-0108/E-0167/E-0121（键盘导航运行期：
//!   tab_key/return_key/space_key/escape_key——宿主/OS 读数以预览输入显式
//!   喂入，KbdNavInput/ActivateGate 等入参结构照 API）；
//! - E-0029/E-0129（屏→音频描述符表×AudioDirector 编排——切屏统一经
//!   `set_screen_with_audio`，AudioBackend=Recording 断言调用序）。
//!
//! 预览装配序复刻（src/bin/menu_preview.rs 档头「工程接线声明」）：
//! ①Title case1→SetScreen(2) 与延迟切屏消费步（E-0121 case0x19/0x16 的
//! SetScreen([字段]) 步）统一走 `set_screen_with_audio`（==1 Loading 跳过/
//! ==0xf BN Gateways 沿既有 consume 面）；②route_case 内 DirectSwitch 切屏
//! 在 screenmgr 内部完成——音频离屏停无法前置（leave 先于卸载序，E-0126①③
//! 已证内序），显式 AUDIO-TRANSITION-SKIPPED 语义（本档只断言状态与事件序，
//! 不冒充音频内序）；③兄弟序表行=控件注册序投影（FDF +0x30 tab 序=宿主读数）。
//!
//! 活档门：Game.dll sha256 `e04d1716…`（Screens 描述符表/真档 FDF 语料用）；
//! 真档缺失 skip-with-reason 合法（任务书口径，循 screenmgr_ext_e0008 先例）。
//! 键盘导航深层语义（TAB 双链/激活门门拦/修饰键路由）已由 ctrlrt_kbdnav_e0094
//! 在档覆盖——本档只断言预览装配组合形状。

mod common;

use common::sha256;
use std::path::Path;

use war3::audio::{
    AudioDirector, BackendCall, LoopFrameState, NameResolver, PlayChannel, RecordingBackend,
    ScreenMusicOutcome, StopScope,
};
use war3::fdf::cframe::{def_node_from_tree, DefNode, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::cases;
use war3::glue::ctrlrt::{self, domain_a};
use war3::glue::evtchain;
use war3::glue::evtrt::{
    self, ActionEvent, ActivateGate, EventRuntime, KbdNavEvent, KbdNavInput, KeyFace, SiblingRow,
    ESC_KEY_CODE,
};
use war3::glue::screenmgr::{self, BuildError, ExtEvent, ScreenEvent};
use war3::glue::Screens;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::{backdrop_background, walk_screen};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 预览宿主读数常量（照 menu_preview.rs：焦点门 hwnd 对/激活门读数）。
const PREVIEW_HWND: u32 = 1;
const PREVIEW_ACTIVATE_GATE: ActivateGate = ActivateGate {
    flags: 0,
    obj_type: 10,
};
/// 音频编排调用方承载值（照 menu_preview.rs；DAT_6fb592f0 运行期值未证）。
const AUDIO_VERSION: u32 = 1;
const AUDIO_PICK: i32 = 0;
const AUDIO_RAND: u32 = 0;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档 Game.dll（哈希门）；缺失 → None（skip-with-reason 合法）。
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

/// E-0029 描述符表（真档；'static 泄漏承载）。
fn screens() -> Screens<'static> {
    let Some(data) = game_dll() else {
        panic!("Game.dll 在场性已由调用方保证")
    };
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let pe = Box::leak(Box::new(PeImage::parse(leaked).expect("PE 解析")));
    Screens::parse(pe).expect("描述符表解析")
}

/// 真档注册表绑定（War3Patch.mpq war3skins；screenmgr_ext_e0008 先例同形）。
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

/// 真档 FDF 语料（基档 war3.mpq；screenmgr_ext_e0008 先例同形）。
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
    let mut archive = Archive::open(&mpq_path).expect("war3.mpq");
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
    Some((compiler, dfa, faces, defs))
}

// ---------------------------------------------------------------------------
// 合成树（screenmgr_ext_e0008 先例同形；类型走 E-0108 派生表路由域）
// ---------------------------------------------------------------------------

fn defs(frames: &[(&str, &str)]) -> DefNode {
    DefNode {
        fdf_kind: None, // 屏根由工厂建；子树挂屏根
        name: None,
        tree_id: None,
        children: frames
            .iter()
            .map(|(n, k)| DefNode {
                fdf_kind: Some((*k).to_string()),
                name: Some((*n).to_string()),
                tree_id: None,
                children: vec![],
            })
            .collect(),
    }
}

const BTN: &str = "GLUETEXTBUTTON";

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

fn ext_defs(index: u8) -> DefNode {
    match index {
        12 => defs(&[
            ("ScoreScreenOkButton", BTN),
            ("ScoreScreenElapsedTimeValue", "TEXT"),
        ]),
        13 => defs(&[("OKButton", BTN), ("CancelButton", BTN)]),
        14 => defs(&[("OKButton", BTN), ("CancelButton", BTN)]),
        _ => panic!("本档合成树只备 SS/VR/LS（屏 {index}）"),
    }
}

// ---------------------------------------------------------------------------
// 预览装配装置（照 menu_preview.rs 装配序+输入读数形状）
// ---------------------------------------------------------------------------

/// 构建一屏+注册（照装配序 build_screen→屏根名补登记→register_screen）。
///
/// 屏根 FDF 名补登记（预览装配消费面发现，见 bin 档内同名注记）：GlueMgr
/// 工厂链屏根帧名未入名字注册表——锚定屏根名的 FDF 布局解不出（呈现空
/// quads）。消费侧走 `register_child_name` pub 建入原语（FUN_6f09fee0 形）。
fn build_and_register(rt: &mut EventRuntime, index: u8, defs: &DefNode) -> u32 {
    rt.mgr.set_ready();
    let root = rt
        .mgr
        .build_screen(index, Some(defs))
        .unwrap_or_else(|e| panic!("屏 {index} 构建：{e:?}"));
    if let Some(name) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
        rt.mgr.arena.register_child_name(&name, FrameId(root));
    }
    rt.register_screen(index, FrameId(root))
        .unwrap_or_else(|e| panic!("屏 {index} 注册：{e:?}"));
    root
}

/// 兄弟序表行（预览读数形状：注册序投影+门读数显式开）。
fn nav_rows(rt: &EventRuntime, screen: u8) -> Vec<SiblingRow> {
    rt.screens[screen as usize]
        .as_ref()
        .map(|s| {
            s.control_set
                .iter()
                .enumerate()
                .map(|(i, n)| SiblingRow {
                    control: n.frame.0,
                    order: i as i32,
                    enabled: true,
                    visible: true,
                    child_hwnd: n.frame.0,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn nav_input(rt: &EventRuntime, screen: u8) -> KbdNavInput {
    KbdNavInput {
        mgr_hwnd: PREVIEW_HWND,
        foreground_hwnd: PREVIEW_HWND,
        ctrl_down: false,
        shift_down: false,
        alt_down: false,
        table_gate_open: true,
        rows: nav_rows(rt, screen),
        list: None,
    }
}

/// 焦点设置（E-0169⑤ 槽67 极性原语直用；先清全表再置目标——单焦点不变量，
/// 装置面）。
fn focus_on(rt: &mut EventRuntime, screen: u8, frame: u32) {
    for s in rt.screens.iter_mut().flatten() {
        for node in s.control_set.iter_mut() {
            if let Some(c) = node.control.as_mut() {
                ctrlrt::slot67_focus(c, if node.frame.0 == frame { 1 } else { 0 });
            }
        }
    }
    let _ = screen;
}

fn focused(rt: &EventRuntime, screen: u8) -> Option<u32> {
    rt.screens[screen as usize]
        .as_ref()?
        .control_set
        .iter()
        .find(|n| {
            n.control
                .as_ref()
                .is_some_and(|c| c.state.test_a(domain_a::FOCUS))
        })
        .map(|n| n.frame.0)
}

fn node_id(rt: &EventRuntime, screen: u8, name: &str) -> u32 {
    rt.screens[screen as usize]
        .as_ref()
        .and_then(|s| s.node(name))
        .unwrap_or_else(|| panic!("控件 {name} 不在屏 {screen} 注册集"))
        .frame
        .0
}

/// 预览 pump 复刻（menu_preview.rs `pump_batch` 声明序）：延迟写边沿→
/// set_screen_with_audio；返回本批切换目标（无切换=None）。
fn preview_pump<R: NameResolver>(
    rt: &mut EventRuntime,
    since: usize,
    director: &mut AudioDirector<RecordingBackend, R>,
    screens: &Screens,
) -> Option<u8> {
    let writes: Vec<(u8, u32)> = rt.log[since..]
        .iter()
        .filter_map(|e| match e {
            ActionEvent::DelayedWrite { screen, value } => Some((*screen, *value)),
            _ => None,
        })
        .collect();
    let mut switched = None;
    for (screen, value) in writes {
        match screen {
            2 if value == 1 => {
                let _ = rt.mgr.consume_delayed_main_menu();
            }
            2 if value == screenmgr::targets::DELAYED_BNET_GATEWAYS => {
                let _ = rt.mgr.consume_delayed_main_menu();
            }
            2 => {
                rt.mgr
                    .set_screen_with_audio(
                        value as u8,
                        0,
                        director,
                        screens,
                        AUDIO_VERSION,
                        AUDIO_PICK,
                        AUDIO_RAND,
                    )
                    .expect("pump 过渡");
                switched = Some(value as u8);
            }
            3 => {
                rt.mgr.set_suspend();
                rt.mgr
                    .set_screen_with_audio(
                        value as u8,
                        0,
                        director,
                        screens,
                        AUDIO_VERSION,
                        AUDIO_PICK,
                        AUDIO_RAND,
                    )
                    .expect("pump 过渡");
                switched = Some(value as u8);
            }
            _ => {}
        }
    }
    switched
}

/// 全 miss 解析器（fn item——HRTB 闭包推断障碍规避；测试装置面）。
fn miss_resolver(_name: &str) -> Option<String> {
    None
}

fn ext_events(m: &EventRuntime) -> Vec<&ExtEvent> {
    m.mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect()
}

// ─────────────────────────
// ① 屏图+音频过渡调用序（E-0008×E-0029×E-0129；真档门）
// ─────────────────────────

#[test]
fn preview_screen_graph_with_audio_transitions() {
    let Some(_) = game_dll() else { return };
    let screens = screens();
    let mut dir = recording_director(patch_resolver());
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    // Title（纯代码屏，E-0102⑦）+ MainMenu + SP + VR（装配序照 bin）。
    rt.mgr.build_screen(0, None).expect("Title 构建");
    build_and_register(&mut rt, 2, &first_batch_defs(2));
    build_and_register(&mut rt, 4, &first_batch_defs(4));
    build_and_register(&mut rt, 13, &ext_defs(13));

    // boot：Title 入场（E-0129 CGlueMgr 构造懒单例入场音乐面同工位）。
    let out = rt
        .mgr
        .set_screen_with_audio(
            0,
            0,
            &mut dir,
            &screens,
            AUDIO_VERSION,
            AUDIO_PICK,
            AUDIO_RAND,
        )
        .expect("boot 入场");
    // E-0029 槽 0 形：music NULL（None 指针）→ 编排 NoMusic（表消费事实）。
    assert_eq!(out, Some(ScreenMusicOutcome::NoMusic));
    assert_eq!(screens.audio_for(0).unwrap().music, None);
    assert!(dir.session_present, "会话交接（SESSION_STORE 形）");
    let boot_n = dir.backend.calls.len();
    assert!(
        boot_n <= 1,
        "boot 调用=至多循环帧 1 播（无屏乐），实 {boot_n}"
    );

    // Title case1（E-0126⑩）→ MainMenu：统一走音频过渡入口（预览装配序①）。
    rt.mgr
        .set_screen_with_audio(
            2,
            0,
            &mut dir,
            &screens,
            AUDIO_VERSION,
            AUDIO_PICK,
            AUDIO_RAND,
        )
        .expect("title-case1 过渡");
    assert_eq!(rt.mgr.current, Some(2));
    let calls = &dir.backend.calls[boot_n..];
    // 过渡序（E-0273 事实③证序——2026-11-18 收口）：FUN_6f2e6520 体内无前置
    // 离屏停——过渡段直接以入屏播起（屏 2 槽 {GlueMusic, GlueScreenLoop}
    // 非空名→Stream 播→循环帧 Sample 播；零前置 Stop）。
    let first_play = calls
        .iter()
        .position(|c| matches!(c, BackendCall::Play(..)))
        .expect("入屏 2 有播");
    assert_eq!(
        first_play, 0,
        "无前置停（旧「停先于播」承载形状随 E-0273 收口作废）"
    );
    // 逐字段比对（句柄逐次自增不可字面化——按通道+名断言）。
    let stream = calls.iter().find_map(|c| match c {
        BackendCall::Play(r, _) if r.channel == PlayChannel::Stream => Some(r),
        _ => None,
    });
    assert_eq!(
        stream.map(|r| r.name.as_str()),
        Some("Sound\\Music\\mp3Music\\War3XMainScreen.mp3"),
        "屏 2 槽 GlueMusic_V1→War3XMainScreen.mp3（E-0029 描述符×E-0129 解析）"
    );
    let sample = calls.iter().find_map(|c| match c {
        BackendCall::Play(r, _) if r.channel == PlayChannel::Sample => Some(r),
        _ => None,
    });
    assert_eq!(
        sample.map(|r| r.name.as_str()),
        Some("ExpansionGlueScreenWind"),
        "循环帧 GlueScreenLoop_V1（E-0029/E-0129）"
    );

    // TAB（预览读数形状）建焦点：无焦点起步→首个参与项（注册序投影）。
    let nav = nav_input(&rt, 2);
    let out = rt.tab_key(2, &nav);
    let sp_id = node_id(&rt, 2, "SinglePlayerButton");
    assert!(
        out.contains(&KbdNavEvent::FocusTransfer {
            control: sp_id,
            set: true,
        }),
        "TAB 步进命中注册序首项"
    );
    assert_eq!(focused(&rt, 2), Some(sp_id), "域A bit0 焦点位（E-0169③）");

    // Enter（激活门读数照预览常量）→ case0 → 延迟写 4 → pump 过渡 2→4。
    let since = rt.log.len();
    let out = rt.return_key(2, &PREVIEW_ACTIVATE_GATE);
    assert!(out.contains(&KbdNavEvent::Dispatched { screen: 2, case: 0 }));
    assert!(rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 2,
        value: 4
    }));
    let before = dir.backend.calls.len();
    assert_eq!(
        preview_pump(&mut rt, since, &mut dir, &screens),
        Some(4),
        "延迟切屏消费步=音频过渡入口（预览装配序①）"
    );
    assert_eq!(rt.mgr.current, Some(4));
    let transition = &dir.backend.calls[before..];
    // 过渡段（E-0273 事实③证序——2026-11-18 收口）：FUN_6f2e6520 体内无前置
    // 离屏停；音频=工厂成功后目标屏（4）单段槽处理（E-0029 屏 4 槽如实，
    // patch 解析器真键值）。两分支按槽名内容断言：
    // - 空串槽名（`*名==' '` raw 语义）→ NoMusic 零停零播；
    // - 非空有名 miss → NoVariant+补停 FUN_6f33d870（AllMusic，无 Play）。
    let slot4_music_empty = screens
        .audio_for(4)
        .map(|s| s.music.map(str::is_empty).unwrap_or(true))
        .unwrap_or(true);
    let entered = ext_events(&rt).iter().find_map(|e| match e {
        ExtEvent::AudioEntered { screen: 4, outcome } => Some(*outcome),
        _ => None,
    });
    if slot4_music_empty {
        assert_eq!(
            entered,
            Some(ScreenMusicOutcome::NoMusic),
            "屏 4 槽名空串形→不查找不停不播（E-0273 raw 空串支）"
        );
        // 屏乐面静默：无 Stream 播、无 AllMusic 停（空串支与有名 miss 补停
        // 分离）；循环帧臂独立（槽 4 循环名非空时走臂内旧柄停+新播=表驱动）。
        assert!(
            !transition.iter().any(|c| matches!(
                c,
                BackendCall::Play(r, _) if r.channel == PlayChannel::Stream
            )),
            "空串屏乐名零屏乐播"
        );
        assert!(
            !transition.contains(&BackendCall::Stop(StopScope::AllMusic)),
            "空串屏乐名零音乐停"
        );
    } else {
        assert_eq!(
            entered,
            Some(ScreenMusicOutcome::NoVariant),
            "屏 4 有名 miss→NoVariant（patch 解析器无屏 4 槽键）"
        );
        assert!(
            transition
                .iter()
                .all(|c| matches!(c, BackendCall::Stop(..))),
            "有名 miss 过渡段=补停域（FUN_6f33d870）"
        );
        assert!(
            transition.contains(&BackendCall::Stop(StopScope::AllMusic)),
            "查找 miss 补停=FUN_6f33d870（AllMusic）"
        );
    }

    // VR Cancel 直切族（route_case 内部 switch_to）：切屏事实+旧屏卸载位；
    // 音频离屏停无法前置——预览装配序②（本档只断言状态，不冒充音频内序）。
    rt.mgr.set_screen(13, 0).expect("VR 入场（装配步）");
    rt.mgr.route_case(13, 0x01).expect("VR Cancel case1 路由");
    // DirectSwitch 登记+切屏主体全序（E-0273：DirectSwitch 事件先于 switch_to
    // 生命周期序——尾件=非 0xc 特殊分支形状）。
    assert!(ext_events(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::DirectSwitch {
            screen: 13,
            target: 4
        }
    )));
    assert!(matches!(
        ext_events(&rt).last(),
        Some(ExtEvent::NonScoreSpecialBranch { target: 4 })
    ));
    assert_eq!(rt.mgr.current, Some(4), "DirectSwitch→SinglePlayerMenu");
    assert!(rt.mgr.screen(13).unwrap().unloaded, "旧屏 slot54 卸载位");
}

// ─────────────────────────
// ② 键盘导航组合形状（E-0094 族消费面；纯合成，无语料依赖）
// ─────────────────────────

#[test]
fn preview_keyboard_focus_chain_composition() {
    let mut rt = EventRuntime::new();
    build_and_register(&mut rt, 2, &first_batch_defs(2));
    build_and_register(
        &mut rt,
        3,
        &defs(&[
            ("GameplayButton", BTN),
            ("VideoButton", BTN),
            ("SoundButton", BTN),
            ("OKButton", BTN),
            ("CancelButton", BTN),
        ]),
    );
    build_and_register(&mut rt, 4, &first_batch_defs(4));
    rt.mgr.set_screen(2, 0).unwrap();

    // TAB 步进（预览读数）：无焦点→注册序首项；再 TAB→次项。
    let out = rt.tab_key(2, &nav_input(&rt, 2));
    let first = focused(&rt, 2).expect("首项聚焦");
    assert!(out.contains(&KbdNavEvent::FocusTransfer {
        control: first,
        set: true,
    }));
    let out = rt.tab_key(2, &nav_input(&rt, 2));
    let second = focused(&rt, 2).expect("次项聚焦");
    assert!(out.contains(&KbdNavEvent::FocusTransfer {
        control: first,
        set: false,
    }));
    assert!(out.contains(&KbdNavEvent::FocusTransfer {
        control: second,
        set: true,
    }));

    // 参与门（预览读数显式承载）：次项 disabled → 步进跳至第三项。
    let mut nav = nav_input(&rt, 2);
    let second_pos = nav.rows.iter().position(|r| r.control == second).unwrap();
    nav.rows[second_pos].enabled = false;
    focus_on(&mut rt, 2, first);
    let out = rt.tab_key(2, &nav);
    let third = focused(&rt, 2).expect("跳禁用后聚焦");
    assert_ne!(third, second, "disabled 项不参与（E-0094④ 双门）");
    assert!(out.contains(&KbdNavEvent::FocusTransfer {
        control: third,
        set: true,
    }));

    // Space 激活（OptionsButton=事件 4 → 延迟写 3；激活键面 0x40060064/0x20）。
    let opts = node_id(&rt, 2, "OptionsButton");
    focus_on(&mut rt, 2, opts);
    let out = rt.space_key(2, &PREVIEW_ACTIVATE_GATE);
    assert!(out.contains(&KbdNavEvent::Dispatched { screen: 2, case: 4 }));
    assert!(rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 2,
        value: 3
    }));
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::Activated(_))),
        "槽7 激活双侧通知（E-0101④）"
    );
    // OptionsButton 事件 4（MainMenu case4→延迟 3=OptionsMenu，E-0114）。

    // ESC：MainMenu 分流输入 None（宿主态沿留⑤）→槽21 路由登记不执行。
    let out = rt.escape_key(2, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 2,
        handler_va: cases::SLOT21_MAIN_MENU,
        status: evtrt::EscStatus::HostInputPending,
    }));
    // Options ESC=Cancel 同体执行面（E-0121 B 尾）+返回路尾段（E-0121 raw
    // FUN_6f295c20 尾：界内分支 FUN_6f29b6b0(2)——延迟 +0x180=2）。
    let out = rt.escape_key(3, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 3,
        handler_va: cases::SLOT21_OPTIONS_MENU,
        status: evtrt::EscStatus::Executed,
    }));
    assert!(rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 3,
        value: 2
    }));
    // case0x16 消费步（E-0121②）→ SetScreen([esi+0x180])=MainMenu。
    rt.dispatch_case(3, 0x16, 0);
    assert_eq!(
        rt.mgr.current,
        Some(2),
        "Options ESC→Cancel 尾段→case0x16 切回"
    );
    // SP ESC=N 表直切族（E-0064③ CANCEL_TARGETS SP→2）：点击音+FUN_6f2e4xx0(2)。
    let out = rt.escape_key(4, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 4,
        handler_va: 0,
        status: evtrt::EscStatus::Executed,
    }));
    assert_eq!(rt.mgr.current, Some(2), "SP 槽21 N=2 直切 MainMenu");
    assert!(rt.mgr.log.iter().any(|e| matches!(
        e,
        ScreenEvent::Ext(ExtEvent::DirectSwitch {
            screen: 4,
            target: 2
        })
    )));
    // 非 ESC 键码=0x200 门不过零效果（E-0167⑥）。
    assert!(rt.escape_key(2, 0x201, None).is_empty());
    // 键面归类只收已证键（预览 key_face 消费面）。
    assert_eq!(evtrt::key_face(0x09), KeyFace::Tab);
    assert_eq!(evtrt::key_face(0x28), KeyFace::Unrouted);
}

// ─────────────────────────
// ③ 扩屏退场语义（E-0126 route_case 族；纯合成）
// ─────────────────────────

#[test]
fn preview_exit_semantics_route_case() {
    let mut rt = EventRuntime::new();
    build_and_register(&mut rt, 4, &first_batch_defs(4));
    build_and_register(&mut rt, 12, &ext_defs(12));
    build_and_register(&mut rt, 13, &ext_defs(13));
    build_and_register(&mut rt, 14, &ext_defs(14));

    // VR case6 模式写 4（E-0126 第四写点族）→ SS case0xd 哨兵写 0x11 → 重入阻断。
    rt.mgr.route_case(13, 0x06).unwrap();
    assert_eq!(rt.mgr.global_request, Some(4));
    rt.mgr.route_case(12, 0x0d).unwrap();
    assert!(matches!(
        ext_events(&rt).last(),
        Some(ExtEvent::ExitSentinelWritten {
            screen: 12,
            value: 0x11
        })
    ));
    rt.mgr.route_case(12, 0x0d).unwrap();
    assert!(matches!(
        ext_events(&rt).last(),
        Some(ExtEvent::ExitSentinelGuardBlocked { screen: 12 })
    ));

    // LS Cancel 直切（参数 4 已证目标）：目标在场→实切+卸载位。
    rt.mgr.set_screen(14, 0).unwrap();
    rt.mgr.route_case(14, 0x01).unwrap();
    assert_eq!(rt.mgr.current, Some(4));
    assert!(rt.mgr.screen(14).unwrap().unloaded);

    // 退场路武装（handler==FN_SETSCREEN 行）：静态不定值不切屏（E-0063 变量点）。
    rt.mgr.route_case(14, 0x09).unwrap();
    assert!(matches!(
        ext_events(&rt).last(),
        Some(ExtEvent::ExitSwitchArmed {
            screen: 14,
            arg_field: Some(0x174),
            ..
        })
    ));
    assert_eq!(rt.mgr.current, Some(4), "武装不切屏（静态不定值不猜）");
}

// ─────────────────────────
// ④ 支持域外屏显式错（E-0008 门；纯合成）
// ─────────────────────────

#[test]
fn preview_unimplemented_screen_explicit_gate() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_and_register(&mut rt, 2, &first_batch_defs(2));
    rt.mgr.set_screen(2, 0).unwrap();
    // 16 BNChatroom：返回路径未闭合（扩屏段外）——构建/切屏/音频过渡三面
    // 全显式（10 LMLoad 已随 E-0270/E-0271 消费刀扩入支持域）。
    assert_eq!(
        rt.mgr.build_screen(16, Some(&first_batch_defs(2))),
        Err(BuildError::UnimplementedScreen(16))
    );
    assert_eq!(
        rt.mgr.set_screen(16, 0),
        Err(BuildError::UnimplementedScreen(16))
    );
    let screens = match game_dll() {
        Some(_) => screens(),
        None => {
            eprintln!("skip-with-reason: 音频过渡负断言段（真档缺失，显式错两支已断）");
            return;
        }
    };
    let mut dir = recording_director(miss_resolver);
    assert_eq!(
        rt.mgr
            .set_screen_with_audio(16, 0, &mut dir, &screens, 1, 0, 0),
        Err(BuildError::UnimplementedScreen(16))
    );
    assert!(dir.backend.calls.is_empty(), "失败路零音频副作用（前置门）");
    // 同屏重入：音频两侧跳过（E-0008 同址判定沿）。
    rt.mgr
        .set_screen_with_audio(2, 0, &mut dir, &screens, 1, 0, 0)
        .unwrap();
    let n = dir.backend.calls.len();
    rt.mgr
        .set_screen_with_audio(2, 0, &mut dir, &screens, 1, 0, 0)
        .unwrap();
    assert_eq!(dir.backend.calls.len(), n, "同屏重入零新调用");
    assert_eq!(
        rt.mgr
            .set_screen_with_audio(16, 0, &mut dir, &screens, 1, 0, 0),
        Err(BuildError::UnimplementedScreen(16))
    );
    assert_eq!(dir.backend.calls.len(), n, "显式错后仍零新调用");
}

// ─────────────────────────
// ⑤ 真档 FDF 主菜单运行期（装配序真实数据面；真档门）
// ─────────────────────────

#[test]
fn preview_real_fdf_main_menu_runtime() {
    let Some((compiler, dfa, faces, _defs)) = corpus() else {
        return;
    };
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    // 真档 MainMenuFrame 定义树→工厂链（screenmgr_ext 先例+bin 装配序）。
    let tree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .expect("MM 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let root = rt
        .mgr
        .build_screen(2, Some(&node))
        .expect("MM 构建（工厂链）");
    // 屏根 FDF 名补登记（同 build_and_register 注记）。
    if let Some(name) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
        rt.mgr.arena.register_child_name(&name, FrameId(root));
    }
    rt.register_screen(2, FrameId(root)).expect("注册");
    rt.mgr.set_screen(2, 0).expect("首屏 MainMenu");

    // 呈现链（E-0216 装配序）：walk_screen 真档树求值 DrawList。
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let list = walk_screen(&rt.mgr.arena, &tree, FrameId(root), host, 800.0, |n| {
        backdrop_background(n).map(str::to_owned)
    });
    assert!(
        !list.quads.is_empty(),
        "真档 MainMenuFrame 呈现 quad 非空（frameui_e0216 同链）"
    );

    // 键盘链（预览读数形状）：TAB 兄弟序（注册序投影）→焦点转移至次项；
    // 重置焦点 SP 后 Enter 激活 → case0 → 延迟写 4。
    let sp = node_id(&rt, 2, "SinglePlayerButton");
    let bn = node_id(&rt, 2, "BattleNetButton");
    focus_on(&mut rt, 2, sp);
    let out = rt.tab_key(2, &nav_input(&rt, 2));
    assert!(
        matches!(
            out.iter()
                .find(|e| matches!(e, KbdNavEvent::SiblingWalk(_))),
            Some(KbdNavEvent::SiblingWalk(_))
        ),
        "真档注册集上兄弟遍历在列"
    );
    assert_eq!(
        focused(&rt, 2),
        Some(bn),
        "TAB 步进 SP→次参与项（真档注册序投影）"
    );
    focus_on(&mut rt, 2, sp);
    let out = rt.return_key(2, &PREVIEW_ACTIVATE_GATE);
    assert!(out.contains(&KbdNavEvent::Dispatched { screen: 2, case: 0 }));
    assert!(rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 2,
        value: 4
    }));
    assert!(rt.log.contains(&ActionEvent::Activated(
        evtchain::ActivationCall::GlobalSwitch { control: sp }
    )));
}

// ─────────────────────────
// ⑥ BNetMain 激活→case 路由组合（bin after_activation 门=ROUTE_SCREENS 的
// 库侧消费面：BN Main 激活分发的 case 同样经 route_case 出 CaseRouted/退场
// 武装——此前门=EXTENDED_BATCH 漏 15 的内容接缝；纯合成）
// ─────────────────────────

/// BN Main 合成树（E-0102 [15] 注册对子集：OK/Cancel/Logon/TOS）。
fn bnet_defs() -> DefNode {
    defs(&[
        ("TOSButton", BTN),
        ("LogonButton", BTN),
        ("OKButton", BTN),
        ("CancelButton", BTN),
    ])
}

#[test]
fn preview_bnet_main_activation_routes_cases() {
    let mut rt = EventRuntime::new();
    build_and_register(&mut rt, 15, &bnet_defs());
    rt.mgr.set_screen(15, 0).expect("BN Main 入场（装配步）");

    // 激活链（预览读数）：焦点 OKButton → Enter → fire → 槽3 case 16。
    let ok = node_id(&rt, 15, "OKButton");
    focus_on(&mut rt, 15, ok);
    let out = rt.return_key(15, &PREVIEW_ACTIVATE_GATE);
    assert!(out.contains(&KbdNavEvent::Dispatched {
        screen: 15,
        case: 16
    }));
    // 路由执行面（2026-11-19 菜单资源管线窗接线）：15 属 ROUTE_SCREENS，槽3
    // 分发直落 `GlueMgr::route_case` → `CaseRouted` 携真 handler（不再只
    // Recorded）；表外 case 才回 Recorded。
    assert!(
        rt.mgr.log.iter().any(|e| matches!(
            e,
            ScreenEvent::Ext(ExtEvent::CaseRouted {
                screen: 15,
                code: 16,
                ..
            })
        )),
        "BN Main case16 分发即路由（CaseRouted 在册）"
    );

    // 路由门组合（bin after_activation 同形）：ROUTE_SCREENS 含 15 →
    // route_case 消费 join 表行（CaseRouted 原样 handler/confidence/summary）。
    assert!(screenmgr::ROUTE_SCREENS.contains(&15));
    assert!(
        !screenmgr::EXTENDED_BATCH.contains(&15),
        "旧门漏 15（接缝本体）"
    );
    let log0 = rt.mgr.log.len();
    rt.mgr.route_case(15, 16).expect("BN Main case16 路由");
    let routed = rt.mgr.log[log0..]
        .iter()
        .find_map(|e| match e {
            ScreenEvent::Ext(ExtEvent::CaseRouted {
                screen: 15,
                code: 16,
                handler_va,
                ..
            }) => Some(*handler_va),
            _ => None,
        })
        .expect("CaseRouted 在册");
    assert_eq!(routed, cases::bnet_main_case(16).unwrap().handler_va);

    // CancelButton（case 17）：焦点+FUN_6f09dd80 非切屏——CaseRouted 即止
    //（BN Main 退场走 case 0x19，E-0118）。
    rt.mgr.route_case(15, 17).expect("case17 路由");
    // case 0x19 退场路：handler=FN_SETSCREEN → ExitSwitchArmed esi+0x168
    //（E-0063 CALLERS host 0x6f2d0db0 行；静态不定值不切屏）。
    rt.mgr.route_case(15, 0x19).expect("case0x19 路由");
    assert!(matches!(
        ext_events(&rt).last(),
        Some(ExtEvent::ExitSwitchArmed {
            screen: 15,
            arg_field: Some(0x168),
            ..
        })
    ));
    assert_eq!(rt.mgr.current, Some(15), "武装不切屏（静态不定值不猜）");

    // ESC：BN 族无槽21 ESC 语义在册（kbdnav 档注）——NoSemantics 零效果。
    let out = rt.escape_key(15, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 15,
        handler_va: 0,
        status: evtrt::EscStatus::NoSemantics,
    }));
    assert_eq!(rt.mgr.current, Some(15));
}

// ─────────────────────────
// ⑦ Options 取消→返回主菜单组合（取消/返回主菜单/音频过渡三面；纯合成）
// ─────────────────────────

#[test]
fn preview_options_cancel_returns_to_main_menu_with_audio() {
    let screens = match game_dll() {
        Some(_) => screens(),
        None => {
            eprintln!("skip-with-reason: 音频过渡段（真档缺失，合成面无音频依赖可验）");
            // 纯合成段（切屏链）仍可验：AudioDirector 需 Screens——跳过整测。
            return;
        }
    };
    let mut dir = recording_director(patch_resolver());
    let mut rt = EventRuntime::new();
    build_and_register(&mut rt, 2, &first_batch_defs(2));
    build_and_register(
        &mut rt,
        3,
        &defs(&[
            ("GameplayButton", BTN),
            ("VideoButton", BTN),
            ("SoundButton", BTN),
            ("OKButton", BTN),
            ("CancelButton", BTN),
        ]),
    );
    // 装配步入场：MM → Options（音频过渡入口，预览装配序）。
    rt.mgr
        .set_screen_with_audio(
            3,
            0,
            &mut dir,
            &screens,
            AUDIO_VERSION,
            AUDIO_PICK,
            AUDIO_RAND,
        )
        .expect("入场过渡");
    assert_eq!(rt.mgr.current, Some(3));

    // ESC=Cancel 同体执行面（E-0121 B 尾）：点击音+回滚+返回尾段
    //（界内分支 FUN_6f29b6b0(2)——延迟写 +0x180=2）。
    let since = rt.log.len();
    let out = rt.escape_key(3, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 3,
        handler_va: cases::SLOT21_OPTIONS_MENU,
        status: evtrt::EscStatus::Executed,
    }));
    assert!(rt.log[since..].contains(&ActionEvent::DelayedWrite {
        screen: 3,
        value: 2
    }));
    assert!(rt.log[since..].iter().any(
        |e| matches!(e, ActionEvent::AudioCall { va, arg: 2 } if *va == evtrt::targets::OPTIONS_OK_AUDIO)
    ));
    // pump 过渡（bin pump_batch screen=3 臂同形）：SUSPEND|=1 前置+音频过渡切回。
    assert!(!rt.mgr.suspend);
    assert_eq!(
        preview_pump(&mut rt, since, &mut dir, &screens),
        Some(2),
        "延迟消费步=音频过渡入口"
    );
    assert_eq!(rt.mgr.current, Some(2), "取消返回主菜单（E-0121②）");
    assert!(rt.mgr.suspend, "case0x16 消费 SUSPEND|=1 前置");
    // E-0273 事实③证序：过渡无前置离屏停——AudioLeft 已随旧假设移除；入场
    // 编排 AudioEntered{2} 在册。
    assert!(
        ext_events(&rt)
            .iter()
            .any(|e| matches!(e, ExtEvent::AudioEntered { screen: 2, .. })),
        "AUDIO-ENTERED screen=2 在册"
    );
}
