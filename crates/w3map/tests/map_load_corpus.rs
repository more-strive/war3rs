//! 真语料验收：安装目录里**所有官方地图整图装载**。
//!
//! 与 `w3cli/tests/map_corpus.rs` 的分工是「单段 vs 整图」：
//! 那边逐段单解 w3i/w3e（锁版本分支），这边走 `Map::load` 把
//! wpm/shd/doo/units.doo/mmp/w3r/imp/wts/w3u–w3q 一起串起来——锁的是
//! **字段序与段间依赖**，单段解析全绿也可能整图错位（本门的首跑就抓到
//! 两处：w3d 全灭、units.doo 半数失败，两者单测都是绿的）。
//!
//! 依据：`testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。
//!
//! # 已知欠账
//!
//! `war3map.wts` 有 84 张用 PKWARE DCL（mask 0x08）压缩，解压器未实现
//! （ADR-0001 第 18 行「暂不实现」的触发条件已被实测打中，见
//! [`PKWARE_WTS_KNOWN_GAP`]）。本门对它**只允许收敛不许增长**，且要求
//! 失败原因必须是那一条——其它任何段、任何原因失败都直接红。

use std::collections::BTreeMap;
use std::path::Path;

use w3mpq::Archive;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

/// 已知欠账上限：wts 的 PKWARE DCL 解压未实现（ADR-0001 待回滚决策）
const PKWARE_WTS_KNOWN_GAP: usize = 84;

fn map_names(arc: &Archive) -> Vec<String> {
    let mut names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.ends_with(".w3m") || l.ends_with(".w3x") || l.ends_with(".w3n")
        })
        .collect();
    names.sort();
    names
}

#[test]
fn every_official_map_loads_whole() {
    let game = Path::new(GAME);
    if !game.join("war3.mpq").is_file() {
        eprintln!("跳过：无安装目录语料");
        return;
    }

    let mut total = 0usize;
    let mut roc_maps = 0usize;
    let mut clean = 0usize;
    // 每一段的失败计数（段名 → 次数），用于「只允许 wts/PKWARE 存在」
    let mut failures: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut pkware_wts = 0usize;
    let mut other_reasons: Vec<String> = Vec::new();
    let mut unresolved: Vec<String> = Vec::new();
    let mut resolved_names: Vec<String> = Vec::new();

    for label in ["war3.mpq", "War3xLocal.mpq"] {
        let Ok(arc) = Archive::open(game.join(label)) else {
            eprintln!("跳过 {label}：归档缺失");
            continue;
        };
        for name in map_names(&arc) {
            let Ok(bytes) = arc.read(&name) else { continue };
            let Ok(vfs) = Archive::from_bytes(bytes) else {
                continue;
            };
            total += 1;
            let (map, report) = match w3map::Map::load(&vfs) {
                Ok(v) => v,
                Err(e) => {
                    other_reasons.push(format!("{label}/{name}: 整图失败 {e}"));
                    continue;
                }
            };
            if map.info.format_version == 18 {
                roc_maps += 1;
            }

            // —— 逐段失败归因 ——
            let fails = report.failures();
            if fails.is_empty() {
                clean += 1;
            }
            for (seg, why) in fails {
                *failures.entry(seg).or_default() += 1;
                if seg == "war3map.wts" && why.contains("PKWARE") {
                    pkware_wts += 1;
                } else {
                    other_reasons.push(format!("{label}/{name}: {seg} -> {why}"));
                }
            }

            // —— 文本：wts 读得动的，名字必须真解析出来 ——
            let wts_ok = !report.failures().iter().any(|(n, _)| *n == "war3map.wts");
            let shown = map.display_name();
            if wts_ok {
                if shown.trim().is_empty() || shown.starts_with("TRIGSTR_") {
                    unresolved.push(format!("{label}/{name}: {shown:?}"));
                } else {
                    resolved_names.push(shown);
                }
            }

            // —— 地形：整图装完必须能产出可走性网格的原点与格数 ——
            let b = map.bounds();
            assert!(
                b.right > b.left && b.top > b.bottom,
                "{label}/{name}: 地形包围盒退化"
            );
            let tw = map.terrain.tile_width();
            let th = map.terrain.tile_height();
            assert!(tw > 0 && th > 0, "{label}/{name}: 地形格数为零");
        }
    }

    eprintln!(
        "整图装载 {total} 张（RoC v18 {roc_maps} 张），零失败 {clean} 张；\
         wts/PKWARE 欠账 {pkware_wts} 张；显示名解析成功 {} 个",
        resolved_names.len()
    );

    assert_eq!(total, 129, "官方图总数变了（语料被改动？）");
    assert_eq!(roc_maps, 88, "RoC v18 图数量变了");
    assert!(
        pkware_wts <= PKWARE_WTS_KNOWN_GAP,
        "wts PKWARE 欠账从 {PKWARE_WTS_KNOWN_GAP} 涨到 {pkware_wts}（不许增长；\
         若已实现 DCL 解压，把它改成实际值）"
    );
    assert!(
        other_reasons.is_empty(),
        "非 PKWARE/wts 的失败段必须为零，实得 {} 条：\n{}",
        other_reasons.len(),
        other_reasons.join("\n")
    );
    assert!(
        unresolved.is_empty(),
        "wts 读得动却解析不出显示名的图（{} 张）：\n{}",
        unresolved.len(),
        unresolved.join("\n")
    );
    assert!(!resolved_names.is_empty(), "一张图的显示名都没解析出来");
}
