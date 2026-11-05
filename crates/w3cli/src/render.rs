//! `w3cli render` / `w3cli watch` —— 无头出帧与实时观战。
//!
//! render 不经网络直连 Match 验证视图可画；watch 走真 TCP 并开窗口
//! （bevy 特性）。客户端组装层在 `w3game`，这里只剩无头出帧本体与
//! CLI 侧胶水（美术装载 + 参数转发）。

use std::path::Path;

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
    args.map = map_path
        .map(|path| -> Result<_, Box<dyn std::error::Error>> {
            let archive = w3mpq::Archive::open(path)?;
            let (map, _) = w3map::Map::load(&archive)?;
            Ok((w3proto::map_fingerprint(&std::fs::read(path)?), map.terrain))
        })
        .transpose()?;
    w3game::window::run_watch(args, art, icons)
}
