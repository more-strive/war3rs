//! `w3cli bake` —— 地形底图烘焙：把 w3e 压成一张 PNG。
//!
//! 与 [`crate::map_render`]（全段叠加的分析视图）的区别：只要 w3i/w3e 两个必需段。
//! 保护图（DotA 6.83d）没有 units.doo/w3r/imp，`map render` 会直接拒绝——
//! 而客户端必须能画出来。

use std::path::{Path, PathBuf};
use w3mpq::{Archive, VirtualFileSystem as _};

use crate::art::open_cascade;
use crate::png::write_png;

pub(crate) fn run(
    archive: &Path,
    out: Option<PathBuf>,
    px_per_tile: u32,
    game: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::Instant;
    let started = Instant::now();
    let arc = Archive::open(archive)?;
    let (map, report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;

    // 真贴图：--game 给安装目录时铺暴雪地形贴图，否则程序配色
    let art = if let Some(game) = game {
        let arcs = open_cascade(game)?;
        let a = w3render::TileArt::load(&t.ground_tilesets, |path| {
            arcs.iter().rev().find_map(|x| x.read_file(path).ok())
        });
        for (i, code) in t.ground_tilesets.iter().enumerate() {
            let tag = String::from_utf8_lossy(code);
            if a.has(i as u8) {
                println!("地块 {i} {tag} : 真贴图");
            } else {
                // 病历随行：区分"没装游戏"和"装坏了"，排障不用瞎猜
                let why = a
                    .miss_reason(i as u8)
                    .map(|r| r.to_string())
                    .unwrap_or_else(|| "原因未记录".to_owned());
                println!("地块 {i} {tag} : 缺图（{why}），回退程序配色");
            }
        }
        Some(a)
    } else {
        None
    };

    let img = match &art {
        Some(a) => w3render::bake_with_art(
            t,
            a,
            w3render::BakeOptions {
                px_per_tile,
                shading: true,
            },
        ),
        None => w3render::bake(
            t,
            w3render::BakeOptions {
                px_per_tile,
                shading: true,
            },
        ),
    };
    let out = out.unwrap_or_else(|| PathBuf::from(".w3cli-out/terrain.png"));
    write_png(&out, img.width, img.height, &img.rgba)?;

    println!(
        "地形底图 : {}×{} 像素 → {}",
        img.width,
        img.height,
        out.display()
    );
    println!(
        "每地块   : {px_per_tile} px（地块 {}×{}，世界 {:.0}×{:.0}）",
        t.tile_width(),
        t.tile_height(),
        img.bounds.width(),
        img.bounds.height()
    );
    println!(
        "世界范围 : x [{:.0}, {:.0}]  y [{:.0}, {:.0}]",
        img.bounds.min[0], img.bounds.max[0], img.bounds.min[1], img.bounds.max[1]
    );
    println!(
        "依赖段   : w3i + w3e（缺席 {} 段不影响出图：{:?}）",
        report.absent().len(),
        report.absent()
    );
    let (lo, p1, p99, hi) = w3render::terrain::height_stats(t);
    println!(
        "高度分布 : min {lo:.2} / p1 {p1:.2} / p99 {p99:.2} / max {hi:.2}  → 映射区间 {:.2}（全量程 {:.2}）",
        p99 - p1,
        hi - lo
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}
