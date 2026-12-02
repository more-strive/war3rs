//! 路径层格网、A\* 整数内核与 C24 瞄点接口（E-0250 增补七 事实 AN..AR、落码契约
//! C24..C27；2026-12-01 B8-W 写码窗，纯消费零新 REA job、零 War3.exe 启动）。
//!
//! 汇编权威：`evidence/summaries/e0250h-walk-asm.txt`（`FUN_6f0f7170` / `6f0f6c20` /
//! `6f0f7ec0` / `6f0f7ff0` / `6f0f5460` / `6f0f6cc0` / `6f0f4390` / `6f0f4250` /
//! `6f0f5100` / `6f0f4520`）与 `evidence/summaries/e0250i-pathev-asm.txt`；
//! 真字节验收向量：`evidence/summaries/e0250i-pathev-emu.txt`（直行 17 / 绕障 23 /
//! 穿障 17 三场景父链与 octile 钉值）。
//!
//! # 模块划分
//!
//! - 本文件：
//!   - **C25 格网与单格通行**：[`PathGrid`]（默认 768×384，4 字节/格，低 24 位覆盖链表头
//!     `0xffffff`=空，高字节标签 `0x01`/`0x02`）与 [`PathGrid::cell_passable`]（`FUN_6f0f5100`）；
//!   - **C26 A\* 四体整数内核**：[`octile_h`]（`FUN_6f0f7170` 正交 15 / 对角 21）、
//!     [`AStarNode`]（36 字节等价结构）、[`Pathfinder`]（1-based `f=g+h` 最小堆扩展与松弛、
//!     预算 `[pf+0x68]` 截断回退最佳节点）；
//!   - **C24 瞄点来源接口**：[`WaypointPath`]（A/B 航点数组，`FUN_6f0f4520` 格心 `+0.5`
//!     与起终点替换），供 [`super::motion_walk`] 消费。
//! - [`ctx`]（公开重导出到本模块根）：
//!   - **C27 上下文初值与重算节流**：[`LrPathContext`]、[`CPoPosResetState`]、
//!     [`MoveTypeDispatchTable`]、[`RecalcThrottle`]；
//!   - **放置链单位支**：[`PlacementDeferredEntry`]、[`PlacementDeferredRing`]、
//!     [`placement_distance_predicate_b550`] 与显式 `Unsupported` 接口（搜索核
//!     `FUN_6f0f6940` 与足迹 `[rec+0xcc]` 留待 C28..C32 消费窗）。

use super::softfloat::{soft_add, soft_mul, soft_sqrt, soft_sub};

pub mod ctx;
pub mod place_search;

pub use ctx::{
    classify_radius_tier, collision_to_radius90, movetp_mapping, path_block_mask_field,
    placement_distance_predicate_b550, try_footprint_lookup, try_unit_placement_search,
    CPoPosResetState, LrPathContext, MoveTypeDispatchEntry, MoveTypeDispatchTable,
    MoveTypeSubScheduler, PlacementDeferredEntry, PlacementDeferredRing, RecalcThrottle,
    CLRPATH_CLUSTER_FLAG_OR, CLRPATH_RESET_A_INDEX_74, CLRPATH_RESET_B_INDEX_78,
    CLRPATH_RESET_CAP_48, CLRPATH_RESET_CAP_68, CLRPATH_RESET_FLAGS_88, CLRPATH_RESET_WORD_84_INIT,
    CLRPATH_RESET_WORD_84_LAZY, CPOPOS_SENTINEL, CPOPOS_SENTINEL_BITS, DEFAULT_THROTTLE_INTERVALS,
    FN_CLRPATH_RESET, FN_CPOPOS_RESET, FN_DISPATCH_GATE, FN_PATH_FINISH, FN_PLACE_PREDICATE,
    FN_PLACE_RING_SEARCH, FN_PLACE_UNIT_BRANCH, FN_RECALC_THROTTLE, FN_SET_SEARCH_CONTEXT,
    MOVE_TYPE_DISPATCH_COUNT, MOVE_TYPE_ENTRY_SIZE, PLACE_DEFERRED_ENTRY_SIZE, SUB_SCHEDULER_SIZE,
    VA_FOOTPRINT_REGISTRY, VA_MOVE_TYPE_DISPATCH_TABLE, VA_PLACE_RING_BASE, VA_PLACE_RING_COUNT,
    VA_RECALC_THROTTLE_TABLE,
};
pub use place_search::{deferred_ring_search, nonunit_search, ring_search, slot_cat, RingRect};

// ===== VA 与常量锚（C25 / C26） =====

/// 路径构建入口（直达判定→A\*→回退）。
pub const FN_ASTAR_BUILD: u32 = 0x6f0f_4860;
/// 搜索初始化／同格平凡可达判定。
pub const FN_ASTAR_INIT: u32 = 0x6f0f_74b0;
/// A\* 起始（`octile_h` 估值＋起节点入堆→尾跳主循环）。
pub const FN_ASTAR_START: u32 = 0x6f0f_7170;
/// A\* 主循环（预算 `[pf+0x68]`）。
pub const FN_ASTAR_LOOP: u32 = 0x6f0f_6c20;
/// 8 邻域扩展。
pub const FN_ASTAR_EXPAND: u32 = 0x6f0f_7ec0;
/// 8 邻域探测（`slot_cat == 0`）。
pub const FN_ASTAR_NEIGHBORS_0: u32 = 0x6f0f_7ff0;
/// 单邻松弛。
pub const FN_ASTAR_RELAX: u32 = 0x6f0f_6cc0;
/// 开表入堆（`f = g + h`）。
pub const FN_ASTAR_PUSH_OPEN: u32 = 0x6f0f_4390;
/// 格→节点号缓存分配（搜索序号 `[pf+0x20]`）。
pub const FN_ASTAR_CELL_NODE: u32 = 0x6f0f_4250;
/// 路径压入（沿父链写格心 `+0.5` 并替换起终点）。
pub const FN_ASTAR_EMIT_PATH: u32 = 0x6f0f_4520;
/// 单格通行测试（高字节掩码→低 24 位覆盖链）。
pub const FN_CELL_PASSABLE: u32 = 0x6f0f_5100;
/// 环 8 邻位采样。
pub const FN_RING8_SAMPLE: u32 = 0x6f0f_5460;

/// 路径器默认网格尺寸（`[grid+0x3c] = 768`、`[grid+0x40] = 384`）。
pub const DEFAULT_GRID_WIDTH: u32 = 768;
pub const DEFAULT_GRID_HEIGHT: u32 = 384;

/// 空可走格值（高字节 0、低 24 位覆盖链空哨兵 `0xffffff`）。
pub const CELL_EMPTY_WALKABLE: u32 = 0x00ff_ffff;
/// 覆盖链空表头／表尾哨兵（24 位全 1）。
pub const CELL_OVERLAY_EMPTY: u32 = 0x00ff_ffff;
/// 格值高字节标签掩码。
pub const CELL_TAG_MASK: u32 = 0xff00_0000;
/// 覆盖项高字节标签：对象登记（`0x01`）。
pub const CELL_TAG_OBJECT: u32 = 0x0100_0000;
/// 覆盖项高字节标签：搜索缓存项（`0x02`）。
pub const CELL_TAG_SEARCH_CACHE: u32 = 0x0200_0000;

/// 正交边权 `0x0f = 15`。
pub const COST_ORTHO: u32 = 15;
/// 对角边权 `0x15 = 21`。
pub const COST_DIAG: u32 = 21;
/// 缺省搜索预算（`word[C+0x84] & 0xffff = 0x02bc = 700`）。
pub const DEFAULT_SEARCH_BUDGET: u32 = 0x02bc;
/// 单次搜索节点池上限（`FUN_6f0f4250`: `cmp edi, 0x8000`）。
pub const MAX_ASTAR_NODES: usize = 0x8000;

/// 无节点／父指针空哨兵（`-1`）。
pub const NODE_NONE: u32 = u32::MAX;
/// 节点状态：未访问（`0xffff_ffff`）。
pub const NODE_STATE_UNVISITED: u32 = u32::MAX;
/// 节点状态：在开表堆中（`0xffff_fffe`）。
pub const NODE_STATE_OPEN: u32 = 0xffff_fffe;

// ===== C25: 格对象与单格通行（FUN_6f0f5100） =====

/// 覆盖链 8 字节节点（`[grid+0x78] + idx*8`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayEntry {
    /// 高字节＝标签（`0x01` 对象 / `0x02` 搜索缓存），低 24 位＝下一项下标（`0xffffff`＝尾）。
    pub word0: u32,
    /// `+0x04` 载荷：`tag==0x01` 为对象表下标；`tag==0x02` 为 `(node_idx << 16) | gen`。
    pub payload: u32,
}

impl OverlayEntry {
    pub const fn tag(self) -> u32 {
        self.word0 & CELL_TAG_MASK
    }

    pub const fn next_idx(self) -> u32 {
        self.word0 & CELL_OVERLAY_EMPTY
    }
}

/// 覆盖链上挂接的对象记录（`FUN_6f0f5100` 读取 `+0x34/+0x37/+0x38/+0x40`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayObject {
    /// `[obj+0x34]` 自身占格阻挡掩码（低 24 位与 `[pf+0xa4]` 按位与）。
    pub mask_34: u32,
    /// `[obj+0x37]` 字节旗（bit0 为 1 才参与碰撞测试）。
    pub byte_37: u8,
    /// `[obj+0x38]` 去重访问戳（`u32::MAX`＝无效/忽略）。
    pub stamp_38: u32,
    /// `[obj+0x40]` 忽略/特殊状态旗（`& 0x8fffffff != 0` 跳过；`d4==0 && & 0x60000000 != 0` 跳过）。
    pub flags_40: u32,
}

/// 单格通行测试上下文（镜像路径器 `pf` 的 `+0xa4/+0xa8/+0xcc/+0xd0/+0xd4`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PassableContext {
    /// `[pf+0xa4]` 查询阻挡掩码（高字节比格值高字节，低 24 位比对象 `[obj+0x34]`）。
    pub mask_a4: u32,
    /// `[pf+0xa8]` 目标对象下标（命中时置 `hit_target_cc`）。
    pub target_obj_a8: Option<usize>,
    /// `[pf+0xd4]` 放置模式旗（`0`＝寻路模式，`1`＝放置检查模式）。
    pub flag_d4: u32,
    /// `[pf+0xcc]` 命中目标对象标记。
    pub hit_target_cc: bool,
    /// `[pf+0xd0]` 最近一次阻挡标记。
    pub blocked_flag_d0: bool,
}

impl PassableContext {
    pub const fn new(mask_a4: u32) -> Self {
        Self {
            mask_a4,
            target_obj_a8: None,
            flag_d4: 0,
            hit_target_cc: false,
            blocked_flag_d0: false,
        }
    }
}

/// 路径器格对象（`[pf+0x1c]`：默认 768×384，4 字节/格，行主序 `y * width + x`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathGrid {
    width: u32,
    height: u32,
    cells: Vec<u32>,
    overlays: Vec<OverlayEntry>,
    objects: Vec<OverlayObject>,
    visit_stamp_b4: u32,
}

impl PathGrid {
    /// 创建指定尺寸的全空可走网格（每格 `0x00ff_ffff`）。
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            cells: vec![CELL_EMPTY_WALKABLE; len],
            overlays: Vec::new(),
            objects: Vec::new(),
            visit_stamp_b4: 0,
        }
    }

    /// 创建引擎默认尺寸 768×384 网格（`e0250i-pathev-emu.txt` 实测 `+0x3c=768, +0x40=384`）。
    pub fn new_default() -> Self {
        Self::new(DEFAULT_GRID_WIDTH, DEFAULT_GRID_HEIGHT)
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    fn cell_index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }
        let ux = x as u32;
        let uy = y as u32;
        if ux >= self.width || uy >= self.height {
            return None;
        }
        Some((uy as usize) * (self.width as usize) + (ux as usize))
    }

    pub fn get_cell(&self, x: u32, y: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.cells[(y as usize) * (self.width as usize) + (x as usize)])
    }

    pub fn set_cell(&mut self, x: u32, y: u32, value: u32) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        self.cells[idx] = value;
        true
    }

    /// 按 `probe_e0250i_pathev_emu.py` 口径写高字节不可走墙格（`0x01ff_ffff`）。
    pub fn set_high_tag_blocked(&mut self, x: u32, y: u32) -> bool {
        self.set_cell(x, y, CELL_TAG_OBJECT | CELL_OVERLAY_EMPTY)
    }

    /// 登记一个覆盖对象，返回对象表下标（供 `push_overlay_entry(..., CELL_TAG_OBJECT, id)` 使用）。
    pub fn register_overlay_object(&mut self, obj: OverlayObject) -> usize {
        let idx = self.objects.len();
        self.objects.push(obj);
        idx
    }

    /// 在指定格低 24 位覆盖链表头插入一项（保持格高字节不变）。
    pub fn push_overlay_entry(&mut self, x: u32, y: u32, tag: u32, payload: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let entry_idx = u32::try_from(self.overlays.len()).ok()?;
        if entry_idx >= CELL_OVERLAY_EMPTY {
            return None;
        }
        let ci = (y as usize) * (self.width as usize) + (x as usize);
        let old_cell = self.cells[ci];
        let old_head = old_cell & CELL_OVERLAY_EMPTY;
        self.overlays.push(OverlayEntry {
            word0: (tag & CELL_TAG_MASK) | old_head,
            payload,
        });
        self.cells[ci] = (old_cell & CELL_TAG_MASK) | entry_idx;
        Some(entry_idx)
    }

    /// 单格通行测试 `FUN_6f0f5100`（`e0250h-walk-asm.txt` 行 9728..9818 逐指令转录）。
    pub fn cell_passable(&mut self, x: i32, y: i32, ctx: &mut PassableContext) -> bool {
        let Some(ci) = self.cell_index(x, y) else {
            ctx.blocked_flag_d0 = true;
            return false;
        };
        let cell = self.cells[ci];
        if ((cell & ctx.mask_a4) & CELL_TAG_MASK) != 0 {
            ctx.blocked_flag_d0 = true;
            return false;
        }
        let mut cur = cell & CELL_OVERLAY_EMPTY;
        if cur == CELL_OVERLAY_EMPTY {
            return true;
        }
        self.visit_stamp_b4 = self.visit_stamp_b4.wrapping_add(1);
        let stamp = self.visit_stamp_b4;
        let mut guard = 0usize;
        while cur != CELL_OVERLAY_EMPTY && guard <= self.overlays.len() {
            guard += 1;
            let Some(&entry) = self.overlays.get(cur as usize) else {
                break;
            };
            let tag = entry.tag();
            let next = entry.next_idx();
            if tag != CELL_TAG_SEARCH_CACHE {
                let obj_idx = entry.payload as usize;
                if let Some(obj) = self.objects.get_mut(obj_idx) {
                    if obj.stamp_38 != u32::MAX && (obj.byte_37 & 1) != 0 && obj.stamp_38 != stamp {
                        obj.stamp_38 = stamp;
                        if tag == CELL_TAG_OBJECT {
                            if ctx.target_obj_a8 == Some(obj_idx) {
                                ctx.hit_target_cc = true;
                            }
                            let skip_flags = (obj.flags_40 & 0x8fff_ffff) != 0
                                || (ctx.flag_d4 == 0 && (obj.flags_40 & 0x6000_0000) != 0);
                            if !skip_flags && ((obj.mask_34 & ctx.mask_a4) & 0x00ff_ffff) != 0 {
                                ctx.blocked_flag_d0 = true;
                                return false;
                            }
                        }
                    }
                }
            }
            cur = next;
        }
        true
    }

    /// 显式覆盖链检查接口（C25）：高字节命中即阻、低 24 位 `== 0xffffff` 放行，
    /// 否则把非空覆盖链表头下标交给调用方 `overlay_blocks` 裁决（返回 `true`＝阻挡）。
    pub fn cell_passable_with_overlay_hook<F>(
        &self,
        x: i32,
        y: i32,
        mask_a4: u32,
        mut overlay_blocks: F,
    ) -> bool
    where
        F: FnMut(u32) -> bool,
    {
        let Some(ci) = self.cell_index(x, y) else {
            return false;
        };
        let cell = self.cells[ci];
        if ((cell & mask_a4) & CELL_TAG_MASK) != 0 {
            return false;
        }
        let head = cell & CELL_OVERLAY_EMPTY;
        if head == CELL_OVERLAY_EMPTY {
            return true;
        }
        !overlay_blocks(head)
    }

    /// 环 8 邻位采样 `FUN_6f0f5460(x, y, radius=1, span=3)`：返回 8 位阻挡位图
    /// （位置 1＝阻挡）：
    /// - bit0: `(x-1, y-1)`，bit1: `(x, y-1)`，bit2: `(x+1, y-1)`
    /// - bit3: `(x+1, y)`，  bit4: `(x+1, y+1)`
    /// - bit5: `(x, y+1)`，  bit6: `(x-1, y+1)`，bit7: `(x-1, y)`
    pub fn ring8_blocked_mask(
        &mut self,
        x: i32,
        y: i32,
        ctx: &mut PassableContext,
        passable_calls: &mut u32,
    ) -> u8 {
        const RING_OFFSETS: [(i32, i32); 8] = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
        ];
        let mut mask = 0u8;
        for (bit, &(ox, oy)) in RING_OFFSETS.iter().enumerate() {
            *passable_calls = passable_calls.wrapping_add(1);
            if !self.cell_passable(x.wrapping_add(ox), y.wrapping_add(oy), ctx) {
                mask |= 1u8 << bit;
            }
        }
        mask
    }
}

// ===== C26: A* 四体整数内核 =====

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
    /// `FUN_6f0f7ff0` → `FUN_6f0f6cc0` → `FUN_6f0f4390` 在 `grid` 上执行完整整数 A\*。
    pub fn search_cells(
        &mut self,
        grid: &mut PathGrid,
        start: (i32, i32),
        goal: (i32, i32),
        mask_a4: u32,
        budget: u32,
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

        // `FUN_6f0f7ff0` + `FUN_6f0f7ec0` 8 邻顺序与禁切角位掩码、边权
        const NEIGHBOR_SPECS: [(i32, i32, u8, u32); 8] = [
            (-1, -1, 0x83, COST_DIAG),
            (0, -1, 0x02, COST_ORTHO),
            (1, -1, 0x0e, COST_DIAG),
            (-1, 0, 0x80, COST_ORTHO),
            (1, 0, 0x08, COST_ORTHO),
            (-1, 1, 0xe0, COST_DIAG),
            (0, 1, 0x20, COST_ORTHO),
            (1, 1, 0x38, COST_DIAG),
        ];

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

            // FUN_6f0f7ec0 → FUN_6f0f7ff0（slot_cat == 0）
            stats.expand_calls = stats.expand_calls.wrapping_add(1);
            let (cx, cy) = (nodes[cur_idx as usize].x, nodes[cur_idx as usize].y);
            let blocked_bits =
                grid.ring8_blocked_mask(cx, cy, &mut pass_ctx, &mut stats.cell_passable_calls);

            let mut nbr_ids = [NODE_NONE; 8];
            for (slot, &(ox, oy, req_clear_mask, _cost)) in NEIGHBOR_SPECS.iter().enumerate() {
                if (blocked_bits & req_clear_mask) == 0 {
                    nbr_ids[slot] = self.get_or_alloc_node(
                        grid,
                        &mut nodes,
                        cx.wrapping_add(ox),
                        cy.wrapping_add(oy),
                    );
                }
            }

            if !pass_ctx.hit_target_cc {
                for (slot, &(_, _, _, cost)) in NEIGHBOR_SPECS.iter().enumerate() {
                    let nbr = nbr_ids[slot];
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

// ===== C24: 路径层输出 A/B 航点数组与瞄点来源接口 =====

/// 路径层输出的 A/B 航点数组（`CLrPath` `[C+0x34..+0x78]` 抽象承载，provider 域）。
///
/// 按 `FUN_6f0f4520` 压入序：`waypoints_a` 逆序存储（`A[0]`＝终格/终点，
/// `A[len-1]`＝起格/起点），推进时 `index_a` 从靠近起点端向 `0`（终点）递减。
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointPath {
    /// `[C+0x34]` 航点数组 A（`[C+0x40]` 步 8，`[C+0x50]` 计数）。
    pub waypoints_a: Vec<[f32; 2]>,
    /// `[C+0x74]` 数组 A 当前下标（`None` 对应引擎 `0xffff_ffff`）。
    pub index_a: Option<usize>,
    /// `[C+0x54]` 前视缓冲 B（`[C+0x70]` 计数）。
    pub waypoints_b: Vec<[f32; 2]>,
    /// `[C+0x78]` 数组 B 当前下标（`None` 对应引擎 `0xffff_ffff`）。
    pub index_b: Option<usize>,
}

impl Default for WaypointPath {
    fn default() -> Self {
        Self::new_empty()
    }
}

impl WaypointPath {
    pub const fn new_empty() -> Self {
        Self {
            waypoints_a: Vec::new(),
            index_a: None,
            waypoints_b: Vec::new(),
            index_b: None,
        }
    }

    /// 退化/未装网格回退：A 空、B 仅含下单目标 1 项（对齐 `e0250i-pathev-emu.txt`
    /// 直行退化态 `A 计数=0 / B 计数=1 / A 索引=0xffffffff`）。
    pub fn from_goal_fallback(goal_prov: [f32; 2]) -> Self {
        Self {
            waypoints_a: Vec::new(),
            index_a: None,
            waypoints_b: vec![goal_prov],
            index_b: Some(0),
        }
    }

    /// 由 A\* 父链构造 A/B 航点数组（镜像 `FUN_6f0f4520` 格心 `+0.5` 与首末精确点替换）。
    ///
    /// 预算耗尽回退注记：`FUN_6f0f4860` (`0x6f0f4902..0x6f0f4930`) 在最佳节点
    /// `[pf+0x9c] != start` 时以最佳节点格心作终点对 `best_node` 调 `FUN_6f0f4520`
    /// 沿父链压入多点（增补六 事实AI 简述「取最佳节点格心再压入」对应此调用形）；
    /// 该回退支尚无 `uc_emu32` 真字节验收向量（登记为未决项）。
    pub fn from_astar_chain(
        result: &AStarSearchResult,
        start_prov: [f32; 2],
        goal_prov: [f32; 2],
    ) -> Self {
        if result.parent_chain.is_empty() || result.trivial_same_cell || result.out_of_bounds {
            return Self::from_goal_fallback(goal_prov);
        }
        let mut a: Vec<[f32; 2]> = result
            .parent_chain
            .iter()
            .map(|&idx| {
                let n = &result.nodes[idx as usize];
                [soft_add(n.x as f32, 0.5), soft_add(n.y as f32, 0.5)]
            })
            .collect();

        // FUN_6f0f4520: 末元素替换为精确起点；若首元素与终点同格则替换为精确终点
        if let Some(last) = a.last_mut() {
            *last = start_prov;
        }
        if let Some(first) = a.first_mut() {
            let gx = goal_prov[0].floor() as i32;
            let gy = goal_prov[1].floor() as i32;
            let fx = first[0].floor() as i32;
            let fy = first[1].floor() as i32;
            if fx == gx && fy == gy {
                *first = goal_prov;
            }
        }

        // 若链长 > 1，起始瞄点跳过起点自身，指向首个前进格 `len - 2`
        let start_idx = if a.len() >= 2 { a.len() - 2 } else { 0 };
        let b_goal = a[0];
        Self {
            waypoints_a: a,
            index_a: Some(start_idx),
            waypoints_b: vec![b_goal],
            index_b: Some(0),
        }
    }

    pub fn a_count(&self) -> usize {
        self.waypoints_a.len()
    }

    pub fn b_count(&self) -> usize {
        self.waypoints_b.len()
    }

    pub fn a_index_raw(&self) -> u32 {
        self.index_a.map_or(u32::MAX, |i| i as u32)
    }

    pub fn b_index_raw(&self) -> u32 {
        self.index_b.map_or(u32::MAX, |i| i as u32)
    }

    /// 取当前生效瞄点（优先数组 A 当前航点，空时回退前视缓冲 B）。
    pub fn current_aim(&self) -> Option<[f32; 2]> {
        if let Some(i) = self.index_a {
            if let Some(&pt) = self.waypoints_a.get(i) {
                return Some(pt);
            }
        }
        if let Some(i) = self.index_b {
            if let Some(&pt) = self.waypoints_b.get(i) {
                return Some(pt);
            }
        }
        None
    }

    /// 按当前位置推进航点下标（靠近中间航点时向 `index = 0` 切换下一航点），返回当前瞄点。
    ///
    /// **工程承载（非引擎值）**：引擎航点推进判定体 `FUN_6f112230`→`FUN_6f1123b0`→
    /// `FUN_6f1137c0`/`FUN_6f112890` 汇编在库但尚未立成契约与向量；本方法以调用方
    /// 显式给定的 `reach_radius` 做欧氏距离切换仅作 C24 接口的工程承载，已登记未决。
    pub fn advance_for_position(
        &mut self,
        pos_prov: [f32; 2],
        reach_radius: f32,
    ) -> Option<[f32; 2]> {
        while let Some(i) = self.index_a {
            if i == 0 {
                break;
            }
            let wp = self.waypoints_a[i];
            let dx = soft_sub(wp[0], pos_prov[0]);
            let dy = soft_sub(wp[1], pos_prov[1]);
            let dist = soft_sqrt(soft_add(soft_mul(dx, dx), soft_mul(dy, dy)));
            if dist <= reach_radius {
                self.index_a = Some(i - 1);
            } else {
                break;
            }
        }
        self.current_aim()
    }
}
