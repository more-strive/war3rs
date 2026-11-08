//! 选择圈半径语料锁（306 大小写回退之上的 ucol×ussc 统一机器锚值；
//! ADR-0015 选择圈半定案——单位族排序验证全吻合，建筑族让位见
//! units/selection.rs 模块注）。

use std::path::Path;

use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

#[test]
fn selection_radius_corpus() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    if !dir.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&dir).unwrap();

    // 锚行：ADR-0015 排序验证锚 + 农民/食尸鬼补充锚（探针实证）
    let anchors: [(&[u8; 4], f32); 5] = [
        (b"hfoo", 31.0), // 31 × 1.0
        (b"hkni", 44.8), // 32 × 1.4
        (b"hpal", 40.0), // 32 × 1.25
        (b"hpea", 16.0), // 16 × 1.0
        (b"ugho", 34.1), // 31 × 1.1（ADR 排序锚 ghoul 34.1）
    ];
    for (id, r) in anchors {
        let got = game
            .unit_selection_radius(id)
            .unwrap()
            .unwrap_or_else(|| panic!("{} 应有选择圈半径", String::from_utf8_lossy(id)));
        assert!(
            (got - r).abs() < 1e-3,
            "{} 选择圈半径 {} ≠ 锚 {}",
            String::from_utf8_lossy(id),
            got,
            r
        );
    }

    // 建筑族让位：htow 176×6.3=1108 与游戏内观感不符（公式存疑 #1b），
    // 访问器对 isbldg≠0 返回 None（消费面走视觉回退）
    assert!(
        game.unit_selection_radius(b"htow").unwrap().is_none(),
        "城镇大厅（建筑）应让位视觉回退"
    );
}
