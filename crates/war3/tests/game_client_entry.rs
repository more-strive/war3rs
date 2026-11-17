//! game_client 入口专项验收（2026-11-16 game_client 班；2026-11-17 断口消除
//! 刀更新）：`CARGO_BIN_EXE_game_client` 子进程断言——目标链「装载→脚本引导
//! （装载核期 config）→世界入口→main@世界启动期」的结构化行+退出码面。
//!
//! 证据（在库，零新取证）：E-0231（FrameDriver/世界入口接缝）、E-0212/E-0228
//! （装载失败面）、E-0209（HUD 绑定）、E-0213 面②/E-0177（退出链）、E-0218/
//! E-0039（安装根前检名表）、E-0211 增补J3/K（脚本两站两时点+三文件单元）×
//! E-0044/E-0098/E-0130（生效覆盖序）、E-0206/E-0104（Live 纪律）。
//!
//! **边界声明（断口消除刀）**：真实地图入口的 main 站当前最远停点=码 6
//! （uninit-slot 压栈门，K⑥ null 注入未决）→ Booty Bay 地图相位=**结构化
//! 受阻+码 8+不假开局**（不开跑站/不进帧循环/不呈现）。开跑站/离屏呈现/
//! 输入环全链 e2e 归 null 修复后（K⑥ 闭）与生命周期整合窗；窗口化真机开窗
//! 验证归 TR-HARNESS/他机（E-0131 口径）。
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

/// ① 地图相位脚本链阻断面（2026-11-17 断口消除刀更新）：真实地图入口现在
/// 走完整脚本引导（有效覆盖序三文件单元→编译→config@装载核→begin_world→
/// main@世界启动期）；Booty Bay 生效链 main 当前最远停点=码 6（uninit-slot
/// 压栈门，K⑥ null 注入未决面）→ **结构化受阻+码 8+不假开局**（不开跑站/
/// 不进帧循环/不呈现/不报启动成功——旧「正常退出即启动成功」红线废除）。
/// 开跑站/离屏呈现/输入环全链 e2e 归 null 修复后（K⑥ 闭）与生命周期整合窗。
#[test]
fn headless_map_phase_blocks_at_main_stop_no_fake_start() {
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
    assert_eq!(code, 8, "main 非完成=脚本受阻码 8：\n{out}");
    // 生效覆盖序脚本链逐站（War3Patch 生效源=E-0130 胜者；非 war3.mpq 被覆盖份）。
    for needle in [
        "SESSION-STARTED map=",
        "JASS-GATE state=scanned ok=true",
        "SCRIPT-UNIT third=war3map.j resolve=war3map-fallback common=War3Patch.mpq:",
        "SCRIPT-COMPILE words=",
        "SCRIPT-CONFIG ok code=1",
        "WORLD-STARTED",
        "SCRIPT-MAIN-BLOCKED detail=exit code=6 (uninit-slot-gate)",
    ] {
        assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
    }
    // 不假开局红线：受阻后无开跑站/帧循环/呈现/汇总。
    for banned in [
        "GATE-OPENED",
        "PRESENTED",
        "EXITED",
        "SUMMARY",
        "playable=true",
    ] {
        assert!(
            !out.contains(banned),
            "受阻后不得出现 `{banned}`（假开局红线）：\n{out}"
        );
    }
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

/// ⑤ 输入脚本（P1 客户端窗口输入面，2026-11-16；2026-11-17 断口消除刀更
/// 新）：地图相位在 main 停点受阻（码 8）——帧循环不进，输入序列的**采集/
/// 配对语义 e2e 随之悬置**（构造器/采集环/配对面=lib 级套件承载：world_
/// entry_script_e0231/client_input；复活=K⑥ null 修复后 main 可完成）。
/// 本测保真面：坏 token 用法错仍 fail-fast（⑦）+受阻断行如实（当前期望）。
#[test]
fn input_script_face_blocked_at_main_stop() {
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
    assert_eq!(code, 8, "main 停点受阻码 8（帧循环不进）：\n{out}");
    assert!(out.contains("SCRIPT-MAIN-BLOCKED"), "受阻断行：\n{out}");
    assert!(
        !out.contains("INPUT-SCRIPT frames="),
        "帧循环未进=INPUT-SCRIPT 逐帧行不出现：\n{out}"
    );
}

/// ⑥ 缺省门 face（原 blocked 门零命令 e2e；断口消除刀更新同⑤）：地图相位
/// 受阻=帧循环不进——blocked 门语义由 lib 级套件承载（client_input），本测
/// 钉定受阻断行（当前真实预期；复活条件同⑤）。
#[test]
fn input_script_blocked_gate_face_blocked_at_main_stop() {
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
    assert_eq!(code, 8, "main 停点受阻码 8：\n{out}");
    assert!(
        out.contains("SCRIPT-MAIN-BLOCKED detail=exit code=6 (uninit-slot-gate)"),
        "受阻停点停点行：\n{out}"
    );
    assert!(!out.contains("SUMMARY"), "受阻后不得出对局汇总：\n{out}");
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
