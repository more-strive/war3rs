//! 合成地图装载测试（无外部依赖，CI 可跑）

mod common;

use common::*;
use w3map::{Map, MapError, SegmentState};

#[test]
fn full_map_loads_with_coordinate_helpers() {
    let vfs = MemVfs::new(&[
        ("war3map.w3i", w3i_bytes("TRIGSTR_0")),
        ("war3map.w3e", w3e_bytes()),
        ("war3map.wpm", wpm_bytes(true)),
        ("war3map.wts", wts_bytes()),
    ]);
    let (map, report) = Map::load(&vfs).unwrap();

    // wts 已套用：TRIGSTR_0 → "Synth Map"
    assert_eq!(map.display_name(), "Synth Map");
    assert_eq!(map.display_author(), "Author");

    // 清单：四段全 Loaded，缺席段如实列出
    assert_eq!(report.loaded_count(), 4);
    assert!(report.failures().is_empty());
    assert!(report.absent().contains(&"war3map.doo"));
    assert!(report.absent().contains(&"war3mapUnits.doo"));

    // 包围盒：2×1 地块 @ 偏移 (-512,-1024) → [-512,-1024]~[-256,-896]
    let b = map.bounds();
    assert_eq!(
        (b.left, b.bottom, b.right, b.top),
        (-512.0, -1024.0, -256.0, -896.0)
    );
    assert!(map.contains(-400.0, -950.0));
    assert!(!map.contains(-600.0, -950.0));
    assert!(!map.contains(-250.0, -950.0)); // 右边界外

    // 地块坐标：(-400,-950) → (col 0, row 0)
    assert_eq!(map.tile_of(-400.0, -950.0), Some((0, 0)));
    assert_eq!(map.tile_of(-100.0, -950.0), None);

    // 寻路格：每格 32 单位，与 w3e 共原点 → col 3, row 2
    assert_eq!(map.pathing_cell_of(-400.0, -950.0), Some((3, 2)));
    // (3,2) 被标记禁走；(4,2) 可走；底行是边界环
    assert_eq!(map.is_walkable(-400.0, -950.0), Some(false));
    assert_eq!(map.is_walkable(-380.0, -950.0), Some(true));
    assert_eq!(map.is_walkable(-400.0, -1020.0), Some(false)); // BORDER

    // 高度双线性（三源定案口径：层 0 → −256 基座）：西南角 z=−256；
    // x 半格处 (z00=−256, z10=−128) → −192
    assert_eq!(map.z_at(-512.0, -1024.0), Some(-256.0));
    assert_eq!(map.z_at(-448.0, -1024.0), Some(-192.0));
    assert_eq!(map.z_at(-600.0, -1024.0), None);
}

#[test]
fn minimal_map_without_optional_segments() {
    let vfs = MemVfs::new(&[
        ("war3map.w3i", w3i_bytes("Bare")),
        ("war3map.w3e", w3e_bytes()),
    ]);
    let (map, report) = Map::load(&vfs).unwrap();

    assert_eq!(map.display_name(), "Bare"); // 无 wts，原样返回
    assert!(map.pathing.is_none());
    assert!(report.absent().len() >= 10);
    // 无寻路图：可走性未知（None），而非猜测
    assert_eq!(map.is_walkable(-400.0, -950.0), None);
    // 地形/高度仍可用
    assert_eq!(map.z_at(-512.0, -1024.0), Some(-256.0));
}

#[test]
fn corrupt_optional_segment_is_reported_not_fatal() {
    let vfs = MemVfs::new(&[
        ("war3map.w3i", w3i_bytes("X")),
        ("war3map.w3e", w3e_bytes()),
        ("war3map.wpm", b"XXXX\x00\x00\x00\x00".to_vec()), // 坏魔数
    ]);
    let (map, report) = Map::load(&vfs).unwrap();
    assert!(map.pathing.is_none());
    let failures = report.failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].0, "war3map.wpm");
    assert!(report.absent().contains(&"war3map.wts"));
}

#[test]
fn missing_required_segment_errors() {
    let vfs = MemVfs::new(&[("war3map.w3i", w3i_bytes("No Terrain"))]);
    let err = Map::load(&vfs).unwrap_err();
    assert!(
        matches!(err, MapError::Missing("war3map.w3e")),
        "实际: {err}"
    );

    let vfs = MemVfs::new(&[
        ("war3map.w3i", w3i_bytes("Bad Magic")),
        ("war3map.w3e", b"NOPE".to_vec()),
    ]);
    let err = Map::load(&vfs).unwrap_err();
    assert!(
        matches!(err, MapError::Parse { file, .. } if file == "war3map.w3e"),
        "实际: {err}"
    );
}

#[test]
fn report_state_ordering() {
    // 段顺序即装载顺序，✓/—/✗ 三态完整（装载序：w3i/w3e/wpm/shd/doo/units/mmp/w3r/imp/wts/w3o×7）
    let vfs = MemVfs::new(&[
        ("war3map.w3i", w3i_bytes("S")),
        ("war3map.w3e", w3e_bytes()),
        ("war3map.wpm", wpm_bytes(false)),
        ("war3map.mmp", {
            // 合法魔数 + 不支持的版本 99 → 必坏
            let mut v = b"MP3M".to_vec();
            v.extend_from_slice(&99u32.to_le_bytes());
            v
        }),
    ]);
    let (_, report) = Map::load(&vfs).unwrap();
    let states: Vec<&str> = report
        .segments
        .iter()
        .map(|(_, s)| match s {
            SegmentState::Loaded => "L",
            SegmentState::Absent => "-",
            SegmentState::Failed(_) => "F",
        })
        .collect();
    assert_eq!(
        states,
        vec!["L", "L", "L", "-", "-", "-", "F", "-", "-", "-", "-", "-", "-", "-", "-", "-", "-"]
    );
}
