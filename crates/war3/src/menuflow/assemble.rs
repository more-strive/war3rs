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

// ── 子模块注记：装配域分文件承载（2026-12-11 第三轮拆分班）——font（字体装配，fontraster 门内）、
// audio（音频解析器/已载偏好应用/补丁解析器）、art（菜单雾/背景模型美术/Logo 精灵）、
// init（构建期 Options/MainMenu 初值重走与偏好装载）；主装配序 `assemble_with_display_modes`
// （单函数）与根常量、安装根辅助留根；对外路径经再导出零变更 ──
mod art;
mod audio;
/// 字体装配核（fontraster 门内；HUD-EMIT-W R342 起对局入口复用
/// `assemble_font_reads`——读取闭包注入单源）。
pub mod font;
mod init;

use art::*;
use audio::*;
#[cfg(feature = "fontraster")]
use font::*;
use init::*;

pub(in crate::menuflow) use audio::apply_loaded_audio_preferences;
pub(crate) use audio::PatchResolver;
pub(in crate::menuflow) use init::{reapply_main_menu_init, reapply_options_init};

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
        master_flags: crate::audio::category::WordView,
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
        campaign_fade: None,
        hover_frame: None,
        pressed_frame: None,
        focus_frame: None,
        exit_requested: false,
        bn_buttons_disabled: menu_bn_gate,
        prefs_store,
        loading: None,
        loading_visual: None,
        loading_map_path_pending: None,
        loading_visual_epoch: 0,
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
        pending_chatroom_start: None,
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
        // R394 五屏列表子屏（E-0317①/E-0320③/E-0323④）：`MapListBox.fdf` 背板＋滚动条
        // 槽 55 运行期承载（屏 8/9 同构先例＝lan::LanSubScreens::build）。
        ml.subscreens = super::lan::LanSubScreens::build(5, &compiler, &dfa, &faces);
        ml.subscreens.text_measurer = meas;
        menu.map_list = Some(ml);

        let mut cc = super::maplist::SkirmishMapListState::new_file_list(
            6,
            crate::glue::maplist::FilterMode::Campaign,
            &gamedir,
            None,
        );
        cc.set_world_edit_table(we_table.clone());
        cc.text_measurer = meas;
        cc.subscreens = super::lan::LanSubScreens::build(6, &compiler, &dfa, &faces);
        cc.subscreens.text_measurer = meas;
        menu.custom_campaign_list = Some(cc);

        let mut vr = super::maplist::SkirmishMapListState::new_file_list(
            13,
            crate::glue::maplist::FilterMode::Replay,
            &gamedir,
            None,
        );
        vr.set_world_edit_table(we_table.clone());
        vr.text_measurer = meas;
        vr.subscreens = super::lan::LanSubScreens::build(13, &compiler, &dfa, &faces);
        vr.subscreens.text_measurer = meas;
        menu.view_replay_list = Some(vr);

        let mut ls = super::maplist::SkirmishMapListState::new_file_list(
            14,
            crate::glue::maplist::FilterMode::SignedReplay,
            &gamedir,
            Some("Default"),
        );
        ls.set_world_edit_table(we_table.clone());
        ls.text_measurer = meas;
        ls.subscreens = super::lan::LanSubScreens::build(14, &compiler, &dfa, &faces);
        ls.subscreens.text_measurer = meas;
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
        lmc.set_minimap_art(super::minimap::load_icon_art(
            &mut menu.chain,
            &menu.gamedir,
            Some(&we_table),
        ));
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
        lml.subscreens = super::lan::LanSubScreens::build(10, &compiler, &dfa, &faces);
        lml.subscreens.text_measurer = meas;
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
        // E-0341 事实④ 文案键（COUNTDOWN-W R204）：`TIMER_COUNTDOWN`∈
        // GlobalStrings.fdf（War3Patch/War3xLocal 行同 sha256 `c4cdd753…`＝
        // `|Cffff0000游戏将在|R%d|Cffff0000秒后开始…`）。miss＝引擎
        // `FUN_6f090b00` dest 清空面＝空串（tick 出空行），不落键名。
        lan_chatroom.countdown_format = compiler
            .strings()
            .ok()
            .and_then(|sd| sd.resolve(super::lan::countdown::TIMER_COUNTDOWN_KEY).ok())
            .map(str::to_owned)
            .unwrap_or_default();
        if lan_chatroom.countdown_format.is_empty() {
            println!("COUNTDOWN-FORMAT-MISS key=TIMER_COUNTDOWN (GlobalStrings.fdf miss；引擎 dest 清空面＝空串)");
        }
        menu.lan_chatroom = Some(lan_chatroom);
        menu.lan_gamename_template = resolve_str("GAMENAME");
        for key in [
            "NETERROR_NOPLAYERNAMESPECIFIED",
            "NETERROR_NOGAMESPECIFIED",
            "NETERROR_NOMAPSELECTED",
            "NETERROR_NOSAVEDGAMESELECTED",
            "ERROR_ID_GAMEFULL",
            // E-0338 S6：StartGame 臂非法阵容三支取串（`GlobalStrings.fdf` `NEED_*`；串指针
            // 0x6f9830d8/`0x6f9830ec`/`0x6f983100` → `FUN_6f090b00` 按名取串）。
            "NEED_MORE_THAN_ONE",
            "NEED_AT_LEAST_TWO",
            "NEED_MORE_TEAMS",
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

    // 7d. Campaign 屏（屏 7）`SlidingDoors` 淡入淡出精灵装配（E-0270 增补·
    //     MENU-CAMPLOAD-EV 事实⑥，R514）：FDF BackgroundArt `.mdl`→`.mdx`→MDLX
    //     解析——定时器 (7,0x13)/(7,0x14)/(7,0x15) 媒体时长源（切屏经
    //     `sync_timer_media_for_screen` 登记）。序列发射面（渲染侧）不在本步。
    menu.campaign_fade = assemble_campaign_fade_sprite(
        menu.slots[crate::menuflow::cornerseq::CAMPAIGN_SCREEN as usize].as_ref(),
        &mut menu.chain,
        &menu.gamedir,
    );

    // 8. DialogWar3 弹窗层装配（E-0246 单例；首批屏 case 无 DialogChain
    //    站点=菜单相位零自然触发——机制接入+测试驱动）。
    match compiler.build("DialogWar3", &dfa, &faces) {
        Ok(mut tree) => {
            super::runtime::dialog::bind_backdrop(&mut tree);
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
