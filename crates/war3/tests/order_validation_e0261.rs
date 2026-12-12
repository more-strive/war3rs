//! 订单验证层+编队布点集成测试（E-0261 消费；W2 写码班线C，2026-11-17，
//! 纯消费零新取证）。
//!
//! ④任务面：headless 多单位同目标移动→散开位置钉值断言（布点四连查目标
//! 改写链逐员钉值）+ 下单航点截断行为断言（链验证→写回→输出最后可达航点）。
//! 环回退核四向扫序与单点重验证写站在模块内嵌测试覆盖
//! （`world_runtime::order_validation` 12 测+`formation_band` 8 测）——本套件
//! 只做跨模块组合面与注记锚。
//!
//! 边界声明：A\*/图搜索体=未见（E-0261 调用面穷尽级负结论）——本套件零
//! 搜索体断言（[`war3::world_runtime::pathing::PATHFINDING_MAIN_ALGORITHM`]
//! 注记锚）；布点自由点搜索核 `FUN_6f10ef30` 内部未逐句=Oracle 显式供给。

use war3::world_runtime::formation_band::{
    group_member_order, Finalizer, GroupOrderContext, MemberOrderFields, MemberOrderOutcome,
    PlacementOracle, PlacementQuery, TargetSource, UnitRef, ORDER_AI_MOVE, ORDER_ATTACK,
    PLACEMENT_RADIUS,
};
use war3::world_runtime::order_validation::{
    waypoint_truncate, WalkabilityProbe, WaypointChainComponent, DAT_QUERY_MODE_GLOBAL,
    DAT_STEP_LENGTH, FUN_LINE_SCAN, FUN_RING_FALLBACK, FUN_WAYPOINT_CHAIN_VALIDATE,
    FUN_WAYPOINT_TRUNCATE,
};
use war3::world_runtime::pathing::{WalkabilityGrid, PATHFINDING_MAIN_ALGORITHM};

/// 脚本化布点 Oracle（自由点搜索核 FUN_6f10ef30=Oracle 边界，显式供给）。
struct ScriptedOracle {
    outcomes: std::collections::VecDeque<bool>,
    queries: Vec<PlacementQuery>,
}

impl ScriptedOracle {
    fn script(outcomes: &[bool]) -> Self {
        Self {
            outcomes: outcomes.iter().copied().collect(),
            queries: Vec::new(),
        }
    }
}

impl PlacementOracle for ScriptedOracle {
    fn placement_exists(&mut self, query: &PlacementQuery) -> bool {
        self.queries.push(query.clone());
        self.outcomes.pop_front().unwrap_or(false)
    }
}

fn member(id: u32, pos: [f32; 2]) -> MemberOrderFields {
    MemberOrderFields {
        unit: UnitRef::new(id, pos, 0x1640 + id, 0x34),
        flags_20: 0,
        current_order: 0xffff_ffff,
        gate_5c: 0,
        field_200: 0,
        field_194: 0,
        stored_point: [f32::NAN, f32::NAN],
    }
}

fn group_ctx() -> GroupOrderContext {
    GroupOrderContext {
        leader_rect_default: 0x4400,
        leader_owner: 0x3400,
        leader_position: [10.0, 20.0],
        manager_provider_position: [77.0, 88.0],
        selection_anchor: Some(UnitRef::new(30, [500.0, 600.0], 0xaa, 0x34)),
        selection_focus: Some(UnitRef::new(40, [700.0, 800.0], 0xbb, 0x34)),
        seat: None,
        current_order_target: None,
        point_default: 0.0,
        formation_flag: 1,
    }
}

/// ④散开钉值：四单位同目标 (300,400) 移动（AImove=0xd0014 布点链成员——注册表定谳〔WSIM-EV13 R256〕，原 patrol=0xd0014 勘正），
/// 逐员布点四连查脚本结局→各自订单目标=改写链钉值（布点查询机械非偏移表，
/// E-0261 ③定谳）。
#[test]
fn formation_spread_pinned_targets_same_order_point() {
    let ctx = group_ctx();
    let target = (300.0f32, 400.0f32);

    // 员 1：q1 命中（自身现位对组长矩形无冲突）→保留原目标。
    let mut o1 = ScriptedOracle::script(&[true]);
    let m1 = member(101, [100.0, 100.0]);
    let r1 = group_member_order(
        &m1,
        ORDER_AI_MOVE,
        Some(9),
        Some(9),
        target.0,
        target.1,
        &ctx,
        &mut o1,
    );
    match r1 {
        MemberOrderOutcome::Dispatched {
            target,
            source,
            target_unit,
            finalizer,
            ..
        } => {
            assert_eq!(target, [300.0, 400.0], "员1=原目标（q1 命中）");
            assert_eq!(source, TargetSource::OriginalTarget);
            assert_eq!(target_unit, None, "布点链走毕 arg2 清 0=纯点单");
            assert_eq!(finalizer, Finalizer::FinalizeA);
        }
        _ => panic!("员1 应终段派发"),
    }
    assert_eq!(o1.queries.len(), 1);
    assert_eq!(o1.queries[0].center, [100.0, 100.0], "q1 中心=员现位");
    assert_eq!(o1.queries[0].radius, PLACEMENT_RADIUS, "半径 5000 实投");

    // 员 2：q1 败→q2 命中→组长现位（this+0x58/60 直读形）。
    let mut o2 = ScriptedOracle::script(&[false, true]);
    let m2 = member(102, [110.0, 110.0]);
    let r2 = group_member_order(
        &m2,
        ORDER_AI_MOVE,
        Some(9),
        Some(9),
        target.0,
        target.1,
        &ctx,
        &mut o2,
    );
    match r2 {
        MemberOrderOutcome::Dispatched { target, source, .. } => {
            assert_eq!(target, [10.0, 20.0], "员2=组长现位");
            assert_eq!(source, TargetSource::LeaderPosition);
        }
        _ => panic!("员2 应终段派发"),
    }

    // 员 3：q1/q2/q3 败→q4 焦点命中→焦点现位。
    let mut o3 = ScriptedOracle::script(&[false, false, false, true]);
    let m3 = member(103, [120.0, 120.0]);
    let r3 = group_member_order(
        &m3,
        ORDER_AI_MOVE,
        Some(9),
        Some(9),
        target.0,
        target.1,
        &ctx,
        &mut o3,
    );
    match r3 {
        MemberOrderOutcome::Dispatched { target, source, .. } => {
            assert_eq!(target, [700.0, 800.0], "员3=焦点现位");
            assert_eq!(source, TargetSource::SelectionFocusPosition);
        }
        _ => panic!("员3 应终段派发"),
    }

    // 员 4：四连全零+无席位→manager provider 读形。
    let mut o4 = ScriptedOracle::script(&[false, false, false, false]);
    let m4 = member(104, [130.0, 130.0]);
    let r4 = group_member_order(
        &m4,
        ORDER_AI_MOVE,
        Some(9),
        Some(9),
        target.0,
        target.1,
        &ctx,
        &mut o4,
    );
    match r4 {
        MemberOrderOutcome::Dispatched { target, source, .. } => {
            assert_eq!(target, [77.0, 88.0], "员4=provider 读形");
            assert_eq!(source, TargetSource::ManagerProviderPosition);
        }
        _ => panic!("员4 应终段派发"),
    }

    // 散开钉值总断言：同点下单四员目标互异（布点改写链机械）。
    let targets = [r1.clone(), r2.clone(), r3.clone(), r4.clone()]
        .iter()
        .map(|r| match r {
            MemberOrderOutcome::Dispatched { target, .. } => *target,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();
    assert_eq!(
        targets,
        vec![[300.0, 400.0], [10.0, 20.0], [700.0, 800.0], [77.0, 88.0]]
    );
}

/// smart（0xd000f）支不入布点链=有目标单（组右击两支实投对照）。
#[test]
fn smart_member_is_unit_targeted_without_placement() {
    let ctx = group_ctx();
    let mut o = ScriptedOracle::script(&[]);
    let m = member(105, [100.0, 100.0]);
    let r = group_member_order(&m, ORDER_ATTACK, Some(42), Some(9), 0.0, 0.0, &ctx, &mut o);
    match r {
        MemberOrderOutcome::Dispatched {
            target,
            source,
            target_unit,
            ..
        } => {
            assert_eq!(target_unit, Some(42), "smart 支=对点击单位");
            assert_eq!(source, TargetSource::OriginalTarget);
            assert_eq!(target, [0.0, 0.0], "点参=&DAT_6fbb81d4 占位实投形");
        }
        _ => panic!("smart 支应终段派发"),
    }
    assert!(
        o.queries.is_empty(),
        "smart 支零布点查询（门=0xd0012/0xd0014）"
    );
}

/// ④下单航点截断行为：链 [wp0..wp2]、起点 (0,64)、(3,0) 阻挡格→验证降序
/// 首验段 i=2（wp1 线）即阻→写回段号 2+输出航点[2]=最后可达航点（E-0261
/// 事实A3 截断器形）。
#[test]
fn order_waypoint_truncation_behavior() {
    // 6×5 全通格面+单阻挡格（0x02 位面=掩码 2）。
    let mut grid = WalkabilityGrid::new(6, 5, vec![0x00ff_ffff; 30]);
    grid.cells[(0 * 6 + 3) as usize] = 0x0200_0000 | 0x00ff_ffff;
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    let to_cell = |x: f32, y: f32| {
        Some((
            ((x) * (1.0 / 128.0) + 0.5).round() as i64,
            ((y) * (1.0 / 128.0) + 0.5).round() as i64,
        ))
    };
    let mut comp = WaypointChainComponent::new(
        vec![[128.0, 64.0], [256.0, 64.0], [512.0, 64.0]],
        [0.0, 0.0],
        2.0,
    );
    assert_eq!(comp.segment_count, 3, "段数=数组长度（构造契约）");
    let out = waypoint_truncate(
        &mut comp,
        &[0.0, 64.0],
        512.0,
        64.0,
        1,
        &mut probe,
        &to_cell,
    );
    // 截断行为三钉：写回段号+输出航点+原目标被截断值取代。
    assert_eq!(comp.segment_count, 2, "截断写回 [comp+0x74]");
    assert_eq!(out, Some([512.0, 64.0]), "输出=航点[段号]（无 −8 偏移）");
    // 全通链对照：写回 0+输出航点[0]。
    let grid_open = WalkabilityGrid::new(6, 5, vec![0x00ff_ffff; 30]);
    let mut probe_open = WalkabilityProbe::new(&grid_open, 0x02);
    let mut comp_open = WaypointChainComponent::new(
        vec![[128.0, 64.0], [256.0, 64.0], [512.0, 64.0]],
        [0.0, 0.0],
        2.0,
    );
    let out_open = waypoint_truncate(
        &mut comp_open,
        &[0.0, 64.0],
        512.0,
        64.0,
        1,
        &mut probe_open,
        &to_cell,
    );
    assert_eq!(comp_open.segment_count, 0);
    assert_eq!(out_open, Some([128.0, 64.0]));
}

/// 注记锚：A\*未见=调用面穷尽级负结论落注记（禁伪造寻路）+四站 VA 锚。
#[test]
fn negative_conclusion_and_va_anchors_registered() {
    assert!(
        PATHFINDING_MAIN_ALGORITHM.contains("调用面穷尽级"),
        "E-0261 勘正升级注记在档"
    );
    assert!(
        PATHFINDING_MAIN_ALGORITHM.contains("order_validation"),
        "平行验证层落码指针在档"
    );
    assert_eq!(FUN_LINE_SCAN, 0x6f11_5480);
    assert_eq!(FUN_WAYPOINT_CHAIN_VALIDATE, 0x6f11_4340);
    assert_eq!(FUN_WAYPOINT_TRUNCATE, 0x6f11_25b0);
    assert_eq!(FUN_RING_FALLBACK, 0x6f0f_6940);
    assert_eq!(DAT_QUERY_MODE_GLOBAL, 0x6fbc_5fe8);
    assert_eq!(DAT_STEP_LENGTH, 0x6fbb_81d8);
}
