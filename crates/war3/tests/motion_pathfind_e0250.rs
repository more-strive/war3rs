//! E-0250 增补七「落码契约」C24..C27 验收（B8-W 写码窗，2026-12-01；纯消费零新
//! REA job、零 War3.exe 启动）。
//!
//! V-PF-01..04 的逐位向量机械解析自在库产物 `evidence/summaries/e0250i-pathev-emu.txt`
//! （unicorn 跑 Game.dll 真实字节的三场景父链与 octile 钉值；输出 sha256
//! `53032ff9…0312`），不手算不手抄：
//!
//! - **V-PF-01 octile_h 钉值**：产物 8 组 `(dx, dy) -> h` 全量逐位相等（含
//!   `h(16,0)=240`、`h(0,9)=135`、`h(7,7)=140`、`h(1,1)=20`）及对称性检查；
//! - **V-PF-02 场景 A 直行真字节父链**：768×384 格网 `(134,249) -> (150,249)`，
//!   链长 17、全在 `y=249`、起节点 `h=240`、每步 `g` 差∈{15,21}、每个节点
//!   `(cell, g, h)` 与产物逐位一致；
//! - **V-PF-03 场景 B 绕障真字节父链**：竖墙列 142 行 240..259（20 格 `0x01ffffff`
//!   + mask `0xff000000`），链长 23、绕到 `y=239` 零穿墙、每步 `g` 差∈{15,21}、
//!   与产物父链逐位对拍；
//! - **V-PF-04 场景 C 穿障真字节父链**：同墙留缺口 `(142,245)`（19 格实心），
//!   链长 17、经缺口 `(142,245)` 零穿实心墙、与产物父链逐位对拍；
//! - **V-PF-05 预算耗尽截断**：小预算截断于 `iterations == budget`，返回最佳近似
//!   节点（`[pf+0x9c]`）而非死循环或假到达；
//! - **V-PF-06 C25 格编码与覆盖链阻挡接口**：`FUN_6f0f5100` 域外/高字节掩码/
//!   低 24 位 `0xffffff` 快径/覆盖链 `0x02` 缓存跳过/`0x01` 对象掩码阻挡与外部
//!   hook 检查接口；
//! - **V-PF-07 C27 上下文复位与重算节流门**：`CLrPath` `FUN_6f1127b0` 复位初值→
//!   懒建 `0x138802bc`、`CPoPos` 哨兵 `-128000.5` 位型 `0xc7fa0040`、16×0x70
//!   静态零调度表与 `FUN_6f114a60` 门、`FUN_6f115060` 节流槽间隔与回卷处理；
//! - **V-PF-08 放置链单位支 0x2c 延迟条目环与谓词 `FUN_6f11b550`**：环计数增减、
//!   距离谓词 `dist <= max_grid_dist` 边界、内层谓词短路，以及搜索核 `FUN_6f0f6940`
//!   与足迹 `[rec+0xcc]` 显式返回 `Unsupported`；
//! - **V-PF-09 C24 与 `motion_walk` 绕障瞄点切换联调**：无网格时零回归直行，装有
//!   场景 B 竖墙网格时按 A/B 航点逐段切换瞄点绕行墙顶 `y=239`、全程零穿墙格并最终
//!   入半径到达目标。
//! - **V-PF-10 四档扩展**：E-0261 `6f0f7ff0/8110/8240/8370` 与 E-0250
//!   `6f0f5460` 的静态契约，覆盖半径阈值、采样角边、分配顺序及域外阻挡。

use std::collections::BTreeSet;

use war3::world_runtime::motion_convert::world_to_provider;
use war3::world_runtime::motion_mapdomain::MapDomainRect;
use war3::world_runtime::motion_pathfind::{
    octile_h, placement_distance_predicate_b550, try_footprint_lookup, try_unit_placement_search,
    AStarSearchResult, CPoPosResetState, LrPathContext, MoveTypeDispatchTable, OverlayObject,
    PassableContext, PathGrid, Pathfinder, PlacementDeferredEntry, PlacementDeferredRing,
    RecalcThrottle, RingRect, WaypointPath, CELL_EMPTY_WALKABLE, CELL_TAG_OBJECT,
    CELL_TAG_SEARCH_CACHE, CLRPATH_CLUSTER_FLAG_OR, CLRPATH_RESET_A_INDEX_74,
    CLRPATH_RESET_B_INDEX_78, CLRPATH_RESET_CAP_48, CLRPATH_RESET_CAP_68, CLRPATH_RESET_FLAGS_88,
    CLRPATH_RESET_WORD_84_INIT, CLRPATH_RESET_WORD_84_LAZY, COST_DIAG, COST_ORTHO, CPOPOS_SENTINEL,
    CPOPOS_SENTINEL_BITS, DEFAULT_GRID_HEIGHT, DEFAULT_GRID_WIDTH, DEFAULT_SEARCH_BUDGET,
    DEFAULT_THROTTLE_INTERVALS, FN_PLACE_PREDICATE, MOVE_TYPE_DISPATCH_COUNT, MOVE_TYPE_ENTRY_SIZE,
    PLACE_DEFERRED_ENTRY_SIZE,
};
use war3::world_runtime::motion_walk::UnitWalkRuntime;

const PRODUCT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0250i-pathev-emu.txt"
);

#[test]
fn v_pf_10_radius_tiers_expand_from_their_own_perimeters() {
    let radii_and_perimeters = [
        (0.0, -1, 1, 8),
        (f32::from_bits(0.5_f32.to_bits() - 1), -1, 1, 8),
        (0.5, -2, 1, 12),
        (f32::from_bits(1.0_f32.to_bits() - 1), -2, 1, 12),
        (1.0, -2, 2, 16),
        (f32::from_bits(1.5_f32.to_bits() - 1), -2, 2, 16),
        (1.5, -3, 2, 20),
    ];
    let mut pathfinder = Pathfinder::new();
    let start = (6, 6);
    let goal = (11, 11);
    let all = [
        (5, 5),
        (6, 5),
        (7, 5),
        (5, 6),
        (7, 6),
        (5, 7),
        (6, 7),
        (7, 7),
    ];
    for (radius, first, last, calls) in radii_and_perimeters {
        let cases: [(_, &[_]); 5] = [
            ((0, 0), &all),                                                 // 环内格不参与扩展。
            ((first, first), &all[1..]),     // 左上角只影响左上邻位。
            ((first + 1, first), &all[3..]), // 上边内部影响三个向上邻位。
            ((last, last), &all[..7]),       // 右下角只影响右下邻位。
            ((first, last - 1), &[all[1], all[2], all[4], all[6], all[7]]), // 左边内部。
        ];
        for ((dx, dy), expected) in cases {
            let mut grid = PathGrid::new(12, 12);
            assert!(grid.set_high_tag_blocked((start.0 + dx) as u32, (start.1 + dy) as u32));
            let result =
                pathfinder.search_cells_with_radius(&mut grid, start, goal, 0x0100_0000, 1, radius);
            assert_eq!(result.stats.expand_calls, 1);
            assert_eq!(result.stats.cell_passable_calls, calls, "radius={radius}");
            let allocated: Vec<_> = result.nodes[2..]
                .iter()
                .map(|node| (node.x, node.y))
                .collect();
            assert_eq!(allocated, expected, "radius={radius}, blocker=({dx},{dy})");
        }
    }

    let mut grid = PathGrid::new(12, 12);
    let result = pathfinder.search_cells_with_radius(&mut grid, (1, 1), goal, 0x0100_0000, 1, 0.5);
    let allocated: Vec<_> = result.nodes[2..]
        .iter()
        .map(|node| (node.x, node.y))
        .collect();
    assert_eq!(allocated, [(2, 1), (1, 2), (2, 2)]);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChainRow {
    idx: u32,
    cx: i32,
    cy: i32,
    key: u32,
    g: u32,
    h: u32,
    parent: u32,
}

#[derive(Debug)]
struct ParsedProduct {
    octile_pins: Vec<(i32, i32, u32)>,
    chain_a: Vec<ChainRow>,
    chain_b: Vec<ChainRow>,
    chain_c: Vec<ChainRow>,
    scene_a_iterations: u32,
    scene_a_heap_size: usize,
    scene_a_budget: u32,
    scene_a_expand_total: u32,
    scene_a_passable_total: u32,
    scene_b_expand_total: u32,
    scene_b_passable_total: u32,
    scene_c_expand_total: u32,
    scene_c_passable_total: u32,
}

fn parse_u32_after(s: &str, key: &str) -> u32 {
    let i = s
        .find(key)
        .unwrap_or_else(|| panic!("missing {key:?} in {s:?}"))
        + key.len();
    let tok: String = s[i..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    if tok == "-1" {
        u32::MAX
    } else {
        tok.parse()
            .unwrap_or_else(|e| panic!("u32({tok:?}) from {s:?}: {e}"))
    }
}

fn parse_chain_row(line: &str) -> ChainRow {
    // Example: "  idx=1   cell=(150,249) key=2 g=240 h=0 parent=50"
    let idx = parse_u32_after(line, "idx=");
    let ci = line.find("cell=(").unwrap() + "cell=(".len();
    let ce = line[ci..].find(')').unwrap() + ci;
    let mut xy = line[ci..ce]
        .split(',')
        .map(|p| p.trim().parse::<i32>().unwrap());
    let cx = xy.next().unwrap();
    let cy = xy.next().unwrap();
    let key = parse_u32_after(line, "key=");
    let g = parse_u32_after(line, "g=");
    let h = parse_u32_after(line, "h=");
    let parent = parse_u32_after(line, "parent=");
    ChainRow {
        idx,
        cx,
        cy,
        key,
        g,
        h,
        parent,
    }
}

fn parse_product() -> ParsedProduct {
    let text = std::fs::read_to_string(PRODUCT).expect("e0250i-pathev-emu.txt 在仓");
    assert!(
        text.contains(
            "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
        ),
        "产物目标 Game.dll 哈希校验"
    );

    let mut octile_pins = Vec::new();
    let mut chain_a = Vec::new();
    let mut chain_b = Vec::new();
    let mut chain_c = Vec::new();
    let mut scene_a_iterations = 0;
    let mut scene_a_heap_size = 0;
    let mut scene_a_budget = 0;
    let mut scene_a_expand_total = 0;
    let mut scene_a_passable_total = 0;
    let mut scene_b_expand_total = 0;
    let mut scene_b_passable_total = 0;
    let mut scene_c_expand_total = 0;
    let mut scene_c_passable_total = 0;

    let mut section = "";
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("==== octile") {
            section = "octile";
            continue;
        }
        if trimmed.starts_with("==== 场景 A 直行") {
            section = "scene_a";
            continue;
        }
        if trimmed.starts_with("==== 场景 A 父链") {
            section = "chain_a";
            continue;
        }
        if trimmed.starts_with("==== 场景 B") {
            section = "chain_b";
            continue;
        }
        if trimmed.starts_with("==== 场景 C") {
            section = "chain_c";
            continue;
        }
        if trimmed.starts_with("==== 零页") {
            section = "";
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("h(dx=") {
            if section == "octile" {
                let dxi = rest.find(",dy=").unwrap();
                let dx: i32 = rest[..dxi].parse().unwrap();
                let rest2 = &rest[dxi + ",dy=".len()..];
                let dyi = rest2.find(") = ").unwrap();
                let dy: i32 = rest2[..dyi].parse().unwrap();
                let h: u32 = rest2[dyi + ") = ".len()..].trim().parse().unwrap();
                octile_pins.push((dx, dy, h));
            }
        }
        if trimmed.starts_with("A* 构建链真实调用：") && section == "scene_a" {
            scene_a_expand_total = parse_u32_after(trimmed, "f7ec0=");
            scene_a_passable_total = parse_u32_after(trimmed, "f5100=");
        }
        if trimmed.starts_with("A* 扩展 f7ec0=") {
            match section {
                "chain_b" => {
                    scene_b_expand_total = parse_u32_after(trimmed, "f7ec0=");
                    scene_b_passable_total = parse_u32_after(trimmed, "f5100=");
                }
                "chain_c" => {
                    scene_c_expand_total = parse_u32_after(trimmed, "f7ec0=");
                    scene_c_passable_total = parse_u32_after(trimmed, "f5100=");
                }
                _ => {}
            }
        }
        if trimmed.starts_with("预算[pf+0x68]=") {
            let p1 = trimmed.find('（').unwrap() + '（'.len_utf8();
            let p2 = trimmed[p1..].find('）').unwrap() + p1;
            scene_a_budget = trimmed[p1..p2].parse().unwrap();
        }
        if trimmed.starts_with("重算后迭代计数[pf+0x6c]=") {
            scene_a_iterations = parse_u32_after(trimmed, "重算后迭代计数[pf+0x6c]=");
            scene_a_heap_size = parse_u32_after(trimmed, "堆规模[pf+0x60]=") as usize;
        }
        if trimmed.starts_with("idx=") {
            let row = parse_chain_row(trimmed);
            match section {
                "chain_a" => chain_a.push(row),
                "chain_b" => chain_b.push(row),
                "chain_c" => chain_c.push(row),
                _ => {}
            }
        }
    }

    assert_eq!(octile_pins.len(), 8, "产物应含 8 组 octile 钉值");
    assert_eq!(chain_a.len(), 17, "场景 A 父链应为 17 节点");
    assert_eq!(chain_b.len(), 23, "场景 B 父链应为 23 节点");
    assert_eq!(chain_c.len(), 17, "场景 C 父链应为 17 节点");

    ParsedProduct {
        octile_pins,
        chain_a,
        chain_b,
        chain_c,
        scene_a_iterations,
        scene_a_heap_size,
        scene_a_budget,
        scene_a_expand_total,
        scene_a_passable_total,
        scene_b_expand_total,
        scene_b_passable_total,
        scene_c_expand_total,
        scene_c_passable_total,
    }
}

fn assert_chain_matches_product(label: &str, res: &AStarSearchResult, expected: &[ChainRow]) {
    assert!(res.reached_goal, "{label}: 必须到达目标");
    assert!(!res.budget_exhausted, "{label}: 700 预算不应耗尽");
    assert_eq!(
        res.parent_chain.len(),
        expected.len(),
        "{label}: 父链长度不符"
    );

    // 1. 起节点 g=0, parent=-1, h 逐位相等
    let start = &res.nodes[res.start_node as usize];
    let exp_start = expected.last().unwrap();
    assert_eq!(start.g, 0, "{label}: 起节点 g=0");
    assert_eq!(start.parent, u32::MAX, "{label}: 起节点 parent=-1");
    assert_eq!(
        start.h, exp_start.h,
        "{label}: 起节点 h 须与真字节产物逐位相等"
    );

    // 2. 父链相邻步进 g 差 ∈ {15, 21}，且每步 (cell, g, h) 逐位匹配真字节产物
    for (step_idx, (&node_idx, exp)) in res.parent_chain.iter().zip(expected.iter()).enumerate() {
        let n = &res.nodes[node_idx as usize];
        assert_eq!(
            (n.x, n.y),
            (exp.cx, exp.cy),
            "{label}[{step_idx}]: 格坐标不符 (got ({},{}), exp ({},{}))",
            n.x,
            n.y,
            exp.cx,
            exp.cy
        );
        assert_eq!(
            n.g, exp.g,
            "{label}[{step_idx}] cell=({},{}): g 不符",
            n.x, n.y
        );
        assert_eq!(
            n.h, exp.h,
            "{label}[{step_idx}] cell=({},{}): h 不符",
            n.x, n.y
        );
        assert_eq!(
            node_idx, exp.idx,
            "{label}[{step_idx}] cell=({},{}): 节点分配下标不符",
            n.x, n.y
        );
        assert_eq!(
            n.key, exp.key,
            "{label}[{step_idx}] cell=({},{}): 节点 key 计数不符",
            n.x, n.y
        );
        assert_eq!(
            n.parent, exp.parent,
            "{label}[{step_idx}] cell=({},{}): 父指针下标不符",
            n.x, n.y
        );
    }

    for pair in res.parent_chain.windows(2) {
        let child = &res.nodes[pair[0] as usize];
        let parent = &res.nodes[pair[1] as usize];
        let dg = child.g - parent.g;
        assert!(
            dg == COST_ORTHO || dg == COST_DIAG,
            "{label}: 边权步进非法 dg={dg}"
        );
    }
}

#[test]
fn v_pf_01_octile_h_exact_pins() {
    let prod = parse_product();
    for &(dx, dy, exp_h) in &prod.octile_pins {
        assert_eq!(octile_h(dx, dy), exp_h, "octile_h({dx}, {dy})");
        assert_eq!(octile_h(-dx, dy), exp_h, "octile_h(-{dx}, {dy})");
        assert_eq!(octile_h(dx, -dy), exp_h, "octile_h({dx}, -{dy})");
        assert_eq!(octile_h(dy, dx), exp_h, "octile_h({dy}, {dx}) 对称");
    }
    // 契约四固定钉值
    assert_eq!(octile_h(16, 0), 240);
    assert_eq!(octile_h(0, 9), 135);
    assert_eq!(octile_h(7, 7), 140);
    assert_eq!(octile_h(1, 1), 20);
    assert_eq!(octile_h(0, 0), 0);
}

#[test]
fn v_pf_02_scene_a_straight_exact_parent_chain() {
    let prod = parse_product();
    let mut grid = PathGrid::new_default();
    assert_eq!(grid.width(), DEFAULT_GRID_WIDTH);
    assert_eq!(grid.height(), DEFAULT_GRID_HEIGHT);
    assert_eq!(grid.get_cell(134, 249), Some(CELL_EMPTY_WALKABLE));

    let mut pf = Pathfinder::new();
    let res = pf.search_cells(&mut grid, (134, 249), (150, 249), 0, prod.scene_a_budget);
    assert_eq!(res.budget, DEFAULT_SEARCH_BUDGET);
    assert_eq!(res.iterations, prod.scene_a_iterations);
    assert_eq!(res.heap_size, prod.scene_a_heap_size);
    // 产物中 8 帧触发两次重算（f74b0=2），单次计数为总计一半
    assert_eq!(res.stats.expand_calls * 2, prod.scene_a_expand_total);
    assert_eq!(
        res.stats.cell_passable_calls * 2,
        prod.scene_a_passable_total
    );
    assert_chain_matches_product("scene_a_straight", &res, &prod.chain_a);
    assert!(
        res.chain_cells().iter().all(|&(_x, y)| y == 249),
        "直行 17 节点须全在 y=249"
    );
}

#[test]
fn v_pf_03_scene_b_detour_wall_exact_parent_chain() {
    let prod = parse_product();
    let mut grid = PathGrid::new_default();
    let wall: BTreeSet<(i32, i32)> = (240..260).map(|y| (142, y)).collect();
    for &(wx, wy) in &wall {
        assert!(grid.set_high_tag_blocked(wx as u32, wy as u32));
    }

    let mut pf = Pathfinder::new();
    let res = pf.search_cells(
        &mut grid,
        (134, 249),
        (150, 249),
        0xff00_0000,
        DEFAULT_SEARCH_BUDGET,
    );
    assert_eq!(res.stats.expand_calls * 2, prod.scene_b_expand_total);
    assert_eq!(
        res.stats.cell_passable_calls * 2,
        prod.scene_b_passable_total
    );
    assert_chain_matches_product("scene_b_detour", &res, &prod.chain_b);
    let cells = res.chain_cells();
    assert!(
        cells.iter().all(|c| !wall.contains(c)),
        "绕障路径必须零穿墙"
    );
    let min_y = cells.iter().map(|&(_x, y)| y).min().unwrap();
    assert_eq!(min_y, 239, "绕障路径须绕行墙顶 y=239");
}

#[test]
fn v_pf_04_scene_c_gap_wall_exact_parent_chain() {
    let prod = parse_product();
    let mut grid = PathGrid::new_default();
    let wall: BTreeSet<(i32, i32)> = (240..260).filter(|&y| y != 245).map(|y| (142, y)).collect();
    for &(wx, wy) in &wall {
        assert!(grid.set_high_tag_blocked(wx as u32, wy as u32));
    }

    let mut pf = Pathfinder::new();
    let res = pf.search_cells(
        &mut grid,
        (134, 249),
        (150, 249),
        0xff00_0000,
        DEFAULT_SEARCH_BUDGET,
    );
    assert_eq!(res.stats.expand_calls * 2, prod.scene_c_expand_total);
    assert_eq!(
        res.stats.cell_passable_calls * 2,
        prod.scene_c_passable_total
    );
    assert_chain_matches_product("scene_c_gap", &res, &prod.chain_c);
    let cells = res.chain_cells();
    assert!(
        cells.iter().all(|c| !wall.contains(c)),
        "穿障路径必须零穿实心墙格"
    );
    assert!(
        cells.contains(&(142, 245)),
        "穿障路径必须经缺口 (142,245) 穿越"
    );
}

#[test]
fn v_pf_05_budget_exhaustion_truncates_to_best_node() {
    let mut grid = PathGrid::new_default();
    for y in 240..260 {
        grid.set_high_tag_blocked(142, y);
    }
    let mut pf = Pathfinder::new();
    // 场景 B 需要 >20 次迭代才能绕过 20 格实心墙；预算 5 必截断
    let res = pf.search_cells(&mut grid, (134, 249), (150, 249), 0xff00_0000, 5);
    assert!(!res.reached_goal, "预算 5 不应到达目标");
    assert!(res.budget_exhausted, "应显式标记预算耗尽");
    assert_eq!(res.iterations, 6, "FUN_6f0f6c20 先 inc 再比 >= budget");
    assert_ne!(
        res.end_node, res.start_node,
        "截断后应回退到更近目标的最佳节点 [pf+0x9c]"
    );
    assert_eq!(
        res.parent_chain.last().copied(),
        Some(res.start_node),
        "截断父链末尾仍回溯到起点"
    );
}

#[test]
fn v_pf_06_cell_passable_and_overlay_chain_blocking() {
    let mut grid = PathGrid::new(32, 32);
    let mut ctx = PassableContext::new(0x0200_0002);

    // 1. 域外直接阻挡并置 [pf+0xd0]
    assert!(!grid.cell_passable(-1, 0, &mut ctx));
    assert!(ctx.blocked_flag_d0);
    ctx.blocked_flag_d0 = false;
    assert!(!grid.cell_passable(32, 0, &mut ctx));
    assert!(ctx.blocked_flag_d0);

    // 2. 空可走格（低 24 位 == 0xffffff，高字节 0）快径放行
    ctx.blocked_flag_d0 = false;
    assert!(grid.cell_passable(5, 5, &mut ctx));
    assert!(!ctx.blocked_flag_d0);

    // 3. 高字节标签命中 mask 高字节 -> 阻挡
    grid.set_cell(6, 5, 0x02ff_ffff);
    assert!(!grid.cell_passable(6, 5, &mut ctx));
    assert!(ctx.blocked_flag_d0);
    // 换不重叠高字节的掩码 -> 放行
    let mut ctx_other = PassableContext::new(0x0100_0001);
    assert!(grid.cell_passable(6, 5, &mut ctx_other));

    // 4. 覆盖链：仅挂 tag=0x02 搜索缓存项时跳过放行
    assert!(grid
        .push_overlay_entry(7, 5, CELL_TAG_SEARCH_CACHE, 0x0001_0002)
        .is_some());
    ctx.blocked_flag_d0 = false;
    assert!(grid.cell_passable(7, 5, &mut ctx));

    // 5. 覆盖链：挂 tag=0x01 对象，低 24 位 mask_34 与 query mask 相交 -> 阻挡
    let obj_id = grid.register_overlay_object(OverlayObject {
        mask_34: 0x0000_0002,
        byte_37: 1,
        stamp_38: 0,
        flags_40: 0,
    });
    assert!(grid
        .push_overlay_entry(7, 5, CELL_TAG_OBJECT, obj_id as u32)
        .is_some());
    ctx.blocked_flag_d0 = false;
    assert!(!grid.cell_passable(7, 5, &mut ctx));
    assert!(ctx.blocked_flag_d0);

    // 6. 同格用不冲突的低 24 位掩码查询 -> 放行
    let mut ctx_fly = PassableContext::new(0x0400_0004);
    assert!(grid.cell_passable(7, 5, &mut ctx_fly));

    // 7. 若目标对象匹配 [pf+0xa8]，置 [pf+0xcc]
    let mut ctx_target = PassableContext::new(0x0200_0002);
    ctx_target.target_obj_a8 = Some(obj_id);
    assert!(!grid.cell_passable(7, 5, &mut ctx_target));
    assert!(ctx_target.hit_target_cc);

    // 8. 外部覆盖链检查接口暴露：对非 0xffffff 头显式回调
    let mut saw_head = None;
    let pass = grid.cell_passable_with_overlay_hook(7, 5, 0x0200_0002, |head| {
        saw_head = Some(head);
        true // 声明阻挡
    });
    assert!(!pass);
    assert!(saw_head.is_some() && saw_head != Some(0x00ff_ffff));
}

#[test]
fn v_pf_07_c27_context_reset_sentinel_dispatch_and_throttle() {
    // 1. CLrPath 复位初值（FUN_6f1127b0）与懒建态（勘正 35）
    let mut ctx = LrPathContext::reset_27b0();
    assert_eq!(ctx.mask_9c, 0);
    assert_eq!(ctx.radius_b4, 0.0);
    assert_eq!(ctx.flags_88, CLRPATH_RESET_FLAGS_88);
    assert_eq!(ctx.a_index_74, CLRPATH_RESET_A_INDEX_74);
    assert_eq!(ctx.b_index_78, CLRPATH_RESET_B_INDEX_78);
    assert_eq!(ctx.word_84, CLRPATH_RESET_WORD_84_INIT);
    assert_eq!(ctx.search_budget(), DEFAULT_SEARCH_BUDGET);
    assert_eq!(ctx.cap_48, CLRPATH_RESET_CAP_48);
    assert_eq!(ctx.cap_68, CLRPATH_RESET_CAP_68);
    assert_eq!(ctx.classify_mode_word(), 0);

    ctx.on_lazy_build();
    assert_eq!(ctx.word_84, CLRPATH_RESET_WORD_84_LAZY);
    assert_eq!(ctx.search_budget(), DEFAULT_SEARCH_BUDGET);
    assert_eq!(ctx.word_86(), 0x1388);
    ctx.on_cluster_attach();
    assert_eq!(
        ctx.flags_88,
        CLRPATH_RESET_FLAGS_88 | CLRPATH_CLUSTER_FLAG_OR
    );

    // 四档模式字阈值（0.5 / 1.0 / 1.5）
    ctx.radius_b4 = 0.25;
    assert_eq!(ctx.classify_mode_word(), 0);
    ctx.radius_b4 = 0.5;
    assert_eq!(ctx.classify_mode_word(), 1);
    ctx.radius_b4 = 1.0;
    assert_eq!(ctx.classify_mode_word(), 2);
    ctx.radius_b4 = 1.5;
    assert_eq!(ctx.classify_mode_word(), 3);

    // 2. CPoPos 哨兵（FUN_6f10b490：-128000.5 = 0xc7fa0040）
    assert_eq!(CPOPOS_SENTINEL.to_bits(), CPOPOS_SENTINEL_BITS);
    let pos_reset = CPoPosResetState::reset_b490();
    assert_eq!(pos_reset.pos[0].to_bits(), CPOPOS_SENTINEL_BITS);
    assert_eq!(pos_reset.pos[1].to_bits(), CPOPOS_SENTINEL_BITS);
    assert_eq!(pos_reset.vel, [0.0, 0.0]);
    assert_eq!(pos_reset.radius_90, 0.0);

    // 3. 移动类型调度表 16×0x70 静态零表与 FUN_6f114a60 门
    assert_eq!(MOVE_TYPE_DISPATCH_COUNT, 16);
    assert_eq!(MOVE_TYPE_ENTRY_SIZE, 0x70);
    let mut table = MoveTypeDispatchTable::new_zeroed();
    assert_eq!(table.entries.len(), 16);
    assert!(table
        .entries
        .iter()
        .all(|e| e.tiers.iter().all(|t| t.budget_limit == 0 && t.used == 0)));
    // 空表（used=0 <= budget_limit=0, queue_len=0）-> FUN_6f114a60 放行
    assert!(table.gate_4a60(0, 0, false, false));
    // 已用超过上限 -> 拒
    table.entries[0].tiers[0].used = 1;
    assert!(!table.gate_4a60(0, 0, false, false));

    // 4. 重算节流 FUN_6f115060
    let mut throttle = RecalcThrottle::new(DEFAULT_THROTTLE_INTERVALS);
    // slot 0 interval=10: now=5 (<10) -> 拒绝
    assert_eq!(throttle.check_and_arm(0, 5), Some((false, 5)));
    // now=10 (>=10) -> 放行并更新 last=10
    assert_eq!(throttle.check_and_arm(0, 10), Some((true, 10)));
    // now=19 (elapsed=9 < 10) -> 拒绝
    assert_eq!(throttle.check_and_arm(0, 19), Some((false, 9)));
    // now=20 (elapsed=10 >= 10) -> 放行
    assert_eq!(throttle.check_and_arm(0, 20), Some((true, 10)));
    // 若时钟倒退（last > now）：按 asm 把 last 回拨为 now - interval，立即放行
    assert_eq!(throttle.check_and_arm(0, 15), Some((true, 10)));
    // 越界槽返回 None
    assert_eq!(throttle.check_and_arm(4, 100), None);
}

#[test]
fn v_pf_08_placement_unit_branch_ring_predicate_and_unsupported() {
    assert_eq!(PLACE_DEFERRED_ENTRY_SIZE, 0x2c);

    let mut ring = PlacementDeferredRing::new();
    assert_eq!(ring.depth(), 0);

    let entry =
        PlacementDeferredEntry::build_b410(0x1000, 1.0, 12, 0, 0.25, 0, [10.0, 20.0], None, 0);
    assert_eq!(entry.predicate_va, FN_PLACE_PREDICATE);
    assert_eq!(entry.max_grid_dist, 12);
    assert_eq!(entry.mode_shr1, 0);

    let idx = ring.push(entry);
    assert_eq!(idx, 0);
    assert_eq!(ring.depth(), 1);

    // FUN_6f11b550: 距离 <= max_grid_dist (12) 放行，> 12 拒绝
    assert!(placement_distance_predicate_b550(
        ring.get(idx).unwrap(),
        [12.0, 20.0],
        None,
        |_origin, _cand| 12
    ));
    assert!(!placement_distance_predicate_b550(
        ring.get(idx).unwrap(),
        [12.0, 20.0],
        None,
        |_origin, _cand| 13
    ));
    // 内层谓词返 false 时短路，不再调距离查询
    let mut queried = false;
    assert!(!placement_distance_predicate_b550(
        ring.get(idx).unwrap(),
        [12.0, 20.0],
        Some(&mut |_cand| false),
        |_origin, _cand| {
            queried = true;
            0
        }
    ));
    assert!(!queried, "内层谓词为假时必须短路");

    assert!(ring.pop().is_some());
    assert_eq!(ring.depth(), 0);

    // C28 环扫核实装（FUN_6f0f6940）：退化矩形首格可放返回输入角 (134.7,249.3)
    let pt = try_unit_placement_search(
        RingRect {
            y0: 249.3,
            x0: 134.7,
            y1: 249.3,
            x1: 134.7,
        },
        0,
        5,
        false,
        |_x, _y| false,
    )
    .expect("首格可放应命中");
    assert_eq!(pt, [134.7_f32, 249.3_f32]);
    // 首格受阻 + 预算 1 外扩：格心命中（fract=0.5）
    let hit = try_unit_placement_search(
        RingRect {
            y0: 249.3,
            x0: 134.7,
            y1: 249.3,
            x1: 134.7,
        },
        0,
        5,
        false,
        |x, y| x == 134 && y == 249,
    )
    .expect("外扩应命中");
    assert_eq!(hit[0].fract(), 0.5);
    assert_eq!(hit[1].fract(), 0.5);

    // C29 足迹实装（FUN_6f200b00）：合成 2x2 全零 TGA → 网格 4×0、flag64=0、half=(32,32)
    let mut tga = vec![0u8; 18];
    tga[2] = 2; // uncompressed truecolor
    tga[12] = 2; // width=2
    tga[14] = 2; // height=2
    tga[16] = 32; // bpp
    tga[17] = 0x28; // top-down + 8-bit alpha depth（32bpp TGA 描述符自检）
    tga.extend_from_slice(&[0u8; 16]);
    let fp = try_footprint_lookup(&tga).expect("合成 TGA 解码");
    assert_eq!((fp.rows, fp.cols, fp.flag64), (2, 2, 0));
    assert_eq!(fp.grid, vec![0u8; 4]);
    assert_eq!(fp.half(), [32.0, 32.0]);
}

#[test]
fn v_pf_09_motion_walk_c24_waypoint_aim_switching_detour() {
    // 使用与 e0250i-pathev-emu.txt 场景 B 相同的地图域、起点、目标与竖墙
    let rect = MapDomainRect {
        x_min: -12544.0,
        y_min: -6400.0,
        x_max: 12032.0,
        y_max: 5888.0,
    };
    let start_w = [-8256.0_f32, 1568.0_f32];
    let target_w = [-7744.0_f32, 1568.0_f32];
    let wall: BTreeSet<(i32, i32)> = (240..260).map(|y| (142, y)).collect();

    let mut grid = PathGrid::new_default();
    for &(wx, wy) in &wall {
        grid.set_high_tag_blocked(wx as u32, wy as u32);
    }

    let mut rt = UnitWalkRuntime::new();
    rt.set_map_domain(rect);
    rt.set_speed_cap(Some(522.0));
    rt.set_path_grid(Some((grid, 0xff00_0000)));
    rt.attach(1, start_w);
    rt.set_unit_speed(1, 190.0);

    assert!(rt.issue_move(1, target_w));
    let wp = rt.waypoint_path_of(1).expect("装有网格时必须生成 A/B 航点");
    assert_eq!(wp.a_count(), 23, "场景 B 航点数组 A 应含 23 节点");
    assert!(wp.b_count() >= 1);

    let mut distinct_aims: Vec<[u32; 2]> = Vec::new();
    let mut min_cell_y = i32::MAX;
    let final_target_prov = world_to_provider(target_w, [rect.x_min, rect.y_min]);
    let final_target_bits = [
        final_target_prov[0].to_bits(),
        final_target_prov[1].to_bits(),
    ];

    for _frame in 0..400 {
        if let Some(aim) = rt.current_aim_of(1) {
            let bits = [aim[0].to_bits(), aim[1].to_bits()];
            if distinct_aims.last().copied() != Some(bits) {
                distinct_aims.push(bits);
            }
        }
        rt.advance(0.025);
        let pos_w = rt.position_world(1).unwrap();
        let pos_p = world_to_provider(pos_w, [rect.x_min, rect.y_min]);
        let cell = (pos_p[0].floor() as i32, pos_p[1].floor() as i32);
        min_cell_y = min_cell_y.min(cell.1);
        assert!(
            !wall.contains(&cell),
            "绕障行走不得穿越墙格：落入 cell={cell:?} pos_p={pos_p:?}"
        );
        if rt.arrived_frame(1).is_some() {
            break;
        }
    }

    assert!(
        rt.arrived_frame(1).is_some(),
        "单位须在 400 帧内绕墙并到达目标"
    );
    assert!(
        distinct_aims.len() >= 5,
        "绕障途中瞄点须按航点多次切换，而非恒指向下单目标（实得 {} 次）",
        distinct_aims.len()
    );
    assert_ne!(
        distinct_aims[0], final_target_bits,
        "绕障起始瞄点不得等于直穿墙的下单目标"
    );
    assert_eq!(
        distinct_aims.last().copied(),
        Some(final_target_bits),
        "最终瞄点须切换至下单目标"
    );
    assert!(
        min_cell_y <= 240,
        "绕障轨迹须上绕至墙顶外侧（min_cell_y={min_cell_y}）"
    );

    // 另验：WaypointPath 退化构造与 A/B 计数不变式
    let fallback = WaypointPath::from_goal_fallback(final_target_prov);
    assert_eq!(fallback.a_count(), 0);
    assert_eq!(fallback.b_count(), 1);
    assert_eq!(fallback.a_index_raw(), u32::MAX);
    assert_eq!(fallback.current_aim(), Some(final_target_prov));
}
