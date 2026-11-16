//! 单位移动请求/寻路查询边界模型集成测试（2026-11-16；纯消费零新取证）。
//!
//! 证据（在库）：E-0212（w3e `w×h` raw 域投影 + wpm raw 头语义 UNPROVEN）、
//! E-0231（`unit-movement`/`pathing`=Unsupported 红线；三态口径=
//! world_events::ConsumerStatus）、E-0210（移动命令载荷→坐标换算 UNPROVEN，
//! 经 pathing 刀登记）。
//!
//! **边界声明**：本套件只覆盖任务白名单六面——网格边界 / 缺少地图数据 /
//! 起点或目标越界 / 阻挡格拒绝（声明面）/ 查询结果可重复 / 失败请求零
//! 状态变更。不测寻路算法、不产出路径、不驱动单位移动/碰撞/动画/AI。
//!
//! 语料门：war3.mpq（Booty Bay 真档）缺失即 panic（基准必在；同
//! `pathing_e0212_e0210` 套件口径）。

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use war3::mapload::{self, parse_w3e_terrain};
use war3::mpq::{Archive, CryptTable};
use war3::world_order::UnitOrder;
use war3::world_runtime::movement::{
    MovementBoundary, MovementBoundaryGrid, MovementPendingReason, MovementQueryStatus,
    MovementRejection, MovementRequestSnapshot, MovementUnsupportedFace,
};
use war3::world_runtime::pathing::{BlockingGrid, PathFailure, TileCoord};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// war3.mpq 档内 (2)BootyBay.w3m → 临时档 → MapArchive → war3map.w3e + wpm。
///
/// 临时档名带 pid×原子序号（进程内/跨进程唯一——objdb 竞态刀口径）。
fn booty_map_bytes() -> (Vec<u8>, Vec<u8>) {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!(
        "movement_e0212_booty_{}_{}.w3m",
        std::process::id(),
        seq
    ));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = mapload::MapArchive::open(&tmp).expect("BootyBay 开档失败");
    let w3e = map.read(b"war3map.w3e").expect("w3e 提取失败");
    let wpm = map.read(b"war3map.wpm").expect("wpm 提取失败");
    drop(map);
    let _ = std::fs::remove_file(&tmp);
    (w3e, wpm)
}

/// 合成网格（走 pathing `BlockingGrid` 投影入口——测试与生产同一转换路径）。
fn synth_grid(width: u32, height: u32) -> MovementBoundaryGrid {
    MovementBoundaryGrid::from_blocking_grid(&BlockingGrid {
        width,
        height,
        engine_width: width.saturating_sub(1),
        engine_height: height.saturating_sub(1),
        sources: Default::default(),
    })
}

/// 显式格坐标请求速记。
fn declared(start: (u32, u32), goal: (u32, u32)) -> MovementRequestSnapshot {
    MovementRequestSnapshot::declared(
        TileCoord::new(start.0, start.1),
        TileCoord::new(goal.0, goal.1),
    )
}

/// 网格边界：真档 raw 域投影（193×97 半开区间）+ 真实数据不带声明阻挡。
#[test]
fn grid_boundary_is_raw_domain_projection() {
    let (w3e_bytes, wpm_bytes) = booty_map_bytes();
    let terrain = parse_w3e_terrain(&w3e_bytes).expect("w3e 引擎读法");
    let mut blocking = BlockingGrid::from_w3e(&terrain);
    let wpm_header =
        war3::world_runtime::pathing::wpm_header_from_bytes(&wpm_bytes).expect("MP3W 头可解析");
    blocking.with_wpm(wpm_header);

    let grid = MovementBoundaryGrid::from_blocking_grid(&blocking);
    assert_eq!((grid.width, grid.height), (193, 97));
    assert_eq!((grid.engine_width, grid.engine_height), (192, 96));
    assert!(grid.wpm_header_present);
    // 真实解析产物投影不带声明阻挡（wpm 位语义 UNPROVEN——无可走性可带）。
    assert!(grid.blocked.is_empty());

    // raw 域半开区间：四角+相邻格在域内；首非法值=193/97。
    let boundary = MovementBoundary::new(Some(grid));
    let inside = [
        ((0, 0), (192, 96)),
        ((192, 0), (0, 96)),
        ((96, 48), (96, 49)),
    ];
    for (start, goal) in inside {
        let status = boundary.evaluate(&declared(start, goal));
        assert_eq!(
            status,
            MovementQueryStatus::Pending(MovementPendingReason::PathUndecidableUnproven),
            "真档域内查询（无声明阻挡）必须挂起：{start:?}→{goal:?}"
        );
    }
    let grid = boundary.grid().expect("网格在位");
    assert!(!grid.contains(TileCoord::new(193, 0)));
    assert!(!grid.contains(TileCoord::new(0, 97)));
    assert!(grid.contains(TileCoord::new(192, 96)));
}

/// 缺少地图数据：无网格面结构化闭合（不猜、不挂起）。
#[test]
fn missing_map_data_closes_the_request() {
    let boundary = MovementBoundary::from_blocking_grid(None);
    let status = boundary.evaluate(&declared((0, 0), (1, 1)));
    assert_eq!(
        status,
        MovementQueryStatus::Closed(MovementRejection::MissingBlockingGrid)
    );
    assert_eq!(status.code(), "missing_blocking_grid");
    assert!(boundary.grid().is_none());
}

/// 起点或目标越界：结构化闭合并携带越域坐标；双越域=起点先判（判定序）。
#[test]
fn out_of_bounds_start_or_goal_is_structured() {
    let boundary = MovementBoundary::new(Some(synth_grid(4, 4)));

    let start_bad = boundary.evaluate(&declared((4, 0), (0, 0)));
    assert_eq!(
        start_bad,
        MovementQueryStatus::Closed(MovementRejection::StartOutsideDomain { col: 4, row: 0 })
    );
    assert_eq!(start_bad.code(), "start_outside_domain");

    let goal_bad = boundary.evaluate(&declared((0, 0), (3, 4)));
    assert_eq!(
        goal_bad,
        MovementQueryStatus::Closed(MovementRejection::GoalOutsideDomain { col: 3, row: 4 })
    );
    assert_eq!(goal_bad.code(), "goal_outside_domain");

    // 双越域：判定序单一源——起点域先于目标域。
    let both_bad = boundary.evaluate(&declared((9, 9), (9, 9)));
    assert!(matches!(
        both_bad,
        MovementQueryStatus::Closed(MovementRejection::StartOutsideDomain { .. })
    ));
}

/// 阻挡格拒绝（声明面）：端点落声明阻挡格即结构化闭合；越域声明惰性无效。
#[test]
fn declared_blocked_cells_close_the_request() {
    let mut grid = synth_grid(4, 4);
    grid.declare_blocked([
        TileCoord::new(1, 2),
        TileCoord::new(2, 1),
        TileCoord::new(99, 99),
    ]);
    let boundary = MovementBoundary::new(Some(grid));

    let start_blocked = boundary.evaluate(&declared((1, 2), (3, 3)));
    assert_eq!(
        start_blocked,
        MovementQueryStatus::Closed(MovementRejection::StartBlocked { col: 1, row: 2 })
    );
    let goal_blocked = boundary.evaluate(&declared((3, 3), (2, 1)));
    assert_eq!(
        goal_blocked,
        MovementQueryStatus::Closed(MovementRejection::GoalBlocked { col: 2, row: 1 })
    );
    // 双端阻挡：起点先判（判定序单一源）。
    let both_blocked = boundary.evaluate(&declared((1, 2), (2, 1)));
    assert_eq!(both_blocked.code(), "start_blocked");

    // 邻格未声明→挂起；越域声明格 (99,99) 惰性无效（不影响在域查询）。
    let free = boundary.evaluate(&declared((0, 2), (3, 3)));
    assert_eq!(
        free,
        MovementQueryStatus::Pending(MovementPendingReason::PathUndecidableUnproven)
    );
    // 同格且未声明阻挡：原版行为未证→同格退化挂起，不伪成功。
    let same = boundary.evaluate(&declared((3, 3), (3, 3)));
    assert_eq!(
        same,
        MovementQueryStatus::Pending(MovementPendingReason::DegenerateSameCell { col: 3, row: 3 })
    );
}

/// 查询结果可重复：三态各形重复求值同值；同输入重建模型同结果；pathing
/// 层失败码→三态提升口径稳定（层间映射单一源）。
#[test]
fn query_results_are_repeatable_across_states() {
    let mut grid = synth_grid(4, 4);
    grid.declare_blocked([TileCoord::new(1, 1)]);
    let boundary = MovementBoundary::new(Some(grid));

    let requests = [
        declared((1, 1), (3, 3)), // Closed（声明阻挡）
        declared((0, 0), (3, 3)), // Pending（不可判定）
        MovementRequestSnapshot::from_unit_order(&UnitOrder::Basic {
            a: 1,
            b: 2,
            c: 3,
            d: 4,
        }),
        MovementRequestSnapshot::from_unit_order(&UnitOrder::TargetPoint { x: 1.5, y: -2.25 }),
    ];
    for request in &requests {
        let first = boundary.evaluate(request);
        let second = boundary.evaluate(request);
        assert_eq!(first, second, "同一请求必须恒得同一三态：{request:?}");
    }

    // 三态全锚（Unsupported 在 0x10/0x11 两形下一致——载荷语义均未证）。
    assert_eq!(boundary.evaluate(&requests[0]).state(), "closed");
    assert_eq!(
        boundary.evaluate(&requests[1]),
        MovementQueryStatus::Pending(MovementPendingReason::PathUndecidableUnproven)
    );
    assert_eq!(
        boundary.evaluate(&requests[2]),
        MovementQueryStatus::Unsupported(MovementUnsupportedFace::OrderPayloadUnproven)
    );
    assert_eq!(
        boundary.evaluate(&requests[3]),
        MovementQueryStatus::Unsupported(MovementUnsupportedFace::OrderPayloadUnproven)
    );
    assert_eq!(
        boundary.evaluate(&requests[2]).code(),
        "order_payload_unproven"
    );

    // 同输入重建模型→同结果（求值只依赖输入值，不依赖模型实例）。
    let mut rebuilt_grid = synth_grid(4, 4);
    rebuilt_grid.declare_blocked([TileCoord::new(1, 1)]);
    let rebuilt = MovementBoundary::new(Some(rebuilt_grid));
    for request in &requests {
        assert_eq!(boundary.evaluate(request), rebuilt.evaluate(request));
    }

    // pathing 失败码提升锚（NoGrid→Closed / 未定→Pending / wpm 位→Unsupported）。
    assert_eq!(
        MovementQueryStatus::from(PathFailure::NoGrid),
        MovementQueryStatus::Closed(MovementRejection::MissingBlockingGrid)
    );
    assert_eq!(
        MovementQueryStatus::from(PathFailure::TargetUnreachableUndetermined),
        MovementQueryStatus::Pending(MovementPendingReason::PathUndecidableUnproven)
    );
    assert_eq!(
        MovementQueryStatus::from(PathFailure::WpmSemanticsUnproven),
        MovementQueryStatus::Unsupported(MovementUnsupportedFace::WpmWalkabilityUnproven)
    );
}

/// 状态不会因失败请求改变：Closed/Pending/Unsupported 全形求值后模型
/// 逐字节不变；唯一变更面=显式 set_grid。
#[test]
fn failed_requests_never_mutate_the_boundary() {
    let mut grid = synth_grid(4, 4);
    grid.declare_blocked([TileCoord::new(2, 2)]);
    let boundary = MovementBoundary::new(Some(grid));
    let before = boundary.clone();

    let failing = [
        declared((9, 9), (0, 0)), // Closed：起点越域
        declared((0, 0), (9, 9)), // Closed：目标越域
        declared((2, 2), (0, 0)), // Closed：起点声明阻挡
        declared((0, 0), (2, 2)), // Closed：目标声明阻挡
        declared((0, 0), (3, 3)), // Pending：不可判定（无路径产出）
        MovementRequestSnapshot::from_unit_order(&UnitOrder::Basic {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
        }), // Unsupported
    ];
    for request in &failing {
        let _ = boundary.evaluate(request);
    }
    assert_eq!(boundary, before, "失败/挂起/不支持请求必须零状态变更");
    assert_eq!(boundary.grid().expect("网格在位").blocked.len(), 1);
    assert_eq!(boundary.grid().expect("网格在位").width, 4);

    // 缺网格面同样零变更。
    let mut empty = MovementBoundary::from_blocking_grid(None);
    let empty_before = empty.clone();
    let _ = empty.evaluate(&failing[0]);
    assert_eq!(empty, empty_before);

    // 唯一变更面=显式换图（调用方动作，非请求驱动）。
    empty.set_grid(Some(synth_grid(2, 2)));
    assert_ne!(empty, empty_before);
}
