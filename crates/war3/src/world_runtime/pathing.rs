//! P2 寻路/地形阻挡——**数据模型 + Pending 分支**（2026-11-16 刀面；纯消费零新取证）。
//!
//! 证据（全部在库，逐项边界见 [`PATHING_PENDING`]）：
//! - E-0212 刀15：`W3eTerrain` v11 tile 7B 逐位读法 + `width×height` 域
//!   （引擎 w−1/h−1），`v11_size_equation`；行/列映射=消费端 UNPROVEN；
//! - E-0212 事实D：`war3map.wpm` `MP3W` 头（@4 恒 0、@8/@12 raw、数据自 @16），
//!   **格/位语义 UNPROVEN**（未决④）——只承载 raw 头，不解码位图；
//! - E-0229 放置记录：doo `EntityInstance` 是静态审计对象（非可操作单位）——
//!   只作来源计数，不据其推算动态阻挡；
//! - E-0231：`unit-movement`/`pathing` 消费登记=`Unsupported`（无证据，不实现）。
//!
//! 红线（勿越）：
//! 1. **不实现 A\*** / 任何搜索算法、速度、碰撞半径、目标吸附规则；本模块
//!    [`PathPlanner::query`] 恒返回 [`PathResult::Pending`]。
//! 2. W3E 字段是原样投影，不把 level/flag 位解释成可走性（无 REA 支撑）。
//! 3. 坐标域=`W3eTerrain` raw `w×h`；行列绑定由调用方显式声明（工程约定），
//!   不冒充引擎映射（E-0212 未决：行列映射消费端 UNPROVEN）。
//! 4. 固定坐标查询可重复：同一输入恒得同一 [`PathResult`]，台账只追加不改写。

use crate::mapload::{parse_wpm, W3eTerrain, WpmHeader};

/// 未决清单（单一源；每一项对应一条"为何不能算路径"的证据缺口）。
///
/// 2026-11-17 更新（E-0250 事实D/E/N 消费）：查询入口/格项结构/连通域层已
/// 定谳（本模块可走性查询面），「原版路径查询零 REA」行退役；余项如下。
pub const PATHING_PENDING: &[&str] = &[
    "wpm 格表基/格项内容=运行期构造面（装载回调体=E-0250 沿留③）——格项显式供给，不从 w3e/wpm 推导（wpm@16↔格项高字节映射直证边缺=沿留④）",
    "连通域标注层节点表（[mgr+0x1c]+0x78 stride 8）=运行期构造面——RegionChain 结局结构化未定，不返伪布尔",
    "寻路主算法体=未见（E-0261 调用面穷尽级；平行订单验证层四站族已证=order_validation 落码）——Pending 结构化登记，不伪造搜索体",
    "目标点修正（吸附/最近可走格）：规则已证（E-0261 事实A4/B5：FUN_6f11c7d0 重验证+FUN_6f0f6940 环回退核，贴墙偏移对=N8 BSS 值）——已落码 order_validation::revalidate_target",
    "负值取整位形（flor-half-away 技巧逐位）=R-PG-1 开放点（V1 正半轴锚已覆盖）",
    "对象放置记录=静态审计（E-0229），动态阻挡/碰撞半径未证，不入可走性计算",
];

/// 查询失败/不可达/边界原因（结构化登记；没有一种会产生伪路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathFailure {
    /// 无阻挡网格（地形缺档 / v<11 tile stride UNPROVEN）。
    NoGrid,
    /// 起点落在域外（含 0×0 域）。
    StartOutsideDomain { col: u32, row: u32 },
    /// 目标落在域外。
    TargetOutsideDomain { col: u32, row: u32 },
    /// 起点与目标同格——边界情况；原版行为未证，不返回伪成功。
    DegenerateSameCell { col: u32, row: u32 },
    /// 目标不可达——**未定**：可走性位语义未证，不能判定真不可达。
    TargetUnreachableUndetermined,
    /// 查询依赖 wpm 格语义（UNPROVEN）——不能解码位图。
    WpmSemanticsUnproven,
    /// 目标点修正无证据——不吸附、不平移。
    TargetCorrectionUnproven,
    /// 动态阻挡（单位/建筑占位）无证据——不纳入计算。
    DynamicBlockingUnproven,
}

impl PathFailure {
    /// 机器可读原因码（测试锚/台账稳定键）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoGrid => "no_grid",
            Self::StartOutsideDomain { .. } => "start_outside_domain",
            Self::TargetOutsideDomain { .. } => "target_outside_domain",
            Self::DegenerateSameCell { .. } => "degenerate_same_cell",
            Self::TargetUnreachableUndetermined => "target_unreachable_undetermined",
            Self::WpmSemanticsUnproven => "wpm_semantics_unproven",
            Self::TargetCorrectionUnproven => "target_correction_unproven",
            Self::DynamicBlockingUnproven => "dynamic_blocking_unproven",
        }
    }
}

/// 阻挡网格来源带（raw 承载；每带带自己的证据边界）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockingGridSources {
    /// w3e v11 tile 数（= w×h），None=地形缺档或旧版 stride UNPROVEN。
    pub w3e_tiles: Option<usize>,
    /// war3map.wpm raw 头（字段语义 UNPROVEN）。
    pub wpm_header: Option<WpmHeader>,
    /// doo 放置记录数（静态审计；不作可走性输入）。
    pub object_placements: usize,
}

impl Default for BlockingGridSources {
    fn default() -> Self {
        Self {
            w3e_tiles: None,
            wpm_header: None,
            object_placements: 0,
        }
    }
}

/// 阻挡网格（w3e 域 raw 投影 + raw 来源带；零可走性判定）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockingGrid {
    /// 列数（w3e raw 宽）。
    pub width: u32,
    /// 行数（w3e raw 高）。
    pub height: u32,
    /// 引擎存储口径（w−1/h−1）。
    pub engine_width: u32,
    pub engine_height: u32,
    /// 来源带。
    pub sources: BlockingGridSources,
}

impl BlockingGrid {
    /// 由 E-0212 解析产物建网格（纯数据；v<11 无 tile 数据 → 仅建来源带）。
    pub fn from_w3e(w3e: &W3eTerrain) -> Self {
        let tiles = if w3e.tiles.is_empty() {
            None
        } else {
            Some(w3e.tiles.len())
        };
        Self {
            width: w3e.width,
            height: w3e.height,
            engine_width: w3e.width.saturating_sub(1),
            engine_height: w3e.height.saturating_sub(1),
            sources: BlockingGridSources {
                w3e_tiles: tiles,
                ..BlockingGridSources::default()
            },
        }
    }

    /// 绑定 wpm 原始头（不解析位图）。
    pub fn with_wpm(&mut self, header: WpmHeader) {
        self.sources.wpm_header = Some(header);
    }

    /// 登记对象放置计数（静态，不作动态阻挡输入）。
    pub fn with_object_placements(&mut self, count: usize) {
        self.sources.object_placements = count;
    }

    /// 格数（raw 域，溢出返回 None）。
    pub fn cell_count(&self) -> Option<usize> {
        self.width
            .checked_mul(self.height)
            .and_then(|v| usize::try_from(v).ok())
    }

    /// 固定坐标是否在域内（半开区间 [0,width)×[0,height)）。
    pub fn contains(&self, col: u32, row: u32) -> bool {
        col < self.width && row < self.height
    }

    /// tile 数守恒（E-0212 v11 尺寸等式；无 tile 数据=不可校验→false）。
    pub fn tile_count_consistent(&self) -> bool {
        match (self.sources.w3e_tiles, self.cell_count()) {
            (Some(n), Some(expected)) => n == expected,
            _ => false,
        }
    }
}

/// 固定地图坐标（列/行；域=[0,w)×[0,h)）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileCoord {
    pub col: u32,
    pub row: u32,
}

impl TileCoord {
    pub const fn new(col: u32, row: u32) -> Self {
        Self { col, row }
    }
}

/// 一次路径查询（起终点均为固定地图坐标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathQuery {
    pub from: TileCoord,
    pub to: TileCoord,
}

impl PathQuery {
    pub const fn new(from: TileCoord, to: TileCoord) -> Self {
        Self { from, to }
    }
}

/// 查询结果——**恒 Pending**（分支只标识原因，不产生路径点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathResult {
    Pending(PathFailure),
}

impl PathResult {
    pub const fn failure(self) -> PathFailure {
        match self {
            Self::Pending(f) => f,
        }
    }
}

/// 一条台账记录（固定坐标 + 结果 + 原因码；只追加不改写）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathRecord {
    pub seq: u64,
    pub query: PathQuery,
    pub result: PathResult,
}

/// 路径台账（有界；溢出只增 `dropped` 计数，不丢已有记录的序号）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathJournal {
    records: Vec<PathRecord>,
    next_seq: u64,
    dropped: u64,
    cap: usize,
}

impl Default for PathJournal {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl PathJournal {
    pub fn new(cap: usize) -> Self {
        Self {
            records: Vec::new(),
            next_seq: 1,
            dropped: 0,
            cap: cap.max(1),
        }
    }

    /// 追加一条（返回分配的序号）。
    pub fn record(&mut self, query: PathQuery, result: PathResult) -> u64 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        if self.records.len() >= self.cap {
            self.records.remove(0);
            self.dropped = self.dropped.wrapping_add(1);
        }
        self.records.push(PathRecord { seq, query, result });
        seq
    }

    pub fn records(&self) -> &[PathRecord] {
        &self.records
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// 路径规划器（只读数据 + 台账；无任何执行钩）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathPlanner {
    grid: Option<BlockingGrid>,
    journal: PathJournal,
}

impl PathPlanner {
    pub fn new(grid: Option<BlockingGrid>) -> Self {
        Self {
            grid,
            journal: PathJournal::default(),
        }
    }

    pub fn with_journal_cap(mut self, cap: usize) -> Self {
        self.journal = PathJournal::new(cap);
        self
    }

    pub fn grid(&self) -> Option<&BlockingGrid> {
        self.grid.as_ref()
    }

    pub fn journal(&self) -> &PathJournal {
        &self.journal
    }

    /// 换网格（不改台账；调用方显式输入）。
    pub fn set_grid(&mut self, grid: Option<BlockingGrid>) {
        self.grid = grid;
    }

    /// 绑定 wpm raw 头（无网格时无操作）。
    pub fn set_wpm_header(&mut self, header: WpmHeader) {
        if let Some(g) = self.grid.as_mut() {
            g.with_wpm(header);
        }
    }

    /// 一次路径查询：先判结构（域/同格），再判语义缺口；**恒 Pending**。
    ///
    /// 相同输入恒得相同 [`PathResult`]；台账每次调用顺序追加一条。
    pub fn query(&mut self, query: PathQuery) -> PathResult {
        let result = self.evaluate(query);
        self.journal.record(query, result);
        result
    }

    /// 纯求值（不写台账；供只读消费方查询）。
    pub fn evaluate(&self, query: PathQuery) -> PathResult {
        let Some(grid) = self.grid.as_ref() else {
            return PathResult::Pending(PathFailure::NoGrid);
        };
        if !grid.contains(query.from.col, query.from.row) {
            return PathResult::Pending(PathFailure::StartOutsideDomain {
                col: query.from.col,
                row: query.from.row,
            });
        }
        if !grid.contains(query.to.col, query.to.row) {
            return PathResult::Pending(PathFailure::TargetOutsideDomain {
                col: query.to.col,
                row: query.to.row,
            });
        }
        if query.from == query.to {
            return PathResult::Pending(PathFailure::DegenerateSameCell {
                col: query.to.col,
                row: query.to.row,
            });
        }
        // 两格皆在域内：可走性未证 → 不可达"未定"，不宣称真不可达。
        PathResult::Pending(PathFailure::TargetUnreachableUndetermined)
    }

    /// 目标点修正：无证据 → 返回原坐标 + `TargetCorrectionUnproven`（无吸附）。
    pub fn correct_target(&mut self, target: TileCoord) -> TargetCorrection {
        let result = TargetCorrection {
            requested: target,
            returned: target,
            failure: PathFailure::TargetCorrectionUnproven,
        };
        self.journal.record(
            PathQuery::new(target, target),
            PathResult::Pending(PathFailure::TargetCorrectionUnproven),
        );
        result
    }
}

/// 目标点修正结果（返回坐标=请求坐标，如实表明无修正）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetCorrection {
    pub requested: TileCoord,
    pub returned: TileCoord,
    pub failure: PathFailure,
}

/// 0x11 载荷语义已证；旧载荷未证回执退役。接单审计归 unit_orders，
/// 运动执行与寻路主算法仍为 Pending，不由查询层负观察推导直线运动。

/// 由原始 wpm 字节绑定 raw 头（失败=None；不解码 @16 起的数据）。
pub fn wpm_header_from_bytes(bytes: &[u8]) -> Option<WpmHeader> {
    parse_wpm(bytes)
}

// ===== 可走性查询面（E-0250 事实D/E/N 消费；2026-11-17 写码班线C 刀） =====

/// 世界→格映射（E-0250 事实D 定谳：`FUN_6f7231a0`——1 格=128.0 世界单位，
/// 双钉证）。`col=round((x−X0)×1/128+0.5)`、`row=round((y−Y0)×1/128+0.5)`；
/// 界 col≤引擎宽（w−1）、row≤引擎高（h−1）（E-0212 对合）；域外=None（引擎
/// 返 0xffffffff）。`x0/y0`=[mgr+0xc8]/[mgr+0xc4] 运行期值=显式输入（V1）。
///
/// 取整位形=asm「flor-half-away 技巧」——模型以 `f32::round` 承载（V1 正半轴
/// 锚 x0+64→1/x0−64→0 覆盖；负值位形逐位差=开放点 R-PG-1，登记不冒充位形）。
pub fn world_to_grid(
    x: f32,
    y: f32,
    x0: f32,
    y0: f32,
    engine_w: u32,
    engine_h: u32,
) -> Option<(u32, u32)> {
    const INV_TILE: f32 = 1.0 / 128.0; // 0.0078125
    let col_f = (x - x0) * INV_TILE + 0.5;
    let row_f = (y - y0) * INV_TILE + 0.5;
    if !col_f.is_finite() || !row_f.is_finite() || col_f < 0.0 || row_f < 0.0 {
        return None; // 负值/非有限=域外位形（引擎 0xffffffff 形；逐位=R-PG-1）
    }
    let col = col_f.round() as u32;
    let row = row_f.round() as u32;
    if col > engine_w || row > engine_h {
        return None; // 界 col≤[mgr+0xb4]（引擎宽）、row≤[mgr+0xb8]
    }
    Some((col, row))
}

/// IsTerrainPathable 类型→位掩码表（E-0250 事实E asm 直证：0→0xff、k(1..7)
/// →1<<(k+1)、其余→0；`FUN_6f1e3be0`）。
pub const PATHABLE_TYPE_MASKS: [u32; 8] = [0xff, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80];

/// 类型→查询掩码（`FUN_6f1e3be0` 形；>7→0=无效类型）。
pub fn pathable_type_mask(kind: u32) -> u32 {
    if kind < 8 {
        PATHABLE_TYPE_MASKS[kind as usize]
    } else {
        0
    }
}

/// 可走性格描述（E-0250 事实E：格描述体=[查询器 this]+0x1c：+0x28 格表基、
/// +0x3c 宽、+0x40 高；**格项 u32：高字节(&0xff000000)=8 位面掩码（AND 查询
/// 掩码，非零=阻挡返 0）；低 24 位=连通域链 id（0xffffff=无链）**）。
///
/// 格表内容=运行期构造面（wpm 装载回调体=E-0250 沿留③）——本结构只承载
/// **显式供给**的格项数组，不从 w3e/wpm 推导（无映射直证边=沿留④）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkabilityGrid {
    /// +0x3c 宽。
    pub width: u32,
    /// +0x40 高。
    pub height: u32,
    /// +0x28 格表（u32/格；行主序 idx=w×row+col）。
    pub cells: Vec<u32>,
}

/// 格项常量：连通域链 id「无链」（低 24 位全 1；事实E）。
pub const REGION_CHAIN_NONE: u32 = 0x00ff_ffff;

impl WalkabilityGrid {
    /// 构造（格项=显式供给；宽高×格数一致性=调用方契约）。
    pub fn new(width: u32, height: u32, cells: Vec<u32>) -> Self {
        Self {
            width,
            height,
            cells,
        }
    }

    fn cell(&self, col: u32, row: u32) -> Option<u32> {
        if col >= self.width || row >= self.height {
            return None;
        }
        let idx = self.width as usize * row as usize + col as usize;
        self.cells.get(idx).copied()
    }
}

/// 单点可走性查询结局（`FUN_6f0f5100` 模型三态——非布尔，不猜连通域走查结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkabilityOutcome {
    /// 域外/格表空/掩码命中（高字节 AND 非零）→返 0 阻挡（[mgr+0xd0]=1 旗）。
    Blocked,
    /// 低 24 位全 1（无链）→返 1。
    Free,
    /// 低 24 位有链 id——`FUN_6f0f5100` 走节点表连通域标注层（[mgr+0x1c]+0x78
    /// 节点表=运行期构造面，模型不承载）→**结构化未定**，不返伪布尔。
    RegionChain { chain_id: u32 },
}

impl WalkabilityGrid {
    /// 点查（`FUN_6f0f50e0`/`FUN_6f0f5a80` 终端形：掩码对齐高字节→格项高字节
    /// AND→非零=阻挡；低 24=链 id 域）。
    pub fn query_point(&self, col: u32, row: u32, query_mask: u32) -> Option<WalkabilityOutcome> {
        let cell = self.cell(col, row)?;
        let aligned = query_mask << 0x18; // FUN_6f030eb0：掩码对齐高字节
        if cell & 0xff00_0000 & aligned != 0 {
            return Some(WalkabilityOutcome::Blocked);
        }
        let chain = cell & 0x00ff_ffff;
        if chain == REGION_CHAIN_NONE {
            Some(WalkabilityOutcome::Free)
        } else {
            Some(WalkabilityOutcome::RegionChain { chain_id: chain })
        }
    }

    /// 横程全通查（`FUN_6f0f53d0` 形：任一阻挡→0）。
    pub fn query_span_horizontal(
        &self,
        row: u32,
        col_from: u32,
        col_to: u32,
        query_mask: u32,
    ) -> Option<bool> {
        if row >= self.height || col_from > col_to || col_to >= self.width {
            return None;
        }
        let mut pending = false;
        for col in col_from..=col_to {
            match self.query_point(col, row, query_mask) {
                Some(WalkabilityOutcome::Blocked) => return Some(false),
                Some(WalkabilityOutcome::Free) => {}
                Some(WalkabilityOutcome::RegionChain { .. }) => pending = true,
                None => return None,
            }
        }
        if pending {
            None
        } else {
            Some(true)
        }
    }

    /// 纵程全通查（`FUN_6f0f5540` 形）。
    pub fn query_span_vertical(
        &self,
        col: u32,
        row_from: u32,
        row_to: u32,
        query_mask: u32,
    ) -> Option<bool> {
        if col >= self.width || row_from > row_to || row_to >= self.height {
            return None;
        }
        let mut pending = false;
        for row in row_from..=row_to {
            match self.query_point(col, row, query_mask) {
                Some(WalkabilityOutcome::Blocked) => return Some(false),
                Some(WalkabilityOutcome::Free) => {}
                Some(WalkabilityOutcome::RegionChain { .. }) => pending = true,
                None => return None,
            }
        }
        if pending {
            None
        } else {
            Some(true)
        }
    }

    /// 环 8 邻位掩码采样（`FUN_6f0f5460` 形：返回 8 位 blocked 位集，位序=
    /// 上行→右列→下行→左列〔证据位序注记；域外格=阻挡位形，不猜）。
    pub fn query_ring8(&self, col: u32, row: u32, query_mask: u32) -> Option<u8> {
        if col >= self.width || row >= self.height {
            return None;
        }
        let mut bits = 0u8;
        let mut pending = false;
        let mut probe = |c: i64, r: i64, bit: u32| {
            let blocked = if c < 0 || r < 0 || c >= self.width as i64 || r >= self.height as i64 {
                true
            } else {
                match self.query_point(c as u32, r as u32, query_mask) {
                    Some(WalkabilityOutcome::Blocked) => true,
                    Some(WalkabilityOutcome::Free) => false,
                    _ => {
                        pending = true;
                        false
                    }
                }
            };
            if blocked {
                bits |= 1 << bit;
            }
        };
        // 位序：上行(左上→右上)→右列→下行(右下→左下)→左列。
        let c = col as i64;
        let r = row as i64;
        probe(c - 1, r - 1, 0);
        probe(c, r - 1, 1);
        probe(c + 1, r - 1, 2);
        probe(c + 1, r, 3);
        probe(c + 1, r + 1, 4);
        probe(c, r + 1, 5);
        probe(c - 1, r + 1, 6);
        probe(c - 1, r, 7);
        if pending {
            None
        } else {
            Some(bits)
        }
    }
}

/// 寻路主算法登记（E-0250 事实N → E-0261 勘正升级，2026-11-17）：
/// **A\*/图搜索体=未见，负结论升级到调用面穷尽级**——查询壳 7 站+中层全链
/// （0x6f0f53d0/5540/5460 环 8 邻/5ba0 方向探针等）callers 直证零搜索型函数
/// 出现在任何一跳；可走性管理器 `DAT_6fbc5fec` 全档 xrefs=11 站封闭于运动带
/// 簇（0x6f112..0x6f115）。**同时勘正 E-0250「已证运动链零可走性消费」边界**：
/// 运动带 0x6f11 存在**平行的订单验证层**四站族（线扫 `FUN_6f115480`/航点链
/// `FUN_6f114340`/截断 `FUN_6f1125b0`/环回退核 `FUN_6f0f6940`/单点重验证
/// `FUN_6f11c7d0`），消费同一查询面=已证（落码
/// `world_runtime::order_validation`）——原版移动=直线走+到不了点则吸附最近
/// 可走点，非路径规划。CAgentCantPathEvent 家族零 .text 引用（E-0261 家族级
/// 负观察补强，TD/COL/vt 在档）。
pub const PATHFINDING_MAIN_ALGORITHM: &str =
    "未见（E-0261 调用面穷尽级负结论；平行订单验证层四站族已证=order_validation 落码——不伪造搜索体）";

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(w: u32, h: u32, tiles: Option<usize>) -> BlockingGrid {
        let mut g = BlockingGrid::from_w3e(&W3eTerrain {
            version: 11,
            tileset_letter: b'L',
            tileset_flag: 0,
            tileset_ids: vec![],
            ref_ids: vec![],
            width: w,
            height: h,
            tail10: None,
            tiles_offset: 69,
            tiles: vec![],
            consumed: 69,
        });
        g.sources.w3e_tiles = tiles;
        g
    }

    #[test]
    fn evaluate_is_structured_and_repeatable() {
        let mut p = PathPlanner::new(Some(grid(193, 97, Some(193 * 97))));
        let q = PathQuery::new(TileCoord::new(0, 0), TileCoord::new(192, 96));
        let a = p.evaluate(q);
        let b = p.query(q);
        assert_eq!(a, b);
        assert_eq!(
            a,
            PathResult::Pending(PathFailure::TargetUnreachableUndetermined)
        );
        assert_eq!(a.failure().code(), "target_unreachable_undetermined");
    }

    #[test]
    fn boundary_cases_are_recorded() {
        let mut p = PathPlanner::new(Some(grid(2, 2, Some(4))));
        let cases = [
            (
                PathQuery::new(TileCoord::new(2, 0), TileCoord::new(0, 0)),
                "start_outside_domain",
            ),
            (
                PathQuery::new(TileCoord::new(0, 0), TileCoord::new(0, 2)),
                "target_outside_domain",
            ),
            (
                PathQuery::new(TileCoord::new(1, 1), TileCoord::new(1, 1)),
                "degenerate_same_cell",
            ),
        ];
        for (q, code) in cases {
            assert_eq!(p.query(q).failure().code(), code);
        }
        assert_eq!(p.journal().len(), 3);
        assert_eq!(p.journal().records()[0].seq, 1);
        assert_eq!(p.journal().records()[2].seq, 3);

        let mut empty = PathPlanner::new(None);
        assert_eq!(
            empty
                .query(PathQuery::new(TileCoord::new(0, 0), TileCoord::new(1, 1)))
                .failure(),
            PathFailure::NoGrid
        );
    }

    #[test]
    fn target_correction_returns_request_unchanged() {
        let mut p = PathPlanner::new(Some(grid(4, 4, Some(16))));
        let c = p.correct_target(TileCoord::new(100, 200));
        assert_eq!(c.requested, c.returned);
        assert_eq!(c.failure, PathFailure::TargetCorrectionUnproven);
    }

    #[test]
    fn wpm_header_is_raw_only() {
        let raw = b"MP3W\x00\x00\x00\x00\x00\x03\x00\x00\x80\x01\x00\x00pad";
        let h = wpm_header_from_bytes(raw).expect("wpm 头可解析");
        assert_eq!(h.unk04, 0);
        assert_eq!(h.field08, 768);
        assert_eq!(h.field12, 384);
        assert!(wpm_header_from_bytes(b"BAD!").is_none());
    }
}
