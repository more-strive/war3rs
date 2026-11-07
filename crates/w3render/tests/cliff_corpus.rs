//! 崖面真语料锁（S6 地形支柱第二刀）：DotA 6.83d 的悬崖层结构 →
//! 崖面模型族的**整图级**一致性。
//!
//! 单测（`src/terrain3d/cliff.rs`）钉局部规则（形状角序/坡道口/romp）；
//! 这里钉整图：规划计数与探针真值对表、64 形状在安装目录全部可解、
//! 崖贴图两槽齐装、模型进场后画面确实改变且逐位可复现。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};
use w3render::model::Placement;
use w3render::terrain3d::{cliff_plan, render, Options, Prop};
use w3render::{
    cliff_art::{probe_variations, CliffArt},
    terrain_art::TileArt,
};

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const SIZE: u32 = 384;

fn open_map() -> Option<(w3map::Map, Archive, Vec<Archive>)> {
    let arc = Archive::open(Path::new(MAP)).ok()?;
    let (map, _) = w3map::Map::load(&arc).ok()?;
    let mut arcs = Vec::new();
    for n in ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"] {
        if let Ok(a) = Archive::open(Path::new(GAME).join(n)) {
            arcs.push(a);
        }
    }
    Some((map, arc, arcs))
}

/// 规划计数锁：探针真值（2026-11-07，带 romp 检测的完整规划）——
/// 21 56 崖 tile / 64 形状；跳过 = 181 坡道口 + 81 romp
#[test]
fn dota_cliff_plan_matches_probe() {
    let Some((map, _arc, _arcs)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let plan = cliff_plan(&map.terrain);
    assert_eq!(plan.tiles.len(), 2156, "崖 tile 计数漂了");
    let shapes: BTreeSet<_> = plan.tiles.iter().map(|t| t.shape).collect();
    assert_eq!(shapes.len(), 64, "形状种数漂了");
    // 探针 top 形状（字母 A..C = Δ层 0..2）
    let mut aabb = 0;
    for t in &plan.tiles {
        if t.shape == *b"AABB" {
            aabb += 1;
        }
    }
    assert_eq!(aabb, 156, "AABB 计数漂了");
    // 抑制位图与清单一致（同一纯函数的两侧）
    assert_eq!(
        plan.suppress.iter().filter(|s| **s).count(),
        plan.tiles.len()
    );
}

/// 资产面锁：CliffTypes.slk 两槽齐装（CCgr→Cliff1 / CCdi→Cliff0）、
/// 64 形状全部有模型可解（变体 ≥2——war3.mpq 实测每形 2..7）
#[test]
fn all_shapes_resolve_models_and_textures() {
    let Some((map, _arc, arcs)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let fetch = |p: &str| arcs.iter().rev().find_map(|x| x.read_file(p).ok());
    let art = CliffArt::load(&map.terrain.cliff_tilesets, fetch);
    assert_eq!(art.len(), 2, "DotA 两个崖纹理槽");
    for i in 0..art.len() {
        assert!(
            art.texture(i as u8).is_some(),
            "槽 {i} 崖贴图缺装（CCgr→Cliff1 / CCdi→Cliff0）"
        );
    }
    let plan = cliff_plan(&map.terrain);
    let shapes: BTreeSet<_> = plan.tiles.iter().map(|t| t.shape).collect();
    let mut only_one = 0usize;
    for shape in shapes {
        let avail = probe_variations("Cliffs", &shape, fetch);
        // 实测 war3.mpq 每形 1..7 个变体（AABC 族只有 0 号——夹取机制
        // 本就为此存在；「每形 ≥2」是被 listfile 直方图误导的旧误读）
        assert!(
            avail >= 1,
            "形状 {} 一个变体都没有",
            String::from_utf8_lossy(&shape)
        );
        only_one += usize::from(avail == 1);
    }
    // 实测恰 36 形状单变体（113 文件 = 36×1 + 28×2..7 自洽）；锁窗口
    // 防安装差异，不锁死值
    assert!(
        (30..=40).contains(&only_one),
        "单变体形状 {only_one} 个（实测 36；113 文件 = 36×1 + 28×2..7）"
    );
}

/// 渲染面锁：抑制开关挖掉的正是 2156 tile；同参数两次逐位相同。
/// 无贴图档（art=None）下跑——锁的是抑制语义，不是观感
#[test]
fn suppression_carves_exactly_the_plan_and_is_deterministic() {
    let Some((map, _arc, _arcs)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let base = || Options {
        width: SIZE,
        height: SIZE,
        yaw_deg: 90.0,
        pitch_deg: 89.0,
        ..Default::default()
    };
    let (img_off, stats_off) = render(&map.terrain, None, &base());
    assert_eq!(stats_off.cliff_tiles, 0, "开关关着不该有抑制");
    let mut on = base();
    on.cliffs = true;
    let (img_on, stats_on) = render(&map.terrain, None, &on);
    assert_eq!(stats_on.cliff_tiles, 2156);
    // 地面三角形少了 2×2156（每 tile 两三角）
    assert_eq!(
        stats_off.ground_triangles - stats_on.ground_triangles,
        2 * 2156,
        "挖掉的地面三角形数对不上"
    );
    // 水面独立于让位：河岸水崖共存 tile（DotA 424 个）的水照画
    assert_eq!(
        stats_on.water_tiles, stats_off.water_tiles,
        "崖面抑制不得吃掉水面（河岸 424 个水崖 tile）"
    );
    // 画面确实变了（挖洞可见）；再跑一次逐位相同
    assert_ne!(img_on.rgba, img_off.rgba);
    let (img_again, _) = render(&map.terrain, None, &on);
    assert_eq!(img_on.rgba, img_again.rgba, "同参数两次必须逐位相同");
}

/// 视觉面锁（带模型 + 真贴图）：崖面模型经 Prop 通道进场后画面再变，
/// 且逐位可复现——这条钉「模型变换（−90°/基准层 z）真的把墙立起来了」
#[test]
fn cliff_models_render_and_change_pixels() {
    let Some((map, _arc, arcs)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let fetch = |p: &str| arcs.iter().rev().find_map(|x| x.read_file(p).ok());
    let art = CliffArt::load(&map.terrain.cliff_tilesets, fetch);
    let plan = cliff_plan(&map.terrain);
    let ground_art = TileArt::load(&map.terrain.ground_tilesets, fetch);
    // 与 w3cli 接线同构的装载（形状去重 + 变体夹取）
    let slot_tex: Vec<Vec<Option<w3render::model::ModelTexture>>> = (0..art.len())
        .map(|i| vec![art.texture(i as u8).cloned()])
        .collect();
    // 两遍式：先装模型（可变借用收口），再借出建 Prop——一遍式会让
    // Prop 的不可变借用与下一轮 entry 的可变借用打架（NLL）
    let mut models: BTreeMap<([u8; 4], u8), w3assets::mdx::Mdx> = BTreeMap::new();
    let mut keys: Vec<([u8; 4], u8, u8)> = Vec::new();
    let t = &map.terrain;
    for tile in &plan.tiles {
        let ix = tile.texture_ix.min(art.len().saturating_sub(1) as u8);
        let avail = probe_variations(art.model_dir(ix), &tile.shape, fetch);
        assert!(avail > 0);
        let var = tile.variation_raw.min(avail - 1);
        if let std::collections::btree_map::Entry::Vacant(v) = models.entry((tile.shape, var)) {
            let bytes = fetch(&art.model_path(ix, &tile.shape, var)).expect("模型字节");
            let mdx = w3assets::mdx::Mdx::parse(&bytes).expect("模型解析");
            v.insert(mdx);
        }
        keys.push((tile.shape, var, ix));
    }
    let props: Vec<Prop> = plan
        .tiles
        .iter()
        .zip(&keys)
        .map(|(tile, &(shape, var, ix))| {
            let (wx, wy) = t.world_xy(tile.col, tile.row);
            Prop {
                mdx: &models[&(shape, var)],
                textures: &slot_tex[usize::from(ix)],
                place: Placement {
                    at: [wx, wy, (f32::from(tile.base_layer) - 2.0) * 128.0],
                    yaw: -std::f32::consts::FRAC_PI_2,
                    scale: 1.0,
                },
                time: None,
                shadow: None,
            }
        })
        .collect();
    let opts = Options {
        width: SIZE,
        height: SIZE,
        yaw_deg: 35.0,
        pitch_deg: 52.0,
        cliffs: true,
        ..Default::default()
    };
    let (img_cliff, stats) =
        w3render::terrain3d::render_scene(t, Some(&ground_art), &props, None, &opts);
    assert_eq!(stats.cliff_tiles, 2156);
    let mut off = opts.clone();
    off.cliffs = false;
    let (img_plain, stats_plain) =
        w3render::terrain3d::render_scene(t, Some(&ground_art), &[], None, &off);
    assert!(stats_plain.props_drawn == 0 || stats_plain.cliff_tiles == 0);
    // 2156 个模型至少画进一大部分（全部缺席=装载或变换坏了）
    let drawn = stats.props_drawn;
    assert!(drawn >= 2000, "崖面模型只画出 {drawn}/2156——装载或变换坏了");
    assert_ne!(img_cliff.rgba, img_plain.rgba, "崖面进场画面必须改变");
    let (again, _) = w3render::terrain3d::render_scene(t, Some(&ground_art), &props, None, &opts);
    assert_eq!(img_cliff.rgba, again.rgba, "同参数两次逐位相同");
}
