//! 解析底座：两摘要／详情档增补句／探针源的机械解析，与 `Game.dll` 字节门底座。
//!
//! 字节门口径同静态探针（`probe_e0264b_static.py` 借 `probe_e0333_hudres_static.Bin`）：全镜像 dword
//! 扫描＝各节原始数据 `min(vsize, rsize)` 内逐字节偏移；函数入口候选＝E8 目标＋非 `.text` 节内指向
//! `.text` 的 dword（取 16 对齐者）∪ `cc cc` 之后的 16 对齐址；RTTI 名＝`[vt-4]`→COL→`[COL+12]+8`。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use war3::pe::PeImage;

pub const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
pub const EMU: &str = "evidence/summaries/e0264b-emu.txt";
pub const STATIC: &str = "evidence/summaries/e0264b-static.txt";
pub const DETAIL: &str = "docs/evidence/e0264.md";
pub const PROBE_EMU: &str = "evidence/parsers/probe_e0264b_emu.py";
pub const PROBE_STATIC: &str = "evidence/parsers/probe_e0264b_static.py";
/// 两摘要 sha256（LF 归一；＝UPRES-EV 任务记录登记值）——装载即核。
pub const EMU_SHA256: &str = "2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27";
pub const STATIC_SHA256: &str = "b0464bdc136ecf5725a40bf44791f03da7ca24cebc0ed14654df76474d33a92d";
/// `Game.dll` 基线（e0264.md 目标行；两摘要首行自检同值）。
pub const GAME_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// sha256（CR 剥除后——摘要／文档按 LF 归一）。
pub fn sha256_lf(bytes: &[u8]) -> String {
    let mut lf: Vec<u8> = Vec::with_capacity(bytes.len());
    lf.extend(bytes.iter().copied().filter(|&b| b != b'\r'));
    hex(&crate::common::sha256(&lf))
}

// ─────────────────────────
// 文本装载
// ─────────────────────────

static TEXTS: OnceLock<BTreeMap<&'static str, String>> = OnceLock::new();

fn load(rel: &'static str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let pin = match rel {
        EMU => Some(EMU_SHA256),
        STATIC => Some(STATIC_SHA256),
        _ => None,
    };
    if let Some(pin) = pin {
        assert_eq!(
            sha256_lf(&bytes),
            pin,
            "{rel} sha256 ≠ UPRES-EV 任务记录登记值"
        );
    }
    let t = String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"));
    t.replace('\r', "")
}

fn text(rel: &'static str) -> &'static str {
    &TEXTS.get_or_init(|| {
        [EMU, STATIC, DETAIL, PROBE_EMU, PROBE_STATIC]
            .into_iter()
            .map(|r| (r, load(r)))
            .collect()
    })[rel]
}

pub fn emu() -> &'static str {
    text(EMU)
}

pub fn statik() -> &'static str {
    text(STATIC)
}

pub fn detail() -> &'static str {
    text(DETAIL)
}

pub fn probe_emu_src() -> &'static str {
    text(PROBE_EMU)
}

pub fn probe_static_src() -> &'static str {
    text(PROBE_STATIC)
}

// ─────────────────────────
// 行与记号
// ─────────────────────────

fn unique_line<'a>(t: &'a str, what: &str, pred: impl Fn(&str) -> bool) -> &'a str {
    let mut lines = t.lines().filter(|l| pred(l));
    let first = lines.next().unwrap_or_else(|| panic!("缺{what}行"));
    assert!(lines.next().is_none(), "{what}行不唯一：{first}");
    first
}

/// 唯一含 `needle` 的行。
pub fn line_with<'a>(t: &'a str, needle: &str) -> &'a str {
    unique_line(t, &format!("含 `{needle}` 的"), |l| l.contains(needle))
}

/// 含 `needle` 的全部行（探针源里可重复出现的文本）。
pub fn lines_with<'a>(t: &'a str, needle: &str) -> Vec<&'a str> {
    t.lines().filter(|l| l.contains(needle)).collect()
}

/// 详情档里以 `prefix` 起首的唯一行。
pub fn detail_line(prefix: &str) -> &str {
    unique_line(detail(), &format!("详情档起首 `{prefix}` 的"), |l| {
        l.starts_with(prefix)
    })
}

/// 执行台摘要里以 `[PASS] <tag>` 起首的唯一行。
pub fn emu_pass<'a>(tag: &str) -> &'a str {
    let head = format!("[PASS] {tag}");
    unique_line(emu(), &format!("`{head}` 起首的"), move |l| {
        l.starts_with(&head)
    })
}

/// 静态摘要里以 `PASS <tag>` 起首的唯一行。
pub fn sta_pass<'a>(tag: &str) -> &'a str {
    let head = format!("PASS {tag}");
    unique_line(statik(), &format!("`{head}` 起首的"), move |l| {
        l.starts_with(&head)
    })
}

/// `marker` 之后首个 `0x…` 记号的值。`marker` 自身以 `0x` 结尾时（如 `[node+0x`、`slot≥0x`）取
/// 紧随其后的数字，否则取其后文第一个 `0x` 记号。
pub fn hex_after(s: &str, marker: &str) -> u32 {
    let at = s
        .find(marker)
        .unwrap_or_else(|| panic!("缺标记 `{marker}`：{s}"));
    let from = at + marker.len() - if marker.ends_with("0x") { 2 } else { 0 };
    let q = s[from..]
        .find("0x")
        .unwrap_or_else(|| panic!("`{marker}` 之后无 0x 记号：{}", &s[from..]));
    hex_at(&s[from + q..])
}

/// `marker` 各次出现之后的首个 `0x…` 记号值（出现序；`hex_after` 同取法）。
pub fn all_hex_after(s: &str, marker: &str) -> Vec<u32> {
    let back = if marker.ends_with("0x") { 2 } else { 0 };
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(p) = rest.find(marker) {
        let from = p + marker.len() - back;
        let Some(q) = rest[from..].find("0x") else {
            break;
        };
        let at = from + q;
        out.push(hex_at(&rest[at..]));
        rest = &rest[at + 2 + digits_len(&rest[at + 2..])..];
    }
    out
}

fn hex_at(s: &str) -> u32 {
    let digits = digits_len(&s[2..]);
    assert!(digits > 0, "0x 记号无数字：{s}");
    u32::from_str_radix(&s[2..2 + digits], 16).unwrap_or_else(|e| panic!("0x 记号越界：{e}"))
}

fn digits_len(s: &str) -> usize {
    s.chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .map(char::len_utf8)
        .sum()
}

/// `marker` 之后首个十进制（可带负号）整数的值。
pub fn dec_after(s: &str, marker: &str) -> i64 {
    let at = s
        .find(marker)
        .unwrap_or_else(|| panic!("缺标记 `{marker}`：{s}"));
    let rest = s[at + marker.len()..].trim_start();
    let tok: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    assert!(!tok.is_empty(), "`{marker}` 之后无整数：{rest}");
    tok.parse()
        .unwrap_or_else(|e| panic!("`{marker}` 之后 `{tok}` 非整数：{e}"))
}

/// 整数记号（`0x` 十六进制／十进制／负号）。
pub fn parse_int(tok: &str) -> i64 {
    let (neg, body) = match tok.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, tok),
    };
    let mag = match body.strip_prefix("0x") {
        Some(h) => {
            i64::from_str_radix(h, 16).unwrap_or_else(|e| panic!("十六进制 `{tok}` 非法：{e}"))
        }
        None => body
            .parse::<i64>()
            .unwrap_or_else(|e| panic!("十进制 `{tok}` 非法：{e}")),
    };
    if neg {
        -mag
    } else {
        mag
    }
}

/// 调用记号（出现序）：`vt+0xHH` 与 `FUN_xxxxxxxx`。`FUN_` 后六位十六进制＝详情档的 `6f` 前缀省略形
/// （`FUN_701fb0`＝`0x6f701fb0`），八位＝完整形。
pub fn call_tokens(s: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let (name, width) = if rest.starts_with("vt+0x") {
            ("vt+0x", 5)
        } else if rest.starts_with("FUN_") {
            ("FUN_", 4)
        } else {
            i += rest.chars().next().unwrap().len_utf8();
            continue;
        };
        let digits: String = rest[width..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        if name == "FUN_" {
            assert!(
                digits.len() == 6 || digits.len() == 8,
                "记号位数异常：{name}{digits}"
            );
        }
        assert!(!digits.is_empty(), "记号无数字：{name}");
        let v = u32::from_str_radix(&digits, 16).unwrap();
        out.push((
            format!("{name}{digits}"),
            if name == "vt+0x" || digits.len() == 8 {
                v
            } else {
                0x6f00_0000 | v
            },
        ));
        i += width + digits.len();
    }
    out
}

/// `FUN_…` 记号的地址序列（出现序）。
pub fn fn_addrs(s: &str) -> Vec<u32> {
    call_tokens(s)
        .into_iter()
        .filter(|(n, _)| n.starts_with("FUN_"))
        .map(|(_, v)| v)
        .collect()
}

/// 记号序列里各地址的首次出现序（去重、保序）。
pub fn unique_in_order(addrs: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for &a in addrs {
        if !out.contains(&a) {
            out.push(a);
        }
    }
    out
}

// ─────────────────────────
// 探针源解析
// ─────────────────────────

/// 探针 `sec_<name>` 函数体源文本（`def sec_<name>(` 至下一 `def `）。
pub fn probe_section<'a>(src: &'a str, name: &str) -> &'a str {
    let head = format!("def sec_{name}(");
    let start = src.find(&head).unwrap_or_else(|| panic!("探针缺 `{head}`"));
    let end = src[start + head.len()..]
        .find("\ndef ")
        .map(|p| start + head.len() + p)
        .unwrap_or(src.len());
    &src[start..end]
}

/// 探针源里 `<name> = [` 列表字面量内的全部 `( … )` 元组（字段按 `,` 切分、去空白、去引号）。
pub fn tuple_table(body: &str, name: &str) -> Vec<Vec<String>> {
    let head = format!("{name} = [");
    let cs = body
        .find(&head)
        .unwrap_or_else(|| panic!("探针缺 `{head}`"));
    let ce = cs + body[cs..].find("]\n").expect("列表字面量未闭合");
    let mut out = Vec::new();
    let mut rest = &body[cs + head.len()..ce];
    while let Some(p) = rest.find('(') {
        let q = p + rest[p..].find(')').expect("元组未闭合");
        let inner = &rest[p + 1..q];
        if !inner.contains('(') {
            out.push(
                inner
                    .split(',')
                    .map(|f| f.trim().trim_matches('"').to_string())
                    .filter(|f| !f.is_empty())
                    .collect(),
            );
        }
        rest = &rest[q + 1..];
    }
    out
}

/// 静态探针 `STRS` 表（串 VA → 字面），源序。
pub fn probe_strs() -> &'static [(u32, String)] {
    static TABLE: OnceLock<Vec<(u32, String)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let src = probe_static_src();
        let start = src.find("STRS = {").expect("探针缺 STRS");
        let end = start + src[start..].find("\n}").expect("STRS 未闭合");
        let body = &src[start..end];
        let mut out = Vec::new();
        let mut i = 0;
        while let Some(p) = body[i..].find("0x") {
            let at = i + p;
            if let Ok(va) = u32::from_str_radix(&body[at + 2..at + 10], 16) {
                if let Some(t) = body[at + 10..].strip_prefix(": \"") {
                    let q = t.find('"').expect("串字面未闭合");
                    out.push((va, t[..q].to_string()));
                }
            }
            i = at + 2;
        }
        out
    })
}

/// 探针 `STRS` 表里 `key` 的 VA。
pub fn str_va(key: &str) -> u32 {
    probe_strs()
        .iter()
        .find(|(_, s)| s == key)
        .map(|(v, _)| *v)
        .unwrap_or_else(|| panic!("探针 STRS 无 `{key}`"))
}

/// `rig.add_func_hook(0xVA, mk("name", argc, ret))` 注册行 → `(VA, name, argc, ret)`（探针源序）。
pub fn mk_table(src: &str) -> Vec<(u32, String, usize, u32)> {
    let mut out = Vec::new();
    for l in lines_with(src, "mk(\"") {
        let Some(t) = l.trim_start().strip_prefix("rig.add_func_hook(0x") else {
            continue;
        };
        let (va, tail) = t.split_once(", mk(").expect("mk 行形异常");
        let args = tail.split(')').next().unwrap();
        let mut it = args.split(", ");
        let name = it.next().unwrap().trim_matches('"').to_string();
        let argc: usize = it.next().unwrap().parse().unwrap();
        let ret = parse_int(it.next().unwrap()) as u32;
        out.push((
            u32::from_str_radix(va, 16).expect("钩子地址非十六进制"),
            name,
            argc,
            ret,
        ));
    }
    out
}

// ─────────────────────────
// Game.dll 字节门底座
// ─────────────────────────

static GAME: OnceLock<Option<Vec<u8>>> = OnceLock::new();

/// 语料 `Game.dll`（缺席＝`None`＝skip-with-reason；在场即核基线 sha256）。
pub fn game_dll() -> Option<&'static [u8]> {
    GAME.get_or_init(|| {
        let path = Path::new(INSTALL).join("Game.dll");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let data = std::fs::read(&path).unwrap_or_else(|e| panic!("读 Game.dll：{e}"));
        assert_eq!(
            hex(&crate::common::sha256(&data)),
            GAME_SHA256,
            "Game.dll sha256 ≠ e0264.md 目标基线"
        );
        // 字节门类断言非空过的可见凭据（`--nocapture` 下可见）。
        eprintln!("E0264 Game.dll present: sha256 OK, {} bytes", data.len());
        Some(data)
    })
    .as_deref()
}

pub fn bytes_at<'a>(img: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("读 {va:#010x}×{n} 不在原始数据内"))
}

pub fn u32_at(img: &PeImage, va: u32) -> u32 {
    let b = bytes_at(img, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

pub fn f32_at(img: &PeImage, va: u32) -> f32 {
    f32::from_bits(u32_at(img, va))
}

/// NUL 结尾串（逐字节读至 NUL，上限 256——不要求其后 256 字节都在原始数据内）。
pub fn cstr_va(img: &PeImage, va: u32) -> String {
    let mut out = Vec::new();
    for k in 0..256 {
        let b = bytes_at(img, va + k, 1)[0];
        if b == 0 {
            return String::from_utf8(out).expect("串非 UTF-8");
        }
        out.push(b);
    }
    panic!("串 {va:#010x} 256 字节内无 NUL");
}

/// `va` 所在节名（虚拟范围取 `max(vsize, rsize)`——`Bin.sec` 同口径）。
pub fn section_of<'a>(img: &'a PeImage<'_>, va: u32) -> Option<&'a str> {
    let base = img.image_base();
    img.sections()
        .iter()
        .find(|s| {
            va >= base + s.virtual_address
                && va < base + s.virtual_address + s.virtual_size.max(s.raw_size)
        })
        .map(|s| s.name())
}

/// 全镜像 dword 等于 `needle` 的位置（升序；各节原始数据 `min(vsize, rsize)` 内逐字节偏移）。
pub fn dword_refs(img: &PeImage, needle: u32) -> Vec<u32> {
    let key = needle.to_le_bytes();
    let base = img.image_base();
    let mut out = Vec::new();
    for s in img.sections() {
        let len = s.virtual_size.min(s.raw_size) as usize;
        let Some(blob) = img.read(s.virtual_address, len) else {
            continue;
        };
        out.extend(
            blob.windows(4)
                .enumerate()
                .filter(|(_, w)| *w == &key[..])
                .map(|(i, _)| base + s.virtual_address + i as u32),
        );
    }
    out.sort_unstable();
    out
}

/// `.text` 内 E8／E9 rel32 指向 `target` 的站 `(地址, 操作码)`——`Bin.rel_sites` 同口径（全字节偏移）。
pub fn rel_sites(img: &PeImage, target: u32) -> Vec<(u32, u8)> {
    let base = img.image_base();
    let text = img.section(".text").expect("无 .text");
    let tva = base + text.virtual_address;
    let buf = img
        .read(
            text.virtual_address,
            text.virtual_size.min(text.raw_size) as usize,
        )
        .expect("读 .text");
    let mut out = Vec::new();
    for op in [0xE8u8, 0xE9] {
        let mut i = buf.iter().position(|&b| b == op);
        while let Some(p) = i {
            if p + 5 <= buf.len() {
                let rel = i32::from_le_bytes([buf[p + 1], buf[p + 2], buf[p + 3], buf[p + 4]]);
                if (tva + p as u32).wrapping_add(5).wrapping_add(rel as u32) == target {
                    out.push((tva + p as u32, op));
                }
            }
            i = buf[p + 1..]
                .iter()
                .position(|&b| b == op)
                .map(|q| p + 1 + q);
        }
    }
    out.sort_unstable();
    out
}

/// 函数入口候选（升序）——`Bin.build_entries` 同口径：E8 目标入候选（E9 目标探针另存、不入候选）＋
/// 非 `.text` 节内指向 `.text` 的 dword，二者取 16 对齐者；并入 `cc cc` 之后的 16 对齐址。
pub fn build_entries(img: &PeImage) -> Vec<u32> {
    let base = img.image_base();
    let text = img.section(".text").expect("无 .text");
    let tva = base + text.virtual_address;
    let tlen = text.virtual_size.min(text.raw_size);
    let buf = img
        .read(text.virtual_address, tlen as usize)
        .expect("读 .text");
    let in_text = |t: u32| t >= tva && t < tva + tlen;

    let mut cand: Vec<u32> = Vec::new();
    let mut i = buf.iter().position(|&b| b == 0xE8);
    while let Some(p) = i {
        if p + 5 <= buf.len() {
            let rel = i32::from_le_bytes([buf[p + 1], buf[p + 2], buf[p + 3], buf[p + 4]]);
            let t = (tva + p as u32).wrapping_add(5).wrapping_add(rel as u32);
            if in_text(t) {
                cand.push(t);
            }
        }
        i = buf[p + 1..]
            .iter()
            .position(|&b| b == 0xE8)
            .map(|q| p + 1 + q);
    }
    for s in img.sections() {
        if s.name() == ".text" {
            continue;
        }
        let len = s.virtual_size.min(s.raw_size) as usize;
        let Some(blob) = img.read(s.virtual_address, len) else {
            continue;
        };
        for w in blob.windows(4) {
            let v = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
            if in_text(v) {
                cand.push(v);
            }
        }
    }
    cand.retain(|t| t % 16 == 0);
    cand.extend((2..buf.len() - 1).filter_map(|i| {
        let a = tva + i as u32;
        (a % 16 == 0 && &buf[i - 2..i] == b"\xcc\xcc").then_some(a)
    }));
    cand.sort_unstable();
    cand.dedup();
    cand
}

/// `site` 所在函数入口（候选表里不大于 `site` 的最后一项）。
pub fn func_of(entries: &[u32], site: u32) -> Option<u32> {
    let k = entries.partition_point(|&e| e <= site);
    k.checked_sub(1).map(|k| entries[k])
}
