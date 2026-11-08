//! G2 破坏物真语料对拍（DotA 6.83d，GAMEPLAY.md 依赖表「G2 刀内 wpm
//! 对拍实证」的落点）：doo × 破坏物目录解析剖面 + **wpm 树格占格对拍**
//! + kill 开路。探针结论（2026-11-08 实测）已锁进断言：
//!
//! - **wpm 不承载树格**：767/3676 = 20.9% 树格恰在 wpm 堵面，属地形
//!   重合非树占格——树占格是破坏物本体语义（w3sim 对称格写的设计依据）；
//! - **在册放置 life 恒 100**（百分比口径满值）；255 峰（1327 条）全部
//!   属装饰物族/自定义破坏物——不入种，目录缺行是**分族判据的正面
//!   工作证据**（302「本表在册=破坏物」的 doo 侧复核）。

use std::path::Path;

use w3formats::doo::DoodadFile;
use w3jassvm::DestructibleSeedWire;
use w3map::WalkGrid;
use w3mpq::Archive;
use w3objdata::GameData;
use w3sim::{Arena, World};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn game_dir() -> Option<std::path::PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    path.join("war3.mpq").is_file().then_some(path)
}

fn map_archive() -> Option<Archive> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    Archive::open(path).ok()
}

/// doo × 目录 → 种子（与 `ScriptedGame::with_doodads` 同一口径的测试侧
/// 镜像——跳过目录缺行、life 百分比口径、blocks=!walkable、is_tree 直读）
fn resolve_seeds(
    doo: &DoodadFile,
    catalog: &w3objdata::DestructibleCatalog,
) -> Vec<DestructibleSeedWire> {
    let mut seeds = Vec::new();
    for d in &doo.doodads {
        let Some(e) = catalog.entries.get(&d.id) else {
            continue;
        };
        let life_pct = (d.life.min(100) as f32) / 100.0;
        seeds.push(DestructibleSeedWire {
            kind: d.id,
            variation: d.variation,
            x: d.x,
            y: d.y,
            z: d.z,
            hp: ((e.hp as f32) * life_pct).round().max(1.0) as i32,
            blocks_path: !e.walkable,
            is_tree: e.is_tree,
        });
    }
    seeds
}

fn arena_of(grid: &WalkGrid) -> Arena {
    Arena::from_cells_with_origin(
        grid.width,
        grid.height,
        grid.cells.clone(),
        grid.left,
        grid.bottom,
    )
}

/// 解析剖面锁：5198 放置；种子 3871（在册放置，life 全 100）；缺行
/// 1327 = 装饰物族 1061（ZPsh 452/ZPfw 176/环境摆件族）+ 自定义破坏物
/// 266（D00B 227/D000 18/D009 17/D001 4——w3b 修改表覆盖归 G1b）；
/// 树族恰 3676（ATtr 2061+NTtw 1551+ATtc/NTtc 64），HP 全 50、全遮挡
#[test]
fn destructible_seed_profile_from_real_map() {
    let (Some(dir), Some(arc)) = (game_dir(), map_archive()) else {
        eprintln!("跳过：缺少语料");
        return;
    };
    let mut game = GameData::open(&dir).unwrap();
    let catalog = game.destructible_catalog().unwrap();
    let doo = DoodadFile::parse(&arc.read("war3map.doo").unwrap()).unwrap();
    assert_eq!(doo.doodads.len(), 5198, "doo 放置总量（302 锁同源）");

    let seeds = resolve_seeds(&doo, &catalog);
    assert_eq!(seeds.len(), 3871, "在册破坏物种子（= life 100 组）");

    // 缺行分箱：装饰物族（Doodads.slk 底表族）vs 自定义破坏物（D0xx）
    let mut skipped_custom = 0usize;
    let mut skipped_decor = 0usize;
    let mut life_all_100 = true;
    for d in &doo.doodads {
        if catalog.entries.contains_key(&d.id) {
            life_all_100 &= d.life == 100;
            continue;
        }
        if d.id[0] == b'D' && d.id[1] == b'0' {
            skipped_custom += 1;
        } else {
            skipped_decor += 1;
        }
    }
    assert!(life_all_100, "在册放置 life 恒 100（百分比口径满值）");
    assert_eq!(skipped_custom, 266, "自定义破坏物恰 D00B+D000+D009+D001");
    assert_eq!(skipped_decor, 1061, "装饰物族（ZPsh/ZPfw/环境摆件）不入种");

    let trees: Vec<_> = seeds.iter().filter(|s| s.is_tree).collect();
    assert_eq!(trees.len(), 3676, "树族四型恰 ATtr2061+NTtw1551+ATtc/NTtc");
    assert!(
        trees.iter().all(|s| s.hp == 50 && s.blocks_path),
        "树 HP 全 50（目录基值满值）且全遮挡（walkable==0）"
    );
}

/// wpm 树格占格对拍 + kill 开路：树格对移动不可走、树死格开（对称格写
/// 的两分支——wpm 重叠格靠末遮挡迁出翻面，纯树占格靠种子堵格——同式成立）
#[test]
fn wpm_tree_cells_and_kill_opens_path() {
    let (Some(dir), Some(arc)) = (game_dir(), map_archive()) else {
        eprintln!("跳过：缺少语料");
        return;
    };
    let mut game = GameData::open(&dir).unwrap();
    let catalog = game.destructible_catalog().unwrap();
    let doo = DoodadFile::parse(&arc.read("war3map.doo").unwrap()).unwrap();
    let seeds = resolve_seeds(&doo, &catalog);
    let trees: Vec<_> = seeds.iter().filter(|s| s.is_tree).collect();

    let (map, _report) = w3map::Map::load(&arc).unwrap();
    let grid = map.walkable_grid().expect("DotA 必有 wpm");

    // 对拍实证锁（探针结论）：树格在 wpm 层的堵面占比 = 地形重合量级，
    // 非树占格——767 这个数变了说明 wpm 或树放置面漂移
    let probe = World::empty(arena_of(&grid));
    let blocked_in_wpm = trees
        .iter()
        .filter(|t| !probe.arena.walkable_at(t.x, t.y))
        .count();
    assert_eq!(
        blocked_in_wpm,
        767,
        "wpm 已堵树格 {blocked_in_wpm}/{}（地形重合量级，非树占格）",
        trees.len()
    );

    // 首棵树的有有副本与 id（树索引借 seeds——种子搬运前先取出）
    let t = trees[0].clone();
    let id = trees
        .iter()
        .position(|s| s.x == t.x && s.y == t.y)
        .unwrap_or(0) as u32;
    drop(trees);

    // 全量种子入世界：树格对移动不可走
    let seed_count = seeds.len();
    let mut w = World::empty(arena_of(&grid));
    w.seed_destructibles(seeds.into_iter().map(|s| w3sim::DestructibleSeed {
        kind: s.kind,
        variation: s.variation,
        x: s.x,
        y: s.y,
        z: s.z,
        hp: s.hp,
        blocks_path: s.blocks_path,
        is_tree: s.is_tree,
    }));
    assert_eq!(w.destructibles_len(), seed_count);
    assert!(!w.arena.walkable_at(t.x, t.y), "活树格对移动不可走");

    // kill 开路（wpm 重叠格分支：末遮挡迁出翻 arena 面）
    assert!(w.kill_destructible(id), "kill 受理");
    assert!(w.arena.walkable_at(t.x, t.y), "树死格开路");
}
