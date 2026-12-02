//! E-0311 证据装载与探针调用点抽取（`battle_quest_board_e0311` 子模块）。
//!
//! - 四份在档证据读入（CRLF→LF 归一）并按 `docs/evidence/e0311.md` 登记的 sha256 钉值；
//! - `chk(name, got, exp)` 全部调用点抽取与循环展开（`specs`／`flag_natives` 数据表
//!   同取自探针原文）→ 96 组 (名, 预期值)；
//! - `m.call(0xVA, (args), ecx=X)` 全部调用点抽取（驱动方按 VA 取实参，输入亦不手抄）；
//! - 静态摘要 §7 的 75 native 归档行解析。

#![allow(dead_code)]

use std::sync::OnceLock;

use super::harness::{balanced, eval, fmt_fstring, line_of, split_top, Env, Py};

pub const REL_PROBE_EMU: &str = "evidence/parsers/probe_e0311_quest_board_emu.py";
pub const REL_SUMMARY_EMU: &str = "evidence/summaries/e0311-quest-board-emu.txt";
pub const REL_PROBE_STATIC: &str = "evidence/parsers/probe_e0311_quest_board_static.py";
pub const REL_SUMMARY_STATIC: &str = "evidence/summaries/e0311-quest-board-static.txt";

/// `docs/evidence/e0311.md` 登记的身份钉值（sha256）。
pub const PIN_PROBE_EMU: &str = "f30b2aa5987cac68ebaa1288058079658bee0d8d3b7c4334bb926296e14f955d";
pub const PIN_SUMMARY_EMU: &str =
    "f0dee6248cf02a2523895aa1b082a2c56eab1a45415e5e1e7bbf80dff8de927f";
pub const PIN_PROBE_STATIC: &str =
    "9e183c9ef74bdb72646948a8744ac1eeb415fd87a3522d1495cec5fb54f86ce5";
pub const PIN_SUMMARY_STATIC: &str =
    "7098c44aff7b6527582619b39cadfb5872cecd5bf7de1ba945fd7933271cd9c9";

pub struct Evidence {
    pub probe_emu: String,
    pub summary_emu: String,
    pub probe_static: String,
    pub summary_static: String,
}

static EV: OnceLock<Evidence> = OnceLock::new();

fn repo_path(rel: &str) -> String {
    format!("{}/../../{}", env!("CARGO_MANIFEST_DIR"), rel)
}

/// 读入并 `CRLF→LF` 归一（git 规范内容为 LF；autocrlf 检出形先归一再钉值）。
pub fn load_lf(rel: &str) -> String {
    let path = repo_path(rel);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("在档证据读入失败 {rel}: {e}"));
    let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("在档证据非 UTF-8 {rel}: {e}"));
    text.replace("\r\n", "\n")
}

pub fn sha256_hex(data: &[u8]) -> String {
    crate::common::sha256(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 进程内一次性装载四份证据。
pub fn evidence() -> &'static Evidence {
    EV.get_or_init(|| Evidence {
        probe_emu: load_lf(REL_PROBE_EMU),
        summary_emu: load_lf(REL_SUMMARY_EMU),
        probe_static: load_lf(REL_PROBE_STATIC),
        summary_static: load_lf(REL_SUMMARY_STATIC),
    })
}

/// 钉值核对结果：(相对路径, 实测 sha256, 是否吻合)。
pub fn pin_results(ev: &Evidence) -> Vec<(&'static str, String, bool)> {
    let sha = |s: &str| sha256_hex(s.as_bytes());
    vec![
        (
            REL_PROBE_EMU,
            sha(&ev.probe_emu),
            sha(&ev.probe_emu) == PIN_PROBE_EMU,
        ),
        (
            REL_SUMMARY_EMU,
            sha(&ev.summary_emu),
            sha(&ev.summary_emu) == PIN_SUMMARY_EMU,
        ),
        (
            REL_PROBE_STATIC,
            sha(&ev.probe_static),
            sha(&ev.probe_static) == PIN_PROBE_STATIC,
        ),
        (
            REL_SUMMARY_STATIC,
            sha(&ev.summary_static),
            sha(&ev.summary_static) == PIN_SUMMARY_STATIC,
        ),
    ]
}

// ===== 探针 chk 调用点 =====

/// `chk` 调用点所在循环的数据表（探针三段运行体 `run_q1_quest`..`run_q3_multiboard`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopKind {
    Single,
    /// `for en, disc, req, exp_flags in specs:`（`CQuestManager_CreateQuest` 三组布尔实参）
    Specs,
    /// `for name, set_va, is_va, bit in flag_natives:`（5 对 QuestSet*/IsQuest*）
    Flags,
}

#[derive(Debug, Clone)]
pub struct ChkSite {
    /// 探针源行号（1 基）。
    pub line: usize,
    pub name_src: String,
    pub exp_src: String,
    pub kind: LoopKind,
}

/// 探针三段运行体正文（`def run_q1_quest` 起至 `def main():` 前）。
fn run_bodies(probe: &str) -> &str {
    let start = probe
        .find("def run_q1_quest(")
        .expect("探针缺 run_q1_quest");
    let end = probe.find("def main():").expect("探针缺 main");
    &probe[start..end]
}

/// 全部 `chk(` 调用点（源序；不含 `main` 内的定义——区域止于 `def main():`）。
pub fn chk_sites(probe: &str) -> Vec<ChkSite> {
    let start = probe.find("def run_q1_quest(").unwrap();
    let body = run_bodies(probe);
    let mut out = Vec::new();
    let mut i = 0usize;
    while let Some(off) = body[i..].find("chk(") {
        let at = i + off;
        assert!(
            at < 4 || &body[at - 4..at] != "def ",
            "运行体内不应有 chk 定义"
        );
        let close = balanced(body, at + 3);
        let parts = split_top(&body[at + 4..close]);
        assert_eq!(
            parts.len(),
            3,
            "chk 须三实参 @行 {}",
            line_in(probe, start + at)
        );
        let site = &body[at..=close];
        let uses = |names: &[&str]| {
            names.iter().any(|n| {
                site.split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|t| t == *n)
            })
        };
        let kind = if uses(&["en", "disc", "req", "exp_flags"]) {
            LoopKind::Specs
        } else if uses(&["name", "set_va", "is_va", "bit"]) {
            LoopKind::Flags
        } else {
            LoopKind::Single
        };
        out.push(ChkSite {
            line: line_in(probe, start + at),
            name_src: parts[0].clone(),
            exp_src: parts[2].clone(),
            kind,
        });
        i = at + 4;
    }
    out
}

fn line_in(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// 一组预期：(检查名, 预期值, 探针源行)。
#[derive(Debug, Clone)]
pub struct Expected {
    pub name: String,
    pub exp: Py,
    pub line: usize,
}

fn site_name(site: &ChkSite, env: &Env) -> String {
    let n = site.name_src.trim();
    if n.starts_with("f\"") || n.starts_with("f'") {
        fmt_fstring(&n[2..n.len() - 1], env)
    } else {
        eval(n, env).as_str().to_string()
    }
}

/// 展开全部调用点为 (名, 预期值)；循环调用点按 `specs`／`flag_natives` 数据表逐行绑定。
pub fn expand_expected(
    sites: &[ChkSite],
    specs: &[Py],
    flag_natives: &[Py],
    env: &Env,
) -> Vec<Expected> {
    let mut out = Vec::new();
    for site in sites {
        match site.kind {
            LoopKind::Single => out.push(Expected {
                name: site_name(site, env),
                exp: eval(&site.exp_src, env),
                line: site.line,
            }),
            LoopKind::Specs => {
                for row in specs {
                    let r = row.items();
                    assert_eq!(r.len(), 4, "specs 行须四元组");
                    let mut e = env.clone();
                    for (k, v) in [
                        ("en", &r[0]),
                        ("disc", &r[1]),
                        ("req", &r[2]),
                        ("exp_flags", &r[3]),
                    ] {
                        e.insert(k.to_string(), v.clone());
                    }
                    out.push(Expected {
                        name: site_name(site, &e),
                        exp: eval(&site.exp_src, &e),
                        line: site.line,
                    });
                }
            }
            LoopKind::Flags => {
                for row in flag_natives {
                    let r = row.items();
                    assert_eq!(r.len(), 4, "flag_natives 行须四元组");
                    let mut e = env.clone();
                    for (k, v) in [
                        ("name", &r[0]),
                        ("set_va", &r[1]),
                        ("is_va", &r[2]),
                        ("bit", &r[3]),
                    ] {
                        e.insert(k.to_string(), v.clone());
                    }
                    out.push(Expected {
                        name: site_name(site, &e),
                        exp: eval(&site.exp_src, &e),
                        line: site.line,
                    });
                }
            }
        }
    }
    out
}

/// 探针 `NAME = [...]` 数据表字面量（多行列表，至配对 `]`）。
pub fn probe_list(probe: &str, name: &str) -> Py {
    let needle = format!("{name} = [");
    let at = probe
        .find(&needle)
        .unwrap_or_else(|| panic!("探针缺数据表 {name}"));
    let open = at + needle.len() - 1;
    let close = balanced(probe, open);
    eval(&probe[open..=close], &Env::new())
}

// ===== m.call 调用点 =====

#[derive(Debug, Clone)]
pub struct Call {
    pub va: u32,
    /// 实参元组源文（不含外层括号；空串=无实参）。
    pub args_src: String,
    /// `ecx=` 名（thiscall this）。
    pub ecx: Option<String>,
    pub line: usize,
}

impl Call {
    /// 实参元组求值（环境=驱动方供给的指针↔产品 id 对照等）。
    pub fn args(&self, env: &Env) -> Vec<Py> {
        if self.args_src.trim().is_empty() {
            Vec::new()
        } else {
            eval(&format!("({})", self.args_src), env).items().to_vec()
        }
    }
}

/// 全部 `m.call(0xVA, (args), ecx=X)` 调用点（源序）。
pub fn m_calls(probe: &str) -> Vec<Call> {
    let start = probe.find("def run_q1_quest(").unwrap();
    let body = run_bodies(probe);
    let mut out = Vec::new();
    let mut i = 0usize;
    while let Some(off) = body[i..].find("m.call(0x") {
        let at = i + off;
        let hex_start = at + "m.call(0x".len();
        let hex_end = body[hex_start..].find(',').unwrap() + hex_start;
        let va = u32::from_str_radix(&body[hex_start..hex_end], 16).unwrap();
        let open = body[hex_end..].find('(').unwrap() + hex_end;
        let close = balanced(body, open);
        let rest = body[close + 1..].trim_start();
        let ecx = rest.starts_with(',').then(|| {
            let r = rest[1..].trim_start();
            assert!(
                r.starts_with("ecx="),
                "m.call 尾实参须 ecx= @行 {}",
                line_in(probe, start + at)
            );
            let end = r.find(')').unwrap();
            r["ecx=".len()..end].trim().to_string()
        });
        out.push(Call {
            va,
            args_src: body[open + 1..close].to_string(),
            ecx,
            line: line_in(probe, start + at),
        });
        i = close;
    }
    out
}

/// 三段运行体行界：(起行, 止行)——`run_q1_quest`／`run_q2_leaderboard`／`run_q3_multiboard`。
pub fn section_lines(probe: &str) -> [(usize, usize); 3] {
    let keys = [
        "def run_q1_quest(",
        "def run_q2_leaderboard(",
        "def run_q3_multiboard(",
    ];
    let starts: Vec<usize> = keys.iter().map(|k| line_of(probe, k)).collect();
    let end = line_of(probe, "def main():");
    // 止行＝下一段辅助函数首行（`init_listbox_shell` 位于 q2 段前）。
    let bounds = [
        line_of(probe, "def init_listbox_shell("),
        line_of(probe, "def run_q3_multiboard("),
        end,
    ];
    [
        (starts[0], bounds[0]),
        (starts[1], bounds[1]),
        (starts[2], bounds[2]),
    ]
}

/// 按 Q1／Q2／Q3 行界三分（调用点须先按源序）。
pub fn split_by_section<T>(
    items: &[T],
    line_of_item: impl Fn(&T) -> usize,
    probe: &str,
) -> [Vec<T>; 3]
where
    T: Clone,
{
    let bounds = section_lines(probe);
    let mut out = [Vec::new(), Vec::new(), Vec::new()];
    for it in items {
        let l = line_of_item(it);
        let sec = bounds
            .iter()
            .position(|(lo, hi)| *lo <= l && l < *hi)
            .unwrap_or_else(|| panic!("调用点行 {l} 不在三段运行体内"));
        out[sec].push(it.clone());
    }
    out
}

/// `get_cell(r, c)` 调用点（`run_q3_multiboard` 内；实参源文按源序）。
pub fn get_cell_uses(probe: &str) -> Vec<(usize, String)> {
    // 自定义行之后起扫（跳过 `def get_cell(r, c):` 自身的形参表）。
    let head = "def get_cell(r, c):";
    let start = probe.find(head).expect("探针缺 get_cell") + head.len();
    let end = probe.find("def main():").unwrap();
    let body = &probe[start..end];
    let mut out = Vec::new();
    let mut i = 0usize;
    while let Some(off) = body[i..].find("get_cell(") {
        let at = i + off;
        let close = balanced(body, at + "get_cell".len());
        out.push((
            line_in(probe, start + at),
            body[at + "get_cell(".len()..close].to_string(),
        ));
        i = close;
    }
    out
}

/// 变量 VA 调用点 `m.call(<var>, (args))` 在给定行界内的实参元组（源序）。
pub fn var_calls(probe: &str, var: &str, lo: usize, hi: usize) -> Vec<Vec<Py>> {
    let needle = format!("m.call({var}, (");
    let lines: Vec<&str> = probe.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i + 1 < lo || i + 1 >= hi {
            continue;
        }
        if let Some(at) = line.find(&needle) {
            let close = balanced(line, at + "m.call(".len() + var.len() + 1);
            let src = &line[at + needle.len()..close];
            out.push(eval(&format!("({src})"), &Env::new()).items().to_vec());
        }
    }
    out
}

/// 文本内全部整数（十进制或 `0x` 十六进制），按出现序。
pub fn all_nums(text: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let prev_ident = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if b[i].is_ascii_digit() && !prev_ident {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric()) {
                i += 1;
            }
            let tok = &text[start..i];
            if let Some(h) = tok.strip_prefix("0x") {
                out.push(i64::from_str_radix(h, 16).unwrap());
            } else {
                out.push(tok.parse().unwrap());
            }
        } else {
            i += 1;
        }
    }
    out
}

/// `needle` 之后首个括号内实参源文（至配对右括号）。
pub fn paren_after(text: &str, needle: &str) -> String {
    let at = text
        .find(needle)
        .unwrap_or_else(|| panic!("探针原文缺片段 {needle:?}"));
    let open = text[at + needle.len()..].find('(').unwrap() + at + needle.len();
    let close = balanced(text, open);
    text[open + 1..close].to_string()
}

// ===== 静态摘要 §7 =====

#[derive(Debug, Clone)]
pub struct NativeRow {
    pub va: u32,
    pub class: String,
    pub name: String,
    pub sig: String,
    pub desc: String,
}

/// 静态摘要 §7「全部 75 个 Native 入口核验与归档表」逐行。
pub fn native_rows(summary_static: &str) -> Vec<NativeRow> {
    let start = summary_static.find("## 7. ").expect("静态摘要缺 §7");
    let end = summary_static
        .find("归档汇总:")
        .expect("静态摘要缺归档汇总");
    let mut out = Vec::new();
    for line in summary_static[start..end].lines() {
        let t = line.trim_start();
        if !t.starts_with("0x") {
            continue;
        }
        let f: Vec<&str> = t.splitn(5, '|').collect();
        assert_eq!(f.len(), 5, "§7 行须五栏：{line}");
        out.push(NativeRow {
            va: u32::from_str_radix(f[0].trim().trim_start_matches("0x"), 16).unwrap(),
            class: f[1].trim().to_string(),
            name: f[2].trim().to_string(),
            sig: f[3].trim().to_string(),
            desc: f[4].trim().to_string(),
        });
    }
    out
}
