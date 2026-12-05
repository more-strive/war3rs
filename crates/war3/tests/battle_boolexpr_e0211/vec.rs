//! E-0211 增补Z 验收向量机械解析（`evidence/summaries/e0211-boolexpr-emu.txt`
//! §E1–§E10＋静态摘要 §3 求值体／§5 原生体地址／§8 槽号）。
//!
//! 纪律：预期值一律取摘要行——本模块只做行解析，不手抄任何期望值。

#![allow(dead_code)]

use std::collections::BTreeMap;

/// 表达式规格（摘要「式」列语法：`And(a,b)`／`Or(a,b)`／`Not(a)`／叶名／`空`／基类）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spec {
    Empty,
    BaseExpr,
    BaseBop,
    Leaf(String),
    And(Box<Spec>, Box<Spec>),
    Or(Box<Spec>, Box<Spec>),
    Not(Box<Spec>),
}

/// 解析表达式串。
pub fn parse_expr(s: &str) -> Spec {
    let chars: Vec<char> = s.chars().collect();
    let (spec, used) = parse_at(&chars, 0);
    assert_eq!(used, chars.len(), "表达式尾未耗尽：{s}");
    spec
}

fn parse_at(chars: &[char], mut i: usize) -> (Spec, usize) {
    let start = i;
    while i < chars.len() && !matches!(chars[i], '(' | ',' | ')') {
        i += 1;
    }
    let name: String = chars[start..i].iter().collect();
    if i < chars.len() && chars[i] == '(' {
        i += 1;
        let mut args = Vec::new();
        loop {
            let (arg, next) = parse_at(chars, i);
            args.push(arg);
            i = next;
            if i < chars.len() && chars[i] == ',' {
                i += 1;
            } else {
                break;
            }
        }
        assert_eq!(chars[i], ')');
        i += 1;
        return match (name.as_str(), args.len()) {
            ("And", 2) => (
                Spec::And(Box::new(args[0].clone()), Box::new(args[1].clone())),
                i,
            ),
            ("Or", 2) => (
                Spec::Or(Box::new(args[0].clone()), Box::new(args[1].clone())),
                i,
            ),
            ("Not", 1) => (Spec::Not(Box::new(args[0].clone())), i),
            _ => panic!("未知算子：{name}/{} 实参", args.len()),
        };
    }
    match name.as_str() {
        "空" => (Spec::Empty, i),
        "基类Expr" => (Spec::BaseExpr, i),
        "基类Bop" => (Spec::BaseBop, i),
        leaf => (Spec::Leaf(leaf.to_string()), i),
    }
}

/// 取 `§tag` 节的行（含节首行；止于下一节首／`# SUMMARY`）。
pub fn section<'a>(text: &'a str, tag: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut on = false;
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if line.starts_with(tag) {
            on = true;
        } else if on && (line.starts_with("§") || line.starts_with("# SUMMARY")) {
            break;
        }
        if on {
            out.push(line);
        }
    }
    assert!(!out.is_empty(), "摘要无节 {tag}");
    out
}

/// 表行拆格（两格起首缩进＋含 ` | ` 分隔）。
pub fn cells(line: &str) -> Option<Vec<&str>> {
    if !line.starts_with("  ") || !line.contains(" | ") {
        return None;
    }
    Some(line.split(" | ").map(str::trim).collect())
}

fn is_header(c: &[&str]) -> bool {
    c[0].contains('式')
}

fn first_cell_digit(c: &[&str]) -> bool {
    c[0].len() == 1 && c[0].as_bytes()[0].is_ascii_digit()
}

/// 调用序拆分（叶名集合内最长匹配优先；`-`＝空）。
pub fn split_calls(seq: &str, names: &[&str]) -> Vec<String> {
    if seq == "-" {
        return Vec::new();
    }
    let mut names: Vec<&str> = names.to_vec();
    names.sort_by_key(|n| std::cmp::Reverse(n.chars().count()));
    let chars: Vec<char> = seq.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    'outer: while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        for name in &names {
            if rest.starts_with(name) {
                out.push((*name).to_string());
                i += name.chars().count();
                continue 'outer;
            }
        }
        panic!("调用序含未知叶名：{seq} @ {rest}");
    }
    out
}

/// 位串（`0`/`1`）→ 数值向量。
pub fn bits(s: &str) -> Vec<u32> {
    assert!(s.chars().all(|c| c == '0' || c == '1'), "非位串：{s}");
    s.chars().map(|c| u32::from(c == '1')).collect()
}

// ===== §E1 =====

pub struct E1Row {
    pub spec: Spec,
    pub want: i32,
    pub got: i32,
    pub want_calls: String,
    pub got_calls: String,
}

/// §E1：表 21 行（五格）＋真值归一 6 行（四格）。
pub fn e1(text: &str) -> (Vec<E1Row>, Vec<E1Row>) {
    let lines = section(text, "§E1 ");
    let split = lines
        .iter()
        .position(|l| l.starts_with("  真值归一"))
        .expect("E1 真值归一分界");
    let table = lines[..split]
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| !is_header(c))
        .map(|c| E1Row {
            spec: parse_expr(&c[0]),
            want: c[1].parse().unwrap(),
            got: c[2].parse().unwrap(),
            want_calls: c[3].to_string(),
            got_calls: c[4].to_string(),
        })
        .collect();
    let truthy = lines[split..]
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| !is_header(c))
        .map(|c| E1Row {
            spec: parse_expr(&c[0]),
            want: c[1].parse().unwrap(),
            got: c[2].parse().unwrap(),
            want_calls: c[3].to_string(),
            got_calls: c[3].to_string(),
        })
        .collect();
    (table, truthy)
}

// ===== §E2 =====

pub struct E2Row {
    pub title: String,
    pub spec: Spec,
    pub assignment: Vec<u32>,
    pub want: i32,
    pub got: i32,
    pub calls: String,
}

/// §E2：两层嵌套五式 × 全部叶赋值（五格）。
pub fn e2(text: &str) -> Vec<E2Row> {
    section(text, "§E2 ")
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| !is_header(c))
        .map(|c| E2Row {
            title: c[0].to_string(),
            spec: parse_expr(&c[0]),
            assignment: bits(&c[1]),
            want: c[2].parse().unwrap(),
            got: c[3].parse().unwrap(),
            calls: c[4].to_string(),
        })
        .collect()
}

// ===== §E3 =====

pub struct E3Row {
    pub spec: Spec,
    pub want: i32,
    pub got: i32,
    pub calls: String,
}

/// §E3：`式 → 实得（期望 N）调用序 X` 六行。
pub fn e3(text: &str) -> Vec<E3Row> {
    section(text, "§E3 ")
        .iter()
        .filter(|l| l.contains(" → ") && l.contains("调用序 "))
        .map(|l| {
            let (expr, rest) = l.trim_start().split_once(" → ").unwrap();
            let (got, rest) = rest.split_once("（期望 ").unwrap();
            let (want, calls) = rest.split_once("）调用序 ").unwrap();
            E3Row {
                spec: parse_expr(expr),
                want: want.trim().parse().unwrap(),
                got: got.trim().parse().unwrap(),
                calls: calls.trim().to_string(),
            }
        })
        .collect()
}

// ===== §E4 =====

/// 条件表元素：表达式／无包装（节点 +8 空）／空子式（包装 +0x24 空）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    Expr(Spec),
    NoWrapper,
    NullExpr,
}

fn parse_cond(s: &str) -> Cond {
    match s {
        "无包装" => Cond::NoWrapper,
        "空子式" => Cond::NullExpr,
        other => Cond::Expr(parse_expr(other)),
    }
}

/// 顶层逗号拆分（括号内逗号不分：`And(F,T),Not(F)`→两元素）。
fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

pub struct E4Row {
    pub kind: i32,
    pub conds: Vec<Cond>,
    pub want: i32,
    pub got: i32,
    pub calls: String,
}

/// §E4：折算环 kind 0–7 × 九表（五格）。
pub fn e4(text: &str) -> Vec<E4Row> {
    section(text, "§E4 ")
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| first_cell_digit(c))
        .map(|c| E4Row {
            kind: c[0].parse().unwrap(),
            conds: if c[1] == "空" {
                Vec::new()
            } else {
                split_top(c[1]).into_iter().map(parse_cond).collect()
            },
            want: c[2].parse().unwrap(),
            got: c[3].parse().unwrap(),
            calls: c[4].to_string(),
        })
        .collect()
}

// ===== §E5 =====

pub struct E5Row {
    pub kind: i32,
    pub first: bool,
    pub last: i32,
    pub raw: i32,
    pub want_eax: i32,
    pub want_last: i32,
    pub got_eax: i32,
    pub got_last: i32,
}

/// §E5：聚合器 kind 0–7 × first × last × raw（六格；末两格 `EAX/新 last`）。
pub fn e5(text: &str) -> Vec<E5Row> {
    let pair = |s: &str| -> (i32, i32) {
        let (a, b) = s.split_once('/').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    };
    section(text, "§E5 ")
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| first_cell_digit(c))
        .map(|c| {
            let (want_eax, want_last) = pair(&c[4]);
            let (got_eax, got_last) = pair(&c[5]);
            E5Row {
                kind: c[0].parse().unwrap(),
                first: c[1] == "1",
                last: c[2].parse().unwrap(),
                raw: c[3].parse().unwrap(),
                want_eax,
                want_last,
                got_eax,
                got_last,
            }
        })
        .collect()
}

// ===== §E6 =====

pub struct E6Row {
    pub title: String,
    pub want: i32,
    pub got: i32,
    pub vm_calls: u32,
}

/// §E6：CFilterFunc::eval 门序与透传（四格）。
pub fn e6(text: &str) -> Vec<E6Row> {
    section(text, "§E6 ")
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| !c[0].starts_with("向量"))
        .map(|c| E6Row {
            title: c[0].to_string(),
            want: c[1].parse().unwrap(),
            got: c[2].parse().unwrap(),
            vm_calls: c[3].parse().unwrap(),
        })
        .collect()
}

/// 内层码空残留值（§E6.stale 行：`得上次调用残留 0x…`）。
pub fn e6_stale(text: &str) -> i32 {
    let e6 = section(text, "§E6 ");
    let line = e6
        .iter()
        .find(|l| l.starts_with("  [PASS] E6.stale"))
        .expect("E6.stale 行");
    let hex = line.rsplit("残留 0x").next().unwrap();
    i32::from_str_radix(hex.trim_end(), 16).unwrap()
}

// ===== §E7 =====

/// 组枚举回调事件记号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupStepTok {
    Ref(i32),
    Type(i32),
    Push,
    Add,
    Pop,
    Dtor,
}

/// 事件序扫描（记号形 `名(实参…)`，括号内含空格——按括号配对切，不按空白切）。
fn parse_events(s: &str) -> Vec<GroupStepTok> {
    if s == "-" {
        return Vec::new();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i] != '(' {
            i += 1;
        }
        assert!(i < chars.len() && i > start, "事件记号缺括号：{s}");
        let name: String = chars[start..i].iter().collect();
        i += 1;
        let args_start = i;
        while i < chars.len() && chars[i] != ')' {
            i += 1;
        }
        assert!(i < chars.len(), "事件记号括号未闭合：{s}");
        let args: String = chars[args_start..i].iter().collect();
        i += 1;
        let nums: Vec<i32> = args
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        out.push(match (name.as_str(), nums.as_slice()) {
            ("ref", [k]) => GroupStepTok::Ref(*k),
            ("type", [k]) => GroupStepTok::Type(*k),
            ("push", _) => GroupStepTok::Push,
            ("add", _) => GroupStepTok::Add,
            ("pop", _) => GroupStepTok::Pop,
            ("dtor", _) => GroupStepTok::Dtor,
            _ => panic!("未知事件：{name}({args})"),
        });
    }
    out
}

pub struct E7Row {
    pub title: String,
    pub want: i32,
    pub want_count: i32,
    pub got: i32,
    pub got_count: i32,
    pub events: Vec<GroupStepTok>,
    pub calls: String,
}

/// §E7：组枚举逐单位回调十六向量（五格：`期望 EAX/计数 | 实得 | 事件序 | 叶调用序`）。
pub fn e7(text: &str) -> Vec<E7Row> {
    let pair = |s: &str| -> (i32, i32) {
        let (a, b) = s.split_once('/').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    };
    section(text, "§E7 ")
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| !c[0].starts_with("向量"))
        .map(|c| {
            let (want, want_count) = pair(&c[1]);
            let (got, got_count) = pair(&c[2]);
            E7Row {
                title: c[0].to_string(),
                want,
                want_count,
                got,
                got_count,
                events: parse_events(c[3]),
                calls: c[4].to_string(),
            }
        })
        .collect()
}

/// §E7 向量的输入（探针 `e7` case 表——摘要行只载标题，输入按标题转写）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct E7Input {
    pub limit: i32,
    pub count: i32,
    pub unit_ok: bool,
    /// 组属主门（−1 任意）。
    pub owner: i32,
    /// 组类型门（−1 任意）。
    pub unit_type_gate: i32,
    /// 单位类型号（回调 vt 槽 0xec 读数）。
    pub unit_type: i32,
    pub add_rc: i32,
    pub refcnt: i32,
}

pub fn e7_input(title: &str) -> (E7Input, Option<Spec>) {
    let paren = title
        .split('（')
        .nth(1)
        .map(|s| s.split('）').next().unwrap())
        .unwrap_or("");
    let nums: Vec<i32> = paren
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    let mut input = E7Input {
        limit: 0,
        count: 0,
        unit_ok: true,
        owner: -1,
        unit_type_gate: -1,
        unit_type: 0,
        add_rc: 0,
        refcnt: 5,
    };
    let filter: Option<Spec> = if title.starts_with("上限") {
        input.limit = nums[0];
        input.count = nums[1];
        None
    } else if title.starts_with("不限上限") {
        input.count = nums[0];
        None
    } else if title.starts_with("单位门不过") {
        input.unit_ok = false;
        None
    } else if title.starts_with("属主") {
        input.owner = nums[0];
        None
    } else if title.starts_with("类型") {
        input.unit_type_gate = nums[0];
        input.unit_type = nums[1];
        None
    } else if title.starts_with("空过滤式") {
        None
    } else if title.starts_with("过滤式假") {
        Some(Spec::Leaf("F".to_string()))
    } else if title.starts_with("过滤式真") {
        input.add_rc = i32::from(title.contains("返非 0"));
        Some(Spec::Leaf("T".to_string()))
    } else if let Some(rest) = title.strip_prefix("复合过滤式 ") {
        Some(parse_expr(rest))
    } else if title.starts_with("引用计数 1 且单位门不过") {
        input.refcnt = 1;
        input.unit_ok = false;
        None
    } else if title.starts_with("引用计数 1") {
        input.refcnt = 1;
        Some(Spec::Leaf("F".to_string()))
    } else {
        panic!("未知 E7 向量标题：{title}");
    };
    (input, filter)
}

// ===== §E8 =====

/// §E8 setter 七步之一（输入＝探针 `e8` 步表；输出取摘要行）。
pub struct E8Step {
    pub title: String,
    /// 目标算子：`Or`＝Or(0,0)／`And(OLD)`＝And(OLD,0)／`And2`＝And(0,0)。
    pub target: &'static str,
    /// 实参 a：`T`／`F`／`OLD`／`W`（tcnd 包装，非 bExp 族）／`0`。
    pub a: &'static str,
    pub b: &'static str,
    /// 步后两子式字段（`空` 或叶名）。
    pub fields: [String; 2],
    /// 步后引用计数 T/F/OLD。
    pub rc: [i32; 3],
    /// 本步析构的叶（空＝无）。
    pub dtors: Vec<String>,
}

pub fn e8(text: &str) -> Vec<E8Step> {
    let inputs: [(&str, &str, &str, &str); 7] = [
        ("合法双子式", "Or", "T", "F"),
        ("tcnd 包装充当子式", "Or", "W", "0"),
        ("两空", "Or", "0", "0"),
        ("旧子式计数 1 被置换", "And(OLD)", "T", "0"),
        ("同一叶作两子式", "And2", "T", "T"),
        ("原值重设", "And2", "T", "T"),
        ("以包装置换真子式", "And2", "W", "F"),
    ];
    section(text, "§E8 ")
        .iter()
        .filter(|l| l.contains("：字段="))
        .enumerate()
        .map(|(i, l)| {
            let (title, rest) = l.trim_start().split_once("：字段=").unwrap();
            let (fields, rest) = rest.split_once(" 引用计数 T/F/OLD=").unwrap();
            let (rc, dtors) = rest.split_once(" 本步析构=").unwrap();
            let fields: Vec<String> = fields.split('/').map(str::to_string).collect();
            let rc: Vec<i32> = rc.split('/').map(|s| s.parse().unwrap()).collect();
            assert_eq!(inputs[i].0, title, "E8 步序");
            E8Step {
                title: title.to_string(),
                target: inputs[i].1,
                a: inputs[i].2,
                b: inputs[i].3,
                fields: [fields[0].clone(), fields[1].clone()],
                rc: [rc[0], rc[1], rc[2]],
                dtors: if dtors == "无" {
                    Vec::new()
                } else {
                    dtors.split(',').map(str::to_string).collect()
                },
            }
        })
        .collect()
}

// ===== §E9 =====

pub struct E9Bodies {
    /// TriggerEvaluate：EAX 与步后 `[0x58]/[0x5c]/[0x74]`。
    pub evaluate: (i32, [i32; 3]),
    /// TriggerExecute：步后 `[0x58]/[0x5c]/[0x74]`（行内十六进制/十进制混合）。
    pub execute: [i32; 3],
    /// fire（门 kind=0）：`[0x58]++=` 后即返。
    pub fire_gate0_eval: i32,
}

fn int_mixed(s: &str) -> i32 {
    let s = s.trim().trim_matches(['[', ']', '\'']);
    if let Some(hex) = s.strip_prefix("0x") {
        i32::from_str_radix(hex, 16).unwrap()
    } else {
        s.parse().unwrap()
    }
}

pub fn e9_bodies(text: &str) -> E9Bodies {
    let lines = section(text, "§E9 ");
    let triple = |l: &str| -> [i32; 3] {
        let tail = l.rsplit('=').next().unwrap();
        let nums: Vec<i32> = tail
            .trim()
            .trim_matches(['[', ']'])
            .split(',')
            .map(int_mixed)
            .collect();
        [nums[0], nums[1], nums[2]]
    };
    let eval_line = lines
        .iter()
        .find(|l| l.starts_with("  TriggerEvaluate："))
        .unwrap();
    let eax = eval_line
        .split("EAX=")
        .nth(1)
        .unwrap()
        .split('；')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let exec_line = lines
        .iter()
        .find(|l| l.starts_with("  TriggerExecute("))
        .unwrap();
    let gate0 = lines.iter().find(|l| l.starts_with("  fire（")).unwrap();
    let fire_gate0_eval = gate0
        .split("[0x58]++=")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    E9Bodies {
        evaluate: (eax, triple(eval_line)),
        execute: triple(exec_line),
        fire_gate0_eval,
    }
}

pub struct E9FireRow {
    pub kind: i32,
    /// 条件叶赋值序列（`T,T,F,…`）。
    pub seq: Vec<i32>,
    /// 动作位串（实得）。
    pub actions: String,
    pub eval_count: i32,
    pub exec_count: i32,
}

/// §E9 fire：七种 kind × 七步（条件 T,T,F,T,F,F,T）。
pub fn e9_fire(text: &str) -> Vec<E9FireRow> {
    section(text, "§E9 ")
        .iter()
        .filter(|l| l.starts_with("  fire kind="))
        .map(|l| {
            let (head, rest) = l.trim_start().split_once(" 条件序 ").unwrap();
            let kind = head.split('=').nth(1).unwrap().parse().unwrap();
            let (seq, rest) = rest.split_once("：动作=").unwrap();
            let (actions, rest) = rest.split_once("（模型 ").unwrap();
            let model: String = rest.chars().take(7).collect();
            let rest = &rest[7..];
            let (eval_count, exec_count) = {
                let tail = rest.split("[0x58]=").nth(1).unwrap();
                let (a, b) = tail.split_once(" [0x5c]=").unwrap();
                let b: String = b.chars().take_while(|c| c.is_ascii_digit()).collect();
                (a.parse().unwrap(), b.parse().unwrap())
            };
            assert_eq!(actions, model, "E9 行实得≠模型");
            E9FireRow {
                kind,
                seq: seq.split(',').map(|s| i32::from(s == "T")).collect(),
                actions: actions.to_string(),
                eval_count,
                exec_count,
            }
        })
        .collect()
}

// ===== §E10 =====

pub struct E10Row {
    /// 域对象 q 表项 0 的 `[+0x78]`（折算／聚合 kind）。
    pub kind0: i32,
    /// 域对象 q 表项 1 的 `[+0x78]`（fire 门 kind）。
    pub kind1: i32,
    pub eval_count: i32,
    /// 折算 `[T=1]/[T=0]`。
    pub fold: (i32, i32),
    /// fire(T=1) 是否进动作环。
    pub enters: bool,
}

/// §E10 挂接链：仅取已挂接四行（对照行 `-` 不入契约）。
pub fn e10(text: &str) -> Vec<E10Row> {
    section(text, "§E10 ")
        .iter()
        .filter_map(|l| cells(l))
        .filter(|c| c[0].starts_with("表项") && c[0].contains('＝'))
        .map(|c| {
            let (kinds, count) = c[0].split_once("、计数 ").unwrap();
            let (k0, k1) = kinds.split_once('＝').unwrap().1.split_once('/').unwrap();
            let (f1, f0) = c[2].split_once('/').unwrap();
            E10Row {
                kind0: k0.parse().unwrap(),
                kind1: k1.parse().unwrap(),
                eval_count: count.parse().unwrap(),
                fold: (f1.parse().unwrap(), f0.parse().unwrap()),
                enters: c[3] == "进动作环",
            }
        })
        .collect()
}

// ===== 静态摘要 =====

/// §3 六求值体地址：类名→VA。
pub fn eval_bodies(text: &str) -> BTreeMap<String, u32> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim_end_matches('\r');
            let (class, rest) = l.trim_start().split_once("::eval 0x")?;
            if !class.starts_with("CBoolean") && class != "CFilterFunc" {
                return None;
            }
            let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            Some((class.to_string(), u32::from_str_radix(&hex, 16).unwrap()))
        })
        .collect()
}

/// §5 原生注册表：名→体地址。
pub fn native_bodies(text: &str) -> BTreeMap<String, u32> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim_end_matches('\r');
            let (head, rest) = l.trim_start().split_once("sig=")?;
            let name = head.trim();
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return None;
            }
            let hex: String = rest
                .split("体=0x")
                .nth(1)?
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            Some((name.to_string(), u32::from_str_radix(&hex, 16).unwrap()))
        })
        .collect()
}

/// natives 注册表摘要（`evidence/summaries/e0211-natives.txt` B 段）：
/// `序号 site name fn sig` 行→名→**首个**注册站的 fn（主块在前；其后同名行是
/// AI 块桩 0x6f70a0c0）。
pub fn native_table_body(text: &str, name: &str) -> u32 {
    let line = text
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .find(|l| {
            let mut it = l.trim_start().split_whitespace();
            let first_all_digits = it
                .next()
                .is_some_and(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()));
            first_all_digits && it.nth(1) == Some(name)
        })
        .unwrap_or_else(|| panic!("natives 摘要无 {name} 注册行"));
    let fn_hex = line.trim_start().split_whitespace().nth(3).unwrap();
    u32::from_str_radix(fn_hex.trim_start_matches("0x"), 16).unwrap()
}

/// §8 取值原生→槽号。
pub fn slots(text: &str) -> BTreeMap<String, u32> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim_end_matches('\r');
            let rest = l.trim_start().strip_prefix("[PASS] S8.slot.")?;
            let name: String = rest.chars().take_while(|c| *c != ' ').collect();
            let slot: String = l
                .rsplit("→ 槽 ")
                .next()?
                .trim()
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            Some((name, slot.parse().unwrap()))
        })
        .collect()
}

/// 静态摘要首个含 `needle` 的行内第一个 VA（`0x…` 或 `FUN_…` 后八位十六进制）。
pub fn body_addr(text: &str, needle: &str) -> u32 {
    let line = text
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("静态摘要无 {needle}"));
    first_va(line).unwrap_or_else(|| panic!("{needle} 行无地址：{line}"))
}

fn first_va(line: &str) -> Option<u32> {
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        let start = if bytes[i..].starts_with(b"0x") {
            i + 2
        } else if bytes[i..].starts_with(b"FUN_") {
            i + 4
        } else {
            continue;
        };
        let hex = bytes.get(start..start + 8)?;
        if !hex.iter().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        return u32::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok();
    }
    None
}
