//! R3.3 e2e：`render --3d --map` 真图局逐英雄选模型（第一百三十七刀）。
//!
//! 断言面不是「出了 PNG」而是**逐英雄差异化的直接证据**：观察位视图里
//! 上过画面的互异 rawcode ≥ 6（十个英雄两阵营，复活/掉线不折损到 6 以下）
//! ——同一帧的英雄们各用各的模型，131 刀 EntityTypes 下行的端到端闭环。
//!
//! #[ignore]：组装链 + 真图泵分钟级墙钟（serve e2e 同族，非并行套件成员）。

use std::path::Path;

fn fixtures() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    (game.join("war3.mpq").is_file() && map.is_file()).then_some((game, map))
}

#[test]
#[ignore = "真图组装 + 泵进分钟级墙钟"]
fn render3d_map_draws_per_hero_models() {
    let Some((game, map)) = fixtures() else {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    };
    let out = std::env::temp_dir().join("w3rs_render3d_map_e2e");
    let _ = std::fs::remove_dir_all(&out);
    let stats = w3cli::render3d::run(
        400, // 组装链已泵到进场（~3246），这里再推 400 tick 让 AI 开拔
        200, // 每 200 tick 一帧 → 2 帧
        &out,
        0,
        [960, 540],
        0.35,
        &game,
        35.0,
        52.0,
        true,
        Some(&map),
    )
    .expect("真图 3D 出图应成功");

    assert!(stats.frames >= 1, "至少出一帧：{stats:?}");
    assert!(stats.units_max >= 8, "观察位应看到全图单位：{stats:?}");
    assert!(
        stats.distinct_rawcodes >= 6,
        "逐英雄差异化的直接证据——互异 rawcode 上画 ≥6，实际 {stats:?}"
    );
    assert!(
        stats.bank_typed >= 6,
        "rawcode 键层应有实档（惰性装载在工作）：{stats:?}"
    );
    // PNG 真落盘（render_scene 的产物非空；帧名按 tick/every 编号，扫目录）
    let pngs: Vec<_> = std::fs::read_dir(&out)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "png"))
        .collect();
    assert!(!pngs.is_empty(), "应落盘至少一帧 PNG");
    assert!(pngs
        .iter()
        .all(|p| std::fs::metadata(p).unwrap().len() > 1_000));
}
