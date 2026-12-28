//! 单次跑：引导→帧循环→逐帧 AI 状态采样→交给 [`super::report`] 落盘选行。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::ai::drive::{DriveNote, ThreadDisposition};
use war3::world_runtime::ai::AiPlayerState;

use super::dump::{stage_label, Origins, Tsv};
use super::lane::{self, ExecHost, OpenStop, FRAME_MS};
use super::select::{Aggregated, Anomaly, StopRow};
use war3::script_runtime::compiler::CompileUnsupported;

/// 一次跑的输入：场景（会话域显式注入差）×地图。
pub struct Spec<'a> {
    pub scenario: &'a str,
    /// 追加的电脑控制者注入槽（写 `players_state[槽].controller`＝`SetPlayerController`
    /// 写域记录；控制者值＝语料 `MAP_CONTROL_COMPUTER` 常量，跑内机械解析）；
    /// `None`＝B8 原注入。
    pub computer_slot: Option<i32>,
    /// AI 线未启动行（`Some(语料事实文本)`＝造一行 C-NOLAUNCH；主文件按
    /// `stopmap::corpus` 机械计数给）。
    pub no_launch: Option<String>,
    pub archive: &'a str,
    pub inner: &'a str,
    pub map_tag: &'a str,
}

/// 一次跑的产物。
pub struct Report {
    pub run_tag: String,
    pub scenario: String,
    pub map: String,
    /// 语料缺席（`SKIP_ENV`，与 B8 同口径）。
    pub skipped: bool,
    /// `meta.txt` 同文（key, value）。
    pub meta: Vec<(String, String)>,
    /// 停点出现行（时间序）。
    pub stops: Vec<StopRow>,
    /// 同键聚合（首现序）。
    pub agg: Vec<Aggregated>,
    /// 读数异常行（时间序；非停点）。
    pub anomalies: Vec<Anomaly>,
    /// 落盘文件名→数据行数（未落盘＝空）。
    pub files: Vec<(String, usize)>,
    /// 末次 AI 状态签名（玩家槽→签名；无 AI 玩家＝空）。
    pub ai_end: Vec<(i32, String)>,
}

/// 落盘面输入（[`super::report::collect`] 的实参包）。
pub struct Input<'a> {
    pub run_tag: &'a str,
    pub scenario: &'a str,
    pub frames: usize,
    pub symbols: &'a [String],
    /// 七源 journal 的阶段标记（触发器事件／世界钟／单位命令／站路由／分发事件／带戳输入）。
    pub marks: &'a Marks,
    pub ai_runs: &'a BTreeMap<i32, Vec<SigRun>>,
    pub out_dir: Option<&'a Path>,
    pub full_frames: i32,
    pub no_launch: Option<String>,
    pub frames_tsv: Tsv,
    /// 编译期界外构造清单（不落 journal）。
    pub compile_unsupported: &'a [CompileUnsupported],
    /// config 先行重跑的〈init〉链逐函数结局（不落 journal）。
    pub init_results: &'a [Result<VmExit, VmError>],
    /// 引导站停点（世界启动／开跑站链两变体无 journal 条目，据此造行）。
    pub boot_stop: Option<&'a OpenStop>,
    /// 命令泵错误（首次非零帧, 末计数；不落 journal）。
    pub pump_errors: (Option<i32>, u32),
}

/// 七源 journal 的阶段标记。
#[derive(Default)]
pub struct Marks {
    pub trig: Origins,
    pub tick: Origins,
    pub uc: Origins,
    pub rt: Origins,
    pub ev: Origins,
    pub st: Origins,
    pub drive: Origins,
}

/// 七源 journal 当前长度。
#[derive(Clone, Copy)]
pub struct Lens {
    pub trig: usize,
    pub tick: usize,
    pub uc: usize,
    pub rt: usize,
    pub ev: usize,
    pub st: usize,
    pub drive: usize,
}

pub fn lens(chain: &mut WorldEntryChain) -> Lens {
    Lens {
        trig: chain
            .script_exec_mut()
            .map(|e| e.core.trigger_journal().len())
            .unwrap_or(0),
        tick: chain.ticks().journal().len(),
        uc: chain.unit_commands_journal().len(),
        rt: chain.chain_routes().len(),
        ev: chain.command_chain().event_journal().len(),
        st: chain.input_bus().stamp_journal().len(),
        drive: chain
            .script_exec_mut()
            .map(|e| e.ai_drive.notes().len())
            .unwrap_or(0),
    }
}

/// 一段 `AiPlayerState` 全字段未变（`PartialEq` 相等）的连续采样。
pub struct SigRun {
    pub state: AiPlayerState,
    pub first_frame: i32,
    pub last_frame: i32,
}

fn sample_ai(chain: &mut WorldEntryChain, frame: i32, runs: &mut BTreeMap<i32, Vec<SigRun>>) {
    let Some(exec) = chain.script_exec_mut() else {
        return;
    };
    for (slot, p) in exec.core.ai().players.iter() {
        let state = p.clone();
        let v = runs.entry(*slot).or_default();
        match v.last_mut() {
            Some(last) if last.state == state => last.last_frame = frame,
            _ => v.push(SigRun {
                state,
                first_frame: frame,
                last_frame: frame,
            }),
        }
    }
}

/// 跑一局：`frames` 帧（B8 帧循环同式），`out_root`＝落盘根目录（`None`＝只算不落盘）。
pub fn run(spec: &Spec<'_>, frames: usize, out_root: Option<&Path>, full_frames: i32) -> Report {
    let run_tag = format!("{}_{}", spec.map_tag, spec.scenario);
    let out_dir: Option<PathBuf> = out_root.map(|r| r.join(&run_tag));
    if let Some(d) = &out_dir {
        std::fs::create_dir_all(d).expect("建输出目录");
    }
    let Some(map) = lane::extract_map(spec.archive, spec.inner, &run_tag) else {
        return Report {
            run_tag,
            scenario: spec.scenario.to_string(),
            map: spec.inner.to_string(),
            skipped: true,
            meta: Vec::new(),
            stops: Vec::new(),
            agg: Vec::new(),
            anomalies: Vec::new(),
            files: Vec::new(),
            ai_end: Vec::new(),
        };
    };
    let rep = run_inner(
        spec,
        &map,
        frames,
        out_dir.as_deref(),
        full_frames,
        &run_tag,
    );
    let _ = std::fs::remove_file(&map);
    rep
}

#[allow(clippy::too_many_arguments)]
fn run_inner(
    spec: &Spec<'_>,
    map: &Path,
    frames: usize,
    out_dir: Option<&Path>,
    full_frames: i32,
    run_tag: &str,
) -> Report {
    let t0 = Instant::now();
    let store = lane::EffectiveStore::open(map);
    let (unit, words, symbol_names, unsupported) = lane::compile(&store);
    // comp 场景的电脑控制者值：语料常量声明右值（Convert 族＝实参整值）。
    let computer = match spec.computer_slot {
        Some(slot) => {
            let text = String::from_utf8(unit.common_j.clone()).expect("common.j UTF-8");
            Some((
                slot,
                crate::common::jass_corpus::corpus_convert(&text, "MAP_CONTROL_COMPUTER"),
            ))
        }
        None => None,
    };
    let mut host = ExecHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let mut marks = Marks::default();
    let mut ai_runs: BTreeMap<i32, Vec<SigRun>> = BTreeMap::new();
    // 站标记＝七源 journal 当前长度→帧号，＋该点 AI 状态采样。
    let mut stage = |f: i32, chain: &mut WorldEntryChain| {
        let l = lens(chain);
        marks.trig.mark(l.trig, f);
        marks.tick.mark(l.tick, f);
        marks.uc.mark(l.uc, f);
        marks.rt.mark(l.rt, f);
        marks.ev.mark(l.ev, f);
        marks.st.mark(l.st, f);
        marks.drive.mark(l.drive, f);
        sample_ai(chain, f, &mut ai_runs);
    };
    let mut init_results: Vec<Result<VmExit, VmError>> = Vec::new();
    let opened = lane::open(
        &mut host,
        map,
        words,
        symbol_names,
        computer,
        &mut init_results,
        |f, chain| stage(f, chain),
        run_tag,
    );
    let (mut chain, boot_stop, ai_audit) = match opened {
        Ok(o) => (o.chain, None, o.ai_audit),
        Err((c, s, a)) => (c, Some(s), a),
    };
    if let Some(stop) = &boot_stop {
        stage(stop.frame(), &mut chain);
    }
    let symbols: Vec<String> = chain
        .script_symbols()
        .map(<[String]>::to_vec)
        .unwrap_or_default();
    // 帧驱动：25ms 固定步（B8 同式；host timer_refresh_048 同步）。
    let mut frames_tsv = Tsv::new(&[
        "frame",
        "ts_ms",
        "wall_us",
        "gate_open",
        "game_ticks",
        "idle_tick",
        "async_idle",
        "top_up_grants",
        "trig_new",
        "tick_new",
        "uc_new",
        "rt_new",
        "game_ms",
    ]);
    let mut wall_frames_us = 0u128;
    let mut slowest = (0i32, 0u128);
    let mut pump_first: Option<i32> = None;
    if boot_stop.is_none() {
        for f in 0..frames {
            let ts = (f as i32 + 1) * FRAME_MS;
            host.now_sec = ts as f32 / 1000.0;
            stage(f as i32, &mut chain);
            let before = lens(&mut chain);
            let tf = Instant::now();
            let report = chain.frame(&mut host, ts).expect("帧应过（在局+分母非零）");
            let wall = tf.elapsed().as_micros();
            wall_frames_us += wall;
            if wall > slowest.1 {
                slowest = (f as i32, wall);
            }
            // 命令泵错误计数：只增不清；首次非零帧记下（停点行的首现帧）。
            if pump_first.is_none() && chain.chain_pump_errors() > 0 {
                pump_first = Some(f as i32);
            }
            let after = lens(&mut chain);
            let game_ms = chain.world().clock.game_ms_1c70;
            frames_tsv.row(&[
                f.to_string(),
                ts.to_string(),
                wall.to_string(),
                report.gate_open.to_string(),
                report.cause.game_ticks.to_string(),
                report.cause.idle_tick.to_string(),
                report.cause.async_idle.to_string(),
                report.top_up_grants.to_string(),
                (after.trig - before.trig).to_string(),
                (after.tick - before.tick).to_string(),
                (after.uc - before.uc).to_string(),
                (after.rt - before.rt).to_string(),
                game_ms.to_string(),
            ]);
            // 采样在帧后：本帧内发生的状态变化归本帧。
            stage(f as i32, &mut chain);
        }
    }
    let pump_errors = (pump_first, chain.chain_pump_errors());
    // 命令链步进 journal：纯步进读数（无拒面语义），只记条数不入停点规则。
    let chain_steps = chain.command_chain().journal().len();
    let game_ms = chain.world().clock.game_ms_1c70;
    // AI 供给审计快照（G12 供给器逐请求填充；base 场景无请求＝空表）。
    let audits = ai_audit.snapshot();
    let ai_unit_audits = if audits.is_empty() {
        "none（无 AI 单元请求）".to_string()
    } else {
        audits
            .iter()
            .map(|a| {
                format!(
                    "{req}: common.j={sj}:{bj} common.ai={sa}:{ba} {sc}={ss}:{bs} words={w} symbols={sy} unsupported={u}",
                    req = a.requested_script,
                    sj = a.common_j.source,
                    bj = a.common_j.bytes,
                    sa = a.common_ai.source,
                    ba = a.common_ai.bytes,
                    sc = a.script.served_name,
                    ss = a.script.source,
                    bs = a.script.bytes,
                    w = a.words,
                    sy = a.symbols,
                    u = a.unsupported,
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    drop(stage);
    let ai_drive = ai_drive_summary(&mut chain, &marks.drive);
    let collected = super::report::collect(
        &mut chain,
        Input {
            run_tag,
            scenario: spec.scenario,
            frames: if boot_stop.is_some() { 0 } else { frames },
            symbols: &symbols,
            marks: &marks,
            ai_runs: &ai_runs,
            out_dir,
            full_frames,
            no_launch: spec.no_launch.clone(),
            frames_tsv,
            compile_unsupported: &unsupported,
            init_results: &init_results,
            boot_stop: boot_stop.as_ref(),
            pump_errors,
        },
    );
    let ai_end: Vec<(i32, String)> = ai_runs
        .iter()
        .map(|(s, v)| {
            (
                *s,
                super::select::ai_signature(&v.last().expect("非空").state),
            )
        })
        .collect();
    let init_fails = init_results
        .iter()
        .filter(|r| matches!(r, Ok(exit) if exit.code != war3::jass::EXIT_COMPLETED) || r.is_err())
        .count();
    let meta = vec![
        ("run".into(), run_tag.to_string()),
        ("scenario".into(), spec.scenario.to_string()),
        ("map".into(), format!("{}:{}", spec.archive, spec.inner)),
        (
            "computer_injection".into(),
            computer
                .map(|(s, c)| format!("players_state[{s}].controller={c}（MAP_CONTROL_COMPUTER）"))
                .unwrap_or_else(|| "none".into()),
        ),
        ("chain_hash".into(), format!("{:#010x}", unit.chain_hash)),
        (
            "frames".into(),
            if boot_stop.is_some() { 0 } else { frames }.to_string(),
        ),
        ("frame_ms".into(), FRAME_MS.to_string()),
        (
            "main_exit".into(),
            if boot_stop.is_none() {
                format!("{}", war3::jass::EXIT_COMPLETED)
            } else {
                "-".into()
            },
        ),
        (
            "boot_stop".into(),
            boot_stop
                .as_ref()
                .map(|s| format!("{s:?}"))
                .unwrap_or_else(|| "none".into()),
        ),
        (
            "compile_unsupported".into(),
            format!(
                "{} 条（{}＝声明式记录非停点 {} 条；其余界外 {} 条）",
                unsupported.len(),
                super::select::COMPILE_DECL_NOTE,
                unsupported
                    .iter()
                    .filter(|u| u.what == super::select::COMPILE_DECL_NOTE)
                    .count(),
                unsupported
                    .iter()
                    .filter(|u| u.what != super::select::COMPILE_DECL_NOTE)
                    .count()
            ),
        ),
        (
            "init_chain".into(),
            format!(
                "{} 个〈init〉函数（未完成 {}）",
                init_results.len(),
                init_fails
            ),
        ),
        ("chain_pump_errors".into(), pump_errors.1.to_string()),
        ("chain_steps".into(), chain_steps.to_string()),
        ("game_ms_end".into(), game_ms.to_string()),
        (
            "world_units".into(),
            chain
                .script_exec_mut()
                .map(|e| e.core.world_unit_count())
                .unwrap_or(0)
                .to_string(),
        ),
        ("wall_ms_total".into(), t0.elapsed().as_millis().to_string()),
        ("wall_us_frames_sum".into(), wall_frames_us.to_string()),
        (
            "slowest_frame".into(),
            format!("frame:{} wall_us:{}", slowest.0, slowest.1),
        ),
        (
            "journal_totals".into(),
            format!(
                "trigger={} tick={} unit_orders={} routes={} events={} stamps={} drive={}",
                collected.totals.0,
                collected.totals.1,
                collected.totals.2,
                collected.totals.3,
                collected.totals.4,
                collected.totals.5,
                collected.totals.6
            ),
        ),
        (
            "file_rows".into(),
            collected
                .files
                .iter()
                .map(|(n, c)| format!("{n}={c}"))
                .collect::<Vec<_>>()
                .join(" "),
        ),
        ("stops".into(), collected.stops.len().to_string()),
        ("stop_kinds".into(), collected.stop_kinds),
        ("anomalies".into(), collected.anomalies.len().to_string()),
        ("sanitized_chars".into(), collected.san.replaced.to_string()),
        (
            "ai_state_runs".into(),
            ai_runs
                .iter()
                .map(|(s, v)| {
                    let segs = v
                        .iter()
                        .map(|r| {
                            format!(
                                "{}..{}",
                                super::dump::stage_label(r.first_frame),
                                super::dump::stage_label(r.last_frame)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    format!("{s}:{}段[{segs}]", v.len())
                })
                .collect::<Vec<_>>()
                .join(" | "),
        ),
        (
            "ai_end".into(),
            ai_end
                .iter()
                .map(|(s, sig)| format!("{s}:{sig}"))
                .collect::<Vec<_>>()
                .join(" | "),
        ),
        (
            "ai_supply".into(),
            "installed=true（E-0330 G12：script_bootstrap::ChainScriptStore+StoreAiUnitSource，E-0130 生效序）".into(),
        ),
        ("ai_unit_audits".into(), ai_unit_audits),
        ("ai_drive".into(), ai_drive),
    ];
    // `meta.txt`：键=值逐行（值内换行→空格；单行一键）。
    if let Some(dir) = out_dir {
        let text: String = meta
            .iter()
            .map(|(k, v)| format!("{k}={}\n", v.replace(['\n', '\r'], " ")))
            .collect();
        std::fs::write(Path::new(dir).join("meta.txt"), text).expect("落盘 meta.txt");
    }
    let agg = super::select::aggregate(&collected.stops);
    Report {
        run_tag: run_tag.to_string(),
        scenario: spec.scenario.to_string(),
        map: spec.inner.to_string(),
        skipped: false,
        meta,
        stops: collected.stops,
        agg,
        anomalies: collected.anomalies,
        files: collected.files,
        ai_end,
    }
}

/// AI 驱动步进聚合（meta 键 `ai_drive`）：`ai_drive.notes()` 全程逐条数
/// `ThreadStep` 处置（返回码→排程落账），首步帧＝journal 阶段标注。无线程步进
/// ＝`steps=0`。
fn ai_drive_summary(chain: &mut WorldEntryChain, origins: &Origins) -> String {
    let Some(exec) = chain.script_exec_mut() else {
        return "steps=0".into();
    };
    let mut op_limit = 0u64;
    let mut suspended = 0u64;
    let mut sync_wait = 0u64;
    let mut idle: BTreeMap<u32, u64> = BTreeMap::new();
    let mut resumed: BTreeMap<u32, u64> = BTreeMap::new();
    let mut first: Option<String> = None;
    for (i, note) in exec.ai_drive.notes().iter().enumerate() {
        let DriveNote::ThreadStep {
            disposition, code, ..
        } = note
        else {
            continue;
        };
        if first.is_none() {
            first = Some(format!("{}(code={code})", stage_label(origins.locate(i))));
        }
        match disposition {
            ThreadDisposition::OpLimitYield { .. } => op_limit += 1,
            ThreadDisposition::Suspended { .. } => suspended += 1,
            ThreadDisposition::SyncWait => sync_wait += 1,
            ThreadDisposition::Idle { code } => *idle.entry(*code).or_default() += 1,
            ThreadDisposition::Resumed { code } => *resumed.entry(*code).or_default() += 1,
        }
    }
    let steps = op_limit
        + suspended
        + sync_wait
        + idle.values().sum::<u64>()
        + resumed.values().sum::<u64>();
    let codes = |m: &BTreeMap<u32, u64>| -> String {
        m.iter()
            .map(|(c, n)| format!("{n}x code{c}"))
            .collect::<Vec<_>>()
            .join("/")
    };
    format!(
        "steps={steps} op_limit={op_limit} suspended={suspended} sync_wait={sync_wait} idle({}) resumed({}) first={}",
        codes(&idle),
        codes(&resumed),
        first.unwrap_or_else(|| "-".into()),
    )
}
