//! `w3cli map render3d` —— 地形 3D 斜视出图（w3e 高度场 + 真贴图 + 水面）。
//!
//! 与 [`crate::map_render`]（俯视分析视图）、[`crate::bake`]（俯视底图）的分工：
//! 那两条都是**正俯视位图**，这条走三角面光栅器，出一个能转视角的斜视图。
//! 只要 w3i + w3e；旁路层（wpm/shd/doo/mmp）缺席时照出——保护图也能看。

use std::path::{Path, PathBuf};
use w3mpq::{Archive, VirtualFileSystem as _};

use crate::art::open_cascade;
use crate::png::write_png;

pub(crate) fn run(
    archive: &Path,
    out: Option<PathBuf>,
    size: u32,
    yaw: f32,
    pitch: f32,
    scale: f32,
    game: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let arc = Archive::open(archive)?;
    let (map, report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;

    // 真贴图：--game 给安装目录时铺暴雪地表贴图，否则程序配色
    let art = match game {
        Some(game) => {
            let arcs = open_cascade(game)?;
            let a = w3render::TileArt::load(&t.ground_tilesets, |path| {
                arcs.iter().rev().find_map(|x| x.read_file(path).ok())
            });
            let (mut ok, mut miss) = (0usize, 0usize);
            for i in 0..t.ground_tilesets.len() {
                if a.has(i as u8) {
                    ok += 1;
                } else {
                    miss += 1;
                    let tag = String::from_utf8_lossy(&t.ground_tilesets[i]);
                    let why = a
                        .miss_reason(i as u8)
                        .map(|r| r.to_string())
                        .unwrap_or_else(|| "原因未记录".to_owned());
                    println!("地块 {i} {tag:<4} : 缺图（{why}），回退程序配色");
                }
            }
            println!("地表贴图 : {ok} 类有图 / {miss} 类缺图");
            Some(a)
        }
        None => None,
    };

    let opts = w3render::terrain3d::Options {
        width: size,
        height: size,
        yaw_deg: yaw,
        pitch_deg: pitch,
        scale,
        ..Default::default()
    };
    let (img, stats) = w3render::terrain3d::render(t, art.as_ref(), &opts);

    let out = out.unwrap_or_else(|| PathBuf::from(".w3cli-out/terrain3d.png"));
    write_png(&out, img.width, img.height, &img.rgba)?;

    println!("已渲染 {}×{} → {}", img.width, img.height, out.display());
    println!(
        "地块     : {}×{}（{} 个）铺图 {} / 回退 {}",
        t.tile_width(),
        t.tile_height(),
        stats.tiles(),
        stats.textured_tiles,
        stats.fallback_tiles
    );
    println!(
        "三角面   : 地面 {} / 水面 {}（水格 {} 个）",
        stats.ground_triangles, stats.water_triangles, stats.water_tiles
    );
    println!(
        "高度范围 : {:.2} ~ {:.2} 世界单位（高差 {:.2}）",
        stats.z_min,
        stats.z_max,
        stats.z_max - stats.z_min
    );
    println!(
        "视角     : yaw {yaw}° / pitch {pitch}° / {}",
        if scale > 0.0 {
            format!("{scale} px per 世界单位")
        } else {
            "整图自动取景".to_owned()
        }
    );
    println!(
        "依赖段   : w3i + w3e（缺席 {} 段不影响出图）",
        report.absent().len()
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}
