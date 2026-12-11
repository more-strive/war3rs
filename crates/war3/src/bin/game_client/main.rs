//! game_client——正式 game 入口 bin（2026-11-16；`frame_driver` × render 呈现面
//! 的**组合根**——frame_driver 档头预告「与 runtime_host::GameHost 的组合根归
//! 后续装配窗，本模块不复制 HUD 真接口」，本入口即该装配+render 侧正式窗口。
//! 工程装配面，非行为证据产出——AGENTS：纯工程面不伪造行为证据，装配序全部
//! 消费已登记证据与已落码产品面，零新取证零新 E-ID；
//! 台账=.zcode/plans/plan-game-client-20261116.md）。
//!
//! # 菜单相位（2026-11-16 P1 启动链/主菜单纵向窗追加）
//!
//! `--map` 缺席 → **菜单相位**（`war3::menuflow`；boot 直达 MainMenu→
//! SinglePlayer/Options 纵向——第 50 轮 A4 运行期实证消费〔boot 不经 Title
//! 键盘门；Title/E-0126⑩ 建模沿留〕——消费 `glue::screenmgr`/`glue::evtrt`
//! 运行期+E-0029×E-0129 音频过渡+menu_preview 同源装配，证据契约见 menuflow.rs
//! 档头）。**Skirmish Play 交接（2026-12-04 单人 Play 生产断点刀）**：菜单内
//! Main Menu→Single Player→Skirmish→选图→Play＝启动体面（E-0229 面2⑤⑧）
//! →`MenuExit::Play` 交接→世界相位以 `LoadSession::from_play_request` 消费
//! （origin=MenuPlay；一次 Play 恰一次装载请求；地图门拒=E-0229 面2⑤ 失败
//! 尾不交接）。`--map` 在场 → 对局相位（下文世界入口链，行为不变）。
//!
//! # 目标链（用户令 → 本仓落点）
//!
//! ```text
//! winit ─▶ wgpu Surface ─▶ 装载 ─▶ WorldEntryChain ─▶ FrameDriver
//!       ─▶ RenderFrame ─▶ present ─▶ exit
//! ```
//!
//! - **winit**：bin 本地最小接线（menu_preview 先例——render::shell S0App 无
//!   键盘事件通道且 `Gfx` 为 crate 私有，工程胶水按同源策略复制；适配器三段
//!   请求=ADR-0002 §3）。**游戏键义路由已接**（P1 客户端窗口输入面
//!   2026-11-16：`game_input::winit_host` 采集环→逐帧 drain→`FrameInput`
//!   步①；未证族=结构化注记零伪造命令）；全屏/窗口化=E-0139 选择器
//!   （"Gfx Fullscreen" 基值默认 1+`--fullscreen`/`--window` 开关翻转，
//!   全屏档位=`devchain::nearest_mode` 最近邻匹配）。
//! - **wgpu Surface**：窗口化=surface 直绘呈现；无头=WARP 离屏（确定性口径=
//!   game_hud_render_e0209 先例）。
//! - **装载**：`LoadSession` 单一源（war3_game 同形；失败面=E-0212/E-0228
//!   结构化透出）+ HUD 绑定（E-0209：`HudRuntime::bind`）。
//! - **GameHost 链环注记**：`runtime_host::GameHost` 的会话经 `begin_play`
//!   内部装载**不可移交**，与 `WorldEntryChain::new`（采纳会话所有权）互斥
//!   ——类型级组合（GameHost 采纳链会话）归 runtime_host 归属窗；本入口以
//!   GameHost 内部消费的**同一公开接口**（`HudRuntime`/纹理缓存面/呈现
//!   证明，runtime_host.rs 装配序同形）承载其链环（宿主语义=
//!   安装根校验/结构化失败/HUD 生命周期/纹理缓存/呈现证明）。
//! - **WorldEntryChain**：世界入口链（E-0231 刀5 接缝面；采纳已装载会话）。
//! - **FrameDriver**（`frame_driver`，2026-11-16 主链帧驱动班）：固定序五步
//!   〔①输入采集→②命令泵→③世界单泵→④HUD 面→⑤RenderFrame 通知〕；
//!   **时间戳由本入口显式生成**填入 `FrameInput`——无头=入口算术序列
//!   （`fixed_cadence` 同式：0 起×25ms，turn 步长同值锚）；窗口化=会话起点
//!   Instant 毫秒（入口侧生成，链内零墙钟不动）。
//! - **RenderFrame**（`render::frame3d`，2026-11-16 组合层窗）：⑤的真像素
//!   路径（render 域 Pending 的实装侧）——`HudRuntime::update+first_frame`
//!   产 `DrawList` → `RenderFrame`（HUD-only 帧：terrain=None/model=Absent，
//!   帧契约合法缺席）→`Frame3d::render_frame` 固定三 pass（地形清屏→模型→
//!   HUD 直绘，E-0216①④+E-0233③ 清屏 0xff000000）→ 窗口化=`Queue::
//!   present`；无头=`encode_frame`+自接管读回（离屏验证面同口径）。
//! - **exit**：退出链经链内会话 `submit(ExitToMenu)` 三段（E-0213 面②/
//!   E-0177）；窗口关闭/预算=优雅退出路径（shell.rs `RunBudget` 先例）。
//!
//! # 结构化返回（stdout 结构化行+退出码；GBK 控制台自有序号行均 ASCII）
//!
//! | 失败类 | 退出码 | 行 |
//! |---|---|---|
//! | 安装根缺失/语料缺（含 HUD 绑定语料级失败） | 3 | `INSTALL-ROOT-ERROR`/`HUD-BIND-FAILED` |
//! | 地图缺失/装载失败/未支持支 | 4 | `LOAD-FAILED` 等 |
//! | GPU 失败（适配器/设备/呈现） | 5 | `GPU-FAILED` |
//! | JASS 会话建立失败（FUN_6f7e3200 返 0 面） | 6 | `JASS-FAILED` |
//! | 世界入口/F3 站/帧异常 | 7 | `WORLD-ENTRY-FAILED` 等 |
//! | 用法 | 2 | `ARG-ERROR` |
//! | 正常（含退出链完成） | 0 | `EXITED`/`PLAYABILITY`/`SUMMARY` |
//!
//! # 边界（勿越）
//!
//! - **不宣称可玩**：逐次打印 `PLAYABILITY playable=false ...`（数据单一源=
//!   `WorldEntryChain::playability`——世界模拟本体/JASS tick 执行=Pending、
//!   单位移动/寻路/战斗伤害/AI=Unsupported 在册，恒假不随帧数翻真）；测试
//!   实体/诊断地形一律不称可玩内容。
//! - **Live 纪律**：本入口不调用 `advance_to_live`、不构造 LiveObservation
//!   （E-0206 断点纪律+E-0104 判据证伪）；`FrameReport::session_phase` 逐帧
//!   投影=机械审计锚（Live 观测注入前恒 WaitWorld，违例行+计数入 SUMMARY）。
//! - 开跑站（F3 三站）触发源未证（E-0231 新沿留）——不自动注入，`--open-gate`
//!   显式请求才走（war3_game 同纪律）；信用/缓冲/速度档=显式输入（事实H/I，
//!   单机供给路未证——`--credit`/`--buffer`=war3_game 同形诊断供给）。
//! - 真机开窗验证归 TR-HARNESS/他机（E-0131 口径）；无头自动化面=本文件
//!   结构化行+`tests/game_client_entry.rs` 子进程断言。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Instant;

use war3::assetflow::AssetFlow;
use war3::devchain::backend::{fullscreen_select, ModePrefs};
use war3::entity_store::DooFamilyBands;
use war3::frame_driver::FrameDriver;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::glue::evtrt::ActivateGate;
use war3::loader::installroot::ARCHIVE_OPEN_TABLE;
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::prefs::RuntimePreferences;
use war3::render::entity_model_source::{DestructableModelTable, DoodadModelTable, UnitModelTable};
use war3::render::game_frame::TerrainFace;
use war3::render::read_display_truth;
use war3::render::terrain_mesh::TileLayout;
use war3::render::terrain_overlay::OverlayFace;
use war3::render::world_scene::WorldScene;
use war3::script_runtime::ScriptSource;
use war3::world_entry::{EntryStartError, WorldEntryChain};
use war3::worldstart::WorldStartFailure;

use self::cli::{parse_args, parse_input_script, Args, USAGE};
use self::client_host::ClientHost;
use self::headless::run_headless;
use self::terrain::{
    build_cliff_band_audit, build_cliff_model_audit, build_geoset_cpu, build_splat_strip_face,
};
use self::windowed::run_windowed;

mod cli;
mod client_host;
mod frame_run;
mod headless;
mod script_bootstrap;
mod session_hud;
mod terrain;
mod windowed;

/// 缺省分辨率（E-0005 800×600；与 HudAssetContext 缺省同源）。
const HOST_W: u32 = 800;
const HOST_H: u32 = 600;

// ---------------------------------------------------------------------------
// 退出码（结构化失败面；USAGE 同步登记）
// ---------------------------------------------------------------------------

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_INSTALL_ROOT: i32 = 3;
const EXIT_MAP: i32 = 4;
const EXIT_GPU: i32 = 5;
const EXIT_JASS: i32 = 6;
const EXIT_WORLD: i32 = 7;
const EXIT_SCRIPT: i32 = 8;

fn main() {
    std::process::exit(real_main());
}

// ---------------------------------------------------------------------------
// 窗口模式选择（E-0139：基值="Gfx Fullscreen" 注册表默认 1+开关 7/8 翻转；
// 活注册表读数沿留=E-0036 hive/根前缀未证 → 基值=证据默认）
// ---------------------------------------------------------------------------

/// "Gfx Fullscreen" 注册表基值缺省（E-0139 事实B：默认 1）。
const GFX_FULLSCREEN_BASE_DEFAULT: u32 = 1;

/// 激活门读数（E-0094④：flags 0x40 位拦；本入口无 glue 焦点面=缺省 blocked
/// ——`--activate-gate open`=显式诊断注入，--open-gate 同纪律）。
fn activate_gate(open: bool) -> ActivateGate {
    if open {
        ActivateGate {
            flags: 0,
            obj_type: 10,
        }
    } else {
        ActivateGate {
            flags: war3::window::pump::targets::OBJ_FLAGS_NO_ACTIVATE,
            obj_type: 10,
        }
    }
}

/// 偏好真值 → 模式匹配五值（`devchain::ModePrefs`；真值=prefs 产品面缺省，
/// 注册表覆盖=注入式回放域，活读沿留）。
fn mode_prefs_from_truth(truth: &war3::render::DisplayTruth) -> ModePrefs {
    ModePrefs {
        reswidth: truth.res_width.max(0) as u32,
        resheight: truth.res_height.max(0) as u32,
        colordepth: truth.color_depth.max(0) as u32,
        refreshrate: truth.refresh_rate.max(0) as u32,
        adapter: truth.adapter.max(0) as u32,
    }
}

// ---------------------------------------------------------------------------
// JASS 门（FUN_6f7e3200 返 0 面 ←→ 会话脚本面映射；诊断注入位叠加）
// ---------------------------------------------------------------------------

/// 会话脚本面 → JASS 会话门读数。返回 (门开, 状态名)。
fn jass_gate_from_source(
    source: Option<&ScriptSource>,
    injected_closed: bool,
) -> (bool, &'static str) {
    let (ok, label) = match source {
        Some(ScriptSource::Scanned(_)) => (true, "scanned"),
        Some(ScriptSource::Absent) => (false, "absent"),
        Some(ScriptSource::NotUtf8 { .. }) => (false, "not-utf8"),
        None => (false, "no-source"),
    };
    if injected_closed {
        (false, "injected-closed")
    } else {
        (ok, label)
    }
}

/// 世界启动期**生效**的 JASS 会话门（FUN_6f7e3200 返 0 面的宿主读数）。
///
/// 站序依据（E-0211 增补J3 §5）：三文件单元编译＋config@装载核
/// （FUN_6f1e99f0，调用点 0x6f1c61fb）**先于**世界启动编排 FUN_6f1c5bb0 的
/// 第 11 段 JASS VM 会话建立——故门的有效输入是「装载核脚本车道是否装成」，
/// [`jass_gate_from_source`] 的会话 war3map.j 字节快照只是同一事实的先读
/// 诊断面。两源分离的场景：菜单 Play 最小装载策略（base_files=
/// ["war3map.w3i"]）不读 war3map.j，会话快照恒空，而脚本由 bootstrap 的
/// `scripts\` 回落链供给（DotA v6.83d 语料：`war3map.j` 顶名 hash 零命中、
/// `scripts\war3map.j` 在档）。诊断注入位一票关门。
fn jass_gate_effective(
    session_gate: (bool, &'static str),
    lane_installed: bool,
    injected_closed: bool,
) -> (bool, &'static str) {
    if injected_closed {
        return (false, "injected-closed");
    }
    if session_gate.0 {
        return session_gate;
    }
    if lane_installed {
        return (true, "lane-installed");
    }
    session_gate
}

// ---------------------------------------------------------------------------
// 脚本引导·装载核期（script_bootstrap 接缝；2026-11-17 断口消除刀）
// ---------------------------------------------------------------------------

/// 生效读面 → 审计字段（`{来源档}:{字节数}`；读面缺席=missing）。
fn source_field(reads: &[script_bootstrap::TracedRead], logical: &str) -> String {
    for r in reads {
        if r.served_name == logical || r.served_name.ends_with(&format!("\\{logical}")) {
            return format!("{}:{}", r.source, r.bytes);
        }
    }
    "missing".to_string()
}

/// 装载核期引导（解析→三文件单元→编译→车道→AI 供给器→config＋英雄常量
/// 供给文本读取）。逐阶段结构化输出；失败/非完成=显式失败行+EXIT_SCRIPT
/// （不进世界启动——禁「正常退出即启动成功」）。时点=**begin_world 之前**
/// （E-0211 J3：config@装载核 0x6f1c61fb；E-0330 G12：在 config/main 运行前
/// 安装 AI 三文件编译单元供给器）。英雄常量供给文本在 AI 供给器接管 store
/// 前读取（E-0308 Q2 生效安装档＋E-0337-EV2 ② 地图档域覆盖档）。
fn script_bootstrap_stage(
    driver: &mut FrameDriver<ClientHost>,
    root: &Path,
    map_path: &str,
) -> Result<script_bootstrap::BootstrapOutputs, i32> {
    let store = match script_bootstrap::ChainScriptStore::open(root, Path::new(map_path)) {
        Ok(s) => s,
        Err(e) => {
            println!("SCRIPT-STORE-FAILED reason={e:?} (map archive + four install MPQs)");
            return Err(EXIT_SCRIPT);
        }
    };
    // 地图档已在 store 开启=挂载态（引擎 FUN_6f76ed90≠0 对应面）。
    let unit = match script_bootstrap::load_and_compile_unit(&store, map_path, true) {
        Ok(u) => u,
        Err(script_bootstrap::BootstrapFailure::NameResolution) => {
            println!("SCRIPT-RESOLVE-FAILED reason=no-third-script (FUN_6f76e2d0 three-gate)");
            return Err(EXIT_SCRIPT);
        }
        Err(script_bootstrap::BootstrapFailure::UnitLoad(e)) => {
            println!("SCRIPT-UNIT-FAILED reason={e:?} (FUN_6f1efac0 three mandatory gates)");
            return Err(EXIT_SCRIPT);
        }
        Err(script_bootstrap::BootstrapFailure::NotUtf8 { file, bytes }) => {
            println!("SCRIPT-UNIT-FAILED reason=not-utf8 file={file} bytes={bytes}");
            return Err(EXIT_SCRIPT);
        }
        Err(script_bootstrap::BootstrapFailure::Compile(e)) => {
            println!("SCRIPT-COMPILE-FAILED reason={e:?}");
            return Err(EXIT_SCRIPT);
        }
        Err(other) => {
            println!("SCRIPT-BOOTSTRAP-FAILED reason={other:?}");
            return Err(EXIT_SCRIPT);
        }
    };
    let (words, symbols, notes, decls, types) = (
        unit.compiled.words.len(),
        unit.compiled.symbol_names.len(),
        unit.compiled.unsupported.len(),
        unit.compiled.native_decls,
        unit.compiled.type_decls,
    );
    println!(
        "SCRIPT-UNIT third={} resolve={} common={} blizzard={} third={} chain_hash={:#x} \
         (effective coverage chain: map-nested + Patch(8)>Local(3)>X(1)>war3(0), E-0044/E-0098/E-0130)",
        unit.third_name,
        unit.resolve_mode,
        source_field(&unit.sources, "common.j"),
        source_field(&unit.sources, "blizzard.j"),
        source_field(&unit.sources, &unit.third_name),
        unit.chain_hash,
    );
    println!(
        "SCRIPT-COMPILE words={words} symbols={symbols} notes={notes} native_decls={decls} type_decls={types}"
    );
    // 英雄常量供给文本读取（装载核期；AI 供给器接管 store 前的活跃窗——
    // 覆盖档挂载域=地图档，E-0337-EV2 ②；基础档=生效链，E-0308 §4）。
    let hero_misc = script_bootstrap::load_hero_misc_texts(&store, root);
    match (&hero_misc.base, hero_misc.base_source) {
        (Some(text), Some(source)) => println!(
            "HERO-MISC-BASE source={source} bytes={} lossy={} (E-0308 §4 Units\\MiscGame.txt)",
            text.len(),
            hero_misc.base_lossy
        ),
        _ => println!(
            "HERO-MISC-BASE-ABSENT fallback=default-constants (engine empty-doc face, E-0337-EV2 A.vt-ctor-vtable)"
        ),
    }
    match &hero_misc.map_override {
        Some(text) => println!(
            "HERO-MISC-OVERRIDE present=true bytes={} lossy={} (map-archive domain, E-0337-EV2 ② war3mapMisc.txt)",
            text.len(),
            hero_misc.map_override_lossy
        ),
        None => println!("HERO-MISC-OVERRIDE absent (map has no war3mapMisc.txt; install table only)"),
    }
    let ai_source = script_bootstrap::ChainAiScriptUnitSource::new(store);
    let ai_audits = ai_source.audit_log();
    let report = match driver.act(|chain, _| {
        script_bootstrap::install_and_boot_config_with_ai(chain, unit, Box::new(ai_source))
    }) {
        Ok(r) => r,
        Err(script_bootstrap::BootstrapFailure::LaneInstall(e)) => {
            println!("SCRIPT-LANE-FAILED reason={e:?} (load_stream symref resolution)");
            return Err(EXIT_SCRIPT);
        }
        Err(script_bootstrap::BootstrapFailure::ConfigNonCompletion { init, detail }) => {
            println!(
                "SCRIPT-CONFIG-BLOCKED detail={detail} init={}/{} (load-core failure face: EAX==1 gate)",
                init.completed, init.ran
            );
            return Err(EXIT_SCRIPT);
        }
        Err(other) => {
            println!("SCRIPT-BOOTSTRAP-FAILED reason={other:?}");
            return Err(EXIT_SCRIPT);
        }
    };
    println!(
        "SCRIPT-AI-SOURCE installed=true chain=map-nested+Patch(8)>Local(3)>X(1)>war3(0) (E-0130/E-0330 G12)"
    );
    println!(
        "SCRIPT-CONFIG ok code={} ret={} init={}/{} (load-core station passed; begin_world next)",
        report.exit_code,
        report
            .return_value
            .map(|v| v.to_string())
            .unwrap_or_else(|| "-".into()),
        report.init.completed,
        report.init.ran,
    );
    Ok(script_bootstrap::BootstrapOutputs {
        ai_audits,
        hero_misc,
    })
}

// ---------------------------------------------------------------------------
// 安装根前检（目录+Game.dll+四 MPQ 名表；ARCHIVE_OPEN_TABLE 单一源）
// ---------------------------------------------------------------------------

fn install_root_missing(root: &Path) -> Option<String> {
    if !root.is_dir() {
        return Some(format!("not-a-directory: {}", root.display()));
    }
    let mut names: Vec<&str> = vec!["Game.dll"];
    names.extend(ARCHIVE_OPEN_TABLE.iter().map(|(n, _, _)| *n));
    for name in names {
        if !root.join(name).is_file() {
            return Some(name.to_string());
        }
    }
    None
}

/// `--datadir` 缺省=exe 目录（E-0218 R1：GetModuleFileNameA→strrchr 截断缺省）。
fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

// ---------------------------------------------------------------------------
// 菜单相位（war3::menuflow 统一实现；2026-11-18 菜单流程交付窗）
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

/// 菜单相位入口（装配+运行=menuflow 单一源；证据契约见 menuflow.rs 档头）。
/// 返回交接形：`MenuExit::Play`=Skirmish Play 请求在案，移交世界相位
/// （启动体尾 FUN_6f1c5bb0 世界启动面的产品承载，E-0229 面2⑧）。
fn run_menu_phase(args: &Args) -> war3::menuflow::MenuExit {
    println!("MENU-MODE phase=menu (boot→Title→MainMenu；--map 缺席=菜单相位，原版启动链同序)");
    print_ignored_args(args);
    // 输入脚本 fail-fast 解析（文法与世界相位共用单文法）。
    let schedule = match args.input_script.as_deref().map(parse_input_script) {
        None => None,
        Some(Ok(s)) => Some(s),
        Some(Err(why)) => {
            eprintln!("ARG-ERROR: --input-script {why}");
            return war3::menuflow::MenuExit::Code(EXIT_USAGE);
        }
    };
    let cfg = war3::menuflow::MenuConfig {
        datadir: args.datadir.clone(),
        registry: false,
        headless: args.headless,
        budget_frames: args.max_frames,
        budget_ms: args.max_ms,
        audio_recording: false,
        dump_frame: None,
        prefs_store: if args.prefs_store_memory {
            war3::menuflow::PrefsStoreKind::Memory
        } else {
            war3::menuflow::PrefsStoreKind::Registry
        },
        boot_screen: None,
        // 动画时钟偏移=0（工程诊断面归 menu_preview --time-offset 独占；
        // 对局入口菜单相位保持缺省行为）。
        time_offset_ms: 0,
    };
    war3::menuflow::run_with_play_handoff(cfg, schedule.as_ref())
}

fn real_main() -> i32 {
    let started = Instant::now();
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };
    // 相位分派（2026-11-16 菜单相位追加；2026-11-18 起实现体=war3::menuflow
    // 统一模块——与 menu_preview 交付 exe 同一源）：`--map` 缺席=菜单相位；
    // Play 请求在案=移交世界相位（E-0229 面2⑧：启动体尾 FUN_6f1c5bb0 世界
    // 启动面——一次 Play 恰一次装载请求，经 LoadSession::from_play_request
    // 消费）。
    // 安装根先行（菜单 Play 交接的路径解析承载位：引擎侧 Ordinal_289/Storm
    // 对请求 `+0x14` 路径按安装根解析〔E-0048 路径域〕；产品=相对路径按
    // --datadir 接绝对——LoadSession 存在门=进程 CWD 语义，组合根解析）。
    let root: PathBuf = match &args.datadir {
        Some(p) => PathBuf::from(p),
        None => exe_dir(),
    };
    let (map, play_handoff) = match args.map.clone() {
        Some(map) => (map, None),
        None => match run_menu_phase(&args) {
            war3::menuflow::MenuExit::Code(code) => return code,
            war3::menuflow::MenuExit::Play(handoff) => {
                let resolved = if handoff.request.map_path.is_absolute() {
                    handoff.request.map_path.clone()
                } else {
                    root.join(&handoff.request.map_path)
                };
                let map = resolved.display().to_string();
                // Resolve the install-relative menu request once at the phase
                // boundary before handing it to the world loader.
                let mut handoff = handoff;
                handoff.request.map_path = resolved;
                println!(
                    "MENU-PLAY-HANDOFF map={map} flags={:#x} adv_flags={:#x} origin=menu-play (启动体尾 FUN_6f1c5bb0 世界启动面；请求路径按安装根解析=组合根承载，E-0229 面2⑧+E-0048 路径域)",
                    handoff.request.flags, handoff.adv_flags
                );
                (map, Some(handoff))
            }
        },
    };

    // 0b. 输入脚本 fail-fast 解析（坏 token=用法错，不进装载）。
    let input_schedule = match args.input_script.as_deref().map(parse_input_script) {
        None => None,
        Some(Ok(s)) => Some(s),
        Some(Err(why)) => {
            eprintln!("ARG-ERROR: --input-script {why}\n\n{USAGE}");
            return EXIT_USAGE;
        }
    };

    // 0c. 窗口模式选择（E-0139：基值="Gfx Fullscreen" 默认 1+开关 7/8
    //     翻转；活注册表读数沿留=E-0036 hive/根前缀未证 → 基值=证据默认）。
    let mut prefs_store = RuntimePreferences::new();
    let truth = read_display_truth(&mut prefs_store);
    let fullscreen = fullscreen_select(
        GFX_FULLSCREEN_BASE_DEFAULT,
        args.sw_fullscreen,
        args.sw_window,
    );
    let mode_prefs = fullscreen.then(|| mode_prefs_from_truth(&truth));
    println!(
        "WINDOW-MODE fullscreen={} base=gfx-fullscreen-default-1 sw-fullscreen={} sw-window={} res={}x{} (E-0139 selector; live registry read gated)",
        fullscreen, args.sw_fullscreen, args.sw_window, truth.res_width, truth.res_height
    );
    let gate = activate_gate(args.activate_gate_open);

    // 1. 安装根前检（目录+Game.dll+四 MPQ；名表单一源=ARCHIVE_OPEN_TABLE；
    //    root=相位分派处已解——菜单 Play 交接解析与此前检同源）。
    if let Some(missing) = install_root_missing(&root) {
        println!(
            "INSTALL-ROOT-ERROR root={} missing={missing}",
            root.display()
        );
        return EXIT_INSTALL_ROOT;
    }
    println!("INSTALL-ROOT root={}", root.display());

    // 2. 装载（LoadSession 单一源；HUD 绑定=GameHost 内部同一接口，E-0209）。
    //    菜单 Play 交接=from_play_request（origin=MenuPlay，E-0229 面2⑧ 接缝
    //    ——classify→存在门→容器链同链；-loadfile 形=new 保持不变）。
    let from_menu_play = play_handoff.is_some();
    let session = match match play_handoff {
        Some(handoff) => {
            // DotA and other protected maps may omit map-local war3map.j and
            // war3map.w3e. The menu handoff loader only needs the map metadata
            // gate here. Script bootstrap and world data handle their own
            // optional resource paths after the session is established.
            const MENU_PLAY_BASE_FILES: &[&str] = &["war3map.w3i"];
            let policy = LoadPolicy {
                base_files: MENU_PLAY_BASE_FILES,
            };
            LoadSession::from_play_request(handoff.request, policy).run()
        }
        None => LoadSession::new(&map, LoadPolicy::default()).run(),
    } {
        StartOutcome::Started(s) => s,
        StartOutcome::Failed(f) => {
            println!(
                "LOAD-FAILED stage={:?} reason={} transitions={}",
                f.stage,
                f.error.reason(),
                f.transitions.len()
            );
            return EXIT_MAP;
        }
        StartOutcome::Unsupported { what } => {
            println!("LOAD-UNSUPPORTED what={what}");
            return EXIT_MAP;
        }
        StartOutcome::BranchRejected { branch } => {
            println!("LOAD-BRANCH-REJECTED branch={branch:?}");
            return EXIT_MAP;
        }
    };
    let map_name = session.hud_snapshot().map_name.clone();
    let players = session.hud_snapshot().player_count;
    let origin_label = if from_menu_play {
        "menu-play"
    } else {
        "loadfile"
    };
    println!("SESSION-STARTED map={map_name} players={players} origin={origin_label}");
    let mut hud = match HudRuntime::bind(
        &session,
        HudAssetContext::new(&root).with_resolution(HOST_W, HOST_H),
    ) {
        Ok(h) => h,
        Err(e) => {
            // 语料级失败（Game.dll/编译器不可用）→安装根语料面。
            println!("HUD-BIND-FAILED error={e}");
            return EXIT_INSTALL_ROOT;
        }
    };
    println!(
        "HUD-BOUND frames={} arena={} fdf_missing={}",
        hud.report().frames_bound,
        hud.report().arena_frames,
        hud.report().fdf_missing.len()
    );

    // 2.5 场景 CPU 面（真实地图首帧：地形层+已证模型层；2026-11-16 渲染链窗，
    //     render::game_frame 消费——E-0212 刀15×E-0235）。结构化行+显式降级
    //     （装配失败=HUD-only 帧契约合法缺席，工程承载非原版行为声明）；
    //     缺省模型=显式声明已证语料档（PROVEN_MODEL_MPQ_PATH，E-0235 锚二）
    //     ——非真实对局实体驱动（U-ER-1 未证沿留，不冒充对局内容）。
    let terrain_face = match TerrainFace::from_map_file(Path::new(&map), TileLayout::RowMajor) {
        Ok(t) => {
            println!(
                "SCENE-TERRAIN version={} tileset={} w={} h={} tiles={} verts={} indices={}",
                t.data.version,
                t.data.tileset_letter as char,
                t.data.width,
                t.data.height,
                t.data.tile_count(),
                t.mesh.vertices.len(),
                t.mesh.indices.len(),
            );
            Some(t)
        }
        Err(e) => {
            println!("SCENE-TERRAIN-FAILED reason={e} fallback=HUD-only");
            None
        }
    };
    // 2.5b 覆盖层 CPU 面（E-0298 消费刀②：wpm 装载字节源——对局地形呈现
    //     覆盖层优先；None=无 wpm/维度缺席→诊断地形回退，结构化行显式
    //     降级非静默）。
    let overlay_face = match OverlayFace::from_map_file(Path::new(&map)) {
        Some(o) => {
            println!(
                "SCENE-OVERLAY subgrid={}x{} buckets={} indices={}",
                o.subgrid.width,
                o.subgrid.height,
                o.mesh
                    .tile_buckets
                    .iter()
                    .filter(|&&b| (b as usize) < war3::render::terrain_overlay::OVERLAY_BUCKET_COUNT)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                o.mesh.index_count(),
            );
            Some(o)
        }
        None => {
            println!("SCENE-OVERLAY-ABSENT reason=no-wpm-or-dims fallback=diagnostic-terrain");
            None
        }
    };
    // 2.5c 地面游程带 CPU 面（w42 第②轮 W3 入口；E-0300 增补三 J/增补四
    //     契约+第①轮逐角坐标真值链；w44② 契约 2 高 nibble 重建落地）。声明
    //     输入（注册表口径）：特殊格=∅/变体旗=载荷宽>高/P=64/tile 表=双路径。
    //     纹理=Terrain.slk dir/file→BLP（E-0252 ①链，覆盖序级联）；纹理不
    //     完整=结构化失败（不白垫）。诊断编码退役：geoset 缺席/失败不回落
    //     诊断管线（SCENE-GEOSET-UNRESOLVED 显式行）。
    let geoset_face = {
        let mut flow = match AssetFlow::open(
            &["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
                .iter()
                .map(|n| root.join(n))
                .collect::<Vec<_>>(),
        ) {
            Ok(f) => Some(f),
            Err(e) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=asset-flow error={e}");
                None
            }
        };
        let terrain_ref = terrain_face.as_ref();
        match (terrain_ref, flow.as_mut()) {
            (Some(t), Some(flow)) => match build_geoset_cpu(t, &mut |p| flow.read_asset(p)) {
                Ok(f) => {
                    println!(
                        "SCENE-GEOSET blocks={} slots={} emissions={} cells={}x{} p={} rebuild=refs{},nonE{} declared=special0,flagsW>H,p64,letter-path,cap15",
                        f.geoset.blocks.len(),
                        f.geoset.slots.len(),
                        f.geoset.emissions.len(),
                        f.geoset.cell_cols,
                        f.geoset.cell_rows,
                        f.geoset.p,
                        f.rebuild_refs,
                        f.rebuild_corners,
                    );
                    Some(f)
                }
                Err(e) => {
                    println!("SCENE-GEOSET-UNRESOLVED reason={e}");
                    None
                }
            },
            (None, _) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=no-terrain-face");
                None
            }
            (_, None) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=no-asset-flow");
                None
            }
        }
    };
    // 2.5d cliff 过渡/水面斜坡模型装载链＋装配审计（w44④；E-0300 增补二 H/五 R·S/
    //     六 Q/七 T×E-0235 对账消费）：只到「请求名＋池内解析产物＋模型对象侧契约」；
    //     放置·变换·吸附·发射序自 w44⑥ 起由 2.5e（SCENE-CLIFFBAND 行）承载。
    {
        let mut flow = match AssetFlow::open(
            &["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
                .iter()
                .map(|n| root.join(n))
                .collect::<Vec<_>>(),
        ) {
            Ok(f) => Some(f),
            Err(e) => {
                eprintln!("cliff model asset-flow open failed: {e}");
                None
            }
        };
        let outcome = match (terrain_face.as_ref(), flow.as_mut()) {
            (Some(t), Some(flow)) => {
                build_cliff_model_audit(t, &mut |p| flow.read_asset(p)).map(|a| a.line())
            }
            (None, _) => Err("no-terrain-face".to_string()),
            (_, None) => Err("no-asset-flow".to_string()),
        };
        match outcome {
            Ok(line) => println!("SCENE-CLIFFMODEL {line}"),
            Err(reason) => println!("SCENE-CLIFFMODEL-UNRESOLVED reason={reason}"),
        }
    }
    // 2.5e cliff 带（H/L 码路）／字母码路带的放置·变换·吸附·发射序审计（w44⑥；E-0300
    //     增补八 E 节 1–8；w44⑧ 增补九 F 节扩列）：条目→放置→变换→吸附→类型纹理→设备调用
    //     边界上的发射序＋裙边／重放置上传段／线框路三审计值与掩码贴图块数。不入呈现——
    //     注册表沿留项＝ShadowProjection 的呈现（投影 pass／回退绘制的设备状态未取证）。
    {
        let mut flow = match AssetFlow::open(
            &["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
                .iter()
                .map(|n| root.join(n))
                .collect::<Vec<_>>(),
        ) {
            Ok(f) => Some(f),
            Err(e) => {
                eprintln!("cliff band asset-flow open failed: {e}");
                None
            }
        };
        let outcome = match (terrain_face.as_ref(), flow.as_mut()) {
            (Some(t), Some(flow)) => build_cliff_band_audit(t, &mut |p| flow.read_asset(p)),
            (None, _) => Err("no-terrain-face".to_string()),
            (_, None) => Err("no-asset-flow".to_string()),
        };
        match outcome {
            Ok(line) => println!("SCENE-CLIFFBAND {line}"),
            Err(reason) => println!("SCENE-CLIFFBAND-UNRESOLVED reason={reason}"),
        }
    }
    // 2.5f splat 条带桥面（E-0300 增补十六 §D/§E 消费·SPLAT-W5b）：w3e→角记录→
    //     渲染网格（角高=FUN_6f727a80(rec,7)、x_min/y_min=w3e 头两 f32）；SCENE-
    //     SPLATGRID 行=真档机械锚（与增补十六 §E 四图锚同式对拍面）。结构化失败
    //     行显式降级（条带池照常装配=空网格域）。
    let splat_face = match terrain_face.as_ref() {
        Some(t) => match build_splat_strip_face(t) {
            Ok(f) => {
                println!("SCENE-SPLATGRID {}", f.anchor_line);
                Some(f)
            }
            Err(e) => {
                println!("SCENE-SPLATGRID-UNRESOLVED reason={e}");
                None
            }
        },
        None => {
            println!("SCENE-SPLATGRID-UNRESOLVED reason=no-terrain-face");
            None
        }
    };
    // 2.6 场景实体面输入（E-0249 面① 消费·2026-11-18 场景实体驱动链刀）：
    //     对象库+族带=prelude 定义域输入（结构化失败=场景缺席降级 HUD-only，
    //     既有降级口径；固定示例模型 PROVEN_MODEL_MPQ_PATH 承载就此退役——
    //     评估 A 面「场景非世界实体驱动」替代项撤除）。
    let scene_domains = match EffectChain::open(&root) {
        Ok(mut chain) => match (
            UnitObjDb::load(&mut chain),
            DooFamilyBands::load(&mut chain),
        ) {
            (Ok(db), Ok(families)) => Some((db, families)),
            _ => {
                println!("SCENE-ENTITIES-FAILED stage=domains fallback=HUD-only");
                None
            }
        },
        Err(e) => {
            println!("SCENE-ENTITIES-FAILED stage=chain reason={e} fallback=HUD-only");
            None
        }
    };

    // 3. 世界入口链+帧驱动器（采纳已装载会话；槽数=显式输入，未决⑧语境）。
    let slots_arg = if args.slots == 0 {
        players.max(1)
    } else {
        args.slots
    };
    let slots = NonZeroUsize::new(slots_arg).expect("slots>=1");
    let jass_source = session.script_runtime().source().cloned();
    let session_gate = jass_gate_from_source(jass_source.as_ref(), args.jass_gate_closed);
    println!(
        "JASS-GATE state={} ok={} slots={slots} local_slot={}",
        session_gate.1, session_gate.0, args.local_slot
    );
    let mut driver = FrameDriver::new(
        WorldEntryChain::new(session, slots, args.local_slot),
        ClientHost {
            jass_gate: session_gate.0,
            rate_tier: args.rate_tier,
            credit_grants: args.credit,
            game_ticks_pumped: 0,
            hud_refreshes: 0,
            timer_clock: args.timer_clock,
            now_sec: 0.0,
        },
    );

    // 3.0 世界前置快照+场景实体物化（E-0249 面①×E-0229×E-0253 消费）：
    //     doo 放置面两段门→destructable 变体拼名→唯一模型装载（读档=HUD
    //     同一生效链）。模型装载失败=审计软记录（不白垫不冒充）；脚本单位
    //     面=帧循环内差分更新（run_* 路径）。
    let world_scene = scene_domains.and_then(|(db, families)| {
        let prelude = driver.chain_mut().assemble_prelude(&db, &families);
        let table = DestructableModelTable::from_band(families.destructable_band());
        let doodad_table = DoodadModelTable::from_band(families.doodad_band());
        // 单位模型源=UnitObjDb UnitUI 带（E-0281 e0"file"）；地形 z=装配期
        // terrain_face 结构层物化（v≥11 原点双 float——E-0249 面②）。
        let unit_table = db.unitui_band().map(UnitModelTable::from_band);
        let terrain_z = terrain_face
            .as_ref()
            .and_then(|t| war3::render::world_scene::TerrainZModel::from_terrain_data(&t.data));
        let scene = match (unit_table, terrain_z) {
            (Some(units), z) => WorldScene::from_prelude(
                prelude,
                &table,
                &doodad_table,
                &units,
                z,
                |p| hud.read_texture_bytes(p),
            ),
            // UnitUI 带缺席=单位域装载失败（场景降级=HUD-only 契约同源）。
            (None, _) => {
                println!("SCENE-ENTITIES-FAILED stage=unitui fallback=HUD-only");
                return None;
            }
        };
        let stats = scene.stats();
        let audit = scene.audit();
        println!(
            "SCENE-ENTITIES placed={} instances={} models={}/{} drawable={} doodad={} mapobj={} script_units={} dead={} rand={} oob={} loadfail={} camera={}",
            audit.doo_placed,
            stats.instances,
            stats.models_loaded,
            stats.model_keys,
            stats.drawable,
            audit.doodad_domain,
            audit.map_object_domain,
            audit.script_unit_domain,
            audit.dead_state,
            audit.random_variant,
            audit.variant_out_of_range,
            audit.model_load_failed,
            if scene.scene_camera().is_some_and(|(_, c)| c) {
                "CAMS0"
            } else if scene.scene_camera().is_some() {
                "fallback"
            } else {
                "none"
            },
        );
        Some(scene)
    });

    // 3.5 脚本引导·装载核期（2026-11-17 断口消除刀；2026-12-04 E-0330 G12；
    //     2026-12-09 HEROMISC-W 供给文本随站读取）：有效覆盖序三文件单元→编译→
    //     车道安装→AI 供给器安装→config（E-0211 J3：FUN_6f1e99f0 config 站=
    //     装载核调用点 0x6f1c61fb——先于世界启动编排）。失败/非完成=结构化失败
    //     （EXIT_SCRIPT），不进世界启动。
    let bootstrap_outputs = match script_bootstrap_stage(&mut driver, &root, &map) {
        Ok(outputs) => outputs,
        Err(code) => return code,
    };
    let ai_audits = bootstrap_outputs.ai_audits;
    let hero_misc = bootstrap_outputs.hero_misc;

    // 3.6 JASS 会话门生效值（E-0211 J3 站序：装载核三文件单元＋config 先于世界
    //     启动编排第 11 段 FUN_6f7e3200——门的有效输入=脚本车道装成；上方
    //     JASS-GATE 行=会话 war3map.j 字节快照的先读诊断面。菜单 Play 最小装载
    //     策略下两源分离：快照 no-source 而车道已由 bootstrap 的 scripts\ 回落
    //     链装成）。诊断注入位一票关门；与快照不一致时显式落行，不静默改门。
    let lane_installed = driver.chain().script_lane_installed();
    let (jass_ok, jass_state) =
        jass_gate_effective(session_gate, lane_installed, args.jass_gate_closed);
    driver.host_mut().jass_gate = jass_ok;
    if (jass_ok, jass_state) != session_gate {
        println!(
            "JASS-GATE-EFFECTIVE state={jass_state} ok={jass_ok} lane={lane_installed} session={} (FUN_6f7e3200 gate follows load-core script lane; E-0211 J3 station order)",
            session_gate.1
        );
    }

    // 4. 世界启动编排（E-0231 事实A 十三段；JassSession 短路=JASS 失败面）。
    match driver.act(|chain, host| chain.begin_world(host, true, 0, 0)) {
        Ok(()) => println!("WORLD-STARTED rate_tier={}", args.rate_tier),
        Err(EntryStartError::Failed(WorldStartFailure::JassSession)) => {
            println!(
                "JASS-FAILED stage=begin_world detail=FUN_6f7e3200-return-0 gate={jass_state}"
            );
            return EXIT_JASS;
        }
        Err(e) => {
            println!("WORLD-ENTRY-FAILED kind={e:?}");
            return EXIT_WORLD;
        }
    }

    // 4.2 英雄常量供给安装（世界启动挂载站，HEROMISC-W 2026-12-09）：挂载链
    //     FUN_6f68b6d0→FUN_6f02a5a0（开生效安装档→FUN_6f022420 域填充=
    //     war3mapMisc.txt→FUN_6f02adb0 XP 表构建，E-0337-EV2 ②＋E-0308 Q2）
    //     ∈[begin_world, main] 已证窗口（E-0229 doo 覆盖序节）；常量与 XP 表
    //     由同一份输入生成并一起安装（TickExecCore::install_hero_misc——既有
    //     DomainTables 原位保留）。
    let constants = war3::world_runtime::hero::xp::MiscGameHeroConstants::parse_misc_text(
        hero_misc.base.as_deref().unwrap_or(""),
        hero_misc.map_override.as_deref(),
    );
    match driver.act(|chain, _| chain.install_hero_misc_constants(constants)) {
        Some(tables) => println!(
            "HERO-MISC installed base={} override={} max_hero_level={} max_unit_level={} need[0]={} grant_hero[0]={} grant_normal[0]={} (world-start mount station, [begin_world, main] proven window)",
            hero_misc.base_source.unwrap_or("default"),
            if hero_misc.map_override.is_some() {
                "present"
            } else {
                "absent"
            },
            tables.max_hero_level,
            tables.max_unit_level,
            tables.need_hero_xp.first().copied().unwrap_or(0),
            tables.grant_hero_xp.first().copied().unwrap_or(0),
            tables.grant_normal_xp.first().copied().unwrap_or(0),
        ),
        None => {
            println!("HERO-MISC-LANE-MISSING (world-start mount requires script lane)");
            return EXIT_SCRIPT;
        }
    }

    // 4.5 main@世界启动期（E-0211 J3：FUN_6f1ef710 唯一 caller=FUN_6f1c7fe0
    //     世界启动编排本体，e0063 调用点 0x28505b——begin_world 成功后、开跑
    //     站/帧循环前）。非完成=结构化受阻（不假开局：不开跑站、不进帧循环、
    //     退出码 8）。完成码==1（引擎 EAX==1 判定同源）。
    let main_outcome = driver
        .act(|chain, _| script_bootstrap::run_main_at_world_start(chain))
        .expect("装载核期引导成功后车道必在场");
    match main_outcome {
        script_bootstrap::MainOutcome::Completed { .. } => {
            println!("SCRIPT-MAIN ok code=1 (world-start station)");
            for a in ai_audits.snapshot() {
                println!(
                    "SCRIPT-AI-UNIT script={} common={}:{} common_ai={}:{} third={}:{} words={} symbols={} notes={}",
                    a.requested_script,
                    a.common_j.source,
                    a.common_j.bytes,
                    a.common_ai.source,
                    a.common_ai.bytes,
                    a.script.source,
                    a.script.bytes,
                    a.words,
                    a.symbols,
                    a.unsupported,
                );
            }
            if let Some(exec) = driver.chain_mut().script_exec_mut() {
                let ai_notes = exec.ai_drive.notes().len();
                let ai_started = exec
                    .core
                    .ai()
                    .players
                    .values()
                    .filter(|p| p.script_compiled)
                    .count();
                if ai_started > 0 || ai_notes > 0 {
                    println!("SCRIPT-AI-DRIVE players={ai_started} notes={ai_notes}");
                }
            }
        }
        script_bootstrap::MainOutcome::Blocked { detail } => {
            println!("SCRIPT-MAIN-BLOCKED detail={detail} (no fake start; gate/frames skipped)");
            return EXIT_SCRIPT;
        }
    }

    // 5. 开跑站链（--open-gate 显式注入：F3 三站 NONE→JOINED→STATE_3→PLAYING；
    //    触发源未证=E-0231 新沿留——war3_game 同纪律）+ 缓冲种子。
    if args.open_gate {
        let desc = [0u32; DESCRIPTOR_DWORDS];
        let ok = driver.act(|chain, host| {
            chain
                .net_join(host, 0, 1, true, &desc, 1, 7)
                .is_ok_and(|_| {
                    chain
                        .net_event_state3(host, 0, 1)
                        .is_ok_and(|_| chain.net_event_playing(host, 0, 1).is_ok())
                })
        });
        if !ok {
            println!("GATE-FAILED station=f3-chain");
            return EXIT_WORLD;
        }
        driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = args.buffer;
        println!(
            "GATE-OPENED state={}",
            war3::netsession::state_name(driver.chain().world().session_gate_state())
        );
    } else {
        println!(
            "GATE-CLOSED reason=no-open-gate (trigger source unproven; explicit injection discipline)"
        );
    }

    // 6. 帧循环（入口显式时间戳→FrameInput；模式分派）。
    if args.headless {
        run_headless(
            driver,
            hud,
            geoset_face,
            overlay_face,
            splat_face,
            world_scene,
            &args,
            input_schedule,
            gate,
            started,
        )
    } else {
        run_windowed(
            driver,
            hud,
            geoset_face,
            overlay_face,
            splat_face,
            world_scene,
            &args,
            gate,
            mode_prefs,
            started,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn jass_gate_maps_script_face_and_injection() {
        use war3::script_runtime::ScriptRuntime;
        // from_map_script_bytes 返回 ScriptSource（会话侧 adopt 同面）。
        let scanned = ScriptRuntime::from_map_script_bytes(b"globals\nendglobals\n");
        assert!(matches!(scanned, ScriptSource::Scanned(_)));
        assert_eq!(
            jass_gate_from_source(Some(&scanned), false),
            (true, "scanned")
        );
        let not_utf8 = ScriptRuntime::from_map_script_bytes(&[0xff, 0xfe, 0x00]);
        assert_eq!(
            jass_gate_from_source(Some(&not_utf8), false),
            (false, "not-utf8")
        );
        assert_eq!(jass_gate_from_source(None, false), (false, "no-source"));
        // 诊断注入位一票关门。
        assert_eq!(
            jass_gate_from_source(Some(&scanned), true),
            (false, "injected-closed")
        );
    }

    #[test]
    fn jass_gate_effective_follows_lane_then_session() {
        // 会话快照开（--map 默认政策读 war3map.j）→沿快照，与车道读数无关。
        assert_eq!(
            jass_gate_effective((true, "scanned"), true, false),
            (true, "scanned")
        );
        assert_eq!(
            jass_gate_effective((true, "scanned"), false, false),
            (true, "scanned")
        );
        // 快照空（菜单 Play 最小装载策略不读 war3map.j）而车道已由 bootstrap
        // 装成→生效门开：FUN_6f7e3200 站序在装载核脚本单元之后（E-0211 J3）。
        assert_eq!(
            jass_gate_effective((false, "no-source"), true, false),
            (true, "lane-installed")
        );
        // 两源皆无→沿快照（不假开门）。
        assert_eq!(
            jass_gate_effective((false, "no-source"), false, false),
            (false, "no-source")
        );
        assert_eq!(
            jass_gate_effective((false, "not-utf8"), false, false),
            (false, "not-utf8")
        );
        // 诊断注入位一票关门（快照开/车道在场亦关）。
        assert_eq!(
            jass_gate_effective((true, "scanned"), true, true),
            (false, "injected-closed")
        );
        assert_eq!(
            jass_gate_effective((false, "no-source"), true, true),
            (false, "injected-closed")
        );
    }

    #[test]
    fn install_root_check_flags_missing_corpus() {
        let tmp = std::env::temp_dir().join("game_client_empty_root_check");
        std::fs::create_dir_all(&tmp).expect("建临时目录");
        assert!(
            install_root_missing(&tmp).is_some(),
            "空目录应报缺件（Game.dll/MPQ）"
        );
        let absent = std::env::temp_dir().join("game_client_no_such_root");
        let _ = std::fs::remove_dir_all(&absent);
        assert!(install_root_missing(&absent).is_some());
    }

    #[test]
    fn exit_code_table_is_structured() {
        // 码位互异且序=USAGE 登记序（结构化失败面回归锚）。
        let codes = [
            EXIT_OK,
            EXIT_USAGE,
            EXIT_INSTALL_ROOT,
            EXIT_MAP,
            EXIT_GPU,
            EXIT_JASS,
            EXIT_WORLD,
        ];
        for (i, a) in codes.iter().enumerate() {
            assert!(!codes[..i].contains(a), "退出码撞位：{a}");
        }
        assert!(USAGE.contains("Exit codes"));
    }
}
