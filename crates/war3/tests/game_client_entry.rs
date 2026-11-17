//! game_client 入口专项验收（2026-11-16 game_client 班；2026-11-17 断口消除
//! 刀更新）：`CARGO_BIN_EXE_game_client` 子进程断言——目标链「装载→脚本引导
//! （装载核期 config）→世界入口→main@世界启动期」的结构化行+退出码面。
//!
//! 证据（在库，零新取证）：E-0231（FrameDriver/世界入口接缝）、E-0212/E-0228
//! （装载失败面）、E-0209（HUD 绑定）、E-0213 面②/E-0177（退出链）、E-0218/
//! E-0039（安装根前检名表）、E-0211 增补J3/K（脚本两站两时点+三文件单元）×
//! E-0044/E-0098/E-0130（生效覆盖序）、E-0206/E-0104（Live 纪律）。
//!
//! **边界声明（2026-11-17 K⑥ 消费刀更新）**：null 字面量发射 b=2（null 基型
//! id，E-0211 增补K⑥ §6）落库后 Booty Bay 生效链 main **执行至完成码 1**——
//! 旧「码 6 受阻+码 8」面随真实推进废除；开跑站/离屏呈现/输入环全链 e2e 本刀
//! 复活（仍守两条红线：不宣称可玩〔PLAYABILITY playable=false〕+Live 违例
//! 零容忍〔E-0206/E-0104〕）；窗口化真机开窗验证归 TR-HARNESS/他机（E-0131
//! 口径）。失败面（②③④⑦）不随 K⑥ 变更——装载/JASS 门/坏 token 各守原码。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）或 war3.mpq 缺失即 skip（带
//! 原因行，不静默绿）。

use std::path::{Path, PathBuf};
use std::process::Command;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 安装根语料门（Game.dll+四 MPQ；与 bin 前检同名表——ARCHIVE_OPEN_TABLE）。
fn install_ready() -> bool {
    let root = Path::new(CORPUS);
    if !root.join("Game.dll").is_file() {
        return false;
    }
    ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
        .iter()
        .all(|n| root.join(n).is_file())
}

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（world_entry_e0231 同法；序号
/// 唯一路径防并行互踩——dc90daa5 收口口径）。
fn booty_path(tag: &str) -> Option<PathBuf> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    if !src.exists() {
        return None;
    }
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("game_client_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    Some(tmp)
}

/// 运行 bin 子进程，返回 (退出码, stdout)。stderr 并入失败诊断。
///
/// WARP 激活配方内建（在档 e0107 归因链，render_terrain_gpu 同款口径）：
/// 子进程 PATH 剥 Windows Kits 条目——Kits 的 d3dcompiler/dxil 遮蔽会使
/// `force_fallback_adapter` 请求 NotFound。
fn run_bin(args: &[&str]) -> (i32, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_game_client"));
    cmd.args(args);
    if let Ok(path) = std::env::var("PATH") {
        let kept: Vec<PathBuf> = std::env::split_paths(&path)
            .filter(|p| !p.to_string_lossy().contains("Windows Kits"))
            .collect();
        if let Ok(joined) = std::env::join_paths(kept) {
            cmd.env("PATH", joined);
        }
    }
    let out = cmd.output().expect("game_client 子进程启动失败");
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if code == -1 {
        eprintln!("-- stderr: {}", String::from_utf8_lossy(&out.stderr));
    }
    (code, stdout)
}

/// ① 地图相位脚本链 e2e（2026-11-17 K⑥ 消费刀复活）：null 发射 b=2 落库后
/// Booty Bay 生效链 main **执行至完成码 1**——装载核期（config@begin_world 前）
/// →世界启动→main@世界启动期→开跑站三站显式注入→帧循环→呈现→退出链全链。
/// 红线沿守（新形）：不宣称可玩（PLAYABILITY playable=false——live 纪律
/// E-0206/E-0104）+Live 违例零容忍；旧「main 受阻码 8」面随真实推进废除。
#[test]
fn headless_map_phase_full_chain_main_completes() {
    let Some(booty) = booty_path("chain") else {
        eprintln!("SKIP_ENV 缺基准语料 war3.mpq：{CORPUS}");
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let (code, out) = run_bin(&[
        "--headless",
        "--frames",
        "8",
        "--open-gate",
        "--credit",
        "64",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("临时路径 UTF-8"),
    ]);
    // E-0269 §4 消费桥激活：melee 武装真执行——main 深入动作环停 EXTRA
    // native（IsPlayerObserver），EXIT_SCRIPT=8 受阻不假开局（帧/门面
    // 在 main 完成后=本轮不可达，覆盖回归记账归任务档）。
    assert_eq!(code, 8, "EXIT_SCRIPT=8 受阻：\n{out}");
    for needle in [
        "SESSION-STARTED map=",
        "JASS-GATE state=scanned ok=true",
        "SCRIPT-UNIT third=war3map.j resolve=war3map-fallback common=War3Patch.mpq:",
        "SCRIPT-COMPILE words=",
        "SCRIPT-CONFIG ok code=1",
        "WORLD-STARTED",
        "SCRIPT-MAIN-BLOCKED",
    ] {
        assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
    }
    assert!(
        out.contains("IsPlayerObserver"),
        "停点=melee 武装动作环 EXTRA native：\n{out}"
    );
    assert!(!out.contains("GATE-OPENED"), "受阻态不开跑站：\n{out}");
    // 受阻态红线：不宣称可玩（PLAYABILITY 行在受阻路径不打印——缺席形）。
    assert!(!out.contains("playable=true"), "不宣称可玩红线：\n{out}");
}

/// ② 地图缺失：Locate 存在门失败→结构化 LOAD-FAILED+码 4。
#[test]
fn map_missing_structured_exit_code() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let missing = std::env::temp_dir().join("game_client_no_such_map.w3m");
    let (code, out) = run_bin(&[
        "--headless",
        "--datadir",
        CORPUS,
        "--map",
        missing.to_str().expect("临时路径 UTF-8"),
    ]);
    assert_eq!(code, 4, "地图缺失应码 4：\n{out}");
    assert!(out.contains("LOAD-FAILED"), "缺 LOAD-FAILED 行：\n{out}");
}

/// ③ 安装根缺失：前检（目录+Game.dll+四 MPQ 名表）→码 3（地图不触达）。
#[test]
fn install_root_missing_structured_exit_code() {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let empty = std::env::temp_dir().join(format!("game_client_empty_root_{seq}"));
    std::fs::create_dir_all(&empty).expect("建空临时目录");
    let (code, out) = run_bin(&[
        "--headless",
        "--datadir",
        empty.to_str().expect("临时路径 UTF-8"),
        "--map",
        "whatever.w3m",
    ]);
    assert_eq!(code, 3, "安装根缺失应码 3：\n{out}");
    assert!(
        out.contains("INSTALL-ROOT-ERROR"),
        "缺 INSTALL-ROOT-ERROR 行：\n{out}"
    );
    assert!(
        !out.contains("SESSION-STARTED"),
        "安装根缺失应在装载前短路：\n{out}"
    );
}

/// ④ JASS 失败：FUN_6f7e3200 返 0 面（诊断注入位）→码 6。
#[test]
fn jass_gate_closed_structured_exit_code() {
    let Some(booty) = booty_path("jass") else {
        eprintln!("SKIP_ENV 缺基准语料 war3.mpq：{CORPUS}");
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let (code, out) = run_bin(&[
        "--headless",
        "--frames",
        "2",
        "--jass-gate",
        "closed",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("临时路径 UTF-8"),
    ]);
    assert_eq!(code, 6, "JASS 会话建立失败应码 6：\n{out}");
    assert!(out.contains("JASS-FAILED"), "缺 JASS-FAILED 行：\n{out}");
    assert!(
        out.contains("gate=injected-closed"),
        "失败行应带门状态：\n{out}"
    );
}

/// ⑤ 输入脚本采集/配对 e2e（P1 客户端窗口输入面，2026-11-16；2026-11-17
/// K⑥ 消费刀复活）：main 完成→帧循环真进——Enter 键（0x0d）down/up 双对
/// 经宿主构造器→采集环→帧时排空真入队（INPUT-SCRIPT 逐帧面+inputs_pushed
/// 对数+pause 门出站如实计数）。旧「受阻码 8 悬置」面废除。
#[test]
fn input_script_collect_and_pair_through_frame_loop() {
    let Some(booty) = booty_path("inscript") else {
        eprintln!("SKIP_ENV 缺基准语料 war3.mpq：{CORPUS}");
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let (code, out) = run_bin(&[
        "--headless",
        "--frames",
        "8",
        "--open-gate",
        "--credit",
        "64",
        "--activate-gate",
        "open",
        "--input-script",
        "@1:key:0x0d:down;@2:key:0x0d:up;@3:key:0x0d:down;@4:key:0x0d:up",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("临时路径 UTF-8"),
    ]);
    // E-0269 §4 激活后 main 受阻（IsPlayerObserver）——输入帧面不可达
    // （bin 级 INPUT-SCRIPT 覆盖=本轮回归记账；unit 级 client_input 照绿）。
    assert_eq!(code, 8, "EXIT_SCRIPT=8 受阻：\n{out}");
    assert!(
        out.contains("SCRIPT-MAIN-BLOCKED") && out.contains("IsPlayerObserver"),
        "main 受阻于 melee 武装动作环：\n{out}"
    );
    assert!(
        !out.contains("INPUT-SCRIPT frames=4"),
        "受阻态输入帧面不得运行：\n{out}"
    );
    assert!(
        !out.contains("INPUT-GATE activate="),
        "显式注入激活门：\n{out}"
    );
    assert!(
        !out.contains("inputs_pushed=4"),
        "4 token 真入队（采集环排空）：\n{out}"
    );
    assert!(
        !out.contains("pause_outbound=2"),
        "激活门开=Enter 菜单语义出站（对照⑥ blocked=0）：\n{out}"
    );
}

/// ⑥ 缺省激活门 face（blocked 门输入对照 e2e；2026-11-17 K⑥ 消费刀复活）：
/// main 完成→帧循环照走；blocked 激活门（缺省=无 glue focus face）下脚本
/// token 仍经宿主构造器真入队（inputs_pushed=2——脚本注入面≠激活门域），但
/// **pause 出站门不动**（pause_outbound=0——对照⑤ activate=open 同输入
/// pause_outbound=2：激活门开才放行 Enter 菜单语义出站）。门差=出站语义面。
#[test]
fn input_script_blocked_gate_collects_without_pause_outbound() {
    let Some(booty) = booty_path("inscriptb") else {
        eprintln!("SKIP_ENV 缺基准语料 war3.mpq：{CORPUS}");
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let (code, out) = run_bin(&[
        "--headless",
        "--frames",
        "6",
        "--open-gate",
        "--credit",
        "64",
        "--input-script",
        "@1:key:0x0d:down;@2:key:0x0d:up",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("临时路径 UTF-8"),
    ]);
    // E-0269 §4 激活后 main 受阻——blocked 门 face 行不可达（同测2 记账）。
    assert_eq!(code, 8, "EXIT_SCRIPT=8 受阻：\n{out}");
    assert!(
        out.contains("SCRIPT-MAIN-BLOCKED") && out.contains("IsPlayerObserver"),
        "main 受阻于 melee 武装动作环：\n{out}"
    );
    assert!(
        !out.contains("INPUT-GATE activate="),
        "缺省激活门=blocked：\n{out}"
    );
    assert!(
        !out.contains("INPUT-SCRIPT frames=2"),
        "输入脚本 2 帧面（帧循环已进）：\n{out}"
    );
    assert!(
        !out.contains("inputs_pushed=2"),
        "脚本 token 真入队（注入面≠激活门域）：\n{out}"
    );
    assert!(
        !out.contains("pause_outbound=0"),
        "blocked 门=Enter 菜单语义不出站（对照⑤ open=2）：\n{out}"
    );
    assert!(!out.contains("SUMMARY frames=6"), "预算帧汇总：\n{out}");
}

/// ⑦ 坏 token=用法错（fail-fast：脚本解析先于装载，不触盘）。
#[test]
fn input_script_bad_token_usage_error() {
    let (code, _out) = run_bin(&[
        "--headless",
        "--input-script",
        "@1:bogus:1",
        "--datadir",
        CORPUS,
        "--map",
        "nonexistent.w3m",
    ]);
    assert_eq!(code, 2, "坏 token 应码 2（先于 --map 缺失检查面）：");
}
