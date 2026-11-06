//! 真图语料锁：SLK 优化保护图（DotA 6.83d）的图内 SLK 影子覆盖。
//!
//! 覆盖语义 = **整表替换**（引擎 MPQ 搜索序同构，非逐行合并）：图内
//! UnitData 1923 行 × 16 列（砍 12 个 WE 专用列）、UnitBalance 无 sort2
//! 列、缺 607 行战役单位——均 w3x2lni 类优化器行为，缺列缺行如实取默认。
//! 锚点值全部来自图内表直读实证（2026-11-04 探针）。

use std::path::Path;

use w3mpq::Archive;
use w3objdata::{AttackKind, GameData, RegenType};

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

#[test]
fn dota_slk_overlay_replaces_base_tables() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();

    // 覆盖前：游戏侧基线（836 单位——既有 corpus 锁的同口径）
    assert_eq!(game.slk_row_count("UnitData").unwrap(), 836);
    assert_eq!(game.slk_row_count("ItemData").unwrap(), 273);

    game.overlay_map(Archive::open(&map_path).unwrap());
    assert_eq!(game.archive_names().last(), Some(&"(map)"));

    // 整表替换：图内表行数（直读实证）
    assert_eq!(game.slk_row_count("UnitData").unwrap(), 1923);
    assert_eq!(game.slk_row_count("ItemData").unwrap(), 1020);
    assert_eq!(game.slk_row_count("AbilityData").unwrap(), 4373);

    // 元数据不覆盖：仍走游戏侧
    assert!(game.meta(w3formats::w3o::ObjKind::Units).is_ok());
}

#[test]
fn dota_slk_overlay_feeds_custom_rawcode_truth() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    // 2531 = 图内 1923 + base 补缺 608（第二百三十八刀行级补缺键集：
    // 图内裁剪 UnitData 不列的 base 单位进枚举——ngme 系商店；数据
    // 本体仍是图内整表，补进来的行在图内 keyed 查不到值如实零值）
    assert_eq!(
        catalog.units.len(),
        2531,
        "无 w3u 修改表，目录 = 图内表全集 + base 行级补缺键"
    );
    assert!(catalog.orphans.is_empty());

    // 保留行不漂移：hfoo 在图内表逐值同游戏版（替换不合并的回归锚）
    let hfoo = catalog.units.get(b"hfoo").expect("hfoo 保留行");
    assert_eq!(hfoo.max_life, 420.0);
    assert_eq!(hfoo.move_speed, 270.0);
    assert_eq!(hfoo.armor, 2.0);
    assert_eq!(hfoo.attack_interval, 1.35);
    assert_eq!(hfoo.attack_point, 0.5);
    assert!(!hfoo.is_ranged);

    // 自定义 rawcode 真值（此前走默认对象全零）：
    // e00E = DotA 飞行 dummy（UnitData movetp=fly｜abilList=A04R,Aloc——Aloc 蝗虫）
    let e00e = catalog.units.get(b"e00E").expect("e00E 在图内表");
    assert_eq!(e00e.max_life, 100.0, "UnitBalance.HP");
    assert_eq!(e00e.collision_size, 16.0, "UnitBalance.collision");
    assert_eq!(e00e.level, 1.0, "UnitBalance.level");
    assert!(e00e.moves_flying, "movetp=fly");
    assert!(!e00e.moves_ground);
    assert_eq!(e00e.move_speed, 0.0, "无 spd 列 = 不移动的 dummy，如实缺省");
    assert_eq!(e00e.day_vision, 0.0, "无 sight 列 = 无视野 dummy");
    assert!(!e00e.is_hero);

    // n000 = 自定义中立野怪（level 8）：战斗五件套真值
    let n000 = catalog.units.get(b"n000").expect("n000 在图内表");
    assert_eq!(n000.max_life, 2250.0);
    assert_eq!(n000.armor, 6.0);
    assert_eq!(n000.level, 8.0);
    assert_eq!(n000.attack_interval, 1.25, "cool1");
    assert_eq!(n000.attack_point, 0.26, "dmgpt1");
    assert_eq!(n000.backswing, 0.74, "backSw1");
    assert_eq!(n000.attack_type, AttackKind::Chaos, "atkType1=chaos");
    assert!(!n000.is_ranged, "weapTp1=normal");
    // 源列掷骰口径（dmgplus1=90/dice1=1/sides1=12；mindmg/maxdmg 是 WE
    // 派生列，优化器改写源列后可失同步——不作为取数口径）
    assert_eq!(n000.damage_range(), (91.0, 102.0));
}

#[test]
fn dota_slk_overlay_hero_flag_uses_primary_fallback() {
    // 图内 UnitBalance 无 sort2 列（优化器裁列）→ 英雄位降档到
    // `Primary ∈ {STR,AGI,INT}`：图内 185 行，全部落在护甲
    // `defType=="hero"` 的 356 行之内（严格子集）。
    // 这条曾以「如实全 false」记档过——全 false 会让 HeroSeed 不落、
    // 脚本 `IsUnitType(u, HERO)` 全假，属静默语义塌陷，故补降档判据。
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();

    let heroes: usize = catalog.units.values().filter(|u| u.is_hero).count();
    assert_eq!(heroes, 185, "Primary 非空行（图内实证 185）");

    // 保留英雄（Hamg 大法师）与自定义英雄（E002）都必须是英雄位
    assert!(catalog.units[b"Hamg"].is_hero, "Hamg Primary=STR");
    assert!(catalog.units[b"E002"].is_hero, "E002 Primary=AGI");
    // 不误报：小兵无 Primary；dummy 无 Primary
    assert!(!catalog.units[b"hfoo"].is_hero, "hfoo 非英雄");
    assert!(!catalog.units[b"e00E"].is_hero, "dummy 非英雄");
}

#[test]
fn dota_slk_overlay_feeds_map_ability_values() {
    // 3.3 施法闸 / 3.11c buff 的数值真值来自**图内** AbilityData.slk：
    // w3a 只有 1364 条 original、0 条 custom 且不含 AHtb——自定义技能与
    // 数值调整全在这张整表替换的 slk 里。缺了它，引擎吃的是原版值
    // （AHtb 原版 Cool9/Cost75/Dur5/HeroDur3/Rng600，DotA 实为 8/140/2/2/525）。
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();
    assert_eq!(catalog.abilities.len(), 4373, "图内 AbilityData 行数");

    // 图独有的自定义 rawcode（原版表里没有）
    assert!(catalog.abilities.contains_key(b"A000"));

    let ahtb = catalog.abilities.get(b"AHtb").expect("AHtb 风暴之锤");
    assert_eq!(ahtb.cooldown(1), Some(8.0), "图内 Cool1=8（原版 9）");
    assert_eq!(ahtb.mana_cost(1), Some(140.0), "图内 Cost1=140（原版 75）");
    assert_eq!(
        ahtb.buff_duration(1, false),
        Some(2.0),
        "图内 Dur1=2（原版 5 秒）"
    );
    assert_eq!(
        ahtb.buff_duration(1, true),
        Some(2.0),
        "图内 HeroDur1=2（原版 3 秒）"
    );
    assert_eq!(ahtb.cast_range(1), Some(525.0), "图内 Rng1=525（原版 600）");
    assert_eq!(
        ahtb.buff_ids(1).first().copied(),
        Some(*b"BPSE"),
        "图内 BuffID1=BPSE（3.11c Stun 白名单键）"
    );
}

#[test]
fn dota_aamk_attribute_ladder_uses_w3a_overrides() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let map = Archive::open(&map_path).unwrap();
    let w3a = w3formats::w3o::ObjectTable::parse(
        &map.read("war3map.w3a").unwrap(),
        w3formats::w3o::ObjKind::Abilities,
    )
    .unwrap();
    let catalog = game.ability_catalog(Some(&w3a)).unwrap();
    let aamk = catalog.abilities.get(b"Aamk").expect("Aamk 属性加点");
    assert_eq!(aamk.levels, 10, "SLK levels 是引擎学习上限");
    assert_eq!(aamk.hero_attribute_bonus(1).unwrap().agility, 2);
    assert_eq!(
        aamk.hero_attribute_bonus(4).unwrap().agility,
        8,
        "w3a 覆盖 SLK L4"
    );
    assert_eq!(
        aamk.hero_attribute_bonus(5).unwrap().agility,
        10,
        "w3a 提供 SLK 之外的级别"
    );
    assert_eq!(
        aamk.hero_attribute_bonus(6).unwrap().agility,
        12,
        "跳写等级按相邻阶梯内插"
    );
    assert_eq!(aamk.hero_attribute_bonus(10).unwrap().agility, 20);
    assert_eq!(aamk.hero_attribute_bonus(11), None, "学习等级边界");
}

#[test]
fn dota_true_sight_values_from_map_abilitydata() {
    // 真视链真值锁（118 考古 + 119 接线的数值面）：哨卫 oeye 的
    // abilList 直挂 Adt1（Detect 被动），Rng1 即真视圈半径——**图内 850**
    // （基表 1100 = 近战宝石口径；图内表同族 Atru/Adtg/ANtr=900 是原版
    // 其他 detect 变体）。119 e2e 的合成目录锁 1100 只验机制，真图数值
    // 在此入锁（兼验图内 AbilityData 的 boustrophedon 行——偶数行
    // X75→X1 倒序写格——的解析）。尘 AItb 同刀：图内把基表 Area 1000/
    // Dur 20 调成 1050/12、buff Bdet。宝石不走数据面（图内 ItemData 无
    // gemt、无物品挂 Adt1——纯脚本 dummy cast A2WJ），A2WJ 行存在性
    // 锁住脚本链地基。
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    let adt1 = catalog.abilities.get(b"Adt1").expect("Adt1 Detect 被动");
    assert_eq!(
        adt1.cast_range(1),
        Some(850.0),
        "图内 Rng1=850（哨卫真视圈；基表 1100）"
    );

    let aitb = catalog.abilities.get(b"AItb").expect("AItb 显影尘");
    assert_eq!(aitb.area(1), Some(1050.0), "图内 Area1=1050（基表 1000）");
    assert_eq!(
        aitb.buff_duration(1, false),
        Some(12.0),
        "图内 Dur1=12（基表 20）"
    );
    assert_eq!(
        aitb.buff_ids(1).first().copied(),
        Some(*b"Bdet"),
        "BuffID1=Bdet（引擎「已显形」标记，DotA 脚本层双向管理）"
    );

    assert!(
        catalog.abilities.contains_key(b"A2WJ"),
        "A2WJ（Aspb 壳）在图内表——宝石 dummy cast 载体"
    );
}

/// DotA 图内古树回复（3.5 余量刀语料锁）：etol/unpl regenHP=3/s·always
/// ——终局节奏真实语义（当前实现非英雄恒 0 回复的闭账锚）
#[test]
fn dota_ancients_regen_three_per_second() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    for key in [&b"etol"[..], &b"unpl"[..]] {
        let u = catalog.units.get(key).expect("古树在图内影子表");
        assert_eq!(u.hp_regen, 3.0, "{key:?} regenHP=3（图内整表替换实证）");
        assert_eq!(u.regen_type, RegenType::Always);
    }
}

/// DotA 图内卖品面语料锁（数据地基刀）：37 段全 Sellunits（酒馆卖英雄）、
/// **物品店零 Sellitems**——物品店走商店自有库存面（脚本 PAWN 处理 +
/// 库存数组记账），与 33 刀「地图不携带 Func.txt」误记的修正同刀
#[test]
fn dota_taverns_sell_units_not_items() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    let n005 = catalog.sales.get(b"n005").expect("图内酒馆卖品表");
    assert_eq!(n005.units.len(), 12, "n005 卖 12 英雄");
    assert_eq!(
        &n005.units[..3],
        &[*b"U006", *b"Hvsh", *b"E01B"],
        "Sellunits 首三：U006/Hvsh/E01B"
    );
    assert!(n005.items.is_empty(), "酒馆不卖物品");
    let ntav = catalog.sales.get(b"ntav").expect("图内 ntav 覆盖");
    assert_eq!(
        ntav.units.len(),
        12,
        "图内 ntav 12 英雄（基表 8 被影子覆盖）"
    );
    // 图内打包单位零 Sellitems 语义不变（162 定案）；base 补缺单位
    // （ngme 系）的 items face 是生效版级联事实（238 刀，shop_stock_corpus
    // 正面锁）——本锁收窄到图内六店
    for shop in ["n00V", "n00W", "n002", "n00X", "n009", "n0HE"] {
        let lists = catalog
            .sales
            .get(shop.as_bytes())
            .expect("图内六店在 sales");
        assert!(
            lists.items.is_empty(),
            "{shop:?} 物品店零 Sellitems（图内语义）"
        );
    }
}

/// 图内 Asud 覆写锚（162 刀）：targs=nonancient（商店单位保持中立可点）
#[test]
fn dota_asud_override_anchor() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();
    let sud = catalog.abilities.get(b"Asud").expect("图内 Asud");
    assert_eq!(
        sud.targets[0].0,
        w3objdata::TARGET_NONANCIENT,
        "图内 Asud targs1=nonancient（覆写值）"
    );
}

/// 图内英雄金价锚（175 刀卖单位链）：DotA 酒馆售价各英雄异价——
/// h09G=50 / h09F=150 / h09I=1050（探针实证，ZS 架 = h09x 系自定义英雄）；
/// 保留行 Hamg 影子 250（≠底表 425——替换不合并的回归锚）
#[test]
fn dota_hero_gold_costs_anchored() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.unit_catalog(None).unwrap();
    for (id, cost) in [(b"h09G", 50), (b"h09F", 150), (b"h09I", 1050)] {
        let u = catalog
            .units
            .get(id)
            .unwrap_or_else(|| panic!("{} 应在图内表", String::from_utf8_lossy(id)));
        assert_eq!(u.gold_cost, cost, "{} 酒馆价", String::from_utf8_lossy(id));
    }
    let hamg = catalog.units.get(b"Hamg").expect("保留行");
    assert_eq!(hamg.gold_cost, 250, "图内影子价替换底表 425");
}
