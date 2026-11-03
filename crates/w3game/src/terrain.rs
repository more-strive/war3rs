//! 客户端地形来源。
//!
//! 渲染层只认 `w3formats::w3e::Terrain`（它不该知道竞技场导航网格这种东西）。
//! 协议尚无地图下发消息，服务端跑的是自制"单路 3v3"竞技场，所以这里内置
//! **同一份几何**生成 w3e——与 `w3sim::arena::single_lane_3v3` 是手工同步
//! 契约（本 crate 不许依赖 w3sim），两份几何靠测试里的同款世界锚点采样锁住
//! 一致；服务端接真图对局后，这里改为读图文件的 w3e，副本即退役。

use w3formats::w3e::{Terrain, TilePoint};

/// 每 w3e 地块覆盖的导航格数（地块 128 世界单位 / 格 32）
const TILES_PER_CELL: usize = 4;
/// 竞技场导航网格边长（格）：64×64 = 2048×2048 世界单位（格 32 世界单位）
const GRID: usize = 64;

/// 单路 3v3 的可走规则（与 `w3sim::arena::single_lane_3v3` 逐格同源）：
/// 中央东西向兵线（格行 28..37，全宽，9 格厚，覆盖三路英雄出生 y）
/// + 两端基地（西列 0..8 / 东列 56..64，行 26..38）
fn walkable(cx: usize, cy: usize) -> bool {
    (28..37).contains(&cy) || ((26..38).contains(&cy) && !(8..56).contains(&cx))
}

/// 用竞技场几何造一份 w3e 地形，让底图与实体**共用同一坐标系**。
///
/// 可走格抬高一档 → 落在暖色土路；不可走落到最低档 → 暗绿森林
/// （高度决定明暗，地表类型决定色相，渲染层两样都吃）。
pub fn single_lane_3v3() -> Terrain {
    let tw = GRID / TILES_PER_CELL;
    let th = GRID / TILES_PER_CELL;
    let (w, h) = (tw + 1, th + 1);
    let mut cells = Vec::with_capacity(w * h);
    for row in 0..h {
        for col in 0..w {
            let cx = (col * TILES_PER_CELL).min(GRID - 1);
            let cy = (row * TILES_PER_CELL).min(GRID - 1);
            let walk = walkable(cx, cy);
            cells.push(TilePoint {
                ground_height: if walk { 0x2100 } else { 0x2000 },
                water_raw: 0,
                texture_flags: if walk { 7 } else { 2 },
                variations: 0,
                layer_cliff: 0,
            });
        }
    }
    Terrain {
        format_version: 11,
        base_tileset: b'L',
        custom_tileset: false,
        ground_tilesets: vec![*b"Ldrt"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 世界锚点采样，与 `w3sim::arena` 自己的 lane_geometry 测试同款锚点——
    /// 两份几何的手工同步契约就锁在这里：服务端改图，这边必须跟。
    #[test]
    fn geometry_matches_single_lane_anchors() {
        // (世界坐标, 期望可走)——cell = world / 32
        let cases = [
            ((128.0, 1024.0), true),   // 西古树（基地）
            ((1920.0, 1024.0), true),  // 东古树
            ((1024.0, 1024.0), true),  // 兵线中心
            ((1024.0, 900.0), true),   // 兵线南缘（英雄出生 y=896 可走）
            ((1024.0, 800.0), false),  // 兵线带外森林
            ((300.0, 850.0), false),   // 基地外、兵线带外的夹角
            ((2032.0, 2032.0), false), // 东北角森林
        ];
        for ((x, y), want) in cases {
            let (cx, cy) = ((x / 32.0) as usize, (y / 32.0) as usize);
            assert_eq!(
                walkable(cx, cy),
                want,
                "世界锚点 ({x},{y}) -> 格 ({cx},{cy})"
            );
        }
    }

    #[test]
    fn terrain_grid_and_lane_textures() {
        let t = single_lane_3v3();
        // 64 格 / 4 + 1 = 17×17 地块
        assert_eq!((t.width, t.height), (17, 17));
        // 地块 (col,row) 采样格 (col*4, row*4)：兵线行 8 全宽土路，
        // 行 6 是森林，东北角 (16,16) 采样格 (63,63) 也是森林
        for (col, row, walk) in [
            (0usize, 8usize, true),
            (8, 8, true),
            (16, 8, true),
            (0, 6, false),
            (8, 6, false),
            (16, 16, false),
        ] {
            let cell = &t.cells[row * t.width + col];
            assert_eq!(
                cell.texture_flags,
                if walk { 7 } else { 2 },
                "地块 ({col},{row})"
            );
        }
    }
}
