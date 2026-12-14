//! menuflow·装载屏（屏 1 `CLoading`）视觉资产、地图元数据与进度条驱动承载
//! （LOADING-SCREEN-W 2026-12-14，菜单台账 R242；纯消费既有证据，零新取证）。
//!
//! 证据契约（全部在库）：
//! - **E-0165 增补（MENU-E0165-EV 事实①③）**：`CLoading::slot55`（`FUN_6f2bd430`）
//!   经 `FUN_6f76e060(ecx=地图路径, edx=&w3i, 0,0,0)` 读地图 `.w3i` 并展开 `war3map.wts`
//!   `TRIGSTR_` 键；`+0x1e4` 门式＝`(w3i+0x448 >= 0 || w3i+0x44c[0] != 0) ? 1 : 0`；
//!   自定义路背景路径极性（勘误候选③定谳）＝`+0x448 < 0` 拷贝 `+0x44c` 自定义路径，
//!   `+0x448 >= 0` 走 `FUN_6f701e00` 编号档名；随后 `LoadingBackground`（`+0x188`）
//!   `vt+0xe8` 安装模型。
//! - **E-0165 B2／E-0177 极性勘正**：双分支显隐矩阵（双源定案偏移
//!   `LoadingCustomPanel=+0x194`、`LoadingMeleePanel=+0x1a4`；`vt+0xd4`=显示、
//!   `vt+0xd0`=隐藏）：`+0x1e4 != 0` 显 `LoadingCustomPanel` 隐 `LoadingMeleePanel`；
//!   `+0x1e4 == 0` 显 `LoadingMeleePanel` 隐 `LoadingCustomPanel`。
//! - **E-0238 事实①–⑦＋增补（MENU-EV3 §L5/L6）**：
//!   - 预算算式（事实⑦）：`+0x1f0 = clamp(Σ(题/副题/正文长) * 0.1 + 3.0, <= 300.0)`；
//!   - 进度条值链（事实①②③）：复用单源 [`crate::loadsrc::progress::LoadingProgress`]，
//!     满标度 `DAT_6fbe56bc`＝`LoadBar.mdx` 首序列 `Birth` 时长标量（`end - start`）。
//! - **E-0287 增补二 事实⑫／blight-ev6 G4.c**：近战路背景经皮肤键
//!   `"LoadingMeleeBackground"`（`War3Skins.txt`）解析，进度条经 `"LoadingProgressBar"`
//!   解析（`UI\Glues\Loading\LoadBar\LoadBar.mdl`→`.mdx`）。
//! - **E-0304 增补六 事实㊳／E-0306**：UI 精灵模型共享正交域 `[0, 0.8] × [0, 0.6]`、
//!   `z ∈ [500, -500]`（`ortho_e0233` + `ndc_z_unit_range`）。
//!
//! 显式沿留（不猜不冒充）：
//! - `FUN_6f701e00` 预设装载屏编号映射表（`screen_index >= 0`）未全表取证：命中时落
//!   结构化行 `LOADING-PRESET-FALLBACK` 并以 `Load-Generic.mdx` 承载。
//! - `LoadingText` 折行截断 `FUN_6f2a23d0` 与近战玩家槽带（屏 22 `CLoadingPlayerSlot`）
//!   的逐行实渲染沿留后续刀。

use std::path::{Path, PathBuf};

use crate::audio::NameResolver;
use crate::fdf::cframe::FrameArena;
use crate::glue::loadingpump::budget_from_texts;
use crate::loadsrc::progress::LoadingProgress;
use crate::mapload::w3i::{parse_w3i_info, W3I_SEGMENTS_FULL};
use crate::mapload::wts::WtsTable;
use crate::mapload::MapArchive;
use crate::model::MdlxModel;
use crate::mpq::chain::ArchiveChain;
use crate::render::anima::VertexNodeMap;
use crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;
use crate::render::{ModelMesh, RuntimeText, Skeleton, TexturePayload, WidgetRenderOverlay};

/// 缺省通用装载屏模型路径（`war3.mpq`，`screen_index >= 0` 编号表未全证时的结构化承载）。
pub const DEFAULT_GENERIC_LOADING_BG: &str = "UI\\Glues\\Loading\\Load-Generic\\Load-Generic.mdx";
/// 缺省近战随机种族装载屏模型路径（`War3Skins.txt [Default] LoadingMeleeBackground`）。
pub const DEFAULT_MELEE_LOADING_BG: &str =
    "UI\\Glues\\Loading\\Multiplayer\\Load-Multiplayer-Random.mdx";
/// 缺省进度条模型路径（`War3Skins.txt [Default] LoadingProgressBar`）。
pub const DEFAULT_LOADING_BAR_MODEL: &str = "UI\\Glues\\Loading\\LoadBar\\LoadBar.mdx";
/// `Loading.fdf` 声明的 `LoadingBar` `SetPoint BOTTOMLEFT, "Loading", BOTTOMLEFT, 0.0, 0.0025`。
pub const LOADING_BAR_OFFSET_Y_UI: f32 = 0.0025;

/// 单个装载屏 MDX 精灵模型资产（背景或进度条；CPU 侧网格/纹理/骨架快照）。
pub struct LoadingSpriteAsset {
    pub source_path: String,
    pub model: MdlxModel,
    pub mesh: ModelMesh,
    pub textures: Vec<TexturePayload>,
    pub skeleton: Option<Skeleton>,
    pub vertex_nodes: VertexNodeMap,
    /// `SEQS[0]` 时长毫秒（`end - start`；`LoadBar.mdx` = `26800 - 3333 = 23467.0`）。
    pub seq0_duration_ms: f32,
}

/// 地图 `.w3i`＋`.wts` 提取出的装载屏元数据（纯数据面，不依赖 GPU，可单测）。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadingMapMeta {
    /// `+0x1e4` 门结果：`screen_index >= 0 || !custom_screen_path.is_empty()`（E-0165 增补事实③）。
    pub custom_screen_present: bool,
    /// w3i `+0x448` 装载屏选择域（`< 0` 表示自定义或近战；`>= 0` 表示预设编号）。
    pub screen_index: i32,
    /// w3i `+0x44c` 自定义装载屏路径（如 DotA `LoadingScreen.mdx`）。
    pub custom_screen_path: String,
    /// w3i `+0x550` 标题（经 `war3map.wts` `TRIGSTR_` 展开 → `LoadingTitleText`）。
    pub title: String,
    /// w3i `+0x5b1` 副标题（经 `war3map.wts` 展开 → `LoadingSubtitleText`）。
    pub subtitle: String,
    /// w3i `+0x642` 正文（经 `war3map.wts` 展开 → `LoadingText`）。
    pub text: String,
    /// w3i `+0x08` 地图名（经 `war3map.wts` 展开 → `LoadingMeleeMapName`）。
    pub melee_map_name: String,
    /// `+0x1f0` 预算秒数（自定义路＝三段正文和 `budget_from_texts`；近战路＝3.0f；E-0238 事实⑦）。
    pub budget_secs: f32,
}

impl Default for LoadingMapMeta {
    fn default() -> Self {
        Self {
            custom_screen_present: false,
            screen_index: -1,
            custom_screen_path: String::new(),
            title: String::new(),
            subtitle: String::new(),
            text: String::new(),
            melee_map_name: String::new(),
            budget_secs: budget_from_texts(&[]),
        }
    }
}

impl LoadingMapMeta {
    /// 从 `.w3i` 字节与可选 `.wts` 串表解析装载屏元数据（对齐 `FUN_6f2bd430`＋`FUN_6f76e060`）。
    pub fn from_w3i_and_wts(w3i_bytes: &[u8], wts: Option<&WtsTable>) -> Option<Self> {
        let info = parse_w3i_info(w3i_bytes, W3I_SEGMENTS_FULL).ok()?;
        let expand = |raw: &[u8]| -> String {
            let s = String::from_utf8_lossy(raw).into_owned();
            match wts {
                Some(t) => t.expand_in_place(&s),
                None => s,
            }
        };
        let screen_index = info.u32_448.map(|v| v as i32).unwrap_or(-1);
        let custom_screen_path = info
            .cstr_44c
            .as_deref()
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default();
        // E-0165 增补（MENU-E0165-EV 事实③）：
        // `+0x1e4 = (screen_index >= 0 || custom_path[0] != 0) ? 1 : 0`。
        let custom_screen_present = screen_index >= 0 || !custom_screen_path.is_empty();
        let title = info.cstr_550.as_deref().map(&expand).unwrap_or_default();
        let subtitle = info.cstr_5b1.as_deref().map(&expand).unwrap_or_default();
        let text = info.cstr_642.as_deref().map(&expand).unwrap_or_default();
        let melee_map_name = expand(&info.cstr_08);
        let budget_secs = if custom_screen_present {
            budget_from_texts(&[title.as_str(), subtitle.as_str(), text.as_str()])
        } else {
            budget_from_texts(&[])
        };
        Some(Self {
            custom_screen_present,
            screen_index,
            custom_screen_path,
            title,
            subtitle,
            text,
            melee_map_name,
            budget_secs,
        })
    }
}

/// 屏 1 (`CLoading`) 运行期视觉与进度状态（挂于 [`super::runtime::MenuRuntime`]）。
pub struct LoadingVisualState {
    pub map_path: Option<String>,
    pub meta: LoadingMapMeta,
    pub background: Option<LoadingSpriteAsset>,
    pub bar: Option<LoadingSpriteAsset>,
    /// E-0238 事实①②③ 进度值生产链单源。
    pub progress: LoadingProgress,
    /// 当前 GPU 缓存失效版本号（每次重装配递增）。
    pub asset_epoch: u64,
    /// 最近一次步进出的 `LoadBar.mdx` `Birth` 序列帧内毫秒（`[0 .. full_scale]`）。
    pub bar_frame_ms: i64,
}

impl LoadingVisualState {
    /// 装配屏 1 装载屏视觉资产（地图 `.w3i`/`.wts` → `+0x1e4` 双分支 → 背景模型 → 进度条模型）。
    pub fn assemble(
        map_path: Option<&str>,
        chain: &mut ArchiveChain,
        gamedir: &Path,
        skin_resolver: &dyn NameResolver,
        epoch: u64,
    ) -> Self {
        let mut map_archive = map_path
            .and_then(|p| resolve_map_disk_path(gamedir, p))
            .and_then(|disk| MapArchive::open(&disk).ok());

        let meta = map_archive
            .as_mut()
            .and_then(|arch| {
                let w3i = arch.read(b"war3map.w3i").ok()?;
                let wts = arch.read(b"war3map.wts").ok().map(|b| WtsTable::parse(&b));
                LoadingMapMeta::from_w3i_and_wts(&w3i, wts.as_ref())
            })
            .unwrap_or_default();

        // 1. 解析背景模型路径（E-0165 增补事实③ 极性定谳＋blight-ev6 G4.c 近战皮肤键）。
        let bg_path = if meta.custom_screen_present {
            if meta.screen_index < 0 {
                meta.custom_screen_path.clone()
            } else {
                println!(
                    "LOADING-PRESET-FALLBACK screen_index={} path={} (FUN_6f701e00 预设编号表未全证；以通用装载屏承载)",
                    meta.screen_index, DEFAULT_GENERIC_LOADING_BG
                );
                DEFAULT_GENERIC_LOADING_BG.to_string()
            }
        } else {
            skin_resolver
                .resolve("LoadingMeleeBackground")
                .unwrap_or_else(|| DEFAULT_MELEE_LOADING_BG.to_string())
        };

        let background =
            load_loading_sprite("LOADING-BG", &bg_path, map_archive.as_mut(), chain, gamedir)
                .or_else(|| {
                    if bg_path != DEFAULT_GENERIC_LOADING_BG {
                        load_loading_sprite(
                            "LOADING-BG-FALLBACK",
                            DEFAULT_GENERIC_LOADING_BG,
                            None,
                            chain,
                            gamedir,
                        )
                    } else {
                        None
                    }
                });

        // 2. 进度条模型（FUN_6f2bd430 L131-133＋War3Skins.txt LoadingProgressBar）。
        let bar_path = skin_resolver
            .resolve("LoadingProgressBar")
            .unwrap_or_else(|| DEFAULT_LOADING_BAR_MODEL.to_string());
        let bar =
            load_loading_sprite("LOADING-BAR", &bar_path, None, chain, gamedir).or_else(|| {
                if bar_path != DEFAULT_LOADING_BAR_MODEL {
                    load_loading_sprite(
                        "LOADING-BAR-FALLBACK",
                        DEFAULT_LOADING_BAR_MODEL,
                        None,
                        chain,
                        gamedir,
                    )
                } else {
                    None
                }
            });

        let full_scale = bar
            .as_ref()
            .map(|b| b.seq0_duration_ms)
            .filter(|&d| d > 0.0)
            .unwrap_or(1.0);
        let mut progress = LoadingProgress::new(full_scale);
        progress.set_ready(true);

        println!(
            "LOADING-VISUAL assembled map={} custom={} screen_index={} bg={} bar={} full_scale_ms={:.0} budget={:.1} title_len={} subtitle_len={} text_len={} (E-0165 增补事实③＋E-0238 满标度)",
            map_path.unwrap_or("none"),
            meta.custom_screen_present,
            meta.screen_index,
            background
                .as_ref()
                .map(|b| b.source_path.as_str())
                .unwrap_or("none"),
            bar.as_ref().map(|b| b.source_path.as_str()).unwrap_or("none"),
            full_scale,
            meta.budget_secs,
            meta.title.len(),
            meta.subtitle.len(),
            meta.text.len(),
        );

        Self {
            map_path: map_path.map(str::to_string),
            meta,
            background,
            bar,
            progress,
            asset_epoch: epoch,
            bar_frame_ms: 0,
        }
    }

    /// 将 `+0x1e4` 双分支显隐矩阵写入屏 1 帧树（E-0165 B2＋E-0177 极性勘正＋双源定案偏移）：
    /// - `custom_screen_present == true`：显 `LoadingCustomPanel`、隐 `LoadingMeleePanel`；
    /// - `custom_screen_present == false`：显 `LoadingMeleePanel`、隐 `LoadingCustomPanel`。
    pub fn apply_panel_visibility(&self, arena: &mut FrameArena) {
        let show_custom = self.meta.custom_screen_present;
        set_frame_visible(arena, "LoadingCustomPanel", show_custom);
        set_frame_visible(arena, "LoadingMeleePanel", !show_custom);
    }

    /// 将地图装载文本覆写写入控件叠层（E-0165 B2 `LoadingTitleText`/`LoadingSubtitleText`/
    /// `LoadingText`/`LoadingMeleeMapName`）。
    pub fn apply_runtime_text(&self, arena: &FrameArena, ov: &mut WidgetRenderOverlay<'_>) {
        if self.meta.custom_screen_present {
            insert_text_if_found(arena, ov, "LoadingTitleText", &self.meta.title);
            insert_text_if_found(arena, ov, "LoadingSubtitleText", &self.meta.subtitle);
            insert_text_if_found(arena, ov, "LoadingText", &self.meta.text);
        } else {
            insert_text_if_found(arena, ov, "LoadingMeleeMapName", &self.meta.melee_map_name);
        }
    }

    /// 喂入 E-0238 时间片（`FUN_6f2b3590` → `FUN_6f2b4fd0` 语义单源）。
    pub fn pump_slice(&mut self, slice: f32) {
        self.progress.pump(slice);
    }

    /// 推进一帧补间显示值并返回 `LoadBar.mdx` `Birth` 序列帧内毫秒（`FUN_6f2c1360` 单源）。
    pub fn step_bar_frame_ms(&mut self) -> i64 {
        let val = self.progress.step();
        let ms = val.round().max(0.0) as i64;
        self.bar_frame_ms = ms;
        ms
    }

    /// 将目标与显示推进至满标度（装配终结前最后一帧呈现满进度条）。
    pub fn snap_full(&mut self) {
        self.progress.pump(1.0);
        loop {
            let (_, displayed) = self.progress.raw();
            if displayed >= crate::loadsrc::progress::PROGRESS_FULL {
                break;
            }
            let _ = self.progress.step();
        }
        self.bar_frame_ms = self.progress.value(true).round().max(0.0) as i64;
    }
}

fn set_frame_visible(arena: &mut FrameArena, name: &str, visible: bool) {
    if let Some(fid) = arena.find_child(name) {
        if visible {
            arena.body_mut(fid).flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
        } else {
            arena.body_mut(fid).flags_c |= SLOT9_GUARD_VISIBLE_MASK;
        }
    }
}

fn insert_text_if_found(
    arena: &FrameArena,
    ov: &mut WidgetRenderOverlay<'_>,
    name: &str,
    text: &str,
) {
    if let Some(fid) = arena.find_child(name) {
        ov.runtime_text.insert(
            fid,
            RuntimeText {
                text: text.to_string(),
                valign: None,
            },
        );
    }
}

/// 将地图路径解析为磁盘路径：已存在直接用，否则相对 `gamedir` 拼接。
pub fn resolve_map_disk_path(gamedir: &Path, raw: &str) -> Option<PathBuf> {
    let direct = PathBuf::from(raw);
    if direct.is_file() {
        return Some(direct);
    }
    let rel = gamedir.join(raw);
    if rel.is_file() {
        return Some(rel);
    }
    None
}

/// 读取模型字节（地图 MPQ 优先→游戏 MPQ 链；`.mdl` 自动尝试 `.mdx` 变体，E-0183 同源）。
fn read_model_bytes(
    path: &str,
    map_archive: Option<&mut MapArchive>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<(String, Vec<u8>)> {
    let candidates = model_path_candidates(path);
    if let Some(arch) = map_archive {
        for cand in &candidates {
            if let Ok(bytes) = arch.read(cand.as_bytes()) {
                return Some((cand.clone(), bytes));
            }
        }
    }
    for cand in &candidates {
        if let Ok(bytes) = super::runtime::chain_read(chain, gamedir, cand) {
            return Some((cand.clone(), bytes));
        }
    }
    None
}

fn model_path_candidates(path: &str) -> Vec<String> {
    let mut out = vec![path.to_string()];
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".mdl") {
        out.push(format!("{}mdx", &path[..path.len() - 3]));
    } else if !lower.ends_with(".mdx") {
        out.push(format!("{path}.mdx"));
    }
    out
}

/// 解码装载屏模型贴图（地图 MPQ 优先→游戏 MPQ 链；`.tga` 走 `crate::tga::decode`，
/// `.blp` 走 `crate::assetflow::decode_blp_bytes`——与 `minimap.rs` 同源单源复用）。
fn decode_sprite_texture(
    path: &str,
    mut map_archive: Option<&mut MapArchive>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Result<TexturePayload, String> {
    let raw = map_archive
        .as_mut()
        .and_then(|arch| arch.read(path.as_bytes()).ok())
        .or_else(|| super::runtime::chain_read(chain, gamedir, path).ok())
        .ok_or_else(|| format!("missing texture {path}"))?;

    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".tga") {
        let img = crate::tga::decode(&raw).map_err(|e| format!("tga: {e:?}"))?;
        let mut rgba = img.bgra;
        for px in rgba.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        return Ok(TexturePayload {
            width: img.width as u32,
            height: img.height as u32,
            rgba,
        });
    }
    let surface = crate::assetflow::decode_blp_bytes(&raw, 0).map_err(|e| format!("blp: {e:?}"))?;
    let rgba = crate::render::rgba8_payload(&surface.pixels, 0)
        .map_err(|e| format!("rgba8_payload: {e:?}"))?;
    Ok(TexturePayload {
        width: surface.width,
        height: surface.height,
        rgba,
    })
}

fn load_loading_sprite(
    tag: &str,
    path: &str,
    mut map_archive: Option<&mut MapArchive>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<LoadingSpriteAsset> {
    let (resolved_path, bytes) =
        read_model_bytes(path, map_archive.as_deref_mut(), chain, gamedir)?;
    let model = match crate::model::parse(&bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("{tag}-PARSE-FAILED path={resolved_path} detail={e:?}");
            return None;
        }
    };
    let mesh = ModelMesh::build_menu(&model);
    let mut textures = Vec::with_capacity(mesh.texture_paths.len());
    let mut tex_fail = 0usize;
    for tpath in &mesh.texture_paths {
        match decode_sprite_texture(tpath, map_archive.as_deref_mut(), chain, gamedir) {
            Ok(tp) => textures.push(tp),
            Err(e) => {
                tex_fail += 1;
                println!("{tag}-TEX-FAIL path={tpath} detail={e}");
                textures.push(TexturePayload {
                    width: 1,
                    height: 1,
                    rgba: vec![255, 255, 255, 255],
                });
            }
        }
    }
    let skeleton = Skeleton::build(&model);
    let vertex_nodes =
        crate::render::anima::resolve_vertex_nodes(&model, &skeleton).unwrap_or_default();
    let seq0_duration_ms = model
        .sequences
        .first()
        .map(|s| s.interval.1.saturating_sub(s.interval.0) as f32)
        .unwrap_or(0.0);
    println!(
        "{tag}-OK path={resolved_path} geosets={} parts={} tex={} tex_fail={} seq0_ms={:.0}",
        model.geosets.len(),
        mesh.parts.len(),
        textures.len(),
        tex_fail,
        seq0_duration_ms
    );
    Some(LoadingSpriteAsset {
        source_path: resolved_path,
        model,
        mesh,
        textures,
        skeleton: Some(skeleton),
        vertex_nodes,
        seq0_duration_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loadsrc::progress::{SLICE_005, SLICE_MAP, SLICE_START, SLICE_STEP};
    use crate::menuflow::{assemble, MenuConfig, PrefsStoreKind};

    const CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );
    const DOTA_REL: &str = r"Maps\DotA v6.83d.w3x";

    fn corpus_ready() -> bool {
        let root = Path::new(CORPUS);
        root.join("War3.mpq").is_file() && root.join(DOTA_REL).is_file()
    }

    fn assemble_menu() -> crate::menuflow::runtime::MenuRuntime {
        let cfg = MenuConfig {
            datadir: Some(CORPUS.to_string()),
            prefs_store: PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        assemble::assemble(&cfg).expect("assemble menu")
    }

    /// DotA 地图切入屏 1：`+0x1e4=1`、4 张 TGA 实解码、`LoadBar.mdx` 23467ms、面板显隐矩阵。
    #[test]
    fn dota_loading_screen_models_and_panel_visibility() {
        if !corpus_ready() {
            println!("SKIP_ENV dota_loading_screen: corpus or DotA map missing");
            return;
        }
        let mut m = assemble_menu();
        m.loading_map_path_pending = Some(DOTA_REL.to_string());
        m.switch_with_audio(1, "test-dota-loading");

        assert_eq!(m.rt.mgr.current, Some(1));
        let rt = m.loading.as_ref().expect("LoadingScreenRt 懒建");
        assert!(
            rt.loading_active,
            "DotA 自定义装载屏 ⇒ +0x1e4 loading_active=true"
        );

        let vis = m.loading_visual.as_ref().expect("LoadingVisualState 装配");
        let bg = vis.background.as_ref().expect("LoadingScreen.mdx 已装载");
        assert_eq!(bg.source_path, "LoadingScreen.mdx");
        assert_eq!(bg.textures.len(), 4);
        for (i, tex) in bg.textures.iter().enumerate() {
            assert!(
                tex.width >= 256 && tex.height >= 256,
                "DotA TGA[{i}] 须真实解码（实得 {}x{}）",
                tex.width,
                tex.height
            );
        }

        let bar = vis.bar.as_ref().expect("LoadBar.mdx 已装载");
        assert!((bar.seq0_duration_ms - 23467.0).abs() < 1e-3);
        assert_eq!(bar.textures.len(), 5);
        assert!(bar.textures.iter().all(|t| t.width > 1 && t.height > 1));

        let custom_id = m.rt.mgr.arena.find_child("LoadingCustomPanel").unwrap();
        let melee_id = m.rt.mgr.arena.find_child("LoadingMeleePanel").unwrap();
        assert_eq!(
            m.rt.mgr.arena.body(custom_id).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0,
            "+0x1e4!=0 ⇒ LoadingCustomPanel 可见"
        );
        assert_ne!(
            m.rt.mgr.arena.body(melee_id).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0,
            "+0x1e4!=0 ⇒ LoadingMeleePanel 隐藏"
        );
    }

    /// 无自定义装载屏（近战路 `+0x1e4 == 0`）：`LoadingMeleePanel` 显、`LoadingCustomPanel` 隐。
    #[test]
    fn melee_default_loading_panel_visibility_and_progress() {
        if !corpus_ready() {
            println!("SKIP_ENV melee_default_loading: corpus missing");
            return;
        }
        let mut m = assemble_menu();
        m.switch_with_audio(1, "test-melee-loading");

        let rt = m.loading.as_ref().expect("LoadingScreenRt 懒建");
        assert!(!rt.loading_active);
        assert!((rt.budget - 3.0).abs() < 1e-6);

        let custom_id = m.rt.mgr.arena.find_child("LoadingCustomPanel").unwrap();
        let melee_id = m.rt.mgr.arena.find_child("LoadingMeleePanel").unwrap();
        assert_ne!(
            m.rt.mgr.arena.body(custom_id).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0
        );
        assert_eq!(
            m.rt.mgr.arena.body(melee_id).flags_c & SLOT9_GUARD_VISIBLE_MASK,
            0
        );

        let mut prev_ms = 0i64;
        for s in [SLICE_START, SLICE_MAP, SLICE_STEP, SLICE_005, SLICE_STEP] {
            m.pump_loading_progress(s);
            let cur = m.loading_visual.as_mut().unwrap().step_bar_frame_ms();
            assert!(cur >= prev_ms);
            prev_ms = cur;
        }
        assert!(prev_ms > 0);
        m.snap_loading_progress_full();
        assert_eq!(m.loading_visual.as_ref().unwrap().bar_frame_ms, 23467);
    }

    /// 屏 11 倒计时完成端到端闭环：切屏 1 → 自动装配 DotA 装载屏资产＋`play_handoff`＋刷新帧。
    #[test]
    fn lan_countdown_completion_populates_loading_screen_and_handoff() {
        if !corpus_ready() {
            println!("SKIP_ENV lan_countdown_loading: corpus or DotA map missing");
            return;
        }
        let mut m = assemble_menu();
        m.switch_with_audio(11, "test-enter-chatroom");
        if let Some(chat) = m.lan_chatroom.as_mut() {
            chat.return_screen = 8;
            chat.map_path = Some(DOTA_REL.to_string());
            chat.game_name = "DotA Test".to_string();
            chat.countdown.arm();
        }
        m.pending_chatroom_start = Some(
            crate::menuflow::lan::countdown::PendingChatroomStart::Host { game_type_flags: 1 },
        );
        m.rt.arm_case_timer(
            11,
            crate::menuflow::lan::countdown::COUNTDOWN_TICK_CASE,
            crate::glue::cases::FN_COUNTDOWN_ARM,
            crate::menuflow::lan::countdown::COUNTDOWN_STEP_SECS,
            0.0,
        );

        for sec in 1..=6 {
            m.pump_case_timers(sec as f64);
        }

        assert_eq!(m.rt.mgr.current, Some(1), "倒计时完成切入屏 1 装载屏");
        assert!(m.play_handoff.is_some(), "世界交接载荷在案");
        let vis = m
            .loading_visual
            .as_ref()
            .expect("倒计时完成后自动装配 DotA 装载屏视觉资产");
        assert!(vis.meta.custom_screen_present);
        assert_eq!(
            vis.background.as_ref().map(|b| b.source_path.as_str()),
            Some("LoadingScreen.mdx")
        );
        assert!(vis.bar.is_some());
        assert!(
            m.frame.is_some(),
            "pump_case_timers 尾 refresh() 已产出屏 1 帧"
        );
    }
}
