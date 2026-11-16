//! game_client 入口专项验收（2026-11-16 game_client 班）：`CARGO_BIN_EXE_
//! game_client` 子进程断言——目标链「winit→wgpu Surface→(装载)→WorldEntryChain
//! →FrameDriver→RenderFrame→present→exit」的结构化行+退出码面。
//!
//! 证据（在库，零新取证）：E-0231（FrameDriver/世界入口接缝）、E-0212/E-0228
//! （装载失败面）、E-0209（HUD 绑定）、E-0213 面②/E-0177（退出链）、E-0218/
//! E-0039（安装根前检名表）、E-0206/E-0104（Live 纪律——session_phase 逐帧
//! 恒 WaitWorld，由 bin 内审计行承载）、world_events（可玩性恒假）。
//!
//! **边界声明**：本套件验证的是**工程接缝**（结构化行为面），不宣称真实对局/
//! 可玩——`PLAYABILITY playable=false` 断言即红线锚（世界模拟本体=Pending、
//! 单位移动/寻路/战斗伤害/AI=Unsupported 在册）。窗口化真机开窗验证归
//! TR-HARNESS/他机（E-0131 口径）；GPU 失败注入不可无头确定性构造=沿留
//! （`GPU-FAILED`+码 5 代码路径在 bin 内，映射面由单元测/代码路径承载）。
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

/// 从 `KEY=VALUE` 行（SUMMARY/PLAYABILITY）按 token 取值。
fn token<'a>(line: &'a str, key: &str) -> &'a str {
    line.split_whitespace()
        .find(|t| t.starts_with(key) && t.contains('='))
        .and_then(|t| t.split_once('=').map(|(_, v)| v))
        .unwrap_or("")
}

fn summary_line(out: &str) -> &str {
    out.lines()
        .find(|l| l.starts_with("SUMMARY"))
        .expect("缺 SUMMARY 行")
}

/// ① 无头正链：固定帧驱动+开跑站+真 GameTick+离屏呈现+退出链+可玩性恒假。
#[test]
fn headless_fixed_frames_full_chain_structured() {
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
    if code == 5 && out.contains("warp-adapter-unavailable") {
        // WARP 配方施加后仍不可得=环境面（render_terrain_gpu SKIP_ENV 同款
        // 口径）：降级断言=GPU 失败结构化返回本身+链前段（装载/世界入口/
        // 开跑站已证），呈现段归配方环境。
        eprintln!("SKIP_ENV: WARP 适配器不可得（配方后仍缺）——GPU 失败结构化面验证：\n{out}");
        for needle in [
            "SESSION-STARTED map=",
            "HUD-BOUND frames=",
            "WORLD-STARTED",
            "GATE-OPENED state=GAME_STATE_PLAYING",
            "GPU-FAILED stage=offscreen_gfx",
        ] {
            assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
        }
        return;
    }
    assert_eq!(code, 0, "无头正链应码 0：\n{out}");
    for needle in [
        "INSTALL-ROOT root=",
        "SESSION-STARTED map=",
        "HUD-BOUND frames=",
        "JASS-GATE state=scanned ok=true",
        "WORLD-STARTED",
        "GATE-OPENED state=GAME_STATE_PLAYING",
        "PRESENTED quads=",
        "PLAYABILITY playable=false",
        "EXITED phases=3",
    ] {
        assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
    }
    // 真实地图首帧三体（2026-11-16 渲染链窗）：地形层（BootyBay w3e 锚
    // v11/'L'/193×97——E-0212 刀15 同源）+已证模型层（HeroArchMage 语义
    // 行）+PRESENTED terrain/model 在场位。**红线：不宣称真实地图渲染
    // 完成**（诊断地形=验证面编码；模型=显式已证语料档非实体驱动）。
    for needle in [
        "SCENE-TERRAIN version=11 tileset=L w=193 h=97 tiles=18721",
        "SCENE-MODEL path=Units\\Human\\HeroArchMage\\HeroArchMage.mdx parts=",
        "PRESENTED quads=",
    ] {
        assert!(out.contains(needle), "缺场景行 `{needle}`：\n{out}");
    }
    let presented = out
        .lines()
        .find(|l| l.starts_with("PRESENTED "))
        .expect("PRESENTED 行在档");
    for needle in ["terrain=1", "model=1", "anim=0"] {
        assert!(
            presented.contains(needle),
            "PRESENTED 缺 `{needle}`（地形/模型在场+首帧动画位）：{presented}"
        );
    }
    let summary = summary_line(&out);
    assert_eq!(token(summary, "frames"), "8", "固定帧数回显：{summary}");
    let ticks: u32 = token(summary, "game_ticks")
        .parse()
        .expect("game_ticks 数值");
    assert!(ticks > 0, "开跑+信用供给应有 GameTick：{summary}");
    assert_eq!(
        token(summary, "live_violations"),
        "0",
        "Live 纪律逐帧审计零违例：{summary}"
    );
    assert_eq!(
        token(summary, "presented"),
        "1",
        "无头末帧一次呈现：{summary}"
    );
    let pumped: usize = token(summary, "game_ticks_pumped")
        .parse()
        .expect("game_ticks_pumped 数值");
    assert_eq!(
        pumped, ticks as usize,
        "泵通知数=GameTick 数（单一泵）：{summary}"
    );
    // 红线：任何行不得宣称可玩。
    assert!(
        !out.contains("playable=true"),
        "不得宣称可玩（world_events Pending/Unsupported 在册）：\n{out}"
    );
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

/// ⑤ 输入脚本（P1 客户端窗口输入面，2026-11-16）：headless 显式输入序列
/// 经宿主域构造器→采集环→驱动帧①步——Return press/release（open 门）=
/// 暂停命令对+再激活=恢复（配对语义）；SUMMARY 记账（inputs_pushed/
/// pause_outbound）与总线 ledger 单一源一致。真机实窗序列归 TR-HARNESS。
#[test]
fn input_script_pause_pair_open_gate() {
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
    if code == 5 && out.contains("warp-adapter-unavailable") {
        eprintln!("SKIP_ENV: WARP 适配器不可得——{out}");
        return;
    }
    assert_eq!(code, 0, "输入脚本正链应码 0：\n{out}");
    for needle in [
        "INPUT-SCRIPT frames=4 tokens=4",
        "INPUT-GATE activate=open",
        "EXITED phases=",
    ] {
        assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
    }
    let s = summary_line(&out);
    assert_eq!(token(s, "inputs_pushed"), "4", "SUMMARY 记账：\n{s}");
    assert_eq!(
        token(s, "pause_outbound"),
        "2",
        "暂停+恢复两条出站镜像：\n{s}"
    );
    assert_eq!(token(s, "input_notes"), "2", "两次 press 登记 Noted：\n{s}");
}

/// ⑥ 缺省门（blocked=无 glue 焦点面诚实读数）：同脚本零命令——press/
/// release 全 ActivateBlocked 注记（Noted），无出站镜像、暂停镜像不动。
#[test]
fn input_script_blocked_gate_no_commands() {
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
    if code == 5 && out.contains("warp-adapter-unavailable") {
        eprintln!("SKIP_ENV: WARP 适配器不可得——{out}");
        return;
    }
    assert_eq!(code, 0, "blocked 门正链应码 0：\n{out}");
    assert!(
        out.contains("INPUT-GATE activate=blocked"),
        "门状态行：\n{out}"
    );
    let s = summary_line(&out);
    assert_eq!(token(s, "inputs_pushed"), "2", "采集两条：\n{s}");
    assert_eq!(token(s, "pause_outbound"), "0", "零命令：\n{s}");
    assert_eq!(token(s, "input_notes"), "2", "全 Noted 注记：\n{s}");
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
