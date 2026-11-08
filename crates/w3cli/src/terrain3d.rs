//! `w3cli map render3d` —— 地形 3D 斜视出图（w3e 高度场 + 真贴图 + 水面）。
//!
//! 与 [`crate::map_render`]（俯视分析视图）、[`crate::bake`]（俯视底图）的分工：
//! 那两条都是**正俯视位图**，这条走三角面光栅器，出一个能转视角的斜视图。
//! 只要 w3i + w3e；旁路层（wpm/shd/doo/mmp）缺席时照出——保护图也能看。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use w3mpq::{Archive, VirtualFileSystem as _};

use crate::art::open_cascade;
use crate::png::write_png;
use crate::props;

#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    archive: &Path,
    out: Option<PathBuf>,
    size: u32,
    yaw: f32,
    pitch: f32,
    scale: f32,
    center: Option<[f32; 2]>,
    game: Option<&Path>,
    doodads: bool,
    time_ms: f32,
    blend: bool,
    shadows: bool,
    fog_force: bool,
    fog_allow: bool,
    water_tex: bool,
    mip: bool,
    cliffs: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let arc = Archive::open(archive)?;
    let (map, report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;

    // 级联只开一次：地形贴图与装饰物模型都从它读
    let arcs = match game {
        Some(g) => Some(open_cascade(g)?),
        None => None,
    };

    // 真贴图：--game 给安装目录时铺暴雪地表贴图，否则程序配色
    let art = match (&arcs, game) {
        (Some(arcs), Some(_)) => {
            let a = w3render::TileArt::load(&t.ground_tilesets, |path| {
                arcs.iter().rev().find_map(|x| x.read_file(path).ok())
            });
            let (mut ok, mut miss) = (0usize, 0usize);
            for i in 0..t.ground_tilesets.len() {
                if a.has(i as u8) {
                    ok += 1;
                } else {
                    miss += 1;
                    let tag = String::from_utf8_lossy(&t.ground_tilesets[i]);
                    let why = a
                        .miss_reason(i as u8)
                        .map(|r| r.to_string())
                        .unwrap_or_else(|| "原因未记录".to_owned());
                    println!("地块 {i} {tag:<4} : 缺图（{why}），回退程序配色");
                }
            }
            println!("地表贴图 : {ok} 类有图 / {miss} 类缺图");
            Some(a)
        }
        _ => None,
    };

    // 水面真贴图（R4.6）：Water.slk 的序列帧按地图 tileset 选目录，
    // 装不上就回退 R4 的「按深度分档」程序配色
    let water = match (&arcs, game) {
        (_, _) if !water_tex => None,
        (Some(arcs), Some(_)) => {
            match w3render::WaterArt::load(t.base_tileset, |path| {
                arcs.iter().rev().find_map(|x| x.read_file(path).ok())
            }) {
                Ok(w) => {
                    // R5.4 水色：表里的四色（浅/深 × min/max，各 RGBA）；
                    // 地图开了染色（w3i flags bit16）就把 waterRgba（BGRA）
                    // 乘进去——与 HiveWE 的 `data.*_color *= water_tint` 同一条
                    let tinted = map.info.water_tinting();
                    let w = if tinted {
                        w.with_tint(map.info.water_tint_rgba())
                    } else {
                        w
                    };
                    let c = w.colors();
                    let hex = |v: [f32; 4]| {
                        format!(
                            "#{:02X}{:02X}{:02X}@{:03.0}",
                            (v[0] * 255.0).round() as u8,
                            (v[1] * 255.0).round() as u8,
                            (v[2] * 255.0).round() as u8,
                            v[3] * 255.0
                        )
                    };
                    println!(
                        "水面四色 : 浅 {} → {} / 深 {} → {}",
                        hex(c[0]),
                        hex(c[1]),
                        hex(c[2]),
                        hex(c[3])
                    );
                    let wr = map.info.water_rgba;
                    println!(
                        "  水色染色 : {}（w3i waterRgba 字节 [{},{},{},{}]，BGRA = ({},{},{})）",
                        if tinted {
                            "开（已乘进四色）"
                        } else {
                            "关（图里没开 bit16，四色原样）"
                        },
                        wr[0],
                        wr[1],
                        wr[2],
                        wr[3],
                        wr[2],
                        wr[1],
                        wr[0]
                    );
                    println!(
                        "水面贴图 : {} / {} 帧 / {:.0} ms 一循环（{}）",
                        w.id(),
                        w.frame_count(),
                        w.loop_ms(),
                        if w.from_table() {
                            "帧源读自 Water.slk 的 texFile"
                        } else {
                            "表里缺 texFile 列，退回通用帧"
                        }
                    );
                    Some(w)
                }
                Err(e) => {
                    println!("水面贴图 : 缺（{e}），回退按深度分档的程序配色");
                    None
                }
            }
        }
        _ => None,
    };

    // 岸浪（R5.3）：Water.slk 的 shoreDir 指向三个**纯粒子**模型，按水陆边界
    // 自动摆开。与水面贴图各自独立——关掉 --water-tex 照样有浪
    let shore = match &arcs {
        Some(arcs) => {
            match w3render::shore::ShoreArt::load(t.base_tileset, t, |p| {
                arcs.iter().rev().find_map(|x| x.read_file(p).ok())
            }) {
                Ok(s) => {
                    let kinds = w3render::shore::ShoreKind::ALL
                        .map(|k| (k, s.segments().iter().filter(|x| x.kind == k).count()));
                    println!(
                        "岸浪     : {} 段（{}），{} 种模型 / {} 段缺模型",
                        s.segments().len(),
                        kinds
                            .iter()
                            .map(|(k, n)| format!("{} {n}", k.label()))
                            .collect::<Vec<_>>()
                            .join(" / "),
                        s.model_count(),
                        s.uncovered()
                    );
                    println!("  目录   : {}", s.dir());
                    Some(s)
                }
                Err(e) => {
                    println!("岸浪     : 缺（{e}）");
                    None
                }
            }
        }
        None => None,
    };

    // 距离雾（R4.5）：图说开就开（fog_type != 0），--fog 强制开、--no-fog 强制关。
    // 开了雾把背景也换成雾色——远景与空画布连成一片
    let i = &map.info;
    let fog = if fog_force || (fog_allow && i.fog_type != 0) {
        Some(w3render::model::Fog {
            color: w3render::Rgba::rgba(i.fog_rgba[0], i.fog_rgba[1], i.fog_rgba[2], i.fog_rgba[3]),
            style: if i.fog_type == 2 {
                w3render::model::FogStyle::Exponential
            } else {
                w3render::model::FogStyle::Linear
            },
            start: i.fog_start_z,
            end: i.fog_end_z,
            density: i.fog_density,
        })
    } else {
        None
    };
    let fog_color =
        w3render::Rgba::rgba(i.fog_rgba[0], i.fog_rgba[1], i.fog_rgba[2], i.fog_rgba[3]);
    let mut opts = w3render::terrain3d::Options {
        overlays: blend,
        // 开雾时背景也取雾色：远景与空画布连成一片
        background: if fog.is_some() {
            fog_color
        } else {
            w3render::Rgba::rgb(0x0b, 0x0d, 0x10)
        },
        fog,
        water,
        shore,
        time_ms,
        width: size,
        height: size,
        yaw_deg: yaw,
        pitch_deg: pitch,
        scale,
        center,
        mip,
        // 崖面全装载成功才开地面抑制（下方装载块回填）；半装开洞不如全关
        cliffs: false,
    };
    // 装饰物：`war3map.doo` 的摆放 + 模型/贴图解码都在 `props` 里，渲染只收成品
    let props = match (&arcs, game, doodads) {
        (Some(arcs), Some(game), true) => props::load(&map, arcs, Some(game), 0)?,
        _ => props::PropSet::empty(),
    };
    // 圆影贴图（R4.4）：war3 的 64×64「纯黑 + 径向 alpha」渐变斑。
    // 装不上（残缺安装/关掉开关）= 不画影层，只降级不阻断
    let shadow_tex = if shadows {
        arcs.as_ref()
            .and_then(|arcs| {
                arcs.iter()
                    .rev()
                    .find_map(|a| a.read(r"Textures\Shadow.blp").ok())
            })
            .and_then(|raw| {
                w3formats::blp::Blp::parse(&raw)
                    .ok()
                    .and_then(|b| b.decode(0).ok())
            })
            .map(|t| w3render::model::ModelTexture::new(t.width, t.height, t.rgba))
    } else {
        None
    };
    // 影半径：模型绑定姿势的 XY 包围盒半边长（同一模型只算一次；≈落地圆影）
    let mut radii: Vec<Option<f32>> = Vec::with_capacity(props.arts.len());
    for art in &props.arts {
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
        let r = if lo[0] <= hi[0] {
            Some(((hi[0] - lo[0]).max(hi[1] - lo[1]) * 0.5).max(4.0))
        } else {
            None
        };
        radii.push(r);
    }
    // 崖面（S6 地形支柱第二刀）：CliffTypes.slk → 崖贴图槽；形状族模型
    // 按需装载（零 TEXS——贴图由槽外绑给材质 0）。全 tile 模型可解才开
    // 地面抑制（opts.cliffs），半装时宁可崖面缺席也不挖洞
    let mut cliff_props: Vec<w3render::terrain3d::Prop> = Vec::new();
    let mut cliff_report = String::new();
    // 模型/贴图缓存与 cliff_props 同层声明——Prop 借它们，块内声明活不过块。
    // 延迟初始化：只在装载块里赋值，块外无读（cliff_props 为空时无借用）
    // ModelKey：目录 + 形状 + 变体；Placed：模型键 + 贴图槽 + tile 列行 + 基准层
    type ModelKey = (String, [u8; 4], u8);
    type Placed = (ModelKey, u8, usize, usize, u8);
    let mut cliff_models: BTreeMap<ModelKey, w3assets::mdx::Mdx> = BTreeMap::new();
    let mut cliff_slot_tex: Vec<Vec<Option<w3render::model::ModelTexture>>> = Vec::new();
    if cliffs {
        if let (Some(arcs), Some(_game)) = (&arcs, game) {
            let fetch = |path: &str| arcs.iter().rev().find_map(|x| x.read_file(path).ok());
            let art = w3render::cliff_art::CliffArt::load(&t.cliff_tilesets, fetch);
            let plan = w3render::terrain3d::cliff_plan(t);
            // 每槽贴图各一份（材质 0 外绑；Prop 按槽借切片）
            cliff_slot_tex.extend((0..art.len()).map(|i| vec![art.texture(i as u8).cloned()]));
            // 两遍式：先按 (目录, 形状, 变体) 装模型（可变借用收口），
            // 再借出建 Prop——一遍式 NLL 借用打架（cliff_corpus 同款注释）
            let mut vars: BTreeMap<(String, [u8; 4]), u8> = BTreeMap::new();
            let (mut resolved, mut missing) = (0usize, 0usize);
            let mut placed: Vec<Placed> = Vec::new();
            for tile in &plan.tiles {
                let ix = tile.texture_ix.min(art.len().saturating_sub(1) as u8);
                let dir = art.model_dir(ix).to_owned();
                let key = (dir.clone(), tile.shape);
                let avail = *vars.entry(key).or_insert_with(|| {
                    w3render::cliff_art::probe_variations(&dir, &tile.shape, fetch)
                });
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
                            cliff_models.insert(mkey.clone(), m);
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
            for (mkey, ix, col, row, base) in placed {
                let (wx, wy) = t.world_xy(col, row);
                cliff_props.push(w3render::terrain3d::Prop {
                    mdx: &cliff_models[&mkey],
                    textures: &cliff_slot_tex[usize::from(ix)],
                    place: w3render::model::Placement {
                        at: [wx, wy, (f32::from(base) - 2.0) * 128.0],
                        // HiveWE cliff.vert：模型 (x,y) → 世界 (y,−x) = −90°
                        yaw: -std::f32::consts::FRAC_PI_2,
                        scale: 1.0,
                    },
                    time: None,
                    shadow: None,
                });
            }
            let shapes = plan.tiles.len();
            cliff_report = format!(
                "{resolved}/{shapes} 崖 tile（缺模型 {missing}；{} 种形状）",
                plan.tiles
                    .iter()
                    .map(|c| c.shape)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
            );
            for (id, why) in art.misses(&t.cliff_tilesets) {
                cliff_report.push_str(&format!("；{id} {why}"));
            }
            // 全可解才开抑制：缺一个模型就可能出现「洞」——宁缺毋滥
            opts.cliffs = missing == 0 && resolved == shapes && shapes > 0;
        }
    }

    let mut list: Vec<w3render::terrain3d::Prop> = props
        .instances
        .iter()
        .enumerate()
        .map(|(i, inst)| w3render::terrain3d::Prop {
            mdx: &props.arts[inst.art].mdx,
            textures: &props.arts[inst.art].textures,
            place: inst.place,
            // 逐实例风摆相位：地图钟 + FNV 相位折进各自的 stand 序列，
            // 没有序列的模型维持绑定姿势（None）
            time: props.instance_time(i, time_ms),
            shadow: radii.get(inst.art).copied().flatten(),
        })
        .collect();
    list.extend(cliff_props);

    let (img, stats) =
        w3render::terrain3d::render_scene(t, art.as_ref(), &list, shadow_tex.as_ref(), &opts);

    let out = out.unwrap_or_else(|| PathBuf::from(".w3cli-out/terrain3d.png"));
    write_png(&out, img.width, img.height, &img.rgba)?;

    println!("已渲染 {}×{} → {}", img.width, img.height, out.display());
    println!(
        "地块     : {}×{}（{} 个）铺图 {} / 回退 {}",
        t.tile_width(),
        t.tile_height(),
        stats.tiles(),
        stats.textured_tiles,
        stats.fallback_tiles
    );
    println!(
        "三角面   : 地面 {} / 水面 {}（水格 {} 个）",
        stats.ground_triangles, stats.water_triangles, stats.water_tiles
    );
    if !cliff_report.is_empty() {
        println!(
            "崖面     : {cliff_report}；地面让位 {} tile",
            stats.cliff_tiles
        );
    }
    if stats.water_frames > 0 {
        println!(
            "水面动画 : {} 帧中的第 {} 帧（地图钟 {:.0} ms）",
            stats.water_frames, stats.water_frame, time_ms
        );
    }
    if stats.shore_segments > 0 {
        println!(
            "岸浪粒子 : {} 个面片（{} 段）",
            stats.shore_particles, stats.shore_segments
        );
    }
    if stats.shadow_quads > 0 {
        println!("阴影     : {} 块贴花", stats.shadow_quads);
    }
    if let Some(f) = &opts.fog {
        println!(
            "距离雾   : {:?} {:?} start {} end {} density {}",
            f.style, f.color, f.start, f.end, f.density
        );
    }
    if stats.overlay_triangles > 0 {
        println!(
            "过渡层   : {} 地块 / {} 三角形（类型边界软混合）",
            stats.overlay_tiles, stats.overlay_triangles
        );
    }
    if props.report.total > 0 {
        let r = &props.report;
        let destructibles = props
            .instances
            .iter()
            .filter(|i| i.destructible.is_some())
            .count();
        println!(
            "装饰物   : {} 条 → 画 {} 个 / 跳过 {}；模型 {} 种，缺模型 {} 种，隐形 {} 条，破坏物在册 {}",
            r.total,
            stats.props_drawn,
            stats.props_skipped,
            r.distinct_models,
            r.missing.len(),
            r.invisible,
            destructibles
        );
        println!("  三角形 : {}（装饰物）", stats.prop_triangles);
        println!(
            "  贴图动画 : {} 层吃 TXAN（UV 平移/旋转/缩放），地图钟 {:.0} ms",
            stats.prop_uv_layers, time_ms
        );
        println!(
            "  风摆   : {}/{} 种模型带 stand 序列，地图钟 {:.0} ms",
            r.animated_models, r.distinct_models, time_ms
        );
        if !r.uv_anim_models.is_empty() {
            println!(
                "  谁在动   : {} 种模型带 TXAN（{}）",
                r.uv_anim_models.len(),
                r.uv_anim_models
                    .iter()
                    .map(|p| p.rsplit('\\').next().unwrap_or(p))
                    .collect::<Vec<_>>()
                    .join(" / ")
            );
        }
        if r.no_path > 0 {
            println!("  {} 条在两张表里都查不到模型路径", r.no_path);
        }
        let mut miss: Vec<(&String, &usize)> = r.missing.iter().collect();
        miss.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        if !miss.is_empty() {
            let top: Vec<String> = miss
                .iter()
                .take(6)
                .map(|(k, n)| format!("{k}×{n}"))
                .collect();
            println!(
                "  缺模型 : {}{}",
                top.join(" "),
                if miss.len() > 6 { " …" } else { "" }
            );
        }
    } else if doodads && game.is_none() {
        println!("装饰物   : 需要 --game（模型与装饰物表都在游戏安装里）");
    }

    println!(
        "高度范围 : {:.2} ~ {:.2} 世界单位（高差 {:.2}）",
        stats.z_min,
        stats.z_max,
        stats.z_max - stats.z_min
    );
    println!(
        "视角     : yaw {yaw}° / pitch {pitch}° / {}",
        if scale > 0.0 {
            format!("{scale} px per 世界单位")
        } else {
            "整图自动取景".to_owned()
        }
    );
    println!(
        "依赖段   : w3i + w3e（缺席 {} 段不影响出图）",
        report.absent().len()
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}
