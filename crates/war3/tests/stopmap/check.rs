//! 回读核验：落盘后从文件重读，核「行数与 journal 原始条目对得上」。不符即
//! panic（测试红）；核验结果同时供汇总表文末对账行使用（同一份读数）。

use std::collections::BTreeMap;
use std::path::Path;

use super::dump::Sanitize;
use super::run::Report;
use super::select::{
    self, AI_DRIVE, AI_STATE, BOOT, BOOT_INIT, COMPILE, CORPUS, EVENTS, PUMP, ROUTES, STAMPS, TICK,
    TRIGGER, UNIT_ORDERS,
};

/// 七源 journal（源名→落盘文件）。
const JOURNALS: [(&str, &str, &str); 7] = [
    (TRIGGER, "journal_trigger.tsv", "trigger"),
    (TICK, "journal_tick.tsv", "tick"),
    (UNIT_ORDERS, "journal_unit_orders.tsv", "unit_orders"),
    (ROUTES, "journal_routes.tsv", "routes"),
    (EVENTS, "journal_events.tsv", "events"),
    (STAMPS, "journal_stamps.tsv", "stamps"),
    (AI_DRIVE, "journal_drive.tsv", "drive"),
];

/// 不落 journal、由 `pre_run.tsv` 逐条承载的停点源。
const PRE_RUN: [&str; 4] = [COMPILE, BOOT, BOOT_INIT, PUMP];

/// 一跑的回读核验读数。
pub struct Verified {
    pub run_tag: String,
    pub stops: usize,
    pub agg_sum: u64,
    pub stops_tsv_rows: usize,
    /// 七源 journal 落盘行里 `is_stop=1` 的行数。
    pub journal_stop_rows: usize,
    /// `pre_run.tsv` 落盘行里 `is_stop=1` 的行数（编译期界外／引导站／〈init〉链／命令泵）。
    pub pre_run_rows: usize,
    /// 停点行里来自状态快照（非 journal）的行数（A-UNDRIVEN）。
    pub ai_state_rows: usize,
    /// 停点行里来自语料闭包事实（非 journal）的行数（C-NOLAUNCH）。
    pub corpus_rows: usize,
    /// 读数异常行数（非停点）。
    pub anomalies: usize,
    /// `kinds.tsv` 各源和（`trigger=N tick=N unit_orders=N routes=N events=N stamps=N`）。
    pub kinds_totals: String,
}

/// TSV 回读：表头＋数据行（单元格已消毒，`\t` 切分即原列）。
fn read_tsv(path: &Path) -> (Vec<String>, Vec<Vec<String>>) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("回读 {} 失败：{e}", path.display()));
    let mut lines = text.lines();
    let header = lines
        .next()
        .unwrap_or_else(|| panic!("{} 空", path.display()))
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .filter(|l| !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    (header, rows)
}

fn col(header: &[String], name: &str) -> usize {
    header
        .iter()
        .position(|h| h == name)
        .unwrap_or_else(|| panic!("表头无列 {name}：{header:?}"))
}

fn meta<'a>(rep: &'a Report, key: &str) -> &'a str {
    rep.meta
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .unwrap_or_else(|| panic!("meta 缺 {key}"))
}

fn parse_totals(s: &str) -> BTreeMap<String, usize> {
    s.split_whitespace()
        .map(|kv| {
            let (k, v) = kv.split_once('=').expect("k=v");
            (k.to_string(), v.parse::<usize>().expect("整数"))
        })
        .collect()
}

/// 回读 `dir` 下全部落盘文件并核验；返回对账读数。
pub fn verify(rep: &Report, dir: &Path) -> Verified {
    assert!(!rep.skipped, "语料缺席的跑无可核验");
    let run_tag = rep.run_tag.clone();

    // ① 聚合守恒＋时间序（内存态）
    let agg_sum: u64 = rep.agg.iter().map(|a| a.count).sum();
    assert_eq!(
        agg_sum as usize,
        rep.stops.len(),
        "{run_tag} Σ聚合次数≠停点行数"
    );
    for w in rep.stops.windows(2) {
        assert!(
            select::order_key(&w[0]) <= select::order_key(&w[1]),
            "{run_tag} 停点行未按（帧→源→seq）序"
        );
    }
    // 「已实现」＝驱动路径续接窗（R90）为 ThreadStep 处置行引入的第六类
    // （返回码→排程已落码的行为读数；STOPMAP-G12-W 接缝补值）。
    let families = [
        "native",
        "命令",
        "Pending",
        "Unsupported",
        "结构化拒",
        "已实现",
    ];
    for s in &rep.stops {
        assert!(
            families.contains(&s.family),
            "{run_tag} 未知类别 {}",
            s.family
        );
    }

    // ② 每个落盘文件的数据行数＝内存计数
    for (name, rows) in &rep.files {
        let (_, file_rows) = read_tsv(&dir.join(name));
        assert_eq!(file_rows.len(), *rows, "{run_tag} {name} 回读行数≠落盘计数");
    }

    // ③ stops.tsv 逐列回读＝内存停点行（时间序一致）
    let (header, rows) = read_tsv(&dir.join("stops.tsv"));
    assert_eq!(header.len(), 13, "{run_tag} stops.tsv 列数≠13：{header:?}");
    assert_eq!(
        rows.len(),
        rep.stops.len(),
        "{run_tag} stops.tsv 行数≠停点行数"
    );
    let mut san = Sanitize::default();
    for (row, s) in rows.iter().zip(&rep.stops) {
        let expect: [String; 13] = [
            s.frame.to_string(),
            super::dump::stage_label(s.frame),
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
        ];
        let got: Vec<&str> = row.iter().map(String::as_str).collect();
        let want: Vec<&str> = expect.iter().map(String::as_str).collect();
        assert_eq!(
            got, want,
            "{run_tag} stops.tsv 第 {} 行与内存停点行不符",
            s.seq
        );
    }

    // ④ 七源 journal 落盘行的 is_stop=1 行＝该源停点行（逐行 seq＋规则对齐）
    let mut journal_stop_rows = 0usize;
    for (source, file, _) in JOURNALS {
        let (header, rows) = read_tsv(&dir.join(file));
        let (cs, cr) = (col(&header, "is_stop"), col(&header, "rule"));
        let cq = col(&header, "seq");
        let file_stops: Vec<(String, String)> = rows
            .iter()
            .filter(|r| r[cs] == "1")
            .map(|r| (r[cq].clone(), r[cr].clone()))
            .collect();
        let mem_stops: Vec<(String, String)> = rep
            .stops
            .iter()
            .filter(|s| s.source == source)
            .map(|s| (s.seq.to_string(), s.rule.to_string()))
            .collect();
        assert_eq!(
            file_stops, mem_stops,
            "{run_tag} {file} 的 is_stop 行与内存停点行不符"
        );
        // 每行 is_stop 只取 0/1；rule 非空 ⟺ is_stop=1。
        for r in &rows {
            assert!(
                r[cs] == "0" || r[cs] == "1",
                "{run_tag} {file} is_stop 非 0/1"
            );
            assert_eq!(
                r[cs] == "1",
                !r[cr].is_empty(),
                "{run_tag} {file} rule/is_stop 不同步"
            );
        }
        journal_stop_rows += file_stops.len();
    }
    // ④' 不落 journal 的四处（pre_run.tsv）：is_stop=1 行＝这些源的停点行（逐行 seq＋规则）。
    let (header, rows) = read_tsv(&dir.join("pre_run.tsv"));
    let (cs, cr) = (col(&header, "is_stop"), col(&header, "rule"));
    let (cq, cc) = (col(&header, "seq"), col(&header, "source"));
    for r in &rows {
        assert!(
            r[cs] == "0" || r[cs] == "1",
            "{run_tag} pre_run.tsv is_stop 非 0/1"
        );
        // 非停点的清单行也带规则名（如已完成的〈init〉链函数）；停点行的规则名必非空。
        assert!(
            r[cs] != "1" || !r[cr].is_empty(),
            "{run_tag} pre_run.tsv 停点行缺规则名"
        );
        assert!(
            PRE_RUN.contains(&r[cc].as_str()),
            "{run_tag} pre_run.tsv 源 {} 不在四处之内",
            r[cc]
        );
    }
    let pre_run_stops: Vec<(String, String, String)> = rows
        .iter()
        .filter(|r| r[cs] == "1")
        .map(|r| (r[cc].clone(), r[cq].clone(), r[cr].clone()))
        .collect();
    let pre_run_mem: Vec<(String, String, String)> = rep
        .stops
        .iter()
        .filter(|s| PRE_RUN.contains(&s.source))
        .map(|s| (s.source.to_string(), s.seq.to_string(), s.rule.to_string()))
        .collect();
    assert_eq!(
        pre_run_stops, pre_run_mem,
        "{run_tag} pre_run.tsv 的 is_stop 行与内存停点行不符"
    );
    let pre_run_rows = pre_run_stops.len();
    let ai_state_rows = rep.stops.iter().filter(|s| s.source == AI_STATE).count();
    let corpus_rows = rep.stops.iter().filter(|s| s.source == CORPUS).count();
    assert_eq!(
        journal_stop_rows + pre_run_rows + ai_state_rows + corpus_rows,
        rep.stops.len(),
        "{run_tag} journal 停点行＋pre_run 行＋状态快照行＋语料闭包行≠停点总数"
    );

    // ⑤ kinds.tsv 各源和＝journal 总数（总数另取自跑内 journal 实长）
    let (header, rows) = read_tsv(&dir.join("kinds.tsv"));
    let (cs, cc) = (col(&header, "source"), col(&header, "count"));
    let mut per_source: BTreeMap<&str, u64> = BTreeMap::new();
    for r in &rows {
        *per_source.entry(r[cs].as_str()).or_default() += r[cc].parse::<u64>().expect("整数");
    }
    let totals = parse_totals(meta(rep, "journal_totals"));
    // meta 键名（trigger/tick/unit_orders/routes/events/stamps）≠kinds.tsv 源名（*-journal 等）。
    for (source, _, meta_key) in JOURNALS {
        let want = totals.get(meta_key).copied().unwrap_or(0);
        assert_eq!(
            per_source.get(source).copied().unwrap_or(0) as usize,
            want,
            "{run_tag} kinds.tsv {source} 计数和≠journal 总数"
        );
    }

    // ⑥ 七源 journal 明细文件的数据行＋被省略的例行 tick 行＝总数（tick 例程
    //    仅首 full_frames 帧写明细——省略数由 kinds 与明细行之差给出，须≥0；其余五源
    //    明细行＝总数）。
    for (source, file, meta_key) in JOURNALS {
        let detail_rows = read_tsv(&dir.join(file)).1.len();
        let total = totals.get(meta_key).copied().unwrap_or(0);
        if source == TICK {
            assert!(
                detail_rows <= total,
                "{run_tag} tick 明细行多于 journal 总数"
            );
        } else {
            assert_eq!(detail_rows, total, "{run_tag} {file} 明细行≠journal 总数");
        }
    }

    // ⑦ 读数异常行回读（非停点；行数与字段逐行对齐）。
    let (header, rows) = read_tsv(&dir.join("anomalies.tsv"));
    assert_eq!(
        rows.len(),
        rep.anomalies.len(),
        "{run_tag} anomalies.tsv 行数≠读数异常行数"
    );
    for (row, a) in rows.iter().zip(&rep.anomalies) {
        for (name, want) in [
            ("seq", a.seq.to_string()),
            ("frame", a.frame.to_string()),
            ("stage", super::dump::stage_label(a.frame)),
            ("field", a.field.to_string()),
            ("int_bits", a.int_bits.to_string()),
        ] {
            assert_eq!(
                row[col(&header, name)],
                want,
                "{run_tag} anomalies.tsv {name} 列不符"
            );
        }
    }

    Verified {
        run_tag,
        stops: rep.stops.len(),
        agg_sum,
        stops_tsv_rows: rows_len(&dir.join("stops.tsv")),
        journal_stop_rows,
        pre_run_rows,
        ai_state_rows,
        corpus_rows,
        anomalies: rep.anomalies.len(),
        kinds_totals: format!(
            "trigger={} tick={} unit_orders={} routes={} events={} stamps={} drive={}",
            per_source.get(TRIGGER).copied().unwrap_or(0),
            per_source.get(TICK).copied().unwrap_or(0),
            per_source.get(UNIT_ORDERS).copied().unwrap_or(0),
            per_source.get(ROUTES).copied().unwrap_or(0),
            per_source.get(EVENTS).copied().unwrap_or(0),
            per_source.get(STAMPS).copied().unwrap_or(0),
            per_source.get(AI_DRIVE).copied().unwrap_or(0)
        ),
    }
}

fn rows_len(path: &Path) -> usize {
    read_tsv(path).1.len()
}
