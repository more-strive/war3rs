//! menuflow 装配（语料→静态面→15 屏→音频→背景模型→弹窗层→boot 入屏）。
//!
//! 来源=game_client/menu.rs `assemble`（首批四屏版）扩至 `SUPPORTED_SCREENS`
//! 15 屏（menu_preview 既有支持域）+ menu_preview 背景模型/精灵层/录音后端
//! 能力并入。工程装配面，证据契约见 `menuflow.rs` 档头。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[cfg(feature = "fontraster")]
use super::runtime::FontRuntime;
use super::runtime::{chain_read, walk_and_load, MenuRuntime, ScreenVisual};
use super::{AudioBackendBox, MenuPrefsStore, PrefsStoreKind};
use crate::audio::{AudioDirector, LoopFrameState, NameResolver, NullBackend};
use crate::fdf::cframe::{def_node_from_tree, FrameId};
use crate::fdf::dfa::Dfa;
use crate::fdf::layout::LayoutRect;
use crate::fdf::tree::Definitions;
use crate::fdf::value::ValueFaces;
use crate::glue::builders;
use crate::glue::screenmgr;
use crate::glue::Screens;
use crate::loader::installroot::{open_install_root_default, InstallRootError, OpenedInstallRoot};
use crate::mpq::chain::ArchiveChain;
use crate::pe::PeImage;
use crate::render::DrawList;

use super::{HOST_H, HOST_W};

/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值；FRIZQT＝引擎硬编码回退
/// 字体，E-0096 终裁①）。fontraster 门内校验（门关=字体面整体跳过）。
#[cfg(feature = "fontraster")]
const FRIZQT_LEN: usize = 62_316;
#[cfg(feature = "fontraster")]
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

/// FrameDef 装载路径尾部三模板（E-0010 TOC 之外补载的模板档）。
const EXTRA_TEMPLATE_PATHS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

/// 精灵层装配调用方承载值（E-0233②：`DAT_6fb592f0` 供给=回放嗅探∪档案探测
/// 合并〔E-0138：War3x.mpq 在档→1〕——TFT 安装档案探测缺省 1；与
/// [`AUDIO_VERSION`] 同源同纪律，不另立猜测）。
const SPRITE_LAYER_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// 安装根（E-0218）
// ---------------------------------------------------------------------------

fn print_install_root_error(e: &InstallRootError) {
    let code = match e.fatal_code() {
        Some(c) => format!("{c} (0x{c:x})"),
        None => "none".to_string(),
    };
    let line = e
        .startupstrings_line()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "-".to_string());
    println!("INSTALL-ROOT-ERROR fatal_code={code} startupstrings_line={line} detail={e:?}");
}

/// `--datadir` 目录 → gamedir 形（绝对+反斜杠+尾杠；E-0218 gamedir 形）。
pub(super) fn normalize_gamedir(raw: &str) -> Result<String, String> {
    let path = Path::new(raw);
    if !path.is_dir() {
        return Err(format!("--datadir is not a directory: {raw}"));
    }
    let canon =
        std::fs::canonicalize(path).map_err(|e| format!("--datadir canonicalize({raw}): {e}"))?;
    let mut s = canon.to_string_lossy().into_owned();
    if !s.ends_with(crate::loader::installroot::DIR_SEP) {
        s.push(crate::loader::installroot::DIR_SEP);
    }
    Ok(s)
}

/// 定位→校验→四档开链（E-0218 运行时链；`--datadir` 显式给或 `current_exe`
/// 缺省〔E-0218 R1〕；`registry=true` 走注册表注入分支〔win32 门〕）。
pub(super) fn open_root_with_chain(
    datadir: Option<&str>,
    registry: bool,
) -> Result<(OpenedInstallRoot, ArchiveChain), InstallRootError> {
    let exe_like = match datadir {
        Some(raw) => normalize_gamedir(raw).unwrap_or_else(|msg| {
            eprintln!("ARG-ERROR: {msg}");
            std::process::exit(2);
        }),
        None => std::env::current_exe()
            .map_err(|_| InstallRootError::CurrentExeUnavailable)?
            .to_string_lossy()
            .into_owned(),
    };
    let mut chain = ArchiveChain::new();
    let opened = if registry {
        #[cfg(feature = "win32")]
        {
            let mut store = crate::prefs::win32_registry::Win32Registry::new();
            crate::loader::installroot::open_install_root_with_registry(
                &exe_like, &mut store, &mut chain,
            )?
        }
        #[cfg(not(feature = "win32"))]
        {
            let _ = &exe_like;
            eprintln!(
                "ARG-ERROR: --registry requires a win32-feature build \
                 (rebuild with --features \"render fontraster win32\")"
            );
            std::process::exit(2);
        }
    } else {
        open_install_root_default(&exe_like, &mut chain)?
    };
    let chain_state: Vec<String> = opened
        .chain_ids
        .iter()
        .map(|id| match id {
            Some(n) => format!("node{n}"),
            None => "absent".to_string(),
        })
        .collect();
    println!(
        "INSTALL-ROOT ok base={} source={:?} chain=[{}]",
        opened.root.base(),
        opened.root.source(),
        chain_state.join(", ")
    );
    Ok((opened, chain))
}

// ---------------------------------------------------------------------------
// 字体装配（fontraster 门内；E-0150/E-0217/E-0105/E-0224）
// ---------------------------------------------------------------------------

#[cfg(feature = "fontraster")]
fn assemble_font(chain: &mut ArchiveChain, gamedir: &Path) -> Result<FontRuntime, String> {
    use crate::font::raster::{Align, FreetypeLibrary};
    use crate::loader::installroot::{hex_lower, Sha256};

    let ttf = chain_read(chain, gamedir, "Fonts\\FRIZQT__.TTF")
        .map_err(|e| format!("Fonts\\FRIZQT__.TTF: {e}"))?;
    if ttf.len() != FRIZQT_LEN {
        return Err(format!(
            "FRIZQT__.TTF len {} != E-0105 anchor {FRIZQT_LEN}",
            ttf.len()
        ));
    }
    let mut h = Sha256::new();
    h.update(&ttf);
    let got = hex_lower(&h.finalize());
    if got != FRIZQT_SHA256 {
        return Err(format!(
            "FRIZQT__.TTF sha256 {got} != E-0105 anchor {FRIZQT_SHA256}"
        ));
    }
    let lib = Box::leak(Box::new(
        FreetypeLibrary::init().map_err(|e| format!("FreetypeLibrary::init: {e}"))?,
    ));
    let face = lib
        .new_memory_face(ttf.to_vec())
        .map_err(|e| format!("new_memory_face: {e}"))?;
    let cache = Box::leak(Box::new(std::cell::RefCell::new(
        crate::font::raster::GlyphCache::new(face),
    )));
    let atlas = Box::leak(Box::new(std::cell::RefCell::new(
        crate::font::raster::GlyphAtlas::new(super::ATLAS_PAGE_SIZE),
    )));
    let mut cache_probe = cache.borrow_mut();
    let probe = cache_probe
        .layout_line("Warcraft III", 16, f32::INFINITY, Align::Left)
        .map_err(|e| format!("layout_line probe: {e}"))?;
    drop(cache_probe);
    let probe_provider = crate::render::AtlasGlyphProvider::new(cache, atlas, 0);
    let probe_quads = crate::render::text_markup_quads_e0224(
        "Warcraft III",
        16,
        0,
        crate::font::MarkupAlign::Left,
        f32::INFINITY,
        [1.0; 4],
        [0.0; 2],
        16.0,
        super::MENU_Y_SCALE,
        &probe_provider,
    );
    println!(
        "FONT ok face=FRIZQT__.TTF len={FRIZQT_LEN} sha256={got} upem={} probe=\"Warcraft III\"@16 width={:.3} glyph-quads={} atlas-pages={} placements={}",
        cache.borrow().face().metrics().units_per_em,
        probe.width,
        probe_quads.len(),
        probe_provider.page_count(),
        probe_provider.placements(),
    );
    // CJK face（用户令 2026-11-19「跟随本机实测行为」：本安装 dz_w3_plugin/
    // version.dll 运行期字体钩=字体面还原依据——E-0275③ 装配带
    // `DAT_6fbb9ca8!=0` 字体名覆写死支的运行期真值；FDF 帧名 miss→dfst
    // 接管）。尺寸锚=e0275① 资源面 dfst-m3u.ttf=6221576B；装载失败=结构化
    // 行降级回 FRIZQT（豆腐面如实）。
    let cjk_cache = match chain_read(chain, gamedir, "Fonts\\dfst-m3u.ttf") {
        Ok(bytes) if bytes.len() == 6_221_576 => match lib.new_memory_face(bytes.to_vec()) {
            Ok(face) => {
                let leaked: &'static mut std::cell::RefCell<
                    crate::font::raster::GlyphCache<'static>,
                > = Box::leak(Box::new(std::cell::RefCell::new(
                    crate::font::raster::GlyphCache::new(face),
                )));
                let cell: &'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>> =
                    leaked;
                let probe_cjk =
                    cell.borrow_mut()
                        .layout_line("单人模式", 16, f32::INFINITY, Align::Left);
                match probe_cjk {
                    Ok(p) if p.width > 0.0 => {
                        println!(
                            "CJK-FACE ok file=Fonts\\dfst-m3u.ttf len=6221576 probe=\"单人模式\"@16 width={:.3} (dfst 接管=运行期钩机械重建——用户令 2026-11-19)",
                            p.width
                        );
                        Some(cell)
                    }
                    other => {
                        println!(
                            "CJK-FACE-MISS reason=cjk-probe-failed detail={other:?} (栅格无产出——降级 FRIZQT)"
                        );
                        None
                    }
                }
            }
            Err(e) => {
                println!("CJK-FACE-MISS reason=new-memory-face detail={e}");
                None
            }
        },
        Ok(bytes) => {
            println!(
                "CJK-FACE-MISS reason=size-mismatch len={} expected=6221576 (e0275① 资源面锚)",
                bytes.len()
            );
            None
        }
        Err(e) => {
            println!("CJK-FACE-MISS reason=chain-read detail={e}");
            None
        }
    };
    // 三档扩展 chat face（MENU-EV10 契约①／MENU-EV11 契约①：`[ChatFonts]`
    // 1=dffn_b31/3=tt5500m_/4=DFHeiMd——EV11 §A.4 war3.mpq 六件全解大小钉；
    // 产品 MPQ 链 0x08 PKWARE DCL 扇区通道（E-0025 explode 单源，EV11 §A.3
    // 双件标定 MATCH）。长度门沿 dfst 先例（哈希/cmap 核验归测试件 EV11
    // §A.4/§A.5 钉）；装载失败=结构化缺档行，路由走可用性降级链。
    let chat_extra: [Option<&'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>>>;
        3] = [
        ("Fonts\\dffn_b31.ttf", 4_418_256usize),
        ("Fonts\\tt5500m_.ttf", 5_034_348),
        ("Fonts\\DFHeiMd.ttf", 1_603_592),
    ]
    .map(|(path, len)| match chain_read(chain, gamedir, path) {
        Ok(bytes) if bytes.len() == len => match lib.new_memory_face(bytes) {
            Ok(face) => {
                let cell: &'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>> =
                    Box::leak(Box::new(std::cell::RefCell::new(
                        crate::font::raster::GlyphCache::new(face),
                    )));
                println!("CHAT-FACE ok file={path} len={len}");
                Some(cell)
            }
            Err(e) => {
                println!("CHAT-FACE-MISS face={path} reason=new-memory-face detail={e}");
                None
            }
        },
        Ok(bytes) => {
            println!(
                "CHAT-FACE-MISS face={path} reason=size-mismatch len={} expected={len}",
                bytes.len()
            );
            None
        }
        Err(e) => {
            println!("CHAT-FACE-MISS face={path} reason=chain-read detail={e}");
            None
        }
    });
    Ok(FontRuntime {
        cache,
        cjk_cache,
        chat_extra,
        atlas,
        file: "Fonts\\FRIZQT__.TTF",
    })
}

// ---------------------------------------------------------------------------
// 音频解析器（E-0029/E-0129：War3Patch.mpq war3skins 只读流）
// ---------------------------------------------------------------------------

pub(crate) struct PatchResolver {
    pub flow: Option<crate::assetflow::AssetFlow>,
}

impl NameResolver for PatchResolver {
    fn resolve(&self, name: &str) -> Option<String> {
        self.flow.as_ref().and_then(|f| f.resolve_hit(name).ok())
    }
}

/// E-0127 批量应用链的七条 AudioApply（FUN_6f026df0 → FUN_6f023240）。
pub(super) fn apply_loaded_audio_preferences(
    rt: &mut crate::glue::evtrt::EventRuntime,
    director: &mut AudioDirector<impl crate::audio::AudioBackend, impl NameResolver>,
) {
    use crate::prefs::{apply_action, ApplyAction, ApplySink, BATCH_APPLY_ORDER};

    let mut sink = ApplySink::default();
    for id in BATCH_APPLY_ORDER {
        if apply_action(id) == Some(&ApplyAction::AudioApply) {
            if let Some(toggle) = rt
                .prefs
                .apply_loaded(&rt.probe, id as i32, &mut sink)
                .and_then(|outcome| outcome.audio)
            {
                director.apply_audio_toggle(toggle);
            }
        }
    }
}

fn open_patch_resolver(base: &Path) -> PatchResolver {
    let mpq = base.join("War3Patch.mpq");
    let flow = (|| -> std::io::Result<crate::assetflow::AssetFlow> {
        let mut archive = crate::mpq::Archive::open(&mpq)?;
        let crypt = crate::mpq::CryptTable::new();
        let skins = archive.read_file(&crypt, b"UI\\war3skins.txt")?;
        let mut flow = crate::assetflow::AssetFlow::open(&[mpq])?;
        flow.install_skins_content(&skins);
        Ok(flow)
    })()
    .map_err(|e| {
        println!("AUDIO-RESOLVER patch=miss detail={e} (变体解析全 miss——enter_screen 失败回退原名语义内建)");
        e
    })
    .ok();
    if flow.is_some() {
        println!("AUDIO-RESOLVER patch=war3skins ok");
    }
    PatchResolver { flow }
}

/// E-0304 增补四契约 5：背景模型批场景雾——`UI\MiscData.txt`（链读＝补丁档覆盖序）节 `MenuZFog` 的第
/// [`SPRITE_LAYER_VERSION`] 组（引擎装载器 `FUN_6f2c2d10` 逐键读元组第 `[0x6fb592f0]` 项；本安装＝
/// 线性·起 0·终 7000·密 1·色 (178,178,204)，运行期读数逐字段相等）。档缺席／节缺席／组越界＝`None`
/// （如实承载：有灯无雾）并落诊断行。
fn load_menu_fog(
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<crate::render::model_shading::SceneFog> {
    let path = "UI\\MiscData.txt";
    let fog = match chain_read(chain, gamedir, path) {
        Ok(bytes) => {
            match crate::render::model_shading::SceneFog::from_miscdata(
                &bytes,
                "MenuZFog",
                SPRITE_LAYER_VERSION as usize,
            ) {
                Ok(fog) => {
                    println!(
                        "MODEL3D-BG-FOG ok path={path} section=MenuZFog index={SPRITE_LAYER_VERSION} mode={} start={} end={} density={} color=({},{},{})",
                        fog.mode,
                        fog.start,
                        fog.end,
                        fog.density,
                        (fog.color[0] * 255.0).round() as u32,
                        (fog.color[1] * 255.0).round() as u32,
                        (fog.color[2] * 255.0).round() as u32
                    );
                    Some(fog)
                }
                Err(e) => {
                    println!("MODEL3D-BG-FOG-PENDING reason=parse detail={e} (有灯无雾)");
                    None
                }
            }
        }
        Err(e) => {
            println!("MODEL3D-BG-FOG-PENDING reason=chain-read path={path} detail={e} (有灯无雾)");
            None
        }
    };
    fog
}

/// 模型装配公共路（Background/角层同源——mesh+纹理解码+骨架+组链；
/// 2026-11-19 装配消费刀：自 Background 段抽出，角层 TopLeft/TopRight
/// 复用同路）。
fn assemble_model_art(
    tag: &str,
    m: &crate::model::MdlxModel,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> (
    crate::render::ModelMesh,
    Vec<crate::render::TexturePayload>,
    Option<crate::render::Skeleton>,
    crate::render::anima::VertexNodeMap,
) {
    // 菜单路径构造：层动画表（E-0303 契约 10／11）只接菜单（`build` 留给对局实体路径）。
    let mesh = crate::render::ModelMesh::build_menu(m);
    let mut tex_fail = 0usize;
    let mut textures = Vec::new();
    for path in &mesh.texture_paths {
        let load = super::runtime::chain_read(chain, gamedir, path)
            .map_err(|e| e.to_string())
            .and_then(|raw| {
                crate::assetflow::decode_blp_bytes(&raw, 0).map_err(|e| format!("{e:?}"))
            })
            .and_then(|surface| {
                let w = surface.width;
                let h = surface.height;
                crate::render::rgba8_payload(&surface.pixels, 0)
                    .map(move |rgba| (w, h, rgba))
                    .map_err(|e| format!("{e:?}"))
            });
        match load {
            Ok((w, h, rgba)) => textures.push(crate::render::TexturePayload {
                width: w,
                height: h,
                rgba,
            }),
            Err(e) => {
                tex_fail += 1;
                println!("MODEL3D-TEX-FAIL[{tag}] path={path} detail={e}");
                // 对位垫（1×1 白）：texture_slot=texture_paths 下标。
                textures.push(crate::render::TexturePayload {
                    width: 1,
                    height: 1,
                    rgba: vec![255, 255, 255, 255],
                });
            }
        }
    }
    println!(
        "MODEL3D-{tag} ok geosets={} materials={} cameras={} verts={} tris_src={} parts={} tex={} tex_fail={} idx_expanded={} uv_slot_rej={} line_prim_segs={} flipbook={} flip_tex={}",
        m.geosets.len(),
        m.materials.len(),
        m.cameras.len(),
        m.geosets.iter().map(|g| g.positions.len()).sum::<usize>(),
        m.geosets.iter().map(|g| g.indices.len()).sum::<usize>(),
        mesh.parts.len(),
        mesh.texture_paths.len(),
        tex_fail,
        mesh.indices.len(),
        mesh.uv_slot_rejected,
        mesh.line_prim_segments,
        // E-0303 契约 10：翻页轨启用门与翻页键登记进纹理表的槽数（tex 已含）。
        if mesh.layer_anim.flipbook_enabled() {
            "on"
        } else {
            "off"
        },
        mesh.layer_anim.flipbook_texture_count(),
    );
    let skeleton = crate::render::Skeleton::build(m);
    let vertex_nodes = match crate::render::anima::resolve_vertex_nodes(m, &skeleton) {
        Ok(vn) => {
            println!(
                "MODEL3D-SKEL[{tag}] ok nodes={} period_ms={} skinned_verts={} multi_group_verts={}",
                skeleton.node_count(),
                skeleton.period_ms,
                vn.node_of_vertex.len(),
                vn.multi_group_vertices
            );
            vn
        }
        Err(e) => {
            println!("MODEL3D-SKEL[{tag}]-PENDING reason=group-resolve:{e:?}");
            crate::render::anima::VertexNodeMap::default()
        }
    };
    (mesh, textures, Some(skeleton), vertex_nodes)
}

// ---------------------------------------------------------------------------
// 主装配
// ---------------------------------------------------------------------------

/// 菜单流程装配（返回运行期或 (结构化行已打, 退出码)——与 game_client 菜单
/// 相位既有契约同形：安装根/语料/字体失败统一码 3）。
pub(super) fn assemble(cfg: &super::MenuConfig) -> Result<MenuRuntime, i32> {
    assemble_with_display_modes(cfg, super::host_display::enumerate_host_display_modes)
}

pub(super) fn assemble_with_display_modes(
    cfg: &super::MenuConfig,
    host_display_modes: impl FnOnce() -> Option<Vec<crate::glue::widgets::DisplayModeEntry>>,
) -> Result<MenuRuntime, i32> {
    // 1. 安装根：定位→校验→四档开链（E-0218；失败=INSTALL-ROOT-ERROR+码 3）。
    let (opened, mut chain) = match open_root_with_chain(cfg.datadir.as_deref(), cfg.registry) {
        Ok(pair) => pair,
        Err(e) => {
            print_install_root_error(&e);
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let gamedir = PathBuf::from(opened.root.base());

    // 2. Game.dll 静态面（磁档直读→PE/DFA/ValueFaces/Screens 描述符表）。
    let game_dll = match std::fs::read(opened.root.join("Game.dll")) {
        Ok(b) => b,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Game.dll read: {e}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let leaked: &'static [u8] = Box::leak(game_dll.into_boxed_slice());
    let pe = match PeImage::parse(leaked) {
        Ok(p) => p,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=PeImage::parse Game.dll: {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let dfa = match Dfa::from_pe(&pe) {
        Ok(d) => d,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Dfa::from_pe: {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let faces = match ValueFaces::from_pe(&pe) {
        Ok(f) => f,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=ValueFaces::from_pe: {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let screens_tbl = match Screens::parse(&pe) {
        Ok(s) => s,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Screens::parse: {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };

    // 3. FrameDef 语料（E-0010 TOC+三模板）。
    let toc = match chain_read(&mut chain, &gamedir, "UI\\FrameDef\\FrameDef.toc") {
        Ok(t) => t,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=FrameDef.toc: {e}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let mut paths: Vec<String> = match std::str::from_utf8(&toc) {
        Ok(s) => s.split_whitespace().map(str::to_owned).collect(),
        Err(e) => {
            println!("BLOCKED stage=corpus detail=FrameDef.toc utf8: {e}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    println!("CORPUS framedef-toc entries={}", paths.len());
    paths.extend(EXTRA_TEMPLATE_PATHS.map(str::to_owned));
    let defs = match Definitions::load(paths, |p| chain_read(&mut chain, &gamedir, p)) {
        Ok(d) => d,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Definitions::load: {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    let compiler = match defs.compiler() {
        Ok(c) => c,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Definitions::compiler: {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };

    // 3.5 字体装配（fontraster 门：门关=TEXT-EMIT-SKIPPED 结构化行不静默）。
    #[cfg(feature = "fontraster")]
    let font: Option<FontRuntime> = match assemble_font(&mut chain, &gamedir) {
        Ok(f) => Some(f),
        Err(msg) => {
            println!("BLOCKED stage=font detail={msg}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
    };
    #[cfg(not(feature = "fontraster"))]
    let font: Option<()> = None;
    #[cfg(not(feature = "fontraster"))]
    let _ = &font;

    // 4. 运行期：偏好装载（E-0005/32/36 读链——HKCU→HKLM 回落在 win32 真后端
    //    门内；后端选择=MenuConfig.prefs_store）→15 屏构建+事件注册。
    let mut rt = crate::glue::evtrt::EventRuntime::new();
    rt.mgr.set_ready();
    let prefs_store = load_prefs(&mut rt, cfg.prefs_store);
    let host = LayoutRect {
        c: [0.0, 0.0, HOST_H as f32, HOST_W as f32],
    };
    let mut slots: Vec<Option<ScreenVisual>> = (0..24).map(|_| None).collect();
    // 6a. BN 可用门（E-0296×E-0166 消费刀）：font.gid/font.exp 双记录解码
    //     （E-0232 codec）→ 提取器（FUN_6f029ab0 asm 级转录）→ 出参 A==0x13
    //     ⇒ BN/Realm 按钮禁用。任一档缺席=计数<2 ⇒ 门 0（不猜）。
    let menu_bn_gate = {
        let key_of = |chain: &mut ArchiveChain, name: &str| -> Option<[u8; 26]> {
            let mut buf = chain_read(chain, &gamedir, name).ok()?;
            let gate = crate::loader::shelltail::gate_prng_key(0x150b);
            let n = crate::loadsrc::codec::decode_record(&mut buf, &gate).ok()? as usize;
            if n < 26 {
                return None;
            }
            let mut key = [0u8; 26];
            key.copy_from_slice(&buf[..26]);
            Some(key)
        };
        let gid = key_of(&mut chain, "font\\font.gid");
        let exp = key_of(&mut chain, "font\\font.exp");
        let count = [gid.is_some(), exp.is_some()]
            .iter()
            .filter(|&&b| b)
            .count() as u32;
        let (disabled, out_a) = match (&gid, &exp) {
            (_, Some(k)) => {
                let (a, _, _) = crate::glue::bngate::extract_key(k);
                (crate::glue::bngate::bn_gate_disabled(count, k), a)
            }
            _ => (false, 0),
        };
        println!(
            "BN-GATE disabled={disabled} count={count} outA=0x{out_a:02x} (E-0296 FUN_6f029ab0 记录域==2∧第二记录出参 A==0x13；enable=(r==0) 消费面=E-0166)"
        );
        disabled
    };
    // 提前装配 war3skins.txt 解析器（E-0306 事实㉔：15 屏构建期 Backdrop 的 DecorateFileNames
    // 皮肤键解析与音频编排同源复用，消除屏 7 CampaignDifficultyBackdrop 两贴图 TEXTURE-LOADING-MISS）。
    let resolver = open_patch_resolver(Path::new(opened.root.base()));
    // 逐屏闭合审计（screen, events_registered, name_missed, textures_ok, textures_missing）。
    let mut audit: Vec<(u8, usize, usize, usize, usize)> = Vec::new();
    for &i in screenmgr::SUPPORTED_SCREENS.iter() {
        if i == 0 {
            // Title 纯代码屏（E-0102⑦/E-0059）：无 FDF 装载、无槽55 覆写；
            // 视觉面=代码绘制（Background 层模型另由 menuflow 窗口面承载）。
            if let Err(e) = rt.mgr.build_screen(0, None) {
                println!("BLOCKED stage=runtime detail=build_screen(0): {e:?}");
                return Err(super::EXIT_INSTALL_ROOT);
            }
            println!("NO-DRAW screen=0 reason=pure-code-title");
            continue;
        }
        let name = builders::builder(i as usize)
            .map(|b| b.frame_def)
            .unwrap_or("");
        let tree = match compiler.build(name, &dfa, &faces) {
            Ok(t) => t,
            Err(e) => {
                println!(
                    "FRAMEDEF-MISSING screen={i} name={name} detail={e:?} (E-0008 Ordinal_578 framedef-not-found 同语义)"
                );
                continue;
            }
        };
        let node = def_node_from_tree(&tree, tree.root());
        let root = match rt.mgr.build_screen(i, Some(&node)) {
            Ok(r) => r,
            Err(e) => {
                println!("BLOCKED stage=runtime detail=build_screen({i}): {e:?}");
                return Err(super::EXIT_INSTALL_ROOT);
            }
        };
        // 屏根 FDF 名补登记（E-0166⑤ 建入端锚 FUN_6f09fee0 形——库内建入幂等）。
        if let Some(name) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
            rt.mgr.arena.register_child_name(&name, FrameId(root));
        }
        if let Err(e) = rt.register_screen(i, FrameId(root)) {
            println!("BLOCKED stage=runtime detail=register_screen({i}): {e:?}");
            return Err(super::EXIT_INSTALL_ROOT);
        }
        if i == 3 {
            // E-0289 事实⑤ 消费：Options 槽55 构建尾=偏好→控件初值装载主体
            // （FUN_6f295030）——装配期即把存储偏好落到实时控件态
            // （`ok_values` 单一源，OK/Cancel/回滚读同源）。
            apply_options_init_at_build(&mut rt);
        }
        if i == 2 {
            // E-0166 槽55（CMainMenu 装配尾）＋E-0177 极性：RealmSelect 子面构造
            // 即隐藏（`FUN_6f09ca50(0,0)`＋槽52）——显示只随 case 0xe（E-0114）。
            if let Err(e) = apply_main_menu_init_at_build(&mut rt) {
                println!("BLOCKED stage=runtime detail=main-menu-init({e:?})");
                return Err(super::EXIT_INSTALL_ROOT);
            }
        }
        let mut slot = ScreenVisual {
            tree,
            root: FrameId(root),
            payload_cache: HashMap::new(),
            list: DrawList::default(),
        };
        let skin_res: &dyn NameResolver = &resolver;
        let degraded = walk_and_load(
            &mut slot,
            &mut chain,
            &gamedir,
            &rt.mgr.arena,
            host,
            i,
            true,
            font.as_ref(),
            None,
            None,
            None,
            menu_bn_gate,
            Some(skin_res),
        );
        let tex_idx_max = slot.list.quads.iter().map(|q| q.texture).max();
        let textures = slot.list.textures.len();
        let class = rt.mgr.screen(i).map(|s| s.class).unwrap_or("?");
        println!(
            "SCREEN-BUILT index={i} class={class} name={name} quads={} textures={} tex-idx-max={} payload-ok={}/{}",
            slot.list.quads.len(),
            textures,
            tex_idx_max
                .map(|n| n.to_string())
                .unwrap_or_else(|| "-".into()),
            textures - degraded,
            textures
        );
        let registered = rt
            .log
            .iter()
            .filter(|e| {
                matches!(e, crate::glue::evtrt::ActionEvent::Registered { screen, .. } if *screen == i)
            })
            .count();
        let name_missed = rt
            .log
            .iter()
            .filter(|e| {
                matches!(e, crate::glue::evtrt::ActionEvent::NameMissed { screen, .. } if *screen == i)
            })
            .count();
        audit.push((i, registered, name_missed, textures - degraded, degraded));
        slots[i as usize] = Some(slot);
    }
    let built = slots
        .iter()
        .enumerate()
        .filter(|(_, s)| s.is_some())
        .map(|(i, _)| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    println!(
        "SCREENSET built=[{built}] supported={}",
        screenmgr::SUPPORTED_SCREENS.len()
    );
    for i in screenmgr::UNSUPPORTED_SCREENS {
        let name = builders::builder(i as usize)
            .map(|b| b.frame_def)
            .unwrap_or("");
        println!(
            "UNSUPPORTED-SCREEN screen={i} name={name} reason=support-domain-out (screenmgr UnimplementedScreen 同一支持域)"
        );
    }
    for (i, reg, miss, ok, bad) in &audit {
        println!(
            "SCREEN-CLOSURE screen={i} events_registered={reg} name_missed={miss} textures_ok={ok} textures_missing={bad}"
        );
    }

    // 5. 音频编排（E-0029 描述符×E-0129 编排；后端=null/recording——真设备
    //    输出归 TR-HARNESS；resolver 已在 15 屏构建前同源打开）。
    let backend = if cfg.audio_recording {
        AudioBackendBox::Recording(crate::audio::RecordingBackend::new())
    } else {
        AudioBackendBox::Null(NullBackend)
    };
    let mut director = AudioDirector {
        backend,
        resolver,
        master_flags: crate::audio::category::WORD_INITIAL,
        master_alt_gate: true,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: true,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    };
    apply_loaded_audio_preferences(&mut rt, &mut director);

    let mut menu = MenuRuntime {
        rt,
        screens: screens_tbl,
        director,
        slots,
        chain,
        gamedir: gamedir.clone(),
        lan_net: crate::menuflow::lan_net::LanNetworkHost::default(),
        caret_pump_prev_secs: None,
        chat_scrollbar_pump_prev_secs: None,
        frame_caret_visible: false,
        play_handoff: None,
        loading_gate_pending: 0,
        host,
        viewport: crate::glue::mousehit::Viewport {
            x0: 0.0,
            x1: HOST_W as f32,
            y0: 0.0,
            y1: HOST_H as f32,
        },
        router: Default::default(),
        cursor: None,
        tally: Default::default(),
        dialog_tree: None,
        dialog_root: None,
        dialog_cache: HashMap::new(),
        frame: None,
        visual_epoch: 0,
        font,
        text_measurer: None,
        model_bg: None,
        model_mesh: None,
        model_fog: None,
        model_textures: Vec::new(),
        model_skeleton: None,
        model_vertex_nodes: crate::render::anima::VertexNodeMap::default(),
        model_particles2: None,
        model_particle2_textures: Vec::new(),
        sprite_layers: crate::glue::spritelayers::SpriteLayerSet::default(),
        corner_models: Vec::new(),
        logo: None,
        hover_frame: None,
        pressed_frame: None,
        focus_frame: None,
        exit_requested: false,
        bn_buttons_disabled: menu_bn_gate,
        prefs_store,
        loading: None,
        fps_text: None,
        options_widgets: None,
        map_list: None,
        custom_campaign_list: None,
        view_replay_list: None,
        load_saved_list: None,
        campaign_state: None,
        campaign_rt: None,
        lan_join: None,
        // 屏 4 档案板（E-0122④×E-0273⑤×E-0166②；R127）：编辑框 15 字上限/空串初值按槽 55
        // 两站实参建态；档案目录与选中档为显式端口（E-0026 接入位，本窗只接内存数据）。
        sp_profile: Some(super::sp_profile::ProfileBoardState::default()),
        lm_create_list: None,
        lan_create_extras: None,
        lm_load_list: None,
        lan_chatroom: None,
        misc_ui: crate::font::misc_ui::MiscUiConfig::default(),
        lan_gamename_template: "%s's Game".to_string(),
        lan_error_strings: HashMap::new(),
    };
    // E-0323 C1：本机局域网菜单入口（FUN_6f840080('TCPN') == 1 本地初始化通道）默认就绪。
    menu.rt.lan_gate = crate::glue::lansession::LanGate::Attached;

    // 5b. Options 屏（屏 3）表单控件全链装配（E-0315 C1–C5＋E-0289 事实⑤）：
    // 扫描 15 CheckBox / 5 Slider / 11 PopupMenu / 1 EditBox，解析 FDF 静态 MenuItem
    // 本地化串、同步偏好初值与三面板显隐，并编译 OptionsConfirmDialog 独立子树。
    if let Some(opt_slot) = menu.slots.get(3).and_then(|s| s.as_ref()) {
        let resolve_str = |key: &str| -> String {
            compiler
                .strings()
                .ok()
                .and_then(|sd| sd.resolve(key).ok())
                .unwrap_or(key)
                .to_string()
        };
        // E-0337 D1/D2：窗口路径只消费宿主枚举。仅 headless 选择测试表。
        let host_modes = if cfg.headless {
            None
        } else {
            Some(host_display_modes().unwrap_or_default())
        };
        // MENU-EV9 §B（契约 MF-2）＋E-0337 增补 R141 §③/契约 E6：从生效 MPQ
        // 链读槽 0xd `UI\MiscUI.txt`（[Misc] FontTexture / [ChatFonts] 5 档 /
        // [FontHeights] 15 核心键）。屏 3 装配前就绪——ChatSupportMenu 键面
        // 活读装填（`refill_chat_support_menu`）需要本读数。
        menu.misc_ui = chain_read(
            &mut menu.chain,
            &menu.gamedir,
            crate::font::misc_ui::MISCUI_PATH,
        )
        .ok()
        .map(|b| crate::font::misc_ui::MiscUiConfig::from_miscdata(&b))
        .unwrap_or_default();
        let mut ow = super::options_widgets::OptionsWidgetsState::assemble(
            &mut menu.rt.mgr.arena,
            &opt_slot.tree,
            &mut menu.rt.prefs,
            &resolve_str,
            host_modes,
        );
        // E6：ChatSupportMenu 键面活读装填（FUN_6f299430 形；缺省语料=空表）
        // ＋偏好选择重同步（0x4e 装载=列表选择，E-0289⑤）。
        ow.refill_chat_support_menu(&menu.misc_ui);
        ow.sync_from_prefs(&mut menu.rt.prefs);
        // 文本帧自适应尺寸真测回调（E-0315 事实①——`CTextFrame::sub[6/7]` 取
        // 真实字形度量）：控件布局求值器与出字路径同源（`render::text_extent_of`）。
        // 2026-12-04 选项对齐刀：旧形控件布局恒走英文键名估测——zh-CN 下「慢」
        // 标签真测 13px／估测 28.6px，滑条 LEFT←RIGHT 锚右偏 15.6px、「快」标签
        // 压进滑条。第 106 轮 ③：改共享测量器——定标随 `refresh` 跟踪 `host` 宽
        // （旧 `'static` 句柄滞留装配期定标 1000，拉伸后估测不跟随）；闭包随
        // provider 持有 `'static` 缓存句柄，装配期泄漏一次。
        #[cfg(feature = "fontraster")]
        if let Some(f) = menu.font.as_ref() {
            let mut provider =
                crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, 0).with_font_file(f.file);
            if let Some(cjk) = f.cjk_cache {
                provider = provider.with_cjk_cache(cjk);
            }
            menu.text_measurer = Some(super::text_measurer::SharedTextMeasurer::new_xy(
                provider,
                super::runtime::ui_scale_xy_of(&menu.host),
                super::MENU_Y_SCALE,
            ));
        }
        // 各屏控件状态体的回调句柄（第 106 轮 ②：LAN 子屏／地图列表等自适应文本帧同源真测）。
        #[cfg(feature = "fontraster")]
        let meas = menu.text_measurer.as_ref().map(|m| m.handle());
        #[cfg(not(feature = "fontraster"))]
        let meas: Option<super::text_measurer::TextMeasurerHandle> = None;
        ow.text_measurer = meas;
        if let Ok(confirm_tree) = compiler.build("OptionsConfirmDialog", &dfa, &faces) {
            let cnode = def_node_from_tree(&confirm_tree, confirm_tree.root());
            let croot = menu.rt.mgr.arena.build_from_defs(&cnode);
            menu.rt
                .mgr
                .arena
                .register_child_name("OptionsConfirmDialog", croot);
            ow.confirm_tree = Some(confirm_tree);
            ow.confirm_root = Some(croot);
        }
        menu.options_widgets = Some(ow);
        // E2（E-0337 增补 R141 §⑤）：装配期分辨率投影行五元组控件态镜像登记
        // （ok_values id0..id4＝OK 时 FUN_6f29b260 五连写值源；零偏好写）。
        menu.sync_resolution_ok_row_values();

        // Skirmish 地图列表运行态（屏 5；E-0316/E-0317/E-0321）＋单人三文件列表屏（E-0320 C2：
        // CustomCampaign 6 mode=3 / ViewReplay 13 mode=2 / LoadSaved 14 mode=1）＋
        // Campaign 屏 7 DifficultySelect 状态机（E-0320 C3）。
        // E-0321 C3：从生效 MPQ 链读取 `UI\WorldEditData.txt`＋`UI\WorldEditGameStrings.txt`
        // 装配真实 `[MapSizes]`/`[TileSets]` 查找表（替代 M18 手写表）。
        let we_data = chain_read(&mut menu.chain, &menu.gamedir, r"UI\WorldEditData.txt")
            .ok()
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let we_strings = chain_read(
            &mut menu.chain,
            &menu.gamedir,
            r"UI\WorldEditGameStrings.txt",
        )
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
        let we_table = crate::glue::mapinfo::WorldEditLookupTable::parse(&we_data, &we_strings);

        let mut ml = super::maplist::SkirmishMapListState::new(&gamedir);
        ml.set_world_edit_table(we_table.clone());
        ml.text_measurer = meas;
        // CSkirmish::slot55 构造尾：按屏 5 子树初始隐藏 AdvancedOptionsPanel，保留 MapInfoPanel 可见（E-0321①）。
        if let Some(root5) = menu.slots.get(5).and_then(|s| s.as_ref()).map(|s| s.root) {
            ml.sync_panel_visibility_for_root(&mut menu.rt.mgr.arena, root5);
        } else {
            ml.sync_skirmish_panel_visibility(&mut menu.rt.mgr.arena);
        }
        menu.map_list = Some(ml);

        let mut cc = super::maplist::SkirmishMapListState::new_file_list(
            6,
            crate::glue::maplist::FilterMode::Campaign,
            &gamedir,
            None,
        );
        cc.set_world_edit_table(we_table.clone());
        cc.text_measurer = meas;
        menu.custom_campaign_list = Some(cc);

        let mut vr = super::maplist::SkirmishMapListState::new_file_list(
            13,
            crate::glue::maplist::FilterMode::Replay,
            &gamedir,
            None,
        );
        vr.set_world_edit_table(we_table.clone());
        vr.text_measurer = meas;
        menu.view_replay_list = Some(vr);

        let mut ls = super::maplist::SkirmishMapListState::new_file_list(
            14,
            crate::glue::maplist::FilterMode::SignedReplay,
            &gamedir,
            Some("Default"),
        );
        ls.set_world_edit_table(we_table.clone());
        ls.text_measurer = meas;
        menu.load_saved_list = Some(ls);

        menu.campaign_state = Some(crate::glue::maplist::CampaignMenuState::new(
            &resolve_str,
            1, // 默认 NORMAL（档案未加载时初值 1 → idx 0，E-0320④）
        ));

        // E-0322 C1＋C4：从生效 MPQ 链读 UI\War3Skins.txt → CampaignFile_V1（UI\CampaignStrings_exp.txt）
        // 初始化屏 7 战役表、64 位新档案进度、两级列表与 3D 背景路径解析。
        let skins_txt = chain_read(
            &mut menu.chain,
            &menu.gamedir,
            crate::glue::campaign::WAR3_SKINS_PATH,
        )
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
        let skins_lookup = crate::glue::campaign::War3SkinsLookup::parse(&skins_txt);
        let camp_file = skins_lookup
            .campaign_file(1)
            .unwrap_or(r"UI\CampaignStrings_exp.txt")
            .to_string();
        let camp_txt = chain_read(&mut menu.chain, &menu.gamedir, &camp_file)
            .ok()
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        menu.campaign_rt = Some(super::campaign::CampaignRuntimeState::from_mpq_texts(
            &skins_txt, &camp_txt, 1, "Default",
        ));

        // E-0325（原 E-0323）C2–C5：局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）装配。
        let mut lan_join = super::lan::LanJoinState::default();
        lan_join.load_from_prefs(&mut menu.rt.prefs);
        menu.lan_join = Some(lan_join);

        let mut lmc = super::maplist::SkirmishMapListState::new_lm_create(&gamedir);
        lmc.set_world_edit_table(we_table.clone());
        lmc.text_measurer = meas;
        if let Some(root9) = menu.slots.get(9).and_then(|s| s.as_ref()).map(|s| s.root) {
            lmc.sync_panel_visibility_for_root(&mut menu.rt.mgr.arena, root9);
        }
        menu.lm_create_list = Some(lmc);
        // LMCREATE-W（E-0315 C3／E-0331 事实①）：滑条 FDF apply 面——`SliderMinValue/
        // MaxValue/StepSize/InitialValue/LayoutHorizontal`＋拇指帧宽；随后按槽 55 入屏序
        // 刷新 `GameSpeedValue`（屏 9 语料 `SliderInitialValue 2` → `FAST`）。
        let mut lm_create_extras = super::lan::LanCreateExtras::new(&resolve_str);
        if let Some(slot9) = menu.slots.get(9).and_then(|s| s.as_ref()) {
            lm_create_extras.apply_fdf_slider(&menu.rt.mgr.arena, &slot9.tree, slot9.root);
        }
        menu.lan_create_extras = Some(lm_create_extras);

        let mut lml = super::maplist::SkirmishMapListState::new_file_list(
            10,
            crate::glue::maplist::FilterMode::SignedReplay,
            &gamedir,
            Some("Default"),
        );
        lml.set_world_edit_table(we_table);
        lml.text_measurer = meas;
        menu.lm_load_list = Some(lml);

        // （MENU-EV9 §B misc_ui 读数已前移至屏 3 装配前——E6 ChatSupportMenu
        // 键面活读需要；屏 11 `GameChatroom ChatEditBox` 经 `FUN_6f2a1f40`
        // （偏好 0x4e）＋`FontHeights\ChatroomChatEditBox = 0.015` 消费同源。）
        let mut lan_chatroom = super::lan::LanChatroomState::default();
        let pref_4e = menu
            .rt
            .prefs
            .read_int(crate::font::misc_ui::CHAT_FONT_PREF_ID)
            .max(0) as u32;
        lan_chatroom.sync_chat_font(pref_4e, &menu.misc_ui, crate::font::WAR3SKINS_DFST_PATH);
        // E-0325 增补三契约 C3：屏 11 `ChatTextArea` 的 FDF apply 面（apply[24]
        // `FUN_6f094840`）——`TextAreaLineHeight/LineGap/Inset/MaxLines/ScrollBar` 落运行期
        // 三槽与 MaxLines（语料 `0.01/0.0015/0.0/128`；节点缺席＝保持 ctor 缺省）。
        if let Some(slot11) = menu.slots.get(11).and_then(|s| s.as_ref()) {
            lan_chatroom.apply_fdf_text_area(&menu.rt.mgr.arena, &slot11.tree, slot11.root);
        }
        menu.lan_chatroom = Some(lan_chatroom);
        menu.lan_gamename_template = resolve_str("GAMENAME");
        for key in [
            "NETERROR_NOPLAYERNAMESPECIFIED",
            "NETERROR_NOGAMESPECIFIED",
            "NETERROR_NOMAPSELECTED",
            "NETERROR_NOSAVEDGAMESELECTED",
            "ERROR_ID_GAMEFULL",
        ] {
            menu.lan_error_strings.insert(key, resolve_str(key));
        }
        // E-0331 C2：`CMapInfoPane` 回退支 5 项 `UNKNOWNMAP_*`（`FUN_6f090b00` 按名取 UI 串；源
        // `UI\FrameDef\GlobalStrings.fdf`）——`MapInfoDisplay` 存键名，地图信息子屏出字时展开。
        for key in [
            crate::glue::mapinfo::UNKNOWNMAP_SUGGESTEDPLAYERS,
            crate::glue::mapinfo::UNKNOWNMAP_PLAYERCOUNT,
            crate::glue::mapinfo::UNKNOWNMAP_MAPSIZE,
            crate::glue::mapinfo::UNKNOWNMAP_TILESET,
            crate::glue::mapinfo::UNKNOWNMAP_DESCRIPTION,
        ] {
            menu.lan_error_strings.insert(key, resolve_str(key));
        }
        // E-0331 C3′：`CAdvancedOptionsDisplay::SetFlags` 10 键（`FUN_6f090b00`；同源
        // `UI\FrameDef\GlobalStrings.fdf`）——屏 8/11 高级选项显示子屏出字时展开。
        for key in crate::glue::lansession::advopt_display::SET_FLAGS_KEYS {
            menu.lan_error_strings.insert(key, resolve_str(key));
        }
        // E-0331 增补 C4：屏 8 `GameSpeedValue` 4 键表（`FUN_6f2e6350` 与屏 9 `FUN_6f2e6440` 同表）；
        // `COLON_GAME_CREATOR`＝`GameCreatorLabel` 文本（截断省略体的可用宽＝值帧宽−标签文本宽）。
        for key in ["SLOW", "NORMAL", "FAST", "UNKNOWN", "COLON_GAME_CREATOR"] {
            menu.lan_error_strings.insert(key, resolve_str(key));
        }

        // E-0331 C1：屏 8/9/11 槽 55 三件子屏实例化（`FUN_6f0909c0(name)` 工厂→屏对象
        // 字段；每件独立 FrameDef 编译树＋独立帧池，`menuflow::lan::subscreen` 档头）。
        // 子屏实例化后接文本真测回调（第 106 轮 ②；`build` 产新结构体，须在其后写）。
        if let Some(lj) = menu.lan_join.as_mut() {
            lj.subscreens = super::lan::LanSubScreens::build(8, &compiler, &dfa, &faces);
            lj.subscreens.text_measurer = meas;
        }
        if let Some(ex) = menu.lan_create_extras.as_mut() {
            ex.subscreens = super::lan::LanSubScreens::build(9, &compiler, &dfa, &faces);
            ex.subscreens.text_measurer = meas;
        }
        if let Some(cr) = menu.lan_chatroom.as_mut() {
            cr.subscreens = super::lan::LanSubScreens::build(11, &compiler, &dfa, &faces);
            cr.subscreens.text_measurer = meas;
            cr.teamsetup_ui = super::lan::teamsetup_ui::TeamSetupUiState::build(
                &compiler,
                &dfa,
                &faces,
                &resolve_str,
            );
        }
    }

    // 6. 三精灵层独立装载（E-0233①②+E-0235⑧+E-0273 复核勘误：每层版本化键
    //    →键值→.mdx 开档→MDLX 解析，独立实例+帧矩形+安装参形+显隐；三层
    //    不合并。显隐实参=CGlueMgr ctor 站 `DAT_6fbe55a8=='\0'`——boot 装配
    //    无 -loadfile→显，E-0004/E-0190）。
    menu.sprite_layers.ensure_layers(
        SPRITE_LAYER_VERSION,
        |name| menu.director.resolver.resolve(name),
        |path| chain_read(&mut menu.chain, &menu.gamedir, path),
        host,
        true,
    );
    println!(
        "SPRITE-LAYERS version={SPRITE_LAYER_VERSION} built={}/3",
        menu.sprite_layers.built_count()
    );
    for inst in menu.sprite_layers.built_layers() {
        use crate::glue::spritelayers::SpriteLayerAsset;
        let key = match &inst.frame.content {
            crate::glue::spritelayers::SpriteLayerContent::Model { skin_key_path } => {
                skin_key_path.as_str()
            }
            crate::glue::spritelayers::SpriteLayerContent::Miss => "-",
        };
        let (asset, face, extra) = match &inst.asset {
            SpriteLayerAsset::Model {
                open_path,
                via,
                bytes_len,
                model,
            } => (
                open_path.as_str(),
                format!("model-via-{via:?}"),
                format!(
                    " bytes={bytes_len} geosets={} verts={}",
                    model.geosets.len(),
                    model
                        .geosets
                        .iter()
                        .map(|g| g.positions.len())
                        .sum::<usize>()
                ),
            ),
            SpriteLayerAsset::NameMiss => ("-", "name-miss".into(), String::new()),
            SpriteLayerAsset::MdlTextFace { open_path } => (
                open_path.as_str(),
                "mdl-text-face-pending".into(),
                String::new(),
            ),
            SpriteLayerAsset::OpenMiss { mdx_path, .. } => {
                (mdx_path.as_str(), "open-miss".into(), String::new())
            }
            SpriteLayerAsset::ParseFailed { open_path, error } => (
                open_path.as_str(),
                "parse-failed".into(),
                format!(" error={error}"),
            ),
            SpriteLayerAsset::KeyFaceUnclosed { probe } => (
                "-",
                format!("key-face-unclosed-probe{probe}"),
                String::new(),
            ),
        };
        let rect = inst
            .frame_rect
            .map(|r| format!("{:?}", r.c))
            .unwrap_or_else(|| "unsolved".into());
        println!(
            "SPRITE-LAYER id={:?} name={} key={} asset={} face={face}{extra} rect={rect} visible={} corner-render=pending",
            inst.frame.id, inst.frame.versioned_name, key, asset, inst.frame.visible
        );
    }

    // 7. Background 渲染馈入（既有窗口渲染字段；模型=精灵层集合 Background
    //    实例装载产物——版本化键装载链〔E-0233①+E-0235⑧〕替换旧硬编码
    //    双路径；键 miss 不回退 ROC=原版注册表 miss 语义）。装配路=
    //    [`assemble_model_art`] 公共函数（角层同源——2026-11-19 装配消费刀）。
    let model_bg = menu
        .sprite_layers
        .layer(crate::glue::spritelayers::GlueSpriteLayerId::Background)
        .and_then(|inst| match &inst.asset {
            crate::glue::spritelayers::SpriteLayerAsset::Model { model, .. } => Some(model.clone()),
            _ => None,
        });
    if let Some(m) = &model_bg {
        let (mesh, model_textures, skeleton, model_vertex_nodes) =
            assemble_model_art("BG", m, &mut menu.chain, &menu.gamedir);
        menu.model_skeleton = skeleton;
        menu.model_vertex_nodes = model_vertex_nodes;
        menu.model_textures = model_textures;
        menu.model_mesh = Some(mesh);
        // E-0304 增补四契约 5：背景模型批场景雾＝`UI\MiscData.txt` `[MenuZFog]` 第 SPRITE_LAYER_VERSION 组
        // （引擎装载器 FUN_6f2c2d10 读元组第 [0x6fb592f0] 项——同源全局量，见 `assemble_logo_sprite` 注）。
        menu.model_fog = load_menu_fog(&mut menu.chain, &menu.gamedir);
        // E-0322 C1–C4：背景模型 PRE2 粒子发射器 2 与粒子贴图装配。
        let p2 = crate::render::particle2::Particle2System::from_model(m);
        if !p2.is_empty() {
            let mut p2_tex = Vec::with_capacity(p2.texture_paths.len());
            let mut p2_fail = 0usize;
            for path in &p2.texture_paths {
                let load = chain_read(&mut menu.chain, &menu.gamedir, path)
                    .map_err(|e| e.to_string())
                    .and_then(|raw| {
                        crate::assetflow::decode_blp_bytes(&raw, 0).map_err(|e| format!("{e:?}"))
                    })
                    .and_then(|surface| {
                        let w = surface.width;
                        let h = surface.height;
                        crate::render::rgba8_payload(&surface.pixels, 0)
                            .map(move |rgba| (w, h, rgba))
                            .map_err(|e| format!("{e:?}"))
                    });
                match load {
                    Ok((w, h, rgba)) => p2_tex.push(crate::render::TexturePayload {
                        width: w,
                        height: h,
                        rgba,
                    }),
                    Err(e) => {
                        p2_fail += 1;
                        println!("MODEL3D-PARTICLES2-TEX-FAIL[BG] path={path} detail={e}");
                        p2_tex.push(crate::render::TexturePayload {
                            width: 1,
                            height: 1,
                            rgba: vec![255, 255, 255, 255],
                        });
                    }
                }
            }
            println!(
                "MODEL3D-PARTICLES2[BG] ok emitters={} tex={} tex_fail={}",
                p2.emitters.len(),
                p2.texture_paths.len(),
                p2_fail
            );
            menu.model_particle2_textures = p2_tex;
            menu.model_particles2 = Some(p2);
        }
    }
    if model_bg.is_some() {
        menu.model_bg = model_bg;
    } else {
        println!("MODEL3D-BG-PENDING reason=background-layer-asset-miss");
    }

    // 7b. 角层模型装配（E-0233① 角部装饰板 .mdx——TopLeft/TopRight 按
    //     声明序；装配路=Background 同源公共函数；**绘制序=E-0277 C 级
    //     「槽11 Background→槽12 角层模型带→帧树」**——集合序即发射序，
    //     窗口侧消费见 window.rs 角层绘制段）。
    for layer in [
        crate::glue::spritelayers::GlueSpriteLayerId::TopLeft,
        crate::glue::spritelayers::GlueSpriteLayerId::TopRight,
    ] {
        let asset = menu.sprite_layers.layer(layer).map(|inst| &inst.asset);
        if let Some(crate::glue::spritelayers::SpriteLayerAsset::Model { model, .. }) = asset {
            let (mesh, textures, skeleton, vertex_nodes) =
                assemble_model_art(layer.base_name(), model, &mut menu.chain, &menu.gamedir);
            menu.corner_models
                .push(super::runtime::CornerModelAssembly {
                    layer,
                    mesh,
                    textures,
                    skeleton,
                    vertex_nodes,
                    // E-0306 M9/M12：逐序列胶合 id 集表＋运行时元数据（序列请求匹配与选序输入）。
                    seq_id_sets: super::cornerseq::sequence_id_sets(model),
                    seq_meta: crate::seqreq::MediaSeqMeta::from_model(model),
                });
        } else {
            println!(
                "MODEL3D-CORNER-PENDING layer={} reason=asset-not-model",
                layer.base_name()
            );
        }
    }

    // 7c. MainMenu Logo 精灵装配（E-0124 MainMenu.fdf L12 SPRITE
    //     "WarCraftIIILogo" BackgroundArt=.mdl→.mdx 变体〔E-0183 扩展名
    //     切换〕；模型=4 顶点平面 quad〔结构锚〕+TFT 贴图+4 序列——序列
    //     时间驱动面沿留=静态 Stand 姿态；e0233① 注册侧 MainMenuLogo_V1
    //     同资产两路同源）。装配后对屏 2 重走一次（logo quad 进列表+
    //     LOGO-EMIT 结构化行）。
    menu.logo = assemble_logo_sprite(
        &menu.director.resolver,
        menu.slots[2].as_ref(),
        &mut menu.chain,
        &menu.gamedir,
    );
    if menu.logo.is_some() {
        let skin_res: &dyn NameResolver = &menu.director.resolver;
        if let Some(slot) = menu.slots[2].as_mut() {
            super::runtime::walk_and_load(
                slot,
                &mut menu.chain,
                &menu.gamedir,
                &menu.rt.mgr.arena,
                menu.host,
                2,
                true,
                menu.font.as_ref(),
                menu.logo.as_ref(),
                None,
                None,
                menu.bn_buttons_disabled,
                Some(skin_res),
            );
        }
    }

    // 8. DialogWar3 弹窗层装配（E-0246 单例；首批屏 case 无 DialogChain
    //    站点=菜单相位零自然触发——机制接入+测试驱动）。
    match compiler.build("DialogWar3", &dfa, &faces) {
        Ok(tree) => {
            let node = def_node_from_tree(&tree, tree.root());
            match menu.rt.mgr.build_war3_dialog(&node) {
                Ok(()) => {
                    menu.dialog_root = menu.rt.mgr.arena.find_child("DialogWar3");
                    menu.dialog_tree = Some(tree);
                    println!(
                        "DIALOG-BUILD ok binds=8 frame=DialogWar3 (E-0246 单例装配；显示/关闭/模态门就绪)"
                    );
                }
                Err(e) => println!(
                    "DIALOG-BUILD miss reason=guard detail={e:?} (E-0178 八非零守卫——弹窗面不可用，菜单继续)"
                ),
            }
        }
        Err(e) => println!(
            "DIALOG-BUILD miss reason=fdf detail={e:?} (DialogWar3 定义缺失——弹窗面不可用，菜单继续)"
        ),
    }

    // 9. 候选表行（MOUSE-CANDIDATES=实际可操作控件清单；集成测试坐标来源）。
    for &i in screenmgr::SUPPORTED_SCREENS.iter() {
        if let Some(slot) = menu.slots[i as usize].as_ref() {
            super::mouse::print_candidates(&menu, i, &slot.tree, slot.root);
        }
    }

    // 10. boot 入屏+可见状态初走。缺省=2 MainMenu（菜单台账第 50 轮消费：
    // 运行期实证 boot 直达主菜单——instA/-window 相位 MM 于 t+5.4s 前达成且
    // 全程零键盘输入，Title 物理键盘门不设防〔evidence/experiments/
    // menu49-runtime-probe.md A4；三跑〕）。静态面 E-0008 描述符表 Title=屏 0
    // 与 E-0126⑩ 事件 1→2 建模沿留（`boot_screen` 覆写门 Some(0) 可达）；
    // 全屏配置 boot 面未证=注记。2026-11-20 用户令「默认就显示按钮」的
    // menu_preview 显式 Some(2) 由本缺省承载退役。
    let boot_target = cfg.boot_screen.unwrap_or(2);
    menu.switch_with_audio(boot_target, "boot-entry");
    menu.refresh();
    Ok(menu)
}

/// Logo 精灵装配（MainMenu 屏 2——E-0124 L12 SPRITE "WarCraftIIILogo"）：
/// FDF `BackgroundArt` 直告 .mdl 路径 → 字面开档 miss 则扩展名切换 .mdx
/// （E-0183 装载链改写输入面）→ MDLX 解析 → 结构门（单 geoset 4 顶点平面
/// quad〔语料锚〕，否则结构化行+None 不猜）。纹理=tex_paths[0]（BLP 装载
/// 走 walk_and_load 的 load_cache_misses 统一面）。
fn assemble_logo_sprite(
    resolver: &dyn crate::audio::NameResolver,
    slot2: Option<&ScreenVisual>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<super::runtime::LogoSprite> {
    let slot = slot2?;
    // 帧在场门（矩形载体——SetPoint TOPLEFT MainMenuFrame 0.13/0.04）。
    slot.tree.named("WarCraftIIILogo").next().or_else(|| {
        println!("LOGO-ASSEMBLE-PENDING reason=sprite-frame-absent name=WarCraftIIILogo");
        None
    })?;
    // 资产源=**代码侧版本化键**（e0166 事实①：`"MainMenuLogo_V%d"` 经
    // FUN_6f324ad0→vt+0xe8 安装；生效档 FDF L13 BackgroundArt 已注释化
    // ——FDF 直告路在语料不可达，单一源=注册表）。键=MainMenuLogo_V{版本}
    // （SPRITE_LAYER_VERSION 同源 DAT_6fb592f0=1）；值=war3skins [Default]
    // （e0233①：V1→WarCraftIIILogo_exp.mdl）→ .mdx 变体（E-0183）。
    let key = format!("MainMenuLogo_V{SPRITE_LAYER_VERSION}");
    let art = resolver.resolve(&key).or_else(|| {
        println!("LOGO-ASSEMBLE-PENDING reason=versioned-key-miss key={key}");
        None
    })?;
    let bytes = chain_read(chain, gamedir, &art).or_else(|e1| {
        let lowered = art.to_ascii_lowercase();
        let mdx = if lowered.ends_with(".mdl") {
            format!("{}mdx", &art[..art.len() - 3])
        } else {
            art.clone()
        };
        chain_read(chain, gamedir, &mdx).map_err(|e2| {
            println!("LOGO-ASSEMBLE-PENDING reason=open-miss mdl={e1} mdx={e2} art={art}");
            e2
        })
    });
    let bytes = match bytes {
        Ok(b) => b,
        Err(_) => return None,
    };
    let model = match crate::model::parse(&bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("LOGO-ASSEMBLE-PENDING reason=parse detail={e:?}");
            return None;
        }
    };
    let quad_ok = model.geosets.len() == 1
        && model.geosets[0].positions.len() == 4
        && model.geosets[0].indices.len() == 6;
    if !quad_ok {
        println!(
            "LOGO-ASSEMBLE-PENDING reason=not-quad geosets={} verts={} (结构锚=1 geoset/4 顶点/6 索引)",
            model.geosets.len(),
            model
                .geosets
                .first()
                .map(|g| g.positions.len())
                .unwrap_or(0)
        );
        return None;
    }
    // 段表/G1/G2 走 ModelMesh::build 单一源（顺带产出 tex_paths）。
    let mesh = crate::render::ModelMesh::build(&model);
    let texture_path = mesh.texture_paths.first().cloned()?;
    // 内容包围盒＝文件 MODL 界（E-0297 事实㉕：CSpriteFrame 尺寸源；契约 5／7
    // 落屏几何源）。无 MODL 界＝尺寸不可求值 ⇒ 内容无效、不发射（契约 12 末句）。
    let header = model.header.as_ref().or_else(|| {
        println!("LOGO-ASSEMBLE-PENDING reason=no-modl-bounds art={art}");
        None
    })?;
    let sequences: Vec<String> = model.sequences.iter().map(|s| s.name.clone()).collect();
    println!(
        "LOGO-ASSEMBLE ok art={art} geosets=1 verts=4 texture={texture_path} sequences={} bounds=({:.5},{:.5})..({:.5},{:.5})",
        sequences.len(),
        header.bounds_min[0],
        header.bounds_min[1],
        header.bounds_max[0],
        header.bounds_max[1]
    );
    Some(super::runtime::LogoSprite {
        texture_path,
        sequences,
        bounds: (header.bounds_min, header.bounds_max),
    })
}

/// Options 槽55 构建尾初值装载（E-0289 事实⑤ 消费：FUN_6f295030 消费端
/// 形状经 [`crate::glue::evtrt::opttabs::apply_options_prefs_init`]）。
///
/// 读=FUN_6f023ed0（`rt.prefs.read_int`：未命中物化 atol 默认值——装载
/// 序首步单例确保+读前置统一原语，99 站口径）；复选翻转门输入=控件当前
/// 态（`ok_values` 缺省 0=FDF 缺省承载）。结果写回 `ok_values`（滑条 abs/
/// 复选 on/off/列表/文本/四联音量 id 0..3）——生产运行链 OK 写集与
/// Cancel 回滚读同一控件态源。翻转支音频旗（FUN_6f0ac320 仅翻转发）=
/// 结构化行承载：装配期音频后端尚未建（director 在后段装配）且触发域
/// 归屏内事件泵——沿留注记非静默。
fn apply_options_init_at_build(rt: &mut crate::glue::evtrt::EventRuntime) {
    apply_options_init_tagged(rt, "OPTIONS-PREFS-INIT");
}

/// CMainMenu 槽55 初始化隐藏（[`crate::glue::evtrt::realmselect`]）：RealmSelect
/// 子面构造即隐藏（E-0166 汇编 `0x6f2be614/0x6f2be621`×E-0177 极性）。
///
/// 返回 `Err`＝帧缺席（原版此处无空指针门——装配面结构化拒绝不静默）。
fn apply_main_menu_init_at_build(
    rt: &mut crate::glue::evtrt::EventRuntime,
) -> Result<(), crate::glue::evtrt::realmselect::RealmSelectError> {
    let changed = crate::glue::evtrt::realmselect::apply_slot55_init(&mut rt.mgr.arena)?;
    let subtree = crate::glue::evtrt::realmselect::subtree_size(&rt.mgr.arena)?;
    println!(
        "MM-REALM-SELECT-HIDDEN frame={} subtree={subtree} changed={changed} (E-0166 槽55 SetAlpha(0,0)＋槽52；E-0177 极性 vt+0xd0=隐；显示仅 case 0xe／隐藏 case 0xf＝E-0114)",
        crate::glue::evtrt::realmselect::REALM_SELECT_FRAME
    );
    Ok(())
}

/// 重进主菜单的初始化重走（同 [`reapply_options_init`] 口径——原版主菜单屏
/// 按需构造、槽55 每构造执行一次；单趟构建 ⇒ 切入 screen 2 时重走）。返回
/// 可见性是否变化（变化才需 refresh）。
pub(super) fn reapply_main_menu_init(rt: &mut crate::glue::evtrt::EventRuntime) -> bool {
    match crate::glue::evtrt::realmselect::apply_slot55_init(&mut rt.mgr.arena) {
        Ok(changed) => changed,
        Err(e) => {
            println!("MM-REALM-SELECT-INIT-ERROR detail={e:?} (RealmSelect 帧缺席——结构化行)");
            false
        }
    }
}

/// 重进 Options 的初值重走（2026-11-19 设置交互窗；未决⑤ 对接口径——
/// 原版按需构造屏〔构建尾装载 E-0289⑤〕，本窗 16 屏单趟构建 ⇒ 切入
/// screen 3 时重走同一装载体，读源=落盘后端（由调用方先全量重载）。
///
/// 「重新进入读回」= 用户编辑值 → OK 落盘 → 重进屏控件态=落盘值。
pub(super) fn reapply_options_init(rt: &mut crate::glue::evtrt::EventRuntime, why: &str) {
    apply_options_init_tagged(rt, &format!("OPTIONS-PREFS-REINIT why={why}"));
}

fn apply_options_init_tagged(rt: &mut crate::glue::evtrt::EventRuntime, line: &str) {
    use crate::glue::evtrt::opttabs::{
        apply_options_prefs_init, PrefsInitEvent, OPTIONS_INIT_SEQUENCE, OPTIONS_INIT_VT10C_SLOTS,
    };
    // 读前置物化（FUN_6f023ed0 未命中 atol 默认值回存——读闭包 Fn 域，
    // 先读后查两段承载）。
    let mut reads = std::collections::BTreeMap::new();
    for id in OPTIONS_INIT_SEQUENCE
        .iter()
        .map(|&(id, _)| id)
        .chain(0..4u32)
        .chain(OPTIONS_INIT_VT10C_SLOTS.iter().map(|&(_, src)| src))
    {
        let v = rt.prefs.read_int(id);
        reads.insert(id, v);
    }
    let mut ok = std::mem::take(&mut rt.ok_values);
    let mut log = Vec::new();
    apply_options_prefs_init(
        &|id| reads.get(&id).copied().unwrap_or(0),
        &|id| ok.get(&id).copied().unwrap_or(0) != 0,
        &mut log,
    );
    let mut writes = Vec::new();
    let mut flips = 0usize;
    for ev in &log {
        match ev {
            PrefsInitEvent::SliderSet { id, value }
            | PrefsInitEvent::ListSelected { id, value }
            | PrefsInitEvent::TextFormatted { id, value } => {
                ok.insert(*id, *value);
                writes.push(format!("{id:#x}={value}"));
            }
            PrefsInitEvent::CheckboxFlipped { id, on, .. } => {
                ok.insert(*id, *on as i32);
                flips += 1;
                writes.push(format!("{id:#x}={}", *on as i32));
            }
            PrefsInitEvent::QuadVolumeSet { values } => {
                for (k, &v) in values.iter().enumerate() {
                    ok.insert(k as u32, v);
                    writes.push(format!("{k:#x}={v}"));
                }
            }
            _ => {}
        }
    }
    rt.ok_values = ok;
    println!(
        "{line} events={} writes={} flips={} seq={} vt10c={} values=[{}] (E-0289 FUN_6f295030 槽55 构建尾；audio-flags-on-flips=装配期未接线沿留)",
        log.len(),
        writes.len(),
        flips,
        crate::glue::evtrt::opttabs::OPTIONS_INIT_SEQUENCE.len(),
        crate::glue::evtrt::opttabs::OPTIONS_INIT_VT10C_SLOTS.len(),
        writes.join(","),
    );
}

/// 偏好装载（E-0005/32/36 读链；Selector::All=FUN_6f024bf0 全量装载形）。
fn load_prefs(rt: &mut crate::glue::evtrt::EventRuntime, kind: PrefsStoreKind) -> MenuPrefsStore {
    match kind {
        PrefsStoreKind::Registry => {
            #[cfg(feature = "win32")]
            {
                let mut store = crate::prefs::win32_registry::Win32Registry::new();
                match rt
                    .prefs
                    .load_from_registry(&mut store, crate::prefs::Selector::All)
                {
                    Ok(()) => println!(
                        "PREF-LOADED store=registry selector=all (E-0005/32/36 读链：HKCU→HKLM 回落)"
                    ),
                    Err(e) => println!("PREF-LOAD-ERROR store=registry detail={e:?}"),
                }
                MenuPrefsStore::Registry(store)
            }
            #[cfg(not(feature = "win32"))]
            {
                println!(
                    "PREF-LOAD-SKIPPED store=registry reason=win32-feature-off (结构化降级：读经默认值承载)"
                );
                MenuPrefsStore::Unavailable
            }
        }
        PrefsStoreKind::Memory => {
            let mut store = super::MemoryRegistryStore::default();
            match rt
                .prefs
                .load_from_registry(&mut store, crate::prefs::Selector::All)
            {
                Ok(()) => println!("PREF-LOADED store=memory selector=all (测试承载)"),
                Err(e) => println!("PREF-LOAD-ERROR store=memory detail={e:?}"),
            }
            MenuPrefsStore::Memory(store)
        }
    }
}
