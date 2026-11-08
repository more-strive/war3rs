//! 高度场快照（W7 GPU 地形）。
//!
//! 为什么不是 `Arc<Terrain>`：`Scene` 派生 `PartialEq`（headless 出图做
//! 逐帧回归断言），而 `w3e::Terrain` 没有 `PartialEq`（也没必要有——
//! 百万格的逐格比较只会掩盖「换了地图」这种真差异）。这里把 tilepoint
//! 网格**原样拷一份 z 值**成独立小结构：快照本身就是值语义，比较便宜、
//! 语义明确（同地图同快照相等），且 [`Scene`](super::Scene) 之外的使用方
//! （斜视投影锚点、billboard 贴地）不再各持一份 `w3e` 依赖。
//!
//! 网格即 tilepoint 网格（128 世界单位一格，格点世界坐标 =
//! `offset + col/row × 128`），`at` 做双线性——与 `scene::model::ground_z`
//! 同一套插值口径（角点 z 来自 `Terrain::z_world_at`，含层项与坡道
//! 半层抬升的三源定案），所以快照采样 = 直接采 `w3e`，零口径漂移。

use std::sync::Arc;
use w3formats::w3e::Terrain;

/// tilepoint 网格边长（世界单位），w3e 固定值
const TILE: f32 = 128.0;

/// 地形高度快照：z 值矩阵（行主序，行 0 = 最南行，与 w3e 同序）
#[derive(Debug, Clone, PartialEq)]
pub struct HeightField {
    origin: [f32; 2],
    cols: usize,
    rows: usize,
    z: Vec<f32>,
    /// 网格 z 的极差（min..max），预计算——斜视档剔除外扩每帧要用，
    /// 不该在热路径上扫全网格
    span: f32,
}

impl HeightField {
    /// 从 w3e 建快照（一次拷贝，之后 `at` 是纯内存采样）
    pub fn from_terrain(t: &Terrain) -> Self {
        let mut z = Vec::with_capacity(t.width * t.height);
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for row in 0..t.height {
            for col in 0..t.width {
                let v = t.z_world_at(col, row);
                lo = lo.min(v);
                hi = hi.max(v);
                z.push(v);
            }
        }
        let span = if z.is_empty() { 0.0 } else { hi - lo };
        Self {
            origin: [t.offset_left, t.offset_bottom],
            cols: t.width,
            rows: t.height,
            z,
            span,
        }
    }

    pub fn span(&self) -> f32 {
        self.span
    }

    /// 双线性采样（世界坐标 → 高度）。网格外夹到边缘（与
    /// `scene::model::ground_z` 的边界行为一致：越界方向上取最近格点带）
    pub fn at(&self, x: f32, y: f32) -> f32 {
        if self.cols < 2 || self.rows < 2 {
            return 0.0;
        }
        let fx = (x - self.origin[0]) / TILE;
        let fy = (y - self.origin[1]) / TILE;
        let col = (fx.floor().max(0.0) as usize).min(self.cols - 2);
        let row = (fy.floor().max(0.0) as usize).min(self.rows - 2);
        let u = (fx - col as f32).clamp(0.0, 1.0);
        let v = (fy - row as f32).clamp(0.0, 1.0);
        let z = |c: usize, r: usize| self.z[r * self.cols + c];
        let a = z(col, row) * (1.0 - u) + z(col + 1, row) * u;
        let b = z(col, row + 1) * (1.0 - u) + z(col + 1, row + 1) * u;
        a * (1.0 - v) + b * v
    }
}

impl From<&Terrain> for HeightField {
    fn from(t: &Terrain) -> Self {
        Self::from_terrain(t)
    }
}

/// 便捷包装：`Arc` 上的采样（调用方拿 `Option<Arc<HeightField>>` 时免解包）
pub fn at(h: &Option<Arc<HeightField>>, x: f32, y: f32) -> f32 {
    h.as_ref().map_or(0.0, |h| h.at(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3formats::w3e::TilePoint;

    /// 一个 tilepoint：ground_raw=8192（0 层基准）+ 层高 `layer`
    /// → z_world = (layer−2)×128
    fn point(layer: u8) -> TilePoint {
        TilePoint {
            ground_height: 0x2000,
            water_raw: 0,
            texture_flags: 0,
            variations: 0,
            layer_cliff: layer,
        }
    }

    fn grid(points: Vec<TilePoint>, width: usize, height: usize) -> Terrain {
        Terrain {
            format_version: 11,
            base_tileset: b'A',
            custom_tileset: false,
            ground_tilesets: vec![*b"Adrt"],
            cliff_tilesets: vec![*b"CLdi"],
            width,
            height,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells: points,
        }
    }

    #[test]
    fn snapshot_interpolates_tilepoints() {
        // 3×3，除东北角 (2,2) 层 3（z=128）外全层 2（z=0）
        let mut cells = Vec::new();
        for row in 0..3 {
            for col in 0..3 {
                cells.push(point(if col == 2 && row == 2 { 3 } else { 2 }));
            }
        }
        let t = grid(cells, 3, 3);
        let h = HeightField::from_terrain(&t);
        // 网格中心 = 影响四角 (1,1)(2,1)(1,2)(2,2) 的均值
        let mid = h.at(192.0, 192.0);
        assert!((mid - 128.0 / 4.0).abs() < 1e-3, "{mid}");
        // 西南格点原值 0；东北格点原值 128
        assert!(h.at(0.0, 0.0).abs() < 1e-3);
        assert!((h.at(256.0, 256.0) - 128.0).abs() < 1e-3);
        // 越界夹边：网格外取最近格点带
        assert!(h.at(-999.0, -999.0).abs() < 1e-3);
        // 极差 128
        assert!((h.span() - 128.0).abs() < 1e-3);
    }

    #[test]
    fn degenerate_grid_is_zero() {
        let t = grid(vec![point(2)], 1, 1);
        let h = HeightField::from_terrain(&t);
        assert_eq!(h.at(0.0, 0.0), 0.0);
        assert_eq!(h.span(), 0.0);
    }

    #[test]
    fn option_helper_zero_when_absent() {
        assert_eq!(at(&None, 100.0, 100.0), 0.0);
        let h = Arc::new(HeightField::from_terrain(&grid(vec![point(2); 4], 2, 2)));
        assert_eq!(at(&Some(h), 64.0, 64.0), 0.0);
    }
}
