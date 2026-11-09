//! AOre 重生族真档锁（⑪ G6 复活链勘察定案，2026-11-09）：
//! 信使复活的真身 = AOre（Reincarnation）引擎技能行为——本锁钉五锚：
//! ① A29M=140s（基础信使，与真图脚本 BRO 倒数 BUO=140 互证）
//! ② A2XL=180s（升级信使，与 BUO=180 互证）
//! ③ 壳链两态：A29N（Aspb）内含 [A29M]、A2XM 内含 [A2XL]
//! ④ 族门与槽界：非 AOre 答 None、越级答 None
//! ⑤ 基表态（无图 overlay）：AOre 本名（牛头人酋长重生）=7s——
//!    图内 SLK 整表替换（239 刀定案）下基表本名行在图局不可见，
//!    melee 局两态由级联正确呈现。
//! 分布档：图局 AOre 族恰 5（A01Y/A1AZ/A29M/A2NG/A2XL）。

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

/// 信使重生双档（140/180）+ 壳链 + 族门/槽界 + 分布档
#[test]
fn dota_courier_reincarnation_anchors() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    // ①② 信使重生双档：DataA1 与脚本 BRO 倒数互证（levels=1 单级）
    let a29m = catalog.abilities.get(b"A29M").expect("A29M 在册");
    assert_eq!(a29m.code, Some(rc("AOre")), "A29M 基族=AOre（重生）");
    assert_eq!(a29m.levels, 1);
    assert_eq!(
        a29m.reincarnation_delay(1),
        Some(140),
        "基础信使重生 140s（BRO BUO=140 互证）"
    );
    let a2xl = catalog.abilities.get(b"A2XL").expect("A2XL 在册");
    assert_eq!(
        a2xl.reincarnation_delay(1),
        Some(180),
        "升级信使重生 180s（BRO RXI 升级档互证）"
    );

    // ③ 壳链两态：信使挂 Aspb 壳 → 壳 DataA1 内含其档重生技
    assert_eq!(
        catalog.spellbooks.get(b"A29N").expect("基础信使壳在表"),
        &vec![rc("A29M")],
        "A29N（Aspb）→ [A29M]"
    );
    assert_eq!(
        catalog.spellbooks.get(b"A2XM").expect("升级信使壳在表"),
        &vec![rc("A2XL")],
        "A2XM（Aspb）→ [A2XL]"
    );

    // ④ 族门与槽界：非 AOre 技能（A06G=AIde 护甲族）与越级均 None
    let a06g = catalog.abilities.get(b"A06G").expect("A06G 在册");
    assert_eq!(a06g.reincarnation_delay(1), None, "非 AOre 族门拒答");
    assert_eq!(
        a29m.reincarnation_delay(2),
        None,
        "levels=1 越级答 None（槽界）"
    );

    // 分布档：图局 AOre 族恰 5（勘察探针直读）
    let ore: Vec<String> = catalog
        .abilities
        .iter()
        .filter(|(_, d)| d.code == Some(rc("AOre")))
        .map(|(k, _)| String::from_utf8_lossy(k).into_owned())
        .collect();
    assert_eq!(ore.len(), 5, "图局 AOre 族分布：{ore:?}");
}

/// 基表态两态语义：无 overlay 的 melee 局落基表——牛头人酋长重生 7s
#[test]
fn base_game_tauren_reincarnation_7s() {
    let Some((game_dir, _)) = fixtures() else {
        return;
    };
    let mut base = GameData::open(&game_dir).unwrap();
    let catalog = base.ability_catalog(None).unwrap();
    let aore = catalog.abilities.get(b"AOre").expect("基表 AOre 本名在册");
    assert_eq!(
        aore.reincarnation_delay(1),
        Some(7),
        "牛头人酋长重生 7s（基表四槽同值）"
    );
}
