//! 「停点表」机械汇总：`stopmap.md`（人读，按首现帧序）＋`stopmap_aggregate.tsv`
//! （跨跑合并，机读）＋静态登记面落盘。表内每一行都回指源条目的（源, seq）
//! （七源 journal／`pre_run.tsv`／AI 快照／语料闭包事实），归类列只取
//! [`super::classify`] 侧表——表外无手抄。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_events;

use super::check::Verified;
use super::classify::{self, Classification, UNCLASSIFIED};
use super::dump::{stage_label, Sanitize, Tsv};
use super::run::Report;
use super::select::{order_key, AggKey, Aggregated};

/// 桥级分类（口径＝`native_coverage_audit_e0211.rs`：名×空参 `try_call` 五类；
/// 探针用独立新 `TickExecCore`——发散时助手整体换新，不碰跑完的车道）。
pub fn bridge_class(name: &str) -> Option<String> {
    if war3::jass::native(name).is_none() {
        return None;
    }
    let mut core = TickExecCore::new();
    let (class, what) = crate::common::native_ledger::classify(&mut core, name);
    Some(match what {
        Some(w) => format!("{class:?}：{w}"),
        None => format!("{class:?}"),
    })
}

fn md_cell(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn write_text(path: &Path, text: &str) -> usize {
    std::fs::write(path, text).unwrap_or_else(|e| panic!("落盘 {} 失败：{e}", path.display()));
    text.lines().filter(|l| !l.is_empty()).count()
}

fn meta<'a>(rep: &'a Report, key: &str) -> &'a str {
    rep.meta
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .unwrap_or("")
}

const EVENT_KEYS: [(u32, &str); 4] = [
    (war3::worldclock::key::GAME_TICK, "GAME_TICK"),
    (war3::worldclock::key::IDLE_TICK, "IDLE_TICK"),
    (war3::worldclock::key::ASYNC_IDLE_TICK, "ASYNC_IDLE_TICK"),
    (war3::netsession::va::KEY_SAVE_COMPLETE, "KEY_SAVE_COMPLETE"),
];

/// 产品自述登记行（表名, 条目）全集：消费侧按事件键／宿主契约／触发器事件源侧。
fn register_entries() -> Vec<(String, &'static war3::world_events::ConsumerEntry)> {
    let mut v = Vec::new();
    for (key, label) in EVENT_KEYS {
        for e in world_events::consumers_for(key) {
            v.push((format!("consumers_for:{label}(0x{key:08x})"), e));
        }
    }
    for e in world_events::host_contracts() {
        v.push(("host_contracts".to_string(), e));
    }
    for e in world_events::trigger_sources() {
        v.push(("trigger_sources".to_string(), e));
    }
    v
}

/// 三张静态登记面（消费侧按事件键／宿主契约／触发器事件源侧）＋未接线输入清单。
fn static_register(out_root: &Path, files: &mut Vec<(String, usize)>) {
    let mut san = Sanitize::default();
    let mut reg = Tsv::new(&["table", "name", "status", "chain", "evidence"]);
    for (table, e) in register_entries() {
        reg.row(&[
            table,
            e.name.to_string(),
            format!("{:?}", e.status),
            san.cell(e.chain),
            san.cell(e.evidence),
        ]);
    }
    let n = reg
        .write(&out_root.join("static_register.tsv"))
        .unwrap_or_else(|e| panic!("落盘失败：{e}"));
    files.push(("static_register.tsv".into(), n));

    let mut text = String::from(
        "world_entry::MISSING_INPUTS（链级可玩性审计的未接线输入清单，产品只读视图原文）：\n",
    );
    for (i, s) in war3::world_entry::MISSING_INPUTS.iter().enumerate() {
        text.push_str(&format!("  [{i}] {}\n", san.cell(s)));
    }
    let n = write_text(&out_root.join("missing_inputs.txt"), &text);
    files.push(("missing_inputs.txt".into(), n));
}

/// 表行（合并表与单跑表共用）。
struct Line {
    first_frame: i32,
    runs: String,
    source: &'static str,
    rule: &'static str,
    family: &'static str,
    name: String,
    anchor: String,
    reason: String,
    context: String,
    players: String,
    count: u64,
    last_frame: i32,
    first_loc: String,
    bridge: String,
    class: &'static str,
    evidence: String,
    note: String,
}

fn agg_key(a: &Aggregated) -> AggKey {
    let f = &a.first;
    (
        f.source,
        f.rule,
        f.family,
        f.name.clone(),
        f.anchor.clone(),
        f.reason.clone(),
        f.context.clone(),
    )
}

const N_COLS: usize = 18;
/// Markdown 表数据列数（＝`MD_HEADER` 去掉序号列）。
const N_MD_CELLS: usize = N_COLS - 1;
const MD_HEADER: [&str; N_COLS] = [
    "#",
    "首现帧",
    "阶段",
    "跑",
    "源",
    "规则",
    "类别",
    "名",
    "地址锚",
    "拒因",
    "玩家",
    "包裹层",
    "次数",
    "末次帧",
    "首现定位",
    "桥级分类",
    "归类",
    "证据指针／备注",
];

const TSV_HEADER: [&str; N_COLS] = [
    "first_frame_min",
    "stage",
    "runs",
    "source",
    "rule",
    "family",
    "name",
    "anchor",
    "reason",
    "context",
    "players",
    "occurrences_total",
    "last_frame_max",
    "first_loc",
    "bridge_class",
    "class",
    "evidence",
    "note",
];

struct Merged<'a> {
    runs: Vec<(&'a Report, &'a Aggregated)>,
}

impl Line {
    fn of(runs: &[(&Report, &Aggregated)], bridge: &BTreeMap<String, String>) -> Line {
        let first = &runs[0].1.first;
        let class = classify::lookup(first).unwrap_or(Classification {
            class: UNCLASSIFIED,
            evidence: String::new(),
            note: String::new(),
        });
        let runs_col = runs
            .iter()
            .map(|(r, _)| r.run_tag.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let players = {
            let mut v: Vec<&str> = runs
                .iter()
                .map(|(_, a)| a.first.player.as_str())
                .filter(|p| !p.is_empty())
                .collect();
            v.sort_unstable();
            v.dedup();
            v.join(",")
        };
        Line {
            first_frame: runs.iter().map(|(_, a)| a.first.frame).min().unwrap_or(0),
            runs: runs_col,
            source: first.source,
            rule: first.rule,
            family: first.family,
            name: first.name.clone(),
            anchor: first.anchor.clone(),
            reason: first.reason.clone(),
            context: first.context.clone(),
            players,
            count: runs.iter().map(|(_, a)| a.count).sum(),
            last_frame: runs.iter().map(|(_, a)| a.last_frame).max().unwrap_or(0),
            first_loc: format!("{}#{}", first.source, first.seq),
            bridge: bridge.get(&first.name).cloned().unwrap_or_default(),
            class: class.class,
            evidence: class.evidence,
            note: class.note,
        }
    }

    /// Markdown 表的数据列（不含序号列；与 [`MD_HEADER`] 去掉首列后逐列对应）。
    fn md_cells(&self) -> [String; N_MD_CELLS] {
        [
            self.first_frame.to_string(),
            stage_label(self.first_frame),
            self.runs.clone(),
            self.source.to_string(),
            self.rule.to_string(),
            self.family.to_string(),
            self.name.clone(),
            self.anchor.clone(),
            self.reason.clone(),
            self.players.clone(),
            self.context.clone(),
            self.count.to_string(),
            self.last_frame.to_string(),
            self.first_loc.clone(),
            self.bridge.clone(),
            self.class.to_string(),
            format!("{} {}", self.evidence, self.note)
                .trim()
                .to_string(),
        ]
    }

    /// 机读 TSV 的列（与 [`TSV_HEADER`] 逐列对应；证据指针与备注分列）。
    fn tsv_cells(&self) -> [String; N_COLS] {
        [
            self.first_frame.to_string(),
            stage_label(self.first_frame),
            self.runs.clone(),
            self.source.to_string(),
            self.rule.to_string(),
            self.family.to_string(),
            self.name.clone(),
            self.anchor.clone(),
            self.reason.clone(),
            self.context.clone(),
            self.players.clone(),
            self.count.to_string(),
            self.last_frame.to_string(),
            self.first_loc.clone(),
            self.bridge.clone(),
            self.class.to_string(),
            self.evidence.clone(),
            self.note.clone(),
        ]
    }

    fn md(&self, idx: usize, san: &mut Sanitize) -> String {
        let cells: Vec<String> = self
            .md_cells()
            .iter()
            .map(|c| md_cell(&san.cell(c)))
            .collect();
        format!(
            "| {} |\n",
            [vec![idx.to_string()], cells].concat().join(" | ")
        )
    }

    fn tsv(&self, san: &mut Sanitize) -> Vec<String> {
        self.tsv_cells().iter().map(|c| san.cell(c)).collect()
    }
}

fn md_table(md: &mut String, san: &mut Sanitize, lines: &[Line]) {
    assert_eq!(MD_HEADER.len(), N_MD_CELLS + 1, "表头列数与数据列数不符");
    md.push_str(&format!("| {} |\n", MD_HEADER.join(" | ")));
    md.push_str(&format!(
        "|{}|\n",
        MD_HEADER
            .iter()
            .map(|_| "---")
            .collect::<Vec<_>>()
            .join("|")
    ));
    for (i, l) in lines.iter().enumerate() {
        md.push_str(&l.md(i + 1, san));
    }
    md.push('\n');
}

/// 写汇总表；返回落盘文件名→数据行数。`repro`＝文末复跑命令块（调用方按测试名／
/// 帧窗拼好传入）；`verified`＝[`super::check`] 回读核验结果（文末对账表同源）；
/// `corpus`＝语料闭包事实文本（`stopmap::corpus::Facts::render`）。
pub fn write(
    out_root: &Path,
    reports: &[Report],
    verified: &[Verified],
    corpus: &str,
    repro: &str,
) -> Vec<(String, usize)> {
    let mut files = Vec::new();
    static_register(out_root, &mut files);
    let mut san = Sanitize::default();
    let live: Vec<&Report> = reports.iter().filter(|r| !r.skipped).collect();

    // ── 桥级分类：停点名里是 native 名的，逐名探针 ──
    let native_names: BTreeSet<String> = live
        .iter()
        .flat_map(|r| r.stops.iter())
        .map(|s| s.name.clone())
        .filter(|n| war3::jass::native(n).is_some())
        .collect();
    let bridge: BTreeMap<String, String> = native_names
        .iter()
        .map(|n| (n.clone(), bridge_class(n).expect("native 名必有桥级分类")))
        .collect();
    let unsupported_now = crate::common::native_ledger::table_unsupported();

    // ── 跨跑合并（同键＝规则＋类＋名＋锚＋拒因＋包裹层；序＝首现帧→源名次→seq，与各跑表同一把序键） ──
    let mut merged: Vec<Merged<'_>> = Vec::new();
    let mut index: BTreeMap<AggKey, usize> = BTreeMap::new();
    for rep in &live {
        for a in &rep.agg {
            let key = agg_key(a);
            match index.get(&key) {
                Some(i) => merged[*i].runs.push((rep, a)),
                None => {
                    index.insert(key, merged.len());
                    merged.push(Merged {
                        runs: vec![(rep, a)],
                    });
                }
            }
        }
    }
    // 序键与各跑表同源（帧→源名次→seq）：同帧内按源名次排列（如 ai-drive 的成因行
    // 排在 ai-state 的后果行之前），不按规则名／名字母序。
    merged.sort_by_key(|m| {
        let first = m.runs.iter().map(|(_, a)| a.first.frame).min().unwrap_or(0);
        (
            first,
            order_key(&m.runs[0].1.first).1,
            m.runs[0].1.first.seq,
        )
    });
    let merged_lines: Vec<Line> = merged.iter().map(|m| Line::of(&m.runs, &bridge)).collect();

    let mut md = String::new();
    md.push_str("# melee 停点表（STOPMAP-W，机械生成——勿手改；每行回指源条目）\n\n");
    md.push_str(&format!(
        "生成器＝`crates/war3/tests/melee_stopmap_e0269.rs`；规则表与帧号约定见 `stopmap/select.rs`／`stopmap/mod.rs` 模块头。\
         「类别」＝任务书五类（native／命令／Pending／Unsupported／结构化拒，规则机械给）；「桥级分类」＝`native_coverage_audit_e0211` \
         口径（名×空参探针五类：ArmedOk／ArmedReject／TableUnsupported／NotInTable／Panic），非 native 名留空；「归类」＝`stopmap/classify.rs` \
         侧表（三类之一，`{UNCLASSIFIED}`＝侧表未收）。当下桥级台账 TableUnsupported＝{} 名。\n\n",
        unsupported_now.len()
    ));
    let unclassified = merged_lines
        .iter()
        .filter(|l| l.class == UNCLASSIFIED)
        .count();
    md.push_str(&format!(
        "合并表 {} 行；归类侧表未收（`{UNCLASSIFIED}`）{unclassified} 行。\n\n",
        merged_lines.len()
    ));

    // §0 跑清单
    md.push_str("## 跑清单\n\n");
    md.push_str("| 跑 | 场景 | 地图（档:内路径） | 电脑控制者注入 | 帧数 | 游戏时 ms | 世界单位 | 墙钟 ms | journal 条数 trig/tick/orders/routes/events/stamps/drive | 停点行（按规则） | 读数异常行 | AI 末态签名（玩家槽→签名；空＝无 AI 玩家） | 引导停点 | AI 供给面（G12）／驱动步进 | 引导读数（main 出口码／编译期界外／〈init〉链／命令泵错误／命令链步数） |\n");
    md.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for rep in &live {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {}（{}） | {} | {} | {} | {} | {} |\n",
            rep.run_tag,
            rep.scenario,
            md_cell(&san.cell(meta(rep, "map"))),
            md_cell(&san.cell(meta(rep, "computer_injection"))),
            meta(rep, "frames"),
            meta(rep, "game_ms_end"),
            meta(rep, "world_units"),
            meta(rep, "wall_ms_total"),
            md_cell(&san.cell(meta(rep, "journal_totals"))),
            meta(rep, "stops"),
            md_cell(&san.cell(meta(rep, "stop_kinds"))),
            meta(rep, "anomalies"),
            md_cell(&san.cell(meta(rep, "ai_end"))),
            md_cell(&san.cell(meta(rep, "boot_stop"))),
            md_cell(&san.cell(&format!(
                "{}；{}；{}",
                meta(rep, "ai_supply"),
                meta(rep, "ai_unit_audits"),
                meta(rep, "ai_drive"),
            ))),
            md_cell(&san.cell(&format!(
                "main_exit={}；compile_unsupported={}；init_chain={}；chain_pump_errors={}；chain_steps={}",
                meta(rep, "main_exit"),
                meta(rep, "compile_unsupported"),
                meta(rep, "init_chain"),
                meta(rep, "chain_pump_errors"),
                meta(rep, "chain_steps")
            ))),
        ));
    }
    for rep in reports.iter().filter(|r| r.skipped) {
        md.push_str(&format!(
            "| {} | {} | {} | — | SKIP_ENV（语料缺席） | | | | | | | | | | | |\n",
            rep.run_tag, rep.scenario, rep.map
        ));
    }
    md.push('\n');

    // §1 合并表
    md.push_str("## 跨跑合并停点表（按首现帧序；同键聚合）\n\n");
    md_table(&mut md, &mut san, &merged_lines);

    // §2.. 各跑明细
    for rep in &live {
        md.push_str(&format!("## 跑 `{}`（按首现帧序）\n\n", rep.run_tag));
        md.push_str(
            "逐项元数据见该跑目录的 `meta.txt`；AI 状态签名分段见 `ai_signatures.tsv`。\n\n",
        );
        let lines: Vec<Line> = rep
            .agg
            .iter()
            .map(|a| Line::of(&[(rep, a)], &bridge))
            .collect();
        md_table(&mut md, &mut san, &lines);
    }

    // §3 静态登记面里产品自述的非 Closed 行（结构性停点；不是某帧的事件）
    md.push_str("## 静态登记面：产品自述的 Pending／Unsupported（结构性；`world_events.rs` 三表，非帧事件）\n\n");
    md.push_str("| 表 | 名 | 状态 | 调用链锚（产品自述） | 证据 |\n|---|---|---|---|---|\n");
    let mut open_rows = 0usize;
    for (table, e) in register_entries() {
        if e.status == war3::world_events::ConsumerStatus::Closed {
            continue;
        }
        open_rows += 1;
        md.push_str(&format!(
            "| {} | {} | {:?} | {} | {} |\n",
            md_cell(&san.cell(&table)),
            md_cell(&san.cell(e.name)),
            e.status,
            md_cell(&san.cell(e.chain)),
            md_cell(&san.cell(e.evidence)),
        ));
    }
    md.push_str(&format!(
        "\n共 {open_rows} 行；全集（含 Closed）见 `static_register.tsv`。\n\n"
    ));

    // §4 读数异常（机械判据；非停点）
    md.push_str("## 读数异常（机械判据；**非停点**——journal 实数字段位型＝小整数，整数字面量被按位型当实数读）\n\n");
    md.push_str("| # | 首现帧 | 阶段 | 跑 | 字段 | 整数位型 | 首现定位 | 次数 |\n|---|---|---|---|---|---|---|---|\n");
    let mut anomalies: BTreeMap<(&'static str, u32), Vec<(&Report, &super::select::Anomaly)>> =
        BTreeMap::new();
    for rep in &live {
        for a in &rep.anomalies {
            anomalies
                .entry((a.field, a.int_bits))
                .or_default()
                .push((rep, a));
        }
    }
    let mut anomaly_lines: Vec<(i32, &str, u32, String, String, usize)> = anomalies
        .iter()
        .map(|((field, bits), v)| {
            let mut runs: Vec<&str> = v.iter().map(|(r, _)| r.run_tag.as_str()).collect();
            runs.sort_unstable();
            runs.dedup();
            (
                v.iter().map(|(_, a)| a.frame).min().unwrap_or(0),
                *field,
                *bits,
                runs.join(" "),
                format!("trigger-journal#{}", v[0].1.seq),
                v.len(),
            )
        })
        .collect();
    anomaly_lines.sort();
    let anomaly_total: usize = anomaly_lines.iter().map(|l| l.5).sum();
    for (i, (frame, field, bits, runs, loc, n)) in anomaly_lines.iter().enumerate() {
        md.push_str(&format!(
            "| {} | {} | {} | {} | `{field}` | {bits} | {loc} | {n} |\n",
            i + 1,
            frame,
            stage_label(*frame),
            md_cell(runs),
        ));
    }
    md.push_str(&format!(
        "\n共 {} 键、{} 行（各跑 `anomalies.tsv` 行数之和；`int_bits`＝被按位型当实数读的整数）。\n\n",
        anomaly_lines.len(),
        anomaly_total
    ));

    // §5 语料闭包事实
    md.push_str("## 语料闭包事实（`corpus_facts.txt` 同文；机械计数）\n\n```text\n");
    md.push_str(corpus);
    md.push_str("```\n\n");

    // 文末：行数对账（check 回读核验结果）＋复跑
    md.push_str("## 行数对账（落盘后回读核验；测试断言，不符即红）\n\n");
    md.push_str("| 跑 | 停点行 | Σ聚合次数 | stops.tsv 数据行 | 七源 journal is_stop=1 行＋pre_run is_stop=1 行＋AI 快照行＋语料闭包行 | kinds.tsv 各源和＝journal 总数（trig/tick/orders/routes/events/stamps/drive） |\n");
    md.push_str("|---|---|---|---|---|---|---|\n");
    for v in verified {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {}+{}+{}+{} | {} |\n",
            v.run_tag,
            v.stops,
            v.agg_sum,
            v.stops_tsv_rows,
            v.journal_stop_rows,
            v.pre_run_rows,
            v.ai_state_rows,
            v.corpus_rows,
            md_cell(&v.kinds_totals),
        ));
    }
    md.push('\n');
    md.push_str("## 复跑（环境变量＝门；未设＝默认门不跑长跑）\n\n");
    md.push_str("```text\n");
    md.push_str(repro);
    md.push_str("\n```\n");

    let n = write_text(&out_root.join("stopmap.md"), &md);
    files.push(("stopmap.md".into(), n));

    let mut tsv = Tsv::new(&TSV_HEADER);
    for l in &merged_lines {
        tsv.row(&l.tsv(&mut san));
    }
    let n = tsv
        .write(&out_root.join("stopmap_aggregate.tsv"))
        .unwrap_or_else(|e| panic!("落盘失败：{e}"));
    files.push(("stopmap_aggregate.tsv".into(), n));
    files
}
