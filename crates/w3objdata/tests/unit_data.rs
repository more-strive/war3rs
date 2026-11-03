//! 真实 1.26 语料：单位数值来自有效 SLK 与元数据；没有资产时合成测试仍覆盖合并。
use std::path::Path;

use w3objdata::{ArmorKind, AttackKind, GameData, CLASS_MECHANICAL, CLASS_PEON, CLASS_UNDEAD};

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
    // 战斗 v1 时序（2026-11-03 生效层 SLK 实证）
    assert_eq!(footman.attack_point, 0.5, "udp1 → UnitWeapons.dmgpt1");
    assert_eq!(footman.backswing, 0.5, "ubs1 → UnitWeapons.backSw1");
    assert!(!footman.is_ranged, "ua1w → weapTp1=normal 近战");
}

/// 攻击时序三源（2026-11-03 生效层 SLK 实证）：dmgpt1/backSw1/weapTp1——
/// 近战步兵慢前摇、步枪兵快前摇长后摇且远程，样本钉死
#[test]
fn attack_timing_loads_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let rifleman = catalog.units.get(b"hrif").expect("步枪兵");
    assert_eq!(rifleman.attack_point, 0.17, "dmgpt1：快前摇");
    assert_eq!(rifleman.backswing, 0.7, "backSw1：长后摇");
    assert!(rifleman.is_ranged, "weapTp1=missile → 远程");

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert!(!footman.is_ranged);
    assert!(footman.attack_point > 0.0 && footman.backswing > 0.0);
}

/// 攻/甲类型双源（2026-11-03 生效层 SLK 实证）：ua1t → UnitWeapons.atkType1、
/// udty → UnitBalance.defType——减免表的行/列键。样本钉死经典克制三角锚点：
/// 步兵 Normal×Heavy、步枪兵 Piercing×Medium、英雄 Hero×Hero、建筑 Fortified
#[test]
fn attack_and_armor_types_load_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.attack_type, AttackKind::Normal);
    assert_eq!(footman.armor_type, ArmorKind::Heavy);

    let rifleman = catalog.units.get(b"hrif").expect("步枪兵");
    assert_eq!(rifleman.attack_type, AttackKind::Piercing);
    assert_eq!(rifleman.armor_type, ArmorKind::Medium);

    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert_eq!(archmage.attack_type, AttackKind::Hero, "atkType1=hero");
    assert_eq!(archmage.armor_type, ArmorKind::Hero);

    let farm = catalog.units.get(b"hhou").expect("农场");
    assert_eq!(farm.armor_type, ArmorKind::Fortified);
}

/// 弹道速度（2026-11-03 生效层 Profile 段实证）：ua1z → `*UnitFunc.txt`
/// `Missilespeed` 键（无 1/2 后缀）。远程样本钉死真值；真近战段内无键 = None
#[test]
fn projectile_speed_loads_from_unit_funcs() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let rifleman = catalog.units.get(b"hrif").expect("步枪兵");
    assert_eq!(
        rifleman.projectile_speed,
        Some(1900.0),
        "ua1z → HumanUnitFunc [hrif] Missilespeed=1900"
    );
    assert!(rifleman.is_ranged, "远程样本自证");

    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert_eq!(
        archmage.projectile_speed,
        Some(900.0),
        "ua1z → HumanUnitFunc [Hamg] Missilespeed=900"
    );

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(
        footman.projectile_speed,
        None,
        "真近战段内无 Missilespeed 键（HumanUnitFunc 实证）"
    );
}

/// 分类位三源（2026-11-03 生效层 SLK 实证）：isbldg/type 逗号表/movetp/
/// sort2 英雄桶——引擎英雄、建筑、飞行、亡灵机械各取代表样本钉死
#[test]
fn classification_bits_load_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert!(archmage.is_hero, "sort2=uher → 英雄");
    assert!(!archmage.is_building);
    assert!(archmage.moves_ground);
    assert!(!archmage.moves_flying);

    let farm = catalog.units.get(b"hhou").expect("农场");
    assert!(!farm.is_hero);
    assert!(farm.is_building, "isbldg=1 → 建筑");
    assert!(farm.classes & CLASS_MECHANICAL != 0, "type=Mechanical");
    assert!(!farm.moves_ground && !farm.moves_flying, "movetp=_ 皆非");

    let ziggurat = catalog.units.get(b"uzig").expect("绞肉塔");
    assert!(ziggurat.is_building);
    assert!(ziggurat.classes & CLASS_UNDEAD != 0, "逗号表多位：undead");
    assert!(
        ziggurat.classes & CLASS_MECHANICAL != 0,
        "逗号表多位：Mechanical"
    );

    let gryphon = catalog.units.get(b"hgry").expect("狮鹫骑士");
    assert!(gryphon.moves_flying, "movetp=fly → 飞行");
    assert!(!gryphon.moves_ground);

    let peasant = catalog.units.get(b"hpea").expect("农民");
    assert!(peasant.classes & CLASS_PEON != 0, "type=Peon");
    assert!(!peasant.is_hero && !peasant.is_building);

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.classes, 0, "type=_ 无分类位");
}
