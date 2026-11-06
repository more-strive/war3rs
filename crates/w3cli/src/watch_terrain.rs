//! `watch` 实时窗口的预烘焙成品底图（[ART3D R7]）：真贴图烘焙上移 CLI。
//!
//! R4 已实证的管线（`terrain_art` 变体库 + `bake_with_art`）此前只接离线
//! 命令（`view`/`bake`/`render3d`）；本模块把它接进实时窗口——`--art`
//! （游戏安装目录）+ `--map` 双全时产出成品 `TerrainImage`，交
//! `w3game::window::WatchArgs::terrain_image` 直传（客户端壳不碰 MPQ 的
//! 分层约束保持）。缺席回退 w3game 内置烘焙——美术是增益不是门槛
//! （ADR-0002 双层纪律）。
//!
//! 入 lib 面（bin 侧 render.rs 消费 + e2e 断言）与 `render3d` 同先例。
//!
//! [ART3D R7]: ../../docs/ART3D.md

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};

use crate::art::open_cascade;

/// 预烘焙产出：成品图 + 槽位命中病历（CLI 打印与 e2e 断言共用）
pub struct WatchTerrain {
    /// 成品底图（`bake_with_art`；几何 = `w3game::terrain::watch_px_per_tile`
    /// 同款 2048 目标——与缺席回退两路同尺寸，只差颜色）
    pub image: w3render::TerrainImage,
    /// 有真贴图的地块槽数
    pub tile_hits: usize,
    /// 地块槽总数（w3e `ground_tilesets` 长）
    pub tile_total: usize,
}

/// 预烘焙窗口底图（`watch --map <图> --art <安装目录>`）。
///
/// 级联与 [`crate::bake`] / [`crate::view`] 同规（安装目录按加载序、后开
/// 优先），另加**图内归档最优先**——自定义图可把地块贴图 Imports 进图里
/// （hud_icon_probe 同语义）。缺图槽位由 `bake_with_art` 自行回退程序
/// 配色，不报错；目录下无任何 MPQ / 图打不开才作为错误上抛（调用方决定
/// 是否降级继续）。
pub fn bake_watch_terrain(
    map_path: &Path,
    game_dir: &Path,
) -> Result<WatchTerrain, Box<dyn std::error::Error>> {
    let map_arc = Archive::open(map_path)?;
    let (map, _) = w3map::Map::load(&map_arc)?;
    let t = &map.terrain;

    let arcs = open_cascade(game_dir)?;
    let art = w3render::TileArt::load(&t.ground_tilesets, |path| {
        // 图内 Imports 最优先，其后安装级联（后开覆盖）
        map_arc
            .read_file(path)
            .ok()
            .or_else(|| arcs.iter().rev().find_map(|x| x.read_file(path).ok()))
    });
    let tile_total = t.ground_tilesets.len();
    let tile_hits = (0..tile_total as u8).filter(|i| art.has(*i)).count();

    let image = w3render::bake_with_art(
        t,
        &art,
        w3render::BakeOptions {
            px_per_tile: w3game::terrain::watch_px_per_tile(t),
            shading: true,
        },
    );
    Ok(WatchTerrain {
        image,
        tile_hits,
        tile_total,
    })
}
