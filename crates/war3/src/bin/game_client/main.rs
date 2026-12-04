//! game_client——正式 game 入口 bin（2026-11-16；`frame_driver` × render 呈现面
//! 的**组合根**——frame_driver 档头预告「与 runtime_host::GameHost 的组合根归
//! 后续装配窗，本模块不复制 HUD 真接口」，本入口即该装配+render 侧正式窗口。
//! 工程装配面，非行为证据产出——AGENTS：纯工程面不伪造行为证据，装配序全部
//! 消费已登记证据与已落码产品面，零新取证零新 E-ID；
//! 台账=.zcode/plans/plan-game-client-20261116.md）。
//!
//! # 菜单相位（2026-11-16 P1 启动链/主菜单纵向窗追加）
//!
//! `--map` 缺席 → **菜单相位**（`mod menu`；boot 直达 MainMenu→
//! SinglePlayer/Options 纵向——第 50 轮 A4 运行期实证消费〔boot 不经 Title
//! 键盘门；Title/E-0126⑩ 建模沿留〕——消费 `glue::screenmgr`/`glue::evtrt`
//! 运行期+E-0029×E-0129 音频过渡+menu_preview 同源装配，证据契约见 menu.rs
//! 档头）。`--map` 在场 → 对局相位（下文世界入口链，行为不变）。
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

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use war3::assetflow::{decode_blp_bytes, AssetFlow};
use war3::devchain::backend::{fullscreen_select, nearest_mode, ModePrefs, ModeRecord};
use war3::entity_store::DooFamilyBands;
use war3::frame_driver::{FrameDriver, FrameInput};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_input::queue::BusLedgerRow;
use war3::game_input::winit_host::WinitInputHost;
use war3::game_input::{
    host_close, host_focus, host_mouse_button, host_mouse_move, host_wheel, winit_key,
    HostMouseButton, NormalizedInput, WinitKeyInput,
};
use war3::game_session::{CommandResult, LoadPolicy, LoadSession, SessionCommand, StartOutcome};
use war3::glue::evtrt::ActivateGate;
use war3::loader::installroot::ARCHIVE_OPEN_TABLE;
use war3::netcmd::SendGateReadings;
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::prefs::RuntimePreferences;
use war3::render::entity_model_source::{DestructableModelTable, DoodadModelTable, UnitModelTable};
use war3::render::frame3d::WorldModels;
use war3::render::game_frame::TerrainFace;
use war3::render::terrain_art::TerrainTextureAssembly;
use war3::render::terrain_cliff_band::{
    build_cliff_band_observed, entry_geom_lines, geom_text, geom_text_from, CliffBandCtx, GeomStage,
};
use war3::render::terrain_cliff_draw::{
    cliff_face_plan, plan_counts, plan_text, shadow_projection_plan, CliffDrawOp, DrawPass,
    AUDIT_SKIRT, AUDIT_WIRE,
};
use war3::render::terrain_cliff_glstate::{
    alpha_ref, effective_text, fallback_class, projection_effective, PROJECTION_BLEND_MODE,
    PROJECTION_RECORD, PROJECTION_UNIT_MODE,
};
use war3::render::terrain_cliff_model::assemble;
use war3::render::terrain_cliff_shadow::{
    block_origin_from_records, dispatch_bit0, Bit0Inputs, Bit0Outcome, ReplaceUpload,
    AUDIT_REPLACE_UPLOAD,
};
use war3::render::terrain_cliff_types::CliffTypesTable;
use war3::render::terrain_geoset::{
    block_grid, build_terrain_geoset, GeosetBlendPlan, GeosetBuildInput, GeosetRasterView,
    GroundTileRow, TerrainGeoset,
};
use war3::render::terrain_geoset_gpu::{GeosetSampler, TerrainGeosetGpu};
use war3::render::terrain_geoset_source::{corner_grid_from_w3e, tile_table_ids};
use war3::render::terrain_model_load::load_terrain_models;
use war3::render::terrain_normal::{full_z_pass, CornerRecordLoad};
/// 层号上限（ctx+0x988 写方不在档=声明入参；w43①——三图域内 cap≥图内
/// 最大层不敏感，探针 e0300-band2-consume-probe 钉值）。
const LAYER_CAP_DECLARED: u8 = 15;
use war3::render::terrain_mesh::TileLayout;
use war3::render::terrain_overlay::{OverlayFace, TerrainOverlayGpu};
use war3::render::wgpu;
use war3::render::world_scene::{build_world_models_gpu, WorldModelsGpu, WorldScene};
use war3::render::{
    derive_present_mode, derive_surface_config, read_display_truth, rgba8_payload,
    select_adapter_index, upload_rgba8_mips, DrawList, Frame3d, ModelSlot, RenderFrame,
    TerrainLayer, CLEAR_COLOR, WINDOW_TITLE,
};
use war3::script_runtime::ScriptSource;
use war3::tick_runtime::{HudRefreshCause, WorldTickHost};
use war3::world_entry::{ChainPhase, EntryStartError, WorldEntryChain};
use war3::world_events::ConsumerStatus;
use war3::worldclock::ClockEvent;
use war3::worldstart::{WorldStartFailure, WorldStartHost};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowAttributes};

mod script_bootstrap;

mod session_hud;

use session_hud::{HudSessionLink, ResourceProjection};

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

const USAGE: &str = "\
game-client -- war3rs formal game entry (menu phase | map/world composition root;
NOT playable)

Usage: game_client [options]              (menu phase: boot->MainMenu direct)
       game_client [options] --map <path> (map phase: world entry chain)

Menu phase (--map absent): glue menu chain over screenmgr/evtrt runtimes with
  audio transitions (E-0008/E-0126/E-0114/E-0120/E-0121/E-0122/E-0094 family/
  E-0029xE-0129); FIRST_BATCH screens [0,2,3,4] assembled; evidence contract
  in menu.rs header.

Options:
  --map <p>          map path (LoadSession single source; ABSENT = menu phase)
  --datadir <p>      install root (default: exe directory, E-0218 R1)
  --windowed         windowed mode: winit event loop + wgpu surface present
                     (default)
  --headless         headless mode: fixed-frame run, no window/surface
                     (menu phase: scripted key feed only, no GPU);
                     map phase present = one offscreen WARP render at the end
  --frames <n>       frame budget (default 120; 0 = unlimited)
  --ms <n>           run-time budget in milliseconds (default 10000;
                     0 = unlimited)
  --slots <n>        world slot count (default 0 = session player count;
                     table length unproven = caller-supplied, E-0231 fact F)
  --local-slot <n>   local slot [env+0x610] (default 1; two-reading tension
                     unproven, E-0231 open-8)
  --rate-tier <n>    world_start rate tier param 0..=2 (default 0;
                     war3_game precedent; E-0231 fact I)
  --credit <n>       command-buffer credit grants of 25ms each, finite
                     (default 10000; standalone supply path unproven per
                     E-0231 fact H — diagnostic supply, war3_game same form)
  --buffer <ms>      seed [slot0+0x284] after --open-gate (default 25)
  --open-gate        explicitly inject F3 stations NONE->JOINED->STATE_3->
                     PLAYING (trigger source unproven, E-0231; explicit
                     injection discipline, same as war3_game)
  --jass-gate <s>    open | closed (default open). closed = diagnostic
                     injection of FUN_6f7e3200 JASS session returning 0.
  --input-script <s> headless input schedule '@<frame>:token;...' tokens:
                     key:<vkhex>:<down|repeat|up> | mouse:<l|r|m|x1|x2>:
                     <down|up>:<x>:<y> | move:<x>:<y> | wheel:<x>:<delta>
                     | focus:<gain|lose> | close (E-0174 D7 host-domain
                     constructors; unproven families -> structured notes)
  --activate-gate <s> blocked | open (default blocked; no glue focus face in
                     this entry — flags 0x40 reading per E-0094-4; open =
                     explicit diagnostic injection, --open-gate discipline)
  --fullscreen       fullscreen switch (E-0139 switch 7; base = Gfx
                     Fullscreen registry default 1, live read gated on
                     E-0036 hive/prefix)
  --window           windowed switch (E-0139 switch 8; overrides base;
                     window creation = CW_USEDEFAULT x4, E-0012)
  --timer-clock ts   script lane timer-domain readings: gate=open and the
                     [timer+0x48] refresh source = frame ts arithmetic
                     seconds (supply policy declared; [game+0x48] writer
                     unproven = E-0231 open-8; war3_game same form; NOT an
                     engine-semantics claim)
  --prefs-store <s>  registry | memory (default registry). Preference
                     persistence backend for the menu phase (memory =
                     test harness: no real-registry side effects)
  -h | --help        this help

Exit codes: 0 ok/exit; 2 usage; 3 install-root; 4 map/load; 5 gpu; 6 jass;
7 world-entry/stations/frame-anomaly; 8 script bootstrap/lane (three-file
unit, compile, config@load-core, main@world-start non-completion = blocked,
no fake start)
";

fn main() {
    std::process::exit(real_main());
}

// ---------------------------------------------------------------------------
// 参数面
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct Args {
    map: Option<String>,
    datadir: Option<String>,
    headless: bool,
    max_frames: Option<u64>,
    max_ms: Option<u64>,
    slots: usize,
    local_slot: i32,
    rate_tier: u32,
    credit: u32,
    buffer: i32,
    open_gate: bool,
    jass_gate_closed: bool,
    input_script: Option<String>,
    activate_gate_open: bool,
    sw_fullscreen: bool,
    sw_window: bool,
    timer_clock: bool,
    /// 偏好持久化后端（memory=测试承载门；缺省 registry=原版行为）。
    prefs_store_memory: bool,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            map: None,
            datadir: None,
            headless: false,
            max_frames: Some(120),
            max_ms: Some(10_000),
            slots: 0,
            local_slot: 1,
            rate_tier: 0,
            credit: 10_000,
            buffer: 25,
            open_gate: false,
            jass_gate_closed: false,
            input_script: None,
            activate_gate_open: false,
            sw_fullscreen: false,
            sw_window: false,
            timer_clock: false,
            prefs_store_memory: false,
        }
    }
}

fn parse_args_from(argv: Vec<String>) -> Result<Args, i32> {
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Err(EXIT_USAGE);
    }
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--map" => match value() {
                Some(v) if !v.trim().is_empty() => args.map = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --map needs a non-empty path\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--datadir" => match value() {
                Some(v) if !v.trim().is_empty() => args.datadir = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --datadir needs a non-empty path\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--windowed" => args.headless = false,
            "--headless" => args.headless = true,
            "--frames" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_frames = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --frames needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--ms" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_ms = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --ms needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--slots" => match value().and_then(|v| v.parse::<usize>().ok()) {
                Some(n) => args.slots = n,
                None => {
                    eprintln!("ARG-ERROR: --slots needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--local-slot" => match value().and_then(|v| v.parse::<i32>().ok()) {
                Some(n) => args.local_slot = n,
                None => {
                    eprintln!("ARG-ERROR: --local-slot needs an integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--rate-tier" => match value().and_then(|v| v.parse::<u32>().ok()) {
                Some(n) if n <= 2 => args.rate_tier = n,
                _ => {
                    eprintln!("ARG-ERROR: --rate-tier needs an integer 0..=2\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--credit" => match value().and_then(|v| v.parse::<u32>().ok()) {
                Some(n) => args.credit = n,
                None => {
                    eprintln!("ARG-ERROR: --credit needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--buffer" => match value().and_then(|v| v.parse::<i32>().ok()) {
                Some(n) if n >= 0 => args.buffer = n,
                _ => {
                    eprintln!("ARG-ERROR: --buffer needs ms >= 0\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--open-gate" => args.open_gate = true,
            "--jass-gate" => match value().as_deref() {
                Some("open") => args.jass_gate_closed = false,
                Some("closed") => args.jass_gate_closed = true,
                _ => {
                    eprintln!("ARG-ERROR: --jass-gate needs open|closed\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--input-script" => match value() {
                Some(v) if !v.trim().is_empty() => args.input_script = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --input-script needs a non-empty schedule\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--activate-gate" => match value().as_deref() {
                Some("blocked") => args.activate_gate_open = false,
                Some("open") => args.activate_gate_open = true,
                _ => {
                    eprintln!("ARG-ERROR: --activate-gate needs blocked|open\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--fullscreen" => args.sw_fullscreen = true,
            "--window" => args.sw_window = true,
            "--prefs-store" => match value().as_deref() {
                Some("registry") => args.prefs_store_memory = false,
                Some("memory") => args.prefs_store_memory = true,
                _ => {
                    eprintln!(
                        "ARG-ERROR: --prefs-store needs registry|memory

{USAGE}"
                    );
                    return Err(EXIT_USAGE);
                }
            },
            "--timer-clock" => match value().as_deref() {
                Some("ts") => args.timer_clock = true,
                other => {
                    eprintln!("ARG-ERROR: --timer-clock only supports ts (single supply policy): {other:?}\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            other => {
                eprintln!("ARG-ERROR: unknown argument {other:?}\n\n{USAGE}");
                return Err(EXIT_USAGE);
            }
        }
        i += 1;
    }
    // `--map` 缺席=菜单相位（boot 直达 MainMenu——A4 运行期实证，第 50 轮）；
    // 在场=对局相位（世界入口链）。两相位用法见 USAGE。
    Ok(args)
}

fn parse_args() -> Result<Args, i32> {
    parse_args_from(std::env::args().skip(1).collect())
}

// ---------------------------------------------------------------------------
// 时间戳生成（入口显式生成→FrameInput；链内零墙钟）
// ---------------------------------------------------------------------------

/// 帧序×步长 → 时间戳（饱和到 i32 上限；无头算术序列=frame_driver
/// `fixed_cadence` 同式，逐帧生成免无界预算预分配）。
fn ts_of(frame: u64, step_ms: i32) -> i32 {
    let v = frame as i128 * i128::from(step_ms);
    v.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

/// 窗口化墙钟生成器（会话起点起算毫秒；入口侧显式生成——无头侧=入口算术
/// 序列，两路均由本入口供给 `FrameInput::ts_ms`）。
#[derive(Debug, Clone)]
struct WallCadence {
    start: Instant,
    next_frame: u64,
}

impl WallCadence {
    fn new() -> Self {
        WallCadence {
            start: Instant::now(),
            next_frame: 0,
        }
    }

    fn next_ts(&mut self) -> i32 {
        self.next_frame += 1;
        (self.start.elapsed().as_millis() as i64).min(i32::MAX as i64) as i32
    }
}

// ---------------------------------------------------------------------------
// 输入脚本（headless 显式输入面；E-0174 D7 宿主域构造器单一源；P1 客户端
// 窗口输入面 2026-11-16）
// ---------------------------------------------------------------------------

/// `'@<frame>:token;...'` → 帧号→归一化输入序列（origin=Host 注入面）。
/// token 文法见 USAGE；坏 token=Err(原文)（ARG-ERROR 面）。
fn parse_input_script(script: &str) -> Result<BTreeMap<u64, Vec<NormalizedInput>>, String> {
    let mut schedule: BTreeMap<u64, Vec<NormalizedInput>> = BTreeMap::new();
    for token in script.split(';').map(str::trim).filter(|t| !t.is_empty()) {
        let (frame_str, body) = match token.split_once(':') {
            Some((f, rest)) if f.starts_with('@') => (f.trim_start_matches('@'), rest),
            // 无帧前缀=帧 0。
            _ => ("0", token),
        };
        let frame: u64 = frame_str
            .parse()
            .map_err(|_| format!("bad-frame {token:?}"))?;
        let parts: Vec<&str> = body.split(':').collect();
        let norm = match parts.as_slice() {
            ["key", vk, phase] => {
                let vk = u32::from_str_radix(vk.trim_start_matches("0x"), 16)
                    .map_err(|_| format!("bad-vk {token:?}"))?;
                let (pressed, repeat) = match *phase {
                    "down" => (true, false),
                    "repeat" => (true, true),
                    "up" => (false, false),
                    _ => return Err(format!("bad-key-phase {token:?}")),
                };
                winit_key(WinitKeyInput {
                    vk,
                    repeat,
                    pressed,
                })
            }
            ["mouse", button, phase, x, y] => {
                let button = match *button {
                    "l" => HostMouseButton::Left,
                    "r" => HostMouseButton::Right,
                    "m" => HostMouseButton::Middle,
                    "x1" => HostMouseButton::X1,
                    "x2" => HostMouseButton::X2,
                    _ => return Err(format!("bad-mouse-button {token:?}")),
                };
                let pressed = match *phase {
                    "down" => true,
                    "up" => false,
                    _ => return Err(format!("bad-mouse-phase {token:?}")),
                };
                let x: i32 = x.parse().map_err(|_| format!("bad-x {token:?}"))?;
                let y: i32 = y.parse().map_err(|_| format!("bad-y {token:?}"))?;
                host_mouse_button(button, pressed, x, y)
            }
            ["move", x, y] => {
                let x: i32 = x.parse().map_err(|_| format!("bad-x {token:?}"))?;
                let y: i32 = y.parse().map_err(|_| format!("bad-y {token:?}"))?;
                host_mouse_move(x, y)
            }
            ["wheel", x, delta] => {
                let x: i32 = x.parse().map_err(|_| format!("bad-x {token:?}"))?;
                let delta: i32 = delta.parse().map_err(|_| format!("bad-delta {token:?}"))?;
                host_wheel(x, delta)
            }
            ["focus", dir] => {
                let active = match *dir {
                    "gain" => true,
                    "lose" => false,
                    _ => return Err(format!("bad-focus {token:?}")),
                };
                // 焦点对=两条归一化（WM_ACTIVATE+WM_ACTIVATEAPP 共发）。
                schedule
                    .entry(frame)
                    .or_default()
                    .extend(host_focus(active));
                continue;
            }
            ["close"] => host_close(),
            _ => return Err(format!("bad-token {token:?}")),
        };
        schedule.entry(frame).or_default().push(norm);
    }
    Ok(schedule)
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
// 宿主钩实现（WorldStartHost + WorldTickHost；war3_game `BinHost` 同纪律）
// ---------------------------------------------------------------------------

/// 引擎外域读数的入口侧供给（读数显式给值+journal 落档由库承载；语义未证面
/// 不猜数值）。
#[derive(Debug, Clone)]
struct ClientHost {
    /// JASS 会话门（FUN_6f7e3200 返 0 面；缺省=会话脚本面 Scanned）。
    jass_gate: bool,
    /// 速率档实参（事实I：调用方显式给值）。
    rate_tier: u32,
    /// 命令缓冲信用余额（每步 25ms，有限——PAUSED 回充形态要求有限否则 turn
    /// 环不退，tick_runtime 档头纪律；事实H 单机供给路未证=诊断供给）。
    credit_grants: u32,
    /// GameTick 命令泵链通知计数。
    game_ticks_pumped: usize,
    /// HUD 刷新通知计数（宿主契约面审计）。
    hud_refreshes: usize,
    /// 脚本车道定时器域读数（`--timer-clock ts`）：门=开、[timer+0x48] 刷新
    /// 源=帧 ts 算术秒（供给策略声明见 USAGE/模块头；写方未证=E-0231 未决⑧
    /// ——显式输入非引擎语义断言）。缺省=trait 默认（门关=车道零步进）。
    timer_clock: bool,
    /// 族 +0x48 刷新读数当前值（帧前由入口逐帧供给）。
    now_sec: f32,
}

impl WorldStartHost for ClientHost {
    // 会话门/世界初始化/切换清扫/0x104 门/地图集门=对局上下文位形读数
    // （war3_game `BinHost` 先例；真写方证据归 E-0231 域）。
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn world_init(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        self.jass_gate
    }
    fn rate_idx_param(&mut self) -> u32 {
        self.rate_tier
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for ClientHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        // 有限信用：每步 25ms，余额尽=枯竭（缓冲断环冻结通路）。
        if self.credit_grants == 0 {
            return None;
        }
        self.credit_grants -= 1;
        Some(25)
    }
    fn command_pump(&mut self, _event: ClockEvent) {
        self.game_ticks_pumped += 1;
    }
    fn hud_refresh(&mut self, _cause: HudRefreshCause) {
        self.hud_refreshes += 1;
    }
    fn timer_gate_38(&mut self) -> bool {
        self.timer_clock
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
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

/// 装载核期引导（解析→三文件单元→编译→车道→AI 供给器→config）。逐阶段结构化输出；
/// 失败/非完成=显式失败行+EXIT_SCRIPT（不进世界启动——禁「正常退出即启动
/// 成功」）。时点=**begin_world 之前**（E-0211 J3：config@装载核 0x6f1c61fb；
/// E-0330 G12：在 config/main 运行前安装 AI 三文件编译单元供给器）。
fn script_bootstrap_stage(
    driver: &mut FrameDriver<ClientHost>,
    root: &Path,
    map_path: &str,
) -> Result<script_bootstrap::AiUnitAuditLog, i32> {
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
    Ok(ai_audits)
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
// HUD 纹理面（CPU 载荷缓存；GameHost::refresh_texture_cache 同形——表恒等
// 复用/表变全量重建/缺档 1×1 透明降级不静默）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
struct HudTextureCache {
    /// 表恒等键（DrawList.textures 路径序）。
    paths: Vec<String>,
    /// CPU 载荷（RGBA8）。
    entries: Vec<(u32, u32, Vec<u8>)>,
    /// 重建代数（epoch 单调）。
    epoch: u64,
}

impl HudTextureCache {
    /// 表恒等→复用；表变/空→全量重建+epoch+1（降级行结构化打印）。
    fn refresh(&mut self, hud: &mut HudRuntime, list: &DrawList) {
        if self.paths == list.textures && !self.entries.is_empty() {
            return;
        }
        let mut entries = Vec::with_capacity(list.textures.len());
        for path in &list.textures {
            let entry = (|| -> Option<(u32, u32, Vec<u8>)> {
                let raw = hud.read_texture_bytes(path).ok()?;
                let surface = decode_blp_bytes(&raw, 0).ok()?;
                let payload = rgba8_payload(&surface.pixels, 0).ok()?;
                Some((surface.width, surface.height, payload))
            })();
            match entry {
                Some(e) => entries.push(e),
                None => {
                    println!("TEXTURE-DEGRADED path={path} fallback=1x1-transparent");
                    entries.push((1, 1, vec![0, 0, 0, 0]));
                }
            }
        }
        self.paths = list.textures.clone();
        self.entries = entries;
        self.epoch += 1;
    }
}

// ---------------------------------------------------------------------------
// 无头 GPU 域（WARP 离屏；GameHost::ensure_gpu 同形复制——render 域确定性
// 口径；组合器=Frame3d〔帧格式 Rgba8Unorm〕）
// ---------------------------------------------------------------------------

struct OffscreenGfx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    frame3d: Frame3d,
}

fn offscreen_gfx() -> Result<OffscreenGfx, String> {
    let instance = war3::render::headless_instance();
    let adapter =
        war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("warp-adapter-unavailable: {e:?}"))?;
    let info = adapter.get_info();
    if info.device_type != wgpu::DeviceType::Cpu {
        return Err(format!("require-cpu-adapter got {info:?}"));
    }
    let (device, queue) = war3::render::pollster::block_on(
        adapter.request_device(&wgpu::DeviceDescriptor::default()),
    )
    .map_err(|e| format!("request_device: {e:?}"))?;
    let frame3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    Ok(OffscreenGfx {
        device,
        queue,
        frame3d,
    })
}

// ---------------------------------------------------------------------------
// 运行记账与收尾
// ---------------------------------------------------------------------------

/// 帧循环累计（SUMMARY 数据源）。
#[derive(Debug, Clone, Default)]
struct Tally {
    frames: u64,
    game_ticks: u32,
    last_quads: usize,
    presented: u64,
    live_violations: u32,
    exit_reason: &'static str,
}

/// 单帧驱动+Live 纪律机械审计（FrameReport::session_phase 恒 WaitWorld）。
fn push_frame_audited(driver: &mut FrameDriver<ClientHost>, input: FrameInput, tally: &mut Tally) {
    let report = driver.push_frame(input);
    if report.session_phase != war3::glue::ingame::Phase::WaitWorld {
        println!(
            "LIVE-DISCIPLINE-VIOLATION frame={} session_phase={:?}",
            report.frame, report.session_phase
        );
        tally.live_violations += 1;
    }
    if let Some(drive) = &report.drive {
        tally.game_ticks += drive.cause.game_ticks;
    }
    tally.frames += 1;
}

/// 退出链+PLAYABILITY+SUMMARY（双模式共用尾段；码 0/7）。
fn finish_run(
    driver: &mut FrameDriver<ClientHost>,
    hud: &mut HudRuntime,
    tally: &Tally,
    adapter: &str,
    started: Instant,
    local_slot: i32,
) -> i32 {
    match driver
        .chain_mut()
        .session_mut()
        .submit(SessionCommand::ExitToMenu)
    {
        CommandResult::Exited(phases) => {
            println!(
                "EXITED phases={} chain_phase={:?}",
                phases.len(),
                driver.chain().chain_phase()
            );
        }
        other => {
            println!("EXIT-UNEXPECTED result={other:?}");
            return EXIT_WORLD;
        }
    }
    let audit = driver.chain().playability();
    let pending = audit
        .game_tick_consumers
        .iter()
        .filter(|e| e.status == ConsumerStatus::Pending)
        .count();
    let unsupported = audit
        .game_tick_consumers
        .iter()
        .filter(|e| e.status == ConsumerStatus::Unsupported)
        .count();
    let closed = audit
        .game_tick_consumers
        .iter()
        .filter(|e| e.status == ConsumerStatus::Closed)
        .count();
    println!(
        "PLAYABILITY playable={} closed={} pending={} unsupported={} gaps={}",
        audit.playable(),
        closed,
        pending,
        unsupported,
        audit.missing_inputs.len()
    );
    // 输入环消费记账（总线 ledger 单一源；P1 客户端窗口输入面）。
    let ledger = driver.chain().input_bus().ledger();
    let inputs_pushed = ledger
        .iter()
        .filter(|r| !matches!(r, BusLedgerRow::TickRead { .. }))
        .count();
    let input_notes = ledger
        .iter()
        .filter(|r| matches!(r, BusLedgerRow::Noted { .. }))
        .count();
    let pause_outbound = ledger
        .iter()
        .filter(|r| matches!(r, BusLedgerRow::OutboundEnqueued { .. }))
        .count();
    // 退出后 HUD 快照（ctor 四帧照发口径——库内已知行为，退出段照常投影）。
    // 会话→HUD 接线三腿（W2 班线F）：相位快照→资源读数→结果码投影。
    let (list, stats) = {
        let domain = session_hud::domain_snapshot(
            driver.chain_mut(),
            &session_hud::domain_slots(local_slot, None),
        );
        let mut link = HudSessionLink::new(local_slot);
        let wiring = link.apply(hud, driver.chain().session(), &domain);
        println!("{}", session_hud::wiring_line(&wiring));
        hud.first_frame()
    };
    println!(
        "SUMMARY frames={} game_ticks={} game_ticks_pumped={} hud_refresh_notices={} hud_quads={} hud_textures={} presented={} live_violations={} inputs_pushed={} input_notes={} pause_outbound={} elapsed_ms={} adapter={} exit={}",
        tally.frames,
        tally.game_ticks,
        driver.host().game_ticks_pumped,
        driver.host().hud_refreshes,
        if tally.last_quads > 0 { tally.last_quads } else { stats.quads },
        stats.textures.len(),
        tally.presented,
        tally.live_violations,
        inputs_pushed,
        input_notes,
        pause_outbound,
        started.elapsed().as_millis(),
        adapter,
        tally.exit_reason,
    );
    let _ = list; // 退出段 DrawList 已产（结构面）；呈现归对局帧路径。
    EXIT_OK
}

// ---------------------------------------------------------------------------
// 地面游程带（Terrain geoset）装配面（w42 第②轮 W3 入口；E-0300 增补三 J/
// 增补四 O+第①轮逐角坐标真值链；零新 REA job）
// ---------------------------------------------------------------------------

/// Geoset CPU 面（构建体产物+纹理载荷；结构化声明域见各字段注）。
struct GeosetFaceCpu {
    /// 游程带构建体（E-0300 增补三 J 转录）。
    geoset: TerrainGeoset,
    /// tile 纹理载荷（Terrain.slk dir/file→BLP——E-0252 ①链；槽序=tileset_ids）。
    payloads: Vec<war3::render::terrain_art::TerrainTexturePayload>,
    /// 重建审计（w44② 契约 2）：ref 行数+非 0xe 角数（探针钉值对拍面）。
    rebuild_refs: usize,
    rebuild_corners: usize,
    /// 顶视正交验证面视图（原点=四段序矩阵的显式声明域——帧相机=结构化拒，
    /// 见 frame3d `TerrainLayer::Geoset` 文档）。
    view: GeosetRasterView,
}

/// Geoset CPU 面装配（w3e→角网格→构建体→纹理）。
///
/// 声明输入（注册表口径，E-0300 增补六后）：特殊格=∅〔谓词链
/// `SpecialCellPredicate` 沿留〕、变体旗=载荷宽>高〔w43① 契约 5：比较式
/// `(out_EDX>out_stack)` 布尔面；出参数值命名沿留——宽/高假说，推断标注〕、
/// P=64（uv_shift=0）〔`UvParamRuntime` 运行期值未证〕、tile 表=双路径装载
/// 〔w43① 契约 3：flag==0 字母路径收集序+自动判选+对合断言；≠0 逐 id 序〕、
/// layer_cap=15〔ctx+0x988 写方不在档=显式入参；三图域内不敏感〕。cliff/water
/// 角高 nibble=FUN_6f741980 重建（w44② 契约 2 定稿：CliffTypes ref 行
/// 〔+0x1c=groundTile/+0x20=upperTile 槽〕+查插；`CliffWaterNibbleRebuild`
/// 销案——注册表移除）。组合纹理路径的注册表覆盖支=声明不实现。
fn build_geoset_cpu(
    terrain: &TerrainFace,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<GeosetFaceCpu, String> {
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    // tile 表（w43① 契约 3：FUN_6f733230 双路径）。
    let slk = read(war3::render::terrain_art::TERRAIN_SLK_PATH)
        .map_err(|e| format!("Terrain.slk 读取失败：{e}"))?;
    let mut table_ids = tile_table_ids(
        data.tileset_flag,
        data.tileset_letter,
        &data.tileset_ids,
        &slk,
    )
    .map_err(|e| format!("tile table: {e}"))?;
    // ref 行（w44② 契约 2：FUN_6f733230 v>6 装载 w3e ref_ids→FUN_6f725520
    // 行获取=CliffTypes 行序）。
    let cslk = read(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .map_err(|e| format!("CliffTypes.slk 读取失败：{e}"))?;
    let cliff_types = war3::render::terrain_cliff_types::CliffTypesTable::parse(&cslk)
        .map_err(|e| format!("CliffTypes 解析：{e}"))?;
    let refs = cliff_types
        .ref_rows(&data.ref_ids)
        .map_err(|e| format!("ref 行解析：{e}"))?;
    let grid = corner_grid_from_w3e(
        data.width,
        data.height,
        origin,
        data.tileset_ids.len(),
        &data.tiles,
        LAYER_CAP_DECLARED,
        &refs,
        &mut table_ids,
    )
    .map_err(|e| format!("corner grid: {e}"))?;
    let asm = TerrainTextureAssembly::from_ids(&table_ids, read);
    let errs = asm.errors();
    if !errs.is_empty() {
        return Err(format!("tile textures incomplete: {errs:?}"));
    }
    let payloads = asm.uploadable();
    // 变体旗（w43① 契约 5）：出参数值命名沿留——按载荷宽>高推导（推断
    // 标注：tile 纹理 512×256 宽>高 ⇒ 两出参互比为真）。
    let tiles: Vec<GroundTileRow> = table_ids
        .iter()
        .enumerate()
        .map(|(i, &id)| GroundTileRow {
            id,
            variant_flag: payloads
                .iter()
                .find(|p| p.slot == i)
                .is_some_and(|p| p.width > p.height),
        })
        .collect();
    let cells = (data.width - 1) as usize * (data.height - 1) as usize;
    let geoset = build_terrain_geoset(&GeosetBuildInput {
        grid: &grid,
        tiles: &tiles,
        special_cells: &vec![false; cells],
        uv_shift: 0,
    })
    .map_err(|e| format!("geoset build: {e}"))?;
    let rebuild_corners = grid.tile_byte.iter().filter(|b| **b >> 4 != 14).count();
    Ok(GeosetFaceCpu {
        rebuild_refs: refs.len(),
        rebuild_corners,
        view: GeosetRasterView {
            origin: [origin.0, origin.1],
            pixels_per_cell: 16,
        },
        geoset,
        payloads,
    })
}

/// Geoset GPU 面构建（格式绑定；混合档=`GeosetBlendPlan::e0300_o`〔增补四 O
/// 表钉值〕；采样器=生产契约 `storm406_bits=0x4e`〔入口既有声明先例，
/// E-0252 ③公式显式入参〕；矩阵=顶视正交验证面）。
fn build_geoset_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    face: &GeosetFaceCpu,
) -> Result<TerrainGeosetGpu, String> {
    let vp = face.view.view_proj(&face.geoset);
    TerrainGeosetGpu::new(
        device,
        queue,
        &face.geoset,
        format,
        &face.payloads,
        &GeosetBlendPlan::e0300_o(),
        GeosetSampler::Terrain {
            storm406_bits: 0x4e,
        },
        &vp,
    )
    .map_err(|e| format!("geoset gpu: {e}"))
}

// ---------------------------------------------------------------------------
// cliff 过渡/水面斜坡模型装载链＋装配审计（w44④；E-0300 增补二 H/五 R·S/六 Q/七 T
// ×E-0235 对账消费；零新 REA job）
// ---------------------------------------------------------------------------

/// cliff/斜坡模型链审计计数。
struct CliffModelAudit {
    /// cliff 过渡放置请求数（复杂门/方位表不中后）。
    cliff: u32,
    /// 水面斜坡放置请求数。
    ramp: u32,
    /// 复杂 cliff 跳过数（`FUN_6f732fa0`）。
    complex: u32,
    /// 方位串不在表（`FUN_6f733040` 返 0）。
    orient: u32,
    /// 越界类结构化拒数（引擎不设防处）。
    issues: usize,
    /// 池条目数（`.mdl` 请求名去重）。
    pool: usize,
    /// 池内装载成功/失败数。
    loaded: usize,
    failed: usize,
    /// 装配（`FUN_6f749c10` 模型对象侧契约）成功/结构化拒数。
    assembled: usize,
    asm_failed: usize,
}

impl CliffModelAudit {
    fn line(&self) -> String {
        format!(
            "requests=cliff{},ramp{} skips=complex{},orient{} issues={} pool={} loaded={} failed={} asm-ok={} asm-fail={} band=see-SCENE-CLIFFBAND",
            self.cliff,
            self.ramp,
            self.complex,
            self.orient,
            self.issues,
            self.pool,
            self.loaded,
            self.failed,
            self.assembled,
            self.asm_failed
        )
    }
}

/// cliff/斜坡模型链审计（w44④；只到「请求名＋池内解析产物＋模型对象侧契约」）。
///
/// 装载链=格枚举 `FUN_6f715ff0`→cliff 放置拼名 `FUN_6f713700`/斜坡拼名
/// `FUN_6f725990`→变体探测 `FUN_6f726570`→池 `FUN_6f748610`→仲裁 `FUN_6f81ab30`
/// （`.mdl`→`.mdx`）→装载头 `FUN_6f819a80`（=`model::parse`）；装配=`FUN_6f749c10`。
/// 本审计行本身不产带几何；放置·变换·吸附·发射序自 w44⑥ 起由 `build_cliff_band_audit`
/// （`SCENE-CLIFFBAND` 行）承载（E-0300 增补八 E 节）。声明输入同 Geoset 面（layer_cap=15）。
fn build_cliff_model_audit(
    terrain: &TerrainFace,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<CliffModelAudit, String> {
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let cslk = read(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .map_err(|e| format!("CliffTypes.slk 读取失败：{e}"))?;
    let cliff_types = CliffTypesTable::parse(&cslk).map_err(|e| format!("CliffTypes 解析：{e}"))?;
    let refs = cliff_types
        .ref_rows(&data.ref_ids)
        .map_err(|e| format!("ref 行解析：{e}"))?;
    let records = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect::<Vec<_>>();
    let (scan, pool, _cache) = load_terrain_models(
        &records,
        data.width,
        data.height,
        &refs,
        LAYER_CAP_DECLARED,
        read,
    );
    let mut audit = CliffModelAudit {
        cliff: scan.stats.cliff_cells - scan.stats.complex_skips - scan.stats.orient_unmatched,
        ramp: scan.stats.ramp_cells - scan.stats.ramp_gate_skips - scan.stats.no_model_skips,
        complex: scan.stats.complex_skips,
        orient: scan.stats.orient_unmatched,
        issues: scan.issues.len(),
        pool: pool.len(),
        loaded: 0,
        failed: 0,
        assembled: 0,
        asm_failed: 0,
    };
    for (name, entry) in pool.iter() {
        match entry.model() {
            Some(model) => match assemble(model, name) {
                Ok(_) => audit.assembled += 1,
                Err(_) => audit.asm_failed += 1,
            },
            None => audit.failed += 1,
        }
    }
    audit.loaded = audit.pool - audit.failed;
    Ok(audit)
}

/// cliff 带（H/L 码路）／字母码路带的放置·变换·吸附·发射序审计（w44⑥；E-0300 增补八
/// E 节 1–8 纯消费；w44⑧ 增补九 F 节扩列）。
///
/// 条目生成（装载链同上）→放置（`FUN_6f742080`／`6f73f610`，旗=1）→变换（`FUN_6f73e130`）
/// →吸附（`FUN_6f714650`）→类型纹理（`FUN_6f725bc0`／`6f748380`）→发射序（`FUN_6f736c20`
/// cliff 纹理面／`FUN_6f737500` 阴影投影节点段）。规范串 sha256 取前 8 位；预期值=探针
/// `evidence/parsers/e0300-w44f-cliffband-probe.py`（三图双跑 ALL-MATCH）。**GL 站已落**
/// （E-0300 增补十 A/B：`gl=` 字段报投影 pass 与回退类 4 的 record／unit／blend／alpha／
/// 六位生效）；帧面合成仍归 J6 运行期（他机）。w44⑧ 扩列四值（增补九 F 节审计）：`skirt=gate0,calls<N>`
/// ＝裙边体调用数（门 `[0x6fb6a5f0]` 恒 0 ⇒ 每条目恒早退、零设备事件）；`replace-upload=off`＝重放置
/// bit0 支全序（`terrain_cliff_shadow::dispatch_bit0`）逐块跑过且上传段 `FUN_6f73f580` 恒不上传
/// （`ctx+0x150≡0`）；`wire=unreachable`＝线框路（conv≡0）；`mask-tex=<N>`＝掩码贴图记录数
/// （`FUN_6f72abd0` 每块一条；块表＝`block_grid`）。`pending`=近角吸附法线取到边界角占位载荷的
/// 顶点数（继承未决：E-0298 六期 T 边界支）。声明输入：layer_cap=15；块原点由装载记录
/// `block_origin_from_records`（`FUN_6f73d9f0` 式）逐块真值供给；特殊格谓词的位 3 写方未取证
/// （增补十 E），仍以 `false` 声明形供值。
fn build_cliff_band_audit(
    terrain: &TerrainFace,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<String, String> {
    let data = &terrain.data;
    let (a, b) = data.tail10.ok_or("w3e v<11 原点缺席")?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let cslk = read(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .map_err(|e| format!("CliffTypes.slk 读取失败：{e}"))?;
    let cliff_types = CliffTypesTable::parse(&cslk).map_err(|e| format!("CliffTypes 解析：{e}"))?;
    let refs = cliff_types
        .ref_rows(&data.ref_ids)
        .map_err(|e| format!("ref 行解析：{e}"))?;
    let width = data.width as usize;
    let records = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect::<Vec<_>>();
    // 角点法线载荷（rec+0x10；装载尾部刷新环 FUN_6f73cd30，边界角=零初值占位）。
    let normals = war3::render::terrain_normal::loadtail_normal_pass(
        &records,
        width,
        data.height as usize,
        LAYER_CAP_DECLARED,
    );
    let ctx = CliffBandCtx::new(
        &records,
        &normals,
        data.width,
        data.height,
        origin,
        u32::from(LAYER_CAP_DECLARED),
    )
    .map_err(|e| format!("cliff band ctx：{e}"))?;
    let (scan, pool, _cache) = load_terrain_models(
        &records,
        data.width,
        data.height,
        &refs,
        LAYER_CAP_DECLARED,
        read,
    );
    // 变换后、吸附前的逐条目快照（观察器）——与吸附后、发射序共三份规范串入哈希。
    let mut per_entry: Vec<Vec<String>> = Vec::new();
    let band = build_cliff_band_observed(&ctx, &scan, &pool, &refs, read, |ei, entry| {
        per_entry.push(entry_geom_lines(entry, ei, GeomStage::PostTransform))
    });
    let sha8 = |text: &str| {
        use war3::loader::installroot::Sha256;
        let mut h = Sha256::new();
        h.update(text.as_bytes());
        h.finalize()
            .iter()
            .take(4)
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let face = cliff_face_plan(&band);
    let face_counts = plan_counts(&face);
    let shadow = shadow_projection_plan(&band);
    let shadow_counts = plan_counts(&shadow);
    // w44⑧ 审计四值（E-0300 增补九 F 节）。
    // ①裙边：门 [0x6fb6a5f0] 恒 0 ⇒ 每条目一次调用、恒早退（零设备事件）。
    let skirt_calls = face
        .iter()
        .filter(|op| matches!(op, CliffDrawOp::Skirt { gate: 0, .. }))
        .count();
    let skirt = if skirt_calls == band.entries().count() {
        format!("{AUDIT_SKIRT},calls{skirt_calls}")
    } else {
        format!("mismatch,calls{skirt_calls}")
    };
    // ②重放置 bit0 支全序：逐块置脏后跑全序，上传段恒 off、bit0 清零。
    let z_full = full_z_pass(&records, width, LAYER_CAP_DECLARED);
    let mut repost = band.clone();
    let mut normals2 = normals.clone();
    let mut uploads_ok = true;
    for block in &mut repost.blocks {
        block.dirty |= 1;
        block.gate |= 2;
        let block_origin = block_origin_from_records(&records, data.width, block.col, block.row)
            .unwrap_or([0.0, 0.0]);
        let outcome = dispatch_bit0(
            &records,
            &mut normals2,
            width,
            data.height as usize,
            origin,
            LAYER_CAP_DECLARED,
            block,
            Bit0Inputs {
                z_full: &z_full,
                is_special: &|_, _| false,
                block_origin,
                run_entry_slots: &[],
                inline_slot: None,
            },
        );
        uploads_ok &= matches!(
            outcome,
            Ok(Bit0Outcome::Done(ref post))
                if post.upload == ReplaceUpload::Off && post.dirty_after & 1 == 0
        );
    }
    let replace_upload = if uploads_ok {
        AUDIT_REPLACE_UPLOAD
    } else {
        "n/a"
    };
    // ③掩码贴图记录数＝块表（FUN_6f72abd0 每块一条 16×16）。
    let grid = block_grid(data.width, data.height);
    let st = &band.stats;
    // ④GL 站读数（增补十 A/B）：投影 pass（record 0／unit mode 1／blend 2）＋回退类 4 的
    // 类号表选态（bit9=0）；六位生效由 base 0x7f 差量门机位给出。
    let fb4 = fallback_class(4, 0).ok_or("回退类 4 越类号表")?;
    let alpha = alpha_ref(PROJECTION_BLEND_MODE).ok_or("投影混合档 2 越 alpha 表")?;
    let gl = format!(
        "proj(rec{PROJECTION_RECORD},unit{PROJECTION_UNIT_MODE},blend{PROJECTION_BLEND_MODE},\
         alpha{alpha},eff{})+fb(class4,rec{},fmt{},eff{})",
        effective_text(projection_effective()),
        fb4.state,
        fb4.fmt,
        effective_text(fb4.bits),
    );
    Ok(format!(
        "blocks={} entries=hl{},letter{} nodes={} vertices={} snap=near{},write{},gate{},oob{},pending{} \
         type-tex=R{},D{} face=ops{},binds{},emits{},draws{} shadow=nodes{},draws{} geom-post={} geom={} \
         face-sha={} shadow-sha={} skirt={} replace-upload={} wire={} mask-tex={} gl={} presented=no",
        st.blocks_with_entries,
        st.hl,
        st.letter,
        st.nodes,
        st.vertices,
        st.near,
        st.written,
        st.gate_miss,
        st.out_of_range,
        st.boundary_payload,
        st.type_resolved,
        st.type_defaulted,
        face_counts.ops,
        face_counts.binds,
        face_counts.emits,
        face_counts.draws,
        shadow_counts.emits,
        shadow_counts.draws,
        sha8(&geom_text_from(&band, &per_entry)),
        sha8(&geom_text(&band, GeomStage::Final)),
        sha8(&plan_text(&face, DrawPass::CliffFace)),
        sha8(&plan_text(&shadow, DrawPass::ShadowProjection)),
        skirt,
        replace_upload,
        AUDIT_WIRE,
        grid.0 * grid.1,
        gl,
    ))
}

// ---------------------------------------------------------------------------
// 无头模式：固定帧驱动 + 末帧一次离屏呈现
// ---------------------------------------------------------------------------

fn run_headless(
    mut driver: FrameDriver<ClientHost>,
    mut hud: HudRuntime,
    geoset_face: Option<GeosetFaceCpu>,
    overlay_face: Option<OverlayFace>,
    mut world_scene: Option<WorldScene>,
    args: &Args,
    input_schedule: Option<BTreeMap<u64, Vec<NormalizedInput>>>,
    gate: ActivateGate,
    started: Instant,
) -> i32 {
    println!("MODE headless=1 fixed-step=25ms (explicit entry-generated timestamps; not a behavior-evidence run)");
    println!(
        "INPUT-GATE activate={} (explicit host reading; no glue focus face in this entry)",
        if args.activate_gate_open {
            "open"
        } else {
            "blocked"
        }
    );
    if let Some(schedule) = &input_schedule {
        println!(
            "INPUT-SCRIPT frames={} tokens={}",
            schedule.len(),
            schedule.values().map(Vec::len).sum::<usize>()
        );
    }
    let mut tally = Tally::default();
    tally.exit_reason = "budget-frames";
    let mut cache = HudTextureCache::default();
    let mut input_host = WinitInputHost::new();

    let mut frame_i: u64 = 0;
    loop {
        if args.max_frames.is_some_and(|n| tally.frames >= n) {
            break;
        }
        if args
            .max_ms
            .is_some_and(|ms| started.elapsed().as_millis() as u64 >= ms)
        {
            tally.exit_reason = "budget-ms";
            break;
        }
        // 帧前注入该帧脚本事件（origin=Host）→ 帧时一次排空（窗口模式同构：
        // winit 事件帧间入环，drain_frame 单一源装配）。
        if let Some(events) = input_schedule.as_ref().and_then(|s| s.get(&frame_i)) {
            for e in events {
                input_host.push_host(*e);
            }
        }
        let input = input_host.frame(ts_of(frame_i, 25), gate, SendGateReadings::OPEN, None);
        frame_i += 1;
        // 车道定时器域 +0x48 刷新读数（--timer-clock ts 供给策略，窗口化支
        // ClientApp::frame 同形）。
        if args.timer_clock {
            driver.host_mut().now_sec = input.ts_ms as f32 / 1000.0;
        }
        push_frame_audited(&mut driver, input, &mut tally);
    }

    // 场景差分（脚本单位面=车道活记录投影；E-0253 U-D3×E-0281——末帧一次
    // 收面，无头固定步进段内新增/移动/移除累计于面内；单位模型装载走 HUD
    // 同一读档闭包）。
    if let Some(scene) = world_scene.as_mut() {
        let face = driver.chain().world_state().script_units;
        scene.update_script_units(&face, |p| hud.read_texture_bytes(p));
    }

    // RenderFrame（无头面）：末帧一次离屏 WARP 呈现——`encode_frame` 组合
    // （地形 pass→世界模型层→HUD；HUD-only 帧契约合法缺席各层）。
    let (list, stats) = {
        hud.update(driver.chain().session());
        hud.first_frame()
    };
    cache.refresh(&mut hud, &list);
    match offscreen_gfx() {
        Ok(mut gfx) => {
            let textures: Vec<wgpu::Texture> = cache
                .entries
                .iter()
                .map(|(w, h, p)| {
                    upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                })
                .collect();
            let target = gfx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("game-client-offscreen"),
                size: wgpu::Extent3d {
                    width: HOST_W,
                    height: HOST_H,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = target.create_view(&wgpu::TextureViewDescriptor::default());
            // 场景 GPU 面（格式=离屏 Rgba8Unorm）：地形=地面游程带主路径
            // （w42 第②轮 W3 入口——E-0300 增补四契约六输入闭面承载；诊断
            // 编码退役=构建失败不回落诊断管线，显式结构化行）；覆盖层=
            // 纯色路径显示叠层（E-0298 消费刀②——E-0268 四段序 ①→③）；
            // 世界模型层=实体驱动多实例（E-0249 面①消费——每唯一模型一
            // 渲染器+逐实例世界矩阵）。
            let geoset_gpu = geoset_face
                .as_ref()
                .map(|f| {
                    build_geoset_gpu(&gfx.device, &gfx.queue, wgpu::TextureFormat::Rgba8Unorm, f)
                })
                .transpose()
                .expect("geoset gpu 构建不应失败（CPU 面已过校验）");
            let overlay_gpu = overlay_face.as_ref().map(|o| {
                TerrainOverlayGpu::new(
                    &gfx.device,
                    &gfx.queue,
                    &o.mesh,
                    wgpu::TextureFormat::Rgba8Unorm,
                    &o.plan,
                    &[],
                    0x4e,
                )
                .expect("覆盖层管线构建（mesh/plan 已过装配校验）")
            });
            let terrain = match (&geoset_gpu, &overlay_gpu) {
                // 地面游程带主路径（w42 第②轮 W3 入口；诊断编码退役——
                // 无 geoset 不回落诊断管线）。headless 面=非元组 Option。
                (Some(g), Some(o)) => TerrainLayer::Geoset {
                    ground: g,
                    overlay: Some(o),
                },
                (None, Some(o)) => TerrainLayer::Overlay(o),
                (Some(g), None) => TerrainLayer::Geoset {
                    ground: g,
                    overlay: None,
                },
                (None, None) => TerrainLayer::None,
            };
            let mut world_gpu = world_scene.as_ref().and_then(|s| {
                build_world_models_gpu(&gfx.device, &gfx.queue, wgpu::TextureFormat::Rgba8Unorm, s)
            });
            let frame = RenderFrame {
                terrain,
                model: ModelSlot::Absent,
                world_models: world_gpu.as_mut().map(|w| {
                    let WorldModelsGpu {
                        renderers,
                        draws,
                        view_proj,
                        ..
                    } = w;
                    WorldModels {
                        renderers: &mut renderers[..],
                        draws: &draws[..],
                        view_proj: *view_proj,
                        // 首帧动画时刻 t=0 显式（确定性口径；序列域取模在
                        // render_animated 内）。
                        anim_ms: Some(0.0),
                    }
                }),
                model_anim_ms: None,
                hud: &list,
                hud_textures: &textures,
                camera: None,
            };
            let (mut encoder, outcome) =
                match gfx
                    .frame3d
                    .encode_frame(&gfx.device, &gfx.queue, &view, frame, CLEAR_COLOR)
                {
                    Ok(pair) => pair,
                    Err(e) => {
                        println!("GPU-FAILED stage=encode_frame kind={e}");
                        return EXIT_GPU;
                    }
                };
            // 读回（bytes_per_row 256 对齐剥行——离屏参照面同形）。
            let bpr = (HOST_W * 4).next_multiple_of(256);
            let readback = gfx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("game-client-readback"),
                size: bpr as u64 * HOST_H as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &target,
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
                    width: HOST_W,
                    height: HOST_H,
                    depth_or_array_layers: 1,
                },
            );
            gfx.queue.submit([encoder.finish()]);
            let slice = readback.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| ());
            gfx.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .expect("offscreen poll");
            let data = slice.get_mapped_range().expect("读回映射");
            let mut pixels = Vec::with_capacity((HOST_W * HOST_H * 4) as usize);
            for row in 0..HOST_H as usize {
                let start = row * bpr as usize;
                pixels.extend_from_slice(&data[start..start + (HOST_W * 4) as usize]);
            }
            drop(data);
            readback.unmap();
            let coverage = pixels.chunks_exact(4).filter(|px| px[3] > 0).count();
            tally.presented += 1;
            println!(
                "PRESENTED quads={} textures={} coverage={}/{} terrain={} model={} anim={} world_instances={}",
                stats.quads,
                stats.textures.len(),
                coverage,
                pixels.len() / 4,
                usize::from(outcome.terrain_drawn),
                usize::from(outcome.model_drawn),
                match outcome.anim_applied {
                    Some(t) => t.to_string(),
                    None => "none".to_string(),
                },
                outcome.world_model_instances,
            );
        }
        Err(e) => {
            println!("GPU-FAILED stage=offscreen_gfx kind={e}");
            return EXIT_GPU;
        }
    }
    finish_run(
        &mut driver,
        &mut hud,
        &tally,
        "warp-offscreen",
        started,
        args.local_slot,
    )
}

// ---------------------------------------------------------------------------
// 窗口模式：winit 事件循环 + surface 直绘呈现（menu_preview 同源工程胶水）
// ---------------------------------------------------------------------------

struct WindowGfx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    format: wgpu::TextureFormat,
    present_mode: wgpu::PresentMode,
    alpha_mode: wgpu::CompositeAlphaMode,
    info: wgpu::AdapterInfo,
    window: Arc<Window>,
}

/// 三段适配器请求（ADR-0002 §3；menu_preview `preview_gfx` 同源复制——shell
/// `Gfx` 为 crate 私有，工程胶水档头注记）。
fn window_gfx(window: Arc<Window>) -> Result<WindowGfx, String> {
    let instance = war3::render::headless_instance();
    let surface = instance
        .create_surface(window.clone())
        .map_err(|e| format!("create_surface: {e:?}"))?;
    let adapter = match war3::render::pollster::block_on(instance.request_adapter(
        &wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        },
    )) {
        Ok(a) => Some(a),
        Err(_) => {
            let adapters = war3::render::pollster::block_on(
                instance.enumerate_adapters(wgpu::Backends::all()),
            );
            let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|a| a.get_info()).collect();
            select_adapter_index(&infos)
                .filter(|&i| adapters[i].is_surface_supported(&surface))
                .map(|i| adapters[i].clone())
                .or_else(|| {
                    war3::render::pollster::block_on(instance.request_adapter(
                        &wgpu::RequestAdapterOptions {
                            power_preference: wgpu::PowerPreference::None,
                            force_fallback_adapter: false,
                            compatible_surface: Some(&surface),
                            apply_limit_buckets: false,
                        },
                    ))
                    .ok()
                })
        }
    };
    let adapter = adapter.ok_or_else(|| "no-adapter".to_string())?;
    let info = adapter.get_info();
    let (device, queue) =
        war3::render::pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("game-client-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| format!("request_device: {e:?}"))?;
    let caps = surface.get_capabilities(&adapter);
    let (format, present_mode, alpha_mode) = match (
        caps.formats.first().copied(),
        derive_present_mode(&caps.present_modes),
        caps.alpha_modes.first().copied(),
    ) {
        (Some(f), Some(p), Some(a)) => (f, p, a),
        _ => return Err("surface-capability-empty".to_string()),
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

/// 全屏支试探（E-0139 选择器命中时调用）：主显示器 VideoMode 枚举 →
/// `ModeRecord`（adapter=0 枚举面恒主适配器）→ `nearest_mode` 最近邻匹配
/// （FUN_6f027960 转录）→ 独占全屏。枚举面空/零匹配=结构化回落窗口化
/// （零匹配失败路径=E-0139 adapter 硬谓词同族）。真机实测归 TR-HARNESS。
fn apply_fullscreen(window: &Window, event_loop: &ActiveEventLoop, prefs: &ModePrefs) {
    let Some(monitor) = event_loop.primary_monitor() else {
        println!("FULLSCREEN-FALLBACK reason=no-primary-monitor");
        return;
    };
    let modes: Vec<winit::monitor::VideoModeHandle> = monitor.video_modes().collect();
    let records: Vec<ModeRecord> = modes
        .iter()
        .enumerate()
        .map(|(i, m)| ModeRecord {
            adapter: 0,
            mode_idx: i as u32,
            w: m.size().width,
            h: m.size().height,
            bpp: u32::from(m.bit_depth()),
            freq: m.refresh_rate_millihertz() / 1000,
        })
        .collect();
    match nearest_mode(true, prefs, &records) {
        Some(war3::devchain::backend::ModeChoice::Fullscreen(i)) => {
            let m = &modes[i];
            println!(
                "FULLSCREEN-MODE w={} h={} freq_mhz={} bpp={} record={}",
                m.size().width,
                m.size().height,
                m.refresh_rate_millihertz(),
                m.bit_depth(),
                i
            );
            window.set_fullscreen(Some(Fullscreen::Exclusive(m.clone())));
        }
        _ => println!(
            "FULLSCREEN-FALLBACK reason=no-nearest-match records={}",
            records.len()
        ),
    }
}

struct ClientApp {
    driver: FrameDriver<ClientHost>,
    hud: HudRuntime,
    attrs: Option<WindowAttributes>,
    gfx: Option<WindowGfx>,
    /// RenderFrame 组合器（`render::frame3d`；跨帧复用，格式变化原地换）。
    frame3d: Option<Frame3d>,
    cache: HudTextureCache,
    /// GPU 侧纹理（epoch 对齐；表变→全量重传）。
    gpu_textures: Option<(u64, Vec<wgpu::Texture>)>,
    /// 覆盖层 CPU 面（真实地图 wpm 装载字节源；E-0298 消费刀②——对局
    /// 呈现=覆盖层优先，None=地图无 wpm/维度依赖缺席→诊断地形回退）。
    overlay_face: Option<OverlayFace>,
    /// 地面游程带 CPU 面（w42 第②轮 W3 入口；None=装配失败=SCENE-GEOSET
    /// 结构化行，不回落诊断管线）。
    geoset_face: Option<GeosetFaceCpu>,
    /// 世界场景 CPU 面（实体驱动；real_main 3.0 装配，None=域装载失败）。
    world_scene: Option<WorldScene>,
    /// 地面游程带 GPU 管线（格式绑定；E-0300 增补四契约承载）。
    geoset_gpu: Option<(wgpu::TextureFormat, TerrainGeosetGpu)>,
    /// 覆盖层 GPU 管线（同上格式绑定；E-0298 消费刀②）。
    overlay_gpu: Option<(wgpu::TextureFormat, TerrainOverlayGpu)>,
    /// 世界模型 GPU 面（同上格式绑定；绘制清单逐帧刷新=场景差分单一源）。
    world_gpu: Option<(wgpu::TextureFormat, WorldModelsGpu)>,
    cadence: WallCadence,
    budget_frames: Option<u64>,
    budget_ms: Option<u64>,
    started: Option<Instant>,
    tally: Tally,
    adapter_label: String,
    fail: Option<String>,
    /// 输入采集环（P1 客户端窗口输入面：winit 事件→帧间 FIFO→逐帧 drain）。
    input: WinitInputHost,
    /// 帧时激活门读数（E-0094④；blocked=无 glue 焦点面的诚实读数）。
    gate: ActivateGate,
    /// 全屏模式匹配五值（Some=E-0139 选择器命中全屏；None=窗口化支）。
    mode_prefs: Option<ModePrefs>,
    /// 车道定时器域读数供给（`--timer-clock ts`；headless 支 args 同名位）。
    timer_clock: bool,
    /// 本机槽（E-0255 §2/§3 读数域寻址；显式输入）。
    local_slot: i32,
    /// 会话→HUD 动态面接线链（W2 班线F：相位/资源读数/结果码投影三腿）。
    link: HudSessionLink,
    /// 上帧 HUD-WIRING 行（变化才打印——逐帧面抑制）。
    last_wiring: Option<String>,
}

impl ClientApp {
    fn new(
        driver: FrameDriver<ClientHost>,
        hud: HudRuntime,
        geoset_face: Option<GeosetFaceCpu>,
        overlay_face: Option<OverlayFace>,
        world_scene: Option<WorldScene>,
        args: &Args,
        gate: ActivateGate,
        mode_prefs: Option<ModePrefs>,
    ) -> Self {
        let mut tally = Tally::default();
        tally.exit_reason = "window-close";
        ClientApp {
            driver,
            hud,
            attrs: Some(Window::default_attributes().with_title(WINDOW_TITLE)),
            gfx: None,
            frame3d: None,
            cache: HudTextureCache::default(),
            gpu_textures: None,
            geoset_face,
            overlay_face,
            world_scene,
            geoset_gpu: None,
            overlay_gpu: None,
            world_gpu: None,
            cadence: WallCadence::new(),
            budget_frames: args.max_frames,
            budget_ms: args.max_ms,
            started: None,
            tally,
            adapter_label: "none".to_string(),
            fail: None,
            input: WinitInputHost::new(),
            gate,
            mode_prefs,
            timer_clock: args.timer_clock,
            local_slot: args.local_slot,
            link: HudSessionLink::new(args.local_slot),
            last_wiring: None,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, why: String) {
        self.fail = Some(why);
        event_loop.exit();
    }

    fn budget_hit_fields(
        budget_frames: Option<u64>,
        budget_ms: Option<u64>,
        started: Option<Instant>,
        frames: u64,
    ) -> bool {
        let frame_hit = budget_frames.is_some_and(|n| frames >= n);
        let ms_hit = match (budget_ms, started) {
            (Some(ms), Some(t)) => t.elapsed().as_millis() as u64 >= ms,
            _ => false,
        };
        frame_hit || ms_hit
    }

    /// 一帧：入口显式时间戳+输入环排空 → FrameDriver（固定序五步）→
    /// RenderFrame（HUD DrawList → clear→直绘→present）。
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let ts_ms = self.cadence.next_ts();
        // 场景差分（脚本单位面=车道活记录投影；E-0253 U-D3×E-0281——逐帧
        // 收面，新增/移动/移除即时入场景；单位模型装载走 HUD 同一读档闭包）。
        if let Some(scene) = self.world_scene.as_mut() {
            let face = self.driver.chain().world_state().script_units;
            scene.update_script_units(&face, |p| self.hud.read_texture_bytes(p));
        }
        // 车道定时器域 +0x48 刷新读数（--timer-clock ts 供给策略=帧 ts 算术
        // 秒；写方未证=E-0231 未决⑧，显式输入非引擎语义断言）。
        if self.timer_clock {
            self.driver.host_mut().now_sec = ts_ms as f32 / 1000.0;
        }
        let input = self
            .input
            .frame(ts_ms, self.gate, SendGateReadings::OPEN, None);
        push_frame_audited(&mut self.driver, input, &mut self.tally);
        if self.driver.chain().chain_phase() == ChainPhase::Exited {
            self.tally.exit_reason = "session-exited";
            event_loop.exit();
            return;
        }
        // 会话→HUD 接线三腿（W2 班线F；HUD 触点=逐帧）：域快照（车道在场=
        // 拷出快照/缺席=显式空投影）→ 相位/资源读数/结果码投影 → 首帧面。
        // 变化才打印（逐帧面抑制；行=接线报告结构化单行）。
        let (list, stats) = {
            let domain: ResourceProjection = session_hud::domain_snapshot(
                self.driver.chain_mut(),
                &session_hud::domain_slots(self.local_slot, None),
            );
            let wiring = self
                .link
                .apply(&mut self.hud, self.driver.chain().session(), &domain);
            let line = session_hud::wiring_line(&wiring);
            if self.last_wiring.as_deref() != Some(line.as_str()) {
                println!("{line}");
                self.last_wiring = Some(line);
            }
            self.hud.first_frame()
        };
        self.tally.last_quads = stats.quads;
        self.cache.refresh(&mut self.hud, &list);
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        // GPU 纹理维护（CPU 缓存 epoch 对齐→全量重传；跨帧 bind 缓存经
        // Frame3d::set_hud_texture_epoch 失效）。
        let epoch = self.cache.epoch;
        if !self.gpu_textures.as_ref().is_some_and(|(e, _)| *e == epoch) {
            let texs: Vec<wgpu::Texture> = self
                .cache
                .entries
                .iter()
                .map(|(w, h, p)| {
                    upload_rgba8_mips(&gfx.device, &gfx.queue, *w, *h, &[(0, p.clone())])
                })
                .collect();
            self.gpu_textures = Some((epoch, texs));
            if let Some(f3) = self.frame3d.as_mut() {
                f3.set_hud_texture_epoch(epoch);
            }
        }
        let Some((_, texs)) = self.gpu_textures.as_ref() else {
            return;
        };
        let frame = match gfx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                // 呈现期 surface 异常：等待 Resized 重配（shell.rs 同口径）。
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        // 场景 GPU 维护（格式绑定——surface 重配换格式后重建，frame3d 前置
        // 检拒失配故重建先行；None=装配失败降级支。世界模型面=实体驱动
        // 多实例〔E-0249 面① 消费〕，绘制清单逐帧刷新）。
        let view_format = view.texture().format();
        // 覆盖层 GPU（E-0298 消费刀②——纯色路径显示叠层；Geoset 主路径在
        // 其上叠加=E-0268 四段序 ①→③）。
        if let Some(o) = self.overlay_face.as_ref() {
            let rebuild = !self
                .overlay_gpu
                .as_ref()
                .is_some_and(|(f, _)| *f == view_format);
            if rebuild {
                self.overlay_gpu = Some((
                    view_format,
                    TerrainOverlayGpu::new(
                        &gfx.device,
                        &gfx.queue,
                        &o.mesh,
                        view_format,
                        &o.plan,
                        &[],
                        0x4e,
                    )
                    .expect("覆盖层管线构建（mesh/plan 已过装配校验）"),
                ));
            }
        }
        if let Some(f) = self.geoset_face.as_ref() {
            let rebuild = !self
                .geoset_gpu
                .as_ref()
                .is_some_and(|(fmt, _)| *fmt == view_format);
            if rebuild {
                let gpu = build_geoset_gpu(&gfx.device, &gfx.queue, view_format, f)
                    .expect("geoset gpu 构建（CPU 面已过校验）");
                self.geoset_gpu = Some((view_format, gpu));
            }
        }
        if let Some(scene) = self.world_scene.as_ref() {
            let rebuild = !self
                .world_gpu
                .as_ref()
                .is_some_and(|(f, _)| *f == view_format);
            if rebuild {
                self.world_gpu =
                    build_world_models_gpu(&gfx.device, &gfx.queue, view_format, scene)
                        .map(|g| (view_format, g));
            }
            if let Some((_, g)) = self.world_gpu.as_mut() {
                g.refresh_draws(scene);
            }
        }
        // RenderFrame（两面齐备=地形+模型挂接；否则 HUD-only 帧契约合法缺席
        // ——诊断地形不冒充对局内容）→Frame3d 固定三 pass（首 pass 恒
        // Clear 0xff000000，E-0233③）。surface 重配后格式变化→原地换管线。
        let frame3d = self
            .frame3d
            .get_or_insert_with(|| Frame3d::new(&gfx.device, &gfx.queue, gfx.format));
        frame3d.ensure_format(&gfx.device, &gfx.queue, view_format);
        let terrain_layer = match (self.geoset_gpu.as_ref(), self.overlay_gpu.as_ref()) {
            // 地面游程带主路径+覆盖层叠层（w42 第②轮 W3 入口；诊断编码
            // 退役——无 geoset 不回落诊断管线）。
            (Some((_, g)), overlay) => TerrainLayer::Geoset {
                ground: g,
                overlay: overlay.map(|(_, o)| o),
            },
            (None, Some((_, o))) => TerrainLayer::Overlay(o),
            (None, None) => TerrainLayer::None,
        };
        let world_models = self
            .world_gpu
            .as_mut()
            .filter(|(_, g)| !g.draws.is_empty())
            .map(|(_, g)| {
                let WorldModelsGpu {
                    renderers,
                    draws,
                    view_proj,
                    ..
                } = g;
                WorldModels {
                    renderers: &mut renderers[..],
                    draws: &draws[..],
                    view_proj: *view_proj,
                    // 动画时刻=入口墙钟时间戳（显式输入；窗口化非确定域=
                    // menu_preview 同纪律；headless 面恒 0=确定性口径）。
                    anim_ms: Some(ts_ms as f32),
                }
            });
        let rf = RenderFrame {
            terrain: terrain_layer,
            model: ModelSlot::Absent,
            world_models,
            model_anim_ms: None,
            hud: &list,
            hud_textures: texs,
            camera: None,
        };
        let rendered = frame3d.render_frame(&gfx.device, &gfx.queue, &view, rf, CLEAR_COLOR);
        match rendered {
            Ok(_outcome) => {}
            Err(e) => {
                drop(view);
                drop(frame);
                self.fail(event_loop, format!("render_frame: {e}"));
                return;
            }
        }
        drop(view);
        gfx.queue.present(frame);
        self.tally.presented += 1;
        // 预算判定字段化（gfx 借用在身，不整借 &self）。
        let hit = Self::budget_hit_fields(
            self.budget_frames,
            self.budget_ms,
            self.started,
            self.tally.frames,
        );
        if hit {
            if self.tally.exit_reason == "window-close" {
                self.tally.exit_reason = "budget";
            }
            event_loop.exit();
        } else {
            gfx.window.request_redraw();
        }
    }
}

impl ApplicationHandler for ClientApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let Some(attrs) = self.attrs.take() else {
            return;
        };
        let window = match event_loop.create_window(attrs) {
            Ok(w) => w,
            Err(e) => {
                self.fail(event_loop, format!("create_window: {e:?}"));
                return;
            }
        };
        // 窗口化支 CW_USEDEFAULT×4（E-0012）：偏好宽高不经窗口化支初始尺寸。
        // 全屏支（E-0139 选择器命中）：VideoMode 枚举→最近邻匹配→独占全屏
        // （真机验证归 TR-HARNESS；枚举面空/零匹配=结构化回落窗口化）。
        if let Some(prefs) = self.mode_prefs.clone() {
            apply_fullscreen(&window, event_loop, &prefs);
        }
        match window_gfx(Arc::new(window)) {
            Ok(gfx) => {
                let size = gfx.window.inner_size();
                let config = derive_surface_config(
                    size.width,
                    size.height,
                    gfx.format,
                    gfx.present_mode,
                    gfx.alpha_mode,
                );
                gfx.surface.configure(&gfx.device, &config);
                self.adapter_label = format!("{:?}", gfx.info);
                self.started.get_or_insert_with(Instant::now);
                self.cadence = WallCadence::new();
                gfx.window.request_redraw();
                self.gfx = Some(gfx);
            }
            Err(e) => self.fail(event_loop, e),
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {}

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let own = self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id);
        if !own {
            return;
        }
        // 输入采集（P1 客户端窗口输入面，E-0174 归属窗收口）：键盘/鼠标/
        // 滚轮/焦点/关闭先入帧间采集环，帧时一次排空喂 FrameDriver 步①；
        // 未证族（鼠标命令面/ESC 键码域等）=结构化注记零伪造命令。
        self.input.on_window_event(&event);
        match event {
            WindowEvent::CloseRequested => {
                // 关闭请求已入采集环（WM_CLOSE 形态；退出决策在此）。
                self.tally.exit_reason = "window-close";
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    let config = derive_surface_config(
                        size.width,
                        size.height,
                        gfx.format,
                        gfx.present_mode,
                        gfx.alpha_mode,
                    );
                    gfx.surface.configure(&gfx.device, &config);
                }
                if let Some(gfx) = self.gfx.as_ref() {
                    gfx.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
            _ => {}
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // 优雅关闭：先落 surface/device（raw handle 依赖窗口存活），再落窗口。
        self.gfx.take();
        self.frame3d.take();
        self.gpu_textures.take();
        self.geoset_gpu.take();
        self.world_gpu.take();
    }
}

fn run_windowed(
    driver: FrameDriver<ClientHost>,
    hud: HudRuntime,
    geoset_face: Option<GeosetFaceCpu>,
    overlay_face: Option<OverlayFace>,
    world_scene: Option<WorldScene>,
    args: &Args,
    gate: ActivateGate,
    mode_prefs: Option<ModePrefs>,
    started: Instant,
) -> i32 {
    println!(
        "MODE windowed=1 fullscreen={} activate-gate={} (winit event loop; wall timestamps generated at entry)",
        mode_prefs.is_some(),
        if args.activate_gate_open { "open" } else { "blocked" },
    );
    let event_loop = match EventLoop::builder().build() {
        Ok(el) => el,
        Err(e) => {
            println!("GPU-FAILED stage=event-loop kind={e:?}");
            return EXIT_GPU;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = ClientApp::new(
        driver,
        hud,
        geoset_face,
        overlay_face,
        world_scene,
        args,
        gate,
        mode_prefs,
    );
    if let Err(e) = event_loop.run_app(&mut app) {
        println!("GPU-FAILED stage=run_app kind={e:?}");
        return EXIT_GPU;
    }
    if let Some(why) = app.fail.take() {
        println!("GPU-FAILED stage=window kind={why}");
        return EXIT_GPU;
    }
    let adapter = std::mem::take(&mut app.adapter_label);
    let tally = std::mem::take(&mut app.tally);
    // 退出链在事件循环退场后统一执行（CloseRequested/预算/session-exited 同路）。
    finish_run(
        &mut app.driver,
        &mut app.hud,
        &tally,
        &adapter,
        started,
        app.local_slot,
    )
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------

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
fn run_menu_phase(args: &Args) -> i32 {
    println!("MENU-MODE phase=menu (boot→Title→MainMenu；--map 缺席=菜单相位，原版启动链同序)");
    print_ignored_args(args);
    // 输入脚本 fail-fast 解析（文法与世界相位共用单文法）。
    let schedule = match args.input_script.as_deref().map(parse_input_script) {
        None => None,
        Some(Ok(s)) => Some(s),
        Some(Err(why)) => {
            eprintln!("ARG-ERROR: --input-script {why}");
            return EXIT_USAGE;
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
    war3::menuflow::run(cfg, schedule.as_ref())
}

fn real_main() -> i32 {
    let started = Instant::now();
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };
    // 相位分派（2026-11-16 菜单相位追加；2026-11-18 起实现体=war3::menuflow
    // 统一模块——与 menu_preview 交付 exe 同一源）：`--map` 缺席=菜单相位。
    let Some(map) = args.map.clone() else {
        return run_menu_phase(&args);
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

    // 1. 安装根前检（目录+Game.dll+四 MPQ；名表单一源=ARCHIVE_OPEN_TABLE）。
    let root: PathBuf = match &args.datadir {
        Some(p) => PathBuf::from(p),
        None => exe_dir(),
    };
    if let Some(missing) = install_root_missing(&root) {
        println!(
            "INSTALL-ROOT-ERROR root={} missing={missing}",
            root.display()
        );
        return EXIT_INSTALL_ROOT;
    }
    println!("INSTALL-ROOT root={}", root.display());

    // 2. 装载（LoadSession 单一源；HUD 绑定=GameHost 内部同一接口，E-0209）。
    let session = match LoadSession::new(&map, LoadPolicy::default()).run() {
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
    println!("SESSION-STARTED map={map_name} players={players}");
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
    let (jass_ok, jass_state) = jass_gate_from_source(jass_source.as_ref(), args.jass_gate_closed);
    println!(
        "JASS-GATE state={jass_state} ok={jass_ok} slots={slots} local_slot={}",
        args.local_slot
    );
    let mut driver = FrameDriver::new(
        WorldEntryChain::new(session, slots, args.local_slot),
        ClientHost {
            jass_gate: jass_ok,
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

    // 3.5 脚本引导·装载核期（2026-11-17 断口消除刀；2026-12-04 E-0330 G12）：
    //     有效覆盖序三文件单元→编译→车道安装→AI 供给器安装→config（E-0211 J3：
    //     FUN_6f1e99f0 config 站=装载核调用点 0x6f1c61fb——先于世界启动编排）。
    //     失败/非完成=结构化失败（EXIT_SCRIPT），不进世界启动。
    let ai_audits = match script_bootstrap_stage(&mut driver, &root, &map) {
        Ok(audits) => audits,
        Err(code) => return code,
    };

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
        println!("GATE-CLOSED reason=no-open-gate (trigger source unproven; explicit injection discipline)");
    }

    // 6. 帧循环（入口显式时间戳→FrameInput；模式分派）。
    if args.headless {
        run_headless(
            driver,
            hud,
            geoset_face,
            overlay_face,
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
            world_scene,
            &args,
            gate,
            mode_prefs,
            started,
        )
    }
}

// ---------------------------------------------------------------------------
// 单元测（bin 内纯函数面；行为链集成=tests/game_client_entry.rs 子进程断言）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_cadence_matches_frame_driver_fixed_cadence() {
        // 无头时间戳=入口算术序列，与 frame_driver::fixed_cadence 同式
        //（单一源对拍；0 起每帧 25ms 前进，饱和 i32 上限）。
        use war3::frame_driver::fixed_cadence;
        let frames = fixed_cadence(0, 25, 3);
        let ts: Vec<i32> = frames.iter().map(|f| f.ts_ms).collect();
        assert_eq!(ts, vec![0, 25, 50]);
        assert_eq!(
            (0..3).map(|i| ts_of(i, 25)).collect::<Vec<_>>(),
            ts,
            "入口逐帧生成=frame_driver 批序列"
        );
        assert_eq!(ts_of(u64::MAX, 25), i32::MAX, "饱和上界");
    }

    #[test]
    fn wall_cadence_monotonic_frame_input() {
        let mut c = WallCadence::new();
        let a = c.next_ts();
        let b = c.next_ts();
        assert!(b >= a, "墙钟时间戳非单调：{a} → {b}");
        assert!(a >= 0 && b >= 0, "时间戳非负：{a} → {b}");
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

    #[test]
    fn args_parse_flags_and_optional_map() {
        // `--map` 缺席=菜单相位（合法，2026-11-16 菜单相位）；不再 usage 错。
        let a = parse_args_from(vec!["--headless".to_string()]).expect("菜单相位缺省参数");
        assert!(a.map.is_none() && a.headless);
        let a = parse_args_from(vec![
            "--map".to_string(),
            "m.w3m".to_string(),
            "--headless".to_string(),
            "--frames".to_string(),
            "8".to_string(),
            "--open-gate".to_string(),
            "--jass-gate".to_string(),
            "closed".to_string(),
            "--rate-tier".to_string(),
            "1".to_string(),
            "--slots".to_string(),
            "2".to_string(),
            "--credit".to_string(),
            "64".to_string(),
            "--buffer".to_string(),
            "25".to_string(),
        ])
        .expect("合法参数集");
        assert!(a.headless);
        assert!(a.open_gate);
        assert!(a.jass_gate_closed);
        assert_eq!(a.max_frames, Some(8));
        assert_eq!(a.rate_tier, 1);
        assert_eq!(a.slots, 2);
        assert_eq!(a.credit, 64);
        assert_eq!(a.buffer, 25);
        assert_eq!(
            parse_args_from(vec![
                "--rate-tier".to_string(),
                "3".to_string(),
                "--map".to_string(),
                "m".to_string()
            ])
            .unwrap_err(),
            EXIT_USAGE
        );
        assert_eq!(
            parse_args_from(vec![
                "--bogus".to_string(),
                "--map".to_string(),
                "m".to_string()
            ])
            .unwrap_err(),
            EXIT_USAGE
        );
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
