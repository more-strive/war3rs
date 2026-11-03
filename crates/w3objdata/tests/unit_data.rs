//! 真实 1.26 语料：单位数值来自有效 SLK 与元数据；没有资产时合成测试仍覆盖合并。
use std::path::Path;

use w3objdata::GameData;

#[test]
fn effective_footman_values_load_via_unit_metadata() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    assert!(catalog.units.len() > 500);
    assert!(catalog.orphans.is_empty());
    let footman = catalog.units.get(b"hfoo").expect("步兵底表存在");
    assert_eq!(footman.max_life, 420.0, "uhpm → UnitBalance.HP");
    assert_eq!(footman.move_speed, 270.0, "umvs → UnitBalance.spd");
    assert_eq!(footman.armor, 2.0, "udef → UnitBalance.def");
    assert_eq!(footman.damage_range(), (12.0, 13.0));
    assert_eq!(footman.attack_interval, 1.35);
    assert_eq!(footman.day_vision, 1400.0);
}
