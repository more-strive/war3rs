//! 逐单位圆影参数的语料锁（ADR-0015 首案定案的实现侧承接——影列
//! unitUI.slk 真值直读，替代退役的固定 34 渲染常量及其 409 模型分布锁
//! `w3render/tests/shadow_radius_corpus.rs`）。
//!
//! 锚行与不变式来自 ADR-0015 首案 + 本仓 testdata 1.27a 探针
//! （units/shadow.rs 模块注：W==H 除 5 巨型行、X==Y 除 1 行）。

use std::path::Path;

use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

#[test]
fn unit_shadow_corpus() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    if !dir.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&dir).unwrap();

    // 锚行：ADR-0015 首案四锚 + 弓手/农民两补充锚（探针实证）
    let anchors: [(&[u8; 4], f32, f32, f32, f32); 6] = [
        (b"hfoo", 140.0, 140.0, 50.0, 50.0),
        (b"hkni", 190.0, 190.0, 75.0, 75.0),
        (b"hpal", 170.0, 170.0, 65.0, 65.0),
        (b"ugho", 120.0, 120.0, 60.0, 60.0),
        (b"opeo", 120.0, 120.0, 50.0, 50.0),
        (b"nban", 100.0, 100.0, 45.0, 45.0),
    ];
    for (id, w, h, x, y) in anchors {
        let s = game
            .unit_shadow(id)
            .unwrap()
            .unwrap_or_else(|| panic!("{} 应有影参数", String::from_utf8_lossy(id)));
        assert_eq!(
            (s.w, s.h, s.x, s.y),
            (w, h, x, y),
            "{} 影几何（W/H/X/Y）",
            String::from_utf8_lossy(id)
        );
        assert_eq!(
            s.texture,
            "Shadow",
            "{} 影纹理名",
            String::from_utf8_lossy(id)
        );
    }

    // 建筑：unitShadow=`_` → None（建筑影走 buildingShadow 另列，v1 不接）
    assert!(
        game.unit_shadow(b"htwn").unwrap().is_none(),
        "人族城镇厅（建筑）无 unitShadow"
    );

    // 不变式：W==H（除已知 5 巨型行 310/280）与 X==Y（除 1 行）——
    // 渲染方 quad 取方形的语料边界（非方 quad 是记档余量）
    let ui = game.slk("UnitUI").unwrap().by_key_inherited();
    let mut w_ne_h: Vec<String> = Vec::new();
    let mut x_ne_y: Vec<String> = Vec::new();
    for (key, row) in &ui {
        let f = |name: &str| row.get(name).and_then(|c| c.as_f64());
        if let (Some(w), Some(h)) = (f("shadowW"), f("shadowH")) {
            if (w - h).abs() > 1e-6 {
                w_ne_h.push(key.clone());
            }
        }
        if let (Some(x), Some(y)) = (f("shadowX"), f("shadowY")) {
            if (x - y).abs() > 1e-6 {
                x_ne_y.push(key.clone());
            }
        }
    }
    assert!(
        w_ne_h.len() <= 5,
        "W≠H 行数膨胀（现 {}，探针定案 5——新增非方影单位须评估 quad 语义）: {:?}",
        w_ne_h.len(),
        w_ne_h
    );
    assert!(
        x_ne_y.len() <= 1,
        "X≠Y 行数膨胀（现 {}，探针定案 1）: {:?}",
        x_ne_y.len(),
        x_ne_y
    );
}
