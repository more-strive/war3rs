//! 寻路上下文初值、重算节流与放置链单位支接口（E-0250 增补七 事实 AN/AQ/AR、
//! 落码契约 C27；2026-12-01 B8-W 写码窗，纯消费零新取证）。
//!
//! 本子模块承载：
//! - **CLrPath 复位初值**（`FUN_6f1127b0`）：`mask_9c=0`、`radius_b4=0.0`、
//!   `flags_88=0x200000`、`a_index_74=b_index_78=-1`、`word_84=0x019002bc`
//!   （懒建路径后 `0x138802bc`，低 16 位 `0x02bc=700`＝A\* 预算 `[pf+0x68]`）。
//!   注：R42 增补八勘正候选 38/39 确证 `[C+0x9c]` 语义为通行阻挡掩码、`[C+0xb4]`
//!   与 `[P+0x90]` 为 provider 域碰撞半径；本模块采用已核实的语义命名，复位数值与
//!   `FUN_6f1127b0` 汇编逐字一致。
//! - **CPoPos 哨兵**（`FUN_6f10b490`）：`[P+0x78/+0x7c] = -128000.5`（位型
//!   `0xc7fa0040`）。
//! - **移动类型调度表**（`0x6fbc5ff8`，16 项 × `0x70`，每项 4 子调度器 × `0x1c`）：
//!   按 C27 保持静态零表初值（禁止用真图运行期猜测值填充；R42 增补八 C32 静态四档
//!   常量的产品消费留待后续 C28..C32 消费窗），并转录 `FUN_6f114a60` 并发门。
//! - **重算节流**（`FUN_6f115060`）：每槽记录上次时刻 `[C+slot*4+0x7c]` 与间隔表
//!   `0x6f9612ec`（`.rdata` 常量 `[10, 10, 64, 32]`）。
//! - **放置链单位支**（`FUN_6f11b410` / `FUN_6f11b550`）：仅落已证 `0x2c` 字节
//!   延迟条目记录环（`[0x6fbc6740]` / `0x6fbc6850`）与距离谓词 `FUN_6f11b550`；
//!   搜索核 `FUN_6f0f6940` 与足迹数据 `[rec+0xcc]` 保持显式 `Unsupported` 不猜
//!   （R42 增补八 C28/C29 消费留待后续消费窗）。

use super::super::softfloat::soft_mul;

// ===== VA 与常量锚（E-0250 增补七 事实 AN/AQ/AR） =====

/// `CLrPath::vt+0x0c` 复位（`e0250i-pathev-asm.txt`）。
pub const FN_CLRPATH_RESET: u32 = 0x6f11_27b0;
/// `CPoPos` 基类复位（写 `[P+0x78/+0x7c] = -128000.5`）。
pub const FN_CPOPOS_RESET: u32 = 0x6f10_b490;
/// 搜索上下文全局设置（写 `0x6fbc5fe8/5fec/5ff0/5ff4`）。
pub const FN_SET_SEARCH_CONTEXT: u32 = 0x6f11_4c20;
/// 路径层收尾／周期重算尾站。
pub const FN_PATH_FINISH: u32 = 0x6f11_3870;
/// 搜索调度表并发门（每移动类型并发额度）。
pub const FN_DISPATCH_GATE: u32 = 0x6f11_4a60;
/// 重算节流（间隔表 `0x6f9612ec`）。
pub const FN_RECALC_THROTTLE: u32 = 0x6f11_5060;
/// 放置链单位支：构造 `0x2c` 延迟条目并尾调搜索核。
pub const FN_PLACE_UNIT_BRANCH: u32 = 0x6f11_b410;
/// 放置链单位支延迟条目距离谓词（`FUN_6f10f060` 距离 ≤ `[entry+8]`）。
pub const FN_PLACE_PREDICATE: u32 = 0x6f11_b550;
/// 放置链环形回退搜索核（本刀保持 `Unsupported`，留待 C28 消费窗）。
pub const FN_PLACE_RING_SEARCH: u32 = 0x6f0f_6940;
/// 移动类型调度表基址（16 × `0x70`）。
pub const VA_MOVE_TYPE_DISPATCH_TABLE: u32 = 0x6fbc_5ff8;
/// 重算节流间隔表地址（`.rdata` 4×u32：`[10, 10, 64, 32]`）。
pub const VA_RECALC_THROTTLE_TABLE: u32 = 0x6f96_12ec;
/// 放置链延迟条目环计数地址。
pub const VA_PLACE_RING_COUNT: u32 = 0x6fbc_6740;
/// 放置链延迟条目环基址（步长 `0x2c`）。
pub const VA_PLACE_RING_BASE: u32 = 0x6fbc_6850;
/// 足迹数据注册表对象地址（`'pPathingFootprint'` → `[rec+0xcc]`）。
pub const VA_FOOTPRINT_REGISTRY: u32 = 0x6fbe_6114;

/// `CLrPath` 复位初值：`[C+0x88]` 旗字。
pub const CLRPATH_RESET_FLAGS_88: u32 = 0x0020_0000;
/// `CPrCluster` 构造后对 `[C+0x88]` 置位（`FUN_6f115f90`：`or [eax+0x88], 0x400000`）。
pub const CLRPATH_CLUSTER_FLAG_OR: u32 = 0x0040_0000;
/// `CLrPath` 复位初值：A 航点下标 `[C+0x74]`（`-1`＝空）。
pub const CLRPATH_RESET_A_INDEX_74: u32 = u32::MAX;
/// `CLrPath` 复位初值：B 航点下标 `[C+0x78]`（`-1`＝空）。
pub const CLRPATH_RESET_B_INDEX_78: u32 = u32::MAX;
/// `CLrPath` 复位初值：`[C+0x84]`（高 16 位 `0x0190=400`，低 16 位 `0x02bc=700` 预算）。
pub const CLRPATH_RESET_WORD_84_INIT: u32 = 0x0190_02bc;
/// `CLrPath` 懒建路径后 `[C+0x84]`（高 16 位 `0x1388=5000`，低 16 位 `0x02bc=700` 预算）。
pub const CLRPATH_RESET_WORD_84_LAZY: u32 = 0x1388_02bc;
/// `CLrPath` 复位初值：`[C+0x48]` / `[C+0x68]` 容量字段。
pub const CLRPATH_RESET_CAP_48: u32 = 0x80;
pub const CLRPATH_RESET_CAP_68: u32 = 0x80;

/// `CPoPos` 基类复位哨兵值（`[0x6fb66dec]` = `-128000.5`，按值定义、位型由测试断言）。
pub const CPOPOS_SENTINEL: f32 = -128_000.5;
/// `CPoPos` 哨兵 IEEE-754 位型锚（供测试断言）。
pub const CPOPOS_SENTINEL_BITS: u32 = 0xc7fa_0040;

/// 移动类型调度表条目数（16 项）。
pub const MOVE_TYPE_DISPATCH_COUNT: usize = 16;
/// 每条移动类型调度表项字节大小（`0x70` = 4 × `0x1c`）。
pub const MOVE_TYPE_ENTRY_SIZE: usize = 0x70;
/// 每个子调度器字节大小（`0x1c`）。
pub const SUB_SCHEDULER_SIZE: usize = 0x1c;
/// 放置链延迟条目字节大小（`0x2c`）。
pub const PLACE_DEFERRED_ENTRY_SIZE: usize = 0x2c;

/// 间隔表 `0x6f9612ec` 静态只读常量（4 槽；R42 事实 AW 核定 `.rdata` 字节）。
pub const DEFAULT_THROTTLE_INTERVALS: [u32; 4] = [10, 10, 64, 32];

/// 模式字四档阈值（`0x6fb593f0 = 0.5`、`0x6fbb81d8 = 1.0`、`0x6fb59418 = 1.5`）。
const MODE_THRESH_0: f32 = 0.5;
const MODE_THRESH_1: f32 = 1.0;
const MODE_THRESH_2: f32 = 1.5;

/// 模式字/碰撞档四分（`FUN_6f114c20` / `FUN_6f113870` / `FUN_6f11b410` 同式）：
/// `v < 0.5 -> 0`、`[0.5, 1.0) -> 1`、`[1.0, 1.5) -> 2`、`>= 1.5 -> 3`。
pub fn classify_radius_tier(val: f32) -> u16 {
    // 严格按 asm `comiss thresh, xmm1; jbe`：NaN 落入最后分支返回 3。
    if MODE_THRESH_0 > val {
        0
    } else if MODE_THRESH_1 > val {
        1
    } else if MODE_THRESH_2 > val {
        2
    } else {
        3
    }
}

// ===== C27: CLrPath 复位初值上下文 =====

/// `CLrPath` 静态复位上下文（`FUN_6f1127b0` 逐字段转录）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LrPathContext {
    /// `[C+0x48]` 数组 A 初始容量（复位 `0x80`）。
    pub cap_48: u32,
    /// `[C+0x68]` 数组 B 初始容量（复位 `0x80`）。
    pub cap_68: u32,
    /// `[C+0x74]` 数组 A 当前下标（复位 `0xffff_ffff`）。
    pub a_index_74: u32,
    /// `[C+0x78]` 数组 B 当前下标（复位 `0xffff_ffff`）。
    pub b_index_78: u32,
    /// `[C+0x7c]` 槽 0 节流时间戳（复位 `0`）。
    pub throttle_7c: u32,
    /// `[C+0x80]` 槽 1 节流时间戳／状态（复位 `0`）。
    pub throttle_80: u32,
    /// `[C+0x84]` 打包字：低 16 位＝A\* 预算 `[pf+0x68]`（`0x02bc=700`），高 16 位＝距离阈（复位 `0x0190`，懒建 `0x1388`）。
    pub word_84: u32,
    /// `[C+0x88]` 路径旗字（复位 `0x0020_0000`；簇建 `|= 0x0040_0000`）。
    pub flags_88: u32,
    /// `[C+0x9c]` 复位 `0`（R42 勘正 39：通行阻挡掩码；增补七暂记为预算）。
    pub mask_9c: u32,
    /// `[C+0xb4]` 复位 `0.0`（R42 勘正 38：provider 域碰撞半径；增补七暂记为通行掩码）。
    pub radius_b4: f32,
}

impl Default for LrPathContext {
    fn default() -> Self {
        Self::reset_27b0()
    }
}

impl LrPathContext {
    /// `FUN_6f1127b0` 复位初值。
    pub const fn reset_27b0() -> Self {
        Self {
            cap_48: CLRPATH_RESET_CAP_48,
            cap_68: CLRPATH_RESET_CAP_68,
            a_index_74: CLRPATH_RESET_A_INDEX_74,
            b_index_78: CLRPATH_RESET_B_INDEX_78,
            throttle_7c: 0,
            throttle_80: 0,
            word_84: CLRPATH_RESET_WORD_84_INIT,
            flags_88: CLRPATH_RESET_FLAGS_88,
            mask_9c: 0,
            radius_b4: 0.0,
        }
    }

    /// 懒建路径后的 `[C+0x84]` 转移（勘正候选 35：`0x019002bc -> 0x138802bc`）。
    pub fn on_lazy_build(&mut self) {
        self.word_84 = CLRPATH_RESET_WORD_84_LAZY;
    }

    /// `CPrCluster::vt+0x0c` (`FUN_6f115f90`) 构造时对 `[C+0x88]` 置位 `0x400000`。
    pub fn on_cluster_attach(&mut self) {
        self.flags_88 |= CLRPATH_CLUSTER_FLAG_OR;
    }

    /// A\* 搜索预算 `[pf+0x68] = word[C+0x84] & 0xffff`（缺省 700）。
    pub const fn search_budget(&self) -> u32 {
        self.word_84 & 0xffff
    }

    /// 高 16 位 `[C+0x86]`（调度档选择比较字）。
    pub const fn word_86(&self) -> u16 {
        (self.word_84 >> 16) as u16
    }

    /// 移动类型表下标 `([C+0x88] >> 16) & 0xf`（范围 `0..16`）。
    pub const fn move_type_index(&self) -> usize {
        ((self.flags_88 >> 16) & 0x0f) as usize
    }

    /// `[0x6fbc5fe8]` 模式字分类（`FUN_6f114c20` / `FUN_6f113870`）。
    pub fn classify_mode_word(&self) -> u16 {
        classify_radius_tier(self.radius_b4)
    }
}

// ===== C27: CPoPos 基类复位哨兵（FUN_6f10b490） =====

/// `CPoPos` 基类复位后的静态字段快照（`FUN_6f10b490`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CPoPosResetState {
    /// `[P+0x78/+0x7c]` 哨兵位置 `[-128000.5, -128000.5]`（`0xc7fa0040`）。
    pub pos: [f32; 2],
    /// `[P+0x80/+0x84]` 初值 `[0.0, 0.0]`。
    pub vel: [f32; 2],
    /// `[P+0x8c]` 初值 `0.0`。
    pub facing: f32,
    /// `[P+0x90]` 初值 `0.0`（provider 域碰撞半径；不填运行期猜测值）。
    pub radius_90: f32,
}

impl CPoPosResetState {
    /// `FUN_6f10b490` 复位通用初值。
    pub const fn reset_b490() -> Self {
        Self {
            pos: [CPOPOS_SENTINEL, CPOPOS_SENTINEL],
            vel: [0.0, 0.0],
            facing: 0.0,
            radius_90: 0.0,
        }
    }
}

// ===== C27: 移动类型调度表（16 × 0x70，静态零表与 FUN_6f114a60 门） =====

/// 单个子调度器（`0x1c` 字节：`+0x00` 距离阈、`+0x02` 周期、`+0x04` 预算上限、
/// `+0x08` 已用、`+0x0c` 倒计时、`+0x10` 等待队列数）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoveTypeSubScheduler {
    pub dist_threshold: u16,
    pub reset_period: u16,
    pub budget_limit: u32,
    pub used: u32,
    pub countdown: u32,
    pub wait_queue_len: u32,
}

impl MoveTypeSubScheduler {
    /// `FUN_6f1146f0` 每帧倒计时：`cd!=0 → cd--`；否则 `used=0, cd=reset_period`。
    pub fn tick_46f0(&mut self) {
        if self.countdown != 0 {
            self.countdown -= 1;
        } else {
            self.used = 0;
            self.countdown = self.reset_period as u32;
        }
    }
}

/// 一条移动类型调度表项（`0x70` 字节＝4 个子调度器：`+0x00/+0x1c/+0x38/+0x54`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoveTypeDispatchEntry {
    pub tiers: [MoveTypeSubScheduler; 4],
}

/// 移动类型调度表 `0x6fbc5ff8`（16 项 × `0x70`）。
///
/// 按增补七 C27 构造静态零表（不填真图运行期猜测值；R42 增补八 C32 的 CRT 四档常量
/// 消费归下一写码窗）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveTypeDispatchTable {
    pub entries: [MoveTypeDispatchEntry; MOVE_TYPE_DISPATCH_COUNT],
}

impl Default for MoveTypeDispatchTable {
    fn default() -> Self {
        Self::new_zeroed()
    }
}

impl MoveTypeDispatchTable {
    /// 盘面/BSS 静态全零表（C27 契约）。
    pub const fn new_zeroed() -> Self {
        const ZERO_SUB: MoveTypeSubScheduler = MoveTypeSubScheduler {
            dist_threshold: 0,
            reset_period: 0,
            budget_limit: 0,
            used: 0,
            countdown: 0,
            wait_queue_len: 0,
        };
        const ZERO_ENTRY: MoveTypeDispatchEntry = MoveTypeDispatchEntry {
            tiers: [ZERO_SUB; 4],
        };
        Self {
            entries: [ZERO_ENTRY; MOVE_TYPE_DISPATCH_COUNT],
        }
    }

    /// `0x6f003470` 静态初始化四档真值 `((5000,3,800),(2000,2,300),(400,2,900),(700,1,1100))`
    /// × 16 项（`(dist_threshold, reset_period, budget_limit)`；动态字段清零）。
    pub const fn static_tiers() -> Self {
        const TIERS: [MoveTypeSubScheduler; 4] = [
            MoveTypeSubScheduler {
                dist_threshold: 5000,
                reset_period: 3,
                budget_limit: 800,
                used: 0,
                countdown: 0,
                wait_queue_len: 0,
            },
            MoveTypeSubScheduler {
                dist_threshold: 2000,
                reset_period: 2,
                budget_limit: 300,
                used: 0,
                countdown: 0,
                wait_queue_len: 0,
            },
            MoveTypeSubScheduler {
                dist_threshold: 400,
                reset_period: 2,
                budget_limit: 900,
                used: 0,
                countdown: 0,
                wait_queue_len: 0,
            },
            MoveTypeSubScheduler {
                dist_threshold: 700,
                reset_period: 1,
                budget_limit: 1100,
                used: 0,
                countdown: 0,
                wait_queue_len: 0,
            },
        ];
        const ENTRY: MoveTypeDispatchEntry = MoveTypeDispatchEntry { tiers: TIERS };
        Self {
            entries: [ENTRY; MOVE_TYPE_DISPATCH_COUNT],
        }
    }

    /// 按 `FUN_6f113380`（`0x6f1133c0..0x6f113401`）选择 `(move_type_idx, tier_idx)`：
    /// - `flags_88 & 0x0200_0000 != 0` → 档 3（`+0x54`）；
    /// - 否则若 `word_86 <= entry.tiers[2].dist_threshold` → 档 2（`+0x38`）；
    /// - 否则若 `flags_88 & 0x0400_0000 != 0` → 档 1（`+0x1c`）；
    /// - 否则 → 档 0（`+0x00`）。
    pub fn select_tier(&self, flags_88: u32, word_86: u16) -> (usize, usize) {
        let m = ((flags_88 >> 16) & 0x0f) as usize;
        let tier = if flags_88 & 0x0200_0000 != 0 {
            3
        } else if word_86 <= self.entries[m].tiers[2].dist_threshold {
            2
        } else if flags_88 & 0x0400_0000 != 0 {
            1
        } else {
            0
        };
        (m, tier)
    }

    /// 并发门 `FUN_6f114a60`（`e0250i-pathev-asm.txt` 行 1380..1410）：
    /// - `used > budget_limit` → 拒绝（返 `false`）；
    /// - 否则若 `wait_queue_len == 0` → 放行（返 `true`）；
    /// - 否则仅当调用方已在等待队列且位于队首（`in_wait_queue && is_queue_head`）才放行。
    pub fn gate_4a60(
        &self,
        move_type: usize,
        tier: usize,
        in_wait_queue: bool,
        is_queue_head: bool,
    ) -> bool {
        if move_type >= MOVE_TYPE_DISPATCH_COUNT || tier >= 4 {
            return false;
        }
        let sub = &self.entries[move_type].tiers[tier];
        if sub.used > sub.budget_limit {
            return false;
        }
        if sub.wait_queue_len == 0 {
            return true;
        }
        in_wait_queue && is_queue_head
    }
}

// ===== C27: 重算节流（FUN_6f115060） =====

/// 周期重算节流槽（`FUN_6f115060` 逐指令转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecalcThrottle {
    /// 每槽上次通过时刻 `[C + slot*4 + 0x7c]`。
    pub last_tick: [u32; 4],
    /// 每槽最小间隔（表 `0x6f9612ec`）。
    pub intervals: [u32; 4],
}

impl Default for RecalcThrottle {
    fn default() -> Self {
        Self::new(DEFAULT_THROTTLE_INTERVALS)
    }
}

impl RecalcThrottle {
    pub const fn new(intervals: [u32; 4]) -> Self {
        Self {
            last_tick: [0; 4],
            intervals,
        }
    }

    /// 镜像 `FUN_6f115060(slot, now_tick, &out_elapsed)`：
    /// 1. 若 `last_tick[slot] > now_tick`（时钟回拨/初态超前），重写
    ///    `last_tick[slot] = now_tick.wrapping_sub(intervals[slot])`；
    /// 2. `elapsed = now_tick.wrapping_sub(last_tick[slot])`；
    /// 3. 若 `elapsed < intervals[slot]` → 返 `Some((false, elapsed))`；
    /// 4. 否则更新 `last_tick[slot] = now_tick` → 返 `Some((true, elapsed))`。
    pub fn check_and_arm(&mut self, slot: usize, now_tick: u32) -> Option<(bool, u32)> {
        if slot >= 4 {
            return None;
        }
        let interval = self.intervals[slot];
        if self.last_tick[slot] > now_tick {
            self.last_tick[slot] = now_tick.wrapping_sub(interval);
        }
        let elapsed = now_tick.wrapping_sub(self.last_tick[slot]);
        if elapsed < interval {
            Some((false, elapsed))
        } else {
            self.last_tick[slot] = now_tick;
            Some((true, elapsed))
        }
    }
}

// ===== 放置链单位支：0x2c 延迟条目记录环与谓词 FUN_6f11b550 =====

/// 放置链单位支 `0x2c` 字节延迟条目（`FUN_6f11b410` 构造、`FUN_6f11b550` 消费）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacementDeferredEntry {
    /// `+0x00` 查询上下文 B 句柄标记（`FUN_6f107730(mgr)`）。
    pub ctx_b_tag: u32,
    /// `+0x04` 缩放因子 `[ctxB+0x1c][+0x68]`。
    pub ctx_b_scale_68: f32,
    /// `+0x08` 网格距离上限阈值（`seed / a5`；`u32::MAX` 表示不启用距离谓词）。
    pub max_grid_dist: u32,
    /// `+0x0c` 透传参数 `a6`。
    pub arg_a6: u32,
    /// `+0x10` 档位右移 1 位（`classify_radius_tier(radius) >> 1`）。
    pub mode_shr1: u32,
    /// `+0x14` 透传参数 `a4`。
    pub arg_a4: u32,
    /// `+0x18/+0x1c` 缩放后源点（`soft_mul(origin, ctx_b_scale_68)`）。
    pub scaled_origin: [f32; 2],
    /// `+0x20` 谓词 VA（`seed != -1` 时为 `FN_PLACE_PREDICATE` `0x6f11b550`）。
    pub predicate_va: u32,
    /// `+0x24` 内层可选谓词 VA。
    pub inner_predicate_va: u32,
    /// `+0x28` 内层谓词上下文。
    pub inner_predicate_ctx: u32,
}

impl PlacementDeferredEntry {
    /// 按 `FUN_6f11b410`（`e0250i-pathev-asm.txt` 行 1006..1068）构造 `0x2c` 条目。
    #[allow(clippy::too_many_arguments)]
    pub fn build_b410(
        ctx_b_tag: u32,
        ctx_b_scale_68: f32,
        seed_a5: u32,
        arg_a6: u32,
        radius_param: f32,
        arg_a4: u32,
        origin_pt: [f32; 2],
        inner_predicate_va: Option<u32>,
        inner_predicate_ctx: u32,
    ) -> Self {
        if seed_a5 == u32::MAX {
            return Self {
                ctx_b_tag: 0,
                ctx_b_scale_68: 0.0,
                max_grid_dist: u32::MAX,
                arg_a6: 0,
                mode_shr1: 0,
                arg_a4: 0,
                scaled_origin: [0.0, 0.0],
                predicate_va: inner_predicate_va.unwrap_or(0),
                inner_predicate_va: 0,
                inner_predicate_ctx,
            };
        }
        let mode_shr1 = u32::from(classify_radius_tier(radius_param)) >> 1;
        let scaled_origin = [
            soft_mul(origin_pt[0], ctx_b_scale_68),
            soft_mul(origin_pt[1], ctx_b_scale_68),
        ];
        Self {
            ctx_b_tag,
            ctx_b_scale_68,
            max_grid_dist: seed_a5,
            arg_a6,
            mode_shr1,
            arg_a4,
            scaled_origin,
            predicate_va: FN_PLACE_PREDICATE,
            inner_predicate_va: inner_predicate_va.unwrap_or(0),
            inner_predicate_ctx,
        }
    }
}

/// 放置链单位支延迟条目栈/环（`[0x6fbc6740]` 计数 + `0x6fbc6850` 步长 `0x2c` 数组）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlacementDeferredRing {
    entries: Vec<PlacementDeferredEntry>,
}

impl PlacementDeferredRing {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 入口分配：`idx = [0x6fbc6740]++`。
    pub fn push(&mut self, entry: PlacementDeferredEntry) -> usize {
        let idx = self.entries.len();
        self.entries.push(entry);
        idx
    }

    /// 退出释放：`--[0x6fbc6740]`。
    pub fn pop(&mut self) -> Option<PlacementDeferredEntry> {
        self.entries.pop()
    }

    pub fn depth(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, idx: usize) -> Option<&PlacementDeferredEntry> {
        self.entries.get(idx)
    }
}

/// 延迟条目距离谓词 `FUN_6f11b550`（`e0250i-pathev-asm.txt` 行 1090..1146）：
/// 1. 若存在内层谓词且其返 `false` → 立即返 `false`（短路）；
/// 2. 候选点经 `soft_mul(cand, entry.ctx_b_scale_68)` 缩放；
/// 3. 调用显式供给的距离查询接口（对应 `FUN_6f10f060`）；
/// 4. `cmp eax, [entry+8]; ja fail` → `dist <= entry.max_grid_dist` 返 `true`。
pub fn placement_distance_predicate_b550<F>(
    entry: &PlacementDeferredEntry,
    candidate_pt: [f32; 2],
    inner_predicate: Option<&mut dyn FnMut([f32; 2]) -> bool>,
    mut query_grid_distance: F,
) -> bool
where
    F: FnMut([f32; 2], [f32; 2]) -> u32,
{
    if let Some(pred) = inner_predicate {
        if !pred(candidate_pt) {
            return false;
        }
    }
    let scaled_cand = [
        soft_mul(candidate_pt[0], entry.ctx_b_scale_68),
        soft_mul(candidate_pt[1], entry.ctx_b_scale_68),
    ];
    let dist = query_grid_distance(entry.scaled_origin, scaled_cand);
    dist <= entry.max_grid_dist
}

/// `movetp` → `(enum, blk, occ)`（`FUN_6f667c10`／`FUN_6f668700` 静态映射真值；R42 C32）。
pub fn movetp_mapping(name: &str) -> (u8, u8, u8) {
    match name {
        "foot" => (0x01, 0x02, 0xCA),
        "horse" => (0x04, 0x02, 0xCA),
        "hover" => (0x08, 0x02, 0xCA),
        "fly" => (0x02, 0x04, 0x00),
        "float" => (0x10, 0x40, 0xCA),
        "amph" => (0x20, 0x80, 0xCA),
        "unbuild" => (0x40, 0x00, 0x08),
        _ => (0x00, 0x00, 0x00),
    }
}

/// `FUN_6f03f590`：`[C+0x9c] = (blk & 0xFFFFFF) | ((blk & 0xFF) << 24)`。
pub fn path_block_mask_field(blk: u8) -> u32 {
    let b = blk as u32;
    (b & 0x00FF_FFFF) | (b << 24)
}

/// `FUN_6f03f100`：`[P+0x90] = flush_div32(collision)`（provider 域碰撞半径）。
pub fn collision_to_radius90(collision: f32) -> f32 {
    f32::from_bits(crate::world_runtime::motion_cluster::flush_div32(
        collision.to_bits(),
    ))
}

/// C28 放置链环扫搜索核实装（`FUN_6f0f6940`）：见 [`super::place_search::ring_search`]。
/// 首格可放返回输入角/格心，预算耗尽返回 `None`（调用方保留原输出不改）。
pub fn try_unit_placement_search<F>(
    rect: super::place_search::RingRect,
    mode: u8,
    budget: u32,
    out_flag: bool,
    blocked: F,
) -> Option<[f32; 2]>
where
    F: FnMut(i32, i32) -> bool,
{
    super::place_search::ring_search(rect, mode, budget, out_flag, blocked)
}

/// C29 足迹数据 `[rec+0xcc]` 实装（`FUN_6f200b00`）：见
/// [`crate::world_runtime::motion_footprint::PathingFootprint::from_tga`]。
pub fn try_footprint_lookup(
    tga: &[u8],
) -> Result<crate::world_runtime::motion_footprint::PathingFootprint, crate::tga::TgaError> {
    crate::world_runtime::motion_footprint::PathingFootprint::from_tga(tga)
}
