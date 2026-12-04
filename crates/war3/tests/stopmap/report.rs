//! 落盘与选行：各 journal 逐条写 TSV（原始条目）、停点行选出、读数异常选出、行数回执。
//!
//! 行数对账口径（`meta.txt` 同写）：`kinds.tsv` 每源计数之和＝该源 journal 总长；
//! `stops.tsv` 行数＝停点出现行数；聚合表各行 `count` 之和＝`stops.tsv` 行数；主文件在
//! 落盘后**回读**这些文件再核一遍（读回核验，不依赖内存态；见 [`super::check`]）。
//!
//! 停点源全集（一张跑内可达的全部观测面，缺一即表不闭合）：
//! - 七源 journal（逐条）：触发器事件／世界钟／单位命令／记录流站路由／记录流分发事件／
//!   带戳输入——选行规则在 [`super::select`]（逐变体穷尽 match）；
//! - 不落 journal 的四处（`pre_run.tsv` 逐条落盘再选行）：编译期界外构造清单／引导站
//!   （世界启动·开跑站链）／config 先行重跑的〈init〉链结局／命令泵错误计数；
//! - 状态快照：AI 玩家逐帧采样（`ai_signatures.tsv`）；
//! - 语料闭包事实（`corpus_facts.txt`，主文件落盘）。

use std::collections::BTreeMap;
use std::path::Path;

use war3::world_entry::WorldEntryChain;

use super::dump::{kind_of, stage_label, Sanitize, Tsv, F_CONFIG, F_GATE, F_INIT, F_MAIN};
use super::lane::{OpenStop, FRAME_MS};
use super::run::Input;
use super::select::{
    self, Anomaly, Names, StopRow, AI_DRIVE, AI_STATE, BOOT, BOOT_INIT, COMPILE, EVENTS, ROUTES,
    STAMPS, TICK, TRIGGER, UNIT_ORDERS,
};

/// 七源 journal 条目的统一表头。
const JOURNAL_HEADER: [&str; 8] = [
    "seq", "frame", "stage", "ts_ms", "kind", "is_stop", "rule", "detail",
];

/// 世界钟 journal 里每帧必出的「例程」kind：只在首 `full_frames` 帧写全明细（其余帧
/// 只进 `kinds.tsv` 计数）；非例程行与全部停点行恒写全明细。
const ROUTINE_TICK_KINDS: [&str; 12] = [
    "DriveIn",
    "BufferTopUp",
    "EventDispatched",
    "CommandPumpFrame",
    "HudRefresh",
    "ScriptTick",
    "TimerDomainTap",
    "IdleDownstream",
    "AsyncDownstream",
    "HandlerChain",
    "StateWriteTurnTail",
    "Station",
];

/// 不落 journal 的停点源逐条清单（`pre_run.tsv` 表头）。
const PRE_RUN_HEADER: [&str; 7] = [
    "source", "rule", "seq", "frame", "stage", "is_stop", "detail",
];

pub struct Collected {
    pub stops: Vec<StopRow>,
    /// 各规则出现数（`规则=数` 分号串）。
    pub stop_kinds: String,
    pub anomalies: Vec<Anomaly>,
    pub san: Sanitize,
    /// 落盘文件名→数据行数。
    pub files: Vec<(String, usize)>,
    /// 七源 journal 总长（trigger, tick, unit-orders, routes, events, stamps, ai-drive）。
    pub totals: (usize, usize, usize, usize, usize, usize, usize),
}

fn ts_ms(frame: i32) -> i32 {
    if frame >= 0 {
        (frame + 1) * FRAME_MS
    } else {
        0
    }
}

fn journal_row(
    tsv: &mut Tsv,
    san: &mut Sanitize,
    seq: usize,
    frame: i32,
    detail: &str,
    stop: Option<&StopRow>,
) {
    tsv.row(&[
        seq.to_string(),
        frame.to_string(),
        stage_label(frame),
        ts_ms(frame).to_string(),
        san.cell(kind_of(detail)),
        u8::from(stop.is_some()).to_string(),
        stop.map(|s| s.rule.to_string()).unwrap_or_default(),
        san.cell(detail),
    ]);
}

type Kinds = BTreeMap<(&'static str, i32, String), u64>;

fn count(kinds: &mut Kinds, source: &'static str, frame: i32, detail: &str) {
    *kinds
        .entry((source, frame, kind_of(detail).to_string()))
        .or_default() += 1;
}

/// 落盘＋选行（`chain` 只取执行域／运行时的只读视图）。
pub fn collect(chain: &mut WorldEntryChain, input: Input<'_>) -> Collected {
    let Input {
        run_tag: _,
        scenario: _,
        frames: _,
        symbols,
        marks,
        ai_runs,
        out_dir,
        full_frames,
        no_launch,
        frames_tsv,
        compile_unsupported,
        init_results,
        boot_stop,
        pump_errors,
    } = input;
    let super::run::Marks {
        trig: o_trig,
        tick: o_tick,
        uc: o_uc,
        rt: o_rt,
        ev: o_ev,
        st: o_st,
        drive: o_drive,
    } = marks;
    let mut san = Sanitize::default();
    let mut stops: Vec<StopRow> = Vec::new();
    let mut anomalies: Vec<Anomaly> = Vec::new();
    // (源, 帧, kind) → 条数：全部原始条目的完整直方图。
    let mut kinds: Kinds = BTreeMap::new();
    let (mut trig_tsv, mut tick_tsv) = (Tsv::new(&JOURNAL_HEADER), Tsv::new(&JOURNAL_HEADER));
    let (mut uc_tsv, mut routes_tsv) = (Tsv::new(&JOURNAL_HEADER), Tsv::new(&JOURNAL_HEADER));
    let (mut ev_tsv, mut st_tsv) = (Tsv::new(&JOURNAL_HEADER), Tsv::new(&JOURNAL_HEADER));
    let mut drive_tsv = Tsv::new(&JOURNAL_HEADER);

    // ── 不落 journal 的停点源（逐条先落 `pre_run.tsv`，再选行） ──
    let mut pre_run = Tsv::new(&PRE_RUN_HEADER);
    {
        let mut pre_row = |san: &mut Sanitize, s: StopRow, is_stop: bool| {
            pre_run.row(&[
                s.source.to_string(),
                s.rule.to_string(),
                s.seq.to_string(),
                s.frame.to_string(),
                stage_label(s.frame),
                u8::from(is_stop).to_string(),
                san.cell(&s.detail),
            ]);
        };
        // ① 编译期界外清单：声明式记录（`native 形参声明`）只落清单行；其余类别＝停点。
        for (i, u) in compile_unsupported.iter().enumerate() {
            match select::compile_outer(i, u) {
                Some(s) => {
                    pre_row(&mut san, s.clone(), true);
                    stops.push(s);
                }
                None => pre_row(
                    &mut san,
                    StopRow {
                        source: COMPILE,
                        rule: select::COMPILE_DECL_NOTE,
                        seq: i as u64,
                        frame: super::dump::F_COMPILE,
                        ts_ms: 0,
                        family: "Unsupported",
                        name: String::new(),
                        anchor: String::new(),
                        reason: String::new(),
                        player: String::new(),
                        context: String::new(),
                        detail: format!("{u:?}"),
                    },
                    false,
                ),
            }
        }
        // ② 引导站：世界启动短路／开跑站链未全过＝停点（无 journal 条目）；〈init〉／
        //    config／main 未完成由 journal `HostRun` 行承载（下方交叉核），这里只落指针行。
        if let Some(stop) = boot_stop {
            let pointer = |rule: &'static str, frame: i32| StopRow {
                source: BOOT,
                rule,
                seq: 0,
                frame,
                ts_ms: 0,
                family: "结构化拒",
                name: String::new(),
                anchor: String::new(),
                reason: String::new(),
                player: String::new(),
                context: String::new(),
                detail:
                    "未完成——停点行在 journal_trigger.tsv 的 HostRun（T-ERR／T-EXIT／T-NOTFOUND）"
                        .into(),
            };
            let s = match stop {
                OpenStop::WorldStart(e) => {
                    let s = select::boot("B-WORLD", format!("begin_world 返 Err：{e}"));
                    pre_row(&mut san, s.clone(), true);
                    stops.push(s);
                    None
                }
                OpenStop::Gate => {
                    let s = select::boot(
                        "B-GATE",
                        "net_join／net_event_state3／net_event_playing 未全过（显式注入面不落 chain_routes；不假开局）".into(),
                    );
                    pre_row(&mut san, s.clone(), true);
                    stops.push(s);
                    None
                }
                OpenStop::Init(_) => Some(pointer("B-INIT", F_INIT)),
                OpenStop::Config(_) => Some(pointer("B-CONFIG", F_CONFIG)),
                OpenStop::Main(_) => Some(pointer("B-MAIN", F_MAIN)),
            };
            if let Some(p) = s {
                pre_row(&mut san, p, false);
            }
        }
        // ③ config 先行重跑的〈init〉链逐函数结局（未完成＝停点；完成＝只落清单行）。
        for (i, r) in init_results.iter().enumerate() {
            match select::init_chain(i, r) {
                Some(s) => {
                    pre_row(&mut san, s.clone(), true);
                    stops.push(s);
                }
                None => pre_row(
                    &mut san,
                    StopRow {
                        source: BOOT_INIT,
                        rule: "T-INIT",
                        seq: i as u64,
                        frame: F_CONFIG,
                        ts_ms: 0,
                        family: "Pending",
                        name: String::new(),
                        anchor: String::new(),
                        reason: String::new(),
                        player: String::new(),
                        context: String::new(),
                        detail: format!("{r:?}"),
                    },
                    false,
                ),
            }
        }
        // ④ 命令泵错误计数（`n>0`＝一条停点行）。
        if let Some(s) = select::pump_error(pump_errors.0.unwrap_or(F_GATE), pump_errors.1) {
            pre_row(&mut san, s.clone(), true);
            stops.push(s);
        }
    }

    // ── 触发器事件 journal ──
    let (trig_total, owner_of_entity) = {
        let exec = chain.script_exec_mut().expect("车道在场");
        let core = &exec.core;
        let names = Names {
            entry_name: &|e: u32| symbols.get(e as usize).cloned(),
            unit_owner: &|h: i32| core.units().get(&h).map(|r| r.owner),
        };
        // unit 实体号→玩家槽（unit-orders 行的玩家列）。
        let mut owner_of_entity: BTreeMap<u32, i32> = BTreeMap::new();
        for (h, rec) in core.units() {
            if let Some(e) = core.world_entity_of(*h) {
                owner_of_entity.insert(e.get(), rec.owner);
            }
        }
        let journal = core.trigger_journal();
        for (i, entry) in journal.iter().enumerate() {
            let frame = o_trig.locate(i);
            let detail = format!("{:?}", entry.op);
            count(&mut kinds, TRIGGER, frame, &detail);
            if let Some(a) = select::anomaly(entry.seq, frame, &entry.op) {
                anomalies.push(a);
            }
            let stop = select::trigger(entry.seq, frame, ts_ms(frame), &entry.op, &names);
            journal_row(
                &mut trig_tsv,
                &mut san,
                entry.seq as usize,
                frame,
                &detail,
                stop.as_ref(),
            );
            if let Some(s) = stop {
                stops.push(s);
            }
        }
        (journal.len(), owner_of_entity)
    };
    // 交叉核：〈init〉／config／main 未完成 ⇒ journal 必有同指的 HostRun 停点行
    // （引导站停点不另造行，免重复计数；journal 缺行即红）。
    if let Some(stop) = boot_stop {
        let (frame, name): (i32, &str) = match stop {
            OpenStop::Init(_) => (F_INIT, "<init>"),
            OpenStop::Config(_) => (F_CONFIG, "config"),
            OpenStop::Main(_) => (F_MAIN, "main"),
            _ => (i32::MIN, ""),
        };
        if !name.is_empty() {
            let ctx = format!("HostRun:{name}");
            let found = stops
                .iter()
                .any(|s| s.source == TRIGGER && s.frame == frame && s.context == ctx);
            assert!(
                found,
                "引导站 {name} 未完成（{stop:?}）但 journal 无同指 HostRun 停点行"
            );
        }
    }

    // ── 世界钟 journal ──
    let tick_total = chain.ticks().journal().len();
    for entry in chain.ticks().journal() {
        let i = entry.seq as usize - 1;
        let frame = o_tick.locate(i);
        let detail = format!("{:?}", entry.op);
        count(&mut kinds, TICK, frame, &detail);
        let stop = select::tick(entry.seq, frame, ts_ms(frame), &entry.op);
        let routine = ROUTINE_TICK_KINDS.contains(&kind_of(&detail));
        if !routine || frame < full_frames || stop.is_some() {
            journal_row(
                &mut tick_tsv,
                &mut san,
                entry.seq as usize,
                frame,
                &detail,
                stop.as_ref(),
            );
        }
        if let Some(s) = stop {
            stops.push(s);
        }
    }

    // ── 单位命令 journal ──
    let uc_total = chain.unit_commands_journal().len();
    for (i, row) in chain.unit_commands_journal().iter().enumerate() {
        let frame = o_uc.locate(i);
        let detail = format!("{row:?}");
        count(&mut kinds, UNIT_ORDERS, frame, &detail);
        let owner = |unit: u32| owner_of_entity.get(&unit).copied();
        let stop = select::unit_order(i, frame, ts_ms(frame), row, &owner);
        journal_row(&mut uc_tsv, &mut san, i, frame, &detail, stop.as_ref());
        if let Some(s) = stop {
            stops.push(s);
        }
    }

    // ── 记录流站路由 ──
    let rt_total = chain.chain_routes().len();
    for (i, r) in chain.chain_routes().iter().enumerate() {
        let frame = o_rt.locate(i);
        let detail = format!("{r:?}");
        count(&mut kinds, ROUTES, frame, &detail);
        let stop = select::route(i, frame, ts_ms(frame), r);
        journal_row(&mut routes_tsv, &mut san, i, frame, &detail, stop.as_ref());
        if let Some(s) = stop {
            stops.push(s);
        }
    }

    // ── 记录流分发事件 journal ──
    let ev_total = chain.command_chain().event_journal().len();
    for (i, ev) in chain.command_chain().event_journal().iter().enumerate() {
        let frame = o_ev.locate(i);
        let detail = format!("{ev:?}");
        count(&mut kinds, EVENTS, frame, &detail);
        let stop = select::event(i, frame, ts_ms(frame), ev);
        journal_row(&mut ev_tsv, &mut san, i, frame, &detail, stop.as_ref());
        if let Some(s) = stop {
            stops.push(s);
        }
    }

    // ── 带戳输入 journal ──
    let st_total = chain.input_bus().stamp_journal().len();
    for (i, row) in chain.input_bus().stamp_journal().iter().enumerate() {
        let frame = o_st.locate(i);
        let detail = format!("{row:?}");
        count(&mut kinds, STAMPS, frame, &detail);
        let stop = select::stamp(i, frame, ts_ms(frame), row);
        journal_row(&mut st_tsv, &mut san, i, frame, &detail, stop.as_ref());
        if let Some(s) = stop {
            stops.push(s);
        }
    }

    // ── AI 线程驱动注记（审计读数，不入触发器 journal；只增不清） ──
    let drive_total = chain
        .script_exec_mut()
        .map(|e| e.ai_drive.notes().len())
        .unwrap_or(0);
    if let Some(exec) = chain.script_exec_mut() {
        for (i, note) in exec.ai_drive.notes().iter().enumerate() {
            let frame = o_drive.locate(i);
            let detail = format!("{note:?}");
            count(&mut kinds, AI_DRIVE, frame, &detail);
            let stop = select::drive_note(i, frame, ts_ms(frame), note);
            journal_row(&mut drive_tsv, &mut san, i, frame, &detail, Some(&stop));
            stops.push(stop);
        }
    }
    // ── AI 状态签名（落盘）＋ A-UNDRIVEN（状态快照判） ──
    let mut ai_tsv = Tsv::new(&[
        "slot",
        "first_frame",
        "last_frame",
        "script_compiled",
        "flags_hex",
        "signature",
    ]);
    for (slot, runs) in ai_runs {
        for r in runs {
            ai_tsv.row(&[
                slot.to_string(),
                stage_label(r.first_frame),
                stage_label(r.last_frame),
                r.state.script_compiled.to_string(),
                format!("{:#x}", r.state.flags),
                san.cell(&select::ai_signature(&r.state)),
            ]);
        }
        // A-UNDRIVEN：末态已置 script_compiled、逐帧采样全程全部线程 runs==0
        // （「已登记未推进」——从未被驱动）。旧口径 `ops_used==0` 在 R90 线程记账下
        // 不再随执行累计（ops 每步重置，真跑线程 ops_used 恒 0 而 runs≥1）——改按
        // runs 判；select.rs 规则表描述行的同步归 R90 窗（STOPMAP-G12-W 登记）。
        // 首现帧＝首次观察到 script_compiled 的采样帧；自该采样起状态变了几段如实写进拒因。
        let Some(first_armed) = runs.iter().find(|r| r.state.script_compiled) else {
            continue;
        };
        let never_driven = runs.iter().all(|r| {
            (0..war3::world_runtime::ai::AI_THREAD_SLOTS)
                .filter_map(|i| r.state.threads.thread(i))
                .all(|t| t.runs == 0)
        });
        let last = runs.last().expect("非空");
        if !never_driven {
            continue;
        }
        let armed_segments = runs.iter().filter(|r| r.state.script_compiled).count();
        let threads: Vec<_> = (0..war3::world_runtime::ai::AI_THREAD_SLOTS)
            .filter_map(|i| last.state.threads.thread(i))
            .collect();
        stops.push(StopRow {
            source: AI_STATE,
            rule: "A-UNDRIVEN",
            seq: u64::try_from(*slot).unwrap_or(u64::MAX),
            frame: first_armed.first_frame,
            ts_ms: ts_ms(first_armed.first_frame),
            family: "Pending",
            // 名＝把该玩家置位的 native（桥级分类按名探针）；线程明细在拒因与包裹层。
            name: "StartMeleeAI".into(),
            anchor: String::new(),
            reason: format!(
                "置 script_compiled=true 后：首见 {}，逐帧采样至 {}（跨 {} 帧）AiPlayerState 全字段{}；全程全部线程 runs==0（从未被驱动；线程 {} 条，code {}）",
                stage_label(first_armed.first_frame),
                stage_label(last.last_frame),
                u64::try_from(last.last_frame - first_armed.first_frame).unwrap_or(0),
                if armed_segments == 1 {
                    "未变（PartialEq 相等）".to_string()
                } else {
                    format!("分 {armed_segments} 段")
                },
                threads.len(),
                threads
                    .first()
                    .map(|t| t.code.to_string())
                    .unwrap_or_else(|| "-".into())
            ),
            player: slot.to_string(),
            context: select::ai_signature(&first_armed.state),
            detail: select::ai_signature(&last.state),
        });
    }

    // ── AI 线未启动（语料闭包事实；非 journal） ──
    if let Some(detail) = no_launch {
        stops.push(select::corpus_no_launch(F_MAIN, detail));
    }

    // ── kinds 直方图 ──
    let mut kinds_tsv = Tsv::new(&["source", "frame", "stage", "kind", "count"]);
    for ((source, frame, kind), n) in &kinds {
        kinds_tsv.row(&[
            source.to_string(),
            frame.to_string(),
            stage_label(*frame),
            kind.clone(),
            n.to_string(),
        ]);
    }
    let sum = |source: &'static str| -> u64 {
        kinds
            .iter()
            .filter(|((s, _, _), _)| *s == source)
            .map(|(_, c)| *c)
            .sum()
    };
    assert_eq!(
        sum(TRIGGER) as usize,
        trig_total,
        "trigger journal 计数守恒"
    );
    assert_eq!(sum(TICK) as usize, tick_total, "tick journal 计数守恒");
    assert_eq!(
        sum(UNIT_ORDERS) as usize,
        uc_total,
        "unit-orders journal 计数守恒"
    );
    assert_eq!(sum(ROUTES) as usize, rt_total, "chain-routes 计数守恒");
    assert_eq!(sum(EVENTS) as usize, ev_total, "chain-events 计数守恒");
    assert_eq!(sum(STAMPS) as usize, st_total, "input-stamps 计数守恒");
    assert_eq!(
        sum(AI_DRIVE) as usize,
        drive_total,
        "ai-drive notes conservation"
    );

    // ── 停点行（时间序） ──
    stops.sort_by_key(select::order_key);
    let mut stops_tsv = Tsv::new(&[
        "frame", "stage", "ts_ms", "source", "rule", "family", "name", "anchor", "reason",
        "player", "context", "seq", "detail",
    ]);
    let mut by_rule: BTreeMap<&'static str, u64> = BTreeMap::new();
    for s in &stops {
        *by_rule.entry(s.rule).or_default() += 1;
        stops_tsv.row(&[
            s.frame.to_string(),
            stage_label(s.frame),
            s.ts_ms.to_string(),
            s.source.to_string(),
            s.rule.to_string(),
            s.family.to_string(),
            san.cell(&s.name),
            s.anchor.clone(),
            san.cell(&s.reason),
            san.cell(&s.player),
            san.cell(&s.context),
            s.seq.to_string(),
            san.cell(&s.detail),
        ]);
    }
    let stop_kinds = by_rule
        .iter()
        .map(|(r, c)| format!("{r}={c}"))
        .collect::<Vec<_>>()
        .join(";");

    // ── 读数异常行（时间序；非停点） ──
    anomalies.sort_by_key(|a| (a.frame, a.seq));
    let mut anomalies_tsv = Tsv::new(&["seq", "frame", "stage", "field", "int_bits", "detail"]);
    for a in &anomalies {
        anomalies_tsv.row(&[
            a.seq.to_string(),
            a.frame.to_string(),
            stage_label(a.frame),
            a.field.to_string(),
            a.int_bits.to_string(),
            san.cell(&a.detail),
        ]);
    }

    let mut files = Vec::new();
    for (name, tsv) in [
        ("frames.tsv", frames_tsv),
        ("pre_run.tsv", pre_run),
        ("journal_trigger.tsv", trig_tsv),
        ("journal_tick.tsv", tick_tsv),
        ("journal_unit_orders.tsv", uc_tsv),
        ("journal_routes.tsv", routes_tsv),
        ("journal_events.tsv", ev_tsv),
        ("journal_stamps.tsv", st_tsv),
        ("journal_drive.tsv", drive_tsv),
        ("ai_signatures.tsv", ai_tsv),
        ("kinds.tsv", kinds_tsv),
        ("stops.tsv", stops_tsv),
        ("anomalies.tsv", anomalies_tsv),
    ] {
        let rows = tsv.rows;
        if let Some(dir) = out_dir {
            tsv.write(&Path::new(dir).join(name))
                .unwrap_or_else(|e| panic!("落盘 {name} 失败：{e}"));
        }
        files.push((name.to_string(), rows));
    }
    Collected {
        stops,
        stop_kinds,
        anomalies,
        san,
        files,
        totals: (
            trig_total,
            tick_total,
            uc_total,
            rt_total,
            ev_total,
            st_total,
            drive_total,
        ),
    }
}
