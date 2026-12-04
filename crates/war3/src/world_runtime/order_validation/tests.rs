use super::*;

/// 全通格面（6×5；域外=Blocked 由 cell_pass 承载）。
///
/// 6 列：模式 1 臂 +x 探针 span_h(x, y−1, 2) 在格行 1 的跨越站探 (x,0)
/// 与 (x+1,0)——终点格 (4,1) 的臂探针及 (5,0)，故须 6 列域内。
fn open_grid() -> WalkabilityGrid {
    WalkabilityGrid::new(6, 5, vec![0x00ff_ffff; 30])
}

/// 阻挡一格（row 行 col 列，0x02 位面）。
fn block_cell(grid: &mut WalkabilityGrid, col: u32, row: u32) {
    grid.cells[(row * 6 + col) as usize] = 0x0200_0000 | 0x00ff_ffff;
}

fn to_cell_128(x0: f32, y0: f32) -> impl Fn(f32, f32) -> Option<(i64, i64)> {
    move |x: f32, y: f32| {
        // E-0250 事实D 映射（1 格=128.0；模型用 i64 域免 u32 回卷）。
        // 注意 f32::round=半值远离零（0.5→1），域原点即 (1,1) 形。
        let c = ((x - x0) * (1.0 / 128.0) + 0.5).round();
        let r = ((y - y0) * (1.0 / 128.0) + 0.5).round();
        if !c.is_finite() || !r.is_finite() {
            return None;
        }
        Some((c as i64, r as i64))
    }
}

#[test]
fn direction_bits_match_fun_6f114090() {
    // 8=−x/2=+x/4=+y/1=−y；组合 3/6/9/0xc。
    assert_eq!(direction_bits(&[10.0, 10.0], &[4.0, 10.0]), 8);
    assert_eq!(direction_bits(&[10.0, 10.0], &[16.0, 10.0]), 2);
    assert_eq!(direction_bits(&[10.0, 10.0], &[10.0, 16.0]), 4);
    assert_eq!(direction_bits(&[10.0, 10.0], &[10.0, 4.0]), 1);
    assert_eq!(direction_bits(&[10.0, 10.0], &[16.0, 16.0]), 6); // +x+y
    assert_eq!(direction_bits(&[10.0, 10.0], &[4.0, 4.0]), 9); // −x−y
    assert_eq!(direction_bits(&[10.0, 10.0], &[16.0, 4.0]), 3); // +x−y
    assert_eq!(direction_bits(&[10.0, 10.0], &[4.0, 16.0]), 12); // −x+y
}

#[test]
fn threshold_chain_matches_shape() {
    let (t0, t1, t2) = (1.0, 2.0, 3.0);
    assert_eq!(query_mode_from_threshold(0.5, t0, t1, t2), 0);
    assert_eq!(query_mode_from_threshold(1.5, t0, t1, t2), 1);
    assert_eq!(query_mode_from_threshold(2.5, t0, t1, t2), 2);
    assert_eq!(query_mode_from_threshold(3.5, t0, t1, t2), 3);
    // 边界：≤t0→非 0（asm `t0 <= v` 门）。
    assert_eq!(query_mode_from_threshold(1.0, t0, t1, t2), 1);
    assert_eq!(query_mode_from_threshold(3.0, t0, t1, t2), 3);
}

#[test]
fn line_scan_passes_open_grid_axis_aligned() {
    // 轴对齐整除用例（N2 模型承载；只钉形状与门）。
    // (0,64)→格(1,1)；(448,64)→格(4,1)。跨越站 (2,1)(3,1)(4,1)；臂 1
    // +x=span_h(x, y−1, 2)→行 0 跨度 (2,0)(3,0)/(3,0)(4,0)/(4,0)(5,0)。
    let grid = open_grid();
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    let cell = to_cell_128(0.0, 0.0);
    let r = line_scan_validate(
        &mut probe,
        &[0.0, 64.0],
        &[448.0, 64.0],
        64.0,
        448.0,
        1,
        &cell,
    );
    assert_eq!(r.outcome, LineScanOutcome::Pass);
    assert_eq!(r.rounds, 7);
    assert_eq!(r.probed_cells, vec![(2, 1), (3, 1), (4, 1)]);
}

#[test]
fn line_scan_blocks_on_probe_fail() {
    let mut grid = open_grid();
    block_cell(&mut grid, 2, 0); // 臂探针跨度格（行 0 col2）
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    let cell = to_cell_128(0.0, 0.0);
    let r = line_scan_validate(
        &mut probe,
        &[0.0, 64.0],
        &[448.0, 64.0],
        64.0,
        448.0,
        1,
        &cell,
    );
    assert_eq!(r.outcome, LineScanOutcome::Blocked);
    assert_eq!(r.probed_cells, vec![(2, 1)], "首跨越站臂探针即阻");
}

#[test]
fn line_scan_step_ge_distance_is_auto_pass() {
    let grid = open_grid();
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    let cell = to_cell_128(0.0, 0.0);
    // 步长≥距离→不经循环返 1（dump 门形）。
    let r = line_scan_validate(
        &mut probe,
        &[0.0, 64.0],
        &[448.0, 64.0],
        448.0,
        448.0,
        1,
        &cell,
    );
    assert_eq!(r.outcome, LineScanOutcome::Pass);
    assert_eq!(r.rounds, 0);
    let r = line_scan_validate(
        &mut probe,
        &[0.0, 64.0],
        &[448.0, 64.0],
        600.0,
        448.0,
        1,
        &cell,
    );
    assert_eq!(r.rounds, 0);
}

#[test]
fn line_scan_mode0_is_structured_unproven() {
    let grid = open_grid();
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    let cell = to_cell_128(0.0, 0.0);
    let r = line_scan_validate(
        &mut probe,
        &[0.0, 64.0],
        &[448.0, 64.0],
        64.0,
        448.0,
        0,
        &cell,
    );
    assert_eq!(r.outcome, LineScanOutcome::UnprovenArmMode0);
    // 界外模式→default=Blocked（两壳 default 同形）。
    let r = line_scan_validate(
        &mut probe,
        &[0.0, 64.0],
        &[448.0, 64.0],
        64.0,
        448.0,
        7,
        &cell,
    );
    assert_eq!(r.outcome, LineScanOutcome::Blocked);
}

#[test]
fn waypoint_chain_validate_descends_and_pins_segment() {
    // 链 [wp0..wp3]；起点 (0,64)→格(1,1)；wp2=(384,64) 线跨 (2,1)(3,1)(4,1)。
    let comp = WaypointChainComponent::new(
        vec![[128.0, 64.0], [256.0, 64.0], [384.0, 64.0], [512.0, 64.0]],
        [0.0, 0.0],
        2.0,
    );
    let grid = open_grid();
    let cell = to_cell_128(0.0, 0.0);
    // 全通→0（降序 i=3→1 逐段验证）。
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    assert_eq!(
        waypoint_chain_validate(&comp, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe, &cell),
        0
    );
    // (2,0) 阻挡：降序首验段 i=3（wp2 线首跨 (2,1) 臂探 (2,0)(3,0)）即阻→返 3。
    let mut grid2 = open_grid();
    block_cell(&mut grid2, 2, 0);
    let mut probe2 = WalkabilityProbe::new(&grid2, 0x02);
    assert_eq!(
        waypoint_chain_validate(&comp, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe2, &cell),
        3
    );
}

#[test]
fn waypoint_truncate_writes_back_and_outputs() {
    // 全通→段数写回 0，输出=航点[0]（无 −8 偏移面）。
    let mut comp = WaypointChainComponent::new(
        vec![[128.0, 64.0], [256.0, 64.0], [512.0, 64.0]],
        [0.0, 0.0],
        2.0,
    );
    let grid = open_grid();
    let mut probe = WalkabilityProbe::new(&grid, 0x02);
    let cell = to_cell_128(0.0, 0.0);
    let out = waypoint_truncate(&mut comp, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe, &cell);
    assert_eq!(out, Some([128.0, 64.0]));
    assert_eq!(comp.segment_count, 0);
    // 段 i=2（wp1=(256,64) 线跨 (2,1)(3,1)）臂探 (3,0) 阻→写回段号 2，
    // 输出=航点[2]=(512,64)（降序首验段即该段）。
    let mut grid2 = open_grid();
    block_cell(&mut grid2, 3, 0);
    let mut comp2 = WaypointChainComponent::new(
        vec![[128.0, 64.0], [256.0, 64.0], [512.0, 64.0]],
        [0.0, 0.0],
        2.0,
    );
    let mut probe2 = WalkabilityProbe::new(&grid2, 0x02);
    let out2 = waypoint_truncate(&mut comp2, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe2, &cell);
    assert_eq!(comp2.segment_count, 2);
    assert_eq!(out2, Some([512.0, 64.0]));
}

/// 目标 (256,64)→格 (3,1)（round-half-away：2.5→3）。环扫探针=点形派发
/// →模式 2 default 臂=3×3 块探针（每探针查 (x−1,y−1)..(x+1,y+1)）。
#[test]
fn ring_fallback_probes_target_first_then_ring() {
    // 目标格通→TargetDirect（直查=点形派发 dir=0+派生模式 2=块探针）。
    let args = || RingFallbackArgs {
        target: [256.0, 64.0],
        target_bounds_max: [1024.0, 1024.0],
        body_mode: 0,
        speed_form: 2.0,
        thresholds: [1.0, 2.0, 3.0],
        budget: 8,
        predicate: None,
        output_form: 1,
        wall_offset_pair: [7.0, 9.0],
    };
    let mut probe = RecordingProbe::default();
    for c in 2..5i64 {
        for r in 0..3i64 {
            probe.cell_results.insert((c, r), ProbeOutcome::Pass);
        }
    }
    let mut flag = 0u32;
    let cell = to_cell_128(0.0, 0.0);
    let r = ring_fallback(&args(), &mut flag, &mut probe, &cell);
    assert_eq!(r, RingFallbackResult::TargetDirect([256.0, 64.0]));
    assert_eq!(flag, 0, "旗恢复");
    assert_eq!(
        probe.calls[0],
        (2, 0, (3, 1), ProbeOutcome::Pass),
        "直查=点形派发（dir=0）+派生模式 2（块探针臂 (2,0)..(4,2)）"
    );

    // 目标格块阻→环扫命中 (1,0)（探针级脚本钉序：每探针点覆写结局）。
    let mut probe2 = RecordingProbe::default();
    for (c, o) in [
        ((0i64, 1i64), ProbeOutcome::Blocked),
        ((-1, 1), ProbeOutcome::Blocked),
        ((1, 1), ProbeOutcome::Blocked),
        ((1, 2), ProbeOutcome::Blocked),
        ((0, 2), ProbeOutcome::Blocked),
        ((-1, 2), ProbeOutcome::Blocked),
        ((-2, 2), ProbeOutcome::Blocked),
        ((-2, 1), ProbeOutcome::Blocked),
        ((-2, 0), ProbeOutcome::Blocked),
        ((-1, 0), ProbeOutcome::Blocked),
        ((0, 0), ProbeOutcome::Blocked),
        ((1, 0), ProbeOutcome::Pass),
    ] {
        probe2.probe_overrides.insert(c, o);
    }
    let mut flag2 = 5u32;
    let r2 = ring_fallback(&args(), &mut flag2, &mut probe2, &cell);
    assert_eq!(r2, RingFallbackResult::RingPoint([1.0, 0.0]));
    assert_eq!(flag2, 5, "旗恢复");
    // 访问序钉值（体 0=A,B,C,D 轮转；q=base−k/半径对）：
    // 首轮 q=[2,0,1,1] 四守卫全败=零探针；次轮 q=[1,−1,2,2]：
    // A 扫 y=1 x:0,−1 → B 败守卫 → C 扫 y=q0=1 x:0,(1)；
    // 三轮 q=[0,−2,3,3]：A 扫 y=2 x:1..−2 → B 扫 x=−2 y:1,0 →
    // C 扫 y=0 x:−1..(1) 命中。
    assert_eq!(
        probe2.calls.iter().map(|c| c.2).collect::<Vec<_>>(),
        vec![
            (3, 1),
            (0, 1),
            (-1, 1),
            (0, 1),
            (1, 1),
            (1, 2),
            (0, 2),
            (-1, 2),
            (-2, 2),
            (-2, 1),
            (-2, 0),
            (-1, 0),
            (0, 0),
            (1, 0)
        ]
    );
}

#[test]
fn ring_body_rotation_changes_first_sweep() {
    // 体 1=B,C,D,A：首轮 q=[2,0,1,1] 四守卫全败；次轮 q=[1,−1,2,2]：
    // B 败守卫→C 先扫 (0,1),(1,1)→D 败→A 扫 (0,1),(−1,1)——体 0 的 A
    // 先行，序差=模式轮转直证。三轮 B 先扫 (−2,1)。
    let mut probe_b = RecordingProbe::default();
    for (c, o) in [
        ((0i64, 1i64), ProbeOutcome::Blocked),
        ((1, 1), ProbeOutcome::Blocked),
        ((-1, 1), ProbeOutcome::Blocked),
        ((-2, 1), ProbeOutcome::Blocked),
        ((-2, 0), ProbeOutcome::Blocked),
        ((-1, 0), ProbeOutcome::Blocked),
        ((0, 0), ProbeOutcome::Blocked),
        ((1, 0), ProbeOutcome::Pass),
    ] {
        probe_b.probe_overrides.insert(c, o);
    }
    let mut flag = 0u32;
    let args = RingFallbackArgs {
        target: [256.0, 64.0],
        target_bounds_max: [1024.0, 1024.0],
        body_mode: 1,
        speed_form: 2.0,
        thresholds: [1.0, 2.0, 3.0],
        budget: 8,
        predicate: None,
        output_form: 1,
        wall_offset_pair: [7.0, 9.0],
    };
    let cell = to_cell_128(0.0, 0.0);
    let r = ring_fallback(&args, &mut flag, &mut probe_b, &cell);
    assert_eq!(r, RingFallbackResult::RingPoint([1.0, 0.0]));
    assert_eq!(
        probe_b.calls.iter().map(|c| c.2).collect::<Vec<_>>(),
        vec![
            (3, 1),
            (0, 1),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-2, 1),
            (-2, 0),
            (-1, 0),
            (0, 0),
            (1, 0)
        ]
    );
}

#[test]
fn ring_fallback_gives_up_on_budget_exhaustion() {
    let mut probe = RecordingProbe::default(); // 全阻挡
    let mut flag = 3u32;
    let args = RingFallbackArgs {
        target: [256.0, 64.0],
        target_bounds_max: [1024.0, 1024.0],
        body_mode: 0,
        speed_form: 2.0,
        thresholds: [1.0, 2.0, 3.0],
        budget: 3,
        predicate: None,
        output_form: 1,
        wall_offset_pair: [7.0, 9.0],
    };
    let cell = to_cell_128(0.0, 0.0);
    let r = ring_fallback(&args, &mut flag, &mut probe, &cell);
    assert_eq!(r, RingFallbackResult::GiveUp);
    assert_eq!(flag, 3, "放弃站恢复旗");
    // 预算 3：直查败 −1（1 调用）；环轮 1（q=[2,0,1,1] 零探针）−1；
    // 环轮 2（q=[1,−1,2,2] 四探针：A×2+C×2）−1；环轮 3 顶=0 放弃。
    assert_eq!(probe.calls.len(), 5);
}

#[test]
fn revalidate_blocked_snaps_via_wall_offset_form() {
    // 直查探针=现位格块探针（FUN_6f11c7d0 逐值：FUN_6f0f5ad0(&现位,…)
    // 现位 (64,64)→格(1,1)，模式 2 点形=块探针 (0,0)..(2,2)）。
    let open_block = || {
        let mut p = RecordingProbe::default();
        for c in 0..3i64 {
            for r in 0..3i64 {
                p.cell_results.insert((c, r), ProbeOutcome::Pass);
            }
        }
        p
    };
    let cell = to_cell_128(0.0, 0.0);
    // 现位块通→直查过→返 0 无动作（目标不入直查）。
    let mut probe = open_block();
    let mut flag = 1u32;
    let mut writes: Vec<[f32; 2]> = Vec::new();
    let o1 = revalidate_target(
        2.0,
        &[1.0, 2.0, 3.0],
        &[64.0, 64.0],
        &[256.0, 64.0],
        [1024.0, 1024.0],
        0,
        8,
        None,
        [7.0, 9.0],
        &mut flag,
        &mut probe,
        &cell,
        |p| writes.push(p),
    );
    assert!(!o1.was_blocked);
    assert_eq!(o1.direct_probe, ProbeOutcome::Pass);
    assert!(writes.is_empty());
    // 现位块阻+预算 1→直查败 −1→环顶=0 放弃（(0,0)→格(1,1) 九格块阻）。
    let mut probe2 = RecordingProbe::default();
    let mut flag2 = 2u32;
    let mut writes2: Vec<[f32; 2]> = Vec::new();
    let o2 = revalidate_target(
        2.0,
        &[1.0, 2.0, 3.0],
        &[0.0, 0.0],
        &[256.0, 64.0],
        [1024.0, 1024.0],
        0,
        1,
        None,
        [7.0, 9.0],
        &mut flag2,
        &mut probe2,
        &cell,
        |p| writes2.push(p),
    );
    assert!(o2.was_blocked);
    assert_eq!(o2.fallback, Some(RingFallbackResult::GiveUp));
    assert!(!o2.wrote_position);
    assert!(writes2.is_empty());
    assert_eq!(flag2, 2, "放弃站恢复旗");
    // 现位块阻+环扫命中（形 0）→写站=贴墙偏移对（N8 显式供给）。
    // 回退基格=目标 (256,64)→(3,1)；环扫探针脚本：轮 2 A 扫首探 (0,1) 命中。
    let mut probe3 = RecordingProbe::default();
    probe3.probe_overrides.insert((0, 1), ProbeOutcome::Pass);
    let mut flag3 = 0u32;
    let mut writes3: Vec<[f32; 2]> = Vec::new();
    let o3 = revalidate_target(
        2.0,
        &[1.0, 2.0, 3.0],
        &[0.0, 0.0],
        &[256.0, 64.0],
        [1024.0, 1024.0],
        0,
        8,
        None,
        [7.0, 9.0],
        &mut flag3,
        &mut probe3,
        &cell,
        |p| writes3.push(p),
    );
    assert!(o3.was_blocked);
    assert!(o3.wrote_position);
    assert_eq!(
        o3.written_position,
        Some([7.0, 9.0]),
        "形 0=贴墙偏移对（显式供给）"
    );
    assert_eq!(writes3, vec![[7.0, 9.0]]);
}
