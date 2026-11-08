//! `w3cli render` / `w3cli watch` —— 无头出帧与实时观战。
//!
//! render 不经网络直连 Match 验证视图可画；watch 走真 TCP 并开窗口
//! （bevy 特性）。客户端组装层在 `w3game`，这里只剩无头出帧本体与
//! CLI 侧胶水（美术装载 + 参数转发）。

use std::path::Path;

use w3mpq::VirtualFileSystem as _;

use crate::art::load_unit_art;
use crate::png::write_png;

/// 无头渲染：跑一局，按 tick 出 PNG 帧。
///
/// 这条路径刻意**不经过网络**（直接 Match → drain → ClientView），
/// 它验证的是"过滤后的视图能不能画成正确的画面"，与传输层解耦；
/// 传输层另有真 TCP 端到端测试。要联机看画面请用 `w3cli watch`（需 bevy 特性）。
pub(crate) fn run(
    ticks_max: u32,
    every: u32,
    out: &Path,
    player: u8,
    viewport: [u32; 2],
    scale: Option<f32>,
    art_dir: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::Instant;
    use w3server::{bots, Match};

    let every = every.max(1);
    let started = Instant::now();
    let mut m = Match::new_3v3();
    let hero = m
        .slot_of(player)
        .ok_or_else(|| format!("玩家 {player} 没有槽位（0..=5）"))?
        .hero;

    // Match::new_3v3 固定用单路 3v3 竞技场；客户端壳内置同一份几何
    // （协议尚无地图下发，两份几何靠 w3game::terrain 的锚点测试锁同步）
    let terrain = w3game::single_lane_3v3();
    let viewport = [viewport[0] as f32, viewport[1] as f32];
    let mut r = w3render::Renderer::new(&terrain, viewport, w3render::BakeOptions::default());
    r.hero = Some(hero);
    r.me = Some(player);
    if let Some(s) = scale {
        r.camera.scale = s.clamp(w3render::Camera::MIN_SCALE, w3render::Camera::MAX_SCALE);
    }
    if let Some(dir) = art_dir {
        for (kind, team, tex) in load_unit_art(dir)? {
            r.set_art(kind, team, tex);
        }
    }
    // 开局先对准英雄出生点，否则第一帧是整图缩略图，看不出发生了什么
    if let Some(e) = m.world().entities.iter().find(|e| e.id == hero) {
        r.snap_to([e.x, e.y]);
    }
    for p in 0..6u8 {
        m.drain(p); // 丢弃 Welcome
    }

    let mut view = w3proto::ClientView::new();
    view.apply(&w3proto::ServerMsg::Welcome {
        player,
        tick_rate: w3proto::TICK_RATE_HZ,
        hero,
        spectator: false,
        map_hash: 0,
    });

    std::fs::create_dir_all(out)?;
    let dt = 1.0 / w3proto::TICK_RATE_HZ as f32;
    let mut frames = 0usize;
    let mut ticks = 0u32;
    let mut worst_entities = 0usize;
    while m.world().winner.is_none() && ticks < ticks_max {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        ticks += 1;
        for msg in m.drain(player) {
            view.apply(&msg);
        }
        let scene = r.update(&view, dt);
        worst_entities = worst_entities.max(scene.entities.len());
        if m.world().tick.is_multiple_of(every) {
            let img = w3render::Raster::render(&scene);
            let name = format!("frame_{:04}.png", m.world().tick / every);
            write_png(&out.join(name), img.width, img.height, &img.rgba)?;
            frames += 1;
        }
    }

    let last = r.update(&view, dt);
    println!("无头渲染 : 玩家 {player}（英雄 {hero}），tick {ticks}");
    println!(
        "输出     : {} 帧 → {}（{}×{}）",
        frames,
        out.display(),
        viewport[0] as u32,
        viewport[1] as u32
    );
    println!(
        "视角     : 视野 {:.0}×{:.0} 世界单位，当前可见 {} 个实体（峰值 {}），视野外剔除 {}",
        last.camera.visible(viewport).width(),
        last.camera.visible(viewport).height(),
        last.entities.len(),
        worst_entities,
        last.culled
    );
    println!(
        "对局     : 胜者 {}，收到关键帧 {} / 增量 {} / 过期帧 {}",
        last.game_over
            .map_or_else(|| "无".to_string(), |w| format!("{w} 队")),
        view.keyframes,
        view.deltas,
        view.stale_frames
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}

/// 实时观战的 CLI 侧胶水：装载美术后交给 `w3game` 的窗口壳。
///
/// 线程边界（tokio 后台 / Bevy 主线程 / 两条 std::mpsc）在 w3game 与
/// w3render::app 里维护，这里不碰——CLI 只负责把 `--art` 目录变成贴图表。
#[cfg(feature = "window")]
pub(crate) fn watch_run(
    map_path: Option<&Path>,
    mut args: w3game::window::WatchArgs,
    art_dir: Option<&Path>,
    // 3D 单位层开关：默认开（274 翻档——已验收增益人人有）；--flat-units
    // 关。--art/--map 缺席时照旧自动降级 2D（美术是增益不是门槛）
    models: bool,
    // GPU 3D 地形档开关（W7）：默认开；--flat-terrain 关回平面 2D 档。
    // 装载失败同款只降级不阻断（watch_terrain3d::supply 整体 Err 时）
    terrain3d: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let art = match art_dir {
        Some(dir) => load_unit_art(dir)?,
        None => Vec::new(),
    };
    // HUD 图标探针（美术链）：--art（游戏安装目录）+ 地图归档进同一级联；
    // 未传 --art = None，HUD 技能/物品格回退 4CC 文本占位
    let icons = art_dir
        .map(|dir| crate::art::hud_icon_probe(dir, map_path))
        .transpose()?;
    // 瞄准形态探针（真人操作链）：同一级联判 targets 位；Item 查询经
    // 「物品首技能」解析（引擎 UnitUseItem 同径）。未传 --art = None →
    // QWER/1-6 布防全按点目标降级（服务端语义闸兜底）
    let cast_shapes = art_dir
        .map(|dir| cast_shape_probe(dir, map_path))
        .transpose()?;
    // AoE 范围探针（S6-W3 瞄准）：同一级联读 aare 面；缺席 = Point 形
    // 不画范围圈（准星光标照换——降级不阻断）
    let cast_ranges = art_dir
        .map(|dir| cast_range_probe(dir, map_path))
        .transpose()?;
    // 事件声探针（轨道⑨ A3c）：unitUI 绑定 × UnitAckSounds 表 × 级联抽取
    // × PCM 解码 + 记忆化缓存。表缺失/解析失败 = 恒 None 探针（静默降级，
    // 美术增益不是门槛）；真实播放要 w3game 的 audio 特性（窗口壳侧）
    let sound_probe = art_dir.map(|dir| crate::art::sound_probe(dir));
    // HUD 控制台背板 + 格子框（美术链）：HumanUITile04/human-transport-slot
    // 都在游戏目录 MPQ（无需地图）；背板缺 = None 回色块，框缺 = 无框降级
    let console = art_dir.and_then(crate::art::console::console_skin);
    if console.is_some() {
        println!("控制台   : 真图背板已装载（HumanUITile04 石檐+火光条带）");
    }
    // 单位名字探针（227 余量②/S4）：GameData names 侧表（183 刀）——
    // serve 组装同款三行（open + overlay_map + unit_catalog）；装载失败
    // = None → hover 回退 4CC 码（美术增益不是门槛）
    let names = match (art_dir, map_path) {
        (Some(dir), Some(map)) => match name_probe(dir, map) {
            Ok(p) => {
                println!("名字     : 单位名悬浮已装载（hover 显示名字）");
                Some(p)
            }
            Err(e) => {
                eprintln!("名字     : 名册装载失败，hover 回退 4CC 码：{e}");
                None
            }
        },
        _ => None,
    };
    // 物品文本探针（270 消费半边）：与名册同源级联（GameData + 图内 overlay）
    let items = match (art_dir, map_path) {
        (Some(dir), Some(map)) => match item_text_probe(dir, map) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("物品文本装载失败，物品格 hover 回退 4CC：{e}");
                None
            }
        },
        _ => None,
    };
    let mut loading = None;
    args.map = map_path
        .map(|path| -> Result<_, Box<dyn std::error::Error>> {
            let archive = w3mpq::Archive::open(path)?;
            let (map, _) = w3map::Map::load(&archive)?;
            // 装载屏（w3i 五字段首渲染）：TRIGSTR 解析与贴图解码都在宿主
            // 完成——w3render 只收成品（不依赖 w3map/w3mpq 的分层约束）
            loading = loading_screen(&archive, &map.info, &map.strings);
            Ok((w3proto::map_fingerprint(&std::fs::read(path)?), map.terrain))
        })
        .transpose()?;
    // R7 真贴图预烘焙：--art+--map 双全时成品直传 w3game（缺席 None →
    // 内置烘焙回退）。装载失败只降级不阻断（美术是增益不是门槛——
    // open_cascade 无 MPQ / 图打不开属用法或环境问题，窗口照开）
    args.terrain_image = match (map_path, art_dir) {
        (Some(map), Some(dir)) => match w3cli::watch_terrain::bake_watch_terrain(map, dir) {
            Ok(wt) => {
                println!(
                    "地形贴图 : {}/{} 地块有图（缺图槽回退程序配色）",
                    wt.tile_hits, wt.tile_total
                );
                Some(wt.image)
            }
            Err(e) => {
                eprintln!("地形贴图装载失败，回退程序配色：{e}");
                None
            }
        },
        _ => None,
    };
    // R3 单位 3D 模型供给：--models 且 --art+--map 双全时装载（kind 档种子
    // 开窗即装 + rawcode 首见惰性装载）。失败只降级不阻断——单位退 2D
    let model_supply = match (models, map_path, art_dir) {
        (true, Some(map), Some(dir)) => {
            let tileset = args
                .map
                .as_ref()
                .map(|(_, t)| t.base_tileset)
                .unwrap_or(b'A');
            match w3cli::watch_models::supply(dir, map, tileset) {
                Ok(s) => Some(s),
                Err(e) => {
                    eprintln!("单位模型装载失败，单位退 2D：{e}");
                    None
                }
            }
        }
        _ => None,
    };
    // GPU 3D 地形供给（W7 / ADR-0016）：--art+--map 双全且未 --flat-terrain
    // 时装载全链（地表/水面/岸浪/装饰物/崖面/雾）。失败只降级不阻断——
    // 窗口照开走平面 2D 档（美术是增益不是门槛）
    args.terrain3d = match (terrain3d, map_path, art_dir) {
        (true, Some(map), Some(dir)) => {
            match w3cli::watch_terrain3d::supply(dir, map) {
                Ok(s) => Some(s),
                Err(e) => {
                    eprintln!("GPU 地形装载失败，回退平面 2D 档：{e}");
                    None
                }
            }
        }
        _ => None,
    };
    w3game::window::run_watch(
        args,
        art,
        icons,
        cast_shapes,
        cast_ranges,
        loading,
        sound_probe,
        console,
        names,
        model_supply,
        items,
    )
}

/// 单位名字探针（227 余量②）：GameData names 侧表快照进闭包——
/// serve 组装同款三行；图内段整表替换后 DotA 英雄/单位为英文名（可显），
/// 中文安装底表名经 ASCII 前缀过滤回退 4CC（w3render 侧处理）。
#[cfg(feature = "window")]
fn name_probe(
    game_dir: &Path,
    map_path: &Path,
) -> Result<w3render::app::NameProbe, Box<dyn std::error::Error>> {
    let mut gd = w3objdata::GameData::open(game_dir)?;
    let arc = w3mpq::Archive::open(map_path)?;
    let (map_data, _) = w3map::Map::load(&arc)?;
    gd.overlay_map(arc);
    let catalog = gd.unit_catalog(map_data.objects.units.as_ref())?;
    println!(
        "名册     : {} 个单位名（图内覆盖生效版）",
        catalog.names.len()
    );
    Ok(std::sync::Arc::new(move |rc| {
        catalog.names.get(&rc.to_be_bytes()).cloned()
    }))
}

/// 物品文本探针（270 消费半边）：`item_strings` 侧表快照（264 数据面；
/// 级联最新归档胜——图内 1025 段整表替换生效版）。name/description 两键
/// ——DotA 键迁移定案：悬停文本在 `Description=`（Tip/Ubertip 置空）
#[cfg(feature = "window")]
fn item_text_probe(
    game_dir: &Path,
    map_path: &Path,
) -> Result<w3render::app::ItemTextProbe, Box<dyn std::error::Error>> {
    let mut gd = w3objdata::GameData::open(game_dir)?;
    let arc = w3mpq::Archive::open(map_path)?;
    gd.overlay_map(arc);
    let strings = gd.item_strings();
    println!("物品文本 : {} 段（图内覆盖生效版）", strings.sections());
    Ok(std::sync::Arc::new(move |code| {
        let id = code.to_be_bytes();
        let name = strings.name(id)?.to_string();
        let description = strings.description(id).unwrap_or_default().to_string();
        Some(w3render::app::ItemTip { name, description })
    }))
}

/// 装载屏（w3i 五字段首渲染）：三文本过 TRIGSTR 解析；`id == -1` 的自定义
/// 装载屏从模型提取图块。预置 id（`>= 0`）本阶段无贴图映射表，落纯文本。
/// 全空（无图且三文本空）返回 None——不起覆盖层，保持老行为。
#[allow(dead_code)] // window 特性门后的 watch_run 是唯一消费者（cast_shape_probe 同款记档）
fn loading_screen(
    arc: &w3mpq::Archive,
    info: &w3formats::w3i::MapInfo,
    wts: &w3formats::wts::StringTable,
) -> Option<w3render::LoadingScreen> {
    let mut screen = w3render::LoadingScreen {
        title: wts.resolve(&info.loading_screen_title),
        subtitle: wts.resolve(&info.loading_screen_subtitle),
        text: wts.resolve(&info.loading_screen_text),
        images: Vec::new(),
    };
    if info.loading_screen_id == -1 && !info.loading_screen_path.is_empty() {
        screen.images = loading_images(arc, &info.loading_screen_path);
    }
    if screen.images.is_empty()
        && screen.title.is_empty()
        && screen.subtitle.is_empty()
        && screen.text.is_empty()
    {
        return None;
    }
    Some(screen)
}

/// 从装载屏 MDX 提取图块：装载屏模型是 1~4 个全屏 quad，顶点即屏幕坐标
/// ——但**画布域不一定是 [0,1]²**（DotA v6.83d 实测 x[0,0.8]×y[0,0.6]，
/// 4:3），先取全部顶点的全局域再线性归一到屏幕 [0,1]²。不走完整模型
/// 管线。贴图按扩展名分发 BLP/TGA 解码；单块失败跳过，归档读不到模型
/// 返回空（渲染侧落纯文本）。
#[allow(dead_code)] // 同上
fn loading_images(arc: &w3mpq::Archive, mdx_path: &str) -> Vec<w3render::LoadingImage> {
    let Ok(bytes) = arc.read_file(mdx_path) else {
        return Vec::new();
    };
    let Ok(mdx) = w3assets::mdx::Mdx::parse(&bytes) else {
        return Vec::new();
    };
    // 第一遍：全局画布域（所有 geoset 顶点的 min/max）
    let (mut gx0, mut gy0, mut gx1, mut gy1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for g in &mdx.geosets {
        for v in &g.vertices {
            gx0 = gx0.min(v[0]);
            gy0 = gy0.min(v[1]);
            gx1 = gx1.max(v[0]);
            gy1 = gy1.max(v[1]);
        }
    }
    if gx1 <= gx0 || gy1 <= gy0 {
        return Vec::new();
    }
    let nx = |x: f32| ((x - gx0) / (gx1 - gx0)).clamp(0.0, 1.0);
    let ny = |y: f32| ((y - gy0) / (gy1 - gy0)).clamp(0.0, 1.0);
    let mut out = Vec::new();
    for g in &mdx.geosets {
        let Some(mat) = mdx.materials.get(g.material_id as usize) else {
            continue;
        };
        let Some(layer) = mat.layers.first() else {
            continue;
        };
        if layer.texture_id < 0 {
            continue;
        }
        let Some(tex) = mdx.textures.get(layer.texture_id as usize) else {
            continue;
        };
        // 装载屏用不到队伍色/悬崖等替换贴图——那是单位模型的域
        if tex.is_replaceable() || tex.path.is_empty() {
            continue;
        }
        let path = tex.path.replace('/', "\\");
        let Ok(raw) = arc.read_file(&path) else {
            continue;
        };
        let Some(texture) = decode_texture(&path, &raw) else {
            continue;
        };
        // 第二遍：本 quad 顶点范围 → 归一化屏幕矩形
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for v in &g.vertices {
            x0 = x0.min(v[0]);
            y0 = y0.min(v[1]);
            x1 = x1.max(v[0]);
            y1 = y1.max(v[1]);
        }
        let rect = [nx(x0), ny(y0), nx(x1), ny(y1)];
        if rect[2] <= rect[0] || rect[3] <= rect[1] {
            continue;
        }
        out.push(w3render::LoadingImage { texture, rect });
    }
    out
}

/// BLP / TGA 按扩展名分发（装载屏两种都实测过：BLP 常见、DotA 用 TGA）。
/// 其他格式返回 None（跳过该图块，不阻断）。
#[allow(dead_code)] // 同上
fn decode_texture(path: &str, raw: &[u8]) -> Option<w3formats::blp::Texture> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".blp") {
        Some(w3formats::blp::Blp::parse(raw).ok()?.decode(0).ok()?)
    } else if lower.ends_with(".tga") {
        w3formats::tga::parse(raw).ok()
    } else {
        None
    }
}

/// 瞄准形态探针（真人操作链）：技能/物品 4CC → `CastShape`。判据 =
/// objdata targets 位（空 = 点/无目标合并形、非空 = 单位目标）；级联与
/// 图标探针同构（安装 + 图内改表覆盖）。放 render.rs 而非 art.rs——后者
/// 是美术线在途文件面，不互踩
#[allow(dead_code)] // window 特性门后的 watch_run 是唯一消费者（hud_icon_probe 同款记档）
fn cast_shape_probe(
    game_dir: &Path,
    map_path: Option<&Path>,
) -> Result<w3render::input::CastShapeProbe, Box<dyn std::error::Error>> {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use w3render::input::{CastQuery, CastShape};

    let mut game = w3objdata::GameData::open(game_dir)?;
    let mut tables = w3map::ObjectTables::default();
    if let Some(p) = map_path {
        let arc = w3mpq::Archive::open(p)?;
        let (map_data, _) = w3map::Map::load(&arc)?;
        tables = map_data.objects;
        game.overlay_map(arc);
    }
    let abilities = game.ability_catalog(tables.abilities.as_ref())?;
    let items = game.item_catalog(tables.items.as_ref())?;
    // targets 面的快照（判据只读 level 1——布防只分形不分级）
    let mut ability_shape: BTreeMap<[u8; 4], CastShape> = BTreeMap::new();
    for (k, a) in &abilities.abilities {
        let shape = if a.targets(1).is_empty() {
            CastShape::Point
        } else {
            CastShape::Unit
        };
        ability_shape.insert(*k, shape);
    }
    let mut item_shape: BTreeMap<[u8; 4], CastShape> = BTreeMap::new();
    for (k, i) in &items.items {
        // 物品首技能（与引擎 UnitUseItem 同径：多技能取首个）
        let shape = i
            .ability_ids
            .first()
            .and_then(|a| ability_shape.get(a))
            .copied();
        if let Some(shape) = shape {
            item_shape.insert(*k, shape);
        }
    }
    Ok(Arc::new(move |q| match q {
        CastQuery::Ability(code) => ability_shape.get(&code.to_be_bytes()).copied(),
        CastQuery::Item(code) => item_shape.get(&code.to_be_bytes()).copied(),
    }))
}

/// AoE 范围探针（S6-W3 瞄准）：`(查询 4CC, 等级)` → 作用范围世界单位
/// （objdata aare→Area1..4）。级联与 [`cast_shape_probe`] 同构；物品经
/// 「首技能」解析（UnitUseItem 同径），物品级恒 1。缺席/零/负 = None
/// （窗口侧降级不画圈）。
#[allow(dead_code)] // window 特性门后的 watch_run 是唯一消费者（同款记档）
fn cast_range_probe(
    game_dir: &Path,
    map_path: Option<&Path>,
) -> Result<w3render::input::CastRangeProbe, Box<dyn std::error::Error>> {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use w3render::input::CastQuery;

    let mut game = w3objdata::GameData::open(game_dir)?;
    let mut tables = w3map::ObjectTables::default();
    if let Some(p) = map_path {
        let arc = w3mpq::Archive::open(p)?;
        let (map_data, _) = w3map::Map::load(&arc)?;
        tables = map_data.objects;
        game.overlay_map(arc);
    }
    let abilities = game.ability_catalog(tables.abilities.as_ref())?;
    let items = game.item_catalog(tables.items.as_ref())?;
    // 逐级范围快照（Area1..4；判据取值在查询侧按 level 下标）
    let mut ability_area: BTreeMap<[u8; 4], Vec<Option<f32>>> = BTreeMap::new();
    for (k, a) in &abilities.abilities {
        ability_area.insert(*k, a.areas.to_vec());
    }
    let mut item_area: BTreeMap<[u8; 4], Vec<Option<f32>>> = BTreeMap::new();
    for (k, i) in &items.items {
        if let Some(a) = i.ability_ids.first().and_then(|a| ability_area.get(a)) {
            item_area.insert(*k, a.clone());
        }
    }
    let area_at = |levels: &Vec<Option<f32>>, level: u8| -> Option<f32> {
        let i = usize::from(level.max(1)).checked_sub(1)?;
        levels.get(i).copied().flatten().filter(|r| *r > 0.0)
    };
    Ok(Arc::new(move |q, level| match q {
        CastQuery::Ability(code) => ability_area
            .get(&code.to_be_bytes())
            .and_then(|v| area_at(v, level)),
        CastQuery::Item(code) => item_area
            .get(&code.to_be_bytes())
            .and_then(|v| area_at(v, level)),
    }))
}

#[cfg(all(test, feature = "window"))]
mod name_tests {
    use super::*;

    /// 真档物品文本锁（270 消费半边）：基表经典物品回真名（英文安装），
    /// 图内 1025 段整表替换生效版（264 定案）——DotA 自定义 I0XX 命中、
    /// 悬停文本走 Description 键迁移。缺语料跳过（corpus 规约）
    #[test]
    fn item_text_probe_resolves_real_strings() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let game = base.join("../../testdata/WarcraftIIIFrozenThrone");
        let map = base.join("../../testdata/DotA v6.83d.w3x");
        if !game.is_dir() || !map.is_file() {
            eprintln!("skip: 语料缺席");
            return;
        }
        let probe = item_text_probe(&game, &map).expect("物品文本装载");
        // 生效表 = 图内 1025 段**整表替换**（264 定案——基表段只留图内那
        // 28 段，基表经典物品如实缺席）：锚 DotA 自定义物品 I007（Manta）
        let manta = probe(i32::from_be_bytes(*b"I007")).expect("I007 图内段命中");
        assert!(
            manta.name.contains("Illusion"),
            "Manta 名锚：{}",
            manta.name
        );
        assert!(!manta.description.is_empty(), "Manta 说明非空（键迁移面）");
        // 查无 rawcode：如实 None（hover 回退 4CC 的语义在渲染侧）
        assert!(probe(i32::from_be_bytes(*b"ZZZZ")).is_none());
    }

    /// 真档名册锁（227 余量②）：探针对经典单位回真名（英文安装语料），
    /// DotA 图内覆盖生效版含自定义单位名。缺语料跳过（corpus 规约）。
    #[test]
    fn name_probe_resolves_real_catalog() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let game = base.join("../../testdata/WarcraftIIIFrozenThrone");
        let map = base.join("../../testdata/DotA v6.83d.w3x");
        if !game.is_dir() || !map.is_file() {
            eprintln!("skip: 语料缺席");
            return;
        }
        let probe = name_probe(&game, &map).expect("名册装载");
        // 基表经典单位（英文安装——ASCII 可显）
        assert_eq!(
            probe(u32::from_be_bytes(*b"hfoo")).as_deref(),
            Some("Footman")
        );
        // 图内覆盖生效版应含 DotA 自定义单位段（数百级），锚一个不在基表的
        // 酒馆英雄码族存在性：E002（221 刀语料锚，Revenant 系）
        let named = probe(u32::from_be_bytes(*b"E002"));
        assert!(named.is_some(), "DotA 图内段 E002 应有名");
        // 查无码：如实 None（渲染侧回退 4CC）
        assert!(probe(u32::from_be_bytes(*b"ZZZZ")).is_none());
    }
}
