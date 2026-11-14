//! 游戏会话最小纵向链验收（P2 纵向·窗 2，纯消费刀）。
//!
//! 证据锚（全部在库，零新取证）：
//! - E-0212（mapload 数据面+装载序静态链；Booty Bay/DotA 六图锚值与
//!   `tests/mapload_e0212.rs` 同源钉定：w3i v18/flags 0x1c14/玩家 declared 2/
//!   TRIGSTR_000、w3e v11/'L'/193×97、双校验 rotate 0xcbecd758/present 3、
//!   DotA 无 war3map.j+present 6/w3e 'C'/129×129/玩家 declared 10；
//!   players items 长度 2/10 为本窗新增钉值）；
//! - E-0228（分流三支静态转录+地图支运行期坐实、锚②存在门+锚③弃装；
//!   DotA 无 j 与真机装载失败面的相关性不下断言——政策面放宽走通只证明数据面可装）；
//! - E-0008/E-0193/E-0206/E-0177/E-0126（经 glue::ingame 相位机：装载屏→
//!   CGameUI 构造期→无屏哨兵→GOM 离场链→结算屏→主菜单）。
//!
//! 四类必测路径：成功（Booty Bay 全链）/ 缺图（存在门）/ 缺 war3map.j
//! （DotA 默认政策）/ 格式错误（非 HM3W、HM3W 无嵌套 MPQ、非地图尾缀三类）。
//! 附加：分流拒绝、战役支 Unsupported、放宽政策 DotA 起会话、退出链与
//! HUD 快照、未决项清单。

use std::path::{Path, PathBuf};

use war3::game_session::{
    self, CommandResult, ExitState, LoadPolicy, LoadStage, PendingKind, SessionCommand,
    SessionError, StartOutcome, Transition,
};
use war3::glue::ingame::Phase;
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（与 mapload_e0212 同法；
/// `tag` 区分并行测试的临时文件名）。
fn booty_path(tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    // 临时名带测试标签：cargo 默认并行线程下多测试共用同名临时文件会互删互写。
    let tmp = std::env::temp_dir().join(format!("game_session_e0212_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// testdata/DotA v6.83d.w3x 直读路径（MapArchive 只读开档，不动语料）。
fn dota_path() -> PathBuf {
    let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
    p
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 转换记录的形状签名（文件长度不在锚表，仅核对顺序与种类）。
fn shape(trs: &[Transition]) -> Vec<&'static str> {
    trs.iter()
        .map(|t| match t {
            Transition::Dispatched(_) => "Dispatched",
            Transition::ContainerAccepted(_) => "ContainerAccepted",
            Transition::ContainerOpened => "ContainerOpened",
            Transition::BaseFileRead { .. } => "BaseFileRead",
            Transition::Checksums { .. } => "Checksums",
            Transition::ObjectDataRead { .. } => "ObjectDataRead",
            Transition::DooRead { .. } => "DooRead",
            Transition::Phase(_) => "Phase",
            Transition::SessionCreated { .. } => "SessionCreated",
        })
        .collect()
}

/// 路径①成功：Booty Bay 全链（定位→开档→w3i→双校验→w3e→j→建会话）。
#[test]
fn success_path_booty_bay() {
    let tmp = booty_path("ok");
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let mut session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    let _ = std::fs::remove_file(&tmp);

    // 状态转换（序=引擎装载序；Phase 对=Loading→WaitWorld 时序模型）。
    assert_eq!(
        shape(session.transitions()),
        vec![
            "Dispatched",
            "ContainerAccepted",
            "ContainerOpened",
            "BaseFileRead", // war3map.w3i
            "Checksums",
            "BaseFileRead", // war3map.w3e
            "BaseFileRead", // war3map.j
            "DooRead",      // war3map.doo（世界初始化前置带邻站位相）
            "Phase",
            "Phase",
            "SessionCreated",
        ]
    );
    assert_eq!(
        session.phase_history(),
        &[Phase::Glue, Phase::Loading, Phase::WaitWorld]
    );
    assert_eq!(session.phase(), Phase::WaitWorld, "headless 上限相位");

    // 元数据（E-0212 六图锚）。
    let md = session.metadata();
    assert_eq!(md.container_name, b"Booty Bay");
    assert_eq!(md.w3i_version, 18);
    assert_eq!(md.w3i_flags, 0x1c14);
    assert_eq!(
        md.w3i_name_cstr, b"TRIGSTR_003",
        "首串域 raw（语义 UNPROVEN）"
    );
    assert_eq!(md.player_slots.len(), 4);
    // 双校验（刀7 六图锚）：rotate/present/sha1。
    assert_eq!(md.checksums.rotate, 0xcbec_d758);
    assert_eq!(md.checksums.present.len(), 3, "对战图 3/8（缺 .w3u 族）");
    assert_eq!(
        hex(&md.checksums.sha1),
        "5df27df563e01523748f9bb3931470591651676b"
    );

    // 玩家初始化（w3i 段表）。
    assert_eq!(session.player_count_declared(), Some(2));
    assert_eq!(session.players().len(), 2);
    assert_eq!(session.players()[0].name, b"TRIGSTR_000");

    // 地形摘要（w3e 引擎读体锚）。
    let t = session.terrain().expect("默认政策含 w3e");
    assert_eq!(
        (
            t.version,
            t.tileset_letter,
            t.tileset_flag,
            t.width,
            t.height
        ),
        (11, b'L', 0, 193, 97)
    );
    assert!(
        session.script().is_some(),
        "war3map.j 在档（VM 面 Pending）"
    );

    // JASS 最小运行时接线（E-0211 消费刀③）：装载段字节级入口喂入——
    // 扫描摘要与 jass_runtime_e0211 语料锚同源（21075B/556 行/0 声明）。
    {
        use war3::script_runtime::{ScanSummary, SessionOutcome};
        let report = session.script_runtime().scan_report().expect("UTF-8 可扫");
        assert_eq!(report.source_bytes, 21075);
        assert_eq!(report.lines, 556);
        assert_eq!(report.declarations.len(), 0);
        // 会话单次调用：Scanned 摘要+受控 GetHandleId 恒等探测。
        let rec = session.invoke_script_once();
        let SessionOutcome::Scanned(sum @ ScanSummary { .. }) = rec.outcome else {
            panic!("Booty Bay 应得 Scanned 摘要");
        };
        assert_eq!(sum.source_bytes, 21075);
        assert_eq!(sum.lines, 556);
        assert_eq!(sum.native_declarations, 0);
        assert_eq!(sum.probe.native, "GetHandleId");
        assert_eq!(sum.probe.arg, 0);
        assert_eq!(sum.probe.returned, 0);
    }

    // HUD 快照（HUD/输入窗口消费面）。
    let hud = session.hud_snapshot();
    assert_eq!(hud.phase, Phase::WaitWorld);
    assert_eq!(hud.screen_enum, 0x11, "对局期无屏哨兵（E-0008 增补）");
    assert!(!hud.paused);
    assert_eq!(hud.map_name, "Booty Bay");
    assert_eq!(hud.w3i_version, 18);
    assert_eq!(hud.player_count, 2);
    assert!(!hud.exited);

    // 相位机 glue 屏迹：装载屏 → 无屏。
    assert_eq!(session.lifecycle().trace(), &[1u32, 0x11]);
}

/// 路径②缺图：存在门（锚②）失败，止于 Dispatched，无部分会话。
#[test]
fn missing_map_reports_locate_failure() {
    let missing = std::env::temp_dir().join("game_session_e0212_missing.w3m");
    let _ = std::fs::remove_file(&missing);
    let out = game_session::LoadSession::new(&missing, LoadPolicy::default()).run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Locate);
            assert!(matches!(f.error, SessionError::MapNotFound(_)));
            assert_eq!(
                shape(&f.transitions),
                vec!["Dispatched"],
                "失败即止：无开档无残留（锚③同义）"
            );
            assert!(f.error.reason().contains("game_session_e0212_missing.w3m"));
        }
        other => panic!("缺图应失败，得 {other:?}"),
    }
}

/// 路径③缺 war3map.j：DotA（六图无 j 唯一样本）默认政策失败；
/// 失败点在 ReadScript（w3i/双校验/w3e 已过——与本链模型序一致，锚位见 LoadStage 注记）。
#[test]
fn missing_script_fails_at_read_script_stage() {
    let out = game_session::LoadSession::new(dota_path(), LoadPolicy::default()).run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::ReadScript);
            assert_eq!(f.error, SessionError::MissingFile("war3map.j"));
            assert_eq!(
                shape(&f.transitions),
                vec![
                    "Dispatched",
                    "ContainerAccepted",
                    "ContainerOpened",
                    "BaseFileRead", // w3i
                    "Checksums",
                    "BaseFileRead", // w3e
                ],
                "j 前各步已完成并留痕"
            );
            // 双校验 present=6（刀7 DotA 锚）。
            let ck = f.transitions.iter().find_map(|t| match t {
                Transition::Checksums { present, .. } => Some(*present),
                _ => None,
            });
            assert_eq!(ck, Some(6));
        }
        other => panic!("DotA 默认政策应失败于缺 j，得 {other:?}"),
    }
}

/// 路径④格式错误三类：非 HM3W / HM3W 无嵌套 MPQ / 非地图尾缀。
#[test]
fn format_error_paths() {
    // (a) 存在但非 HM3W 容器。
    let garbage = std::env::temp_dir().join("game_session_e0212_garbage.w3m");
    std::fs::write(&garbage, b"JUNKjunkJUNKjunk".repeat(64)).expect("写盘");
    let out = game_session::LoadSession::new(&garbage, LoadPolicy::default()).run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Open);
            assert!(matches!(f.error, SessionError::ContainerOpen(_)));
            assert!(f.error.reason().contains("HM3W"));
        }
        other => panic!("垃圾容器应失败，得 {other:?}"),
    }

    // (b) HM3W 头成立但 0x200 处无嵌套 MPQ 头（锚③弃装）。
    let hollow = std::env::temp_dir().join("game_session_e0212_hollow.w3m");
    let mut buf = vec![0u8; 0x400];
    buf[..4].copy_from_slice(b"HM3W");
    buf[8..18].copy_from_slice(b"HollowMap!");
    std::fs::write(&hollow, &buf).expect("写盘");
    let out = game_session::LoadSession::new(&hollow, LoadPolicy::default()).run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Open);
            assert!(matches!(f.error, SessionError::ContainerOpen(_)));
            assert!(f.error.reason().contains("MPQ"), "嵌套头缺失面");
            // 尾缀门已过（W3m）才进开档。
            assert_eq!(
                shape(&f.transitions),
                vec!["Dispatched", "ContainerAccepted"]
            );
        }
        other => panic!("空壳容器应失败，得 {other:?}"),
    }

    // (c) 存在但非地图尾缀（FUN_6f702cd0 皆不中=弃装）。
    let txt = std::env::temp_dir().join("game_session_e0212_notes.txt");
    std::fs::write(&txt, b"not a map").expect("写盘");
    let out = game_session::LoadSession::new(&txt, LoadPolicy::default()).run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Open);
            assert_eq!(f.error, SessionError::NotMapContainer);
            assert_eq!(shape(&f.transitions), vec!["Dispatched"]);
        }
        other => panic!("非地图尾缀应失败，得 {other:?}"),
    }
    for p in [&garbage, &hollow, &txt] {
        let _ = std::fs::remove_file(p);
    }
}

/// 分流拒绝（Replay/Idle 非错误）与战役支 Unsupported（显式未实现）。
#[test]
fn branch_rejections_and_campaign_unsupported() {
    // 录像支：分流即拒，不触盘（文件不存在也不报缺图）。
    let out = game_session::LoadSession::new("X:/no/such/replay.w3g", LoadPolicy::default()).run();
    assert!(matches!(
        out,
        StartOutcome::BranchRejected {
            branch: war3::mapload::loadchain_flow::Branch::Replay
        }
    ));
    // Idle 支：空路径。
    let out = game_session::LoadSession::new("", LoadPolicy::default()).run();
    assert!(matches!(
        out,
        StartOutcome::BranchRejected {
            branch: war3::mapload::loadchain_flow::Branch::Idle
        }
    ));
    // 战役支：本链序=存在门先于尾缀门（锚②序依据），故给一个存在的 .w3n。
    let w3n = std::env::temp_dir().join("game_session_e0212_camp.w3n");
    std::fs::write(&w3n, b"campaign stub").expect("写盘");
    let out = game_session::LoadSession::new(&w3n, LoadPolicy::default()).run();
    match out {
        StartOutcome::Unsupported { what } => assert!(what.contains(".w3n")),
        other => panic!("战役支应 Unsupported，得 {other:?}"),
    }
    let _ = std::fs::remove_file(&w3n);
}

/// 放宽政策：DotA（无 j）以 w3i+w3e 起会话——证明必需集是产品面而非
/// 引擎断言（引擎侧 war3map.j 必需面 UNPROVEN，E-0212 未决⑦+E-0228 事实⑤）。
#[test]
fn relaxed_policy_starts_dota_without_script() {
    let policy = LoadPolicy {
        base_files: &["war3map.w3i", "war3map.w3e"],
    };
    let out = game_session::LoadSession::new(dota_path(), policy).run();
    let mut session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("放宽政策 DotA 应成功，得 {other:?}"),
    };
    assert!(session.script().is_none(), "j 未在必需集");
    // 未装载政策=empty 运行时：单次调用得 NoScript·Absent（防误读为
    // 「地图无脚本」——E-0211 消费注记口径）。
    {
        use war3::script_runtime::{NoScriptReason, SessionOutcome};
        let rec = session.invoke_script_once();
        assert!(matches!(
            rec.outcome,
            SessionOutcome::NoScript {
                reason: NoScriptReason::Absent,
                bytes: 0
            }
        ));
    }
    let md = session.metadata();
    assert_eq!(md.w3i_version, 25);
    assert_eq!(md.checksums.present.len(), 6);
    assert_eq!(session.player_count_declared(), Some(10));
    assert_eq!(session.players().len(), 10);
    let t = session.terrain().expect("w3e 在必需集");
    assert_eq!(
        (t.version, t.tileset_letter, t.width, t.height),
        (11, b'C', 129, 129)
    );
    assert_eq!(session.phase(), Phase::WaitWorld);
}

/// 退出链（E-0177/E-0126）与输入面：未实现命令显式 Unsupported；
/// 退出每会话一次；HUD 终态。
#[test]
fn exit_chain_and_command_surface() {
    let tmp = booty_path("exit");
    let mut session = match game_session::LoadSession::new(&tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("应成功，得 {other:?}"),
    };
    let _ = std::fs::remove_file(&tmp);

    // 未实现命令面：显式 Unsupported（对局命令域归 netcmd 面）。
    assert_eq!(
        session.submit(SessionCommand::Other("对局内命令")),
        CommandResult::Unsupported("对局内命令")
    );

    // 退出链三段。
    assert_eq!(
        session.submit(SessionCommand::ExitToMenu),
        CommandResult::Exited(vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue])
    );
    assert_eq!(session.exit_state(), Some(ExitState::BackToGlue));
    assert_eq!(session.phase(), Phase::BackToGlue);

    // HUD 终态：回主菜单屏。
    let hud = session.hud_snapshot();
    assert!(hud.exited);
    assert_eq!(hud.screen_enum, 2, "MainMenuFrame");
    assert_eq!(
        session.phase_history(),
        &[
            Phase::Glue,
            Phase::Loading,
            Phase::WaitWorld,
            Phase::Ending,
            Phase::ScoreScreen,
            Phase::BackToGlue
        ]
    );

    // 二次退出=违例拒绝。
    assert!(matches!(
        session.submit(SessionCommand::ExitToMenu),
        CommandResult::Rejected(_)
    ));
}

/// 未决项清单（任务硬门：运行期未知面必须显式在册）。
#[test]
fn pending_items_are_explicit() {
    let items = game_session::pending_items();
    assert!(items.len() >= 8);
    assert!(items
        .iter()
        .any(|i| i.kind == PendingKind::Unsupported && i.what.contains("战斗规则")));
    assert!(items
        .iter()
        .any(|i| i.kind == PendingKind::Unsupported && i.what.contains("war3map.j")));
    assert!(items
        .iter()
        .any(|i| i.kind == PendingKind::Pending && i.what.contains("世界推进")));
    // Live 相位 headless 无置入口：相位史不含 Live。
    let tmp = booty_path("pend");
    let session = match game_session::LoadSession::new(&tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("应成功，得 {other:?}"),
    };
    let _ = std::fs::remove_file(&tmp);
    assert!(!session.phase_history().contains(&Phase::Live));
}
