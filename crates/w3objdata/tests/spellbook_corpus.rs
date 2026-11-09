//! Aspb 容器面真档锁（279 刀）：DotA 6.83d 图内导入 SLK 的
//! `code==Aspb` 族 DataA1 **逗号技能列表**——「隐藏技能容器」是
//! DotA 装备被动/触发器的惯用载体。探针直读统计：图内容器 485 行
//! （单技 304 / 多技 181，多技样本 "A0Q4,A0Q1,A0Q2,A1VP,AId0"）；
//! FF4 宝石壳 A2WJ → 单技 A2WO（勘察记档：A2WO 基座 Aroc 与
//! 852625→AItb 关联的引擎受理机制未定案——疑容器通配接受，归
//! 真机/深逆向另刀）。基表 Aspb → "AEer,Adis,Aroa"（War3Patch
//! 提取直读）随级联可见。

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

/// 图内容器全量计数 + FF4/多技/基表三锚
#[test]
fn dota_spellbook_containers_extract() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();
    let sb = &catalog.spellbooks;

    // 计数档：图内 485（探针直读）− 2 行 '_' 占位符（A2KT/A2YQ——
    // 无列表容器，collect 滤空如实跳过）= 483 精确值
    assert_eq!(sb.len(), 483, "图内容器全量（485 − 2 个 '_' 占位行）");
    // FF4 宝石壳锚（勘察实证）：单技容器
    assert_eq!(
        sb.get(b"A2WJ").expect("FF4 壳在表"),
        &vec![rc("A2WO")],
        "A2WJ(Aspb) → DataA1 = A2WO"
    );
    // 多技分布（图内 181 行探针直读——'_' 占位行无逗号不在此列）
    let multi = sb.values().filter(|v| v.len() > 1).count();
    assert_eq!(multi, 181, "多技容器分布");
    // 记档（级联语义，239 刀定案）：图内 SLK **整表替换**——基表
    // Aspb 本名行（"AEer,Adis,Aroa"）在图局不可见（图内 485 行全是
    // Axxx 自定义码、"Aspb" 只作 code 列值出现）；无图内
    // AbilityData.slk 的 melee 局自然落基表（collect 语义两态皆正确）
    assert!(
        !sb.contains_key(b"Aspb"),
        "图内整表替换：基表 Aspb 本名不在级联表"
    );
}

/// 信使壳 DataA2/3 附属技表（G6 投递勘察反转，2026-11-09）：升级信使
/// 壳 A2XM 的附属列表 = A0WT,A0WV / A0WS,A0WX 四技——**属性被动族**
/// （AIat 攻击 +80/+100、AUav 护甲 +0.8/+1.0，基族锚同步锁），推翻
/// G6 行原「投递=玩家施放信使技」假设档（脚本零引用，1093687xxx 四
/// id 全零命中——投递真身未定案挂 REA/真机）。基础壳 A29N 无附属列。
#[test]
fn dota_courier_spellbook_extras_are_attribute_passives() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    // 升级壳 A2XM：DataA2/3 四技合并序（收集序 = 列序）
    assert_eq!(
        catalog
            .spellbook_extras
            .get(b"A2XM")
            .expect("A2XM 附属表在册"),
        &vec![rc("A0WT"), rc("A0WV"), rc("A0WS"), rc("A0WX")],
        "A2XM DataA2/3 = A0WT,A0WV / A0WS,A0WX"
    );
    // 基础壳 A29N：附属列同四技（两档信使壳共享属性被动组——升的是
    // 重生技档位 140↔180，面板数值组不换）
    assert_eq!(
        catalog
            .spellbook_extras
            .get(b"A29N")
            .expect("A29N 附属表在册"),
        &vec![rc("A0WT"), rc("A0WV"), rc("A0WS"), rc("A0WX")],
        "A29N DataA2/3 同组"
    );
    // 基族锚（反转定案的数据面）：四技是属性被动族——AIat 攻击加成
    // （DataA=80/100）/AUav 护甲加成（DataA=0.8/1.0），非主动功能技
    for (code, base, val) in [
        ("A0WT", "AIat", 80.0),
        ("A0WS", "AIat", 100.0),
        ("A0WV", "AUav", 0.8),
        ("A0WX", "AUav", 1.0),
    ] {
        let d = catalog.abilities.get(code.as_bytes()).expect("技在册");
        assert_eq!(d.code, Some(rc(base)), "{code} 基族 = {base}（属性被动）");
        assert_eq!(
            d.data_a[0],
            Some(val),
            "{code} DataA1 = {val}（数值加成面）"
        );
    }
}

/// S00x 皮肤技段分布锚（G6 升级链勘察，2026-11-09）：图内 S00x 段
/// 36 技全为**纯壳族**——Acha（Channel 万能壳，引擎零行为）20 /
/// AUin（物品栏变体）6 / AOae 10。升级链（WMO 挂 S 段皮肤技）的
/// 引擎语义=零行为定案；玩家侧升级入口技（A0OT 持有者）未定案挂
/// REA/真机（ADR-0015）。
#[test]
fn dota_skin_ability_family_is_shell_only() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();
    let mut dist: std::collections::BTreeMap<String, usize> = Default::default();
    let total = catalog
        .abilities
        .iter()
        .filter(|(k, _)| k.starts_with(b"S00"))
        .map(|(_, d)| {
            let base = d
                .code
                .map(|c| String::from_utf8_lossy(&c).into_owned())
                .unwrap_or_else(|| "-".into());
            *dist.entry(base).or_default() += 1;
        })
        .count();
    assert_eq!(total, 36, "S00x 段总量");
    assert_eq!(
        dist,
        [
            ("Acha".to_string(), 20usize),
            ("AOae".to_string(), 10),
            ("AUin".to_string(), 6)
        ]
        .into_iter()
        .collect(),
        "三族分布：Channel 壳 20 / AOae 10 / 物品栏 6"
    );
}
