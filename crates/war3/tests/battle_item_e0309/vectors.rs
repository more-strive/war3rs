//! E-0309 验收向量的机械解析（探针 Python 字面量表＝输入＋期望；摘要文本行＝期望）。
//!
//! 零手抄：测试只消费本模块产出的结构，两源期望互拍后才对产品断言。
//! 两档 sha256 钉值＝E-0309 增补一登记值（摘要）与本窗开工实测值（探针源）。
#![allow(dead_code)]

use std::collections::BTreeMap;

pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
pub const EMU_SUMMARY_REL: &str = "evidence/summaries/e0309-item-emu.txt";
pub const EMU_PROBE_REL: &str = "evidence/parsers/probe_e0309_item_emu.py";
pub const STATIC_SUMMARY_REL: &str = "evidence/summaries/e0309-item-static.txt";
/// static 探针源（样本行输出标签→SLK 列名映射所在）。
pub const STATIC_PROBE_REL: &str = "evidence/parsers/probe_e0309_item_static.py";
/// 本窗开工实测（2026-12-02）：static 探针源档 sha256。
pub const STATIC_PROBE_SHA256: &str =
    "c1e12f7ffafdbbb2b3989952c0d1462fc473c6212ce1f357b509287d8806aaa7";
/// E-0309 增补一登记：`e0309-item-emu.txt` 双跑 sha256。
pub const EMU_SUMMARY_SHA256: &str =
    "1505d86906de720e5cf11c91cabae015ed3d2949199f19dcbda8c3ee26d2d051";
/// E-0309 增补一登记：`e0309-item-static.txt` 双跑 sha256。
pub const STATIC_SUMMARY_SHA256: &str =
    "486d349eefdc52f35b68592afea83adfd5cca14b88498507304700b9a99d7413";
/// 本窗开工实测（2026-12-02）：探针源档 sha256（向量输入表所在）。
pub const EMU_PROBE_SHA256: &str =
    "e6c8360346f1f79004dd18038ae5e0e366213c529cd4fec091bbe5a477e6291b";
/// MPQ 覆盖序（E-0130：War3Patch > War3xLocal > War3x > war3）。
pub const MPQ_CHAIN: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

// ===== Python 字面量（探针向量表的子集文法） =====

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Str(String),
    Int(i64),
    Float(f32),
    Name(String),
}

fn lex(src: &str) -> Vec<Tok> {
    let b = src.as_bytes();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'(' {
            out.push(Tok::LParen);
            i += 1;
        } else if c == b')' {
            out.push(Tok::RParen);
            i += 1;
        } else if c == b'[' {
            out.push(Tok::LBracket);
            i += 1;
        } else if c == b']' {
            out.push(Tok::RBracket);
            i += 1;
        } else if c == b',' {
            out.push(Tok::Comma);
            i += 1;
        } else if c == b'"' {
            let start = i + 1;
            let mut j = start;
            while j < b.len() && b[j] != b'"' {
                j += 1;
            }
            out.push(Tok::Str(src[start..j].to_string()));
            i = j + 1;
        } else if c == b'-' && b.get(i + 1).is_some_and(|n| n.is_ascii_digit()) {
            i += 1;
            let (tok, next) = lex_number(b, i, true);
            out.push(tok);
            i = next;
        } else if c.is_ascii_digit() {
            let (tok, next) = lex_number(b, i, false);
            out.push(tok);
            i = next;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Name(src[start..i].to_string()));
        } else {
            i += 1;
        }
    }
    out
}

/// 数字词：`0x..` 十六进制；含小数点为 f32；否则 i64。`neg`＝前置一元负。
fn lex_number(b: &[u8], i: usize, neg: bool) -> (Tok, usize) {
    let start = i;
    let mut j = i;
    if b[j] == b'0' && b.get(j + 1) == Some(&b'x') {
        j += 2;
        while j < b.len() && b[j].is_ascii_hexdigit() {
            j += 1;
        }
        let v = i64::from_str_radix(&String::from_utf8_lossy(&b[start + 2..j]), 16)
            .expect("探针十六进制字面量");
        return (Tok::Int(if neg { -v } else { v }), j);
    }
    let mut is_float = false;
    while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
        if b[j] == b'.' {
            if !b.get(j + 1).is_some_and(|n| n.is_ascii_digit()) {
                break;
            }
            is_float = true;
        }
        j += 1;
    }
    let text = String::from_utf8_lossy(&b[start..j]).into_owned();
    if is_float {
        let v: f32 = text.parse().expect("探针浮点字面量");
        (Tok::Float(if neg { -v } else { v }), j)
    } else {
        let v: i64 = text.parse().expect("探针整数字面量");
        (Tok::Int(if neg { -v } else { v }), j)
    }
}

/// Python 值（向量表元素）。
#[derive(Debug, Clone, PartialEq)]
pub enum PyVal {
    None,
    Int(i64),
    Float(f32),
    Str(String),
    Name(String),
    /// `fcc("ckng")`＝大端 ASCII fourCC。
    Fourcc(u32),
    /// `f2u(4.0)`＝f32 位型。
    Bits(u32),
    Tuple(Vec<PyVal>),
    List(Vec<PyVal>),
}

impl PyVal {
    pub fn int(&self) -> i64 {
        match self {
            PyVal::Int(v) => *v,
            other => panic!("期望整数，得 {other:?}"),
        }
    }
    pub fn f32(&self) -> f32 {
        match self {
            PyVal::Float(v) => *v,
            PyVal::Int(v) => *v as f32,
            other => panic!("期望浮点，得 {other:?}"),
        }
    }
    pub fn bits(&self) -> u32 {
        match self {
            PyVal::Bits(v) => *v,
            PyVal::Int(v) => *v as u32,
            PyVal::Float(v) => v.to_bits(),
            other => panic!("期望位型，得 {other:?}"),
        }
    }
    pub fn fourcc(&self) -> u32 {
        match self {
            PyVal::Fourcc(v) => *v,
            other => panic!("期望 fourCC，得 {other:?}"),
        }
    }
    /// 空指针形（`None` 或 `0`）——探针里 `inv_ptr=0` 表示无库存指针。
    pub fn is_null(&self) -> bool {
        matches!(self, PyVal::None) || matches!(self, PyVal::Int(0))
    }
    pub fn tuple(&self) -> &[PyVal] {
        match self {
            PyVal::Tuple(v) => v,
            other => panic!("期望元组，得 {other:?}"),
        }
    }
}

struct P {
    t: Vec<Tok>,
    i: usize,
}

impl P {
    fn expr(&mut self) -> PyVal {
        match self.t.get(self.i).cloned() {
            Some(Tok::LParen) => {
                self.i += 1;
                let items = self.seq(Tok::RParen);
                self.i += 1; // RParen
                PyVal::Tuple(items)
            }
            Some(Tok::LBracket) => {
                self.i += 1;
                let items = self.seq(Tok::RBracket);
                self.i += 1; // RBracket
                PyVal::List(items)
            }
            Some(Tok::Str(s)) => {
                self.i += 1;
                PyVal::Str(s)
            }
            Some(Tok::Int(v)) => {
                self.i += 1;
                PyVal::Int(v)
            }
            Some(Tok::Float(v)) => {
                self.i += 1;
                PyVal::Float(v)
            }
            Some(Tok::Name(n)) => {
                self.i += 1;
                if matches!(self.t.get(self.i), Some(Tok::LParen)) {
                    self.i += 1;
                    let args = self.seq(Tok::RParen);
                    self.i += 1; // RParen
                    match n.as_str() {
                        "fcc" => PyVal::Fourcc(fourcc_of(&args[0])),
                        "f2u" => PyVal::Bits(args[0].f32().to_bits()),
                        other => panic!("探针向量出现未支持调用 {other}(…)"),
                    }
                } else if n == "None" {
                    PyVal::None
                } else {
                    PyVal::Name(n)
                }
            }
            other => panic!("向量文法意外 token {other:?}"),
        }
    }

    /// 读到 `end`（不含）为止的顶层元素表（逗号分隔，容忍尾逗号）。
    fn seq(&mut self, end: Tok) -> Vec<PyVal> {
        let mut out = Vec::new();
        loop {
            match self.t.get(self.i) {
                Some(t) if *t == end => return out,
                Some(Tok::Comma) => self.i += 1,
                Some(_) => out.push(self.expr()),
                None => panic!("向量表截断（缺 {end:?}）"),
            }
        }
    }
}

fn fourcc_of(v: &PyVal) -> u32 {
    let PyVal::Str(s) = v else {
        panic!("fcc() 实参须为串：{v:?}")
    };
    let b = s.as_bytes();
    assert_eq!(b.len(), 4, "fourCC 须 4 字节：{s}");
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

/// 探针源内 `needle` 之后首个 `[` 起的列表字面量。
fn list_after(src: &str, needle: &str) -> Vec<PyVal> {
    let Some(head) = src.find(needle) else {
        panic!("探针缺少向量表头：{needle}");
    };
    let Some(rel) = src[head..].find('[') else {
        panic!("向量表头后无列表：{needle}");
    };
    let start = head + rel;
    let mut p = P {
        t: lex(&src[start..]),
        i: 0,
    };
    match p.expr() {
        PyVal::List(items) => items,
        other => panic!("向量表非列表：{needle} → {other:?}"),
    }
}

/// 表达式文本 → 值（第 6 节的 `5` / `f2u(5.0)` / `0x80`）。
fn eval_expr(text: &str) -> PyVal {
    let mut p = P { t: lex(text), i: 0 };
    p.expr()
}

/// 顶层逗号切分（跟踪括号深度）。
fn split_top_level(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in s.chars() {
        match ch {
            '(' | '[' => {
                depth += 1;
                cur.push(ch);
            }
            ')' | ']' => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => out.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// `BUF1 + 0xNN` 形文本里的缓冲偏移。
fn buf_offset(text: &str) -> Option<u32> {
    const KEY: &str = "BUF1 + 0x";
    let idx = text.find(KEY)?;
    let hex: String = text[idx + KEY.len()..]
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    u32::from_str_radix(&hex, 16).ok()
}

// ===== 探针向量（输入＋期望） =====

/// §3 `Unit_HasInventory` 五态行。
#[derive(Debug, Clone, PartialEq)]
pub struct HasInvRow {
    pub label: String,
    pub flags: u32,
    /// 探针 `inv_ptr`：`AINV`＝非空指针，`0`＝空。
    pub inv_non_null: bool,
    /// 探针 `v268`：`vt+0x268(0)` 桩的返回值。
    pub vt268: i64,
    pub exp: u32,
}

/// §5 `Unit_CanAddItem` 六路行。
#[derive(Debug, Clone, PartialEq)]
pub struct CanAddRow {
    pub label: String,
    pub uflags: u32,
    pub inv_non_null: bool,
    pub skip: u32,
    pub pwr: u32,
    pub strict: u32,
    pub c8a0: i64,
    pub cpwr: i64,
    pub full: i64,
    pub exp: u32,
}

/// §8 `CItem_ConsumeCharge` 四态行。
#[derive(Debug, Clone, PartialEq)]
pub struct ConsumeRow {
    pub label: String,
    pub flg: u32,
    pub chg0: i32,
    pub exp_chg: i64,
    pub exp_ev: i64,
    pub exp_des: i64,
}

/// 探针全部向量表（Python 字面量机械读出）。
pub struct Vectors {
    /// 探针源全文（第 6 节语句序扫描用）。
    pub probe_source: String,
    /// §1：(`None`＝空指针) → 期望枚举。
    pub item_class: Vec<(Option<String>, i64)>,
    /// §2：(输入充能, 期望 charges, 期望 bit12)。
    pub set_charges: Vec<(i64, i64, i64)>,
    pub has_inventory: Vec<HasInvRow>,
    /// §4：(level_slots, cap, 期望)。
    pub get_size: Vec<(i64, i64, i64)>,
    pub can_add: Vec<CanAddRow>,
    /// §7：(fourCC, 权重)——第三项为同键覆写。
    pub pool_add: Vec<(u32, f32)>,
    pub consume: Vec<ConsumeRow>,
    /// §9：(阈值 r, 期望 fourCC)。
    pub pick: Vec<(f32, u32)>,
    /// §9：`RemoveItemType` 实参 fourCC。
    pub remove_id: u32,
}

impl Vectors {
    pub fn parse(src: &str) -> Self {
        let item_class = list_after(src, "class_cases = [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                let input = match &t[0] {
                    PyVal::None => None,
                    PyVal::Str(s) => Some(s.clone()),
                    other => panic!("class_cases 首项形未支持：{other:?}"),
                };
                (input, t[1].int())
            })
            .collect();
        let set_charges = list_after(src, "for chg_in, exp_chg, exp_bit12 in [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                (t[0].int(), t[1].int(), t[2].int())
            })
            .collect();
        let has_inventory = list_after(src, "for label, flags, inv_ptr, v268, exp in [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                HasInvRow {
                    label: t[0].str().to_string(),
                    flags: t[1].int() as u32,
                    inv_non_null: !t[2].is_null(),
                    vt268: t[3].int(),
                    exp: t[4].int() as u32,
                }
            })
            .collect();
        let get_size = list_after(src, "for lv_s, cap, exp in [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                (t[0].int(), t[1].int(), t[2].int())
            })
            .collect();
        let can_add = list_after(
            src,
            "for label, uflags, inv_p, f1, pwr, strict, c8a0, cpwr, full, exp in [",
        )
        .into_iter()
        .map(|v| {
            let t = v.tuple();
            CanAddRow {
                label: t[0].str().to_string(),
                uflags: t[1].int() as u32,
                inv_non_null: !t[2].is_null(),
                skip: t[3].int() as u32,
                pwr: t[4].int() as u32,
                strict: t[5].int() as u32,
                c8a0: t[6].int(),
                cpwr: t[7].int(),
                full: t[8].int(),
                exp: t[9].int() as u32,
            }
        })
        .collect();
        let pool_add = list_after(src, "for iid_s, w in [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                (fourcc_of(&t[0]), t[1].f32())
            })
            .collect();
        let consume = list_after(src, "for label, flg, chg0, exp_chg, exp_ev, exp_des in [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                ConsumeRow {
                    label: t[0].str().to_string(),
                    flg: t[1].int() as u32,
                    chg0: t[2].int() as i32,
                    exp_chg: t[3].int(),
                    exp_ev: t[4].int(),
                    exp_des: t[5].int(),
                }
            })
            .collect();
        let pick = list_after(src, "for r_in, exp_id in [")
            .into_iter()
            .map(|v| {
                let t = v.tuple();
                (t[0].f32(), t[1].fourcc())
            })
            .collect();
        const REMOVE_CALL: &str = "m.call(0x6F226C60, (fcc(\"";
        let remove_id = {
            let Some(p) = src.find(REMOVE_CALL) else {
                panic!("探针缺 RemoveItemType 调用");
            };
            let rest = &src[p + REMOVE_CALL.len()..];
            let name: String = rest.chars().take_while(|c| *c != '"').collect();
            fourcc_of(&PyVal::Str(name))
        };
        Vectors {
            probe_source: src.to_string(),
            item_class,
            set_charges,
            has_inventory,
            get_size,
            can_add,
            pool_add,
            consume,
            pick,
            remove_id,
        }
    }
}

impl PyVal {
    fn str(&self) -> &str {
        match self {
            PyVal::Str(s) => s,
            other => panic!("期望串，得 {other:?}"),
        }
    }
}

// ===== 第 6 节语句序（`m.w32`/`m.call`/`chk`） =====

/// 一条 `chk(name, buf+off, exp)`。
#[derive(Debug, Clone, PartialEq)]
pub struct BonusChk {
    pub name: String,
    pub buf_off: u32,
    pub exp_bits: u32,
}

/// 一次真字节体调用：体地址＋调用时 `ABIL` 内已写入的数值字（位型）＋其后 chk 序。
#[derive(Debug, Clone, PartialEq)]
pub struct BonusCall {
    pub va: u32,
    /// (ABIL 偏移, 值位型)——只收数值与 `f2u(..)` 写入（标识符实参如 `UNIT` 跳过）。
    pub abil_writes: BTreeMap<u32, u32>,
    pub chks: Vec<BonusChk>,
}

/// 扫描探针第 6 节（`# 6. Q4: CAbilityAttributeBonus` … `# 7. Q5:` 之前）。
pub fn bonus_section(src: &str) -> Vec<BonusCall> {
    const BEGIN: &str = "6. Q4: CAbilityAttributeBonus";
    const END: &str = "7. Q5: ItemPool_Add";
    let Some(b) = src.find(BEGIN) else {
        panic!("探针缺第 6 节")
    };
    let e = src.find(END).unwrap_or(src.len());
    let body = &src[b..e];
    let mut mem: BTreeMap<u32, u32> = BTreeMap::new();
    let mut vars: BTreeMap<String, u32> = BTreeMap::new();
    let mut calls: Vec<BonusCall> = Vec::new();
    for raw in body.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let Some(inner) = line.strip_prefix("m.w32(ABIL + ") else {
            // 其余三类语句在下方分别匹配。
            if let Some(rest) = line.strip_prefix("m.call(0x") {
                if !line.contains("ecx=ABIL") {
                    continue;
                }
                let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                calls.push(BonusCall {
                    va: u32::from_str_radix(&hex, 16).expect("体地址"),
                    abil_writes: mem.clone(),
                    chks: Vec::new(),
                });
                continue;
            }
            if let Some(eq) = line.find(" = m.r32(BUF1 + ") {
                let names = split_top_level(&line[..eq]);
                let exprs = split_top_level(&line[eq + 3..]);
                assert_eq!(names.len(), exprs.len(), "第 6 节读回赋值形：{line}");
                for (n, x) in names.iter().zip(exprs.iter()) {
                    vars.insert(n.clone(), buf_offset(x).expect("BUF1 偏移"));
                }
                continue;
            }
            if let Some(args) = line.strip_prefix("chk(") {
                let args = args.strip_suffix(')').expect("chk(...) 收尾");
                let parts = split_top_level(args);
                assert_eq!(parts.len(), 3, "chk 三参形：{line}");
                let name = eval_expr(&parts[0]).str().to_string();
                let buf_off = buf_offset(&parts[1])
                    .or_else(|| vars.get(parts[1].trim()).copied())
                    .unwrap_or_else(|| panic!("chk 第二参不可解析：{}", parts[1]));
                let exp_bits = eval_expr(&parts[2]).bits();
                calls
                    .last_mut()
                    .expect("chk 先于体调用")
                    .chks
                    .push(BonusChk {
                        name,
                        buf_off,
                        exp_bits,
                    });
            }
            continue;
        };
        let parts = split_top_level(inner.strip_suffix(')').expect("m.w32(...) 收尾"));
        assert_eq!(parts.len(), 2, "m.w32 两参形：{line}");
        let off =
            u32::from_str_radix(parts[0].trim().trim_start_matches("0x"), 16).expect("ABIL 偏移");
        let val = eval_expr(&parts[1]);
        match val {
            PyVal::Name(_) => {}
            v => {
                mem.insert(off, v.bits());
            }
        }
    }
    calls
}

// ===== 摘要文本解析 =====

/// 节（标题行 `## ` 起；含其后的非空行）。
fn sections(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        if let Some(title) = line.strip_prefix("## ") {
            out.push((title.trim().to_string(), Vec::new()));
        } else if !line.trim().is_empty() {
            if let Some(last) = out.last_mut() {
                last.1.push(line.trim().to_string());
            }
        }
    }
    out
}

fn section<'a>(secs: &'a [(String, Vec<String>)], prefix: &str) -> &'a [String] {
    secs.iter()
        .find(|(t, _)| t.starts_with(prefix))
        .map(|(_, l)| l.as_slice())
        .unwrap_or_else(|| panic!("摘要缺节 {prefix:?}"))
}

/// 读一个数（`0x..`/负/小数），返回 (文本, 余下)。
fn take_num(s: &str) -> (String, &str) {
    let s = s.trim_start();
    let b = s.as_bytes();
    let mut j = 0usize;
    if b.first() == Some(&b'-') {
        j = 1;
    }
    if b.get(j) == Some(&b'0') && b.get(j + 1) == Some(&b'x') {
        j += 2;
        while j < b.len() && b[j].is_ascii_hexdigit() {
            j += 1;
        }
    } else {
        while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
            j += 1;
        }
    }
    (s[..j].to_string(), &s[j..])
}

fn num_i64(s: &str) -> i64 {
    if let Some(h) = s.strip_prefix("0x") {
        i64::from_str_radix(h, 16).unwrap_or_else(|e| panic!("十六进制解析失败 {s:?}：{e:?}"))
    } else {
        s.parse()
            .unwrap_or_else(|e| panic!("十进制解析失败 {s:?}：{e:?}"))
    }
}

fn num_f32(s: &str) -> f32 {
    s.parse()
        .unwrap_or_else(|e| panic!("小数解析失败 {s:?}：{e:?}"))
}

/// 数值文本 → u32 位型（含小数点＝f32 位型；否则整数位型）。
fn num_bits(s: &str) -> u32 {
    if s.contains('.') {
        num_f32(s).to_bits()
    } else {
        num_i64(s) as u32
    }
}

/// `label -> got (exp exp)` 行；返回 (label, exp) 并断言摘要自洽（got==exp）。
fn exp_row(line: &str) -> (String, u32) {
    const ARROW: &str = "-> ";
    const OPEN: &str = "(exp ";
    let a = line.find(ARROW).unwrap_or_else(|| panic!("缺 -> ：{line}"));
    let rest = &line[a + ARROW.len()..];
    let o = rest
        .find(OPEN)
        .unwrap_or_else(|| panic!("缺 (exp ：{line}"));
    let (got, _) = take_num(rest[..o].trim());
    let (exp, _) = take_num(&rest[o + OPEN.len()..]);
    assert_eq!(num_bits(&got), num_bits(&exp), "摘要自洽：{line}");
    (line[..a].trim().to_string(), num_bits(&exp))
}

/// `(\+0xNN)=VALUE`（可 `(\+0xNN/\+0xMM)=VALUE` 共享值）全量扫描。
fn bonus_pairs(line: &str) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(p) = rest.find("(+0x") {
        let after = &rest[p + 4..];
        let hex: String = after
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        let offs = vec![u32::from_str_radix(&hex, 16).expect("buf 偏移")];
        let tail = &after[hex.len()..];
        // 形 2：`(+0x1c/+0x20)=V`。
        let (offs, tail) = match tail.strip_prefix("/+0x") {
            Some(t2) => {
                let hex2: String = t2.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                let second = u32::from_str_radix(&hex2, 16).expect("buf 偏移 2");
                (vec![offs[0], second], &t2[hex2.len()..])
            }
            None => (offs, tail),
        };
        let tail = tail
            .strip_prefix(")=")
            .unwrap_or_else(|| panic!("加成行形：{line}"));
        let (num, next) = take_num(tail);
        let bits = num_bits(&num);
        out.extend(offs.into_iter().map(|o| (o, bits)));
        rest = next;
    }
    out
}

/// `k=v k2=v2 …` 键值对（空白切分；`k(...)=v` 取名到 '('）。
fn kv_pairs(s: &str) -> Vec<(String, String)> {
    split_ws(s)
        .into_iter()
        .filter_map(|tok| {
            let eq = tok.find('=')?;
            let mut key = tok[..eq].to_string();
            if let Some(p) = key.find('(') {
                key.truncate(p);
            }
            Some((key, tok[eq + 1..].trim_end_matches(',').to_string()))
        })
        .collect()
}

/// 空白切分（括号内不切）。
fn split_ws(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    for ch in s.chars() {
        match ch {
            '(' | '[' => {
                depth += 1;
                cur.push(ch);
            }
            ')' | ']' => {
                depth -= 1;
                cur.push(ch);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

// ===== emu 摘要（期望值，逐节） =====

/// §7 `ItemPool_Add` 结果行。
pub struct PoolAddTxt {
    pub count: u32,
    pub slot0_id: u32,
    pub slot0_w: u32,
    pub slot1_id: u32,
    pub slot1_w: u32,
}

/// `e0309-item-emu.txt` 全部结果行（期望值）。
pub struct EmuSummary {
    /// `自检结果: N/N PASS`。
    pub self_check: (u32, u32),
    /// §1：(类名或 `None`, 期望枚举)。
    pub item_class: Vec<(Option<String>, i64)>,
    /// §2：(输入充能, 期望 charges, 期望 bit12)。
    pub set_charges: Vec<(i64, i64, i64)>,
    /// §3：(label, 期望)。
    pub has_inventory: Vec<(String, u32)>,
    /// §4：(level_slots, cap, 期望)。
    pub get_size: Vec<(i64, i64, u32)>,
    /// §5：(label, 期望码)。
    pub can_add: Vec<(String, u32)>,
    /// §6：(buf 偏移, 期望位型, 标签)——与探针 chk 序同序。
    pub bonus: Vec<(u32, u32, String)>,
    pub pool_add: PoolAddTxt,
    /// §8：(label, chg, ev, des)。
    pub consume: Vec<(String, i64, i64, i64)>,
    /// §9：(阈值 r 位型, 期望 fourCC)。
    pub pick: Vec<(u32, u32)>,
    /// §9：移除后 (count, slot0 id)。
    pub after_remove: (u32, u32),
}

fn label_of_token(tok: &str) -> String {
    match tok.find('(') {
        Some(p) => tok[..p].to_string(),
        None => tok.to_string(),
    }
}

/// 解析 `e0309-item-emu.txt`。
pub fn emu_summary_sections(text: &str) -> EmuSummary {
    let secs = sections(text);
    let item_class = section(&secs, "1.")
        .iter()
        .map(|l| {
            let (label, exp) = exp_row(l);
            let label = if label == "None" {
                None
            } else {
                Some(label.trim_matches('\'').to_string())
            };
            (label, exp as i64)
        })
        .collect();
    let set_charges = section(&secs, "2.")
        .iter()
        .map(|l| {
            let (left, right) = l.split_once("-> ").unwrap();
            let (_, after_in) = left.split_once("in=").unwrap();
            let (inp, _) = take_num(after_in);
            let (_, after_ch) = right.split_once("charges=").unwrap();
            let (chg, rest) = take_num(after_ch);
            let (_, after_bit) = rest.split_once(")=").unwrap();
            let (bit, _) = take_num(after_bit);
            (num_i64(&inp), num_i64(&chg), num_i64(&bit))
        })
        .collect();
    let has_inventory = section(&secs, "3.").iter().map(|l| exp_row(l)).collect();
    let get_size = section(&secs, "4.")
        .iter()
        .map(|l| {
            let (label, exp) = exp_row(l);
            let kv = kv_pairs(&label);
            (num_i64(&kv[0].1), num_i64(&kv[1].1), exp)
        })
        .collect();
    let can_add = section(&secs, "5.").iter().map(|l| exp_row(l)).collect();
    let mut bonus = Vec::new();
    for l in section(&secs, "6.") {
        for tok in split_ws(l) {
            for (off, bits) in bonus_pairs(&tok) {
                bonus.push((off, bits, label_of_token(&tok)));
            }
        }
    }
    let pool_line = &section(&secs, "7.")[0];
    let pool_kv = kv_pairs(pool_line);
    let get_kv = |k: &str| {
        pool_kv
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.clone())
            .unwrap()
    };
    let slot = |v: &str| -> (u32, u32) {
        let inner = v.trim().trim_start_matches('(').trim_end_matches(')');
        let parts = split_top_level(inner);
        (num_bits(&parts[0]), num_bits(&parts[1]))
    };
    let (slot0_id, slot0_w) = slot(&get_kv("slot0"));
    let (slot1_id, slot1_w) = slot(&get_kv("slot1"));
    let pool_add = PoolAddTxt {
        count: num_bits(&get_kv("count")),
        slot0_id,
        slot0_w,
        slot1_id,
        slot1_w,
    };
    let consume = section(&secs, "8.")
        .iter()
        .map(|l| {
            let (label, right) = l.split_once("-> ").unwrap();
            let kv = kv_pairs(right);
            (
                label.trim().to_string(),
                num_i64(&kv[0].1),
                num_i64(&kv[1].1),
                num_i64(&kv[2].1),
            )
        })
        .collect();
    let sec9 = section(&secs, "9.");
    let pick = sec9
        .iter()
        .take_while(|l| l.starts_with("pick("))
        .map(|l| {
            let (label, exp) = exp_row(l);
            let (_, after_r) = label.split_once("pick(r=").unwrap();
            let (r, _) = take_num(after_r);
            (num_bits(&r), exp)
        })
        .collect();
    let after_remove = {
        let line = sec9
            .iter()
            .find(|l| l.starts_with("after Remove"))
            .expect("移除行");
        let (_, right) = line.split_once(": ").unwrap();
        let kv = kv_pairs(right);
        (num_bits(&kv[0].1), num_bits(&kv[1].1))
    };
    let self_check = secs
        .iter()
        .find(|(t, _)| t.starts_with("自检结果"))
        .map(|(t, _)| {
            let (a, b) = t
                .split_once("自检结果: ")
                .unwrap()
                .1
                .split_once(" PASS")
                .unwrap()
                .0
                .split_once('/')
                .unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .expect("自检结果行");
    EmuSummary {
        self_check,
        item_class,
        set_charges,
        has_inventory,
        get_size,
        can_add,
        bonus,
        pool_add,
        consume,
        pick,
        after_remove,
    }
}

// ===== static 摘要（类名串表／跳表／ItemData.slk 真档钉值） =====

/// §5 `Units\ItemData.slk` 行钉值。
pub struct ItemDataTxt {
    pub src: String,
    pub size: usize,
    pub sha256: String,
    pub rows: usize,
    pub cols: usize,
    pub column_names: Vec<String>,
    /// `sample[ckng]: class=Artifact Level=8 gold=1000 …` → (itemID, (输出标签, 值))。
    pub samples: Vec<(String, Vec<(String, String)>)>,
    /// 样本行输出标签→SLK 列名（static 探针 `标签={r.get('列名')}` 对机械提取；
    /// 如 `gold`→`goldcost`）。
    pub sample_columns: BTreeMap<String, String>,
}

/// 从 static 探针源提取 `标签={r.get('列名')}` 对。
fn sample_label_columns(probe_src: &str) -> BTreeMap<String, String> {
    const KEY: &str = "{r.get('";
    let b = probe_src.as_bytes();
    let mut out = BTreeMap::new();
    let mut from = 0usize;
    while let Some(rel) = probe_src[from..].find(KEY) {
        let p = from + rel;
        from = p + KEY.len();
        // 向后读列名到 '\''。
        let end = b[from..]
            .iter()
            .position(|&c| c == b'\'')
            .map(|o| from + o)
            .unwrap_or(b.len());
        let col = probe_src[from..end].to_string();
        // 向前回溯标签：p-1 须为 '='，标签=其前的标识符。
        let mut s = p;
        if s == 0 || b[s - 1] != b'=' {
            continue;
        }
        s -= 1;
        let mut start = s;
        while start > 0 && (b[start - 1].is_ascii_alphanumeric() || b[start - 1] == b'_') {
            start -= 1;
        }
        if start < s {
            out.insert(probe_src[start..s].to_string(), col);
        }
        from = end;
    }
    out
}

/// `e0309-item-static.txt` 的被消费行。
pub struct StaticSummary {
    /// §1：CItem vtable 槽 (槽名, 体地址)。
    pub citem_vt_slots: Vec<(String, u32)>,
    /// §2：`[idx] 0xVA = 'name'` → (枚举, 类名串)。
    pub item_class_strings: Vec<(u32, String)>,
    /// §3：`0xKEY -> case N (0xTARGET)` → (事件键, case, 目标体)。
    pub manip_routes: Vec<(u32, u8, u32)>,
    /// §1：`CItem: vt=0x…` 三行 → (类名, vtable)。
    pub vtables: Vec<(String, u32)>,
    pub item_data: ItemDataTxt,
}

/// 解析 `e0309-item-static.txt`（`probe_static_src`＝static 探针源，供样本行
/// 标签→列名映射）。
pub fn static_summary_sections(text: &str, probe_static_src: &str) -> StaticSummary {
    let secs = sections(text);
    let citem_vt_slots = section(&secs, "1.")
        .iter()
        .filter_map(|l| {
            let (name, va) = l.split_once(" = ")?;
            Some((name.trim().to_string(), num_bits(va.trim())))
        })
        .collect();
    let item_class_strings = section(&secs, "2.")
        .iter()
        .filter_map(|l| {
            let open = l.find('[')?;
            let close = l.find(']')?;
            let idx = num_bits(l[open + 1..close].trim());
            let (_va, name) = l[close + 1..].trim().split_once(" = ")?;
            Some((idx, name.trim().trim_matches('\'').to_string()))
        })
        .collect();
    let manip_routes = section(&secs, "3.")
        .iter()
        .filter_map(|l| {
            // `0x80230 -> case 0 (0x6f1e3303)`
            let (key, rest) = l.split_once(" -> case ")?;
            let (case, target) = rest.split_once(" (")?;
            Some((
                num_bits(key.trim()),
                case.trim().parse().ok()?,
                num_bits(target.trim_end_matches(')').trim()),
            ))
        })
        .collect();
    let sec5 = section(&secs, "5.");
    let head = sec5
        .iter()
        .find(|l| l.starts_with("Units\\ItemData.slk:"))
        .expect("ItemData.slk 钉值行");
    let (_, kv) = head.split_once(": ").unwrap();
    let kv = kv_pairs(kv);
    let get = |k: &str| {
        kv.iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.clone())
            .unwrap()
    };
    let rows_line = sec5
        .iter()
        .find(|l| l.starts_with("rows="))
        .expect("rows/cols 行");
    let (rows_part, cols_part) = rows_line.split_once(" cols").unwrap();
    let (cols_n, cols_list) = cols_part.trim_start_matches('(').split_once(")=").unwrap();
    let column_names = cols_list.split(',').map(|c| c.trim().to_string()).collect();
    let samples = sec5
        .iter()
        .take_while(|l| !l.starts_with("Units\\ItemFunc.txt"))
        .filter_map(|l| {
            let open = l.find("sample[")?;
            let close = l[open..].find("]: ")? + open;
            let id = l[open + 7..close].to_string();
            Some((id, kv_pairs(&l[close + 3..])))
        })
        .collect();
    let vtables = section(&secs, "1.")
        .iter()
        .filter_map(|l| {
            let (name, va) = l.split_once(": vt=")?;
            Some((name.trim().to_string(), num_bits(va.trim())))
        })
        .collect();
    let item_data = ItemDataTxt {
        src: get("src"),
        size: get("size").parse().unwrap(),
        sha256: get("sha256"),
        rows: num_bits(rows_part.trim_start_matches("rows=")) as usize,
        cols: cols_n.trim().parse().unwrap(),
        column_names,
        samples,
        sample_columns: sample_label_columns(probe_static_src),
    };
    StaticSummary {
        citem_vt_slots,
        item_class_strings,
        manip_routes,
        vtables,
        item_data,
    }
}
