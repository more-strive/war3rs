//! 破坏物目录语料锁（轨道⑪ G1，GAMEPLAY.md 立项；列名/树族/doo 剖面
//! 均探针定案后转锚——过程记档见 src/destructibles.rs 头注）。

use std::collections::BTreeMap;
use std::path::Path;

use w3formats::doo::DoodadFile;
use w3formats::w3o::{ObjKind, ObjectTable};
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

/// DotA war3map.w3b（可破坏物修改表）合并语料锁（G1b）：真破坏物修改面
/// （标准段 ATtr 外观覆盖、自定义段八型脚本面破坏物入册）；B002/B003/B005
/// 是**脚本专用树**（Treant 伪装树×2 与 Sprout 发芽树，doo 零放置纯
/// CreateDestructable 面）；D0xx 266 条是 w3d 装饰物族（勘误记档——旧
/// G1/G2 记「自定义破坏物走 w3b」系表族误记，真身 war3map.w3d custom=4
/// 父本全装饰族 AObd/AOnt/NOfl/ZPsh）
#[test]
fn dota_w3b_merge_corpus() {
    let Some(dir) = game_dir() else {
        eprintln!("跳过：缺少游戏资产");
        return;
    };
    let arc = Archive::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP)).unwrap();
    let w3b = arc.read("war3map.w3b").expect("DotA 归档应有 war3map.w3b");
    let table = ObjectTable::parse(&w3b, ObjKind::Destructables).unwrap();

    assert_eq!(table.format_version, 2);
    assert_eq!(
        (table.original.len(), table.custom.len()),
        (2, 8),
        "段计数：标准段 ATtr/YTlb + 自定义段 B0xx 八型"
    );

    let mut game = GameData::open(&dir).unwrap();
    let (cat, rep) = game.destructible_catalog_with_mods(Some(&table)).unwrap();

    // 合并账：父本全在册、字段全有元数据；58 字段全走 SLK 底表基值；
    // 37 字段列不在九列投影（bvcr/bmas 着色缩放、bptx 路径纹理等——渲染余量）
    assert_eq!(rep.standard_applied, 2);
    assert_eq!(rep.custom_derived, 8);
    assert!(rep.merged.orphans.is_empty(), "父本全在册");
    assert!(rep.merged.unknown_fields.is_empty(), "字段全有元数据");
    assert_eq!(rep.merged.slk_fields, 58, "SLK 基值字段数");
    assert_eq!(rep.ignored_fields, 37, "九列投影外字段数（渲染余量）");

    // 目录规模：247 基表 + 8 派生
    assert_eq!(cat.entries.len(), 255);

    // 标准段覆盖不破坏九列基值（ATtr 外观列 190/190/190+1.1 缩放走忽略账）
    let at = cat.entries.get(b"ATtr").expect("ATtr 在册");
    assert_eq!(at.hp, 50, "基值不被外观覆盖污染");
    assert_eq!(at.num_var, 5);

    // 脚本树族：伪装树×2 + 发芽树——LTlt 父本继承（HP50/树判据/Wood/
    // 半径 128/变体 10）+ bnam 覆盖名；doo 零放置、纯脚本创建面
    for (id, name, model) in [
        (
            *b"B002",
            "Treant Tree",
            r"Doodads\Terrain\LordaeronTree\LordaeronTree",
        ),
        (
            *b"B003",
            "Treant Tree Scourge",
            r"Doodads\Terrain\NorthrendTree\NorthrendTree.mdl",
        ),
        (
            *b"B005",
            "Sprout Tree",
            r"Doodads\Terrain\LordaeronTree\LordaeronTree",
        ),
    ] {
        let e = cat
            .entries
            .get(&id)
            .unwrap_or_else(|| panic!("{} 在册", w3objdata::id4(id)));
        assert!(e.is_tree, "{} 是树族", w3objdata::id4(id));
        assert_eq!(e.hp, 50, "{} 父本 HP 继承", w3objdata::id4(id));
        assert_eq!(
            e.sel_radius,
            128.0,
            "{} 父本判定半径继承",
            w3objdata::id4(id)
        );
        assert_eq!(e.num_var, 10, "{} 父本变体继承", w3objdata::id4(id));
        assert_eq!(
            e.name.as_deref(),
            Some(name),
            "{} 覆盖名",
            w3objdata::id4(id)
        );
        assert_eq!(
            e.model_path.as_deref(),
            Some(model),
            "{} 模型",
            w3objdata::id4(id)
        );
    }

    // 基表直读对照（None 直通 = 基表口径，账断言收尾）
    let (cat0, rep0) = game.destructible_catalog_with_mods(None).unwrap();
    assert_eq!(cat0.entries.len(), 247);
    assert_eq!(
        (
            rep0.standard_applied,
            rep0.custom_derived,
            rep0.ignored_fields
        ),
        (0, 0, 0)
    );

    // 合并视图树族：基表 27 地形树族全集 + 脚本树恰 3 型增量
    // （BTtc/BTtw 等 B 前缀地形树属基表——增量判据对基表全集求差）
    let tree_count = cat.entries.values().filter(|e| e.is_tree).count();
    let base_tree_count = cat0.entries.values().filter(|e| e.is_tree).count();
    assert_eq!(
        tree_count,
        base_tree_count + 3,
        "树族总数 = 基表 + 脚本树 3（{}+3）",
        base_tree_count
    );
    let base_trees: std::collections::BTreeSet<[u8; 4]> = cat0
        .entries
        .iter()
        .filter(|(_, e)| e.is_tree)
        .map(|(id, _)| *id)
        .collect();
    let mut added_trees: Vec<String> = cat
        .entries
        .iter()
        .filter(|(id, e)| e.is_tree && !base_trees.contains(*id))
        .map(|(id, _)| String::from_utf8_lossy(id).to_string())
        .collect();
    added_trees.sort();
    assert_eq!(added_trees, ["B002", "B003", "B005"], "树族增量=脚本树全集");

    // 非树自定义破坏物实值（路障 9999/魔像 150/笼 100/陷阱 rad=1）
    let b0 = cat.entries.get(b"B000").expect("B000 在册");
    assert_eq!(b0.hp, 9999, "路障 HP");
    assert!(!b0.is_tree);
    assert_eq!(b0.sel_radius, 256.0);
    assert_eq!(
        b0.model_path.as_deref(),
        Some(r"Doodads\Barrens\Rocks\BarrensFissure\BarrensFissure0.mdl")
    );
    assert_eq!(
        cat.entries.get(b"B006").map(|e| e.name.as_deref()),
        Some(Some("Ice Blocker"))
    );
    let b1 = cat.entries.get(b"B001").expect("B001 在册");
    assert_eq!((b1.hp, b1.armor.as_deref()), (150, Some("Ethereal")));
    let b7 = cat.entries.get(b"B007").expect("B007 在册");
    assert_eq!((b7.hp, b7.sel_radius), (50, 1.0), "陷阱微半径");
    assert_eq!(
        b7.model_path.as_deref(),
        Some(r"units\nightelf\Wisp\Wisp.mdl")
    );

    // 勘误锁：D0xx 不在本册（w3d 装饰物族）
    assert!(!cat.entries.contains_key(b"D00B"));
    assert!(!cat.entries.contains_key(b"D000"));
}
