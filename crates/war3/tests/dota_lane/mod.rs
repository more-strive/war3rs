//! DotA v6.83d 车道共用台架（2026-12-17 自 `dota_tick_e0231` 抽出；走时／酒馆
//! 两套件单源）。
//!
//! 世界启动段：装载策略会话→`scripts\` 回落装载三文件单元→编译→车道安装→
//! config@装载核（完成码 1）→`begin_world`（生效门=车道装成）→main@世界启动期
//! （完成码 1）。先例=`game_client_dota_entry_e0211`。
//!
//! # 两种装载策略（会话地形在场与否）
//!
//! - [`MENU_PLAY_BASE_FILES`]（缺省）：产品菜单 Play 交接同策略
//!   （`bin/game_client/world_build.rs::MENU_PLAY_BASE_FILES`，仅 w3i）——**地形
//!   不进会话**。对账站（`motion_wire::reconcile`）的地图域矩形只在地形在场时
//!   供给（[`crate::world_runtime::motion_wire::supply_map_domain`]）；缺省 cell
//!   下界 0 ⇒ 世界单位负坐标经放置链第①步钳到 0 并写回记录（E-0250 增补五
//!   C11／增补六 C22）。
//! - [`TERRAIN_BASE_FILES`]：同策略＋`war3map.w3e`——会话地形在场，地图域矩形
//!   ＝地形点表首／末记录角坐标。原版在地形恒在场的前提下跑 main（E-0250 增补
//!   五事实Z），这一策略还原该前提，供「位置＝脚本表」断言与上一策略对照。
//!
//! # 宿主读数供给（产品组合根同形=`bin/game_client/client_host.rs`＋`headless.rs`）
//!
//! 开跑站触发源已证（=记录流 0x1c GameReady 类键 0x4009007f·E-0231 沿留闭环），仍沿用产品的显式注入纪律（F3 三站；产品 `--open-gate`）；
//! 族 `+0x48` 值源写方未证（E-0231 未决⑧）——产品 `--timer-clock ts` 供给策略
//! =门开＋读数为帧 ts 算术秒，**显式输入非引擎语义断言**；信用有限（产品缺省
//! 10_000）、速率档 0、缓冲种子 25（产品缺省）。帧节拍=产品固定步 25ms。
//!
//! 根套件须声明 `mod common;` 与
//! `use war3::script_runtime::script_bootstrap;`
//! （2026-12-28 O-4 起编译器/引导模块已迁入 lib），本模块经 `crate::` 引用。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）或 DotA 缺失即 skip（带原因行）；
//! 设置 `WAR3_REQUIRE_DOTA_CORPUS=1` 时缺任一文件必须失败。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use crate::script_bootstrap::{
    install_and_boot_config, load_and_compile_unit, run_main_at_world_start, ChainScriptStore,
    MainOutcome,
};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::script_runtime::boot::{FileStore, BOOT_OP_LIMIT};
use war3::tick_runtime::{DriveReport, HudRefreshCause, WorldTickHost};
use war3::world_entry::{ChainPhase, WorldEntryChain};
use war3::worldclock::ClockEvent;
use war3::worldstart::WorldStartHost;

pub const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// DotA 样本身份（DOTA_STATUS §8 登记值；与先例入口测试同集）。
pub const DOTA_SHA256: &str = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c";

/// DotA 第三脚本成员名（`scripts\war3map.j`，E-0212 增补语料事实）。
pub const DOTA_SCRIPT_MEMBER: &str = "scripts\\war3map.j";

/// 产品缺省读数（`bin/game_client/cli.rs`：credit 10_000／buffer 25／rate_tier 0）。
pub const PRODUCT_CREDIT: u32 = 10_000;
pub const PRODUCT_BUFFER_SEED: i32 = 25;
/// 产品固定帧步（headless.rs：fixed-step=25ms）。
pub const FRAME_MS: i32 = 25;

/// 菜单 Play 交接同策略（产品 `MENU_PLAY_BASE_FILES`：仅 w3i——地形不进会话）。
pub const MENU_PLAY_BASE_FILES: &[&str] = &["war3map.w3i"];

/// 同策略＋地形（`war3map.w3e`）：会话地形在场＝地图域矩形供给的前置。
pub const TERRAIN_BASE_FILES: &[&str] = &["war3map.w3i", "war3map.w3e"];

pub fn missing_corpus(root: &Path, map: &Path) -> Option<PathBuf> {
    [
        "Game.dll",
        "war3.mpq",
        "War3x.mpq",
        "War3xLocal.mpq",
        "War3Patch.mpq",
    ]
    .iter()
    .map(|name| root.join(name))
    .chain(std::iter::once(map.to_owned()))
    .find(|path| !path.is_file())
}

pub fn dota_path() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

/// 语料门＋样本身份断言（各入口共用；缺席返回缺失路径）。
fn corpus_gated(accepted: &[&str]) -> Result<PathBuf, PathBuf> {
    let path = dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &path) {
        return Err(missing);
    }
    let blob = std::fs::read(&path).expect("读 DotA 语料");
    let got = hex(&crate::common::sha256(&blob));
    assert!(
        accepted.contains(&got.as_str()),
        "DotA 样本身份漂移：{got}，本套件登记值 {accepted:?}"
    );
    Ok(path)
}

pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 地图脚本内某 native 的全位置调用站计数（`common::jass_corpus` 机械解析；
/// 只作「脚本确有该登记面」的存在性依据，不推可达性）。
pub fn script_call_sites(text: &str, native: &str) -> usize {
    crate::common::jass_corpus::jass_functions(text)
        .values()
        .flatten()
        .map(|line| {
            crate::common::jass_corpus::call_site_names(line)
                .into_iter()
                .filter(|name| *name == native)
                .count()
        })
        .sum()
}

/// 产品 `ClientHost` 同形宿主：worldstart 门全放行（生效门=车道装成）＋tick
/// 读数=`--timer-clock ts` 供给策略（定时器域门开、[timer+0x48] 值源=帧 ts
/// 算术秒，帧前逐帧供给）。Idle 下游门（`cgameui_present`）沿产品缺省关。
#[derive(Debug, Clone)]
pub struct DotATickHost {
    /// JASS 会话门（先例入口测试 `LaneGateHost` 同规则：取车道装成）。
    pub jass: bool,
    /// 命令缓冲信用余额（有限——PAUSED 回充形态要求宿主信用有限）。
    pub credit: u32,
    /// 族 +0x48 刷新读数当前值。
    pub now_sec: f32,
    pub motion_enabled: bool,
    pub game_ticks_pumped: usize,
    pub hud_refreshes: usize,
}

impl WorldStartHost for DotATickHost {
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
        self.jass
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

impl WorldTickHost for DotATickHost {
    fn use_unit_walk_for_point_orders(&self) -> bool {
        self.motion_enabled
    }
    fn cgameui_present(&mut self) -> bool {
        self.motion_enabled
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.motion_enabled
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.motion_enabled
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(FRAME_MS)
    }
    fn command_pump(&mut self, _event: ClockEvent) {
        self.game_ticks_pumped += 1;
    }
    fn hud_refresh(&mut self, _cause: HudRefreshCause) {
        self.hud_refreshes += 1;
    }
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
}

/// 产品 headless 帧循环同形的一帧（headless.rs：相机补间固定步→`--timer-clock
/// ts` 读数→push_frame）。镜头结果不在台架断言（归开局镜头面）。
pub fn push_frame(chain: &mut WorldEntryChain, host: &mut DotATickHost, ts_ms: i32) -> DriveReport {
    chain.camera_step_dt(FRAME_MS as f32 / 1000.0);
    host.now_sec = ts_ms as f32 / 1000.0;
    chain.frame(host, ts_ms).expect("frame 驱动")
}

/// 世界启动段完成后的车道（链相位 WorldInitialized、走时门未开）。
pub struct Booted {
    pub chain: WorldEntryChain,
    pub host: DotATickHost,
    /// 地图脚本 `scripts\war3map.j` 原文（脚本侧机械依据的输入）。
    pub script: String,
}

/// 语料缺席时返回缺失路径（调用方按严格模式决定 skip 或失败）。
/// 策略缺省＝菜单 Play 交接同策略（[`MENU_PLAY_BASE_FILES`]）。
pub fn boot_dota_lane() -> Result<Booted, PathBuf> {
    boot_dota_lane_with(LoadPolicy {
        base_files: MENU_PLAY_BASE_FILES,
    })
}

#[allow(dead_code)]
pub fn bind_unit_profile(chain: &mut WorldEntryChain) {
    use war3::mapload::MapArchive;
    use war3::objdb::{EffectChain, UnitObjDb};

    let root = Path::new(CORPUS);
    let path = dota_path();
    let mut map = MapArchive::open(&path).expect("DotA archive");
    let (profile, bands) = war3::objtxt::load_unit_profile(root, Some(&mut map));
    assert!(bands > 0);
    let mut install = EffectChain::open(root).expect("installation archives");
    let db = UnitObjDb::load_effective(&mut install, Some(&path)).expect("unit database");
    chain.set_txt_tables(profile);
    chain.set_unit_obj_db(std::sync::Arc::new(db));
}

/// 指定装载策略的世界启动段（其余同 [`boot_dota_lane`]）。
pub fn boot_dota_lane_with(policy: LoadPolicy) -> Result<Booted, PathBuf> {
    boot_with_corpus(policy, &[DOTA_SHA256])
}

/// E-0323 双身份。仅用于开局选集与 HUD，脚本字节钉仍限原样本。
pub fn boot_opening_hud() -> Result<Booted, PathBuf> {
    boot_with_corpus(
        LoadPolicy {
            base_files: MENU_PLAY_BASE_FILES,
        },
        &[
            DOTA_SHA256,
            "326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495",
        ],
    )
}

fn boot_with_corpus(policy: LoadPolicy, accepted: &[&str]) -> Result<Booted, PathBuf> {
    let path = corpus_gated(accepted)?;

    // ① 装载策略会话（缺省＝菜单 Play 交接同策略）→车道装成→config@装载核。
    let session = match LoadSession::new(&path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 装载策略应起会话，得 {other:?}"),
    };
    assert_eq!(session.player_count_declared(), Some(10));
    let slots = NonZeroUsize::new(10).expect("槽数");
    let mut chain = WorldEntryChain::new(session, slots, 1);
    let map_str = path.to_str().expect("路径 UTF-8").to_string();
    let store = ChainScriptStore::open(Path::new(CORPUS), &path).expect("脚本档链开档");
    let unit =
        load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元（scripts\\ 回落）");
    let script = store
        .read(DOTA_SCRIPT_MEMBER)
        .unwrap_or_else(|| panic!("地图档成员 {DOTA_SCRIPT_MEMBER} 应在档"));
    let script = String::from_utf8(script).expect("DotA 脚本 UTF-8");
    let report = install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    assert_eq!(report.exit_code, 1, "config 完成码==1（EAX==1，E-0211 J3）");
    assert!(chain.script_lane_installed(), "脚本车道装成");

    // ② 世界启动编排（生效门=车道装成）→ main@世界启动期（完成码==1）。
    let mut host = DotATickHost {
        jass: chain.script_lane_installed(),
        credit: PRODUCT_CREDIT,
        now_sec: 0.0,
        motion_enabled: false,
        game_ticks_pumped: 0,
        hud_refreshes: 0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("生效门取车道——DotA 应过世界启动编排终门");
    assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    assert!(
        matches!(
            main,
            MainOutcome::Completed { exit_code: 1, dispatched, .. }
                if (1..=BOOT_OP_LIMIT).contains(&dispatched)
        ),
        "DotA main 应在启动预算内完成：{main:?}"
    );
    assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);
    Ok(Booted {
        chain,
        host,
        script,
    })
}

/// 只取地图脚本原文（语料门同上；不起会话——纯脚本对拍用）。
pub fn read_dota_script() -> Result<String, PathBuf> {
    let path = corpus_gated(&[DOTA_SHA256])?;
    let store = ChainScriptStore::open(Path::new(CORPUS), &path).expect("脚本档链开档");
    let script = store
        .read(DOTA_SCRIPT_MEMBER)
        .unwrap_or_else(|| panic!("地图档成员 {DOTA_SCRIPT_MEMBER} 应在档"));
    Ok(String::from_utf8(script).expect("DotA 脚本 UTF-8"))
}

pub fn skip_or_fail(missing: PathBuf) {
    assert!(
        std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref() != Some("1".as_ref()),
        "严格验收缺少语料：{}",
        missing.display()
    );
    eprintln!("SKIP_ENV 缺少语料：{}", missing.display());
}

/// 三站显式注入开门（产品 `--open-gate` 同形；F3 合法链 NONE→JOINED→3→PLAYING）
/// ＋缓冲种子（产品缺省 25）。
pub fn open_tick_gate(chain: &mut WorldEntryChain, host: &mut DotATickHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert_eq!(
        chain.net_join(host, 0, 1, true, &desc, 1, 7),
        Ok(true),
        "加入站 FUN_6f3107d0（full 形）→JOINED"
    );
    assert_eq!(
        chain.net_event_state3(host, 0, 1),
        Ok(true),
        "状态 3 站 FUN_6f310990"
    );
    assert_eq!(
        chain.net_event_playing(host, 0, 1),
        Ok(true),
        "开跑站 FUN_6f310900→PLAYING（走时门开）"
    );
    chain.world_mut().session.records[0].cmd_buffer_0284 = PRODUCT_BUFFER_SEED;
}

/// 活性脚本单位数（removed 旗行口径的世界单位）。
pub fn script_units_active(chain: &WorldEntryChain) -> usize {
    chain.world_state().script_units.units.len()
}
