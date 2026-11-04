//! fuzz 测试共用：no-panic 契约执行点 + 语料路径 + 预算放大

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

/// 真图语料（CI 无安装；缺失时各测试自行跳过）。
/// proto 测试不消费——每测试二进制独立编译 common，加 allow 免 dead_code
#[allow(dead_code)]
pub fn map_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x")
}

/// 游戏安装目录（MDX 等客户端资产的语料来源；同样可缺席）
#[allow(dead_code)]
pub fn game_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone")
}

/// 迭代预算：默认基线，`W3FUZZ_MULT=<k>` 放大本地深跑（k 钳 1..=1000）
pub fn iters(base: usize) -> usize {
    base.saturating_mul(
        std::env::var("W3FUZZ_MULT")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .map(|m| m.clamp(1, 1000))
            .unwrap_or(1),
    )
}

/// no-panic 契约执行点：捕获解析 panic 并携带复现参数失败。
/// 每迭代前先打印种子行——挂死（非 panic）时输出里也留有定位
pub fn assert_no_panic(label: &str, seed: u64, iter: usize, f: impl FnOnce()) {
    eprintln!("[w3fuzz] {label} seed={seed:#x} iter={iter}");
    if catch_unwind(AssertUnwindSafe(f)).is_err() {
        panic!("{label}: 违反 no-panic 契约（复现：seed={seed:#x}, iter={iter}）");
    }
}
