//! P1 页面纵向班·刀4/刀5——装载流→Loading 屏纵向链 + SS case0xe TeamColor
//! 关闭链通道（纯消费零新 REA job）。
//!
//! 消费证据：
//! - **E-0121②**（MM case0x16 延迟写 +0x250=1+全局请求 2；case0x19 消费
//!   「==1 → Loading 跳过由载入流自管」——MM 侧不切屏）；
//! - **E-0212 事实A**（启动体 FUN_6f2848d0：缺档 289 失败锚→错误支**不
//!   SetScreen**；成功支双校验→**SetScreen**→世界启动 FUN_6f1c5bb0——
//!   Loading 屏进入=装载成功边界的后置动作）；
//! - **E-0177/E-0126**（对局退出链终点回主菜单族；game_session hud 终态
//!   screen_enum=2）；
//! - **E-0029/E-0129**（音频槽/过渡编排——set_screen_with_audio 既有面）；
//! - **E-0194①②**（SS case0xe=ScoreScreenTeamColorButton→关闭队伍颜色
//!   面板族四内层序：空谓词门→切换器→逐玩家清理×N→拆除主；
//!   `route_ss_team_color` 执行面）。
//!
//! 纵向口径：优先级 1「Title→Loading→MainMenu」的装载段闭环——
//! MM（case0x16/0x19 跳过）→ 装载成功 → Loading 屏进入（音频过渡）→
//! 会话相位 → 退出三段 → 回 MM；失败支不切屏（启动体失败锚位形）。
//! 语料 `testdata/WarcraftIIIFrozenThrone`（Game.dll `e04d1716…` 动前核
//! 哈希；Booty Bay 自 war3.mpq 提取——game_session_e0212 同法）。

mod common;

use common::sha256;
use std::path::{Path, PathBuf};
use war3::audio::{self, AudioDirector, LoopFrameState, NullBackend};
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::game_session::{CommandResult, LoadPolicy, LoadSession, SessionCommand, StartOutcome};
use war3::glue::evtrt::EventRuntime;
use war3::glue::ingame::Phase;
use war3::glue::pageface::{self, FaceState};
use war3::glue::screenmgr::{ExtEvent, ScreenEvent};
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

/// FDF 语料（基档 war3.mpq：TOC 63+三模板；pages_vertical 同口径）。
fn corpus() -> (Dfa, ValueFaces, TreeCompiler) {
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
    (dfa, faces, compiler)
}

/// Booty Bay 提取到临时盘（game_session_e0212 同法）。
fn booty_path(tag: &str) -> PathBuf {
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let bytes = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("loading_vertical_e0212_booty_{tag}.w3m"));
    std::fs::write(&tmp, bytes).expect("临时盘写入");
    tmp
}

/// 纵向装配：Title/Loading/MM 三屏 + 音频编排（null 后端+miss 解析器——
/// miss=enter_screen 失败回退原名语义内建，E-0129）。
fn rig() -> (
    EventRuntime,
    TreeCompiler,
    Dfa,
    ValueFaces,
    Screens<'static>,
    AudioDirector<NullBackend, impl Fn(&str) -> Option<String>>,
) {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    // Title 纯代码屏。
    rt.mgr.build_screen(0, None).expect("Title 构建");
    // Loading/MM：FDF 通道+注册。
    for (i, name) in [(1u8, "Loading"), (2, "MainMenuFrame")] {
        let tree = compiler.build(name, &dfa, &faces).expect("定义树");
        let node = def_node_from_tree(&tree, tree.root());
        let root = rt
            .mgr
            .build_screen(i, Some(&node))
            .unwrap_or_else(|e| panic!("屏 {i} 构建：{e:?}"));
        rt.register_screen(i, FrameId(root))
            .unwrap_or_else(|e| panic!("屏 {i} 注册：{e:?}"));
    }
    let game = assert_hash("Game.dll", GAME_DLL_SHA256);
    let screens = {
        // 'static 借用：表内 &str 指向文件字节——泄漏承载（测试进程生命期）。
        let bytes: &'static [u8] = Box::leak(game.into_boxed_slice());
        let pe = PeImage::parse(bytes).expect("Game.dll PE 解析");
        Screens::parse(&pe).expect("描述符+音频槽表")
    };
    let director = AudioDirector {
        backend: NullBackend,
        resolver: |_name: &str| None::<String>,
        master_flags: audio::master::SCREEN_MUSIC,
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
    (rt, compiler, dfa, faces, screens, director)
}

/// MM「开始游戏装载路」前置两步（case0x16 写→case0x19 消费跳过；
/// E-0121②：==1 → Loading 由载入流自管，MM 侧不切屏）。
fn mm_request_loading(rt: &mut EventRuntime) {
    rt.dispatch_case(2, 0x16, 0);
    assert_eq!(rt.mgr.global_request, Some(2), "全局切屏请求=2（E-0121）");
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(
        rt.mgr.current,
        Some(2),
        "==1 跳过：MM 不切屏（E-0121② 载入流自管）"
    );
    assert!(
        rt.mgr
            .log
            .iter()
            .any(|e| matches!(e, ScreenEvent::DelayedLoadingSkip { screen: 2 })),
        "DelayedLoadingSkip 事件在档"
    );
}

// ── leg 1：装载成功 → Loading 屏进入（音频过渡）→ 会话 → 退出回 MM ──

#[test]
fn leg_load_success_enters_loading_and_exits_to_menu() {
    let (mut rt, _compiler, _dfa, _faces, screens, mut director) = rig();
    // Title → MM（优先级 1 干线首段）。
    rt.mgr.switch_screen(0).expect("入场 Title");
    rt.dispatch_case(0, 1, 0);
    assert_eq!(rt.mgr.current, Some(2));
    // MM 装载路前置（跳过位形）。
    mm_request_loading(&mut rt);

    // 装载流（game_session LoadSession：HM3W→嵌套→w3i→双校验→w3e→j→会话）。
    let tmp = booty_path("ok");
    let mut session = match LoadSession::new(&tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    let _ = std::fs::remove_file(&tmp);

    // E-0212 成功支桥：装载成功边界 → SetScreen(1=Loading)+音频过渡
    //（启动体成功支「双校验→SetScreen→世界启动」的装配序承载）。
    let outcome = rt
        .mgr
        .set_screen_with_audio(1, 0, &mut director, &screens, 1, 0, 0)
        .expect("Loading 屏进入");
    assert_eq!(rt.mgr.current, Some(1), "装载成功→Loading 屏");
    let ext: Vec<&ExtEvent> = rt
        .mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect();
    assert!(
        ext.iter()
            .any(|e| matches!(e, ExtEvent::AudioLeft { screen: 2 })),
        "离屏停（MM）先行"
    );
    assert!(
        ext.iter()
            .any(|e| matches!(e, ExtEvent::AudioEntered { screen: 1, .. })
                || matches!(e, ExtEvent::AudioAbsent { screen: 1 })),
        "Loading 入屏编排（outcome={:?}）",
        outcome
    );
    // Loading 页八面登记复核（资源/布局闭合、命中 Pending）。
    let p = pageface::page(1).expect("Loading 页登记");
    assert!(matches!(p.resource, FaceState::Closed { .. }));
    assert!(matches!(p.hit_area, FaceState::Pending { .. }));

    // 会话面：headless 上限相位（game_session 既有口径）。
    assert_eq!(session.phase(), Phase::WaitWorld);

    // 退出链（E-0177/E-0126 三段）→ glue 侧回 MM（hud 终态 screen_enum=2）。
    assert_eq!(
        session.submit(SessionCommand::ExitToMenu),
        CommandResult::Exited(vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue])
    );
    let hud = session.hud_snapshot();
    assert_eq!(hud.screen_enum, 2, "HUD 终态=MainMenuFrame");
    rt.mgr
        .set_screen_with_audio(2, 0, &mut director, &screens, 1, 0, 0)
        .expect("回 MM");
    assert_eq!(rt.mgr.current, Some(2), "退出终点回主菜单");
}

// ── leg 2：装载失败 → 不切屏（启动体 289 失败锚位形）──

#[test]
fn leg_load_failure_keeps_main_menu() {
    let (mut rt, _compiler, _dfa, _faces, _screens, _director) = rig();
    rt.mgr.switch_screen(0).expect("入场 Title");
    rt.dispatch_case(0, 1, 0);
    mm_request_loading(&mut rt);

    // 缺档失败（E-0212 缺档 289 失败锚）：错误支不 SetScreen——MM 保持。
    let out = LoadSession::new("X:/no/such/missing.w3m", LoadPolicy::default()).run();
    assert!(
        matches!(out, StartOutcome::Failed(_)),
        "缺档=Failed（289 失败锚位形），得 {out:?}"
    );
    assert_eq!(
        rt.mgr.current,
        Some(2),
        "装载失败不切屏（启动体错误支无 SetScreen，E-0212）"
    );
    // 页登记面：Loading 失败路径=弹窗请求行（popupface 屏1 行 0x80）+显示 Pending。
    let row = war3::glue::popupface::requests_for_screen(1)
        .find(|s| s.buffer_size == Some(0x80))
        .expect("CLoading 装载态门弹窗行");
    assert_eq!(row.case, None, "槽55 体通道非 case 行");
}

// ── leg 3（刀5）：SS case0xe → TeamColor 面板关闭链通道 ──

#[test]
fn leg_ss_teamcolor_close_channel() {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let tree = compiler
        .build("ScoreScreenFrame", &dfa, &faces)
        .expect("SS 树");
    let node = def_node_from_tree(&tree, tree.root());
    let root = rt.mgr.build_screen(12, Some(&node)).expect("SS 构建");
    rt.register_screen(12, FrameId(root)).expect("SS 注册");

    // 打开侧：caller 未证（E-0194①）——显式注入原语（switch_to）承载。
    rt.mgr.teamcolor.switch_to(Some(0x1234_5678));
    assert!(!rt.mgr.teamcolor.is_empty(), "面板在场（空谓词门=false）");

    // case0xe 执行面：路由+关闭链（E-0194② 四内层序；player_count=+0x184
    // 运行期读数显式输入）。
    rt.mgr.route_ss_team_color(3).expect("case0xe 通道");
    assert_eq!(rt.mgr.teamcolor.current, None, "关闭链清当前面板");
    let closed: Vec<&ExtEvent> = rt
        .mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect();
    assert!(closed.iter().any(|e| matches!(
        e,
        ExtEvent::CaseRouted {
            screen: 12,
            code: 0x0e,
            ..
        }
    )));
    assert!(
        closed.iter().any(|e| matches!(
            e,
            ExtEvent::TeamColorClosed {
                screen: 12,
                empty_gate: false,
                players_cleaned: 3
            }
        )),
        "关闭链事件（四内层序+逐玩家×3）"
    );
    // 面板日志尾序：三位清+解析对（拆除主收尾）。
    use war3::glue::teamcolor::PanelEvent;
    let log = &rt.mgr.teamcolor.log;
    assert!(matches!(
        log[log.len() - 2],
        PanelEvent::TeardownBitsCleared
    ));
    assert!(matches!(
        log[log.len() - 1],
        PanelEvent::TeardownResolvePair
    ));

    // 空态早退（门=true 不走内层，E-0194②）：再路由=Noop 位形。
    rt.mgr.route_ss_team_color(3).expect("空态再路由");
    let closed2: Vec<&ExtEvent> = rt
        .mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect();
    assert!(
        closed2.iter().any(|e| matches!(
            e,
            ExtEvent::TeamColorClosed {
                empty_gate: true,
                players_cleaned: 0,
                ..
            }
        )),
        "空谓词门早退位形"
    );
}
