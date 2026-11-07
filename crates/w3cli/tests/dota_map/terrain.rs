//! 地形面真语料锁（S6 地形支柱第一刀随刀拆出——dota_map.rs 逼近 800 硬上限）：
//! 高度口径（三源定案 `z=(raw−0x2000)/4+(layer−2)×128`）、悬崖-寻路对齐、
//! 水系三层自洽。依赖 `testdata/DotA v6.83d.w3x`；缺失时跳过。

use super::{open_map, MAP};
use w3mpq::VirtualFileSystem as _;

#[test]
fn dota_w3e() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e").unwrap()).unwrap();
    // 129×129 tilepoint = 128×128 地块
    assert_eq!((t.width, t.height), (129, 129));
    assert!(!t.ground_tilesets.is_empty());
    // 高度（三源定案口径：raw/4 + (layer−2)×128）——DotA 的悬崖结构
    // 住在层字段：层分布 8..14（6 级 ≈ 768 wu），实测范围 710~1617、
    // 跨度 907。旧 /32 口径曾把整张图读成 17 wu 平板（R4 勘误）
    let zs = t.cells.iter().map(|c| c.z_world());
    let z_min = zs.clone().fold(f32::MAX, f32::min);
    let z_max = zs.fold(f32::MIN, f32::max);
    // 实测跨度 771.25（764.75~1536）：6 级层结构的真值窗口（旧 /32 口径
    // 只有 17.4——差 44 倍，锁的就是这个数量级）
    assert!(
        (765.0..=780.0).contains(&(z_max - z_min)),
        "高度跨度 {}（{z_min}~{z_max}）——层结构漂了或口径回退了",
        z_max - z_min
    );
    // 层分布本身就是悬崖铁证：≥5 个不同层值
    let mut layers: Vec<_> = t.cells.iter().map(|c| c.layer_height()).collect();
    layers.sort_unstable();
    layers.dedup();
    assert!(layers.len() >= 5, "层值只有 {layers:?}——悬崖结构缺席");
    assert!(layers.first() == Some(&8) && layers.last() == Some(&14));
}

#[test]
fn dota_wpm() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let p = w3formats::wpm::PathingMap::parse(&arc.read_file("war3map.wpm").unwrap()).unwrap();
    // 128 地块 × 4 = 512 格
    assert_eq!((p.width, p.height), (512, 512));
    let ratio = p.walkable_ratio();
    // 三条兵线 + 基地 + 河道，可行走占比应在合理区间
    assert!(ratio > 0.30 && ratio < 0.95, "可行走占比异常: {ratio:.3}");
}

/// 悬崖结构与解码口径的真语料锁（三源定案的第三重证据，S6 地形支柱
/// 第一刀）：**强层跳变边（|Δlayer|≥2 且非坡道）必须落在不可走格上**
/// ——悬崖壁本来就不可走。实测 650/650 = 100%（全图不可走仅 ~23%，
/// 相关性不可能出于偶然）。若高度解码口径回退（层项缺席/标度错），
/// 本测试不会挂——它锁的是**层字段本身**的语义；配对下面的水位测试
/// 一起锁「层字段=高程」这件事。
#[test]
fn dota_cliff_layers_align_with_unwalkable_pathing() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e").unwrap()).unwrap();
    let p = w3formats::wpm::PathingMap::parse(&arc.read_file("war3map.wpm").unwrap()).unwrap();
    use w3formats::wpm::pf_flag;

    // tile 中心的寻路格（每地块 4×4 格，取中心 +2）
    let unwalkable = |col: usize, row: usize| {
        let x = col * 4 + 2;
        let y = row * 4 + 2;
        p.cells[y * p.width + x] & pf_flag::CANT_WALK != 0
    };
    let (mut edges, mut hits) = (0usize, 0usize);
    for row in 0..t.height - 1 {
        for col in 0..t.width - 1 {
            let i = row * t.width + col;
            for j in [i + 1, i + t.width] {
                let (a, b) = (t.cells[i], t.cells[j]);
                if (a.layer_height() as i16 - b.layer_height() as i16).abs() >= 2
                    && !a.is_ramp()
                    && !b.is_ramp()
                {
                    edges += 1;
                    hits += unwalkable(col, row) as usize;
                }
            }
        }
    }
    assert!(edges >= 500, "强层边只有 {edges} 条——层结构缺席");
    assert!(
        hits as f32 / edges as f32 >= 0.95,
        "悬崖边对齐不可走格仅 {hits}/{edges}——层字段不是高程语义"
    );
}

/// 水系三层自洽（三源定案的第三重证据，S6 地形支柱第一刀）：
/// DotA 河床（水格地面，层 8）= 768 wu、水位（主流 0x2E00）= 896 wu、
/// 主地面（层 10）= 1024 wu——**水深恰好一级悬崖 128 wu、水面距岸顶也
/// 恰好一级**。这三个数两两相减各得 128，是「层字段=高程」与「水/地
/// 同标度 /4」的联合铁证：任一口径漂移（回退 /32 或层项缺席），
/// 差值立刻塌成 16 或 0
#[test]
fn dota_water_cliffs_and_shoreline_are_self_consistent() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e").unwrap()).unwrap();
    use std::collections::HashMap;
    let mut water_lv: HashMap<u16, usize> = HashMap::new();
    let mut bed_z: HashMap<u32, usize> = HashMap::new();
    let mut layer_modes: HashMap<u8, usize> = HashMap::new();
    for c in &t.cells {
        if c.is_water() {
            *water_lv.entry(c.water_height()).or_default() += 1;
            *bed_z.entry(c.z_world().to_bits()).or_default() += 1;
        }
        *layer_modes.entry(c.layer_height()).or_default() += 1;
    }
    let (&top_water, _) = water_lv.iter().max_by_key(|(_, n)| **n).unwrap();
    let (&top_bed, _) = bed_z.iter().max_by_key(|(_, n)| **n).unwrap();
    let (&top_layer, _) = layer_modes.iter().max_by_key(|(_, n)| **n).unwrap();
    let water_z = (top_water as f32 - 8192.0) / 4.0;
    let bed_z = f32::from_bits(top_bed);
    let land_z = (10.0f32 - 2.0) * 128.0; // 主层 10 + raw 基线（众数 0x2000）
    assert_eq!(top_layer, 10, "主地面层应是 10（实测分布 8..14 的众数）");
    assert!(
        (water_z - bed_z - 128.0).abs() <= 1e-3,
        "水深 {:#}（水面 {water_z} − 河床 {bed_z}）不是恰好一级悬崖 128",
        water_z - bed_z
    );
    assert!(
        (land_z - water_z - 128.0).abs() <= 1e-3,
        "岸顶距水面 {:#}（{land_z} − {water_z}）不是恰好一级 128",
        land_z - water_z
    );
}
