//! B8 正式入口的复刻（对照 `crates/war3/tests/melee_parity_e2e_b8.rs` 的
//! `b8_open`／`EffectiveStore`／`ExecHost`／帧循环首三行）。
//!
//! 那边都是文件私有项，本窗不改它（任务书：不碰 `melee_parity_*` 既有断言），故在此
//! 复刻同一调用序；一致性由主文件 `stopmap_entry_matches_b8_formal_entry` 以源码锚行
//! 机械核（锚行同时出现在 B8 源与本套件源里）。
//!
//! 与 B8 的有意差异（均不在入口序）：
//! - 引导站未完成时**不 panic**，返回 [`OpenStop`]＋链本体（journal 可落盘——停点本身
//!   就是对拍面，B8「不假开局」纪律照守：未完成不开跑站、不进帧循环）；
//! - 会话域显式注入多一项可选的「电脑控制者」槽（写 `players_state[槽].controller`
//!   ＝`SetPlayerController` 写域记录，`GetPlayerController` 读序第一）；
//! - **AI 三文件单元供给面**（E-0330 G12，R87 派刀输入 1）：车道装入后经
//!   [`WorldEntryChain::set_ai_script_source`] 安装生产同源供给器（`#[path]` 引入
//!   `script_bootstrap` 的 `ChainScriptStore`+`StoreAiUnitSource`——与 `game_client`
//!   正式入口同一模块、同一 E-0130 生效序；R88 测试已验证形）。主脚本装配仍沿 B8
//!   复刻的 [`EffectiveStore`]+[`compile`]（同一覆盖序的测试侧形：地图档链首＋安装根
//!   键降序；差异仅在代码路径与审计面，非文件优先序）。

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::jass::{EXIT_COMPLETED, EXIT_FUNC_NOT_FOUND};
use war3::mapload::MapArchive;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::netcmd::chain::{ChainRecord, EVENT_FLAG_PARSED};
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::stream_vm::VmError;
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

/// 生产 AI 三文件单元供给器（E-0330 G12）：`#[path]` 双编译引入（R88
/// `game_client_ai_g12_e0330` 同法——模块不入 lib，`ChainScriptStore` 查找序
/// ＝地图档链首 E-0098＋安装根键降序 E-0044/E-0130）。
#[path = "../../src/bin/game_client/script_bootstrap.rs"]
pub mod script_bootstrap;

pub const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 帧参数（B8 同值）：25ms 步。
pub const FRAME_MS: i32 = 25;

pub use super::dump::{F_CONFIG, F_GATE, F_INIT, F_MAIN, F_WORLD};

/// 从 MPQ 档内提取地图到临时盘（B8 `extract_map` 同式；临时名前缀换 `stopmap_`，
/// 序号路径防并行互踩）。
pub fn extract_map(archive: &str, inner: &str, tag: &str) -> Option<PathBuf> {
    let p = Path::new(CORPUS).join(archive);
    if !p.exists() {
        eprintln!("SKIP_ENV 语料缺席：{archive}");
        return None;
    }
    let mut arch = Archive::open(&p).ok()?;
    let crypt = CryptTable::new();
    let bytes = arch.read_file(&crypt, inner.as_bytes()).ok()?;
    let tmp = std::env::temp_dir().join(format!("stopmap_{tag}_{}.w3m", std::process::id()));
    std::fs::write(&tmp, &bytes).expect("临时盘写入");
    Some(tmp)
}

/// 生效三文件单元（`EffectiveStore` 同覆盖序）：供语料闭包事实（`stopmap::corpus`）
/// 机械计数用；调用方用完删临时盘。
pub fn script_unit(
    archive: &str,
    inner: &str,
    tag: &str,
) -> Option<war3::script_runtime::boot::ScriptUnit> {
    let map = extract_map(archive, inner, tag)?;
    let store = EffectiveStore::open(&map);
    let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元装载失败");
    let _ = std::fs::remove_file(&map);
    Some(unit)
}

/// 语料供给＝生效覆盖序（B8 `EffectiveStore` 同式：地图档链首＋安装根键降序）。
pub struct EffectiveStore {
    map: RefCell<MapArchive>,
    game: Vec<(&'static str, RefCell<Archive>)>,
    crypt: CryptTable,
}

impl EffectiveStore {
    pub fn open(map_path: &Path) -> Self {
        let root = Path::new(CORPUS);
        let mut game = Vec::new();
        for (name, _k, _f) in war3::loader::installroot::ARCHIVE_OPEN_TABLE.iter() {
            let name: &str = name;
            let arch = Archive::open(&root.join(name)).expect("安装根档开档");
            game.push((name, RefCell::new(arch)));
        }
        game.reverse();
        EffectiveStore {
            map: RefCell::new(MapArchive::open(map_path).expect("HM3W 开档失败")),
            game,
            crypt: CryptTable::new(),
        }
    }
}

impl FileStore for EffectiveStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        let nb = name.as_bytes();
        for (_, a) in &self.game {
            if let Ok(bytes) = a.borrow_mut().read_file(&self.crypt, nb) {
                return Some(bytes);
            }
        }
        None
    }
}

/// 三文件编译（B8 `b8_open` 首段同式：`is_native`＝NATIVE_TABLE 查询闭包）。第四元＝
/// 编译期界外构造清单（`CompileOutput.unsupported`——B8 入口直接丢弃；此处带回入表）。
pub fn compile(
    store: &EffectiveStore,
) -> (
    war3::script_runtime::boot::ScriptUnit,
    Vec<u32>,
    Vec<String>,
    Vec<super::super::compiler::CompileUnsupported>,
) {
    use super::super::compiler::{compile_unit, CompileOptions, SourceFile};
    let unit = boot::load_script_unit(store, "war3map.j").expect("三文件单元装载失败");
    let text = |b: &[u8]| std::str::from_utf8(b).expect("语料 UTF-8").to_string();
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &text(&unit.common_j),
            },
            SourceFile {
                name: "blizzard.j",
                text: &text(&unit.blizzard_j),
            },
            SourceFile {
                name: "war3map.j",
                text: &text(&unit.third),
            },
        ],
        &opts,
    )
    .expect("全量编译失败");
    (unit, out.words, out.symbol_names, out.unsupported)
}

/// B8 `ExecHost` 同式（读数面全开＋命令链信用恒供 50B）。
pub struct ExecHost {
    pub paused_04c: bool,
    pub now_sec: f32,
}

impl WorldStartHost for ExecHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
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
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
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

impl war3::tick_runtime::WorldTickHost for ExecHost {
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.paused_04c
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(50)
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

/// 引导站未至完成（不假开局；停点本身＝对拍面）。`Err`＝产品结构化失败（journal 另有
/// `HostRun` 行承载）；`Ok(码)`＝VM 出口码≠完成码 1（journal 另有 `HostRun` 行承载）；
/// 世界启动／开跑站链**无 journal 条目**，落盘面按本变体造行。
#[derive(Debug)]
pub enum OpenStop {
    Init(Result<u32, VmError>),
    Config(Result<u32, VmError>),
    WorldStart(String),
    /// main 未至完成：`Ok(码)`＝非完成码；`Err`＝结构化停。
    Main(Result<u32, VmError>),
    /// 开跑站链未全过。
    Gate,
}

impl OpenStop {
    /// 停点所在站的帧号（调用方据此补末站标记与 AI 采样）。
    pub fn frame(&self) -> i32 {
        match self {
            OpenStop::Init(_) => F_INIT,
            OpenStop::Config(_) => F_CONFIG,
            OpenStop::WorldStart(_) => F_WORLD,
            OpenStop::Main(_) => F_MAIN,
            OpenStop::Gate => F_GATE,
        }
    }
}

/// 引导完成（main 码 1＋开跑站链全过）。
pub struct Opened {
    pub chain: WorldEntryChain,
    pub main_code: u32,
    /// AI 三文件单元供给审计句柄（G12 供给器移交 `Box` 前留存；驱动回调填充
    /// ——快照＝已供给单元的逐文件来源，见 `AiUnitAudit`）。
    pub ai_audit: script_bootstrap::AiUnitAuditLog,
}

/// 一次按名运行的结局折叠：完成＝`None`；否则 `Some(Err(e))`／`Some(Ok(出口码))`／
/// 名查不中＝`Some(Ok(EXIT_FUNC_NOT_FOUND))`（引擎返回码 5，与 journal `HostRun{ran:false}`
/// 同指）。车道未安装＝`None` 入参，属装配错而非脚本停点，照 B8 panic。
fn run_stop(outcome: Option<RunOutcome>) -> Option<Result<u32, VmError>> {
    match outcome {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) if exit.code == EXIT_COMPLETED => None,
        Some(RunOutcome::Ran { result, .. }) => Some(result.map(|exit| exit.code)),
        Some(RunOutcome::FuncNotFound { .. }) => Some(Ok(EXIT_FUNC_NOT_FOUND)),
        None => panic!("车道未安装（装配错，非脚本停点）"),
    }
}

/// B8 `b8_open` 同序引导。`computer`＝(槽, `MAP_CONTROL_COMPUTER`) 显式注入（B8 原注入
/// 之后追加）；`on_stage(帧号, &mut 链)` 在每站**进入前**各调一次（落盘面据此标 journal
/// 帧归属）；`main` 站另在**完成后**再调一次 `F_MAIN`（同帧号——落盘面在该点采 AI 状态，
/// `StartMeleeAI` 在 main 内置位的状态据此归到 `boot:main`）。返回 `Err((链, 停点))`＝
/// 未至完成（此时调用方自按停点变体补一次末站标记）。
#[allow(clippy::type_complexity)]
pub fn open(
    host: &mut (impl WorldStartHost + war3::tick_runtime::WorldTickHost),
    map_tmp: &Path,
    words: Vec<u32>,
    symbol_names: Vec<String>,
    computer: Option<(i32, i32)>,
    init_out: &mut Vec<Result<war3::script_runtime::stream_vm::VmExit, VmError>>,
    mut on_stage: impl FnMut(i32, &mut WorldEntryChain),
    tag: &str,
) -> Result<Opened, (WorldEntryChain, OpenStop, script_bootstrap::AiUnitAuditLog)> {
    let session = match game_session::LoadSession::new(map_tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("{tag} 会话应成功，得 {other:?}"),
    };
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    chain
        .install_script_lane(words, symbol_names)
        .expect("车道装载");
    // AI 三文件单元供给面（E-0330 G12；R87 派刀输入 1）：生产同源供给器在车道装入
    // 后、config 前安装（`install_and_boot_config_with_ai` 同序）。移交 `Box` 前留存
    // 审计句柄——驱动回调逐请求填充，跑后快照即脚本来源读数。开档失败＝装配错
    // （与 EffectiveStore「安装根档开档」同口径 panic，非脚本停点）。
    let ai_store = script_bootstrap::ChainScriptStore::open(Path::new(CORPUS), map_tmp)
        .expect("AI 供给档链开档（E-0130 生效序）");
    let ai_source = script_bootstrap::StoreAiUnitSource::new(ai_store);
    let ai_audit = ai_source.audit_log();
    chain.set_ai_script_source(Box::new(ai_source));
    on_stage(F_INIT, &mut chain);
    if let Some(stop) = run_stop(chain.script_run_named("<init>", false)) {
        return Err((chain, OpenStop::Init(stop), ai_audit));
    }
    on_stage(F_CONFIG, &mut chain);
    let config = chain.script_boot_config();
    // 〈init〉链逐函数结局（run_init=true；不落 journal、引擎形不设门）——出参带回入表
    // （后续站失败时也不丢）。
    *init_out = match &config {
        Some(RunOutcome::Ran { init_results, .. }) => init_results.clone(),
        _ => Vec::new(),
    };
    if let Some(stop) = run_stop(config) {
        return Err((chain, OpenStop::Config(stop), ai_audit));
    }
    // 会话域显式输入（melee 口径：双槽 PLAYING+race 对齐+TFT 版本）——B8 同式；
    // computer＝追加的电脑控制者槽。
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let host = exec.core.map_host_mut();
        host.slot_states.insert(0, 1);
        host.slot_states.insert(1, 1);
        host.races.insert(0, 1);
        host.races.insert(1, 2);
        host.version = Some(1);
        if let Some((slot, control)) = computer {
            // 写域＝`SetPlayerController` 同记录（`GetPlayerController` 读序第一；
            // 经 `session_controllers` 注入会被 config/main 期间由别的写方
            // `or_default()` 建出的记录〔controller 缺省 0〕遮蔽——实测）。
            host.players_state.entry(slot).or_default().controller = control;
        }
    }
    chain.register_tick_handlers();
    on_stage(F_WORLD, &mut chain);
    // 世界启动与开跑站链走产品记录流（E-0231：0x10 GameCreate / 0x1b
    // GameStart / 0x1c GameReady）；join 参数与槽位为显式 harness 输入。
    chain.set_chain_join(war3::world_entry::ChainJoin {
        descriptor: [0u32; DESCRIPTOR_DWORDS],
        net_a: 1,
        net_b: 7,
    });
    chain.push_command_record(
        ChainRecord::new(0x10, 1u32.to_le_bytes().to_vec(), 0, false)
            .with_event_flags(EVENT_FLAG_PARSED),
    );
    if let Err(e) = chain.frame(host, 0) {
        return Err((chain, OpenStop::WorldStart(format!("0x10 {e:?}")), ai_audit));
    }
    chain.push_command_record(ChainRecord::new(
        0x1b,
        1u32.to_le_bytes().to_vec(),
        0,
        false,
    ));
    if let Err(e) = chain.frame(host, 0) {
        return Err((chain, OpenStop::WorldStart(format!("0x1b {e:?}")), ai_audit));
    }
    match chain.service_world_start_request(host, true, 0, 0) {
        Some(Ok(live)) if live.world_initialized => {}
        Some(Ok(_)) => {
            return Err((
                chain,
                OpenStop::WorldStart("world not initialized".into()),
                ai_audit,
            ))
        }
        Some(Err(e)) => {
            return Err((chain, OpenStop::WorldStart(format!("{e:?}")), ai_audit))
        }
        None => {
            return Err((
                chain,
                OpenStop::WorldStart("0x1b request missing".into()),
                ai_audit,
            ))
        }
    }
    on_stage(F_MAIN, &mut chain);
    if let Some(stop) = run_stop(chain.script_run_named("main", false)) {
        return Err((chain, OpenStop::Main(stop), ai_audit));
    }
    on_stage(F_MAIN, &mut chain);
    // 开跑站链（0x1c GameReady 记录→PLAYING；E-0231 触发源闭合）。
    on_stage(F_GATE, &mut chain);
    chain.push_command_record(ChainRecord::new(
        0x1c,
        1u32.to_le_bytes().to_vec(),
        0,
        false,
    ));
    let frame = chain.frame(host, 0);
    if frame.is_err() || !chain.world().clock_gate_open() {
        return Err((chain, OpenStop::Gate, ai_audit));
    }
    Ok(Opened {
        chain,
        main_code: EXIT_COMPLETED,
        ai_audit,
    })
}
