//! 真语料锁（183 刀）：名字层 `Units\*UnitStrings.txt` 与保护图的隐藏段级联。
//!
//! 两条事实在这里钉死：
//! 1. **基表安装**：`[Hamg] Name=` / `Propernames=` 有值（语言随安装——
//!    断言只断"有名字"，不断文案，避免把 zhCN 安装写死进测试）；
//! 2. **图内覆盖**：DotA 6.83d 的 listfile 被裁剪到 14 条，`mpq list` 看不见
//!    字符串段，但按名直读命中 `Units\HumanUnitStrings.txt`（99 KB，552 段）。
//!    覆盖后同一 rawcode 的名字换成图内英文（`[Hamg] Name="Treant Protector"`），
//!    证明名字层走的是**与数值面同一条级联**，而不是基表直读。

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

/// 基表安装：单位名字与英雄名册都解得出来
#[test]
fn base_install_yields_names_and_proper_names() {
    let Some((game_dir, _)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    // 名字覆盖率：底表 836 单位，多数带 Name=（缺席者按空处理，不伪造）
    assert!(
        catalog.names.len() > 500,
        "名字表过少：{}",
        catalog.names.len()
    );
    let hamg = catalog.names.get(b"Hamg").expect("大魔法师应有名字");
    assert!(!hamg.trim().is_empty());
    let footman = catalog.names.get(b"hfoo").expect("步兵应有名字");
    assert!(!footman.trim().is_empty());

    // 名册：英雄才有 Propernames（13 个逗号分隔名，原版按创建序轮取）
    let proper = catalog.proper_names.get(b"Hamg").expect("英雄应有名册");
    assert!(proper.len() >= 10, "名册条目过少：{}", proper.len());
    assert!(proper.iter().all(|n| !n.trim().is_empty()));
    assert!(
        !catalog.proper_names.contains_key(b"hfoo"),
        "非英雄不应带名册"
    );
}

/// 保护图的隐藏字符串段经级联覆盖基表（同 rawcode 换名 = 覆盖生效的硬证）
#[test]
fn dota_map_strings_override_base_names() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    let base = game.unit_catalog(None).unwrap();
    let base_hamg = base.names.get(b"Hamg").cloned().expect("基表名字");

    game.overlay_map(Archive::open(&map_path).unwrap());
    let dota = game.unit_catalog(None).unwrap();

    let map_hamg = dota
        .names
        .get(b"Hamg")
        .expect("图内字符串段应覆盖同名 rawcode");
    assert_eq!(
        map_hamg, "Treant Protector",
        "图内段直读实证（[Hamg] Name=\"Treant Protector\"）"
    );
    assert_ne!(map_hamg, &base_hamg, "覆盖必须真的换名，不是基表直读");
    assert_eq!(
        dota.proper_names.get(b"Hamg").map(Vec::as_slice),
        Some(["Rooftrellen".to_string()].as_slice()),
        "图内名册（单名）覆盖基表 13 名册"
    );

    // 图内段是整表（552 段），名字表规模随之放大
    assert!(
        dota.names.len() > base.names.len(),
        "图内名字表 {} 应多于基表 {}",
        dota.names.len(),
        base.names.len()
    );
}
