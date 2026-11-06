//! 变身形态族语料锁（幻象/变身勘察切片③）：AEme 12 技的
//! UnitID/DataA/HeroDur 三列语义锚。探针定案（2026-11-07，
//! probe_morph.rs 已删）：ANcl 复用行 402 条零 UnitID（优化器底码
//! 噪音）——族门只认 AEme。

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

/// AEme 族全量建档：12 技、逐级形态对齐备；ANcl 复用行零 morph
/// （族门不认——噪音防线锁）
#[test]
fn aeme_family_morph_anchors() {
    let Some((game_dir, map)) = fixtures() else {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    let family: Vec<(&[u8; 4], &w3objdata::AbilityData)> = catalog
        .abilities
        .iter()
        .filter(|(_, a)| a.code == Some(*b"AEme"))
        .collect();
    assert_eq!(family.len(), 12, "AEme 族恰 12 技（勘察锚）");

    // A0JU（TB Metamorphosis）：四级全 Edmm 形 + 60s（levels=1 的
    // 自定义技——lv2-4 是模板拷贝，同为真值形）
    let a0ju = catalog.abilities.get(b"A0JU").expect("A0JU 在册");
    let (units, dur) = a0ju.morph(1).expect("A0JU L1 有形态");
    assert_eq!(units.alt, *b"Edmm", "变身形 = 恶魔形态单位");
    assert_eq!(
        units.revert, *b"Edem",
        "DataA 回归形（v1 不消费，保真入档）"
    );
    assert_eq!(dur, 60.0, "HeroDur 60s");
    assert!(
        a0ju.morph(2).is_none(),
        "levels=1：lv2 越级答 None（slot 4 回退只对 L5+ 生效）"
    );

    // A03G（DK Elder Dragon Form）：三级各形（幼龙/少年龙/老年龙）
    let a03g = catalog.abilities.get(b"A03G").expect("A03G 在册");
    let (u1, _) = a03g.morph(1).expect("L1");
    assert_eq!(u1.alt, *b"H00F");
    assert_eq!(u1.revert, *b"Hlgr");
    assert_eq!(a03g.morph(2).unwrap().0.alt, *b"H00E");
    assert_eq!(a03g.morph(3).unwrap().0.alt, *b"H00G");
    assert!(
        a03g.morph(4).is_none(),
        "levels=3：L4 越界答 None（DH 模板 lv4 不入）"
    );

    // ANcl 复用行零 morph（噪音防线）：抽 A31J（Stone Remnant，探针实证）
    let a31j = catalog.abilities.get(b"A31J").expect("A31J 在册");
    assert_eq!(a31j.code, Some(*b"ANcl"));
    assert!(
        a31j.morph(1).is_none(),
        "ANcl 复用行无 UnitID 列——族门拒之门外"
    );
}
