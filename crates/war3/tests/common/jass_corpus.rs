//! JASS 语料机械解析（零行为实现；测试侧只读工具）。
//!
//! 给「期望值由语料机械推出、不抄实跑读数」的测试用：函数表/native 声明集/全位置
//! 调用闭包/分支深度/常量右值/调用实参原文。规则镜像
//! `evidence/parsers/ev-p2-initbase_scripts.py`（`parse_functions`/`parse_natives`/
//! `line_expr_calls`/`walk`），行扫＋字符扫，不依赖 regex。
//!
//! 局限（调用方须知）：`function X` 引用边不当调用展开（回调非同步路径）；实参
//! 表按逗号位置分隔，只适用实参内无嵌套逗号的调用；串字面量内的标识符不特殊处理。

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

/// `function 名 takes …` … `endfunction` 体行表（行扫；同名首定义生效）。
pub fn jass_functions(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cur: Option<String> = None;
    for raw in text.lines() {
        let t = raw.trim_start();
        if let Some(rest) = t.strip_prefix("function ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if !name.is_empty() {
                out.entry(name.to_string()).or_default();
                cur = Some(name.to_string());
                continue;
            }
        }
        if t.starts_with("endfunction") {
            cur = None;
            continue;
        }
        if let Some(name) = &cur {
            out.get_mut(name)
                .expect("当前函数已登记")
                .push(raw.to_string());
        }
    }
    out
}

/// `native`/`constant native` 声明名集（common.j）。
pub fn jass_native_decls(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|raw| {
            let t = raw.trim_start();
            let t = t.strip_prefix("constant ").unwrap_or(t);
            t.strip_prefix("native ")?
                .split_whitespace()
                .next()
                .map(str::to_string)
        })
        .collect()
}

/// 行内全部「标识符＋可选空白＋`(`」名（去 `//` 注释；左→右序）——JASS 调用在
/// 任意表达式位合法（if 条件/算式/右值），故按形态全位置扫；关键字/非调用名由
/// 调用方按名集过滤。
pub fn call_site_names(line: &str) -> Vec<&str> {
    let head = line.split("//").next().unwrap_or("");
    let b = head.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let mut j = i;
            while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
                j += 1;
            }
            if j < b.len() && b[j] == b'(' {
                out.push(&head[start..i]);
            }
        } else {
            i += 1;
        }
    }
    out
}

/// 行内 `function 名` 引用名（去注释；左→右序）——`TriggerAddAction(t,
/// function X)` 形态的 code 引用边。
pub fn function_refs(line: &str) -> Vec<&str> {
    let head = line.split("//").next().unwrap_or("");
    let mut out = Vec::new();
    let mut rest = head;
    while let Some(pos) = rest.find("function ") {
        rest = &rest[pos + "function ".len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        if end > 0 {
            out.push(&rest[..end]);
        }
    }
    out
}

/// 自根函数起的全位置调用静态闭包：native 名集＋途经函数名集（native→收；函数→
/// 递归，环守卫）。`function X` 引用边不展开（回调非同步路径——动作环根由调用方
/// 另取）。`line_ok`＝途经行过滤（函数体, 行）。返回（途经函数, 途经 native）。
pub fn walk_calls(
    root: &str,
    funcs: &BTreeMap<String, Vec<String>>,
    natives: &BTreeSet<String>,
    line_ok: &dyn Fn(&[String], &str) -> bool,
) -> (BTreeSet<String>, BTreeSet<String>) {
    fn walk(
        name: &str,
        funcs: &BTreeMap<String, Vec<String>>,
        natives: &BTreeSet<String>,
        line_ok: &dyn Fn(&[String], &str) -> bool,
        seen: &mut BTreeSet<String>,
        out: &mut BTreeSet<String>,
    ) {
        if natives.contains(name) {
            out.insert(name.to_string());
            return;
        }
        let Some(body) = funcs.get(name) else {
            return;
        };
        if !seen.insert(name.to_string()) {
            return;
        }
        for line in body {
            if !line_ok(body, line) {
                continue;
            }
            for callee in call_site_names(line) {
                walk(callee, funcs, natives, line_ok, seen, out);
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = BTreeSet::new();
    walk(root, funcs, natives, line_ok, &mut seen, &mut out);
    (seen, out)
}

/// 全位置闭包（[`walk_calls`] 不滤行）的 native 名集。
pub fn closure_natives(
    root: &str,
    funcs: &BTreeMap<String, Vec<String>>,
    natives: &BTreeSet<String>,
) -> BTreeSet<String> {
    walk_calls(root, funcs, natives, &|_, _| true).1
}

/// 行内 `if` 嵌套深度（只数 `if`…`endif`；`elseif` 不改深度）——JASS `loop` 体
/// 至少执行一轮，不计为条件；深度 0＝该行无条件执行。
pub fn if_depth_before(body: &[String], line: &str) -> usize {
    let mut depth = 0usize;
    for l in body {
        if l == line {
            return depth;
        }
        let t = l.split("//").next().unwrap_or("").trim_start();
        if t.starts_with("if ") {
            depth += 1;
        }
        if t.starts_with("endif") {
            depth = depth.saturating_sub(1);
        }
    }
    panic!("目标行不在函数体内：{line}");
}

/// 体内目标行之前的分支嵌套深度（`if`/`loop` 开、`endif`/`endloop` 合；
/// `elseif` 不改深度）——判该行是否在函数体顶层。
pub fn branch_depth_before(body: &[String], line: &str) -> usize {
    let mut depth = 0usize;
    for l in body {
        if l == line {
            return depth;
        }
        let t = l.trim_start();
        if t.starts_with("if ") || t.starts_with("loop") {
            depth += 1;
        }
        if t.starts_with("endif") || t.starts_with("endloop") {
            depth = depth.saturating_sub(1);
        }
    }
    panic!("目标行不在函数体内：{line}");
}

/// 语料全局常量声明右值原文（`constant <型> <名> = <右值>`；common.j/blizzard.j）。
pub fn corpus_constant_rhs<'a>(text: &'a str, name: &str) -> &'a str {
    text.lines()
        .find_map(|raw| {
            let t = raw.trim_start();
            let rest = t.strip_prefix("constant ")?;
            let (lhs, rhs) = rest.split_once('=')?;
            let mut it = lhs.split_whitespace();
            it.next()?;
            (it.next() == Some(name)).then(|| rhs.trim())
        })
        .unwrap_or_else(|| panic!("语料无常量声明 {name}"))
}

/// 右值为整数字面量。
pub fn corpus_int(text: &str, name: &str) -> i32 {
    corpus_constant_rhs(text, name)
        .parse()
        .unwrap_or_else(|_| panic!("{name} 非整数字面量"))
}

/// 右值为 `Convert<族>(n)`——E-0211 增补T：Convert* 恒等族＝实参整值。
pub fn corpus_convert(text: &str, name: &str) -> i32 {
    let rhs = corpus_constant_rhs(text, name);
    let open = rhs
        .find('(')
        .unwrap_or_else(|| panic!("{name} 非 Convert 形"));
    rhs[open + 1..]
        .strip_suffix(')')
        .expect("Convert 闭括号")
        .parse()
        .unwrap_or_else(|_| panic!("{name} 实参非整数字面量"))
}

/// 右值为 real 字面量（JASS `8.00`）。
pub fn corpus_real(text: &str, name: &str) -> f32 {
    corpus_constant_rhs(text, name)
        .parse()
        .unwrap_or_else(|_| panic!("{name} 非 real 字面量"))
}

/// 行内 `<名>(…)` 调用的各实参原文（去注释；首个同名调用位，闭括号取行内最后
/// 一个 `)`——按逗号位置分隔，仅用于实参内无嵌套逗号的调用表）。
pub fn call_args_on_line<'a>(line: &'a str, name: &str) -> Vec<&'a str> {
    let head = line.split("//").next().unwrap_or("");
    let bytes = head.as_bytes();
    let mut at = 0usize;
    let mut open = None;
    while let Some(pos) = head[at..].find(name) {
        let call = at + pos;
        let mut j = call + name.len();
        while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
            j += 1;
        }
        if bytes.get(j) == Some(&b'(') {
            open = Some(j);
            break;
        }
        at = call + name.len();
    }
    let open = open.unwrap_or_else(|| panic!("行内无 {name} 调用：{line}"));
    let close = head
        .rfind(')')
        .unwrap_or_else(|| panic!("{name} 调用无闭括号：{line}"));
    head[open + 1..close].split(',').map(str::trim).collect()
}
