//! 启动面回归：主线程栈溢出曾让 debug bin 连 `--help` 都炸。
//! 兜底在 `build.rs`（bin 的 PE 栈储备 16MB），这里真启子进程钉住行为。

use std::process::Command;

fn w3cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_w3cli"))
}

#[test]
fn help_runs_on_main_thread() {
    let out = w3cli().arg("--help").output().expect("spawn w3cli");
    assert!(
        out.status.success(),
        "--help 失败（stderr={}）",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("w3cli"));
}

#[test]
fn headless_sim_runs_on_main_thread() {
    let out = w3cli()
        .args(["sim", "--max-ticks", "2"])
        .output()
        .expect("spawn w3cli");
    assert!(
        out.status.success(),
        "sim 失败（stderr={}）",
        String::from_utf8_lossy(&out.stderr)
    );
}
