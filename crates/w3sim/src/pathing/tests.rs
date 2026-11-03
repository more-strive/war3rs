//! 寻路 v1 单元测试：直线/L 绕行/不切角/不可达部分路径/确定性

use super::*;

/// 全可走 w×h 网格
fn open_grid(w: usize, h: usize) -> (Vec<u8>, usize, usize) {
    (vec![1; w * h], w, h)
}

fn grid<'a>(cells: &'a [u8], w: usize, h: usize) -> PathGrid<'a> {
    PathGrid {
        width: w,
        height: h,
        cells,
    }
}

/// 造一张全可走网格再按 (x, y) 列表挖墙
fn grid_with(w: usize, h: usize, walls: &[(i32, i32)]) -> (Vec<u8>, usize, usize) {
    let mut c = vec![1u8; w * h];
    for &(x, y) in walls {
        c[y as usize * w + x as usize] = 0;
    }
    (c, w, h)
}

#[test]
fn straight_path_simplified_to_single_waypoint() {
    let (c, w, h) = open_grid(16, 16);
    let g = grid(&c, w, h);
    // 完全开阔地：任意两点直线可走 → 拉直后只剩终点一个拐点
    match find_path(&g, (2, 2), (13, 13)) {
        PathResult::Complete(v) => assert_eq!(v, vec![(13, 13)]),
        other => panic!("期望 Complete，得到 {other:?}"),
    }
}

#[test]
fn same_cell_is_empty_complete() {
    let (c, w, h) = open_grid(8, 8);
    let g = grid(&c, w, h);
    assert!(matches!(
        find_path(&g, (3, 3), (3, 3)),
        PathResult::Complete(ref v) if v.is_empty()
    ));
}

#[test]
fn wall_detour_l_shape() {
    // 竖墙 x=4（y=1..=6），缺口在 y=0：从 (2,3) 到 (6,3) 必须绕南端
    let walls: Vec<(i32, i32)> = (1..=6).map(|y| (4, y)).collect();
    let (c, w, h) = grid_with(9, 9, &walls);
    let g = grid(&c, w, h);
    let path = match find_path(&g, (2, 3), (6, 3)) {
        PathResult::Complete(v) => v,
        other => panic!("期望 Complete，得到 {other:?}"),
    };
    // 终点在路径上；路径不穿墙
    assert_eq!(*path.last().unwrap(), (6, 3));
    assert!(
        path.iter().all(|&(x, y)| x != 4 || y == 0),
        "路径穿墙: {path:?}"
    );
    // 拉直后应是少数几个拐点（绕行：缺口格 + 终点，或更少）
    assert!(path.len() <= 3, "拐点过多（拉直失效）: {path:?}");
}

#[test]
fn diagonal_never_cuts_corners() {
    // 通道宽 1：x=3..=6 的走廊 y=4，两侧全墙。
    // 从 (2,4) 到 (8,4) 只能直走——任何斜跨都会踩进墙或擦角
    let mut walls = Vec::new();
    for x in 2..=7 {
        for y in 2..=6 {
            if y == 4 {
                continue; // 走廊本身
            }
            if x == 2 || x == 7 {
                continue; // 起终点两侧留地
            }
            walls.push((x, y));
        }
    }
    let (c, w, h) = grid_with(10, 10, &walls);
    let g = grid(&c, w, h);
    let path = match find_path(&g, (2, 4), (7, 4)) {
        PathResult::Complete(v) => v,
        other => panic!("期望 Complete，得到 {other:?}"),
    };
    // 走廊内每格 y=4（一有斜步 y 就会偏离且踩墙）
    assert!(
        path.iter().all(|&(_, y)| y == 4),
        "走廊路径出现斜跨: {path:?}"
    );
}

#[test]
fn unreachable_goal_gives_partial_to_nearest() {
    // 目标封在 3×3 墙箱中心，入口无
    let mut walls = Vec::new();
    for x in 5..=7 {
        for y in 5..=7 {
            if x == 6 && y == 6 {
                continue; // 箱心 = 目标
            }
            walls.push((x, y));
        }
    }
    let (c, w, h) = grid_with(12, 12, &walls);
    let g = grid(&c, w, h);
    match find_path(&g, (1, 1), (6, 6)) {
        PathResult::Partial(v) => {
            // 箱心 (6,6) 的 8 邻全是墙格 → 最近可达格的切比雪夫距离 = 2
            let last = v.last().copied();
            let d = |p: (i32, i32)| (p.0 - 6).abs().max((p.1 - 6).abs());
            assert!(d(last.unwrap()) == 2, "部分路径未贴近目标: {v:?}");
        }
        other => panic!("期望 Partial，得到 {other:?}"),
    }
}

#[test]
fn start_in_wall_is_no_start() {
    let (c, w, h) = grid_with(8, 8, &[(2, 2)]);
    let g = grid(&c, w, h);
    assert!(matches!(find_path(&g, (2, 2), (5, 5)), PathResult::NoStart));
}

#[test]
fn deterministic_across_runs() {
    // 复杂障碍：同输入两次全量寻路，结果逐格相同
    let mut walls = Vec::new();
    for y in 0..30 {
        if y % 6 < 3 {
            walls.push((y + 2, y % 30)); // 伪随机但固定的墙点
        }
    }
    let (c, w, h) = grid_with(32, 32, &walls);
    let g = grid(&c, w, h);
    let fmt = |r: &PathResult| match r {
        PathResult::Complete(v) | PathResult::Partial(v) => format!("{v:?}"),
        PathResult::NoStart => "NoStart".into(),
    };
    let mut queries = Vec::new();
    for y in 0..32 {
        queries.push(((0, y), (31, 31 - y)));
    }
    for (s, e) in queries {
        let a = fmt(&find_path(&g, s, e));
        let b = fmt(&find_path(&g, s, e));
        assert_eq!(a, b, "同输入两次寻路不一致: {s:?} -> {e:?}");
    }
}

#[test]
fn line_walkable_matches_corner_rule() {
    let (c, w, h) = grid_with(8, 8, &[(4, 3), (3, 4)]);
    let g = grid(&c, w, h);
    // (3,3) 到 (4,4) 的斜线擦过两个墙格的夹角——按不切角规则不可走
    assert!(!line_walkable(&g, (3, 3), (4, 4)));
    // (2,2) 到 (6,6) 的长斜线同样过夹角
    assert!(!line_walkable(&g, (2, 2), (6, 6)));
    // 空旷对角线可走
    assert!(line_walkable(&g, (0, 0), (2, 2)));
    // 水平穿墙不可走
    assert!(!line_walkable(&g, (2, 3), (6, 3)));
}

#[test]
fn budget_is_a_fuse_not_a_toll() {
    // 小图正常路径远不到预算：64×64 竞技场规模连通即可得 Complete
    let (c, w, h) = open_grid(64, 64);
    let g = grid(&c, w, h);
    assert!(matches!(
        find_path(&g, (0, 0), (63, 63)),
        PathResult::Complete(_)
    ));
}
