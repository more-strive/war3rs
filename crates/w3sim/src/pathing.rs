//! 寻路 v1 —— 网格 A* + 视线拉直（确定性）。
//!
//! 确定性纪律（§5.5）：代价全整数、邻居固定序、堆键 `(f, h, 序号)` 全序，
//! 无 HashMap、无浮点（世界坐标仅在调用方边界换算）——同网格同起终点必得同路径。
//!
//! 代际定位：v1 只服务**显式 goal 移动**（玩家点地绕障碍）；追击/小兵推进仍是
//! 直线（追击目标每 tick 在动、宽兵线上直线即最优）。卡兵/挤兑（单位互挤的
//! 动态代价）是 v2 议题——届时网格与代价函数不动，换调用方加动态层。

/// 网格视图：行主序（行 0 = 最南），非 0 = 可走。
/// [`crate::arena::Arena`] 与未来的 w3map wpm 图都按此视图接入。
#[derive(Clone, Copy)]
pub struct PathGrid<'a> {
    pub width: usize,
    pub height: usize,
    pub cells: &'a [u8],
}

impl PathGrid<'_> {
    /// 越界视作不可走
    pub fn walkable(&self, cx: i32, cy: i32) -> bool {
        if cx < 0 || cy < 0 {
            return false;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        cx < self.width && cy < self.height && self.cells[cy * self.width + cx] != 0
    }
}

/// 寻路结果
#[derive(Debug)]
pub enum PathResult {
    /// 完整路径：格子序列**不含起点**、含终点，已经视线拉直
    Complete(Vec<(i32, i32)>),
    /// 目标不可达或预算耗尽：到"离目标最近"的可达格为止（同样拉直）
    Partial(Vec<(i32, i32)>),
    /// 起点格不可走（实体卡在墙格）：调用方回退直线语义
    NoStart,
}

/// 邻居表：固定顺序（确定性遍历序），直行代价 10、斜行 14
const NEIGHBORS: [(i32, i32, u32); 8] = [
    (1, 0, 10),
    (0, 1, 10),
    (-1, 0, 10),
    (0, -1, 10),
    (1, 1, 14),
    (-1, 1, 14),
    (1, -1, 14),
    (-1, -1, 14),
];

/// 单次寻路的扩展预算（弹出堆顶次数上限）。64×64 竞技场 = 4096 格永远够；
/// 真图 512×512 也远够——预算是防退化输入的保险丝，不是常态路径
pub const BUDGET: u32 = 50_000;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    f: u32,
    /// f 同分取更接近目标者（经典 A* 收敛加速）
    h: u32,
    /// 再同分取先进堆者（插入序 = 确定性平局裁决）
    seq: u32,
    idx: u32,
}

/// 八向可纳启发（octile）：`10·max + 4·min`，永不高估
fn h_of(x: i32, y: i32, goal: (i32, i32)) -> u32 {
    let (dx, dy) = ((x - goal.0).abs(), (y - goal.1).abs());
    (dx.max(dy) * 10 + dx.min(dy) * 4) as u32
}

/// 网格 A* + 视线拉直。
///
/// `start == goal`（同格）→ `Complete(vec![])`。目标格不可走不报错——
/// 照常搜索，直到堆空/预算尽，返回离目标最近的**可达**部分路径
/// （游戏语义：点进森林走到林边）。
pub fn find_path(grid: &PathGrid, start: (i32, i32), goal: (i32, i32)) -> PathResult {
    if !grid.walkable(start.0, start.1) {
        return PathResult::NoStart;
    }
    if start == goal {
        return PathResult::Complete(Vec::new());
    }
    let (w, _) = (grid.width, grid.height);
    let n = grid.width * grid.height;
    let idx_of = |(x, y): (i32, i32)| y as usize * w + x as usize;

    let mut g = vec![u32::MAX; n];
    let mut from = vec![-1i32; n];
    // 0=未见 1=开 2=闭（惰性删除：堆里可能有旧键，弹出时按闭集跳过）
    let mut state = vec![0u8; n];
    let mut open = std::collections::BinaryHeap::new();

    let s = idx_of(start);
    let h0 = h_of(start.0, start.1, goal);
    g[s] = 0;
    open.push(std::cmp::Reverse(Key {
        f: h0,
        h: h0,
        seq: 0,
        idx: s as u32,
    }));
    // 部分路径锚点：扩展到的格里 h 最小者（严格 <，首见者胜 = 确定性）
    let mut best = (h0, s);
    let mut seq = 1u32;
    let mut expansions = 0u32;
    let mut reached = None;

    while let Some(std::cmp::Reverse(k)) = open.pop() {
        if state[k.idx as usize] == 2 {
            continue;
        }
        state[k.idx as usize] = 2;
        expansions += 1;
        if expansions > BUDGET {
            break;
        }
        let idx = k.idx as usize;
        let (cx, cy) = ((idx % w) as i32, (idx / w) as i32);
        if (cx, cy) == goal {
            reached = Some(idx);
            break;
        }
        let h = h_of(cx, cy, goal);
        if h < best.0 {
            best = (h, idx);
        }
        for &(dx, dy, cost) in &NEIGHBORS {
            let (nx, ny) = (cx + dx, cy + dy);
            if !grid.walkable(nx, ny) {
                continue;
            }
            if dx != 0 && dy != 0 && (!grid.walkable(cx + dx, cy) || !grid.walkable(cx, cy + dy)) {
                continue; // 不切角：斜行须两正交邻格皆可走
            }
            let nidx = idx_of((nx, ny));
            let ng = g[idx].saturating_add(cost);
            if ng < g[nidx] {
                g[nidx] = ng;
                from[nidx] = idx as i32;
                state[nidx] = 1;
                let nh = h_of(nx, ny, goal);
                open.push(std::cmp::Reverse(Key {
                    f: ng.wrapping_add(nh),
                    h: nh,
                    seq,
                    idx: nidx as u32,
                }));
                seq += 1;
            }
        }
    }

    let end = reached.unwrap_or(best.1);
    if end == s {
        // 起点即离目标最近的可达格：无处可去
        return PathResult::Partial(Vec::new());
    }
    let mut cells = Vec::new();
    let mut cur = end as i32;
    while cur >= 0 && cur as usize != s {
        cells.push(((cur as usize % w) as i32, (cur as usize / w) as i32));
        cur = from[cur as usize];
    }
    debug_assert!(cur as usize == s, "回溯链断裂：from 表损坏");
    cells.reverse();
    let cells = simplify(grid, start, &cells);
    if reached.is_some() {
        PathResult::Complete(cells)
    } else {
        PathResult::Partial(cells)
    }
}

/// 视线拉直：贪心弦拉——锚点直望路径上最远的可见格，中间格全删。
/// 拐点间只剩"逐段可直线走"的折线；宽兵线直线场景退化成单拐点（v0 轨迹不变）。
fn simplify(grid: &PathGrid, start: (i32, i32), cells: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let mut anchor = start;
    let mut i = 0usize;
    while i < cells.len() {
        // 首格必可见（它自己是锚点的 A* 邻格，一步线恒可走）
        let mut j = i + 1;
        while j < cells.len() && line_walkable(grid, anchor, cells[j]) {
            j += 1;
        }
        out.push(cells[j - 1]);
        anchor = cells[j - 1];
        i = j;
    }
    out
}

/// 整数 Bresenham 走线：线过的每格须可走；斜跨步时两侧正交格也须可走
/// （与 A* 的不切角规则一致，拉直不会擦着墙角穿缝）。
fn line_walkable(grid: &PathGrid, a: (i32, i32), b: (i32, i32)) -> bool {
    let (mut x, mut y) = a;
    let dx = (b.0 - x).abs();
    let dy = (b.1 - y).abs();
    let sx = if b.0 >= x { 1 } else { -1 };
    let sy = if b.1 >= y { 1 } else { -1 };
    let mut err = dx - dy;
    loop {
        if (x, y) == b {
            return true;
        }
        let e2 = err * 2;
        let (mut sx_step, mut sy_step) = (false, false);
        if e2 > -dy {
            err -= dy;
            sx_step = true;
        }
        if e2 < dx {
            err += dx;
            sy_step = true;
        }
        if sx_step && sy_step && (!grid.walkable(x + sx, y) || !grid.walkable(x, y + sy)) {
            return false;
        }
        if sx_step {
            x += sx;
        }
        if sy_step {
            y += sy;
        }
        if !grid.walkable(x, y) {
            return false;
        }
    }
}

#[cfg(test)]
mod tests;
