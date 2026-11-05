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

/// 按 chunk 特征挑种子：扫安装目录（名字序确定），每种特征取首个命中。
///
/// 为什么需要它：Footman 这类单一种子的变异**打不到**深解析路径——PRE2/
/// RIBB/EVTS/TXAN 的载荷解析要求合法的 chunk 头 + 尺寸字段，字节翻转
/// 几乎不可能从零构造出来。拿真语料里带这些 chunk 的模型当种子，变异体
/// 才会在 chunk 内部炸出边界（R5.x/TXAN 的解析器都是新面，契约先验）。
fn seeds_by_feature() -> Vec<(&'static str, String, Vec<u8>)> {
    let game = game_path();
    let mut arcs: Vec<Archive> = Vec::new();
    for m in ["war3.mpq", "War3Patch.mpq", "war3x.mpq", "war3xlocal.mpq"] {
        if let Ok(a) = Archive::open(game.join(m)) {
            arcs.push(a);
        }
    }
    let mut names: Vec<String> = Vec::new();
    for arc in &arcs {
        for n in arc.file_names() {
            if n.to_ascii_lowercase().ends_with(".mdx") {
                names.push(n);
            }
        }
    }
    names.sort();
    names.dedup();

    // 特征面 → 命中标记（每类只收一个）
    let mut found: [bool; 4] = [false; 4];
    let mut seeds = Vec::new();
    for name in &names {
        if found.iter().all(|&f| f) {
            break;
        }
        let Some(raw) = arcs.iter().rev().find_map(|a| a.read(name).ok()) else {
            continue;
        };
        let Ok(mdx) = Mdx::parse(&raw) else {
            continue; // 语料里也可能有坏模型——跳过不 panic
        };
        let feats = [
            ("TXAN", !mdx.texture_anims.is_empty()),
            ("PRE2", !mdx.particles.is_empty()),
            ("RIBB", !mdx.ribbons.is_empty()),
            ("EVTS", !mdx.events.is_empty()),
        ];
        for (i, (tag, hit)) in feats.iter().enumerate() {
            if *hit && !found[i] {
                found[i] = true;
                seeds.push((*tag, name.clone(), raw.clone()));
            }
        }
    }
    seeds
}

/// 四类特征种子的变异 no-panic（每类独立种子域，失败可复现到类 + 迭代）
#[test]
fn mdx_feature_chunk_seeds_never_panic() {
    let seeds = seeds_by_feature();
    if seeds.is_empty() {
        eprintln!("跳过：无安装目录语料");
        return;
    }
    let tags: Vec<&str> = seeds.iter().map(|(t, _, _)| *t).collect();
    for tag in ["TXAN", "PRE2", "RIBB", "EVTS"] {
        assert!(
            tags.contains(&tag),
            "特征种子缺失 {tag}（找到 {tags:?}）——深路径无覆盖，靶静默降级"
        );
    }
    for (k, (tag, name, bytes)) in seeds.iter().enumerate() {
        eprintln!("种子 {tag} ← {name}（{} B）", bytes.len());
        let seed = 0x4D44_5900u64.wrapping_add(k as u64);
        for i in 0..iters(60) {
            let mut m = Mutator::new(seed.wrapping_add(i as u64));
            let data = m.variant(bytes, 6, 8192);
            assert_no_panic(&format!("mdx-{tag}"), seed, i, || {
                let _ = Mdx::parse(&data);
            });
        }
    }
}
