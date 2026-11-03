//! `w3cli render` / `w3cli watch` —— 无头出帧与实时观战。
//!
//! render 不经网络直连 Match 验证视图可画；watch 走真 TCP 并开窗口（bevy 特性）。

use std::path::Path;

use crate::art::load_unit_art;
use crate::png::write_png;

/// 用竞技场的可走网格造一份 w3e 地形，让底图与实体**共用同一坐标系**。
///
/// 渲染层只认 `w3formats::w3e::Terrain`（它不该知道有 Arena 这种东西），
/// 所以"竞技场 → 地形"的翻译放在 CLI：这是工具层该干的活。
/// 可走格抬高一档 → 落在暖色土路；不可走落到最低档 → 暗绿森林。
fn arena_terrain(a: &w3sim::arena::Arena) -> w3formats::w3e::Terrain {
    use w3formats::w3e::TilePoint;
    const TILES_PER_CELL: usize = 4; // 128 / 32
    let tw = a.width / TILES_PER_CELL;
    let th = a.height / TILES_PER_CELL;
    let (w, h) = (tw + 1, th + 1);
    let mut cells = Vec::with_capacity(w * h);
    for row in 0..h {
        for col in 0..w {
            let cx = (col * TILES_PER_CELL).min(a.width.saturating_sub(1));
            let cy = (row * TILES_PER_CELL).min(a.height.saturating_sub(1));
            let walkable = a.walkable(cx, cy);
            // 高度决定明暗，地表类型决定色相（渲染层两样都吃）：
            // 森林 = 低 + "林下"，兵线/基地 = 高 + "踩实的土路"
            cells.push(TilePoint {
                ground_height: if walkable { 0x2100 } else { 0x2000 },
                water_raw: 0,
                texture_flags: if walkable { 7 } else { 2 },
                variations: 0,
                layer_cliff: 0,
            });
        }
    }
    w3formats::w3e::Terrain {
        format_version: 11,
        base_tileset: b'L',
        custom_tileset: false,
        ground_tilesets: vec![*b"Ldrt"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: a.left,
        offset_bottom: a.bottom,
        cells,
    }
}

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

    let terrain = arena_terrain(&m.world().arena);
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

/// 实时观战：连服务器并开窗口。
///
/// 线程边界很硬：**tokio 在后台线程，Bevy 在主线程**，两者之间只有两条
/// `std::sync::mpsc` 通道（下行帧 / 上行命令）。渲染层因此完全不知道
/// 网络的存在，也就不会有人"顺手在网络回调里改一下世界"。
#[cfg(feature = "window")]
pub(crate) fn watch_run(
    addr: &str,
    name: &str,
    viewport: [f32; 2],
    scale: Option<f32>,
    shot: Option<w3render::app::ShotPlan>,
    demo: bool,
    art_dir: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::mpsc;
    use std::time::Duration;
    use w3proto::{Order, ServerMsg};

    let (frame_tx, frame_rx) = mpsc::channel::<ServerMsg>();
    let (order_tx, order_rx) = mpsc::channel::<Vec<Order>>();
    let (meta_tx, meta_rx) = mpsc::channel::<(u8, w3proto::EntityId, u32)>();

    let addr_shown = addr.to_string();
    let (addr, name) = (addr.to_string(), name.to_string());
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                eprintln!("无法创建 tokio runtime: {e}");
                return;
            }
        };
        rt.block_on(async move {
            let mut c = match w3net::Client::connect(&addr, &name).await {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("连接 {addr} 失败: {e}（先跑 `w3cli serve`）");
                    return;
                }
            };
            let _ = meta_tx.send((c.player, c.hero, c.tick_rate));
            // Welcome 既是给渲染层的会话参数，也是 ClientView 的初始化
            if frame_tx
                .send(ServerMsg::Welcome {
                    player: c.player,
                    tick_rate: c.tick_rate,
                    hero: c.hero,
                })
                .is_err()
            {
                return;
            }
            let mut ack = 0u32;
            loop {
                let mut idle = true;
                // 收：把积压帧全吃掉（渲染侧只关心最新状态）
                while let Some(msg) = c.try_recv() {
                    idle = false;
                    match &msg {
                        ServerMsg::Snapshot(s) => ack = s.tick,
                        ServerMsg::Delta(d) => ack = d.tick,
                        _ => {}
                    }
                    if frame_tx.send(msg).is_err() {
                        return; // 窗口关了
                    }
                }
                // 发：窗口侧攒的命令
                while let Ok(orders) = order_rx.try_recv() {
                    idle = false;
                    if c.send_orders(ack, &orders).await.is_err() {
                        return;
                    }
                }
                // 必须让出：忙等会把 current_thread runtime 饿死（这里踩过）
                if idle {
                    tokio::time::sleep(Duration::from_millis(3)).await;
                }
            }
        });
    });

    let (player, hero, tick_rate) = meta_rx
        .recv()
        .map_err(|_| "无法连接服务器（先跑 `w3cli serve`）")?;
    println!("已加入   : 玩家 {player} / 英雄 {hero} / {tick_rate}Hz（服务器 {addr_shown}）");

    // 服务器跑的是自制单路 3v3，地形也用同一份几何——两边坐标系必须同源，
    // 否则单位会画到地图外的黑边里（这条比"用真地图好看"重要）
    let terrain = arena_terrain(&w3sim::arena::single_lane_3v3());
    // 目标底图边长约 2048 px：再大是浪费显存，再小放大后糊成色块
    let px_per_tile = (2048 / terrain.tile_width().max(1)).clamp(1, 64) as u32;
    let img = w3render::bake(
        &terrain,
        w3render::BakeOptions {
            px_per_tile,
            shading: true,
        },
    );
    println!(
        "地形     : {}×{} 像素（{} px/地块），范围 {:.0}×{:.0} 世界单位",
        img.width,
        img.height,
        px_per_tile,
        img.bounds.width(),
        img.bounds.height()
    );
    println!("操作     : WASD/方向键平移 · 滚轮缩放 · 左键选中 · 右键移动/攻击 · 空格停止 · F 跟随 · Esc 退出");

    let art = match art_dir {
        Some(dir) => load_unit_art(dir)?,
        None => Vec::new(),
    };
    w3render::app::run(
        w3render::app::WatchConfig {
            viewport,
            title: format!("war3rs — 玩家 {player}（英雄 {hero}）"),
            scale,
            player,
            hero,
            tick_rate,
            shot,
            demo,
        },
        img,
        art,
        frame_rx,
        order_tx,
    );
    Ok(())
}
