//! S3 数据源定案锁（轨道⑩，2026-11-06 探针反转）：**DotA 6.83d 的物品
//! 商店货架本地可推导**——推翻 162 刀「物品店目录本地不可得（外部阻塞）」。
//!
//! 三层实证（探针全破，详见 SOLO.md S3 / ROADMAP 3.4 记档）：
//! 1. **导入改版底表范式**：本图无 w3u/w3t，自定义单位全走图内导入
//!    `Units\{UnitData,UnitAbilities,UnitUI,UnitBalance}.slk` 改版
//!    （w3x 8.2MB vs 列名 775KB——隐藏内容即此）。GameData 级联
//!    `overlay_map` 本就读它——UnitCatalog 一直看得见这些单位。
//! 2. **六物品店静态货架**：n00V/n00W/n002/n00X/n009/n0HE（各 ×6 实体）
//!    的 `Sellunits` = h0XX **dummy 单位**表（真物品的货架化身）；
//!    酒馆 n005/ntav 卖英雄同款机制。162 只查了 `Sellitems`（=0）而
//!    漏了 units face 有货——`SellLists.items` 空 ≠ 货架空。
//! 3. **价格互证**：dummy 单位带真金价（UnitBalance.ugol——h03M=1800、
//!    h03X=775，与脚本 Recipe_Definitions 的 FU0 数组一致）；真物品码
//!    （I0XX）在脚本平行数组里是十进制字面量（InitTrig_Recipe_Definitions
//!    的 FT0/FR0/FP0/FQ0/G00/GI0/FU0——成品/组件 dummy/图标/充能/价格）。
//!
//! 购买机制定案：引擎卖 dummy 单位（店 abilList 带 Asid/Apit）→ 脚本
//! SELL 处理器把 dummy 换成真物品。dummy↔物品映射全解 + 货架接线归
//! S3 实施刀（本刀只锁数据面锚）。
//!
//! 基表 ngme（地精商人）的 `Sellitems` 一并锁——items face 在 base game
//! 数据上是可用的，只是本图物品店不走它。

use std::path::Path;

use w3mpq::Archive;
use w3objdata::GameData;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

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

fn rc(s: &str) -> [u8; 4] {
    let b = s.as_bytes();
    [b[0], b[1], b[2], b[3]]
}

/// 图内主脚本文本（CR 行尾归一——打包器机器纹路）
fn map_script_text(map_path: &std::path::Path) -> String {
    let arc = Archive::open(map_path).unwrap();
    let name = ["scripts\\war3map.j", "war3map.j"]
        .into_iter()
        .find(|n| arc.find(n).is_some())
        .expect("主脚本应在");
    let raw = arc.read(name).unwrap();
    let text = String::from_utf8_lossy(&raw).into_owned();
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// 六物品店的 dummy 货架（数量 + 首/尾锚）。数量来自图内
/// NeutralUnitFunc.txt 的 Sellunits 列（n00V=10、其余 12——探针直读）。
#[test]
fn dota_item_shops_sell_dummy_unit_shelves() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();

    // (店, 货架数, 首位, 尾位) —— 全部 h0XX dummy（真物品的货架化身）
    let shops = [
        ("n00V", 10usize, "h03M", "h0DV"),
        ("n00W", 12, "h03C", "h0EA"),
        ("n002", 12, "h0BA", "h0EC"),
        ("n00X", 12, "h031", "h0E9"),
        ("n009", 12, "h07S", "h0BQ"),
        ("n0HE", 12, "h03S", "h0EU"),
    ];
    for (shop, count, first, last) in shops {
        let lists = catalog
            .sales
            .get(&rc(shop))
            .unwrap_or_else(|| panic!("{shop} 应有卖品面（S3 数据源定案的货架所在）"));
        assert!(
            lists.items.is_empty(),
            "{shop} 物品面应空（162 定案的 Sellitems=0 保持——货架在 units 面）"
        );
        assert_eq!(
            lists.units.len(),
            count,
            "{shop} Sellunits 货架数（162 后被误读为「无货」的真相）"
        );
        assert_eq!(lists.units.first(), Some(&rc(first)), "{shop} 首位");
        assert_eq!(lists.units.last(), Some(&rc(last)), "{shop} 尾位");
        // 货架成员全是 h0XX dummy 单位（物品化身——不是可玩单位）
        assert!(
            lists.units.iter().all(|u| u[0] == b'h'),
            "{shop} 货架应全为 h0XX dummy"
        );
    }
}

/// 酒馆 roster 对照（12 英雄 ×2——S2 英雄货架的数据地基，量级互证：
/// 物品店货架与酒馆同机制同量级，并非「个别残段」）。
#[test]
fn dota_taverns_still_sell_heroes() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    for (tavern, first) in [("n005", "U006"), ("ntav", "H008")] {
        let lists = catalog
            .sales
            .get(&rc(tavern))
            .unwrap_or_else(|| panic!("{tavern} 酒馆应有 Sellunits"));
        assert_eq!(lists.units.len(), 12, "{tavern} 12 英雄");
        assert_eq!(lists.units.first(), Some(&rc(first)));
    }
}

/// dummy 带真金价（UnitBalance.goldcost，与脚本 Recipe_Definitions 的 FU0
/// 互证——价格本地可得，S3 实施刀的货架标价地基）。
///
/// ✅ **SLK 行继承已应用（第二百二十四刀兑现 222 刀的发现）**：稀疏
/// dummy 行的 goldcost 按 same-as-above 承接上行（h03M ← h03L 的 1800），
/// 全货架价与脚本价格表 101/105 双源吻合。英雄关键数值列全自有
/// （八字抽样实证）——继承对英雄零影响。
#[test]
fn dota_dummy_prices_and_base_shop_items_face() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();

    // h03X=775 / h03L=1800（自有行）；h03M=1800（行继承承接 h03L——
    // 224 刀前此处为 0，发现转正面锁）
    for (unit, gold) in [("h03X", 775), ("h03L", 1800), ("h03M", 1800)] {
        let data = catalog
            .units
            .get(&rc(unit))
            .unwrap_or_else(|| panic!("{unit} 应在目录（导入改版 UnitBalance.slk）"));
        assert_eq!(data.gold_cost, gold, "{unit} 金价（货架标价数据源）");
    }

    // ⚠ 基表缺口记档（非本刀面）：base game 的 NeutralUnitFunc.txt 里
    // ngme 段有 `Sellitems=phea,pman,pinv,shea,spro,wneg,gemt,stwp`（探针
    // 直读文本实证——items face 在 base 数据上存在），但 **sales 侧表未
    // 收录 ngme**（解析面不读基表 NeutralUnitFunc）——units.rs 在途归
    // 货架图标窗，勘误与补读归其后续刀/S3 实施刀。
    // ✅ 基表缺口已收口（第二百三十八刀）：Func 表改段级补缺合并——
    // base 独有段（ngme）补入，图内段不逐键污染。**生效版级联货单
    // 真值锁**：War3Patch 的 ngme 段（11 件——1.26 生效口径；war3.mpq
    // base 版 8 件含 phea 被 Patch 改版替换，探针双源互证）逐位同序
    let ngme = catalog.sales.get(&rc("ngme")).expect("ngme 应入 sales");
    let want: Vec<[u8; 4]> = [
        "stwp", "bspd", "dust", "tret", "prvt", "cnob", "stel", "pnvl", "shea", "spro", "pinv",
    ]
    .iter()
    .map(|s| rc(s))
    .collect();
    assert_eq!(ngme.items, want, "ngme 生效版货单（Patch 级联 11 件全序）");
}

/// dummy↔物品映射语料锁（S3 物品名刀）：真图脚本 121 对，锚
/// h011→I00A（Boots of Speed——G00 图标 BTNBootsOfSpeed / FU0 价 450
/// 双互证；消费点 `UnitAddItemById(SFI,FQ0[F4O])` 定案买 dummy 给
/// FQ0 物品）。**全货架可名化率**一并锁：六店 dummy 在映射表中的
/// 覆盖率（= 货架条目能显示真物品名的比例）
#[test]
fn dota_shop_item_map_from_script() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let text = map_script_text(&map_path);
    let m = w3objdata::parse_shop_item_map(&text);
    // 严相邻（同块配对）= 120：另一版 3 行窗探针的 121 含一个跨条目
    // 假阳性（FP0 块尾跨进下一块的 FQ0）——严相邻是唯一可信口径
    assert_eq!(m.len(), 120, "同块 FP0/FQ0 相邻赋值全量");
    assert_eq!(m.get(&rc("h011")), Some(&rc("I00A")), "Boots of Speed 锚");

    // 全货架覆盖率：六店 Sellunits 的每个 dummy 都应能名化
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    let mut shelf = 0usize;
    let mut named = 0usize;
    for shop in ["n00V", "n00W", "n002", "n00X", "n009", "n0HE"] {
        let Some(lists) = catalog.sales.get(&rc(shop)) else {
            continue;
        };
        for dummy in &lists.units {
            shelf += 1;
            named += m.contains_key(dummy) as usize;
        }
    }
    assert_eq!(shelf, 70, "六店货架总量（222 刀锁）");
    // 名化率 43/70（2026-11-06 实测）：其余 27 个货架 dummy 的块是
    // 「配方卷轴 / dummy-only」形态（FQ0=0 或缺，价格+卷轴图标在块内）
    // ——它们是合成系条目，直购物品经 marker 互链在更深层（S3 余量
    // 记档 SOLO 行）。客户端如实回退 4CC（218 的降级口径）
    assert_eq!(named, 43, "同块直连映射覆盖数（43/70——余 27 归合成系）");
}
