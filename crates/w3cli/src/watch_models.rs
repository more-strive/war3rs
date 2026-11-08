//! 实时窗口单位 3D 模型装载层（R3 收官）：`watch --models` 的宿主半边。
//!
//! 与离线 `render --3d`（render3d.rs）同一套装载语义：kind 档种子开窗即
//! 装载，rawcode 首见经探针惰性装载（`umdl → MDX → 两队贴图`，图内影子表
//! 必须吃——DotA 自定义 rawcode 的模型路径只在地图的 UnitData.slk 里）。
//! 本模块只装配 [`ModelSupply`]，窗口侧消费在 `w3render::app::models`。
//!
//! **KINDS 表与 render3d.rs 同表双份**（本刀刻意不动 render3d.rs 的占用面）：
//! 改一处必须查另一处。

use std::path::Path;

use w3mpq::Archive;
use w3objdata::GameData;
use w3proto::EntityKind;
use w3render::model::ModelTexture;
use w3render::scene::model::{FxSupply, ModelSupply};

use crate::art::{decode_model_textures, open_cascade};

/// 每个 `kind` 用哪个 rawcode 的模型（按顺序试，第一个能解出模型的赢）。
/// rawcode 是游戏数据里的固定值，`umdl` 由对象数据解析（第一百一十五刀）；
/// 放两三个同族备选是残缺安装/异版本的兜底，全解不出才退 2D 色块。
const KINDS: &[(EntityKind, &[&str])] = &[
    (EntityKind::Hero, &["Hmkg", "Hpal", "Hamg"]),
    (EntityKind::Melee, &["hfoo", "hrif"]),
    (EntityKind::Ancient, &["htow", "hwtw"]),
    // Script（脚本局英雄/dummy 的 kind）：人形兜底比隐形诚实（render3d 同款）
    (EntityKind::Script, &["hfoo"]),
];

/// 一个 rawcode 的 MDX（umdl → 级联抽取 → 解析）。`unit_model` 内部带
/// 目录缓存，按 `&mut` 借（与 render3d 的惰性装载同款）
fn mdx_of(game: &mut GameData, arcs: &[Archive], id: [u8; 4]) -> Option<w3assets::mdx::Mdx> {
    let path = game.unit_model(&id).ok().flatten()?;
    let raw = arcs.iter().rev().find_map(|a| a.read(&path).ok())?;
    w3assets::mdx::Mdx::parse(&raw).ok()
}

/// 装配窗口模型供给（`--models` 且 `--art`+`--map` 双全时调用）。
///
/// 装载失败由调用方决定降级（美术是增益不是门槛）；本函数只报实情。
/// `tileset` 来自地图 w3e 的 `base_tileset`（树贴图按地图选，art.rs 同款）。
pub fn supply(
    game_dir: &Path,
    map_path: &Path,
    tileset: u8,
) -> Result<ModelSupply, Box<dyn std::error::Error>> {
    // 目录级联 + 图内 overlay：与 hud_icon_probe 同一配方（级联后开优先、
    // 地图归档压顶——图内导入资产优先于安装目录）
    let mut game = GameData::open(game_dir)?;
    let mut arcs = open_cascade(game_dir)?;
    let arc = Archive::open(map_path)?;
    game.overlay_map(arc.clone());
    arcs.push(arc);

    // kind 档种子：与离线 load_bank 同序（候选表 → umdl → MDX → 两队贴图）
    let mut seeds = Vec::new();
    let mut missing = Vec::new();
    for (kind, codes) in KINDS {
        let mdx = codes.iter().find_map(|code| {
            let id: [u8; 4] = code.as_bytes().try_into().ok()?;
            mdx_of(&mut game, &arcs, id)
        });
        let Some(mdx) = mdx else {
            missing.push(format!("{kind:?}"));
            continue;
        };
        for team in 0..2u8 {
            let (textures, _) = decode_model_textures(&mdx, &arcs, team, Some(tileset));
            seeds.push((*kind, team, mdx.clone(), textures));
        }
    }
    println!(
        "单位模型 : {} 档种子已装载（缺 {missing:?} → 这些档退 2D）",
        seeds.len() / 2
    );

    // 事件特效对（278）：命中火花 / 死亡消散——探针定案路径（mdx scan +
    // mpq list 实证在档）；缺图逐档降级，不阻断
    let fx = FxSupply {
        hit: load_fx_model(&arcs, FX_HIT),
        death: load_fx_model(&arcs, FX_DEATH),
    };
    println!(
        "事件特效 : 命中 {} / 死亡 {}",
        if fx.hit.is_some() { "✓" } else { "缺" },
        if fx.death.is_some() { "✓" } else { "缺" }
    );
    // 单位圆影（render3d::load_shadow 同款）：缺图降级为无影，不阻断。
    // 与上面的特效对一样——必须在 arcs 被 move 进探针闭包之前装载
    let shadow = load_shadow(&arcs);
    if shadow.is_some() {
        println!("单位圆影 : Textures\\Shadow.blp 已装载");
    }
    // rawcode 惰性探针：闭包捕获数据源，窗口首见 rawcode 时逐个装载。
    // `GameData::unit_model` 要 `&mut`（目录缓存），套 Mutex 保持闭包是 Fn
    // （探针型是 `Arc<dyn Fn>`——与 IconProbe/NameProbe 同构）。
    // 影宽探针共享同一数据源（Arc<Mutex> 两闭包共用），逐 rawcode 查
    // unitUI.slk `shadowW` 真值（ADR-0015 逐单位影定案）
    let game = std::sync::Arc::new(std::sync::Mutex::new(game));
    let probe = {
        let game = std::sync::Arc::clone(&game);
        std::sync::Arc::new(
            move |rc: u32, team: u8| -> Option<(w3assets::mdx::Mdx, Vec<Option<ModelTexture>>)> {
                let mut game = game.lock().ok()?;
                let mdx = mdx_of(&mut game, &arcs, rc.to_be_bytes())?;
                let (textures, _) = decode_model_textures(&mdx, &arcs, team, Some(tileset));
                Some((mdx, textures))
            },
        )
    };
    let shadow_w = {
        let game = std::sync::Arc::clone(&game);
        std::sync::Arc::new(move |rc: u32| -> Option<f32> {
            let mut game = game.lock().ok()?;
            game.unit_shadow(&rc.to_be_bytes())
                .ok()
                .flatten()
                .map(|s| s.w)
        }) as w3render::scene::model::impostor::ShadowWProbe
    };
    // 选择圈半径探针（collision×scale 真值，建筑族/查无=None → 消费面
    // 视觉回退）——同一 GameData 第三闭包共享
    let selection_r = {
        let game = std::sync::Arc::clone(&game);
        std::sync::Arc::new(move |rc: u32| -> Option<f32> {
            let mut game = game.lock().ok()?;
            game.unit_selection_radius(&rc.to_be_bytes()).ok().flatten()
        }) as w3render::scene::model::impostor::SelectionRProbe
    };
    Ok(ModelSupply {
        seeds,
        probe,
        shadow,
        shadow_w: Some(shadow_w),
        selection_r: Some(selection_r),
        fx,
    })
}

/// 特效模型候选（探针定案，278）：HolyBolt 冲击 art（PRE2 粒子）与
/// Resurrect 目标 art（RIBB 飘带 + 序列，灵魂升腾题材正合死亡消散）
const FX_HIT: &str = r"Abilities\Spells\Human\HolyBolt\HolyBoltSpecialArt.mdx";
const FX_DEATH: &str = r"Abilities\Spells\Human\Resurrect\Resurrecttarget.mdx";

/// 单个特效模型（贴图按队 0 解——特效不吃队伍色）
fn load_fx_model(
    arcs: &[Archive],
    path: &str,
) -> Option<(w3assets::mdx::Mdx, Vec<Option<ModelTexture>>)> {
    let raw = arcs.iter().rev().find_map(|a| a.read(path).ok())?;
    let mdx = w3assets::mdx::Mdx::parse(&raw).ok()?;
    let (textures, _) = decode_model_textures(&mdx, arcs, 0, None);
    Some((mdx, textures))
}

/// 圆影贴图（`Textures\Shadow.blp`：纯黑 + 径向 alpha 渐变斑）。
/// 与 render3d.rs 的 load_shadow 同款双份（刻意不碰其占用面）
fn load_shadow(arcs: &[Archive]) -> Option<ModelTexture> {
    let raw = arcs
        .iter()
        .rev()
        .find_map(|a| a.read(r"Textures\Shadow.blp").ok())?;
    let tex = w3formats::blp::Blp::parse(&raw).ok()?.decode(0).ok()?;
    Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
}
