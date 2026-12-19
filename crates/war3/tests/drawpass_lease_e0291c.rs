//! E-0291 消费刀验收（批次 c·RENDER-LEASETASK-W 写码窗·2026-12-20·台账 R246）：
//! q2 租约任务域产品模型纯层（`war3::render::drawpass::q2_lease`）——
//! lease_exec_big 七臂提交执行＋owner_pre 分态清理＋task_lookup 链走查。
//!
//! 权威面＝`docs/evidence/e0291.md` 取证注记十五（R244·三主体 own-body 全 SEQ＋lock
//! 二层＋subobj ctor＋锁域辅助面形状登记＋elem_dtor 复读互证＋drain 裁定）＋取证注记
//! 十四（R243·ctx 三槽首 0x6fbef824 既档 join）；承接＝取证注记十一–十三（R239–R241·
//! 租约元素布局／哨兵编码·`drawpass_farm_e0291b` 已消费面）。
//!
//! 验收向量（抄录检查计数）：
//! - 摘要 `evidence/summaries/render-q2lease-ev.txt`（73/73·双跑同哈希·LF 归一
//!   sha256 钉）；
//! - **在档探针 PIN 表＝契约源**（tr-render 可写刀行验收口径「probe_render_
//!   q2lease_ev.py --check 对拍同哈希」的机械引用形）：本套件运行时解析
//!   `evidence/parsers/probe_render_q2lease_ev.py` 的 `PIN = {...}` 行（Python 字面量
//!   子集解析器＝机械引用·零手抄；先例 `drawpass_farm_e0291b.rs` 同形——解析器现
//!   双份＝tests/common 公共化候选·归归属窗顺手消化）；
//! - 语义向量＝独立 python 位级参考实现产出（`.local/render-leasetask-w-r246/
//!   vec_ref.py`·与 Rust 模型零共享代码），七码门合法域／owner_pre 分态全域／
//!   task_lookup 六场景期望逐值钉。
//!
//! 钉值机械引用／模型逐句转录；期望值绝不取自本实现输出；消费窗零 REA job；
//! 全量未跑（多窗口令）。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use war3::render::drawpass::q2_farm::{DwordMem, SparseDwords};
use war3::render::drawpass::q2_lease::{
    arm_index, arm_of, lease_exec_plan, lease_sparse_mem, owner_pre_branch, owner_pre_plan,
    task_lookup_walk, type_dispatch, LeaseArm, LeaseExecInputs, LeaseExecStep, OwnerPreBranch,
    OwnerPreStep, FN_ARM1_SUBMIT, FN_ARM4B_CALL, FN_ARM5_QUERY, FN_ATOMIC_DEC, FN_CB_A260,
    FN_CB_A610, FN_CHKSTK, FN_CLN_0310, FN_CLN_72F0, FN_CLN_73B0, FN_CLN_73E0, FN_CLN_78E0,
    FN_CLN_7AE0, FN_CS_ENTER_WRAP, FN_CS_EXIT_WRAP, FN_ELEM_DTOR_7590, FN_FLUSH_CTX, FN_FLUSH_SELF,
    FN_FMT_FORMAT, FN_LEASE_EXEC, FN_LOCK_ENTER_L2, FN_LOCK_ENTER_SHELL, FN_LOCK_EXIT_L2,
    FN_LOCK_EXIT_SHELL, FN_OBJ_A, FN_OBJ_B, FN_OWNER_PRE, FN_POOL_DRAIN, FN_REG_REGISTER,
    FN_SECURITY_CHECK, FN_SIXARG, FN_SUBOBJ_CTOR, FN_TASK_LOOKUP, FN_UNHASH, LEASE_EXEC_CALLERS,
    LEASE_IAT, LEASE_JTABLE_VA, LEASE_JUMP_TABLE_ARMS, LEASE_REG_CTX, LOCK_AUX_TABLE, LOCK_CENSUS,
    OWNER_PRE_CALLERS, Q2_LEASE_BODIES, TASK_LOOKUP_CALLERS,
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
    let line = format!("[SELF-CHECK ALL PASS] {total}/{total}");
    assert!(text.lines().any(|l| l == line), "{rel} 缺计数行 {line:?}");
}

// ─────────────────────────
// Python 字面量子集解析器（在档探针 PIN 行的机械引用面·与
// drawpass_farm_e0291b.rs 同形——公共化候选）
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

    fn list(&self) -> &[Py] {
        let Py::List(v) = self else {
            panic!("期望 list，实际 {self:?}")
        };
        v
    }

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

fn pin() -> Py {
    py_var("evidence/parsers/probe_render_q2lease_ev.py", "PIN")
}

/// PIN bodies 逐行形 `(名, 起, 止, 体长, 指令数, 尾形, sha, rets)`。
fn body_tuple<'a>(
    pin: &'a Py,
    name: &str,
) -> (
    &'a Py,
    &'a Py,
    &'a Py,
    &'a Py,
    &'a Py,
    &'a Py,
    &'a Py,
    Vec<u32>,
) {
    let b = pin.get("bodies").get(name);
    (
        b.get("start"),
        b.get("end"),
        b.get("size"),
        b.get("insns"),
        b.get("kind"),
        b.get("sha"),
        b.get("rets"),
        b.get("rets").list().iter().map(|v| v.u32()).collect(),
    )
}

/// PIN seq 站查询：体内字节偏移→`(hex, mnem, op_str)`。
fn seq_at<'a>(pin: &'a Py, body: &str, off: u32) -> (String, String, String) {
    let seq = pin.get("bodies").get(body).get("seq").list();
    let hit = seq
        .iter()
        .find(|t| t.idx(0).i64() == off as i64)
        .unwrap_or_else(|| panic!("{body} seq 缺站 {off}"));
    (
        hit.idx(1).s().to_string(),
        hit.idx(2).s().to_string(),
        hit.idx(3).s().to_string(),
    )
}

impl Py {
    fn idx(&self, i: usize) -> &Py {
        &self.list()[i]
    }
}

/// callee 断言：站指令＝`call <va>`。
fn assert_call(pin: &Py, body: &str, off: u32, va: u32, tag: &str) {
    let (_h, m, o) = seq_at(pin, body, off);
    assert_eq!(m, "call", "{tag}@{off} 非 call 站");
    let want = format!("{va:#x}");
    assert!(o.ends_with(&want), "{tag}@{off} op_str={o:?} 尾非 {want}");
}

// ─────────────────────────
// V1 摘要钉
// ─────────────────────────

#[test]
fn v1_summary_pin() {
    summary_pin(
        "evidence/summaries/render-q2lease-ev.txt",
        7614,
        "9000cd23cee956aec01b6f5e565e2eb3e5b29169f5525ea0016683e6a01949ea",
        73,
    );
    // 探针自身身份（登记 sha256）
    let p = read_repo("evidence/parsers/probe_render_q2lease_ev.py");
    assert_eq!(
        hex32(&common::sha256(&p)),
        "43bf57df1600fc7167836dc59c21e9316449abe7dfb1a068f3b60aad880149f4",
        "探针 sha256（登记值）"
    );
    // PIN['dll_sha']＝基准身份（e04d1716…0c3a）
    assert_eq!(
        pin().get("dll_sha").s(),
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
    );
}

// ─────────────────────────
// V2 体表对 PIN bodies
// ─────────────────────────

#[test]
fn v2_bodies_vs_pin() {
    let p = pin();
    // 8 体全字段：PIN 读数→产品表行恒等
    for (name, start, end, size, insns, kind, sha, rets) in &Q2_LEASE_BODIES {
        let (ps, pe, psz, pins, pk, psha, _, prets) = body_tuple(&p, name);
        assert_eq!(ps.u32(), *start, "{name} start");
        assert_eq!(pe.u32(), *end, "{name} end");
        assert_eq!(psz.u32(), *size, "{name} size");
        assert_eq!(pins.u32(), *insns, "{name} insns");
        assert_eq!(pk.s(), *kind, "{name} kind");
        assert_eq!(psha.s(), *sha, "{name} sha256");
        assert_eq!(&prets, rets, "{name} rets");
    }
    // 身份常量＝表行锚
    assert_eq!(FN_LEASE_EXEC, 0x6f7a_f0a0);
    assert_eq!(FN_OWNER_PRE, 0x6f7b_8390);
    assert_eq!(FN_TASK_LOOKUP, 0x6f7b_87e0);
    assert_eq!(FN_LOCK_ENTER_L2, 0x6f15_8610);
    assert_eq!(FN_LOCK_EXIT_L2, 0x6f15_86d0);
    assert_eq!(FN_SUBOBJ_CTOR, 0x6f15_74a0);
    assert_eq!(FN_ELEM_DTOR_7590, 0x6f7a_7590);
    assert_eq!(FN_POOL_DRAIN, 0x6f04_d0f0);
    // 对照面 join：elem_dtor／drain 与 q2_farm 既档表同体（零重复建表）
    assert!(war3::render::drawpass::q2_farm::Q2_FARM_ELEM_DTORS
        .iter()
        .any(|d| d.entry == FN_ELEM_DTOR_7590 && d.flush == 0x6f7b_c440));
    assert!(war3::render::drawpass::q2_farm::E0071_POOL_PRIMITIVES
        .iter()
        .any(|(va, _, _, _)| *va == FN_POOL_DRAIN));
    // GS 帧锚：chkstk/cookie/GS 检查三站（PIN st_lease frame_size=站3·chkstk_call=站8）
    let st = p.get("st_lease");
    assert_eq!(st.get("frame_size").u32(), 3);
    assert_eq!(st.get("chkstk_call").u32(), 8);
    assert_eq!(st.get("cookie_read").u32(), 13);
    assert_eq!(st.get("tail_gs_check").u32(), 747);
    assert_call(&p, "lease_exec", 8, FN_CHKSTK, "chkstk_call");
    assert_call(&p, "lease_exec", 747, FN_SECURITY_CHECK, "tail_gs_check");
    let (_h, _m, o13) = seq_at(&p, "lease_exec", 13);
    assert!(o13.contains("0x6fb6a774"), "cookie 读站 op_str={o13:?}");
    // lease seq 站序闭合：末站 byte_off+hex/2 == 体长
    let le = p.get("bodies").get("lease_exec");
    let seq = le.get("seq").list();
    let last = seq.last().unwrap();
    assert_eq!(
        last.idx(0).u32() + (last.idx(1).s().len() / 2) as u32,
        le.get("size").u32()
    );
}

// ─────────────────────────
// V3 类型特判＋七码门＋跳表
// ─────────────────────────

#[test]
fn v3_type_dispatch_and_jtable() {
    let p = pin();
    let st = p.get("st_lease");
    // 类型特判链：PIN ebx {分支名: (站 VA, 立即数值)}（站 VA−体基＝seq 站号）
    let le_base = p.get("bodies").get("lease_exec").get("start").u32();
    let ebx = st.get("ebx");
    let cases = [
        ("t7", 7u32, 0x35u32, 66u32),
        ("t8", 8, 0x33, 59),
        ("t9", 9, 1, 52),
        ("default", 0x1234, 0x2d, 45),
    ];
    for (key, t, cc, off) in cases {
        let pair = ebx.get(key).list();
        let va = pair[0].u32();
        let imm = pair[1].u32();
        assert_eq!(va - le_base, off, "ebx[{key}] 站号");
        let (_h, _m, o) = seq_at(&p, "lease_exec", off);
        // capstone 小立即数十进制渲染／hex 渲染双形归一（机器读数为准）
        let tail = o.rsplit(", ").next().unwrap_or("");
        let got = if let Some(h) = tail.strip_prefix("0x") {
            u64::from_str_radix(h, 16)
                .unwrap_or_else(|e| panic!("ebx[{key}] imm 解析 {tail:?}：{e}"))
        } else {
            tail.parse()
                .unwrap_or_else(|e| panic!("ebx[{key}] imm 解析 {tail:?}：{e}"))
        };
        assert_eq!(got, cc as u64, "ebx[{key}] imm 站 {o:?}");
        assert_eq!(imm, cc, "ebx[{key}] PIN 立即数");
        if key != "default" {
            assert_eq!(type_dispatch(t), (cc, t == 9), "type_dispatch({t})");
        } else {
            assert_eq!(type_dispatch(0x1234), (cc, false));
        }
    }
    // sete cl 站＝cmp ebx,1 之后（站 76/79）
    assert_eq!(st.get("sete").u32(), 79);
    let (_h, m76, o76) = seq_at(&p, "lease_exec", 76);
    assert_eq!(m76, "cmp");
    assert!(o76.contains("ebx, 1"), "cl 旗条件站 {o76:?}");
    // 七码门三站：add 0x7fffffff／cmp 6／ja
    assert_eq!(st.get("ob_add").u32(), 82);
    assert_eq!(st.get("ob_cmp").u32(), 87);
    assert_eq!(st.get("ob_ja").u32(), 90);
    let (_h, _m, o82) = seq_at(&p, "lease_exec", 82);
    assert!(o82.contains("0x7fffffff"), "门加法站 {o82:?}");
    let (_h, _m, o87) = seq_at(&p, "lease_exec", 87);
    assert!(o87.contains(", 6"), "门比较站 {o87:?}");
    let (_h, _m, o90) = seq_at(&p, "lease_exec", 90);
    assert!(o90.contains("0x6f7af362"), "ja 靶＝共享收尾 {o90:?}");
    // 跳表：VA＋七靶（PIN 十进制→u32）＋jmp_tbl 站
    assert_eq!(LEASE_JTABLE_VA, st.get("jtable_va").u32());
    let arms: Vec<u32> = st.get("jtable").list().iter().map(|v| v.u32()).collect();
    assert_eq!(&arms, &LEASE_JUMP_TABLE_ARMS);
    assert_eq!(arms.len(), 7);
    let rels = [103u32, 523, 706, 546, 443, 473, 653];
    for (i, r) in rels.iter().enumerate() {
        assert_eq!(arms[i] - le_base, *r, "arm{i} rel");
    }
    let (_h, _m, o96) = seq_at(&p, "lease_exec", 96);
    assert!(o96.contains("0x6f7af398"), "jmp 表站 {o96:?}");
    // 产品 arm_index/arm_of 位形（vec_ref 参考：合法域 [0x80000001,0x80000007]→0..6）
    for k in 0..=6u32 {
        assert_eq!(arm_index(0x8000_0001 + k), Some(k as u8));
    }
    for c in [1u32, 2, 3, 4, 5, 6, 7, 0, u32::MAX] {
        assert_eq!(arm_index(c), None);
    }
    assert_eq!(arm_of(0x8000_0001), Some(LeaseArm::Type1));
    assert_eq!(arm_of(0x8000_0002), Some(LeaseArm::Type2));
    assert_eq!(arm_of(0x8000_0003), Some(LeaseArm::Type3));
    assert_eq!(arm_of(0x8000_0004), Some(LeaseArm::Type4));
    assert_eq!(arm_of(0x8000_0005), Some(LeaseArm::Type5));
    assert_eq!(arm_of(0x8000_0006), Some(LeaseArm::Type6));
    assert_eq!(arm_of(0x8000_0007), Some(LeaseArm::Type7));
    assert_eq!(arm_of(1), None);
}

// ─────────────────────────
// V4 七臂 callee 站序（PIN st_lease arm* 键→seq 指令→产品常量恒等）
// ─────────────────────────

#[test]
fn v4_arms_station_order() {
    let p = pin();
    let st = p.get("st_lease");
    // 臂0：三 memset {n 站 120/173/199·call 站 168/194/220}＋'game'＋格式化＋回调
    let a0 = st.get("arm0");
    for off in a0.get("memset_n").list() {
        let (_h, _m, o) = seq_at(&p, "lease_exec", off.u32());
        assert!(o.contains("0x103"), "memset n 站 {o:?}");
    }
    for off in a0.get("memset_call").list() {
        assert_call(&p, "lease_exec", off.u32(), 0x6f77_16ba, "memset thunk");
    }
    let gi = a0.get("game_imm").u32();
    assert_eq!(seq_at(&p, "lease_exec", gi).0, "b9656d6167");
    assert_eq!(a0.get("fmt_va").u32(), FN_FMT_FORMAT);
    assert_call(
        &p,
        "lease_exec",
        a0.get("fmt_call").u32(),
        FN_FMT_FORMAT,
        "fmt_call",
    );
    assert_call(&p, "lease_exec", a0.get("cb_call").u32(), FN_CB_A260, "cb0");
    assert_eq!(
        a0.get("cb_site").u32() - p.get("bodies").get("lease_exec").get("start").u32(),
        369
    );
    // [edi+0x28] 同域四站
    let reads: Vec<u32> = a0.get("p28_reads").list().iter().map(|v| v.u32()).collect();
    assert_eq!(reads, [103, 529, 587, 694]);
    for r in &reads {
        let (_h, _m, o) = seq_at(&p, "lease_exec", *r);
        assert!(o.contains("[edi + 0x28]"), "p28 站 {r} {o:?}");
    }
    // 臂1/4b/5/回调/六参/冲刷 callee 站（PIN 键→产品常量恒等）
    assert_call(
        &p,
        "lease_exec",
        st.get("arm1").get("cal7590").u32(),
        FN_ARM1_SUBMIT,
        "arm1",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm4b").get("cal6530").u32(),
        FN_ARM4B_CALL,
        "arm4b",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm5").get("cal6110").u32(),
        FN_ARM5_QUERY,
        "arm5",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm5").get("cb_a610").u32(),
        FN_CB_A610,
        "cb5",
    );
    for off in st.get("cal7410").list() {
        assert_call(&p, "lease_exec", off.u32(), FN_SIXARG, "sixarg");
    }
    assert_call(
        &p,
        "lease_exec",
        st.get("arm3").get("c660").u32(),
        FN_FLUSH_CTX,
        "c660",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm3").get("flush9e80").u32(),
        FN_FLUSH_SELF,
        "c9e80",
    );
    let (_h, _m, o618) = seq_at(&p, "lease_exec", st.get("arm3").get("c618").u32());
    assert!(o618.contains("[esi + 0x618]"), "冲刷 ctx 站 {o618:?}");
    let (_h, _m, o620) = seq_at(&p, "lease_exec", st.get("arm3").get("c620_read").u32());
    assert!(o620.contains("[esi + 0x620]"), "冲刷计数门站 {o620:?}");
    // 位门两站：shr eax,1＋and 1（臂3/6 同构）
    for off in st.get("bit_gates").list() {
        let (h, m, _o) = seq_at(&p, "lease_exec", off.u32());
        assert_eq!((h.as_str(), m.as_str()), ("d1e8", "shr"), "位门站");
    }
    // 公共收尾段三站（EnterCS@712／注册@723／LeaveCS@734）＋注册 ctx
    assert_call(
        &p,
        "lease_exec",
        st.get("arm4").get("lock_enters").idx(2).u32(),
        FN_CS_ENTER_WRAP,
        "tail enter",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm4").get("lock_exits").idx(2).u32(),
        FN_CS_EXIT_WRAP,
        "tail exit",
    );
    assert_call(&p, "lease_exec", 723, FN_REG_REGISTER, "reg");
    let (_h, _m, o718) = seq_at(&p, "lease_exec", 718);
    assert!(
        o718.contains(&format!("{LEASE_REG_CTX:#x}")),
        "注册 ctx 站 {o718:?}"
    );
    let (_h, m717, o717) = seq_at(&p, "lease_exec", 717);
    assert_eq!(_h, "57");
    assert_eq!(m717, "push");
    assert_eq!(o717, "edi");
    // 共享锁段三站（EnterCS@401／写码@416／对象@422）＋写码槽
    assert_call(
        &p,
        "lease_exec",
        st.get("arm4").get("lock_enters").idx(0).u32(),
        FN_CS_ENTER_WRAP,
        "seg enter",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm4").get("lock_exits").idx(0).u32(),
        FN_CS_EXIT_WRAP,
        "seg exit",
    );
    assert_call(
        &p,
        "lease_exec",
        st.get("arm4").get("be45b0").u32(),
        FN_OBJ_A,
        "be45b0",
    );
    let (_h, _m, o416) = seq_at(&p, "lease_exec", st.get("arm4").get("f400_write").u32());
    assert!(o416.contains("[esi + 0x400]"), "写码站 {o416:?}");
    // cmove 细化两站（臂0 fmt≠1 支）
    let a4 = st.get("arm4");
    let (_h, _m, o379) = seq_at(&p, "lease_exec", a4.get("cmp5").u32());
    assert!(o379.contains("eax, 5"), "cmp5 站 {o379:?}");
    let (_h, m392, _o392) = seq_at(&p, "lease_exec", a4.get("cmove35").u32());
    assert_eq!(m392, "cmove");
    // 七臂计划：PIN 站序语义→产品计划形状机械对拍（合臂＝机读门的显式输入）
    let plan_t3 = lease_exec_plan(&LeaseExecInputs {
        code: 0x8000_0003,
        task_type: 5,
        obj_nonzero: true,
        fmt_result: 1,
        bit: 0,
        flush_count: 0,
        domain_nonzero: true,
        arm5_eq1: false,
    });
    assert_eq!(
        plan_t3,
        vec![LeaseExecStep::SharedTail],
        "臂2＝臂内空直落公共收尾"
    );
    let plan_oob = lease_exec_plan(&LeaseExecInputs {
        code: 1,
        ..lease_exec_inputs_default()
    });
    assert_eq!(plan_oob, vec![LeaseExecStep::SharedTail], "越界码 ja 同靶");
}

fn lease_exec_inputs_default() -> LeaseExecInputs {
    LeaseExecInputs {
        code: 0x8000_0001,
        task_type: 5,
        obj_nonzero: true,
        fmt_result: 1,
        bit: 0,
        flush_count: 0,
        domain_nonzero: true,
        arm5_eq1: false,
    }
}

// ─────────────────────────
// V5 owner_pre 分态门
// ─────────────────────────

#[test]
fn v5_owner_pre_state_gates() {
    let p = pin();
    let so = p.get("st_owner");
    // 五 cmp 门站指令（机读形）
    let want = [
        (56u32, "eax, 2"),
        (61, "eax, 5"),
        (93, "eax, 7"),
        (98, "eax, 8"),
        (103, "eax, 0xb"),
    ];
    let gates: Vec<u32> = so.get("gates").list().iter().map(|v| v.u32()).collect();
    assert_eq!(gates, [56, 61, 93, 98, 103]);
    for (off, frag) in want {
        assert!(gates.contains(&off), "gate {off} 在键");
        let (_h, _m, o) = seq_at(&p, "owner_pre", off);
        assert!(o.contains(frag), "gate@{off} 期望含 {frag:?} 实 {o:?}");
    }
    // 72f0 支 push 序（6×0＋[esi+0x400]＝七参·cdecl 右到左首参字符码；站 66..78）
    let op_seq = p.get("bodies").get("owner_pre").get("seq").list();
    let pushes: Vec<String> = op_seq
        .iter()
        .filter(|t| {
            let off = t.idx(0).u32();
            (60..=86).contains(&off) && t.idx(2).s() == "push"
        })
        .map(|t| t.idx(3).s().to_string())
        .collect();
    let want_pushes: Vec<String> = ["0", "0", "0", "0", "0", "0", "dword ptr [esi + 0x400]"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(pushes, want_pushes, "72f0 七参 push 序");
    // 分态支 callee 站恒等
    assert_call(
        &p,
        "owner_pre",
        so.get("cln72f0").u32(),
        FN_CLN_72F0,
        "72f0",
    );
    assert_call(&p, "owner_pre", 112, FN_CLN_73B0, "73b0");
    assert_call(&p, "owner_pre", 125, FN_CLN_78E0, "78e0");
    assert_call(&p, "owner_pre", 138, FN_CLN_73E0, "73e0");
    assert_call(&p, "owner_pre", 147, FN_CLN_0310, "0310");
    assert_call(&p, "owner_pre", 175, FN_CLN_7AE0, "7ae0");
    assert_call(&p, "owner_pre", 190, FN_OBJ_A, "obj_a");
    assert_call(&p, "owner_pre", 201, FN_OBJ_B, "obj_b");
    assert_call(&p, "owner_pre", 10, FN_CS_ENTER_WRAP, "owner enter");
    assert_call(&p, "owner_pre", 222, FN_CS_EXIT_WRAP, "owner exit");
    assert_call(&p, "owner_pre", 31, FN_TASK_LOOKUP, "lookup call");
    // 72f0 支 jmp@91 跳过 73e0 段（靶＝143 push 0）
    let (_h, _m, o91) = seq_at(&p, "owner_pre", 91);
    assert!(o91.contains("0x6f7b841f"), "72f0 jmp 靶 {o91:?}");
    let (_h, m143, _o143) = seq_at(&p, "owner_pre", 143);
    assert_eq!(m143, "push", "jmp@91 直落站＝push 0（0310 实参）");
    // 域门站与对象清零站
    let (_h, _m, o152) = seq_at(&p, "owner_pre", 152);
    assert!(o152.contains("[esi + 0x630]"), "域门站 {o152:?}");
    let (_h, _m, o206) = seq_at(&p, "owner_pre", 206);
    assert!(o206.contains("[esi + 0x414]"), "对象清零站 {o206:?}");
    // 分态支全域（vec_ref 参考期望 v=0..13）
    use OwnerPreBranch as B;
    let expect = [
        (0, B::Zero),
        (1, B::Fallthrough),
        (2, B::Cln72f0),
        (3, B::Cln72f0),
        (4, B::Cln72f0),
        (5, B::Fallthrough),
        (6, B::Fallthrough),
        (7, B::Cln78e0),
        (8, B::Cln78e0),
        (9, B::Fallthrough),
        (10, B::Fallthrough),
        (0xb, B::Cln73b0),
        (12, B::Fallthrough),
        (13, B::Fallthrough),
    ];
    for (v, b) in expect {
        assert_eq!(owner_pre_branch(v), b, "v={v}");
    }
    // 计划形状：72f0 支跳过 TailArg73e0（机读精化形）；v==0 支直达域门
    use OwnerPreStep as S;
    let p72 = owner_pre_plan(3, false, false, false);
    assert!(
        matches!(
            p72.as_slice(),
            [S::EnterLock, S::StateGate, S::Cln72f0, S::Call0310, ..]
        ),
        "72f0 支无 TailArg73e0"
    );
    assert!(!p72.contains(&S::TailArg73e0));
    let p0 = owner_pre_plan(0, false, false, false);
    assert!(
        !p0.contains(&S::TailArg73e0) && !p0.contains(&S::Call0310),
        "v==0 支直达域门"
    );
    let p8 = owner_pre_plan(8, false, false, false);
    assert!(matches!(
        p8.as_slice(),
        [
            S::EnterLock,
            S::StateGate,
            S::Cln78e0,
            S::TailArg73e0,
            S::Call0310,
            ..
        ]
    ));
    // caller 表（R244 原钉承载）：站址恒等；host 原钉 0x6f7abd5c＝R245② 已勘正
    // 伪宿主（勘正承载见 v8/v9——产品表 host 为真身 0x6f7abce0，历史原钉不回改）
    let callers: Vec<(u32, u32)> = so
        .get("callers")
        .list()
        .iter()
        .map(|c| (c.get("site").u32(), c.get("host").u32()))
        .collect();
    assert_eq!(callers[0], OWNER_PRE_CALLERS[0]);
    assert_eq!(callers[1].0, OWNER_PRE_CALLERS[1].0);
    assert_eq!(callers[1].1, 0x6f7a_bd5c, "R244 原钉（伪宿主·历史承载）");
}

// ─────────────────────────
// V6 task_lookup 站序与走查
// ─────────────────────────

#[test]
fn v6_task_lookup_walk() {
    let p = pin();
    let st = p.get("st_task");
    // 关键站指令恒等（站号→seq 指令→callee）
    assert_call(
        &p,
        "task_lookup",
        st.get("dec_gate").u32(),
        FN_ATOMIC_DEC,
        "atomic dec",
    );
    assert_call(
        &p,
        "task_lookup",
        st.get("lock_enter").u32(),
        FN_LOCK_ENTER_SHELL,
        "lock enter shell",
    );
    assert_call(
        &p,
        "task_lookup",
        st.get("empty_unlock").u32(),
        FN_LOCK_EXIT_SHELL,
        "empty unlock",
    );
    assert_call(
        &p,
        "task_lookup",
        st.get("lock_exit").u32(),
        FN_LOCK_EXIT_SHELL,
        "hit unlock",
    );
    assert_call(
        &p,
        "task_lookup",
        st.get("unhash").u32(),
        FN_UNHASH,
        "unhash",
    );
    // 链环三站：匹配 cmp [esi+0xc]／next [esi+8]／jg 回边
    let (_h, _m, o66) = seq_at(&p, "task_lookup", st.get("match_cmp").u32());
    assert!(o66.contains("[esi + 0xc]"), "匹配站 {o66:?}");
    let (_h, _m, o71) = seq_at(&p, "task_lookup", st.get("next_read").u32());
    assert!(o71.contains("[esi + 8]"), "next 站 {o71:?}");
    assert_eq!(st.get("loop_back").u32(), 76);
    // 命中门 [esi+0x10]／vt[0] 站
    let (_h, _m, o99) = seq_at(&p, "task_lookup", st.get("match_gate").u32());
    assert!(o99.contains("[esi + 0x10]"), "门站 {o99:?}");
    assert_eq!(st.get("vt0_call").u32(), 140);
    let (_h, m140, o140) = seq_at(&p, "task_lookup", 140);
    assert_eq!(
        (m140.as_str(), o140.as_str()),
        ("call", "dword ptr [edx]"),
        "vt[0] 虚回调"
    );
    // 双 ret 站（PIN rets=[96,150]）
    assert_eq!(
        p.get("bodies").get("task_lookup").get("rets").list().len(),
        2
    );
    // 全局 ctx：owner_pre lookup_ctx 站＝mov ecx,0x6fbef820；task_lookup 本体锚＝
    // add esi,4@34（esi=ctx+4＝0x6fbef824·R243 既档三槽首）
    let (_h, _m, o26) = seq_at(&p, "owner_pre", p.get("st_owner").get("lookup_ctx").u32());
    assert!(o26.contains("0x6fbef820"), "全局 ctx 站 {o26:?}");
    let (_h, _m, o34) = seq_at(&p, "task_lookup", 34);
    assert!(o34.contains("esi, 4"), "ctx+4 锚站 {o34:?}");
    // 走查六场景（vec_ref 位级参考期望）
    // A busy
    let mut m = lease_sparse_mem();
    m.wr(0x2000 + 0xc, 0xabcd);
    m.wr(0x2000 + 0x10, 2);
    let tr = task_lookup_walk(0x2000, &mut m);
    assert!(tr.busy && tr.ret == 0 && tr.dec_wrote == 1);
    // B 空 key（未取锁）
    let mut m = lease_sparse_mem();
    m.wr(0x2100 + 0xc, 0);
    m.wr(0x2100 + 0x10, 1);
    let tr = task_lookup_walk(0x2100, &mut m);
    assert!(tr.empty_key && tr.ret == 0);
    // C 空链
    let mut m = SparseDwords::default();
    m.wr(0x2200 + 0xc, 7);
    m.wr(0x2200 + 0x10, 1);
    let tr = task_lookup_walk(0x2200, &mut m);
    assert!(tr.empty_chain && tr.ret == 0);
    // D 未命中
    let (n1, n2) = (0x3000u32, 0x3100u32);
    let mut m = SparseDwords::default();
    m.wr(0x2300 + 0xc, 9);
    m.wr(0x2300 + 0x10, 1);
    m.wr(0x6fbe_f824 + 0x34, n1);
    m.wr(n1 + 8, n2);
    m.wr(n1 + 0xc, 1);
    m.wr(n2 + 8, 0);
    m.wr(n2 + 0xc, 2);
    let tr = task_lookup_walk(0x2300, &mut m);
    assert!(tr.miss && tr.ret == 0);
    // E 命中门非零
    let n = 0x3200u32;
    let mut m = SparseDwords::default();
    m.wr(0x2400 + 0xc, 5);
    m.wr(0x2400 + 0x10, 1);
    m.wr(0x6fbe_f824 + 0x34, n);
    m.wr(n + 0xc, 5);
    m.wr(n + 0x10, 3);
    let tr = task_lookup_walk(0x2400, &mut m);
    assert!(tr.gate_nonzero && tr.ret == 0);
    // F 命中注销＋vt[0]
    let n = 0x3300u32;
    let mut m = SparseDwords::default();
    m.wr(0x2500 + 0xc, 5);
    m.wr(0x2500 + 0x10, 1);
    m.wr(0x6fbe_f824 + 0x34, n);
    m.wr(0x6fbe_f824, 0x6fbe_f900);
    m.wr(0x6fbe_f900, FN_UNHASH);
    m.wr(n + 0xc, 5);
    m.wr(n + 0x10, 0);
    let tr = task_lookup_walk(0x2500, &mut m);
    assert!(tr.unhashed && tr.ret == 1);
    assert_eq!(tr.vt0, Some((0x6fbe_f824, 0x6fbe_f900, FN_UNHASH, n)));
    // caller 表（R244 原钉承载·勘正分轨见 v8）
    let callers: Vec<(u32, u32)> = st
        .get("callers")
        .list()
        .iter()
        .map(|c| (c.get("site").u32(), c.get("host").u32()))
        .collect();
    assert_eq!(callers[0].0, TASK_LOOKUP_CALLERS[0].0);
    assert_eq!(callers[0].1, 0x6f7a_bd5c, "R244 原钉（伪宿主·历史承载）");
    assert_eq!(callers[1], TASK_LOOKUP_CALLERS[1]);
}

// ─────────────────────────
// V7 锁域辅助面＋census＋IAT
// ─────────────────────────

#[test]
fn v7_lock_aux_census_iat() {
    let p = pin();
    // aux 按 VA 去重（cmpxchg_a70/atomic_slow_a20 同体 0x6f157a20 双键）
    let aux = p.get("aux");
    let items = match aux {
        Py::Dict(d) => d.clone(),
        _ => panic!("aux 非 dict"),
    };
    let mut seen: Vec<(u32, u32, u32, String, String)> = Vec::new();
    for (k, v) in &items {
        let va = v.get("va").u32();
        let row = (
            v.get("size").u32(),
            v.get("insns").u32(),
            v.get("kind").s().to_string(),
            v.get("sha").s().to_string(),
        );
        if let Some(prev) = seen.iter_mut().find(|(v0, ..)| *v0 == va) {
            assert_eq!(
                (prev.1, prev.2, prev.3.clone(), prev.4.clone()),
                row,
                "同体双键 {k:?} 读数一致"
            );
        } else {
            seen.push((va, row.0, row.1, row.2, row.3));
        }
    }
    seen.sort_by_key(|(va, ..)| *va);
    assert_eq!(seen.len(), 25, "aux 去重 25 体");
    // owner2_host 行＝R245② 勘正分轨：ev1 原钉（伪宿主 0x6f7abd5c 269B）在此机械
    // 承载；勘正真身 0x6f7abce0 393B 对拍在 v9（f2_abce0）与产品 LOCK_AUX_TABLE 行
    let ev1_owner2 = seen
        .iter()
        .find(|(va, ..)| *va == 0x6f7abd5c)
        .expect("ev1 aux owner2_host 原钉在档");
    assert_eq!(
        (
            ev1_owner2.1,
            ev1_owner2.2,
            ev1_owner2.3.as_str(),
            ev1_owner2.4.as_str()
        ),
        (
            269,
            87,
            "ret_true_pad",
            "f8f4d63a4edd78d2d6f61c6bb41facea0687c66415f8c9beec8a45d79089ab42"
        ),
        "R244 原钉伪宿主（历史承载）"
    );
    let rest: Vec<(u32, u32, u32, String, String)> = seen
        .iter()
        .filter(|(va, ..)| *va != 0x6f7abd5c)
        .cloned()
        .collect();
    let table: Vec<(u32, u32, u32, String, String)> = LOCK_AUX_TABLE
        .iter()
        .filter(|(va, ..)| *va != 0x6f7a_bce0)
        .map(|(va, sz, ins, kind, sha)| (*va, *sz, *ins, kind.to_string(), sha.to_string()))
        .collect();
    assert_eq!(rest, table, "LOCK_AUX_TABLE 勘正外 24 行对 ev1 aux 恒等");
    // census
    let census = p.get("census");
    for (name, v) in LOCK_CENSUS {
        assert_eq!(census.get(name).u32(), v, "census {name}");
    }
    // IAT 名面
    let iat = p.get("iat");
    let items = match iat {
        Py::Dict(d) => d.clone(),
        _ => panic!("iat 非 dict"),
    };
    assert_eq!(items.len(), 8);
    for (slot, name) in &LEASE_IAT {
        let key = Py::Str(format!("{slot:#x}"));
        let hit = items.iter().find(|(k, _)| *k == key).map(|(_, v)| v);
        assert_eq!(hit.map(|v| v.s()), Some(*name), "IAT {slot:#x}");
    }
}

// ─────────────────────────
// V8 caller 三表＋共用锚
// ─────────────────────────

#[test]
fn v8_callers_and_common_anchors() {
    let p = pin();
    let sl = p.get("st_lease");
    let callers: Vec<(u32, u32)> = sl
        .get("callers")
        .list()
        .iter()
        .map(|c| (c.get("site").u32(), c.get("host").u32()))
        .collect();
    assert_eq!(&callers, &LEASE_EXEC_CALLERS);
    // 栈属主 0x6f7adef0＝R243 既档（lease_exec＋owner_pre 共用 caller 宿主）
    assert_eq!(LEASE_EXEC_CALLERS[0].1, 0x6f7a_def0);
    assert_eq!(OWNER_PRE_CALLERS[0].1, 0x6f7a_def0);
    // R245② 勘正：0x6f7abd5c 系伪宿主（arm3 尾跳 rel32 操作数场址）——caller 宿主
    // 锚＝真身 0x6f7abce0（0x6f7abddc/0x6f7abe44 落真宿主 extent 区间包含）
    assert_eq!(OWNER_PRE_CALLERS[1].1, 0x6f7a_bce0);
    assert_eq!(TASK_LOOKUP_CALLERS[0].1, 0x6f7a_bce0);
    assert_eq!(TASK_LOOKUP_CALLERS[1].1, 0x6f7b_8390);
    let (h0, h1) = war3::render::drawpass::q2_lease::OWNER2_HOST_EXTENT;
    assert_eq!(h0, 0x6f7a_bce0);
    assert_eq!(h1, 0x6f7a_be69, "真宿主尾＝0x6f7abce0+393");
    assert!(
        (h0..h1).contains(&OWNER_PRE_CALLERS[1].0),
        "owner caller 站∈真宿主 extent"
    );
    assert!(
        (h0..h1).contains(&TASK_LOOKUP_CALLERS[0].0),
        "task caller 站∈真宿主 extent"
    );
    assert_eq!(
        war3::render::drawpass::q2_lease::ABSC_DATA_ADDR_BYTES,
        "000000ff7514b920",
        "伪宿主数据场址字节形（ev2 PIN true_start.abd5c_bytes）"
    );
    // cookie／SparseDwords 复用 q2_farm 单源（非重复常量）
    assert_eq!(
        war3::render::drawpass::q2_lease::LEASE_SECURITY_COOKIE,
        war3::render::drawpass::q2_farm::FARM_SECURITY_COOKIE
    );
}

// ─────────────────────────
// V9 R245 承档面（班中取证窗闭合·勘正消化·ev2 PIN 对拍）
// ─────────────────────────

/// 读 ev2 在档探针的 `PIN = {...}` 行。
fn pin2() -> Py {
    py_var("evidence/parsers/probe_render_q2lease_ev2.py", "PIN")
}

#[test]
fn v9_r245_callee_bodies() {
    let p2 = pin2();
    // ev2 探针身份（登记 sha256）
    let p = read_repo("evidence/parsers/probe_render_q2lease_ev2.py");
    assert_eq!(
        hex32(&common::sha256(&p)),
        "a702d7d072c71b1065a4b5d83d46387c75972f665d73966f72ca3b94bdd94bad",
        "ev2 探针 sha256（登记值）"
    );
    // 承档表 13 行逐行对 ev2 PIN（{角色, VA, size, insns, kind, sha}）
    let keys = [
        "f1_155f60",
        "f1_ba260",
        "f1_ba610",
        "f1_b8880",
        "f1_156110",
        "f1_7410",
        "f5_72f0",
        "f5_78e0",
        "f5_73b0",
        "f5_73e0",
        "f5_7ae0",
        "f5_0310",
        "f2_abce0",
    ];
    assert_eq!(
        keys.len(),
        war3::render::drawpass::q2_lease::R245_CALLEE_BODIES.len()
    );
    for (key, row) in keys
        .iter()
        .zip(war3::render::drawpass::q2_lease::R245_CALLEE_BODIES.iter())
    {
        let b = p2.get(key);
        assert_eq!(b.get("start").u32(), row.1, "{key} VA");
        assert_eq!(b.get("size").u32(), row.2, "{key} size");
        assert_eq!(b.get("insns").u32(), row.3, "{key} insns");
        assert_eq!(b.get("kind").s(), row.4, "{key} kind");
        assert_eq!(b.get("sha").s(), row.5, "{key} sha256");
    }
    // 勘正双机读：真宿主 prev_cc＋558bec 序言坐实；伪宿主字节形
    let ts = p2.get("true_start");
    let abce0 = ts.get("abce0");
    assert_eq!(abce0.get("prev").u32(), 0xcc, "真宿主 prev cc");
    assert_eq!(abce0.get("pro").s(), "558bec", "真宿主序言");
    assert_eq!(
        ts.get("abd5c_bytes").s(),
        "000000ff7514b920",
        "伪宿主字节形"
    );
    // 真宿主 extent（R245②·393B·caller 区间包含核）
    let f2 = p2.get("f2_abce0");
    assert_eq!(f2.get("start").u32() + f2.get("size").u32(), 0x6f7a_be69);
    // ev2 摘要钉（纯叙述形·无计数行＝字节数＋sha256＋首行标题在场）
    let raw = read_repo("evidence/summaries/render-q2lease-ev2.txt");
    let b = lf_normalize(&raw);
    assert_eq!(b.len(), 15597, "ev2 摘要字节数（LF 归一）");
    assert_eq!(
        hex32(&common::sha256(&b)),
        "b3d3ab840073226406c72e5a6ca0ecbab13db15a6f96b6cbd78e8c74eab86c4f",
        "ev2 摘要 sha256"
    );
    let text = String::from_utf8(b).unwrap();
    assert!(
        text.lines()
            .any(|l| l.starts_with("# RENDER-Q2LEASE-EV2 R245 摘要")),
        "ev2 摘要首行标题在场"
    );
}
