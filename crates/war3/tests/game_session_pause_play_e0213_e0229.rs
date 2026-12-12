//! game_session 命令面两刀验收（2026-11-13 命令面班，纯消费零取证）。
//!
//! 刀①暂停/恢复挂点（E-0213 面②；挂点=仲裁结论 2026-11-13：
//! `game_session.submit`——655b8c0a 待仲裁件①移交）：
//! - 命令对 0xa0001/0xa0002、状态字节 1/2、发送核 `FUN_6f27df60`/`FUN_6f3496b0`
//!   三元组单一源=glue::ingame `PAUSE_EMIT`/`RESUME_EMIT`（canon=camstate 刀3；
//!   acab12f 刀B 相位机 `pause()/resume()` 在库）；
//! - 真值表三 Violation（PauseNotInGame/AlreadyPaused/NotPaused）+时序步
//!   （`Step::PauseObserved`/`ResumeObserved`）+显式发射与采样观测双轨语义；
//! - **[gs+0x20]==0 暂停冻结锚**（`FUN_6f27d450` 平移未暂停门，E-0213 面四）
//!   只作静态对应注记——运行期逐帧冻结不下断言（本文件无此类断言）。
//!
//! 刀②Skirmish Play 请求接线（E-0229 面2 ⑤/⑧；572de224 刀F3 尾段消费）：
//! - 装载门位 `PLAY_REQUEST_GATE_BIT` ≡ mapload `SESSION_GATE_BIT`（0x200，
//!   E-0212 锚① `FUN_6f2850c0` 同形）跨模块互证锚（src 内编译期 const 断言
//!   +本文件运行时复核）；
//! - `PlayRequest` 具名形 → `LoadSession::from_play_request` → 既有
//!   classify→存在门→容器链（Booty Bay 真档正例+分流/缺图/门位清位负例）；
//! - 通道接收端派发环（E-0229 未决4）未证不实现——显式 Pending 在册。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）；DotA
//! v6.83d.w3x（缺 war3map.j 负例）缺失走 skip-with-reason 门，不充绿；
//! 语料重打包后脚本可读到（顶名或 scripts\ 回落臂）时前提失效同样
//! skip-with-reason（2026-12-12 语料漂移门）。
//!
//! 基线同步（2026-12-12 PAUSE-PLAY-FIX-W）：218ceacb（R191）`PlayRequest` 增
//! `game_type_flags`（`[setup+0xa0]` 域；E-0338 S3 双形表：LAN 读档源直调形
//! =0x200 字面／LAN 创房源=1／Skirmish 9 参形全值 UNPROVEN 产品传 0）后，
//! 本套件全部构造点按 Skirmish 臂产品形补 `game_type_flags: 0`（bit9 清＝
//! 带门证据）——存档局路由前置不命中，各 Play 场景原意零漂移。

use std::path::{Path, PathBuf};

use war3::game_session::{
    self, CommandResult, LoadOrigin, LoadPolicy, LoadStage, PendingKind, PlayRequest,
    SessionCommand, SessionError, StartOutcome, Transition,
};
use war3::glue::cases;
use war3::glue::ingame::{Phase, Sample, Step, PAUSE_EMIT, RESUME_EMIT};
use war3::mapload::loadchain_flow::{self, Branch};
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（与 game_session_e0212 同法）。
fn booty_path(tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("game_session_cmd_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn started_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn rejected_contains(r: &CommandResult, needle: &str) {
    match r {
        CommandResult::Rejected(reason) => assert!(
            reason.contains(needle),
            "拒因应含「{needle}」，得 {reason:?}"
        ),
        other => panic!("应 Rejected，得 {other:?}"),
    }
}

/// 刀①：暂停/恢复真值表（三 Violation+命令对发射全录+旗镜像+合法窗）。
#[test]
fn pause_resume_truth_table() {
    let mut session = started_session("truth");

    // 合法窗：headless 会话相位=WaitWorld（对局内）；Live 无置入口（口径）。
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert!(session.phase().is_in_game());

    // (a) 未暂停即恢复 → NotPaused。
    rejected_contains(
        &session.submit(SessionCommand::Unpause),
        "未暂停，无恢复命令可发",
    );

    // (b) 暂停 → PAUSE_EMIT（三元组=canstate 单一源）；旗镜像翻转。
    assert_eq!(
        session.submit(SessionCommand::Pause),
        CommandResult::Emitted(PAUSE_EMIT)
    );
    assert!(session.hud_snapshot().paused);

    // (c) 重复暂停 → AlreadyPaused（命令对状态字节 1/2 配对语义）。
    rejected_contains(
        &session.submit(SessionCommand::Pause),
        "已暂停：命令对状态字节 1/2 配对",
    );

    // (d) 恢复 → RESUME_EMIT；旗镜像回零。
    assert_eq!(
        session.submit(SessionCommand::Unpause),
        CommandResult::Emitted(RESUME_EMIT)
    );
    assert!(!session.hud_snapshot().paused);

    // (e) 再恢复 → NotPaused。
    rejected_contains(
        &session.submit(SessionCommand::Unpause),
        "未暂停，无恢复命令可发",
    );

    // 发射全录（保序；相位机单一记录面）。
    assert_eq!(
        session.lifecycle().pause_emits(),
        &[PAUSE_EMIT, RESUME_EMIT]
    );
    // 暂停/恢复不推动相位（E-0213 面②命令对不改会话相位面）。
    assert_eq!(session.phase(), Phase::WaitWorld);

    // (f) 退出后暂停 → PauseNotInGame（合法窗=对局相位 WaitWorld/Live）。
    assert!(matches!(
        session.submit(SessionCommand::ExitToMenu),
        CommandResult::Exited(_)
    ));
    rejected_contains(
        &session.submit(SessionCommand::Pause),
        "暂停/恢复命令对只能在对局相位",
    );
    assert!(!session.phase_history().contains(&Phase::Live));
}

/// 刀①：命令对发射三元组与 camstate 常量单一源对合（不复制字面量）。
#[test]
fn pause_emit_triple_matches_camstate_canon() {
    use war3::camstate::{self, pause_vtables};
    assert_eq!(PAUSE_EMIT.cmd, camstate::CMD_PAUSE);
    assert_eq!(PAUSE_EMIT.state_byte, camstate::PAUSE_STATE_PAUSE);
    assert_eq!(PAUSE_EMIT.send_core_va, pause_vtables::FN_SEND_PAUSE);
    assert_eq!(RESUME_EMIT.cmd, camstate::CMD_UNPAUSE);
    assert_eq!(RESUME_EMIT.state_byte, camstate::PAUSE_STATE_RESUME);
    assert_eq!(RESUME_EMIT.send_core_va, pause_vtables::FN_SEND_UNPAUSE);
    // 命令码定案（FUN_6f3a53b0 汇编，E-0213 面②）。
    assert_eq!(camstate::CMD_PAUSE, 0x0a_0001);
    assert_eq!(camstate::CMD_UNPAUSE, 0x0a_0002);
    // 暂停冻结静态锚在册（注记面；运行期逐帧行为本文件不断言）。
    assert_eq!(camstate::pan_gates::FN_PAN_APPLY, 0x6f27_d450);
}

/// 刀①：时序步双轨——采样旗翻转派生 PauseObserved/ResumeObserved；
/// 显式发射翻旗后同向采样无翻转可观测（glue::ingame 双路径口径）。
#[test]
fn pause_observation_steps_dual_path() {
    let mut session = started_session("obs");
    let sample = |t_ms: u32, paused: bool| Sample {
        t_ms,
        screen_enum: 0x11,
        ui_present: true,
        objects_ready: false,
        paused,
    };

    // 采样路径：对局相位内旗翻转 → 观测步。
    let steps = session.absorb_sample(&sample(1, true));
    assert!(steps.contains(&Step::PauseObserved), "得 {steps:?}");
    assert!(session.hud_snapshot().paused);
    let steps = session.absorb_sample(&sample(2, false));
    assert!(steps.contains(&Step::ResumeObserved), "得 {steps:?}");
    assert!(!session.hud_snapshot().paused);

    // 双轨语义：显式发射已翻旗，同向采样零翻转步。
    assert!(matches!(
        session.submit(SessionCommand::Pause),
        CommandResult::Emitted(_)
    ));
    let steps = session.absorb_sample(&sample(3, true));
    assert!(
        !steps.contains(&Step::PauseObserved),
        "发射已翻旗，同向采样不得再派生翻转步：{steps:?}"
    );
}

/// 刀②正例：Booty Bay Play 请求全链（分流前置→classify→存在门→容器链→会话）。
#[test]
fn play_request_booty_bay_positive() {
    let tmp = booty_path("play");
    let req = PlayRequest {
        map_path: tmp.clone(),
        flags: game_session::PLAY_REQUEST_GATE_BIT,
        // Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。
        game_type_flags: 0,
    };
    let loader = game_session::LoadSession::from_play_request(req, LoadPolicy::default());
    assert_eq!(loader.origin(), LoadOrigin::MenuPlay { gate_bit: true });
    let out = loader.run();
    let _ = std::fs::remove_file(&tmp);
    let session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("Play 请求 Booty Bay 应成功入会话，得 {other:?}"),
    };

    // 装载序走既有链：首步=Dispatched(Map)（FUN_6f2c4c30 classify）。
    assert!(matches!(
        session.transitions()[0],
        Transition::Dispatched(Branch::Map)
    ));
    // 两源可辨：会话持 MenuPlay 源（gate 位置位=档内路径探测形）。
    assert_eq!(session.origin(), LoadOrigin::MenuPlay { gate_bit: true });
    // 装载结果与 -loadfile 链同构（同 run() 单体）。
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert_eq!(session.metadata().container_name, b"Booty Bay");
    assert_eq!(session.metadata().w3i_version, 18);
    assert_eq!(session.player_count_declared(), Some(2));

    // -loadfile 源对照（同链不同源）。
    let tmp2 = booty_path("playlf");
    let out = game_session::LoadSession::new(&tmp2, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp2);
    let lf = match out {
        StartOutcome::Started(s) => s,
        other => panic!("应成功，得 {other:?}"),
    };
    assert_eq!(lf.origin(), LoadOrigin::LoadFile);
}

/// 刀②：装载门位跨模块互证锚（编译期 const 断言在 src；此处运行时复核）
/// +请求形字段族/链表单一源（glue::cases 第十三面）对合。
#[test]
fn play_request_gate_bit_cross_module_anchor() {
    assert_eq!(cases::PLAY_REQUEST_GATE_BIT, 0x200);
    assert_eq!(loadchain_flow::SESSION_GATE_BIT, 0x200);
    assert_eq!(
        game_session::PLAY_REQUEST_GATE_BIT,
        loadchain_flow::SESSION_GATE_BIT,
        "E-0229 ⑤ 与 E-0212 锚① 两窗独立登记必须同值"
    );

    // 位真值（旗标打包位与门位并存时按位判）。注：组位 0x600=0x400|0x200
    // 本身含门位，清位例须取不含 0x200 的打包位（0x400/0x40）。
    // game_type_flags 与 gate_bit 判定无涉，取 Skirmish 形 0（基线同步 218ceacb）。
    assert!(PlayRequest {
        map_path: PathBuf::new(),
        flags: 0x200,
        game_type_flags: 0,
    }
    .gate_bit());
    assert!(PlayRequest {
        map_path: PathBuf::new(),
        flags: 0x400 | 0x200, // FUN_6f2c1510 组位与门位并存
        game_type_flags: 0,
    }
    .gate_bit());
    assert!(!PlayRequest {
        map_path: PathBuf::new(),
        flags: 0x400,
        game_type_flags: 0,
    }
    .gate_bit());
    assert!(!PlayRequest {
        map_path: PathBuf::new(),
        flags: 0x40, // FUN_6f2c1510 五连读组位之一
        game_type_flags: 0,
    }
    .gate_bit());

    // 请求形字段族/路径缓冲/链表单一源在 glue::cases（不复制）。
    assert!(cases::PLAY_REQUEST_FIELDS
        .iter()
        .any(|(off, _)| *off == 0x14));
    assert_eq!(cases::PLAY_REQUEST_PATH_CAP, 0x104);
    assert_eq!(cases::FN_PLAY_REQUEST_FILL, 0x6f2d_8970);
    // 通道段折并的交点=启动体（Play 链第 8 站=GAME_SESSION_STAGE_ANCHORS
    // Locate 行同体）。
    assert_eq!(
        cases::GAME_SESSION_STAGE_ANCHORS[0].1,
        war3::mapload::loadchain::FN_START_BODY
    );
    assert!(cases::SKIRMISH_PLAY_CHAIN
        .iter()
        .any(|n| n.0 == war3::mapload::loadchain::FN_START_BODY));
}

/// 刀②负例：分流拒绝（Replay/Idle）/存在门失败/门位清位=安装根路径源支
/// Unsupported（headless 无安装根，显式未实现非错误）。
/// 各构造 `game_type_flags=0`（Skirmish 形 bit9 清，E-0338 S3）＝存档局路由
/// 前置不命中，与字段引入前（218ceacb 之前）行为等价。
#[test]
fn play_request_negative_branches() {
    let policy = LoadPolicy::default();

    // (a) .w3g 输入 → Replay 分流拒绝（Play 形输入仍走 classify）。
    let out = game_session::LoadSession::from_play_request(
        PlayRequest {
            map_path: "X:/no/such/replay.w3g".into(),
            flags: 0x200,
            game_type_flags: 0,
        },
        policy.clone(),
    )
    .run();
    assert!(matches!(
        out,
        StartOutcome::BranchRejected {
            branch: Branch::Replay
        }
    ));

    // (b) 空路径 → Idle 分流拒绝。
    let out = game_session::LoadSession::from_play_request(
        PlayRequest {
            map_path: "".into(),
            flags: 0x200,
            game_type_flags: 0,
        },
        policy.clone(),
    )
    .run();
    assert!(matches!(
        out,
        StartOutcome::BranchRejected {
            branch: Branch::Idle
        }
    ));

    // (c) 存在门失败（锚②启动体头段路径门）。
    let missing = std::env::temp_dir().join("game_session_cmd_missing.w3m");
    let _ = std::fs::remove_file(&missing);
    let out = game_session::LoadSession::from_play_request(
        PlayRequest {
            map_path: missing.clone(),
            flags: 0x200,
            game_type_flags: 0,
        },
        policy.clone(),
    )
    .run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Locate);
            assert!(matches!(f.error, SessionError::MapNotFound(_)));
        }
        other => panic!("缺图应失败，得 {other:?}"),
    }

    // (d) 门位清位 → 安装根路径源支 Unsupported（FUN_6f76ed90 探测面）。
    // flags=0x400=不含 0x200 的打包组位（0x600 组位含门位，不可用作清位例）。
    let out = game_session::LoadSession::from_play_request(
        PlayRequest {
            map_path: missing,
            flags: 0x400,
            game_type_flags: 0,
        },
        policy,
    )
    .run();
    match out {
        StartOutcome::Unsupported { what } => {
            assert!(
                what.contains("安装根"),
                "Unsupported 面应指名安装根路径源：{what}"
            );
            assert!(what.contains("FUN_6f76ed90"));
        }
        other => panic!("门位清位应 Unsupported，得 {other:?}"),
    }
}

/// 刀②负例（语料门）：DotA 缺 war3map.j——缺基准语料时 skip-with-reason，
/// 不充绿；语料漂移门（2026-12-12）：重打包语料脚本可读到（顶名或
/// scripts\ 回落臂，run() 第 8 站同序双臂）时前提同样失效走
/// skip-with-reason（断言只在前提成立时生效，不充绿不误红）。
#[test]
fn play_request_dota_missing_script_skip_door() {
    let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    if !p.exists() {
        println!("skip-with-reason：缺基准语料 DotA v6.83d.w3x（Play 请求缺 j 负例不适用）");
        return;
    }
    // 前提＝链路可读到脚本，与 run() 第 8 站同序双臂探测（顶名直查→
    // `scripts\` 前缀回落，load.rs 读面注记锚 E-0211 增补J3 FUN_6f1f0910
    // 同形；MapArchive=HM3W 容器形，load.rs:507 装载链同源；裸 Archive::open
    // 不识 .w3x 0x200 地图头）。重打包 DotA 语料顶名 hash 零命中、
    // scripts\war3map.j 3,169,637B 在档（load.rs 注记实录）——任一臂可读即
    // 缺 j 负例前提失效，skip-with-reason；两臂皆空读（=链路
    // Failed(ReadScript, MissingFile) 前提成立）时负例断言照常生效。可读取
    // 口径用 read 非 contains（MapArchive::contains doc：条目存在≠可读取）。
    let premise = MapArchive::open(&p)
        .ok()
        .map(|mut map| map.read(b"war3map.j").is_ok() || map.read(b"scripts\\war3map.j").is_ok());
    if premise == Some(true) {
        println!("skip-with-reason：语料 DotA v6.83d.w3x 现可读到脚本（顶名或 scripts\\ 回落臂在档，重打包后缺 j 负例前提失效）");
        return;
    }
    let out = game_session::LoadSession::from_play_request(
        PlayRequest {
            map_path: p,
            flags: 0x200,
            game_type_flags: 0,
        },
        LoadPolicy::default(),
    )
    .run();
    match out {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::ReadScript);
            assert_eq!(f.error, SessionError::MissingFile("war3map.j"));
        }
        other => panic!("DotA 默认政策应失败于缺 j，得 {other:?}"),
    }
}

/// 命令面收口登记：通道接收端派发环/安装根路径源支=Pending 在册；
/// netcmd 命令域 Unsupported 条目已随刀①收窄（退出+暂停/恢复）。
#[test]
fn pending_registry_command_face_updated() {
    let items = game_session::pending_items();
    assert!(items
        .iter()
        .any(|i| i.kind == PendingKind::Pending && i.what.contains("通道接收端派发环")));
    assert!(items
        .iter()
        .any(|i| i.kind == PendingKind::Pending && i.what.contains("安装根路径源支")));
    assert!(items.iter().any(|i| i.kind == PendingKind::Unsupported
        && i.what.contains("暂停/恢复命令对")
        && i.what.contains("余显式 Unsupported")));
}
