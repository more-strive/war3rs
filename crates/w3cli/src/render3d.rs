//! `w3cli render --3d` —— 真 3D 战场出帧：地形三角面 + 真地表贴图 + 落地圆影 +
//! **真模型单位**（按服务器动作码播 Stand / Walk / Attack / Cast）。
//!
//! 与 [`crate::render`]（2D 俯视精灵）的分工：那条验证「过滤后的视图画得对不对」，
//! 这条验证「原版美术能不能撑起画面」。两条都吃同一个 `w3render::Renderer` 的视图
//! 与同一个 `scene::model::Animator`——表现决策只有一份。
//!
//! 单位模型怎么来（R3 的核心约束）：`ClientView` 里**没有** rawcode，只有
//! `kind`（英雄/小兵/基地）。所以模型库按 `(kind, team)` 挂，一个档一套模型，
//! 队伍色由可替换贴图 ID 1 落成——这正是原版的做法（同族小兵本来就同模型）。
//! 逐英雄差异化要等 rawcode 进协议，那是 §5 的待决项，不在这一刀擅自动。

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};
use w3objdata::GameData;
use w3proto::EntityKind;
use w3render::scene::model::{Animator, Bank};
use w3render::terrain3d::{Options, Prop};

use crate::art::{decode_model_textures, open_cascade};
use crate::png::write_png;

/// 每个 `kind` 用哪个 rawcode 的模型（按顺序试，第一个能解出模型的赢）。
///
/// 这不是"猜"：rawcode 是游戏数据里的固定值，`umdl` 由对象数据解析（第115刀）。
/// 顺序里放了两三个同族备选，是为了残缺安装/异版本时还能出一张图——
/// 全解不出才退回色块。
const KINDS: &[(EntityKind, &[&str])] = &[
    (EntityKind::Hero, &["Hmkg", "Hpal", "Hamg"]),
    (EntityKind::Melee, &["hfoo", "hrif"]),
    (EntityKind::Ancient, &["htow", "hwtw"]),
];

/// 单位圆影半径（世界单位）。与装饰物不同，单位脚下那块影子是**固定小圆盘**：
/// 步兵和英雄的投影在观感上一样大，按包围盒算反而会让英雄影子大得离谱
const UNIT_SHADOW: f32 = 34.0;

#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    ticks_max: u32,
    every: u32,
    out: &Path,
    player: u8,
    viewport: [u32; 2],
    scale: f32,
    game: &Path,
    yaw: f32,
    pitch: f32,
    units: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let arcs = open_cascade(game)?;
    // 竞技场是自制图：w3e 里的 `texture_flags` 用的是自造索引（7/2），
    // 归档里没有对应地表贴图。3D 出图前把它落成两张真地表——草地给可行走区、
    // 土路给墙与障碍。**只影响这一条出图链**，不碰 w3game 的权威几何
    // （2D 烘焙与寻路仍用原值）。
    let mut terrain = w3game::single_lane_3v3();
    terrain.ground_tilesets = vec![*b"Lgrs", *b"Lrok"];
    for c in &mut terrain.cells {
        // 原值奇数 = 可行走（7），偶数 = 障碍（2）
        c.texture_flags = u8::from(c.texture_flags % 2 == 0);
    }
    let art = w3render::TileArt::load(&terrain.ground_tilesets, |path| {
        arcs.iter().rev().find_map(|a| a.read_file(path).ok())
    });
    let loaded = (0..terrain.ground_tilesets.len())
        .filter(|i| art.has(*i as u8))
        .count();
    println!(
        "地表贴图 : {loaded}/{} 类有图（草地给可行走、土路给障碍）",
        terrain.ground_tilesets.len()
    );
    for i in 0..terrain.ground_tilesets.len() {
        if !art.has(i as u8) {
            let tag = String::from_utf8_lossy(&terrain.ground_tilesets[i]);
            println!("  槽 {i} {tag} 缺图：{:?}", art.miss_reason(i as u8));
        }
    }

    // 圆影贴图：与装饰物同款 64×64 渐变斑；装不上就只是没有影子
    let shadow = load_shadow(&arcs);
    println!(
        "单位圆影 : {}",
        match &shadow {
            Some(t) => format!("已装 {}×{}", t.width, t.height),
            None => "缺图→无影".to_string(),
        }
    );

    let bank = if units {
        load_bank(game, &arcs, terrain.base_tileset)?
    } else {
        Bank::default()
    };

    use w3server::{bots, Match};
    let mut m = Match::new_3v3();
    let hero = m
        .slot_of(player)
        .ok_or_else(|| format!("玩家 {player} 没有槽位（0..=5）"))?
        .hero;
    for p in 0..6u8 {
        m.drain(p);
    }
    let mut view = w3proto::ClientView::new();
    view.apply(&w3proto::ServerMsg::Welcome {
        player,
        tick_rate: w3proto::TICK_RATE_HZ,
        hero,
        spectator: false,
    });

    let opts = Options {
        width: viewport[0],
        height: viewport[1],
        yaw_deg: yaw,
        pitch_deg: pitch,
        scale,
        ..Options::default()
    };

    std::fs::create_dir_all(out)?;
    let dt = 1.0 / w3proto::TICK_RATE_HZ as f32;
    let mut animator = Animator::new();
    let mut scene_state = w3render::Renderer::new(
        &terrain,
        [viewport[0] as f32, viewport[1] as f32],
        Default::default(),
    );
    scene_state.hero = Some(hero);
    let mut frames = 0usize;
    let mut units_max = 0usize;
    let mut triangles = 0usize;
    let mut ticks = 0u32;

    while m.world().winner.is_none() && ticks < ticks_max {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        ticks += 1;
        for msg in m.drain(player) {
            view.apply(&msg);
        }
        // 相机/飘字这些跨帧状态走同一条 Renderer，保证 3D 与 2D 的镜头手感一致
        let scene = scene_state.update(&view, dt);
        animator.update(&view, &bank);
        let drawn = animator.units(&view, &bank, &terrain);
        units_max = units_max.max(drawn.len());

        if !m.world().tick.is_multiple_of(every) {
            continue;
        }
        let props: Vec<Prop<'_>> = drawn
            .iter()
            .map(|u| Prop {
                mdx: u.mdx,
                textures: u.textures,
                place: u.place,
                time: u.time,
                shadow: shadow.as_ref().map(|_| UNIT_SHADOW),
            })
            .collect();
        let frame_opts = Options {
            center: Some(scene.camera.center),
            ..opts.clone()
        };
        let (img, stats) = w3render::terrain3d::render_scene(
            &terrain,
            Some(&art),
            &props,
            shadow.as_ref(),
            &frame_opts,
        );
        triangles = stats.prop_triangles;
        let name = format!("frame_{:04}.png", m.world().tick / every.max(1));
        write_png(&out.join(name), img.width, img.height, &img.rgba)?;
        frames += 1;
    }

    println!(
        "单位     : 模型库 {} 档 / 画面上限 {units_max} 个 / 最后一个绘制帧的单位三角形 {triangles}",
        bank.len()
    );
    if !bank.missing().is_empty() {
        println!("缺模型   : {:?}（这些档退回色块）", bank.missing());
    }
    println!(
        "输出     : {frames} 帧 → {}（{}×{}，yaw {yaw}° / pitch {pitch}°）",
        out.display(),
        viewport[0],
        viewport[1]
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}

/// 圆影贴图（`Textures\Shadow.blp`）：纯黑 + 径向 alpha 的 64×64 渐变斑。
/// `Blp` 借用字节，所以整条链必须在一处走完再交出去
fn load_shadow(arcs: &[Archive]) -> Option<w3render::model::ModelTexture> {
    let raw = arcs
        .iter()
        .rev()
        .find_map(|a| a.read(r"Textures\Shadow.blp").ok())?;
    let tex = w3formats::blp::Blp::parse(&raw).ok()?.decode(0).ok()?;
    Some(w3render::model::ModelTexture::new(
        tex.width, tex.height, tex.rgba,
    ))
}

/// 按 `(kind, team)` 装模型库：kind → 候选 rawcode → `umdl` → MDX + 贴图。
fn load_bank(
    game: &Path,
    arcs: &[Archive],
    tileset: u8,
) -> Result<Bank, Box<dyn std::error::Error>> {
    let mut data = GameData::open(game)?;
    let mut bank = Bank::default();
    for (kind, codes) in KINDS {
        let model = codes.iter().find_map(|code| {
            let id: [u8; 4] = code.as_bytes().try_into().ok()?;
            let path = data.unit_model(&id).ok().flatten()?;
            let raw = arcs.iter().rev().find_map(|a| a.read(&path).ok())?;
            let mdx = w3assets::mdx::Mdx::parse(&raw).ok()?;
            Some((*code, mdx))
        });
        let Some((code, mdx)) = model else {
            for team in 0..2u8 {
                bank.mark_missing(*kind, team);
            }
            println!("单位模型 : {kind:?} 无可用模型（试过 {codes:?}）");
            continue;
        };
        println!("单位模型 : {kind:?} ← {code}");
        for team in 0..2u8 {
            // 队伍色走可替换贴图 ID 1，所以同一份 MDX 要按队解两遍
            let (textures, missing) = decode_model_textures(&mdx, arcs, team, Some(tileset));
            if !missing.is_empty() {
                println!(
                    "  队{team} 缺贴图 {} 张（{:?}…）",
                    missing.len(),
                    &missing[0]
                );
            }
            bank.insert(*kind, team, mdx.clone(), textures);
        }
    }
    Ok(bank)
}
