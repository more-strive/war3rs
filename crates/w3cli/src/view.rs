//! `w3cli view` —— 免服务器地图漫游窗口（M1）：烘焙底图 + Bevy 漫游。
//!
//! 与 [`crate::bake`]（落 PNG）共享同一条烘焙管线（`--game` 真贴图 /
//! 缺图回退程序配色）；与 `watch`（要服务器）的区别：本地开图即看，
//! 保护图（只有 w3i+w3e）也能漫游。窗口本体在 `w3render::viewer`。

use std::path::{Path, PathBuf};
use w3mpq::{Archive, VirtualFileSystem as _};

use crate::art::open_cascade;

pub(crate) fn run(
    archive: &Path,
    game: Option<&Path>,
    px_per_tile: u32,
    viewport: [f32; 2],
    scale: Option<f32>,
    shot: Option<PathBuf>,
    shot_after: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(archive)?;
    let (map, _report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;

    // 真贴图（与 bake 同规）：--game 给安装目录时铺暴雪地形贴图
    let art = game.map(|game| {
        let arcs = open_cascade(game)?;
        let a = w3render::TileArt::load(&t.ground_tilesets, |path| {
            arcs.iter().rev().find_map(|x| x.read_file(path).ok())
        });
        let hit = (0..t.ground_tilesets.len() as u8)
            .filter(|i| a.has(*i))
            .count();
        println!(
            "地形贴图 : {hit}/{} 地块有图（缺图回退程序配色）",
            t.ground_tilesets.len()
        );
        Ok::<_, Box<dyn std::error::Error>>(a)
    });
    let art = match art {
        Some(r) => Some(r?),
        None => None,
    };

    let opts = w3render::BakeOptions {
        px_per_tile,
        shading: true,
    };
    let img = match &art {
        Some(a) => w3render::bake_with_art(t, a, opts),
        None => w3render::bake(t, opts),
    };
    println!(
        "地形底图 : {}×{} px，世界 {:.0}×{:.0}（WASD/滚轮漫游，Esc 退出）",
        img.width,
        img.height,
        img.bounds.width(),
        img.bounds.height()
    );

    w3render::viewer::run(
        w3render::viewer::ViewerConfig {
            title: format!("war3rs viewer — {}", archive.display()),
            viewport,
            scale,
            shot: shot.map(|path| w3render::app::ShotPlan {
                at: shot_after,
                path,
            }),
        },
        img,
    );
    Ok(())
}
