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
//! **在窗菜单相位＝单事件循环相位壳**（DOTA-START-W 2026-12-12，菜单台账
//! R202）：winit 0.30 每进程仅允许一个 `EventLoop`——经菜单交接进世界的在窗
//! 链路由 `phase.rs` 在同一循环上承载「菜单相位 → 装载屏停留 → 世界窗口相位」
//! （复用菜单窗口句柄）；世界装配段=`world_build.rs::launch_world`（无头／
//! `--map` 直进窗口／经菜单托管三条入口共用）。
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
//! - 开跑站（F3 三站）触发源已闭合=记录流 0x1c GameReady（类键 0x4009007f）
//!   〔E-0231 沿留闭环〕——不自动注入，`--open-gate` 显式请求才走（war3_game
//!   同纪律）；信用/缓冲/速度档=显式输入（事实H/I，
//!   单机供给路未证——`--credit`/`--buffer`=war3_game 同形诊断供给）。
//! - 真机开窗验证归 TR-HARNESS/他机（E-0131 口径）；无头自动化面=本文件
//!   结构化行+`tests/game_client_entry.rs` 子进程断言。

use std::path::{Path, PathBuf};
use std::time::Instant;

use war3::devchain::backend::ModePrefs;
use war3::frame_driver::FrameDriver;
use war3::game_hud::session_hud;
use war3::glue::evtrt::ActivateGate;
use war3::loader::installroot::ARCHIVE_OPEN_TABLE;
use war3::script_runtime::script_bootstrap;
use war3::script_runtime::ScriptSource;

use self::cli::{parse_args, parse_input_script, Args};
use self::client_host::ClientHost;
use self::headless::run_headless;
use self::phase::{run_windowed_menu, run_windowed_world};
use self::world_build::{launch_world, WorldLaunch};

mod cli;
mod client_host;
mod cmd_prices;
mod cmd_sale;
mod cmd_tooltip;
mod command_card;
mod frame_run;
mod game_camera;
mod headless;
mod local_match;
mod match_menu;
mod minimap_content;
mod phase;
mod terrain;
mod windowed;
mod world_build;
#[cfg(test)]
mod top_hud_tests;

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
    formal_local_match: bool,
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
    let map_pathing_bytes = if formal_local_match {
        store.read_map_file(b"war3map.wpm")
    } else {
        None
    };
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
        map_pathing_bytes,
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

/// 菜单相位配置（`war3::menuflow::MenuConfig`；在窗托管支与无头支同一构造）。
fn menu_config(args: &Args) -> war3::menuflow::MenuConfig {
    war3::menuflow::MenuConfig {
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
    }
}

/// 菜单 Play 交接的地图路径按安装根解析（相位边界一次；E-0229 面2⑧＋E-0048
/// 路径域：引擎侧对请求 `+0x14` 路径按安装根解析，产品=相对路径按
/// `--datadir` 接绝对——`LoadSession` 存在门=进程 CWD 语义，组合根解析）。
/// 返回显示串并写回交接体。
fn resolve_handoff(root: &Path, handoff: &mut war3::menuflow::PlayHandoff) -> String {
    let resolved = if handoff.request.map_path.is_absolute() {
        handoff.request.map_path.clone()
    } else {
        root.join(&handoff.request.map_path)
    };
    let map = resolved.display().to_string();
    // Resolve the install-relative menu request once at the phase
    // boundary before handing it to the world loader.
    handoff.request.map_path = resolved;
    map
}

/// `MENU-PLAY-HANDOFF` 结构化行（在窗托管支与无头支同一输出面）。
fn print_menu_play_handoff(map: &str, handoff: &war3::menuflow::PlayHandoff) {
    println!(
        "MENU-PLAY-HANDOFF map={map} flags={:#x} adv_flags={:#x} origin=menu-play (启动体尾 FUN_6f1c5bb0 世界启动面；请求路径按安装根解析=组合根承载，E-0229 面2⑧+E-0048 路径域)",
        handoff.request.flags, handoff.adv_flags
    );
}

/// 无头菜单相位（`--headless`∧`--map` 缺席：脚本键面喂入；装配与运行=
/// `menuflow` 单一源，不建事件循环）。返回交接载荷或进程退出码。
fn run_headless_menu(args: &Args) -> Result<war3::menuflow::PlayHandoff, i32> {
    println!("MENU-MODE phase=menu (boot→Title→MainMenu；--map 缺席=菜单相位，原版启动链同序)");
    print_ignored_args(args);
    // 输入脚本 fail-fast 解析（文法与世界相位共用单文法）。
    let schedule = match args.input_script.as_deref().map(parse_input_script) {
        None => None,
        Some(Ok(s)) => Some(s),
        Some(Err(why)) => {
            eprintln!("ARG-ERROR: --input-script {why}");
            return Err(EXIT_USAGE);
        }
    };
    let cfg = menu_config(args);
    match war3::menuflow::run_with_play_handoff(cfg, schedule.as_ref()) {
        war3::menuflow::MenuExit::Code(code) => Err(code),
        war3::menuflow::MenuExit::Play(handoff) => Ok(handoff),
    }
}

/// 世界帧循环入口（世界装配成功后）：无头＝固定节拍 driver；窗口化＝独占
/// 事件循环支（`--map` 直进——经在窗菜单相位交接的链路不走此处，见 `phase.rs`）。
fn enter_frame_loop(launch: WorldLaunch, args: Args, root: PathBuf, started: Instant) -> i32 {
    if args.headless {
        let WorldLaunch {
            hud_cache,
            driver,
            hud,
            geoset_face,
            overlay_face,
            splat_face,
            water_face,
            world_scene,
            gate,
            mode_prefs: _,
            input_schedule,
            // HUD 地图 Misc 两源＝窗口化站面 Env 消费域（HUD-EMIT-W3
            // R350）；无头支站面 Env 未接线（absent() 缺省如实）＝不消费。
            hud_misc: _,
            // 行选择子安装档探测值（R355）＝窗口化站面/tip 构建输入
            // 消费域；无头支显式 0 维持（absent() 缺省如实）＝不消费。
            hud_row_selector: _,
            // 命令卡价格/库存/提示语料（DOTA-CMDBAR-INTERACT-W）＝窗口化
            // 命令卡 hover/tooltip/热键消费域；无头支不消费。
            cmd_data: _,
            local_loading,
        } = launch;
        run_headless(
            driver,
            hud,
            hud_cache,
            geoset_face,
            overlay_face,
            splat_face,
            water_face,
            world_scene,
            &args,
            input_schedule,
            local_loading,
            gate,
            started,
        )
    } else {
        run_windowed_world(launch, args, root, started)
    }
}

fn real_main() -> i32 {
    let started = Instant::now();
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };
    // 安装根先行（菜单 Play 交接的路径解析承载位：引擎侧 Ordinal_289/Storm
    // 对请求 `+0x14` 路径按安装根解析〔E-0048 路径域〕；产品=相对路径按
    // --datadir 接绝对——LoadSession 存在门=进程 CWD 语义，组合根解析）。
    let root: PathBuf = match &args.datadir {
        Some(p) => PathBuf::from(p),
        None => exe_dir(),
    };
    // 相位分派（2026-11-16 菜单相位追加；2026-11-18 起实现体=war3::menuflow
    // 统一模块——与 menu_preview 交付 exe 同一源）：`--map` 缺席=菜单相位；
    // Play 请求在案=移交世界相位（E-0229 面2⑧：启动体尾 FUN_6f1c5bb0 世界
    // 启动面——一次 Play 恰一次装载请求，经 LoadSession::from_play_request
    // 消费）。世界装配=`world_build::launch_world`（三条入口共用）。
    //
    // 在窗菜单相位（DOTA-START-W 2026-12-12，菜单台账 R202）＝`phase.rs` 的
    // 单事件循环相位壳：winit 0.30 每进程仅允许一个 `EventLoop`，菜单相位与
    // 世界窗口相位须共用同一循环（此前两相位各建循环⇒世界相位
    // `RecreationAttempt`⇒退出码 5，经菜单进游戏的在窗链路从未跑通）。
    match args.map.clone() {
        // 保留显式路径，安装内相对路径按 datadir 解析。
        Some(map) => {
            let path = Path::new(&map);
            let map = if path.is_relative() && !path.is_file() && root.join(path).is_file() {
                root.join(path).display().to_string()
            } else {
                map
            };
            if !args.headless {
                return phase::run_windowed_loadfile(args, root, map, started);
            }
            match launch_world(&args, &root, &map, None, false) {
                Ok(launch) => enter_frame_loop(launch, args, root, started),
                Err(code) => code,
            }
        }
        None if !args.headless => run_windowed_menu(args, root, started),
        None => {
            let mut handoff = match run_headless_menu(&args) {
                Ok(handoff) => handoff,
                Err(code) => return code,
            };
            let map = resolve_handoff(&root, &mut handoff);
            print_menu_play_handoff(&map, &handoff);
            match launch_world(&args, &root, &map, Some(handoff), false) {
                Ok(launch) => enter_frame_loop(launch, args, root, started),
                Err(code) => code,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::cli::USAGE;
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
