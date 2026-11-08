//! 写侧地形态测试（2.5 两刀）：台账覆盖读三件套 + 寻格网格与覆盖层。

use super::xp::DEFAULT_XP_RANGE;
use super::*;
use w3jassvm::SimBackend;
use w3sim::{Arena, World};

/// 2.5 写侧地形态：SetTerrainType（单格/方刷）与 SetBlight 族（圆域/单格/
/// 矩形）写台账，读三件套先查台账再落 w3e 初值
#[test]
fn terrain_writes_override_reads_via_ledger() {
    use w3formats::w3e::{Terrain, TilePoint};
    let n = 8usize;
    let terrain = Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt", *b"Adrd"],
        cliff_tilesets: vec![],
        width: n,
        height: n,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells: vec![
            TilePoint {
                ground_height: 0,
                water_raw: 0,
                texture_flags: 0,
                variations: 0,
                layer_cliff: 0
            };
            n * n
        ],
    };
    let mut b = WorldBackend {
        player_layout: Default::default(),
        world: std::sync::Arc::new(std::sync::Mutex::new(World::empty(Arena::from_cells(
            64,
            64,
            vec![1; 64 * 64],
        )))),
        terrain: Some(terrain),
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: None,
        unit_abilities: std::collections::BTreeMap::new(),
        true_sight_radius: 0.0,
        crit_profiles: Default::default(),
        item_bonuses: Default::default(),
        born_crit: Default::default(),
        learned_crit: Default::default(),
        pathable_edits: std::collections::HashMap::new(),
        hero_ai: false,
        hero_of: std::collections::HashMap::new(),
        units: UnitCatalog::default(),
        destruct_templates: Default::default(),
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
        attr_bonuses: w3jassvm::AttributeBonusesWire::default(),
        step_events: Vec::new(),
        script_events: Vec::new(),
    };
    let adrt = i32::from_be_bytes(*b"Adrt");
    let adrd = i32::from_be_bytes(*b"Adrd");
    // 基线：全图 Adrt、无荒芜
    assert_eq!(b.terrain_type_at(100.0, 100.0), adrt);
    assert!(!b.point_blighted(100.0, 100.0));
    // 单格刷（area=0）：类型+变体立即可读回，邻格不动
    b.set_terrain_type(100.0, 100.0, adrd, 7, 0, 0);
    assert_eq!(b.terrain_type_at(100.0, 100.0), adrd);
    assert_eq!(b.terrain_variance_at(100.0, 100.0), 7);
    assert_eq!(b.terrain_type_at(300.0, 100.0), adrt, "area=0 不应波及邻格");
    // 方刷（area=1 → 3×3，边界行截断）：中心 (300,100)=格(2,0)，波及 (1,0)/(3,0)
    b.set_terrain_type(300.0, 100.0, adrd, 0, 1, 0);
    assert_eq!(b.terrain_type_at(130.0, 100.0), adrd, "格(1,0) 在方刷内");
    assert_eq!(b.terrain_type_at(300.0, 100.0), adrd, "格(2,0) 刷心");
    assert_eq!(b.terrain_type_at(450.0, 100.0), adrd, "格(3,0) 在方刷内");
    assert_eq!(b.terrain_type_at(550.0, 100.0), adrt, "格(4,0) 之外不动");
    // 表外 4CC 不伪造：写无效、读不漂
    b.set_terrain_type(550.0, 100.0, i32::from_be_bytes(*b"Zzzz"), 0, 0, 0);
    assert_eq!(b.terrain_type_at(550.0, 100.0), adrt, "表外 4CC 不伪造");
    // 荒芜圆域：中心覆盖、远处不动、可撤（on=false 回落初值）
    b.set_blight(500.0, 500.0, 150.0, true);
    assert!(b.point_blighted(500.0, 500.0));
    assert!(!b.point_blighted(60.0, 60.0), "圆域外不受波及");
    b.set_blight(500.0, 500.0, 150.0, false);
    assert!(!b.point_blighted(500.0, 500.0), "撤荒芜回落 w3e 初值");
    // 单格与矩形变体
    b.set_blight_cell(60.0, 60.0, true);
    assert!(b.point_blighted(60.0, 60.0));
    b.set_blight_rect(600.0, 600.0, 900.0, 700.0, true);
    assert!(b.point_blighted(650.0, 650.0), "矩形内");
    assert!(!b.point_blighted(500.0, 500.0), "矩形外");
}

/// 2.5 收官件：IsTerrainPathable/SetTerrainPathable——WALKABILITY 走 wpm
/// 口径（CANT_WALK 不可走）+ 覆盖层后写胜；非 WALKABILITY 码恒 true（v1 记档）
#[test]
fn pathable_grid_and_overlay() {
    use w3jassvm::{PathGridWire, SimBackend};
    let mut b = WorldBackend {
        player_layout: Default::default(),
        world: std::sync::Arc::new(std::sync::Mutex::new(World::empty(Arena::from_cells(
            64,
            64,
            vec![1; 64 * 64],
        )))),
        terrain: None,
        terrain_edits: std::collections::HashMap::new(),
        blight_edits: std::collections::HashMap::new(),
        terrain_edits_made: 0,
        pathing: Some(PathGridWire {
            width: 4,
            height: 4,
            cells: vec![1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1], // 格(2,0) 禁走
            left: 0.0,
            bottom: 0.0,
        }),
        pathable_edits: std::collections::HashMap::new(),
        hero_ai: false,
        hero_of: std::collections::HashMap::new(),
        units: UnitCatalog::default(),
        destruct_templates: Default::default(),
        unit_abilities: std::collections::BTreeMap::new(),
        true_sight_radius: 0.0,
        crit_profiles: Default::default(),
        item_bonuses: Default::default(),
        born_crit: Default::default(),
        learned_crit: Default::default(),
        spawns: std::collections::HashMap::new(),
        info: std::collections::HashMap::new(),
        xp_range: DEFAULT_XP_RANGE,
        spawned_total: 0,
        combat_events: 0,
        attr_bonuses: w3jassvm::AttributeBonusesWire::default(),
        step_events: Vec::new(),
        script_events: Vec::new(),
    };
    // wpm 口径：禁走格 false、可走格 true（格 32 单位：x=80 → col 2）
    assert!(!b.terrain_pathable(80.0, 10.0, 1), "CANT_WALK 格不可走");
    assert!(b.terrain_pathable(10.0, 10.0, 1));
    // 覆盖层后写胜：禁走格被 SetTerrainPathable 打开
    b.set_terrain_pathable(80.0, 10.0, 1, true);
    assert!(b.terrain_pathable(80.0, 10.0, 1), "覆盖层打开禁走格");
    // 反向：可走格关上
    b.set_terrain_pathable(10.0, 10.0, 1, false);
    assert!(!b.terrain_pathable(10.0, 10.0, 1));
    // 非 WALKABILITY 码：恒 true 且写 no-op（v1 记档）
    assert!(b.terrain_pathable(80.0, 10.0, 2), "FLYABILITY v1 恒 true");
    b.set_terrain_pathable(10.0, 10.0, 2, false);
    assert!(b.terrain_pathable(10.0, 10.0, 2), "非 WALK 写 no-op");
    // 图外不设障
    assert!(b.terrain_pathable(9999.0, 9999.0, 1));
}
