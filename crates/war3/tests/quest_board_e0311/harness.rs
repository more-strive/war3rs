//! E-0311 验收对拍工具（`battle_quest_board_e0311` 子模块；纯测试内解析，零依赖）。
//!
//! 预期值来源＝在档证据原文，**不手抄**：
//! - `evidence/parsers/probe_e0311_quest_board_emu.py`：96 组 `chk(name, got, exp)` 的
//!   预期表达式全量所在（摘要 txt 只列摘要行，不逐项列出）；本模块扫描全部 `chk(`
//!   调用点、按探针自身的 `specs`／`flag_natives` 数据表展开循环调用点，并用
//!   Python 字面子集求值器算出预期值。
//! - `evidence/summaries/e0311-quest-board-emu.txt`：自检行 `96/96 PASS` 与摘要行内
//!   字面值（二次对拍面）。
//! - `evidence/summaries/e0311-quest-board-static.txt` §7：75 native 归档表（名／签名／
//!   fn VA），驱动桥覆盖名单并与 `NATIVE_TABLE` 互证。
//!
//! 行尾口径：git 规范内容为 LF；`core.autocrlf` 环境下检出形可能为 CRLF，读入先
//! `CRLF→LF` 归一再钉 sha256（与 `e0311.md` 登记值同哈希）。

#![allow(dead_code)]

use std::collections::BTreeMap;

/// Python 值子集（探针预期表达式求值结果）。
#[derive(Debug, Clone, PartialEq)]
pub enum Py {
    Int(i64),
    Float(f64),
    Str(String),
    Tuple(Vec<Py>),
    List(Vec<Py>),
    None,
}

impl Py {
    pub fn i(v: i64) -> Py {
        Py::Int(v)
    }
    pub fn s(v: &str) -> Py {
        Py::Str(v.to_string())
    }
    pub fn as_i64(&self) -> i64 {
        match self {
            Py::Int(v) => *v,
            Py::Float(f) => *f as i64,
            _ => panic!("期望整数，得 {self:?}"),
        }
    }
    /// 按 32 位寄存器位型取值（emu 实参压栈为 32 位）。
    pub fn as_u32(&self) -> u32 {
        self.as_i64() as u32
    }
    pub fn as_f32(&self) -> f32 {
        match self {
            Py::Float(f) => *f as f32,
            Py::Int(v) => *v as f32,
            _ => panic!("期望浮点，得 {self:?}"),
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            Py::Str(s) => s,
            _ => panic!("期望字符串，得 {self:?}"),
        }
    }
    pub fn items(&self) -> &[Py] {
        match self {
            Py::Tuple(v) | Py::List(v) => v,
            _ => panic!("期望元组/列表，得 {self:?}"),
        }
    }
}

/// 比较归一：整数按 32 位位型（emu 读数为无符号 dword，产品读数为 i32）。
pub fn norm(py: &Py) -> Py {
    match py {
        Py::Int(v) => Py::Int(v & 0xFFFF_FFFF),
        Py::Tuple(v) => Py::Tuple(v.iter().map(norm).collect()),
        Py::List(v) => Py::List(v.iter().map(norm).collect()),
        other => other.clone(),
    }
}

pub type Env = BTreeMap<String, Py>;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Int(i64),
    Float(f64),
    Str(String),
    FStr(String),
    Name(String),
    Op(String),
}

fn tokenize(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            if b[i..].starts_with(b"0x") || b[i..].starts_with(b"0X") {
                i += 2;
                while i < b.len() && b[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let hex = &src[start + 2..i];
                out.push(Tok::Int(i64::from_str_radix(hex, 16).unwrap()));
                continue;
            }
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if i + 1 < b.len()
                && (b[i] == b'e' || b[i] == b'E')
                && (b[i + 1].is_ascii_digit() || b[i + 1] == b'-')
            {
                i += 2;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text = &src[start..i];
            if text.contains('.') || text.contains('e') || text.contains('E') {
                out.push(Tok::Float(text.parse().unwrap()));
            } else {
                out.push(Tok::Int(text.parse().unwrap()));
            }
            continue;
        }
        if c == b'f' && i + 1 < b.len() && (b[i + 1] == b'"' || b[i + 1] == b'\'') {
            let (s, next) = read_quoted(src, i + 1);
            out.push(Tok::FStr(s));
            i = next;
            continue;
        }
        if c == b'"' || c == b'\'' {
            let (s, next) = read_quoted(src, i);
            out.push(Tok::Str(s));
            i = next;
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Name(src[start..i].to_string()));
            continue;
        }
        let two = src.get(i..i + 2).filter(|s| s.is_ascii());
        if let Some(t) = two {
            if matches!(t, "<<" | ">>" | "**" | "//" | "==" | "!=" | "<=" | ">=") {
                out.push(Tok::Op(t.to_string()));
                i += 2;
                continue;
            }
        }
        out.push(Tok::Op((c as char).to_string()));
        i += 1;
    }
    out
}

fn read_quoted(src: &str, open: usize) -> (String, usize) {
    let b = src.as_bytes();
    let quote = b[open];
    let mut out = String::new();
    let mut i = open + 1;
    while i < b.len() && b[i] != quote {
        if b[i] == b'\\' && i + 1 < b.len() {
            let e = b[i + 1];
            out.push(match e {
                b'n' => '\n',
                b't' => '\t',
                b'r' => '\r',
                b'\\' => '\\',
                b'\'' => '\'',
                b'"' => '"',
                other => other as char,
            });
            i += 2;
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
    (out, i + 1)
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
    env: &'a Env,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn eat_op(&mut self, op: &str) -> bool {
        if matches!(self.peek(), Some(Tok::Op(o)) if o == op) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect_op(&mut self, op: &str) {
        assert!(self.eat_op(op), "求值器：期望 {op:?}，得 {:?}", self.peek());
    }
    /// 逗号列表；返回 (各项, 是否带尾逗号)——`(x,)` 为单元组。
    fn top_list(&mut self) -> (Vec<Py>, bool) {
        let mut out = vec![self.expr()];
        let mut trailing = false;
        while self.eat_op(",") {
            let at_end = self.peek().is_none()
                || matches!(self.peek(), Some(Tok::Op(o)) if o == ")" || o == "]");
            if at_end {
                trailing = true;
                break;
            }
            out.push(self.expr());
        }
        (out, trailing)
    }
    fn expr(&mut self) -> Py {
        // 三元／or／and／not／比较（探针表达式未用，保守实现比较链）。
        let v = self.bitor();
        self.pos_cmp(v)
    }
    fn pos_cmp(&mut self, lhs: Py) -> Py {
        let op = match self.peek() {
            Some(Tok::Op(o)) if matches!(o.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=") => {
                let o = o.clone();
                self.pos += 1;
                o
            }
            _ => return lhs,
        };
        let rhs = self.bitor();
        let (a, b) = (lhs.as_i64(), rhs.as_i64());
        let r = match op.as_str() {
            "==" => a == b,
            "!=" => a != b,
            "<" => a < b,
            ">" => a > b,
            "<=" => a <= b,
            _ => a >= b,
        };
        Py::Int(r as i64)
    }
    fn bitor(&mut self) -> Py {
        let mut v = self.bitxor();
        while self.eat_op("|") {
            let r = self.bitxor();
            v = Py::Int(v.as_i64() | r.as_i64());
        }
        v
    }
    fn bitxor(&mut self) -> Py {
        let mut v = self.bitand();
        while self.eat_op("^") {
            let r = self.bitand();
            v = Py::Int(v.as_i64() ^ r.as_i64());
        }
        v
    }
    fn bitand(&mut self) -> Py {
        let mut v = self.shift();
        while self.eat_op("&") {
            let r = self.shift();
            v = Py::Int(v.as_i64() & r.as_i64());
        }
        v
    }
    fn shift(&mut self) -> Py {
        let mut v = self.arith();
        loop {
            if self.eat_op("<<") {
                let r = self.arith();
                v = Py::Int(v.as_i64() << r.as_i64());
            } else if self.eat_op(">>") {
                let r = self.arith();
                v = Py::Int(v.as_i64() >> r.as_i64());
            } else {
                return v;
            }
        }
    }
    fn arith(&mut self) -> Py {
        let mut v = self.term();
        loop {
            if self.eat_op("+") {
                v = add(v, self.term());
            } else if self.eat_op("-") {
                v = add(v, neg(self.term()));
            } else {
                return v;
            }
        }
    }
    fn term(&mut self) -> Py {
        let mut v = self.factor();
        loop {
            if self.eat_op("*") {
                v = mul(v, self.factor());
            } else if self.eat_op("/") {
                let r = self.factor();
                v = Py::Float(v.as_i64() as f64 / r.as_i64() as f64);
            } else if self.eat_op("%") {
                let r = self.factor();
                v = Py::Int(v.as_i64() % r.as_i64());
            } else {
                return v;
            }
        }
    }
    fn factor(&mut self) -> Py {
        if self.eat_op("-") {
            return neg(self.factor());
        }
        if self.eat_op("+") {
            return self.factor();
        }
        if self.eat_op("~") {
            return Py::Int(!self.factor().as_i64());
        }
        self.atom()
    }
    fn atom(&mut self) -> Py {
        let mut v = match self.peek().cloned() {
            Some(Tok::Int(n)) => {
                self.pos += 1;
                Py::Int(n)
            }
            Some(Tok::Float(f)) => {
                self.pos += 1;
                Py::Float(f)
            }
            Some(Tok::Str(s)) => {
                self.pos += 1;
                Py::Str(s)
            }
            Some(Tok::FStr(s)) => {
                self.pos += 1;
                Py::Str(fmt_fstring(&s, self.env))
            }
            Some(Tok::Name(n)) => {
                self.pos += 1;
                match n.as_str() {
                    "None" => Py::None,
                    "True" => Py::Int(1),
                    "False" => Py::Int(0),
                    _ => {
                        if self.eat_op("(") {
                            let args = self.call_args();
                            return call(&n, &args);
                        }
                        match self.env.get(&n) {
                            Some(v) => v.clone(),
                            // rig 的模拟机句柄（仅作 `write_cstr(m, …)` 首实参）。
                            None if n == "m" => Py::None,
                            None => panic!("求值器：未绑定名 {n:?}（环境须由驱动方供给）"),
                        }
                    }
                }
            }
            Some(Tok::Op(o)) if o == "(" => {
                self.pos += 1;
                if self.eat_op(")") {
                    Py::Tuple(Vec::new())
                } else {
                    let (items, trailing) = self.top_list();
                    self.expect_op(")");
                    if items.len() == 1 && !trailing {
                        items.into_iter().next().unwrap()
                    } else {
                        Py::Tuple(items)
                    }
                }
            }
            Some(Tok::Op(o)) if o == "[" => {
                self.pos += 1;
                let mut items = Vec::new();
                if !self.eat_op("]") {
                    items = self.top_list().0;
                    self.expect_op("]");
                }
                Py::List(items)
            }
            other => panic!("求值器：意外记号 {other:?}"),
        };
        // 下标／切片后缀。
        while self.eat_op("[") {
            let start = if matches!(self.peek(), Some(Tok::Op(o)) if o == ":") {
                None
            } else {
                Some(self.expr())
            };
            if self.eat_op(":") {
                let end = if matches!(self.peek(), Some(Tok::Op(o)) if o == "]") {
                    None
                } else {
                    Some(self.expr())
                };
                self.expect_op("]");
                let items = v.items();
                let s = start.as_ref().map(Py::as_i64).unwrap_or(0).max(0) as usize;
                let e = end
                    .as_ref()
                    .map(Py::as_i64)
                    .unwrap_or(items.len() as i64)
                    .max(0) as usize;
                let cut: Vec<Py> = items[s.min(items.len())..e.min(items.len())].to_vec();
                v = match v {
                    Py::Tuple(_) => Py::Tuple(cut),
                    _ => Py::List(cut),
                };
            } else {
                self.expect_op("]");
                let idx = start.unwrap().as_i64();
                v = v.items()[idx.max(0) as usize].clone();
            }
        }
        v
    }
    fn call_args(&mut self) -> Vec<Py> {
        if self.eat_op(")") {
            return Vec::new();
        }
        let args = self.top_list().0;
        self.expect_op(")");
        args
    }
}

fn add(a: Py, b: Py) -> Py {
    match (&a, &b) {
        (Py::Float(_), _) | (_, Py::Float(_)) => Py::Float(num(&a) + num(&b)),
        _ => Py::Int(a.as_i64() + b.as_i64()),
    }
}
fn mul(a: Py, b: Py) -> Py {
    match (&a, &b) {
        (Py::Float(_), _) | (_, Py::Float(_)) => Py::Float(num(&a) * num(&b)),
        _ => Py::Int(a.as_i64() * b.as_i64()),
    }
}
fn num(p: &Py) -> f64 {
    match p {
        Py::Float(f) => *f,
        other => other.as_i64() as f64,
    }
}
fn neg(a: Py) -> Py {
    match a {
        Py::Float(f) => Py::Float(-f),
        other => Py::Int(-other.as_i64()),
    }
}

/// 探针内建：`pack_argb`／`f2u`／`u2f`（探针文件顶部定义的同名函数）。
fn call(name: &str, args: &[Py]) -> Py {
    match name {
        "pack_argb" => {
            assert_eq!(args.len(), 4, "pack_argb 实参数");
            let (r, g, b, a) = (
                args[0].as_i64(),
                args[1].as_i64(),
                args[2].as_i64(),
                args[3].as_i64(),
            );
            Py::Int(((a & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF))
        }
        "f2u" => Py::Int(args[0].as_f32().to_bits() as i64),
        "u2f" => Py::Float(f32::from_bits(args[0].as_u32()) as f64),
        // rig 原语：`write_cstr(m, s)` 返回指向 s 的指针——被调体读到的即 s 本身。
        "write_cstr" => {
            assert_eq!(args.len(), 2, "write_cstr 两实参");
            assert!(matches!(args[1], Py::Str(_)), "write_cstr 内容须字符串");
            args[1].clone()
        }
        other => panic!("求值器：探针函数 {other:?} 未实现"),
    }
}

/// Python 表达式求值（环境=驱动方供给的名值表）。
pub fn eval(src: &str, env: &Env) -> Py {
    let toks = tokenize(src);
    let mut p = Parser {
        toks: &toks,
        pos: 0,
        env,
    };
    let v = p.expr();
    assert!(p.peek().is_none(), "求值器：尾部残余记号 {:?}", p.peek());
    v
}

/// f-string 格式化（`{name}` 占位——整数值十进制、字符串原样）。
pub fn fmt_fstring(src: &str, env: &Env) -> String {
    let b = src.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'{' {
            let end = src[i..].find('}').unwrap() + i;
            let name = &src[i + 1..end];
            match env.get(name) {
                Some(Py::Str(s)) => out.push_str(s),
                Some(v) => out.push_str(&v.as_i64().to_string()),
                None => panic!("f-string：未绑定名 {name:?}"),
            }
            i = end + 1;
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
    out
}

// ===== 文本扫描小工具 =====

/// 从 `open`（左括号下标）起找配对右括号下标（识字符串与嵌套）。
pub fn balanced(text: &str, open: usize) -> usize {
    let b = text.as_bytes();
    let mut depth = 0i32;
    let mut i = open;
    while i < b.len() {
        let c = b[i];
        if c == b'"' || c == b'\'' {
            i = read_quoted(text, i).1;
            continue;
        }
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
        i += 1;
    }
    panic!("括号不配对 @{open}")
}

/// 顶层逗号切分（识字符串与嵌套）。
pub fn split_top(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut depth = 0i32;
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c == b'"'
            || c == b'\''
            || (c == b'f' && i + 1 < b.len() && (b[i + 1] == b'"' || b[i + 1] == b'\''))
        {
            let q = if c == b'f' { i + 1 } else { i };
            i = read_quoted(text, q).1;
            continue;
        }
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                parts.push(text[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if !text[start..].trim().is_empty() {
        parts.push(text[start..].trim().to_string());
    }
    parts
}

/// `needle` 之后首个整数（十进制或 `0x` 十六进制）。
pub fn num_after(text: &str, needle: &str) -> i64 {
    num_at(text, text.find(needle), needle)
}

/// `needle` **末次**出现之后的整数（同段多窗 rig 复用同一写法时取本段的那一处）。
pub fn num_after_last(text: &str, needle: &str) -> i64 {
    num_at(text, text.rfind(needle), needle)
}

fn num_at(text: &str, at: Option<usize>, needle: &str) -> i64 {
    let at = at.unwrap_or_else(|| panic!("探针原文缺片段 {needle:?}"));
    let rest = &text[at + needle.len()..];
    let rest = rest.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    let tok = rest[..end].replace('_', "");
    if let Some(h) = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).unwrap()
    } else {
        tok.parse()
            .unwrap_or_else(|e| panic!("探针原文 {needle:?} 之后非整数 {tok:?}：{e}"))
    }
}

/// `needle` 之后首个带引号字符串。
pub fn str_after(text: &str, needle: &str) -> String {
    let at = text
        .find(needle)
        .unwrap_or_else(|| panic!("探针原文缺片段 {needle:?}"));
    let rest = &text[at + needle.len()..];
    let q = rest.find(['"', '\'']).unwrap();
    read_quoted(rest, q).0
}

/// 源文本行号（1 基）。
pub fn line_of(text: &str, pat: &str) -> usize {
    let at = text
        .find(pat)
        .unwrap_or_else(|| panic!("探针原文缺片段 {pat:?}"));
    text[..at].matches('\n').count() + 1
}
