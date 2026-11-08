//! 底表行键大小写安全锁（305 刀——resolve_base 大小写不敏感回退的
//! 语料边界）。
//!
//! 锁两件事：① 三张单位底表（unitUI/UnitData/UnitBalance）**无「仅
//! case 差」碰撞组**——这是精确命中优先语义的前提（真出现碰撞时
//! fallback 语义需要重新评估，锁在此处拦住）；② 怪癖族在册（
//! `Hpal`/`Hamg`/`Emoo`——若未来补丁归一行键 casing，此处先红提示
//! 更新口径）。跨源解行（小写 id → `Hpal` 行）的主守卫在
//! `unit_shadows.rs`（hpal 170 锚走 meta+resolve_base 统一机器）。
//!
//! 306 余量·另刀扩两段：③ abilities/items 三底表同款碰撞组锁 +
//! casing 域形态事实（探针定案 2026-11-08：AbilityData/AbilityBuffData
//! 全表首字母大写〔799/237 行 0 小写——「表域即大写」非混族形态，
//! 跨源小写同受益于回退〕、ItemData 全小写〔273 行 0 大写——无怪癖
//! 族，非问题域〕）；④ 目录消费侧 `id_lookup` 机器的真语料锚
//! （unit/ability/item 三目录小写跨源命中 + 怪癖族英雄位）。
//!
//! ⚠ 305 收刀时 testdata 语料缺席（分发语料 10:47 被清、恢复通道
//! blocked）——本锁**从未跑绿不得随刀入库**（231 课：无语料静默
//! 跳过会让未验锁潜伏）。

use std::path::Path;

use w3formats::slk::Slk;
use w3mpq::Archive;
use w3objdata::{id_lookup, GameData};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 与 [`GameData::open`] 同序；级联取版本 = 逆序首个命中（补丁版胜——
/// 1.26 把 AbilityData 537KB 换 828KB，镜像真实解析链）
const LOAD_ORDER: [&str; 4] = ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"];

/// 级联读取（逆序首个命中——GameData::read 同构）
fn cascaded_read(dir: &Path, path: &str) -> Option<Vec<u8>> {
    LOAD_ORDER.iter().rev().find_map(|name| {
        let p = dir.join(name);
        if p.is_file() {
            Archive::open(&p).ok().and_then(|a| a.read(path).ok())
        } else {
            None
        }
    })
}

/// 无碰撞组断言（精确命中优先语义的前提）
fn assert_no_case_collisions<V>(table: &str, rows: &std::collections::BTreeMap<String, V>) {
    let mut lows: Vec<String> = rows.keys().map(|k| k.to_ascii_lowercase()).collect();
    lows.sort();
    let collisions: Vec<&[String]> = lows.windows(2).filter(|w| w[0] == w[1]).collect();
    assert!(
        collisions.is_empty(),
        "{table} 存在仅 case 差碰撞组（精确优先前提被破坏）: {collisions:?}"
    );
}

#[test]
fn row_key_casing_safety() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    if !dir.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let arc = Archive::open(dir.join("war3.mpq")).unwrap();
    for table in [
        r"Units\unitUI.slk",
        r"Units\UnitData.slk",
        r"Units\UnitBalance.slk",
    ] {
        let slk = Slk::parse(&arc.read(table).unwrap()).unwrap();
        let rows = slk.by_key();
        assert_no_case_collisions(table, &rows);
    }

    // 怪癖族在册（基表原始 casing；级联最新归档胜——patch 若归一这里先红）
    let mut game = GameData::open(&dir).unwrap();
    for unit in ["Hpal", "Hamg", "Emoo"] {
        let id: [u8; 4] = unit.as_bytes().try_into().unwrap();
        let shadow = game
            .unit_shadow(&id)
            .unwrap()
            .unwrap_or_else(|| panic!("{unit}（怪癖族）应有影参数——casing 回退失效？"));
        assert!(shadow.w > 0.0, "{unit} 影宽应非零");
    }
}

/// abilities/items 三底表：碰撞组 + casing 域形态事实（探针定案
/// 2026-11-08，级联补丁版胜——与真实解析链同构）
#[test]
fn ability_item_table_casing_facts() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    if !dir.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    for table in [
        r"Units\AbilityData.slk",
        r"Units\AbilityBuffData.slk",
        r"Units\ItemData.slk",
    ] {
        let bytes = cascaded_read(&dir, table).unwrap_or_else(|| panic!("{table} 级联归档里缺失"));
        let rows = Slk::parse(&bytes).unwrap().by_key();
        assert_no_case_collisions(table, &rows);
        let upper = rows
            .keys()
            .filter(|k| k.as_bytes()[0].is_ascii_uppercase())
            .count();
        let total = rows.len();
        if table.contains("Item") {
            // 物品全小写域（273 行 0 大写）——无怪癖族，跨源小写精确命中
            assert_eq!(upper, 0, "{table} 应全小写（探针定案 2026-11-08）");
        } else {
            // 技能表域即大写（A/B 前缀族；799/237 行 0 小写）
            assert_eq!(
                upper, total,
                "{table} 应全首字母大写（探针定案 2026-11-08）"
            );
        }
    }
}

/// 目录消费侧 id_lookup 机器（306 余量·另刀）：三目录小写跨源锚 +
/// 怪癖族英雄位。目录键保持表内原文（"Hpal"），跨源小写经 ASCII
/// 回退命中——spawn/morph/暴击侧表的消费前提
#[test]
fn id_lookup_resolves_cross_source_lowercase() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    if !dir.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&dir).unwrap();

    // 单位目录：小写 hpal → "Hpal" 怪癖族行（英雄位真值——圣骑士）
    let units = game.unit_catalog(None).unwrap();
    let hpal = id_lookup(&units.units, b"hpal")
        .unwrap_or_else(|| panic!("hpal 应经 casing 回退命中 \"Hpal\" 目录行"));
    assert!(hpal.is_hero, "Hpal（圣骑士）应为英雄位");

    // 精确命中优先：同查原文键返回同一条（机器不区分两路语义）
    let exact = id_lookup(&units.units, b"Hpal").unwrap();
    assert!(exact.is_hero, "精确键查行应同值");

    // 技能目录：小写 acac → "ACac"（表域即大写——跨源小写同样回退）
    let abilities = game.ability_catalog(None).unwrap();
    assert!(
        id_lookup(&abilities.abilities, b"acac").is_some(),
        "acac 应经 casing 回退命中 \"ACac\" 技能目录行"
    );

    // 物品目录：全小写域精确命中（ratc=采药？？基表首行族——无怪癖）
    let items = game.item_catalog(None).unwrap();
    assert!(
        id_lookup(&items.items, b"ratc").is_some(),
        "物品目录全小写域应精确命中 ratc"
    );
}
