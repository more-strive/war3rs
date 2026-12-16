//! game_client DotA v6.83d 走时面验收（DOTA-TICK-W，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §2 行「持续走时、玩家输入、游戏循环」的**走时
//! 部分**＝§7 建议验证顺序第 1 步「开局与走时」的「时间推进、计时器回调」。
//! 先例=`game_client_dota_entry_e0211`（严格模式：装载核→WorldInitialized→
//! main 完成码 1 即止，明注「走时门未开」）；本测接着把走时门打开并推帧。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **E-0231 事实D**（世界时间语义 FUN_6f30ff00 体级）：开跑门
//!   `[env+0x278]<4→return`（走时门早退先于时间戳更新）；帧增量
//!   `delta=ts−[env+0x224c]`；`while 25<[env+0x2250]` 每 turn 扣 25/25（命令
//!   缓冲 `[env+0x284]` 不足 25 才补给 FUN_6f310f20）→ PLAYING 按
//!   `{3,4,5}[速率档]×因子` 以 5ms 子步派发 CNetEventGameTick，每子步
//!   `[env+0x1c70]+=5`。
//! - **E-0231 事实F**（F1/F3）：走时门唯一写方 SetGameState FUN_6f312740；
//!   合法链 NONE→JOINED→3→PLAYING——开跑站 FUN_6f310900（回调 kind==1 直置 4）。
//! - **E-0231 事实G/H**：GameTick handler→定时器管理器域门
//!   `[DAT_6fbb82bc+0x38]==0`；命令缓冲信用=补给步。
//! - **E-0231 v..ad 轮事实J/K＋E-0211 增补Q（P① 定谳）**：JASS tick 无独立
//!   执行站——TimerStart 自订阅→GameTick→四族→族1 fire→分发站 FUN_6f27b0b0→
//!   fire→动作环；执行域车道在场=定时器管理器域由执行域单一推进（形状域不双步）。
//! - **E-0211 J3**：main 完成码==1（先例入口测试已钉；本测前置条件）。
//!
//! # 宿主读数供给（产品组合根同形=`bin/game_client/client_host.rs`＋`headless.rs`）
//!
//! 开跑站触发源未证面沿用产品的**显式注入纪律**（F3 三站；产品 `--open-gate`）；
//! 族 `+0x48` 值源写方未证（E-0231 未决⑧）——产品 `--timer-clock ts` 供给策略
//! =门开＋读数为帧 ts 算术秒，**显式输入非引擎语义断言**；信用有限（产品缺省
//! 10_000）、速率档 0、缓冲种子 25（产品缺省）。帧节拍=产品固定步 25ms。
//!
//! # 边界
//!
//! - 只验走时：**不宣称可玩/可操作**——玩家输入、持续呈现、镜头目标/边界、
//!   酒馆/选人面均不在本测（`playability()` 恒假照断）。
//! - 计时器回调的脚本侧行为只断言「指定样本实跑的机械读数」（脚本侧依据=地图
//!   `scripts\war3map.j` 的登记调用站计数，机械解析）；回调撞未转录 native＝
//!   结构化停如实列出（`VmError`／`EvalBlocked`），不猜测回退。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）或 DotA 缺失即 skip（带原因行）。
//! 单独验收时设置 WAR3_REQUIRE_DOTA_CORPUS=1，缺少任一文件必须失败。
//! 逐帧读数在 `--nocapture` 下输出（`GATE-OPENED`／`TICK`／`CALLBACKS` 行）。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use script_bootstrap::{
    install_and_boot_config, load_and_compile_unit, run_main_at_world_start, ChainScriptStore,
    MainOutcome,
};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::script_runtime::boot::{FileStore, BOOT_OP_LIMIT};
use war3::script_runtime::tick_exec::FireTarget;
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::tick_runtime::{DriveReport, HudRefreshCause, JournalOp, WorldTickHost};
use war3::world_entry::{ChainPhase, WorldEntryChain};
use war3::worldclock::ClockEvent;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// DotA 样本身份（DOTA_STATUS §8 登记值；与先例入口测试同集）。
const DOTA_SHA256: &str = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c";

/// DotA 第三脚本成员名（`scripts\war3map.j`，E-0212 增补语料事实）。
const DOTA_SCRIPT_MEMBER: &str = "scripts\\war3map.j";

/// 产品缺省读数（`bin/game_client/cli.rs`：credit 10_000／buffer 25／rate_tier 0）。
const PRODUCT_CREDIT: u32 = 10_000;
const PRODUCT_BUFFER_SEED: i32 = 25;
/// 产品固定帧步（headless.rs：fixed-step=25ms）。
const FRAME_MS: i32 = 25;
/// E-0231 事实D：每 turn 子步数＝`DAT_6fb69460={3,4,5}[档 0]`×因子 1。
const SUB_STEPS_PER_TURN: i32 = 3;
/// E-0231 事实D（增补②）：每子步 `[env+0x1c70]+=5`。
const GAME_MS_PER_SUB_STEP: i32 = 5;
/// 门关基线帧数（走时门开前先推几帧，钉「门关时钟早退」）。
const CLOSED_FRAMES: usize = 3;
/// 门开后推进帧数（与门关帧数合成走时窗口）。
const GATED_FRAMES: usize = 24;

fn missing_corpus(root: &Path, map: &Path) -> Option<PathBuf> {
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

fn dota_path() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 地图脚本内某 native 的全位置调用站计数（`common::jass_corpus` 机械解析；
/// 只作「脚本确有该登记面」的存在性依据，不推可达性）。
fn script_call_sites(text: &str, native: &str) -> usize {
    common::jass_corpus::jass_functions(text)
        .values()
        .flatten()
        .map(|line| {
            common::jass_corpus::call_site_names(line)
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
struct DotATickHost {
    /// JASS 会话门（先例入口测试 `LaneGateHost` 同规则：取车道装成）。
    jass: bool,
    /// 命令缓冲信用余额（有限——PAUSED 回充形态要求宿主信用有限）。
    credit: u32,
    /// 族 +0x48 刷新读数当前值。
    now_sec: f32,
    game_ticks_pumped: usize,
    hud_refreshes: usize,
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
/// ts` 读数→push_frame）。镜头结果本测不断言（归开局镜头面）。
fn push_frame(chain: &mut WorldEntryChain, host: &mut DotATickHost, ts_ms: i32) -> DriveReport {
    chain.camera_step_dt(FRAME_MS as f32 / 1000.0);
    host.now_sec = ts_ms as f32 / 1000.0;
    chain.frame(host, ts_ms).expect("frame 驱动")
}

/// 本帧 journal 切片内的脚本执行读数。
#[derive(Debug, Clone, Default)]
struct FrameScripts {
    /// `ScriptTick` 摘要条数（=执行域车道真步进的子步数）。
    script_ticks: usize,
    /// 形状域 `TimerFired` 边数（车道在场应恒 0）。
    shape_timer_fired: u32,
}

impl FrameScripts {
    fn of(chain: &WorldEntryChain, journal_from: usize) -> Self {
        let mut out = FrameScripts::default();
        for e in &chain.ticks().journal()[journal_from..] {
            match e.op {
                JournalOp::ScriptTick { .. } => out.script_ticks += 1,
                JournalOp::TimerFired { .. } => out.shape_timer_fired += 1,
                _ => {}
            }
        }
        out
    }
}

/// 本帧族 fire 的聚合读数（审计面；`--nocapture` 逐帧输出）。
#[derive(Debug, Clone, Default)]
struct FireDigest {
    /// 族1（JASS 面）fire 数。
    family1: u32,
    /// 族2/3/4 fire 数。
    other_family: u32,
    /// TimerStart 自订阅通路（`FireTarget::Timer`）。
    timer_path: u32,
    /// TimerEvent 订阅通路（`FireTarget::Trigger`）。
    trigger_path: u32,
    /// AI 线程定时（非 JASS 订阅面）。
    ai_thread: u32,
    /// 族1 周期位重臂数。
    rearmed: u32,
    /// 动作环执行条数。
    actions_run: u32,
    /// 动作执行结构化失败数（`VmError`）。
    action_errors: u32,
    /// 分发站结果分布（触发器通路；键=结果类，值=条数）。
    outcomes: BTreeMap<String, u32>,
    /// 结构化失败明细（去重）。
    errors: Vec<String>,
}

impl FireDigest {
    fn of(chain: &WorldEntryChain) -> Self {
        let mut d = FireDigest::default();
        for fire in chain
            .last_script_ticks()
            .iter()
            .flat_map(|r| r.fires.iter())
        {
            if fire.family == 0 {
                d.family1 += 1;
                if fire.rearmed {
                    d.rearmed += 1;
                }
            } else {
                d.other_family += 1;
            }
            let path = match fire.target {
                Some(FireTarget::Timer { .. }) => {
                    d.timer_path += 1;
                    "timer"
                }
                Some(FireTarget::Trigger { .. }) => {
                    d.trigger_path += 1;
                    "trigger"
                }
                Some(FireTarget::AiThread { .. }) => {
                    d.ai_thread += 1;
                    "ai-thread"
                }
                None => "bare",
            };
            if let Some(outcome) = &fire.dispatch {
                let key = match outcome {
                    DispatchOutcome::TriggerNotResolved => "unresolved".to_string(),
                    DispatchOutcome::Disabled => "disabled".to_string(),
                    DispatchOutcome::PendingDecrement { .. } => "pending-decrement".to_string(),
                    DispatchOutcome::SourceInvalid => "source-invalid".to_string(),
                    DispatchOutcome::EvalBlocked { what, anchor } => {
                        format!("eval-blocked:{what}@{anchor:#x}")
                    }
                    DispatchOutcome::Fired(f) => format!(
                        "fired(evaluated={} passed={} kind_gate={})",
                        f.evaluated, f.eval_passed, f.kind_gate_open
                    ),
                };
                *d.outcomes.entry(format!("{path}:{key}")).or_default() += 1;
            }
            d.actions_run += fire.action_runs.len() as u32;
            for (_, result) in &fire.action_runs {
                if let Err(e) = result {
                    d.action_errors += 1;
                    let text = format!("{e:?}");
                    if !d.errors.contains(&text) {
                        d.errors.push(text);
                    }
                }
            }
        }
        d
    }

    fn eval_blocked(&self) -> u32 {
        self.outcomes
            .iter()
            .filter(|(k, _)| k.contains("eval-blocked"))
            .map(|(_, v)| *v)
            .sum()
    }

    fn add(&mut self, other: &FireDigest) {
        self.family1 += other.family1;
        self.other_family += other.other_family;
        self.timer_path += other.timer_path;
        self.trigger_path += other.trigger_path;
        self.ai_thread += other.ai_thread;
        self.rearmed += other.rearmed;
        self.actions_run += other.actions_run;
        self.action_errors += other.action_errors;
        for (k, v) in &other.outcomes {
            *self.outcomes.entry(k.clone()).or_default() += v;
        }
        for e in &other.errors {
            if !self.errors.contains(e) {
                self.errors.push(e.clone());
            }
        }
    }

    fn line(&self) -> String {
        format!(
            "f1={} other={} timer_path={} trigger_path={} ai_thread={} rearmed={} actions_run={} action_errors={} eval_blocked={} outcomes={:?} errors={:?}",
            self.family1,
            self.other_family,
            self.timer_path,
            self.trigger_path,
            self.ai_thread,
            self.rearmed,
            self.actions_run,
            self.action_errors,
            self.eval_blocked(),
            self.outcomes,
            self.errors
        )
    }
}

/// 触发器对象计数连续性（E-0211 增补P M②/M⑤：点火头 `[trig+0x58]++`、评估
/// 过执行门后 `[trig+0x5c]++`）——窗口内同一触发器的观测序列须逐次 +1，即
/// 对象状态随游戏时间单调前进（「世界状态随时间前进」的对象级读数）。
#[derive(Debug, Default)]
struct CounterTrack {
    /// 触发器句柄 →（上次求值计数，观测次数）。
    eval: BTreeMap<i32, (u32, u32)>,
    /// 触发器句柄 →（上次执行计数，观测次数）。
    exec: BTreeMap<i32, (u32, u32)>,
    breaks: Vec<String>,
}

impl CounterTrack {
    fn observe(&mut self, chain: &WorldEntryChain, ts: i32) {
        fn bump(
            map: &mut BTreeMap<i32, (u32, u32)>,
            key: i32,
            count: u32,
            what: &str,
            ts: i32,
            breaks: &mut Vec<String>,
        ) {
            match map.get_mut(&key) {
                Some((last, seen)) => {
                    if (*last).wrapping_add(1) != count {
                        breaks.push(format!(
                            "ts={ts} trigger={key} {what} {last}→{count}（非 +1）"
                        ));
                    }
                    *last = count;
                    *seen += 1;
                }
                None => {
                    map.insert(key, (count, 1));
                }
            }
        }
        for fire in chain
            .last_script_ticks()
            .iter()
            .flat_map(|r| r.fires.iter())
        {
            let (Some(FireTarget::Trigger { trigger, .. }), Some(DispatchOutcome::Fired(f))) =
                (fire.target, &fire.dispatch)
            else {
                continue;
            };
            bump(
                &mut self.eval,
                trigger,
                f.eval_count_058,
                "eval_count_058",
                ts,
                &mut self.breaks,
            );
            if f.evaluated && f.eval_passed {
                bump(
                    &mut self.exec,
                    trigger,
                    f.exec_count_05c,
                    "exec_count_05c",
                    ts,
                    &mut self.breaks,
                );
            }
        }
    }
}

struct Booted {
    chain: WorldEntryChain,
    host: DotATickHost,
    /// 地图脚本 `TimerStart` 调用站数。
    timer_start_sites: usize,
    /// 地图脚本 `TriggerRegisterTimerEvent` 调用站数。
    trigger_timer_sites: usize,
}

/// 语料缺席时返回缺失路径（调用方按严格模式决定 skip 或失败）。
fn boot_dota_lane() -> Result<Booted, PathBuf> {
    let path = dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &path) {
        return Err(missing);
    }
    let blob = std::fs::read(&path).expect("读 DotA 语料");
    let got = hex(&common::sha256(&blob));
    assert_eq!(
        got, DOTA_SHA256,
        "DotA 样本身份漂移（DOTA_STATUS §8 登记值；新身份须先登记）"
    );

    // ① 最小装载策略会话（菜单 Play 交接同策略）→车道装成→config@装载核。
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    let session = match LoadSession::new(&path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 最小装载策略应起会话，得 {other:?}"),
    };
    assert_eq!(session.player_count_declared(), Some(10));
    let slots = NonZeroUsize::new(10).expect("槽数");
    let mut chain = WorldEntryChain::new(session, slots, 1);
    let map_str = path.to_str().expect("路径 UTF-8").to_string();
    let store = ChainScriptStore::open(Path::new(CORPUS), &path).expect("脚本档链开档");
    let unit =
        load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元（scripts\\ 回落）");
    // 脚本侧依据：地图脚本的计时器登记调用站（机械解析；存在性依据非可达性）。
    let script = store
        .read(DOTA_SCRIPT_MEMBER)
        .unwrap_or_else(|| panic!("地图档成员 {DOTA_SCRIPT_MEMBER} 应在档"));
    let text = std::str::from_utf8(&script).expect("DotA 脚本 UTF-8");
    let timer_start_sites = script_call_sites(text, "TimerStart");
    let trigger_timer_sites = script_call_sites(text, "TriggerRegisterTimerEvent");
    let report = install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    assert_eq!(report.exit_code, 1, "config 完成码==1（EAX==1，E-0211 J3）");
    assert!(chain.script_lane_installed(), "脚本车道装成");

    // ② 世界启动编排（生效门=车道装成）→ main@世界启动期（完成码==1）。
    let mut host = DotATickHost {
        jass: chain.script_lane_installed(),
        credit: PRODUCT_CREDIT,
        now_sec: 0.0,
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
        timer_start_sites,
        trigger_timer_sites,
    })
}

fn skip_or_fail(missing: PathBuf) {
    assert!(
        std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref() != Some("1".as_ref()),
        "严格验收缺少语料：{}",
        missing.display()
    );
    eprintln!("SKIP_ENV 缺少语料：{}", missing.display());
}

/// 三站显式注入开门（产品 `--open-gate` 同形；F3 合法链 NONE→JOINED→3→PLAYING）
/// ＋缓冲种子（产品缺省 25）。
fn open_tick_gate(chain: &mut WorldEntryChain, host: &mut DotATickHost) {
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

fn script_units_active(chain: &WorldEntryChain) -> usize {
    chain.world_state().script_units.units.len()
}

/// 走时门开＋时钟推进＋计时器回调：门关帧时钟早退（事实D）→三站开门→门开
/// 首帧 3 turn×3 子步→其后每帧 1 turn；每子步经执行域车道真步进（单一定时器
/// 域）；窗口内 DotA 脚本的两条计时器登记通路均触发且零结构化停。
#[test]
fn dota_tick_gate_opens_and_clock_advances() {
    let Booted {
        mut chain,
        mut host,
        timer_start_sites,
        trigger_timer_sites,
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let units_at_open = script_units_active(&chain);

    // ③ 门关基线帧：走时门未开（GAME_STATE<PLAYING）——时钟早退，零 GameTick。
    for ts in (0..).step_by(FRAME_MS as usize).take(CLOSED_FRAMES) {
        let before = chain.ticks().journal().len();
        let drive = push_frame(&mut chain, &mut host, ts);
        let scripts = FrameScripts::of(&chain, before);
        let face = chain.hud_face();
        eprintln!(
            "GATE-CLOSED ts={ts} gate_open={} game_ticks={} game_state={} game_ms={} script_ticks={} phase={:?}",
            drive.gate_open,
            drive.cause.game_ticks,
            face.game_state,
            face.game_ms,
            scripts.script_ticks,
            chain.chain_phase()
        );
        assert!(
            !drive.gate_open,
            "ts={ts} 门关帧 drive 报告不应开（事实D 早退）"
        );
        assert_eq!(drive.cause.game_ticks, 0, "ts={ts} 门关帧零 GameTick 派发");
        assert_eq!(face.game_ms, 0, "ts={ts} 门关帧游戏毫秒计数不动");
        assert_eq!(scripts.script_ticks, 0, "ts={ts} 门关帧零脚本子步");
        assert_eq!(
            chain.chain_phase(),
            ChainPhase::WorldInitialized,
            "ts={ts} 门关帧链相位仍 WorldInitialized"
        );
    }
    assert_eq!(host.game_ticks_pumped, 0, "门关帧命令泵链零通知");

    // ④ 开门：GAME_STATE=PLAYING、世界相位 Playing、时钟走时门开。
    open_tick_gate(&mut chain, &mut host);
    assert_eq!(chain.world().session_gate_state(), state::PLAYING);
    assert!(chain.world().clock_gate_open());
    assert_eq!(chain.chain_phase(), ChainPhase::Playing);
    let timers_registered = chain.script_exec_mut().map_or(0, |d| d.core.timers().len());
    let timers_started = chain.script_exec_mut().map_or(0, |d| {
        d.core.timers().values().filter(|t| t.started).count()
    });
    eprintln!(
        "GATE-OPENED state={} phase={:?} script_sites TimerStart={timer_start_sites} TriggerRegisterTimerEvent={trigger_timer_sites} timers_registered={timers_registered} timers_started={timers_started} units_active={units_at_open}",
        war3::netsession::state_name(chain.world().session_gate_state()),
        chain.chain_phase()
    );
    // 脚本侧依据：地图脚本确有两条计时器登记面（机械解析）；config/main 后车道
    // 已有已启动的 TimerStart 计时器对象（样本实跑读数）。
    assert!(timer_start_sites > 0, "地图脚本 TimerStart 调用站应存在");
    assert!(
        trigger_timer_sites > 0,
        "地图脚本 TriggerRegisterTimerEvent 调用站应存在"
    );
    assert!(
        timers_started > 0,
        "config/main 后应有已启动的 TimerStart 计时器对象"
    );

    // ⑤ 门开帧：prev_ts 只在走时门内更新（门关 3 帧未动，仍 0）——首帧
    //    ts=75 → delta=75 → 3 turn×3 子步＝9 GameTick（chain_live_e0231 同钉值
    //    形）；其后每帧 +25 → 1 turn×3 子步。补给步=不足 25 才补：首帧首个
    //    turn 由缓冲种子（25）覆盖不需补给（事实D）。
    let mut first_tick_frame: Option<usize> = None;
    let mut total = FireDigest::default();
    let mut expected_game_ms = 0i32;
    let mut total_game_ticks = 0u32;
    let mut total_turns = 0u32;
    let mut units_prev = units_at_open;
    let mut counters = CounterTrack::default();
    let first_ts = CLOSED_FRAMES as i32 * FRAME_MS;
    for (i, ts) in (first_ts..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
        .enumerate()
    {
        let expect_turns: i32 = if i == 0 { CLOSED_FRAMES as i32 } else { 1 };
        let before = chain.ticks().journal().len();
        let drive = push_frame(&mut chain, &mut host, ts);
        let scripts = FrameScripts::of(&chain, before);
        let digest = FireDigest::of(&chain);
        let units_now = script_units_active(&chain);
        let face = chain.hud_face();
        eprintln!(
            "TICK {i} ts={ts} gate_open={} game_ticks={} top_ups={} game_state={} game_ms={} script_ticks={} shape_timer_fired={} units_active={units_now} {}",
            drive.gate_open,
            drive.cause.game_ticks,
            drive.top_up_grants,
            face.game_state,
            face.game_ms,
            scripts.script_ticks,
            scripts.shape_timer_fired,
            digest.line()
        );
        // ── 时钟面（证据派生钉值）──
        assert!(drive.gate_open, "ts={ts} 门开帧 drive 报告 gate_open");
        let expect_ticks = expect_turns * SUB_STEPS_PER_TURN;
        assert_eq!(
            drive.cause.game_ticks, expect_ticks as u32,
            "ts={ts} 子步数"
        );
        let expect_top_ups = if i == 0 {
            expect_turns - 1
        } else {
            expect_turns
        };
        assert_eq!(
            drive.top_up_grants, expect_top_ups as u32,
            "ts={ts} 补给步数"
        );
        expected_game_ms += expect_ticks * GAME_MS_PER_SUB_STEP;
        assert_eq!(face.game_ms, expected_game_ms, "ts={ts} [env+0x1c70]");
        assert_eq!(
            chain.world().clock.game_ms_1c70,
            expected_game_ms,
            "ts={ts} 持久源读数同值"
        );
        assert_eq!(chain.chain_phase(), ChainPhase::Playing, "ts={ts}");
        assert_eq!(
            face.game_state,
            state::PLAYING,
            "ts={ts} GAME_STATE 保持 PLAYING"
        );
        // ── 执行面：每子步经车道真步进；形状域不双步 ──
        assert_eq!(
            scripts.script_ticks, expect_ticks as usize,
            "ts={ts} ScriptTick 摘要条数=GameTick 子步数"
        );
        assert!(
            chain.last_script_ticks().iter().all(|r| r.gate_open),
            "ts={ts} 车道逐子步门读数全开"
        );
        assert_eq!(
            scripts.shape_timer_fired, 0,
            "ts={ts} 车道在场 journal 零 TimerFired 形状边"
        );
        // ── 回调面（样本实跑机械读数）：零结构化停 ──
        assert_eq!(
            digest.action_errors, 0,
            "ts={ts} 回调动作零结构化失败：{:?}",
            digest.errors
        );
        assert_eq!(
            digest.eval_blocked(),
            0,
            "ts={ts} 分发站零 EvalBlocked：{:?}",
            digest.outcomes
        );
        if first_tick_frame.is_none() {
            first_tick_frame = Some(i);
        }
        counters.observe(&chain, ts);
        total.add(&digest);
        total_game_ticks += drive.cause.game_ticks;
        total_turns += expect_turns as u32;
        units_prev = units_now;
    }
    eprintln!(
        "CALLBACKS first_tick_frame={first_tick_frame:?} turns={total_turns} game_ticks={total_game_ticks} game_ms={expected_game_ms} units_active {units_at_open}->{units_prev} counters eval_triggers={} exec_triggers={} counter_breaks={} {}",
        counters.eval.len(),
        counters.exec.len(),
        counters.breaks.len(),
        total.line()
    );
    assert_eq!(first_tick_frame, Some(0), "首个走时帧=开门后首帧");
    assert_eq!(total_game_ticks, total_turns * SUB_STEPS_PER_TURN as u32);
    assert_eq!(
        host.game_ticks_pumped as u32, total_game_ticks,
        "命令泵链通知数"
    );
    // 两条登记通路在窗口内均触发（脚本侧依据见 GATE-OPENED 行）。
    assert!(
        total.timer_path > 0,
        "TimerStart 自订阅通路回调在窗口内触发"
    );
    assert!(
        total.trigger_path > 0,
        "TimerEvent 订阅通路回调在窗口内触发"
    );
    assert!(total.rearmed > 0, "族1 周期位重臂在案");
    assert!(total.actions_run > 0, "回调动作真实执行（动作环）");
    // 对象状态随时间前进：观测到的触发器求值/执行计数逐次 +1，无断点。
    assert!(!counters.eval.is_empty(), "窗口内应有触发器求值计数观测");
    assert!(
        counters.breaks.is_empty(),
        "触发器计数序列断点：{:?}",
        &counters.breaks[..counters.breaks.len().min(8)]
    );
    // 世界状态随时间前进（样本实跑读数）：窗口内回调创建脚本单位，活性集增长。
    assert!(
        units_prev > units_at_open,
        "窗口内脚本回调应创建单位（活性 {units_at_open}→{units_prev}）"
    );
    // 真实对局不可玩声明不因开门/推帧翻真（走时≠可玩）。
    assert!(!chain.playability().playable());
}
