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

// ── 子模块注记：C25 格对象、C26 A* 内核与 C24 航点输出各自成文件；VA 与常量锚留根 ──
mod astar;
mod grid;
mod waypoint;

pub use astar::*;
pub use grid::*;
pub use waypoint::*;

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
