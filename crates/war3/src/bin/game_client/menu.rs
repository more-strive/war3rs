//! game_client 菜单相位（P1 启动链/主菜单纵向窗 2026-11-16）：`--map` 缺席时
//! 的正式入口行为面——**glue 菜单链**（boot→Title→MainMenu→SinglePlayer/
//! Options 纵向），把 menu_preview 已验证的装配能力（同源工程胶水）接入正式
//! game 入口。工程装配面，非行为证据产出（AGENTS：纯工程面不伪造行为证据）；
//! 装配序全部消费**已登记**证据与已落码产品面，零新取证零新 E-ID。
//!
//! # 证据契约（消费面清单，全部在库）
//!
//! - **E-0015/E-0008**（boot 默认首屏=Title 屏 0，构造初值；SetScreen 状态机
//!   +24 屏枚举）+**E-0126⑩**（Title 事件 1→SetScreen(2)）——boot 入屏 0、
//!   导航键面承载 Title case1（触发源宿主侧未逐键取证=显式工程接线，与
//!   menu_preview 同声明）。
//! - **E-0008/E-0059/E-0063/E-0166/E-0090**（工厂链/槽55/描述符表）——
//!   `glue::screenmgr` 产品面：build_screen→屏根名补登记→register_screen→
//!   set_screen_with_audio。首刀屏域=`FIRST_BATCH` [0,2,3,4]（本窗范围
//!   Title/MainMenu/Options/SinglePlayer）；支持域外屏切=UnimplementedScreen
//!   显式结构化行（不静默，E-0008 framedef-not-found 同语义门）。
//! - **E-0114**（MM 34 case）+**E-0120/E-0121**（Options 24 case+延迟切屏
//!   闭环：case0x19/0x16 写读、`==1` Loading 跳过、`==0xf` BN Gateways 沿留）
//!   +**E-0122**（SP 27 case；case0x1a 消费触发未证=登记不切换）+**E-0064③**
//!   （SP 槽21 N=2 直切回 MM）——`glue::evtrt` case 分发+`pump` 延迟写边沿
//!   （menu_preview `pump_batch` 同源序）。
//! - **E-0094/E-0117/E-0169/E-0101/E-0108/E-0167**（键盘导航运行期）——
//!   `evtrt::key_face` 归类→tab_key/return_key/space_key/escape_key；宿主/OS
//!   读数=显式承载（焦点门 hwnd 对/GetKeyState 修饰带=输入读数常量，真窗
//!   读数归 TR-HARNESS；沿 menu_preview 同声明）。
//! - **E-0029×E-0129**（屏→音频描述符表+AudioDirector 编排）——切屏统一经
//!   `set_screen_with_audio`；后端=`NullBackend`（真设备输出归 TR-HARNESS）；
//!   解析器=War3Patch.mpq war3skins（缺失=全 miss，enter_screen 失败回退原名
//!   语义内建）。
//! - **E-0218/E-0003/E-0044**（installroot 定位→校验→四档开链；链序=覆盖序）
//!   +**E-0010**（FrameDef.toc+三模板）+**E-0083/E-0069**（BackdropBackground）
//!   +**E-0045/51/57**（BLP 解码）+**E-0005**（宿主 800×600）+**E-0140/E-0143
//!   /E-0216**（布局求值+槽9 走查→DrawList）——屏视觉槽装配（menu_preview
//!   装配序同源）。
//! - **E-0150/E-0217/E-0105/E-0224**（字体+出字，**fontraster 门内**）——门关
//!   构建打印 `TEXT-EMIT-SKIPPED` 结构化行（不静默），门开=真图集出字。
//!
//! # 结构化沿留（本刀不实现，显式登记不静默）
//!
//! - `SPRITE-LAYERS-PENDING`：三层精灵帧背景（E-0233）+MainMenu3D 动画模型
//!   （E-0235 刀10）——menu_preview 已接线，game_client 菜单相位下一刀接入。
//! - `SUBMIT-AUDIT`：每呈现帧提交带审计行（menu_preview 已接线）——下一刀。
//! - `--audio-backend recording`：录制后端（menu_preview 诊断面）——下一刀。
//! - 扩屏（5/6/7/8/9/11..15）装配：随各自页面刀进入 game_client 菜单相位。
//!
//! # 结构化输出（GBK 控制台——打印行一律 ASCII）
//!
//! `MENU-MODE`/`INSTALL-ROOT`/`CORPUS`/`FONT`(门开)/`SCREEN-BUILT`/`TEXTURE
//! -MISSING`/`TEXT-EMIT`/`TEXT-EMIT-SKIPPED`/`SCREENSET`/`SCREEN-SWITCHED`/
//! `AUDIO-LEFT`/`AUDIO-ENTERED`/`AUDIO-ABSENT`/`UNIMPLEMENTED-SCREEN`/
//! `SCREEN-ERROR`/`FOCUS-TRANSFER`/`CASE-DISPATCHED`/`ESC-ROUTED`/`INTERNAL
//! -SWITCH`/`AUDIO-TRANSITION-SKIPPED`/`LOADING-SKIP`/`BNET-GATEWAYS-DEFERRED`
//! /`MODE-FIELD-WRITTEN`/`UNROUTED-KEY`/`KEYS-SKIPPED`/`ARG-IGNORED-MENU`/
//! `SUMMARY`；失败=`INSTALL-ROOT-ERROR`/`BLOCKED`+码 3、`GPU-FAILED`+码 5。

use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use war3::audio::{AudioDirector, LoopFrameState, NameResolver, NullBackend};
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::builders;
use war3::glue::evtrt::{
    self, ActionEvent, EventRuntime, KbdNavEvent, KbdNavInput, KeyFace, SiblingRow, ESC_KEY_CODE,
};
use war3::glue::screenmgr::{self, BuildError, ExtEvent, ScreenEvent};
use war3::glue::Screens;
use war3::loader::installroot::{open_install_root_default, InstallRootError, OpenedInstallRoot};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
#[cfg(feature = "fontraster")]
use war3::render::UI_TEXTURE_FLAGS_BASE;
use war3::render::{
    backdrop_background, upload_rgba8_mips, walk_screen, wgpu, DrawList, GpuUiRenderer,
    MAX_QUADS_PER_BATCH,
};

use super::{Args, EXIT_GPU, EXIT_INSTALL_ROOT, EXIT_OK, HOST_H, HOST_W};

/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值；FRIZQT＝引擎硬编码回退
/// 字体，E-0096 终裁①）。fontraster 门内校验（门关=字体面整体跳过）。
#[cfg(feature = "fontraster")]
const FRIZQT_LEN: usize = 62_316;
#[cfg(feature = "fontraster")]
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

/// FrameDef 装载路径尾部三模板（E-0010 TOC 之外补载的模板档；frameui_e0216
/// 先例——menu_preview 同表同源）。
const EXTRA_TEMPLATE_PATHS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

/// 音频编排调用方承载值（E-0029/E-0129：`version`=`DAT_6fb592f0` 运行期值未证，
/// 调用方承载——menu_preview 同值同纪律，不另立猜测）。
const AUDIO_VERSION: u32 = 1;
const AUDIO_PICK: i32 = 0;
const AUDIO_RAND: u32 = 0;

/// UI 定标（E-0235 增补·定标面勘误②：0.8 FDF 单位=宿主满宽——有效像素尺度
/// =宿主宽/0.8；800×600 下=1000。menu_preview 同源）。
const UI_SCALE: f32 = HOST_W as f32 / 0.8;

/// 全局 Y 分辨率缩放承载（DAT_6fbbd358 工程值=1.0；E-0224① 行高下限
/// 2.0/scale 入参面；menu_preview 同值）。fontraster 门内（出字入参）。
#[cfg(feature = "fontraster")]
const MENU_Y_SCALE: f32 = 1.0;

/// 焦点门 hwnd 对（宿主/OS 读数显式承载：键入只投递前台窗＝门开同形；真窗
/// hwnd 读数归 TR-HARNESS——menu_preview 同常量同声明）。
const MENU_HWND: u32 = 1;

/// 图集页边长（E-0135 语料纹理惯例 256 幂次方档；fontraster 门内）。
#[cfg(feature = "fontraster")]
const ATLAS_PAGE_SIZE: u32 = 256;

// ---------------------------------------------------------------------------
// 语料装载面（E-0218/E-0003/E-0044；menu_preview 同源）
// ---------------------------------------------------------------------------

/// `--datadir` 目录 → gamedir 形（绝对+尾杠；E-0218 gamedir 形，menu_preview
/// 同源）。
fn normalize_gamedir(raw: &str) -> Result<String, String> {
    let path = Path::new(raw);
    if !path.is_dir() {
        return Err(format!("--datadir is not a directory: {raw}"));
    }
    let canon =
        std::fs::canonicalize(path).map_err(|e| format!("--datadir canonicalize({raw}): {e}"))?;
    let mut s = canon.to_string_lossy().into_owned();
    if !s.ends_with(war3::loader::installroot::DIR_SEP) {
        s.push(war3::loader::installroot::DIR_SEP);
    }
    Ok(s)
}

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

/// 定位→校验→四档开链（E-0218 运行时链；menu_preview 同源——`--datadir`
/// 显式给或 `current_exe` 缺省〔E-0218 R1〕）。
fn open_root_with_chain(datadir: Option<&str>) -> Result<(OpenedInstallRoot, ArchiveChain), i32> {
    let exe_like = match datadir {
        Some(raw) => match normalize_gamedir(raw) {
            Ok(p) => p,
            Err(msg) => {
                eprintln!("ARG-ERROR: {msg}");
                return Err(super::EXIT_USAGE);
            }
        },
        None => match std::env::current_exe() {
            Ok(p) => p.to_string_lossy().into_owned(),
            Err(_) => {
                print_install_root_error(&InstallRootError::CurrentExeUnavailable);
                return Err(EXIT_INSTALL_ROOT);
            }
        },
    };
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&exe_like, &mut chain).map_err(|e| {
        print_install_root_error(&e);
        EXIT_INSTALL_ROOT
    })?;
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

/// 经链读整文件（`open_file`→`read_file_rec` 全读；本地盘分支〔Allow Local
/// Files 散文件，E-0093 运行态门默认关〕不在本装配面——命中即报错不猜）。
fn chain_read(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> io::Result<Vec<u8>> {
    let opened = chain.open_file(name.as_bytes(), 0, gamedir).map_err(|e| {
        io::Error::other(format!(
            "chain open_file({name}) last_error={}",
            e.last_error
        ))
    })?;
    let fid = match opened {
        OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } => fid,
        other => {
            return Err(io::Error::other(format!(
                "chain open_file({name}) non-archive exit {other:?}"
            )));
        }
    };
    let real = chain.files[fid]
        .block
        .as_ref()
        .map(|b| b.entry.real_size as usize)
        .ok_or_else(|| io::Error::other(format!("chain filerec {name} without block")))?;
    let mut buf = vec![0u8; real];
    let mut done = 0usize;
    while done < buf.len() {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .map_err(|e| {
                io::Error::other(format!(
                    "chain read_file_rec({name}) last_error={}",
                    e.last_error
                ))
            })?;
        if n == 0 {
            return Err(io::Error::other(format!(
                "chain read_file_rec({name}) short read"
            )));
        }
        done += n;
    }
    Ok(buf)
}

// ---------------------------------------------------------------------------
// 字体装配（fontraster 门内；E-0150/E-0217/E-0105/E-0224）
// ---------------------------------------------------------------------------

/// 图集运行期句柄（'static 泄漏承载共享——fontraster_e0217 先例同注记：库存
/// 活期被装箱逃逸延长，与进程等宽）。
#[cfg(feature = "fontraster")]
struct FontRuntime {
    cache: &'static std::cell::RefCell<war3::font::raster::GlyphCache<'static>>,
    atlas: &'static std::cell::RefCell<war3::font::raster::GlyphAtlas>,
}

/// 装配 FRIZQT FreeType 链+图集并打启动探针行（menu_preview `assemble_font`
/// 同源：`layout_line` 已证子集+`text_markup_quads_e0224` 真字形发射冒烟）。
#[cfg(feature = "fontraster")]
fn assemble_font(chain: &mut ArchiveChain, gamedir: &Path) -> Result<FontRuntime, String> {
    use war3::font::raster::{Align, FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::loader::installroot::{hex_lower, Sha256};
    use war3::render::{text_markup_quads_e0224, AtlasGlyphProvider};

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
    let cache = Box::leak(Box::new(std::cell::RefCell::new(GlyphCache::new(face))));
    let atlas = Box::leak(Box::new(std::cell::RefCell::new(GlyphAtlas::new(
        ATLAS_PAGE_SIZE,
    ))));
    let mut cache_probe = cache.borrow_mut();
    let probe = cache_probe
        .layout_line("Warcraft III", 16, f32::INFINITY, Align::Left)
        .map_err(|e| format!("layout_line probe: {e}"))?;
    drop(cache_probe);
    let probe_provider = AtlasGlyphProvider::new(cache, atlas, 0);
    let probe_quads = text_markup_quads_e0224(
        "Warcraft III",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        [1.0; 4],
        [0.0; 2],
        16.0,
        MENU_Y_SCALE,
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
    Ok(FontRuntime { cache, atlas })
}

// ---------------------------------------------------------------------------
// 屏视觉槽 + 菜单运行期（menu_preview 同源装配序）
// ---------------------------------------------------------------------------

/// 一屏的呈现载体（list=装配期 `walk_screen`+TEXT 出字求值产物；payloads 为
/// BLP mip0 载荷，GPU 上传归呈现首帧惰性）。
struct ScreenVisual {
    list: DrawList,
    payloads: Vec<(u32, u32, Vec<u8>)>,
}

/// 资产域解析（E-0029/E-0129：assetreg 只读消费——War3Patch.mpq war3skins
/// 安装后只读流；缺失=全 miss〔enter_screen 失败回退原名语义内建〕）。
struct PatchResolver {
    flow: Option<war3::assetflow::AssetFlow>,
}

impl NameResolver for PatchResolver {
    fn resolve(&self, name: &str) -> Option<String> {
        self.flow.as_ref().and_then(|f| f.resolve_hit(name).ok())
    }
}

fn open_patch_resolver(base: &Path) -> PatchResolver {
    let mpq = base.join("War3Patch.mpq");
    let flow = (|| -> io::Result<war3::assetflow::AssetFlow> {
        let mut archive = war3::mpq::Archive::open(&mpq)?;
        let crypt = war3::mpq::CryptTable::new();
        let skins = archive.read_file(&crypt, b"UI\\war3skins.txt")?;
        let mut flow = war3::assetflow::AssetFlow::open(&[mpq])?;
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

/// 键盘宿主读数（显式承载：修饰键带=winit 按下态；E-0117 入参侧）。
#[derive(Debug, Clone, Copy, Default)]
struct InputReadings {
    ctrl: bool,
    shift: bool,
    alt: bool,
}

/// 激活门读数（逐控件 type/flags 归属不在库，调用方供给——激活路 type 集
/// {6,10,0x10,0x14}（E-0094④ 跳表）取 10，flags 0=无 RETURN 不激活位；
/// menu_preview 同常量同声明）。
const MENU_ACTIVATE_GATE: evtrt::ActivateGate = evtrt::ActivateGate {
    flags: 0,
    obj_type: 10,
};

/// 菜单相位运行期（headless/在窗共用；一切切屏经 `set_screen_with_audio`）。
struct MenuRuntime {
    rt: EventRuntime,
    screens: Screens<'static>,
    director: AudioDirector<NullBackend, PatchResolver>,
    slots: Vec<Option<ScreenVisual>>,
}

impl MenuRuntime {
    /// SetScreen 统一过渡入口（E-0008 状态机+E-0029 描述符×E-0129 编排；
    /// menu_preview `switch_with_audio` 同源）。
    fn switch_with_audio(&mut self, target: u8, path: &str) {
        let from = self.rt.mgr.current;
        let log0 = self.rt.mgr.log.len();
        match self.rt.mgr.set_screen_with_audio(
            target,
            0,
            &mut self.director,
            &self.screens,
            AUDIO_VERSION,
            AUDIO_PICK,
            AUDIO_RAND,
        ) {
            Ok(_outcome) => {
                println!("SCREEN-SWITCHED from={} to={} path={path}", opt_u8(from), target);
                for e in &self.rt.mgr.log[log0..] {
                    if let ScreenEvent::Ext(x) = e {
                        match x {
                            ExtEvent::AudioLeft { screen } => {
                                println!("AUDIO-LEFT screen={screen}");
                            }
                            ExtEvent::AudioEntered { screen, outcome } => {
                                println!("AUDIO-ENTERED screen={screen} outcome={outcome:?}");
                            }
                            ExtEvent::AudioAbsent { screen } => {
                                println!("AUDIO-ABSENT screen={screen} (E-0008 音频 -1 槽)");
                            }
                            _ => {}
                        }
                    }
                }
            }
            Err(BuildError::UnimplementedScreen(i)) => println!(
                "UNIMPLEMENTED-SCREEN screen={i} path={path} reason=screen-not-built-or-unsupported (E-0008 framedef-not-found 同语义门)"
            ),
            Err(other) => println!("SCREEN-ERROR path={path} detail={other:?}"),
        }
    }

    /// 键面运行期（E-0094④ 键面归类→tab/return/space/escape；menu_preview
    /// `feed_key` 同源。批尾 pump 消费延迟切屏边沿）。
    fn feed_face(&mut self, face: KeyFace, r: &InputReadings) {
        // Title case1（E-0126⑩ 事件1→SetScreen(2)）：触发源宿主侧未逐键取证，
        // 菜单相位以四导航键面显式承载并统一走音频过渡入口（工程接线声明，
        // menu_preview 同声明）。
        if self.rt.mgr.current == Some(0) {
            if matches!(
                face,
                KeyFace::Tab | KeyFace::Return | KeyFace::Space | KeyFace::Escape
            ) {
                self.switch_with_audio(2, "title-case1");
            } else {
                println!("UNROUTED-KEY face=unrouted screen=0 (E-0102 口径：不在库键不造)");
            }
            return;
        }
        let Some(cur) = self.rt.mgr.current else {
            return;
        };
        let since = self.rt.log.len();
        match face {
            KeyFace::Tab => {
                let nav = nav_input(&self.rt, cur, r);
                for e in self.rt.tab_key(cur, &nav) {
                    print_kbdnav(&e);
                }
            }
            KeyFace::Return => {
                let out = self.rt.return_key(cur, &MENU_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Space => {
                let out = self.rt.space_key(cur, &MENU_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Escape => {
                // MainMenu 槽21 分流输入 None（realm 态/栈尾值=宿主态，E-0121③
                // 沿留⑤——路由登记不执行）；Options=Cancel 同体执行面；SP=N 表
                // 直切族（E-0064③）——menu_preview 同源。
                let out = self.rt.escape_key(cur, ESC_KEY_CODE, None);
                for e in &out {
                    print_kbdnav(e);
                }
            }
            KeyFace::Unrouted => {
                println!("UNROUTED-KEY face=unrouted screen={cur} (E-0102 口径：不在库键不造)");
            }
        }
        self.pump_batch(Some(cur), since);
    }

    /// 激活批后置：扩屏 case 路由（E-0123/E-0125/E-0126 退场语义消费——
    /// 路由门=`ROUTE_SCREENS`；首批四屏 case 全在 evtrt 内分发，此路本刀
    /// 不触，保留同源形供扩屏刀）。
    fn after_activation(&mut self, cur: u8, out: &[KbdNavEvent]) {
        for e in out {
            print_kbdnav(e);
        }
        if screenmgr::ROUTE_SCREENS.contains(&cur) {
            let cases: Vec<u32> = out
                .iter()
                .filter_map(|e| match e {
                    KbdNavEvent::Dispatched { case, .. } => Some(*case),
                    _ => None,
                })
                .collect();
            for case in cases {
                let log0 = self.rt.mgr.log.len();
                match self.rt.mgr.route_case(cur, case) {
                    Ok(()) => {
                        for e in &self.rt.mgr.log[log0..] {
                            if let ScreenEvent::Ext(x) = e {
                                println!("EXT-EVENT screen={cur} case={case:#x} event={x:?}");
                            }
                        }
                    }
                    Err(screenmgr::RouteError::UnknownCase { screen, code }) => {
                        println!("ROUTE-UNKNOWN screen={screen} case={code:#x} (case 表=在案全集)");
                    }
                    Err(screenmgr::RouteError::ScreenUnsupported(i)) => {
                        println!("UNIMPLEMENTED-SCREEN screen={i} reason=route-gate");
                    }
                }
            }
        }
    }

    /// 批尾 pump（E-0121 case0x19/0x16 的「SetScreen([字段])」步——经音频
    /// 过渡入口承载；边沿=本批 DelayedWrite 事件；`==1` Loading 跳过与
    /// `==0xf` BN Gateways 沿既有 consume 面。menu_preview `pump_batch`
    /// 同源序）。
    fn pump_batch(&mut self, batch_cur: Option<u8>, since: usize) {
        let mut switched = false;
        let writes: Vec<(u8, u32)> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::DelayedWrite { screen, value } => Some((*screen, *value)),
                _ => None,
            })
            .collect();
        for (screen, value) in writes {
            match screen {
                2 => {
                    if value == 1 {
                        let _ = self.rt.mgr.consume_delayed_main_menu();
                        println!("LOADING-SKIP screen=2 value=1 (载入流自管，E-0121②)");
                    } else if value == screenmgr::targets::DELAYED_BNET_GATEWAYS {
                        let _ = self.rt.mgr.consume_delayed_main_menu();
                        println!("BNET-GATEWAYS-DEFERRED screen=2 value=0xf (链体沿留，E-0121)");
                    } else {
                        self.switch_with_audio(value as u8, "delayed-main-0x250");
                        switched = true;
                    }
                }
                3 => {
                    // E-0121 case0x16 形：`SUSPEND|=1` 前置 + SetScreen([+0x180])。
                    self.rt.mgr.set_suspend();
                    self.switch_with_audio(value as u8, "delayed-options-0x180");
                    switched = true;
                }
                4 => {
                    // SP 模式字段写（E-0122② +0x2c0）：**消费步 case0x1a 触发链
                    // 未证**（NonFdf，E-0122⑤）——不自动切屏，结构化登记。
                    println!(
                        "MODE-FIELD-WRITTEN screen=4 id={value} (case-0x1a consumption trigger unproven - no auto switch, E-0122)"
                    );
                }
                _ => {}
            }
        }
        let now = self.rt.mgr.current;
        if !switched && now != batch_cur {
            // 直切族（SP 槽21 N=2 等）：切屏在 screenmgr 内部完成——音频离屏
            // 停无法前置（leave 先于卸载序），显式登记不静默（menu_preview 同）。
            println!(
                "INTERNAL-SWITCH from={} to={}",
                opt_u8(batch_cur),
                opt_u8(now)
            );
            println!(
                "AUDIO-TRANSITION-SKIPPED reason=direct-switch-inside-screenmgr (leave-先于-unload 序不可后置，screenmgr 时序注记)"
            );
        }
    }

    /// 当前屏呈现载体（无视觉槽屏=Title NO-DRAW=None）。
    fn current_slot(&self) -> Option<&ScreenVisual> {
        let cur = self.rt.mgr.current?;
        if cur >= 24 {
            return None;
        }
        self.slots[cur as usize].as_ref()
    }
}

fn opt_u8(v: Option<u8>) -> String {
    v.map(|n| n.to_string()).unwrap_or_else(|| "-".to_owned())
}

/// 兄弟序表行（读数形状：控件注册序投影+门读数显式开；menu_preview 同源）。
fn nav_rows(rt: &EventRuntime, screen: u8) -> Vec<SiblingRow> {
    rt.screens[screen as usize]
        .as_ref()
        .map(|s| {
            s.control_set
                .iter()
                .enumerate()
                .map(|(i, n)| SiblingRow {
                    control: n.frame.0,
                    order: i as i32,
                    enabled: true,
                    visible: true,
                    child_hwnd: n.frame.0,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn nav_input(rt: &EventRuntime, screen: u8, r: &InputReadings) -> KbdNavInput {
    KbdNavInput {
        mgr_hwnd: MENU_HWND,
        foreground_hwnd: MENU_HWND,
        ctrl_down: r.ctrl,
        shift_down: r.shift,
        alt_down: r.alt,
        table_gate_open: true,
        rows: nav_rows(rt, screen),
        list: None,
    }
}

/// 键盘导航事件结构化行（menu_preview `print_kbdnav` 同源）。
fn print_kbdnav(e: &KbdNavEvent) {
    match e {
        KbdNavEvent::FocusGate(open) => println!("FOCUS-GATE open={open}"),
        KbdNavEvent::ModifierProbe { which, vk, down } => {
            println!("MODIFIER-PROBE which={which} vk={vk:#x} down={down}");
        }
        KbdNavEvent::TabRoute(r) => println!("TAB-ROUTE {r:?}"),
        KbdNavEvent::SiblingWalk(calls) => println!("SIBLING-WALK calls={}", calls.len()),
        KbdNavEvent::ListStep(calls) => println!("LIST-STEP calls={}", calls.len()),
        KbdNavEvent::FocusTransfer { control, set } => {
            println!("FOCUS-TRANSFER control={control} set={set} (E-0169⑤)");
        }
        KbdNavEvent::NoTarget => println!("TAB-NO-TARGET (表门关/参与表空/type-0xF 无命中)"),
        KbdNavEvent::Activated {
            control,
            key,
            param,
            face,
        } => println!(
            "ACTIVATED control={control} key={key:#x} param={param} ctrl-events={}",
            face.len()
        ),
        KbdNavEvent::ActivateBlocked { control, reason } => {
            println!("ACTIVATE-BLOCKED control={control} reason={reason}");
        }
        KbdNavEvent::Dispatched { screen, case } => {
            println!("CASE-DISPATCHED screen={screen} case={case:#x}");
        }
        KbdNavEvent::EscRouted {
            screen,
            handler_va,
            status,
        } => {
            println!("ESC-ROUTED screen={screen} handler={handler_va:#x} status={status:?}");
        }
    }
}

// ---------------------------------------------------------------------------
// 装配（Game.dll 静态面→FDF→字体→首批四屏）
// ---------------------------------------------------------------------------

/// 菜单相位装配（返回运行期或 (BLOCKED 行已打, 退出码)）。
fn assemble(datadir: Option<&str>) -> Result<MenuRuntime, i32> {
    // 1. 安装根：定位→校验→四档开链（E-0218；失败=INSTALL-ROOT-ERROR+码 3）。
    let (opened, mut chain) = open_root_with_chain(datadir)?;
    let gamedir = PathBuf::from(opened.root.base());

    // 2. Game.dll 静态面（磁档直读→PE/DFA/ValueFaces/Screens 描述符表
    //    E-0008/E-0029；'static 泄漏承载共享——menu_preview 同源）。
    let game_dll = match std::fs::read(opened.root.join("Game.dll")) {
        Ok(b) => b,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Game.dll read: {e}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    let leaked: &'static [u8] = Box::leak(game_dll.into_boxed_slice());
    let pe = match PeImage::parse(leaked) {
        Ok(p) => p,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=PeImage::parse Game.dll: {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    let dfa = match Dfa::from_pe(&pe) {
        Ok(d) => d,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Dfa::from_pe: {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    let faces = match ValueFaces::from_pe(&pe) {
        Ok(f) => f,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=ValueFaces::from_pe: {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    let screens_tbl = match Screens::parse(&pe) {
        Ok(s) => s,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Screens::parse: {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };

    // 3. FrameDef 语料（E-0010 TOC+三模板；frameui_e0216/menu_preview 先例）。
    let toc = match chain_read(&mut chain, &gamedir, "UI\\FrameDef\\FrameDef.toc") {
        Ok(t) => t,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=FrameDef.toc: {e}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    let mut paths: Vec<String> = match std::str::from_utf8(&toc) {
        Ok(s) => s.split_whitespace().map(str::to_owned).collect(),
        Err(e) => {
            println!("BLOCKED stage=corpus detail=FrameDef.toc utf8: {e}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    println!("CORPUS framedef-toc entries={}", paths.len());
    paths.extend(EXTRA_TEMPLATE_PATHS.map(str::to_owned));
    let defs = match Definitions::load(paths, |p| chain_read(&mut chain, &gamedir, p)) {
        Ok(d) => d,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Definitions::load: {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    let compiler = match defs.compiler() {
        Ok(c) => c,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Definitions::compiler: {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };

    // 3.5 字体装配（fontraster 门：门关=TEXT-EMIT-SKIPPED 结构化行不静默）。
    #[cfg(feature = "fontraster")]
    let font: Option<FontRuntime> = match assemble_font(&mut chain, &gamedir) {
        Ok(f) => Some(f),
        Err(msg) => {
            println!("BLOCKED stage=font detail={msg}");
            return Err(EXIT_INSTALL_ROOT);
        }
    };
    // 门关承载（使用点同门；类型占位=零字体面）。
    #[cfg(not(feature = "fontraster"))]
    let font: Option<()> = None;
    #[cfg(not(feature = "fontraster"))]
    let _ = &font;

    // 4. 菜单运行期：首批四屏（FIRST_BATCH [0,2,3,4]）构建+事件注册
    //    （E-0008/E-0059/E-0166；FDF 名缺失屏=FRAMEDEF-MISSING 行+屏留空）。
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let host = LayoutRect {
        c: [0.0, 0.0, HOST_H as f32, HOST_W as f32],
    };
    let mut slots: Vec<Option<ScreenVisual>> = (0..24).map(|_| None).collect();
    for i in screenmgr::FIRST_BATCH {
        if i == 0 {
            // Title 纯代码屏（E-0102⑦/E-0059）：无 FDF 装载、无槽55 覆写；
            // 视觉面=代码绘制（未证）——空槽承载+NO-DRAW 行（menu_preview 同）。
            if let Err(e) = rt.mgr.build_screen(0, None) {
                println!("BLOCKED stage=runtime detail=build_screen(0): {e:?}");
                return Err(EXIT_INSTALL_ROOT);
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
                return Err(EXIT_INSTALL_ROOT);
            }
        };
        // 屏根 FDF 名补登记（工程接线消费面发现，E-0166⑤ 建入端锚 FUN_6f09fee0
        // 形——缺它则锚定屏根名的 FDF 布局解不出→呈现空 quads；menu_preview 同）。
        if let Some(name) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
            rt.mgr.arena.register_child_name(&name, FrameId(root));
        }
        if let Err(e) = rt.register_screen(i, FrameId(root)) {
            println!("BLOCKED stage=runtime detail=register_screen({i}): {e:?}");
            return Err(EXIT_INSTALL_ROOT);
        }
        let mut list = walk_screen(&rt.mgr.arena, &tree, FrameId(root), host, UI_SCALE, |n| {
            backdrop_background(n).map(str::to_owned)
        });
        // 门关承载（TEXT 出字分支同门——mut 的门关侧使用）。
        #[cfg(not(feature = "fontraster"))]
        let _ = &mut list;
        // BLP 载荷预计算（E-0083/E-0069→E-0135 上传归呈现首帧惰性）。语料缺
        // 文件/解码失败＝逐贴图结构化降级（1×1 透明占位保持贴图索引对位）。
        let mut payloads: Vec<(u32, u32, Vec<u8>)> = Vec::new();
        for path in &list.textures {
            let mut degraded = |why: String| {
                println!("TEXTURE-MISSING path={path} reason={why} fallback=1x1-transparent");
                payloads.push((1, 1, vec![0, 0, 0, 0]));
            };
            let raw = match chain_read(&mut chain, &gamedir, path) {
                Ok(d) => d,
                Err(e) => {
                    degraded(format!("chain-read: {e}"));
                    continue;
                }
            };
            let surface = match war3::assetflow::decode_blp_bytes(&raw, 0) {
                Ok(s) => s,
                Err(e) => {
                    degraded(format!("decode: {e:?}"));
                    continue;
                }
            };
            let payload = match war3::render::rgba8_payload(&surface.pixels, 0) {
                Ok(p) => p,
                Err(e) => {
                    degraded(format!("payload: {e:?}"));
                    continue;
                }
            };
            println!(
                "TEXTURE ok path={path} {}x{} mip0 bytes={}",
                surface.width,
                surface.height,
                payload.len()
            );
            payloads.push((surface.width, surface.height, payload));
        }
        // TEXT 帧出字（fontraster 门内：E-0224②③ 消费接线——menu_preview 同源；
        // 门关=TEXT-EMIT-SKIPPED 结构化行，不静默）。
        #[cfg(feature = "fontraster")]
        if let Some(f) = font.as_ref() {
            let page_base = list.textures.len() as u32;
            let provider = war3::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base);
            let emit = war3::render::emit_screen_text_quads(
                &rt.mgr.arena,
                &tree,
                FrameId(root),
                host,
                UI_SCALE,
                MENU_Y_SCALE,
                &provider,
            );
            let glyph_quads = emit.quads.len();
            list.quads.extend(emit.quads);
            for k in 0..provider.page_count() {
                list.textures.push(format!("atlas://frizqt/page{k}"));
                list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
            }
            for (w, h, p) in provider.page_payloads() {
                payloads.push((w, h, p));
            }
            println!(
                "TEXT-EMIT screen={i} frames={} skipped={} glyph-quads={} atlas-pages={} placements={}",
                emit.frames_emitted,
                emit.frames_skipped,
                glyph_quads,
                provider.page_count(),
                provider.placements(),
            );
        }
        #[cfg(not(feature = "fontraster"))]
        println!("TEXT-EMIT-SKIPPED screen={i} reason=fontraster-feature-off (结构化降级，不静默)");
        let tex_idx_max = list.quads.iter().map(|q| q.texture).max();
        let payload_ok = payloads
            .iter()
            .filter(|(w, h, p)| p.len() == (*w as usize) * (*h as usize) * 4)
            .count();
        let class = rt.mgr.screen(i).map(|s| s.class).unwrap_or("?");
        println!(
            "SCREEN-BUILT index={i} class={class} name={name} quads={} textures={} tex-idx-max={} payload-ok={}/{}",
            list.quads.len(),
            list.textures.len(),
            tex_idx_max.map(|n| n.to_string()).unwrap_or_else(|| "-".into()),
            payload_ok,
            payloads.len()
        );
        slots[i as usize] = Some(ScreenVisual { list, payloads });
    }
    let built = slots
        .iter()
        .enumerate()
        .filter(|(_, s)| s.is_some())
        .map(|(i, _)| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    println!(
        "SCREENSET built=[{built}] batch=first({}) supported={}",
        screenmgr::FIRST_BATCH.len(),
        screenmgr::SUPPORTED_SCREENS.len()
    );

    // 5. 音频编排（E-0029 描述符×E-0129 编排；后端=Null——真设备输出归
    //    TR-HARNESS；录制后端沿留）。
    let director = AudioDirector {
        backend: NullBackend,
        resolver: open_patch_resolver(Path::new(opened.root.base())),
        master_flags: war3::audio::master::SCREEN_MUSIC,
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

    let mut menu = MenuRuntime {
        rt,
        screens: screens_tbl,
        director,
        slots,
    };

    // 6. boot 入屏（E-0015/E-0008：boot 默认首屏=Title 屏 0）。
    menu.switch_with_audio(0, "boot-entry");

    // 背景层沿留显式登记（E-0233/E-0235：menu_preview 已接线——下一刀）。
    println!("SPRITE-LAYERS-PENDING reason=menu-phase-next-knife (E-0233/E-0235 模型面沿留)");
    Ok(menu)
}

// ---------------------------------------------------------------------------
// 输入脚本→键面（headless；`--input-script` 文法同源复用）
// ---------------------------------------------------------------------------

/// 键脚本消费记账（SUMMARY 数据源）。
#[derive(Debug, Clone, Copy, Default)]
struct KeyTally {
    faces_fed: usize,
    repeats_ignored: usize,
    releases_ignored: usize,
    non_key_ignored: usize,
}

/// 脚本键事件→键面（Press=键面；Repeat/Release=显式计数不喂——键面为边沿
/// 面，menu_preview headless 同形）。
fn feed_script_keys(
    menu: &mut MenuRuntime,
    schedule: &std::collections::BTreeMap<u64, Vec<war3::game_input::NormalizedInput>>,
) -> KeyTally {
    let mut t = KeyTally::default();
    for (_, events) in schedule {
        for e in events {
            match e {
                war3::game_input::NormalizedInput::Key { vk, kind, .. } => match kind {
                    war3::game_input::KeyKind::Press => {
                        let face = evtrt::key_face(*vk);
                        menu.feed_face(face, &InputReadings::default());
                        t.faces_fed += 1;
                    }
                    war3::game_input::KeyKind::Repeat => t.repeats_ignored += 1,
                    war3::game_input::KeyKind::Release => t.releases_ignored += 1,
                },
                _ => t.non_key_ignored += 1,
            }
        }
    }
    t
}

// ---------------------------------------------------------------------------
// 无头菜单运行
// ---------------------------------------------------------------------------

/// 世界模式专用参数在菜单相位的显式忽略清单（结构化行，不静默；返回忽略
/// 项数供单元测）。
fn print_ignored_args(args: &Args) -> usize {
    let mut ignored: Vec<&str> = Vec::new();
    if args.slots != 0 {
        ignored.push("--slots");
    }
    if args.local_slot != 1 {
        ignored.push("--local-slot");
    }
    if args.rate_tier != 0 {
        ignored.push("--rate-tier");
    }
    if args.credit != Args::default().credit {
        ignored.push("--credit");
    }
    if args.buffer != Args::default().buffer {
        ignored.push("--buffer");
    }
    if args.open_gate {
        ignored.push("--open-gate");
    }
    if args.jass_gate_closed {
        ignored.push("--jass-gate");
    }
    if args.activate_gate_open {
        ignored.push("--activate-gate");
    }
    if args.sw_fullscreen || args.sw_window {
        ignored.push("--fullscreen/--window");
    }
    if !ignored.is_empty() {
        println!("ARG-IGNORED-MENU flags=[{}]", ignored.join(","));
    }
    ignored.len()
}

/// 无头菜单运行（脚本键面；menu_preview run_headless 同形——frames=0 无
/// GPU 面）。
fn run_headless(
    mut menu: MenuRuntime,
    schedule: Option<&std::collections::BTreeMap<u64, Vec<war3::game_input::NormalizedInput>>>,
    started: std::time::Instant,
) -> i32 {
    println!("MODE menu-phase=1 headless=1 (scripted key feed; not a behavior-evidence run)");
    let tally = match schedule {
        Some(s) => {
            println!(
                "INPUT-SCRIPT frames={} tokens={}",
                s.len(),
                s.values().map(Vec::len).sum::<usize>()
            );
            feed_script_keys(&mut menu, s)
        }
        None => {
            println!("INPUT-SCRIPT absent (boot-only: Title 入屏后停)");
            KeyTally::default()
        }
    };
    if tally.repeats_ignored > 0 || tally.releases_ignored > 0 || tally.non_key_ignored > 0 {
        println!(
            "KEYS-SKIPPED repeats={} releases={} non_key={} (键面=Press 边沿面；非键族=菜单相位不消费)",
            tally.repeats_ignored, tally.releases_ignored, tally.non_key_ignored
        );
    }
    println!("SCREENSET final-current={}", opt_u8(menu.rt.mgr.current));
    println!(
        "SUMMARY faces_fed={} elapsed_ms={} adapter=headless",
        tally.faces_fed,
        started.elapsed().as_millis()
    );
    EXIT_OK
}

// ---------------------------------------------------------------------------
// 在窗菜单运行（winit 事件循环 + GpuUiRenderer 直绘；menu_preview 同源胶水）
// ---------------------------------------------------------------------------

/// winit VK 映射（物理键码→VK；导航键=已证键面域 {0x09,0x0D,0x20,0x1B}，
/// 修饰键=0x10/0x11/0x12（E-0117 两段体入参侧）——读数喂入用，非键面；
/// menu_preview 同源）。
fn vk_of(code: winit::keyboard::KeyCode) -> Option<u32> {
    use winit::keyboard::KeyCode;
    match code {
        KeyCode::Tab => Some(0x09),
        KeyCode::Enter => Some(0x0D),
        KeyCode::Space => Some(0x20),
        KeyCode::Escape => Some(0x1B),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(0x10),
        KeyCode::ControlLeft | KeyCode::ControlRight => Some(0x11),
        KeyCode::AltLeft | KeyCode::AltRight => Some(0x12),
        _ => None,
    }
}

/// 未路由键去重键（KeyCode 无序数值面——Debug 串做去重键；menu_preview 同源）。
fn vk_of_unrouted(code: winit::keyboard::KeyCode) -> u32 {
    let s = format!("{code:?}");
    let mut h: u32 = 2166136261;
    for b in s.as_bytes() {
        h = h.wrapping_mul(16777619).wrapping_add(u32::from(*b));
    }
    h
}

/// 在窗菜单应用（winit ApplicationHandler；menu_preview `PreviewApp` 同源
/// 胶水——屏切=纹理表切换→epoch bump〔E-0216 刀D 沿留接线同形〕）。
struct MenuApp {
    menu: MenuRuntime,
    gfx: Option<super::WindowGfx>,
    ui: Option<GpuUiRenderer>,
    /// 逐屏 GPU 纹理缓存（屏内恒定/跨屏必变）。
    tex_cache: Vec<Option<Vec<wgpu::Texture>>>,
    ui_epoch: u64,
    ui_screen: Option<u8>,
    attrs: Option<winit::window::WindowAttributes>,
    presented: u64,
    started: Option<Instant>,
    budget_frames: Option<u64>,
    budget_ms: Option<u64>,
    error: bool,
    /// 修饰键按下态（E-0117 两段体入参侧读数；winit 按下态显式喂入）。
    mods: InputReadings,
    /// 未路由键去重集（menu_preview 同形——Debug 串退化哈希）。
    unrouted_seen: std::collections::HashSet<u32>,
}

impl MenuApp {
    fn new(menu: MenuRuntime, budget_frames: Option<u64>, budget_ms: Option<u64>) -> Self {
        MenuApp {
            menu,
            gfx: None,
            ui: None,
            tex_cache: (0..24).map(|_| None).collect(),
            ui_epoch: 0,
            ui_screen: None,
            attrs: Some(
                winit::window::Window::default_attributes().with_title(super::WINDOW_TITLE),
            ),
            presented: 0,
            started: None,
            budget_frames,
            budget_ms,
            error: false,
            mods: InputReadings::default(),
            unrouted_seen: std::collections::HashSet::new(),
        }
    }

    fn budget_hit(&self) -> bool {
        let frame_hit = self.budget_frames.is_some_and(|n| self.presented >= n);
        let ms_hit = match (self.budget_ms, self.started) {
            (Some(ms), Some(t)) => t.elapsed().as_millis() as u64 >= ms,
            _ => false,
        };
        frame_hit || ms_hit
    }

    fn frame(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        let frame = match gfx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gfx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("game-client-menu-frame"),
            });
        // 绘制序（E-0233③）：清屏 0xff000000→〔三层精灵帧背景=下一刀沿留〕
        // →帧树 quads。
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("game-client-menu-clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(super::CLEAR_COLOR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        if let Some(slot) = self.menu.current_slot() {
            let cur = self.menu.rt.mgr.current.expect("slot 在场⇒current 在场");
            let cur = cur as usize;
            if self.tex_cache[cur].is_none() {
                let texs: Vec<wgpu::Texture> = slot
                    .payloads
                    .iter()
                    .map(|(w, h, p)| {
                        upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                    })
                    .collect();
                self.tex_cache[cur] = Some(texs);
            }
            let format = view.texture().format();
            let ui = self
                .ui
                .get_or_insert_with(|| GpuUiRenderer::new(&gfx.device, &gfx.queue, format));
            // surface 重配后格式变化→原地换管线（同格式零动作）。
            ui.ensure_format(&gfx.device, &gfx.queue, format);
            // 纹理 epoch 边界（E-0216 刀D 沿留接线同形）：换屏必 bump——重访
            // 旧屏复用 tex_cache 但 GpuUiRenderer 缓存来自他屏表，越界清空；
            // 首帧（None→Some）即启用缓存。
            if self.ui_screen != Some(cur as u8) {
                self.ui_epoch += 1;
                ui.set_texture_epoch(self.ui_epoch);
                self.ui_screen = Some(cur as u8);
            }
            let texs = self.tex_cache[cur].as_ref().expect("上行刚建");
            if let Err(e) = ui.render_list_to_view(
                &gfx.device,
                &gfx.queue,
                &mut encoder,
                &view,
                &slot.list,
                texs,
                None,
                MAX_QUADS_PER_BATCH,
            ) {
                println!("GPU-FAILED stage=content kind=gpu-ui-direct detail={e:?}");
                self.error = true;
                el.exit();
                return;
            }
        }
        gfx.queue.submit([encoder.finish()]);
        drop(view);
        gfx.queue.present(frame);
        self.presented += 1;
        if self.budget_hit() {
            el.exit();
        } else if let Some(g) = self.gfx.as_ref() {
            g.window.request_redraw();
        }
    }
}

impl winit::application::ApplicationHandler for MenuApp {
    fn resumed(&mut self, el: &winit::event_loop::ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let Some(attrs) = self.attrs.take() else {
            return;
        };
        let window = match el.create_window(attrs) {
            Ok(w) => std::sync::Arc::new(w),
            Err(e) => {
                println!("GPU-FAILED stage=window kind=create_window detail={e:?}");
                self.error = true;
                el.exit();
                return;
            }
        };
        match super::window_gfx(window) {
            Ok(gfx) => {
                let size = gfx.window.inner_size();
                let config = war3::render::derive_surface_config(
                    size.width,
                    size.height,
                    gfx.format,
                    gfx.present_mode,
                    gfx.alpha_mode,
                );
                gfx.surface.configure(&gfx.device, &config);
                self.started.get_or_insert_with(Instant::now);
                gfx.window.request_redraw();
                self.gfx = Some(gfx);
            }
            Err(e) => {
                println!("GPU-FAILED stage=window kind={e}");
                self.error = true;
                el.exit();
            }
        }
    }

    fn suspended(&mut self, _el: &winit::event_loop::ActiveEventLoop) {}

    fn window_event(
        &mut self,
        el: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let own = self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id);
        if !own {
            return;
        }
        use winit::event::WindowEvent;
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    let config = war3::render::derive_surface_config(
                        size.width,
                        size.height,
                        gfx.format,
                        gfx.present_mode,
                        gfx.alpha_mode,
                    );
                    gfx.surface.configure(&gfx.device, &config);
                    gfx.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // 键盘事件→键面（E-0094④；menu_preview 同源形）：物理键码→VK
                // ——导航键=已证键面域；修饰键=读数喂入（E-0117 两段体入参侧）；
                // 未证键=UNROUTED 结构化行不造（去重=Debug 串退化哈希）。
                let winit::keyboard::PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                let Some(vk) = vk_of(code) else {
                    if event.state == winit::event::ElementState::Pressed
                        && self.unrouted_seen.insert(vk_of_unrouted(code))
                    {
                        println!(
                            "UNROUTED-KEY face=unrouted (E-0102 口径：不在库键不造) code={code:?}"
                        );
                    }
                    return;
                };
                use winit::event::ElementState;
                match (vk, event.state) {
                    (0x10, ElementState::Pressed) => self.mods.shift = true,
                    (0x10, ElementState::Released) => self.mods.shift = false,
                    (0x11, ElementState::Pressed) => self.mods.ctrl = true,
                    (0x11, ElementState::Released) => self.mods.ctrl = false,
                    (0x12, ElementState::Pressed) => self.mods.alt = true,
                    (0x12, ElementState::Released) => self.mods.alt = false,
                    (_, ElementState::Pressed) => {
                        let face = evtrt::key_face(vk);
                        self.menu.feed_face(face, &self.mods);
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => self.frame(el),
            _ => {}
        }
    }

    fn exiting(&mut self, _el: &winit::event_loop::ActiveEventLoop) {
        // 优雅关闭：先落 surface/device（raw handle 依赖窗口存活），再落窗口。
        self.ui.take();
        self.tex_cache = (0..24).map(|_| None).collect();
        self.gfx.take();
    }
}

// ---------------------------------------------------------------------------
// 入口（main.rs `--map` 缺席分派）
// ---------------------------------------------------------------------------

/// 菜单相位入口。返回进程退出码。
pub fn run_menu(args: &Args, started: Instant) -> i32 {
    println!("MENU-MODE phase=menu (boot→Title→MainMenu；--map 缺席=菜单相位，原版启动链同序)");
    print_ignored_args(args);
    // 输入脚本 fail-fast 解析（文法=main.rs `--input-script` 同源单文法）。
    let schedule = match args.input_script.as_deref().map(super::parse_input_script) {
        None => None,
        Some(Ok(s)) => Some(s),
        Some(Err(why)) => {
            eprintln!("ARG-ERROR: --input-script {why}");
            return super::EXIT_USAGE;
        }
    };
    match assemble(args.datadir.as_deref()) {
        Ok(menu) => {
            if args.headless {
                run_headless(menu, schedule.as_ref(), started)
            } else {
                run_windowed_menu(menu, args, started)
            }
        }
        Err(code) => code,
    }
}

/// 在窗菜单运行（winit 事件循环+预算；GPU 面=直绘单 pass）。
fn run_windowed_menu(menu: MenuRuntime, args: &Args, started: Instant) -> i32 {
    println!(
        "MODE menu-phase=1 windowed=1 (winit event loop + GpuUiRenderer direct; budgets frames={:?} ms={:?})",
        args.max_frames, args.max_ms
    );
    let event_loop = match winit::event_loop::EventLoop::builder().build() {
        Ok(el) => el,
        Err(e) => {
            println!("GPU-FAILED stage=event-loop kind={e:?}");
            return EXIT_GPU;
        }
    };
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
    let mut app = MenuApp::new(menu, args.max_frames, args.max_ms);
    if event_loop.run_app(&mut app).is_err() {
        println!("GPU-FAILED stage=window kind=event-loop-run");
        return EXIT_GPU;
    }
    let adapter = app
        .gfx
        .as_ref()
        .map(|g| format!("{:?}", g.info))
        .unwrap_or_else(|| "none".to_string());
    if app.error {
        return EXIT_GPU;
    }
    println!(
        "SCREENSET final-current={}",
        opt_u8(app.menu.rt.mgr.current)
    );
    println!(
        "SUMMARY faces_fed=headless-only presented={} elapsed_ms={} adapter={}",
        app.presented,
        started.elapsed().as_millis(),
        adapter
    );
    EXIT_OK
}

// ---------------------------------------------------------------------------
// 单元测（bin 内纯函数面）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_of_maps_menu_key_domain() {
        use winit::keyboard::KeyCode;
        assert_eq!(vk_of(KeyCode::Tab), Some(0x09));
        assert_eq!(vk_of(KeyCode::Enter), Some(0x0D));
        assert_eq!(vk_of(KeyCode::Space), Some(0x20));
        assert_eq!(vk_of(KeyCode::Escape), Some(0x1B));
        assert_eq!(vk_of(KeyCode::ShiftLeft), Some(0x10));
        assert_eq!(vk_of(KeyCode::ControlLeft), Some(0x11));
        assert_eq!(vk_of(KeyCode::AltLeft), Some(0x12));
        assert_eq!(vk_of(KeyCode::KeyA), None);
    }

    #[test]
    fn key_face_domain_is_navigation_four() {
        // 键面域=已证四键 {0x09,0x0D,0x20,0x1B}（E-0094④）；域外=Unrouted。
        assert!(matches!(evtrt::key_face(0x09), KeyFace::Tab));
        assert!(matches!(evtrt::key_face(0x0D), KeyFace::Return));
        assert!(matches!(evtrt::key_face(0x20), KeyFace::Space));
        assert!(matches!(evtrt::key_face(0x1B), KeyFace::Escape));
        assert!(matches!(evtrt::key_face(0x41), KeyFace::Unrouted));
    }

    #[test]
    fn ignored_arg_scan_covers_world_only_flags() {
        let mut a = Args::default();
        assert_eq!(print_ignored_args(&a), 0, "缺省参数零忽略");
        a.open_gate = true;
        a.slots = 2;
        assert_eq!(print_ignored_args(&a), 2);
        a.rate_tier = 1;
        assert_eq!(print_ignored_args(&a), 3);
    }
}
