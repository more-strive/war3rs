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
pub const PATHING_PENDING: &[&str] = &[
    "w3e tile level/flag/byte 位→可走性映射无 REA（E-0212 只定读法；行/列映射消费端 UNPROVEN）",
    "war3map.wpm @16 起格/位数据语义 UNPROVEN（E-0212 未决④；本模型只承载 raw 头）",
    "原版路径查询入口/算法/结果结构零 REA（docs/evidence 全库 234 条 grep 无命中）",
    "目标点修正（吸附/最近可走格）规则零 REA，不猜测性实现",
    "单位移动/寻路=E-0231 Unsupported（世界模拟本体未开），本模型零执行",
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
    /// 移动命令 Basic 三 dword 载荷语义未证（E-0210 边界 2）——不能解出目标格。
    UnitOrderPayloadUnproven,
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
            Self::UnitOrderPayloadUnproven => "unit_order_payload_unproven",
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

/// 单位移动命令的路径回执（**只报表，不执行**；E-0210 命令身份 + E-0231 Unsupported）。
///
/// `TargetPoint` 两 float 的坐标系/格换算未证（E-0210 边界 2），故不作为格坐标
/// 喂入网格；`Basic` 三 dword 语义未证。两者都只回执结构化的 Pending。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveOrderPathReceipt {
    /// 命令子码（0x10=Basic / 0x11=TargetPoint）。
    pub subcode: u8,
    /// 命令码 dword。
    pub code: u32,
    /// 命令名（COMMANDS 表单一源）。
    pub name: &'static str,
    /// 路径结果（恒 Pending）。
    pub result: PathResult,
}

impl PathPlanner {
    /// 单位移动命令 → 路径回执（零执行；原样消费 [`crate::world_order::UnitOrder`]）。
    ///
    /// 命令载荷不参与坐标计算；台账记一条对应失败原因（不产生路径点）。
    pub fn plan_move_order(
        &mut self,
        order: &crate::world_order::UnitOrder,
    ) -> MoveOrderPathReceipt {
        let (failure, query) = match *order {
            crate::world_order::UnitOrder::Basic { .. } => (
                PathFailure::UnitOrderPayloadUnproven,
                PathQuery::new(TileCoord::new(0, 0), TileCoord::new(0, 0)),
            ),
            crate::world_order::UnitOrder::TargetPoint { .. } => (
                PathFailure::TargetCorrectionUnproven,
                PathQuery::new(TileCoord::new(0, 0), TileCoord::new(0, 0)),
            ),
        };
        let result = PathResult::Pending(failure);
        self.journal.record(query, result);
        MoveOrderPathReceipt {
            subcode: order.subcode(),
            code: order.code(),
            name: order.name(),
            result,
        }
    }
}

/// 由原始 wpm 字节绑定 raw 头（失败=None；不解码 @16 起的数据）。
pub fn wpm_header_from_bytes(bytes: &[u8]) -> Option<WpmHeader> {
    parse_wpm(bytes)
}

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
