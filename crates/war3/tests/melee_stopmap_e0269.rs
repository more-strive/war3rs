//! melee 停点盘点（STOPMAP-W，2026-12-03）：沿 B8 正式入口
//! （`melee_parity_e2e_b8.rs` `b8_open`）把一局 melee 脚本从启动到停下出现的每个停点
//! 机械收成表——只测不改（零 `crates/war3/src/` 改动、零 REA job、零 War3.exe 启动）。
//!
//! 盘什么（一张跑内可达的全部观测面＝停点源全集；规则表见 `stopmap/select.rs` 模块头）：
//! - 产品七源 journal **逐条落盘**（触发器事件／世界钟／单位命令／记录流站路由／记录流
//!   分发事件／带戳输入／AI 线程驱动注记——审计读数，不入触发器 journal），「停点行」只由 `stopmap/select.rs` 的编号规则从这些条目机械
//!   选出（native 名／地址锚／拒因／首现帧／玩家／journal 包裹层——VM 无调用栈设施，
//!   `VmError` 不带实参与 pc）；选行 match 对产品枚举逐变体穷尽、不用通配——产品新增
//!   journal 变体时本套件编译红，停点不会静默漏出表；
//! - 不落 journal 的四处逐条落 `pre_run.tsv` 再选行：编译期界外构造清单／引导站（世界
//!   启动·开跑站链）／config 先行重跑的〈init〉链结局／命令泵错误计数；
//! - 状态快照：AI 玩家逐帧采样判「已登记未推进」（A-UNDRIVEN）；
//! - 语料闭包：三文件调用位计数判「AI 线无调用方」（C-NOLAUNCH，melee 图不出行——八链
//!   动作体在地图脚本里）。
//! 表＝程序生成，不手抄；落盘后回读核验（`stopmap/check.rs`）。另有「读数异常」面（非
//! 停点）与产品自述的静态登记面（Pending／Unsupported）随表落盘。
//!
//! 跑面：2 图（Booty Bay／Lost Temple）× 2 场景——
//! - `base`＝B8 会话域显式注入原样（电脑门不命中：`GetPlayerController`≠COMPUTER，
//!   `MeleeStartingAI` 空过——AI 线不启动）；
//! - `comp`＝追加电脑控制者注入（`players_state[1].controller=MAP_CONTROL_COMPUTER`，
//!   即 `SetPlayerController` 写域记录——`GetPlayerController` 读序第一；B8 原注入下
//!   该记录由 config 期别的写方 `or_default()` 建出、`controller` 缺省 0）。main 内
//!   `MeleeStartingAI→PickMeleeAI→StartMeleeAI` 走通，其后状态由采样判。
//!
//! 用例与门：
//! - `stopmap_entry_matches_b8_formal_entry`：入口锚行逐条对上 B8 源（无语言料）；
//! - `stopmap_short_window`（默认门）：200 帧（＝B8 `B8_FRAMES` 缺省）四跑，落盘→
//!   回读核验→汇总表；**不锁测得内容**（只锁结构与行数守恒——停点随消费刀推进
//!   单调变化，锁内容＝频繁假红）；
//! - `stopmap_long_run`（`STOPMAP_FRAMES` 门；未设＝早退不跑）：同四跑长帧窗＋双跑
//!   确定性（`stops.tsv` 字节全等）；
//! - `stopmap::synthetic::stopmap_rules_on_synthetic_entries`（无语言料）：实跑里恒不出现
//!   的停点规则用合成条目逐条过（见 `stopmap/synthetic.rs` 模块头）。
//!
//! 环境变量：`STOPMAP_OUT`（落盘根，其下按用例分 `short`／`long`／`long-again`；缺省
//! `<仓根>/.local/stopmap`）／
//! `STOPMAP_FRAMES`（长跑帧数）／`STOPMAP_FULL_FRAMES`（世界钟例程 kind 写全明细的首 N
//! 帧，缺省 3，`-1`＝全程）／`STOPMAP_ONLY`（只跑 `<图>_<场景>`，如 `booty_comp`）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

mod common;
mod stopmap;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use stopmap::corpus::Facts;
use stopmap::run::{self, Report, Spec};
use stopmap::{check, table};

/// 默认短窗帧数（＝B8 `B8_FRAMES` 缺省）：25ms×200＝5.0s 游戏时。
const SHORT_FRAMES: usize = 200;
/// 长跑帧数门（未设＝不跑长跑）。
const FRAMES_ENV: &str = "STOPMAP_FRAMES";
/// 落盘根目录。
const OUT_ENV: &str = "STOPMAP_OUT";
/// 世界钟 journal 例程 kind 写全明细的首 N 帧（`-1`＝全程）。
const FULL_ENV: &str = "STOPMAP_FULL_FRAMES";
/// 只跑指定跑（`<图>_<场景>`）。
const ONLY_ENV: &str = "STOPMAP_ONLY";

struct Map {
    tag: &'static str,
    archive: &'static str,
    inner: &'static str,
}

/// B8 双图同源（`b8_melee_maps_full_chain_and_fires`）。
const MAPS: [Map; 2] = [
    Map {
        tag: "booty",
        archive: "war3.mpq",
        inner: "(2)BootyBay.w3m",
    },
    Map {
        tag: "lt",
        archive: "War3x.mpq",
        inner: "(4)LostTemple.w3m",
    },
];

struct Scenario {
    name: &'static str,
    computer_slot: Option<i32>,
}

const SCENARIOS: [Scenario; 2] = [
    Scenario {
        name: "base",
        computer_slot: None,
    },
    Scenario {
        name: "comp",
        computer_slot: Some(1),
    },
];

fn specs(no_launch: &BTreeMap<&'static str, String>) -> Vec<Spec<'static>> {
    let only = std::env::var(ONLY_ENV).ok();
    // 跑名拼错＝显式报错（否则「只跑」静默跑成零跑，误报成语料缺席）。
    if let Some(o) = &only {
        let known = MAPS
            .iter()
            .flat_map(|m| {
                SCENARIOS
                    .iter()
                    .map(move |s| format!("{}_{}", m.tag, s.name))
            })
            .collect::<Vec<_>>();
        assert!(
            known.contains(o),
            "{ONLY_ENV}={o:?} 不是跑名（<图>_<场景>；可选 {known:?}）"
        );
    }
    let mut v = Vec::new();
    for m in &MAPS {
        for s in &SCENARIOS {
            let run_tag = format!("{}_{}", m.tag, s.name);
            if let Some(o) = &only {
                if o != &run_tag {
                    continue;
                }
            }
            v.push(Spec {
                scenario: s.name,
                computer_slot: s.computer_slot,
                no_launch: no_launch.get(m.tag).cloned(),
                archive: m.archive,
                inner: m.inner,
                map_tag: m.tag,
            });
        }
    }
    v
}

fn env_usize(name: &str) -> Option<usize> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn full_frames() -> i32 {
    env_usize(FULL_ENV).map(|n| n as i32).unwrap_or(3)
}

/// 落盘根（`STOPMAP_OUT`；缺省 `<仓根>/.local/stopmap`）。
fn out_base() -> PathBuf {
    std::env::var_os(OUT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/stopmap"))
}

/// 某用例的落盘目录＝落盘根／用例名（`short`／`long`／`long-again`——双跑确定性的
/// 再跑落独立目录，不覆盖首跑）。
fn out_root(test: &str) -> PathBuf {
    out_base().join(test)
}

/// 生效脚本的语料闭包事实（按图；图缺席＝无条目→该图各跑 SKIP）。
fn corpus_facts() -> BTreeMap<&'static str, Facts> {
    let mut out = BTreeMap::new();
    for m in &MAPS {
        if let Some(unit) =
            stopmap::lane::script_unit(m.archive, m.inner, &format!("facts_{}", m.tag))
        {
            out.insert(m.tag, stopmap::corpus::facts(&unit));
        }
    }
    out
}

/// 跑全部指定跑：落盘→回读核验→汇总表。返回（报告, 核验读数, 落盘根, 汇总文件数）。
fn census(test: &str, frames: usize) -> (Vec<Report>, Vec<check::Verified>, PathBuf, usize) {
    let out = out_root(test);
    let facts = corpus_facts();
    let no_launch: BTreeMap<&'static str, String> = facts
        .iter()
        .filter_map(|(tag, f)| f.no_launch_detail().map(|d| (*tag, d)))
        .collect();
    let mut corpus_text = String::new();
    for m in &MAPS {
        if let Some(f) = facts.get(m.tag) {
            corpus_text.push_str(&format!("== {}（{}:{}）==\n", m.tag, m.archive, m.inner));
            corpus_text.push_str(&f.render());
            corpus_text.push('\n');
        } else {
            corpus_text.push_str(&format!(
                "== {}（{}:{}）== 语料缺席\n",
                m.tag, m.archive, m.inner
            ));
        }
    }
    eprintln!("{}", corpus_text);
    let mut reports = Vec::new();
    let mut verified = Vec::new();
    for spec in specs(&no_launch) {
        let rep = run::run(&spec, frames, Some(&out), full_frames());
        if rep.skipped {
            eprintln!("SKIP_ENV {} 语料缺席（见上方）", spec.map_tag);
            reports.push(rep);
            continue;
        }
        let v = check::verify(&rep, &out.join(&rep.run_tag));
        for (k, val) in &rep.meta {
            eprintln!("[{}] {k}={val}", rep.run_tag);
        }
        eprintln!(
            "[{}] 核验：停点行 {}＝Σ聚合 {}＝stops.tsv {}（journal {}＋pre_run {}＋AI 快照 {}＋语料闭包 {}）；读数异常 {}；kinds {}",
            v.run_tag,
            v.stops,
            v.agg_sum,
            v.stops_tsv_rows,
            v.journal_stop_rows,
            v.pre_run_rows,
            v.ai_state_rows,
            v.corpus_rows,
            v.anomalies,
            v.kinds_totals
        );
        verified.push(v);
        reports.push(rep);
    }
    let repro = repro_block(test, frames);
    let mut files = table::write(&out, &reports, &verified, &corpus_text, &repro);
    let facts_path = out.join("corpus_facts.txt");
    std::fs::write(&facts_path, &corpus_text).expect("落盘 corpus_facts.txt");
    files.push((
        "corpus_facts.txt".into(),
        corpus_text.lines().filter(|l| !l.is_empty()).count(),
    ));
    eprintln!("汇总落盘 {}：", out.display());
    for (n, c) in &files {
        eprintln!("  {n}：{c} 行");
    }
    let n = files.len();
    (reports, verified, out, n)
}

fn repro_block(_test: &str, frames: usize) -> String {
    let full = std::env::var(FULL_ENV).unwrap_or_else(|_| "3".into());
    let mut s = String::new();
    s.push_str("# 任一停点行的定位：按「首现定位」列＝<源>#<seq>，在该跑目录的源文件里找 seq 行\n");
    s.push_str("# （源＝trigger-journal→journal_trigger.tsv；tick-journal→journal_tick.tsv；unit-orders→\n");
    s.push_str("#   journal_unit_orders.tsv；chain-routes→journal_routes.tsv；ai-drive→journal_drive.tsv；chain-events→\n");
    s.push_str(
        "#   journal_events.tsv；input-stamps→journal_stamps.tsv；compiler／boot／boot-init／\n",
    );
    s.push_str(
        "#   chain-pump→pre_run.tsv；ai-state→ai_signatures.tsv；corpus→corpus_facts.txt）。\n",
    );
    s.push_str("# 读数异常行→anomalies.tsv。\n");
    let out = out_base().display().to_string();
    s.push_str(&format!(
        "# 落盘根＝{out}（缺省 <仓根>/.local/stopmap）；用例子目录 short／long／long-again，跑目录＝<用例子目录>/{{booty,lt}}_{{base,comp}}\n"
    ));
    for (name, fr) in [
        ("stopmap_short_window", format!("{frames}")),
        ("stopmap_long_run", "<帧数>".to_string()),
    ] {
        let frames_env = if name == "stopmap_long_run" {
            format!("{FRAMES_ENV}=<帧数> ")
        } else {
            String::new()
        };
        s.push_str(&format!(
            "# 全部四跑（{fr} 帧）：\n{frames_env}{OUT_ENV}=<落盘根> {FULL_ENV}={full} cargo test --workspace --test melee_stopmap_e0269 {name} -- --nocapture\n"
        ));
        s.push_str(&format!(
            "# 单跑（例 booty_comp）：\n{frames_env}{OUT_ENV}=<落盘根> {ONLY_ENV}=booty_comp cargo test --workspace --test melee_stopmap_e0269 {name} -- --nocapture\n"
        ));
    }
    s
}

/// 入口锚行：每条同时逐字出现在 B8 源与本套件源（`stopmap/lane.rs`／`run.rs`）。
const ENTRY_ANCHORS: &[&str] = &[
    "boot::load_script_unit(",
    "is_native: &|n| war3::jass::native(n).is_some(),",
    "name: \"common.j\",",
    "name: \"blizzard.j\",",
    "name: \"war3map.j\",",
    "for (name, _k, _f) in war3::loader::installroot::ARCHIVE_OPEN_TABLE.iter() {",
    "Archive::open(&root.join(name)).expect(\"安装根档开档\")",
    "MapArchive::open(map_path).expect(\"HM3W 开档失败\")",
    "impl FileStore for EffectiveStore {",
    "game_session::LoadSession::new(map_tmp, LoadPolicy::default()).run()",
    "StartOutcome::Started(s) => s,",
    "WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1)",
    ".install_script_lane(",
    ".expect(\"车道装载\");",
    "chain.script_run_named(\"<init>\", false)",
    "chain.script_boot_config()",
    "let exec = chain.script_exec_mut().expect(\"车道在场\");",
    "let host = exec.core.map_host_mut();",
    "host.slot_states.insert(0, 1);",
    "host.slot_states.insert(1, 1);",
    "host.races.insert(0, 1);",
    "host.races.insert(1, 2);",
    "host.version = Some(1);",
    "chain.register_tick_handlers();",
    "chain.set_chain_join(war3::world_entry::ChainJoin {",
    "ChainRecord::new(0x10, 1u32.to_le_bytes().to_vec(), 0, false)",
    "with_event_flags(EVENT_FLAG_PARSED)",
    "service_world_start_request(host, true, 0, 0)",
    ".frame(host, 0)",
    "clock_gate_open()",
    "chain.script_run_named(\"main\", false)",
    "let ts = (f as i32 + 1) * FRAME_MS;",
    "host.now_sec = ts as f32 / 1000.0;",
    ".frame(&mut host, ts)",
    ".expect(\"帧应过（在局+分母非零）\");",
    "fn command_chain_step(&mut self) -> Option<i32> {",
    "fn timer_refresh_048(&mut self) -> f32 {",
];

#[test]
fn stopmap_entry_matches_b8_formal_entry() {
    let b8 = include_str!("melee_parity_e2e_b8.rs");
    let lane = include_str!("stopmap/lane.rs");
    let run_src = include_str!("stopmap/run.rs");
    for a in ENTRY_ANCHORS {
        assert!(b8.contains(a), "B8 源缺锚行：{a}");
        assert!(
            lane.contains(a) || run_src.contains(a),
            "本套件源缺锚行（入口序须与 B8 逐行同）：{a}"
        );
    }
    eprintln!("入口锚 {} 行全对上 B8 源", ENTRY_ANCHORS.len());
}

#[test]
fn stopmap_short_window() {
    let (reports, verified, out, files) = census("short", SHORT_FRAMES);
    assert!(
        files >= 4,
        "汇总四件以上：stopmap.md／stopmap_aggregate.tsv／static_register.tsv／corpus_facts.txt"
    );
    assert!(
        !verified.is_empty(),
        "四跑全被跳过（语料缺席？testdata/WarcraftIIIFrozenThrone）"
    );
    eprintln!("短窗 {} 帧：汇总 {}", SHORT_FRAMES, out.display());
    for r in &reports {
        if !r.skipped {
            let m = |k: &str| {
                r.meta
                    .iter()
                    .find(|(key, _)| key == k)
                    .map(|(_, v)| v.as_str())
                    .unwrap_or("?")
                    .to_string()
            };
            eprintln!(
                "  {}：停点行 {}（{}）；读数异常 {}；墙钟 {} ms；游戏时 {} ms",
                r.run_tag,
                r.stops.len(),
                m("stop_kinds"),
                r.anomalies.len(),
                m("wall_ms_total"),
                m("game_ms_end")
            );
        }
    }
}

#[test]
fn stopmap_long_run() {
    let Some(frames) = env_usize(FRAMES_ENV) else {
        eprintln!("SKIP_ENV {FRAMES_ENV} 未设（长跑门；默认门不跑长跑）");
        return;
    };
    assert!(
        frames > SHORT_FRAMES,
        "{FRAMES_ENV}={frames} 须大于短窗 {SHORT_FRAMES}"
    );
    let (reports, verified, out, _files) = census("long", frames);
    assert!(!verified.is_empty(), "长跑四跑全被跳过（语料缺席？）");
    // 双跑确定性：全新链路再跑一遍，stops.tsv 逐字节全等（B8 同纪律）。
    let again = out_root("long-again");
    let no_launch: BTreeMap<&'static str, String> = corpus_facts()
        .iter()
        .filter_map(|(tag, f)| f.no_launch_detail().map(|d| (*tag, d)))
        .collect();
    let live: Vec<Spec<'_>> = specs(&no_launch)
        .into_iter()
        .filter(|s| {
            reports
                .iter()
                .any(|r| !r.skipped && r.run_tag == format!("{}_{}", s.map_tag, s.scenario))
        })
        .collect();
    for spec in live {
        let a = run::run(&spec, frames, Some(&again), full_frames());
        let b = &reports
            .iter()
            .find(|r| r.run_tag == a.run_tag)
            .expect("首跑在场");
        let ta = std::fs::read(again.join(&a.run_tag).join("stops.tsv")).expect("再跑 stops.tsv");
        let tb = std::fs::read(out.join(&b.run_tag).join("stops.tsv")).expect("首跑 stops.tsv");
        assert_eq!(ta, tb, "{} 双跑 stops.tsv 字节全等", a.run_tag);
        assert_eq!(
            a.stops.len(),
            b.stops.len(),
            "{} 双跑停点行数全等",
            a.run_tag
        );
        eprintln!(
            "[{}] 双跑确定性：stops.tsv {} 行字节全等",
            a.run_tag,
            a.stops.len()
        );
    }
}
