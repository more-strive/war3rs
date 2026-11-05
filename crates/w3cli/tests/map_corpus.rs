//! 真语料验收：安装目录里**所有官方地图**的地图信息段（w3i）与地形段（w3e）
//! 都要解析成功。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。
//!
//! 这道闸是冲着「版本分支」来的：`war3.mpq` 自带 88 张 RoC（w3i v18 / w3e v11）
//! 官方战役图，第一百四十七刀之前**一张 w3i 都读不了**——解析器无条件读第四段
//! 尾部表（随机物品组），而随机物品表是 TFT 才加的字段，v18 文件到第三段就结束，
//! 于是每张图都报「数据不足：还需要 4 字节（剩余 0）」。
//! 合成字节序的单测只能锁「我们以为的布局」，真语料才能锁「字段到底存不存在」
//! ——这就是本测试的职责（同因的教训见 mdx_corpus：200 个真模型里 198 个失败）。

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

struct Row {
    archive: &'static str,
    map: String,
    version: u32,
    size: (i32, i32),
    players: usize,
}

/// 归档内的地图文件名（.w3m/.w3x/.w3n —— RoC 战役图是 w3m，TFT 是 w3x）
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

/// 安装目录缺席（语料不入库）——跳过而非失败，与 mdx_corpus 同口径
fn archive_missing(game: &Path) -> bool {
    !game.join("war3.mpq").is_file()
}

/// 遍历两个归档里的全部地图；回调拿到（归档名，地图名，图内 MPQ）
fn for_each_map(game: &Path, mut f: impl FnMut(&'static str, &str, &Archive)) {
    for label in ["war3.mpq", "War3xLocal.mpq"] {
        let Ok(arc) = Archive::open(game.join(label)) else {
            eprintln!("跳过 {label}：归档缺失");
            continue;
        };
        for name in map_names(&arc) {
            let Ok(bytes) = arc.read(&name) else {
                continue;
            };
            // 地图自身是 MPQ（.w3n 战役包结构不同、读不到段属正常，直接跳过）
            let Ok(map) = Archive::from_bytes(bytes) else {
                continue;
            };
            f(label, &name, &map);
        }
    }
}

#[test]
fn all_installed_maps_parse_w3i() {
    let game = Path::new(GAME);
    if archive_missing(game) {
        eprintln!("跳过：无安装目录语料");
        return;
    }

    let mut rows: Vec<Row> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for_each_map(game, |label, name, map| {
        let Ok(raw) = map.read_file("war3map.w3i") else {
            return;
        };
        match w3formats::w3i::MapInfo::parse(&raw) {
            Ok(m) => rows.push(Row {
                archive: label,
                map: name.to_string(),
                version: m.format_version,
                size: (m.width, m.height),
                players: m.players.len(),
            }),
            Err(e) => failures.push(format!("{label}/{name}: len={} -> {e}", raw.len())),
        }
    });

    let v18 = rows.iter().filter(|r| r.version == 18).count();
    let tft = rows.len() - v18;
    eprintln!(
        "=== w3i 解析成功 {} 张（RoC v18 {} / TFT v25+ {}）===",
        rows.len(),
        v18,
        tft
    );

    assert!(
        failures.is_empty(),
        "{} 张地图 w3i 解析失败：\n{}",
        failures.len(),
        failures.join("\n")
    );
    // RoC 分支的守卫：没有 v18 样本，这测试就守不住第一百四十七刀修的那处
    assert!(
        v18 > 0,
        "语料里没有一张 v18 地图——版本分支未被覆盖（RoC 官方图应来自 war3.mpq）"
    );
    assert!(tft > 0, "语料里没有一张 TFT 地图——v25+ 分支未被覆盖");

    // 字段面抽查：可玩尺寸/玩家数不可能为 0（读到错位字段时这两项最先变形）
    for r in &rows {
        assert!(
            r.size.0 > 0 && r.size.1 > 0,
            "{}/{}: 尺寸异常 {:?}",
            r.archive,
            r.map,
            r.size
        );
        assert!(
            r.players > 0,
            "{}/{}: 玩家数 0（字段错位的典型症状）",
            r.archive,
            r.map
        );
    }
}

/// 地形段与信息段同源：w3i 修好只是「地图认得出来」，w3e 读得动才是「地形装得上」。
/// 语料实测全部 129 张（含 RoC）都是 w3e **v11**——版本分支不在这里，但「88 张
/// RoC 图能整段装上地形」此前无从验证（连地图名都读不出），本测试把它钉住。
#[test]
fn all_installed_maps_parse_w3e() {
    let game = Path::new(GAME);
    if archive_missing(game) {
        eprintln!("跳过：无安装目录语料");
        return;
    }

    let mut versions: Vec<u32> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for_each_map(game, |label, name, map| {
        let Ok(raw) = map.read_file("war3map.w3e") else {
            return;
        };
        match w3formats::w3e::Terrain::parse(&raw) {
            Ok(t) => {
                versions.push(t.format_version);
                assert!(
                    t.width > 0 && t.height > 0,
                    "{label}/{name}: 地形尺寸异常 {}x{}",
                    t.width,
                    t.height
                );
            }
            Err(e) => failures.push(format!("{label}/{name}: len={} -> {e}", raw.len())),
        }
    });

    let mut hist = std::collections::BTreeMap::new();
    for v in &versions {
        *hist.entry(*v).or_insert(0usize) += 1;
    }
    eprintln!(
        "=== w3e 解析成功 {} 张，版本分布 {hist:?} ===",
        versions.len()
    );

    assert!(
        failures.is_empty(),
        "{} 张地图 w3e 解析失败：\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(
        hist.get(&11).copied().unwrap_or(0) > 0,
        "语料里没有 w3e v11（RoC）样本——地形版本分支未被覆盖"
    );
}
