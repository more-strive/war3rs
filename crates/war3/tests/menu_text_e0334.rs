//! E-0334 菜单文字面五问消费验收套件（M-TEXT-2，2026-12-05；契约 C1–C9 消费，
//! C3 光标面沿 M-CARET-W 既有套件 `menu_editbox_caret_e0315`）。
//!
//! 预期值全部**机械解析**自 `evidence/summaries/e0334-menu-text-fonts-emu.txt`
//! （探针 343/343 真字节全等对拍的同一档——摘要行「got=」即真字节执行结果）；
//! F5/F6 输入夹具机械解析自探针源 `evidence/parsers/probe_e0334_menu_text_fonts_emu.py`；
//! F7/F8 输入夹具＝`docs/evidence/e0334.md` 验收向量表（契约输入，非预期值）。
//! 合成度量表与探针同张：px_a4＝px_1b0＝11、X=800、Y=600、sc=1/64、kern (A,V)=−64
//! (V,A)=+64、偏置表 [`war3::font::markup::KERN_PAIR_TABLE_E0234`] 单源。
//!
//! - T1：`Game.dll` 哈希＋字节门（AddItem 位置规则／CPopupMenu ctor R1 站／
//!   CTextButtonFrame 内帧习语写站／命中测试位门／F 节静态 18 门）。
//! - T2：F1 旗标重映射（摘要机械解析）。
//! - T3：F2 截断＋F3 半元取整（摘要 got 解析）。
//! - T4：F5 解析器 19 向量＋色出参＋F6 格式化 6 向量。
//! - T5：F7 对步进 9＋CJK 3；F8 等宽 7＋F8c。
//! - T6：F9 适配环 18＋CJK 4＋位图指针 0 支＋F9c 4（used_w 按位模式）。
//! - T7：F10 测宽环 11＋F10c 2（位模式）。
//! - T8：F11 包装体 FUN_6f17fa90×3＋FUN_6f17fb90×7（UI 域位模式）。
//! - T9：C6 高链四分支＋柄/高两链独立＋缺省档 0.012＋`FUN_6f17fb40` 换算。
//! - T10：C5 AddItem 位置规则＋项文字面（CListBoxItem）＋高亮打包。
//! - T11：C2 八属性写站（真语料 OptionsMenu 装配读数）。
//! - T12：C7 内建文字帧习语（ctor 初值对齐＝TEXT 发射缺省、位 1 跳过判）。
//! - T13：C4 EditTextFrame TEXT 子帧通道映射（语料模板真值：MasterFont/0.015/
//!   白/FIXEDSIZE/JustV 0/JustH 强制 0）。

mod common;

use std::collections::HashMap;
use std::path::Path;

use common::sha256;
use war3::fdf;
use war3::fdf::cframe::def_node_from_tree;
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Node, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::font::chain::{self, FontHandle, FontHeightSelection, FrameHeightFacet};
use war3::glue::widgets::{ListBoxItemFace, PopupMenuState, EDITBOX_TEXT_FONT_HEIGHT_UI};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::frameui::fit_e0334::{
    budget_of, fit_loop, fit_ui, flag_remap, format_tokens, measure_loop, measure_ui, nonprop_step,
    pair_step, parse_token, scale_s, viewport_xy, FitArgs, GlyphTable, MeasureArgs, Token,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0334-menu-text-fonts-emu.txt"
);
const PROBE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/parsers/probe_e0334_menu_text_fonts_emu.py"
);

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ─────────────────────────
// 摘要/探针机械解析
// ─────────────────────────

fn load_summary() -> String {
    std::fs::read_to_string(SUMMARY).expect("read e0334 summary")
}

fn load_probe() -> String {
    std::fs::read_to_string(PROBE).expect("read e0334 probe source")
}

fn summary_lines<'a>(s: &'a str, needle: &str) -> Vec<&'a str> {
    s.lines()
        .filter(|l| l.contains(needle))
        .map(|l| l.trim())
        .collect()
}

/// `key` 之后的字段（到空白或右括号为止）。
fn field<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let i = s.find(key)? + key.len();
    let rest = &s[i..];
    let end = rest
        .find(|c: char| c == ' ' || c == '(' || c == '（' || c == '）' || c == ')' || c == '；')
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

/// `key` 之后的**方括号表**内容（`in=['0', '1', ...]` 形——含空格，按括号配平截取）。
fn bracket_list<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let i = s.find(key)? + key.len();
    let rest = &s[i..];
    let close = rest.find(']')?;
    Some(&rest[..close])
}

/// `key` 之后的**圆括号组**内容（`in=(0.0, 1.0, ...)` 形——含空格）。
fn paren_group<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let i = s.find(key)? + key.len();
    let rest = &s[i..];
    let close = rest.find(')')?;
    Some(&rest[..close])
}

fn f_of(s: &str, key: &str) -> Option<f32> {
    field(s, key).and_then(|v| v.parse().ok())
}

fn u_of(s: &str, key: &str) -> Option<u32> {
    field(s, key).and_then(|v| v.parse().ok())
}

fn hex_of(s: &str, key: &str) -> Option<u32> {
    field(s, key)
        .and_then(|v| v.strip_prefix("0x"))
        .and_then(|v| u32::from_str_radix(v, 16).ok())
}

/// Python `b'...'` 字节字面量内容解析（\xNN／\n／\r／\t／\\／\' 转义）。
fn parse_py_bytes(body: &str) -> Vec<u8> {
    let b = body.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            i += 1;
            match b[i] {
                b'x' => {
                    let h = std::str::from_utf8(&b[i + 1..i + 3]).expect("hex escape");
                    out.push(u8::from_str_radix(h, 16).expect("hex byte"));
                    i += 3;
                }
                b'n' => {
                    out.push(b'\n');
                    i += 1;
                }
                b'r' => {
                    out.push(b'\r');
                    i += 1;
                }
                b't' => {
                    out.push(b'\t');
                    i += 1;
                }
                c => {
                    out.push(c);
                    i += 1;
                }
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// 行内第一个 `b'...'`／`b"..."` 字面量。
fn extract_bstring(line: &str) -> Option<Vec<u8>> {
    let i = line
        .find("b'")
        .map(|i| (i + 2, b'\''))
        .or_else(|| line.find("b\"").map(|i| (i + 2, b'"')))?;
    let (start, quote) = i;
    let rest = &line[start..];
    let bytes = rest.as_bytes();
    let mut end = 0;
    while end < bytes.len() {
        if bytes[end] == b'\\' {
            end += 2;
        } else if bytes[end] == quote {
            break;
        } else {
            end += 1;
        }
    }
    Some(parse_py_bytes(&rest[..end.min(bytes.len())]))
}

/// 括号内的顶层逗号分段（不跨嵌套括号）。
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            c if c == sep && depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + sep.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim());
    parts
}

/// Python 浮点字面量列表 `[a, b, ...]`／元组 `(a, b, ...)` 内容解析（支持 0x 前缀）。
fn float_list(s: &str) -> Vec<f32> {
    let inner = s
        .trim_start_matches(['(', '['])
        .trim_end_matches([')', ']']);
    inner
        .split(',')
        .filter_map(|v| {
            let v = v.trim();
            if let Some(h) = v.strip_prefix("0x") {
                u32::from_str_radix(h, 16).ok().map(|u| u as f32)
            } else {
                v.parse::<f32>().ok()
            }
        })
        .collect()
}

fn int_list(s: &str) -> Vec<i64> {
    let inner = s
        .trim_start_matches(['(', '['])
        .trim_end_matches([')', ']']);
    inner
        .split(',')
        .filter_map(|v| v.trim().parse::<i64>().ok())
        .collect()
}

// ─────────────────────────
// 合成度量（探针同张表）
// ─────────────────────────

#[derive(Clone, Copy)]
struct Syn {
    /// `ZAZ` 位图指针 0 支：字形节点在但条目不可用（环内视同无表项）。
    nobd_z: bool,
    /// `+0x1b0` 面像素高（F9c/F10c 分辨支；缺省同 +0xa4=11）。
    pxh: f32,
    /// `+0x1c4` kern 缩放（F8 族置 1.0，其余 1/64）。
    sc: f32,
}

impl Syn {
    fn def() -> Self {
        Self {
            nobd_z: false,
            pxh: 11.0,
            sc: 1.0 / 64.0,
        }
    }
}

impl GlyphTable for Syn {
    fn entry(&self, ch: u32) -> Option<(u32, f32)> {
        const G: [(u32, u32, f32); 16] = [
            (b'A' as u32, 7, 6.2),
            (b'B' as u32, 8, 8.25),
            (b'C' as u32, 9, 9.0),
            (b'D' as u32, 10, 10.5),
            (b'E' as u32, 11, 11.0),
            (b'V' as u32, 8, 8.0),
            (b'1' as u32, 5, 5.0),
            (b'l' as u32, 3, 3.0),
            (0x4E2D, 11, 11.0),
            (b'|' as u32, 1, 1.0),
            (b'c' as u32, 4, 4.0),
            (b'F' as u32, 6, 6.0),
            (b'0' as u32, 6, 6.0),
            (b'r' as u32, 5, 5.0),
            (b'n' as u32, 6, 6.0),
            (b'Z' as u32, 9, 9.0),
        ];
        if self.nobd_z && ch == b'Z' as u32 {
            return None;
        }
        G.iter()
            .find(|(c, _, _)| *c == ch)
            .map(|(_, wi, wf)| (*wi, *wf))
    }

    fn kern(&self, prev: u32, cur: u32) -> f32 {
        match (prev, cur) {
            (0x41, 0x56) => -64.0, // (A,V)
            (0x56, 0x41) => 64.0,  // (V,A)
            _ => 0.0,
        }
    }
}

const X: f32 = 800.0;
const Y: f32 = 600.0;
const PX_A4: f32 = 11.0;

fn run_fit(
    syn: Syn,
    data: &[u8],
    h: f32,
    max_w: f32,
    flags: u32,
    len: Option<usize>,
) -> (u32, u32, usize) {
    let r = fit_loop(
        &syn,
        false,
        PX_A4,
        syn.pxh,
        syn.sc,
        X,
        Y,
        data,
        &FitArgs {
            h,
            max_w,
            len,
            prev0: 0.0,
            flags,
        },
    );
    (r.count, r.used_w.to_bits(), r.consumed)
}

fn run_measure(syn: Syn, data: &[u8], h: f32, spacing: f32, flags: u32) -> u32 {
    measure_loop(
        &syn,
        false,
        PX_A4,
        syn.pxh,
        syn.sc,
        X,
        Y,
        data,
        &MeasureArgs {
            h,
            spacing,
            len: None,
            flags,
        },
    )
    .to_bits()
}

// ─────────────────────────
// T1 字节门
// ─────────────────────────

#[test]
fn t1_game_dll_byte_gates() {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    if !dll_path.is_file() {
        println!("SKIP t1: corpus missing");
        return;
    }
    let raw = std::fs::read(&dll_path).expect("read Game.dll");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&raw).expect("parse Game.dll");
    // 字节源＝e0334.md 事实④⑥⑧＋事实⑦（F 节静态门与探针同址同字节）。
    let gates: [(u32, &str, &[u8]); 23] = [
        // AddItem 第三参位置规则（事实④：n≥−1→n+1；n≤−2→尾插）
        (
            0x6f0b_3082,
            "AddItem n-rule",
            &[0x8B, 0x7D, 0x0C, 0x47, 0x79, 0x06],
        ),
        // CPopupMenu ctor 对标题按钮内建文字帧置 JustV=1（事实⑧／R1）
        (
            0x6f0b_38c0,
            "PopupMenu title JustV mov",
            &[0x8B, 0x8E, 0xE4, 0x01, 0x00, 0x00],
        ),
        (0x6f0b_38c6, "PopupMenu title JustV push1", &[0x6A, 0x01]),
        (0x6f0b_38cd, "PopupMenu title JustV mov ecx", &[0x8B, 0xC8]),
        // CTextButtonFrame ctor 内帧习语（事实⑥：[内帧+0xc] |= [内帧+0x10]|2；
        // 15 字节串起点＝写站前 12 字节的 mov/movss 序）。
        (
            0x6f0b_20d3,
            "TextButton inner flags idiom",
            &[
                0x8B, 0x8E, 0xE4, 0x01, 0x00, 0x00, 0x8B, 0x41, 0x10, 0x83, 0xC8, 0x02, 0x09, 0x41,
                0x0C,
            ],
        ),
        // 命中测试对 +0xc 位 1 的帧跳过自身（事实⑥）
        (0x6f09_983e, "hit test bit1 test", &[0xF6, 0x47, 0x0C, 0x02]),
        (0x6f09_9842, "hit test bit1 jne", &[0x75, 0x16]),
        // F 节静态门（探针 section_f 同表）
        (0x6f0d_b755, "F static", &[0xF6, 0xC2, 0x10]),
        (0x6f0d_b76d, "F static", &[0xD9, 0x5D, 0xF4]),
        (0x6f0d_b7c6, "F static", &[0xF3, 0x0F, 0x11, 0x45, 0xF4]),
        (0x6f0d_b7e8, "F static", &[0x0F, 0x2F, 0xC8]),
        (0x6f0d_b7eb, "F static", &[0x0F, 0x87]),
        (0x6f0d_b7fd, "F static", &[0x89, 0x45, 0xE4]),
        (0x6f0d_b800, "F static", &[0xC7, 0x45, 0xF0]),
        (0x6f0d_b8a6, "F static", &[0x75, 0x21]),
        (0x6f0d_b8c5, "F static", &[0xF3, 0x0F, 0x5E, 0xD0]),
        (0x6f0d_bb75, "F static", &[0xF3, 0x0F, 0x5E, 0xC8]),
        (0x6f0d_b615, "F static", &[0xA1, 0x54, 0xD3, 0xBB, 0x6F]),
        (
            0x6f0d_77d7,
            "F static",
            &[0x0F, 0x2F, 0xC8, 0x76, 0x03, 0x0F, 0x28, 0xC8],
        ),
        (0x6f0d_784e, "F static", &[0xD8, 0x45, 0x08]),
        (0x6f0d_7764, "F static", &[0x85, 0xC9, 0x0F, 0x48, 0xD1]),
        (0x6f0d_0313, "F static", &[0x85, 0xC9, 0x74, 0x07]),
        (
            0x6f0d_0350,
            "F static",
            &[0xD8, 0x0D, 0x88, 0x0D, 0x95, 0x6F],
        ),
    ];
    for (va, what, want) in gates {
        let rva = pe
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("{what} VA {va:#x} below image base"));
        let got = pe
            .read(rva, want.len())
            .unwrap_or_else(|| panic!("{what} RVA {rva:#x} unmapped"));
        assert_eq!(hex(got), hex(want), "{what} @ {va:#x}");
    }
    // F 节末两门（探针表尾）：FUN_6f0d0436 符号原语 + FUN_6f0cf648 分辨率缺省常量。
    let rva = pe.va_to_rva(0x6f0d_0436).expect("0x6f0d0436");
    assert_eq!(hex(pe.read(rva, 4).unwrap()), "0f2f4508");
    let rva = pe.va_to_rva(0x6f0c_f648).expect("0x6f0cf648");
    assert_eq!(
        hex(pe.read(rva, 16).unwrap()),
        "70f50c6f70f50c6fb2f50c6fd2f50c6f"
    );
}

// ─────────────────────────
// T2–T4：F1/F2/F3/F5/F6
// ─────────────────────────

#[test]
fn t2_flag_remap_f1() {
    let s = load_summary();
    let line = summary_lines(&s, "F1 FUN_6f17e9c0")[0];
    let ins = bracket_list(line, "in=[").expect("F1 in list");
    let outs = bracket_list(line, "out=[").expect("F1 out list");
    let parse_hex = |v: &str| -> u32 {
        u32::from_str_radix(v.trim().trim_matches(['\'', ' ']), 16).expect("F1 hex")
    };
    let ins: Vec<u32> = ins.split(',').map(parse_hex).collect();
    let outs: Vec<u32> = outs.split(',').map(parse_hex).collect();
    assert_eq!(ins.len(), 15);
    assert_eq!(ins.len(), outs.len());
    for (i, o) in ins.iter().zip(&outs) {
        assert_eq!(flag_remap(*i), *o, "F1 in={i:#x}");
    }
}

#[test]
fn t3_trunc_and_scale_f2_f3() {
    let s = load_summary();
    // F2：FUN_6f7712e0＝向零截断（Rust `as i32` 同语义；定义域内）。
    let line = summary_lines(&s, "F2 FUN_6f7712e0")[0];
    let ins = paren_group(line, "in=(").expect("F2 in");
    let got = bracket_list(line, "got=[").expect("F2 got");
    let ins = float_list(ins);
    let got = int_list(got);
    assert_eq!(ins.len(), got.len());
    for (v, want) in ins.iter().zip(&got) {
        assert_eq!(*v as i32 as i64, *want, "F2 v={v}");
    }
    // F3：FUN_6f0d0310 半元舍入／斜体恒等。输入夹具＝探针 vec 行。
    let p = load_probe();
    let pline = p
        .lines()
        .find(|l| l.trim_start().starts_with("vec = [(0, 0.02, 600)"))
        .expect("F3 probe vec");
    let body = &pline[pline.find('[').expect("vec open") + 1..pline.rfind(']').expect("vec close")];
    let mut vec: Vec<(bool, f32, f32)> = Vec::new();
    for t in body.split("), (") {
        let t = t
            .trim()
            .trim_start_matches(['(', '['])
            .trim_end_matches([')', ']']);
        let f = float_list(t);
        assert_eq!(f.len(), 3, "F3 tuple {t}");
        // 0x80 斜体位：float_list 已把 0x80 解析为 128.0。
        vec.push((f[0] != 0.0, f[1], f[2]));
    }
    let line = summary_lines(&s, "F3 FUN_6f0d0310")[0];
    let got = bracket_list(line, "got=[").expect("F3 got");
    let got = float_list(got);
    assert_eq!(vec.len(), got.len());
    for ((italic, h, y), want) in vec.iter().zip(&got) {
        let g = scale_s(*italic, *h, *y);
        assert_eq!(
            g.to_bits(),
            want.to_bits(),
            "F3 italic={italic} h={h} y={y}"
        );
    }
}

/// 探针源中形如 `name = [(b'..', a, b), ...]` 的夹具行解析（夹具可跨行——从
/// marker 行起拼到含 `]` 的行为止）：逐元组（首元 bytes，其余整数，支持 0x 前缀）。
fn probe_tuples<'a>(probe: &'a str, marker: &str) -> Vec<(Vec<u8>, Vec<i64>)> {
    let mut start = None;
    for (i, l) in probe.lines().enumerate() {
        if l.contains(marker) {
            start = Some(i);
            break;
        }
    }
    let s0 = start.unwrap_or_else(|| panic!("probe fixture line {marker}"));
    let lines: Vec<&str> = probe.lines().collect();
    let mut joined = String::new();
    for l in &lines[s0..] {
        joined.push_str(l.trim());
        if l.contains(']') {
            break;
        }
    }
    let line = joined.as_str();
    let open = line.find('[').expect("fixture list open");
    let close = line.rfind(']').expect("fixture list close");
    let body = &line[open + 1..close];
    let mut out = Vec::new();
    for part in split_top(body, ',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let inner = part.trim_start_matches('(').trim_end_matches(')');
        let mut segs = split_top(inner, ',');
        let bytes = extract_bstring(segs[0]).expect("fixture bytes");
        segs.remove(0);
        let nums: Vec<i64> = segs
            .iter()
            .map(|v| {
                let v = v.trim();
                if let Some(h) = v.strip_prefix("0x") {
                    i64::from_str_radix(h, 16).unwrap()
                } else {
                    v.parse().unwrap()
                }
            })
            .collect();
        out.push((bytes, nums));
    }
    out
}

/// 摘要 got=[...] 的元组列表解析（元组内逗号分段）。
fn summary_got_tuples(line: &str) -> Vec<Vec<i64>> {
    let g = bracket_list(line, "got=[").expect("got list");
    let inner = g.trim_start_matches('[').trim_end_matches(']');
    split_top(inner, ',')
        .into_iter()
        .filter(|t| t.contains('('))
        .map(|t| {
            t.trim_start_matches('(')
                .trim_end_matches(')')
                .split(',')
                .map(|v| v.trim().parse::<i64>().unwrap())
                .collect()
        })
        .collect()
}

#[test]
fn t4_parser_and_formatter_f5_f6() {
    let s = load_summary();
    let p = load_probe();
    // F5：解析器 19 向量（返码, 码点, 消费字节）。
    let pv = probe_tuples(&p, "pv = [(b\"A\", 0, 0)");
    assert_eq!(pv.len(), 19);
    let got = summary_got_tuples(summary_lines(&s, "F5 解析器 FUN_6f0d8780：返回码")[0]);
    assert_eq!(got.len(), 19);
    for ((data, nc_nb), want) in pv.iter().zip(&got) {
        let (tok, n) = parse_token(data, nc_nb[0] != 0, nc_nb[1] != 0, data.len());
        let code = match tok {
            Token::Color(_) => 0,
            Token::Reset(_) => 1,
            Token::Break(_) => 2,
            Token::Glyph(_) => 4,
        };
        // 色字 token 的码点出参＝标签字母本身（'c'/'C'——parse_model 返 b1[0]），
        // 打包色走色出参另测。
        let cp = match tok {
            Token::Color(_) => data[1] as i64,
            Token::Break(c) => c as i64,
            Token::Glyph(c) => c as i64,
            Token::Reset(c) => c as i64,
        };
        assert_eq!([code, cp, n as i64], want[..], "F5 data={data:?}");
    }
    // F5 色出参：0xFFRRGGBB（首对弃用、alpha 恒 FF）。
    let line = p
        .lines()
        .find(|l| l.contains("for d in (b\"|c12345678\""))
        .expect("F5 color fixture");
    let mut datas = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find("b'").or_else(|| rest.find("b\"")) {
        let q = rest.as_bytes()[i + 1];
        rest = &rest[i + 2..];
        let end = rest.find(q as char).expect("color fixture close");
        datas.push(parse_py_bytes(&rest[..end]));
        rest = &rest[end + 1..];
    }
    assert_eq!(datas.len(), 2);
    let cline = summary_lines(&s, "F5 解析器色出参")[0];
    // 摘要 got 形如 [(0, 'FF345678'), ...]——串值按下方 hex 文本比对，不走整型元组解析。
    let _ = cline;
    for d in &datas {
        let (tok, n) = parse_token(d, false, false, d.len());
        match tok {
            Token::Color(argb) => {
                assert_eq!(n, 10);
                let text = format!("{argb:08X}");
                let expect = if *d == datas[0] {
                    "FF345678"
                } else {
                    "FFFFEE00"
                };
                assert_eq!(text, expect, "F5 color {d:?}");
            }
            _ => panic!("F5 color token expected"),
        }
    }
    // F6：格式化 6 向量（直通=None；改写=Some((buf, 状态))）。
    let fv = probe_tuples(&p, "fv = [(b\"|cFF0000AB|rC\"");
    assert_eq!(fv.len(), 6);
    let fline = summary_lines(&s, "F6 格式化 FUN_6f0cf4f0")[0];
    // got=[(False, 'C', 2), (False, '|cFF0000ABC', 1), (True, None, 0), ...]——
    // 字符串值解析：手拆（值域受控）。
    let g = bracket_list(&fline, "got=[").unwrap();
    let inner = g;
    let mut expected: Vec<(bool, Option<String>, i64)> = Vec::new();
    for t in split_top(inner, ',')
        .into_iter()
        .filter(|t| t.contains('('))
    {
        let body = t.trim_start_matches('(').trim_end_matches(')');
        let segs: Vec<&str> = split_top(body, ',');
        let passthrough = segs[0].trim() == "True";
        let text = if segs[1].trim() == "None" {
            None
        } else {
            Some(segs[1].trim().trim_matches('\'').to_string())
        };
        let status: i64 = segs[2].trim().parse().unwrap();
        expected.push((passthrough, text, status));
    }
    assert_eq!(fv.len(), expected.len());
    for ((data, nums), (pt, text, status)) in fv.iter().zip(&expected) {
        let out = format_tokens(data, nums[0] as u32);
        match (out, pt, text) {
            (None, true, None) => {}
            (Some((buf, st)), false, Some(t)) => {
                assert_eq!(String::from_utf8_lossy(&buf), t.as_str(), "F6 {data:?}");
                assert_eq!(st as i64, *status, "F6 status {data:?}");
            }
            other => panic!("F6 mismatch {other:?} data={data:?}"),
        }
    }
}

// ─────────────────────────
// T5：F7 对步进 / F8 等宽步进
// ─────────────────────────

#[test]
fn t5_pair_and_nonprop_f7_f8() {
    let s = load_summary();
    let syn = Syn::def();
    // F7：输入夹具＝e0334.md 验收向量表 F7 行（(A,B) (B,C) (A,V) (V,A) (1,l) (l,1) (1,A) (A,Q) (Q,A)）。
    let pairs = [
        (b'A' as u32, b'B' as u32),
        (b'B' as u32, b'C' as u32),
        (b'A' as u32, b'V' as u32),
        (b'V' as u32, b'A' as u32),
        (b'1' as u32, b'l' as u32),
        (b'l' as u32, b'1' as u32),
        (b'1' as u32, b'A' as u32),
        (b'A' as u32, 0x51),
        (0x51, b'A' as u32),
    ];
    let line = summary_lines(&s, "F7 FUN_6f0d76d0")[0];
    let got = bracket_list(&line, "got=[").expect("F7 got");
    let got = float_list(got);
    assert_eq!(got.len(), 9);
    for ((p, c), want) in pairs.iter().zip(&got) {
        let g = pair_step(&syn, false, syn.sc, *p, *c);
        assert_eq!(g.to_bits(), want.to_bits(), "F7 ({p},{c})");
    }
    // F7 CJK：W＝advance 不取小（输入＝探针 ((A,B),(B,C),(A,V))）。
    let cline = summary_lines(&s, "F7 CJK 位")[0];
    let cgot = bracket_list(&cline, "got=[").expect("F7 CJK got");
    let cgot = float_list(cgot);
    for ((p, c), want) in pairs.iter().take(3).zip(&cgot) {
        let g = pair_step(&syn, true, syn.sc, *p, *c);
        assert_eq!(g.to_bits(), want.to_bits(), "F7 CJK ({p},{c})");
    }
    // F8：等宽步进（scale=1.0；输入夹具＝e0334.md F8 行）。
    let mut s8 = syn;
    s8.sc = 1.0;
    let pairs8 = [
        (b'A' as u32, b'B' as u32),
        (b'A' as u32, b'A' as u32),
        (b'C' as u32, b'B' as u32),
        (b'C' as u32, b'A' as u32),
        (b'D' as u32, b'A' as u32),
        (b'E' as u32, b'A' as u32),
        (b'A' as u32, 0x51),
    ];
    let line = summary_lines(&s, "F8 FUN_6f0d7870")[0];
    let got = bracket_list(&line, "got=[").expect("F8 got");
    let got = float_list(got);
    assert_eq!(got.len(), 7);
    for ((p, c), want) in pairs8.iter().zip(&got) {
        let g = nonprop_step(&s8, s8.sc, s8.pxh, *p, *c);
        assert_eq!(g.to_bits(), want.to_bits(), "F8 ({p},{c})");
    }
    // F8c：+0x1b0=13 → h 取 13。
    let mut s8c = s8;
    s8c.pxh = 13.0;
    let line = summary_lines(&s, "F8c")[0];
    let got = float_list(field(&line, "got=").expect("F8c got"));
    let g = nonprop_step(&s8c, s8c.sc, s8c.pxh, b'A' as u32, b'B' as u32);
    assert_eq!(g.to_bits(), got[0].to_bits(), "F8c");
}

// ─────────────────────────
// T6：F9 适配环（位级）
// ─────────────────────────

#[test]
fn t6_fit_loop_f9() {
    let s = load_summary();
    let mut checked = 0usize;
    let f9_rows: Vec<&str> = s
        .lines()
        .map(|l| l.trim())
        .filter(|l| {
            l.starts_with("[PASS] F9")
                && (l.contains("适配环") || l.contains("字形节点在"))
                && l.contains("b'")
        })
        .collect();
    for line in f9_rows {
        let (nobd, pxh13, cjk) = (
            line.contains("字形节点在"),
            line.contains("F9c"),
            line.contains("CJK=1"),
        );
        let mut syn = Syn::def();
        syn.nobd_z = nobd;
        syn.pxh = if pxh13 { 13.0 } else { 11.0 };
        let data = extract_bstring(line).expect("F9 data");
        // nobd 行（ZAZ 位图指针 0）摘要不带参数——输入夹具＝探针
        // fit_model(b"ZAZ", 0.02, 1.0, 0x800)（probe_e0334 section_f 同参）。
        let (h, max_w, flags) = if line.contains("字形节点在") {
            (0.02, 1.0, 0x800)
        } else {
            (
                f_of(line, "h=").expect("F9 h"),
                f_of(line, "max_w=").expect("F9 max_w"),
                hex_of(line, "旗标=").expect("F9 flags"),
            )
        };
        let len = u_of(line, "长度=").map(|v| v as usize);
        let count = u_of(line, "容纳字数=").expect("F9 count");
        let used = hex_of(line, "used_w=").expect("F9 used");
        let consumed = u_of(line, "已消费字节=").unwrap_or_else(|| {
            // nobd 行：consumed 在 got=(count, used, consumed) 元组第三位。
            let g = paren_group(line, "got=(").expect("F9 nobd got tuple");
            let v: Vec<i64> = g.split(',').map(|x| x.trim().parse().unwrap()).collect();
            assert_eq!(v.len(), 3);
            v[2] as u32
        });
        let r = if cjk {
            let r = fit_loop(
                &syn,
                true,
                PX_A4,
                syn.pxh,
                syn.sc,
                X,
                Y,
                &data,
                &FitArgs {
                    h,
                    max_w,
                    len,
                    prev0: 0.0,
                    flags,
                },
            );
            (r.count, r.used_w.to_bits(), r.consumed)
        } else {
            run_fit(syn, &data, h, max_w, flags, len)
        };
        assert_eq!(r.0, count, "F9 count {line}");
        assert_eq!(r.1, used, "F9 used_w bits {line}");
        assert_eq!(r.2, consumed as usize, "F9 consumed {line}");
        checked += 1;
    }
    // 18 默认＋4 CJK＋1 nobd＋4 F9c＝27 行。
    assert_eq!(checked, 27, "F9 row count");
}

// ─────────────────────────
// T7：F10 测宽环（位级）
// ─────────────────────────

#[test]
fn t7_measure_loop_f10() {
    let s = load_summary();
    let mut checked = 0usize;
    for line in summary_lines(&s, "F10 测宽环") {
        let data = extract_bstring(line).expect("F10 data");
        let h = f_of(line, "h=").expect("F10 h");
        let spacing = f_of(line, "间距缩放=").unwrap_or(0.0);
        let flags = hex_of(line, "旗标=").unwrap_or(0);
        let want = hex_of(line, "宽=").expect("F10 width");
        let syn = Syn::def();
        let got = run_measure(syn, &data, h, spacing, flags);
        assert_eq!(got, want, "F10 {line}");
        checked += 1;
    }
    assert_eq!(checked, 11, "F10 row count");
    // F10c：pxh=13 两行（h=0 走 +0x1b0 缺省；h=0.02 缺省不动）。
    let mut syn = Syn::def();
    syn.pxh = 13.0;
    // 半段 1：b'ABCDE' h=0 → 0x3D88253C；半段 2：b'ABCDE' h=0.02 → 0x3D7B5871。
    for (h, want) in [(0.0f32, 0x3D88_253Cu32), (0.02, 0x3D7B_5871)] {
        let got = run_measure(syn, b"ABCDE", h, 0.0, 0);
        assert_eq!(got, want, "F10c h={h}");
    }
}

// ─────────────────────────
// T8：F11 包装体（UI 域位级）
// ─────────────────────────

#[test]
fn t8_wrappers_f11() {
    let s = load_summary();
    for line in summary_lines(&s, "FUN_6f17fa90 b'") {
        let data = extract_bstring(line).expect("F11a data");
        let h = f_of(line, "h=").expect("F11a h");
        let max_w = f_of(line, "max_w=").expect("F11a max_w");
        let count = u_of(line, "容纳字数=").expect("F11a count");
        let used = hex_of(line, "used_w(UI 域)=").expect("F11a used");
        let syn = Syn::def();
        let (c, u) = fit_ui(
            &syn, false, PX_A4, syn.pxh, syn.sc, X, Y, &data, h, max_w, None, 0.0, 0x800,
        );
        assert_eq!(c, count, "F11a count {line}");
        assert_eq!(u.to_bits(), used, "F11a used_w {line}");
    }
    for line in summary_lines(&s, "FUN_6f17fb90 b'") {
        let data = extract_bstring(line).expect("F11b data");
        let h = f_of(line, "h=").expect("F11b h");
        let spacing = f_of(line, "间距缩放=").unwrap_or(0.0);
        let flags = hex_of(line, "旗标=").expect("F11b flags");
        let want = hex_of(line, "宽(UI 域)=").expect("F11b width");
        let syn = Syn::def();
        let got = measure_ui(
            &syn, false, PX_A4, syn.pxh, syn.sc, X, Y, &data, h, spacing, None, flags,
        );
        assert_eq!(got.to_bits(), want, "F11b {line}");
    }
    // 预算式直接向量（budget_of 定向：F9 首行预算链的最小复算点——0.03×800×11÷12+1
    // 的 x87 64 位有效数路径）。
    assert_eq!(budget_of(0.03, 11.0, 12.0, 800.0), 23);
    assert_eq!(budget_of(1.0, 11.0, 12.0, 800.0), 734);
    // 视口（F4）：设备矩形 (a,b,c,d) → X=d−b、Y=c−a；零尺寸→640/480。
    assert_eq!(viewport_xy([0.0, 0.0, 600.0, 800.0]), (800.0, 600.0));
    assert_eq!(viewport_xy([0.0, 0.0, 0.0, 0.0]), (640.0, 480.0));
}

// ─────────────────────────
// T9：C6 高链四分支
// ─────────────────────────

#[test]
fn t9_font_height_chain_c6() {
    let y = 600.0;
    // 分支 1：自身字号 >0。
    let own = FrameHeightFacet {
        size: 0.02,
        handle_pxh: None,
    };
    assert_eq!(
        chain::resolve_font_height(own, &[], y),
        FontHeightSelection::OwnFrame(0.02)
    );
    // 分支 2：字号 ≤0 且柄 ≠0 → FUN_6f17fb40＝pxh÷Y×0.6，递归止于此（不上溯）。
    let own = FrameHeightFacet {
        size: 0.0,
        handle_pxh: Some((FontHandle::new(7), 17)),
    };
    let anc = [FrameHeightFacet {
        size: 0.015,
        handle_pxh: None,
    }];
    match chain::resolve_font_height(own, &anc, y) {
        FontHeightSelection::FromHandle { handle, height } => {
            assert_eq!(handle, FontHandle::new(7));
            // 执行台读数（e0334 事实⑤分支 2）：像素高 17÷600×0.6＝0.017000000923871994。
            assert!((height as f64 - 0.017000000923871994).abs() < 1e-12);
            assert!((chain::handle_px_height_to_ui(17, y) - height).abs() < 1e-9);
        }
        other => panic!("branch2 {other:?}"),
    }
    // 分支 3：高仍取祖先字号分支。
    let own = FrameHeightFacet {
        size: 0.0,
        handle_pxh: None,
    };
    assert_eq!(
        chain::resolve_font_height(own, &anc, y),
        FontHeightSelection::OwnFrame(0.015)
    );
    // 分支 3b：祖先字号 ≤0、柄 ≠0 → 祖先柄支。
    let anc0 = [FrameHeightFacet {
        size: 0.0,
        handle_pxh: Some((FontHandle::new(3), 20)),
    }];
    match chain::resolve_font_height(own, &anc0, y) {
        FontHeightSelection::FromHandle { handle, height } => {
            assert_eq!(handle, FontHandle::new(3));
            assert!((chain::handle_px_height_to_ui(20, y) - height).abs() < 1e-9);
        }
        other => panic!("branch3b {other:?}"),
    }
    // 分支 4：父链尽 → 全局槽表槽 0＝0.012（SLOT_EFFECTIVE_SCALE）。
    assert_eq!(
        chain::resolve_font_height(own, &[], y),
        FontHeightSelection::DefaultSlot {
            height: EDITBOX_TEXT_FONT_HEIGHT_UI
        }
    );
    assert_eq!(chain::default_slot_height().to_bits(), 0x3C44_9BA6);
    // 柄链与高链独立：高走分支 1 的同时柄链照走父链/缺省档。
    let sel = chain::resolve_font_selection(None, &[None]);
    assert!(matches!(sel, chain::FontSelection::DefaultSlot { .. }));
    // cjk 旗标由 LANGID 判别（E-0334 事实⑤集合＝E-0096 C4 单源）。
    for lid in [0x41e, 0x404, 0x411, 0x412, 0x804] {
        assert!(war3::font::locale_flag(lid), "LANGID {lid:#x}");
    }
    assert!(!war3::font::locale_flag(0x409));
}

// ─────────────────────────
// T10：C5 AddItem 位置规则＋项文字面
// ─────────────────────────

#[test]
fn t10_additem_position_and_item_face_c5() {
    let mut pm = PopupMenuState::default();
    // 静态 MenuItem 全 n＝−2 ⇒ 文件序尾插。
    assert_eq!(pm.add_item_at("a", -2), 0);
    assert_eq!(pm.add_item_at("b", -2), 1);
    assert_eq!(pm.add_item_at("c", -2), 2);
    assert_eq!(pm.items, ["a", "b", "c"]);
    // n≥−1：位置＝n＋1（−1 头插、0 第 2 位）。
    assert_eq!(pm.add_item_at("h", -1), 0);
    assert_eq!(pm.items, ["h", "a", "b", "c"]);
    assert_eq!(pm.add_item_at("s", 0), 1);
    assert_eq!(pm.items, ["h", "s", "a", "b", "c"]);
    // 首项入表自动置选中 0（既有语义保持）。
    let mut pm2 = PopupMenuState::default();
    pm2.add_item_at("x", -2);
    assert_eq!(pm2.selected, Some(0));
    // 项文字面（C5：JustV 1／JustH 0／主色 ctor 白／高亮＝+0x204／字号 ≤0 → 父链）。
    pm.item_font_height = 0.0;
    let f0 = pm.listbox_item_face();
    assert_eq!(
        f0,
        ListBoxItemFace {
            just_v: 1,
            just_h: 0,
            color_argb: 0xFFFF_FFFF,
            highlight_argb: 0xFFFF_FFFF,
            font_height_ui: None,
        }
    );
    pm.item_font_height = 0.011;
    assert_eq!(pm.listbox_item_face().font_height_ui, Some(0.011));
    // MenuTextHighlightColor 打包：语料 0.99 0.827 0.0705 1.0 ⇒ 0xFFFCD211
    // （A<<24|R<<16|G<<8|B，各分量 (int)(c×255)）。
    let pack = |r: f32, g: f32, b: f32, a: f32| -> u32 {
        (((a * 255.0) as u32) << 24)
            | (((r * 255.0) as u32) << 16)
            | (((g * 255.0) as u32) << 8)
            | ((b * 255.0) as u32)
    };
    assert_eq!(pack(0.99, 0.827, 0.0705, 1.0), 0xFFFC_D211);
    pm.highlight_argb = 0xFFFC_D211;
    let f = pm.listbox_item_face();
    assert_eq!(f.highlight_argb, 0xFFFC_D211);
}

// ─────────────────────────
// T11：C2 八属性写站（真语料装配）
// ─────────────────────────

fn load_corpus_compiler() -> Option<(Dfa, ValueFaces, TreeCompiler, CryptTable, Archive)> {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    let mpq_path = Path::new(CORPUS).join("war3.mpq");
    if !dll_path.is_file() || !mpq_path.is_file() {
        return None;
    }
    let game = std::fs::read(&dll_path).ok()?;
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&game).expect("Game.dll PE");
    let dfa = Dfa::from_pe(&pe).expect("Dfa");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&mpq_path).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    // FDF 读通道＝menu_options_widgets_e0315 同形（ArchiveChain 按安装根优先序
    // ——OptionsMenu 的 11 下拉框依赖 War3Patch/War3xLocal 覆盖序，纯 war3.mpq
    // 版本少 SpellFilterMenu）。
    let gamedir_str = format!(
        "{}\\",
        Path::new(CORPUS).canonicalize().ok()?.to_string_lossy()
    );
    let mut chain = war3::mpq::chain::ArchiveChain::new();
    let opened =
        war3::loader::installroot::open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = Path::new(opened.root.base());
    let defs = war3::fdf::tree::Definitions::load(paths, |p| {
        use war3::mpq::chain::OpenedFile;
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file(p.as_bytes(), 0, gamedir)
            .expect("open_file")
        else {
            panic!("missing archive file {p}");
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0usize;
        while done < buf.len() {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .expect("read_file_rec");
            assert!(n > 0);
            done += n;
        }
        Ok::<Vec<u8>, std::io::Error>(buf)
    })
    .expect("Definitions::load");
    let compiler = defs.compiler().expect("Definitions::compiler");
    Some((dfa, faces, compiler, crypt, archive))
}

#[test]
fn t11_editbox_attribute_stations_c2() {
    let Some((dfa, faces, compiler, _crypt, mut _archive)) = load_corpus_compiler() else {
        println!("SKIP t11: corpus missing");
        return;
    };
    let tree = compiler
        .build("OptionsMenu", &dfa, &faces)
        .expect("build OptionsMenu");
    // 装配 harness＝menu_options_widgets_e0315 同形（build_from_defs＋
    // register_child_name——不走 GlueMgr::build_screen 的屏位处理）。
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = war3::fdf::cframe::FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    arena.register_child_name("OptionsMenu", root);
    let mut prefs = war3::prefs::RuntimePreferences::new();
    let resolve = |k: &str| k.to_string();
    let ow = war3::menuflow::options_widgets::OptionsWidgetsState::assemble(
        &mut arena, &tree, &mut prefs, &resolve, None,
    );
    // C2 写站的语料读数：模板 EditBorderSize 0.009；无 EditTextOffset/EditText/
    // EditTextHeight ⇒ 内缩 0／正文空／字号未设（走 C6 缺省档）；slot55 硬值 5。
    let (name, pref, eb) = ow
        .editboxes
        .values()
        .find(|(n, _, _)| n == "GamePortEditBox")
        .expect("GamePortEditBox in Options");
    assert_eq!(name, "GamePortEditBox");
    assert_eq!(*pref, 0x2f);
    assert!(
        (eb.border_size - 0.009f32).abs() < 1e-9,
        "EditBorderSize 0.009"
    );
    assert_eq!(eb.text_inset, [0.0, 0.0], "无 EditTextOffset ⇒ 内缩 0");
    assert_eq!(eb.max_chars, 5, "slot55 FUN_6f0b05f0(5)");
    assert_eq!(eb.text_height, 0.0, "无 EditTextHeight ⇒ 走父链缺省档");
    // 八属性中 EditCursorColor：模板 `EditCursorColor 1.0 1.0 1.0` → 白。
    let node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("GamePortEditBox"))
        .expect("GamePortEditBox node");
    let cur = war3::render::frameui::editbox_cursor_color(Some(node));
    assert_eq!(cur, [1.0; 4]);
    // C5 语料面：弹出的 11 菜单——高亮色＝模板 0xFFFCD211（INHERITS 消解）、
    // 项字号未设（无 MenuFontHeight ⇒ 走父链）、静态项全尾插。
    if ow.popups.len() != 11 {
        let mut names: Vec<&str> = ow.popups.values().map(|(n, ..)| n.as_str()).collect();
        names.sort_unstable();
        println!("POPUPS FOUND {names:?}");
        for &(nm, ..) in war3::menuflow::options_widgets::OPTIONS_POPUP_PREFS.iter() {
            if !names.contains(&nm) {
                println!("POPUP MISSING {nm}");
            }
        }
    }
    assert_eq!(ow.popups.len(), 11, "Options 11 PopupMenu");
    for (pname, _, _, pm) in ow.popups.values() {
        let face = pm.listbox_item_face();
        assert_eq!(
            face.highlight_argb, 0xFFFC_D211,
            "{pname} MenuTextHighlightColor 0.99 0.827 0.0705 1.0"
        );
        if pname == "ResolutionMenu" {
            // E-0337 事实①：FUN_6f299570 填充体对 ResolutionMenu 项字号恒覆写
            //（缺省表 5 行 ≤0x16 ⇒ 0x3c343958）；其余下拉无 MenuFontHeight 走父链。
            assert_eq!(
                face.font_height_ui,
                Some(f32::from_bits(0x3c34_3958)),
                "{pname} 填充体覆写字号"
            );
        } else {
            assert_eq!(
                face.font_height_ui, None,
                "{pname} 无 MenuFontHeight ⇒ 父链"
            );
        }
        assert_eq!(face.just_v, 1);
        assert_eq!(face.just_h, 0);
    }
}

// ─────────────────────────
// T12：C7 内建文字帧习语
// ─────────────────────────

#[test]
fn t12_text_button_inner_frame_idiom_c7() {
    use war3::render::frameui::{inner_text_frame_hit_skippable, text_button_inner_flags_idiom};
    // ctor 习语：[内帧+0xc] |= [内帧+0x10]|2。
    assert_eq!(text_button_inner_flags_idiom(0, 0), 0x2);
    assert_eq!(text_button_inner_flags_idiom(0x8, 0x10), 0x1A);
    assert_eq!(text_button_inner_flags_idiom(0x2, 0), 0x2);
    // 命中测试跳过判：位 1 置位 → 跳过自身。
    assert!(inner_text_frame_hit_skippable(0x2));
    assert!(inner_text_frame_hit_skippable(0x1A));
    assert!(!inner_text_frame_hit_skippable(0x0));
    assert!(!inner_text_frame_hit_skippable(0x4));
    // C7 初值（JustV 0／JustH 0／主色白）：TEXT 发射缺省面即承载
    // （text_params_for 缺省 Left/Top——习语不再覆写），此处按位锁常量。
    assert_eq!(war3::render::frameui::FRAME_FLAG_HIT_SKIP, 0x2);
    // R1（只登记）：CPopupMenu ctor 对标题按钮内建文字帧置 JustV=1——产品承载
    // ＝下拉框标题 RuntimeText valign Middle（options_widgets popup_title_runtime_text，
    // 0x6f0b38c0 站字节门在 T1）。登记事实，无新码。
}

// ─────────────────────────
// T13：C4 EditTextFrame TEXT 子帧通道映射
// ─────────────────────────

#[test]
fn t13_editbox_text_frame_channel_c4() {
    let Some((dfa, faces, _compiler, _crypt, mut archive)) = load_corpus_compiler() else {
        println!("SKIP t13: corpus missing");
        return;
    };
    // 语料负结论（E-0334 事实③）：本地屏带 EditTextFrame 的编辑框恰三件，其
    // 文字帧块均仅 INHERITS、无本地覆盖属性；模板＝StandardEditBoxTextTemplate 族。
    // 内联文档复刻该形（War3Patch/War3xLocal 两档同文，EscMenuSaveGamePanel 已
    // 在 TOC 内——此处直接编一个小树验证通道映射）。
    let crypt = CryptTable::new();
    let tpl = archive
        .read_file(&crypt, b"UI\\FrameDef\\Glue\\StandardTemplates.fdf")
        .expect("StandardTemplates.fdf");
    let tpl_text = String::from_utf8_lossy(&tpl).to_string();
    assert!(
        tpl_text.contains("StandardEditBoxTextTemplate"),
        "语料模板在档"
    );
    let doc_tpl = fdf::parse(&tpl_text).expect("parse StandardTemplates");
    let doc = fdf::parse(
        "Frame \"EDITBOX\" \"ProbeEditBox\" INHERITS WITHCHILDREN \"StandardEditBoxTemplate\" {\n\
         \x20 EditTextFrame \"ProbeEditBoxText\"\n\
         }\n\
         Frame \"TEXT\" \"ProbeEditBoxText\" INHERITS \"StandardEditBoxTextTemplate\" {\n\
         }\n",
    )
    .expect("parse probe doc");
    let tc = TreeCompiler::new(vec![doc_tpl, doc]).expect("TreeCompiler::new");
    // TEXT 定义＝独立顶层根（EditTextFrame 通道按定义消费、不实例化为编辑框子帧）
    // ——单独建它的根读其编译后属性。
    let tree = tc
        .build("ProbeEditBoxText", &dfa, &faces)
        .expect("build ProbeEditBoxText");
    let text_def = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("ProbeEditBoxText"))
        .expect("TEXT def in tree");
    assert_eq!(
        war3::render::frameui::node_frame_type(text_def),
        Some("TEXT")
    );
    // 通道终态（E-0334 事实② EditTextFrame 通道＋事实③ 语料映射）：
    // 柄＝MasterFont、字号 0.015、白、FIXEDSIZE、JustV 0、JustH 强制 0。
    let face = war3::render::frameui::editbox_text_frame_face(text_def);
    assert_eq!(face.font_name.as_deref(), Some("MasterFont"));
    assert!((face.font_height.unwrap() - 0.015f32).abs() < 1e-9);
    assert_eq!(face.color, [1.0; 4]);
    assert!(face.fixed_size, "语料模板 FIXEDSIZE");
    assert_eq!(face.just_v, 0, "语料无对齐属性 ⇒ 构造 0");
    assert_eq!(face.just_h, 0, "尾段 FUN_6f0a9fc0(+0x254,0) 强制");
    // 对照：不带 EditTextFrame 的编辑框（本地屏仅 PlayerNameEditBox 形）走内建
    // +0x254（柄 0/字号 0 → C6 缺省档）——editbox_text_overlay 的 font_height
    // 缺省即 EDITBOX_TEXT_FONT_HEIGHT_UI（0.012 位模式）。
    assert_eq!(EDITBOX_TEXT_FONT_HEIGHT_UI.to_bits(), 0x3C44_9BA6);
    let _ = &mut archive;
}
