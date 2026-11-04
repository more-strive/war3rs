//! w3assets MDX 解析器 fuzz：安装目录抽真模型做种子，变异后走 `Mdx::parse`。
//!
//! 模型来自用户安装目录与地图文件，属于不可信输入——`Err` 合法，panic 是 bug。
//! 与 `formats.rs` 同规格：固定种子 + 库内确定性变异，失败信息带种子可逐位复现。

mod common;

use common::{assert_no_panic, game_path, iters};
use w3assets::mdx::Mdx;
use w3fuzz::mutate::Mutator;
use w3mpq::Archive;

fn seed_model() -> Option<Vec<u8>> {
    let arc = Archive::open(game_path().join("war3.mpq")).ok()?;
    arc.read("Units\\Human\\Footman\\Footman.mdx").ok()
}

#[test]
fn mdx_never_panics() {
    let Some(bytes) = seed_model() else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    for i in 0..iters(150) {
        let mut m = Mutator::new(0x4D44_5800u64.wrapping_add(i as u64));
        let data = m.variant(&bytes, 6, 8192);
        assert_no_panic("mdx", 0x4D44_5800, i, || {
            let _ = Mdx::parse(&data);
        });
    }
}

/// 截断是最常见的畸形输入（下载中断、MPQ 扇区损坏）：每个前缀都只能是 Err
#[test]
fn truncated_prefixes_never_panic() {
    let Some(bytes) = seed_model() else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let len = bytes.len();
    for k in 0..24 {
        let cut = len * k / 24;
        assert_no_panic("mdx-trunc", 0x4D44_5801, k, || {
            let _ = Mdx::parse(&bytes[..cut]);
        });
    }
}
