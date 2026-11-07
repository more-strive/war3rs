//! 破坏物目录语料锁（轨道⑪ G1，GAMEPLAY.md 立项；列名/树族/doo 剖面
//! 均探针定案后转锚——过程记档见 src/destructibles.rs 头注）。

use std::collections::BTreeMap;
use std::path::Path;

use w3formats::doo::DoodadFile;
use w3mpq::Archive;
use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn game_dir() -> Option<std::path::PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    path.join("war3.mpq").is_file().then_some(path)
}

/// DestructableData 底表直读锚：树墙实值（HP 50/targType tree/Wood 护甲/
/// AshenTree 模型/变体 5）+ 行数 + 查无 None + 装饰物表在册判据的分族面
#[test]
fn destructible_data_corpus() {
    let Some(dir) = game_dir() else {
        eprintln!("跳过：缺少游戏资产");
        return;
    };
    let mut game = GameData::open(&dir).unwrap();
    let catalog = game.destructible_catalog().unwrap();

    let at = catalog.entries.get(b"ATtr").expect("灰谷树墙在册");
    assert_eq!(at.hp, 50, "树墙 HP 基值");
    assert!(at.is_tree, "targType=tree 是树族判据");
    assert_eq!(at.armor.as_deref(), Some("Wood"));
    assert_eq!(
        at.model_path.as_deref(),
        Some(r"Doodads\Terrain\AshenTree\AshenTree")
    );
    assert_eq!(at.num_var, 5, "变体数");
    assert!(!at.walkable && !at.selectable, "树墙不可走不可选中");
    assert_eq!(at.sel_radius, 128.0);
    assert!(
        at.name
            .as_deref()
            .is_some_and(|n| n.starts_with("WESTRING_")),
        "Name 原文 WESTRING 键透传：{:?}",
        at.name
    );

    let nt = catalog.entries.get(b"NTtw").expect("诺森德树墙在册");
    assert!(nt.is_tree && nt.hp == 50, "同族同基值");
    assert_eq!(
        catalog.entries.get(b"BTtw").expect("贫瘠之地树墙").num_var,
        10
    );

    // 分族面：装饰物（灌木 ZPsh）不在破坏物表——两表混居 doo，在册判据即分族
    assert!(
        !catalog.entries.contains_key(b"ZPsh"),
        "装饰物归 DoodadData"
    );
    // 图内自定义破坏物（D00B×227）不在基表——w3b 修改表归 G1b
    assert!(!catalog.entries.contains_key(b"D00B"));
    assert_eq!(catalog.entries.len(), 247, "生效层行数（分布锁）");
}

/// DotA 6.83d 的 war3map.doo 放置剖面锁：总量/树族 top2/flags 与 life
/// 实测分布（位义待 G2 定案——本锁防解析漂移，不解释语义）
#[test]
fn dota_doo_placement_corpus() {
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    if !map_path.is_file() {
        eprintln!("跳过：缺少地图语料");
        return;
    }
    let arc = Archive::open(&map_path).unwrap();
    let doo = arc
        .read("war3map.doo")
        .expect("DotA 归档应有 war3map.doo（树放置段）");
    let file = DoodadFile::parse(&doo).unwrap();
    assert_eq!((file.format_version, file.sub_version), (7, 11));
    assert_eq!(file.doodads.len(), 5198, "放置条目总量");

    let mut hist: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    let mut flags: BTreeMap<u8, usize> = BTreeMap::new();
    let mut life: BTreeMap<u8, usize> = BTreeMap::new();
    for d in &file.doodads {
        *hist.entry(d.id).or_default() += 1;
        *flags.entry(d.flags).or_default() += 1;
        *life.entry(d.life).or_default() += 1;
    }
    assert_eq!(hist.len(), 70, "类型数");
    assert_eq!(hist.get(b"ATtr"), Some(&2061), "灰谷树墙 top1");
    assert_eq!(hist.get(b"NTtw"), Some(&1551), "诺森德树墙 top2");
    // 树族占六成强：吃树/链树技能的目标面在量级上成立
    let trees: usize = [*b"ATtr", *b"NTtw", *b"NTtc"]
        .iter()
        .filter_map(|k| hist.get(k))
        .sum();
    assert!(trees * 100 / file.doodads.len() > 60, "树族占比 {trees}");
    assert_eq!(
        flags,
        BTreeMap::from([(2, 4463), (3, 734), (6, 1)]),
        "flags 分布"
    );
    assert_eq!(
        life,
        BTreeMap::from([(100, 3871), (255, 1327)]),
        "life 分布"
    );
}

/// 树族全可解析：doo 里的树型 id 在破坏物目录全在册且 is_tree
#[test]
fn dota_trees_resolve_in_catalog() {
    let (Some(dir), has_map) = (
        game_dir(),
        Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP).is_file(),
    ) else {
        eprintln!("跳过：缺少语料");
        return;
    };
    if !has_map {
        eprintln!("跳过：缺少地图语料");
        return;
    }
    let mut game = GameData::open(&dir).unwrap();
    let catalog = game.destructible_catalog().unwrap();
    let arc = Archive::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP)).unwrap();
    let file = DoodadFile::parse(&arc.read("war3map.doo").unwrap()).unwrap();

    // 基表在册的树型全集锁（探针发现面 → 精确锁）：恰 4 型——
    // 树墙 ATtr/NTtw（主林）+ 树丛 ATtc/NTtc。吃树/链树的目标面 = 这四型
    let mut tree_ids: Vec<String> = Vec::new();
    for d in &file.doodads {
        if let Some(entry) = catalog.entries.get(&d.id) {
            if entry.is_tree {
                let s = String::from_utf8_lossy(&d.id).to_string();
                if !tree_ids.contains(&s) {
                    tree_ids.push(s);
                }
            }
        }
    }
    tree_ids.sort();
    assert_eq!(tree_ids, ["ATtc", "ATtr", "NTtc", "NTtw"], "树族全集");
}
