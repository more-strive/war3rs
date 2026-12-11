//! E-0334 增补契约 C10–C12 消费验收套件（M-TEXT-3，2026-12-06）。
//!
//! 预期值全部**机械解析**自 `evidence/summaries/e0334b-menu-text-ev2-emu.txt`
//! （探针 133/133 真字节全等对拍的同一档——摘要行「got=」即真字节执行结果、
//! 「want=」即读码模型值，两者已被探针断言全等；本套件 sha256 身份钉
//! `49021dcecf870251ca0edb01c52df16e3d06d6bad4766ebd056a4c83fb303d80`，LF 归一
//! 后哈希——隔离树 git archive 检出形差异免疫）。输入夹具＝探针源
//! `evidence/parsers/probe_e0334b_menu_text_ev2_emu.py` 的逐 V 调用实参
//! （cursor/st22c/scroll_old/vw/域值——契约输入，非预期值，逐处注明探针行）；
//! 合成字形表与 kern 对＝`docs/evidence/e0334.md` 验收向量表（同先例：契约输入）。
//!
//! - T1：摘要 sha256 身份钉（LF 归一）。
//! - T2：C10 槽 66 滚动状态机——V1–V13 位级（含选区端 103.5/107.5、槽 8 实参
//!   0·1、GetRect 门两态、±0.0 位级、滚动域钳入、15 字保留带、第三分支两态）。
//! - T3：C11 项 slot66 悬停高亮链 8 站（子件建/f170/c28c/显隐 b0&3/悬停
//!   0xFF00FF00 通道/粘滞 cur 0x381→0x281）＋门序（0x100 门先于惰性建）＋
//!   显隐例外（禁用位 2∧域B 0x10 不隐——e0334 增补 C 节文面，无独立执行台
//!   向量，结构断言）。
//! - T4：C12 度量链 E1–E4 位级（0.012@600→7；0.022→13、b4=10；sc=13/1000
//!   bits 0x3c54fdf4；斜体 a8=a4−2；48px→cap 32）＋生成站存储转录。
//! - T5：C12 `RealGlyphTable` 适配器 × 既有 F7 向量回归（旧摘要
//!   `e0334-menu-text-fonts-emu.txt` F7 行机械解析——适配器经 `pair_step`
//!   全 9 对位级复现）。

mod common;

use std::path::Path;

use common::sha256;
use war3::render::frameui::editbox_scroll_e0334b::{
    clamp_scroll_domain_e0334b, slot66_scroll_arith, slot66_selection_anchors_e0334b,
    slot66_station_e0334b, EditBoxScrollCarrier,
};
use war3::render::frameui::fit_e0334::pair_step;
use war3::render::frameui::glyph_real_e0334b::{
    metric_chain_e0334b, MetricChainInput, RealGlyphTable,
};
use war3::render::frameui::listbox_highlight_e0334b::{
    item_slot66_highlight_e0334b, unpack_argb_e0334b, DomainB, DOM_A_DISABLED, DOM_A_HOVER,
    DOM_B_HIGHLIGHT_ENABLE,
};

const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0334b-menu-text-ev2-emu.txt"
);
const SUMMARY_SHA256_LF: &str = "49021dcecf870251ca0edb01c52df16e3d06d6bad4766ebd056a4c83fb303d80";
const SUMMARY_F7: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0334-menu-text-fonts-emu.txt"
);

// ─────────────────────────
// 摘要机械解析
// ─────────────────────────

fn load_summary_lf() -> String {
    let bytes = std::fs::read(SUMMARY).expect("read e0334b summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).expect("summary utf8")
}

fn line_with<'a>(s: &'a str, needle: &str) -> &'a str {
    s.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("summary line not found: {needle}"))
}

/// `key` 之后的 `0x…` 十六进制位型（到首个非 hex 字符为止）。
fn hex_bits_after(s: &str, key: &str) -> u32 {
    let i = s
        .find(key)
        .unwrap_or_else(|| panic!("key {key:?} not in: {s}"))
        + key.len();
    let rest = &s[i..];
    assert!(rest.starts_with("0x"), "expected 0x after {key:?}: {s}");
    let end = rest[2..]
        .find(|c: char| !c.is_ascii_hexdigit())
        .map_or(rest.len(), |e| e + 2);
    u32::from_str_radix(&rest[2..end], 16).expect("hex bits")
}

/// `key=` 之后的十进制整数（到空白为止；E 向量值域 i32）。
fn int_field(s: &str, key: &str) -> i32 {
    let i = s
        .find(key)
        .unwrap_or_else(|| panic!("key {key:?} not in: {s}"))
        + key.len();
    let rest = &s[i..];
    let neg = rest.starts_with('-');
    let body = if neg { &rest[1..] } else { rest };
    let end = body
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(body.len());
    assert!(end > 0, "no digits after {key:?} in: {s}");
    let v: i32 = body[..end].parse().expect("int field");
    if neg {
        -v
    } else {
        v
    }
}

/// `key` 之后的裸十六进制位型（摘要 got 字段形 `c28c=00000000`——无 0x 前缀）。
fn bare_hex_after(s: &str, key: &str) -> u32 {
    let i = s
        .find(key)
        .unwrap_or_else(|| panic!("key {key:?} not in: {s}"))
        + key.len();
    let rest = &s[i..];
    let end = rest
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(rest.len());
    assert!(end > 0, "no hex after {key:?} in: {s}");
    u32::from_str_radix(&rest[..end], 16).expect("bare hex")
}

/// `want=(a, b, c)` 三元组（f32 十进制、末位整数态）。
fn want_tuple3(s: &str) -> (f32, f32, u32) {
    let i = s
        .find("want=(")
        .unwrap_or_else(|| panic!("want=( not in: {s}"))
        + "want=(".len();
    let rest = &s[i..];
    let close = rest.find(')').expect("want close paren");
    let parts: Vec<&str> = rest[..close].split(',').map(str::trim).collect();
    assert_eq!(parts.len(), 3, "want tuple arity in: {s}");
    (
        parts[0].parse().expect("want f32"),
        parts[1].parse().expect("want f32"),
        parts[2].parse().expect("want state"),
    )
}

// ─────────────────────────
// T1 摘要身份钉
// ─────────────────────────

#[test]
fn t1_summary_sha256_identity_pin() {
    let bytes = std::fs::read(SUMMARY).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let digest = sha256(&lf);
    let hexs: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hexs, SUMMARY_SHA256_LF, "摘要 sha256 身份钉（LF 归一）");
}

// ─────────────────────────
// T2 C10 槽 66 滚动状态机（V1–V13 位级）
// ─────────────────────────

/// 测宽替身＝探针 `width_of(ln)=ln×WPP`（`WPP = 5.0`，probe_e0334b §B）。
const WPP: f32 = 5.0;
/// 右缘边距＝探针 `MARGIN = 0.01`（引擎常量 0x6f95be1c 同值）。
const MARGIN: f32 = 0.01;

fn measure_of() -> impl Fn(usize) -> f32 {
    move |n: usize| WPP * n as f32
}

/// 逐 V 输入（探针 `run_slot66(cursor, st22c, scroll_old)`＋`set_rect(top,left,
/// bottom,right)` 实参——契约输入；V11＝门闭无 run_slot66、V12 域A 置 0x20
/// 焦点、V10 域 +0x170/0x178=−10/+8、V13 选区端 bits(3.5)/bits(7.5)）。
struct VInput {
    cursor: usize,
    st_in: u32,
    scroll_old: f32,
    vw: f32,
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
    focused: bool,
}

fn v_input(v: u32) -> VInput {
    // vw 全取 set_rect(0,0,600,R) 形（V1=200、V2..=V13=100——探针逐 V 行）。
    let vw = match v {
        1 => 200.0,
        _ => 100.0,
    };
    let (cursor, st_in, scroll_old) = match v {
        1 => (24, 0, -70.0),
        2 => (24, 1, -70.0),
        3 => (3, 1, -70.0),
        4 => (20, 1, -100.0),
        5 => (20, 1, -25.0),
        6 => (20, 1, -90.0),
        7 => (20, 1, -98.0),
        8 => (24, 0, -70.0),
        9 => (1, 0, 0.0),
        10 => (24, 1, -70.0),
        12 => (24, 1, -70.0),
        13 => (20, 1, -70.0),
        _ => unreachable!("V{v} 无 run_slot66（门闭）"),
    };
    let (min_x, max_x) = if v == 10 {
        (-10.0, 8.0)
    } else {
        (f32::NEG_INFINITY, f32::INFINITY)
    };
    VInput {
        cursor,
        st_in,
        scroll_old,
        vw,
        min_x,
        max_x,
        min_y: f32::NEG_INFINITY,
        max_y: f32::INFINITY,
        focused: v == 12,
    }
}

fn run_v(v: u32) -> war3::render::frameui::editbox_scroll_e0334b::Slot66Scroll {
    let i = v_input(v);
    let m = measure_of();
    slot66_scroll_arith(
        24, // TEXT = b"ABCDEFGHIJKLMNOPQRSTUVWX"（探针 §B 24 字节）
        i.cursor,
        i.st_in,
        i.scroll_old,
        i.vw,
        MARGIN,
        &m,
        i.min_x,
        i.max_x,
        i.min_y,
        i.max_y,
    )
}

#[test]
fn t2_v1_full_fits_viewport_scroll_zero_state_one() {
    // 探针 V1：vw=200 全文适配 → scroll_x=+0.0（位级 0x0）、scroll_y=+0.0（位级
    // 0x00000000）、态=1。
    let s = load_summary_lf();
    let line = line_with(&s, "V1 全文适配");
    let want = want_tuple3(line);
    let r = run_v(1);
    assert_eq!(
        r.x.to_bits(),
        want.0.to_bits(),
        "V1 scroll_x 位级（want={}）",
        want.0
    );
    assert_eq!(want.0.to_bits(), 0x0, "V1 摘要 want 正零位级");
    assert_eq!(
        r.y.to_bits(),
        0u32,
        "V1 scroll_y 位级 0x00000000（探针断言同式）"
    );
    assert_eq!(r.state, want.2, "V1 态=1");
    // 槽 8 实参＝0（探针「V1 槽8 实参」行 got=[(268438176, 0)]——ECX=编辑框、
    // 实参 0；本核断言实参值）。
    let line8 = line_with(&s, "V1 槽8 实参");
    assert!(line8.contains("got=[(268438176, 0)]"), "V1 槽8 行身份");
    let st = slot66_station_e0334b(
        &carrier_for(1),
        Some([0.0, 0.0, 600.0, 200.0]),
        false,
        false,
        MARGIN,
        &measure_of(),
    );
    assert_eq!(st.slot8_arg, Some(0), "V1 槽8 实参=0（禁用∨焦点皆清）");
}

fn carrier_for(v: u32) -> EditBoxScrollCarrier {
    let i = v_input(v);
    EditBoxScrollCarrier {
        text_len: 24,
        cursor: i.cursor,
        state: i.st_in,
        scroll_x: i.scroll_old,
        sel_start_w: if v == 13 { 3.5 } else { 0.0 },
        sel_end_w: if v == 13 { 7.5 } else { 0.0 },
        min_x: i.min_x,
        max_x: i.max_x,
        min_y: i.min_y,
        max_y: i.max_y,
    }
}

#[test]
fn t2_v2_v3_v4_overflow_left_branch_bits() {
    // V2 右越界（vw=100、态 1→0）：want=(-70.0, 0.0, 0)。
    let s = load_summary_lf();
    let line = line_with(&s, "V2 右越界");
    let want = want_tuple3(line);
    let r = run_v(2);
    assert_eq!(r.x.to_bits(), want.0.to_bits(), "V2 scroll_x 位级");
    assert_eq!(r.state, want.2, "V2 态 1→0");
    // V3 左支（前缀 max(3−15,0)=0 → −0.0）：want=0x80000000 位级。
    let s = load_summary_lf();
    let line = line_with(&s, "V3 左支");
    let want_bits = hex_bits_after(line, "want=");
    assert_eq!(want_bits, 0x8000_0000, "V3 摘要 want=−0.0 位级");
    let r = run_v(3);
    assert_eq!(
        r.x.to_bits(),
        want_bits,
        "V3 左支 −0.0 位级（保留带前缀 0）"
    );
    // V4 左支 15 字保留带（游标 20 → 前缀 5 → −25）：got=0xc1c80000。
    let s = load_summary_lf();
    let line = line_with(&s, "V4 左支 15 字保留带");
    let got_bits = hex_bits_after(line, "got=");
    let r = run_v(4);
    assert_eq!(
        r.x.to_bits(),
        got_bits,
        "V4 scroll_x=−25.0 位级（got 引擎值）"
    );
    assert_eq!(r.x, -25.0);
}

#[test]
fn t2_v5_v6_third_branch_state1() {
    // V5 第三分支态 1 保持：got=(0xc1c80000,1)。
    let s = load_summary_lf();
    let line = line_with(&s, "V5 第三分支态1 保持");
    let got_bits = hex_bits_after(line, "got=(");
    let r = run_v(5);
    assert_eq!(r.x.to_bits(), got_bits, "V5 scroll 保持 −25 位级");
    assert_eq!(r.state, 1, "V5 态保持 1");
    // V6 第三分支态 1 min 钳（max(−90,−95)=−90）：want=(-90.0, 0.0, 1)。
    let s = load_summary_lf();
    let line = line_with(&s, "V6 第三分支态1 min 钳");
    let want = want_tuple3(line);
    let r = run_v(6);
    assert_eq!(r.x.to_bits(), want.0.to_bits(), "V6 scroll=−90 位级");
    assert_eq!(r.state, want.2);
}

#[test]
fn t2_v7_v8_left_deep_and_state0_clamp() {
    // V7 左支深滚动（−scroll=98>w_prev=95 → −25）：want=(-25.0, 0.0, 1)。
    let s = load_summary_lf();
    let line = line_with(&s, "V7 左支深滚动");
    let want = want_tuple3(line);
    let r = run_v(7);
    assert_eq!(r.x.to_bits(), want.0.to_bits(), "V7 scroll=−25 位级");
    assert_eq!(r.state, want.2);
    // V8 第三分支态 0 右缘钳（min(−70, vw−w−c=−20.01)=−70）：want=(-70.0, 0.0, 0)。
    let s = load_summary_lf();
    let line = line_with(&s, "V8 第三分支态0 右缘钳");
    let want = want_tuple3(line);
    let r = run_v(8);
    assert_eq!(r.x.to_bits(), want.0.to_bits(), "V8 scroll 保持 −70 位级");
    assert_eq!(r.state, want.2);
}

#[test]
fn t2_v9_cursor_le_1_negative_zero() {
    // V9 游标≤1：态=1、scroll=−0.0（got=(0x80000000,1)——IEEE ±0.0 相等下
    // `scroll_old > bound` 为假取 bound，探针模型逐字）。
    let s = load_summary_lf();
    let line = line_with(&s, "V9 游标≤1");
    let got_bits = hex_bits_after(line, "got=(");
    assert_eq!(got_bits, 0x8000_0000, "V9 摘要 got=−0.0 位级");
    let r = run_v(9);
    assert_eq!(r.x.to_bits(), got_bits, "V9 scroll_x=−0.0 位级");
    assert_eq!(r.state, 1, "V9 态=1（游标≤1 写 1）");
}

#[test]
fn t2_v10_scroll_domain_clamp() {
    // V10 滚动域钳入（min_x=−10、max_x=+8：候选 −70 → −10）：got=0xc1200000。
    let s = load_summary_lf();
    let line = line_with(&s, "V10 滚动域钳入");
    let got_bits = hex_bits_after(line, "got=");
    let r = run_v(10);
    assert_eq!(
        r.x.to_bits(),
        got_bits,
        "V10 钳入 −10 位级（下界=min_x 本身）"
    );
    assert_eq!(r.x, -10.0);
}

#[test]
fn t2_v11_getrect_gate_closed() {
    // V11 GetRect 门（+0x54=0）：槽 66 早退——滚动不动（got scroll=0xc2040000
    // ＝−33.0 位级＝旧值原样）、槽 8 不调、SetPoint 五站已发。
    let s = load_summary_lf();
    let line = line_with(&s, "V11 GetRect 门");
    let unchanged = hex_bits_after(line, "scroll=");
    assert_eq!(
        unchanged,
        (-33.0f32).to_bits(),
        "V11 未动 scroll=旧值 −33 位级"
    );
    let mut carrier = carrier_for(1);
    carrier.scroll_x = -33.0;
    let st = slot66_station_e0334b(
        &carrier,
        None, // GetRect 门闭
        false,
        false,
        MARGIN,
        &measure_of(),
    );
    assert_eq!(st.slot8_arg, None, "V11 槽 8 不调");
    assert_eq!(st.scroll, None, "V11 滚动域不动");
    assert_eq!(st.setpoint_x.len(), 5, "V11 SetPoint 五站已发");
    // 门开对照（vw=100 同输入）→ 槽 8 与滚动均施。
    let st_open = slot66_station_e0334b(
        &carrier_for(2),
        Some([0.0, 0.0, 600.0, 100.0]),
        false,
        false,
        MARGIN,
        &measure_of(),
    );
    assert_eq!(st_open.slot8_arg, Some(0));
    assert!(st_open.scroll.is_some());
}

#[test]
fn t2_v12_slot8_focus_arg_one() {
    // V12 槽 8 实参＝1（域A 位 0x20 焦点置位）：got=[(268438176, 1)]。
    let s = load_summary_lf();
    let line = line_with(&s, "V12 槽8 实参");
    assert!(line.contains("got=[(268438176, 1)]"), "V12 槽8 行身份");
    let st = slot66_station_e0334b(
        &carrier_for(12),
        Some([0.0, 0.0, 600.0, 100.0]),
        false,
        true, // 域A 位 0x20 焦点（探针 m.call(0x6F0BE2D0, args=(0x20,))
        MARGIN,
        &measure_of(),
    );
    assert_eq!(st.slot8_arg, Some(1), "V12 槽 8 实参=1");
    // 禁用位 2 同形（(禁用∨焦点)?1:0——e0334 增补 A 节 ⑥；无独立向量）。
    let st_dis = slot66_station_e0334b(
        &carrier_for(12),
        Some([0.0, 0.0, 600.0, 100.0]),
        true,
        false,
        MARGIN,
        &measure_of(),
    );
    assert_eq!(st_dis.slot8_arg, Some(1));
}

#[test]
fn t2_v13_selection_anchor_consumption() {
    // V13 选区端消费：+0x264 LEFT(锚3) x=+0x214+w=103.5、RIGHT(锚5)
    // x=+0x218+w=107.5（+0x268 同取 +0x218+w）——want=[(3,0x42cf0000),
    // (5,0x42d70000)] 位级。
    let s = load_summary_lf();
    let line = line_with(&s, "V13 选区端消费");
    let want_l = hex_bits_after(line, "want=[(3,");
    let want_r = hex_bits_after(line, ",(5,");
    assert_eq!(want_l, 0x42cf_0000, "V13 摘要 want LEFT=103.5 位级");
    assert_eq!(want_r, 0x42d7_0000, "V13 摘要 want RIGHT=107.5 位级");
    let w = WPP * 20.0;
    let (left, right, bottomleft) = slot66_selection_anchors_e0334b(3.5, 7.5, w);
    assert_eq!(left.to_bits(), want_l, "V13 选区 LEFT x=+0x214+w 位级");
    assert_eq!(right.to_bits(), want_r, "V13 选区 RIGHT x=+0x218+w 位级");
    assert_eq!(bottomleft.to_bits(), want_r, "V13 +0x268 同取 +0x218+w");
    // 站面同断言（setpoint_x[2]/[3]/[4]）。
    let st = slot66_station_e0334b(
        &carrier_for(13),
        Some([0.0, 0.0, 600.0, 100.0]),
        false,
        false,
        MARGIN,
        &measure_of(),
    );
    assert_eq!(st.setpoint_x[2].to_bits(), want_l);
    assert_eq!(st.setpoint_x[3].to_bits(), want_r);
    assert_eq!(st.setpoint_x[4].to_bits(), want_r);
    assert_eq!(st.setpoint_x[0], st.setpoint_x[1], "光标/尾帧同取 x＝w");
}

#[test]
fn t2_clamp_scroll_domain_inf_passthrough_and_degenerate() {
    // ±inf 缺省透传（V1–V9 全程在 ±inf 域下取候选本身——逐 V 已证）；退化支
    // （max_x ≤ max(0,min_x) → 返 max_x）＝探针 `clamp_scroll` asm 读形，无独立
    // 向量（登记），结构断言。
    let m = |n: usize| WPP * n as f32;
    let r = slot66_scroll_arith(
        24,
        24,
        1,
        -70.0,
        100.0,
        MARGIN,
        &m,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::INFINITY,
    );
    assert_eq!(r.x, -70.0, "±inf 域透传（同 V2 输入）");
    assert_eq!(
        clamp_scroll_domain_e0334b(-70.0, f32::NEG_INFINITY, f32::INFINITY),
        -70.0
    );
    assert_eq!(
        clamp_scroll_domain_e0334b(-70.0, -10.0, 8.0),
        -10.0,
        "V10 下界钳形"
    );
    assert_eq!(clamp_scroll_domain_e0334b(3.0, -10.0, 8.0), 3.0, "域内透传");
    assert_eq!(
        clamp_scroll_domain_e0334b(-70.0, 5.0, 3.0),
        3.0,
        "退化支（max_x≤max(0,min_x)）返 max_x"
    );
}

// ─────────────────────────
// T3 C11 项 slot66 悬停高亮链（D 节 8 站）
// ─────────────────────────

#[test]
fn t3_highlight_chain_stations() {
    let s = load_summary_lf();
    // 站 4（非悬停首轮）：惰性建子件（vt 0x6f95add4 身份钉）＋f170=1＋色=+0x244=0＋即隐。
    let l_child = line_with(&s, "惰性建高亮子件 [+0x1b0]");
    let child_vt = hex_bits_after(l_child, "vt=");
    assert_eq!(
        child_vt, 0x6f95_add4,
        "CHighlightFrame vt 身份钉（摘要 got）"
    );
    let l_f170 = line_with(&s, "子件 +0x170=1");
    let f170 = int_field(l_f170, "f170=");
    let c28c0 = bare_hex_after(l_f170, "c28c=");
    let l_hidden = line_with(&s, "子件隐藏");
    let b0_hidden = bare_hex_after(l_hidden, "b0=");
    let l_hover_show = line_with(&s, "显子件");
    let b0_show = bare_hex_after(l_hover_show, "b0=");
    let l_hover_color = line_with(&s, "悬停色通道");
    let c28c_hover = bare_hex_after(l_hover_color, "c28c=");
    let l_sticky = line_with(&s, "置位时入粘滞");
    // got 段解析（文面 0x381→0x281 的首个箭头会先命中——取最末 | 之后段）。
    let sticky_after = bare_hex_after(l_sticky.rsplit('|').next().unwrap(), "\u{2192}"); // →0x281
    let c28c_rest = bare_hex_after(l_sticky, "c28c=");

    // 执行序＝探针 D 节：AddItem 后项域B 初值 0x281（显式输入——探针 b_before
    // 减 0x100 位）；FUN_6f0be300(0x100) 置位 → cur 0x381（l_before）。
    let mut st = war3::render::frameui::listbox_highlight_e0334b::ListBoxItemHiState {
        dom_a: 0,
        dom_b: DomainB {
            cur: sticky_after, // 0x281（摘要 → 右侧）
            set_latched: false,
        },
        color_hover: 0,
        color_rest: 0,
        child: None,
    };
    assert_eq!(sticky_after, 0x281, "粘滞清后 cur=0x281（摘要 got）");
    st.dom_b.set(DOM_B_HIGHLIGHT_ENABLE);
    assert_eq!(
        st.dom_b.cur, 0x381,
        "FUN_6f0be300 置位后 cur=0x381（摘要 b_before）"
    );
    assert!(st.dom_b.highlightable(), "谓词真");

    // 站 4：非悬停 slot66 → 惰性建子件、+0x170=1、色=+0x244=0、隐藏。
    item_slot66_highlight_e0334b(&mut st);
    let child = st.child.as_ref().expect("惰性子件已建");
    assert_eq!(child.flags_170, f170 as u32, "子件 +0x170=1");
    assert_eq!(child.color_28c, c28c0, "子件色=+0x244=0（变值才写首写）");
    assert_eq!(child.is_hidden(), b0_hidden & 3 != 0, "即隐（+0xb0&3≠0）");
    assert!(child.is_hidden());

    // 站 5：悬停（域A 位 0x20）→ 显（&3==0）。
    st.dom_a |= DOM_A_HOVER;
    item_slot66_highlight_e0334b(&mut st);
    let child = st.child.as_ref().unwrap();
    assert_eq!(child.is_hidden(), b0_show & 3 != 0, "悬停显子件（&3==0）");
    assert!(!child.is_hidden());

    // 站 6：悬停色通道（+0x240=0xFF00FF00 → 子件 +0x28c）。
    st.color_hover = 0xFF00_FF00;
    item_slot66_highlight_e0334b(&mut st);
    assert_eq!(
        st.child.as_ref().unwrap().color_28c,
        c28c_hover,
        "悬停色 0xFF00FF00 通道"
    );
    assert_eq!(c28c_hover, 0xFF00_FF00);

    // 站 7：粘滞——清悬停 + FUN_6f0bf320 只清 cur（0x381→0x281）谓词仍真 →
    // 非悬停支复写子件色=+0x244=0。
    st.dom_a &= !DOM_A_HOVER;
    st.dom_b.clear_cur(DOM_B_HIGHLIGHT_ENABLE);
    assert_eq!(st.dom_b.cur, 0x281);
    assert!(st.dom_b.highlightable(), "粘滞谓词仍真（单清不可关）");
    item_slot66_highlight_e0334b(&mut st);
    assert_eq!(
        st.child.as_ref().unwrap().color_28c,
        c28c_rest,
        "非悬停支复写 +0x244=0"
    );
    assert_eq!(c28c_rest, 0);
    // 变值才写（色相同则不动——D 节 FUN_6f0a6e40 站语义）。
    let before = st.child.as_ref().unwrap().color_28c;
    item_slot66_highlight_e0334b(&mut st);
    assert_eq!(st.child.as_ref().unwrap().color_28c, before);
}

#[test]
fn t3_highlight_gate_order_and_show_exception() {
    // 门序（e0334 增补 C 节站序）：域B 0x100 门先于惰性建——门闭（无粘滞、
    // cur 无 0x100）→ 不建子件。
    let mut st = war3::render::frameui::listbox_highlight_e0334b::ListBoxItemHiState::default();
    item_slot66_highlight_e0334b(&mut st);
    assert!(
        st.child.is_none(),
        "0x100 门闭 → 不建子件（站序：门→惰性建）"
    );
    // 显隐例外（e0334 增补 C 节：禁用位 2 ∧ 域B 0x10 时不隐——文面事实，无独立
    // 执行台向量；结构断言）。例外语义承载＝两轮：子件已显（悬停轮）后转非
    // 悬停——禁用位 2∧域B 0x10 时隐支跳过（保持显）；初建即隐的单轮不可分
    // （建支即隐先于显隐支，例外支同样保持隐）。
    let mut st = war3::render::frameui::listbox_highlight_e0334b::ListBoxItemHiState {
        dom_a: DOM_A_DISABLED | DOM_A_HOVER,
        dom_b: DomainB {
            cur: 0x10 | 0x100,
            set_latched: true,
        },
        ..Default::default()
    };
    item_slot66_highlight_e0334b(&mut st);
    assert!(st.child.is_some(), "门开建子件");
    assert!(!st.child.as_ref().unwrap().is_hidden(), "悬停显");
    st.dom_a &= !DOM_A_HOVER;
    item_slot66_highlight_e0334b(&mut st);
    assert!(
        !st.child.as_ref().unwrap().is_hidden(),
        "禁用位2∧域B 0x10 时不隐（例外支保持显）"
    );
    // 同输入但域B 无 0x10 → 正常隐。
    let mut st2 = war3::render::frameui::listbox_highlight_e0334b::ListBoxItemHiState {
        dom_a: DOM_A_DISABLED | DOM_A_HOVER,
        dom_b: DomainB {
            cur: 0x100,
            set_latched: true,
        },
        ..Default::default()
    };
    item_slot66_highlight_e0334b(&mut st2);
    st2.dom_a &= !DOM_A_HOVER;
    item_slot66_highlight_e0334b(&mut st2);
    assert!(
        st2.child.as_ref().unwrap().is_hidden(),
        "非例外支非悬停即隐"
    );
}

#[test]
fn t3_argb_unpack_channel() {
    // +0x28c 通道打包序 A<<24|R<<16|G<<8|B（E-0334 事实④末条）→ [r,g,b,a]。
    assert_eq!(unpack_argb_e0334b(0xFF00_FF00), [0.0, 1.0, 0.0, 1.0]);
    assert_eq!(unpack_argb_e0334b(0x80C0_0000)[3], 0x80 as f32 / 255.0);
}

// ─────────────────────────
// T4 C12 度量链（E1–E4 位级）
// ─────────────────────────

/// face/size 夹具（探针 §E：upem=1000、asc=965、desc=word 0xFF06=−250、
/// Y=600——契约输入）。
fn chain_input(request: f32, outline: bool, x_ppem: u16) -> MetricChainInput {
    MetricChainInput {
        request,
        y: 600.0,
        outline,
        x_ppem,
        units_per_em: 1000,
        ascender: 965,
        descender: -250, // word 0xFF06（探针 w16(face+0x48, 0xFF06)；−250 非误值 0xFA06=−1530）
    }
}

#[test]
fn t4_metric_chain_e1_e4() {
    let s = load_summary_lf();
    // E1：请求 0.012（Y=600→7.2px）→ +0xa4=7、+0xa8=7；b0=7、b4=6。
    let l = line_with(&s, "V-E1 请求");
    let (a4, a8) = (int_field(l, "a4="), int_field(l, "a8="));
    let l = line_with(&s, "V-E1b");
    let (b0, b4) = (int_field(l, "b0="), int_field(l, "b4="));
    let m = metric_chain_e0334b(&chain_input(0.012, false, 7));
    assert_eq!((m.a4, m.a8, m.b0, m.b4), (a4, a8, b0, b4), "E1 逐字段位级");
    assert_eq!((m.a4, m.a8, m.b0, m.b4), (7, 7, 7, 6));
    // E2：0.022 → +0xa4=13、b4=10；sc=13/1000（f32 位级 0x3c54fdf4）。
    let l = line_with(&s, "V-E2 请求");
    let (a4, b4) = (int_field(l, "a4="), int_field(l, "b4="));
    let l = line_with(&s, "V-E2b");
    let sc_bits = u32::from_str_radix(
        l.split("bits=")
            .nth(1)
            .expect("sc bits")
            .trim_end_matches(|c: char| !c.is_ascii_hexdigit()),
        16,
    )
    .expect("sc bits hex");
    let m = metric_chain_e0334b(&chain_input(0.022, false, 13));
    assert_eq!(m.a4, a4, "E2 a4=13");
    assert_eq!(m.b4, b4, "E2 b4=trunc(965/1215×13+0.5)=10（e0236 判别锚）");
    assert_eq!(m.sc.to_bits(), sc_bits, "E2b sc=13/1000 位级");
    assert_eq!(sc_bits, 0x3c54_fdf4);
    // E3：斜体位 0（outline）→ a8=a4−2=10、b0=a4=12（请求 0.02、ppem=12）。
    let l = line_with(&s, "V-E3");
    let (a4, a8, b0) = (
        int_field(l, "a4="),
        int_field(l, "a8="),
        int_field(l, "b0="),
    );
    let m = metric_chain_e0334b(&chain_input(0.02, true, 12));
    assert_eq!((m.a4, m.a8, m.b0), (a4, a8, b0), "E3 斜体 a8=a4−2、b0=a4");
    assert_eq!((m.a4, m.a8, m.b0), (12, 10, 12));
    // E4：请求 0.08（48px）→ cap 32；+0x1c0 请求原值不入核（E 节末行）。
    let l = line_with(&s, "V-E4");
    let a4 = int_field(l, "a4=");
    let m = metric_chain_e0334b(&chain_input(0.08, false, 48));
    assert_eq!(m.a4, a4, "E4 cap 32");
    assert_eq!(m.a4, 32);
    // 非斜体 a8=a4（E1 同）；outline 且 a4≤2 不减（>2 门——e0334 增补 D 节）。
    let m2 = metric_chain_e0334b(&chain_input(0.002, true, 2));
    assert_eq!(m2.a4, 2, "floor 门：max(0.002, 2/600=0.00333…)→2px→2");
    assert_eq!(m2.a8, 2, "a4=2 不减（>2 门）");
}

#[test]
fn t4_glyph_entry_store_transcription() {
    // 生成站存储转录（FUN_6f0d9360 站 0x6f0d9424/53——静态字节面证据，无独立
    // 执行台向量；+0x28=取整宽、+0x30=同值（+0x1b8 bit0→+2）、+0x34=advance
    // f32——FONT-EV4 站钉定谳勘正旧「位 1/原宽」标签，见 e0334.md 裁决登记节）。
    let (w28, w30, w34) =
        war3::render::frameui::glyph_real_e0334b::glyph_entry_store_e0334b(7, 6.2, 0);
    assert_eq!((w28, w30, w34), (7, 7, 6.2));
    let (w28, w30, w34) =
        war3::render::frameui::glyph_real_e0334b::glyph_entry_store_e0334b(7, 6.2, 0x1);
    assert_eq!(
        (w28, w30, w34),
        (7, 9, 6.2),
        "bit0（mask 0x1）→ +0x30=+0x28+2"
    );
    // 勘正负钉：旧「位 1」mask 0x2 不再触发 +2（FONT-EV4 站 0x6f0d942a mask 0x1）。
    let (w28, w30, w34) =
        war3::render::frameui::glyph_real_e0334b::glyph_entry_store_e0334b(7, 6.2, 0x2);
    assert_eq!(
        (w28, w30, w34),
        (7, 7, 6.2),
        "mask 0x2 不触发（勘正回归钉）"
    );
}

// ─────────────────────────
// T5 C12 适配器 × 既有 F7 向量回归
// ─────────────────────────

/// 合成字形表（e0334.md 验收向量表——契约输入；px_a4=px_1b0=11、X=800、
/// Y=600、sc=1/64；kern (A,V)=−64、(V,A)=+64，miss=0）。
mod syn {
    pub const ONE: u32 = b'1' as u32;
    pub const A: u32 = b'A' as u32;
    pub const B: u32 = b'B' as u32;
    pub const C: u32 = b'C' as u32;
    pub const D: u32 = b'D' as u32;
    pub const E: u32 = b'E' as u32;
    pub const F: u32 = b'F' as u32;
    pub const V: u32 = b'V' as u32;
    pub const Z: u32 = b'Z' as u32;
    pub const C_LOW: u32 = b'c' as u32;
    pub const L: u32 = b'l' as u32;
    pub const N: u32 = b'n' as u32;
    pub const R: u32 = b'r' as u32;
    pub const BAR: u32 = b'|' as u32;
}

fn synthetic_entry(ch: u32) -> Option<(u32, f32)> {
    use syn::*;
    Some(match ch {
        0 => (6, 6.0), // 码点 0（NUL）有表项——e0334.md 向量表原值
        syn::ONE => (5, 5.0),
        A => (7, 6.2),
        B => (8, 8.25),
        C => (9, 9.0),
        D => (10, 10.5),
        E => (11, 11.0),
        F => (6, 6.0),
        V => (8, 8.0),
        Z => (9, 9.0),
        C_LOW => (4, 4.0),
        L => (3, 3.0),
        N => (6, 6.0),
        R => (5, 5.0),
        BAR => (1, 1.0),
        _ => return None,
    })
}

fn synthetic_kern(prev: u32, cur: u32) -> f32 {
    match (prev, cur) {
        (syn::A, syn::V) => -64.0,
        (syn::V, syn::A) => 64.0,
        _ => 0.0,
    }
}

#[test]
fn t5_real_glyph_adapter_f7_regression() {
    let s = std::fs::read_to_string(Path::new(SUMMARY_F7)).expect("read e0334 summary");
    // F7 行（旧摘要）：`… F7 FUN_6f0d76d0(…) … | got=[7.0, 8.0, …, 0.0]`——值
    // 机械解析；对序＝docs/evidence/e0334.md 验收向量表 F7 行（契约输入，
    // 非预期值——旧摘要 got 列不带对标签，先例＝menu_text_e0334 T5 夹具）。
    let line = s
        .lines()
        .find(|l| l.contains("F7 FUN_6f0d76d0") && l.contains("got=["))
        .expect("F7 line");
    let got_seg = line.split("got=[").nth(1).expect("got=[");
    let close = got_seg.find(']').expect("got close");
    let values: Vec<f32> = got_seg[..close]
        .split(',')
        .map(|t| t.trim().parse().expect("F7 value"))
        .collect();
    let q = b'Q' as u32;
    let one = b'1' as u32;
    let pairs: [(u32, u32); 9] = [
        (syn::A, syn::B),
        (syn::B, syn::C),
        (syn::A, syn::V),
        (syn::V, syn::A),
        (one, syn::L),
        (syn::L, one),
        (one, syn::A),
        (syn::A, q),
        (q, syn::A),
    ];
    assert_eq!(values.len(), 9, "F7 9 值（got 摘要机械分段）");
    // 适配器面：合成表/kern 经 RealGlyphTable（取整宽/advance 显式供给、kern 返
    // 字体单位原值——取负门与 ×sc 在 pair_step 内施加）→ pair_step 全 9 对。
    let table = RealGlyphTable {
        entries: &synthetic_entry,
        kern_units: &synthetic_kern,
    };
    let sc = 1.0f64 / 64.0; // e0334 合成 sc＝1/64
    for ((prev, cur), want) in pairs.iter().zip(&values) {
        let got = pair_step(&table, false, sc as f32, *prev, *cur);
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "F7 ({prev},{cur}) 经适配器位级（want={want}）"
        );
    }
}
