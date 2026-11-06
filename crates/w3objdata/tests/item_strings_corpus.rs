//! 真语料锁（物品 tooltip 数据半边）：`Units\ItemStrings.txt` 级联。
//!
//! 数据面定案（2026-11-07 探针，probe_item_strings.rs 已删）：
//! 1. **基表**（war3.mpq）：133 段、五键面 Name/Hotkey/Tip/Ubertip/
//!    Description，裸值形；War3Patch 中文覆盖（278 段）；
//! 2. **图内整文件替换**：DotA 6.83d 图内 1025 段英文表（997 个 I0XX
//!    自定义物品 + 28 基表段）——基表段（amrc 等）在图内局缺席
//!    （级联「取最新归档」的整文件语义锁）；
//! 3. **图内值**：引号包裹 + 色码/占位符——英文稳定可钉。

use std::path::Path;

use w3mpq::Archive;
use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn fixtures() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    (game.join("war3.mpq").is_file() && map.is_file()).then_some((game, map))
}

/// 基表安装：标准物品的名称/提示/说明/热键都解得出来（语言无关断言）
#[test]
fn base_install_yields_item_texts() {
    let Some((game_dir, _)) = fixtures() else {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    let t = game.item_strings();
    eprintln!("base sections = {}", t.sections());
    assert!(t.sections() > 100, "物品段应成规模：{}", t.sections());
    let name = t.name(*b"amrc").expect("amrc 应有名称");
    assert!(!name.is_empty());
    let tip = t.tip(*b"amrc").expect("amrc 应有购买提示");
    assert!(
        tip.contains("|cffffcc00"),
        "Tip 含热键色码（如实透传）：{tip}"
    );
    let uber = t.ubertip(*b"amrc").expect("amrc 应有说明");
    // 占位符语言无关锚（中文补丁层是 <AIrt,DataA1> 形、英文基表 Data11）
    assert!(uber.contains("<AIrt,"), "Ubertip 含占位符（透传）：{uber}");
    assert_eq!(t.hotkey(*b"amrc"), Some("R"), "召回护符热键 R（国际锚）");
}

/// 图内整文件替换：1025 段英文表、Manta I007 全量锚、基表段缺席
#[test]
fn dota_overlay_replaces_item_texts() {
    let Some((game_dir, map)) = fixtures() else {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map).unwrap());
    let t = game.item_strings();
    assert!(
        t.sections() > 1000,
        "图内整表 ~1025 段（探针锚）：{}",
        t.sections()
    );
    // Manta 样张（探针铁证）：名带色码对、说明全量英文
    let name = t.name(*b"I007").expect("I007 应在");
    assert!(name.contains("Illusion"), "Manta 名（色码透传）：{name}");
    // 图内键迁移（探针铁证）：Tip/Ubertip 置空、说明真身在 Description=
    assert_eq!(t.ubertip(*b"I007"), None, "优化图 Ubertip 置空（键迁移锁）");
    let desc = t.description(*b"I007").expect("I007 说明应在 Description");
    assert!(desc.contains("mirror images"), "幻象说明：{desc}");
    assert!(desc.contains("75 seconds"), "75 秒持续锚：{desc}");
    // 基表段缺席 = 整文件替换语义（非段级合并——与 AbilityStrings 的
    // 族内多文件后读胜不同，这是单文件族「最新归档胜」）
    assert_eq!(t.name(*b"amrc"), None, "基表段被图内整表替换出局");
}
