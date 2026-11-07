//! 岸浪单测：摆放规则用合成地形钉死（不依赖游戏安装）。
//!
//! 判据一律是「地块级」的：一个地块 4 个角点里有任意一个是水就算水地块
//! ——与水面绘制的口径同源，所以浪口一定压在水面外沿。

use w3formats::w3e::TilePoint;

use super::*;

/// 陆地角点：高度 0、无水
fn land() -> TilePoint {
    TilePoint {
        ground_height: 0x2000,
        water_raw: 0,
        texture_flags: 0,
        variations: 0,
        layer_cliff: 0,
    }
}

/// 水角点：水面比地面高 8 世界单位
fn water() -> TilePoint {
    TilePoint {
        ground_height: 0x2000,
        water_raw: 0x2000 + 32, // +8 世界单位（/4 标度）
        texture_flags: 0x40,    // tp_flag::WATER
        variations: 0,
        layer_cliff: 0,
    }
}

/// 由「哪些角点是水」的判定函数造一张 w×h 的 tilepoint 网格
fn grid(w: usize, h: usize, is_water: impl Fn(usize, usize) -> bool) -> Terrain {
    Terrain {
        format_version: 11,
        base_tileset: b'C',
        custom_tileset: false,
        ground_tilesets: vec![*b"Cdrt"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells: (0..h)
            .flat_map(|r| (0..w).map(move |c| (c, r)))
            .map(|(c, r)| if is_water(c, r) { water() } else { land() })
            .collect(),
    }
}

/// 一块**完全在图内**的水域：4×4 个水地块 → 16 段直线 + 4 个内角。
///
/// 3×3 个水角点会向外扩一格变成 4×4 个水地块（角点级判水、地块级取并），
/// 这正是水面渲染的口径；shore 必须跟着同一条线走
#[test]
fn a_pool_inside_the_map_gets_a_straight_run_per_edge_and_inside_corners() {
    let t = grid(8, 8, |c, r| (2..=4).contains(&c) && (2..=4).contains(&r));
    let segs = segments(&t);

    let straight: Vec<_> = segs
        .iter()
        .filter(|s| s.kind == ShoreKind::Straight)
        .collect();
    let inside: Vec<_> = segs
        .iter()
        .filter(|s| s.kind == ShoreKind::Inside)
        .collect();
    assert_eq!(straight.len(), 16, "4 条边 × 4 段");
    assert_eq!(inside.len(), 4, "4 个水湾内角");
    assert!(segs.iter().all(|s| s.kind != ShoreKind::Outside));

    // 直线段只分两种朝向：**南北向**岸 yaw 0、**东西向**岸 yaw π/2
    // （发射区沿模型局部 Y 铺开，长边必须顺着岸线）
    let ns = straight.iter().filter(|s| s.yaw == 0.0).count();
    assert_eq!(ns, 8, "东西两岸各 4 段");
    assert_eq!(straight.len() - ns, 8);
    assert!(straight
        .iter()
        .all(|s| s.yaw == 0.0 || (s.yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6));

    // 所有点都落在水面高度上（8 世界单位），一格不差
    for s in &segs {
        assert!((s.at[2] - 8.0).abs() < 1e-6, "{:?}", s.at);
    }

    // 内角朝水体四角的对角线：45° / 135° / -45° / -135°
    let mut yaws: Vec<f32> = inside.iter().map(|s| s.yaw.to_degrees().round()).collect();
    yaws.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(yaws, vec![-135.0, -45.0, 45.0, 135.0]);
}

/// 湖里挖掉一格 → 四个外角（浪绕着陆角拐）+ 四段直线
#[test]
fn a_single_dry_cell_in_a_lake_turns_into_outside_corners() {
    let t = grid(8, 8, |c, r| !((3..=4).contains(&c) && (3..=4).contains(&r)));
    let segs = segments(&t);
    let straight = segs
        .iter()
        .filter(|s| s.kind == ShoreKind::Straight)
        .count();
    let outside = segs.iter().filter(|s| s.kind == ShoreKind::Outside).count();
    let inside = segs.iter().filter(|s| s.kind == ShoreKind::Inside).count();
    assert_eq!((straight, outside, inside), (4, 4, 0), "干格四周一圈");
}

/// 没有水就没有浪（也不 panic、不返回垃圾点）
#[test]
fn dry_land_has_no_shore() {
    let t = grid(6, 6, |_, _| false);
    assert!(segments(&t).is_empty());
}

/// 全水（连边界都是水）→ 没有水陆交界，零段
#[test]
fn open_water_has_no_shore() {
    let t = grid(6, 6, |_, _| true);
    assert!(segments(&t).is_empty());
}

/// 退化地形（0 个地块）不 panic
#[test]
fn degenerate_terrain_is_safe() {
    let t = grid(1, 1, |_, _| true);
    assert!(segments(&t).is_empty());
}

/// 表里缺 `shoreDir` → 明确报 `NoColumn`，不是「静默零段」
#[test]
fn a_table_without_shore_columns_degrades_loudly() {
    let slk = concat!(
        "ID;PWXL;N;E\r\n",
        "B;X3;Y2;D0\r\n",
        "C;X1;Y1;K\"waterID\"\r\n",
        "C;X2;K\"numTex\"\r\n",
        "C;X3;K\"shoreSFile\"\r\n",
        "C;X1;Y2;K\"CSha\"\r\n",
        "C;X2;K45\r\n",
        "C;X3;K\"Shoreline\"\r\n",
        "E\r\n"
    )
    .as_bytes()
    .to_vec();
    let fetch = |p: &str| (p == r"TerrainArt\Water.slk").then(|| slk.clone());
    let t = grid(4, 4, |_, _| false);
    assert_eq!(
        ShoreArt::load(b'C', &t, fetch).err(),
        Some(ShoreMiss::NoColumn)
    );
}

/// 缺表 / 缺行 各自有独立病历
#[test]
fn missing_table_and_row_are_distinct() {
    let t = grid(4, 4, |_, _| false);
    let empty = |_: &str| None;
    assert_eq!(
        ShoreArt::load(b'C', &t, empty).err(),
        Some(ShoreMiss::NoTable)
    );

    let slk = concat!(
        "ID;PWXL;N;E\r\n",
        "B;X1;Y2;D0\r\n",
        "C;X1;Y1;K\"waterID\"\r\n",
        "C;X1;Y2;K\"ASha\"\r\n",
        "E\r\n"
    )
    .as_bytes()
    .to_vec();
    let fetch = |p: &str| (p == r"TerrainArt\Water.slk").then(|| slk.clone());
    assert_eq!(
        ShoreArt::load(b'C', &t, fetch).err(),
        Some(ShoreMiss::NoRow)
    );
}
