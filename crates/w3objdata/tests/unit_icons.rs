//! 真语料锁（S2 余量·货架行图标刀）：图标层 `uico` → Profile 段 `Art=`。
//!
//! 数据面定案（2026-11-06 探针）：unitUI.slk **无图标列**（25 列实证）、
//! DotA 优化图**无 w3u**（自定义单位全在图内 SLK 影子表）——单位图标的
//! 唯一源 = `uico` 元数据行指向的 Profile 段 `Units\*UnitFunc.txt` 的
//! `Art=`，与 usei/useu（Sellitems/Sellunits）同一条元数据正规链。

use std::path::Path;

use w3mpq::Archive;
use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn fixtures() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    if game.join("war3.mpq").is_file() && map.is_file() {
        Some((game, map))
    } else {
        eprintln!("跳过：游戏资产或地图缺席");
        None
    }
}

/// 基表安装：底表单位多数带 `Art=`（按钮图标路径）
#[test]
fn base_install_yields_unit_icons() {
    let Some((game_dir, _)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    eprintln!("base icons = {}", catalog.icons.len());
    let pal = catalog.icons.get(b"Hpal").expect("圣骑士应有图标");
    eprintln!("Hpal = {pal}");
    let footman = catalog.icons.get(b"hfoo").expect("步兵应有图标");
    eprintln!("hfoo = {footman}");
    assert!(
        pal.to_lowercase().contains("btn"),
        "圣骑士图标是按钮图：{pal}"
    );
    assert!(
        footman.to_lowercase().contains("btn"),
        "步兵图标是按钮图：{footman}"
    );
}

/// DotA 覆盖：酒馆英雄段（图内 UnitFunc 影子）全量带图标
#[test]
fn dota_overlay_covers_tavern_heroes() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    // 大写 4CC 首字节 = DotA 英雄/自定义段（180 刀同判据）；只统计目录里
    // 真实存在的英雄族行
    let hero_codes: Vec<[u8; 4]> = catalog
        .units
        .keys()
        .filter(|k| k[0].is_ascii_uppercase() && k.len() == 4)
        .copied()
        .collect();
    eprintln!("hero-family codes = {}", hero_codes.len());
    let with_icon = hero_codes
        .iter()
        .filter(|k| catalog.icons.contains_key(*k))
        .count();
    eprintln!("with icon = {with_icon}");
    for k in hero_codes.iter().take(10) {
        let code = String::from_utf8_lossy(k).trim().to_string();
        eprintln!("  {code} = {:?}", catalog.icons.get(k));
    }
    // 全量锁（231/231——第二百三十八刀行级补缺后生效集：图内 185
    // 英雄 + base 补缺单位在图内 UnitBalance 有行而入英雄族 46）
    assert_eq!(hero_codes.len(), 231, "英雄族行数（生效集语料锚）");
    assert_eq!(
        with_icon,
        hero_codes.len(),
        "酒馆英雄图标应全量带值（{}/{}）",
        with_icon,
        hero_codes.len()
    );
    // 抽样锚：路径形态 = ReplaceableTextures\CommandButtons\BTN*.blp
    let spot = catalog.icons.get(b"E002").expect("E002 应有图标");
    assert_eq!(
        spot, "ReplaceableTextures\\CommandButtons\\BTNRevenant.blp",
        "E002 图标语料锚"
    );
}
