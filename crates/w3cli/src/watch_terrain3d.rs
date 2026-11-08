//! 实时窗口 GPU 3D 地形供给装载层（W7 / ADR-0016）：`watch` 的宿主半边。
//!
//! 与离线 `map render3d`（terrain3d.rs）同一套装载语义——真贴图/水面/
//! 岸浪/装饰物/崖面/雾全按其配方；差别只在产出形态：这边把所有权形态的
//! [`Terrain3dSupply`]（模型 Arc 化、逐摆放成表）交给窗口 `boot_3d` 上
//! GPU，那边烘成单帧位图。**两边双份**（KINDS 表同款纪律）：改装载语义
//! 必须互相对照。装载失败由调用方降级回平面 2D 档（美术是增益不是门槛）。

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use w3mpq::{Archive, VirtualFileSystem as _};
use w3render::app::{PropInstance, PropModel, Terrain3dSupply};
use w3render::model::{Fog, FogStyle, ModelTexture, Placement};

use crate::art::open_cascade;
use crate::props;

/// 装配窗口 GPU 3D 地形供给（`--art`+`--map` 双全时由 watch_run 调用）。
///
/// 只报实情不降级（降级决策在调用方）；任何一步 Err 都整体回退 2D 档。
pub fn supply(
    game_dir: &Path,
    map_path: &Path,
) -> Result<Terrain3dSupply, Box<dyn std::error::Error>> {
    let arc = Archive::open(map_path)?;
    let (map, _) = w3map::Map::load(&arc)?;
    let terrain = Arc::new(map.terrain.clone());
    // 级联只开一次：地表/水面/岸浪/装饰物/崖面全从它读（offline 同款，
    // 安装目录优先——watch_models 的图内 overlay 是单位模型那条链的事）
    let arcs = open_cascade(game_dir)?;
    let fetch = |path: &str| arcs.iter().rev().find_map(|x| x.read_file(path).ok());

    // ── 地表贴图：缺图槽回退程序配色（collect 侧 has() 判定） ──
    let tiles = w3render::TileArt::load(&terrain.ground_tilesets, fetch);
    let tile_ok = (0..terrain.ground_tilesets.len() as u8)
        .filter(|i| tiles.has(*i))
        .count();

    // ── 水面真贴图（R4.6 配方）：按地图 tileset 选目录；染色开就乘 ──
    let water = match w3render::WaterArt::load(terrain.base_tileset, fetch) {
        Ok(w) => {
            let w = if map.info.water_tinting() {
                w.with_tint(map.info.water_tint_rgba())
            } else {
                w
            };
            println!(
                "水面     : {} 帧 / {:.0} ms 一循环（{}染色）",
                w.frame_count(),
                w.loop_ms(),
                if map.info.water_tinting() {
                    "w3i 四色已乘，"
                } else {
                    "无"
                }
            );
            Some(w)
        }
        Err(e) => {
            println!("水面     : 缺（{e}），回退深度分档程序配色");
            None
        }
    };

    // ── 岸浪（R5.3 配方）：三型纯粒子模型 + 水陆边界摆放 ──
    let shore = match w3render::shore::ShoreArt::load(terrain.base_tileset, terrain.as_ref(), fetch)
    {
        Ok(s) => {
            println!(
                "岸浪     : {} 段 / {} 种模型（{} 段缺模型不画）",
                s.segments().len(),
                s.model_count(),
                s.uncovered()
            );
            Some(s)
        }
        Err(e) => {
            println!("岸浪     : 缺（{e}）");
            None
        }
    };

    // ── 圆影贴图：缺 = 无影层（render3d/watch_models 同款双份） ──
    let shadow = arcs
        .iter()
        .rev()
        .find_map(|a| a.read(r"Textures\Shadow.blp").ok())
        .and_then(|raw| {
            w3formats::blp::Blp::parse(&raw)
                .ok()
                .and_then(|b| b.decode(0).ok())
        })
        .map(|t| ModelTexture::new(t.width, t.height, t.rgba));

    // ── 装饰物（offline props::load 同款）：风摆序列在此丢弃——v1 静态
    //    绑定姿势（GPU 逐帧摆动记 ADR-0016 余量），phase 先带对接口 ──
    let set = props::load(&map, &arcs, Some(game_dir), 0)?;
    let radii: Vec<Option<f32>> = set.arts.iter().map(bbox_radius).collect();
    let prop_models = set.arts.len();
    let prop_instances = set.instances.len();
    let mut models: Vec<PropModel> = Vec::with_capacity(prop_models);
    for art in set.arts {
        models.push(PropModel {
            mdx: Arc::new(art.mdx),
            textures: art.textures,
        });
    }
    let mut instances: Vec<PropInstance> = Vec::with_capacity(prop_instances);
    for inst in set.instances {
        instances.push(PropInstance {
            model: inst.art,
            place: inst.place,
            phase: inst.phase,
            shadow: radii.get(inst.art).copied().flatten(),
        });
    }

    // ── 崖面（offline 两遍式配方）：按 (目录,形状,变体) 去重装模型，
    //    全 tile 可解才开地面抑制（半装宁可崖面缺席也不挖洞） ──
    let mut cliff_report; // 崖面块内必赋值（181 形态）——死初始化是 clippy 债
    let cliffs = {
        let art = w3render::cliff_art::CliffArt::load(&terrain.cliff_tilesets, fetch);
        let plan = w3render::terrain3d::cliff_plan(terrain.as_ref());
        type ModelKey = (String, [u8; 4], u8);
        type Placed = (ModelKey, u8, usize, usize, u8);
        let mut cliff_models: BTreeMap<ModelKey, usize> = BTreeMap::new();
        let mut vars: BTreeMap<(String, [u8; 4]), u8> = BTreeMap::new();
        let (mut resolved, mut missing) = (0usize, 0usize);
        let mut placed: Vec<Placed> = Vec::new();
        for tile in &plan.tiles {
            let ix = tile.texture_ix.min(art.len().saturating_sub(1) as u8);
            let dir = art.model_dir(ix).to_owned();
            let key = (dir.clone(), tile.shape);
            let avail = *vars
                .entry(key)
                .or_insert_with(|| w3render::cliff_art::probe_variations(&dir, &tile.shape, fetch));
            if avail == 0 {
                missing += 1;
                continue;
            }
            let var = tile.variation_raw.min(avail - 1);
            let mkey = (dir, tile.shape, var);
            if !cliff_models.contains_key(&mkey) {
                match fetch(&art.model_path(ix, &tile.shape, var))
                    .and_then(|b| w3assets::mdx::Mdx::parse(&b).ok())
                {
                    Some(m) => {
                        // 每槽贴图各一份：贴图内容去重发生在 GPU 批合并层
                        cliff_models.insert(mkey.clone(), models.len());
                        models.push(PropModel {
                            mdx: Arc::new(m),
                            textures: vec![art.texture(ix).cloned()],
                        });
                    }
                    None => {
                        missing += 1;
                        continue;
                    }
                }
            }
            placed.push((mkey, ix, tile.col, tile.row, tile.base_layer));
            resolved += 1;
        }
        for (mkey, _ix, col, row, base) in placed {
            let (wx, wy) = terrain.world_xy(col, row);
            instances.push(PropInstance {
                model: cliff_models[&mkey],
                place: Placement {
                    at: [wx, wy, (f32::from(base) - 2.0) * 128.0],
                    // HiveWE cliff.vert：模型 (x,y) → 世界 (y,−x) = −90°
                    yaw: -std::f32::consts::FRAC_PI_2,
                    scale: 1.0,
                },
                phase: 0.0,
                shadow: None,
            });
        }
        let shapes = plan.tiles.len();
        cliff_report = format!("{resolved}/{shapes}");
        for (id, why) in art.misses(&terrain.cliff_tilesets) {
            cliff_report.push_str(&format!("；{id} {why}"));
        }
        missing == 0 && resolved == shapes && shapes > 0
    };

    // ── 距离雾（w3i）：窗口 v1 只取色当清屏色（雾方程本身记余量） ──
    let i = &map.info;
    let fog = (i.fog_type != 0).then(|| Fog {
        color: w3render::Rgba::rgba(i.fog_rgba[0], i.fog_rgba[1], i.fog_rgba[2], i.fog_rgba[3]),
        style: if i.fog_type == 2 {
            FogStyle::Exponential
        } else {
            FogStyle::Linear
        },
        start: i.fog_start_z,
        end: i.fog_end_z,
        density: i.fog_density,
    });

    println!(
        "装饰物   : {prop_models} 模型 / {prop_instances} 摆放；崖面 {cliff_report}；地表 {tile_ok}/{} 类有图",
        terrain.ground_tilesets.len()
    );
    Ok(Terrain3dSupply {
        terrain,
        tiles: Some(tiles),
        water,
        shore,
        shadow,
        props: models,
        instances,
        fog,
        cliffs,
    })
}

/// 圆影半径：模型绑定姿势的 XY 包围盒半边长（offline terrain3d.rs 同款，
/// ≈落地圆影；同一模型只算一次）
fn bbox_radius(art: &crate::art::ModelArt) -> Option<f32> {
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for g in &art.mdx.geosets {
        for v in &g.vertices {
            lo[0] = lo[0].min(v[0]);
            lo[1] = lo[1].min(v[1]);
            hi[0] = hi[0].max(v[0]);
            hi[1] = hi[1].max(v[1]);
        }
    }
    (lo[0] <= hi[0]).then(|| ((hi[0] - lo[0]).max(hi[1] - lo[1]) * 0.5).max(4.0))
}
