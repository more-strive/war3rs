//! E-0291 消费刀验收（批次 b·RENDER-Q2TEARDOWN-W 写码窗·2026-12-20·台账 R242）：
//! q2 带农场 13 全局静态对象动态初始化/拆卸序消费端形状
//! （`war3::render::drawpass::q2_farm`）。
//!
//! 权威面＝`docs/evidence/e0291.md` 取证注记十一（R239·主面）＋取证注记十
//! （R238·SEH 群 13 体完整 SEQ）＋取证注记十二（R240·十回调↔十冲刷原语＋
//! 死孪生定谳）＋取证注记十三（R241·十 ctor＋哨兵编码＋池对照面）＋取证注记
//! 八②（R236·CS 原语对 IAT 名）；全局初始化序＝E-0300 增补八十四（R218·
//! 动态 init 表全界）。
//!
//! 验收向量（抄录检查计数）：
//! - 摘要 `evidence/summaries/render-q2band{6,7,8,9}-ev.txt`（287/287·354/354·
//!   113/113·114/114·双跑同哈希·LF 归一 sha256 钉）＋
//!   `render-sdbhost18-ev.txt`（379/379）；
//! - **在档探针 PIN 表＝契约源**（可写刀行验收口径「probe_render_q2band7_ev.py
//!   PIN 表为契约源」）：本套件运行时解析 `evidence/parsers/
//!   probe_render_q2band{6,7,8,9}_ev.py` 的 `PIN = {...}` 行与
//!   `probe_render_sdbhost18_ev.py` 的 `EXP = {...}` 行（Python 字面量子集
//!   解析器＝机械引用·零手抄；先例 battle_blight_core_e0278.rs
//!   `parse_py_hex_list`），逐字段对产品表断言；
//! - 语义向量＝合成稀疏内存（期望值由独立 python 位级参考实现产出·
//!   `.local/render-q2teardown-w-r242/vec_ref.py`·与 Rust 模型零共享代码）。
//!
//! 钉值机械引用／模型逐句转录；期望值绝不取自本实现输出；消费窗零 REA job；
//! 全量未跑（多窗口令）。

#![allow(dead_code)]

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::render::drawpass::batch::{DYNAMIC_INIT_TABLE, FN_ATEXIT};
use war3::render::drawpass::q2_farm::{
    elem_dtor_step, farm_body_by_entry, farm_dead_twins, farm_global_init_order,
    farm_global_teardown_order, farm_init_plan, farm_init_table_site, farm_init_teardown_symmetric,
    farm_layout, farm_layout_holds, farm_state_flags, farm_teardown_plan, flush_head,
    flush_pending_chain, flush_release_step, lease_elem_apply, lease_elem_init, release_slot_va,
    DwordMem, ElemDtorTrace, FarmInitStep, FarmSehBody, FarmTeardownStep, FlushRelease, FlushRun,
    LeaseElem, SparseDwords, CS_DELETE_IAT_SLOT, CS_INIT_IAT_SLOT, E0071_POOL_PRIMITIVES,
    FARM_ELEM_CTOR_INSNS, FARM_ELEM_CTOR_SHA256, FARM_ELEM_CTOR_SIZE, FARM_ELEM_DTOR_INSNS,
    FARM_ELEM_DTOR_SIZE, FARM_FLUSH_INSNS, FARM_FLUSH_SHA256, FARM_FLUSH_SIZE, FARM_ITEM_STRIDE,
    FARM_LOCK_ARRAY_OFF, FARM_SECURITY_COOKIE, FN_CS_DELETE, FN_CS_INIT, FN_EH_VEC_CTOR_ITER,
    FN_EH_VEC_DTOR_ITER, FN_LOCK_ITEM_CTOR, FN_LOCK_ITEM_DTOR, Q2_FARM_ELEM_CTORS,
    Q2_FARM_ELEM_DTORS, Q2_FARM_SEH_BODIES,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo(rel: &str) -> Vec<u8> {
    let p = repo_root().join(rel);
    assert!(p.is_file(), "在档件缺席：{rel}");
    std::fs::read(&p).unwrap_or_else(|e| panic!("读 {rel} 失败：{e}"))
}

/// LF 归一（盘面 CRLF 检出形下仍钉同一摘要哈希）。
fn lf_normalize(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\r' && i + 1 < b.len() && b[i + 1] == b'\n' {
            i += 1;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn hex32(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 摘要钉：LF 归一 sha256＋字节数＋`TOTAL n PASS n FAIL 0` 行在场。
fn summary_pin(rel: &str, bytes: usize, sha: &str, total: usize) {
    let raw = read_repo(rel);
    let b = lf_normalize(&raw);
    assert_eq!(b.len(), bytes, "{rel} 字节数（LF 归一）");
    assert_eq!(hex32(&common::sha256(&b)), sha, "{rel} sha256");
    let text = String::from_utf8(b).unwrap();
    let line = format!("TOTAL {total}  PASS {total}  FAIL 0");
    assert!(text.lines().any(|l| l == line), "{rel} 缺计数行 {line:?}");
}

// ─────────────────────────
// Python 字面量子集解析器（在档探针 PIN/EXP 行的机械引用面）
// ─────────────────────────

#[derive(Clone, Debug, PartialEq)]
enum Py {
    Int(i64),
    Str(String),
    List(Vec<Py>),
    Dict(Vec<(Py, Py)>),
    Bool(bool),
    None,
}

impl Py {
    /// dict 按字符串键取值。
    fn get(&self, key: &str) -> &Py {
        let Py::Dict(items) = self else {
            panic!("期望 dict，实际 {self:?}")
        };
        items
            .iter()
            .find(|(k, _)| matches!(k, Py::Str(s) if s == key))
            .map(|(_, v)| v)
            .unwrap_or_else(|| panic!("dict 缺键 {key:?}"))
    }

    fn opt(&self, key: &str) -> Option<&Py> {
        let Py::Dict(items) = self else {
            return None;
        };
        items
            .iter()
            .find(|(k, _)| matches!(k, Py::Str(s) if s == key))
            .map(|(_, v)| v)
    }

    fn list(&self) -> &[Py] {
        let Py::List(v) = self else {
            panic!("期望 list，实际 {self:?}")
        };
        v
    }

    fn idx(&self, i: usize) -> &Py {
        &self.list()[i]
    }

    /// 整数读形（两形归一：int 字面量／`'0x…'`·十进制串——q2band6 `start` 与
    /// q2band8 `cb/flush/e9/caller_site` 为字符串形）。
    fn i64(&self) -> i64 {
        match self {
            Py::Int(v) => *v,
            Py::Str(s) => {
                let t = s.trim();
                if let Some(h) = t.strip_prefix("0x") {
                    i64::from_str_radix(h, 16)
                } else {
                    t.parse()
                }
                .unwrap_or_else(|e| panic!("整数串解析失败 {t:?}：{e}"))
            }
            _ => panic!("期望整数，实际 {self:?}"),
        }
    }

    fn u32(&self) -> u32 {
        self.i64() as u32
    }

    fn s(&self) -> &str {
        let Py::Str(s) = self else {
            panic!("期望字符串，实际 {self:?}")
        };
        s
    }

    fn is_none(&self) -> bool {
        matches!(self, Py::None)
    }
}

struct PyParser<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> PyParser<'a> {
    fn ws(&mut self) {
        while let Some(c) = self.s[self.i..].chars().next() {
            if c.is_ascii_whitespace() {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> char {
        self.ws();
        self.s[self.i..]
            .chars()
            .next()
            .unwrap_or_else(|| panic!("字面量截断@{}", self.i))
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == c {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn kw(&mut self, k: &str) {
        assert!(self.s[self.i..].starts_with(k), "期望关键字 {k}@{}", self.i);
        self.i += k.len();
    }

    fn value(&mut self) -> Py {
        match self.peek() {
            '{' => Py::Dict(self.dict()),
            '[' | '(' => Py::List(self.seq()),
            '\'' | '"' => Py::Str(self.string()),
            'T' => {
                self.kw("True");
                Py::Bool(true)
            }
            'F' => {
                self.kw("False");
                Py::Bool(false)
            }
            'N' => {
                self.kw("None");
                Py::None
            }
            _ => {
                let st = self.i;
                if self.eat('-') {}
                if self.s[self.i..].starts_with("0x") || self.s[self.i..].starts_with("0X") {
                    self.i += 2;
                    while self
                        .s
                        .as_bytes()
                        .get(self.i)
                        .is_some_and(|b| b.is_ascii_hexdigit())
                    {
                        self.i += 1;
                    }
                } else {
                    while self
                        .s
                        .as_bytes()
                        .get(self.i)
                        .is_some_and(|b| b.is_ascii_digit())
                    {
                        self.i += 1;
                    }
                }
                let txt = &self.s[st..self.i];
                assert!(txt.len() > usize::from(self.s.as_bytes()[st] == b'-'));
                Py::Int(
                    txt.parse()
                        .unwrap_or_else(|e| panic!("整数解析 {txt:?}：{e}")),
                )
            }
        }
    }

    fn seq(&mut self) -> Vec<Py> {
        let open = self.peek();
        self.i += 1;
        let close = if open == '[' { ']' } else { ')' };
        let mut v = Vec::new();
        if self.eat(close) {
            return v;
        }
        loop {
            v.push(self.value());
            if self.eat(',') {
                if self.peek() == close {
                    self.i += 1;
                    break;
                }
                continue;
            }
            assert!(self.eat(close), "序列缺闭括号@{}", self.i);
            break;
        }
        v
    }

    fn dict(&mut self) -> Vec<(Py, Py)> {
        assert!(self.eat('{'));
        let mut v = Vec::new();
        if self.eat('}') {
            return v;
        }
        loop {
            let k = self.value();
            assert!(self.eat(':'), "dict 缺冒号@{}", self.i);
            let val = self.value();
            v.push((k, val));
            if self.eat(',') {
                if self.peek() == '}' {
                    self.i += 1;
                    break;
                }
                continue;
            }
            assert!(self.eat('}'), "dict 缺闭括号@{}", self.i);
            break;
        }
        v
    }

    fn hex_esc(&mut self, n: usize) -> u32 {
        let h = &self.s[self.i..self.i + n];
        self.i += n;
        u32::from_str_radix(h, 16).unwrap_or_else(|e| panic!("转义 {h:?}：{e}"))
    }

    fn string(&mut self) -> String {
        let q = self.peek();
        self.i += 1;
        let mut out = String::new();
        loop {
            let c = self.s[self.i..]
                .chars()
                .next()
                .unwrap_or_else(|| panic!("字符串截断@{}", self.i));
            self.i += c.len_utf8();
            if c == q {
                break;
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            let e = self.s[self.i..].chars().next().unwrap();
            self.i += e.len_utf8();
            match e {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '\\' => out.push('\\'),
                '\'' => out.push('\''),
                '"' => out.push('"'),
                'x' => out.push(char::from_u32(self.hex_esc(2)).unwrap()),
                'u' => out.push(char::from_u32(self.hex_esc(4)).unwrap()),
                'U' => out.push(char::from_u32(self.hex_esc(8)).unwrap()),
                '0'..='7' => {
                    let mut v = e.to_digit(8).unwrap();
                    while let Some(d) = self.s[self.i..].chars().next().and_then(|c| c.to_digit(8))
                    {
                        v = v * 8 + d;
                        self.i += 1;
                    }
                    out.push(char::from_u32(v).unwrap());
                }
                _ => panic!("未知转义 \\{e}"),
            }
        }
        out
    }
}

/// 读在档探针的 `<var> = {...}` 行并解析为 [`Py`]。
fn py_var(rel: &str, var: &str) -> Py {
    let text = String::from_utf8(read_repo(rel)).unwrap();
    let head = format!("{var} = {{");
    let line = text
        .lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("{rel} 缺 `{var} = {{` 行"));
    let mut p = PyParser {
        s: line,
        i: head.len() - 1,
    };
    let v = p.value();
    p.ws();
    assert!(p.i == line.len(), "{rel} `{var}` 行尾残留@{}", p.i);
    v
}

fn pin7() -> Py {
    py_var("evidence/parsers/probe_render_q2band7_ev.py", "PIN")
}

/// 整数串（capstone op_str 形：`0x…`／十进制／`-1`／`0xffffffff`）→ u32 位型。
fn imm_u32(s: &str) -> u32 {
    let t = s.trim();
    if let Some(h) = t.strip_prefix("0x") {
        u32::from_str_radix(h, 16).unwrap()
    } else if let Some(n) = t.strip_prefix('-') {
        n.parse::<u32>().unwrap().wrapping_neg()
    } else {
        t.parse().unwrap()
    }
}

// ─────────────────────────
// 合成内存（外部再置钩子＝U4 承载）
// ─────────────────────────

/// 带外部再置规则的稀疏内存（U4 承载）：规则 {监视写址, 监视写值, 目标址,
/// 新值}——某次写命中即一次性消费并连带写目标址（模拟环体外的 `[this+8]`
/// 再置；连带写同样经 [`DwordMem::wr`] 留痕）。`writes`＝全部写序留痕。
#[derive(Clone, Default)]
struct HookMem {
    map: BTreeMap<u32, u32>,
    writes: Vec<(u32, u32)>,
    rearm: Vec<(u32, u32, u32, u32)>,
}

impl DwordMem for HookMem {
    fn rd(&self, va: u32) -> u32 {
        self.map.get(&va).copied().unwrap_or(0)
    }

    fn wr(&mut self, va: u32, v: u32) {
        self.map.insert(va, v);
        self.writes.push((va, v));
        if let Some(i) = self
            .rearm
            .iter()
            .position(|&(wv, wval, _, _)| wv == va && wval == v)
        {
            let (_, _, target, new_val) = self.rearm.remove(i);
            self.wr(target, new_val);
        }
    }
}

// ─────────────────────────
// V1 摘要钉（五份·双跑同哈希）
// ─────────────────────────

const SUM_Q2BAND6: &str = "evidence/summaries/render-q2band6-ev.txt";
const SUM_Q2BAND7: &str = "evidence/summaries/render-q2band7-ev.txt";
const SUM_Q2BAND8: &str = "evidence/summaries/render-q2band8-ev.txt";
const SUM_Q2BAND9: &str = "evidence/summaries/render-q2band9-ev.txt";
const SUM_SDBHOST18: &str = "evidence/summaries/render-sdbhost18-ev.txt";
const PRB_Q2BAND6: &str = "evidence/parsers/probe_render_q2band6_ev.py";
const PRB_Q2BAND7: &str = "evidence/parsers/probe_render_q2band7_ev.py";
const PRB_Q2BAND8: &str = "evidence/parsers/probe_render_q2band8_ev.py";
const PRB_Q2BAND9: &str = "evidence/parsers/probe_render_q2band9_ev.py";
const PRB_SDBHOST18: &str = "evidence/parsers/probe_render_sdbhost18_ev.py";

/// 五份摘要 LF 归一 sha256＋字节数＋`TOTAL n PASS n FAIL 0` 行＋S0 目标哈希行
/// （取证注记十 287/287·十一 354/354·十二 113/113·十三 114/114·E-0300 增补
/// 八十四 sdbhost18 379/379）。
#[test]
fn v1_summary_pins() {
    summary_pin(
        SUM_Q2BAND6,
        3104,
        "4cef5cf53af38c7e55fdb3055c33b672ee1da30863d2ff6873e689a617f768fd",
        287,
    );
    summary_pin(
        SUM_Q2BAND7,
        3729,
        "2913c1e4c77fa65e81764468cba7f2af8d463fbc8eb3bd8af0c93aeef7334ca1",
        354,
    );
    summary_pin(
        SUM_Q2BAND8,
        2688,
        "8b79d414baea325f070da6287c92e7ce900f3acc318b02ae953db2d44c9f109c",
        113,
    );
    summary_pin(
        SUM_Q2BAND9,
        2537,
        "2d8b1e10de3254a7723728694b41db552ba766cb8abeca1cc79c660c8604171e",
        114,
    );
    summary_pin(
        SUM_SDBHOST18,
        87625,
        "c5b6188441dc5661d98626d0c69e9ef097b8f9cc4f2b5649133a222d582c7d2c",
        379,
    );
    for rel in [SUM_Q2BAND6, SUM_Q2BAND7, SUM_Q2BAND8, SUM_Q2BAND9] {
        let text = String::from_utf8(lf_normalize(&read_repo(rel))).unwrap();
        assert!(
            text.contains("[S0] 目标＝Game.dll sha256 e04d1716603c075e"),
            "{rel} S0 目标哈希行"
        );
        assert!(text.contains("FAIL"), "{rel}");
    }
    let s18 = String::from_utf8(lf_normalize(&read_repo(SUM_SDBHOST18))).unwrap();
    assert!(
        s18.contains("[PASS] S0.Game.sha256  e04d1716603c075e"),
        "sdbhost18 S0 目标哈希行"
    );
}

// ─────────────────────────
// V2 13 体全表＝PIN 契约源
// ─────────────────────────

/// 13 体表逐字段＝`probe_render_q2band7_ev.py` `PIN['seh13']`（契约源）＋
/// `probe_render_q2band6_ev.py` `PIN['seh13']` 逐体 sha/体长/指令数/SEQ 字节预算。
#[test]
fn v2_seh_bodies_pin_table() {
    let p7 = py_var(PRB_Q2BAND7, "PIN");
    let rows = p7.get("seh13").list();
    assert_eq!(rows.len(), 13);
    assert_eq!(Q2_FARM_SEH_BODIES.len(), 13);
    for (row, body) in rows.iter().zip(Q2_FARM_SEH_BODIES.iter()) {
        let tag = format!("SEH 体 {:08x}", row.get("start").u32());
        assert_eq!(body.entry, row.get("start").u32(), "{tag} entry");
        assert_eq!(body.size, row.get("size").u32(), "{tag} size");
        assert_eq!(body.insns, row.get("count").u32(), "{tag} insns");
        assert_eq!(body.scope, row.get("seh_entry").u32(), "{tag} seh_entry");
        assert_eq!(body.elem_dtor, row.get("cb").u32(), "{tag} cb");
        assert_eq!(body.count, row.get("count_n").u32(), "{tag} count_n");
        assert_eq!(body.slot1, row.get("slot1").u32(), "{tag} slot1");
        assert_eq!(body.slot2, row.get("slot2").u32(), "{tag} slot2");
        assert_eq!(body.slot3, row.get("slot3").u32(), "{tag} slot3");
        assert_eq!(
            body.init_body,
            row.get("twin_body").u32(),
            "{tag} twin_body"
        );
        assert_eq!(
            body.elem_ctor,
            row.get("twin_ctor").u32(),
            "{tag} twin_ctor"
        );
        let init10 = row.get("init10");
        assert_eq!(
            body.is_long_form(),
            !init10.is_none(),
            "{tag} 123B 形 ⇔ init10 在场"
        );
        if !init10.is_none() {
            assert_eq!(init10.u32(), body.slot3, "{tag} init10==slot3");
        }
        assert_eq!(
            row.get("kind").s(),
            if body.is_long_form() {
                "ret_cc5"
            } else {
                "ret_cc13"
            },
            "{tag} 尾形"
        );
    }
    let p6 = py_var(PRB_Q2BAND6, "PIN");
    let rows6 = p6.get("seh13").list();
    assert_eq!(rows6.len(), 13);
    for (row, body) in rows6.iter().zip(Q2_FARM_SEH_BODIES.iter()) {
        let tag = format!("SEH 体 {:08x}", body.entry);
        assert_eq!(body.entry, row.get("start").u32(), "{tag} q2band6 start");
        assert_eq!(body.sha256, row.get("sha").s(), "{tag} sha");
        assert_eq!(body.size, row.get("size").u32(), "{tag} q2band6 size");
        assert_eq!(body.insns, row.get("count").u32(), "{tag} q2band6 count");
        let seq = row.get("seq").list();
        assert_eq!(seq.len(), body.insns as usize, "{tag} SEQ 条数");
        let bytes: usize = seq.iter().map(|i| i.idx(1).s().len() / 2).sum();
        assert_eq!(bytes, body.size as usize, "{tag} SEQ hex 字节预算==体长");
        assert_eq!(seq[0].idx(0).u32(), body.entry, "{tag} SEQ 首址==入口");
    }
    // 13 体 sha 互异（取证注记十「sha 全异」）。
    let mut shas: Vec<&str> = Q2_FARM_SEH_BODIES.iter().map(|b| b.sha256).collect();
    shas.sort_unstable();
    shas.dedup();
    assert_eq!(shas.len(), 13);
}

// ─────────────────────────
// V3 布局恒等式与语义亚形
// ─────────────────────────

/// 布局恒等式 13/13（`slot2==slot3+0x20`·`slot1==slot2+count×0xc`·init 体 149B）
/// ＋语义亚形五组分布＝`PIN['sem5']`（{115B-c2×2｜115B-c1×5｜123B-c1×4｜
/// 123B-c4×1｜123B-c8×1}）。
#[test]
fn v3_layout_and_semantic_forms() {
    for b in &Q2_FARM_SEH_BODIES {
        assert!(
            farm_layout_holds(b.slot3, b.slot2, b.slot1, b.count),
            "{:08x}",
            b.entry
        );
        assert_eq!(b.slot2 - b.slot3, FARM_LOCK_ARRAY_OFF);
        assert_eq!(b.slot1 - b.slot2, b.count * FARM_ITEM_STRIDE);
        assert_eq!(
            farm_layout(b),
            war3::render::drawpass::q2_farm::FarmLayout {
                cs: b.slot3,
                locks: b.slot2,
                elems: b.slot1,
                count: b.count,
            }
        );
        assert_eq!(b.init_extent.0, b.init_body);
        // init 体真界长度（q2band9 PIN twin_extents 机读）：11 体 149B＋3c0/440
        // 孪生对 131B。
        let len = b.init_extent.1 - b.init_extent.0;
        let expect = if b.entry == 0x6f94_d3c0 || b.entry == 0x6f94_d440 {
            0x83
        } else {
            0x95
        };
        assert_eq!(len, expect, "init 体真界长度 @{:08x}", b.entry);
    }
    let n_len = |len: u32| {
        Q2_FARM_SEH_BODIES
            .iter()
            .filter(|b| b.init_extent.1 - b.init_extent.0 == len)
            .count()
    };
    assert_eq!((n_len(0x83), n_len(0x95)), (2, 11));
    assert_eq!(FARM_ITEM_STRIDE, 0xc);
    assert_eq!(FARM_LOCK_ARRAY_OFF, 0x20);
    let p7 = pin7();
    let Py::Dict(items) = p7.get("sem5") else {
        panic!("sem5 期望 dict");
    };
    assert_eq!(items.len(), 5);
    for (k, v) in items {
        let key = k.s();
        let (szs, cnts) = key.split_once("-c").unwrap();
        let sz: u32 = szs.trim_end_matches('B').parse().unwrap();
        let cnt: u32 = cnts.parse().unwrap();
        for m in v.list() {
            let body = farm_body_by_entry(m.u32()).unwrap();
            assert_eq!(
                (body.size, body.count),
                (sz, cnt),
                "{key} 成员 {:08x}",
                m.u32()
            );
        }
    }
    let n = |sz: u32, cnt: u32| {
        Q2_FARM_SEH_BODIES
            .iter()
            .filter(|b| b.size == sz && b.count == cnt)
            .count()
    };
    assert_eq!(
        (n(115, 2), n(115, 1), n(123, 1), n(123, 4), n(123, 8)),
        (2, 5, 4, 1, 1)
    );
}

// ─────────────────────────
// V4 动态初始化序
// ─────────────────────────

/// init 计划四步 13/13（`mov ecx,slot3`→`call 0x6f157040`→eh ctor 迭代器×2
/// {锁组数组·元素数组}→atexit 登记）＋原语锚字面量在探针源＋init 体真界与
/// `push <ctor>` 站＝`PIN(q2band9)['ctors']`。
#[test]
fn v4_init_plan_order() {
    let src = String::from_utf8(read_repo(PRB_Q2BAND7)).unwrap();
    for lit in [
        "0x6f157040",
        "0x6f771ab4",
        "0x6F1571F0",
        "0x6F157100",
        "0x6F77121F",
    ] {
        assert!(src.contains(lit), "探针源缺原语字面量 {lit}");
    }
    assert_eq!(FN_CS_INIT, 0x6f15_7040);
    assert_eq!(CS_INIT_IAT_SLOT, 0x6f94_e268);
    assert_eq!(FN_LOCK_ITEM_CTOR, 0x6f15_7100);
    assert_eq!(FN_LOCK_ITEM_DTOR, 0x6f15_71f0);
    assert_eq!(FN_EH_VEC_CTOR_ITER, 0x6f77_1ab4);
    assert_eq!(FN_ATEXIT, 0x6f77_121f);
    for b in &Q2_FARM_SEH_BODIES {
        assert_eq!(
            farm_init_plan(b),
            [
                FarmInitStep::CsInit { this: b.slot3 },
                FarmInitStep::EhVecCtor {
                    array: b.slot2,
                    stride: 0xc,
                    count: b.count,
                    ctor: 0x6f15_7100,
                    dtor: 0x6f15_71f0,
                },
                FarmInitStep::EhVecCtor {
                    array: b.slot1,
                    stride: 0xc,
                    count: b.count,
                    ctor: b.elem_ctor,
                    dtor: b.elem_dtor,
                },
                FarmInitStep::AtexitRegister {
                    seh_body: b.entry,
                    fn_addr: 0x6f77_121f,
                },
            ],
            "init 计划 @{:08x}",
            b.entry
        );
    }
    let p9 = py_var(PRB_Q2BAND9, "PIN");
    let ctors = p9.get("ctors").list();
    assert_eq!(ctors.len(), 10);
    assert_eq!(Q2_FARM_ELEM_CTORS.len(), 10);
    for c in ctors {
        let entry = c.get("ctor").u32();
        let prod = Q2_FARM_ELEM_CTORS
            .iter()
            .find(|x| x.entry == entry)
            .unwrap_or_else(|| panic!("ctor {entry:08x} 不在产品表"));
        assert_eq!(prod.tail_kind, c.get("kind").s(), "ctor {entry:08x} 尾形");
        assert_eq!(c.get("sha").s(), FARM_ELEM_CTOR_SHA256);
        assert_eq!(c.get("size").u32(), FARM_ELEM_CTOR_SIZE);
        assert_eq!(c.get("count").u32(), FARM_ELEM_CTOR_INSNS);
        assert_eq!(FARM_ELEM_CTOR_SIZE, 32);
        assert_eq!(FARM_ELEM_CTOR_INSNS, 9);
        let exts = c.get("twin_extents").list();
        let sites = c.get("twin_sites").list();
        assert_eq!(prod.init_extents.len(), exts.len());
        assert_eq!(sites.len(), exts.len());
        for (i, ext) in exts.iter().enumerate() {
            let (lo, hi) = (ext.idx(0).u32(), ext.idx(1).u32());
            let site = sites[i].u32();
            assert_eq!(
                prod.init_extents[i],
                (lo, hi, site),
                "ctor {entry:08x} init 真界/站 #{i}"
            );
            let body = Q2_FARM_SEH_BODIES
                .iter()
                .find(|x| x.init_body == lo)
                .unwrap_or_else(|| panic!("init 体 {lo:08x} 无 SEH 孪生行"));
            assert_eq!(body.init_extent, (lo, hi));
            assert_eq!(body.elem_ctor, entry);
            assert!(lo <= site && site < hi, "push <ctor> 站∈init 体真界");
        }
    }
    // 13 init 体被十 ctor 的真界全覆盖。
    let covered: std::collections::BTreeSet<u32> = Q2_FARM_ELEM_CTORS
        .iter()
        .flat_map(|c| c.init_extents.iter().map(|e| e.0))
        .collect();
    let all: std::collections::BTreeSet<u32> =
        Q2_FARM_SEH_BODIES.iter().map(|b| b.init_body).collect();
    assert_eq!(covered, all);
}

// ─────────────────────────
// V5 拆卸序＝SEH 体完整 SEQ 逐句
// ─────────────────────────

/// SEH 体完整 SEQ（`PIN(q2band6)['seh13'][i]['seq']`）→期望拆卸步骤（逐句聚合
/// 规则同产品枚举文档；任一条不符即 panic）。
fn expected_steps_from_seq(
    seq: &[(&str, &str, &str)],
    body: &FarmSehBody,
) -> Vec<FarmTeardownStep> {
    let mut out = Vec::new();
    let m = |k: usize| seq[k].1;
    let o = |k: usize| seq[k].2;
    // 框架前言 6 条
    for (i, mm, oo) in [
        (0usize, "push", "ebp"),
        (1, "mov", "ebp, esp"),
        (2, "push", "-1"),
        (4, "mov", "eax, dword ptr fs:[0]"),
        (5, "push", "eax"),
    ] {
        assert_eq!((m(i), o(i)), (mm, oo), "框架前言 #{i} @{:08x}", body.entry);
    }
    assert_eq!(m(3), "push");
    out.push(FarmTeardownStep::SehFramePrologue {
        scope: imm_u32(o(3)),
    });
    let mut k = 6usize;
    if m(k) == "push" {
        assert_eq!(o(k), "ecx", "123B 形 spill");
        out.push(FarmTeardownStep::SpillEcx);
        k += 1;
    }
    for (i, mm, oo) in [
        (0usize, "mov", "eax, dword ptr [0x6fb6a774]"),
        (1, "xor", "eax, ebp"),
        (2, "push", "eax"),
    ] {
        assert_eq!((m(k + i), o(k + i)), (mm, oo), "cookie 槽 #{i}");
    }
    out.push(FarmTeardownStep::SehCookieSlot {
        cookie: FARM_SECURITY_COOKIE,
    });
    k += 3;
    assert_eq!((m(k), o(k)), ("lea", "eax, [ebp - 0xc]"));
    assert_eq!((m(k + 1), o(k + 1)), ("mov", "dword ptr fs:[0], eax"));
    out.push(FarmTeardownStep::SehChainInstall);
    k += 2;
    if m(k) == "mov" && o(k).starts_with("dword ptr [ebp - 0x10], ") {
        out.push(FarmTeardownStep::StoreThisCopy {
            slot: -0x10,
            this: imm_u32(o(k).split(", ").nth(1).unwrap()),
        });
        k += 1;
    }
    let state = |o: &str| -> FarmTeardownStep {
        let (lhs, rhs) = o.rsplit_once(", ").unwrap();
        let byte = lhs.starts_with("byte ptr [ebp - 4]");
        assert!(byte || lhs == "dword ptr [ebp - 4]", "state 旗写形 {o:?}");
        FarmTeardownStep::SetState {
            value: imm_u32(rhs) as i32,
            byte,
        }
    };
    for _ in 0..2 {
        for i in 0..4 {
            assert_eq!(m(k + i), "push", "eh dtor 迭代器实参压入 #{i}");
        }
        out.push(FarmTeardownStep::EhVecDtorArgs {
            dtor: imm_u32(o(k)),
            count: imm_u32(o(k + 1)),
            stride: imm_u32(o(k + 2)),
            array: imm_u32(o(k + 3)),
        });
        assert_eq!(o(k + 2), "0xc", "elemsz");
        out.push(state(o(k + 4)));
        assert_eq!(m(k + 4), "mov");
        assert_eq!((m(k + 5), o(k + 5)), ("call", "0x6f771b16"));
        out.push(FarmTeardownStep::EhVecDtorCall);
        k += 6;
    }
    assert_eq!(m(k), "mov");
    let ecx = o(k).strip_prefix("ecx, ").unwrap();
    out.push(FarmTeardownStep::LoadEcx { this: imm_u32(ecx) });
    assert_eq!(m(k + 1), "mov");
    out.push(state(o(k + 1)));
    assert_eq!((m(k + 2), o(k + 2)), ("call", "0x6f1571e0"));
    out.push(FarmTeardownStep::CsDeleteCall);
    for (i, mm, oo) in [
        (3usize, "mov", "ecx, dword ptr [ebp - 0xc]"),
        (4, "mov", "dword ptr fs:[0], ecx"),
        (5, "pop", "ecx"),
        (6, "mov", "esp, ebp"),
        (7, "pop", "ebp"),
        (8, "ret", ""),
    ] {
        assert_eq!((m(k + i), o(k + i)), (mm, oo), "框架拆除 #{i}");
    }
    out.push(FarmTeardownStep::SehFrameLeave);
    assert_eq!(k + 9, seq.len(), "SEQ 全量消费 @{:08x}", body.entry);
    out
}

/// 拆卸计划＝SEH 体完整 SEQ 逐句对拍 13/13＋state 旗 `[1,0,0xffffffff]`＋
/// 写宽度 {dword,byte,dword}＋构造/拆卸成员逆序对称。
#[test]
fn v5_teardown_plan_matches_seh_seq() {
    let p6 = py_var(PRB_Q2BAND6, "PIN");
    for row in p6.get("seh13").list() {
        let entry = row.get("start").u32();
        let body = farm_body_by_entry(entry).unwrap();
        let seq: Vec<(&str, &str, &str)> = row
            .get("seq")
            .list()
            .iter()
            .map(|i| (i.idx(1).s(), i.idx(2).s(), i.idx(3).s()))
            .collect();
        let expected = expected_steps_from_seq(&seq, body);
        assert_eq!(expected, farm_teardown_plan(body), "拆卸序 @{entry:08x}");
        assert_eq!(
            farm_state_flags(body),
            [(1, false), (0, true), (-1, false)],
            "state 旗 @{entry:08x}"
        );
        assert!(farm_init_teardown_symmetric(body), "逆序对称 @{entry:08x}");
    }
    assert_eq!(FN_EH_VEC_DTOR_ITER, 0x6f77_1b16);
    assert_eq!(FN_CS_DELETE, 0x6f15_71e0);
    assert_eq!(CS_DELETE_IAT_SLOT, 0x6f94_e288);
    assert_eq!(FARM_SECURITY_COOKIE, 0x6fb6_a774);
}

// ─────────────────────────
// V6 活性与全局序
// ─────────────────────────

/// init 表索引 11 活体＝`EXP(sdbhost18)['inittab']['tab']` 查表；死孪生两对＝
/// `PIN(q2band8)['twins']`（表项地址算术对合）；全局初始化序＝索引升序；
/// 全局拆卸序＝其逆（atexit LIFO·U3 UNPROVEN-STD）。
#[test]
fn v6_liveness_and_global_order() {
    let exp = py_var(PRB_SDBHOST18, "EXP");
    let it = exp.get("inittab");
    assert_eq!(it.get("lo").u32(), 0x6f94_eb58);
    assert_eq!(it.get("hi").u32(), 0x6f95_0a94);
    assert_eq!(it.get("n").u32(), 1999);
    assert_eq!(DYNAMIC_INIT_TABLE, (0x6f94_eb58, 0x6f95_0a94));
    let tab = it.get("tab").list();
    assert_eq!(tab.len(), 1999);
    for b in &Q2_FARM_SEH_BODIES {
        let hits: Vec<usize> = tab
            .iter()
            .enumerate()
            .filter(|(_, v)| v.u32() == b.init_body)
            .map(|(i, _)| i)
            .collect();
        let tag = format!("init 体 {:08x}", b.init_body);
        match b.init_table_idx {
            Some(idx) => {
                assert_eq!(hits, vec![usize::from(idx)], "{tag} 表内恰一");
                assert_eq!(
                    farm_init_table_site(b),
                    Some(0x6f94_eb58 + u32::from(idx) * 4),
                    "{tag} 表项地址算术"
                );
                assert!(farm_init_table_site(b).unwrap() < 0x6f95_0a94);
            }
            None => assert!(hits.is_empty(), "{tag} 死孪生不在 init 表"),
        }
    }
    let p8 = py_var(PRB_Q2BAND8, "PIN");
    let twins_pin = p8.get("twins").list();
    let twins = farm_dead_twins();
    assert_eq!(twins.len(), twins_pin.len());
    assert_eq!(twins.len(), 2);
    for t in twins_pin {
        let live = farm_body_by_entry(t.get("seh_live").u32()).unwrap();
        let dead = farm_body_by_entry(t.get("seh_dead").u32()).unwrap();
        assert!(
            twins.contains(&(live, dead)),
            "死孪生对 {}",
            t.get("label").s()
        );
        assert_eq!(live.init_body, t.get("live").u32());
        assert_eq!(dead.init_body, t.get("dead").u32());
        assert_eq!(
            farm_init_table_site(live),
            Some(t.get("table_site").u32()),
            "活体表项地址"
        );
        assert!(
            !tab.iter().any(|v| v.u32() == t.get("dead").u32()),
            "死体 init 不在表"
        );
    }
    let order = farm_global_init_order();
    let expect_entries: Vec<u32> = [
        0x6f94_d3c0,
        0x6f94_d540,
        0x6f94_d4c0,
        0x6f94_d5c0,
        0x6f94_d880,
        0x6f94_da40,
        0x6f94_d9c0,
        0x6f94_dbe0,
        0x6f94_db50,
        0x6f94_dad0,
        0x6f94_dcb0,
    ]
    .to_vec();
    assert_eq!(
        order.iter().map(|b| b.entry).collect::<Vec<_>>(),
        expect_entries,
        "全局初始化序＝索引升序"
    );
    assert_eq!(
        order
            .iter()
            .map(|b| b.init_table_idx.unwrap())
            .collect::<Vec<_>>(),
        vec![1905, 1909, 1910, 1911, 1931, 1937, 1939, 1940, 1945, 1946, 1947]
    );
    let mut td: Vec<u32> = farm_global_teardown_order()
        .iter()
        .map(|b| b.entry)
        .collect();
    td.reverse();
    assert_eq!(td, expect_entries, "全局拆卸序＝注册逆序");
    for dead_entry in [0x6f94_d440u32, 0x6f94_d930] {
        assert!(
            !order.iter().any(|b| b.entry == dead_entry),
            "死孪生 {dead_entry:08x} 不入运行期拆卸集合"
        );
    }
}

// ─────────────────────────
// V7 元素析构器↔冲刷原语↔元素构造器
// ─────────────────────────

/// 十回调↔十冲刷原语一一映射（R238 两形＋R240 八形）＋冲刷原语 27 条 hex 流
/// 恒等（`deepA.seq`）＋caller 站＝回调首站＋E9 恰一站。
#[test]
fn v7_elem_dtors_flush_prims_and_ctors() {
    let p8 = py_var(PRB_Q2BAND8, "PIN");
    let p6 = py_var(PRB_Q2BAND6, "PIN");
    let p7 = pin7();
    assert_eq!(FARM_ELEM_DTOR_SIZE, 61);
    assert_eq!(FARM_ELEM_DTOR_INSNS, 22);
    assert_eq!(Q2_FARM_ELEM_DTORS.len(), 10);
    let cb8 = p8.get("cb8").list();
    assert_eq!(cb8.len(), 8);
    let dtor_of = |entry: u32| {
        Q2_FARM_ELEM_DTORS
            .iter()
            .find(|d| d.entry == entry)
            .unwrap_or_else(|| panic!("析构器 {entry:08x} 不在产品表"))
    };
    for c in cb8 {
        let entry = c.get("cb").u32();
        let d = dtor_of(entry);
        assert_eq!(d.sha256, c.get("sha").s(), "析构器 {entry:08x} sha");
        assert_eq!(d.flush, c.get("flush").u32(), "析构器 {entry:08x} 冲刷原语");
        assert_eq!(c.get("size").u32(), FARM_ELEM_DTOR_SIZE);
        assert_eq!(c.get("count").u32(), FARM_ELEM_DTOR_INSNS);
        assert_eq!(c.get("kind").s(), "ret_cc3");
        let e9: Vec<u32> = c.get("e9").list().iter().map(|x| x.u32()).collect();
        assert_eq!(d.e9_sites, e9.as_slice(), "析构器 {entry:08x} E9 站");
    }
    for (key, flush) in [("cb_78d7e0", 0x6f79_47a0u32), ("cb_7a74d0", 0x6f7b_c360)] {
        let c = p6.get(key);
        let d = dtor_of(c.get("start").u32());
        assert_eq!(d.flush, c.get("callees").idx(0).u32(), "{key} callee");
        assert_eq!(d.flush, flush);
        assert_eq!(d.sha256, c.get("sha").s(), "{key} sha");
        assert_eq!(c.get("size").u32(), FARM_ELEM_DTOR_SIZE);
        assert_eq!(c.get("count").u32(), FARM_ELEM_DTOR_INSNS);
    }
    let e9_all: Vec<u32> = p7
        .get("cbs")
        .list()
        .iter()
        .flat_map(|c| c.get("e9").list().iter().map(|x| x.u32()))
        .collect();
    assert_eq!(
        e9_all,
        vec![0x6f93_8623],
        "十回调全镜像 E9 恰 0x6f7a7590 一站"
    );
    let domain: std::collections::BTreeSet<u32> =
        Q2_FARM_SEH_BODIES.iter().map(|b| b.elem_dtor).collect();
    assert_eq!(domain.len(), 10);
    for x in &domain {
        assert!(Q2_FARM_ELEM_DTORS.iter().any(|d| d.entry == *x));
    }
    let flushes: std::collections::BTreeSet<u32> =
        Q2_FARM_ELEM_DTORS.iter().map(|d| d.flush).collect();
    assert_eq!(flushes.len(), 10, "十冲刷原语两两互异");
    // 冲刷原语：R239 双孪生
    assert_eq!(FARM_FLUSH_SIZE, 67);
    assert_eq!(FARM_FLUSH_INSNS, 27);
    let da = p7.get("deepA");
    let db = p7.get("deepB");
    assert_eq!(da.get("start").u32(), 0x6f79_47a0);
    assert_eq!(db.get("start").u32(), 0x6f7b_c360);
    for d in [&da, &db] {
        assert_eq!(d.get("size").u32(), FARM_FLUSH_SIZE);
        assert_eq!(d.get("count").u32(), FARM_FLUSH_INSNS);
        assert_eq!(d.get("kind").s(), "ret_cc13");
        assert_eq!(d.get("sha").s(), FARM_FLUSH_SHA256);
    }
    assert_eq!(db.get("start").u32() - da.get("start").u32(), 0x27bc0);
    assert_eq!(da.get("delta").u32(), 0x27bc0);
    assert_eq!(
        da.get("e8")
            .list()
            .iter()
            .map(|x| x.u32())
            .collect::<Vec<_>>(),
        vec![0x6f78_d7e3]
    );
    assert_eq!(
        db.get("e8")
            .list()
            .iter()
            .map(|x| x.u32())
            .collect::<Vec<_>>(),
        vec![0x6f7a_74d3]
    );
    let deep_hex: Vec<&str> = da.get("seq").list().iter().map(|i| i.idx(1).s()).collect();
    assert_eq!(deep_hex.len(), 27);
    // R240 八冲刷原语：hex 流与 deepA 恒等＋caller 站＝回调首站
    let flush8 = p8.get("flush8").list();
    assert_eq!(flush8.len(), 8);
    for f in flush8 {
        let flush = f.get("flush").u32();
        assert_eq!(f.get("sha").s(), FARM_FLUSH_SHA256, "冲刷原语 {flush:08x}");
        assert_eq!(f.get("size").u32(), FARM_FLUSH_SIZE);
        assert_eq!(f.get("count").u32(), FARM_FLUSH_INSNS);
        assert_eq!(f.get("kind").s(), "ret_cc13");
        let hs: Vec<&str> = f.get("hex_stream").list().iter().map(|x| x.s()).collect();
        assert_eq!(hs.len(), 27);
        assert_eq!(hs, deep_hex, "冲刷原语 {flush:08x} hex 流");
        let d = Q2_FARM_ELEM_DTORS
            .iter()
            .find(|d| d.flush == flush)
            .unwrap_or_else(|| panic!("冲刷原语 {flush:08x} 无回调映射"));
        assert_eq!(
            f.get("caller_site").u32(),
            d.entry + 3,
            "冲刷原语 {flush:08x} 唯一 E8 caller＝回调首站"
        );
    }
    // 构造器表形（逐 ctor 字段对拍见 V4）。
    for c in &Q2_FARM_ELEM_CTORS {
        assert!(
            Q2_FARM_SEH_BODIES.iter().any(|b| b.elem_ctor == c.entry),
            "ctor {:08x} 不被任何 SEH 体行引用",
            c.entry
        );
    }
}

// ─────────────────────────
// V8 冲刷原语：27 条 SEQ 环结构＋语义向量
// ─────────────────────────

/// 冲刷原语 27 条 SEQ（`PIN(q2band7)['deepA']['seq']`）：偏移连续／字节预算 67／
/// 环头 +4·出口 +64·回边与分支目标／读写站文本＝模型逐句假设的站；体内无 call。
#[test]
fn v8a_flush_primitive_seq_structure() {
    let p7 = pin7();
    let da = p7.get("deepA");
    let start = da.get("start").u32();
    let seq = da.get("seq").list();
    assert_eq!(seq.len(), 27);
    let mut expect_off = 0usize;
    for i in seq {
        assert_eq!(i.idx(0).u32() as usize, expect_off, "偏移连续");
        expect_off += i.idx(1).s().len() / 2;
    }
    assert_eq!(expect_off, FARM_FLUSH_SIZE as usize);
    let at = |off: usize| -> (&str, &str) {
        let i = seq
            .iter()
            .find(|i| i.idx(0).u32() as usize == off)
            .unwrap_or_else(|| panic!("SEQ 无偏移 +{off}"));
        (i.idx(2).s(), i.idx(3).s())
    };
    for (off, m, o) in [
        (0usize, "push", "esi"),
        (1, "push", "edi"),
        (2, "mov", "edi, ecx"),
        (4, "mov", "eax, dword ptr [edi + 8]"),
        (7, "test", "eax, eax"),
        (11, "mov", "esi, dword ptr [eax + 4]"),
        (14, "test", "esi, esi"),
        (18, "mov", "edx, dword ptr [eax + 8]"),
        (21, "test", "edx, edx"),
        (25, "not", "edx"),
        (29, "lea", "ecx, [eax + 4]"),
        (32, "sub", "ecx, dword ptr [esi + 4]"),
        (35, "add", "edx, ecx"),
        (37, "mov", "dword ptr [edx], esi"),
        (39, "mov", "edx, dword ptr [eax + 4]"),
        (42, "mov", "ecx, dword ptr [eax + 8]"),
        (45, "mov", "dword ptr [edx + 4], ecx"),
        (48, "mov", "dword ptr [eax + 4], 0"),
        (55, "mov", "dword ptr [eax + 8], 0"),
        (64, "pop", "edi"),
        (65, "pop", "esi"),
        (66, "ret", ""),
    ] {
        assert_eq!(at(off), (m, o), "SEQ +{off}");
    }
    for (off, m) in [
        (9usize, "jle"),
        (16, "je"),
        (23, "jg"),
        (27, "jmp"),
        (62, "jmp"),
    ] {
        assert_eq!(at(off).0, m, "SEQ +{off} 助记符");
    }
    let tgt = |off: usize| imm_u32(at(off).1) - start;
    assert_eq!(
        (tgt(9), tgt(16), tgt(23), tgt(27), tgt(62)),
        (64, 4, 29, 37, 4)
    );
    assert!(
        seq.iter().all(|i| i.idx(2).s() != "call"),
        "冲刷原语体内无 call（E4 no inner call）"
    );
}

fn mem_with(pairs: &[(u32, u32)]) -> SparseDwords {
    let mut m = SparseDwords::default();
    for &(va, v) in pairs {
        m.wr(va, v);
    }
    m
}

/// 冲刷原语语义向量（期望值＝独立 python 位级参考实现 vec_ref.py「V8」）：
/// 环头读／「计数 ≤0 取反」写址五例／自环与正值释放步／node==0 回边／触顶／
/// 外部再置终止流（HookMem 规则＝U4 承载）。
#[test]
fn v8b_flush_semantics_vectors() {
    let (this, desc, node) = (0x1000u32, 0x2000u32, 0x3000u32);
    // 环头读：哨兵态 ≤0 → None；零 → None；挂起指针 >0 → Some。
    let mem = mem_with(&[(this + 4, this + 4), (this + 8, !(this + 4))]);
    assert_eq!(flush_head(this, &mem), None);
    assert_eq!(flush_head(this, &SparseDwords::default()), None);
    let mem = mem_with(&[(this + 8, desc)]);
    assert_eq!(flush_head(this, &mem), Some(desc));
    assert_eq!(
        flush_head(this, &mem_with(&[(this + 8, 0x8000_0000)])),
        None
    );
    // 哨兵态：零步出。
    let mut mem = mem_with(&[(this + 4, this + 4), (this + 8, !(this + 4))]);
    assert_eq!(
        flush_pending_chain(this, &mut mem, 64),
        FlushRun {
            released: vec![],
            skipped: 0,
            exhausted: false,
        }
    );
    // 「计数 ≤0 取反」写址五例。
    let nb = mem_with(&[
        (0x3004, 0x1000),
        (0x5004, 0x5000),
        (0x6fbf_1004, 0x6fbf_0ff0),
    ]);
    assert_eq!(release_slot_va(0x2000, 0x3000, 0xffff_dffb, &nb), 0x2004); // 自环哨兵
    assert_eq!(release_slot_va(0x2000, 0x3000, 0x5, &nb), 0x1009); // 正值
    assert_eq!(
        release_slot_va(0x6fbf_0000, 0x6fbf_1000, 0x10, &nb),
        0xffff_f024
    ); // 正值 2
    assert_eq!(release_slot_va(0x2000, 0x3000, 0x0, &nb), 0xffff_ffff); // 零
    assert_eq!(
        release_slot_va(0x2000, 0x3000, 0xffff_fff9, &nb),
        0x0000_0006
    ); // 负值（非哨兵形同式）
       // 自环释放步：写址=&desc.node；双清；计数回写 node+4。
    let mut mem = mem_with(&[(desc + 4, node), (desc + 8, !(desc + 4))]);
    assert_eq!(
        flush_release_step(desc, &mut mem),
        Some(FlushRelease {
            desc,
            node,
            slot_va: 0x2004,
            count: 0xffff_dffb,
        })
    );
    assert_eq!((mem.rd(desc + 4), mem.rd(desc + 8)), (0, 0));
    assert_eq!(mem.rd(node + 4), 0xffff_dffb);
    // 正值释放步：写址=块内槽；node 入位；计数回写。
    let mut mem = mem_with(&[(desc + 4, node), (desc + 8, 0x5), (node + 4, 0x1000)]);
    assert_eq!(
        flush_release_step(desc, &mut mem),
        Some(FlushRelease {
            desc,
            node,
            slot_va: 0x1009,
            count: 0x5,
        })
    );
    assert_eq!(mem.rd(0x1009), node);
    assert_eq!(mem.rd(node + 4), 0x5);
    assert_eq!((mem.rd(desc + 4), mem.rd(desc + 8)), (0, 0));
    // node==0：je 回边（None·描述符保持）。
    let mut mem = mem_with(&[(desc + 4, 0), (desc + 8, 0x7)]);
    assert_eq!(flush_release_step(desc, &mut mem), None);
    assert_eq!((mem.rd(desc + 4), mem.rd(desc + 8)), (0, 0x7));
    // 环·node==0 回边＋触顶。
    let mut mem = mem_with(&[(this + 8, desc), (desc + 4, 0)]);
    assert_eq!(
        flush_pending_chain(this, &mut mem, 5),
        FlushRun {
            released: vec![],
            skipped: 5,
            exhausted: true,
        }
    );
    // 环·挂起态无外部再置：释放一步后回边至触顶（环体不写 this+8＝U4）。
    let (d1, n1) = (0x2100u32, 0x3100u32);
    let mut mem = mem_with(&[(this + 8, d1), (d1 + 4, n1), (d1 + 8, !(d1 + 4))]);
    assert_eq!(
        flush_pending_chain(this, &mut mem, 4),
        FlushRun {
            released: vec![FlushRelease {
                desc: d1,
                node: n1,
                slot_va: 0x2104,
                count: 0xffff_defb,
            }],
            skipped: 3,
            exhausted: true,
        }
    );
    // 环·外部再置终止流：desc 双清写（+55 站）命中即再置 this+8→下一描述符→哨兵。
    let (d2, n2) = (0x2200u32, 0x3200u32);
    let mut hm = HookMem::default();
    hm.wr(this + 4, this + 4);
    hm.wr(this + 8, d1);
    for (d, n) in [(d1, n1), (d2, n2)] {
        hm.wr(d + 4, n);
        hm.wr(d + 8, !(d + 4));
    }
    hm.writes.clear();
    hm.rearm = vec![
        (d1 + 8, 0, this + 8, d2),
        (d2 + 8, 0, this + 8, !(this + 4)),
    ];
    let run = flush_pending_chain(this, &mut hm, 64);
    assert_eq!(
        run,
        FlushRun {
            released: vec![
                FlushRelease {
                    desc: d1,
                    node: n1,
                    slot_va: 0x2104,
                    count: 0xffff_defb,
                },
                FlushRelease {
                    desc: d2,
                    node: n2,
                    slot_va: 0x2204,
                    count: 0xffff_ddfb,
                },
            ],
            skipped: 0,
            exhausted: false,
        }
    );
    assert_eq!(hm.rd(this + 8), 0xffff_effb);
    // 写序留痕：两步各 4 写＋各一次再置。
    assert_eq!(hm.writes.len(), 10);
    assert_eq!(hm.writes[3], (d1 + 8, 0));
    assert_eq!(hm.writes[4], (this + 8, d2));
    assert_eq!(hm.writes[8], (d2 + 8, 0));
    assert_eq!(hm.writes[9], (this + 8, 0xffff_effb));
    // 步数上界防御：恰在末步后终止＝未触顶；上界后环头仍挂起＝触顶。
    let mut hm2 = HookMem::default();
    hm2.wr(this + 4, this + 4);
    hm2.wr(this + 8, d1);
    hm2.wr(d1 + 4, n1);
    hm2.wr(d1 + 8, !(d1 + 4));
    hm2.rearm = vec![(d1 + 8, 0, this + 8, !(this + 4))];
    let run1 = flush_pending_chain(this, &mut hm2, 1);
    assert_eq!(run1.released.len(), 1);
    assert!(!run1.exhausted);
    let mut hm3 = HookMem::default();
    hm3.wr(this + 8, d1);
    hm3.wr(d1 + 4, n1);
    hm3.wr(d1 + 8, !(d1 + 4));
    let run3 = flush_pending_chain(this, &mut hm3, 3);
    assert_eq!(
        (run3.released.len(), run3.skipped, run3.exhausted),
        (1, 2, true)
    );
}

// ─────────────────────────
// V9 租约元素 ctor
// ─────────────────────────

/// ctor 9 条 SEQ（`PIN(q2band9)['rep_ops']`/`['rep_hex']`）＋三字段终态数值向量
/// （vec_ref.py「V9」）＋逐句落位写序（vec_ref.py「V9 ctor 逐句写序」）。
#[test]
fn v9_lease_elem_ctor() {
    let p9 = py_var(PRB_Q2BAND9, "PIN");
    let rep: Vec<(&str, &str)> = p9
        .get("rep_ops")
        .list()
        .iter()
        .map(|i| (i.idx(0).s(), i.idx(1).s()))
        .collect();
    assert_eq!(
        rep,
        vec![
            ("lea", "eax, [ecx + 4]"),
            ("mov", "dword ptr [eax], 0"),
            ("mov", "dword ptr [eax + 4], 0"),
            ("mov", "dword ptr [eax], eax"),
            ("not", "eax"),
            ("mov", "dword ptr [ecx + 8], eax"),
            ("mov", "eax, ecx"),
            ("mov", "dword ptr [ecx], 0"),
            ("ret", ""),
        ]
    );
    let hexes: Vec<&str> = p9.get("rep_hex").list().iter().map(|x| x.s()).collect();
    assert_eq!(hexes.len(), 9);
    assert_eq!(
        hexes.iter().map(|h| h.len() / 2).sum::<usize>(),
        FARM_ELEM_CTOR_SIZE as usize
    );
    assert_eq!(p9.get("rep_sha").s(), FARM_ELEM_CTOR_SHA256);
    for (elem, node, pending) in [
        (0x6fbe_e690u32, 0x6fbe_e694u32, 0x9041_196bu32),
        (0x6fbe_e69c, 0x6fbe_e6a0, 0x9041_195f),
        (0x6fbe_f88c, 0x6fbe_f890, 0x9041_076f),
        (0x6fbf_14a0, 0x6fbf_14a4, 0x9040_eb5b),
        (0x0000_0000, 0x0000_0004, 0xffff_fffb),
    ] {
        assert_eq!(
            lease_elem_init(elem),
            LeaseElem {
                reserved: 0,
                node,
                pending,
            },
            "elem {elem:08x}"
        );
        let mut hm = HookMem::default();
        assert_eq!(lease_elem_apply(elem, &mut hm), lease_elem_init(elem));
        assert_eq!(
            (hm.rd(elem), hm.rd(elem + 4), hm.rd(elem + 8)),
            (0, node, pending)
        );
        assert!((pending as i32) < 0, "补码哨兵＝负值域 elem {elem:08x}");
    }
    // 逐句落位写序（含被覆写的中间写）。
    let e = 0x6fbe_e690u32;
    let mut hm = HookMem::default();
    lease_elem_apply(e, &mut hm);
    assert_eq!(
        hm.writes,
        vec![
            (e + 4, 0),
            (e + 8, 0),
            (e + 4, e + 4),
            (e + 8, 0x9041_196b),
            (e, 0),
        ]
    );
}

// ─────────────────────────
// V10 元素析构器回调＝先冲刷后自卸
// ─────────────────────────

/// 回调 16 条头（`PIN(q2band6)['cb_78d7e0']/['cb_7a74d0']`）：首站 call 靶＝私有
/// 冲刷原语；`je` 尾靶＝`entry+0x3b`（尾段预算 20B＋`pop esi;ret`＝61B 闭合）；
/// 分支目标站＋语义向量（vec_ref.py「V10」）。
#[test]
fn v10_elem_dtor_semantics() {
    let p6 = py_var(PRB_Q2BAND6, "PIN");
    for (key, flush) in [("cb_78d7e0", 0x6f79_47a0u32), ("cb_7a74d0", 0x6f7b_c360)] {
        let c = p6.get(key);
        let start = c.get("start").u32();
        let head = c.get("seq_head").list();
        assert_eq!(head.len(), 16);
        let mut expect_off = 0usize;
        for i in head {
            assert_eq!(i.idx(0).u32() - start, expect_off as u32, "{key} 偏移连续");
            expect_off += i.idx(1).s().len() / 2;
        }
        let at = |n: usize| -> (&str, &str) { (head[n].idx(2).s(), head[n].idx(3).s()) };
        for (n, m, o) in [
            (0usize, "push", "esi"),
            (1, "mov", "esi, ecx"),
            (3, "mov", "edx, dword ptr [esi + 4]"),
            (4, "test", "edx, edx"),
            (6, "mov", "ecx, dword ptr [esi + 8]"),
            (7, "test", "ecx, ecx"),
            (9, "not", "ecx"),
            (11, "lea", "eax, [esi + 4]"),
            (12, "sub", "eax, dword ptr [edx + 4]"),
            (13, "add", "ecx, eax"),
            (14, "mov", "dword ptr [ecx], edx"),
            (15, "mov", "ecx, dword ptr [esi + 4]"),
        ] {
            assert_eq!(at(n), (m, o), "{key} 头 #{n}");
        }
        assert_eq!(at(2).0, "call");
        assert_eq!(imm_u32(at(2).1), flush, "{key} 首站 call 靶");
        assert_eq!(imm_u32(at(5).1) - start, 0x3b, "{key} je 尾靶");
        assert_eq!(imm_u32(at(8).1), head[11].idx(0).u32(), "{key} jg→正值支");
        assert_eq!(imm_u32(at(10).1), head[14].idx(0).u32(), "{key} jmp→merge");
        // [15] 尾＝+0x27；`je` 尾靶前 20B（[16]–[19]＝3+3+7+7）；尾靶后 2B
        // （`pop esi;ret`）——与体长 61B 字节预算闭合。
        let head_end = head[15].idx(0).u32() - start + 3;
        let je_target = imm_u32(at(5).1) - start;
        assert_eq!(head_end, 0x27, "{key} 16 条头尾偏移");
        assert_eq!(je_target - head_end, 0x14, "{key} 尾靶前字节预算");
        assert_eq!(
            FARM_ELEM_DTOR_SIZE - je_target,
            2,
            "{key} 尾靶后 pop esi;ret"
        );
        assert_eq!(c.get("callees").list().len(), 1);
    }
    let (this, desc, node, n1) = (0x1000u32, 0x2000u32, 0x3000u32, 0x3100u32);
    // (a) 哨兵态 this：冲刷零步；自卸＝自环释放。
    let mut mem = mem_with(&[(this + 4, n1), (this + 8, !(this + 4))]);
    assert_eq!(
        elem_dtor_step(this, &mut mem, 64),
        ElemDtorTrace {
            flush: FlushRun {
                released: vec![],
                skipped: 0,
                exhausted: false,
            },
            self_release: Some(FlushRelease {
                desc: this,
                node: n1,
                slot_va: this + 4,
                count: 0xffff_effb,
            }),
        }
    );
    assert_eq!((mem.rd(this + 4), mem.rd(this + 8)), (0, 0));
    assert_eq!(mem.rd(n1 + 4), 0xffff_effb);
    // (b) 挂起态 desc＋外部再置→哨兵：先冲刷（1 步）后自卸；全程写序 9。
    let mut hm = HookMem::default();
    hm.wr(this + 4, n1);
    hm.wr(this + 8, desc);
    hm.wr(desc + 4, node);
    hm.wr(desc + 8, !(desc + 4));
    hm.writes.clear();
    hm.rearm = vec![(desc + 8, 0, this + 8, !(this + 4))];
    let trace = elem_dtor_step(this, &mut hm, 64);
    assert_eq!(
        trace,
        ElemDtorTrace {
            flush: FlushRun {
                released: vec![FlushRelease {
                    desc,
                    node,
                    slot_va: desc + 4,
                    count: 0xffff_dffb,
                }],
                skipped: 0,
                exhausted: false,
            },
            self_release: Some(FlushRelease {
                desc: this,
                node: n1,
                slot_va: this + 4,
                count: 0xffff_effb,
            }),
        }
    );
    assert_eq!(
        hm.writes,
        vec![
            (0x2004, 0x3000),
            (0x3004, 0xffff_dffb),
            (0x2004, 0),
            (0x2008, 0),
            (0x1008, 0xffff_effb),
            (0x1004, 0x3100),
            (0x3104, 0xffff_effb),
            (0x1004, 0),
            (0x1008, 0),
        ]
    );
    assert_eq!((hm.rd(this + 4), hm.rd(this + 8)), (0, 0));
    // (c) node==0：冲刷零步；自卸 je 空退（this+8 保持）。
    let mut mem = mem_with(&[(this + 8, !(this + 4))]);
    assert_eq!(
        elem_dtor_step(this, &mut mem, 64),
        ElemDtorTrace {
            flush: FlushRun {
                released: vec![],
                skipped: 0,
                exhausted: false,
            },
            self_release: None,
        }
    );
    assert_eq!(mem.rd(this + 8), 0xffff_effb);
}

// ─────────────────────────
// V11 对照面：E-0071 池原语三体
// ─────────────────────────

/// 对照面（R241 ③）：E-0071 池原语三体 extent/kind＝`PIN(q2band9)['pool3']`——
/// 池 ctx+8＝inc/dec 计数器，与租约元素 +8＝补码哨兵两形对照。
#[test]
fn v11_pool_contrast() {
    let p9 = py_var(PRB_Q2BAND9, "PIN");
    let pool3 = p9.get("pool3").list();
    assert_eq!(pool3.len(), 3);
    assert_eq!(E0071_POOL_PRIMITIVES.len(), 3);
    for (p, (va, size, insns, kind)) in pool3.iter().zip(E0071_POOL_PRIMITIVES) {
        assert_eq!(va, p.get("pool").u32(), "池原语 {va:08x}");
        assert_eq!(size, p.get("size").u32(), "池原语 {va:08x} 体长");
        assert_eq!(insns, p.get("count").u32(), "池原语 {va:08x} 指令数");
        assert_eq!(kind, p.get("kind").s(), "池原语 {va:08x} 尾形");
    }
    assert_eq!(
        E0071_POOL_PRIMITIVES.map(|x| x.0),
        [0x6f04_d0f0, 0x6f04_d150, 0x6f04_d1f0]
    );
}
