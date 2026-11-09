//! `w3cli render --3d` —— 真 3D 战场出帧：地形三角面 + 真地表贴图 + 落地圆影 +
//! **真模型单位**（按服务器动作码播 Stand / Walk / Attack / Cast）。
//!
//! 与 [`crate::render`]（2D 俯视精灵）的分工：那条验证「过滤后的视图画得对不对」，
//! 这条验证「原版美术能不能撑起画面」。两条都吃同一个 `w3render::Renderer` 的视图
//! 与同一个 `scene::model::Animator`——表现决策只有一份。
//!
//! 两种对局源：
//! - **合成竞技场**（默认）：`Match::new_3v3` + 机器人互打——R3.2 的原路径；
//! - **真图局**（`--map <w3x>`，R3.3 第一百三十七刀）：复用 serve 的组装链
//!   （`scripted_match_opts(heroes = true)`，config/main/选人/AI 全链），
//!   以**观察位**视角看全图。单位模型两层取型：`rawcode`（131 刀 EntityTypes
//!   下行，惰性装载：首见的类型当场 `umdl → MDX → 队伍色贴图` 入库，避免
//!   预载全目录）优先，`(kind, team)` 档兜底——逐英雄差异化自此成立。

use std::collections::{HashMap, HashSet};
use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};
use w3objdata::GameData;
use w3proto::EntityKind;
use w3render::scene::model::{Animator, Bank};
use w3render::terrain3d::{Options, Prop};

use crate::art::{decode_model_textures, open_cascade};
use crate::png::write_png;
use crate::props;

/// 每个 `kind` 用哪个 rawcode 的模型（按顺序试，第一个能解出模型的赢）。
///
/// 这不是"猜"：rawcode 是游戏数据里的固定值，`umdl` 由对象数据解析（第115刀）。
/// 顺序里放了两三个同族备选，是为了残缺安装/异版本时还能出一张图——
/// 全解不出才退回色块。
const KINDS: &[(EntityKind, &[&str])] = &[
    (EntityKind::Hero, &["Hmkg", "Hpal", "Hamg"]),
    (EntityKind::Melee, &["hfoo", "hrif"]),
    (EntityKind::Ancient, &["htow", "hwtw"]),
    // Script（脚本局英雄/dummy 的 kind——93 刀起 CreateUnit 落世界走它）：
    // rawcode 档装不上时也别让单位消失——人形兜底比隐形诚实
    (EntityKind::Script, &["hfoo"]),
];

// 单位圆影半径（世界单位）＝unitUI.slk `shadowW` 真值的一半（逐单位
// 逐档查 GameData::unit_shadow，ADR-0015 首案定案 2026-11-07——影是
// 逐单位手调美术参数，与模型 bbox/碰撞量都无常数比例；R5.9 的「跟碰撞
// 走」假设与固定 34 常量一并退役——34 恰是近战碰撞 31/32 的巧合量级，
// 当年「步兵英雄观感一样大」的观察即来源于此）。
//
// 历史量化记档（R5.9，2026-11-06）：`units\*.mdx` 409 个有几何模型的
// bbox 半径 p25 74.0 / 中位 108.4 / p75 154.4，固定 34 只覆盖 3.7%——
// 该分布是当时推翻「按 bbox 算」的证据，如今真数据列取而代之
// （语料锁迁 `w3objdata/tests/unit_shadows.rs`）。
//
// 合成竞技场（无 GameData）查不到逐单位真值 → 无影（诚实降级——
// 真图局才有真数据）；引擎侧是否再乘 modelScale 是 ADR-0015 #1b
// 残余，本路径保持既有 ×place.scale 行为不变（残余问题原样编码）。
// W≠H 非方影（语料 5 行巨型类）暂取 W 一半，quad 变矩形待
// `Prop::shadow` 签名改造（撞崖面刀占用面，其落库后另议）。

/// 出图统计（e2e 断言面：`distinct_rawcodes` 是「逐英雄差异化」的直接证据）
#[derive(Debug, Default)]
pub struct RenderStats {
    pub frames: usize,
    /// 画面上出现过的单位数峰值
    pub units_max: usize,
    /// 最后一帧的单位三角形数
    pub triangles: usize,
    /// 上过画面的互异 rawcode 数（rawcode 键层取型的直接观测）
    pub distinct_rawcodes: usize,
    /// 模型库档数（兜底层 + rawcode 层）
    pub bank_kinds: usize,
    pub bank_typed: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn run(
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
    map: Option<&Path>,
) -> Result<RenderStats, Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let mut arcs = open_cascade(game)?;
    // 真图模型/贴图优先于游戏安装（引擎 MPQ 搜索序同构：图压基表）
    if let Some(p) = map {
        arcs.push(Archive::open(p).map_err(|e| format!("打开地图失败：{e}"))?);
    }

    // —— 对局源分叉：真图局（组装链）或合成竞技场 ——
    // terrain 在两径下都是 w3e::Terrain（合成竞技场自造、真图取整图装载的那份）
    let (mut m, view_player, hero_candidates, terrain, mut lazy_data) = match map {
        Some(p) => {
            let Some((mut m, info)) = crate::serve::scripted_match_opts(p, game, true)? else {
                return Err("地图文件缺席".into());
            };
            let terrain = info
                .terrain
                .expect("组装链必带地形（serve.rs 构造点恒 Some）");
            // 观察位：全量无迷雾——演示/验收要看到全图十个英雄（id 避开 0..=9 槽）
            const OBS: u8 = 12;
            m.join_observer(OBS);
            println!(
                "对局     : 真图局（进场 tick {}，英雄 {} 名，观察位视角）",
                info.entry_tick,
                info.heroes.len()
            );
            (
                m,
                OBS,
                info.heroes.iter().map(|(_, id)| *id).collect::<Vec<_>>(),
                terrain,
                // 惰性装载的数据源：目录要能查 umdl——**必须吃图内影子表**
                // （自定义 rawcode 的模型路径只在地图的 UnitData.slk 里，
                // 组装链内部那份 GameData 已随链析构，这里重开 + overlay）
                Some({
                    let mut d = GameData::open(game)?;
                    d.overlay_map(Archive::open(p).map_err(|e| format!("重开地图：{e}"))?);
                    d
                }),
            )
        }
        None => {
            // 竞技场是自制图：w3e 里的 `texture_flags` 用的是自造索引（7/2），
            // 归档里没有对应地表贴图。3D 出图前把它落成两张真地表——草地给
            // 可行走区、土路给墙与障碍。**只影响这一条出图链**，不碰 w3game
            // 的权威几何（2D 烘焙与寻路仍用原值）。
            let mut terrain = w3game::single_lane_3v3();
            terrain.ground_tilesets = vec![*b"Lgrs", *b"Lrok"];
            for c in &mut terrain.cells {
                // 原值奇数 = 可行走（7），偶数 = 障碍（2）
                c.texture_flags = u8::from(c.texture_flags % 2 == 0);
            }
            let mut m = w3server::Match::new_3v3();
            let hero = m
                .slot_of(player)
                .ok_or_else(|| format!("玩家 {player} 没有槽位（0..=5）"))?
                .hero;
            for p in 0..6u8 {
                m.drain(p);
            }
            (m, player, vec![hero], terrain, None)
        }
    };

    let art = w3render::TileArt::load(&terrain.ground_tilesets, |path| {
        arcs.iter().rev().find_map(|a| a.read_file(path).ok())
    });
    let loaded = (0..terrain.ground_tilesets.len())
        .filter(|i| art.has(*i as u8))
        .count();
    println!(
        "地表贴图 : {loaded}/{} 类有图{}",
        terrain.ground_tilesets.len(),
        if map.is_some() {
            "（真图地块）"
        } else {
            "（草地给可行走、土路给障碍）"
        }
    );
    for i in 0..terrain.ground_tilesets.len() {
        if !art.has(i as u8) {
            let tag = String::from_utf8_lossy(&terrain.ground_tilesets[i]);
            println!("  槽 {i} {tag} 缺图：{:?}", art.miss_reason(i as u8));
        }
    }

    // 圆影贴图：与装饰物同款 64×64 渐变斑；装不上就只是没有影子
    let shadow = load_shadow(&arcs);
    // 破坏物渲染底表（G3 渲染腿，真图局）：模型/摆放一次性装载（含
    // 世界 id 秩映射）——逐帧按 ClientView alive 活体过滤后并入画目
    // （树死可见）。合成局无图不装载
    let destructible_props: Option<props::PropSet> = map.as_ref().and_then(|p| {
        let arc = Archive::open(p).ok()?;
        let (md, _) = w3map::Map::load(&arc).ok()?;
        props::load(&md, &arcs, Some(game), 0).ok()
    });
    println!(
        "单位圆影 : {}",
        match &shadow {
            Some(t) => format!("已装 {}×{}", t.width, t.height),
            None => "缺图→无影".to_string(),
        }
    );

    let mut bank = if units {
        load_bank(game, &arcs, terrain.base_tileset)?
    } else {
        Bank::default()
    };

    let mut view = w3proto::ClientView::new();
    view.apply(&w3proto::ServerMsg::Welcome {
        player: view_player,
        tick_rate: w3proto::TICK_RATE_HZ,
        hero: 0,
        spectator: map.is_some(),
        map_hash: 0,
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
    let mut frames = 0usize;
    let mut units_max = 0usize;
    let mut triangles = 0usize;
    let mut ticks = 0u32;
    let mut distinct: HashSet<u32> = HashSet::new();
    // 逐 rawcode 影半径缓存（真图局才查得到——合成局查不到，无影降级）
    let mut shadow_w: HashMap<u32, f32> = HashMap::new();

    while m.world().winner.is_none() && ticks < ticks_max {
        if map.is_none() {
            // 合成局才有机器人；真图局的驱动在脚本泵里（hero_ai）
            for (p, o) in w3server::bots::orders(
                &m,
                w3server::bots::Policy::Push,
                w3server::bots::Policy::Passive,
            ) {
                m.submit(p, &[o]);
            }
        }
        m.tick();
        ticks += 1;
        for msg in m.drain(view_player) {
            view.apply(&msg);
        }
        // 真图局：首见 rawcode 惰性入模型库（GameData + 图/安装两级归档）
        if let Some(data) = &mut lazy_data {
            load_typed(&mut bank, data, &arcs, &view, terrain.base_tileset);
        }
        // 相机跟随：真图局按存活英雄轮换（复活换 id——38 刀语义，候选过滤）
        if map.is_some() {
            scene_state.hero = hero_candidates
                .iter()
                .copied()
                .find(|id| view.entities.contains_key(id));
        }
        // 相机/飘字这些跨帧状态走同一条 Renderer，保证 3D 与 2D 的镜头手感一致
        let scene = scene_state.update(&view, dt);
        animator.update(&view, &bank);
        let drawn = animator.units(&view, &bank, &terrain);
        units_max = units_max.max(drawn.len());
        for d in &drawn {
            if let Some(rc) = view.rawcode(d.id) {
                distinct.insert(rc);
            }
        }

        if !m.world().tick.is_multiple_of(every) {
            continue;
        }
        let mut props: Vec<Prop<'_>> = drawn
            .iter()
            .map(|u| Prop {
                mdx: u.mdx,
                textures: u.textures,
                place: u.place,
                time: u.time,
                // 真数据影半径（shadowW/2）；查不到（合成局/无 rawcode/
                // 影列缺席）= 无影
                shadow: shadow.as_ref().and_then(|_| {
                    let rc = view.rawcode(u.id)?;
                    let data = lazy_data.as_mut()?;
                    let r = *shadow_w.entry(rc).or_insert_with(|| {
                        data.unit_shadow(&rc.to_be_bytes())
                            .ok()
                            .flatten()
                            .map(|s| s.w * 0.5)
                            .unwrap_or(0.0)
                    });
                    (r > 0.0).then_some(r)
                }),
            })
            .collect();
        // 破坏物活体并入画目（G3 渲染腿）：ClientView alive 过滤——
        // 杀树下一帧消失。摆放置信 doo 原值（props 落地 R4.1 四重实证）
        if let Some(set) = &destructible_props {
            let map_ms = m.world().tick as f32 * 50.0;
            for (i, inst) in set.instances.iter().enumerate() {
                let alive = match inst.destructible {
                    None => true,
                    Some(id) => view.destructibles.get(&id).map(|e| e.alive).unwrap_or(true),
                };
                if !alive {
                    continue;
                }
                let art = &set.arts[inst.art];
                props.push(Prop {
                    mdx: &art.mdx,
                    textures: &art.textures,
                    place: inst.place,
                    time: set.instance_time(i, map_ms),
                    shadow: set.shadow_radius(inst.art),
                });
            }
        }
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
        "单位     : 模型库 {} 档（rawcode 层 {}）/ 画面上限 {units_max} 个 / 互异类型上画 {} / 最后一个绘制帧的单位三角形 {triangles}",
        bank.len(),
        bank.len_typed(),
        distinct.len()
    );
    if !bank.missing().is_empty() {
        println!("缺模型   : {:?}（这些档退回色块）", bank.missing());
    }
    if !bank.missing_typed().is_empty() {
        println!(
            "缺类型档 : {} 个 rawcode（{} …）",
            bank.missing_typed().len(),
            bank.missing_typed()
                .first()
                .map(|rc| String::from_utf8_lossy(&rc.to_be_bytes()).to_string())
                .unwrap_or_default()
        );
    }
    println!(
        "输出     : {frames} 帧 → {}（{}×{}，yaw {yaw}° / pitch {pitch}°）",
        out.display(),
        viewport[0],
        viewport[1]
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(RenderStats {
        frames,
        units_max,
        triangles,
        distinct_rawcodes: distinct.len(),
        bank_kinds: bank.len(),
        bank_typed: bank.len_typed(),
    })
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
                    missing[0]
                );
            }
            bank.insert(*kind, team, mdx.clone(), textures);
        }
    }
    Ok(bank)
}

/// 首见 rawcode 惰性入模型库（R3.3）：视图里出现而库里没有的 rawcode，
/// 当场 `umdl → MDX → 两队贴图` 入库；路径/解析失败记缺不再重试。
/// 全局只装一次的类型后续帧零开销（HashSet 查重）
fn load_typed(
    bank: &mut Bank,
    data: &mut GameData,
    arcs: &[Archive],
    view: &w3proto::ClientView,
    tileset: u8,
) {
    let fresh: Vec<u32> = {
        let mut seen: HashSet<u32> = view.rawcodes.values().copied().collect();
        seen.retain(|rc| *rc != 0 && !bank.has_typed(*rc));
        let mut fresh: Vec<u32> = seen.into_iter().collect();
        // HashSet iteration order is unstable; keep model loading and diagnostics reproducible.
        fresh.sort_unstable();
        fresh
    };
    for rc in fresh {
        let bytes = rc.to_be_bytes();
        let loaded = data
            .unit_model(&bytes)
            .ok()
            .flatten()
            .and_then(|path| arcs.iter().rev().find_map(|a| a.read(&path).ok()))
            .and_then(|raw| w3assets::mdx::Mdx::parse(&raw).ok());
        match loaded {
            Some(mdx) => {
                for team in 0..2u8 {
                    let (textures, _) = decode_model_textures(&mdx, arcs, team, Some(tileset));
                    bank.insert_typed(rc, team, mdx.clone(), textures);
                }
            }
            None => bank.mark_missing_typed(rc),
        }
    }
}
