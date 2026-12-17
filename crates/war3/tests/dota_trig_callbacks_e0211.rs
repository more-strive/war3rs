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
//! - **E-0318 Q5 沿留（IsUnitInRegion 区域命中核 0x6f0427f0 未展开）**：
//!   窗口条件求值内的结构化拒读数＝既有断点在开局窗口即触发的样本面（
//!   DOTA-BUY-W 同源登记）。
//! - **e0269f 沿留（IsUnitType 虚调/走查族臂体在档未集成）**：第二类窗口
//!   条件拒读数。
//! - **eps 钳（E-0250 步进核 1e-4f；TIMER-W3/W4 转录）**：TimerEvent 周期位
//!   重臂的 due 差分钉值＝缺陷读数（见测试 3 注记）。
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
//! - 测试 3 钉住的「注册 15s 却以 0.1ms 重臂」是**缺陷读数登记**：周期域
//!   写方（注册臂 timeout→节点周期域）未取证，本刀不落修复；机制候选＝
//!   重臂 duration 读 0 被步进核 eps=1e-4f 钳住（TIMER-CLAMP-W R397 面）。
//!   产品修复后改钉该测试。
//! - 条件函数内的 2 类 NativeUnsupported 被叶求值按「状态码≠1」计 0（E-0211
//!   增补Z C2 面）——不传播为动作失败；本测逐类钉住拒因与锚。
//!
//! 语料门：testdata 安装根或 DotA 缺失即 skip（带原因行）；单独验收设
//! `WAR3_REQUIRE_DOTA_CORPUS=1`。逐项读数在 `--nocapture` 下输出
//! （`MAIN-FACE`／`WINDOW`／`STATE` 行）。
//! 台架＝`tests/dota_lane/mod.rs`（走时／酒馆／本测单源）。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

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

/// E-0318 Q5 沿留锚（IsUnitInRegion 区域命中核；DOTA-BUY-W 同源）。
const ANCHOR_IS_UNIT_IN_REGION: u32 = 0x6f1e_8a30;
/// e0269f 沿留锚（IsUnitType 虚调/走查族臂）。
const ANCHOR_IS_UNIT_TYPE: u32 = 0x6f1e_8a60;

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
/// 窗口（0.39s）内：MarkGameStarted 定时器单发到期 1 次且 handler 真执行；
/// 99999s 占位定时器到期 1 次（handler 缺席＝零执行）；bj_stockUpdateTimer
/// （初始延迟≥15s，blizzard.j 缺省）不在窗口内到期。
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
    // 两通路计数：Timer 通路恰 2 次到期（DOTA-TICK 通路读数同值）。
    assert_eq!(read.timer_fires.len(), 2, "Timer 通路到期对象数");
    assert_eq!(
        read.handler_runs, 1,
        "handler 直执行恰 1 次（MarkGameStarted）"
    );
    // MarkGameStarted：单发到期 1 次且动作真实执行（进入字=同名函数）。
    let mark_entry = names
        .iter()
        .find(|(_, n)| n.as_str() == "MarkGameStarted")
        .map(|(e, _)| *e)
        .expect("MarkGameStarted 应在编译登记表") as u32;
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

/// TimerEvent 订阅通路逐项：周期语义缺陷读数（**登记不修复**）。
///
/// 脚本侧注册值：S1I 触发器 `TriggerRegisterTimerEvent(t,15,true)`（15s 周期）、
/// G7O 触发器 `TriggerRegisterTimerEvent(t,1,true)`（1s 周期）——均 main 直达站。
/// 产品实跑：两触发器在 0.39s 窗口内各到期 6501 次，族1 到期 due 的逐触发器
/// 差分中位＝0.0001（位级）＝步进核 eps 钳值（E-0250/TIMER-CLAMP-W 面）——
/// **重臂周期未从注册 timeout 承载**（机制候选：重臂 duration 读 0→eps 钳）。
/// 本测钉住现状读数为回归锁：周期域取证闭合并落修复后，本测改钉新值。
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
    // 触发器句柄＝条件入口字反查（句柄值不钉——按条件身份定位）。
    let trig_of = |entry: usize| -> i32 {
        read.cond_by_trigger
            .iter()
            .find(|(_, conds)| conds.contains_key(&entry))
            .map(|(t, _)| *t)
            .unwrap_or_else(|| panic!("窗口内应存在以该函数为条件的触发器"))
    };
    let s1i_trig = trig_of(s1i_entry);
    let g7o_trig = trig_of(g7o_entry);
    let s1i_fires = read.trig_fires.get(&s1i_trig).copied().unwrap_or(0);
    let g7o_fires = read.trig_fires.get(&g7o_trig).copied().unwrap_or(0);
    // per-trigger 到期差分（同一触发器的 due 序列——同帧多触发器到期使
    // 全局差分含 0，不能作周期证据；见侦察窗坑记）。
    let trig_period_med = |handle: i32| -> Option<f32> {
        let dues = read.dues_by_trigger.get(&handle)?;
        let mut d: Vec<f32> = dues.windows(2).map(|w| w[1] - w[0]).collect();
        d.sort_by(|a, b| a.partial_cmp(b).unwrap());
        d.get(d.len() / 2).copied()
    };
    let s1i_med = trig_period_med(s1i_trig);
    let g7o_med = trig_period_med(g7o_trig);
    eprintln!(
        "WINDOW period S1I trig={s1i_trig} fires={s1i_fires} dmed={s1i_med:?} G7O trig={g7o_trig} fires={g7o_fires} dmed={g7o_med:?}"
    );
    // 缺陷读数（现状）：0.39s 窗口内各 6501 次到期。
    assert_eq!(
        s1i_fires, 6501,
        "S1I 触发器窗口到期次数（注册 15s；缺陷读数钉值）"
    );
    assert_eq!(
        g7o_fires, 6501,
        "G7O 触发器窗口到期次数（注册 1s；缺陷读数钉值）"
    );
    // per-trigger 到期差分中位＝软减链收敛的 eps 位形（≈9.998679e-5——重臂
    // due=soft_sub 逐次递减后步进核 eps=1e-4f 钳的收敛形，位级非精确 1e-4；
    // TIMER-W3/W4 软减核面）。窄区间钉住：重臂周期未承载注册 timeout
    // （15s/1s 均 ~0.1ms 重臂）。
    for (name, med) in [("S1I", s1i_med), ("G7O", g7o_med)] {
        let med = med.expect("per-trigger due 差分应有样本");
        eprintln!(
            "WINDOW period-bits {name} med={med:?} bits={:#x}",
            med.to_bits()
        );
        assert!(
            med > 9.9986e-5 && med < 9.9988e-5,
            "{name} 到期差分中位应为软减收敛 eps 位形 ~9.9987e-5（得 {med:?}）——重臂周期未承载注册 timeout"
        );
    }
    // 分发站口径：窗口内触发器通路到期总数（DOTA-TICK TimerEvent 通路 73066）。
    let trig_total: u32 = read.trig_fires.values().sum();
    assert_eq!(
        trig_total, 73_066,
        "触发器通路到期总数（DOTA-TICK 通路读数）"
    );
}

/// 窗口量面：条件求值/动作执行/结构化拒逐类（样本实跑机械读数）。
///
/// 周期缺陷放大后的窗口量：条件求值 16,698,472 次、动作执行 16,002,505 条；
/// 头部热点＝N1I 过滤条件（16,215,848 次，死亡事件过滤器被枚举放大）与
/// C9O 动作（15,996,000 条）；条件函数内两类 native 结构化拒（叶计 0）：
/// IsUnitInRegion（E-0318 Q5 沿留）与 IsUnitType（e0269f 沿留）。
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
    assert_eq!(
        read.cond_runs, 16_698_472,
        "窗口条件求值总数（缺陷放大读数）"
    );
    assert_eq!(
        read.action_runs, 16_002_505,
        "窗口动作执行总数（缺陷放大读数）"
    );
    assert_eq!(n1i, 16_215_848, "N1I 过滤条件求值次数");
    assert_eq!(c9o, 15_996_000, "C9O 动作执行条数");
    // 结构化拒逐类（E-0318 Q5＋e0269f 沿留——开局窗口即触发的样本面）。
    let in_region = read.cond_errs.get("IsUnitInRegion").copied().unwrap_or(0);
    let is_type = read.cond_errs.get("IsUnitType").copied().unwrap_or(0);
    assert!(in_region > 0, "IsUnitInRegion 结构化拒在窗口条件内出现");
    assert!(is_type > 0, "IsUnitType 结构化拒在窗口条件内出现");
    assert_eq!(
        read.cond_errs.len(),
        2,
        "窗口条件拒类恰两类（锚={:#x}/{:#x}）",
        ANCHOR_IS_UNIT_IN_REGION,
        ANCHOR_IS_UNIT_TYPE
    );
}

/// 开局状态变化逐项：中立敌对玩家刷野（回调创建单位的身份面）。
///
/// 脚本侧依据：main 内 `set DO=Player(12)` 绑定站（L92700）＋ nkob 类型
/// `CreateUnit(DO,1852534626,…)` 创建站（L23580 等）。产品实跑：0.39s 窗口
/// 内活性单位 122→592，新增 470 个全部归属玩家 12（中立敌对），36 类型
/// 含野怪样本（nkob/ngns/ncen/nsat/nogm）。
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
    assert_eq!(face.units.len(), 592, "窗口后活性单位（DOTA-TICK 读数）");
    assert_eq!(new_total, 470, "窗口新增单位数（回调创建面）");
    assert_eq!(
        new_owners,
        std::iter::once(12).collect(),
        "新增面单归属＝玩家 12（中立敌对，脚本 DO 绑定站 L92700）"
    );
    for sample in ["nkob", "ngns", "ncen", "nsat", "nogm"] {
        assert!(
            new_by_kind.contains_key(sample),
            "新增类型应含野怪样本 {sample}（实得 {} 类）",
            new_by_kind.len()
        );
    }
}
