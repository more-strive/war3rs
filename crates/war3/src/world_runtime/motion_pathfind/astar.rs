// ===== C26: A* 四体整数内核 =====

use super::*;

/// `FUN_6f0f7170` 整数 octile 启发式估值（镜像 `0x6f0f7184..0x6f0f71e7` 逐指令复算）。
///
/// 正交边权 `15`（`0x0f`）、对角边权 `21`（`0x15`）：
/// - `(max >> 2) >= min` 走直线支 `h = 15 * max(|dx|, |dy|)`；
/// - 否则走定点细化支（纯 u32 位移加减，与 `Game.dll` 真字节逐位一致）。
pub fn octile_h(dx: i32, dy: i32) -> u32 {
    let a = dx.unsigned_abs();
    let b = dy.unsigned_abs();
    let mut ecx = a.wrapping_mul(COST_ORTHO);
    let edx = b.wrapping_mul(COST_ORTHO);
    let mut esi;
    if ecx < edx {
        esi = edx;
    } else {
        esi = ecx;
        ecx = edx;
    }
    if (esi >> 2) >= ecx {
        return esi;
    }
    let mut e = ecx;
    let ax = esi >> 4;
    e = (e >> 1).wrapping_add(ecx);
    let mut ecx2 = e;
    e >>= 2;
    ecx2 >>= 7;
    e = e.wrapping_add(esi);
    ecx2 = ecx2.wrapping_sub(ax);
    esi >>= 6;
    e = e.wrapping_add(ecx2);
    esi.wrapping_add(e)
}

/// A\* 节点（36 字节逻辑等价结构：`+0x00 x, +0x04 y, +0x08 key, +0x0c state, +0x10 aux, +0x14 g, +0x18 h, +0x1c parent`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AStarNode {
    pub x: i32,
    pub y: i32,
    pub key: u32,
    pub state_0c: u32,
    pub aux_10: u32,
    pub g: u32,
    pub h: u32,
    pub parent: u32,
}

impl AStarNode {
    pub const fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            key: 0,
            state_0c: NODE_STATE_UNVISITED,
            aux_10: NODE_NONE,
            g: 0,
            h: 0,
            parent: NODE_NONE,
        }
    }

    /// 优先值 `f = g + h`（`FUN_6f0f4390`）。
    pub const fn f(&self) -> u32 {
        self.g.wrapping_add(self.h)
    }
}

/// 最小堆条目（12 字节 `{f, node_idx, key}`，1-based 数组 `[pf+0x44]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HeapItem {
    f: u32,
    node_idx: u32,
    key: u32,
}

/// A\* 搜索各体真实调用计数（用于对拍与审计）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AStarCallStats {
    pub start_calls: u32,
    pub loop_calls: u32,
    pub expand_calls: u32,
    pub relax_calls: u32,
    pub push_calls: u32,
    pub cell_passable_calls: u32,
}

/// 一次 A\* 搜索的完整输出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AStarSearchResult {
    pub reached_goal: bool,
    pub budget_exhausted: bool,
    pub trivial_same_cell: bool,
    pub out_of_bounds: bool,
    pub start_node: u32,
    pub goal_node: u32,
    pub end_node: u32,
    pub budget: u32,
    pub iterations: u32,
    pub heap_size: usize,
    pub nodes: Vec<AStarNode>,
    /// 父链节点下标（`end_node -> parent -> ... -> start_node`，与 `e0250i-pathev-emu.txt` 同序）。
    pub parent_chain: Vec<u32>,
    pub stats: AStarCallStats,
}

impl AStarSearchResult {
    /// 父链对应的格坐标序列（`end -> ... -> start`）。
    pub fn chain_cells(&self) -> Vec<(i32, i32)> {
        self.parent_chain
            .iter()
            .filter_map(|&idx| self.nodes.get(idx as usize).map(|n| (n.x, n.y)))
            .collect()
    }
}

/// 路径搜索器（`pf = [mgr+0x24c]`；复用搜索序号缓存避免全表清零）。
#[derive(Debug, Clone, Default)]
pub struct Pathfinder {
    search_gen: u16,
    cell_cache_gen: Vec<u16>,
    cell_cache_node: Vec<u16>,
    cache_dims: (u32, u32),
}

impl PartialEq for Pathfinder {
    fn eq(&self, other: &Self) -> bool {
        self.search_gen == other.search_gen && self.cache_dims == other.cache_dims
    }
}

impl Pathfinder {
    pub fn new() -> Self {
        Self::default()
    }

    fn ensure_cache(&mut self, w: u32, h: u32) {
        if self.cache_dims != (w, h) {
            let len = (w as usize).saturating_mul(h as usize);
            self.cell_cache_gen = vec![0; len];
            self.cell_cache_node = vec![0; len];
            self.cache_dims = (w, h);
            self.search_gen = 0;
        }
        self.search_gen = self.search_gen.wrapping_add(1);
        if self.search_gen == 0 {
            self.cell_cache_gen.fill(0);
            self.search_gen = 1;
        }
    }

    /// `FUN_6f0f4250`：按格坐标取或分配节点号（上限 `0x8000`）。
    fn get_or_alloc_node(
        &mut self,
        grid: &PathGrid,
        nodes: &mut Vec<AStarNode>,
        x: i32,
        y: i32,
    ) -> u32 {
        if x < 0 || y < 0 {
            return NODE_NONE;
        }
        let ux = x as u32;
        let uy = y as u32;
        if ux >= grid.width() || uy >= grid.height() {
            return NODE_NONE;
        }
        let ci = (uy as usize) * (grid.width() as usize) + (ux as usize);
        if self.cell_cache_gen[ci] == self.search_gen {
            return u32::from(self.cell_cache_node[ci]);
        }
        let idx = nodes.len();
        if idx >= MAX_ASTAR_NODES {
            return NODE_NONE;
        }
        nodes.push(AStarNode::new(x, y));
        self.cell_cache_gen[ci] = self.search_gen;
        self.cell_cache_node[ci] = idx as u16;
        idx as u32
    }

    /// 1-based 最小堆入堆（`FUN_6f0f4390` → `FUN_6f0f4b50`）。
    fn push_open(
        nodes: &mut [AStarNode],
        heap: &mut Vec<HeapItem>,
        node_idx: u32,
        stats: &mut AStarCallStats,
    ) {
        stats.push_calls = stats.push_calls.wrapping_add(1);
        let n = &mut nodes[node_idx as usize];
        n.key = n.key.wrapping_add(1);
        let f = n.f();
        let key = n.key;
        n.state_0c = NODE_STATE_OPEN;
        n.aux_10 = NODE_NONE;

        let mut pos = heap.len();
        heap.push(HeapItem { f, node_idx, key });
        while pos > 1 {
            let parent = pos >> 1;
            // FUN_6f0f4b50 (0x6f0f4b80): `cmp new.f, parent.f; ja break` -> `<=` 上滤
            if heap[pos].f <= heap[parent].f {
                heap.swap(pos, parent);
                pos = parent;
            } else {
                break;
            }
        }
    }

    /// 1-based 最小堆出堆（`FUN_6f0f49a0`）。
    fn pop_open(heap: &mut Vec<HeapItem>) -> HeapItem {
        let top = heap[1];
        let last = heap.pop().expect("heap non-empty");
        if heap.len() > 1 {
            heap[1] = last;
            let len = heap.len();
            let mut pos = 1usize;
            loop {
                let left = pos << 1;
                if left >= len {
                    break;
                }
                let right = left + 1;
                // FUN_6f0f49a0 (0x6f0f4a23): `cmp right.f, left.f; ja keep_left` -> `<=` 选右子
                let child = if right < len && heap[right].f <= heap[left].f {
                    right
                } else {
                    left
                };
                // 0x6f0f4a34: `cmp last.f, child.f; jbe break` -> `child.f < pos.f` 下滤
                if heap[child].f < heap[pos].f {
                    heap.swap(pos, child);
                    pos = child;
                } else {
                    break;
                }
            }
        }
        top
    }

    /// 单邻松弛（`FUN_6f0f6cc0` 逐指令转录）。
    #[allow(clippy::too_many_arguments)]
    fn relax_neighbor(
        nodes: &mut [AStarNode],
        heap: &mut Vec<HeapItem>,
        nbr_idx: u32,
        parent_idx: u32,
        step_cost: u32,
        goal: (i32, i32),
        best_dist_sq: &mut u32,
        best_node: &mut u32,
        stats: &mut AStarCallStats,
    ) {
        stats.relax_calls = stats.relax_calls.wrapping_add(1);
        let new_g = nodes[parent_idx as usize].g.wrapping_add(step_cost);
        let (nx, ny) = (nodes[nbr_idx as usize].x, nodes[nbr_idx as usize].y);
        let h = octile_h(nx.wrapping_sub(goal.0), ny.wrapping_sub(goal.1));
        let state = nodes[nbr_idx as usize].state_0c;

        if state == NODE_STATE_UNVISITED {
            let dx = nx.wrapping_sub(goal.0);
            let dy = ny.wrapping_sub(goal.1);
            let dist_sq = (dx.wrapping_mul(dx)).wrapping_add(dy.wrapping_mul(dy)) as u32;
            if dist_sq < *best_dist_sq {
                *best_dist_sq = dist_sq;
                *best_node = nbr_idx;
            }
        } else {
            if new_g >= nodes[nbr_idx as usize].g {
                return;
            }
            if state < NODE_STATE_OPEN {
                // `FUN_6f0f7060`：从闭表摘除
                nodes[nbr_idx as usize].state_0c = NODE_STATE_UNVISITED;
                nodes[nbr_idx as usize].aux_10 = NODE_NONE;
            } else {
                // 已在开表堆中：递增 key 使旧堆项失效
                nodes[nbr_idx as usize].key = nodes[nbr_idx as usize].key.wrapping_add(1);
                nodes[nbr_idx as usize].state_0c = NODE_STATE_UNVISITED;
                nodes[nbr_idx as usize].aux_10 = NODE_NONE;
            }
        }

        let n = &mut nodes[nbr_idx as usize];
        n.parent = parent_idx;
        n.g = new_g;
        n.h = h;
        Self::push_open(nodes, heap, nbr_idx, stats);
    }

    /// 按 `FUN_6f0f74b0` → `FUN_6f0f7170` → `FUN_6f0f6c20` → `FUN_6f0f7ec0` /
    /// `FUN_6f0f7ff0` → `FUN_6f0f6cc0` → `FUN_6f0f4390` 执行零档整数 A\*。
    pub fn search_cells(
        &mut self,
        grid: &mut PathGrid,
        start: (i32, i32),
        goal: (i32, i32),
        mask_a4: u32,
        budget: u32,
    ) -> AStarSearchResult {
        self.search_cells_with_radius(grid, start, goal, mask_a4, budget, 0.0)
    }

    /// 整数 A\* 的四档邻位扩展。`radius_prov` 为 provider 域碰撞半径。
    /// `FUN_6f0f74b0` 将半径分档，`FUN_6f0f7ec0` 选择相应采样环和清位掩码。
    pub fn search_cells_with_radius(
        &mut self,
        grid: &mut PathGrid,
        start: (i32, i32),
        goal: (i32, i32),
        mask_a4: u32,
        budget: u32,
        radius_prov: f32,
    ) -> AStarSearchResult {
        let mut stats = AStarCallStats::default();
        let w = grid.width();
        let h = grid.height();
        if start.0 < 0
            || start.1 < 0
            || (start.0 as u32) >= w
            || (start.1 as u32) >= h
            || goal.0 < 0
            || goal.1 < 0
            || (goal.0 as u32) >= w
            || (goal.1 as u32) >= h
        {
            return AStarSearchResult {
                reached_goal: false,
                budget_exhausted: false,
                trivial_same_cell: false,
                out_of_bounds: true,
                start_node: NODE_NONE,
                goal_node: NODE_NONE,
                end_node: NODE_NONE,
                budget,
                iterations: 0,
                heap_size: 1,
                nodes: Vec::new(),
                parent_chain: Vec::new(),
                stats,
            };
        }

        self.ensure_cache(w, h);
        let mut nodes = Vec::with_capacity(256);
        let start_node = self.get_or_alloc_node(grid, &mut nodes, start.0, start.1);

        if start == goal {
            return AStarSearchResult {
                reached_goal: true,
                budget_exhausted: false,
                trivial_same_cell: true,
                out_of_bounds: false,
                start_node,
                goal_node: start_node,
                end_node: start_node,
                budget,
                iterations: 0,
                heap_size: 1,
                nodes,
                parent_chain: vec![start_node],
                stats,
            };
        }

        let goal_node = self.get_or_alloc_node(grid, &mut nodes, goal.0, goal.1);
        let dx0 = start.0.wrapping_sub(goal.0);
        let dy0 = start.1.wrapping_sub(goal.1);
        let mut best_dist_sq = (dx0.wrapping_mul(dx0)).wrapping_add(dy0.wrapping_mul(dy0)) as u32;
        let mut best_node = start_node;

        // 1-based 最小堆（索引 0 为哨兵，对应 FUN_6f0f70e0 预压 1 项）
        let mut heap = Vec::with_capacity(256);
        heap.push(HeapItem {
            f: 0,
            node_idx: NODE_NONE,
            key: 0,
        });

        // FUN_6f0f7170：起节点 h 估值 + 入堆
        stats.start_calls = 1;
        nodes[start_node as usize].h = octile_h(dx0, dy0);
        Self::push_open(&mut nodes, &mut heap, start_node, &mut stats);

        // FUN_6f0f6c20：预算主循环
        stats.loop_calls = 1;
        let mut iterations = 0u32;
        let mut closed_count = 0u32;
        let mut pass_ctx = PassableContext::new(mask_a4);
        let mut found_node: Option<u32> = None;
        let mut budget_exhausted = false;

        // 6f0f7ec0 的节点分配和松弛顺序。
        const NEIGHBORS: [(i32, i32, u32); 8] = [
            (-1, -1, COST_DIAG),
            (0, -1, COST_ORTHO),
            (1, -1, COST_DIAG),
            (-1, 0, COST_ORTHO),
            (1, 0, COST_ORTHO),
            (-1, 1, COST_DIAG),
            (0, 1, COST_ORTHO),
            (1, 1, COST_DIAG),
        ];
        // 采样环的原点偏移、边长及各邻位的清位掩码，依次为
        // 6f0f7ff0/8110/8240/8370（E-0261 out-20261117085621-e0261-b-3le7.json）。
        const RINGS: [(i32, i32, [u32; 8]); 4] = [
            (1, 3, [0x83, 0x02, 0x0e, 0x80, 0x08, 0xe0, 0x20, 0x38]),
            (2, 4, [0xc07, 0x06, 0x3e, 0xc00, 0x30, 0xf80, 0x180, 0x1f0]),
            (
                2,
                5,
                [0xe00f, 0x0e, 0xfe, 0xe000, 0xe0, 0xfe00, 0xe00, 0xfe0],
            ),
            (
                3,
                6,
                [
                    0xf001f, 0x1e, 0x3fe, 0xf0000, 0x3c0, 0xff800, 0x7800, 0x7fc0,
                ],
            ),
        ];
        let (ring_offset, ring_span, clear_masks) =
            RINGS[usize::from(classify_radius_tier(radius_prov))];

        while heap.len() > 1 {
            let cur_iter = iterations;
            iterations = cur_iter.wrapping_add(1);
            if cur_iter >= budget {
                budget_exhausted = true;
                break;
            }
            let item = Self::pop_open(&mut heap);
            let cur_idx = item.node_idx;
            if nodes[cur_idx as usize].key != item.key {
                continue;
            }
            nodes[cur_idx as usize].key = nodes[cur_idx as usize].key.wrapping_add(1);
            nodes[cur_idx as usize].state_0c = NODE_STATE_UNVISITED;
            nodes[cur_idx as usize].aux_10 = NODE_NONE;

            if cur_idx == goal_node {
                found_node = Some(cur_idx);
                break;
            }

            stats.expand_calls = stats.expand_calls.wrapping_add(1);
            let (cx, cy) = (nodes[cur_idx as usize].x, nodes[cur_idx as usize].y);
            let blocked_bits = grid.ring_blocked_mask(
                cx,
                cy,
                ring_offset,
                ring_span,
                &mut pass_ctx,
                &mut stats.cell_passable_calls,
            );

            let mut nbr_ids = [NODE_NONE; 8];
            for (slot, ((ox, oy, _), clear_mask)) in
                NEIGHBORS.into_iter().zip(clear_masks).enumerate()
            {
                if (blocked_bits & clear_mask) == 0 {
                    nbr_ids[slot] = self.get_or_alloc_node(
                        grid,
                        &mut nodes,
                        cx.wrapping_add(ox),
                        cy.wrapping_add(oy),
                    );
                }
            }

            if !pass_ctx.hit_target_cc {
                for (nbr, (_, _, cost)) in nbr_ids.into_iter().zip(NEIGHBORS) {
                    if nbr != NODE_NONE {
                        Self::relax_neighbor(
                            &mut nodes,
                            &mut heap,
                            nbr,
                            cur_idx,
                            cost,
                            goal,
                            &mut best_dist_sq,
                            &mut best_node,
                            &mut stats,
                        );
                    }
                }
            }

            if pass_ctx.hit_target_cc {
                found_node = Some(cur_idx);
                break;
            }

            // FUN_6f0f4350：加入闭表（state_0c < 0xffff_fffe，key++）
            nodes[cur_idx as usize].state_0c = closed_count;
            nodes[cur_idx as usize].key = nodes[cur_idx as usize].key.wrapping_add(1);
            closed_count = closed_count.wrapping_add(1);
        }

        let (reached_goal, end_node) = match found_node {
            Some(id) => (true, id),
            None => (false, best_node),
        };

        let mut parent_chain = Vec::new();
        let mut cur = end_node;
        let mut guard = 0usize;
        while cur != NODE_NONE && guard <= nodes.len() {
            parent_chain.push(cur);
            let par = nodes[cur as usize].parent;
            if par == cur {
                break;
            }
            cur = par;
            guard += 1;
        }

        AStarSearchResult {
            reached_goal,
            budget_exhausted,
            trivial_same_cell: false,
            out_of_bounds: false,
            start_node,
            goal_node,
            end_node,
            budget,
            iterations,
            heap_size: heap.len(),
            nodes,
            parent_chain,
            stats,
        }
    }

    /// 路径构建入口（`FUN_6f0f4860` → `FUN_6f0f4520`）：将 provider 域起终点取整到格，
    /// 运行 A\* 并产出 C24 [`WaypointPath`]（A/B 航点数组）。
    pub fn build_waypoints(
        &mut self,
        grid: &mut PathGrid,
        start_prov: [f32; 2],
        goal_prov: [f32; 2],
        mask_a4: u32,
        budget: u32,
    ) -> (AStarSearchResult, WaypointPath) {
        let start_cell = (start_prov[0].floor() as i32, start_prov[1].floor() as i32);
        let goal_cell = (goal_prov[0].floor() as i32, goal_prov[1].floor() as i32);
        let res = self.search_cells(grid, start_cell, goal_cell, mask_a4, budget);
        let wp = WaypointPath::from_astar_chain(&res, start_prov, goal_prov);
        (res, wp)
    }
}
