//! ART3D R7 e2e：`watch` 实时窗口真贴图预烘焙——对生产路径
//! （`w3cli::watch_terrain::bake_watch_terrain`）真档断言：
//!
//! ① TileArt 槽命中（安装目录级联下地块贴图数据可得性）；
//! ② 有/无 art 两档 `TerrainImage` **几何一致**（2048 目标公式单一来源
//!    ——与 w3game 缺席回退同尺寸）且**像素差显著**（真贴图 ≠ 程序配色）。
//!
//! 回退分支（无 `--map` / 无 `--art` 两形）与旧行为的**逐位一致**锁在
//! `w3game::terrain` 单测（零 MPQ 依赖）；窗口内实拍对照归 Vulkan 冒烟。

use std::path::{Path, PathBuf};

fn fixtures() -> Option<(PathBuf, PathBuf)> {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    (game.join("war3.mpq").is_file() && map.is_file()).then_some((game, map))
}

/// 真档主断言：DotA 6.83d + 1.27 安装目录级联。
/// 语料缺席时跳过（e2e 惯例——缺席不是失败）。
#[test]
fn dota_art_bake_hits_and_recolors() {
    let Some((game, map)) = fixtures() else {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    };
    let started = std::time::Instant::now();
    let wt =
        w3cli::watch_terrain::bake_watch_terrain(&map, &game).expect("DotA + 安装目录应可预烘焙");
    eprintln!(
        "OBS watch-art: {}/{} 地块有真贴图（{:.1?}）",
        wt.tile_hits,
        wt.tile_total,
        started.elapsed()
    );
    assert!(wt.tile_total > 0, "DotA w3e 应有地块槽");
    // 观测基线（先跑后锁）：DotA 全地块用标准 tileset，安装级联应满命中
    assert_eq!(
        wt.tile_hits, wt.tile_total,
        "标准 tileset 全家应命中（缺图槽回退程序配色，但此档锁数据可得性基线）"
    );

    // 无 art 对照档：同地形、同 2048 公式（= w3game 缺席回退同款几何）
    let arc = w3mpq::Archive::open(&map).expect("地图归档应可开");
    let (m, _) = w3map::Map::load(&arc).expect("DotA 应可解析");
    let t = &m.terrain;
    let ppt = w3game::terrain::watch_px_per_tile(t);
    let plain = w3render::bake(
        t,
        w3render::BakeOptions {
            px_per_tile: ppt,
            shading: true,
        },
    );

    // 几何一致：两路共用 2048 目标公式，只差颜色不差尺寸
    assert_eq!(
        (wt.image.width, wt.image.height),
        (plain.width, plain.height),
        "有/无 art 两档几何应一致"
    );
    assert_eq!(wt.image.bounds, plain.bounds);

    // 像素差显著：任一通道差 > 8 记一个差异像素
    assert_eq!(wt.image.rgba.len(), plain.rgba.len());
    let px = wt.image.rgba.len() / 4;
    let diff = wt
        .image
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(plain.rgba.as_chunks::<4>().0)
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 8))
        .count();
    let ratio = diff as f64 / px as f64;
    eprintln!("OBS watch-art: 像素差占比 {ratio:.3}（{diff}/{px}）");
    assert!(
        ratio > 0.5,
        "真贴图与程序配色应有显著像素差（实测 {ratio:.3}）"
    );
}
