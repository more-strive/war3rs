//! menu_preview——主菜单预览包游戏入口 bin（P4 里程碑 `package-milestone` 的
//! 游戏面；2026-11-12 用户拍板「新增 package-milestone」，PROJECT「里程碑打包」
//! 条款）。2026-11-13 主菜单视觉闭合班·线D：运行期交互三件整合升级（纯消费
//! 今日已落库证据，零新取证零新 E-ID）。
//!
//! 本文件是工程装配入口，非行为证据产出（AGENTS：纯工程面不伪造行为证据）；
//! 装配序全部消费**已登记**证据与已落码产品面，不投新 REA job。
//!
//! 消费证据/产品面（E-ID 清单）：
//! - **E-0218**（installroot 定位→七件身份校验→四档开链；产品面
//!   `loader::installroot`，2c88cf7）：`--datadir` 缺省＝exe 目录（R1 已证缺省，
//!   `GetModuleFileNameA`→strrchr 截断）；`--registry`＝注册表注入分支（win32
//!   门，设计推断档）。失败面按 `fatal_code`（3/0x104）+`startupstrings_line`
//!   打结构化行退出。
//! - **E-0008**（SetScreen 状态机+24 屏枚举+描述符/音频槽表）+**E-0059/E-0063**
//!   （工厂链/SetScreen 调用点）+**E-0166**（槽55 装载表）——GlueMgr 运行期
//!   接入（`glue::screenmgr` 138a383 面）：14 屏支持域（`SUPPORTED_SCREENS`=
//!   首批四屏∪`EXTENDED_BATCH` 九屏∪`LOADING_BATCH` 装载屏）构建→SetScreen
//!   运行期图；支持域外屏
//!   `UnimplementedScreen` 显式结构化行（不静默，E-0008 framedef-not-found
//!   同语义门）。语料 FDF 名缺失屏＝`FRAMEDEF-MISSING` 行+屏留空（同门）。
//! - **E-0123/E-0125/E-0126**（扩屏 case 语义表族）——扩屏激活经
//!   `GlueMgr::route_case`（`ExtEvent` 面：离场旗标/模式全局写/退场路武装/
//!   Cancel 直切/SS 0x11 哨兵——退场语义消费）。
//! - **E-0094/E-0117/E-0169/E-0101/E-0108/E-0167/E-0121**（键盘导航运行期，
//!   `glue::evtrt` 9206771 面+ctrlrt+`window::dispatch`）——winit 键盘事件→
//!   `key_face` 归类→`tab_key`/`return_key`/`space_key`/`escape_key`。宿主/OS
//!   读数＝预览输入显式喂入（沿 evtrt 入参结构）：
//!   * 焦点门 hwnd 对＝预览常量对（winit 键入只投递前台窗＝门开同形；真窗
//!     hwnd 读数归 TR-HARNESS）；
//!   * GetKeyState 修饰带读数＝winit 按下态显式喂入（E-0117 两段体入参侧）；
//!   * 兄弟序表行＝控件注册序投影（FDF +0x30 tab 序=宿主读数未入库，注册序
//!     显式承载）；列表步宿主读数 None（无列表）；
//!   * 激活门＝`ActivateGate{flags:0, obj_type:10}`（逐控件 type/flags 归属
//!     不在库，调用方供给读数——激活路 type 集 {6,10,0x10,0x14} 取 10）；
//!   * MainMenu 槽21 分流输入 None（realm 态/栈尾值=宿主态，E-0121③ 沿留⑤
//!     ——路由登记不执行）。
//! - **E-0029/E-0129**（屏→音频描述符表+AudioDirector 编排）——切屏统一经
//!   `GlueMgr::set_screen_with_audio`（离屏停→卸载→当前屏写→入屏编排；
//!   时序假设注记见 screenmgr 档）。`AudioBackend`＝`NullBackend`/
//!   `RecordingBackend`（`--audio-backend`；真设备输出归 TR-HARNESS 后置，
//!   不接真音频设备）；`NameResolver`＝War3Patch.mpq war3skins（assetreg
//!   只读消费；缺失＝全 miss，enter_screen 失败回退原名语义内建）。
//! - **E-0010**（FrameDef.toc 63 项）+**E-0140/E-0143**（fdf 布局求值）+
//!   **E-0216**（槽9 绘制序 `walk_screen`→DrawList→`FramePipeline`，d8cb673）+
//!   **E-0005**（宿主矩形 800×600 默认分辨率）——装配序照抄
//!   `tests/frameui_e0216.rs` 真档全链先例（FrameDef.toc→Definitions→
//!   compiler→逐屏 FrameTree→FrameArena→布局→DrawList）。
//! - **E-0135**（纹理上传/offscreen 光栅）+**E-0083/E-0069**（BackdropBackground
//!   attr 0x121）——BLP 贴图经 `assetflow::decode_blp_bytes` mip0。
//! - **E-0233**（主菜单全屏背景层：三层精灵帧资源身份+绘制序，2026-11-15）——
//!   CGlueMgr 代码建帧三层 `glue::spritelayers::build_layers` 装配线（war3skins
//!   [Default] 版本化键→全 MDLX 模型；模型渲染面未实现=结构化 Pending，零
//!   quad 发射；绘制序=清屏→〔本槽位 pending〕→帧树）。
//! - **E-0150**（FreeType 2 身份+装载序）+**E-0217**（GlyphCache/`layout_line`，
//!   ac03c93）+**E-0105**（FRIZQT__.TTF 真档双实现互证锚）——装配序照抄
//!   `tests/fontraster_e0217.rs` 先例。
//! - **E-0224**（①行高行进/②TEXT 帧→字体参数双对象域/③quad-UV-色装配/④断点
//!   偏好；2026-11-13 P1 续三班·线A 消费刀）——TEXT 帧出字接线：`GlyphAtlas`
//!   图集（raster 追加段）→`AtlasGlyphProvider`（`render::atlas` 新模块）→
//!   `text_markup_quads_e0224_sized`→DrawList glyph quads→FramePipeline；
//!   装配/工程胶水声明见 `render::atlas` 模块头。
//! - **E-0003/E-0044**（四档装载序/开档参形，经 installroot `ARCHIVE_OPEN_TABLE`）
//!   ——语料读取走 `ArchiveChain::open_file`/`read_file_rec`（链序＝覆盖序）。
//!
//! 工程接线声明（非行为证据；headless 断言面见 `tests/preview_runtime_e0008_e0094.rs`）：
//! - **延迟切屏消费步**（E-0121 case0x19/0x16 的「SetScreen([字段])」步）在预览
//!   经 `set_screen_with_audio` 承载（同一状态机+音频编排）；`==1` Loading 跳过
//!   与 `==0xf` BN Gateways 沿既有 `consume_delayed_main_menu` 面（不切屏）。
//! - **route_case 内 DirectSwitch**（VR/LS Cancel）切屏发生在 screenmgr 内部
//!   （既有 `switch_to`）——音频离屏停无法前置（leave 先于卸载序，E-0126①③
//!   已证内序），预览显式打 `AUDIO-TRANSITION-SKIPPED` 行不静默。
//! - **Title case1**（E-0126⑩ 事件1→SetScreen(2)）：触发源宿主侧未逐键取证，
//!   预览以四导航键面显式承载并统一走音频过渡入口。
//! - **在窗呈现面**：shell.rs S0App 无键盘事件通道（只吃 Close/Resized/
//!   Redraw），本 bin 以预览本地最小 winit+wgpu 接线承载交互循环（adapter/
//!   surface 策略与 shell 同源）；内容面＝**GPU 直绘单 pass**（`GpuUiRenderer::
//!   render_list_to_view`，`clear→内容` 两 pass 结构＝shell `ContentHook` 同形
//!   ——消费 E-0216①④ 直绘批量路径〔DrawList 序=painter 序〕+E-0135 纹理
//!   上传件+E-0223⑤ 逐纹理 flags 采样器分流+E-0224③ 6 索引模板；原
//!   「offscreen 光栅→整帧 CPU 回读重传→全屏 blit」三段已退役＝e0216 消费
//!   注记三·沿留①〔menu_preview 接线切换〕本刀收口，逐位等价由
//!   `tests/render_direct_e0216.rs` 承载）——工程胶水，非原版呈现语义声明。
//!
//! 证据空洞面（2026-11-13 P1 续三班·线A 消费刀解除改写——原 TODO 面已闭合）：
//! - **字形发射面**（原「E-0217 未决：FUN_6f0da870 中段 quad UV/颜色装配未证、
//!   不向 DrawList 发射字形 quad」）由 **E-0224 事实③** 闭合：UV=GLYPHBITMAPDATA
//!   四域 `{+0x48,+0x4c,+0x50,+0x54}` 两两对写（`glyph_uv_e0224`）、顶点色=
//!   `|c` RGB+基色 alpha、纹理下标+几何=provider 供给（本入口经
//!   `render::atlas::AtlasGlyphProvider`——GlyphCache 真栅格〔E-0217〕→
//!   `GlyphAtlas` 图集〔工程胶水声明在 raster 追加段〕→`glyph_emit_slot` 真身，
//!   fontraster 门内）→`text_markup_quads_e0224`（E-0224① 行进缺省+事实④ 断行
//!   原版形）→DrawList glyph quads→FramePipeline（E-0135 上传/光栅）。
//! - **TEXT 帧→字体参数映射**（原「E-0111 字段域未证」）由 **E-0224 事实②**
//!   闭合：运行侧 CTextFrame 字号 +0x34（FontHeight 0x16d/FRAME 型 FrameFont
//!   0x17d 高）/FontColor 0x16c RGBA/FontFlags 0x17b 八名表/FontCharSpacing
//!   0x17c/JustificationH 0x170 三名表——`render::atlas::text_params` 面消费；
//!   字体名/字号→FRIZQT 装载序（E-0105 真档锚/E-0150 FreeType 2 装载链）。
//!   仍有未决沿留（+0x30 字体柄写方=未决 b、字号像素换算装载期写方——预览取
//!   ×ui_scale round 工程承载、垂直对齐锚=沿留）：声明见 render::atlas 模块头
//!   工程胶水节，不冒充原版行为。
//!
//! 输出面（控制台 GBK——打印行一律 ASCII）：
//! - 安装根/语料/字体启动行；`SCREEN-BUILT`/`FRAMEDEF-MISSING`/`SCREEN-SWITCHED`
//!   /`AUDIO-LEFT`/`AUDIO-ENTERED`/`FOCUS-TRANSFER`/`CASE-DISPATCHED`/
//!   `ESC-ROUTED`/`UNIMPLEMENTED-SCREEN`/`UNSUPPORTED-SCREEN`/`AUDIO-TRANSITION-
//!   SKIPPED` 等结构化行；在窗路径每呈现帧 `SUBMIT-AUDIT screen=… quads=…
//!   … texture-epoch=…` 行（E-0234 提交带审计=DrawList 派生原版记账，
//!   2026-11-16 渲染链接线收口刀接线；glFinish 门列=工程承载输入非观测）；
//!   `SUMMARY frames=… elapsed_ms=… budget_reached=…
//!   adapter=…`；`--audio-backend recording` 时逐条 `AUDIO-CALL` 行。
//! - 失败：`INSTALL-ROOT-ERROR`/`BLOCKED` 结构化行+退出码 3（fatal_code 语义）；
//!   用法错误退出码 2。

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use war3::assetflow::AssetFlow;
use war3::audio::{
    self, AudioBackend, AudioDirector, BackendCall, LoopFrameState, NameResolver, NullBackend,
    PlayRequest, RecordingBackend, StopScope,
};
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::font::raster::{Align, FreetypeLibrary, GlyphAtlas, GlyphCache};
use war3::glue::builders;
use war3::glue::evtrt::{
    self, ActionEvent, ActivateGate, EventRuntime, KbdNavEvent, KbdNavInput, KeyFace, SiblingRow,
    ESC_KEY_CODE,
};
use war3::glue::screenmgr::{self, BuildError, ExtEvent, RouteError, ScreenEvent};
use war3::glue::Screens;
#[cfg(feature = "win32")]
use war3::loader::installroot::open_install_root_with_registry;
use war3::loader::installroot::{
    hex_lower, open_install_root_default, InstallRootError, OpenedInstallRoot, Sha256,
};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::frameui::submit_audit_e0234;
use war3::render::shell::{RunBudget, CLEAR_COLOR};
use war3::render::{
    backdrop_background, clamp_surface_extent, derive_present_mode, derive_surface_config,
    emit_screen_text_quads, pollster, select_adapter_index, upload_rgba8_mips, walk_screen, wgpu,
    AtlasGlyphProvider, DrawList, GpuUiRenderer, MAX_QUADS_PER_BATCH, UI_TEXTURE_FLAGS_BASE,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

/// 宿主分辨率（E-0005 默认分辨率，经 frameui_e0216 装配先例：host 800×600、
/// ui_scale=800）。
const HOST_W: u32 = 800;
const HOST_H: u32 = 600;

/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值；FRIZQT＝引擎硬编码回退
/// 字体，E-0096 终裁①）。
const FRIZQT_LEN: usize = 62_316;
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

/// FrameDef 装载路径尾部三模板（frameui_e0216 先例：TOC 之外补载的模板档）。
const EXTRA_TEMPLATE_PATHS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

/// 音频编排调用方承载值（E-0029/E-0129：`version`=`DAT_6fb592f0` 运行期值未证，
/// 调用方承载——预览取 1；`pick`<0 为随机路，预览取确定性模选 0；`rand` 同）。
const AUDIO_VERSION: u32 = 1;
const AUDIO_PICK: i32 = 0;
const AUDIO_RAND: u32 = 0;

/// 精灵层装配调用方承载值（E-0233②：`DAT_6fb592f0` 供给=回放嗅探〔E-0039：
/// .w3g 魔数 3RAW≠→0〕∪档案探测合并〔E-0138：War3x.mpq 在档→1〕——TFT 安装
/// 档案探测缺省 1；与 [`AUDIO_VERSION`] 同源同纪律，不另立猜测）。
const SPRITE_LAYER_VERSION: u32 = 1;

/// 预览焦点门 hwnd 对（宿主/OS 读数显式承载：winit 键入只投递前台窗＝
/// `mgr_hwnd==foreground_hwnd` 门开同形；真窗 hwnd 读数归 TR-HARNESS）。
const PREVIEW_HWND: u32 = 1;

/// 预览激活门读数（逐控件 type/flags 归属不在库，调用方供给——激活路 type 集
/// {6,10,0x10,0x14}（E-0094④ 跳表）取 10，flags 0=无 RETURN 不激活位）。
const PREVIEW_ACTIVATE_GATE: ActivateGate = ActivateGate {
    flags: 0,
    obj_type: 10,
};

const USAGE: &str = "\
menu-preview -- war3rs main-menu preview entry (milestone package, not final)

Usage: menu_preview [options]

Options:
  --frames <n>    presented-frame budget (default 120; 0 = unlimited)
  --ms <n>        run-time budget in milliseconds (default 10000; 0 = unlimited)
  --datadir <p>   install root directory (default: exe directory, E-0218 R1)
  --registry      enable registry InstallPath branch (needs win32 feature build)
  --headless      no window/GPU: scripted key feed over the GlueMgr runtime
                  (structured lines only; verification entry)
  --audio-backend <b>  null | recording (default null; real device output
                  deferred to TR-HARNESS)
  --dump-frame <p> write the first presented frame (raw RGBA) to <p>
                  (engineering diagnostic; window-path parity source)
  -h | --help     this help

Exit codes: 0 ok; 2 usage; 3 install-root fatal (code 3/0x104) or blocked
";

fn main() {
    std::process::exit(real_main());
}

// ---------------------------------------------------------------------------
// 参数面
// ---------------------------------------------------------------------------

struct Args {
    max_frames: Option<u64>,
    max_ms: Option<u64>,
    datadir: Option<String>,
    registry: bool,
    headless: bool,
    audio_recording: bool,
    dump_frame: Option<String>,
}

fn parse_args() -> Result<Args, i32> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Err(0);
    }
    let mut args = Args {
        max_frames: Some(120),
        max_ms: Some(10_000),
        datadir: None,
        registry: false,
        headless: false,
        audio_recording: false,
        dump_frame: None,
    };
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--frames" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_frames = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --frames needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--ms" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_ms = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --ms needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--datadir" => match value() {
                Some(v) if !v.trim().is_empty() => args.datadir = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --datadir needs a non-empty path\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--registry" => args.registry = true,
            "--headless" => args.headless = true,
            "--dump-frame" => match value() {
                Some(v) if !v.trim().is_empty() => args.dump_frame = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --dump-frame needs a non-empty path\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--audio-backend" => match value().as_deref() {
                Some("null") => args.audio_recording = false,
                Some("recording") => args.audio_recording = true,
                _ => {
                    eprintln!("ARG-ERROR: --audio-backend needs null|recording\n\n{USAGE}");
                    return Err(2);
                }
            },
            other => {
                eprintln!("ARG-ERROR: unknown argument {other:?}\n\n{USAGE}");
                return Err(2);
            }
        }
        i += 1;
    }
    Ok(args)
}

/// `--datadir` 目录 → gamedir 形（绝对+反斜杠+尾杠；E-0218 gamedir 形）。
/// 经 canonicalize 取绝对形后规范化分隔符；恒等经过 `locate_from_exe_path`
/// 的 strrchr 截断（输入已带尾杠＝截断恒等，见 installroot 模块注）。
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

fn opt_u8(v: Option<u8>) -> String {
    v.map(|n| n.to_string()).unwrap_or_else(|| "-".to_owned())
}

// ---------------------------------------------------------------------------
// 安装根（E-0218 消费）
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

fn report_opened(opened: &OpenedInstallRoot) {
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
}

// ---------------------------------------------------------------------------
// 四档链读取面（E-0003/E-0044 装载序；链序=覆盖序）
// ---------------------------------------------------------------------------

/// 经链读整文件（`open_file`→`read_file_rec` 全读；mpq_chain_e0110 同形）。
/// 本地盘分支（Allow Local Files 散文件，E-0093 运行态门默认关）不在本预览
/// 装配面——命中即报错不猜。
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
            break;
        }
        done += n;
    }
    if done != buf.len() {
        return Err(io::Error::other(format!(
            "chain read {name}: short read {done}/{real}"
        )));
    }
    Ok(buf)
}

// ---------------------------------------------------------------------------
// 字体装配（照 tests/fontraster_e0217.rs 先例 + E-0224 出字接线——
// 原「glyph 发射面 TODO 不猜」已由 E-0224 消费刀解除，见档头证据空洞面改写）
// ---------------------------------------------------------------------------

/// 字体运行期（FRIZQT 装载序 E-0105/E-0150 + GlyphCache〔E-0217〕+ GlyphAtlas
/// 图集〔E-0224① UV 四域语义供给；工程胶水声明在 raster 追加段〕）。'static
/// 泄漏承载——lib/face 存活期与进程等宽（fontraster_e0217 先例），缓存/图集
/// 跨屏共享（页集只追加不移动=跨屏纹理下标稳定）。
struct FontRuntime {
    cache: &'static std::cell::RefCell<war3::font::raster::GlyphCache<'static>>,
    atlas: &'static std::cell::RefCell<war3::font::raster::GlyphAtlas>,
}

/// 图集页边长（E-0135 语料纹理惯例 256 幂次方档；工程选择声明在 raster
/// GlyphAtlas 模块段）。
const ATLAS_PAGE_SIZE: u32 = 256;
/// 全局 Y 分辨率缩放承载（DAT_6fbbd358 预览工程值=1.0；E-0224① 行高下限
/// 2.0/scale 入参面）。
const PREVIEW_Y_SCALE: f32 = 1.0;

/// UI 定标（E-0235 增补·定标面勘误②：0.8 FDF 单位=宿主满宽——CinematicPanel
/// 上下信箱边框对角锚同宽 0.8 的对称满幅语料锚 ⇒ 有效像素尺度=宿主宽/0.8；
/// 800×600 下=1000。原 `HOST_W`（800）=整体 80% 缩小的工程假设，退役）。
const UI_SCALE: f32 = HOST_W as f32 / 0.8;

/// Title 是纯代码屏，当前预览没有其代码绘制面（装配日志明确 NO-DRAW）。
/// 直接进入已装配的 MainMenu，避免可见窗口只显示清屏色。
const PREVIEW_START_SCREEN: u8 = 2;

/// 装配 FRIZQT FreeType 链+图集并打启动探针行（`layout_line` 已证子集 +
/// `text_markup_quads_e0224` 真字形发射冒烟——E-0224①③ 接通面）。
fn assemble_font(chain: &mut ArchiveChain, gamedir: &Path) -> Result<FontRuntime, String> {
    let ttf = chain_read(chain, gamedir, "Fonts\\FRIZQT__.TTF")
        .map_err(|e| format!("Fonts\\FRIZQT__.TTF: {e}"))?;
    if ttf.len() != FRIZQT_LEN {
        return Err(format!(
            "FRIZQT__.TTF len {} != E-0105 anchor {FRIZQT_LEN}",
            ttf.len()
        ));
    }
    // 借 installroot 流式 Sha256（整缓冲喂入＝流式退化形）。
    let mut h = Sha256::new();
    h.update(&ttf);
    let got = hex_lower(&h.finalize());
    if got != FRIZQT_SHA256 {
        return Err(format!(
            "FRIZQT__.TTF sha256 {got} != E-0105 anchor {FRIZQT_SHA256}"
        ));
    }
    // 生命周期注记（fontraster_e0217 先例）：'static 仅表观——库存活期被装箱
    // 逃逸延长，与进程等宽。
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
    // 发射冒烟（E-0224③ 接通面：真字形→图集→glyph_emit_slot→quad 序）。
    let probe_provider = AtlasGlyphProvider::new(cache, atlas, 0);
    let probe_quads = war3::render::text_markup_quads_e0224(
        "Warcraft III",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        [1.0; 4],
        [0.0; 2],
        16.0,
        PREVIEW_Y_SCALE,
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
// 屏视觉槽（E-0216 装配序逐屏化：FrameTree+根+DrawList+BLP 载荷）
// ---------------------------------------------------------------------------

/// 一屏的呈现载体（list=装配期 `walk_screen` 求值产物；payloads 为 BLP mip0
/// 载荷，GPU 上传归首帧惰性）。
struct ScreenVisual {
    list: DrawList,
    payloads: Vec<(u32, u32, Vec<u8>)>,
}

// ---------------------------------------------------------------------------
// GlueMgr 运行期（E-0008/E-0059/E-0166/E-0123/E-0125/E-0126/E-0094 族/E-0029/
// E-0129 消费；装配序+pump=工程接线，声明见档头）
// ---------------------------------------------------------------------------

/// 音频后端聚合（`--audio-backend` 选择；真设备输出归 TR-HARNESS）。
enum PreviewBackend {
    Null(NullBackend),
    Recording(RecordingBackend),
}

impl AudioBackend for PreviewBackend {
    fn play(&mut self, req: &PlayRequest) -> Option<u32> {
        match self {
            PreviewBackend::Null(b) => b.play(req),
            PreviewBackend::Recording(b) => b.play(req),
        }
    }
    fn stop(&mut self, scope: &StopScope) {
        match self {
            PreviewBackend::Null(b) => b.stop(scope),
            PreviewBackend::Recording(b) => b.stop(scope),
        }
    }
    fn set_volume(&mut self, handle: Option<u32>, volume: f32) {
        match self {
            PreviewBackend::Null(b) => b.set_volume(handle, volume),
            PreviewBackend::Recording(b) => b.set_volume(handle, volume),
        }
    }
}

/// 资产域解析（E-0029/E-0129：assetreg 只读消费；实现=War3Patch.mpq
/// war3skins 安装后只读流——screenmgr_ext_e0008 先例同形；缺失=全 miss）。
struct PatchResolver {
    flow: Option<AssetFlow>,
}

impl NameResolver for PatchResolver {
    fn resolve(&self, name: &str) -> Option<String> {
        self.flow.as_ref().and_then(|f| f.resolve_hit(name).ok())
    }
}

fn open_patch_resolver(base: &Path) -> PatchResolver {
    let mpq = base.join("War3Patch.mpq");
    let skins_path = mpq.clone();
    let flow = (|| -> io::Result<AssetFlow> {
        let mut archive = Archive::open(&skins_path)?;
        let crypt = CryptTable::new();
        let skins = archive.read_file(&crypt, b"UI\\war3skins.txt")?;
        let mut flow = AssetFlow::open(&[mpq])?;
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

/// 键盘宿主读数（预览显式承载：修饰键带=winit 按下态；E-0117 入参侧）。
#[derive(Debug, Clone, Copy, Default)]
struct InputReadings {
    ctrl: bool,
    shift: bool,
    alt: bool,
}

/// 预览运行期（headless/在窗共用；一切切屏经 `set_screen_with_audio`）。
struct Preview {
    rt: EventRuntime,
    screens: Screens<'static>,
    director: AudioDirector<PreviewBackend, PatchResolver>,
    slots: Vec<Option<ScreenVisual>>,
    /// 背景层模型（E-0233① 资产身份=E-0235 解析面；Expansion 变体优先）。
    model_bg: Option<war3::model::MdlxModel>,
    /// 背景网格（CPU 展开；刀3 纹理配对三源定谳消费面）。
    model_mesh: Option<war3::render::ModelMesh>,
    /// 背景纹理载荷（TEXS 路径→BLP mip0；灰部件缺席条目）。
    model_textures: Vec<war3::render::TexturePayload>,
    /// 刀10 动画面：骨架+组链解析产物（E-0260 ②消费：GNDX 直索引+几何集
    /// 带选通+调色板构建侧表——0x30 调色板蒙皮输入面）。
    model_skeleton: Option<war3::render::Skeleton>,
    model_vertex_nodes: war3::render::anima::VertexNodeMap,
}

impl Preview {
    /// SetScreen 统一过渡入口（E-0008 状态机+E-0029 描述符×E-0129 编排；
    /// 支持域外屏=UnimplementedScreen 显式结构化行，不静默）。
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
                println!(
                    "SCREEN-SWITCHED from={} to={} path={path}",
                    opt_u8(from),
                    target
                );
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

    /// 键盘事件运行期（E-0094④ 键面归类→tab/return/space/escape 调用；
    /// 宿主/OS 读数=预览显式喂入，声明见档头）。批尾 pump 消费延迟切屏边沿。
    fn feed_key(&mut self, face: KeyFace, r: &InputReadings) {
        // Title case1（E-0126⑩ 事件1→SetScreen(2)）：触发源宿主侧未逐键取证，
        // 预览以四导航键面显式承载并统一走音频过渡入口（工程接线声明）。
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
                let out = self.rt.return_key(cur, &PREVIEW_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Space => {
                let out = self.rt.space_key(cur, &PREVIEW_ACTIVATE_GATE);
                self.after_activation(cur, &out);
            }
            KeyFace::Escape => {
                // MainMenu 槽21 分流输入 None（realm 态/栈尾值=宿主态，E-0121③
                // 沿留⑤——路由登记不执行）；Options=Cancel 同体执行面（含返回
                // 尾段延迟写）；SS=case0xd 哨兵路；N 表直切族（E-0064③）——
                // 逐屏分档见 kbdnav escape_key 档注。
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
    /// evtrt 对扩屏只登记形状，路由面走 screenmgr::route_case）。
    ///
    /// 路由门=[`screenmgr::ROUTE_SCREENS`]（EXTENDED 9 屏 ∪ BN Main 15——
    /// BN Main 的 OKButton/CancelButton/TOS 族激活分发同样须经 route_case
    /// 出 CaseRouted/退场武装事件；此前门=`EXTENDED_BATCH` 漏 15 = 激活分发
    /// 后无路由的内容接缝）。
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
                    Err(RouteError::UnknownCase { screen, code }) => {
                        println!("ROUTE-UNKNOWN screen={screen} case={code:#x} (case 表=在案全集)");
                    }
                    Err(RouteError::ScreenUnsupported(i)) => {
                        println!("UNIMPLEMENTED-SCREEN screen={i} reason=route-gate");
                    }
                }
            }
        }
    }

    /// 批尾 pump（E-0121 case0x19/0x16 的「SetScreen([字段])」步——预览经
    /// 音频过渡入口承载；边沿=本批 DelayedWrite 事件，避免陈旧字段重触发；
    /// `==1` Loading 跳过与 `==0xf` BN Gateways 沿既有 consume 面）。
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
                    // 未证**（NonFdf，E-0122⑤）——不自动切屏，结构化登记
                    // （消费入口=显式 case 输入，两步承载）。
                    println!(
                        "MODE-FIELD-WRITTEN screen=4 id={value} (case-0x1a consumption trigger unproven - no auto switch, E-0122)"
                    );
                }
                _ => {}
            }
        }
        let now = self.rt.mgr.current;
        if !switched && now != batch_cur {
            // route_case 内 DirectSwitch（VR/LS Cancel）：切屏在 screenmgr 内部
            // 完成——音频离屏停无法前置（leave 先于卸载序），显式登记不静默。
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

    /// 退出时音频调用序登记（`--audio-backend recording`）。
    fn print_audio_calls(&self) {
        if let PreviewBackend::Recording(b) = &self.director.backend {
            for (i, call) in b.calls.iter().enumerate() {
                match call {
                    BackendCall::Play(r, h) => println!(
                        "AUDIO-CALL i={i} play channel={:?} name={r:?} handle={h}",
                        r.channel
                    ),
                    BackendCall::Stop(s) => println!("AUDIO-CALL i={i} stop scope={s:?}"),
                    BackendCall::Volume(h, v) => println!(
                        "AUDIO-CALL i={i} volume handle={} volume={v:.3}",
                        h.map(|x| x.to_string()).unwrap_or_else(|| "-".into())
                    ),
                }
            }
        }
    }
}

/// 兄弟序表行（E-0094④ 消费输入；宿主/OS 读数=预览显式承载——注册序投影，
/// 声明见档头）。
fn nav_input(rt: &EventRuntime, screen: u8, r: &InputReadings) -> KbdNavInput {
    let rows: Vec<SiblingRow> = rt.screens[screen as usize]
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
        .unwrap_or_default();
    KbdNavInput {
        mgr_hwnd: PREVIEW_HWND,
        foreground_hwnd: PREVIEW_HWND,
        ctrl_down: r.ctrl,
        shift_down: r.shift,
        alt_down: r.alt,
        table_gate_open: true,
        rows,
        list: None,
    }
}

fn print_kbdnav(e: &KbdNavEvent) {
    match e {
        KbdNavEvent::FocusGate(open) => println!("FOCUS-GATE open={open}"),
        KbdNavEvent::TabRoute(route) => println!("TAB-ROUTE route={route:?}"),
        KbdNavEvent::SiblingWalk(calls) => {
            println!("SIBLING-WALK calls={}", calls.len());
        }
        KbdNavEvent::ListStep(calls) => println!("LIST-STEP calls={}", calls.len()),
        KbdNavEvent::FocusTransfer { control, set } => {
            println!("FOCUS-TRANSFER control={control} set={set}");
        }
        KbdNavEvent::NoTarget => println!("TAB-NO-TARGET (表门关/参与表空/无命中)"),
        KbdNavEvent::Activated {
            control,
            key,
            param,
            face,
        } => println!(
            "KEY-ACTIVATED control={control} key={key:#x} param={param:#x} face={}",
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
        } => println!("ESC-ROUTED screen={screen} handler={handler_va:#x} status={status:?}"),
        KbdNavEvent::ModifierProbe { .. } => {}
    }
}

// ---------------------------------------------------------------------------
// 在窗呈现（E-0216 直绘批量路径接线：GpuUiRenderer 单 pass 直绘；
// 工程胶水非原版呈现语义声明，档头注记）
// ---------------------------------------------------------------------------

/// 钩子图形态：首帧惰性初始化（device 在钩子面才可得）。
///
/// 呈现面=GPU 直绘单 pass（`GpuUiRenderer::render_list_to_view`，
/// `clear→内容` 两 pass 结构内容侧＝shell `ContentHook` 同形）；旧
/// 「offscreen 光栅→整帧 CPU 回读重传→全屏 blit」三段（BLIT_SHADER+
/// 自建 blit 管线+`render_list_to_rgba8`）已随直绘接线退役＝e0216 消费
/// 注记三·沿留①（menu_preview 接线切换）收口——逐位等价由
/// `tests/render_direct_e0216.rs`（直绘==离屏，WARP 口径）承载。surface
/// 合成面（呈现 alpha 语义）未取证沿留：旧 blit fs 的「alpha 置 1」工程
/// 选择一并退役，背景 alpha 随 `CLEAR_COLOR`（与离屏路径同源）。
struct HookGfx {
    ui: GpuUiRenderer,
}

impl HookGfx {
    fn init(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self {
            ui: GpuUiRenderer::new(device, queue, format),
        }
    }
}

// ---------------------------------------------------------------------------
// 预览本地活壳（winit+wgpu 最小接线；shell.rs S0App 无键盘事件通道——
// 工程胶水复制，adapter/surface 策略与 shell 同源，档头注记）
// ---------------------------------------------------------------------------

struct WindowGfx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    format: wgpu::TextureFormat,
    present_mode: wgpu::PresentMode,
    alpha_mode: wgpu::CompositeAlphaMode,
    info: wgpu::AdapterInfo,
    window: std::sync::Arc<Window>,
}

fn preview_gfx(window: std::sync::Arc<Window>) -> Result<WindowGfx, ()> {
    let instance = war3::render::headless_instance();
    let surface = instance.create_surface(window.clone()).map_err(|_| ())?;
    // ADR-0002 §3 同源策略：软件适配器优先，失败枚举+策略，再回退常规请求。
    let adapter = match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: Some(&surface),
        apply_limit_buckets: false,
    })) {
        Ok(a) => Some(a),
        Err(_) => {
            let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
            let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|a| a.get_info()).collect();
            let picked = select_adapter_index(&infos)
                .filter(|&i| adapters[i].is_surface_supported(&surface))
                .map(|i| adapters[i].clone());
            match picked {
                Some(a) => Some(a),
                None => {
                    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::None,
                        force_fallback_adapter: false,
                        compatible_surface: Some(&surface),
                        apply_limit_buckets: false,
                    }))
                    .ok()
                }
            }
        }
    };
    let adapter = adapter.ok_or(())?;
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("menu-preview-device"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
    }))
    .map_err(|_| ())?;
    let caps = surface.get_capabilities(&adapter);
    let format = caps.formats.first().copied();
    let present_mode = derive_present_mode(&caps.present_modes);
    let alpha_mode = caps.alpha_modes.first().copied();
    let (format, present_mode, alpha_mode) = match (format, present_mode, alpha_mode) {
        (Some(f), Some(p), Some(a)) => (f, p, a),
        _ => return Err(()),
    };
    Ok(WindowGfx {
        device,
        queue,
        surface,
        format,
        present_mode,
        alpha_mode,
        info,
        window,
    })
}

struct PreviewApp {
    pv: Preview,
    budget: RunBudget,
    started: Option<Instant>,
    presented: u64,
    budget_reached: bool,
    gfx: Option<WindowGfx>,
    hook: Option<HookGfx>,
    tex_cache: Vec<Option<Vec<wgpu::Texture>>>,
    /// 适配器溯源串（resumed 落；exiting 落 gfx 后摘要仍可读）。
    adapter_label: String,
    readings: InputReadings,
    unrouted_seen: HashSet<u32>,
    error: bool,
    done: bool,
    /// `--dump-frame` 落盘目标（首帧回读一次；工程诊断面）。
    dump_frame: Option<String>,
    dumped: bool,
    /// 背景层 3D 首点灯态（`render::model3d`；格式跟踪=surface 重配重建）。
    model3d: Option<Model3dState>,
    /// GpuUiRenderer 纹理 epoch 计数（屏切=纹理表切换边界，E-0216 刀D 沿留
    /// 接线；2026-11-16 渲染链接线收口刀）。
    ui_epoch: u64,
    /// epoch 已锚定的屏号（`None`=首帧未锚定；`GlueMgr::current` 同型 `u8`）。
    ui_screen: Option<u8>,
}

/// 背景层渲染态（格式+渲染器+深度附着）。
struct Model3dState {
    format: wgpu::TextureFormat,
    renderer: war3::render::Model3dRenderer,
    depth: wgpu::Texture,
}

impl PreviewApp {
    fn new(pv: Preview, budget: RunBudget, dump_frame: Option<String>) -> Self {
        Self {
            pv,
            budget,
            started: None,
            presented: 0,
            budget_reached: false,
            gfx: None,
            hook: None,
            tex_cache: (0..24).map(|_| None).collect(),
            adapter_label: "none".to_string(),
            readings: InputReadings::default(),
            unrouted_seen: HashSet::new(),
            error: false,
            done: false,
            dump_frame,
            dumped: false,
            model3d: None,
            ui_epoch: 0,
            ui_screen: None,
        }
    }

    fn check_budget(&mut self, el: &ActiveEventLoop) {
        if self.budget_reached {
            return;
        }
        let frame_hit = self.budget.max_frames.is_some_and(|n| self.presented >= n);
        let time_hit = match (self.budget.max_ms, self.started) {
            (Some(ms), Some(t)) => t.elapsed().as_millis() as u64 >= ms,
            _ => false,
        };
        if frame_hit || time_hit {
            self.budget_reached = true;
            self.done = true;
            el.exit();
        }
    }

    fn frame(&mut self, el: &ActiveEventLoop) {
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
                label: Some("menu-preview-frame"),
            });
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("menu-preview-clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        // 背景层首点灯（E-0233③ 绘制序：清屏→〔三层精灵帧=模型层〕→帧树；
        // 几何深度着色=工程承载声明见 render::model3d 模块头——材质配对/
        // 动画/灯光未证不实现）。
        if let Some(model) = self.pv.model_bg.as_ref() {
            let fmt = view.texture().format();
            let need = match &self.model3d {
                Some(st) => st.format != fmt,
                None => true,
            };
            if need {
                let mesh = self
                    .pv
                    .model_mesh
                    .as_ref()
                    .expect("model_mesh 与 model_bg 同生（装载段成对建立）");
                let cam = match model.cameras.first() {
                    Some(c) => war3::render::SceneCamera::from_first(c),
                    None => war3::render::SceneCamera {
                        eye: [0.0, -1000.0, 400.0],
                        at: [0.0, 0.0, 0.0],
                        fov: 0.54,
                        near: 1.0,
                        far: 35000.0,
                    },
                };
                let mut renderer = war3::render::Model3dRenderer::with_skeleton(
                    &gfx.device,
                    &gfx.queue,
                    fmt,
                    mesh,
                    &cam,
                    &self.pv.model_textures,
                    self.pv.model_skeleton.clone(),
                    self.pv.model_vertex_nodes.clone(),
                );
                if renderer.has_skeleton() {
                    renderer.render_animated(0.0);
                }
                let depth = gfx.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("menu-preview-model3d-depth"),
                    size: view.texture().size(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Depth24Plus,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                });
                self.model3d = Some(Model3dState {
                    format: fmt,
                    renderer,
                    depth,
                });
            }
            if let Some(st) = &mut self.model3d {
                if st.renderer.has_skeleton() {
                    // 刀10 时间轴：启动钟→序列毫秒域（render_animated 内取模）。
                    let t = self
                        .started
                        .map(|s| s.elapsed().as_millis() as f32)
                        .unwrap_or(0.0);
                    st.renderer.render_animated(t);
                }
                let dv = st
                    .depth
                    .create_view(&wgpu::TextureViewDescriptor::default());
                st.renderer.render(&mut encoder, &view, &dv);
            }
        }
        // 当前屏呈现（无视觉槽屏＝空帧承载；NO-DRAW 行已在装配时打）。
        if let Some(cur) = self.pv.rt.mgr.current {
            if cur < 24 && self.pv.slots[cur as usize].is_some() {
                if self.tex_cache[cur as usize].is_none() {
                    // 字段级拆借：gfx 设备面与 tex_cache 不同字段，可并存。
                    let payloads: Vec<(u32, u32, Vec<u8>)> = self.pv.slots[cur as usize]
                        .as_ref()
                        .map(|s| s.payloads.clone())
                        .unwrap_or_default();
                    let texs = payloads
                        .iter()
                        .map(|(w, h, p)| {
                            upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                        })
                        .collect();
                    self.tex_cache[cur as usize] = Some(texs);
                }
                let slot = self.pv.slots[cur as usize].as_ref().unwrap();
                let format = view.texture().format();
                let hook = self
                    .hook
                    .get_or_insert_with(|| HookGfx::init(&gfx.device, &gfx.queue, format));
                // surface 重配后格式变化→原地换管线（buffers 保留；同格式零动作）。
                hook.ui.ensure_format(&gfx.device, &gfx.queue, format);
                // 纹理 epoch 边界（E-0216 刀D 沿留「归其单写者窗」接线收口）：
                // 屏切=纹理表切换（每屏 `slot.list.textures`+`tex_cache[cur]`
                // 上传物屏内恒定、跨屏必变；同表长异内容是真实位形=epoch 契约
                // 防御目标），换屏必 bump——重访旧屏复用 tex_cache 但 GpuUiRenderer
                // 缓存来自他屏表，同样越界清空；首帧（None→Some）即启用缓存。
                // `ensure_format` 换管线自带全清（E-0216 刀E 既有面，零触及）。
                if self.ui_screen != Some(cur) {
                    self.ui_epoch += 1;
                    hook.ui.set_texture_epoch(self.ui_epoch);
                    self.ui_screen = Some(cur);
                }
                let texs = self.tex_cache[cur as usize].as_ref().unwrap();
                // 提交带审计行（E-0234 审计刀沿留「消费方接线归呈现窗」收口）：
                // 每呈现帧对当前屏 DrawList 派生原版提交记账等价形状（统计域
                // +0x5c/+0x60/+0x64+逐纹理段发射）。glFinish 门列=原版设备域
                // 读数（this+0x504 位 0x20，E-0012/E-0234 k..l），wgpu 呈现路径
                // 无重建侧读数源——工程承载恒 false（位清=门开=glFinish 支），
                // 行值如实反映该输入非观测；`texture-epoch` 列=epoch 接线
                // 可观测面（`None`=缓存关闭）。
                const FINISH_GATE_FLAG_504_20: bool = false;
                let gate_label = if FINISH_GATE_FLAG_504_20 {
                    "closed"
                } else {
                    "open"
                };
                let audit = submit_audit_e0234(&slot.list, FINISH_GATE_FLAG_504_20);
                println!(
                    "SUBMIT-AUDIT screen={} quads={} textures={} runs={} draws={} prims={} \
                     calls={} gl-finish-gate={} texture-epoch={:?}",
                    cur,
                    slot.list.quads.len(),
                    slot.list.textures.len(),
                    audit.runs.len(),
                    audit.stats.draw_acc_05c,
                    audit.stats.prims_acc_060,
                    audit.stats.calls_064,
                    gate_label,
                    hook.ui.texture_epoch(),
                );
                // 内容面直绘单 pass（clear 已先行→`None`=LoadOp::Load 叠加，
                // shell ContentHook「clear→内容」两 pass 结构同形；E-0216①④
                // painter 序/E-0223⑤ 采样器分流/E-0224③ 6 索引模板由
                // GpuUiRenderer 承载——见上方 HookGfx 段注记）。
                // 绘制序（E-0233③）：清屏 0xff000000〔`CLEAR_COLOR` 黑不透明〕
                // →〔三层精灵帧全屏背景=模型面结构化 Pending，此槽位零发射〕
                // →帧树 quads（按钮面/边框/文字）——原版序=CGlueMgr 槽11
                // 渲染覆写（守卫 this+0x190）先于子链遍历。
                if let Err(e) = hook.ui.render_list_to_view(
                    &gfx.device,
                    &gfx.queue,
                    &mut encoder,
                    &view,
                    &slot.list,
                    texs,
                    None,
                    MAX_QUADS_PER_BATCH,
                ) {
                    println!("BLOCKED stage=content kind=gpu-ui-direct detail={e:?}");
                    std::process::exit(3);
                }
            }
        }
        gfx.queue.submit([encoder.finish()]);
        // --dump-frame：首帧呈现纹理回读落盘（工程诊断面——窗口真呈现
        // 〔surface 格式/DPI/绑定链〕对拍源；直绘==离屏已由
        // tests/render_direct_e0216 承载，本面捕获窗口侧差分）。
        if let Some(path) = self.dump_frame.clone().filter(|_| !self.dumped) {
            let tex = view.texture();
            let w = tex.size().width;
            let h = tex.size().height;
            let bpr = (w * 4).next_multiple_of(256);
            let readback = gfx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("menu-preview-dump"),
                size: bpr as u64 * h as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = gfx
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("menu-preview-dump-enc"),
                });
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(bpr),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
            gfx.queue.submit(Some(enc.finish()));
            let slice = readback.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| {});
            gfx.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .expect("dump poll");
            let data = slice.get_mapped_range().expect("dump map");
            let mut out = Vec::with_capacity(w as usize * h as usize * 4);
            for row in 0..h as usize {
                let start = row * bpr as usize;
                out.extend_from_slice(&data[start..start + w as usize * 4]);
            }
            drop(data);
            readback.unmap();
            let mut hh = war3::loader::installroot::Sha256::new();
            hh.update(&out);
            let digest = hex_lower(&hh.finalize());
            match std::fs::write(&path, &out) {
                Ok(()) => println!(
                    "DUMP-FRAME path={path} {}x{} rgba bytes={} sha256={digest}",
                    w,
                    h,
                    out.len()
                ),
                Err(e) => println!("DUMP-FRAME-ERROR path={path} detail={e:?}"),
            }
            self.dumped = true;
            // 三件套诊断（同 dump 门内）：当前屏载荷逐件落盘+DrawList 序列化
            // （离屏重放对拍源——窗口/离屏差分定界）。
            if let Some(cur) = self.pv.rt.mgr.current {
                if let Some(slot) = self.pv.slots.get(cur as usize).and_then(|s| s.as_ref()) {
                    for (k, (w, h, p)) in slot.payloads.iter().enumerate() {
                        let _ = std::fs::write(format!("{path}.payload{k}.rgba"), p);
                        println!("DUMP-PAYLOAD k={k} {w}x{h} bytes={}", p.len());
                    }
                    let mut lj = String::from("{\"quads\":[");
                    for (i, q) in slot.list.quads.iter().enumerate() {
                        if i > 0 {
                            lj.push(',');
                        }
                        lj.push_str(&format!(
                            "[{},{},{},{},{:e},{:e},{:e},{:e},{},{:e},{:e},{:e},{:e},{}]",
                            q.dst[0],
                            q.dst[1],
                            q.dst[2],
                            q.dst[3],
                            q.uv[0],
                            q.uv[1],
                            q.uv[2],
                            q.uv[3],
                            q.texture,
                            q.color[0],
                            q.color[1],
                            q.color[2],
                            q.color[3],
                            q.frame_alpha
                        ));
                    }
                    lj.push_str("]}");
                    let _ = std::fs::write(format!("{path}.list.json"), lj);
                    println!(
                        "DUMP-LIST quads={} textures={}",
                        slot.list.quads.len(),
                        slot.list.textures.len()
                    );
                }
            }
        }
        drop(view);
        gfx.queue.present(frame);
        self.presented += 1;
        if !self.done {
            gfx.window.request_redraw();
        }
        self.check_budget(el);
    }
}

/// winit VK 映射（物理键码→VK；导航键=已证键面域 {0x09,0x0D,0x20,0x1B}，
/// 修饰键=0x10/0x11/0x12（E-0117 两段体入参侧）——读数喂入用，非键面）。
fn vk_of(code: KeyCode) -> Option<u32> {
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

impl ApplicationHandler for PreviewApp {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gfx.is_some() || self.done {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(war3::render::WINDOW_TITLE)
            // 物理像素窗（E-0235 增补·定标面勘误①：LogicalSize 在缩放 DPI 下
            // 得 1000×750 物理 surface，而内容按 800×600 像素空间不缩放绘制
            // =L 形黑带+表观缩小；原版=DPI 无感知物理像素窗）。
            .with_inner_size(winit::dpi::PhysicalSize::new(
                f64::from(HOST_W),
                f64::from(HOST_H),
            ));
        let window = match el.create_window(attrs) {
            Ok(w) => std::sync::Arc::new(w),
            Err(_) => {
                println!("BLOCKED stage=window kind=creation");
                self.error = true;
                self.done = true;
                el.exit();
                return;
            }
        };
        let gfx = match preview_gfx(window) {
            Ok(g) => g,
            Err(()) => {
                println!("BLOCKED stage=window kind=gfx");
                self.error = true;
                self.done = true;
                el.exit();
                return;
            }
        };
        let (w, h) = clamp_surface_extent(HOST_W.max(1), HOST_H.max(1));
        let mut config = derive_surface_config(w, h, gfx.format, gfx.present_mode, gfx.alpha_mode);
        // --dump-frame 诊断面：surface 纹理回读需 COPY_SRC（共享纯函数保持
        // RENDER_ATTACHMENT 单用途，此门就地处方式承载）。
        if self.dump_frame.is_some() {
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        gfx.surface.configure(&gfx.device, &config);
        self.adapter_label = format!(
            "{} ({:?}, {:?})",
            gfx.info.name, gfx.info.device_type, gfx.info.backend
        );
        self.started = Some(Instant::now());
        println!(
            "WINDOW ok {}x{} adapter={} ({:?}, {:?})",
            w, h, gfx.info.name, gfx.info.device_type, gfx.info.backend
        );
        // 首屏入场（E-0008 boot：CGlueMgr 构造懒单例入场音乐面 E-0129）。
        self.pv
            .switch_with_audio(PREVIEW_START_SCREEN, "preview-entry");
        let redraw = gfx.window.clone();
        self.gfx = Some(gfx);
        redraw.request_redraw();
    }

    fn window_event(
        &mut self,
        el: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if !self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id)
        {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.done = true;
                el.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    let (w, h) = clamp_surface_extent(size.width.max(1), size.height.max(1));
                    let mut config =
                        derive_surface_config(w, h, gfx.format, gfx.present_mode, gfx.alpha_mode);
                    // 同上：dump 诊断门内补 COPY_SRC。
                    if self.dump_frame.is_some() {
                        config.usage |= wgpu::TextureUsages::COPY_SRC;
                    }
                    gfx.surface.configure(&gfx.device, &config);
                }
            }
            WindowEvent::RedrawRequested => self.frame(el),
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                let Some(vk) = vk_of(code) else {
                    if event.state == ElementState::Pressed
                        && self.unrouted_seen.insert(vk_of_unrouted(code))
                    {
                        println!(
                            "UNROUTED-KEY face=unrouted (E-0102 口径：不在库键不造) code={code:?}"
                        );
                    }
                    return;
                };
                match (vk, event.state) {
                    (0x10, ElementState::Pressed) => self.readings.shift = true,
                    (0x10, ElementState::Released) => self.readings.shift = false,
                    (0x11, ElementState::Pressed) => self.readings.ctrl = true,
                    (0x11, ElementState::Released) => self.readings.ctrl = false,
                    (0x12, ElementState::Pressed) => self.readings.alt = true,
                    (0x12, ElementState::Released) => self.readings.alt = false,
                    (_, ElementState::Pressed) => {
                        let face = evtrt::key_face(vk);
                        self.pv.feed_key(face, &self.readings);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn exiting(&mut self, _el: &ActiveEventLoop) {
        self.gfx.take();
    }
}

/// 未路由键去重键（KeyCode 无序数值面——Debug 串做去重键）。
fn vk_of_unrouted(code: KeyCode) -> u32 {
    // KeyCode 不保数值序；用格式化串的 FxHash 退化形（工程去重，非语义面）。
    let s = format!("{code:?}");
    let mut h: u32 = 2166136261;
    for b in s.as_bytes() {
        h = h.wrapping_mul(16777619).wrapping_add(u32::from(*b));
    }
    h
}

// ---------------------------------------------------------------------------
// headless 跑（无窗无 GPU：脚本键面喂入；验证入口，冒烟优先 headless）
// ---------------------------------------------------------------------------

fn run_headless(mut pv: Preview) -> i32 {
    println!("MODE headless=1 (scripted key feed; not a behavior-evidence run)");
    pv.switch_with_audio(0, "boot-entry");
    let neutral = InputReadings::default();
    // 脚本（工程演示序，非行为证据）：Title→MM（任一导航键面）；TAB 建焦点
    // （SinglePlayerButton）；Enter 激活 case0→pump 过渡 2→4；SP 上 ESC 槽21
    // N 表直切回 MM；再 TAB×3 步进至 OptionsButton→Enter 过渡入 Options（3）；
    // Options 上 ESC=Cancel 同体→回滚+返回尾段延迟写 +0x180=2→pump 过渡切回
    // MM（覆盖：取消/返回主菜单/音频过渡三面冒烟；E-0121 B 尾+E-0121②）。
    for face in [
        KeyFace::Tab,    // Title case1 → MainMenu（任一导航键面）
        KeyFace::Tab,    // 焦点=SinglePlayerButton（注册序首项）
        KeyFace::Return, // case0 → 延迟 4 → pump 过渡 2→4
        KeyFace::Escape, // SP 槽21 N=2 直切回 MM（E-0064③）
        KeyFace::Tab,    // →BattleNetButton
        KeyFace::Tab,    // →LocalAreaNetworkButton
        KeyFace::Tab,    // →OptionsButton
        KeyFace::Return, // case4 → 延迟 3 → pump 过渡 2→3
        KeyFace::Escape, // Options ESC=Cancel 同体 → 延迟 2 → pump 过渡 3→2
    ] {
        pv.feed_key(face, &neutral);
    }
    println!("SCREENSET final-current={}", opt_u8(pv.rt.mgr.current));
    pv.print_audio_calls();
    println!("SUMMARY frames=0 elapsed_ms=0 budget_reached=true adapter=headless");
    0
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------

fn real_main() -> i32 {
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };

    // 1. 安装根：定位→校验→四档开链（E-0218；失败=fatal_code 结构化行+码 3）。
    let (opened, mut chain) = match open_root_with_chain(&args) {
        Ok(pair) => pair,
        Err(e) => {
            print_install_root_error(&e);
            return 3;
        }
    };
    let gamedir = PathBuf::from(opened.root.base());

    // 2. Game.dll 静态面（磁档直读〔七件校验已过〕→PE/DFA/ValueFaces/
    //    Screens 描述符表 E-0008/E-0029；'static 泄漏承载共享）。
    let game_dll = std::fs::read(opened.root.join("Game.dll")).unwrap_or_else(|e| {
        println!("BLOCKED stage=corpus detail=Game.dll read: {e}");
        std::process::exit(3);
    });
    let leaked: &'static [u8] = Box::leak(game_dll.into_boxed_slice());
    let pe = match PeImage::parse(leaked) {
        Ok(p) => p,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=PeImage::parse Game.dll: {e:?}");
            return 3;
        }
    };
    let dfa = match Dfa::from_pe(&pe) {
        Ok(d) => d,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Dfa::from_pe: {e:?}");
            return 3;
        }
    };
    let faces = match ValueFaces::from_pe(&pe) {
        Ok(f) => f,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=ValueFaces::from_pe: {e:?}");
            return 3;
        }
    };
    let screens_tbl = match Screens::parse(&pe) {
        Ok(s) => s,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Screens::parse: {e:?}");
            return 3;
        }
    };

    // 3. FrameDef 语料（E-0010 TOC+三模板；frameui_e0216 先例）。
    let toc = match chain_read(&mut chain, &gamedir, "UI\\FrameDef\\FrameDef.toc") {
        Ok(t) => t,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=FrameDef.toc: {e}");
            return 3;
        }
    };
    let mut paths: Vec<String> = match std::str::from_utf8(&toc) {
        Ok(s) => s.split_whitespace().map(str::to_owned).collect(),
        Err(e) => {
            println!("BLOCKED stage=corpus detail=FrameDef.toc utf8: {e}");
            return 3;
        }
    };
    // E-0010 TOC identity：63 项（语料已过七件哈希全等，此处登记不 assert）。
    println!("CORPUS framedef-toc entries={}", paths.len());
    paths.extend(EXTRA_TEMPLATE_PATHS.map(str::to_owned));
    let defs = match Definitions::load(paths, |p| chain_read(&mut chain, &gamedir, p)) {
        Ok(d) => d,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Definitions::load: {e:?}");
            return 3;
        }
    };
    let compiler = match defs.compiler() {
        Ok(c) => c,
        Err(e) => {
            println!("BLOCKED stage=corpus detail=Definitions::compiler: {e:?}");
            return 3;
        }
    };

    // 3.5 字体装配（E-0150/E-0217/E-0105 + E-0224 出字接线；原第 5 步前移——
    //     屏装配期 TEXT 帧出字需共享 GlyphCache+GlyphAtlas）。失败=BLOCKED
    //     stage=font（装配序面；字体缺档不掩盖）。
    let font = match assemble_font(&mut chain, &gamedir) {
        Ok(f) => f,
        Err(msg) => {
            println!("BLOCKED stage=font detail={msg}");
            return 3;
        }
    };

    // 4. GlueMgr 运行期：14 屏支持域构建+事件注册（E-0008/E-0059/E-0166/
    //    E-0123/E-0125/E-0126；FDF 名缺失屏=FRAMEDEF-MISSING 行+屏留空——
    //    切屏至此屏时 UnimplementedScreen 显式）。
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let host = LayoutRect {
        c: [0.0, 0.0, HOST_H as f32, HOST_W as f32],
    };
    let mut slots: Vec<Option<ScreenVisual>> = (0..24).map(|_| None).collect();
    for i in screenmgr::SUPPORTED_SCREENS {
        if i == 0 {
            // Title 纯代码屏（E-0102⑦/E-0059）：无 FDF 装载、无槽55 覆写；
            // 视觉面=代码绘制（未证）——空槽承载+NO-DRAW 行。
            if let Err(e) = rt.mgr.build_screen(0, None) {
                println!("BLOCKED stage=runtime detail=build_screen(0): {e:?}");
                return 3;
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
                return 3;
            }
        };
        // 屏根 FDF 名补登记（工程接线消费面发现：GlueMgr 工厂链屏根帧名未入
        // 名字注册表——名字查帧纯查语义的建入侧归装配面（FUN_6f09fee0 形，
        // E-0166 未决⑤「插入端调用方全景未证」），缺它则锚定屏根名的 FDF
        // 布局（如 MainMenu 按钮退场面 Backdrop SetPoint to MainMenuFrame）
        // 解不出→呈现空 quads。消费窗登记未决沿留，修复归 screenmgr 归属窗。
        if let Some(name) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
            rt.mgr.arena.register_child_name(&name, FrameId(root));
        }
        if let Err(e) = rt.register_screen(i, FrameId(root)) {
            println!("BLOCKED stage=runtime detail=register_screen({i}): {e:?}");
            return 3;
        }
        let mut list = walk_screen(&rt.mgr.arena, &tree, FrameId(root), host, UI_SCALE, |n| {
            backdrop_background(n).map(str::to_owned)
        });
        // BLP 载荷预计算（E-0083/E-0069→E-0135 上传归首帧惰性）。语料缺文件/
        // 解码失败＝逐贴图结构化降级（1×1 透明占位保持 DrawList 贴图索引对位；
        // 预览工程选择，不静默）——预览不因单贴图缺档致命。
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
        // TEXT 帧出字（E-0224②③ 消费接线：字体参数面→AtlasGlyphProvider→
        // text_markup_quads_e0224→glyph quads；走查=槽9 序镜像+文本 quad 追加
        // DrawList 尾——工程装配面声明见 render::atlas 模块头）。页条目入
        // DrawList.textures（合成路径名；载荷对位追加）。
        let page_base = list.textures.len() as u32;
        let provider = AtlasGlyphProvider::new(font.cache, font.atlas, page_base);
        let emit = emit_screen_text_quads(
            &rt.mgr.arena,
            &tree,
            FrameId(root),
            host,
            UI_SCALE,
            PREVIEW_Y_SCALE,
            &provider,
        );
        let glyph_quads = emit.quads.len();
        let walk_quads = list.quads.len();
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
        // 非视觉诊断字段（装配期对位核查，防静默降级）：
        // - walk-quads：walk_screen 期 quad 数（背景/边框面，字形追加前）；
        // - tex-idx-max / tex-count：全部 quad 纹理下标最大值 vs 纹理表长
        //   （max < count=索引有效对位）；
        // - payload-ok/total：载荷字节数==w×h×4 的条数 vs 总数（尺寸一致）。
        let tex_idx_max = list.quads.iter().map(|q| q.texture).max();
        let payload_ok = payloads
            .iter()
            .filter(|(w, h, p)| p.len() == (*w as usize) * (*h as usize) * 4)
            .count();
        let class = rt.mgr.screen(i).map(|s| s.class).unwrap_or("?");
        println!(
            "SCREEN-BUILT index={i} class={class} name={name} quads={} textures={} walk-quads={} tex-idx-max={} payload-ok={}/{}",
            list.quads.len(),
            list.textures.len(),
            walk_quads,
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
    // 支持域外屏装配期显式行（零静默收口）：24 屏全集−支持域=10 屏逐屏
    // 登记（screenmgr::UNSUPPORTED_SCREENS 常量，与 SUPPORTED ∪==ALL 的
    // 互补闭合由 tests/screenmgr_closure_e0008.rs 钉死——本行只消费不另立
    // 清单）；切屏至此族时另有 UNIMPLEMENTED-SCREEN 门行（同一支持域）。
    for i in screenmgr::UNSUPPORTED_SCREENS {
        let name = builders::builder(i as usize)
            .map(|b| b.frame_def)
            .unwrap_or("");
        println!("UNSUPPORTED-SCREEN screen={i} name={name} reason=support-domain-out (screenmgr UnimplementedScreen 同一支持域)");
    }
    println!(
        "SCREENSET built=[{built}] supported={}",
        screenmgr::SUPPORTED_SCREENS.len()
    );

    // 6. 音频编排（E-0029 描述符×E-0129 编排；后端 null/recording）。
    let backend = if args.audio_recording {
        PreviewBackend::Recording(RecordingBackend::new())
    } else {
        PreviewBackend::Null(NullBackend)
    };
    // 全屏背景层装配线（E-0233①②③ 消费：CGlueMgr 代码建帧三层精灵帧
    // `glue::spritelayers::build_layers`——解析走本 bin 既有 war3skins 装载
    // 资产流；内容全 MDLX 模型、模型渲染面未实现=结构化 Pending，**零 quad
    // 发射=既有像素锚零变化**；绘制序=清屏→〔本槽位 pending〕→帧树 quads
    // （E-0233③：CGlueMgr 槽11 渲染覆写先于子链遍历））。
    let resolver = open_patch_resolver(Path::new(opened.root.base()));
    let sprite_layers = war3::glue::spritelayers::build_layers(
        SPRITE_LAYER_VERSION,
        |name| resolver.resolve(name),
        true,
    );
    println!(
        "SPRITE-LAYERS version={SPRITE_LAYER_VERSION} count={}",
        sprite_layers.len()
    );
    for layer in &sprite_layers {
        let (asset, kind) = match &layer.content {
            war3::glue::spritelayers::SpriteLayerContent::Model { skin_key_path } => {
                (skin_key_path.as_str(), "model")
            }
            war3::glue::spritelayers::SpriteLayerContent::Miss => ("-", "miss"),
        };
        println!(
            "SPRITE-LAYER id={:?} name={} asset={} content={kind} render=pending(model-face) visible={}",
            layer.id, layer.versioned_name, asset, layer.visible
        );
    }
    let director = AudioDirector {
        backend,
        resolver,
        master_flags: audio::master::SCREEN_MUSIC,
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
    // 背景层模型装载（E-0233① 版本化键→资产：Expansion 变体优先/ROC 兜底；
    // .mdx 扩展名=E-0183③ 双串现象族；E-0235 解析面消费）。
    let model_bg = [
        "UI\\Glues\\MainMenu\\MainMenu3d_exp\\MainMenu3d_exp.mdx",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
    ]
    .iter()
    .find_map(|p| chain_read(&mut chain, &gamedir, p).ok())
    .and_then(|bytes| match war3::model::parse(&bytes) {
        Ok(m) => Some(m),
        Err(e) => {
            println!("MODEL3D-BG-ERROR kind=parse detail={e}");
            None
        }
    });
    let mut model_mesh = None;
    let mut model_textures = Vec::new();
    let mut model_skeleton = None;
    let mut model_vertex_nodes = war3::render::anima::VertexNodeMap::default();
    match &model_bg {
        Some(m) => {
            let mesh = war3::render::ModelMesh::build(m);
            // TEXS 路径→BLP mip0→RGBA8（刀3 纹理化；缺档/解码失败=该部件
            // 灰阶回退——texture_slot 对位由 mesh.texture_paths 下标承载）。
            let mut tex_fail = 0usize;
            for path in &mesh.texture_paths {
                match chain_read(&mut chain, &gamedir, path)
                    .map_err(|e| e.to_string())
                    .and_then(|raw| {
                        war3::assetflow::decode_blp_bytes(&raw, 0).map_err(|e| format!("{e:?}"))
                    })
                    .and_then(|surface| {
                        let w = surface.width;
                        let h = surface.height;
                        war3::render::rgba8_payload(&surface.pixels, 0)
                            .map(move |rgba| (w, h, rgba))
                            .map_err(|e| format!("{e:?}"))
                    }) {
                    Ok((w, h, rgba)) => model_textures.push(war3::render::TexturePayload {
                        width: w,
                        height: h,
                        rgba,
                    }),
                    Err(e) => {
                        tex_fail += 1;
                        println!("MODEL3D-TEX-FAIL path={path} detail={e}");
                        // 对位垫（1×1 白）：texture_slot=texture_paths 下标——
                        // 失败跳推会让后续 slot 错位，垫件保持索引对齐（=灰回退）。
                        model_textures.push(war3::render::TexturePayload {
                            width: 1,
                            height: 1,
                            rgba: vec![255, 255, 255, 255],
                        });
                    }
                }
            }
            println!(
                "MODEL3D-BG ok geosets={} materials={} cameras={} verts={} tris_src={} parts={} tex={} tex_fail={}",
                m.geosets.len(),
                m.materials.len(),
                m.cameras.len(),
                m.geosets.iter().map(|g| g.positions.len()).sum::<usize>(),
                m.geosets.iter().map(|g| g.indices.len()).sum::<usize>(),
                mesh.parts.len(),
                mesh.texture_paths.len(),
                tex_fail
            );
            // 刀10 动画面：骨架+逐顶点节点带下标（GNDX→MTGC/MATS 组链解析
            // 单一源——组链消费刀；失败=结构化 PENDING 行不静默降级）。
            let skeleton = war3::render::Skeleton::build(m);
            match war3::render::anima::resolve_vertex_nodes(m, &skeleton) {
                Ok(vertex_nodes) => {
                    println!(
                        "MODEL3D-SKEL ok nodes={} period_ms={} skinned_verts={} multi_group_verts={}",
                        skeleton.node_count(),
                        skeleton.period_ms,
                        vertex_nodes.node_of_vertex.len(),
                        vertex_nodes.multi_group_vertices
                    );
                    model_vertex_nodes = vertex_nodes;
                    model_skeleton = Some(skeleton);
                }
                Err(e) => println!("MODEL3D-SKEL-PENDING reason=group-resolve:{e:?}"),
            }
            model_mesh = Some(mesh);
        }
        None => println!("MODEL3D-BG-PENDING reason=model-absent"),
    }

    // 6.5 弹窗纵向装配+演示（E-0246 刀8 消费）：DialogWar3 单例懒建+取串
    //     双表装载+LMJ c0 站点键取串→show（mode 2 question）→close（staging
    //     回投）——装配段自闭环（show/close 相邻=当前屏净还原）。
    match compiler.build("DialogWar3", &dfa, &faces) {
        Ok(tree) => {
            let node = def_node_from_tree(&tree, tree.root());
            match rt.mgr.build_war3_dialog(&node) {
                Ok(()) => println!("DIALOG-BUILD ok binds=8 frame=DialogWar3"),
                Err(e) => println!("DIALOG-BUILD-PENDING reason={e:?}"),
            }
        }
        Err(e) => println!("DIALOG-BUILD-PENDING reason=tree:{e:?}"),
    }
    let string_tables = {
        let mut mk = |p: &str| -> Option<war3::fdf::tree::StringDomain> {
            let defs =
                war3::fdf::tree::Definitions::load([p], |q| chain_read(&mut chain, &gamedir, q))
                    .ok()?;
            let docs: Vec<_> = defs.sources().iter().map(|s| &s.document).collect();
            war3::fdf::tree::StringDomain::from_documents(docs).ok()
        };
        // 归属序=调用方指派（E-0246 未决②——查找序只在键冲突时影响结果）。
        match (
            mk("UI\\FrameDef\\NetworkStrings.fdf"),
            mk("UI\\FrameDef\\GlobalStrings.fdf"),
        ) {
            (Some(network), Some(global)) => {
                let t = war3::glue::getstr::GetStringTables::from_domains(&network, &global);
                println!(
                    "DIALOG-STRINGS ok network={} global={}",
                    t.len_main(),
                    t.len_fallback()
                );
                Some(t)
            }
            (n, g) => {
                println!(
                    "DIALOG-STRINGS-PENDING reason=network:{:?} global:{:?}",
                    n.is_none(),
                    g.is_none()
                );
                None
            }
        }
    };
    if rt.mgr.war3_dialog.is_some() {
        if let Some(tables) = &string_tables {
            match war3::glue::getstr::fetch_text_for(tables, 8, Some(0x00), 0x200) {
                Some(text) => {
                    let shown = rt.mgr.show_war3_dialog(2, &text, 5, true, 0.0);
                    println!(
                        "DIALOG-SHOW ok={} mode=2 kind=5 text_bytes={}",
                        shown,
                        text.len()
                    );
                    if let Some(ev) = rt.mgr.close_war3_dialog(5, 1) {
                        println!(
                            "DIALOG-CLOSE replayed kind={} event={:#x}",
                            ev.kind, ev.event_key
                        );
                    }
                }
                None => println!("DIALOG-SHOW-PENDING reason=fetch-miss"),
            }
        }
    }
    let pv = Preview {
        rt,
        screens: screens_tbl,
        director,
        slots,
        model_bg,
        model_mesh,
        model_textures,
        model_skeleton,
        model_vertex_nodes,
    };

    // 7. 运行（headless=脚本键面；在窗=winit 交互循环+预算）。
    let budget = RunBudget {
        max_frames: args.max_frames,
        max_ms: args.max_ms,
    };
    if args.headless {
        return run_headless(pv);
    }
    let event_loop = match EventLoop::builder().build() {
        Ok(el) => el,
        Err(_) => {
            println!("BLOCKED stage=window kind=event-loop");
            return 3;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = PreviewApp::new(pv, budget, args.dump_frame);
    if event_loop.run_app(&mut app).is_err() {
        println!("BLOCKED stage=window kind=event-loop-run");
        return 3;
    }
    app.pv.print_audio_calls();
    if app.error {
        return 3;
    }
    println!(
        "SUMMARY frames={} elapsed_ms={} budget_reached={} adapter={}",
        app.presented,
        app.started
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0),
        app.budget_reached,
        app.adapter_label
    );
    0
}

/// 定位→校验→四档开链（E-0218 运行时链），链随产物一并带回（语料读取复用
/// 同一次开档）。基路径：`--datadir` 显式给（gamedir 形）或 `current_exe`
/// （E-0218 R1 已证缺省）；`--registry` 经注入分支（win32 门，设计推断档）。
fn open_root_with_chain(
    args: &Args,
) -> Result<(OpenedInstallRoot, ArchiveChain), InstallRootError> {
    let exe_like = match &args.datadir {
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
    let opened = if args.registry {
        #[cfg(feature = "win32")]
        {
            let mut store = war3::prefs::win32_registry::Win32Registry::new();
            open_install_root_with_registry(&exe_like, &mut store, &mut chain)?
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
    report_opened(&opened);
    Ok((opened, chain))
}
