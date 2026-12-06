//! E-0336 消费验收（UANIM-3 纯消费写码窗，2026-12-06；对局线——零 REA job、零 War3.exe 启动／attach）。
//!
//! 权威面＝`docs/evidence/e0336.md`（事实①–⑦、「对 E-0332 的修正与定谳」1–6）。验收输入/预期一律**机械解析**（不手抄）：
//! - `evidence/summaries/e0332b-unitanim-ev2-emu.txt`（在档登记件；LF 归一 sha256 钉身份）：A1／A11／B1–B6／C1–C3／D1／
//!   E1–E5／F1–F2／G1–G5／H1–H3／I3–I5／I9 行；
//! - `.zcode/plans/battle-unit-anim-behavior-20261206.md` 附录一～四的 `UANIM3-U*` 行（本窗零桥结构化向量：登记文本未展开处
//!   与文本／字节读法有出入处的真字节执行读数）。
//!
//! 场景的请求序列与绘制时刻取自在档探针源（`evidence/parsers/probe_e0332b_unitanim_ev2_emu.py` 各节）与本窗读数脚本的设定
//! （任务记录各附录头行）；`Game.dll` 在场且哈希过基线时跑字节门（站地址＋原字节针脚，机械导出自 `gates_dump.py`）。
//! 语料缺席（`testdata/`）＝相关用例 skip-with-reason 早退。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use war3::pe::PeImage;
use war3::world_entities::EntityId;
use war3::world_runtime::unit_anim::clock;
use war3::world_runtime::unit_anim::engine::{self, SLOT_8C, SLOT_90};
use war3::world_runtime::unit_anim::lifecycle::{
    self, birth_second_route, death_transition_skipped, BirthSecondRoute, LifecycleStation,
    MessageOutcome,
};
use war3::world_runtime::unit_anim::present::{AnimUnit, LoadClock, UnitAnimHost};
use war3::world_runtime::unit_anim::ring;
use war3::world_runtime::unit_anim::sprite_event::{
    self, EventCallback, EVENT_FLAG_NO_WRITEBACK, EVENT_FLAG_REGISTERED, EVENT_FLAG_SETTER_CHANGED,
    EVENT_KIND_KILL, EVENT_KIND_KILL_AUX, EVENT_KIND_SWITCH, EVENT_KIND_WALK_SPEED,
    EVENT_RESULT_INITIAL, EVENT_RESULT_INITIAL_WALK_SPEED,
};
use war3::world_runtime::unit_anim::switch::{
    self, ordered_equal, rate_readout, UnitSide, STAND_VEL_GATE, SWITCH_RATE_GATE, WALK_VEL_GATE,
};
use war3::world_runtime::unit_anim::{
    jass, media, wordtable, AnimSideEvent, RestoreStation, UnitAnim, UnitAnimGlobals, UnitMedia,
    SPRITE_FLAG_0X4000000,
};
use war3::world_runtime::unit_attrs::UnitAttrState;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EMU: &str = "evidence/summaries/e0332b-unitanim-ev2-emu.txt";
const RECORD: &str = ".zcode/plans/battle-unit-anim-behavior-20261206.md";
/// E-0332 增补摘要 LF 归一 sha256（验收来源身份钉；UANIM-EV2 登记件）。
const EMU_SHA256_LF: &str = "be07050752db3a19e090fec538ac828cfb09ae1b5210196696cecee77253f397";
/// 目标二进制 sha256（摘要 A1 行同值；任务记录「开工核对」同值）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

// ─────────────────────────
// 文本装载与解析小工具（`battle_unit_anim_e0332.rs` 同式）
// ─────────────────────────

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

static TEXTS: std::sync::OnceLock<BTreeMap<&'static str, String>> = std::sync::OnceLock::new();

fn text(rel: &'static str) -> &'static str {
    &TEXTS.get_or_init(|| {
        [EMU, RECORD]
            .into_iter()
            .map(|r| {
                let bytes =
                    std::fs::read(repo_root().join(r)).unwrap_or_else(|e| panic!("read {r}: {e}"));
                let s = String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {r}: {e}"));
                (r, s.replace('\r', ""))
            })
            .collect()
    })[rel]
}

fn emu() -> &'static str {
    text(EMU)
}

fn pass_line(tag: &str) -> &'static str {
    let prefix = format!("[PASS] {tag} ");
    emu()
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("摘要缺 `{prefix}` 行"))
}

/// 摘要里不带 `[PASS]` 前缀的登记行（静态定谳条目：A11／I9）。
fn note_line(tag: &str) -> &'static str {
    let prefix = format!("{tag} ");
    emu()
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("摘要缺 `{prefix}` 行"))
}

/// 十六进制串还原字节。
fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len() % 2 == 0, "hex {s}");
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

/// 任务记录附录里 `UANIM3-<family> ` 起首的各行（去前缀）。
fn u_lines(family: &str) -> Vec<&'static str> {
    let prefix = format!("UANIM3-{family} ");
    text(RECORD)
        .lines()
        .filter_map(|l| l.strip_prefix(prefix.as_str()))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
enum Lit {
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<Lit>),
    Name(String),
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while matches!(b.get(i), Some(b' ') | Some(b'\t')) {
        i += 1;
    }
    i
}

/// 摘要里 Python 字面量形的极小解析器：`[..]`／`(..)`／`'..'`／整数／浮点／名字。
fn parse_lit(s: &str, at: usize) -> Option<(Lit, usize)> {
    let b = s.as_bytes();
    let mut i = skip_ws(b, at);
    match b.get(i)? {
        b'[' | b'(' => {
            let close = if b[i] == b'[' { b']' } else { b')' };
            i += 1;
            let mut items = Vec::new();
            loop {
                i = skip_ws(b, i);
                if b.get(i) == Some(&close) {
                    return Some((Lit::List(items), i + 1));
                }
                let (item, ni) = parse_lit(s, i)?;
                items.push(item);
                i = skip_ws(b, ni);
                if b.get(i) == Some(&b',') {
                    i += 1;
                } else if b.get(i) != Some(&close) {
                    return None;
                }
            }
        }
        q @ (b'\'' | b'"') => {
            let start = i + 1;
            let end = (start..b.len()).find(|&k| b[k] == *q)?;
            Some((Lit::Str(s[start..end].to_string()), end + 1))
        }
        _ => {
            let mut neg = false;
            if b[i] == b'-' {
                neg = true;
                i += 1;
            } else if b[i] == 0xE2 {
                // U+2212 MINUS SIGN（E2 88 92）
                neg = true;
                i += 3;
            }
            let ds = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            if i == ds || !(neg || b[ds].is_ascii_digit()) {
                return Some((Lit::Name(s[ds..i].to_string()), i));
            }
            let tok = &s[ds..i];
            if let Some(h) = tok.strip_prefix("0x") {
                let v = i64::from_str_radix(h, 16).ok()?;
                return Some((Lit::Int(if neg { -v } else { v }), i));
            }
            if tok.contains('.') {
                let v: f64 = tok.parse().ok()?;
                return Some((Lit::Float(if neg { -v } else { v }), i));
            }
            let v = tok.parse::<i64>().ok()?;
            Some((Lit::Int(if neg { -v } else { v }), i))
        }
    }
}

fn as_int(l: &Lit) -> i64 {
    match l {
        Lit::Int(v) => *v,
        Lit::Float(f) => *f as i64,
        other => panic!("非整数 {other:?}"),
    }
}

fn ints(l: &Lit) -> Vec<i64> {
    match l {
        Lit::List(items) => items.iter().map(as_int).collect(),
        other => panic!("非整数表 {other:?}"),
    }
}

fn list(l: &Lit) -> &[Lit] {
    match l {
        Lit::List(items) => items,
        other => panic!("非表 {other:?}"),
    }
}

/// 数值 token（十进制／`0x`／负号 ASCII 或 U+2212）。
fn parse_num(tok: &str) -> i64 {
    let (neg, body) = match tok.strip_prefix('-').or_else(|| tok.strip_prefix('−')) {
        Some(b) => (true, b),
        None => (false, tok),
    };
    let mag = if let Some(h) = body.strip_prefix("0x") {
        i64::from_str_radix(h, 16).unwrap()
    } else {
        body.parse::<f64>().unwrap() as i64
    };
    if neg {
        -mag
    } else {
        mag
    }
}

fn num_token(rest: &str) -> &str {
    let start = rest
        .find(|c: char| !c.is_whitespace())
        .unwrap_or(rest.len());
    let body = &rest[start..];
    let end = body
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '−' || *c == '.'))
        .map_or(body.len(), |(i, _)| i);
    &body[..end]
}

/// 行内 `key` 之后的首个整数。
fn int_after(line: &str, key: &str) -> i64 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    parse_num(num_token(&line[at..]))
}

/// 行内 `key` 之后的首个浮点（十进制）。
fn float_after(line: &str, key: &str) -> f64 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    num_token(&line[at..]).parse::<f64>().unwrap()
}

/// 行内 `key` 之后的全部整数（自左至右）。
fn ints_after_all(line: &str, key: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = line[from..].find(key) {
        let at = from + p + key.len();
        out.push(parse_num(num_token(&line[at..])));
        from = at;
    }
    out
}

/// 行内 `key` 之后的首个 32 位十六进制字（无 `0x` 前缀）。
fn hex_after(line: &str, key: &str) -> u32 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let tok = num_token(&line[at..]);
    u32::from_str_radix(tok.strip_prefix("0x").unwrap_or(tok), 16).unwrap()
}

/// 行内 `key` 之后的全部 32 位十六进制字（无 `0x` 前缀）。
fn hex_after_all(line: &str, key: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = line[from..].find(key) {
        let at = from + p + key.len();
        let tok = num_token(&line[at..]);
        out.push(u32::from_str_radix(tok.strip_prefix("0x").unwrap_or(tok), 16).unwrap());
        from = at;
    }
    out
}

fn hex32(tok: &str) -> u32 {
    u32::from_str_radix(tok.strip_prefix("0x").unwrap_or(tok), 16).unwrap()
}

/// 行内 `key` 之后、圆括号内的三元 `(a,b,c)`（`key` 以 `(` 结尾）。
fn paren_triple_after(line: &str, key: &str) -> (i64, i64, i64) {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let close = line[at..].find(')').unwrap();
    let (Lit::List(items), _) = parse_lit(&format!("[{}]", &line[at..at + close]), 0).unwrap()
    else {
        panic!("非表：{line}")
    };
    ints3(&Lit::List(items))
}

/// 行内 `key` 之后的首个字面量。
fn lit_after(line: &str, key: &str) -> Lit {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    parse_lit(line, at).unwrap().0
}

/// 行内 `key` 之后的字面量链 `A→B→…`（各元为整数表）。
fn chain_after(line: &str, key: &str) -> Vec<Vec<i64>> {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let mut i = at;
    let mut out = Vec::new();
    loop {
        let (lit, ni) = parse_lit(line, i).unwrap();
        out.push(ints(&lit));
        i = ni;
        if line[i..].starts_with('→') {
            i += '→'.len_utf8();
        } else {
            return out;
        }
    }
}

/// `UANIM3-U*` 行的游标：空格分隔 token ／ Python 字面量。
struct Cur<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Cur<'a> {
    fn new(s: &'a str) -> Self {
        Self { s, i: 0 }
    }

    fn sp(&mut self) {
        let b = self.s.as_bytes();
        while self.i < b.len() && b[self.i] == b' ' {
            self.i += 1;
        }
    }

    fn peek(&mut self) -> u8 {
        self.sp();
        self.s.as_bytes()[self.i]
    }

    fn tok(&mut self) -> &'a str {
        self.sp();
        let b = self.s.as_bytes();
        let st = self.i;
        while self.i < b.len() && b[self.i] != b' ' {
            self.i += 1;
        }
        &self.s[st..self.i]
    }

    fn dec(&mut self) -> i64 {
        parse_num(self.tok())
    }

    fn hex(&mut self) -> u32 {
        hex32(self.tok())
    }

    fn lit(&mut self) -> Lit {
        self.sp();
        let (l, n) = parse_lit(self.s, self.i).unwrap();
        self.i = n;
        l
    }
}

type Slot4 = (u32, u32, u32, u32);
/// 环四元（记录旗, 首 id, 候选数, 候选媒体序列号）——探针 `Bench.ring` 同形。
type Ring = Vec<(i64, i64, i64, Vec<i64>)>;
type Reqs = Vec<(Vec<u32>, u32)>;

fn ints3(l: &Lit) -> (i64, i64, i64) {
    let v = ints(l);
    assert_eq!(v.len(), 3, "三元 {l:?}");
    (v[0], v[1], v[2])
}

fn triples(l: &Lit) -> Vec<(i64, i64, i64)> {
    list(l).iter().map(ints3).collect()
}

fn slots_8c(v: &[(i64, i64, i64)]) -> Vec<Slot4> {
    v.iter()
        .map(|&(t, f, m)| (SLOT_8C, t as u32, f as u32, m as u32))
        .collect()
}

fn tags_lit(l: &Lit) -> Vec<u32> {
    ints(l).into_iter().map(|x| x as u32).collect()
}

fn ring_lit(l: &Lit) -> Ring {
    list(l)
        .iter()
        .map(|r| {
            let v = list(r);
            assert_eq!(v.len(), 4, "环记录四元 {r:?}");
            (as_int(&v[0]), as_int(&v[1]), as_int(&v[2]), ints(&v[3]))
        })
        .collect()
}

fn reqs_lit(l: &Lit) -> Reqs {
    list(l)
        .iter()
        .map(|r| {
            let v = list(r);
            assert_eq!(v.len(), 2, "请求二元 {r:?}");
            (tags_lit(&v[0]), as_int(&v[1]) as u32)
        })
        .collect()
}

fn slots_of(a: &mut UnitAnim) -> Vec<Slot4> {
    a.take_slot_calls()
        .into_iter()
        .map(|c| (c.slot, c.tag, c.flag, c.mode))
        .collect()
}

fn reqs_of(a: &mut UnitAnim) -> Reqs {
    a.take_request_log()
}

fn tags_of(a: &UnitAnim) -> Vec<u32> {
    a.tags().to_vec()
}

fn ring_of(a: &UnitAnim) -> Ring {
    a.records()
        .iter()
        .map(|r| {
            (
                i64::from(r.flags),
                i64::from(r.first_id),
                r.candidates.len() as i64,
                r.candidates.iter().map(|&c| c as i64).collect(),
            )
        })
        .collect()
}

fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("读 Game.dll");
    let l = pass_line("A1");
    let at = l.find("sha256=").unwrap() + "sha256=".len();
    let end = l[at..].find('（').unwrap() + at;
    assert_eq!(
        hex(&common::sha256(&data)),
        &l[at..end],
        "Game.dll sha256 ≠ A1 登记"
    );
    assert_eq!(&l[at..end], GAME_DLL_SHA256, "A1 基准哈希");
    Some(data)
}

fn bytes_at<'a>(img: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("读 {va:#010x}×{n} 失败"))
}

fn u32_at(img: &PeImage, va: u32) -> u32 {
    let b = bytes_at(img, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn call_target(img: &PeImage, site: u32) -> u32 {
    assert_eq!(bytes_at(img, site, 1)[0], 0xe8, "站 {site:#010x} 非 E8");
    (site + 5).wrapping_add(u32_at(img, site + 1))
}

// ─────────────────────────
// 媒体（在档探针源的场景媒体）
// ─────────────────────────

fn media_of(seqs: &[(&str, u32, u32, bool)]) -> UnitMedia {
    UnitMedia {
        seqs: seqs
            .iter()
            .map(|(n, s, e, nl)| media::UnitSeqMeta::new(n, *s, *e, *nl, 0.0))
            .collect(),
        global_durs: Vec::new(),
    }
}

/// 探针 `SEQS_DEF`：birth 0–3300 非循环／death 3300–5900 非循环／decay flesh 5900–11000 非循环／dissipate 11000–13000
/// 非循环／stand 13000–16000 循环／walk 16000–21000 循环／attack 21000–24000 非循环。
fn def_media() -> UnitMedia {
    media_of(&[
        ("birth", 0, 3300, true),
        ("death", 3300, 5900, true),
        ("decay flesh", 5900, 11000, true),
        ("dissipate", 11000, 13000, true),
        ("stand", 13000, 16000, false),
        ("walk", 16000, 21000, false),
        ("attack", 21000, 24000, true),
    ])
}

/// 探针 `depth2(cyc_head, cyc_tail)`（附录一「D2」＝两者皆假）：death／walk 两序按参给循环性。
fn depth2_media(cyc_head: bool, cyc_tail: bool) -> UnitMedia {
    media_of(&[
        ("birth", 0, 3300, true),
        ("death", 3300, 5900, !cyc_head),
        ("walk", 5900, 11000, !cyc_tail),
        ("stand", 11000, 14000, true),
    ])
}

/// 附录二 U2B 的无 birth 序列媒体。
fn no_birth_media() -> UnitMedia {
    media_of(&[
        ("death", 0, 2600, true),
        ("walk", 2600, 7600, false),
        ("stand", 7600, 10600, false),
    ])
}

fn fresh(md: &UnitMedia) -> UnitAnim {
    UnitAnim::new(md, 0)
}

fn unit(entity: u32, handle: i32, md: &UnitMedia) -> AnimUnit {
    AnimUnit {
        entity: EntityId::new(entity),
        handle,
        media: Some(Rc::new(md.clone())),
    }
}

// ─────────────────────────
// 字节门针脚（机械导出自本窗 `gates_dump.py`：站地址＋原字节）
// ─────────────────────────

/// CUnit 虚表槽（`vt`＝[`switch::VT_UNIT`]）：分派体／三登记宿主／两请求槽／订单通知／旗 0x4000000 写方。
const VT_SLOTS: [(u32, u32); 7] = [
    (0x0c, 0x6f672d60),
    (0x40, 0x6f673c30),
    (0x80, 0x6f67c4d0),
    (0x8c, 0x6f67bb90),
    (0x90, 0x6f675e90),
    (0x98, 0x6f6356e0),
    (0x1ac, 0x6f66c930),
];

/// (标签, 站地址, 原字节)。
const PINS: [(&str, u32, &str); 80] = [
    ("readout_rate", 0x6f03d9fe, "8b80c00000008bc881e10000807ff7d91bc981e10000800203c8"), // mov eax, dword ptr [eax + 0xc0]; mov ecx, eax; and ecx, 0x7f800000; neg ecx; sbb ecx, ecx; and ecx, 0x2800000; add ecx, eax
    ("readout_vel", 0x6f03d9be, "8b88c40000008b45088908"), // mov ecx, dword ptr [eax + 0xc4]; mov eax, dword ptr [ebp + 8]; mov dword ptr [eax], ecx
    ("wspd_reg_gate", 0x6f677d50, "83b9ec010000007437f30f1081f8020000"), // cmp dword ptr [ecx + 0x1ec], 0; je 0x6f677d90; movss xmm0, dword ptr [ecx + 0x2f8]
    ("wspd_reg_idiom", 0x6f677d61, "0f2e81fc0200009ff6c444b870f2676f7a05b8e0f1676f51"), // ucomiss xmm0, dword ptr [ecx + 0x2fc]; lahf ; test ah, 0x44; mov eax, 0x6f67f270; jp 0x6f677d78; mov eax, 0x6f67f1e0; push ecx
    ("wspd_reg_direct", 0x6f677d90, "f30f108100030000518b4928f30f110424e8baf1b0ffc3"), // movss xmm0, dword ptr [ecx + 0x300]; push ecx; mov ecx, dword ptr [ecx + 0x28]; movss dword ptr [esp], xmm0; call 0x6f186f60; ret 
    ("qeq_gate", 0x6f67f201, "83f805755f"), // cmp eax, 5; jne 0x6f67f265
    ("qeq_rate_gate", 0x6f67f215, "f30f10058c0d956ff30f10080f2fc1f30f114df8773a"), // movss xmm0, dword ptr [0x6f950d8c]; movss xmm1, dword ptr [eax]; comiss xmm0, xmm1; movss dword ptr [ebp - 8], xmm1; ja 0x6f67f265
    ("qeq_lo_gate", 0x6f67f22b, "f30f1086f80200000f2e05840d956f9ff6c4447b25"), // movss xmm0, dword ptr [esi + 0x2f8]; ucomiss xmm0, dword ptr [0x6f950d84]; lahf ; test ah, 0x44; jnp 0x6f67f265
    ("qeq_div", 0x6f67f240, "8b4e28e8f867b0fff30f104df8d95dfcf30f1045fcf30f5986f8020000f30f5ec8f30f110f5f"), // mov ecx, dword ptr [esi + 0x28]; call 0x6f185a40; movss xmm1, dword ptr [ebp - 8]; fstp dword ptr [ebp - 4]; movss xmm0, dword ptr [ebp - 4]; mulss xmm0, dword ptr [esi + 0x2f8]; divss xmm1, xmm0; movss dword ptr [edi], xmm1; pop edi
    ("qmx_gate", 0x6f67f291, "83f8050f8588000000"), // cmp eax, 5; jne 0x6f67f322
    ("qmx_rate_gate", 0x6f67f2a9, "f30f10058c0d956ff30f10200f2fc4f30f1165f87763"), // movss xmm0, dword ptr [0x6f950d8c]; movss xmm4, dword ptr [eax]; comiss xmm0, xmm4; movss dword ptr [ebp - 8], xmm4; ja 0x6f67f322
    ("qmx_threshold", 0x6f67f2bf, "f30f10aefc0200000f28c4f30f109ef8020000f30f5cc5f30f5ce30f5ac0660f540590a8956f660f5ad00f5ac4660f540590a8956f660f5ac00f2fd077030f28dd0f2e1d840d956ff30f115dfc9ff6c4447b108b4e28e82667b0ffd84dfcd87df8d91f5f"), // span 0x64
    ("stand_gate", 0x6f64c6b3, "83bffc010000207508e88fffffff"), // cmp dword ptr [edi + 0x1fc], 0x20; jne 0x6f64c6c4; call 0x6f64c650
    ("stand_moving", 0x6f64c6ed, "f30f10000f2f058c0d956f7740f30f1045f40f5ac0660f540590a8956f"), // movss xmm0, dword ptr [eax]; comiss xmm0, dword ptr [0x6f950d8c]; ja 0x6f64c73a; movss xmm0, dword ptr [ebp - 0xc]; cvtps2pd xmm0, xmm0; andpd xmm0, xmmword ptr [0x6f95a890]
    ("stand_vel_gate", 0x6f64c70e, "0f2f05d8d4a46f7723"), // comiss xmm0, dword ptr [0x6fa4d4d8]; ja 0x6f64c73a
    ("stand_still_issue", 0x6f64c717, "8b45fc833805753e8b078bcf6a016a006a048b808c000000ffd0ddd85f"), // mov eax, dword ptr [ebp - 4]; cmp dword ptr [eax], 5; jne 0x6f64c75d; mov eax, dword ptr [edi]; mov ecx, edi; push 1; push 0; push 4; mov eax, dword ptr [eax + 0x8c]; call eax; fstp st(0); pop edi
    ("stand_moving_issue", 0x6f64c73a, "8b45fc833805741b8b078bcf6a016a406a058b808c000000ffd0ddd8"), // mov eax, dword ptr [ebp - 4]; cmp dword ptr [eax], 5; je 0x6f64c75d; mov eax, dword ptr [edi]; mov ecx, edi; push 1; push 0x40; push 5; mov eax, dword ptr [eax + 0x8c]; call eax; fstp st(0)
    ("stand_tail", 0x6f64c75d, "837df80074078bcfe866b60200"), // cmp dword ptr [ebp - 8], 0; je 0x6f64c76a; mov ecx, edi; call 0x6f677dd0
    ("walk_gate", 0x6f64c793, "83bffc010000207508e8affeffff"), // cmp dword ptr [edi + 0x1fc], 0x20; jne 0x6f64c7a4; call 0x6f64c650
    ("walk_moving", 0x6f64c7d9, "0f2f158c0d956f7749"), // comiss xmm2, dword ptr [0x6f950d8c]; ja 0x6f64c82b
    ("walk_vel_gate", 0x6f64c7f2, "0f2f051cbe956f7730"), // comiss xmm0, dword ptr [0x6f95be1c]; ja 0x6f64c82b
    ("walk_still", 0x6f64c7fb, "8b4dfc8339050f85950000006a118bcfe8b0ae02008b078bcf6a016a006a048b808c000000ffd0ddd8"), // mov ecx, dword ptr [ebp - 4]; cmp dword ptr [ecx], 5; jne 0x6f64c89c; push 0x11; mov ecx, edi; call 0x6f6776c0; mov eax, dword ptr [edi]; mov ecx, edi; push 1; push 0; push 4; mov eax, dword ptr [eax + 0x8c]; call eax; fstp st(0)
    ("walk_fast_cmp", 0x6f64c867, "0f2fc87607e84fae0200eb05e8c8fbffff"), // comiss xmm1, xmm0; jbe 0x6f64c873; call 0x6f6776c0; jmp 0x6f64c878; call 0x6f64c440
    ("walk_issue", 0x6f64c878, "8b4dfc0bc885c9741b8b078bcf6a016a406a058b808c000000ffd0"), // mov ecx, dword ptr [ebp - 4]; or ecx, eax; test ecx, ecx; je 0x6f64c89c; mov eax, dword ptr [edi]; mov ecx, edi; push 1; push 0x40; push 5; mov eax, dword ptr [eax + 0x8c]; call eax
    ("walk_tail", 0x6f64c89c, "837df80074078bcfe827b50200"), // cmp dword ptr [ebp - 8], 0; je 0x6f64c8a9; mov ecx, edi; call 0x6f677dd0
    ("swim_sync", 0x6f64c650, "56578bf96a3c8bb780020000c1ee0583e601e8a9e001003bc675055f33c05ec38bcf6a3c85f6740de8c3fdffff5fb8010000005ec3"), // span 0x35
    ("swim_remove", 0x6f64c685, "e836b002005fb8010000005ec3"), // call 0x6f6776c0; pop edi; mov eax, 1; pop esi; ret 
    ("reissue", 0x6f677dd0, "538bd9ba080000008b4b28e8f06cb1ff83f8fe7429568bb3e00200008bcb578dbbe002000089076800100000ffb3d802000057e8d88c02008937ddd85f5e5bc3"), // span 0x40
    ("funnel", 0x6f6a0ae0, "558bec8b492885c97412ff75108b5508ff750ce8985aaeff5dc20c00d9ee5dc2"), // span 0x20
    ("birth_gate", 0x6f66b7c0, "837d0c00744b"), // cmp dword ptr [ebp + 0xc], 0; je 0x6f66b811
    ("birth_route", 0x6f66b7e5, "0f2e05840d956f6a019ff6c4448b067a0d8b808c0000006800020000eb088b80900000006a00"), // span 0x26
    ("bidir_gate", 0x6f6a6139, "74268b928c000000"), // je 0x6f6a6161; mov edx, dword ptr [edx + 0x8c]
    ("bidir_mode", 0x6f6a6156, "50"), // push eax
    ("msg_death", 0x6f67e7d9, "6a016a006a01"), // push 1; push 0; push 1
    ("msg_death_call", 0x6f67e80b, "ffd0"), // call eax
    ("msg_death_flag", 0x6f67e80d, "83675cfe"), // and dword ptr [edi + 0x5c], 0xfffffffe
    ("msg_dissipate", 0x6f67ebbe, "83615cfe8b016a016a006a03"), // and dword ptr [ecx + 0x5c], 0xfffffffe; mov eax, dword ptr [ecx]; push 1; push 0; push 3
    ("msg_flesh", 0x6f67e8c9, "f7465c000200000f84f100000083665cfe6a1be85fdbfcff8b068bce6a006a006a028b808c000000ffd0"), // test dword ptr [esi + 0x5c], 0x200; je 0x6f67e9c7; and dword ptr [esi + 0x5c], 0xfffffffe; push 0x1b; call 0x6f64c440; mov eax, dword ptr [esi]; mov ecx, esi; push 0; push 0; push 2; mov eax, dword ptr [eax + 0x8c]; call eax
    ("msg_flesh_flag", 0x6f67e94f, "814e5c00040000"), // or dword ptr [esi + 0x5c], 0x400
    ("msg_bone", 0x6f67e9d9, "f7465c000200000f84c600000083665cfe6a1be8cf8cffff8b068bce6a006a006a028b808c000000ffd081665cfffbffff8bce814e5c00080000"), // test dword ptr [esi + 0x5c], 0x200; je 0x6f67eaac; and dword ptr [esi + 0x5c], 0xfffffffe; push 0x1b; call 0x6f6776c0; mov eax, dword ptr [esi]; mov ecx, esi; push 0; push 0; push 2; mov eax, dword ptr [eax + 0x8c]; call eax; and dword ptr [esi + 0x5c], 0xfffffbff; mov ecx, esi; or dword ptr [esi + 0x5c], 0x800
    ("msg_bone_flag", 0x6f67ea03, "81665cfffbffff8bce814e5c000800006a01"), // and dword ptr [esi + 0x5c], 0xfffffbff; mov ecx, esi; or dword ptr [esi + 0x5c], 0x800; push 1
    ("sender_guard", 0x6f65ab5b, "f7465c000c00000f8523010000"), // test dword ptr [esi + 0x5c], 0xc00; jne 0x6f65ac8b
    ("dispatcher_head", 0x6f672d66, "8b4d088b41083d45010d00"), // mov ecx, dword ptr [ebp + 8]; mov eax, dword ptr [ecx + 8]; cmp eax, 0xd0145
    ("dispatcher_chain_mid", 0x6f672d7d, "3d05000d00775c74482d64020800743048741c2d9ffd0400"), // cmp eax, 0xd0005; ja 0x6f672de0; je 0x6f672dce; sub eax, 0x80264; je 0x6f672dbd; dec eax; je 0x6f672dac; sub eax, 0x4fd9f
    ("dispatcher_chain_d0006", 0x6f672de0, "2d06000d00741a83e8080f85f1010000"), // sub eax, 0xd0006; je 0x6f672e01; sub eax, 8; jne 0x6f672fe1
    ("dispatcher_range", 0x6f672e23, "2d46010d003d8e0000000f87ae0100000fb6804c30676fff2485e82f676f8bce"), // sub eax, 0xd0146; cmp eax, 0x8e; ja 0x6f672fe1; movzx eax, byte ptr [eax + 0x6f67304c]; jmp dword ptr [eax*4 + 0x6f672fe8]; mov ecx, esi
    ("dispatcher_default", 0x6f672fe1, "33c05e5dc20400"), // span 0x7
    ("vt80_body", 0x6f67c4d0, "558bec83ec18568bf1f64620010f846001000083665cf7"), // push ebp; mov ebp, esp; sub esp, 0x18; push esi; mov esi, ecx; test byte ptr [esi + 0x20], 1; je 0x6f67c643; and dword ptr [esi + 0x5c], 0xfffffff7
    ("vt80_flag", 0x6f6a1250, "836120fe8b492885c9740c6a01ba00000004e8d95aaeffc3"), // and dword ptr [ecx + 0x20], 0xfffffffe; mov ecx, dword ptr [ecx + 0x28]; test ecx, ecx; je 0x6f6a1267; push 1; mov edx, 0x4000000; call 0x6f186d40; ret 
    ("pump_gate", 0x6f182430, "85f675093975140f844b010000"), // test esi, esi; jne 0x6f18243d; cmp dword ptr [ebp + 0x14], esi; je 0x6f182588
    ("pump_out7", 0x6f182447, "c745f00000803fc745f40000803fc745f80000803f"), // mov dword ptr [ebp - 0x10], 0x3f800000; mov dword ptr [ebp - 0xc], 0x3f800000; mov dword ptr [ebp - 8], 0x3f800000
    ("pump_out8", 0x6f18245c, "c745e400000000c745e800000000c745ec00000000"), // mov dword ptr [ebp - 0x1c], 0; mov dword ptr [ebp - 0x18], 0; mov dword ptr [ebp - 0x14], 0
    ("pump_a7", 0x6f18248e, "ba070000008d45f08bce50"), // mov edx, 7; lea eax, [ebp - 0x10]; mov ecx, esi; push eax
    ("pump_a8", 0x6f18249e, "8d45e4ba08000000508bcee8e2c50000"), // lea eax, [ebp - 0x1c]; mov edx, 8; push eax; mov ecx, esi; call 0x6f18ea90
    ("pump_b7", 0x6f1824b7, "8d45f0ba07000000508bcee8c9c50000"), // lea eax, [ebp - 0x10]; mov edx, 7; push eax; mov ecx, esi; call 0x6f18ea90
    ("pump_b8", 0x6f1824c7, "8d45e4ba08000000508bcee8b9c50000"), // lea eax, [ebp - 0x1c]; mov edx, 8; push eax; mov ecx, esi; call 0x6f18ea90
    ("ctor_cur7", 0x6f180aa9, "c7401c0000803f"), // mov dword ptr [eax + 0x1c], 0x3f800000
    ("ctor_cur8", 0x6f180b21, "c7461cffffffff"), // mov dword ptr [esi + 0x1c], 0xffffffff
    ("ev_dispatch_gate", 0x6f18e5da, "8a460da804742351a802c70424000000008b068bce"), // mov al, byte ptr [esi + 0xd]; test al, 4; je 0x6f18e604; push ecx; test al, 2; mov dword ptr [esp], 0; mov eax, dword ptr [esi]; mov ecx, esi
    ("ev_slot2_clear", 0x6f187638, "80660dfb"), // and byte ptr [esi + 0xd], 0xfb
    ("ev_slot1_setter", 0x6f187448, "8b068d4dfc518bceff500c80660dfb"), // mov eax, dword ptr [esi]; lea ecx, [ebp - 4]; push ecx; mov ecx, esi; call dword ptr [eax + 0xc]; and byte ptr [esi + 0xd], 0xfb
    ("ev_setter", 0x6f184be3, "8b45088b0039411c740780490d0889411c5d"), // mov eax, dword ptr [ebp + 8]; mov eax, dword ptr [eax]; cmp dword ptr [ecx + 0x1c], eax; je 0x6f184bf4; or byte ptr [ecx + 0xd], 8; mov dword ptr [ecx + 0x1c], eax; pop ebp
    ("ev_register", 0x6f18ece8, "804a0d04895a10894214f30f1142188b7a04"), // or byte ptr [edx + 0xd], 4; mov dword ptr [edx + 0x10], ebx; mov dword ptr [edx + 0x14], eax; movss dword ptr [edx + 0x18], xmm0; mov edi, dword ptr [edx + 4]
    ("ev_ordered", 0x6f18ed30, "f6420d01750485db740652e8e0000000"), // test byte ptr [edx + 0xd], 1; jne 0x6f18ed3a; test ebx, ebx; je 0x6f18ed40; push edx; call 0x6f18ee20
    ("host40_k14", 0x6f673d3f, "518b4b28ba01000000c7042400000000536840f5676fe856afb1ff518b4b28ba04000000c7042400000000536810f5676fe80baeb1ff"), // push ecx; mov ecx, dword ptr [ebx + 0x28]; mov edx, 1; mov dword ptr [esp], 0; push ebx; push 0x6f67f540; call 0x6f18ecb0; push ecx; mov ecx, dword ptr [ebx + 0x28]; mov edx, 4; mov dword ptr [esp], 0; push ebx; push 0x6f67f510; call 0x6f18eb80
    ("host40_k8", 0x6f673d75, "f30f1083f8020000ba080000000f2e83fc020000518b4b28c7042400000000539ff6c4447b0c6880c7646fe80bb0b1ffeb5368a0c6646fe8ffafb1ff"), // movss xmm0, dword ptr [ebx + 0x2f8]; mov edx, 8; ucomiss xmm0, dword ptr [ebx + 0x2fc]; push ecx; mov ecx, dword ptr [ebx + 0x28]; mov dword ptr [esp], 0; push ebx; lahf ; test ah, 0x44; jnp 0x6f673da7; push 0x6f64c780; call 0x6f18edb0; jmp 0x6f673dfa; push 0x6f64c6a0; call 0x6f18edb0
    ("host40_wspd_gate", 0x6f673cb9, "0f2e058c0d956f9ff6c4447a078bcbe883400000"), // ucomiss xmm0, dword ptr [0x6f950d8c]; lahf ; test ah, 0x44; jp 0x6f673ccd; mov ecx, ebx; call 0x6f677d50
    ("host1ac_k14", 0x6f66d5ad, "518b4b28ba01000000c7042400000000536840f5676fe8e816b2ff518b4b28ba04000000c7042400000000536810f5676fe89d15b2ff"), // push ecx; mov ecx, dword ptr [ebx + 0x28]; mov edx, 1; mov dword ptr [esp], 0; push ebx; push 0x6f67f540; call 0x6f18ecb0; push ecx; mov ecx, dword ptr [ebx + 0x28]; mov edx, 4; mov dword ptr [esp], 0; push ebx; push 0x6f67f510; call 0x6f18eb80
    ("host1ac_k8", 0x6f66d5e3, "f30f1083f8020000ba080000000f2e83fc020000518b4b28c7042400000000539ff6c4447b136880c7646fe89d17b2ff8bcbe836a70000eb6068a0c6646fe88a17b2ff8bcbe823a70000"), // movss xmm0, dword ptr [ebx + 0x2f8]; mov edx, 8; ucomiss xmm0, dword ptr [ebx + 0x2fc]; push ecx; mov ecx, dword ptr [ebx + 0x28]; mov dword ptr [esp], 0; push ebx; lahf ; test ah, 0x44; jnp 0x6f66d61c; push 0x6f64c780; call 0x6f18edb0; mov ecx, ebx; call 0x6f677d50; jmp 0x6f66d67c; push 0x6f64c6a0; call 0x6f18edb0; mov ecx, ebx; call 0x6f677d50
    ("host653_k14", 0x6f654198, "518b4b28ba01000000c7042400000000536840f5676fe8fdaab3ff518b4b28ba04000000c7042400000000536810f5676fe8b2a9b3ff"), // push ecx; mov ecx, dword ptr [ebx + 0x28]; mov edx, 1; mov dword ptr [esp], 0; push ebx; push 0x6f67f540; call 0x6f18ecb0; push ecx; mov ecx, dword ptr [ebx + 0x28]; mov edx, 4; mov dword ptr [esp], 0; push ebx; push 0x6f67f510; call 0x6f18eb80
    ("host653_k8", 0x6f6541ce, "f30f1083f8020000ba080000000f2e83fc020000518b4b28c7042400000000539ff6c4447b136880c7646fe8b2abb3ff8bcbe84b3b0200eb6968a0c6646fe89fabb3ff8bcbe8383b0200"), // movss xmm0, dword ptr [ebx + 0x2f8]; mov edx, 8; ucomiss xmm0, dword ptr [ebx + 0x2fc]; push ecx; mov ecx, dword ptr [ebx + 0x28]; mov dword ptr [esp], 0; push ebx; lahf ; test ah, 0x44; jnp 0x6f654207; push 0x6f64c780; call 0x6f18edb0; mov ecx, ebx; call 0x6f677d50; jmp 0x6f654270; push 0x6f64c6a0; call 0x6f18edb0; mov ecx, ebx; call 0x6f677d50
    ("queue_bit12", 0x6f18677f, "f7c2001000007440807b340074150fb643358d0cc5000000002bc88b43408d0488eb0233c08b4df8"), // test edx, 0x1000; je 0x6f1867c7; cmp byte ptr [ebx + 0x34], 0; je 0x6f1867a2; movzx eax, byte ptr [ebx + 0x35]; lea ecx, [eax*8]; sub ecx, eax; mov eax, dword ptr [ebx + 0x40]; lea eax, [eax + ecx*4]; jmp 0x6f1867a4; xor eax, eax; mov ecx, dword ptr [ebp - 8]
    ("flag_save", 0x6f134be0, "8b899800000085c90f85d238640033c0c3"), // mov ecx, dword ptr [ecx + 0x98]; test ecx, ecx; jne 0x6f7784c0; xor eax, eax; ret 
    ("flag_save_tail", 0x6f7784c0, "8b415483e010c3"), // mov eax, dword ptr [ecx + 0x54]; and eax, 0x10; ret 
    ("flag_restore", 0x6f1330d0, "8b899800000085c90f85724a6400c3"), // mov ecx, dword ptr [ecx + 0x98]; test ecx, ecx; jne 0x6f777b50; ret 
    ("flag_restore_gate", 0x6f777b50, "578bf98b475484c0780433c0"), // push edi; mov edi, ecx; mov eax, dword ptr [edi + 0x54]; test al, al; js 0x6f777b5e; xor eax, eax
    ("init_entry_save", 0x6f183a49, "8b4e2085c97405e88b11fbff8945f48b4628"), // mov ecx, dword ptr [esi + 0x20]; test ecx, ecx; je 0x6f183a55; call 0x6f134be0; mov dword ptr [ebp - 0xc], eax; mov eax, dword ptr [esi + 0x28]
    ("init_prestore", 0x6f183b00, "8b4e2085c90f848f00000085d2751985db740733d2e8b6f5faff"), // span 0x1a
    ("init_prestore_b", 0x6f183b28, "85db75e78d5301ebe4"), // span 0x9
    ("init_postrestore", 0x6f183b44, "8b45f885c0750485db740b8b55f48b4e20e876f5faff"), // mov eax, dword ptr [ebp - 8]; test eax, eax; jne 0x6f183b4f; test ebx, ebx; je 0x6f183b5a; mov edx, dword ptr [ebp - 0xc]; mov ecx, dword ptr [esi + 0x20]; call 0x6f1330d0
];

// ═══════════════════════════
// 验收来源身份
// ═══════════════════════════

#[test]
fn evidence_identity() {
    assert_eq!(
        sha256_lf(&std::fs::read(repo_root().join(EMU)).unwrap()),
        EMU_SHA256_LF
    );
    assert!(emu().trim_end().ends_with("断言 41/41"), "emu 摘要自检行");
    for (family, n) in [
        ("U1", 9),
        ("U2", 12),
        ("U3", 11),
        ("U4", 27),
        ("U5", 36),
        ("U6", 88),
        ("U7", 17),
        ("U8", 14),
        ("U9", 9),
        ("U5B", 36),
        ("U2B", 2),
        ("U6B", 30),
        ("U5C", 144),
        ("U3C", 6),
    ] {
        assert_eq!(u_lines(family).len(), n, "附录 {family} 行数");
    }
    assert_eq!(PINS.len(), 80, "字节门针脚数");
    assert_eq!(VT_SLOTS.len(), 7, "虚表槽数");
}

// ═══════════════════════════
// 字节门（Game.dll 在场）
// ═══════════════════════════

#[test]
fn byte_gates() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    for (slot, want) in VT_SLOTS {
        assert_eq!(u32_at(&img, switch::VT_UNIT + slot), want, "vt+{slot:#x}");
    }
    for (name, va, want) in PINS {
        let n = want.len() / 2;
        assert_eq!(hex(bytes_at(&img, va, n)), *want, "针脚 {name} @{va:#010x}");
    }
    let pin = |name: &str| -> &'static str {
        PINS.iter()
            .find(|(n, _, _)| *n == name)
            .unwrap_or_else(|| panic!("缺针脚 {name}"))
            .2
    };
    let push = |v: u32| {
        format!(
            "68{:02x}{:02x}{:02x}{:02x}",
            v & 0xff,
            (v >> 8) & 0xff,
            (v >> 16) & 0xff,
            (v >> 24) & 0xff
        )
    };
    // 三登记宿主的登记块：kind1／kind4 两回调地址、kind8 两切换回调地址＝产品登记常量；习语 `lahf;test ah,44h;jnp` → 站立回调。
    let [k1, k4] = switch::HOST_KILL_CALLBACKS;
    assert_eq!((k1.0, k4.0), (EVENT_KIND_KILL_AUX, EVENT_KIND_KILL));
    assert_eq!(
        (k1.1, k4.1),
        (0x6f67_f540, 0x6f67_f510),
        "kind1／kind4 回调地址"
    );
    for host in ["host40", "host1ac", "host653"] {
        let k14 = pin(&format!("{host}_k14"));
        let k8 = pin(&format!("{host}_k8"));
        assert!(k14.contains(&push(k1.1)), "{host} 块 kind1 回调 push");
        assert!(k14.contains(&push(k4.1)), "{host} 块 kind4 回调 push");
        assert!(
            k8.contains(&push(switch::FN_WALK_SWITCH)),
            "{host} 块行走回调 push"
        );
        assert!(
            k8.contains(&push(switch::FN_STAND_SWITCH)),
            "{host} 块站立回调 push"
        );
        assert!(k8.contains("9ff6c4447b"), "{host} 块 kind8 习语 jnp");
        // 登记包装：kind1 经 FUN_6f18ecb0、kind4 经 FUN_6f18eb80（三宿主同款）。
        assert!(k14.contains("e8"), "{host} 块登记调用在档");
    }
    assert_eq!(
        (
            sprite_event::FN_EVENT_REGISTER,
            sprite_event::FN_EVENT_REGISTER_BODY,
            switch::FN_WALK_SPEED_REGISTER,
            switch::FN_WALK_SPEED_DIRECT_WRITE,
            switch::FN_SPEED_QUERY_EQUAL,
            switch::FN_SPEED_QUERY_MIXED,
            switch::FN_SWIM_SYNC,
            switch::FN_SWITCH_REISSUE,
            switch::VT_UNIT,
        ),
        (
            0x6f18_edb0,
            0x6f18_ecd0,
            0x6f677_d50,
            0x6f186_f60,
            0x6f67_f1e0,
            0x6f67_f270,
            0x6f64_c650,
            0x6f677_dd0,
            0x6fa4_a704,
        )
    );
    assert_eq!(
        switch::SWITCH_HOSTS,
        [0x6f65_3220, 0x6f66_c930, 0x6f67_3c30]
    );
    assert_eq!(
        (VT_SLOTS[1].0, VT_SLOTS[6].0),
        (0x40, 0x1ac),
        "vt+0x40／vt+0x1ac 两宿主"
    );
    assert_eq!(VT_SLOTS[1].1, 0x6f67_3c30);
    assert_eq!(VT_SLOTS[6].1, 0x6f66_c930);

    // 门常数：零／速率门 1.0f／站立分量门 0.15f／行走分量门 0.01f。
    for (va, v) in [
        (0x6f950d84, 0.0f32),
        (0x6f950d8c, SWITCH_RATE_GATE),
        (0x6fa4d4d8, STAND_VEL_GATE),
        (0x6f95be1c, WALK_VEL_GATE),
    ] {
        assert_eq!(u32_at(&img, va), v.to_bits(), "门常数 @{va:#010x}");
    }
    assert_eq!(
        (SWITCH_RATE_GATE, STAND_VEL_GATE, WALK_VEL_GATE),
        (1.0, 0.15, 0.01)
    );

    // I3：S8.25 实参压栈前提升址（push 1;push 0;push 1）＋槽调用站＋处理器入口。
    let l = pass_line("I3");
    let va = hex_after(l, "提升址 ");
    let body = &l[l.find("（push ").unwrap() + "（push ".len()..l.find("，站 ").unwrap()];
    let pushes: Vec<u8> = body
        .split(';')
        .map(|p| u8::from_str_radix(p.trim_start_matches("push ").trim(), 10).unwrap())
        .collect();
    let want: Vec<u8> = pushes.iter().flat_map(|&k| [0x6a, k]).collect();
    assert_eq!(
        bytes_at(&img, va, want.len()),
        want.as_slice(),
        "I3 实参压栈"
    );
    assert_eq!(
        bytes_at(&img, hex_after(l, "，站 "), 2),
        [0xff, 0xd0],
        "I3 槽调用站 call eax"
    );
    assert_eq!(
        pin("msg_death_call"),
        "ffd0",
        "I3 槽调用站＝针脚 msg_death_call"
    );
    // 死亡站：槽调用之后才清 [unit+0x5c] bit0（无守卫）；消散站入口清 bit0；腐朽／骨站守卫后清 bit0——
    // 腐朽站置 0x400、骨站清 0x400 置 0x800（U6 行 0x201→0x200、0x200→0x600、0x200→0xa00）。
    let d_call = PINS.iter().find(|p| p.0 == "msg_death_call").unwrap().1;
    let d_flag = PINS.iter().find(|p| p.0 == "msg_death_flag").unwrap().1;
    assert_eq!(
        unhex(pin("msg_death_flag")),
        [0x83, 0x67, 0x5c, 0xfe],
        "死亡站 and [edi+0x5c],-2"
    );
    assert_eq!(d_flag, d_call + 2, "死亡站清 bit0 在槽调用之后");
    assert_eq!(
        unhex(pin("msg_flesh_flag")),
        [0x81, 0x4e, 0x5c, 0x00, 0x04, 0x00, 0x00],
        "腐朽站 or [esi+0x5c],0x400"
    );
    assert_eq!(
        unhex(pin("msg_bone_flag")),
        [
            0x81, 0x66, 0x5c, 0xff, 0xfb, 0xff, 0xff, 0x8b, 0xce, 0x81, 0x4e, 0x5c, 0x00, 0x08,
            0x00, 0x00, 0x6a, 0x01
        ],
        "骨站 and [esi+0x5c],~0x400 后 or 0x800"
    );
    assert_eq!(
        &unhex(pin("msg_dissipate"))[..4],
        &[0x83, 0x61, 0x5c, 0xfe],
        "消散站入口清 bit0"
    );
    assert_eq!(hex_after(l, "入口 "), lifecycle::FN_HANDLER_DEATH);
    assert_eq!(
        LifecycleStation::Death.handler(),
        lifecycle::FN_HANDLER_DEATH
    );

    // I4：S8.23 两路＝mode 压栈址（push 1）＋返回时长两路。
    let l = pass_line("I4");
    assert_eq!(
        bytes_at(&img, hex_after(l, "mode 压栈 "), 2),
        [0x6a, 0x01],
        "I4 mode 压栈"
    );
    assert_eq!(hex_after(l, "入口 "), lifecycle::FN_BIRTH_STAND);
    let route = |slot: u32| -> Slot4 {
        let at = l.find(&format!("+{slot:#x}(")).unwrap() + format!("+{slot:#x}").len();
        let (lit, _) = parse_lit(l, at).unwrap();
        let v = ints(&lit);
        assert_eq!(v.len(), 3, "I4 站三元 {lit:?}");
        (slot, v[0] as u32, v[1] as u32, v[2] as u32)
    };
    let (via90, via8c) = (route(SLOT_90), route(SLOT_8C));
    assert_eq!(via90, (SLOT_90, 4, 0, 1));
    assert_eq!(via8c, (SLOT_8C, 4, 0x200, 1));
    let md = def_media();
    let mut a = fresh(&md);
    a.request_birth_stand(&md, true);
    assert_eq!(slots_of(&mut a)[1], via90, "非零时长 ⇒ +0x90 路");
    let zero = media_of(&[("birth", 0, 0, true), ("stand", 0, 3000, false)]);
    let mut a = fresh(&zero);
    a.request_birth_stand(&zero, true);
    assert_eq!(slots_of(&mut a)[1], via8c, "零时长 ⇒ +0x8c 路");

    // I5：S8.30 两路选择量站（je）＋mode 压栈址（push eax）＋宿主入口。
    let l = pass_line("I5");
    let sel = hex_after(l, "（");
    assert!(l.contains(&format!("（{sel:#x} je）")), "I5 选择量站 je");
    let op = bytes_at(&img, sel, 2);
    assert!(
        op[0] == 0x74 || (op[0] == 0x0f && op[1] == 0x84),
        "I5 je 编码 {op:02x?}"
    );
    assert_eq!(
        bytes_at(&img, hex_after(l, "mode 压栈 "), 1),
        [0x50],
        "I5 push eax"
    );
    assert_eq!(hex_after(l, "入口 "), engine::FN_BIDIRECTIONAL_STAND);

    // I9：旗 0x4000000 写方链——vt+0x80＝FUN_6f67c4d0；FUN_6f6a1250 以掩码 0x4000000 调 FUN_6f186d40（只落注记与字节门）。
    let l = note_line("I9");
    assert!(l.contains("FUN_6f67c4d0") && l.contains("FUN_6f6a1250"));
    assert_eq!(lifecycle::FN_UNIT_FLAG_SET_BODY, 0x6f6a1250);
    assert!(l.contains("0x4000000"));
    assert_eq!(SPRITE_FLAG_0X4000000, 0x0400_0000);
    assert_eq!(VT_SLOTS[2], (0x80, 0x6f67c4d0));
    let base = lifecycle::FN_UNIT_FLAG_SET_BODY;
    let body = bytes_at(&img, base, 0x18);
    let site = (0..body.len() - 5)
        .find(|&i| body[i] == 0xe8)
        .expect("FUN_6f6a1250 内 E8");
    assert_eq!(
        call_target(&img, base + site as u32),
        0x6f186d40,
        "FUN_6f186d40 调用目标"
    );
    assert!(
        body[..site].ends_with(&[0xba, 0x00, 0x00, 0x00, 0x04]),
        "mov edx, 0x4000000 紧前于调用"
    );

    // vt+0x80 体：`byte [unit+0x20]&1` 门后清 `[unit+0x5c]` bit3（E-0336 ④）。
    // vt80_body 共 23 字节＝13 序言＋6 `je rel32`＋4 `and [esi+0x5c],0xfffffff7`。
    let vt80 = unhex(pin("vt80_body"));
    assert_eq!(
        &vt80[..13],
        &[0x55, 0x8b, 0xec, 0x83, 0xec, 0x18, 0x56, 0x8b, 0xf1, 0xf6, 0x46, 0x20, 0x01],
        "vt+0x80 test byte [esi+0x20],1"
    );
    assert_eq!(&vt80[13..15], &[0x0f, 0x84], "vt+0x80 je rel32");
    assert_eq!(
        &vt80[19..23],
        &[0x83, 0x66, 0x5c, 0xf7],
        "vt+0x80 and [esi+0x5c],-9"
    );

    // A11：派发站清单——每站 E8 且目标∈两派发包装；站前 40 字节内以 mov edx／push 形出现的 kind 常量须与清单一致
    // （同族邻站复用 edx 者无常量）；本面建模的四站（绘制入口两支）与重发站必带显式常量。
    let l = note_line("A11");
    let at = l.find("）：").unwrap() + "）：".len();
    let (Lit::List(stations), _) = parse_lit(l, at).unwrap() else {
        unreachable!()
    };
    assert_eq!(stations.len(), 26, "A11 站数");
    let mut explicit = 0usize;
    for st in &stations {
        let Lit::List(pair) = st else {
            panic!("A11 站非二元：{st:?}")
        };
        let (Lit::Str(site), Lit::Str(kind)) = (&pair[0], &pair[1]) else {
            panic!("A11 站非字符串二元：{pair:?}")
        };
        let (site, kind) = (
            u32::from_str_radix(site.trim_start_matches("0x"), 16).unwrap(),
            u8::from_str_radix(kind, 10).unwrap(),
        );
        assert!(
            [
                sprite_event::FN_EVENT_DISPATCH,
                sprite_event::FN_EVENT_DISPATCH_OLD
            ]
            .contains(&call_target(&img, site)),
            "A11 站 {site:#010x} 目标"
        );
        let win = bytes_at(&img, site - 40, 40);
        let mut forms = Vec::new();
        for i in 0..win.len() - 5 {
            if win[i] == 0xba && win[i + 1] == kind && win[i + 2..i + 5] == [0, 0, 0] {
                forms.push("mov edx");
            }
            if win[i] == 0x68 && win[i + 1] == kind && win[i + 2..i + 5] == [0, 0, 0] {
                forms.push("push imm32");
            }
            if win[i] == 0x6a && win[i + 1] == kind {
                forms.push("push imm8");
            }
        }
        if !forms.is_empty() {
            explicit += 1;
        }
        if [
            0x6f182499u32,
            0x6f1824a9,
            0x6f1824c2,
            0x6f1824d2,
            0x6f677ddb,
        ]
        .contains(&site)
        {
            assert!(
                forms.contains(&"mov edx"),
                "站 {site:#010x} kind {kind} 常量"
            );
        }
    }
    assert_eq!(explicit, 22, "A11 显式 kind 常量站数");

    // 消息分派体：选择子表×跳转表的有 case 集＝产品表；四站处理器地址＝产品表。
    assert_eq!(
        lifecycle::SELECTOR_TABLE_VA - lifecycle::JUMP_TABLE_VA,
        4 * lifecycle::JUMP_TABLE_LEN,
        "跳转表长＝选择子表距"
    );
    assert_eq!(lifecycle::JUMP_TABLE_LEN, 25);
    assert_eq!(
        (lifecycle::RANGE_FIRST_ID, lifecycle::RANGE_LEN),
        (0xd0146, 0x8f)
    );
    let mut handled: Vec<u32> = Vec::new();
    for k in 0..lifecycle::RANGE_LEN {
        let sel = u32::from(bytes_at(&img, lifecycle::SELECTOR_TABLE_VA + k, 1)[0]);
        assert!(sel < lifecycle::JUMP_TABLE_LEN, "选择子值域");
        let case = u32_at(&img, lifecycle::JUMP_TABLE_VA + 4 * sel);
        if case != lifecycle::DISPATCH_DEFAULT {
            handled.push(lifecycle::RANGE_FIRST_ID + k);
        }
    }
    assert_eq!(
        handled,
        lifecycle::RANGE_HANDLED_MESSAGE_IDS.to_vec(),
        "范围内有 case 的消息 id"
    );
    assert_eq!(lifecycle::RANGE_HANDLED_MESSAGE_IDS.len(), 24);
    assert_eq!(
        bytes_at(&img, lifecycle::DISPATCH_DEFAULT, 7),
        [0x33, 0xc0, 0x5e, 0x5d, 0xc2, 0x04, 0x00]
    );
    for st in LifecycleStation::ALL {
        let id = st.message_id();
        let k = id - lifecycle::RANGE_FIRST_ID;
        let sel = u32::from(bytes_at(&img, lifecycle::SELECTOR_TABLE_VA + k, 1)[0]);
        let case = u32_at(&img, lifecycle::JUMP_TABLE_VA + 4 * sel);
        assert_ne!(case, lifecycle::DISPATCH_DEFAULT, "{st:?} 有 case");
        assert_eq!(
            bytes_at(&img, case, 2),
            [0x8b, 0xce],
            "{st:?} case 头 mov ecx,esi"
        );
        assert_eq!(call_target(&img, case + 2), st.handler(), "{st:?} 处理器");
    }
    // 直接比较链（分派体头部三段针脚的立即数机械派生）：`cmp eax,0xd0145`；`cmp eax,0xd0005`；
    // `sub eax,0x80264`（命中）/`dec eax`（+1）/`sub eax,K`（+1+K）；`sub eax,0xd0006`（命中）/`sub eax,8`（+8）。
    let imm32 = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let head = unhex(pin("dispatcher_head"));
    assert_eq!(
        &head[..6],
        &[0x8b, 0x4d, 0x08, 0x8b, 0x41, 0x08],
        "分派体头 mov ecx,[ebp+8]; mov eax,[ecx+8]"
    );
    assert_eq!(head[6], 0x3d, "cmp eax, imm32");
    let id_d0145 = imm32(&head, 7);
    let mid = unhex(pin("dispatcher_chain_mid"));
    assert_eq!(mid[0], 0x3d, "cmp eax, imm32");
    let id_d0005 = imm32(&mid, 1);
    assert_eq!(&mid[5..7], &[0x77, 0x5c], "ja 范围支");
    let i_80264 = 1 + mid[1..].iter().position(|&b| b == 0x2d).unwrap();
    let id_80264 = imm32(&mid, i_80264 + 1);
    let tail = &mid[i_80264 + 5..];
    assert_eq!(tail[0], 0x74, "je 0x80264");
    assert_eq!(tail[2], 0x48, "dec eax ⇒ +1");
    assert_eq!(tail[3], 0x74, "je 0x80265");
    let i_sub = 1 + tail[1..].iter().position(|&b| b == 0x2d).unwrap();
    let id_derived = id_80264
        .wrapping_add(1)
        .wrapping_add(imm32(tail, i_sub + 1));
    let d6 = unhex(pin("dispatcher_chain_d0006"));
    assert_eq!(d6[0], 0x2d, "sub eax, imm32");
    let id_d0006 = imm32(&d6, 1);
    assert!(
        d6.windows(3).any(|w| w == [0x83, 0xe8, 0x08]),
        "sub eax,8 ⇒ +8"
    );
    let mut direct = vec![
        id_d0145,
        id_d0005,
        id_d0006,
        id_d0006 + 8,
        id_80264,
        id_80264 + 1,
        id_derived,
    ];
    direct.sort_unstable();
    assert_eq!(
        direct,
        lifecycle::DIRECT_MESSAGE_IDS,
        "直接比较链七 id（自字节派生）＝产品表"
    );
    assert_eq!(
        id_derived, 0xd0004,
        "第五支＝0xd0004（E-0336 ⑤ 登记为 0xD0205——出入列勘误候选）"
    );
}

// ═══════════════════════════
// (a) 精灵事件核：登记／派发／一次性／槽1 回写 vs 槽2 不回写（B1–B5）＋kind7 查询默认值（B6）
// ═══════════════════════════

#[test]
fn b1_b4_event_core() {
    let md = def_media();
    // B1：登记 FUN_6f18edb0(精灵,kind,回调,单位,浮点)——旗字节 |= 4、回调／浮点写入（旗字节初值保持）。
    let l1 = pass_line("B1");
    let kind = u8::try_from(int_after(l1, "edb0(精灵,")).unwrap();
    let flag0 = u8::try_from(int_after(l1, "旗字节初值 ")).unwrap();
    let float = float_after(l1, "单位,") as f32;
    let mut a = fresh(&md);
    assert_eq!(a.event(kind).flags, flag0, "登记前旗字节");
    assert_eq!(a.event(kind).callback, None);
    assert!(!a.event_registered(kind));
    a.register_event(kind, EventCallback::StandSwitch, float);
    assert_eq!(a.event(kind).flags, flag0 | EVENT_FLAG_REGISTERED);
    assert_eq!(a.event(kind).callback, Some(EventCallback::StandSwitch));
    assert_eq!(a.event(kind).float_arg.to_bits(), float.to_bits());
    assert!(a.event_registered(kind));
    assert_eq!(a.event(kind).cur, EVENT_RESULT_INITIAL);

    // B2：派发一次⇒真实切换回调执行、登记位自清（探针 sec_b：'lga' 记录 +0xc0=300.0／+0xc4=0.0）。
    let l2 = pass_line("B2");
    a.side.lga_rate_c0 = 300.0;
    a.side.lga_vel_c4 = 0.0;
    let st = paren_triple_after(l2, "站 (");
    let d = a.dispatch_event(&md, kind);
    assert!(d.ran, "B2 进回调");
    assert_eq!(slots_of(&mut a), slots_8c(&[st]));
    assert_eq!(tags_of(&a), tags_lit(&lit_after(l2, "标签表 ")));
    let ring2 = ring_lit(&lit_after(l2, "环 "));
    assert_eq!(ring_of(&a), ring2, "B2 环");
    assert_eq!(ring2.len(), 1);
    assert!(!a.event_registered(kind), "B2 登记位自清");
    // 站 (5,0x40,1) mode≠0 ⇒ 产品审计流记订单通知（R100 既有语义；引擎侧 vt[0x98] 由探针旁效）。
    assert_eq!(
        a.take_side_events(),
        vec![AnimSideEvent::OrderNotify],
        "B2 旁路＝订单通知（mode≠0）"
    );

    // B3：第二次派发不再进回调（一次性）。
    let l3 = pass_line("B3");
    let Lit::List(keep) = lit_after(l3, "不变 ") else {
        panic!("B3 保持量非表")
    };
    let before = ring_of(&a);
    let d = a.dispatch_event(&md, kind);
    assert!(!d.ran, "B3 一次性");
    assert!(slots_of(&mut a).is_empty(), "B3 无槽调用");
    assert_eq!(tags_of(&a), tags_lit(&keep[0]));
    assert_eq!(ring_of(&a), ring_lit(&keep[1]));
    assert_eq!(ring_of(&a), before);

    // B4：派发出参 out[0]＝记录 +0x1c（kind8 旗字节 bit1 ⇒ 槽2 路：回调写入不回写记录）。
    let l4 = pass_line("B4");
    let want = int_after(l4, "+0x1c=") as i32;
    assert_eq!(d.out.words[0], want as u32);
    assert_eq!(a.event(kind).cur, want);
    assert_eq!(
        (d.out.words[1], d.out.words[2]),
        (0, 0),
        "class 5 出参只写首字"
    );
    assert_ne!(
        a.event(kind).flags & EVENT_FLAG_NO_WRITEBACK,
        0,
        "kind8 旗字节 bit1"
    );
    assert_eq!(kind, EVENT_KIND_SWITCH);
    assert_eq!(flag0, EVENT_FLAG_NO_WRITEBACK);
}

#[test]
fn b5_slot1_writeback_vs_slot2() {
    let md = def_media();
    let l = pass_line("B5");
    let wrote = int_after(l, "写 *edx=") as i32;
    let kinds = ints_after_all(l, "kind");
    let curs = ints_after_all(l, "记录 cur=");
    let old = int_after(l, "旧派发包装返回 ") as i32;
    assert_eq!((kinds.len(), curs.len()), (2, 2), "B5 两组");
    let (k8, k3) = (kinds[0] as u8, kinds[1] as u8);
    let mut a = fresh(&md);
    a.register_event(k8, EventCallback::WritesCur(wrote), 0.0);
    assert!(a.dispatch_event(&md, k8).ran);
    assert_eq!(a.event(k8).cur, curs[0] as i32, "槽2 路：回调写入不回写");
    assert_eq!(a.event(k8).flags & EVENT_FLAG_SETTER_CHANGED, 0);
    a.register_event(k3, EventCallback::WritesCur(wrote), 0.0);
    let d = a.dispatch_event(&md, k3);
    assert!(d.ran);
    assert_eq!(a.event(k3).cur, curs[1] as i32, "槽1 路：setter 回写");
    assert_eq!(a.event(k3).cur as u32, d.out.words[0]);
    assert_ne!(
        a.event(k3).flags & EVENT_FLAG_SETTER_CHANGED,
        0,
        "setter 置变更标"
    );
    assert_eq!(a.dispatch_event_cur(&md, k3), old, "旧派发包装返回记录 cur");
    assert!(!a.dispatch_event(&md, k3).ran, "一次性");
    // setter 槽：值未变不置变更标。
    let flags = a.event(k3).flags;
    a.set_event_cur(k3, curs[1] as i32);
    assert_eq!(a.event(k3).flags, flags);
    a.set_event_cur(k3, 7);
    assert_eq!(a.event(k3).cur, 7);
    assert_eq!(a.dispatch_event_cur(&md, k3), 7);
}

#[test]
fn b6_kind7_query_default() {
    let md = def_media();
    let l = pass_line("B6");
    let got = float_after(l, "out[0]=");
    // 探针 sec_b：[0x1ec]=1、[0x2f8]=[0x2fc]=300.0、[0x300]=123.0 ⇒ FUN_6f677d50(单位) 以 kind7 登记等速查询体。
    let mut a = fresh(&md);
    a.side.f1ec = 1;
    a.side.f2f8 = 300.0;
    a.side.f2fc = 300.0;
    a.side.f300 = got as f32;
    a.register_walk_speed();
    assert_eq!(
        a.event(EVENT_KIND_WALK_SPEED).callback,
        Some(EventCallback::SpeedQueryEqual)
    );
    let d = a.dispatch_event(&md, EVENT_KIND_WALK_SPEED);
    assert!(d.ran, "kind7 已登记");
    assert_eq!(d.out.words[0], (got as f32).to_bits(), "出参＝[unit+0x300]");
    assert!(
        (f64::from(f32::from_bits(d.out.words[0])) - got).abs() < 1e-6,
        "B6 out[0]"
    );
    assert_eq!(
        a.event(EVENT_KIND_WALK_SPEED).cur as u32,
        d.out.words[0],
        "槽1 路 setter 回写记录 cur"
    );
    assert!(!a.event_registered(EVENT_KIND_WALK_SPEED));
    assert!(!a.event_registered(EVENT_KIND_SWITCH), "kind8 未登记");
    assert!(a.take_side_events().is_empty());
}

// ═══════════════════════════
// (d) 读出域与两切换门（C1–C3）＋swim 同步（D1）
// ═══════════════════════════

#[test]
fn c1_c2_rate_readout_bits() {
    // C1：真字节变换表（+0xc4 原值；+0xc0 位级：指数域≠0 ⇒ +0x02800000，否则原值）。
    let l = pass_line("C1");
    let body = &l[l.find("+0xc0=").unwrap()..];
    let mut n = 0;
    for part in body.split('；') {
        let c0 = hex32(num_token(&part["+0xc0=".len()..]));
        let vel = hex32(num_token(
            &part[part.find("分量=").unwrap() + "分量=".len()..],
        ));
        let rate = hex32(num_token(
            &part[part.find("速率=").unwrap() + "速率=".len()..],
        ));
        assert_eq!(
            rate_readout(f32::from_bits(c0)).to_bits(),
            rate,
            "C1 +0xc0={c0:08x}"
        );
        // 探针两域同置：分量读出＝记录 +0xc4 原值。
        let side = UnitSide {
            lga_rate_c0: f32::from_bits(c0),
            lga_vel_c4: f32::from_bits(c0),
            ..UnitSide::default()
        };
        assert_eq!(side.lga_vel_c4.to_bits(), vel, "C1 分量 +0xc0={c0:08x}");
        n += 1;
    }
    assert_eq!(n, 6, "C1 六例");
    // 位级式（探针 `expect`）：`v + (指数域≠0 ? 0x02800000 : 0)`。
    for stored in [
        0.0f32,
        1.0,
        -1.0,
        300.0,
        9.375,
        f32::MIN_POSITIVE,
        1e-40,
        2.0f32.powi(120),
    ] {
        let v = stored.to_bits();
        let want = v.wrapping_add(if v & 0x7f80_0000 != 0 { 0x0280_0000 } else { 0 });
        assert_eq!(rate_readout(stored).to_bits(), want, "位级式 {stored}");
    }
    // C2：位型锚。
    let l = pass_line("C2");
    let body = &l[l.find("+0xc0=").unwrap()..];
    let mut n = 0;
    for part in body.split('；') {
        let rest = &part["+0xc0=".len()..];
        let inp = if let Some(p) = rest.find('(') {
            hex32(&rest[p + 1..p + 9])
        } else {
            let t = num_token(rest);
            let neg = t.starts_with(['−', '-']);
            let f = t
                .trim_start_matches(['−', '-'])
                .trim_end_matches('f')
                .parse::<f32>()
                .unwrap();
            (if neg { -f } else { f }).to_bits()
        };
        let out = match rest.find("读出=") {
            Some(p) => &rest[p + "读出=".len()..],
            None => &rest[rest.find("⇒").unwrap() + "⇒".len()..],
        };
        let want = hex32(num_token(out));
        assert_eq!(
            rate_readout(f32::from_bits(inp)).to_bits(),
            want,
            "C2 {part}"
        );
        n += 1;
    }
    assert_eq!(n, 3, "C2 三例");
}

#[test]
fn c3_stand_switch_six_cases() {
    let md = def_media();
    let l = pass_line("C3");
    let head = l[..l.find("例：").unwrap()].trim_end();
    let at = head.rfind(|c: char| !c.is_ascii_digit()).unwrap();
    let cases = parse_num(&head[at + head[at..].chars().next().unwrap().len_utf8()..]) as usize;
    let body = &l[l.find("例：").unwrap() + "例：".len()..];
    let mut n = 0;
    for part in body.split('；') {
        // `raw=300 cur=4 ⇒ [(5, 64, 1)]`
        let raw_tok = num_token(&part["raw=".len()..]);
        let raw: f32 = raw_tok.parse::<f64>().unwrap() as f32;
        let cur = int_after(part, "cur=");
        let (Lit::List(sl), _) = parse_lit(part, part.find("⇒").unwrap() + "⇒".len()).unwrap()
        else {
            unreachable!()
        };
        let want: Vec<(i64, i64, i64)> = sl.iter().map(ints3).collect();
        let mut a = fresh(&md);
        a.side.lga_rate_c0 = raw;
        a.side.lga_vel_c4 = 0.0;
        let issued = a.stand_switch(&md, cur as i32);
        assert_eq!(
            slots_of(&mut a),
            slots_8c(&want),
            "C3 raw={raw_tok} cur={cur}"
        );
        assert_eq!(
            issued,
            !want.is_empty(),
            "C3 发请求 raw={raw_tok} cur={cur}"
        );
        n += 1;
    }
    assert_eq!(n, cases, "C3 例数");
    assert_eq!(cases, 6);
    // 站立分量门 0.15f（站 0x6f64c70e）：读出不过速率门时按 |+0xc4| > 0.15f 判行进。
    for (vel, moving) in [
        (0.15f32, false),
        (0.16, true),
        (-0.16, true),
        (f32::NAN, false),
    ] {
        let mut a = fresh(&md);
        a.side.lga_vel_c4 = vel;
        assert_eq!(a.stand_switch(&md, 4), moving, "站立分量门 {vel}");
    }
}

#[test]
fn d1_swim_sync_four_steps() {
    let md = def_media();
    let l = pass_line("D1");
    let Lit::List(steps) = lit_after(l, "四步 ") else {
        panic!("D1 四步非表")
    };
    assert_eq!(steps.len(), 4, "D1 四步");
    let mut a = fresh(&md);
    a.side.f1fc = 0x20;
    for (i, step) in steps.iter().enumerate() {
        // 探针 sec_d：第 1–2 步 [unit+0x280] bit5 置、第 3–4 步清。
        a.side.f280 = if i < 2 { 0x20 } else { 0 };
        let ret = a.swim_sync();
        let Lit::List(pair) = step else {
            panic!("D1 步非二元：{step:?}")
        };
        assert_eq!(tags_of(&a), tags_lit(&pair[0]), "D1 第 {} 步标签表", i + 1);
        assert_eq!(
            i32::from(ret),
            as_int(&pair[1]) as i32,
            "D1 第 {} 步返回",
            i + 1
        );
    }
    assert!(l.contains("[unit+0x1fc]==0x20"), "D1 重请求前提");
    assert_eq!(engine::TAG_SWIM, 0x3c);
}

// ═══════════════════════════
// (e) 生命周期四站消息驱动（E1–E5）
// ═══════════════════════════

#[test]
fn e1_e5_lifecycle_messages() {
    let md = def_media();
    // 探针 sec_e：逐消息新单位，[unit+0x5c] 预置 flesh 值。
    let cases: [(&str, u32, u32, LifecycleStation); 5] = [
        ("E1", 0xd0155, 0x000, LifecycleStation::Death),
        ("E2", 0xd0158, 0x200, LifecycleStation::DecayFlesh),
        ("E3", 0xd0158, 0x000, LifecycleStation::DecayFlesh),
        ("E4", 0xd0159, 0x200, LifecycleStation::DecayBone),
        ("E5", 0xd015b, 0x000, LifecycleStation::Dissipate),
    ];
    for (tag, mid, before, station) in cases {
        let l = pass_line(tag);
        assert_eq!(int_after(l, "消息 ") as u32, mid, "{tag} 行内消息 id");
        assert_eq!(station.message_id(), mid, "{tag} 站消息 id");
        // 行文载处理器名者（E1／E5）按行钉站名；E2–E4 行文不带——处理器址由本测试尾 ALL 断言统一钉。
        if l.contains("FUN_") {
            assert!(
                l.contains(&format!("FUN_{:08x}", station.handler())),
                "{tag} 处理器"
            );
        }
        let mut a = fresh(&md);
        let mut flags = before;
        let out = a.post_message(&md, mid, &mut flags);
        assert_eq!(out, MessageOutcome::Station(station), "{tag} 结果");
        assert!(out.handled(), "{tag} 分派体返 1");
        // 站：`站 (tag,旗,mode)`（E3 整体跳过——无站）。
        let station_args: Option<(i64, i64, i64)> = if l.contains("整体跳过") {
            None
        } else {
            Some(paren_triple_after(l, "站 ("))
        };
        let want: Vec<Slot4> = station_args
            .iter()
            .map(|&t| slots_8c(&[t]))
            .flatten()
            .collect();
        // 槽体写主标签 `unit+0x2e0[0]←tag`；E2 另加 'flesh'。
        let mut tags: Vec<u32> = vec![station_args.map_or(0, |t| t.0 as u32)];
        if l.contains("加 'flesh'") {
            tags.push(int_after(l, "'flesh'(") as u32);
        }
        assert_eq!(slots_of(&mut a), want, "{tag} 站");
        assert_eq!(tags_of(&a), tags, "{tag} 标签表");
        if l.contains("主标签覆写 ") {
            assert_eq!(int_after(l, "主标签覆写 ") as u32, tags[0], "{tag} 主标签");
        }
        // [unit+0x5c]：清 bit0／清位／置位／flesh 位不清。
        if l.contains("清 bit0") || l.contains("入口清 [0x5c] bit0") {
            assert_eq!(flags & 1, 0, "{tag} bit0 清");
        }
        if l.contains("[0x5c] 清 0x") {
            assert_eq!(flags & int_after(l, "[0x5c] 清 ") as u32, 0, "{tag} 清位");
        }
        if l.contains("）置 0x") {
            assert_ne!(flags & int_after(l, "）置 ") as u32, 0, "{tag} 置位");
        }
        if l.contains("flesh 位 0x") {
            // 接手窗勘误：E4 行文两处「flesh 位 」——行首守卫句「∧ flesh 位 ⇒」与值句「flesh 位 0x200 不清」；
            // 首现提取落空（⇒ 后无数字），取末现。
            let at = l.rfind("flesh 位 ").unwrap() + "flesh 位 ".len();
            let mask = parse_num(num_token(&l[at..])) as u32;
            assert_ne!(flags & mask, 0, "{tag} flesh 位不清");
        }
        if tag == "E3" {
            assert_eq!(flags, before, "E3 整体跳过（位不动）");
        }
        assert_eq!(reqs_of(&mut a).len(), want.len(), "{tag} 请求数＝站数");
    }
    assert_eq!(engine::TAG_FLESH, 0x1b);
    assert_eq!(
        LifecycleStation::ALL.map(LifecycleStation::message_id),
        [0xd0155, 0xd0158, 0xd0159, 0xd015b]
    );
    assert_eq!(
        LifecycleStation::ALL.map(LifecycleStation::handler),
        [0x6f67e7b0, 0x6f67e8c0, 0x6f67e9d0, 0x6f67eb90]
    );
}

// ═══════════════════════════
// (f) 出生→站立两路（F1／F2＋附录 U2／U2B）
// ═══════════════════════════

#[test]
fn f1_f2_birth_stand_two_routes() {
    let md = def_media();
    let l1 = pass_line("F1");
    let dur = float_after(l1, "birth 返回 ");
    assert_eq!(
        chain_after(l1, "站序 "),
        vec![vec![0, 0x200, 1], vec![4, 0, 1]],
        "F1 站序"
    );
    assert!(l1.contains("+0x90 路"));
    let mut a = fresh(&md);
    assert_eq!(a.request_birth_stand(&md, false), None, "arg1==0 ⇒ 无请求");
    assert!(slots_of(&mut a).is_empty());
    assert!(reqs_of(&mut a).is_empty());
    let d = a.request_birth_stand(&md, true).unwrap();
    assert!((f64::from(d) - dur).abs() < 1e-6, "F1 返回 {d}");
    assert_eq!(d.to_bits(), 0x4053_3333, "F1 返回位型（附录 U2 同值）");
    assert_eq!(
        slots_of(&mut a),
        vec![(SLOT_8C, 0, 0x200, 1), (SLOT_90, 4, 0, 1)]
    );
    assert_eq!(reqs_of(&mut a), vec![(vec![0], 0x200), (vec![4], 1)]);

    let l2 = pass_line("F2");
    assert_eq!(ints(&lit_after(l2, "路 ")), vec![4, 0x200, 1], "F2 第二站");
    let zero = media_of(&[("birth", 0, 0, true), ("stand", 0, 3000, false)]);
    let mut a = fresh(&zero);
    assert_eq!(a.request_birth_stand(&zero, true), Some(0.0), "F2 零时长");
    assert_eq!(
        slots_of(&mut a),
        vec![(SLOT_8C, 0, 0x200, 1), (SLOT_8C, 4, 0x200, 1)]
    );
    assert_eq!(reqs_of(&mut a), vec![(vec![0], 0x200), (vec![4], 0x200)]);
}

#[test]
fn u2_birth_route_by_duration_bits() {
    let rows = u_lines("U2");
    let mut by_arg = [0usize; 2];
    for line in &rows {
        let mut c = Cur::new(line);
        let arg1 = c.dec();
        let dbits = c.hex();
        let slots = triples(&c.lit());
        let reqs = reqs_lit(&c.lit());
        assert_eq!(slots.len(), reqs.len(), "U2 {line}");
        let route = birth_second_route(f32::from_bits(dbits));
        by_arg[arg1 as usize] += 1;
        if arg1 == 0 {
            assert!(slots.is_empty() && reqs.is_empty(), "U2 arg1=0：{line}");
            // arg1==0：首站不发、无请求；选路函数只由时长决定（下方逐行核对）。
            let m = def_media();
            let mut a = fresh(&m);
            assert_eq!(
                a.request_birth_stand(&m, false),
                None,
                "U2 arg1=0 无请求：{line}"
            );
            assert!(
                slots_of(&mut a).is_empty() && reqs_of(&mut a).is_empty(),
                "U2 arg1=0：{line}"
            );
            continue;
        }
        assert_eq!(slots[0], (0, 0x200, 1), "U2 首站：{line}");
        // 向量的槽入口三元＝(tag,旗,mode)，槽号由旗字区分：+0x90 ⇒ (4,0,1)、+0x8c ⇒ (4,0x200,1)
        // ——按时长选路（U2 表两式并存：≠0 ⇒ 512=0x200 无、==0 ⇒ (4,0x200,1)），见下两断言。
        let second: Slot4 = match route {
            BirthSecondRoute::ViaSlot90 => (SLOT_90, 4, 0, 1),
            BirthSecondRoute::ViaSlot8c => (SLOT_8C, 4, 0x200, 1),
        };
        assert_eq!(
            (second.2, second.3),
            (slots[1].1 as u32, slots[1].2 as u32),
            "U2 次站：{line}"
        );
        // 有序相等 ⇒ +0x8c（NaN／inf／非零最小数走 +0x90——K1：NaN 不走相等支）。
        assert_eq!(
            slots[1],
            if f32::from_bits(dbits) == 0.0 {
                (4, 0x200, 1)
            } else {
                (4, 0, 1)
            },
            "U2 次站三元＝按时长有序相等：{line}"
        );
        assert_eq!(
            route == BirthSecondRoute::ViaSlot8c,
            f32::from_bits(dbits) == 0.0
        );
        // 方法层：产品媒体时长可表示的两行（3.3／+0.0）逐站对拍。
        if let Some(end) = match dbits {
            0x4053_3333 => Some(3300u32),
            0x0000_0000 => Some(0),
            _ => None,
        } {
            let m = media_of(&[("birth", 0, end, true), ("stand", end, end + 3000, false)]);
            let mut a = fresh(&m);
            let d = a.request_birth_stand(&m, true).unwrap();
            assert_eq!(d.to_bits(), dbits, "U2 返回时长位型：{line}");
            assert_eq!(
                slots_of(&mut a),
                vec![(SLOT_8C, 0, 0x200, 1), second],
                "U2 站：{line}"
            );
            assert_eq!(reqs_of(&mut a), reqs, "U2 请求体：{line}");
        }
    }
    assert_eq!(by_arg, [6, 6], "U2 两档各六行");

    // U2B：无 birth 序列的媒体——槽 (0,0x200,1) 零候选 ⇒ 返 0.0 ⇒ +0x8c 路。
    let rows = u_lines("U2B");
    assert_eq!(rows.len(), 2);
    let nb = no_birth_media();
    for line in &rows {
        let mut c = Cur::new(line);
        let arg1 = c.dec();
        let slots = triples(&c.lit());
        let reqs = reqs_lit(&c.lit());
        let mut a = fresh(&nb);
        let d = a.request_birth_stand(&nb, arg1 != 0);
        assert_eq!(slots_of(&mut a), slots_8c(&slots), "U2B 站：{line}");
        assert_eq!(reqs_of(&mut a), reqs, "U2B 请求体：{line}");
        assert_eq!(
            d,
            if arg1 == 0 { None } else { Some(0.0) },
            "U2B 返回：{line}"
        );
    }
}

// ═══════════════════════════
// (g) 队列：深队列判据／bit12 保队换头／按索引排队（G1–G4＋附录 U3）＋旗 0x10 两体（G5）
// ═══════════════════════════

#[test]
fn g1_g4_queue_vectors() {
    // G1／G2：深队列排队判据＝入队前环尾记录首候选的循环性。
    let l1 = pass_line("G1");
    let l2 = pass_line("G2");
    assert!(l1.contains("环尾记录") && l2.contains("环尾循环 ∧ 无 bit1"));
    let depth1 = int_after(l1, "新记录入队（深 ") as usize;
    let r2 = ring_lit(&lit_after(l2, "——"));
    let md = depth2_media(true, false);
    let mut a = fresh(&md);
    a.slot_8c(&md, 1, 0, 0);
    a.slot_8c(&md, 5, 2, 0);
    a.slot_8c(&md, 4, 1, 0);
    assert_eq!(a.depth(), depth1, "G1 深");
    assert_eq!(depth1, 3);
    assert_eq!(ring_of(&a)[2].1, 4, "G1 新记录在尾");
    let md = depth2_media(false, true);
    let mut a = fresh(&md);
    a.slot_8c(&md, 1, 0, 0);
    a.slot_8c(&md, 5, 2, 0);
    a.slot_8c(&md, 4, 1, 0);
    assert_eq!(ring_of(&a), r2, "G2 新记录弃");
    assert_eq!(r2.len(), 2);

    // G3：旗 bit12 替换支＝保队换头；无 bit12＝截队换头。
    let l3 = pass_line("G3");
    let r3 = rings_in_line(l3);
    assert_eq!(r3.len(), 2, "G3 两环");
    assert_eq!(int_after(l3, "bit12（") as u32, ring::FLAG_KEEP_TAIL_0X1000);
    assert!(l3.contains("尾保留") && l3.contains("截到深 1"));
    let md = depth2_media(false, false);
    let mut a = fresh(&md);
    a.slot_8c(&md, 1, 0, 0);
    a.slot_8c(&md, 5, 2, 0);
    a.slot_8c(&md, 4, ring::FLAG_KEEP_TAIL_0X1000, 0);
    assert_eq!(ring_of(&a), r3[0], "G3 bit12 保队换头");
    let mut a = fresh(&md);
    a.slot_8c(&md, 1, 0, 0);
    a.slot_8c(&md, 5, 2, 0);
    a.slot_8c(&md, 4, 0, 0);
    assert_eq!(ring_of(&a), r3[1], "G3 截队换头");

    // G4：按索引体排队路——记录首 id −2、候选 [idx]。
    let l4 = pass_line("G4");
    let idx = int_after(l4, "FUN_6f186820(精灵,") as u32;
    let flag = int_after(l4, ",旗") as u32;
    assert_eq!(int_after(l4, "首 id="), i64::from(ring::BY_INDEX_FIRST_ID));
    let r4 = ring_lit(&lit_after(l4, "——"));
    let mut a = fresh(&md);
    a.slot_8c(&md, 1, 0, 0);
    a.slot_8c(&md, 5, 2, 0);
    a.request_index(&md, idx, flag);
    assert_eq!(ring_of(&a), r4, "G4 环");
    assert_eq!(
        (r4.len(), r4[2].1, r4[2].3.clone()),
        (3, -2, vec![i64::from(idx)])
    );
}

/// 行内全部四元环字面量（`环 [..]`）。
fn rings_in_line(line: &str) -> Vec<Ring> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = line[from..].find("环 ") {
        let at = from + p + "环 ".len();
        if line[at..].starts_with('[') {
            out.push(ring_lit(&parse_lit(line, at).unwrap().0));
        }
        from = at;
    }
    out
}

#[test]
fn g5_flag_0x10_bodies() {
    let md = def_media();
    let l = pass_line("G5");
    let saved = int_after(l, "本例 ") as u32;
    let reads = hex_after_all(l, "读数 ");
    let ret = int_after(l, "、返 ") as u32;
    assert_eq!(reads.len(), 2, "G5 两读数");
    // 读数依行内次序：先 edx==0（清 0x10）、后 edx≠0（置 0x10）。
    let (clear, set) = (reads[0], reads[1]);
    let mut a = fresh(&md);
    // 初值＝`读数 00000090`（探针：0x10|0x80）。
    a.clock_mut().flags = set;
    assert_eq!(a.clock_mut().save_flag_0x10(), saved, "保存＝[+0x54]&0x10");
    assert_eq!(a.clock_mut().restore_flag_0x10(false), ret, "edx==0 返");
    assert_eq!(a.clock().flags, clear, "edx==0 ⇒ 清 0x10");
    assert_eq!(a.clock_mut().restore_flag_0x10(true), ret, "edx≠0 返");
    assert_eq!(a.clock().flags, set, "edx≠0 ⇒ 置 0x10");
    // 门：[+0x54]&0x80 清 ⇒ 返 0、不动旗。
    a.clock_mut().flags = saved;
    assert_eq!(a.clock_mut().restore_flag_0x10(true), 0);
    assert_eq!(a.clock().flags, saved);
    assert_eq!(a.clock_mut().restore_flag_0x10(false), 0);
    assert_eq!(a.clock().flags, saved);
    a.clock_mut().flags = 0;
    assert_eq!(a.clock_mut().save_flag_0x10(), 0);
    assert_eq!((saved, clear, set, ret), (0x10, 0x80, 0x90, 1));
}

// ═══════════════════════════
// H：Q7 定谳三向量（JASS 共核请求向量／回绕帧呈现读面／媒体分词尾读数）
// ═══════════════════════════

#[test]
fn h1_h3_q7_vectors() {
    // H1：SetUnitAnimation('Stand - 2') ⇒ 请求向量 [4, 4, 4]。
    let l1 = pass_line("H1");
    let Lit::Str(name) = lit_after(l1, "SetUnitAnimation(") else {
        panic!("H1 串")
    };
    let want = ints(&lit_after(l1, "请求向量="));
    let mut st = UnitAttrState::new();
    let ids = jass::common_core(&mut st, 7, &name, jass::NATIVE_FLAG_SET);
    assert_eq!(
        ids.iter().map(|&x| i64::from(x)).collect::<Vec<_>>(),
        want,
        "H1"
    );
    // H3：媒体分词对 'Stand - 2' 产出 [(1,4),(0,None)]——尾元组是 NUL 串尾读数、非停止信号。
    let l3 = pass_line("H3");
    let Lit::List(prod) = lit_after(l3, "产出 ") else {
        panic!("H3 产出非表")
    };
    let q = l3.find("'Stand").unwrap();
    let Lit::Str(name3) = parse_lit(l3, q).unwrap().0 else {
        panic!("H3 串")
    };
    let got = wordtable::media_id_set(&name3);
    // 产出元组＝(命中, id)：'Stand' 命中 ⇒ (1,4)；串尾 ⇒ (0,None)。产品的已解前缀＝命中元的 id。
    let resolved: Vec<u32> = prod
        .iter()
        .filter(|pair| as_int(&list(pair)[0]) != 0)
        .map(|pair| as_int(&list(pair)[1]) as u32)
        .collect();
    assert_eq!(got.ids, resolved, "H3 已解前缀");
    assert_eq!(prod.len(), 2, "H3 产出两元组");
    let tail = list(&prod[1]);
    assert_eq!(as_int(&tail[0]), 0, "H3 尾元组＝串尾读数（未命中）");
    assert!(matches!(&tail[1], Lit::Name(n) if n == "None"));
    // 接手窗勘误（B7：'遇首个表外词即止（返回 0）'）：'Stand - 2' 含表外词 ⇒ 引擎在此停止、保留已解前缀 [4]
    // ——观察 14 的「(0,None) 非停止信号」是读法更正（该元组＝串尾读数形、非独立停止标），非「未停止」。
    assert!(got.stopped, "H3 首个表外词即止（B7）");

    // H2：循环序列回绕帧（sw=0xfffe）动画对象 [+0x58] 保持旧序列号——呈现读面取动画对象序列域。
    let l2 = pass_line("H2");
    let count = int_after(l2, "出现 ") as usize;
    let old = int_after(l2, "保持旧序列号 ") as usize;
    let first = ints(&lit_after(l2, "首帧 "));
    let Lit::List(wraps) = lit_after(l2, "、回绕帧 ") else {
        panic!("H2 回绕帧非表")
    };
    let wraps: Vec<Vec<i64>> = wraps.iter().map(ints).collect();
    let md = media_of(&[("stand", 0, 3000, false), ("death", 3000, 6000, true)]);
    let mut a = UnitAnim::new(&md, 90000);
    a.slot_8c(&md, 4, 0, 0);
    let mut g = UnitAnimGlobals::default();
    a.draw(&mut g, &md, 100_000);
    assert_eq!(
        (i64::from(a.seq_word()), a.clock().seq() as i64),
        (first[0], first[1]),
        "H2 首帧"
    );
    let mut seen: Vec<Vec<i64>> = Vec::new();
    for k in 0..45i32 {
        a.draw(&mut g, &md, 100_000 + (k + 1) * 100);
        if a.seq_word() == 0xfffe {
            seen.push(vec![0xfffe, a.clock().seq() as i64]);
            // 呈现读面：回绕帧按动画对象序列域（旧序列的时间记录），不丢帧。
            assert!(a.sample_input().is_none(), "H2 回绕帧精灵读面空");
            let inp = a.render_sample_input().expect("H2 回绕帧呈现读面");
            assert_eq!(inp.seq, a.clock().seq());
            assert_eq!(inp.seq, old);
        }
    }
    assert_eq!(seen.len(), count, "H2 回绕帧次数");
    assert_eq!(seen, wraps, "H2 回绕帧读数");
}

// ═══════════════════════════
// 附录 U1：kind7 走速注册体＋习语向量
// ═══════════════════════════

#[test]
fn u1_walk_speed_registration_and_lahf() {
    let md = def_media();
    let rows = u_lines("U1");
    let mut direct_rows = 0;
    for line in &rows {
        let mut c = Cur::new(line);
        let f1ec = c.dec() as u32;
        let (lo, hi, f300, cb, fl) = (c.hex(), c.hex(), c.hex(), c.hex(), c.hex());
        let direct = c.tok().to_string();
        let mut a = fresh(&md);
        a.side.f1ec = f1ec;
        a.side.f2f8 = f32::from_bits(lo);
        a.side.f2fc = f32::from_bits(hi);
        a.side.f300 = f32::from_bits(f300);
        a.register_walk_speed();
        let evs = a.take_side_events();
        if f1ec == 0 {
            direct_rows += 1;
            // [unit+0x1ec]==0 ⇒ FUN_6f186f60(精灵, [unit+0x300]) 直写，不登记。
            assert_eq!((cb, fl), (0, 0), "U1 直写支：{line}");
            assert_eq!(direct, format!("{f300:08x}"), "U1 直写实参：{line}");
            assert!(
                !a.event_registered(EVENT_KIND_WALK_SPEED),
                "U1 直写支不登记：{line}"
            );
            assert_eq!(
                evs,
                vec![AnimSideEvent::WalkSpeedDirectWrite(f300)],
                "U1 直写支：{line}"
            );
            continue;
        }
        assert_eq!(direct, "-", "U1 登记支无直写：{line}");
        let equal = ordered_equal(f32::from_bits(lo), f32::from_bits(hi));
        let want = if cb == switch::FN_SPEED_QUERY_EQUAL {
            assert!(equal, "U1 等速形须有序相等：{line}");
            EventCallback::SpeedQueryEqual
        } else {
            assert_eq!(cb, switch::FN_SPEED_QUERY_MIXED, "U1 回调地址：{line}");
            assert!(!equal, "U1 混合形须非有序相等：{line}");
            EventCallback::SpeedQueryMixed
        };
        assert_eq!(
            a.event(EVENT_KIND_WALK_SPEED).callback,
            Some(want),
            "U1 {line}"
        );
        assert_eq!(
            a.event(EVENT_KIND_WALK_SPEED).float_arg.to_bits(),
            fl,
            "U1 浮点 {line}"
        );
        assert_eq!(fl, 0xbf80_0000, "U1 浮点＝−1.0f");
        assert!(a.event_registered(EVENT_KIND_WALK_SPEED));
        assert!(evs.is_empty(), "U1 登记支无旁路：{line}");
    }
    assert_eq!((rows.len(), direct_rows), (9, 1));
    // 习语公共函数：ucomiss+lahf+test ah,0x44 的 jnp ⇔ 有序相等（NaN ⇒ 不等；±0 ⇒ 相等）。
    assert!(ordered_equal(0.0, -0.0));
    assert!(ordered_equal(f32::INFINITY, f32::INFINITY));
    assert!(!ordered_equal(f32::NAN, f32::NAN));
    assert!(!ordered_equal(1.0, f32::NAN));
    assert!(!ordered_equal(100.0, 300.0));
    assert!(ordered_equal(-0.0, 0.0));
}

// ═══════════════════════════
// 附录 U3：替换路 bit12（保队换头；环头旗保持）
// ═══════════════════════════

#[test]
fn u3_bit12_replace_keeps_tail_and_head_flags() {
    let def = def_media();
    let d2 = depth2_media(false, false);
    let rows = u_lines("U3");
    assert_eq!(rows.len(), 11);
    for line in &rows {
        let mut c = Cur::new(line);
        let which = c.tok().to_string();
        let md: &UnitMedia = match which.as_str() {
            "DEF" => &def,
            "D2" => &d2,
            other => panic!("U3 媒体 {other}"),
        };
        let first = triples(&c.lit());
        let second = ints3(&c.lit());
        let poke = c.tok().to_string();
        let before = ring_lit(&c.lit());
        let after = ring_lit(&c.lit());
        let mut a = fresh(md);
        for (t, f, m) in &first {
            a.slot_8c(md, *t as u32, *f as u32, *m as u32);
        }
        assert_eq!(ring_of(&a), before, "U3 首请求后环：{line}");
        if poke != "-" {
            a.set_head_record_flags(hex32(&poke));
        }
        a.slot_8c(md, second.0 as u32, second.1 as u32, second.2 as u32);
        assert_eq!(ring_of(&a), after, "U3 次请求后环：{line}");
        let keep = second.1 as u32 & ring::FLAG_KEEP_TAIL_0X1000 != 0;
        if before.len() > 1 && after[0].1 != before[0].1 {
            // 换头：bit12 保尾、无 bit12 截尾；环头旗保持。
            assert_eq!(
                after.len(),
                if keep { before.len() } else { 1 },
                "U3 尾归宿：{line}"
            );
            if keep {
                // 保队换头：环头旗＝换头前的环头旗（手工置值优先；0x40 等位原样保留）。
                let head0 = if poke != "-" {
                    i64::from(hex32(&poke))
                } else {
                    before[0].0
                };
                assert_eq!(after[0].0, head0, "U3 环头旗保持：{line}");
            }
        }
    }
    assert_eq!(ring::FLAG_KEEP_TAIL_0X1000, 0x1000);
}

// ═══════════════════════════
// 附录 U4：kind7 查询覆写臂（等速形／混合形）
// ═══════════════════════════

#[test]
fn u4_kind7_override_arm() {
    let md = def_media();
    let rows = u_lines("U4");
    assert_eq!(rows.len(), 27);
    let mut forms = [0usize; 2];
    for line in &rows {
        let mut c = Cur::new(line);
        // 行首形标记＝探针登记的查询体（E＝等速形、M＝混合形）——按行登记，不由 [0x2f8]～[0x2fc] 重算
        // （有行 lo=hi 而形为 M／lo≠hi 而形为 E 的读数以探针登记为准；登记宿主与查询时的字段值可不同）。
        let form = c.tok().to_string();
        assert!(form == "E" || form == "M", "U4 形标记：{line}");
        forms[usize::from(form == "M")] += 1;
        let cur = c.dec() as i32;
        let stored = c.hex();
        let lo = c.hex();
        let hi = c.hex();
        let f300 = c.hex();
        let fac = c.hex();
        let out = c.hex();
        let rec = c.hex();
        let mut a = fresh(&md);
        a.side.f1ec = 1;
        a.side.f2f8 = f32::from_bits(lo);
        a.side.f2fc = f32::from_bits(hi);
        a.side.f300 = f32::from_bits(f300);
        a.side.lga_rate_c0 = f32::from_bits(stored);
        a.side.lga_vel_c4 = 0.0;
        a.side.sprite_factor_185a40 = Some(f32::from_bits(fac));
        a.register_event(
            EVENT_KIND_WALK_SPEED,
            if form == "M" {
                EventCallback::SpeedQueryMixed
            } else {
                EventCallback::SpeedQueryEqual
            },
            -1.0,
        );
        a.set_event_cur(EVENT_KIND_SWITCH, cur);
        let d = a.dispatch_event(&md, EVENT_KIND_WALK_SPEED);
        assert!(d.ran);
        assert_eq!(d.out.words[0], out, "U4 出参：{line}");
        assert_eq!(
            a.event(EVENT_KIND_WALK_SPEED).cur as u32,
            rec,
            "U4 记录 cur：{line}"
        );
        assert!(a.take_side_events().is_empty(), "U4 因子在档：{line}");
        assert_eq!(
            a.event(EVENT_KIND_SWITCH).cur,
            cur,
            "kind8 未登记：记录不动"
        );
    }
    assert_eq!(forms, [14, 13], "U4 两形行数");

    let probe = |callback: EventCallback, r: f32, lo: f32, hi: f32, f: f32| -> f32 {
        let mut a = fresh(&md);
        a.side.f1ec = 1;
        a.side.f2f8 = lo;
        a.side.f2fc = hi;
        a.side.f300 = 0.0;
        // probe 的 r＝读出域（读出＝存储×32，指数域≠0——C1 位级表）；存储域＝r÷32。
        a.side.lga_rate_c0 = r / 32.0;
        a.side.sprite_factor_185a40 = Some(f);
        a.register_event(EVENT_KIND_WALK_SPEED, callback, -1.0);
        a.set_event_cur(EVENT_KIND_SWITCH, 5);
        f32::from_bits(a.dispatch_event(&md, EVENT_KIND_WALK_SPEED).out.words[0])
    };
    // 因子缺省（FUN_6f185a40 语义未登记）⇒ 不写覆写、留审计事件。
    let mut a = fresh(&md);
    a.side.f1ec = 1;
    a.side.f2f8 = 300.0;
    a.side.f2fc = 300.0;
    a.side.f300 = 123.0;
    a.side.lga_rate_c0 = 300.0;
    a.register_walk_speed();
    a.set_event_cur(EVENT_KIND_SWITCH, 5);
    let d = a.dispatch_event(&md, EVENT_KIND_WALK_SPEED);
    assert_eq!(d.out.words[0], 123.0f32.to_bits(), "因子缺省：出参＝默认");
    assert_eq!(
        a.take_side_events(),
        vec![AnimSideEvent::SpeedOverrideUnmodelled]
    );
    // 等速形：乘、除两步 float32（`mulss`／`divss`）——`1/(f32(1/3)×9)` 两步得 0.33333334；
    // 混合形 x87 `fmul/fdivr` 一步取整得 0.33333331（scratch find_twostep.py 机械搜得的分叉点）。
    let (f, r, lo) = (1.0f32 / 3.0, 1.0f32, 9.0f32);
    assert_eq!(
        probe(EventCallback::SpeedQueryEqual, r, lo, lo, f),
        r / (f * lo)
    );
    let one_step = (f64::from(r) / (f64::from(f) * f64::from(lo))) as f32;
    assert_ne!(one_step, r / (f * lo), "两式在分叉点必不相等");
    assert_eq!(
        probe(EventCallback::SpeedQueryMixed, r, lo, lo, f),
        one_step
    );
    // 混合形：阈值取 nearer 一侧（|读出−[0x2fc]| ≤ |读出−[0x2f8]| 取 [0x2fc]，否则 [0x2f8]）。
    assert_eq!(
        probe(EventCallback::SpeedQueryMixed, 300.0, 100.0, 300.0, 1.0),
        1.0
    );
    assert_eq!(
        probe(EventCallback::SpeedQueryMixed, 100.0, 100.0, 300.0, 1.0),
        1.0
    );
    assert_eq!(
        probe(EventCallback::SpeedQueryMixed, 150.0, 100.0, 200.0, 7.0),
        // 等距 ⇒ 取 [0x2fc]=200（U4 M 行 `40960000 42c80000 43480000 3f800000 → 3f400000`＝同形 factor 1）。
        150.0f32 / (7.0 * 200.0)
    );
}

// ═══════════════════════════
// 附录 U5B／U5C：序列初始化体的旗 0x10 保存／恢复接线
// ═══════════════════════════

/// 取走旗 0x10 恢复调用的审计事件：(站, 实参 edx≠0, 返回值)。
fn restores(a: &mut UnitAnim) -> Vec<(RestoreStation, bool, u32)> {
    a.take_side_events()
        .into_iter()
        .filter_map(|e| match e {
            AnimSideEvent::FlagRestore {
                station,
                set,
                returned,
            } => Some((station, set, returned)),
            _ => None,
        })
        .collect()
}

#[test]
fn u5_init_flag_restore_wiring() {
    let md = def_media();
    // U5B（恢复门关——在档夹具把旗放在比真执行深一层的块上）：调用序的实参＝置序前 `旗&0x100 ∧ ¬0x200`、
    // 置序后＝保存值≠0；门关两站返 0。
    let rows = u_lines("U5B");
    assert_eq!(rows.len(), 36);
    for line in &rows {
        let mut c = Cur::new(line);
        let flag = c.hex();
        let _inner0 = c.hex();
        let Lit::List(calls) = c.lit() else {
            unreachable!()
        };
        let _after = c.hex();
        let sw = c.hex() as u16;
        let mut a = fresh(&md);
        a.slot_8c(&md, 4, flag, 0);
        a.clock_mut().flags = 0;
        let mut g = UnitAnimGlobals::default();
        a.init_sequence(&mut g, &md);
        assert_eq!(a.seq_word(), sw, "U5B 序列字：{line}");
        assert_eq!(sw, 4);
        assert_eq!(
            a.clock().flags & clock::ANIM_FLAG_HAS_GLOBALS,
            0,
            "U5B 恢复门关（终旗逐位归 U5C）：{line}"
        );
        let got: Vec<(bool, u32)> = restores(&mut a)
            .iter()
            .map(|(_, set, ret)| (*set, *ret))
            .collect();
        let want: Vec<(bool, u32)> = calls
            .iter()
            .map(|cl| {
                let v = ints(cl);
                (v[0] != 0, v[1] as u32)
            })
            .collect();
        assert_eq!(got, want, "U5B 调用序：{line}");
    }
    // U5C（旗在动画对象本尊 +0x54＝产品 `AnimClock::flags`）：调用序、返回值、终旗逐位。
    let rows = u_lines("U5C");
    assert_eq!(rows.len(), 144);
    for line in &rows {
        let mut c = Cur::new(line);
        let flag = c.hex();
        let obj0 = c.hex();
        let Lit::List(calls) = c.lit() else {
            unreachable!()
        };
        let after = c.hex();
        let sw = c.hex() as u16;
        let mut a = fresh(&md);
        a.slot_8c(&md, 4, flag, 0);
        a.clock_mut().flags = obj0;
        let mut g = UnitAnimGlobals::default();
        a.init_sequence(&mut g, &md);
        assert_eq!(a.clock().flags, after, "U5C 终旗：{line}");
        assert_eq!(a.seq_word(), sw, "U5C 序列字：{line}");
        // 调用序：`["save", …]`＝保存体观察站（双引号串 ⇒ Lit::Str；产品不留保存事件）；其后两站 (edx≠0, 返回值)。
        assert!(
            matches!(&calls[0], Lit::List(v) if matches!(&v[0], Lit::Str(s) if s == "save")),
            "U5C 首项保存站：{line}"
        );
        let got = restores(&mut a);
        let want: Vec<(bool, u32)> = calls[1..]
            .iter()
            .map(|cl| {
                let v = ints(cl);
                (v[0] != 0, v[1] as u32)
            })
            .collect();
        assert_eq!(
            got.iter().map(|(_, s, r)| (*s, *r)).collect::<Vec<_>>(),
            want,
            "U5C 调用序：{line}"
        );
        let stations: Vec<RestoreStation> = got.iter().map(|(s, _, _)| *s).collect();
        let want_stations: Vec<RestoreStation> = want
            .iter()
            .enumerate()
            .map(|(i, _)| {
                if i == 0 {
                    RestoreStation::PreSet
                } else {
                    RestoreStation::PostSet
                }
            })
            .collect();
        assert_eq!(stations, want_stations, "U5C 站序（置序前在前）：{line}");
        let gate = obj0 & 0x80 != 0;
        if flag & 0x300 != 0 {
            assert_eq!(want.len(), 2, "U5C 两站：{line}");
            assert_eq!(
                want[0].0,
                flag & 0x100 != 0 && flag & 0x200 == 0,
                "U5C 置序前实参：{line}"
            );
            assert_eq!(
                want[1].0,
                obj0 & 0x10 != 0,
                "U5C 置序后实参＝保存值≠0：{line}"
            );
            for (_, ret) in want {
                assert_eq!(ret != 0, gate, "U5C 门（[+0x54]&0x80）：{line}");
            }
        } else {
            assert!(want.is_empty(), "U5C 无恢复调用：{line}");
        }
        // 旁路：记录旗 0x80 ⇒ 速率通知；其余无。
        let mut b = fresh(&md);
        b.slot_8c(&md, 4, flag, 0);
        b.clock_mut().flags = obj0;
        b.init_sequence(&mut g, &md);
        let others: Vec<AnimSideEvent> = b
            .take_side_events()
            .into_iter()
            .filter(|e| !matches!(e, AnimSideEvent::FlagRestore { .. }))
            .collect();
        assert_eq!(
            others,
            if flag & ring::FLAG_RATE_NOTIFY != 0 {
                vec![AnimSideEvent::RateNotify]
            } else {
                Vec::new()
            },
            "U5C 旁路：{line}"
        );
    }
}

// ═══════════════════════════
// 附录 U6／U6B：消息分派体位级＋返回值
// ═══════════════════════════

#[test]
fn u6_message_dispatcher_bit_level() {
    let md = def_media();
    let mut rets: BTreeMap<(u32, u32), i64> = BTreeMap::new();
    for line in u_lines("U6B") {
        let mut c = Cur::new(line);
        let mid = c.hex();
        let before = c.hex();
        let tok = c.tok().to_string();
        if tok != "EXC" {
            rets.insert((mid, before), parse_num(&tok));
        }
    }
    let rows = u_lines("U6");
    assert_eq!(rows.len(), 88);
    let mut not_modelled = 0usize;
    let mut unhandled = 0usize;
    for line in &rows {
        let mut c = Cur::new(line);
        let mid = c.hex();
        let before = c.hex();
        let slots = triples(&c.lit());
        let tags = tags_lit(&c.lit());
        let after = c.hex();
        let mut a = fresh(&md);
        let mut flags = before;
        let out = a.post_message(&md, mid, &mut flags);
        assert_eq!(slots_of(&mut a), slots_8c(&slots), "U6 站：{line}");
        assert_eq!(tags_of(&a), tags, "U6 标签表：{line}");
        assert_eq!(flags, after, "U6 [0x5c]：{line}");
        if let Some(&eax) = rets.get(&(mid, before)) {
            assert_eq!(i64::from(out.handled()), eax, "U6B 返回值：{line}");
        }
        let station = LifecycleStation::ALL
            .into_iter()
            .find(|s| s.message_id() == mid);
        let want = match station {
            Some(s) => MessageOutcome::Station(s),
            None if out.handled() => {
                not_modelled += 1;
                MessageOutcome::NotModelled { id: mid }
            }
            None => {
                unhandled += 1;
                MessageOutcome::Unhandled(mid)
            }
        };
        assert_eq!(out, want, "U6 分类：{line}");
    }
    assert_eq!(
        (not_modelled, unhandled),
        (33, 11),
        "U6 有 case 无动画面／无 case 行数"
    );
    assert_eq!(rets.len(), 20, "U6B 可跑行");
    // 有 case 无动画面的 id：只回报、分派体返 1、不碰动画态。
    let mut a = fresh(&md);
    let mut flags = 0x200;
    assert_eq!(
        a.post_message(&md, 0xd015a, &mut flags),
        MessageOutcome::NotModelled { id: 0xd015a }
    );
    assert!(flags == 0x200);
    assert!(slots_of(&mut a).is_empty());
    assert_eq!(tags_of(&a), vec![0]);
    // 无 case：分派体返 0。
    assert_eq!(
        a.post_message(&md, 0xd01d5, &mut flags),
        MessageOutcome::Unhandled(0xd01d5)
    );
    assert!(!MessageOutcome::Unhandled(0).handled());
}

// ═══════════════════════════
// 附录 U7：发送方守卫位（条件树只记不入产品）
// ═══════════════════════════

#[test]
fn u7_death_transition_guard_bit() {
    let rows = u_lines("U7");
    assert_eq!(rows.len(), 17);
    let mut n = 0;
    for line in &rows {
        let mut c = Cur::new(line);
        let _arg0 = c.dec();
        let _arg1 = c.dec();
        let before = c.hex();
        let _f60 = c.hex();
        let r46 = c.dec();
        let r1e7 = c.dec();
        let Lit::List(ids) = c.lit() else {
            unreachable!()
        };
        if r46 != 0 || r1e7 != 0 {
            continue;
        }
        assert_eq!(
            death_transition_skipped(before),
            ids.is_empty(),
            "U7 守卫：{line}"
        );
        n += 1;
    }
    assert_eq!(n, 15, "U7 无外部门行");
    assert_eq!(lifecycle::DEATH_TRANSITION_SKIP_MASK_0XC00, 0xc00);
}

// ═══════════════════════════
// 附录 U8：两切换回调（含尾段）
// ═══════════════════════════

#[test]
fn u8_switch_callbacks_and_tails() {
    let md = def_media();
    let rows = u_lines("U8");
    assert_eq!(rows.len(), 14);
    for line in &rows {
        let mut c = Cur::new(line);
        let cb = c.tok().to_string();
        let cur = c.dec() as i32;
        let rate = c.hex();
        let f1fc = c.hex();
        let f280 = c.hex();
        let cur8 = c.dec() as i32;
        let pre = triples(&c.lit());
        let tags0: Option<Vec<u32>> = if c.peek() == b'-' {
            assert_eq!(c.tok(), "-");
            None
        } else {
            Some(tags_lit(&c.lit()))
        };
        let slots = triples(&c.lit());
        let tags = tags_lit(&c.lit());
        let ring = ring_lit(&c.lit());
        let reqs = reqs_lit(&c.lit());
        let mut a = fresh(&md);
        a.side.f1fc = f1fc;
        a.side.f280 = f280;
        a.side.lga_rate_c0 = f32::from_bits(rate);
        a.side.lga_vel_c4 = 0.0;
        for (t, f, m) in &pre {
            a.slot_8c(&md, *t as u32, *f as u32, *m as u32);
        }
        if let Some(tags0) = &tags0 {
            a.set_tags(tags0.clone());
        }
        a.set_event_cur(EVENT_KIND_SWITCH, cur8);
        let _ = slots_of(&mut a);
        let _ = reqs_of(&mut a);
        let _ = a.take_side_events();
        let issued = match cb.as_str() {
            "stand" => a.stand_switch(&md, cur),
            "walk" => a.walk_switch(&md, cur),
            other => panic!("U8 回调 {other}"),
        };
        assert_eq!(slots_of(&mut a), slots_8c(&slots), "U8 站：{line}");
        assert_eq!(tags_of(&a), tags, "U8 标签表：{line}");
        assert_eq!(ring_of(&a), ring, "U8 环：{line}");
        assert_eq!(reqs_of(&mut a), reqs, "U8 请求体：{line}");
        assert_eq!(issued, !slots.is_empty(), "U8 发请求：{line}");
        // 尾段：未发请求 ∧ [unit+0x1fc]==0x20 ∧ swim 同步体返真 ⇒ 重发体；重发体在 cur≠−2 时发一请求。
        let had_swim = tags0
            .as_ref()
            .is_some_and(|t| t.contains(&engine::TAG_SWIM));
        let synced = f1fc == 0x20 && had_swim != (f280 >> 5 & 1 == 1);
        assert_eq!(
            reqs.len(),
            usize::from(slots.len()) + usize::from(synced && !issued && cur8 != -2),
            "U8 尾段：{line}"
        );
    }
}

// ═══════════════════════════
// 附录 U9：每帧泵（绘制入口两派发站）
// ═══════════════════════════

#[test]
fn u9_frame_pump() {
    let md = def_media();
    let rows = u_lines("U9");
    assert_eq!(rows.len(), 9);
    // 场景参数取自读数脚本设定（任务记录附录一 U9 头）：行走臂／静止臂 [0x1ec]=1，直写支 [0x1ec]=0；
    // [0x2f8]=[0x2fc]=0.0、[0x300]=123.0、'lga' +0xc4=0；kind8 登记站立回调；装载钟 90000、首帧 100000、帧步 100。
    let scene = |name: &str| -> (u32, f32) {
        match name {
            "行走臂" => (1, 300.0),
            "静止臂" => (1, 0.0),
            "直写支" => (0, 300.0),
            other => panic!("U9 场景 {other}"),
        }
    };
    let mut names: Vec<&str> = Vec::new();
    for l in &rows {
        let name = l.split(' ').next().unwrap();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    assert_eq!(names, ["行走臂", "静止臂", "直写支"]);
    for name in names {
        let (f1ec, rate) = scene(name);
        let mut a = UnitAnim::new(&md, 90000);
        a.side.f1ec = f1ec;
        a.side.f2f8 = 0.0;
        a.side.f2fc = 0.0;
        a.side.f300 = 123.0;
        a.side.lga_rate_c0 = rate;
        a.side.lga_vel_c4 = 0.0;
        a.register_walk_speed();
        let _ = a.take_side_events();
        a.register_event(EVENT_KIND_SWITCH, EventCallback::StandSwitch, 0.0);
        a.slot_8c(&md, 4, 0, 0);
        let _ = slots_of(&mut a);
        let _ = a.take_side_events();
        let mut g = UnitAnimGlobals::default();
        let mut frames = 0usize;
        for line in &rows {
            if !line.starts_with(&format!("{name} ")) {
                continue;
            }
            let mut c = Cur::new(line);
            let _ = c.tok();
            let frame = c.dec();
            let slots = triples(&c.lit());
            let tags = tags_lit(&c.lit());
            let reg7 = c.dec();
            let reg8 = c.dec();
            let cur7 = c.hex();
            a.draw(&mut g, &md, (100_000 + frame * 100) as i32);
            assert_eq!(slots_of(&mut a), slots_8c(&slots), "U9 {name} 帧 {frame}");
            assert_eq!(tags_of(&a), tags, "U9 {name} 帧 {frame} 标签表");
            assert_eq!(
                i64::from(a.event_registered(EVENT_KIND_WALK_SPEED)),
                reg7,
                "U9 {name} 帧 {frame} kind7 登记位"
            );
            assert_eq!(
                i64::from(a.event_registered(EVENT_KIND_SWITCH)),
                reg8,
                "U9 {name} 帧 {frame} kind8 登记位"
            );
            assert_eq!(
                a.event(EVENT_KIND_WALK_SPEED).cur as u32,
                cur7,
                "U9 {name} 帧 {frame} kind7 cur"
            );
            frames += 1;
        }
        assert_eq!(frames, 3, "U9 {name} 三帧");
    }
    // 泵本体：两出参首字＝两事件记录 cur；kind7 预置 {1,1,1}、kind8 {0,0,0}（后两字不被 class 5 派发写）。
    let mut a = fresh(&md);
    let out = a.pump(&md);
    assert_eq!(
        out[0].words,
        [
            EVENT_RESULT_INITIAL_WALK_SPEED as u32,
            0x3f80_0000,
            0x3f80_0000
        ]
    );
    assert_eq!(out[1].words, [EVENT_RESULT_INITIAL as u32, 0, 0]);
    assert_eq!(EVENT_RESULT_INITIAL_WALK_SPEED, 0x3f80_0000);
    // 泵序：先 kind7 后 kind8——kind7 查询体内层派发 kind8（一次性登记被内层消耗）。
    let mut a = fresh(&md);
    a.side.f1ec = 1;
    a.side.f2f8 = 300.0;
    a.side.f2fc = 300.0;
    a.register_walk_speed();
    a.register_event(EVENT_KIND_SWITCH, EventCallback::StandSwitch, 0.0);
    a.set_event_cur(EVENT_KIND_WALK_SPEED, 0);
    a.set_event_cur(EVENT_KIND_SWITCH, 0);
    let out = a.pump(&md);
    assert_eq!(
        out[0].words[0],
        a.side.f300.to_bits(),
        "kind7 先派：默认值写入"
    );
    assert!(!a.event_registered(EVENT_KIND_WALK_SPEED) && !a.event_registered(EVENT_KIND_SWITCH));
}

// ═══════════════════════════
// (c) 切换回调登记宿主块＋地址身份回调的派发
// ═══════════════════════════

#[test]
fn arm_switch_host_block() {
    let md = def_media();
    let [k1, k4] = switch::HOST_KILL_CALLBACKS;
    for (lo, hi, want) in [
        (300.0f32, 300.0, EventCallback::StandSwitch),
        (100.0, 300.0, EventCallback::WalkSwitch),
        (f32::NAN, 300.0, EventCallback::WalkSwitch),
        (300.0, f32::NAN, EventCallback::WalkSwitch),
        (0.0, -0.0, EventCallback::StandSwitch),
    ] {
        let mut a = fresh(&md);
        a.side.f1ec = 1;
        a.side.f2f8 = lo;
        a.side.f2fc = hi;
        a.arm_switch();
        // kind 1／kind 4：击杀回调两体（地址身份登记，体未登记）。
        assert_eq!(a.event(k1.0).callback, Some(EventCallback::Opaque(k1.1)));
        assert_eq!(a.event(k4.0).callback, Some(EventCallback::Opaque(k4.1)));
        assert_eq!(a.event(k1.0).flags, EVENT_FLAG_REGISTERED);
        assert_eq!(a.event(k4.0).flags, EVENT_FLAG_REGISTERED);
        assert_eq!(a.event(k1.0).float_arg, 0.0);
        assert_eq!(a.event(k4.0).float_arg, 0.0);
        // kind 8：速度有序相等 ⇒ 站立回调，否则行走回调；浮点 0.0、旗字节 2。
        assert_eq!(a.event(EVENT_KIND_SWITCH).callback, Some(want));
        assert_eq!(a.event(EVENT_KIND_SWITCH).float_arg, 0.0);
        assert_eq!(
            a.event(EVENT_KIND_SWITCH).flags,
            EVENT_FLAG_NO_WRITEBACK | EVENT_FLAG_REGISTERED
        );
        // 走速注册：[0x1ec]≠0 ⇒ kind7 等速／混合查询体。
        assert!(a.event_registered(EVENT_KIND_WALK_SPEED));
        // 地址身份回调的派发：只留审计事件，记录 cur 不动。
        let d = a.dispatch_event(&md, k4.0);
        assert!(d.ran);
        assert_eq!(d.out.words, [EVENT_RESULT_INITIAL as u32, 0, 0]);
        assert!(!a.event_registered(k4.0));
        assert_eq!(
            a.take_side_events(),
            vec![AnimSideEvent::OpaqueDispatch {
                kind: k4.0,
                callback: k4.1
            }]
        );
    }
    // [0x1ec]==0：走速直写支，不登记 kind7。
    let mut a = fresh(&md);
    a.arm_switch();
    assert!(!a.event_registered(EVENT_KIND_WALK_SPEED));
    assert_eq!(
        a.take_side_events(),
        vec![AnimSideEvent::WalkSpeedDirectWrite(0)]
    );
    assert!(a.event_registered(EVENT_KIND_SWITCH));
    assert_eq!(
        a.event(EVENT_KIND_SWITCH).callback,
        Some(EventCallback::StandSwitch)
    );
    // 一次性：kind8 派发后登记位清。
    let d = a.dispatch_event(&md, EVENT_KIND_SWITCH);
    assert!(d.ran);
    assert!(!a.event_registered(EVENT_KIND_SWITCH));
    // 未登记 kind 的派发＝空操作，出参首字＝记录 cur（kind 0：登记块不触及）。
    assert!(!a.event_registered(0));
    let d = a.dispatch_event(&md, 0);
    assert!(!d.ran);
    assert_eq!(d.out.words[0], EVENT_RESULT_INITIAL as u32);
    assert!(a.take_slot_calls().is_empty());
    // 漏斗：精灵空媒体 ⇒ 槽体返 0.0、不入请求体、主标签仍写入。
    let empty = UnitMedia::default();
    let mut a = fresh(&empty);
    assert_eq!(a.slot_8c(&empty, 4, 0, 1), 0.0);
    assert_eq!(tags_of(&a), vec![4]);
    assert!(reqs_of(&mut a).is_empty());
    assert!(a.records().is_empty());
}

// ═══════════════════════════
// 呈现宿主的消息／出生站立／再武装入口（撤通用闭包入口后的接线面）
// ═══════════════════════════

#[test]
fn host_message_birth_arm_entries() {
    let md = def_media();
    let mut host = UnitAnimHost::new();
    host.set_load_clock(LoadClock::Fixed(0));
    let mut flags = 0;
    assert_eq!(host.post_message(3, 0xd0155, &mut flags), None, "未挂接");
    assert_eq!(flags, 0, "未挂接不动调用方位");
    assert!(!host.arm_switch(3));
    assert!(host.side_mut(3).is_none());
    assert_eq!(host.birth_stand(999, true), None);
    host.sync(&[unit(0, 3, &md)], 0);
    let mut flags = 0x200;
    assert_eq!(
        host.post_message(3, 0xd0158, &mut flags),
        Some(MessageOutcome::Station(LifecycleStation::DecayFlesh))
    );
    assert_eq!(flags, 0x600);
    assert_eq!(host.get(3).unwrap().anim.tags(), &[2, 0x1b]);
    assert_eq!(host.birth_stand(3, true), Some(3.3));
    assert!(host.birth_stand(3, false).is_none());
    assert!(host.arm_switch(3));
    assert!(host
        .get(3)
        .unwrap()
        .anim
        .event_registered(EVENT_KIND_SWITCH));
    {
        let side = host.side_mut(3).unwrap();
        side.f2f8 = 300.0;
        side.f2fc = 300.0;
    }
    assert!(host.arm_switch(3));
    assert_eq!(
        host.get(3).unwrap().anim.event(EVENT_KIND_SWITCH).callback,
        Some(EventCallback::StandSwitch)
    );
    // 取用步不泄漏：无脚本请求时施加 0。
    let mut attrs = UnitAttrState::new();
    host.take_requests(&mut attrs);
    assert_eq!(host.counts.applied, 0);
}
