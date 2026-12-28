//! DotA v6.83d 开局回调链逐项验收（DOTA-TRIG-W，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §2 行「JASS 虚拟机、触发器、计时器」＝「需逐项
//! 核对开局后的回调和状态变化」。先例=`dota_tick_e0231`（走时门与两条计时器
//! 登记通路的活性面）；本测在其上把「哪些回调、以什么频率、带来什么状态变化」
//! 钉成逐项断言，零产品代码改动。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **E-0211 增补P（M② 注册族 21 全表＋M⑤ 计数字段）**：注册侧模型
//!   `TriggerEventRegistry`（键算术/型门/记录）＝本测 main 后登记面的承载。
//! - **E-0211 增补Q（TimerStart 双通道注册＋P① 定谳）／E-0231 事实J/K**：
//!   TimerStart 自订阅通路（handler 直执行）与 TriggerRegisterTimerEvent
//!   订阅通路（分发站→点火→动作环）——本测两通路逐项计数。
//! - **JASS 实参转换修复（`252e43467`，2026-12-17）**：TimerStart／
//!   TriggerRegisterTimerEvent 的 timeout 实参按真值生效。修复前 timeout
//!   读 0 被步进核 eps=1e-4f 钳出的 0.1ms 重臂、6501 次触发与 16M 级窗口量
//!   读数已作废；本测钉修复后 0.39s 短窗的实跑面（测试 2–5）。
//!
//! # 宿主读数供给（显式输入纪律，沿 `dota_lane` 台架）
//!
//! 开跑=三站显式注入（产品 `--open-gate` 同形）；族 `+0x48` 值源=帧 ts 算术
//! 秒（产品 `--timer-clock` 供给策略，E-0231 未决⑧沿留）；帧节拍=固定步
//! 25ms；窗口=门关 3 帧＋门开 24 帧（游戏时间 0.39s）——同 `dota_tick_e0231`。
//!
//! # 边界（样本实跑机械读数，非引擎语义断言）
//!
//! - 登记面 1123 条是循环展开后的实跑数：脚本侧静态站数（war3map.j 全位置）
//!   只作存在性对照，不作等值断言（一站在循环内执行 N 次＝N 条登记）。
//! - 测试 3 钉住 0.39s 短窗内 S1I(15s)/G7O(1s) 零到期、零重臂；周期长于
//!   窗口的后续到期不在本短窗断言面。
//! - 测试 4 钉住短窗窗口量低水位且条件内零 NativeUnsupported 拒（旧报
//!   IsUnitInRegion/IsUnitType 拒读数随重臂放大一同消失）。
//!
//! 语料门：testdata 安装根或 DotA 缺失即 skip（带原因行）；单独验收设
//! `WAR3_REQUIRE_DOTA_CORPUS=1`。逐项读数在 `--nocapture` 下输出
//! （`MAIN-FACE`／`WINDOW`／`STATE` 行）。
//! 台架＝`tests/dota_lane/mod.rs`（走时／酒馆／本测单源）。

#![allow(dead_code)]

mod common;

use war3::script_runtime::script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::collections::BTreeMap;
use std::path::Path;

use dota_lane::{
    boot_dota_lane, open_tick_gate, push_frame, script_call_sites, skip_or_fail, FRAME_MS,
};
use script_bootstrap::{load_and_compile_unit, ChainScriptStore};
use war3::jass::load_stream;
use war3::script_runtime::tick_exec::{FireTarget, TriggerJournalOp};
use war3::world_state::script_units_face;

/// 门关基线帧数（同 `dota_tick_e0231`）。
const CLOSED_FRAMES: usize = 3;
/// 门开后推进帧数（窗口＝24 帧＝0.39s 游戏时间，同 `dota_tick_e0231`）。
const GATED_FRAMES: usize = 24;

/// 车道外独立编译的同源三文件单元（编译确定性使进入字与车道一致——journal
/// 进入字对拍面；`dota_buy_hero::pins` 同法，不引其子模块）。
fn lane_name_map() -> BTreeMap<usize, String> {
    let map = dota_lane::dota_path();
    let store = ChainScriptStore::open(Path::new(dota_lane::CORPUS), &map).expect("脚本档链开档");
    let map_str = map.to_str().expect("路径 UTF-8").to_string();
    let unit = load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元二次编译");
    let loaded = load_stream(&unit.compiled.words, &|k| {
        unit.compiled.symbol_names.get(k as usize).cloned()
    })
    .expect("装载遍");
    loaded
        .funcs
        .iter()
        .filter_map(|f| f.name.as_ref().map(|n| (f.entry_word, n.clone())))
        .collect()
}

fn name_of(map: &BTreeMap<usize, String>, entry: usize) -> String {
    map.get(&entry).cloned().unwrap_or_else(|| "?".to_string())
}

/// 窗口聚合读数（journal 切片逐行；读数结构见各测试）。
struct WindowRead {
    journal_base: usize,
    cond_runs: u64,
    action_runs: u64,
    handler_runs: u64,
    reentrant: u64,
    timer_fire_rows: u64,
    /// Timer 通路（TimerStart 自订阅）fire：handle→次数。
    timer_fires: BTreeMap<i32, u32>,
    /// 触发器通路 fire：触发器句柄→次数。
    trig_fires: BTreeMap<i32, u32>,
    /// 触发器句柄→（条件入口字→求值次数）。
    cond_by_trigger: BTreeMap<i32, BTreeMap<usize, u64>>,
    /// 动作入口字→执行条数。
    action_entries: BTreeMap<usize, u64>,
    /// 族1 到期 due 全序列（TimerFire 行序）。
    dues: Vec<f32>,
    /// 触发器句柄→到期 due 序列（TimerFire 行序；按 `fire_target(node_seq)`
    /// 解析目标——per-trigger 周期差分的输入）。
    dues_by_trigger: BTreeMap<i32, Vec<f32>>,
    /// 结构化拒分类（native 名→次数）。
    cond_errs: BTreeMap<String, u64>,
}

impl WindowRead {
    /// 开门后、推帧前取基点。
    fn collect(chain: &mut war3::world_entry::WorldEntryChain) -> Self {
        let exec = chain.script_exec_mut().expect("车道在场");
        WindowRead {
            journal_base: exec.core.trigger_journal().len(),
            cond_runs: 0,
            action_runs: 0,
            handler_runs: 0,
            reentrant: 0,
            timer_fire_rows: 0,
            timer_fires: BTreeMap::new(),
            trig_fires: BTreeMap::new(),
            cond_by_trigger: BTreeMap::new(),
            action_entries: BTreeMap::new(),
            dues: Vec::new(),
            dues_by_trigger: BTreeMap::new(),
            cond_errs: BTreeMap::new(),
        }
    }

    /// 每帧累计 fire 目标面（last_script_ticks 只见最后一帧——逐帧累计）。
    fn observe_fires(&mut self, chain: &mut war3::world_entry::WorldEntryChain) {
        for fire in chain
            .last_script_ticks()
            .iter()
            .flat_map(|r| r.fires.iter())
        {
            match fire.target {
                Some(FireTarget::Timer { handle }) => {
                    *self.timer_fires.entry(handle).or_default() += 1
                }
                Some(FireTarget::Trigger { trigger, .. }) => {
                    *self.trig_fires.entry(trigger).or_default() += 1
                }
                _ => {}
            }
        }
    }

    /// 窗口结束后从 journal 切片一次性收集（16M 行单遍扫描）。
    fn finalize(&mut self, chain: &mut war3::world_entry::WorldEntryChain) {
        let exec = chain.script_exec_mut().expect("车道在场");
        let journal = exec.core.trigger_journal();
        for e in &journal[self.journal_base..] {
            match &e.op {
                TriggerJournalOp::TimerFire {
                    family: 0,
                    node_seq,
                    due,
                    ..
                } => {
                    self.timer_fire_rows += 1;
                    self.dues.push(*due);
                    if let Some(FireTarget::Trigger { trigger, .. }) =
                        exec.core.fire_target(*node_seq)
                    {
                        self.dues_by_trigger.entry(trigger).or_default().push(*due);
                    }
                }
                TriggerJournalOp::ConditionRun {
                    trigger,
                    entry,
                    outcome,
                } => {
                    self.cond_runs += 1;
                    if let Err(war3::script_runtime::stream_vm::VmError::NativeUnsupported {
                        name,
                        ..
                    }) = outcome
                    {
                        *self.cond_errs.entry(name.clone()).or_default() += 1;
                    }
                    *self
                        .cond_by_trigger
                        .entry(*trigger)
                        .or_default()
                        .entry(*entry as usize)
                        .or_default() += 1;
                }
                TriggerJournalOp::ActionRun { entry, outcome } => {
                    self.action_runs += 1;
                    if outcome.is_err() {
                        *self
                            .cond_errs
                            .entry("ActionRun:Err".to_string())
                            .or_default() += 1;
                    }
                    *self.action_entries.entry(*entry as usize).or_default() += 1;
                }
                TriggerJournalOp::TimerHandlerRun { entry, outcome, .. } => {
                    self.handler_runs += 1;
                    if outcome.is_err() {
                        *self
                            .cond_errs
                            .entry("HandlerRun:Err".to_string())
                            .or_default() += 1;
                    }
                    *self.action_entries.entry(*entry as usize).or_default() += 1;
                }
                TriggerJournalOp::ReentrantDrain { entries } => {
                    self.reentrant += entries.len() as u64;
                }
                _ => {}
            }
        }
    }

    /// 族1 到期 due 的相邻差分（升序）。
    fn due_diffs_sorted(&self) -> Vec<f32> {
        let mut d: Vec<f32> = self.dues.windows(2).map(|w| w[1] - w[0]).collect();
        d.sort_by(|a, b| a.partial_cmp(b).unwrap());
        d
    }

    /// 条件入口字→求值次数（跨触发器合并）。
    fn cond_counts(&self) -> BTreeMap<usize, u64> {
        let mut out: BTreeMap<usize, u64> = BTreeMap::new();
        for m in self.cond_by_trigger.values() {
            for (k, v) in m {
                *out.entry(*k).or_default() += v;
            }
        }
        out
    }
}

/// f32 位级对拍（软浮点域禁 `==`——`dota_buy_hero::harness::same_f32` 同法）。
fn same_f32(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

/// main 后登记面＋计时器对象面逐项（样本实跑机械读数）。
///
/// 脚本侧依据＝全位置站数机械解析（`dota_tick_e0231` 同口径；一站在循环内
/// 执行 N 次＝N 条登记，静态站数不作等值断言）。
#[test]
fn dota_main_registers_trigger_and_timer_faces() {
    let dota_lane::Booted {
        mut chain,
        host: _,
        script,
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    // 脚本侧存在性（全位置站数；`dota_tick_e0231` 已钉 797/34 同值）。
    assert_eq!(
        script_call_sites(&script, "TriggerRegisterTimerEvent"),
        797,
        "war3map.j 全位置 TriggerRegisterTimerEvent 站数（机械解析）"
    );
    assert_eq!(
        script_call_sites(&script, "TimerStart"),
        34,
        "全位置 TimerStart 站数"
    );
    // main 后登记面。
    let exec = chain.script_exec_mut().expect("车道在场");
    let mut by_native: BTreeMap<&str, u32> = BTreeMap::new();
    let mut triggers = std::collections::BTreeSet::new();
    for r in exec.core.registry.registrations() {
        *by_native.entry(r.native.name).or_default() += 1;
        triggers.insert(r.trigger);
    }
    eprintln!(
        "MAIN-FACE registrations={} triggers={} by={by_native:?}",
        exec.core.registry.registrations().len(),
        triggers.len()
    );
    assert_eq!(
        exec.core.registry.registrations().len(),
        1123,
        "main 后登记总数"
    );
    assert_eq!(triggers.len(), 170, "main 后有登记的触发器对象数");
    let expect: [(&str, u32); 9] = [
        ("TriggerRegisterPlayerUnitEvent", 930),
        ("TriggerRegisterUnitEvent", 77),
        ("TriggerRegisterPlayerChatEvent", 24),
        ("TriggerRegisterEnterRegion", 23),
        ("TriggerRegisterTimerEvent", 35),
        ("TriggerRegisterTimerExpireEvent", 12),
        ("TriggerRegisterPlayerEvent", 10),
        ("TriggerRegisterUnitInRange", 6),
        ("TriggerRegisterGameStateEvent", 6),
    ];
    for (name, n) in expect {
        assert_eq!(by_native.get(name).copied(), Some(n), "{name} 登记条数");
    }
    assert_eq!(
        by_native.values().sum::<u32>(),
        1123,
        "九族分组之和=总数（无漏分组）"
    );
    // 计时器对象面：49 个对象、3 个已启动；handler 分布逐项。
    let timers = exec.core.timers();
    let started = timers.values().filter(|t| t.started).count();
    let mut handlers: BTreeMap<String, u32> = BTreeMap::new();
    for t in timers.values() {
        if let Some(entry) = t.handler_entry {
            *handlers
                .entry(name_of(&lane_name_map(), entry as usize))
                .or_default() += 1;
        }
    }
    eprintln!(
        "MAIN-FACE timers={} started={} handlers={handlers:?}",
        timers.len(),
        started
    );
    assert_eq!(timers.len(), 49, "main 后 timer 对象数");
    assert_eq!(started, 3, "已启动 timer 数（TimerStart 通路在册）");
    assert_eq!(handlers.get("MXI"), Some(&1), "bj_stockUpdateTimer→MXI");
    assert_eq!(
        handlers.get("MarkGameStarted"),
        Some(&1),
        "MarkGameStarted 定时器→同名 handler"
    );
    // 已启动 handler 对应的 TimerStart 调用站（脚本侧逐项对拍：main 直达站）。
    let main_body = common::jass_corpus::jass_functions(&script)
        .remove("main")
        .expect("main 函数体");
    let stock_site = main_body
        .iter()
        .any(|l| l.contains("TimerStart(bj_stockUpdateTimer"));
    assert!(
        stock_site,
        "main 内应有 bj_stockUpdateTimer 的 TimerStart 站"
    );
}

/// TimerStart 自订阅通路逐项（E-0231 事实K：handler 直执行）。
///
/// 窗口（0.39s）内：仅 MarkGameStarted 定时器单发到期 1 次且 handler 真执行
/// （timer 通路到期对象恰 1 个、次数 1，零重入）；bj_stockUpdateTimer
/// （初始延迟≥15s，blizzard.j 缺省）与其余已启动定时器均不在窗口内到期。
#[test]
fn dota_timer_path_single_shot_handlers() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        ..
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let names = lane_name_map();
    // bj_stockUpdateTimer 的句柄（handler=MXI 的已启动对象）。
    let mxi_handle = {
        let exec = chain.script_exec_mut().expect("车道在场");
        let mxi_entry = names
            .iter()
            .find(|(_, n)| n.as_str() == "MXI")
            .map(|(e, _)| *e as u32)
            .expect("MXI 应在编译登记表");
        exec.core
            .timers()
            .iter()
            .find(|(_, t)| t.handler_entry == Some(mxi_entry) && t.started)
            .map(|(h, _)| *h)
            .expect("bj_stockUpdateTimer（MXI handler）已启动对象")
    };
    let mark_entry = names
        .iter()
        .find(|(_, n)| n.as_str() == "MarkGameStarted")
        .map(|(e, _)| *e as u32)
        .expect("MarkGameStarted 应在编译登记表");
    let mark_handle = {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core
            .timers()
            .iter()
            .find(|(_, t)| t.handler_entry == Some(mark_entry) && t.started)
            .map(|(h, _)| *h)
            .expect("MarkGameStarted 已启动定时器对象")
    };
    open_tick_gate(&mut chain, &mut host);
    let mut read = WindowRead::collect(&mut chain);
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
        read.observe_fires(&mut chain);
    }
    read.finalize(&mut chain);
    eprintln!(
        "WINDOW timer-path fires={:?} handler_runs={} reentrant={}",
        read.timer_fires, read.handler_runs, read.reentrant
    );
    // Timer 通路：短窗内仅 MarkGameStarted 一个对象到期恰 1 次（timeout
    // 真值生效后 99999s 占位定时器不再误到期）。
    assert_eq!(read.timer_fires.len(), 1, "Timer 通路到期对象数");
    assert_eq!(
        read.timer_fires.get(&mark_handle),
        Some(&1),
        "MarkGameStarted 定时器恰到期 1 次（handle={mark_handle}）"
    );
    assert_eq!(
        read.handler_runs, 1,
        "handler 直执行恰 1 次（MarkGameStarted）"
    );
    assert_eq!(read.reentrant, 0, "窗口内零重入排空");
    // MarkGameStarted：单发到期 1 次且动作真实执行（进入字=同名函数）。
    assert!(
        read.action_entries.contains_key(&(mark_entry as usize)),
        "MarkGameStarted handler 进入字已执行"
    );
    assert_eq!(
        read.action_entries.get(&(mark_entry as usize)),
        Some(&1),
        "MarkGameStarted 恰执行 1 次（单发）"
    );
    // bj_stockUpdateTimer（MXI）不在窗口内到期（初始延迟≫0.39s）。
    assert!(
        !read.timer_fires.contains_key(&mxi_handle),
        "窗口内 bj_stockUpdateTimer 不应到期（handle={mxi_handle}）"
    );
}

/// TimerEvent 订阅通路短窗读数：修复后零高频重臂（回归锁）。
///
/// 脚本侧注册值：S1I 触发器 `TriggerRegisterTimerEvent(t,15,true)`（15s 周期）、
/// G7O 触发器 `TriggerRegisterTimerEvent(t,1,true)`（1s 周期）——均 main 直达站。
/// JASS 实参转换修复（`252e43467`）后 timeout 按真值生效：0.39s 短窗内两触发器
/// 均未到期（修复前各 6501 次/0.1ms eps 重臂读数作废）。本测钉 S1I/G7O 在窗口
/// 内零触发/零条件求值，且触发器通路无高频重臂。
#[test]
fn dota_timer_event_period_divergence_is_pinned() {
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
    let names = lane_name_map();
    // 脚本侧依据：main 直达注册站（周期 15/1 秒，机械行检索）。
    let main_body = common::jass_corpus::jass_functions(&script)
        .remove("main")
        .expect("main 函数体");
    let s1i_reg = main_body
        .iter()
        .any(|l| l.contains("TriggerRegisterTimerEvent(t,15,true)"))
        && main_body
            .iter()
            .any(|l| l.contains("Condition(function S1I)"));
    let g7o_reg = main_body
        .iter()
        .any(|l| l.contains("TriggerRegisterTimerEvent(t,1,true)"))
        && main_body
            .iter()
            .any(|l| l.contains("Condition(function G7O)"));
    assert!(
        s1i_reg,
        "main 内应有 S1I 的 15s TimerEvent 注册站（L92191/92192）"
    );
    assert!(
        g7o_reg,
        "main 内应有 G7O 的 1s TimerEvent 注册站（L97145/97146）"
    );
    let s1i_entry = names
        .iter()
        .find(|(_, n)| n.as_str() == "S1I")
        .map(|(e, _)| *e)
        .expect("S1I 应在编译登记表");
    let g7o_entry = names
        .iter()
        .find(|(_, n)| n.as_str() == "G7O")
        .map(|(e, _)| *e)
        .expect("G7O 应在编译登记表");

    open_tick_gate(&mut chain, &mut host);
    let mut read = WindowRead::collect(&mut chain);
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
        read.observe_fires(&mut chain);
    }
    read.finalize(&mut chain);
    // 触发器句柄按条件身份定位；S1I/G7O 在 0.39s 短窗内均不应有到期。
    let s1i_trig = read
        .cond_by_trigger
        .iter()
        .find(|(_, conds)| conds.contains_key(&s1i_entry))
        .map(|(t, _)| *t);
    let g7o_trig = read
        .cond_by_trigger
        .iter()
        .find(|(_, conds)| conds.contains_key(&g7o_entry))
        .map(|(t, _)| *t);
    let conds = read.cond_counts();
    let s1i_cond = conds.get(&s1i_entry).copied().unwrap_or(0);
    let g7o_cond = conds.get(&g7o_entry).copied().unwrap_or(0);
    let trig_total: u32 = read.trig_fires.values().sum();
    eprintln!(
        "WINDOW period S1I cond={s1i_cond} G7O cond={g7o_cond} cond_runs={} trig_total={trig_total} trig_fires={:?} timer_dues={}",
        read.cond_runs,
        read.trig_fires,
        read.dues.len()
    );
    assert_eq!(s1i_cond, 0, "S1I 触发器 15s 周期在 0.39s 短窗内零条件求值");
    assert_eq!(g7o_cond, 0, "G7O 触发器 1s 周期在 0.39s 短窗内零条件求值");
    assert!(
        s1i_trig.is_none() && g7o_trig.is_none(),
        "S1I/G7O 触发器不应出现在窗口条件记录中（s1i={s1i_trig:?} g7o={g7o_trig:?}）"
    );
    // 无高频重臂：短窗 24 帧内触发器通路到期总数 48（大头是脚本合法的
    // 0.02s 周期触发器 VP2 共 32 次），远低于旧 73,066 级放大；逐触发器
    // 到期差分不得落入 (0, 1ms) 的 eps 重臂带。
    assert_eq!(
        trig_total, 48,
        "触发器通路短窗到期总数（合法 0.02s 周期在内，无 eps 重臂）"
    );
    assert!(
        read.trig_fires
            .values()
            .all(|&n| n <= 2 * GATED_FRAMES as u32),
        "触发器通路无高频重臂：trig_fires={:?}",
        read.trig_fires
    );
    for (trigger, dues) in &read.dues_by_trigger {
        for w in dues.windows(2) {
            let d = (w[1] - w[0]).abs();
            assert!(
                d == 0.0 || d >= 1e-3,
                "触发器 {trigger} 到期落入 eps 重臂带：dues={dues:?}"
            );
        }
    }
}

/// 窗口量面：条件求值/动作执行/结构化拒逐类（修复后短窗实跑机械读数）。
///
/// JASS 实参转换修复（`252e43467`）后不再有 0.1ms 重臂放大：0.39s 短窗内
/// 条件求值 14 次、动作执行 2 条，N1I/C9O 零进入，条件内零结构化拒。修复前
/// 16,698,472/16,002,505 与 IsUnitInRegion/IsUnitType 拒读数均随重臂放大
/// 作废。
#[test]
fn dota_window_condition_and_action_volumes() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        ..
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let names = lane_name_map();
    open_tick_gate(&mut chain, &mut host);
    let mut read = WindowRead::collect(&mut chain);
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
        read.observe_fires(&mut chain);
    }
    read.finalize(&mut chain);
    let n1i_entry = names
        .iter()
        .find(|(_, n)| n.as_str() == "N1I")
        .map(|(e, _)| *e)
        .expect("N1I 应在编译登记表");
    let c9o_entry = names
        .iter()
        .find(|(_, n)| n.as_str() == "C9O")
        .map(|(e, _)| *e)
        .expect("C9O 应在编译登记表");
    let conds = read.cond_counts();
    let n1i = conds.get(&n1i_entry).copied().unwrap_or(0);
    let c9o = read.action_entries.get(&c9o_entry).copied().unwrap_or(0);
    eprintln!(
        "WINDOW volumes cond={} action={} N1I={n1i} C9O={c9o} errs={:?}",
        read.cond_runs, read.action_runs, read.cond_errs
    );
    assert_eq!(read.cond_runs, 14, "短窗条件求值总数（修复后实跑低水位）");
    assert_eq!(read.action_runs, 2, "短窗动作执行总数（修复后实跑低水位）");
    assert_eq!(n1i, 0, "N1I 过滤条件短窗零求值");
    assert_eq!(c9o, 0, "C9O 动作短窗零执行");
    assert!(
        read.cond_errs.is_empty(),
        "短窗条件与动作零结构化拒（得 {:?}）",
        read.cond_errs
    );
}

/// 开局状态变化逐项：短窗内零中立敌对新增（布怪定时器在窗口外）。
///
/// 脚本侧依据：main 内 `set DO=Player(12)` 绑定站（L92700）＋ nkob 类型
/// `CreateUnit(DO,1852534626,…)` 创建站（L23580 等）仍在档。JASS 实参转换
/// 修复（`252e43467`）后 60s 刷野定时器按真值延期，0.39s 窗口内活性单位
/// 122→122、新增 0；修复前 470 新增（玩家 12，36 类型）系 timeout 读 0
/// 引起的短窗伪读数，已作废。
#[test]
fn dota_window_creates_neutral_hostile_units() {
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
    // 脚本侧存在性（机械行检索；样本身份门已锁语料，行号恒定）。
    let lines: Vec<String> = script.lines().map(str::to_string).collect();
    let l92700 = lines
        .get(92699)
        .map(|l| l.trim())
        .expect("脚本行数覆盖 L92700");
    assert_eq!(
        l92700, "set DO=Player(12)",
        "L92700＝DO→玩家 12（中立敌对）绑定站"
    );
    let nkob_bigid = i32::from_be_bytes(*b"nkob");
    assert_eq!(nkob_bigid, 1852534626, "nkob fourCC 整数（BE）");
    assert!(
        lines.iter().any(|l| l.contains("CreateUnit(DO,1852534626")),
        "nkob 创建站（CreateUnit(DO,…)）应在脚本内"
    );
    let units_at_open = {
        let exec = chain.script_exec_mut().expect("车道在场");
        script_units_face(&exec.core).units.len()
    };
    let max_handle_at_open = {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core.units().keys().copied().max().unwrap_or(0)
    };
    open_tick_gate(&mut chain, &mut host);
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
    }
    let exec = chain.script_exec_mut().expect("车道在场");
    let face = script_units_face(&exec.core);
    let mut new_by_kind: BTreeMap<String, u32> = BTreeMap::new();
    let mut new_owners = std::collections::BTreeSet::new();
    let mut new_total = 0usize;
    for u in face.units.iter() {
        if u.handle > max_handle_at_open {
            let kind = String::from_utf8_lossy(&u.obj_id).to_string();
            *new_by_kind.entry(kind).or_default() += 1;
            new_owners.insert(u.owner);
            new_total += 1;
        }
    }
    eprintln!(
        "STATE units {units_at_open}->{} new_total={new_total} owners={:?} types={}",
        face.units.len(),
        new_owners,
        new_by_kind.len()
    );
    assert_eq!(units_at_open, 122, "开门时活性单位（DOTA-TICK 基线读数）");
    assert_eq!(
        face.units.len(),
        122,
        "0.39s 短窗后活性单位（刷野定时器未到期，零新增）"
    );
    assert_eq!(new_total, 0, "短窗新增单位数（回调未到刷野时刻）");
    assert!(new_owners.is_empty(), "短窗无新增归属");
    assert!(
        new_by_kind.is_empty(),
        "短窗无新增类型（得 {new_by_kind:?}）"
    );
}
