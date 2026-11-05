//! 真语料：DotA 6.83d 的地形 3D 与俯视烘焙必须"是同一张地图"。
//!
//! 单测（`src/terrain3d/tests.rs`）钉住的是局部规则（UV 方向、水面高度、
//! 荒芜判定）。这里钉的是**整图级别的一致性**：同一张 w3e，两条渲染路径
//! 画出来的水系覆盖率必须对得上——对不上就说明地块分类、水面高度或取景
//! 有一处跑偏了，而这三种错在小图上都"看着挺像"。

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};
use w3render::terrain3d::{render, Options};

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 出图边长（可被 128 整除，方便和俯视烘焙逐格对齐）
const SIZE: u32 = 384;

fn open_map() -> Option<(w3map::Map, Archive)> {
    let arc = Archive::open(Path::new(MAP)).ok()?;
    let (map, _) = w3map::Map::load(&arc).ok()?;
    Some((map, arc))
}

fn top_down() -> Options {
    Options {
        width: SIZE,
        height: SIZE,
        // yaw 90 = 东朝右；pitch 89 ≈ 正俯视（90 会让方向轴的叉积退化）
        yaw_deg: 90.0,
        pitch_deg: 89.0,
        ..Default::default()
    }
}

/// (地形填充率, 水系占比)
fn coverage(img: &w3render::Raster, bg: w3render::Rgba) -> (f32, f32) {
    let (mut filled, mut water) = (0usize, 0usize);
    for y in 0..img.height {
        for x in 0..img.width {
            let p = img.pixel(x, y);
            if p != bg {
                filled += 1;
            }
            // 水面压在深色河床上，绝对蓝量会掉，只比通道差
            if p.b as i32 > p.r as i32 + 18 && p.b as i32 > p.g as i32 + 6 {
                water += 1;
            }
        }
    }
    let n = (img.width * img.height) as f32;
    (filled as f32 / n, water as f32 / n)
}

#[test]
fn dota_geometry_and_water_line_up_with_the_topdown_bake() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let t = &map.terrain;
    let (opts, tiles) = (top_down(), t.tile_width() * t.tile_height());

    let (img, stats) = render(t, None, &opts);

    // 1) 每个地块两个三角形，一个不多一个不少
    assert_eq!(stats.ground_triangles, tiles * 2);
    assert_eq!(stats.tiles(), tiles);
    assert_eq!(stats.fallback_tiles, tiles);

    // 2) 水面覆盖的地块数 = 至少一个角是水的地块数（内部一致性）
    let mut wet_tiles = 0usize;
    for r in 0..t.tile_height() {
        for c in 0..t.tile_width() {
            let wet = [
                t.cell(c, r),
                t.cell(c + 1, r),
                t.cell(c, r + 1),
                t.cell(c + 1, r + 1),
            ]
            .iter()
            .any(|p| p.is_water());
            wet_tiles += usize::from(wet);
        }
    }
    assert_eq!(stats.water_tiles, wet_tiles);
    assert_eq!(stats.water_triangles, wet_tiles * 2);
    assert!(wet_tiles > 0, "DotA 有河，水格不该是 0");

    // 3) 整图取景后画布被地形填满（正方形地图在正俯视下约 88%）
    let (filled, water) = coverage(&img, opts.background);
    assert!(filled > 0.80, "地形只填了 {:.0}% 的画布", filled * 100.0);

    // 4) 与俯视烘焙比水系覆盖率：两条路径算的是同一张 w3e
    let bake = w3render::bake(
        t,
        w3render::BakeOptions {
            px_per_tile: SIZE / t.tile_width() as u32,
            shading: true,
        },
    );
    let baked = w3render::Raster {
        width: bake.width,
        height: bake.height,
        rgba: bake.rgba,
    };
    let (_, baked_water) = coverage(&baked, w3render::Rgba::TRANSPARENT);
    let diff = (water - baked_water).abs();
    assert!(
        baked_water > 0.02 && baked_water < 0.15,
        "俯视烘焙的水系占比 {:.1}% 超出预期，判据失效",
        baked_water * 100.0
    );
    assert!(
        water > 0.02 && water < 0.15,
        "3D 水系占比 {:.1}% 超出预期",
        water * 100.0
    );
    assert!(
        diff < 0.04,
        "3D 与俯视的水系覆盖率差 {:.1} 个百分点（{:.1}% vs {:.1}%）：水面高度或地块分类跑偏",
        diff * 100.0,
        water * 100.0,
        baked_water * 100.0
    );
}

/// 有安装目录时：9 类地表全部铺上真贴图，一个回退都不该有
#[test]
fn dota_ground_uses_real_tileset_textures() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let dir = Path::new(GAME);
    if !dir.join("War3.mpq").exists() {
        eprintln!("跳过：无安装目录");
        return;
    }
    let mut arcs = Vec::new();
    for f in ["War3.mpq", "War3x.mpq", "War3xLocal.mpq"] {
        if let Ok(a) = Archive::open(dir.join(f)) {
            arcs.push(a);
        }
    }
    let t = &map.terrain;
    let art = w3render::TileArt::load(&t.ground_tilesets, |path| {
        arcs.iter().rev().find_map(|x| x.read_file(path).ok())
    });
    let tiles = t.tile_width() * t.tile_height();

    let opts = top_down();
    let (img, stats) = render(t, Some(&art), &opts);
    assert_eq!(stats.textured_tiles, tiles, "有安装目录时不该有回退地块");
    assert_eq!(stats.fallback_tiles, 0);

    let (filled, water) = coverage(&img, opts.background);
    assert!(filled > 0.80);
    assert!(water > 0.02, "水面消失了：{:.2}%", water * 100.0);
}

/// 斜视是另一条投影路径：地形仍在画面里，水仍在
#[test]
fn oblique_view_keeps_the_map_in_frame() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let opts = Options {
        width: SIZE,
        height: SIZE,
        yaw_deg: 35.0,
        pitch_deg: 52.0,
        ..Default::default()
    };
    let (img, stats) = render(&map.terrain, None, &opts);
    let (filled, water) = coverage(&img, opts.background);
    // 斜投影下包围盒变成六边形/斜方形，填充率必然小于正俯视
    assert!(
        (0.20..0.70).contains(&filled),
        "斜视填充率 {:.1}% 不像整图",
        filled * 100.0
    );
    assert!(water > 0.01, "斜视里水面没了：{:.2}%", water * 100.0);
    assert!(stats.ground_triangles > 0);
}

/// R4.3 过渡层（真语料）：DotA 的类型边界要有成千的混合角地块（全量探针
/// 6328），开关过渡层图必须不同、同参数两次出图逐位相同
#[test]
fn dota_overlay_layer_softens_type_boundaries() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let dir = Path::new(GAME);
    if !dir.join("War3.mpq").exists() {
        eprintln!("跳过：无安装目录");
        return;
    }
    let mut arcs = Vec::new();
    for f in ["War3.mpq", "War3x.mpq", "War3xLocal.mpq"] {
        if let Ok(a) = Archive::open(dir.join(f)) {
            arcs.push(a);
        }
    }
    let t = &map.terrain;
    let art = w3render::TileArt::load(&t.ground_tilesets, |path| {
        arcs.iter().rev().find_map(|x| x.read_file(path).ok())
    });

    let mk = |overlays: bool| {
        let opts = w3render::terrain3d::Options {
            overlays,
            ..top_down()
        };
        render(t, Some(&art), &opts)
    };
    let (a, sa) = mk(true);
    assert!(
        sa.overlay_tiles > 4000,
        "DotA 只有 {} 个混合角地块出了过渡层（全量探针 6328）",
        sa.overlay_tiles
    );
    let (b, sb) = mk(false);
    assert_eq!(sb.overlay_tiles, 0);
    assert_ne!(a.rgba, b.rgba, "开关过渡层图完全相同——层没画上");
    let (c, sc) = mk(true);
    assert_eq!(sc.overlay_tiles, sa.overlay_tiles);
    assert_eq!(a.rgba, c.rgba, "同参数两次出图不同——非确定");
}

/// R4.4 阴影贴花（真语料）：全图装饰物都要有影、开关差分、同参数逐位同。
/// 这里用「空模型 + 显式半径」驱动影层——装载链的半径策略在 w3cli 侧
/// （模型 XY 包围盒），本测试只锁渲染层的契约
#[test]
fn dota_shadow_layer_covers_the_forest() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let t = &map.terrain;
    // 沿地图网格放 32×32 = 1024 个假树影，半径半格
    let empty = w3assets::mdx::Mdx {
        version: 800,
        header_offset: 0,
        chunks: Vec::new(),
        sequences: Vec::new(),
        textures: Vec::new(),
        global_sequences: Vec::new(),
        pivots: Vec::new(),
        nodes: Vec::new(),
        geosets: Vec::new(),
        geoset_anims: Vec::new(),
        materials: Vec::new(),
        particles: Vec::new(),
        ribbons: Vec::new(),
        events: Vec::new(),
        texture_anims: Vec::new(),
        trailing: 0,
    };
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let d = ((dx * dx + dy * dy).sqrt() / 44.0).clamp(0.0, 1.0);
            rgba.extend_from_slice(&[0, 0, 0, ((1.0 - d) * 255.0) as u8]);
        }
    }
    let blob = w3render::model::ModelTexture::new(64, 64, rgba);
    let mut props = Vec::with_capacity(32 * 32);
    for r in 0..32 {
        for c in 0..32 {
            props.push(w3render::terrain3d::Prop {
                mdx: &empty,
                textures: &[],
                place: w3render::model::Placement {
                    at: [
                        t.offset_left + (c as f32 + 0.5) * 128.0 * 4.0,
                        t.offset_bottom + (r as f32 + 0.5) * 128.0 * 4.0,
                        0.0,
                    ],
                    ..Default::default()
                },
                time: None,
                shadow: Some(50.0),
            });
        }
    }

    let mk = |shadow: Option<&w3render::model::ModelTexture>| {
        let opts = w3render::terrain3d::Options {
            width: 256,
            height: 256,
            ..w3render::terrain3d::Options::default()
        };
        w3render::terrain3d::render_scene(t, None, &props, shadow, &opts)
    };
    let (a, sa) = mk(Some(&blob));
    assert_eq!(sa.shadow_quads, 1024, "{sa:?}");
    let (b, sb) = mk(None);
    assert_eq!(sb.shadow_quads, 0);
    assert_ne!(a.rgba, b.rgba, "影层开关图完全相同");
    let (c, _) = mk(Some(&blob));
    assert_eq!(a.rgba, c.rgba, "同参数两次出图不同——非确定");
}

/// R4.5 距离雾（真语料·强制档）：DotA 自身 fog_type=0（竞技图不开雾），
/// 用 API 强制开线性雾验证全链——远景必须被拉向雾色、且逐位确定
#[test]
fn dota_forced_fog_pulls_far_terrain_to_fog_color() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let t = &map.terrain;
    let fog = w3render::model::Fog {
        color: w3render::Rgba::rgb(160, 40, 40),
        style: w3render::model::FogStyle::Linear,
        start: 0.0,
        end: 12000.0,
        density: 0.0,
    };
    let mk = |fog: Option<w3render::model::Fog>| {
        let opts = w3render::terrain3d::Options {
            width: 256,
            height: 256,
            fog,
            ..w3render::terrain3d::Options::default()
        };
        w3render::terrain3d::render(t, None, &opts)
    };
    let (a, _) = mk(Some(fog));
    let (b, _) = mk(None);
    assert_ne!(a.rgba, b.rgba);
    let (c, _) = mk(Some(fog));
    assert_eq!(a.rgba, c.rgba, "同参数两次出图不同——非确定");
    // 默认（DotA 的 w3i）确实不开雾：地图设置下应等于关
    let opts = w3render::terrain3d::Options {
        width: 256,
        height: 256,
        ..Default::default()
    };
    let (d, _) = w3render::terrain3d::render(t, None, &opts);
    assert_eq!(b.rgba, d.rgba, "默认档混进了雾——w3i 的 fog_type=0 没被尊重");
}

/// R4.6 水面真贴图（真语料）：帧数、染色与"确实铺上了"
///
/// 这条钉三件事：① `Water.slk` 的行能被 tileset 找到（`C` → `CSha`）；
/// ② 45 帧全在归档里、能解码；③ 铺图之后水面**不再是纯色**——程序配色是
/// 每档一个常数，一旦哪层 UV 或批次接错，水面会退回纯色而"看着也像水"。
#[test]
fn dota_water_uses_the_real_frame_sequence() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let game = Path::new(GAME);
    let Ok(war3) = Archive::open(game.join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let fetch = |p: &str| war3.read_file(p).ok();
    let art = w3render::WaterArt::load(map.terrain.base_tileset, fetch)
        .expect("DotA 的 tileset 必须有水面行");
    assert_eq!(art.id(), "CSha", "DotA 的 base_tileset 是 C（费伍德）");
    assert_eq!(art.frame_count(), 45, "Water.slk 的 numTex");
    assert!(
        (art.loop_ms() - 3750.0).abs() < 1.0,
        "45 帧 / 15 fps = 3.75 s"
    );
    assert!(art.from_table(), "帧源应来自 Water.slk 的 texFile 列");

    // 帧源必须是**表里写的那一族**：第 0 帧逐字节等于通用 `Water00.blp`。
    // `C_Water00.blp` 也在归档里（同在 ReplaceableTextures\Water\），但 13 行
    // 的 `texFile` 一行都没指向它——R4.6 曾按 tileset 名去猜，猜的正是它
    let raw = war3
        .read_file(r"ReplaceableTextures\Water\Water00.blp")
        .expect("通用帧 0 应该在归档里")
        .to_vec();
    let want = w3formats::blp::Blp::parse(&raw)
        .expect("BLP1")
        .decode(0)
        .expect("解码第 0 张");
    assert_eq!(
        art.frame_at(0.0).rgba,
        want.rgba,
        "用的是 {}/0 号帧，不是表里指的通用帧",
        art.id()
    );

    let t = &map.terrain;
    let opts = |water: Option<w3render::WaterArt>| w3render::terrain3d::Options {
        width: 256,
        height: 256,
        water,
        ..w3render::terrain3d::Options::default()
    };
    let (with, st) = w3render::terrain3d::render(t, None, &opts(Some(art.clone())));
    assert!(st.water_tiles > 800, "水格只有 {}", st.water_tiles);
    assert_eq!(st.water_frames, 45);
    let (without, st2) = w3render::terrain3d::render(t, None, &opts(None));
    assert_eq!(st2.water_frames, 0, "没给美术就不该声称有帧");
    assert_ne!(with.rgba, without.rgba, "水面贴图没生效");

    // 同一帧换个时刻必须换帧（帧号走地图钟，不走墙钟）
    let opts_at = |ms: f32| w3render::terrain3d::Options {
        width: 256,
        height: 256,
        water: Some(art.clone()),
        time_ms: ms,
        ..w3render::terrain3d::Options::default()
    };
    let (f0, s0) = w3render::terrain3d::render(t, None, &opts_at(0.0));
    let (f1, s1) = w3render::terrain3d::render(t, None, &opts_at(200.0));
    assert_ne!(s0.water_frame, s1.water_frame, "200 ms 后应当换帧");
    assert_ne!(f0.rgba, f1.rgba, "换了帧号但画面没变");
    let (again, _) = w3render::terrain3d::render(t, None, &opts_at(200.0));
    assert_eq!(f1.rgba, again.rgba, "同一时刻两次出图必须逐像素相同");
}

/// R5.3 岸浪（真语料）：三个模型装得上、浪只在水陆交界、画得出粒子
///
/// 钉四件事：① `Water.slk` 的 `shoreDir`/`shoreSFile` 三列能落到归档里真实的
/// 三个 MDX（`{dir}\{name}\{name}{i}.mdx`，`Var=1` 只有 `…0.mdx`）；
/// ② 它们**零网格**——这条是 R5.2 粒子链路的消费证据，如果哪天有人"修"回
/// 只画网格，这里会立刻掉到 0 粒子；③ 每一段都贴着水（取该点周围 3×3
/// 角点里至少一个是水）；④ 开浪与否画面不同、同刻两次逐像素相同。
#[test]
fn dota_shoreline_waves_sit_on_the_water_edge() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let game = Path::new(GAME);
    let Ok(war3) = Archive::open(game.join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let fetch = |p: &str| war3.read_file(p).ok();
    let t = &map.terrain;
    let art = w3render::shore::ShoreArt::load(t.base_tileset, t, fetch)
        .expect("DotA 的 tileset 必须有岸浪行");

    assert_eq!(art.id(), "CSha");
    assert_eq!(art.model_count(), 3, "直线/内角/外角三种都该在归档里");
    assert_eq!(art.uncovered(), 0, "有段没模型画");

    // 序列折时：模型只有 `Stand 2`（3633..5933）/`Stand 3`，0 时刻没有帧。
    // 地图钟必须被折进序列，否则可见性轨道被夹到 0、浪整段消失
    let folded = art.time_at(w3render::shore::ShoreKind::Straight, 1200.0);
    assert!(
        (3600.0..6000.0).contains(&folded),
        "地图钟 1200 ms 应折进 Stand 2 区间，实际 {folded}"
    );
    assert!((art.time_at(w3render::shore::ShoreKind::Straight, 1200.0) - folded).abs() < 1e-6);

    // 三个模型确实零网格（纯粒子）——这是「浪不是贴图条带」的证据
    for kind in w3render::shore::ShoreKind::ALL {
        let m = art.model(kind).expect("三种浪型都装了");
        assert_eq!(m.mdx.geosets.len(), 0, "{:?} 竟然有网格", kind);
        assert!(!m.mdx.particles.is_empty(), "{:?} 连粒子都没有", kind);
        assert!(
            m.textures.iter().any(|x| x.is_some()),
            "{:?} 一张贴图都没解出来",
            kind
        );
    }

    let segs = art.segments();
    eprintln!("岸浪段数 = {}", segs.len());
    let count = |k| segs.iter().filter(|s| s.kind == k).count();
    eprintln!(
        "  直线 {} / 内角 {} / 外角 {}",
        count(w3render::shore::ShoreKind::Straight),
        count(w3render::shore::ShoreKind::Inside),
        count(w3render::shore::ShoreKind::Outside)
    );
    assert!(segs.len() > 200, "只有 {} 段，明显没摆满", segs.len());
    assert!(count(w3render::shore::ShoreKind::Straight) > 100);
    assert!(count(w3render::shore::ShoreKind::Inside) > 0);
    assert!(count(w3render::shore::ShoreKind::Outside) > 0);

    // 每段都贴着水：落点所在地块的 3×3 角点里至少有一个是水
    let mut dry = 0usize;
    for s in segs {
        let (c, r) = t.grid_at(s.at[0], s.at[1]);
        let mut wet = false;
        for rr in r.saturating_sub(1)..=(r + 1).min(t.height - 1) {
            for cc in c.saturating_sub(1)..=(c + 1).min(t.width - 1) {
                if t.cell(cc, rr).is_water() {
                    wet = true;
                }
            }
        }
        if !wet {
            dry += 1;
        }
    }
    assert_eq!(dry, 0, "{dry} 段落在陆地深处");

    // 出图：粒子必须真的进了画面
    let base = |shore| w3render::terrain3d::Options {
        width: 384,
        height: 384,
        shore,
        time_ms: 1200.0,
        ..w3render::terrain3d::Options::default()
    };
    let (with, st) = w3render::terrain3d::render(t, None, &base(Some(art.clone())));
    assert_eq!(st.shore_segments, segs.len(), "统计漏段");
    assert_eq!(st.shore_uncovered, 0);
    assert!(
        st.shore_particles > 500,
        "只画出 {} 个粒子面片",
        st.shore_particles
    );
    let (without, st0) = w3render::terrain3d::render(t, None, &base(None));
    assert_eq!(st0.shore_segments, 0);
    assert_ne!(with.rgba, without.rgba, "开了浪画面没变");

    let (again, _) = w3render::terrain3d::render(t, None, &base(Some(art)));
    assert_eq!(with.rgba, again.rgba, "同一时刻两次出图必须逐像素相同");
}

/// R5.4 水色（真语料）：`Water.slk` 的四色读全了，地图染色按 BGRA 乘进去
///
/// 钉四件事：① 四色确实来自表的十六列（浅水 alpha 10/255、深水 250/255，
/// 中间 219 —— 若哪天退回"只读 `_A`"，前两条还会过、而第三条 RGB 断言会掉）；
/// ② DotA 的 `flags` bit16 置位且染色是纯蓝（BGRA 读法）；③ 染色是**乘**，
/// alpha 不动；④ 出图上染色版比不染色版更蓝（B−R 更大）。
#[test]
fn dota_water_color_comes_from_the_table_and_the_map_tint() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：无 DotA 语料");
        return;
    };
    let game = Path::new(GAME);
    let Ok(war3) = Archive::open(game.join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    let art = w3render::WaterArt::load(map.terrain.base_tileset, |p| war3.read_file(p).ok())
        .expect("DotA 的 tileset 必须有水面行");

    // ① 四色来自表的 Smin/Smax/Dmin/Dmax × RGBA 十六列
    let c = art.colors();
    let f = |v: f32| v * 255.0;
    assert!(
        (f(c[0][3]) - 10.0).abs() < 0.5,
        "浅·近 alpha 应是 10，实际 {}",
        f(c[0][3])
    );
    assert!(
        (f(c[1][3]) - 219.0).abs() < 0.5,
        "浅·远 alpha 应是 219，实际 {}",
        f(c[1][3])
    );
    assert!(
        (f(c[3][3]) - 250.0).abs() < 0.5,
        "深·远 alpha 应是 250，实际 {}",
        f(c[3][3])
    );
    // RGB 也得读出来——CSha 的四色 R=200/200/200/255、G=B=255
    assert!((f(c[0][0]) - 200.0).abs() < 0.5, "Smin_R 应是 200");
    assert!((f(c[3][0]) - 255.0).abs() < 0.5, "Dmax_R 应是 255");
    assert!((f(c[0][1]) - 255.0).abs() < 0.5, "Smin_G 应是 255");
    assert!((f(c[0][2]) - 255.0).abs() < 0.5, "Smin_B 应是 255");

    // ② 染色开关与字节序
    assert!(map.info.water_tinting(), "DotA 的 flags bit16 应为 1");
    assert_eq!(
        map.info.water_rgba,
        [255, 0, 0, 255],
        "w3i 里这 4 字节按 BGRA 存"
    );
    let tint = map.info.water_tint_rgba();
    assert_eq!(tint, [0.0, 0.0, 1.0, 1.0], "BGRA [255,0,0] 是纯蓝");

    // ③ 乘：RGB 变蓝，alpha 一动不动
    let tinted = art.clone().with_tint(tint);
    let tc = tinted.colors();
    for i in 0..4 {
        assert!(
            tc[i][0].abs() < 1e-6 && tc[i][1].abs() < 1e-6,
            "第 {i} 色 R/G 应被清零"
        );
        assert!((tc[i][2] - 1.0).abs() < 1e-6, "第 {i} 色 B 应保留");
        assert!(
            (tc[i][3] - c[i][3]).abs() < 1e-6,
            "第 {i} 色的 alpha 不该被染色改动"
        );
    }

    // ④ 出图：染色版更蓝
    let opts = |water| w3render::terrain3d::Options {
        width: 256,
        height: 256,
        time_ms: 1200.0,
        water,
        ..w3render::terrain3d::Options::default()
    };
    let t = &map.terrain;
    let (plain, _) = w3render::terrain3d::render(t, None, &opts(Some(art.clone())));
    let (blue, _) = w3render::terrain3d::render(t, None, &opts(Some(tinted.clone())));
    assert_ne!(plain.rgba, blue.rgba, "染色没进画面");
    let blueness = |img: &w3render::Raster| -> i64 {
        img.rgba.chunks(4).map(|p| p[2] as i64 - p[0] as i64).sum()
    };
    assert!(
        blueness(&blue) > blueness(&plain) + 100_000,
        "染色后 B−R 只涨了 {}（{} → {}），不像纯蓝乘子",
        blueness(&blue) - blueness(&plain),
        blueness(&plain),
        blueness(&blue)
    );
    // 同刻两次逐像素相同（水色不能引入非确定性）
    let (again, _) = w3render::terrain3d::render(t, None, &opts(Some(tinted)));
    assert_eq!(blue.rgba, again.rgba, "同一时刻两次出图必须逐像素相同");
}

/// R5.5：远景的贴图噪点由 mip 压下去，近景一字不改
///
/// 判据不看某几个像素，看**相邻像素差的均值**——这就是"满屏噪点"这个词的
/// 量化形态。全图取景（1024² 铺 128×128 个地块）时一个地块只落 8 个像素，
/// 而图集里每块地表贴图是 64×64，采样率只剩 1/8；mip 开起来应该明显变平。
#[test]
fn dota_mip_cuts_far_view_noise_and_spares_close_ups() {
    let Some((map, _arc)) = open_map() else {
        eprintln!("跳过：缺 DotA 语料");
        return;
    };
    let dir = Path::new(GAME);
    if !dir.join("War3.mpq").exists() {
        eprintln!("跳过：无安装目录");
        return;
    }
    let mut arcs = Vec::new();
    for f in ["War3.mpq", "War3x.mpq", "War3xLocal.mpq"] {
        if let Ok(a) = Archive::open(dir.join(f)) {
            arcs.push(a);
        }
    }
    let t = &map.terrain;
    let art = w3render::TileArt::load(&t.ground_tilesets, |path| {
        arcs.iter().rev().find_map(|x| x.read_file(path).ok())
    });

    // 相邻像素差（只看两边都不是背景的像素对）
    let noise = |img: &w3render::Raster, bg: w3render::Rgba| -> f64 {
        let mut acc = 0u64;
        let mut n = 0u64;
        for y in 0..img.height {
            for x in 0..img.width - 1 {
                let a = img.pixel(x, y);
                let b = img.pixel(x + 1, y);
                if a == bg || b == bg {
                    continue;
                }
                acc += (a.r as i32 - b.r as i32).unsigned_abs() as u64
                    + (a.g as i32 - b.g as i32).unsigned_abs() as u64
                    + (a.b as i32 - b.b as i32).unsigned_abs() as u64;
                n += 1;
            }
        }
        if n == 0 {
            0.0
        } else {
            acc as f64 / n as f64
        }
    };

    let far = |mip: bool| {
        let opts = Options {
            width: 1024,
            height: 1024,
            yaw_deg: 90.0,
            pitch_deg: 89.0,
            mip,
            ..Default::default()
        };
        w3render::terrain3d::render(t, Some(&art), &opts)
    };
    let (on, _) = far(true);
    let (off, _) = far(false);
    assert_ne!(on.rgba, off.rgba, "开关 mip 出图完全一样——mip 没进光栅器");
    let bg = w3render::terrain3d::Options::default().background;
    let (n_on, n_off) = (noise(&on, bg), noise(&off, bg));
    eprintln!(
        "mip 噪点：开 {n_on:.3} / 关 {n_off:.3}（降 {:.0}%）",
        (1.0 - n_on / n_off) * 100.0
    );
    assert!(
        n_on * 1.3 < n_off,
        "全图取景下 mip 没把噪点压下去：开 {n_on:.3} / 关 {n_off:.3}"
    );

    // 近景（16 px/世界单位，一地铺 2048 像素，贴图被放大）：两级必须逐像素相同
    let close = |mip: bool| {
        let opts = Options {
            width: 512,
            height: 512,
            yaw_deg: 90.0,
            pitch_deg: 89.0,
            scale: 16.0,
            center: Some([2048.0, 2048.0]),
            mip,
            ..Default::default()
        };
        w3render::terrain3d::render(t, Some(&art), &opts)
    };
    let (c_on, _) = close(true);
    let (c_off, _) = close(false);
    assert_eq!(
        c_on.rgba, c_off.rgba,
        "放大取景（贴图被放大）时 mip 不该改变画面"
    );

    // 同参数两次逐像素相同（mip 选择不许带非确定性）
    let (again, _) = far(true);
    assert_eq!(on.rgba, again.rgba, "同一参数两次出图必须逐像素相同");
}
