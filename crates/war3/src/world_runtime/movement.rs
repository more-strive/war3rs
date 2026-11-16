//! 单位移动请求与寻路查询的独立边界模型（2026-11-16 刀面；纯消费零新取证）。
//!
//! 证据（全部在库，经 [`crate::world_runtime::pathing`] 单一源承载）：
//! - E-0212 刀15/事实D：w3e `w×h` raw 域（[`BlockingGrid`] 投影单一源）；
//!   `war3map.wpm` 格/位语义 UNPROVEN（未决④）——本模型不解码阻挡位；
//! - E-0231：`unit-movement`/`pathing` 消费登记=`Unsupported`（世界模拟本体
//!   未开，四项不实现红线）；三态口径对齐 [`crate::world_events::ConsumerStatus`]；
//! - E-0210（经 pathing 刀登记）：移动命令 0x10/0x11 载荷→格坐标换算
//!   UNPROVEN（边界 2）——命令派生请求只回 `Unsupported`。
//!
//! 与 [`pathing`] 的分工：pathing=阻挡网格数据模型+恒 Pending 查询台账；
//! 本模块=请求侧三态边界层——消费 [`BlockingGrid`]、[`TileCoord`] 与
//! [`PathFailure`]，不改写 pathing 公共面、不复算寻路、不接 GameTick。
//!
//! 三态语义（对齐 world_events 状态语义）：
//! - `Closed`：结构化终态拒绝——E-0212 硬数据（网格域）或请求声明面可判定
//!   （缺网格/起终点越域/端点落声明阻挡格）；拒绝即闭合，不等待证据；
//! - `Pending`：请求在域内且无结构化拒绝，但路径判定证据缺口（可走性位
//!   语义/原版查询算法/同格行为未证）——挂起，不产出路径；
//! - `Unsupported`：请求面要求未证语义（命令载荷→坐标派生等）——不受理。
//!
//! 红线（勿越）：
//! 1. [`MovementQueryStatus`] **无可行路径变体**——结构上不可能返回猜测路径；
//! 2. 阻挡格=请求侧声明面（调用方显式输入），非引擎可走性（wpm 位语义
//!    UNPROVEN）；[`MovementBoundaryGrid::from_blocking_grid`] 投影真实解析
//!    产物时声明集恒空——真档查询永不因阻挡闭合；
//! 3. 纯求值：[`MovementBoundary::evaluate`] 取 `&self`，无 GameTick 钩、
//!    无执行、无请求驱动的状态变更——失败/挂起/不支持请求一律零变更；
//! 4. 不实现单位实际移动、碰撞、动画或 AI（E-0231 Unsupported 红线）。

use std::collections::BTreeSet;

use crate::world_order::UnitOrder;
use crate::world_runtime::pathing::{BlockingGrid, PathFailure, TileCoord};

/// 移动请求来源面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementRequestOrigin {
    /// 显式固定格坐标（域绑定=调用方工程约定，同 [`pathing`] 坐标域口径）。
    DeclaredTiles { start: TileCoord, goal: TileCoord },
    /// 单位移动命令派生（0x10=Basic/0x11=TargetPoint；E-0210 载荷→格坐标
    /// 换算 UNPROVEN——本模型不解出起终点，只回 `Unsupported`）。
    UnitOrder { subcode: u8 },
}

/// 一次单位移动请求的输入快照（冻结值：求值只读快照，不触世界状态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementRequestSnapshot {
    /// 来源面（起点/目标坐标或命令派生标记）。
    pub origin: MovementRequestOrigin,
}

impl MovementRequestSnapshot {
    /// 显式固定格坐标请求。
    pub const fn declared(start: TileCoord, goal: TileCoord) -> Self {
        Self {
            origin: MovementRequestOrigin::DeclaredTiles { start, goal },
        }
    }

    /// 由单位移动命令构建（原样携带子码；不解载荷语义）。
    pub fn from_unit_order(order: &UnitOrder) -> Self {
        Self {
            origin: MovementRequestOrigin::UnitOrder {
                subcode: order.subcode(),
            },
        }
    }
}

/// 声明阻挡格集合——**请求侧显式输入面**（工程约定，同 [`pathing`] 坐标域
/// 绑定口径）：不是引擎可走性（wpm 位语义 UNPROVEN，E-0212 未决④）。
///
/// 真实解析产物投影（[`MovementBoundaryGrid::from_blocking_grid`]）不带
/// 声明——声明集恒空；宿主/测试显式声明时才出现阻挡闭合。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeclaredBlockedCells(BTreeSet<TileCoord>);

impl DeclaredBlockedCells {
    /// 空集。
    pub fn empty() -> Self {
        Self(BTreeSet::new())
    }

    /// 声明一格（幂等；越域声明格惰性无效——求值先判域后判阻挡）。
    pub fn declare(&mut self, cell: TileCoord) {
        self.0.insert(cell);
    }

    pub fn contains(&self, cell: TileCoord) -> bool {
        self.0.contains(&cell)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// 移动边界网格输入——[`BlockingGrid`] 的请求侧投影（转换结构，不改
/// pathing 公共面）+ 声明阻挡面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementBoundaryGrid {
    /// w3e raw 域宽（列数；查询域=半开区间 [0,width)×[0,height)）。
    pub width: u32,
    /// w3e raw 域高（行数）。
    pub height: u32,
    /// 引擎存储口径宽（w−1；审计带，不缩查询域）。
    pub engine_width: u32,
    /// 引擎存储口径高（h−1；审计带）。
    pub engine_height: u32,
    /// 声明阻挡格（显式输入面；真实数据投影恒空）。
    pub blocked: DeclaredBlockedCells,
    /// wpm raw 头在档带（@16 起语义 UNPROVEN——只表存在性，不入判定）。
    pub wpm_header_present: bool,
}

impl MovementBoundaryGrid {
    /// 由 pathing 数据模型投影（E-0212 单一源；阻挡声明面恒空——无可走性
    /// 证据可带）。
    pub fn from_blocking_grid(grid: &BlockingGrid) -> Self {
        Self {
            width: grid.width,
            height: grid.height,
            engine_width: grid.engine_width,
            engine_height: grid.engine_height,
            blocked: DeclaredBlockedCells::empty(),
            wpm_header_present: grid.sources.wpm_header.is_some(),
        }
    }

    /// 显式声明阻挡格（越域声明惰性无效，见 [`DeclaredBlockedCells`]）。
    pub fn declare_blocked(&mut self, cells: impl IntoIterator<Item = TileCoord>) {
        for cell in cells {
            self.blocked.declare(cell);
        }
    }

    /// 固定坐标是否在 raw 域内（同 [`BlockingGrid::contains`] 口径）。
    pub fn contains(&self, cell: TileCoord) -> bool {
        cell.col < self.width && cell.row < self.height
    }
}

/// Closed 载荷：结构化边界拒绝（E-0212 硬数据或请求声明面可判定的终态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementRejection {
    /// 无阻挡网格（地形缺档/未装载）。
    MissingBlockingGrid,
    /// 起点落在域外。
    StartOutsideDomain { col: u32, row: u32 },
    /// 目标落在域外。
    GoalOutsideDomain { col: u32, row: u32 },
    /// 起点落声明阻挡格（结构化不可行——端点阻挡无需搜索即可终判）。
    StartBlocked { col: u32, row: u32 },
    /// 目标落声明阻挡格。
    GoalBlocked { col: u32, row: u32 },
}

impl MovementRejection {
    /// 机器可读原因码（测试锚/台账稳定键）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::MissingBlockingGrid => "missing_blocking_grid",
            Self::StartOutsideDomain { .. } => "start_outside_domain",
            Self::GoalOutsideDomain { .. } => "goal_outside_domain",
            Self::StartBlocked { .. } => "start_blocked",
            Self::GoalBlocked { .. } => "goal_blocked",
        }
    }
}

/// Pending 载荷：请求受理但路径判定证据缺口（不产出路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementPendingReason {
    /// 域内且端点未声明阻挡：可走性位语义+原版路径查询零 REA——不可达性
    /// 「未定」，不宣称真不可达（对齐 pathing `TargetUnreachableUndetermined`）。
    PathUndecidableUnproven,
    /// 起点与目标同格：原版行为未证，不返回伪成功（对齐 pathing 口径）。
    DegenerateSameCell { col: u32, row: u32 },
}

impl MovementPendingReason {
    /// 机器可读原因码（测试锚/台账稳定键）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::PathUndecidableUnproven => "path_undecidable_unproven",
            Self::DegenerateSameCell { .. } => "degenerate_same_cell",
        }
    }
}

/// Unsupported 载荷：请求面要求未证语义——不受理，不猜回退。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementUnsupportedFace {
    /// 命令载荷→格坐标派生未证（E-0210 边界 2：Basic 三 dword/TargetPoint
    /// 两 float 坐标系未证）。
    OrderPayloadUnproven,
    /// wpm 格/位语义未证（E-0212 未决④——本模型不解码阻挡位）。
    WpmWalkabilityUnproven,
    /// 目标点修正（吸附/最近可走格）规则零 REA。
    TargetCorrectionUnproven,
    /// 动态阻挡/碰撞半径未证（E-0229：放置记录=静态审计，非可操作单位）。
    DynamicBlockingUnproven,
}

impl MovementUnsupportedFace {
    /// 机器可读原因码（测试锚/台账稳定键）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::OrderPayloadUnproven => "order_payload_unproven",
            Self::WpmWalkabilityUnproven => "wpm_walkability_unproven",
            Self::TargetCorrectionUnproven => "target_correction_unproven",
            Self::DynamicBlockingUnproven => "dynamic_blocking_unproven",
        }
    }
}

/// 查询结果三态（口径对齐 [`crate::world_events::ConsumerStatus`]）。
///
/// **无可行路径变体**——原版路径查询/算法零 REA，结构上不可能返回猜测
/// 路径；可行/不可行的正面判定一律以 `Pending`（不可判定）或 `Closed`
/// （结构化拒绝）承载。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementQueryStatus {
    /// 结构化终态拒绝（缺网格/越域/端点声明阻挡）。
    Closed(MovementRejection),
    /// 受理挂起：路径判定证据缺口，不产出路径。
    Pending(MovementPendingReason),
    /// 面不支持：请求要求未证语义，不受理。
    Unsupported(MovementUnsupportedFace),
}

impl MovementQueryStatus {
    /// 机器可读原因码（测试锚/台账稳定键）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::Closed(rejection) => rejection.code(),
            Self::Pending(reason) => reason.code(),
            Self::Unsupported(face) => face.code(),
        }
    }

    /// 三态名（对齐 world_events 消费登记口径）。
    pub const fn state(self) -> &'static str {
        match self {
            Self::Closed(_) => "closed",
            Self::Pending(_) => "pending",
            Self::Unsupported(_) => "unsupported",
        }
    }
}

impl From<PathFailure> for MovementQueryStatus {
    /// pathing 失败分类 → 三态提升（层间映射单一源；声明阻挡面 pathing 层
    /// 不存在，由 [`MovementBoundary::evaluate`] 自行判定）。
    fn from(failure: PathFailure) -> Self {
        match failure {
            PathFailure::NoGrid => Self::Closed(MovementRejection::MissingBlockingGrid),
            PathFailure::StartOutsideDomain { col, row } => {
                Self::Closed(MovementRejection::StartOutsideDomain { col, row })
            }
            PathFailure::TargetOutsideDomain { col, row } => {
                Self::Closed(MovementRejection::GoalOutsideDomain { col, row })
            }
            PathFailure::DegenerateSameCell { col, row } => {
                Self::Pending(MovementPendingReason::DegenerateSameCell { col, row })
            }
            PathFailure::TargetUnreachableUndetermined => {
                Self::Pending(MovementPendingReason::PathUndecidableUnproven)
            }
            PathFailure::WpmSemanticsUnproven => {
                Self::Unsupported(MovementUnsupportedFace::WpmWalkabilityUnproven)
            }
            PathFailure::TargetCorrectionUnproven => {
                Self::Unsupported(MovementUnsupportedFace::TargetCorrectionUnproven)
            }
            PathFailure::DynamicBlockingUnproven => {
                Self::Unsupported(MovementUnsupportedFace::DynamicBlockingUnproven)
            }
            PathFailure::UnitOrderPayloadUnproven => {
                Self::Unsupported(MovementUnsupportedFace::OrderPayloadUnproven)
            }
        }
    }
}

/// 单位移动请求边界模型（纯求值；**不接入 GameTick**、不推进任何域）。
///
/// 状态=网格输入单一值；[`MovementBoundary::evaluate`] 取 `&self`——失败/
/// 挂起/不支持请求一律零状态变更；唯一变更面=[`MovementBoundary::set_grid`]
/// （调用方显式换图，非请求驱动）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementBoundary {
    grid: Option<MovementBoundaryGrid>,
}

impl MovementBoundary {
    /// 构造（`None`=地形缺档/未装载面）。
    pub fn new(grid: Option<MovementBoundaryGrid>) -> Self {
        Self { grid }
    }

    /// 由 pathing 数据模型投影构建（转换入口；阻挡声明面恒空）。
    pub fn from_blocking_grid(grid: Option<&BlockingGrid>) -> Self {
        Self {
            grid: grid.map(MovementBoundaryGrid::from_blocking_grid),
        }
    }

    /// 网格输入（只读）。
    pub fn grid(&self) -> Option<&MovementBoundaryGrid> {
        self.grid.as_ref()
    }

    /// 换网格（调用方显式输入；与请求求值无关）。
    pub fn set_grid(&mut self, grid: Option<MovementBoundaryGrid>) {
        self.grid = grid;
    }

    /// 一次移动请求求值——纯函数：同一模型+同一请求恒得同一结果。
    ///
    /// 判定序（确定性单一源）：命令派生面（Unsupported）→ 缺网格 → 起点
    /// 越域 → 目标越域 → 起点阻挡 → 目标阻挡 → 同格退化 → 挂起（不可判定）。
    pub fn evaluate(&self, request: &MovementRequestSnapshot) -> MovementQueryStatus {
        let (start, goal) = match request.origin {
            MovementRequestOrigin::DeclaredTiles { start, goal } => (start, goal),
            // 命令载荷→格坐标派生未证（E-0210 边界 2）：不受理，不猜坐标。
            MovementRequestOrigin::UnitOrder { .. } => {
                return MovementQueryStatus::Unsupported(
                    MovementUnsupportedFace::OrderPayloadUnproven,
                );
            }
        };
        let Some(grid) = self.grid.as_ref() else {
            return MovementQueryStatus::Closed(MovementRejection::MissingBlockingGrid);
        };
        if !grid.contains(start) {
            return MovementQueryStatus::Closed(MovementRejection::StartOutsideDomain {
                col: start.col,
                row: start.row,
            });
        }
        if !grid.contains(goal) {
            return MovementQueryStatus::Closed(MovementRejection::GoalOutsideDomain {
                col: goal.col,
                row: goal.row,
            });
        }
        if grid.blocked.contains(start) {
            return MovementQueryStatus::Closed(MovementRejection::StartBlocked {
                col: start.col,
                row: start.row,
            });
        }
        if grid.blocked.contains(goal) {
            return MovementQueryStatus::Closed(MovementRejection::GoalBlocked {
                col: goal.col,
                row: goal.row,
            });
        }
        if start == goal {
            return MovementQueryStatus::Pending(MovementPendingReason::DegenerateSameCell {
                col: goal.col,
                row: goal.row,
            });
        }
        // 域内且端点未声明阻挡：可走性位语义+原版路径查询零 REA——不可
        // 判定，挂起（不宣称真不可达，不产出路径）。
        MovementQueryStatus::Pending(MovementPendingReason::PathUndecidableUnproven)
    }
}
