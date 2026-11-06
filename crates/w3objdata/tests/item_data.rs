//! 真实语料锁：ItemData.slk 数值锚（探针定案 2026-11-04，273 行 /
//! Items 元数据 29 字段全走正规链）。名字层随安装语言（本机 1.27 中文），
//! 断言只锁「在/不在」不锁具体文字。无游戏资产时跳过。

use std::path::Path;

use w3objdata::{GameData, ItemClass};

fn open() -> Option<GameData> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return None;
    }
    Some(GameData::open(&path).unwrap())
}

/// rat9 攻击之爪 +9：Permanent 档位形状（uses='-'、usable=0、pickRandom=1）
#[test]
fn claws_of_attack_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.item_catalog(None).unwrap();
    assert!(catalog.items.len() > 250, "底表 273 行（1.27 实测）");
    assert!(catalog.orphans.is_empty());
    let claw = catalog.items.get(b"rat9").expect("rat9 在底表");
    assert_eq!((claw.level, claw.gold_cost, claw.lumber_cost), (3, 300, 0));
    assert_eq!(claw.class, ItemClass::Permanent);
    assert_eq!(claw.uses, None, "Permanent 无充能");
    assert!(!claw.usable, "爪类被动不可主动使用");
    assert!(claw.droppable && claw.sellable && claw.pawnable);
    assert!(claw.pick_random, "随机掉落池候选");
    assert!(!claw.powerup);
    assert!(claw.name.is_some(), "名字层在（语言随安装，不锁文字）");
}

/// gold 金币箱 / mnst 法力石：PowerUp 与 Charged 两形的充能/旗标差异
#[test]
fn powerup_and_charged_shapes() {
    let Some(mut game) = open() else { return };
    let catalog = game.item_catalog(None).unwrap();
    let gold = catalog.items.get(b"gold").expect("gold 在底表");
    assert_eq!(gold.class, ItemClass::PowerUp);
    assert_eq!(gold.gold_cost, 150);
    assert_eq!(gold.uses, Some(1));
    assert!(gold.usable && gold.perishable && gold.powerup);
    assert!(!gold.sellable, "PowerUp 不可贩卖");

    let stone = catalog.items.get(b"mnst").expect("mnst 在底表");
    assert_eq!((stone.level, stone.class), (4, ItemClass::Charged));
    assert_eq!(stone.uses, Some(1), "Charged 初始充能");
    assert_eq!(stone.ability_ids.len(), 2, "AIm2,AIrn 逗号技能表");
    assert_eq!(stone.ability_ids[0], *b"AIm2");
    assert_eq!(stone.ability_ids[1], *b"AIrn");

    // odef 黑暗之珠：高级 Permanent（等级 6 / 600 金）
    let orb = catalog.items.get(b"odef").expect("odef 在底表");
    assert_eq!((orb.level, orb.gold_cost), (6, 600));
    assert_eq!(orb.class, ItemClass::Permanent);
    assert_eq!(orb.uses, None);

    // amrc 召唤护身符：Miscellaneous 可用即耗（名册里唯一带 AIrt 技能链）
    let amu = catalog.items.get(b"amrc").expect("amrc 在底表");
    assert_eq!(amu.class, ItemClass::Miscellaneous);
    assert!(amu.usable && amu.perishable);
    assert_eq!(amu.ability_ids, [*b"AIrt"]);
    assert_eq!(amu.level, 0, "Miscellaneous 零档位");
}

/// 商店库存三件语料锁（3.12）：`isst/isto/istr` → stockStart/stockMax/stockRegen。
/// 4CC 与字段名反直觉（isto=max、istr=regen、isst=start）——元数据行与真值双锁；
/// 1.27 级联实测：首发 0、补货 120s，上限随物品档位 1/2/3
#[test]
fn shop_stock_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.item_catalog(None).unwrap();
    for (id, max) in [(*b"rat9", 1u32), (*b"pams", 2), (*b"gold", 3)] {
        let d = &catalog.items[&id];
        assert_eq!(d.stock_start, Some(0), "首发延迟");
        assert_eq!(d.stock_max, Some(max), "库存上限");
        assert_eq!(d.stock_regen, Some(120), "补货间隔秒");
    }
}

/// HUD 真图标语料锁（iico → ItemFunc.txt 段内 Art=）：ItemData.slk 没有
/// art 列，图标在 Profile 段表（与名字的 ItemStrings 同族，2026-11-05
/// 探针定案：底表 273/273 全带图标；被动/主动前缀族见 ability_data.rs）
#[test]
fn item_art_paths_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.item_catalog(None).unwrap();
    let art = |id: &[u8; 4]| catalog.items.get(id).and_then(|d| d.art.as_deref());
    assert_eq!(
        art(b"rat9"),
        Some(r"ReplaceableTextures\CommandButtons\BTNClawsOfAttack.blp"),
        "攻击之爪"
    );
    assert_eq!(
        art(b"gold"),
        Some(r"ReplaceableTextures\CommandButtons\BTNChestOfGold.blp"),
        "金币箱"
    );
    // 全表覆盖率：ItemFunc 对底表逐行有 Art=（0 行例外）
    let with = catalog.items.values().filter(|d| d.art.is_some()).count();
    assert_eq!(with, catalog.items.len(), "273/273 全带图标（探针实证）");
}

/// 装备移速链的**物品半边**语料锁（第一百八十六刀）：真图 9 件物品
/// 引用 `AIms` 族能力（速度之靴 3 件 I02T/I05Y/I05Z 共用 A05U+50）。
/// 这条锁的是「物品 → 能力码」这一跳；能力码 → 数值由 ability_data
/// 的 `dota_item_move_speed_bonus_anchor` 锁，桥的求和量化由
/// `backend::tests::item_speed_bonus_reaches_world` 锁——三段合起来才
/// 是完整链路（任一环断了端到端的鞋就不生效）。
#[test]
fn dota_items_reference_move_speed_abilities() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.item_catalog(None).unwrap();

    // 速度之靴（+50）：三个皮肤/升级件共用 A05U
    for id in [b"I02T", b"I05Y", b"I05Z"] {
        let it = catalog
            .items
            .get(id as &[u8; 4])
            .unwrap_or_else(|| panic!("{:?} 在图内物品表", std::str::from_utf8(id)));
        assert!(
            it.ability_ids.iter().any(|a| a == b"A05U"),
            "{:?} 应挂 A05U：{:?}",
            std::str::from_utf8(id),
            it.ability_ids
        );
    }

    // 引用 AIms 族的物品共 9 件（图内直读计数——挂载改动即红）；
    // I02O 直接挂基座码 AIms，其余 8 件挂别名码
    let speed_codes: [[u8; 4]; 11] = [
        *b"AIms", *b"A00D", *b"A05U", *b"A0JO", *b"A0QI", *b"A0UW", *b"A0V0", *b"A12V", *b"A1VR",
        *b"A2HR", *b"A2I9",
    ];
    let carriers = catalog
        .items
        .values()
        .filter(|i| i.ability_ids.iter().any(|a| speed_codes.contains(a)))
        .count();
    assert_eq!(carriers, 9, "带移速能力的物品件数（图内实测）");
}

/// 第一百八十九刀：四族装备属性能力的**物品引用面**锁。
/// 载体计数 = 图内 ItemData.slk `abilList` 直读（挂载改动即红）；
/// 单件锚证明「物品 → 能力码 → 族」这一跳不失真
#[test]
fn dota_items_reference_stat_bonus_abilities() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.item_catalog(None).unwrap();
    let item = |id: &[u8; 4]| {
        catalog
            .items
            .get(id)
            .unwrap_or_else(|| panic!("{:?} 在图内物品表", std::str::from_utf8(id)))
    };

    // 单件锚：四族各取一件真物品（伤害/护甲/生命/魔法）
    for (id, code) in [
        (b"I045", b"AIt9"),
        (b"I047", b"AId4"),
        (b"I053", b"AIlz"),
        (b"I04B", b"AImz"),
    ] {
        let it = item(id);
        assert!(
            it.ability_ids.iter().any(|a| a == code),
            "{:?} 应挂 {:?}：{:?}",
            std::str::from_utf8(id),
            std::str::from_utf8(code),
            it.ability_ids
        );
    }

    // 载体计数（图内实测）：攻击 58 / 护甲 43 / 生命 9 / 魔法 5。
    // 判据走**族**而非码字面：物品 abilList 挂的多是别名（AIt9/AId4…），
    // 别名 → 基座码这一跳由 ability catalog 的 `code` 列给出
    let abilities = game.ability_catalog(None).unwrap();
    let count = |family: &[u8; 4]| {
        catalog
            .items
            .values()
            .filter(|i| {
                i.ability_ids.iter().any(|a| {
                    abilities
                        .abilities
                        .get(a)
                        .is_some_and(|ab| ab.code.as_ref() == Some(family))
                })
            })
            .count()
    };
    assert_eq!(count(b"AIat"), 58, "AIat 载体（图内实测）");
    assert_eq!(count(b"AIde"), 43, "AIde 载体（图内实测）");
    assert_eq!(count(b"AIml"), 9, "AIml 载体（图内实测）");
    assert_eq!(count(b"AImm"), 5, "AImm 载体（图内实测）");
}

/// 第一百九十二刀：`AIas` 攻速族的**物品引用面**锁。载体计数 = 图内
/// `ItemData.slk` `abilList` 直读（挂载改动即红）；单件锚证明「物品 →
/// 能力码 → 族 → 数值」四跳不失真（手套 +15% / 振奋 +55% / 月华 +120%）
#[test]
fn dota_items_reference_attack_speed_abilities() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.item_catalog(None).unwrap();
    let abilities = game.ability_catalog(None).unwrap();
    let item = |id: &[u8; 4]| {
        catalog
            .items
            .get(id)
            .unwrap_or_else(|| panic!("{:?} 在图内物品表", std::str::from_utf8(id)))
    };

    // 单件锚：物品 → 别名能力码 → 族 → DataA1（三件真物品三档不同值）
    for (id, code, want) in [
        (b"I02P", b"AIsx", 0.15),
        (b"I04F", b"A09L", 0.55),
        (b"I0OO", b"A2FJ", 1.20),
    ] {
        let it = item(id);
        assert!(
            it.ability_ids.iter().any(|a| a == code),
            "{:?} 应挂 {:?}：{:?}",
            std::str::from_utf8(id),
            std::str::from_utf8(code),
            it.ability_ids
        );
        let ab = abilities.abilities.get(code).expect("能力码在图内表");
        assert_eq!(ab.code, Some(*b"AIas"), "族门");
        assert_eq!(ab.item_attack_speed(1), Some(want), "DataA1");
    }

    // 载体计数（图内实测 18 件）：判据走**族**而非码字面——物品 abilList
    // 挂的是别名（AIsx/A09L/A2FJ…），别名 → 基座码由 `code` 列给出
    let carriers = catalog
        .items
        .values()
        .filter(|i| {
            i.ability_ids.iter().any(|a| {
                abilities
                    .abilities
                    .get(a)
                    .is_some_and(|ab| ab.code.as_ref() == Some(b"AIas"))
            })
        })
        .count();
    assert_eq!(carriers, 18, "带攻速能力的物品件数（图内实测）");
}

/// 第二百零二刀：三围装备能力的物品引用面 + [`ItemCatalog::
/// apply_attribute_bonuses`] 联查锁。载体计数 = 图内 abilList 直读
/// （挂载改动即红）；联查锚证明「物品 → 能力码 → 三槽 → 求和」不失真
/// （多码求和 I044 = 敏 1+3+6、混合背包 I05Z 只收 AIab 族码）
#[test]
fn dota_items_reference_attribute_abilities() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let abilities = game.ability_catalog(None).unwrap();
    let mut items = game.item_catalog(None).unwrap();

    // 载体计数（图内实测 79 件）：引用面里任一能力码属 AIab 族
    let is_attr = |code: &[u8; 4]| {
        abilities
            .abilities
            .get(code)
            .is_some_and(|a| a.item_attribute_bonus(1).is_some())
    };
    let carriers = items
        .items
        .values()
        .filter(|d| d.ability_ids.iter().any(is_attr))
        .count();
    assert_eq!(carriers, 79, "带三围能力的物品件数（图内实测）");

    // 联查：三槽和按码逐件入账
    items.apply_attribute_bonuses(&abilities);
    let f = |items: &w3objdata::ItemCatalog, id: &[u8; 4]| {
        let d = items
            .items
            .get(id)
            .unwrap_or_else(|| panic!("{:?} 在图内物品表", std::str::from_utf8(id)));
        (d.attr_agi, d.attr_int, d.attr_str)
    };
    // 全属性基座：AIx2 → 全+2
    assert_eq!(f(&items, b"I02Y"), (2.0, 2.0, 2.0), "I02Y 全+2");
    // 多码求和：AIa1+AIa3+AIa6 → 敏 10
    assert_eq!(f(&items, b"I044"), (10.0, 0.0, 0.0), "I044 敏 1+3+6");
    // 单码单槽：A04D → 敏+25（I04A「Item Agility Bonus」皮肤位）
    assert_eq!(f(&items, b"I04A"), (25.0, 0.0, 0.0), "I04A 敏+25");
    // 混合背包：I05Z（移速鞋皮肤，4 码里只有 A1WM 属 AIab——**B 槽智+8**，
    // 与 A1WN 的 A 槽敏+8 恰成槽义区分对）只收三围族码，其余不入
    assert_eq!(
        f(&items, b"I05Z"),
        (0.0, 8.0, 0.0),
        "I05Z 只收三围码（B 槽智+8）"
    );
    // 未联查（图标/渲染面）恒 0：重建名册不联查即全零
    let fresh = game.item_catalog(None).unwrap();
    assert_eq!(f(&fresh, b"I02Y"), (0.0, 0.0, 0.0), "未联查恒 0");
}
