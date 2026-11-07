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
