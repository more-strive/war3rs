//! 真实 DotA 6.83d 整图装载 e2e
//!
//! 依赖 `testdata/DotA v6.83d.w3x`（不入库）；缺失时跳过。

use w3map::Map;
use w3mpq::Archive;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn open_map() -> Option<Archive> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    Archive::open(&path).ok()
}

#[test]
fn dota_full_load() {
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let (map, report) = Map::load(&arc).unwrap();

    // wts 已套用
    assert!(
        map.display_name().contains("DotA"),
        "名: {}",
        map.display_name()
    );
    assert_eq!(map.display_author(), "IceFrog");

    // 已知聚合事实（各段 e2e 的并集）
    assert_eq!(
        (map.terrain.tile_width(), map.terrain.tile_height()),
        (128, 128)
    );
    assert_eq!(map.doodads.as_ref().unwrap().doodads.len(), 5198);
    let p = map.pathing.as_ref().unwrap();
    assert_eq!((p.width, p.height), (512, 512));
    assert_eq!(map.minimap.as_ref().unwrap().icons.len(), 25);
    let ab = map.objects.abilities.as_ref().unwrap();
    assert_eq!(ab.original.len(), 1364);
    // w3b = 可破坏物（B000 族自定义 id；bhps 等字段 ∈ DestructableMetaData）
    assert_eq!(map.objects.destructibles.as_ref().unwrap().custom.len(), 8);
    assert_eq!(map.objects.doodads.as_ref().unwrap().custom.len(), 4);

    // 保护图常态：这些段缺席且非失败
    for name in [
        "war3mapUnits.doo",
        "war3map.w3r",
        "war3map.imp",
        "war3map.w3u",
        "war3map.w3t",
    ] {
        assert!(
            report.absent().contains(&name),
            "{name} 应缺席（保护图），实际清单: {:?}",
            report.segments
        );
    }
    assert!(
        report.failures().is_empty(),
        "不应有损坏段: {:?}",
        report.failures()
    );

    // 世界几何：DotA 地形原点 (-8192,-8192)，128 地块 → 跨度 16384
    let b = map.bounds();
    assert_eq!(
        (b.left, b.bottom, b.right, b.top),
        (-8192.0, -8192.0, 8192.0, 8192.0)
    );
    assert!(map.contains(0.0, 0.0));
    assert_eq!(map.tile_of(0.0, 0.0), Some((64, 64)));
    assert_eq!(map.pathing_cell_of(0.0, 0.0), Some((256, 256)));
    // 高度查询在图内有效、图外无效
    assert!(map.z_at(0.0, 0.0).is_some());
    assert_eq!(map.z_at(9000.0, 0.0), None);
}

#[test]
fn dota_walkability_has_both_states() {
    // 全图粗扫：可走/不可走都存在且占比合理（与 wpm e2e 的 0.30~0.95 呼应）
    let Some(arc) = open_map() else {
        eprintln!("跳过：缺少 {}", MAP);
        return;
    };
    let (map, _) = Map::load(&arc).unwrap();
    let b = map.bounds();
    let (mut walk, mut total) = (0u32, 0u32);
    let step = 256.0; // 每块地块中心
    let mut wy = b.bottom + step / 2.0;
    while wy < b.top {
        let mut wx = b.left + step / 2.0;
        while wx < b.right {
            if map.is_walkable(wx, wy) == Some(true) {
                walk += 1;
            }
            total += 1;
            wx += step;
        }
        wy += step;
    }
    let ratio = walk as f64 / total as f64;
    assert_eq!(total, 4096, "采样数（64×64 地块中心）");
    assert!(ratio > 0.30 && ratio < 0.95, "可走占比异常: {ratio:.3}");
}
