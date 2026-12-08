//! E-0333 增补（HUD-EV3）Q1–Q4 消费验收（HUD-W3 纯消费写码窗，2026-12-06；
//! 零 REA job、零 War3.exe 启动、零探针改动）。
//!
//! 验收来源＝两摘要（`evidence/summaries/e0333d-hud-ev3-{emu,static}.txt`，
//! LF 归一 sha256 身份钉）。预期值一律机械解析：emu §1 第 7–26 行（写站
//! V1–V5）与 §2 第 29–64 行（行集链 V1–V6）逐条；static §1（整函数钉行——
//! 本套件不重算 sha16，以摘要身份钉＋数据面字节门承载）／§3（串）／§4
//! （浮点与种子）／§5（虚表）／§6（调用站普查）／§7（ResourceBar.fdf 语料）
//! 机械解析＋Game.dll/MPQ 直读对拍。
//!
//! 档位标注（任务书口径）：Q1 写站与 Q3 行集链/布局/处理器＝执行台向量档
//! （按向量落、按向量验）；Q2 建帧契约与 Q1 ctor 面＝静态钉级；Q4 多边形＝
//! **转录级、未对拍**（变换核 `FUN_6f1abb40` 黑盒＝显式输入——本套件只以
//! 恒等变换钉装配序、自造变换钉调用序，不造变换语义预期）。Q7／Q8 零钉值
//! 不进套件（归 HUD-EV4）。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::game_hud::minimap::viewport_poly::{self as vp, CamFields};
use war3::game_hud::resources::build_contract::{self as bc};
use war3::game_hud::resources::chain::{self, BindOp};
use war3::game_hud::resources::read_chain as rc;
use war3::game_hud::resources::tooltip::{self, TooltipOp};
use war3::game_hud::resources::tooltip_frame::{self as tf, Rel, RowOp, ShownKind};
use war3::game_hud::resources::{food_cap, tooltip_keys, upkeep};
use war3::game_hud::simple_render::{self as sr, SimpleRender};

const DIR: &str = "evidence/summaries/";
const EMU: &str = "e0333d-hud-ev3-emu.txt";
const STATIC: &str = "e0333d-hud-ev3-static.txt";
/// 两摘要 LF 归一 sha256（本机实测；指纹钉＝摘要字节身份）。
const SHA_LF: [(&str, &str); 2] = [
    (
        EMU,
        "990e88da5be7cc3589e777171dfc01e20fe222378753a0f8e0c6d664448b2530",
    ),
    (
        STATIC,
        "cb76e98ff9da945f603ab4cb912ff31d22c9a56b4bb7bf7d7dccf36c5c511cfe",
    ),
];
/// Game.dll 1.27a 基线。
const GAME_DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ─────────────────────────
// 摘要装载与解析小工具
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

static SUMMARIES: std::sync::OnceLock<BTreeMap<&'static str, String>> = std::sync::OnceLock::new();

fn summary(rel: &'static str) -> &'static str {
    &SUMMARIES.get_or_init(|| {
        SHA_LF
            .iter()
            .map(|(r, _)| {
                let bytes = std::fs::read(repo_root().join(DIR).join(r))
                    .unwrap_or_else(|e| panic!("read {r}: {e}"));
                let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {r}: {e}"));
                (*r, text)
            })
            .collect()
    })[rel]
}

fn emu() -> &'static str {
    summary(EMU)
}

fn stat() -> &'static str {
    summary(STATIC)
}

/// emu 摘要 `[PASS] …` 行（锚须唯一）。
fn pass_line<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .filter(|l| l.starts_with("[PASS]") && l.contains(needle))
        .next()
        .unwrap_or_else(|| panic!("摘要行缺失：{needle}"))
}

/// 『…』 引号文本（emu 摘要直书；`\0` 尾＝NUL 字面注记，剥去）。
fn corner(line: &str, anchor: &str) -> String {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let start = rest.find('『').unwrap_or_else(|| panic!("『 in {line}"));
    let rest = &rest[start + '『'.len_utf8()..];
    let end = rest.find('』').unwrap_or_else(|| panic!("』 in {line}"));
    let body = rest[..end].to_string();
    body.strip_suffix("\\0").unwrap_or(&body).to_string()
}

/// 行尾 `=<浮点>`（宽/高行）。
fn trailing_float(line: &str, anchor: &str) -> f32 {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let eq = rest.rfind('=').unwrap_or_else(|| panic!("= in {line}"));
    rest[eq + 1..]
        .split(|c: char| {
            !c.is_ascii_digit() && c != '.' && c != '-' && c != 'e' && c != '+' && c != 'E'
        })
        .next()
        .unwrap()
        .parse()
        .unwrap_or_else(|e| panic!("float {line}: {e}"))
}

/// `（got=<浮点> exp=…）`（高行）。
fn got_float(line: &str) -> f32 {
    let rest = line.split_once("got=").expect("got=").1;
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != 'e')
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("float {line}: {e}"))
}

/// 重锚 rel 单值行（`…重锚 rel=X（…）`——无元组形）。
fn rel_only(line: &str, anchor: &str) -> tf::Rel {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let rest = rest.split_once("rel=").expect("rel=").1;
    let end = rest.find('（').unwrap_or(rest.len());
    match rest[..end].trim() {
        "渲染1" => tf::Rel::Render1,
        "渲染2" => tf::Rel::Render2,
        "图标0" => tf::Rel::Icon0,
        s => panic!("rel {s}"),
    }
}

/// 重锚元组 `(slotN, rel=X, idN, x, y, inv)`。
fn anchor_tuple(line: &str, anchor: &str) -> (usize, tf::Rel, usize, f32, f32, u32) {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let start = rest.find('(').expect("(");
    let end = rest.find(')').expect(")");
    let body = &rest[start + 1..end];
    let mut it = body.split(", ").map(|t| t.trim());
    let slot = it
        .next()
        .unwrap()
        .trim_start_matches("slot")
        .parse()
        .unwrap();
    let rel = match it.next().unwrap().trim_start_matches("rel=") {
        "渲染1" => tf::Rel::Render1,
        "渲染2" => tf::Rel::Render2,
        "图标0" => tf::Rel::Icon0,
        s => panic!("rel {s}"),
    };
    let id = it.next().unwrap().trim_start_matches("id").parse().unwrap();
    let x: f32 = it.next().unwrap().parse().unwrap();
    let y: f32 = it.next().unwrap().parse().unwrap();
    let inv: u32 = it.next().unwrap().parse().unwrap();
    (slot, rel, id, x, y, inv)
}

/// static §3 串行：`[PASS] 串 0x… = '…'`。
fn static_strings() -> Vec<(u32, String)> {
    stat()
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("[PASS] 串 0x")?;
            let (va, rest) = rest.split_once(" = '")?;
            let value = rest.split_once('\'')?.0;
            // python %r 面反斜杠已翻倍——还原字面（§3 文件串）。
            let value = value.replace("\\\\", "\\");
            Some((u32::from_str_radix(va, 16).expect("va"), value))
        })
        .collect()
}

/// static §4 内存浮点行：`[PASS] [0x…] = <f>（…）`。
fn static_mem_floats() -> Vec<(u32, f32)> {
    stat()
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("[PASS] [0x")?;
            let (va, rest) = rest.split_once("] = ")?;
            let end = rest
                .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != 'e')
                .unwrap_or(rest.len());
            let v: f32 = rest[..end].parse().ok()?;
            Some((u32::from_str_radix(va, 16).expect("va"), v))
        })
        .collect()
}

/// static §4 种子行：`[PASS] minimap 种子 [0x…] = (x, y, z)`。
fn static_seeds() -> Vec<(u32, [f32; 3])> {
    stat()
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("[PASS] minimap 种子 [0x")?;
            let (va, rest) = rest.split_once("] = (")?;
            let body = rest.split_once(')')?.0;
            let mut it = body.split(", ");
            let v = [
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
            ];
            Some((u32::from_str_radix(va, 16).expect("va"), v))
        })
        .collect()
}

/// static §7 语料片段行：`[PASS] ResourceBar.fdf 含 '…'`。
fn corpus_frags() -> Vec<String> {
    stat()
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("[PASS] ResourceBar.fdf 含 '")?;
            let value = rest.strip_suffix("'")?;
            Some(value.to_string())
        })
        .collect()
}

/// static §6 E8 普查行：`[PASS] FUN_6f… E8 恰 N`／`E8/E9 零（…）`。
fn e8_pins() -> Vec<(u32, usize)> {
    stat()
        .lines()
        .filter_map(|l| {
            // 完整 VA（FUN_6fXXXXXX——勿把 6f 并入前缀剥掉）。
            let rest = l.strip_prefix("[PASS] FUN_")?;
            let (va, rest) = rest.split_once(' ')?;
            let va = u32::from_str_radix(va, 16).ok()?;
            if rest.contains("E8/E9 零") {
                return Some((va, 0));
            }
            let n = rest.split_once("E8 恰 ")?.1;
            let end = n.find(|c: char| !c.is_ascii_digit()).unwrap_or(n.len());
            Some((va, n[..end].parse().ok()?))
        })
        .collect()
}

// ─────────────────────────
// Game.dll 直读小工具
// ─────────────────────────

fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    let Ok(data) = std::fs::read(&path) else {
        return None;
    };
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_DLL_SHA,
        "Game.dll sha256 ≠ 基线"
    );
    Some(data)
}

fn u32_at(img: &war3::pe::PeImage, va: u32) -> u32 {
    let rva = img.va_to_rva(va).unwrap_or_else(|| panic!("VA {va:#x}"));
    img.read_u32(rva).unwrap_or_else(|| panic!("read {va:#x}"))
}

fn f32_at(img: &war3::pe::PeImage, va: u32) -> f32 {
    let rva = img.va_to_rva(va).unwrap_or_else(|| panic!("VA {va:#x}"));
    f32::from_bits(img.read_u32(rva).unwrap_or_else(|| panic!("read {va:#x}")))
}

fn cstr_at(img: &war3::pe::PeImage, va: u32) -> String {
    let rva = img.va_to_rva(va).unwrap_or_else(|| panic!("VA {va:#x}"));
    let bytes = img.read(rva, 128).expect("read bytes");
    let end = bytes
        .iter()
        .position(|&b| b == 0)
        .unwrap_or_else(|| panic!("no NUL at {va:#x}"));
    String::from_utf8(bytes[..end].to_vec()).expect("utf8")
}

/// `.text` 全扫 E8/E9 rel32 → target 的站（static 探针同域：`.text` 全量）。
fn e8e9_callers(img: &war3::pe::PeImage, target: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for sec in img.sections() {
        if sec.name() != ".text" {
            continue;
        }
        let bytes = img
            .read(sec.virtual_address, sec.raw_size as usize)
            .unwrap_or_else(|| panic!("read .text"));
        let sec_va = img.image_base() + sec.virtual_address;
        for (i, w) in bytes.windows(5).enumerate() {
            if w[0] != 0xE8 && w[0] != 0xE9 {
                continue;
            }
            let site = sec_va + i as u32;
            let rel = i32::from_le_bytes([w[1], w[2], w[3], w[4]]);
            if site.wrapping_add(5).wrapping_add(rel as u32) == target {
                out.push(site);
            }
        }
    }
    out.sort_unstable();
    out
}

/// 全镜像 dword 引用（static 探针 dwordref 同域：逐节原始数据）。
fn dword_refs(img: &war3::pe::PeImage, value: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let key = value.to_le_bytes();
    for sec in img.sections() {
        let len = (sec.raw_size as usize).min(sec.virtual_size as usize);
        let Some(bytes) = img.read(sec.virtual_address, len) else {
            continue;
        };
        let sec_va = img.image_base() + sec.virtual_address;
        let mut start = 0;
        while let Some(pos) = bytes[start..].windows(4).position(|w| w == key) {
            out.push(sec_va + (start + pos) as u32);
            start += pos + 1;
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

// ═══════════════════════════
// 身份钉
// ═══════════════════════════

#[test]
fn evidence_identity() {
    for (rel, sha) in SHA_LF {
        let bytes = std::fs::read(repo_root().join(DIR).join(rel)).expect("read");
        assert_eq!(sha256_lf(&bytes), sha, "{rel} LF sha256 漂移");
    }
    // 探针转录依据复跑面：两探针 --check 由取证窗双跑同哈希背书（本套件零
    // 探针改动）；摘要尾行断言合计钉（57／197）。
    assert!(emu().contains("断言合计：57 PASS / 0 FAIL"));
    assert!(stat().contains("断言合计：197 PASS / 0 FAIL"));
}

// ═══════════════════════════
// Q1 写站（emu §1 V1–V5；执行台向量档）
// ═══════════════════════════

#[test]
fn q1_write_text_vectors() {
    // V1 适配路（cap=0x40、TextLength=0、src="1234"）。
    let l = pass_line(emu(), "V1 适配路：缓冲＝");
    assert_eq!(corner(l, "缓冲＝"), "1234", "V1 缓冲文本");
    let mut r = SimpleRender::with_buffer(0x40, 0);
    let rec = r.write_text(Some(b"1234"));
    assert_eq!(
        r.text(),
        Some(b"1234".as_slice()),
        "{}",
        corner(l, "缓冲＝")
    );
    let cap = pass_line(emu(), "V1 容量不变");
    assert!(cap.contains("+0x98=0x40"));
    assert_eq!(r.capacity, 0x40);
    assert!(pass_line(emu(), "V1 +0xa4/+0xa8 清零").contains("清零"));
    assert_eq!((r.field_a4, r.field_a8), (0, 0));
    let l = pass_line(emu(), "V1 尾调 FUN_6f0bd630(this,0) 一次");
    assert_eq!(rec.requeues, 1, "{l}");
    let l = pass_line(emu(), "V1 +0xa0 原本为空 ⇒ 无释放");
    assert_eq!(rec.releases, 0, "{l}");
    // 适配路 strcopy：max=容量+1、含 NUL 共 len+1 字节（容量不变钉）。
    assert_eq!(
        rec.strcopy,
        Some(sr::StrCopyCall {
            max: 0x41,
            copied: 5
        })
    );

    // V2 空串路（旧缓冲『ABCD』、+0xa0 旧引用）。
    pass_line(emu(), "V2 空串：旧缓冲首字节清零");
    let mut r = SimpleRender::with_buffer(0x40, 0);
    r.buffer.as_mut().unwrap()[..5].copy_from_slice(b"ABCD\0");
    let ref_handle = 0x6161_6161u32;
    r.ref_slot = Some(ref_handle);
    let rec = r.write_text(Some(b""));
    assert_eq!(r.buffer.as_ref().unwrap()[0], 0, "V2 首字节原地清零");
    let l = pass_line(emu(), "V2 +0xa0 旧引用释放一次且槽清零");
    assert_eq!(
        (rec.releases, rec.released_ref),
        (1, Some(ref_handle)),
        "{l}"
    );
    assert!(pass_line(emu(), "V2 +0xa0=0").contains("=0"));
    assert_eq!(r.ref_slot, None);
    let l = pass_line(emu(), "V2 不拷贝、仍重排队");
    assert_eq!(rec.strcopy, None, "{l}");
    assert!(!rec.interned);
    assert_eq!(rec.requeues, 1);
    let l = pass_line(emu(), "V2 +0xa4/+0xa8 清零");
    assert_eq!((r.field_a4, r.field_a8), (0, 0), "{l}");

    // V3 NULL 路。
    let mut r = SimpleRender::new();
    let rec = r.write_text(None);
    let l = pass_line(emu(), "V3 NULL：仍重排队");
    assert_eq!(rec.requeues, 1, "{l}");
    let l = pass_line(emu(), "V3 NULL：+0xa0 为空 ⇒ 无释放");
    assert_eq!(rec.releases, 0, "{l}");
    let l = pass_line(emu(), "V3 +0xa4/+0xa8 清零");
    assert_eq!((r.field_a4, r.field_a8), (0, 0), "{l}");

    // V4 TextLength 限长路（+0x94=8 ⇒ SStrCopy(buf,src,8)）。
    let l = pass_line(emu(), "V4 限长路：SStrCopy(buf,src,8)");
    // 实测 12 字节窗＝b'1234\x00\x00\x00\x00\x00\x00\x00\x00'（NUL 截断后余零）。
    let mut r = SimpleRender::with_buffer(0x40, 8);
    let src: &[u8] = b"1234\0XXXXX\0";
    // 引擎侧 src 为 NUL 终止串——strlen 面＝首 NUL 前四字节。
    let rec = r.write_text(Some(&src[..4]));
    let got = r.buffer.as_ref().unwrap();
    assert_eq!(&got[..5], b"1234\0", "{l}");
    assert!(got[5..12].iter().all(|&b| b == 0), "V4 截断后余零 {l}");
    let l = pass_line(emu(), "V4 strcopy 实参 (dst=buf, src, max=+0x94=8)");
    assert_eq!(
        rec.strcopy,
        Some(sr::StrCopyCall { max: 8, copied: 5 }),
        "{l}"
    );
    let l = pass_line(emu(), "V4 仍重排队");
    assert_eq!(rec.requeues, 1, "{l}");

    // V5 超长路（cap=4、src="12345678"）。
    let l = pass_line(emu(), "V5 超长：容量=8");
    let mut r = SimpleRender::with_buffer(4, 0);
    let rec = r.write_text(Some(b"12345678"));
    assert_eq!(r.capacity, 8, "{l}");
    let l = pass_line(emu(), "V5 超长：新缓冲=intern 拷贝『12345678\\0』");
    assert_eq!(r.text(), Some(b"12345678".as_slice()), "{l}");
    let l = pass_line(emu(), "V5 旧缓冲释放路径");
    assert!(rec.freed_old_buffer && rec.interned, "{l}");
    assert_eq!(rec.new_capacity, Some(8));
    let l = pass_line(emu(), "V5 仍重排队");
    assert_eq!(rec.requeues, 1, "{l}");
}

/// Q1 ctor 面（静态钉级；static §1 `FUN_6f0bfb10`／`FUN_6f0bf740` 行）。
#[test]
fn q1_ctor_face_static_pins() {
    let l = pass_line(
        stat(),
        "FUN_6f0bfb10 CSimpleRender ctor(vt 0x6f95ce00) 整函数钉",
    );
    assert!(l.contains("28 条 sha16=0255cb1082793992"), "{l}");
    let l = pass_line(
        stat(),
        "FUN_6f0bf740 CSimpleRender 基构(vt 0x6f95cd88) 整函数钉",
    );
    assert!(l.contains("41 条 sha16=c0c1c14f969d8bd8"), "{l}");
    let l = pass_line(
        stat(),
        "FUN_6f0c1020 文本写站(CSimpleRender.cpp:0x1b9) 整函数钉",
    );
    assert!(l.contains("64 条 sha16=7332dfa5898e5c52"), "{l}");
    // ctor 清零槽＋常置值（E-0255 增补 Q1 ctor 面）。
    assert_eq!(
        sr::CTOR_CLEARED,
        [0x84, 0x88, 0x8c, 0x94, 0x98, 0x9c, 0xa0, 0xa4, 0xa8]
    );
    let r = SimpleRender::new();
    assert_eq!((r.capacity, r.text_length), (0, 0));
    assert_eq!(r.buffer, None);
    assert_eq!(r.ref_slot, None);
    assert_eq!(r.field_ac, sr::FIELD_AC_INIT);
    assert_eq!(sr::FIELD_AC_INIT, 0xff00_0000);
    assert_eq!(r.field_c0, sr::FIELD_C0_INIT);
    assert_eq!(sr::FIELD_C0_INIT, 0x212);
    assert_eq!(r.field_80, sr::FIELD_80_INIT);
    assert_eq!(sr::FIELD_80_INIT, 1.0);
    // 配套字段写方（+0x90 比例／色字节 {A,R,G,B} 拆写＋尾调计数）。
    let mut r = SimpleRender::new();
    let old = r.set_font(0x1234, 0.01);
    assert_eq!(
        (r.scale, old),
        (0.01, None),
        "ctor 引用槽空 ⇒ 置换返回 None"
    );
    assert_eq!(r.set_colour(0xc0ff_ff40), 1);
    assert_eq!(r.colour, [0xc0, 0xff, 0xff, 0x40], "{{A,R,G,B}} 序");
    // 色写体／字体写体整函数钉（sha16 引用面）。
    let l = pass_line(stat(), "FUN_6f0bfa30 色写(ARGB 字节 +0x68..0x6b) 整函数钉");
    assert!(l.contains("15 条 sha16=f8e360a51a17e86d"), "{l}");
    let l = pass_line(stat(), "FUN_6f0c0b40 字体+比例写(+0x90 比例) 整函数钉");
    assert!(l.contains("59 条 sha16=27f4418516c824c6"), "{l}");
}

// ═══════════════════════════
// Q2 建帧契约（静态钉级）
// ═══════════════════════════

#[test]
fn q2_build_contract_static_pins() {
    // 四帧名（§3 串钉 ↔ 契约表；dword 引用恰 1＝建帧体站）。
    let strings = static_strings();
    for (i, va) in bc::TEXT_FRAME_NAME_VA.iter().enumerate() {
        let s = &strings.iter().find(|(v, _)| v == va).expect("§3 帧名行").1;
        assert_eq!(s, bc::TEXT_FRAME_NAMES[i], "帧名 {s}");
    }
    // ctor 面钉（§1 行）。
    let l = pass_line(stat(), "FUN_6f383c30 CResourceBar ctor 整函数钉");
    assert!(l.contains("62 条 sha16=bd0d01099d51dcf7"), "{l}");
    let l = pass_line(stat(), "FUN_6f383d30 CResourceCover ctor 整函数钉");
    assert!(l.contains("34 条 sha16=ecef855ae4485e9a"), "{l}");
    let l = pass_line(stat(), "FUN_6f3b4720 盖绑定三字段写 整函数钉");
    assert!(l.contains("12 条 sha16=d00d209c46935b84"), "{l}");
    let l = pass_line(stat(), "FUN_6f397b60 CResourceBar 建帧体(vt 槽9) 整函数钉");
    assert!(l.contains("285 条 sha16=f546c76b16b47a7b"), "{l}");
    // 站位引证（§2 行——槽写站逐条在案）。
    assert!(pass_line(stat(), "建帧体 [bar+0x124]=GoldText 帧")
        .contains("mov dword ptr [esi + 0x124], eax"));
    assert!(pass_line(stat(), "建帧体 [bar+0x128]=LumberText 帧").contains("[esi + 0x128], eax"));
    assert!(pass_line(stat(), "建帧体 [bar+0x130]=SupplyText 帧").contains("[esi + 0x130], eax"));
    assert!(pass_line(stat(), "建帧体 [bar+0x144]=0(FPS 布防旗清零)").contains("[esi + 0x144], 0"));
    assert!(pass_line(stat(), "建帧体 [bar+0x148]=FPS 渲染对象").contains("[esi + 0x148], eax"));
    assert!(pass_line(stat(), "建帧体 [bar+0x14c]=mem 渲染对象").contains("[esi + 0x14c], eax"));
    assert!(pass_line(stat(), "ctor [bar+0x160]=处理器(0x10B)").contains("[esi + 0x160], edi"));
    // 盖几何（§4 位型）。
    assert_eq!(bc::COVER_HEIGHT.to_bits(), bc::COVER_HEIGHT_BITS);
    assert_eq!(bc::COVER_WIDTH.to_bits(), bc::COVER_WIDTH_BITS);
    assert_eq!(bc::COVER_ANCHOR, (2, 2, 0.0, 0.0, 1));
    assert_eq!(bc::COVER_BIND_ARGS, (5, 6));
    assert_eq!(bc::COVER_INTEREST, (2, -1));
    assert_eq!(bc::COVER_ZEROED, [0x124, 0x128, 0x12c]);
    // FPS/mem 帧参数（§4 位型）。
    assert_eq!(bc::FPS_MEM_HEIGHT.to_bits(), bc::FPS_MEM_HEIGHT_BITS);
    assert_eq!(bc::FPS_ANCHOR_X.to_bits(), bc::FPS_ANCHOR_X_BITS);
    assert_eq!(bc::MEM_ANCHOR_X.to_bits(), bc::MEM_ANCHOR_X_BITS);
    assert_eq!(bc::FPS_MEM_ANCHOR_Y.to_bits(), bc::FPS_MEM_ANCHOR_Y_BITS);
    assert_eq!(bc::FPS_MEM_COLOUR, 0xc0ff_ff40);
    assert_eq!(bc::TEMPLATE_SCALE.to_bits(), bc::TEMPLATE_SCALE_BITS);
    assert_eq!(bc::TEMPLATE_TEXT_LENGTH, 8);
    // 语料帧面（§7 子串 ↔ 契约 f32 常数按值对合）。
    let frags = corpus_frags();
    let frag = |s: &str| frags.iter().any(|f| f == s);
    assert!(frag("Width 0.33828125,"));
    assert!(frag("Height 0.0218,"));
    assert!(frag("Font \"MasterFont\",0.01,"));
    assert!(frag("TextLength 8,"));
    assert_eq!(bc::FDF_FRAME_WIDTH.to_bits(), 0.33828125f32.to_bits());
    assert_eq!(bc::FDF_FRAME_HEIGHT.to_bits(), 0.0218f32.to_bits());
    // 四锚（§7 子串序＝语料声明序：Gold/Lumber/Supply/Upkeep——契约按槽序
    // 重排，逐值对合）。
    for s in [
        "Anchor TOPRIGHT, -0.26484375, -0.003125,",
        "Anchor TOPRIGHT, -0.178125, -0.003125,",
        "Anchor TOPRIGHT, -0.09140625, -0.003125,",
        "Anchor TOPRIGHT, -0.003125, -0.003125,",
    ] {
        assert!(frag(s), "§7 锚 {s}");
    }
    // 锚按位型对合（§7 面为语料源码字面十进制，非 f32 最短 repr）。
    let frag_anchor = |f: &str| -> Option<(f32, f32)> {
        let rest = f.strip_prefix("Anchor TOPRIGHT, ")?;
        let (xs, rest) = rest.split_once(", ")?;
        let ys = rest.strip_suffix(',')?;
        Some((xs.parse().ok()?, ys.parse().ok()?))
    };
    for (slot, x, y) in bc::FDF_ANCHORS {
        assert!(
            frags.iter().any(|f| matches!(
                frag_anchor(f),
                Some((fx, fy)) if fx.to_bits() == x.to_bits() && fy.to_bits() == y.to_bits()
            )),
            "锚 (0x{slot:x}) ∈ §7（位型对合）"
        );
    }
    // INHERITS 声明面（UpkeepText 单独声明）。
    assert!(frag("String \"ResourceBarUpkeepText\" {"));
    for n in [
        "ResourceBarGoldText",
        "ResourceBarLumberText",
        "ResourceBarSupplyText",
    ] {
        assert!(
            frag(&format!(
                "String \"{n}\" INHERITS \"ResourceBarTextTemplate\""
            )),
            "{n} INHERITS"
        );
    }
}

/// FPS/mem 两帧与两站接收者落点（静态钉级＋chain 落点字段面）。
#[test]
fn q2_fps_mem_station_receivers() {
    // 两站整函数钉行（56／78 条——正文概述级，逐句沿留）。
    let l = pass_line(stat(), "FUN_6f3b0bc0 FPS 文本站 整函数钉");
    assert!(l.contains("56 条 sha16=e745577b8e98758e"), "{l}");
    let l = pass_line(stat(), "FUN_6f3b18e0 mem 文本站 整函数钉");
    assert!(l.contains("78 条 sha16=34064695177e558c"), "{l}");
    // 接收者落点（K3 对合）＋概述级常数（§3 串钉／§4 位型）。
    assert_eq!(
        bc::STATION_RECEIVERS,
        [
            (bc::FPS_STATION_VA, bc::FPS_RENDER_OFF),
            (bc::MEM_STATION_VA, bc::MEM_RENDER_OFF)
        ]
    );
    assert!(pass_line(stat(), "串 0x6f994008").contains(" FPS: %-4.1f"));
    assert_eq!(bc::FPS_FMT, " FPS: %-4.1f");
    assert_eq!((bc::FPS_THROTTLE, bc::FPS_COUNT_ARG), ((0x2710, 0xfa), 7));
    // tick 布防路：BindOp 落点字段（chain 面）。
    let mut bind = chain::Bind::new();
    bind.show_fps_mem = true;
    let mut listeners = chain::ListenerTable::default();
    let mut out = Vec::new();
    chain::tick(&mut bind, &mut listeners, 0, 1, &mut out);
    assert!(
        matches!(
            out.as_slice(),
            [
                ..,
                BindOp::FpsText {
                    receiver_off: bc::FPS_RENDER_OFF
                },
                BindOp::MemText {
                    receiver_off: bc::MEM_RENDER_OFF
                }
            ]
        ),
        "FPS 前置、mem 后置，落点 0x148/0x14c"
    );
}

/// 建帧序 op 面（静态钉级——ctor/建帧体指令序抽样对钉）。
#[test]
fn q2_build_ops_sequence() {
    let ops = bc::build_ops(
        0x1000,
        &[0x11, 0x12, 0x13, 0x14],
        &[0x21, 0x22, 0x23, 0x24],
        0x31,
        0x32,
    );
    // 首＝当前广播槽 0xc，次＝四清零槽，第三＝处理器安装。
    assert_eq!(
        ops[0],
        bc::BuildOp::CtorSlot {
            slot: 0x150,
            value: chain::CTOR_SLOT
        }
    );
    assert_eq!(chain::CTOR_SLOT, 0xc);
    assert_eq!(
        ops[5],
        bc::BuildOp::HandlerInstall {
            alloc: 0x10b,
            line: 0xdf,
            ctor_va: bc::HANDLER_CTOR_VA,
            handler: 0x1000,
            slot: 0x160
        }
    );
    // 四盖：解析→盖→几何→绑定（i=0 面）。
    assert_eq!(
        ops[6],
        bc::BuildOp::TextFrameResolve {
            i: 0,
            name: "ResourceBarGoldText",
            name_va: 0x6f99_3f28,
            slot: 0x124,
            frame: 0x11
        }
    );
    assert_eq!(
        ops[7],
        bc::BuildOp::CoverCreate {
            i: 0,
            alloc: 0x130b,
            line: 0x108,
            ctor_va: bc::COVER_CTOR_VA,
            vt: bc::COVER_VT,
            slot: 0x134,
            cover: 0x21
        }
    );
    assert!(matches!(
        ops[8],
        bc::BuildOp::CoverGeometry { i: 0, height, width, anchor_slot: 2, anchor_id: 2, .. }
            if height == bc::COVER_HEIGHT && width == bc::COVER_WIDTH
    ));
    assert!(matches!(
        ops[9],
        bc::BuildOp::CoverBind {
            i: 0,
            enter: 5,
            leave: 6,
            handler: 0x1000,
            ..
        }
    ));
    // FPS 布防旗清零＋两渲染（序）。
    let flag_pos = ops
        .iter()
        .position(|op| matches!(op, bc::BuildOp::FpsMemFlagClear { slot: 0x144 }))
        .expect("布防旗清零");
    assert!(matches!(
        ops[flag_pos + 1],
        bc::BuildOp::FpsMemRender {
            mem: false,
            alloc: 0xc4b,
            slot: 0x148,
            ..
        }
    ));
    assert!(matches!(
        ops[flag_pos + 6],
        bc::BuildOp::FpsMemRender {
            mem: true,
            alloc: 0xc4b,
            slot: 0x14c,
            ..
        }
    ));
}

// ═══════════════════════════
// Q3 tooltip 帧本体（emu §2 V1–V6；执行台向量档）
// ═══════════════════════════

/// emu rig 合成帧（§2：渲染高 0.02／成本渲染高 0.01／测宽 0.15／cap 0x40）。
fn synthetic_tip() -> tf::TipFrame {
    let mut t = tf::TipFrame {
        render1: tf::RenderCell::synthetic(0.02, 0.15, 0x40),
        render2: tf::RenderCell::synthetic(0.02, 0.0, 0x40),
        render3: tf::RenderCell::synthetic(0.02, 0.0, 0x40),
        costs: std::array::from_fn(|_| tf::RenderCell::synthetic(0.01, 0.0, 0x40)),
        icons: std::array::from_fn(|_| tf::IconCell::default()),
        flag4: [4; 4],
        cost_flags: [0; 4],
        name_flag: 0,
        dirty: 0,
        base_17c: 0,
        utip_flag: 0,
        parent: 0,
        child: None,
        show_flag: 1,
        self_94: 0,
        field_84: 8,
        width: 0.0,
        height: 0.0,
        bg_present: true,
        bg: None,
        ctor_anchors: Vec::new(),
    };
    t.width = tf::CTOR_WIDTH; // 基 ctor 三连首项（tip 宽）
    t
}

#[test]
fn q3_rowset_resource_shape_v1() {
    let l_w = pass_line(emu(), "V1 宽=max(W1,0.20999999)+0.01=");
    let exp_w = trailing_float(l_w, "宽=max");
    let l_h = pass_line(emu(), "V1 高=r1+0+0+(r2+0.005)+(r3+0.005)+0.01");
    let exp_h = got_float(l_h);
    let mut tip = synthetic_tip();
    let mut ops = Vec::new();
    tip.row_set(
        Some(b"Line1"),
        Some(b"Line2"),
        Some(b"Ubertip"),
        [0, 0, 0],
        0,
        &mut ops,
    );
    // 文本与旗。
    assert_eq!(
        tip.render1.text(),
        Some(b"Line1".as_slice()),
        "{}",
        corner(pass_line(emu(), "V1 资源形 渲染1"), "渲染1")
    );
    assert_eq!(tip.render2.text(), Some(b"Line2".as_slice()));
    assert_eq!(tip.name_flag, 1, "旗+0x174=1");
    assert_eq!(tip.render3.text(), Some(b"Ubertip".as_slice()));
    assert_eq!(tip.utip_flag, 1, "旗+0x184=1");
    let l = pass_line(emu(), "V1 成本渲染零写");
    assert!(
        tip.costs.iter().all(|c| c.text() == Some(b"".as_slice())),
        "{l}"
    );
    let l = pass_line(emu(), "V1 成本旗 +0x168/+0x16c/+0x170=0");
    assert_eq!(tip.cost_flags, [0, 0, 0, 0], "{l}");
    // vt+0x78 恰一次（包装入口）。
    let l = pass_line(emu(), "V1 vt+0x78 恰一次（包装入口）");
    assert_eq!(
        ops.iter().filter(|op| matches!(op, RowOp::VtPrep)).count(),
        1,
        "{l}"
    );
    assert!(matches!(ops[0], RowOp::VtPrep), "prep 在链首");
    // 显/隐序：隐=4 对交错 8 记录；显=渲染2/渲染3。
    let hides: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            RowOp::Hide(k) => Some(*k),
            _ => None,
        })
        .collect();
    let shows: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            RowOp::Show(k) => Some(*k),
            _ => None,
        })
        .collect();
    assert_eq!(
        hides,
        vec![
            ShownKind::Icon(0),
            ShownKind::CostRender(0),
            ShownKind::Icon(1),
            ShownKind::CostRender(1),
            ShownKind::Icon(2),
            ShownKind::CostRender(2),
            ShownKind::Icon(3),
            ShownKind::CostRender(3),
        ],
        "V1 隐=4 对交错 8 记录"
    );
    assert_eq!(
        shows,
        vec![ShownKind::Render2, ShownKind::Render3],
        "V1 显=渲染2/渲染3（尾段重锚后各显一次）"
    );
    let l = pass_line(emu(), "V1 无图标纹理写（皮肤序分支未过）");
    assert!(
        !ops.iter().any(|op| matches!(op, RowOp::IconTexture(..))),
        "{l}"
    );
    // 渲染2/渲染3 重锚。
    let l = pass_line(emu(), "V1 渲染2 重锚 (slot0, rel=渲染1, id6, 0, -0.005, 1)");
    let exp = anchor_tuple(l, "重锚");
    let got = ops
        .iter()
        .find_map(|op| match op {
            RowOp::Anchor {
                target: tf::AnchorTarget::Render2,
                slot,
                rel,
                id,
                x,
                y,
                inv,
            } => Some((*slot, *rel, *id, *x, *y, *inv)),
            _ => None,
        })
        .expect("渲染2 重锚");
    assert_eq!(got, exp, "{l:?} vs {got:?}");
    let l = pass_line(emu(), "V1 渲染3 重锚 rel=渲染2");
    let rel3 = rel_only(l, "重锚");
    let got3 = ops
        .iter()
        .find_map(|op| match op {
            RowOp::Anchor {
                target: tf::AnchorTarget::Render3,
                rel,
                ..
            } => Some(*rel),
            _ => None,
        })
        .expect("渲染3 重锚");
    assert_eq!(got3, rel3, "{l}");
    // 宽高（位型对拍——机械解析的十进制值先转 f32 位型）。
    assert_eq!(
        ops.iter().find_map(|op| match op {
            RowOp::SetWidth(b) => Some(*b),
            _ => None,
        }),
        Some(exp_w.to_bits()),
        "{l_w}"
    );
    assert_eq!(
        ops.iter().find_map(|op| match op {
            RowOp::SetHeight(b) => Some(*b),
            _ => None,
        }),
        Some(exp_h.to_bits()),
        "{l_h}"
    );
    assert_eq!(tip.width, exp_w);
    assert_eq!(tip.height, exp_h);
    let l = pass_line(emu(), "V1 [tip+0x178]=1");
    assert_eq!(tip.dirty, 1, "{l}");
}

#[test]
fn q3_rowset_cost_shape_v2() {
    let l_h = pass_line(
        emu(),
        "V2 高=r1+成本行0.013375+0+(r2+0.005)+(r3+0.005)+0.01",
    );
    let exp_h = got_float(l_h);
    let mut tip = synthetic_tip();
    let mut ops = Vec::new();
    tip.row_set(
        Some(b"L1"),
        Some(b"L2"),
        Some(b"L3"),
        [100, 50, 0],
        0,
        &mut ops,
    );
    // 成本文本与旗（+1 偏移写方：k=1→costs[0]＋旗+0x168；k=2→costs[1]＋旗+0x16c）。
    let l = pass_line(emu(), "V2 成本形 渲染[+0x130]=");
    assert_eq!(
        tip.costs[0].text(),
        Some(b"100".as_slice()),
        "{}",
        corner(l, "渲染[+0x130]=")
    );
    let l = pass_line(emu(), "V2 渲染[+0x134]=");
    assert_eq!(
        tip.costs[1].text(),
        Some(b"50".as_slice()),
        "{}",
        corner(l, "渲染[+0x134]=")
    );
    let l = pass_line(emu(), "V2 渲染[+0x138] 不写、旗+0x170=0");
    assert_eq!(tip.costs[2].text(), Some(b"".as_slice()), "{l}");
    assert_eq!(tip.cost_flags[3], 0, "{l}");
    let l = pass_line(emu(), "V2 成本旗 +0x164=0、+0x168=+0x16c=1");
    assert_eq!(
        (tip.cost_flags[0], tip.cost_flags[1], tip.cost_flags[2]),
        (0, 1, 1),
        "{l}"
    );
    // 显/隐序（动态配对：跳过路径游标驻留，武装旗按序消耗对）。
    let shows: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            RowOp::Show(k) => Some(*k),
            _ => None,
        })
        .collect();
    let hides: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            RowOp::Hide(k) => Some(*k),
            _ => None,
        })
        .collect();
    assert_eq!(
        shows,
        vec![
            ShownKind::Icon(0),
            ShownKind::CostRender(0),
            ShownKind::Icon(1),
            ShownKind::CostRender(1),
            ShownKind::Render2,
            ShownKind::Render3,
        ],
        "V2 显序=pair0,pair1＋尾段显渲染2/渲染3"
    );
    assert_eq!(
        hides,
        vec![
            ShownKind::Icon(2),
            ShownKind::CostRender(2),
            ShownKind::Icon(3),
            ShownKind::CostRender(3),
        ],
        "V2 隐序=pair2,pair3（隐藏环自 shown_count=2 起）"
    );
    // 图标纹理写＝图标0/图标1（皮肤序分支，名表名）。
    let icons: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            RowOp::IconTexture(i, n) => Some((*i, *n)),
            _ => None,
        })
        .collect();
    assert_eq!(
        icons,
        vec![(0, tf::ICON_NAMES[0]), (1, tf::ICON_NAMES[1])],
        "V2 图标纹理写=图标0/图标1"
    );
    // 渲染2 重锚 rel=图标0。
    let l = pass_line(emu(), "V2 渲染2 重锚 rel=图标0");
    let rel = rel_only(l, "重锚");
    assert_eq!(rel, Rel::Icon0, "{l}");
    // 高（位型）。
    assert_eq!(
        ops.iter().find_map(|op| match op {
            RowOp::SetHeight(b) => Some(*b),
            _ => None,
        }),
        Some(exp_h.to_bits()),
        "{l_h}"
    );
    // wsprintf 两调＝两笔成本写站。
    assert_eq!(
        ops.iter()
            .filter(|op| matches!(op, RowOp::WriteCost(..)))
            .count(),
        2,
        "V2 wsprintf 两调"
    );
}

#[test]
fn q3_rowset_gates_v3_v4() {
    // V3：行1 NULL ⇒ 全链零记录。
    let mut tip = synthetic_tip();
    let mut ops = Vec::new();
    tip.row_set(None, Some(b"x"), Some(b"y"), [0, 0, 0], 0, &mut ops);
    let l = pass_line(emu(), "V3 行1 NULL ⇒ 全链零记录");
    assert!(ops.is_empty(), "{l}");
    // V4：空行2 ⇒ 不写渲染2、旗+0x174=0；渲染3 重锚 rel=渲染1。
    let mut tip = synthetic_tip();
    let mut ops = Vec::new();
    tip.row_set(Some(b"A"), Some(b""), Some(b"C"), [0, 0, 0], 0, &mut ops);
    let l = pass_line(emu(), "V4 空行2：不写渲染2、旗+0x174=0");
    assert_eq!(tip.render2.text(), Some(b"".as_slice()), "{l}");
    assert_eq!(tip.name_flag, 0, "{l}");
    let l = pass_line(emu(), "V4 渲染3 重锚 rel=渲染1");
    let rel = rel_only(l, "重锚");
    assert_eq!(rel, Rel::Render1, "{l}");
    assert!(matches!(
        ops.iter().find(|op| matches!(op, RowOp::SkipLine2)),
        Some(RowOp::SkipLine2)
    ));
}

#[test]
fn q3_coverset_v5() {
    let mut tip = synthetic_tip();
    assert!(tip.cover_set(0x6161_6262), "盖≠0 ⇒ 写入");
    assert_eq!((tip.parent, tip.dirty), (0x6161_6262, 1));
    pass_line(emu(), "V5 vt+0x74(arg≠0)：[tip+0x124]=arg、[tip+0x178]=1");
    tip.dirty = 0;
    assert!(!tip.cover_set(0), "盖=0 ⇒ 不动");
    assert_eq!((tip.parent, tip.dirty), (0x6161_6262, 0), "两字段不动");
    pass_line(emu(), "V5 vt+0x74(arg=0)：两字段不动");
}

#[test]
fn q3_handler_gates_v6() {
    // 离开形（码 6）。
    let mut tip = synthetic_tip();
    let mut env = tf::HandlerEnv {
        observer: 0,
        pref_on: true,
        tip_present: true,
        bar_hover: (1, 0x6161_6262),
    };
    let ops = tf::handle(0x4000, 6, 0, &mut env, Some(&mut tip));
    assert_eq!(ops, vec![tf::HandlerOp::LeaveHide], "V6 离开");
    assert_eq!(tip.show_flag, 0, "V6 离开：[tip+0x90]=0");
    assert_eq!(
        env.bar_hover,
        (0, 0),
        "V6 离开：[bar+0x158]=0、[bar+0x15c]=0"
    );
    assert!(pass_line(emu(), "V6 离开：vt+0x64 恰一次").contains("恰一次"));
    // 进入形（码 5）⇒ 路由构建体。
    let mut tip = synthetic_tip();
    tip.show_flag = 1;
    let mut env = tf::HandlerEnv {
        bar_hover: (0, 0),
        ..tf::HandlerEnv::default()
    };
    env.pref_on = true;
    env.tip_present = true;
    let ops = tf::handle(0x4000, 5, 0x6161_6262, &mut env, Some(&mut tip));
    assert_eq!(
        ops,
        vec![tf::HandlerOp::RouteBuild {
            bar: 0x4000,
            cover: 0x6161_6262
        }],
        "V6 进入：路由 FUN_6f3ac2c0(bar, 盖)"
    );
    // 偏好 0x2a 关 ⇒ 全静。
    let mut env = tf::HandlerEnv {
        observer: 0,
        pref_on: false,
        tip_present: true,
        bar_hover: (1, 0x6161_6262),
    };
    let mut tip = synthetic_tip();
    let ops = tf::handle(0x4000, 5, 0x6161_6262, &mut env, Some(&mut tip));
    assert!(ops.is_empty(), "V6 偏好 0x2a 关 ⇒ 全静");
    // 观察者门≠0 ⇒ 全静。
    let mut env = tf::HandlerEnv {
        observer: 1,
        pref_on: true,
        tip_present: true,
        bar_hover: (1, 0x6161_6262),
    };
    let mut tip = synthetic_tip();
    let ops = tf::handle(0x4000, 5, 0x6161_6262, &mut env, Some(&mut tip));
    assert!(ops.is_empty(), "V6 观察者门≠0 ⇒ 全静");
    // 惰取空 ⇒ 静。
    let mut env = tf::HandlerEnv {
        observer: 0,
        pref_on: true,
        tip_present: false,
        bar_hover: (1, 0x6161_6262),
    };
    let ops = tf::handle(0x4000, 5, 0x6161_6262, &mut env, None);
    assert!(ops.is_empty(), "惰取空 ⇒ 静");
    // 显/隐门（vt+0x68/0x64 形）。
    let tip = synthetic_tip();
    assert!(tip.show_gate(1), "显门：+0x90≠0∧父+0x94≠0∧自身+0x94==0");
    assert!(!tip.show_gate(0), "父 +0x94=0 ⇒ 静");
    let mut hidden = synthetic_tip();
    hidden.show_flag = 0;
    assert!(!hidden.show_gate(1), "+0x90=0 ⇒ 静");
    let mut armed = synthetic_tip();
    armed.self_94 = 1;
    assert!(armed.hide_gate(), "隐门：+0x94≠0");
    assert!(!synthetic_tip().hide_gate(), "+0x94=0 ⇒ 不隐");
}

/// 惰取＋帧本体 ctor（静态钉级）。
#[test]
fn q3_lazy_get_ctor_static_pins() {
    // 钉行（§1）。
    let l = pass_line(stat(), "FUN_6f34f8b0 tooltip 惰取(CGameUI+0x1cc) 整函数钉");
    assert!(l.contains("51 条 sha16=29f8ca3ddfbddc67"), "{l}");
    let l = pass_line(stat(), "FUN_6f384d50 CToolTipWar3 派生 ctor 整函数钉");
    assert!(l.contains("96 条 sha16=c4f9ad56cdff9243"), "{l}");
    let l = pass_line(stat(), "FUN_6f384770 CToolTip 基 ctor 整函数钉");
    assert!(l.contains("341 条 sha16=ac74fafdaf55a093"), "{l}");
    // 惰取缺席路：alloc 0x188B→ctor→存槽→锚（slot8、y=0.1625）。
    let mut ui = tf::CGameUIFace::default();
    let (tip, ops) = tf::lazy_get(&mut ui, 0x1234, 1).expect("缺席路");
    assert_eq!(ui.tip_slot, Some(1), "[CGameUI+0x1cc]=tip");
    assert!(ops.contains(&"alloc_0x188B_line_0x18f6"));
    assert!(ops.iter().any(|o| o.contains("anchor_slot8")));
    let a = tip
        .ctor_anchors
        .iter()
        .find(|a| a.target == "tip")
        .expect("惰取锚");
    assert_eq!(
        (a.slot, a.id, a.y_bits, a.inv),
        (8, 8, tf::LAZY_ANCHOR_Y.to_bits(), 1)
    );
    assert_eq!(tf::LAZY_ANCHOR_Y.to_bits(), 0x3e26_6666);
    assert_eq!(tf::LAZY_ANCHOR, (8, 8, 0.0, 1));
    // 惰取命中路：零 ctor。
    let again = tf::lazy_get(&mut ui, 0x1234, 1);
    assert!(again.is_none(), "命中路＝引擎返既存帧（零 ctor）");
    // 帧本体 ctor 面（静态钉级）。
    let (tip, ops) = tf::TipFrame::construct(0x1234, 1);
    assert_eq!(tip.parent, 0x1234, "[tip+0x124]=parent");
    assert_eq!(tip.flag4, [4; 4], "旗 +0x154+4i=4");
    assert_eq!(tip.cost_flags, [0; 4], "旗 +0x164+4i=0");
    assert_eq!(tip.base_17c, 0, "基 ctor 置 1、派生 ctor 清 0");
    assert_eq!(tip.show_flag, 0, "[+0x90]=0");
    assert_eq!(tip.field_84, 8, "[+0x84]=8");
    assert!(tip.bg_present, "[tip+0xcc]=背景 0x34B");
    assert_eq!(
        tip.render1.render.colour,
        [0xff, 0xff, 0xff, 0xff],
        "渲染1 白"
    );
    assert_eq!(
        tip.render2.render.colour,
        [0xff, 0x91, 0x90, 0x90],
        "渲染2 灰 0xff919090"
    );
    assert_eq!(
        tip.render3.render.colour,
        [0xff, 0xff, 0xff, 0xff],
        "渲染3 白"
    );
    assert!(
        tip.costs
            .iter()
            .all(|c| c.render.colour == [0xff, 0xfe, 0xd3, 0x12]),
        "成本渲染金 0xfffed312"
    );
    assert_eq!(
        tip.render3.text(),
        Some(b" ".as_slice()),
        "渲染3 初值 \" \""
    );
    assert_eq!(
        (tip.width, tip.render2.width, tip.render3.width),
        (tf::CTOR_WIDTH, tf::CTOR_WIDTH, tf::CTOR_WIDTH),
        "宽 0.21 三连"
    );
    assert!(tip.child.is_some(), "flag 参≠0 ⇒ 子对象 0x160B 在场");
    assert!(ops.contains(&"vt+0x64_hide"), "ctor 尾 vt+0x64 隐");
    assert!(ops.contains(&"render3_init_space"));
    assert!(ops.contains(&"width_0.21_x3"));
    // 图标皮肤序 ctor −1＋名表（§3 串钉）。
    assert!(
        tip.icons.iter().all(|ic| ic.skin_seq == -1),
        "[icon+0x14]=−1"
    );
    let strings = static_strings();
    for (i, va) in tf::ICON_NAME_VA.iter().enumerate() {
        let s = strings
            .iter()
            .find(|(v, _)| v == va)
            .expect("§3 图标名行")
            .1
            .clone();
        assert_eq!(s, tf::ICON_NAMES[i], "名表 {s}");
    }
    // flag 参=0 ⇒ 无子对象。
    let (tip0, ops0) = tf::TipFrame::construct(0x1234, 0);
    assert!(tip0.child.is_none());
    assert!(!ops0.contains(&"vt+0x64_hide"));
    // 处理器钉行。
    let l = pass_line(
        stat(),
        "FUN_6f3a7400 处理器派发(进入→构建/离开→隐藏) 整函数钉",
    );
    assert!(l.contains("37 条 sha16=465bb6fea21ef446"), "{l}");
}

/// 构建体行集回放（HUD-W2 衔接）：build 产出经 replay_build 进帧。
#[test]
fn q3_replay_build_into_frame() {
    // 金盖支构建（HUD-W2 env 形；语料域两键）。
    let dom = domain(&[
        ("COLON_GOLD".to_string(), "Gold".to_string()),
        (
            "RESOURCE_UBERTIP_GOLD".to_string(),
            "Gather to mine gold.".to_string(),
        ),
    ]);
    let empty = domain(&[]);
    let mut table = upkeep::TableCache::default();
    let mut food = food_cap::Cache::default();
    let cells = [(rc::PS_GOLD, 5000)];
    let local =
        move |idx: i32| -> Option<i32> { cells.iter().find(|(i, _)| *i == idx).map(|(_, v)| *v) };
    let mut env = tooltip::TooltipEnv {
        table: &mut table,
        row_selector: 0,
        sources: upkeep::Sources::EMPTY,
        food: &mut food,
        food_source: food_cap::Source::Absent,
        l10n: tooltip_keys::L10n { a: &dom, b: &empty },
        local_record: Some(&local),
        observed: None,
        observer_name: "",
        name_size: 0,
        ceiling: 0,
        tax_gold: [0.0; 10],
        tax_lumber: [0.0; 10],
        tax_mult: 1.0,
        tip_frame: Some(0x1234),
    };
    let mut log = Vec::new();
    let mut ops = Vec::new();
    let covers = [0x21, 0x22, 0x23, 0x24];
    let ret = tooltip::build(0x4000, &covers, 0x21, &mut env, &mut log, &mut ops);
    assert_eq!(ret, 0);
    assert!(matches!(
        ops.as_slice(),
        [
            TooltipOp::VtEnter(..),
            TooltipOp::LineSet(..),
            TooltipOp::TipShow(..),
            TooltipOp::VtTail(..),
            TooltipOp::HoverArm(..)
        ]
    ));
    // 回放进帧（行1=Gold 行、行3=UBERTIP；成本全零）。
    let mut tip = synthetic_tip();
    let mut bar_hover = (0i32, 0u32);
    let rows = tf::replay_build(&ops, &mut tip, &mut bar_hover);
    // 尾段 op 落帧。
    assert_eq!(tip.parent, 0x21, "vt+0x74(盖)");
    assert_eq!(tip.dirty, 1);
    assert_eq!(tip.show_flag, 1, "[tip+0x90]=1");
    assert_eq!(bar_hover, (1, 0x21), "[bar+0x158]=1、[bar+0x15c]=盖");
    // 行集面：渲染1=行1、行2 空（SkipLine2）、渲染3=行3＋旗。
    assert!(
        tip.render1.text().map(|t| !t.is_empty()).unwrap_or(false),
        "渲染1=行1"
    );
    assert!(matches!(
        rows.iter().find(|op| matches!(op, RowOp::SkipLine2)),
        Some(RowOp::SkipLine2)
    ));
    assert_eq!(tip.utip_flag, 1, "行3 非空 ⇒ 旗+0x184=1");
    assert_eq!(tip.cost_flags, [0, 0, 0, 0], "构建尾成本全零");
    // 显序＝渲染2/渲染3（shown=0；资源形）。
    let shows: Vec<_> = rows
        .iter()
        .filter_map(|op| match op {
            RowOp::Show(k) => Some(*k),
            _ => None,
        })
        .collect();
    assert_eq!(shows, vec![ShownKind::Render2, ShownKind::Render3]);
}

/// 语料域合成（battle_hud_e0333b 同型——StringList 装载）。
fn domain(pairs: &[(String, String)]) -> war3::fdf::tree::StringDomain {
    let body: String = pairs
        .iter()
        .map(|(k, v)| format!("    {k} \"{v}\",\n"))
        .collect();
    let fdf = format!("StringList {{\n{body}}}\n");
    let doc = war3::fdf::parse(&fdf).expect("FDF 解析");
    war3::fdf::tree::StringDomain::from_documents(std::iter::once(&doc)).expect("域构建")
}

// ═══════════════════════════
// Q4 小地图视口地面多边形（转录级、未对拍）
// ═══════════════════════════

#[test]
fn q4_viewport_poly_transcribed() {
    // 钉行（§2 六站）。
    assert!(
        pass_line(stat(), "多边形 门读 [cam+0x3c]").contains("movss xmm0, dword ptr [edi + 0x3c]")
    );
    assert!(pass_line(stat(), "多边形 门阈 2^-23").contains("[0x6f95a884]"));
    assert!(pass_line(stat(), "多边形 t1=b/(a+1.0)").contains("divss xmm2, xmm0"));
    assert!(pass_line(stat(), "多边形 t2=b/(a-1.0)").contains("divss xmm4, xmm1"));
    assert!(pass_line(stat(), "多边形 符号翻转").contains("xorps xmm2, xmm3"));
    assert!(
        pass_line(stat(), "多边形 v7 存 [out+0x54]").contains("movq qword ptr [esi + 0x54], xmm2")
    );
    // 门常数（§4）。
    assert_eq!(vp::GATE_EPS.to_bits(), vp::GATE_EPS_BITS);
    assert_eq!(vp::GATE_EPS_BITS, 0x3480_0000);
    assert_eq!(vp::NEAR_SEED_VA.len(), 7);
    // 种子表（§4 七行逐值）。
    for (va, s) in static_seeds() {
        let i = vp::NEAR_SEED_VA
            .iter()
            .position(|v| *v == va)
            .unwrap_or_else(|| panic!("种子 VA 0x{va:x} ∈ 表"));
        assert_eq!(vp::NEAR_SEEDS[i], s, "种子 0x{va:x}");
    }
    // 门算术。
    let near = CamFields {
        ref_height: 1.0,
        a: 0.0,
        b: 0.0,
    };
    assert!(vp::near_gate(&near), "|1.0−1.0|<2^-23");
    assert!(!vp::near_gate(&CamFields {
        ref_height: 1.001,
        a: 0.0,
        b: 0.0
    }));
    assert!(
        !vp::near_gate(&CamFields {
            ref_height: 1.0 + vp::GATE_EPS,
            a: 0.0,
            b: 0.0
        }),
        "恰等阈值 ⇒ 非近路（严格小于）"
    );
    // 近路装配（恒等变换钉序；v6=v5 复写＋种子 G→v7）。
    let mut calls: Vec<[f32; 3]> = Vec::new();
    let mut id = |s: &[f32; 3]| -> [f32; 3] {
        calls.push(*s);
        *s
    };
    let v = vp::viewport_ground_polygon(&near, &mut id);
    assert_eq!(calls.len(), 7, "近路七次变换");
    assert_eq!(&calls[..6], &vp::NEAR_SEEDS[..6], "v0..v5＝种子 A..F");
    assert_eq!(calls[6], vp::NEAR_SEEDS[6], "v7＝种子 G 再变换");
    assert_eq!(v[6], v[5], "v6＝v5 复写");
    assert_eq!(&v[..6], &vp::NEAR_SEEDS[..6], "恒等变换＝种子原值");
    // 远路 t1/t2（f32 逐步；xorps 符号翻转位面）。
    let cam = CamFields {
        ref_height: 2.0,
        a: 0.5,
        b: 3.0,
    };
    let t1 = vp::t1(&cam);
    let t2 = vp::t2(&cam);
    assert_eq!(
        t1.to_bits(),
        // 期望式＝正除结果的位型 xor 符号位（xorps 翻转；t1 本体应为 −2.0）。
        (3.0f32 / (0.5f32 + 1.0)).to_bits() ^ 0x8000_0000,
        "t1=−b/(a+1.0)"
    );
    assert_eq!(
        t2.to_bits(),
        (3.0f32 / (0.5f32 - 1.0)).to_bits() ^ 0x8000_0000,
        "t2=−b/(a−1.0)"
    );
    // 远路装配（恒等变换钉序；前四 z=+t1、后四 z=−t2）。
    let mut calls: Vec<[f32; 3]> = Vec::new();
    let mut id = |s: &[f32; 3]| -> [f32; 3] {
        calls.push(*s);
        *s
    };
    let v = vp::viewport_ground_polygon(&cam, &mut id);
    assert_eq!(calls.len(), 8, "远路八次变换");
    let seeds = vp::far_seeds(&cam);
    assert_eq!(calls, seeds);
    assert_eq!(&v[..4], &seeds[..4]);
    assert_eq!(v[4][2], seeds[4][2]);
    assert_eq!(v[7], seeds[7]);
    // 自造变换钉调用序（转录级：只验序不验变换语义）。
    let mut order: Vec<usize> = Vec::new();
    let mut scale = |s: &[f32; 3]| -> [f32; 3] {
        order.push(s[0].to_bits() as usize);
        [s[0] * 2.0, s[1] * 2.0, s[2] * 2.0]
    };
    let v = vp::viewport_ground_polygon(&cam, &mut scale);
    assert_eq!(order.len(), 8);
    assert_eq!(
        v[0],
        [seeds[0][0] * 2.0, seeds[0][1] * 2.0, seeds[0][2] * 2.0]
    );
    // 门读数槽位（CamFields 三槽＝cam+0x28/0x38/0x3c）。
    assert_eq!(
        (vp::CAM_A_OFF, vp::CAM_B_OFF, vp::CAM_REF_HEIGHT_OFF),
        (0x28, 0x38, 0x3c)
    );
    assert_eq!(vp::VERTEX_STRIDE, 12);
    assert_eq!(vp::POLY_VA, 0x6f0d_2370);
    assert_eq!(vp::XFMLY_VA, 0x6f1a_bb40);
}

// ═══════════════════════════
// Game.dll 数据面字节门（static §3/§4/§5/§6 机械解析）
// ═══════════════════════════

#[test]
fn game_dll_byte_gates() {
    let Some(data) = game_dll() else {
        panic!("Game.dll 缺席（testdata 基线）");
    };
    let img = war3::pe::PeImage::parse(&data).expect("PE 解析");
    // §3 串钉逐字节。
    for (va, s) in static_strings() {
        assert_eq!(cstr_at(&img, va), s, "串 0x{va:x}");
    }
    // §4 内存浮点逐值（含成本行高/最小宽/门阈/参考高）。
    for (va, v) in static_mem_floats() {
        let got = f32_at(&img, va);
        assert_eq!(got.to_bits(), v.to_bits(), "[0x{va:x}]={v}");
    }
    // §4 种子表逐值。
    for (va, s) in static_seeds() {
        let base = img.va_to_rva(va).expect("seed rva");
        for (k, comp) in s.iter().enumerate() {
            let got = f32::from_bits(u32_at(&img, va + (k as u32) * 4));
            let _ = base;
            assert_eq!(got.to_bits(), comp.to_bits(), "种子 0x{va:x}[{k}]");
        }
    }
    // 符号掩码 −0.0×4。
    for k in 0..4u32 {
        assert_eq!(
            u32_at(&img, vp::SIGN_MASK_VA + k * 4),
            0x8000_0000,
            "掩码[{k}]"
        );
    }
    // §5 虚表钉（COL＋五槽＋基覆写＋槽9）。
    assert_eq!(u32_at(&img, tf::VT - 4), tf::COL, "派生 COL");
    assert_eq!(u32_at(&img, tf::BASE_VT - 4), tf::BASE_COL, "基 COL");
    assert_eq!(u32_at(&img, tf::VT + tf::VT_HIDE_OFF as u32), tf::HIDE_VA);
    assert_eq!(u32_at(&img, tf::VT + tf::VT_SHOW_OFF as u32), tf::SHOW_VA);
    assert_eq!(
        u32_at(&img, tf::VT + tf::VT_LAYOUT_OFF as u32),
        tf::LAYOUT_VA
    );
    assert_eq!(
        u32_at(&img, tf::VT + tf::VT_COVER_SET_OFF as u32),
        tf::COVER_SET_VA
    );
    assert_eq!(u32_at(&img, tf::VT + tf::VT_PREP_OFF as u32), tf::PREP_VA);
    assert_eq!(
        u32_at(&img, tf::BASE_VT + tf::VT_LAYOUT_OFF as u32),
        tf::BASE_VT_LAYOUT_VA
    );
    assert_eq!(
        u32_at(&img, bc::BASE_VT + 9 * 4),
        0x6f39_7b60,
        "CResourceBar vt 槽9"
    );
    assert_ne!(u32_at(&img, sr::VT), 0, "CSimpleRender vt 非空");
    // §6 E8/E9 普查（探针同域 .text 全扫）。
    let pins = e8_pins();
    assert!(!pins.is_empty(), "§6 普查行解析");
    for (va, n) in pins {
        assert_eq!(e8e9_callers(&img, va).len(), n, "FUN_{va:x} E8/E9 恰 {n}");
    }
    // 帧名串 dword 引用恰 1（建帧体站）。
    for va in bc::TEXT_FRAME_NAME_VA {
        assert_eq!(dword_refs(&img, va).len(), 1, "帧名 0x{va:x} dword 引用");
    }
}

// ═══════════════════════════
// ResourceBar.fdf 语料直读（War3Patch 生效档；sha16 钉）
// ═══════════════════════════

#[test]
fn corpus_resource_bar_fdf() {
    let path = Path::new(INSTALL).join("War3Patch.mpq");
    let Ok(mut archive) = war3::mpq::Archive::open(&path) else {
        panic!("War3Patch.mpq 开档失败");
    };
    let crypt = war3::mpq::CryptTable::new();
    let fdf = archive
        .read_file(&crypt, bc::FDF_PATH.as_bytes())
        .expect("ResourceBar.fdf 抽取");
    // sha16 钉（static §7：88a62703a9a8a023、1584B）。
    let sha = hex(&common::sha256(&fdf));
    assert!(sha.starts_with(bc::FDF_SHA16), "sha16 {sha}");
    assert_eq!(fdf.len(), 1584);
    let text = String::from_utf8(fdf.clone()).expect("utf8");
    // 锚↔帧映射（语料档声明序逐帧对位——契约 FDF_ANCHORS 的映射源）。
    for (slot, x, y) in bc::FDF_ANCHORS {
        let name_i = bc::TEXT_FRAME_SLOTS
            .iter()
            .position(|s| *s == slot)
            .expect("槽 ∈ 四帧");
        let name = bc::TEXT_FRAME_NAMES[name_i];
        let block = text
            .split_once(&format!("String \"{name}\""))
            .unwrap_or_else(|| panic!("声明 {name}"))
            .1;
        let block_end = block.find('}').unwrap_or(block.len());
        let block = &block[..block_end];
        // 锚按位型对合（语料源码字面十进制，非 f32 最短 repr）。
        let line = block
            .lines()
            .find(|l| l.trim_start().starts_with("Anchor TOPRIGHT,"))
            .unwrap_or_else(|| panic!("{name} 锚行"));
        let rest = line
            .trim_start()
            .strip_prefix("Anchor TOPRIGHT, ")
            .expect("锚形");
        let (xs, rest) = rest.split_once(", ").expect("锚 x, y");
        let ys = rest.trim_end_matches(',').trim();
        let fx: f32 = xs.trim().parse().expect("锚 x 数值");
        let fy: f32 = ys.parse().expect("锚 y 数值");
        assert_eq!(fx.to_bits(), x.to_bits(), "{name} 锚 x（槽 0x{slot:x}）");
        assert_eq!(fy.to_bits(), y.to_bits(), "{name} 锚 y");
    }
    // 模板与两字号（语料承载面——非 §7 子串钉，sha 档钉定）。
    assert!(text.contains("Font \"MasterFont\",0.01,"));
    assert!(text.contains("TextLength 8,"));
    assert!(text.contains("FontJustificationH JUSTIFYRIGHT,"));
    assert!(text.contains("FontJustificationH JUSTIFYCENTER,"));
    assert!(text.contains("Width 0.07578125,"));
    assert_eq!(bc::FDF_UPKEEP_WIDTH.to_bits(), 0.07578125f32.to_bits());
    assert_eq!(bc::TEMPLATE_HEIGHT.to_bits(), 0.01640625f32.to_bits());
}
