//! 战场几何：导航网格 + 自制"单路 3v3"简化图
//!
//! v0 无寻路：移动只做直线推进 + 落点可走检查（不可走即停）。
//! 网格与 w3map 寻路图同规格：格 = 32 世界单位，原点西南。

/// 寻路格边长（世界单位）
pub const CELL_SIZE: f32 = 32.0;

#[derive(Debug, Clone)]
pub struct Arena {
    /// 格宽（= 世界宽 / 32）
    pub width: usize,
    pub height: usize,
    /// 行主序（行 0 = 最南），1 = 可走
    cells: Vec<u8>,
    /// 世界包围盒（西南原点）
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
}

impl Arena {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![0; width * height],
            left: 0.0,
            bottom: 0.0,
            right: width as f32 * CELL_SIZE,
            top: height as f32 * CELL_SIZE,
        }
    }

    /// 由现成格子表构建（行主序，非 0 = 可走），原点 (0,0)。
    /// 测试造图共用此入口；格子数须等于 w×h
    pub fn from_cells(width: usize, height: usize, cells: Vec<u8>) -> Self {
        Self::from_cells_with_origin(width, height, cells, 0.0, 0.0)
    }

    /// [`from_cells`] + 西南原点偏移——真图 arena 接线入口（w3map 的 wpm
    /// 网格与 w3e 地形共原点，DotA 实测 (-8192,-8192)；无原点的旧入口会让
    /// 一切真图坐标落在包围盒外）。格子数须等于 w×h
    pub fn from_cells_with_origin(
        width: usize,
        height: usize,
        cells: Vec<u8>,
        left: f32,
        bottom: f32,
    ) -> Self {
        assert_eq!(cells.len(), width * height, "格子数与维度不符");
        Self {
            width,
            height,
            cells,
            left,
            bottom,
            right: left + width as f32 * CELL_SIZE,
            top: bottom + height as f32 * CELL_SIZE,
        }
    }

    fn set_walkable(&mut self, cx: usize, cy: usize) {
        self.cells[cy * self.width + cx] = 1;
    }

    /// 破坏物占格写面（G2 唯一消费方 world/destructs）：种子堵格 / 末
    /// 遮挡迁出开格。坐标越界静默忽略（doo 越界放置是地图构造病态，
    /// 记档不特判）——与 [`Self::walkable`] 的越界不可走同口径
    pub(crate) fn block_cell(&mut self, cx: i32, cy: i32) {
        if let Some(i) = self.cell_index(cx, cy) {
            self.cells[i] = 0;
        }
    }

    pub(crate) fn open_cell(&mut self, cx: i32, cy: i32) {
        if let Some(i) = self.cell_index(cx, cy) {
            self.cells[i] = 1;
        }
    }

    fn cell_index(&self, cx: i32, cy: i32) -> Option<usize> {
        (cx >= 0 && cy >= 0 && (cx as usize) < self.width && (cy as usize) < self.height)
            .then(|| cy as usize * self.width + cx as usize)
    }

    pub fn walkable(&self, cx: usize, cy: usize) -> bool {
        if cx >= self.width || cy >= self.height {
            return false;
        }
        self.cells[cy * self.width + cx] != 0
    }

    /// 世界坐标处的格是否可走；越界视作不可走
    pub fn walkable_at(&self, x: f32, y: f32) -> bool {
        if x < self.left || y < self.bottom || x >= self.right || y >= self.top {
            return false;
        }
        let cx = ((x - self.left) / CELL_SIZE) as usize;
        let cy = ((y - self.bottom) / CELL_SIZE) as usize;
        self.walkable(cx, cy)
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && y >= self.bottom && x < self.right && y < self.top
    }

    /// 世界坐标 → 格坐标（越界钳到边界格；调用方用 [`Arena::walkable`] 判真伪）
    pub fn cell_of(&self, x: f32, y: f32) -> (i32, i32) {
        let cx = (((x - self.left) / CELL_SIZE) as i32).clamp(0, self.width as i32 - 1);
        let cy = (((y - self.bottom) / CELL_SIZE) as i32).clamp(0, self.height as i32 - 1);
        (cx, cy)
    }

    /// 格坐标 → 该格中心的世界坐标
    pub fn cell_center(&self, cx: i32, cy: i32) -> (f32, f32) {
        (
            self.left + cx as f32 * CELL_SIZE + CELL_SIZE / 2.0,
            self.bottom + cy as f32 * CELL_SIZE + CELL_SIZE / 2.0,
        )
    }

    /// 寻路网格视图（[`crate::pathing`] 的输入）
    pub fn path_grid(&self) -> crate::pathing::PathGrid<'_> {
        crate::pathing::PathGrid {
            width: self.width,
            height: self.height,
            cells: &self.cells,
        }
    }
}

/// 自制"单路 3v3"简化图（M3 骨架用）：
/// 64×64 格 = 2048×2048 世界单位。中央东西向一条兵线（9 格宽，
/// 覆盖三路英雄出生 y），两端各一片基地（8×12 格）。西 = 0 队，东 = 1 队。
///
/// v0 无寻路——兵线带做到足够宽，使各出生点直线可达敌方古树（图迁就模拟器）。
///
/// 世界坐标锚点：
/// - 西古树 (128, 1024)，东古树 (1920, 1024)
/// - 西英雄出生 x=192，东 x=1856，y 见 [`anchors::HERO_Y`] / [`anchors::HERO_Y5`]
/// - 出兵口 西 (256,1024) / 东 (1792,1024)
pub fn single_lane_3v3() -> Arena {
    single_lane(3)
}

/// 自制"单路 5v5"简化图（DoD 10 人局）：同 64×64 骨架，兵线与基地带
/// 加宽到 rows 24..41（世界 y 768..1312）以容纳五列英雄出生位。
pub fn single_lane_5v5() -> Arena {
    single_lane(5)
}

/// 参数化单路图：`per_team` 列英雄出生位；3 列 = M3 骨架原图（逐格相同，
/// 既有测试与哈希不受扰），5 列 = DoD 10 人局。
fn single_lane(per_team: usize) -> Arena {
    // 出生列 y 间距 128：3 列居中 {896,1024,1152}（原图），5 列外扩
    // {768,896,1024,1152,1280}；兵线/基地行带按列数放宽
    let (row_lo, row_hi) = if per_team <= 3 {
        (28usize, 37usize)
    } else {
        (24usize, 41usize)
    };
    let (base_lo, base_hi) = if per_team <= 3 {
        (26usize, 38usize)
    } else {
        (24usize, 42usize)
    };
    let (w, h) = (64usize, 64usize);
    let mut a = Arena::new(w, h);
    // 兵线：rows row_lo..row_hi，全宽
    for cy in row_lo..row_hi {
        for cx in 0..w {
            a.set_walkable(cx, cy);
        }
    }
    // 基地：西 cols 0..8、东 cols 56..64，rows base_lo..base_hi
    for cy in base_lo..base_hi {
        for cx in 0..8 {
            a.set_walkable(cx, cy);
        }
        for cx in 56..64 {
            a.set_walkable(cx, cy);
        }
    }
    a
}

/// 图上的关键世界坐标（服务器/测试与 single_lane_3v3 保持一致）
pub mod anchors {
    /// 西古树（0 队）
    pub const WEST_ANCIENT: (f32, f32) = (128.0, 1024.0);
    /// 东古树（1 队）
    pub const EAST_ANCIENT: (f32, f32) = (1920.0, 1024.0);
    /// 西 / 东出兵口
    pub const WEST_SPAWN: (f32, f32) = (256.0, 1024.0);
    pub const EAST_SPAWN: (f32, f32) = (1792.0, 1024.0);
    /// 英雄出生列（3v3：y 为 896/1024/1152）
    pub const WEST_HERO_X: f32 = 192.0;
    pub const EAST_HERO_X: f32 = 1856.0;
    pub const HERO_Y: [f32; 3] = [896.0, 1024.0, 1152.0];
    /// 英雄出生列（5v5：五列外扩，间距 128；前 3 列与 [`HERO_Y`] 同）
    pub const HERO_Y5: [f32; 5] = [768.0, 896.0, 1024.0, 1152.0, 1280.0];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_geometry() {
        let a = single_lane_3v3();
        assert_eq!((a.width, a.height), (64, 64));
        assert_eq!(
            (a.left, a.bottom, a.right, a.top),
            (0.0, 0.0, 2048.0, 2048.0)
        );
        // 兵线中心与边带可走，两侧森林不可走
        assert!(a.walkable_at(1024.0, 1024.0));
        assert!(a.walkable_at(1024.0, 900.0)); // 兵线南缘（英雄出生 y=896 可走）
        assert!(!a.walkable_at(1024.0, 800.0));
        assert!(!a.walkable_at(1024.0, 512.0));
        // 基地可走
        assert!(a.walkable_at(128.0, 1024.0));
        assert!(a.walkable_at(1920.0, 1024.0));
        // 基地外、兵线带外的夹角不可走
        assert!(!a.walkable_at(300.0, 850.0));
        // 越界
        assert!(!a.walkable_at(-1.0, 0.0));
        assert!(!a.walkable_at(2048.0, 0.0));
    }
}

#[cfg(test)]
mod tests_5v5 {
    use super::*;

    /// 组局刀：5v5 图——64×64 同骨架、带更宽（rows 24..41）、五列出生位
    /// 全在可走带内；3v3 原图逐格不变（零波及断言）
    #[test]
    fn single_lane_5v5_geometry() {
        let a = single_lane_5v5();
        assert_eq!((a.width, a.height), (64, 64));
        // 五列出生位（世界 y=768..1280）都必须可走
        for y in anchors::HERO_Y5 {
            assert!(
                a.walkable_at(anchors::WEST_HERO_X, y),
                "西出生列 y={y} 应可走"
            );
            assert!(
                a.walkable_at(anchors::EAST_HERO_X, y),
                "东出生列 y={y} 应可走"
            );
        }
        // 3v3 原图逐格不变
        let b = single_lane_3v3();
        assert_eq!(a.cells.len(), b.cells.len());
        let same_prefix_rows = (28..37).all(|cy| {
            (0..64).all(|cx| {
                a.walkable_at(cx as f32 * 32.0 + 1.0, cy as f32 * 32.0 + 1.0)
                    == b.walkable_at(cx as f32 * 32.0 + 1.0, cy as f32 * 32.0 + 1.0)
            })
        });
        assert!(same_prefix_rows, "3v3 兵线带在 5v5 图中应保持可走");
    }
}
