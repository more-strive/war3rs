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
//! 开跑站触发源已证（=记录流 0x1c GameReady 类键 0x4009007f·E-0231 沿留闭环），仍沿用产品的**显式注入纪律**（F3 三站；产品 `--open-gate`）；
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
//! 台架（装载核→世界启动→main＋宿主/帧推进）＝`tests/dota_lane/mod.rs`。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

// DotA 车道共用台架（装载核→世界启动→main＋产品同形宿主/帧推进）。
#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::collections::BTreeMap;

use dota_lane::{
    boot_dota_lane, open_tick_gate, push_frame, script_call_sites, script_units_active,
    skip_or_fail, FRAME_MS,
};
use war3::netsession::state;
use war3::script_runtime::tick_exec::FireTarget;
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::tick_runtime::JournalOp;
use war3::world_entry::{ChainPhase, WorldEntryChain};

fn audit_player_states(chain: &WorldEntryChain, stage: &str) {
    let snapshot = chain.world_state();
    let states = snapshot.player_states.expect("booted script lane");
    let mut rows = BTreeMap::new();
    for ((slot, state), raw) in states.cells {
        if [1, 2, 4, 5, 6].contains(&state) {
            let values = rows.entry(slot).or_insert_with(BTreeMap::new);
            values.insert(state, war3::game_hud::resources::player_state_read(raw, state));
        }
    }
    eprintln!(
        "PLAYER-STATES stage={stage} game_ms={} local={:?} populated={rows:?}",
        snapshot.clock.game_ms, states.local_slot
    );
}

/// E-0231 事实D：每 turn 子步数＝`DAT_6fb69460={3,4,5}[档 0]`×因子 1。
const SUB_STEPS_PER_TURN: i32 = 3;
/// E-0231 事实D（增补②）：每子步 `[env+0x1c70]+=5`。
const GAME_MS_PER_SUB_STEP: i32 = 5;
/// 门关基线帧数（走时门开前先推几帧，钉「门关时钟早退」）。
const CLOSED_FRAMES: usize = 3;
/// 门开后推进帧数（与门关帧数合成走时窗口）。
const GATED_FRAMES: usize = 24;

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

/// 走时门开＋时钟推进＋计时器回调：门关帧时钟早退（事实D）→三站开门→门开
/// 首帧 3 turn×3 子步→其后每帧 1 turn；每子步经执行域车道真步进（单一定时器
/// 域）；窗口内 DotA 脚本的两条计时器登记通路均触发且零结构化停。
#[test]
fn dota_tick_gate_opens_and_clock_advances() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        script,
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    // 脚本侧依据：地图脚本的计时器登记调用站（机械解析；存在性依据非可达性）。
    let timer_start_sites = script_call_sites(&script, "TimerStart");
    let trigger_timer_sites = script_call_sites(&script, "TriggerRegisterTimerEvent");
    eprintln!(
        "PLAYER-STATE-CALL-SITES set={} adjust_bj={} get={} register_event={}",
        script_call_sites(&script, "SetPlayerState"),
        script_call_sites(&script, "AdjustPlayerStateBJ"),
        script_call_sites(&script, "GetPlayerState"),
        script_call_sites(&script, "TriggerRegisterPlayerStateEvent"),
    );
    audit_player_states(&chain, "after-main");
    let boot_player_states = chain.world_state().player_states.unwrap();
    let boot_resource_journal = chain.script_exec_mut().unwrap().core.trigger_journal().len();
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
    audit_player_states(&chain, "after-timer-window");
    use war3::script_runtime::tick_exec::TriggerJournalOp;
    let final_states = chain.world_state().player_states.unwrap();
    let journal = chain.script_exec_mut().unwrap().core.trigger_journal();
    for row in journal {
        if matches!(
            row.op,
            TriggerJournalOp::PlayerStateWritten {
                slot: 1 | 7,
                state: 1 | 2 | 4 | 5 | 6,
                ..
            }
        ) {
            eprintln!("PLAYER-STATE-WRITE seq={} {:?}", row.seq, row.op);
        }
    }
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
    // The short window includes a deferred resource write. The old unit-growth
    // assertion depended on timers rearming at the pre-fix epsilon interval.
    let local = final_states.local_slot.unwrap();
    let changes = &journal[boot_resource_journal..];
    let delayed_food = changes
        .iter()
        .rev()
        .find_map(|row| match row.op {
            TriggerJournalOp::PlayerStateWritten {
                slot, state: 5, raw, ..
            } if slot == local => Some(raw),
            _ => None,
        })
        .expect("deferred script must write local food used");
    assert_eq!(final_states.cells.get(&(local, 5)), Some(&delayed_food));
    assert_ne!(
        boot_player_states.cells.get(&(local, 5)),
        Some(&delayed_food)
    );
    // 真实对局不可玩声明不因开门/推帧翻真（走时≠可玩）。
    assert!(!chain.playability().playable());
}
