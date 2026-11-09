//! 游戏资产抽取：MPQ 级联与单位图标解码。
//!
//! 级联按游戏加载序打开（后开者覆盖，与 w3objdata 同一套规则）；
//! [`open_cascade`] 供 [`crate::bake`]（地形贴图）与 [`crate::render`]（单位图标）共用。

use std::path::Path;
use w3mpq::{Archive, VirtualFileSystem as _};

pub(crate) mod console;
#[allow(dead_code)]
pub(crate) mod fdf;

/// 打开游戏 MPQ 级联（按游戏加载序，后开优先）。目录下一个 MPQ 都没有才算用法错误
pub(crate) fn open_cascade(game: &Path) -> Result<Vec<Archive>, Box<dyn std::error::Error>> {
    // Patch127 是民间整合包补档，官方序里没有；放最后（优先级最高）以防覆盖贴图
    const LOAD_ORDER: [&str; 5] = [
        "war3.mpq",
        "war3x.mpq",
        "War3Patch.mpq",
        "War3xLocal.mpq",
        "Patch127.mpq",
    ];
    let arcs: Vec<Archive> = LOAD_ORDER
        .iter()
        .filter_map(|n| Archive::open(game.join(n)).ok())
        .collect();
    if arcs.is_empty() {
        return Err(format!("{} 下找不到任何游戏 MPQ（war3.mpq 等）", game.display()).into());
    }
    Ok(arcs)
}

/// 一张单位美术：（类别, 阵营) → 解码好的贴图。渲染层只认这个成品
/// 2D 单位图标旧路径遗物（仅本文件语料测试消费；137 刀 art 入 lib 后
/// lib 拷贝无消费者——记档保留，归 2D 图标线处置）
#[allow(dead_code)]
pub(crate) type UnitArt = (w3proto::EntityKind, u8, w3formats::blp::Texture);

/// 从游戏安装目录抽单位图标（`--art`）。
///
/// 归档按游戏加载序级联（后开者覆盖，与 w3objdata 同一套规则）。
/// 单张缺图只降级不报错——美术是增益不是门槛，`Renderer` 没挂图的
/// 类别自动回退色块。目录下一个 MPQ 都没有才算用法错误。
#[allow(dead_code)] // 同上：旧 2D 图标路径，语料测试自用
pub(crate) fn load_unit_art(game: &Path) -> Result<Vec<UnitArt>, Box<dyn std::error::Error>> {
    use w3formats::blp::Blp;
    use w3proto::EntityKind;
    // (类别, 阵营) → 图标。古树/小兵两队同图（阵营靠底衬分），
    // 英雄各持本族脸：西圣骑士、东恶魔猎手，一眼认出双方主将
    let want: [(EntityKind, u8, &str); 6] = [
        (
            EntityKind::Ancient,
            0,
            r"ReplaceableTextures\CommandButtons\BTNTreeOfEternity.blp",
        ),
        (
            EntityKind::Ancient,
            1,
            r"ReplaceableTextures\CommandButtons\BTNTreeOfEternity.blp",
        ),
        (
            EntityKind::Melee,
            0,
            r"ReplaceableTextures\CommandButtons\BTNFootman.blp",
        ),
        (
            EntityKind::Melee,
            1,
            r"ReplaceableTextures\CommandButtons\BTNFootman.blp",
        ),
        (
            EntityKind::Hero,
            0,
            r"ReplaceableTextures\CommandButtons\BTNHeroPaladin.blp",
        ),
        (
            EntityKind::Hero,
            1,
            r"ReplaceableTextures\CommandButtons\BTNHeroDemonHunter.blp",
        ),
    ];

    let arcs = open_cascade(game)?;

    let mut out = Vec::new();
    for (kind, team, path) in want {
        // 倒序找：级联里最后开的归档优先
        match arcs.iter().rev().find_map(|a| a.read_file(path).ok()) {
            Some(bytes) => {
                let tex = Blp::parse(&bytes)?.decode(0)?;
                println!(
                    "美术     : {kind:?} 队{team} ← {path}（{}×{}）",
                    tex.width, tex.height
                );
                out.push((kind, team, tex));
            }
            None => eprintln!("美术     : 缺 {path}，{kind:?} 队{team} 回退色块"),
        }
    }
    Ok(out)
}

/// 一份模型 + 它的贴图表（[`crate::mdx`] 与 [`crate::props`] 共用）
#[allow(dead_code)] // 同上
pub(crate) struct ModelArt {
    pub mdx: w3assets::mdx::Mdx,
    pub textures: Vec<Option<w3render::model::ModelTexture>>,
}

/// 可替换贴图里「按地图 tileset 变」的树贴图（ID 32）。
///
/// 战3 的树模型共用一套网格，叶子贴图由**地图的 tileset** 决定——所以同一个
/// `AshenTree3.mdx` 放在灰谷地图上是深绿、放在诺森德地图上是白色。路径按
/// `ReplaceableTextures\{族}Tree\{名}.blp` 归档，族的划分与 tileset 字母
/// 不完全同名（费伍德用 `AshenvaleTree\FelwoodTree.blp`），只能查表。
///
/// 表里 A/B/C/D/F/G/I/L/N/O/R/V/W/X 都有归档文件实证；`Q`/`Y` 两个字母
/// （VillageFall / Cityscape）在 TFT 里不出现，沿用洛丹伦夏树的贴图，
/// 属**未经实测的推断**。
fn tileset_tree(tileset: u8) -> Option<&'static str> {
    Some(match tileset.to_ascii_uppercase() {
        b'A' => r"ReplaceableTextures\AshenvaleTree\AshenTree.blp",
        b'B' => r"ReplaceableTextures\BarrensTree\BarrensTree.blp",
        b'C' => r"ReplaceableTextures\AshenvaleTree\FelwoodTree.blp",
        b'D' | b'X' => r"ReplaceableTextures\DalaranRuinsTree\DalaranRuinsTree.blp",
        b'F' => r"ReplaceableTextures\LordaeronTree\LordaeronFallTree.blp",
        b'G' => r"ReplaceableTextures\UndergroundTree\UnderMushroomTree.blp",
        b'I' | b'N' => r"ReplaceableTextures\NorthrendTree\NorthTree.blp",
        b'L' | b'Q' | b'V' | b'Y' => r"ReplaceableTextures\LordaeronTree\LordaeronSummerTree.blp",
        b'O' => r"ReplaceableTextures\OutlandMushroomTree\MushroomTree.blp",
        b'R' | b'Z' => r"ReplaceableTextures\RuinsTree\RuinsTree.blp",
        b'W' => r"ReplaceableTextures\LordaeronTree\LordaeronWinterTree.blp",
        _ => return None,
    })
}

/// 解一个 MDX 的贴图表：可替换贴图（ID 1/2）按队伍色落成真文件，缺图留 `None`。
///
/// 返回 `(贴图表, 缺失说明)`。缺失不阻断——`w3render` 那边遇到 `None` 会跳过
/// 该层（画成白色会把整块模型糊掉，这是 R1 用大法师实测过的）。
pub(crate) fn decode_model_textures(
    mdx: &w3assets::mdx::Mdx,
    arcs: &[Archive],
    team: u8,
    tileset: Option<u8>,
) -> (Vec<Option<w3render::model::ModelTexture>>, Vec<String>) {
    let mut textures = Vec::with_capacity(mdx.textures.len());
    let mut missing: Vec<String> = Vec::new();
    for t in &mdx.textures {
        // 可替换贴图：1 = 队伍色，2 = 队伍辉光（辉光在 Textures\\ 而不是
        // ReplaceableTextures\\，实测 1.27 的归档布局如此）
        let path = match t.replaceable_id {
            1 => Some(format!(
                "ReplaceableTextures\\TeamColor\\TeamColor{team:02}.blp"
            )),
            2 => Some(format!("Textures\\TeamGlow{team:02}.blp")),
            // 32 = 按 tileset 变的树贴图；34 = 诺森德树（固定那一种，不随地图变）
            32 => tileset.and_then(tileset_tree).map(str::to_owned),
            34 => Some(r"ReplaceableTextures\NorthrendTree\NorthTree.blp".to_owned()),
            _ if t.path.is_empty() => None,
            _ => Some(t.path.replace('/', "\\")),
        };
        let img = match path {
            Some(p) => match arcs.iter().rev().find_map(|a| a.read(&p).ok()) {
                Some(raw) => match w3formats::blp::Blp::parse(&raw).and_then(|b| b.decode(0)) {
                    Ok(tex) => Some(w3render::model::ModelTexture::new(
                        tex.width, tex.height, tex.rgba,
                    )),
                    Err(e) => {
                        missing.push(format!("{p}: 解码失败 {e}"));
                        None
                    }
                },
                None => {
                    missing.push(format!("{p}: 归档里没有"));
                    None
                }
            },
            None => None,
        };
        textures.push(img);
    }
    (textures, missing)
}

/// HUD 图标探针（美术链客户端消费刀）：`(4CC, 等级)` → 解码好的 BLP 图标。
///
/// 查表链：技能 `aart`（AbilityData 的 Art1..4，级内缺席回退 1 级在
/// [`w3objdata::AbilityData::art`]）→ 物品 `iico`（ItemFunc.txt 段内 Art=
/// 打底、w3t 覆盖）——两本目录都出自 `w3objdata`（基表 × 图内 SLK 影子 /
/// w3a/w3t 覆盖，与 serve 同一套装载）。抽取链：游戏 MPQ 级联 + 地图
/// 归档（后开优先——DotA 的自定义图标走图内 Imports）。单 4CC 查无/
/// 缺图/解码失败 → None，HUD 回退 4CC 文本（美术是增益不是门槛）。
/// 记忆化在 w3render 侧的 IconCache，探针本身无缓存。
/// HUD 图标探针的返回类型。与 `w3render::app::IconProbe` 同型——该别名
/// 住在 window 特性门后的 `app` 模块，而本文件被 lib/bin 两个 crate 根
/// 各编译一次（lib 无 window），故此处直拼底层类型，别名展开后同一。
pub(crate) type HudIconProbe =
    std::sync::Arc<dyn Fn(i32, u8) -> Option<w3formats::blp::Texture> + Send + Sync>;

#[allow(dead_code)] // bin 拷贝的 render.rs 消费；lib 拷贝无消费者（load_unit_art 同款，137 刀记档）
pub(crate) fn hud_icon_probe(
    game_dir: &Path,
    map_path: Option<&Path>,
) -> Result<HudIconProbe, Box<dyn std::error::Error>> {
    let mut game = w3objdata::GameData::open(game_dir)?;
    let mut arcs = open_cascade(game_dir)?;
    let mut tables = w3map::ObjectTables::default();
    if let Some(p) = map_path {
        let arc = Archive::open(p)?;
        game.overlay_map(arc.clone());
        let (map_data, _) = w3map::Map::load(&arc)?;
        tables = map_data.objects;
        // 地图归档最后开 = 抽取级联里优先级最高（图内导入图标）
        arcs.push(arc);
    }
    let abilities = game.ability_catalog(tables.abilities.as_ref())?;
    let items = game.item_catalog(tables.items.as_ref())?;
    let units = game.unit_catalog(tables.units.as_ref())?;
    println!(
        "图标     : 技能 {} 条 / 物品 {} 条 / 单位 {} 条目录已装载（真图标按需抽取）",
        abilities.abilities.len(),
        items.items.len(),
        units.icons.len()
    );
    Ok(std::sync::Arc::new(move |code: i32, level: u8| {
        let key: [u8; 4] = code.to_be_bytes();
        let path = abilities
            .abilities
            .get(&key)
            .and_then(|a| a.art(u32::from(level.max(1))))
            .map(str::to_owned)
            .or_else(|| items.items.get(&key).and_then(|i| i.art.clone()))
            // 单位面（S2 余量·货架行图标）：uico → Profile Art=——单位无
            // 等级语义，恒正常形（level≥1 才查；禁用形 0 不碰单位族）
            .or_else(|| {
                (level >= 1)
                    .then(|| units.icons.get(&key).cloned())
                    .flatten()
            })?;
        let p = path.replace('/', "\\");
        // 禁用形（第二百零七刀，187 余量③接线）：原版双层禁用语义在
        // 探针层单点兑现——第一层 DISBTN 真图优先（美术自带禁用观感，
        // 不再叠灰）；第二层 miss 时正图**像素烘灰**（×0.35——187 灰
        // tint 同值，观感保持）。消费侧 tint 由此退役（观感进贴图）
        if level == 0 {
            if let Some(d) = disabled_icon_path(&p) {
                if let Some(tex) = arcs
                    .iter()
                    .rev()
                    .find_map(|a| a.read_file(&d).ok())
                    .and_then(|raw| w3formats::blp::Blp::parse(&raw).ok()?.decode(0).ok())
                {
                    return Some(tex);
                }
            }
            let raw = arcs.iter().rev().find_map(|a| a.read_file(&p).ok())?;
            let mut tex = w3formats::blp::Blp::parse(&raw).ok()?.decode(0).ok()?;
            for px in tex.rgba.as_chunks_mut::<4>().0 {
                px[0] = (u16::from(px[0]) * 35 / 100) as u8;
                px[1] = (u16::from(px[1]) * 35 / 100) as u8;
                px[2] = (u16::from(px[2]) * 35 / 100) as u8;
            }
            return Some(tex);
        }
        let raw = arcs.iter().rev().find_map(|a| a.read_file(&p).ok())?;
        let tex = w3formats::blp::Blp::parse(&raw).ok()?.decode(0).ok()?;
        Some(tex)
    }))
}

/// 正常图标路径 → 禁用态路径（原版双层禁用语义的第一层：DISBTN 真图）。
/// 规则 = **目录与前缀双替换**：`…\CommandButtons\BTNfoo.blp` →
/// `…\CommandButtonsDisabled\DISBTNfoo.blp`。定位按小写（数据侧路径
/// 大小写理论上规整，不敏感匹配更稳）；不匹配 `CommandButtons\BTN`
/// 形态（PassiveButtons 族 / 自定义无前缀路径）→ None——调用方走
/// 第二层（正图灰化，w3render `ability_tint`）。探针接线（disabled
/// 查找进 HUD 链）归后续刀——本函数是它的数据面定案 + 真档锁。
#[allow(dead_code)] // 消费者是后续 DisabledIconProbe 接线刀（PARALLEL 占用行余量）；
                    // lib 拷贝现只有 cfg(test) 消费（hud_icon_probe 同款记档，137 刀）
pub(crate) fn disabled_icon_path(p: &str) -> Option<String> {
    let norm = p.replace('/', "\\");
    let lower = norm.to_lowercase();
    const MARKER: &str = "\\commandbuttons\\btn";
    let at = lower.find(MARKER)?;
    Some(format!(
        "{}CommandButtonsDisabled\\DISBTN{}",
        &norm[..at + 1],            // 头段含尾反斜杠（如 `ReplaceableTextures\`）
        &norm[at + MARKER.len()..]  // `foo.blp`
    ))
}

#[cfg(test)]
mod tests;

// ---- 事件声探针（轨道⑨ A3c）----
// 本节存活面跨编译目标分裂：art.rs 进 lib/bin 两棵模块树各编译一次——
// lib 侧仅 `sound_tests` 消费、bin 侧仅 window 特性的 `watch_run`
// （render.rs）消费，CI headless 默认面两侧皆无调用。cfg 无法同时表达
// 「lib 非 test / bin 非 window / bin-test」三张死面，逐件
// `allow(dead_code)` 收口（194 落库时 w3cli clippy 被他窗在途 lint 挡
// 未跑，默认面破窗由止血刀补账）

/// w3render 的 AckEvent → w3audio 的 SoundEvent（两库不互相依赖，
/// 本文件是唯一的映射点——CastShape 同款纪律）
#[allow(dead_code)]
fn ack_event(e: w3render::sound::AckEvent) -> w3audio::sound_table::SoundEvent {
    use w3audio::sound_table::SoundEvent;
    use w3render::sound::AckEvent;
    match e {
        AckEvent::What => SoundEvent::What,
        AckEvent::Pissed => SoundEvent::Pissed,
        AckEvent::Yes => SoundEvent::Yes,
        AckEvent::YesAttack => SoundEvent::YesAttack,
        AckEvent::Ready => SoundEvent::Ready,
    }
}

/// 事件声探针（A3c）：rawcode + 事件 → 解码好的样本。
///
/// 解析链：`unitUI.slk`（单位 → 声音集基名，A3b）× `UnitAckSounds.slk`
/// （基名+事件 → 文件，A3a）× 级联抽取 × `w3audio` PCM 解码。命中结果
/// 记忆化（**miss 也记账**——166 刀 IconCache 同款，防每帧翻表）；文件取
/// `FileNames` 首条（v1 确定性口径，随机变体记余量）。表装载失败 = 恒
/// `None` 探针（静默降级——声音是增益不是门槛）。
#[allow(dead_code)]
pub(crate) fn sound_probe(game_dir: &Path) -> w3render::sound::SoundProbe {
    let load = || -> Option<SoundTables> {
        let arcs = open_cascade(game_dir).ok()?;
        let read = |name: &str| arcs.iter().rev().find_map(|a| a.read_file(name).ok());
        let ui =
            w3audio::unit_sound::UnitSoundTable::from_slk(&read(w3audio::unit_sound::SLK_PATH)?)
                .ok()?;
        let ack =
            w3audio::sound_table::SoundTable::from_slk(&read(w3audio::sound_table::SLK_PATH)?)
                .ok()?;
        let anim = w3audio::anim_sound::AnimSoundTable::from_slk(
            &read(w3audio::anim_sound::SLK_PATH)?,
            &read(w3audio::anim_sound::LOOKUPS_SLK_PATH)?,
        )
        .ok()?;
        let combat = w3audio::sound_table::SoundTable::from_slk_at(
            w3audio::unit_sound::COMBAT_SLK_PATH,
            &read(w3audio::unit_sound::COMBAT_SLK_PATH)?,
        )
        .ok()?;
        Some(SoundTables {
            ui,
            ack,
            anim,
            combat,
            arcs,
        })
    };
    let Some(t) = load() else {
        eprintln!("事件声   : 声音表装载失败，事件声静默（--art 目录缺表？）");
        return std::sync::Arc::new(|_req: &w3render::sound::SoundReq| None);
    };
    println!(
        "事件声   : 单位绑定 {} / 语音 {} / 动画声 {} / 命中声 {} 条已装载",
        t.ui.len(),
        t.ack.len(),
        t.anim.len(),
        t.combat.len()
    );
    // 记忆化缓存（命中与 miss 都记——miss 防每帧翻表）。键 = (请求形,
    // rawcode, 事件/变体)——止血刀顺手按 clippy 提示收进类型别名
    type SoundCache = std::sync::Arc<
        std::sync::Mutex<
            std::collections::BTreeMap<(u8, u32, u32), Option<w3render::sound::SoundData>>,
        >,
    >;
    let cache: SoundCache =
        std::sync::Arc::new(std::sync::Mutex::new(std::collections::BTreeMap::new()));
    // 三形的公共取件：条目 → 首文件 → 级联抽取 → PCM 解码 → 音量换算
    // + 空间三列直译（A5——距离语义在渲染侧按听者算，宿主只带参数）
    let fetch = |entry: &w3audio::sound_table::SoundEntry,
                 arcs: &[Archive]|
     -> Option<w3render::sound::SoundData> {
        let file = entry.files.first()?;
        let path = format!("{}{}", entry.directory_base, file).replace('/', "\\");
        let raw = arcs.iter().rev().find_map(|a| a.read_file(&path).ok())?;
        let pcm = w3audio::pcm::decode(&raw).ok()?;
        Some(w3render::sound::SoundData {
            samples: pcm.samples,
            sample_rate: pcm.sample_rate,
            channels: pcm.channels,
            volume: entry.volume.clamp(0, 127) as f32 / 127.0,
            min_distance: entry.min_distance as f32,
            max_distance: entry.max_distance as f32,
            distance_cutoff: entry.distance_cutoff as f32,
            pan: 0.0,
        })
    };
    let code_of = |rc: u32| String::from_utf8_lossy(&rc.to_be_bytes()).to_string();
    std::sync::Arc::new(move |req: &w3render::sound::SoundReq| {
        use w3render::sound::{AckEvent, SoundReq};
        let key = match *req {
            SoundReq::Ack { rawcode, event } => (
                0,
                rawcode,
                match event {
                    AckEvent::What => 0,
                    AckEvent::Pissed => 1,
                    AckEvent::Yes => 2,
                    AckEvent::YesAttack => 3,
                    AckEvent::Ready => 4,
                },
            ),
            SoundReq::Died { rawcode } => (1, rawcode, 0),
            SoundReq::Hit { attacker, target } => (2, attacker, target),
            SoundReq::Swing { rawcode } => (3, rawcode, 0),
        };
        if let Some(hit) = cache.lock().unwrap().get(&key) {
            return hit.clone();
        }
        let resolved = (|| -> Option<w3render::sound::SoundData> {
            match *req {
                SoundReq::Ack { rawcode, event } => {
                    let base = t.ui.get(&code_of(rawcode))?.sound_set.clone()?;
                    let entry = t.ack.get_event_ci(&base, ack_event(event))?;
                    fetch(entry, &t.arcs)
                }
                SoundReq::Died { rawcode } => {
                    let base = t.ui.get(&code_of(rawcode))?.sound_set.clone()?;
                    fetch(t.anim.death(&base)?, &t.arcs)
                }
                SoundReq::Swing { rawcode } => {
                    // 出手声（A3d 余量）：attack_swing 简式（裸 Attack1/2 行
                    // 主流）；类行（AncientProtector 独家 Melee/MissileAttack）
                    // 与远程档选音归 AUDIO §4.6 余量（weapTp 接线后补）
                    let base = t.ui.get(&code_of(rawcode))?.sound_set.clone()?;
                    fetch(t.anim.attack_swing(&base)?, &t.arcs)
                }
                SoundReq::Hit { attacker, target } => {
                    let (atk, tgt) = (code_of(attacker), code_of(target));
                    let material = t.ui.get(&tgt)?.armor?;
                    // 主槽无武器音（法师/工人族）试副槽；受方材质未知 = 无声
                    t.ui.attack(
                        &t.combat,
                        &atk,
                        w3audio::unit_sound::WeaponSlot::Primary,
                        material,
                    )
                    .or_else(|| {
                        t.ui.attack(
                            &t.combat,
                            &atk,
                            w3audio::unit_sound::WeaponSlot::Secondary,
                            material,
                        )
                    })
                    .and_then(|e| fetch(e, &t.arcs))
                }
            }
        })();
        cache.lock().unwrap().insert(key, resolved.clone());
        resolved
    })
}

/// 声音面四表 + 级联的合体（探针闭包捕获用）
#[allow(dead_code)]
struct SoundTables {
    ui: w3audio::unit_sound::UnitSoundTable,
    ack: w3audio::sound_table::SoundTable,
    anim: w3audio::anim_sound::AnimSoundTable,
    combat: w3audio::sound_table::SoundTable,
    arcs: Vec<Archive>,
}

#[cfg(test)]
mod sound_tests;
