//! 主线程栈储备：debug 构树下 clap 构树实测栈水位 ≈1.0MB（TEB 水位探针，
//! 见 docs/acceptance.md「主线程栈溢出」节），Windows 主线程默认 1MB 储备
//! 刚好越界——连 `--help` 都炸。这里只抬高 PE 栈储备（reserve），commit
//! 仍按需增长；窗口形态留在主线程（Bevy 事件循环不动）。

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let flag = if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        "/STACK:16777216"
    } else {
        "-Wl,--stack,16777216"
    };
    println!("cargo:rustc-link-arg-bin=w3cli={flag}");
}
