//! E-0333 增补（HUD-EV2）落码契约 C1–C6 与勘误候选 K6／K7 验收（HUD-W2 纯消费
//! 写码窗，2026-12-06；零 REA job、零 War3.exe 启动、零探针改动）。
//!
//! 验收来源＝增补三摘要（`evidence/summaries/e0333c-tooltip-{emu,static}.txt`
//! ＋`e0333a-minimap-*`＋`e0333b-portrait-*`，LF 归一 sha256 身份钉）。预期值
//! 一律机械解析：emu 摘要行（实测字节串／键序元组／引号文本）＋static 摘要
//! §6 语料行＋探针源的字面清单（税率缓存／相机状态用例——探针为转录依据，
//! 可复跑不改）。合成段（K6）只有字节级定谳——落乘序式与操作数链钉值，不造
//! 执行台预期值；`FUN_6f1a8330` 逐指令转录向量由 HUD-EV2 静态摘要复核。
//! C2 旧红线解除依据：增补契约 C2 取证四键族（R107 `3466dde8`）——键名面移入
//! `tooltip_keys`，`battle_hud_e0333.rs` 的 H3 源码红线断言同窗改写为「键名
//! 恰为 C2 四键族」正面断言。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::fdf::tree::StringDomain;
use war3::game_hud::minimap::base_matrix::{
    self as bm, CamMoveEvent, CamMoveOp, CameraState, ClickEvent, ClickOp, Slot,
};
use war3::game_hud::minimap::{self as mm, Mat3};
use war3::game_hud::portrait::handle_pool::{self as hp, CamCbOp, CamCbWrapper, HandlePool};
use war3::game_hud::portrait::load_chain::{self as lc, LoadChainOp};
use war3::game_hud::resources::food_cap::{self, Source};
use war3::game_hud::resources::read_chain;
use war3::game_hud::resources::tooltip::{self, SprintfArg, TooltipOp};
use war3::game_hud::resources::tooltip_keys::{self, LookupQuery, Side};
use war3::game_hud::resources::upkeep::{self, TextKey};
use war3::glue::getstr::GetStringTables;

const DIR: &str = "evidence/summaries/";
const TOOLTIP_EMU: &str = "e0333c-tooltip-emu.txt";
const TOOLTIP_STATIC: &str = "e0333c-tooltip-static.txt";
const MINIMAP_EMU: &str = "e0333a-minimap-emu.txt";
const MINIMAP_STATIC: &str = "e0333a-minimap-static.txt";
const PORTRAIT_EMU: &str = "e0333b-portrait-emu.txt";
const PORTRAIT_STATIC: &str = "e0333b-portrait-static.txt";
/// 增补三 emu／三 static 摘要 LF 归一 sha256（E-0333 增补节取证件表）。
const SHA_LF: [(&str, &str); 6] = [
    (
        TOOLTIP_EMU,
        "513ce1367fa10aaf92a2ad5667b89d7ad7703774c93356ed12de5c0c816beaa6",
    ),
    (
        TOOLTIP_STATIC,
        "bd47b89f9bef9a4480590a49f87977f14cb81160711e441733e0402fbcd70140",
    ),
    (
        MINIMAP_EMU,
        "006c55183d58f9760f7470c4cd38b47f2d18ba494a56d46bb7416d985815b488",
    ),
    (
        MINIMAP_STATIC,
        "b14f775e83bf59d6893e1f6498ae39cfed999aee7915578f8fc9fb48f178a58e",
    ),
    (
        PORTRAIT_EMU,
        "8f74bcb882b8467fef90adeac7aace67c20924d426d2f298e9956a813fd18fe8",
    ),
    (
        PORTRAIT_STATIC,
        "575133835ccb2fa90a8075f659b32d6196026043a2ec6cc3c347d0c72a2e970c",
    ),
];
/// 三 emu 摘要尾行 `合计：PASS n／FAIL 0`（增补节表 32/15/14）。
const EMU_PASS_TOTAL: [(&str, usize); 3] =
    [(TOOLTIP_EMU, 32), (MINIMAP_EMU, 15), (PORTRAIT_EMU, 14)];
/// 三 static 摘要尾行 `断言 n/n`（在档文件尾行；增补节表 tooltip 行写 148/148
/// 与文件尾行 146/146 不一致＝文档侧计数张力，登记任务记录——身份钉以摘要
/// 字节为准）。
const STATIC_TAILS: [(&str, usize); 3] = [
    (TOOLTIP_STATIC, 146),
    (MINIMAP_STATIC, 65),
    (PORTRAIT_STATIC, 39),
];
/// Game.dll 1.27a 基线。
const GAME_DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// 探针源（字面清单的机械解析源；转录依据）。
const PARSER_DIR: &str = "evidence/parsers/";
const PROBE_TOOLTIP_EMU: &str = "probe_e0333c_tooltip_emu.py";
const PROBE_MINIMAP_EMU: &str = "probe_e0333a_minimap_emu.py";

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

fn tooltip() -> &'static str {
    summary(TOOLTIP_EMU)
}

fn tooltip_static() -> &'static str {
    summary(TOOLTIP_STATIC)
}

fn minimap_static() -> &'static str {
    summary(MINIMAP_STATIC)
}

fn portrait_static() -> &'static str {
    summary(PORTRAIT_STATIC)
}

fn portrait() -> &'static str {
    summary(PORTRAIT_EMU)
}

/// 探针源文本。
fn probe(rel: &'static str) -> String {
    std::fs::read_to_string(repo_root().join(PARSER_DIR).join(rel)).expect("probe source")
}

/// emu 摘要 `[PASS] …` 行（锚须唯一）。
fn pass_line<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .filter(|l| l.starts_with("[PASS]") && l.contains(needle))
        .next()
        .unwrap_or_else(|| panic!("摘要行缺失：{needle}"))
}

/// `（实测 b'…'）` 内的字节串（\xNN 转义解码）→ UTF-8 文本。
fn bytes_lit(line: &str, anchor: &str) -> String {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let rest = rest
        .split_once("b'")
        .unwrap_or_else(|| panic!("b' in {line}"))
        .1;
    let end = rest
        .find('\'')
        .unwrap_or_else(|| panic!("closing quote in {line}"));
    let raw = &rest[..end];
    let mut out = Vec::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            assert!(chars.peek() == Some(&'x'), "非 \\x 转义 {raw}");
            chars.next();
            let h1 = chars.next().expect("hex1");
            let h2 = chars.next().expect("hex2");
            out.push(u8::from_str_radix(&format!("{h1}{h2}"), 16).expect("hex byte"));
        } else {
            let mut buf = [0u8; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| panic!("实测字节串非 UTF-8：{e}"))
}

/// `（实测 '…'）`／`＝'…'` 内的引号文本（摘要直书 UTF-8）。
fn quoted(line: &str, anchor: &str) -> String {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let start = rest.find('\'').unwrap_or_else(|| panic!("' in {line}"));
    let rest = &rest[start + 1..];
    let end = rest
        .find('\'')
        .unwrap_or_else(|| panic!("closing ' in {line}"));
    rest[..end].to_string()
}

/// `[…]` 括号内容（锚后首个 `]` 前）。
fn bracketed(line: &str, anchor: &str) -> String {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let end = rest.find(']').unwrap_or_else(|| panic!("] in {line}"));
    rest[..end].to_string()
}

/// `（实测 [('A', 'K'), ('B', 'K2')]）` 侧键元组序列。
fn side_key_tuples(line: &str, anchor: &str) -> Vec<(Side, String)> {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let start = rest.find('[').expect("[");
    let end = rest.find(")]").expect(")]") + 1;
    let body = &rest[start..end];
    let body = body
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')');
    if body.is_empty() {
        return Vec::new();
    }
    body.split("), (")
        .map(|tok| {
            let tok = tok.trim_matches(['(', ')']);
            let (side, key) = tok.split_once(", ").expect("tuple ,");
            let side = match side.trim_matches('\'') {
                "A" => Side::A,
                "B" => Side::B,
                s => panic!("side {s}"),
            };
            (side, key.trim_matches('\'').to_string())
        })
        .collect()
}

/// `查表序＝[A]COLON_LUMBER→[A]RESOURCE_UBERTIP_LUMBER` 文本形式（木材支）。
fn arrow_seq(line: &str, anchor: &str) -> Vec<(Side, String)> {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    rest.split('→')
        .map(|tok| {
            let tok = tok.trim().trim_start_matches('[');
            let (side, key) = tok.split_once("]").expect("]");
            let side = match side {
                "A" => Side::A,
                "B" => Side::B,
                s => panic!("side {s}"),
            };
            (side, key.to_string())
        })
        .collect()
}

/// `键序 ['A', 'B', 'A']` 键名序列（侧按连续重复展开：单现＝A 命中、连双＝
/// A/B 双查——emu §5 键序语义）。
fn key_seq(line: &str, anchor: &str) -> Vec<(Side, String)> {
    let rest = line
        .split_once(anchor)
        .unwrap_or_else(|| panic!("{anchor}"))
        .1;
    let start = rest.find('[').expect("[");
    let end = rest.find(']').expect("]") + 1;
    let body = rest[start..end]
        .trim_start_matches('[')
        .trim_end_matches(']');
    if body.is_empty() {
        return Vec::new();
    }
    let names: Vec<String> = body
        .split("', '")
        .map(|t| t.trim_matches(['\'', ' ']).to_string())
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < names.len() {
        if i + 1 < names.len() && names[i + 1] == names[i] {
            out.push((Side::A, names[i].clone()));
            out.push((Side::B, names[i + 1].clone()));
            i += 2;
        } else {
            out.push((Side::A, names[i].clone()));
            i += 1;
        }
    }
    out
}

/// static §2 键名/格式串表（`PASS 0x… = '…'…`；空串行为 `''（空串…）`）。
fn static_strings() -> Vec<(u32, String)> {
    tooltip_static()
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("PASS 0x")?;
            let (va, rest) = rest.split_once(" = '")?;
            let value = rest.split_once('\'')?.0;
            Some((u32::from_str_radix(va, 16).expect("va"), value.to_string()))
        })
        .collect()
}

/// static §6 语料面（`PASS <file>：<KEY> "<VALUE>"…逐字节命中`）。
fn corpus() -> Vec<(String, String)> {
    tooltip_static()
        .lines()
        .filter_map(|l| {
            if !l.starts_with("PASS GlobalStrings.fdf：")
                && !l.starts_with("PASS InfoPanelStrings.fdf：")
            {
                return None;
            }
            let rest = l.split_once('：')?.1;
            let (key, rest) = rest.split_once(" \"")?;
            let value = rest.split_once('"')?.0;
            Some((key.to_string(), value.to_string()))
        })
        .collect()
}

fn corpus_val(key: &str) -> String {
    corpus()
        .iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("语料缺键 {key}"))
        .1
        .clone()
}

/// 语料域 → StringDomain（FDF StringList 合成装载，getstr 同例）。
fn domain(pairs: &[(String, String)]) -> StringDomain {
    let body: String = pairs
        .iter()
        .map(|(k, v)| format!("    {k} \"{v}\",\n"))
        .collect();
    let fdf = format!("StringList {{\n{body}}}\n");
    let doc = war3::fdf::parse(&fdf).expect("FDF 解析");
    StringDomain::from_documents(std::iter::once(&doc)).expect("域构建")
}

/// 查表序记录 → (侧, 键) 面。
fn flat(log: &[LookupQuery]) -> Vec<(Side, String)> {
    log.iter().map(|q| (q.side, q.key.clone())).collect()
}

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

fn image_bytes(img: &war3::pe::PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = img.va_to_rva(va).unwrap_or_else(|| panic!("VA {va:#x}"));
    img.read(rva, len).expect("read bytes").to_vec()
}

/// `.text` 全扫 E8 rel32 → target 的调用站。
fn e8_callers(img: &war3::pe::PeImage, target: u32) -> Vec<u32> {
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
            if w[0] != 0xE8 {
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

/// 全镜像 dword 等值扫描（地址升序去重）。
fn dword_refs(img: &war3::pe::PeImage, value: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let key = value.to_le_bytes();
    for sec in img.sections() {
        let len = (sec.raw_size as usize).min(sec.virtual_size as usize);
        let Some(bytes) = img.read(sec.virtual_address, len) else {
            continue;
        };
        let mut start = 0;
        while let Some(pos) = bytes[start..].windows(4).position(|w| w == key) {
            out.push(img.image_base() + sec.virtual_address + (start + pos) as u32);
            start += pos + 1;
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// E8＋E9 rel32 → target 的站点。
fn rel_sites(img: &war3::pe::PeImage, target: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for op in [0xE8u8, 0xE9] {
        for sec in img.sections() {
            if sec.name() != ".text" {
                continue;
            }
            let bytes = img
                .read(sec.virtual_address, sec.raw_size as usize)
                .unwrap_or_else(|| panic!("read .text"));
            let sec_va = img.image_base() + sec.virtual_address;
            for (i, w) in bytes.windows(5).enumerate() {
                if w[0] != op {
                    continue;
                }
                let site = sec_va + i as u32;
                let rel = i32::from_le_bytes([w[1], w[2], w[3], w[4]]);
                if site.wrapping_add(5).wrapping_add(rel as u32) == target {
                    out.push(site);
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Mat3 逐元位型（数组无 to_bits——位级比较辅助）。
fn m_bits(m: &Mat3) -> [u32; 9] {
    m.map(|v| v.to_bits())
}

// ═══════════════════════════
// 身份钉
// ═══════════════════════════

#[test]
fn evidence_identity() {
    for (rel, sha) in SHA_LF {
        let bytes = std::fs::read(repo_root().join(DIR).join(rel)).unwrap();
        assert_eq!(sha256_lf(&bytes), sha, "{rel}");
    }
    for (rel, n) in EMU_PASS_TOTAL {
        assert!(
            summary(rel)
                .trim_end()
                .ends_with(&format!("合计：PASS {n}／FAIL 0")),
            "{rel} 尾行"
        );
        assert!(
            summary(rel).contains("[PASS] Game.dll sha256 = 基线"),
            "{rel} 目标哈希行"
        );
    }
    for (rel, n) in STATIC_TAILS {
        assert!(
            summary(rel).trim_end().ends_with(&format!("断言 {n}/{n}")),
            "{rel} 尾行（{n}）"
        );
        // static 首行＝`PASS Game.dll sha256 = 基线`（tooltip 另载缩写哈希
        // `e04d1716…09d0c3a`）；身份钉由上方 LF sha256 承载。
        assert!(
            summary(rel).contains("Game.dll sha256 = 基线"),
            "{rel} 目标哈希行"
        );
        if rel == TOOLTIP_STATIC {
            // tooltip 首行另载缩写哈希 `e04d1716…09d0c3a`；minimap/portrait 首行只写「基线」。
            assert!(summary(rel).contains("e04d1716"), "{rel} 缩写哈希");
        }
    }
    game_dll();
}

// ═══════════════════════════
// C2＋K7：真键名与查表（tooltip-emu §5；tooltip-static §2/§6）
// ═══════════════════════════

/// C2 正面断言（HUD-W 红线解除的替代面）：键名恰为摘要钉的四键族。
#[test]
fn c2_key_names_match_summary_pins() {
    let strs = static_strings();
    let at = |va: u32| -> String {
        strs.iter()
            .find(|(v, _)| *v == va)
            .unwrap_or_else(|| panic!("static §2 缺 0x{va:08x}"))
            .1
            .clone()
    };
    // 四键 VA（tooltip-static §2 逐字节）↔ tooltip_keys（增补 C2 取证，R107
    // 3466dde8——HUD-W 的「零键名串」红线据此解除）。
    assert_eq!(tooltip_keys::KEY_NONE_VA, 0x6f99_1fdc);
    assert_eq!(tooltip_keys::KEY_LOW_VA, 0x6f99_1fe8);
    assert_eq!(tooltip_keys::KEY_HIGH_VA, 0x6f99_1ff4);
    assert_eq!(tooltip_keys::KEY_HIGH_N_FMT_VA, 0x6f99_3ec4);
    assert_eq!(tooltip_keys::FALLBACK_NUM_FMT_VA, 0x6f97_2c44);
    assert_eq!(tooltip_keys::KEY_NAME_BUF_CAP, 0x104);
    assert_eq!(tooltip_keys::LOOKUP_VA, 0x6f09_0b00);
    assert_eq!(tooltip_keys::TABLE_A_VA, 0x6fbb_9cd4);
    assert_eq!(tooltip_keys::TABLE_B_VA, 0x6fbb_9cac);
    assert_eq!(tooltip_keys::HASH_VA, 0x6f06_b030);
    assert_eq!(tooltip_keys::TOC_LOADER_VA, 0x6f06_6590);
    assert_eq!(tooltip_keys::INSERT_VA, 0x6f09_0d60);
    assert_eq!(tooltip_keys::TOC_BOOT_CALL_VA, 0x6f02_82c1);
    assert_eq!(tooltip_keys::FRAME_TABLE_VA, 0x6fbb_9cfc);

    assert_eq!(
        tooltip_keys::key_name(TextKey::None),
        at(tooltip_keys::KEY_NONE_VA)
    );
    assert_eq!(
        tooltip_keys::key_name(TextKey::Low),
        at(tooltip_keys::KEY_LOW_VA)
    );
    assert_eq!(
        tooltip_keys::key_name(TextKey::High),
        at(tooltip_keys::KEY_HIGH_VA)
    );
    // HighN 构造＝sprintf(buf,0x104,"UPKEEP_HIGH%d",档−2)：名＝摘要格式串 %d→n。
    let fmt = at(tooltip_keys::KEY_HIGH_N_FMT_VA);
    assert_eq!(fmt, "UPKEEP_HIGH%d");
    for n in [2u32, 5, 7, 9] {
        assert_eq!(
            tooltip_keys::key_name(TextKey::HighN(n)),
            fmt.replace("%d", &n.to_string()),
            "HighN({n})"
        );
    }
    // 回退数字格式与观察者路键（PLAYER／" %d"——C3 面）。
    assert_eq!(at(tooltip_keys::FALLBACK_NUM_FMT_VA), " %d");
    assert_eq!(at(tooltip::NAME_KEY_VA), "PLAYER");
    assert_eq!(at(tooltip::NAME_NUM_FMT_VA), " %d");
}

/// §5 直呼向量：六档键序/文本＋无 UPKEEP 键表＋本地化空表＋两模型对拍＋
/// getstr 对拍（只消费不改 glue）。
#[test]
fn c2_tier_text_matches_summary_vectors() {
    let corpus = corpus();
    let mut table = corpus.clone();
    // emu §5 附加键（摘要行值：'X2文'／'X5文'）。
    table.push((
        "UPKEEP_HIGH2".into(),
        quoted(pass_line(tooltip(), "档 4：键序"), "、文本"),
    ));
    table.push((
        "UPKEEP_HIGH5".into(),
        quoted(pass_line(tooltip(), "档 7：键序"), "、文本"),
    ));
    let dom = domain(&table);
    let empty_dom = domain(&[]);
    let l10n = tooltip_keys::L10n {
        a: &dom,
        b: &empty_dom,
    };

    // 六档（1/2/3/4/7/9）：键序与文本。
    for (tier_anchor, tier) in [
        ("档 1：键序", 1i32),
        ("档 2：键序", 2),
        ("档 3：键序", 3),
        ("档 4：键序", 4),
        ("档 7：键序", 7),
        ("档 9：键序", 9),
    ] {
        let l = pass_line(tooltip(), tier_anchor);
        let want_keys = key_seq(l, "键序 ");
        let want_text = quoted(l, "、文本");
        let mut log = Vec::new();
        let got = tooltip::tier_text(tier, false, &l10n, "", 0, &mut log);
        assert_eq!(flat(&log), want_keys, "档 {tier} 键序");
        assert_eq!(got, want_text, "档 {tier} 文本");
    }

    // 无 UPKEEP 键表（corpus 摘除 UPKEEP_ 前缀）＋档 4。
    {
        let l = pass_line(tooltip(), "无 UPKEEP 键、档 4 ⇒");
        let no_upkeep: Vec<_> = table
            .iter()
            .filter(|(k, _)| !k.starts_with("UPKEEP"))
            .cloned()
            .collect();
        let dom2 = domain(&no_upkeep);
        let l10n2 = tooltip_keys::L10n {
            a: &dom2,
            b: &empty_dom,
        };
        let mut log = Vec::new();
        let got = tooltip::tier_text(4, false, &l10n2, "", 0, &mut log);
        let want = quoted(l, "（实测");
        assert_eq!(
            flat(&log),
            vec![
                (Side::A, "UPKEEP_HIGH2".to_string()),
                (Side::B, "UPKEEP_HIGH2".to_string()),
                (Side::A, "UPKEEP_HIGH".to_string()),
                (Side::B, "UPKEEP_HIGH".to_string()),
            ],
            "无 UPKEEP 键键序（摘要 [HIGH2×2, UPKEEP_HIGH×2]）"
        );
        assert_eq!(got, want, "无 UPKEEP 键、档 4 文本");
    }

    // 本地化表空：档 0（键序 A/B 各查一次、缓冲清空）与档 4（" 2"）。
    {
        let l0 = pass_line(tooltip(), "本地化表空、档 0 ⇒");
        let want_log = side_key_tuples(l0, "（实测 键 ");
        let want_text = bytes_lit(l0, " 文 ");
        let l10n3 = tooltip_keys::L10n {
            a: &empty_dom,
            b: &empty_dom,
        };
        let mut log = Vec::new();
        let got = tooltip::tier_text(0, false, &l10n3, "", 0, &mut log);
        assert_eq!(flat(&log), want_log, "本地化空、档 0 键序");
        assert_eq!(got, want_text, "本地化空、档 0 文本（缓冲清空）");
        let mut log2 = Vec::new();
        let got2 = tooltip::tier_text(4, false, &l10n3, "", 0, &mut log2);
        assert_eq!(
            got2,
            bytes_lit(pass_line(tooltip(), "本地化表空、档 4 ⇒"), "（实测 "),
            "本地化空、档 4 文本"
        );
    }

    // H3 两段式模型（upkeep::text_plan＋render_plan，HUD-W 面）与引擎形单轮面
    // 文本逐值一致（全表 × 档 0..7）。
    let texts_fn = tooltip_keys::texts(&l10n);
    for tier in 0..=7 {
        let has = |k: TextKey| texts_fn(k).is_some();
        let plan = upkeep::text_plan(tier, false, has);
        let two_phase = upkeep::render_plan(plan, &texts_fn, "", 0x80);
        let mut log = Vec::new();
        let single = tooltip::tier_text(tier, false, &l10n, "", 0, &mut log);
        assert_eq!(two_phase, single, "档 {tier} 两模型文本一致");
    }

    // getstr 对拍（只消费不改 glue）：主表 0x6fbb9cd4 优先（miss/值空）→回退表
    // 0x6fbb9cac＝增补 A→B 同表同序（E-0246 事实①）；文本逐值一致。
    let only_b: Vec<_> = table
        .iter()
        .chain(std::iter::once(&(
            "ONLY_IN_B".to_string(),
            "B表独有".to_string(),
        )))
        .cloned()
        .collect();
    let dom_b = domain(&only_b);
    let tables = GetStringTables::from_domains(&dom, &dom_b);
    let l10n_cross = tooltip_keys::L10n { a: &dom, b: &dom_b };
    for key in [
        "UPKEEP_NONE",
        "UPKEEP_HIGH",
        "COLON_GOLD",
        "ONLY_IN_B",
        "MISSING_KEY",
    ] {
        let mut log = Vec::new();
        let mine = tooltip_keys::lookup(&l10n_cross, key, &mut log);
        let theirs = tables.get(key, 0x200);
        assert_eq!(mine.as_deref(), theirs.as_deref(), "getstr 对拍 {key}");
    }
    // B 表独有键：A miss → B 命中（键序两查）。
    let mut log = Vec::new();
    let hit = tooltip_keys::lookup(&l10n_cross, "ONLY_IN_B", &mut log);
    assert_eq!(hit.as_deref(), Some("B表独有"));
    assert_eq!(
        flat(&log),
        vec![
            (Side::A, "ONLY_IN_B".to_string()),
            (Side::B, "ONLY_IN_B".to_string()),
        ],
        "A miss → B 命中键序"
    );
}

// ═══════════════════════════
// C1：tooltip 四盖构建（emu §1–§4）
// ═══════════════════════════

/// 探针 §3 fixture 输入（税率缓存/乘数/格值——探针源字面清单机械解析）。
fn probe_tooltip_fixture() -> (Vec<f32>, Vec<f32>, f32, i32, i32, i32) {
    let src = probe(PROBE_TOOLTIP_EMU);
    let parse_floats = |key: &str| -> Vec<f32> {
        let rest = src.split_once(key).unwrap_or_else(|| panic!("{key}")).1;
        let rest = rest.split_once('[').unwrap().1;
        let body = rest.split_once(']').unwrap().0;
        body.split(',')
            .filter(|t| !t.trim().is_empty())
            .map(|t| t.trim().parse::<f32>().unwrap())
            .collect()
    };
    let taxes = parse_floats("    taxes = ");
    let taxl = parse_floats("    taxl = ");
    let mult_line = src
        .lines()
        .find(|l| l.contains("m.wf(P_F2I_K, "))
        .expect("P_F2I_K");
    let mult: f32 = mult_line
        .split_once("m.wf(P_F2I_K, ")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0
        .trim()
        .parse()
        .unwrap();
    // §3 set_cell 三值（5→51、13→10、14→20）。
    let cell = |idx: &str| -> i32 {
        let needle = format!("rig.set_cell(cont, {idx}, ");
        let l = src
            .lines()
            .find(|l| l.contains(&needle))
            .unwrap_or_else(|| panic!("{needle}"));
        l.split_once(&needle)
            .unwrap()
            .1
            .split_once(')')
            .unwrap()
            .0
            .trim()
            .parse()
            .unwrap()
    };
    let used = cell("5");
    let c13 = cell("13");
    let c14 = cell("14");
    (taxes, taxl, mult, used, c13, c14)
}

/// 全局食物上限（emu §2 'min(50,0,100)' 的第三项——缓存值 100）。
fn probe_ceiling() -> i32 {
    let l = pass_line(tooltip(), "上限 0 ⇒ 钳");
    let rest = l.split_once("min(50,0,").unwrap().1;
    rest.split_once(')').unwrap().0.parse().unwrap()
}

/// tooltip 环境部件（表／食物缓存／语料域分立——闭包借 cells）。
struct TipParts {
    table: upkeep::TableCache,
    food: food_cap::Cache,
    dom: StringDomain,
    empty: StringDomain,
}

fn make_env<'a>(
    parts: &'a mut TipParts,
    local: &'a dyn Fn(i32) -> Option<i32>,
    ceiling: i32,
    tip_frame: Option<u32>,
) -> tooltip::TooltipEnv<'a> {
    tooltip::TooltipEnv {
        table: &mut parts.table,
        row_selector: 0,
        sources: upkeep::Sources::EMPTY,
        food: &mut parts.food,
        food_source: Source::Absent,
        l10n: tooltip_keys::L10n {
            a: &parts.dom,
            b: &parts.empty,
        },
        local_record: Some(local),
        observed: None,
        observer_name: "",
        name_size: 0,
        ceiling,
        tax_gold: [0.0; 10],
        tax_lumber: [0.0; 10],
        tax_mult: 1.0,
        tip_frame,
    }
}

#[test]
fn c1_tooltip_builder_matches_summary_vectors() {
    let corpus_pairs = corpus();
    let (taxes, taxl, mult, used, c13, c14) = probe_tooltip_fixture();
    let ceiling = probe_ceiling();
    let bar = 0x5151_0000u32;
    let tip = 0x5152_0000u32;
    let covers = [0x6151_0000u32, 0x6152_0000, 0x6153_0000, 0x6154_0000];
    let mut parts = TipParts {
        table: upkeep::TableCache::new(),
        food: food_cap::Cache::new(),
        dom: domain(&corpus_pairs),
        empty: domain(&[]),
    };

    // ── §1 黄金盖支 ──
    let mut cells = BTreeMap::from([
        (read_chain::PS_GOLD, 12345),
        (read_chain::PS_LUMBER, 250),
        (read_chain::PS_FOOD_USED, 0),
        (read_chain::PS_FOOD_CAP, 50),
        (read_chain::PS_FOOD_CAP_CEILING, 100),
        (read_chain::PS_GOLD_UPKEEP_RATE, 0),
        (read_chain::PS_LUMBER_UPKEEP_RATE, 0),
        (read_chain::PS_OBSERVER, 0),
    ]);
    {
        let cellfn = |idx: i32| cells.get(&idx).copied();
        let mut env = make_env(&mut parts, &cellfn, ceiling, Some(tip));
        let mut ops = Vec::new();
        let mut log = Vec::new();
        let ret = tooltip::build(bar, &covers, covers[0], &mut env, &mut log, &mut ops);
        assert_eq!(ret, 0, "黄金盖支返回 0");
        let want_line1 = bytes_lit(pass_line(tooltip(), "黄金支 printf"), "（实测 ");
        assert_eq!(
            flat(&log),
            side_key_tuples(pass_line(tooltip(), "黄金支查表序"), "（实测 "),
            "黄金支查表序"
        );
        match ops.as_slice() {
            [TooltipOp::VtEnter(t, c), TooltipOp::LineSet(tp, lines, pads), TooltipOp::TipShow(tp2), TooltipOp::VtTail(tp3), TooltipOp::HoverArm(b, c2)] =>
            {
                assert_eq!((*t, *c), (tip, covers[0]), "vt+0x74(盖)");
                assert_eq!(*tp, tip);
                assert_eq!(
                    lines,
                    &[
                        Some(want_line1),
                        None,
                        Some(corpus_val("RESOURCE_UBERTIP_GOLD"))
                    ],
                    "行＝(黄金行, NULL, UBERTIP_GOLD, 0,0,0,0)"
                );
                assert_eq!(*pads, [0; 4], "7 栈参后四零");
                assert_eq!(*tp2, tip, "[tip+0x90]=1");
                assert_eq!(*tp3, tip, "vt+0x68");
                assert_eq!((*b, *c2), (bar, covers[0]), "悬停旗写");
            }
            other => panic!("黄金支 op 序不符：{other:?}"),
        }
    }

    // ── §1 木材盖支 ──
    cells.insert(read_chain::PS_GOLD, 0);
    cells.insert(read_chain::PS_LUMBER, 250);
    {
        let cellfn = |idx: i32| cells.get(&idx).copied();
        let mut env = make_env(&mut parts, &cellfn, ceiling, Some(tip));
        let mut ops = Vec::new();
        let mut log = Vec::new();
        tooltip::build(bar, &covers, covers[1], &mut env, &mut log, &mut ops);
        assert_eq!(
            flat(&log),
            arrow_seq(pass_line(tooltip(), "木材支查表序"), "查表序＝"),
            "木材支查表序"
        );
        let want_line1 = bytes_lit(pass_line(tooltip(), "木材支 printf"), "（实测 ");
        let Some(TooltipOp::LineSet(_, lines, _)) = ops.get(1) else {
            panic!("木材支行装填缺失");
        };
        assert_eq!(
            lines,
            &[
                Some(want_line1),
                None,
                Some(corpus_val("RESOURCE_UBERTIP_LUMBER"))
            ],
            "木材支行＝(木材行, NULL, UBERTIP_LUMBER, …)"
        );
    }

    // ── §2 食物盖支（三例）──
    let food_cases = [(60i32, 50i32, 100i32), (30, 50, 100), (60, 50, 0)];
    let food_anchors = ["食物支超载 printf", "食物支未超载色", "上限 0 ⇒ 钳"];
    for ((used_v, supply, cap_cell), anchor) in food_cases.into_iter().zip(food_anchors) {
        cells.insert(read_chain::PS_FOOD_USED, used_v);
        cells.insert(read_chain::PS_FOOD_CAP, supply);
        cells.insert(read_chain::PS_FOOD_CAP_CEILING, cap_cell);
        cells.insert(read_chain::PS_GOLD, 0);
        cells.insert(read_chain::PS_LUMBER, 0);
        let cellfn = |idx: i32| cells.get(&idx).copied();
        let mut env = make_env(&mut parts, &cellfn, ceiling, Some(tip));
        let mut ops = Vec::new();
        let mut log = Vec::new();
        tooltip::build(bar, &covers, covers[3], &mut env, &mut log, &mut ops);
        let want = bytes_lit(
            pass_line(tooltip(), anchor),
            if anchor.contains("上限 0") {
                "；实测 "
            } else {
                "（实测 "
            },
        );
        let Some(TooltipOp::LineSet(_, lines, _)) = ops.get(1) else {
            panic!("{anchor} 行装填缺失");
        };
        assert_eq!(lines[0].as_deref(), Some(want.as_str()), "{anchor} 行1");
        assert_eq!(lines[1], None, "{anchor} 行2 NULL");
        // 行3＝RESOURCE_UBERTIP_SUPPLY 键载入（0x6f3ac773 字节引证；语料命中）。
        assert_eq!(
            lines[2].as_deref(),
            Some(corpus_val("RESOURCE_UBERTIP_SUPPLY").as_str()),
            "{anchor} 行3"
        );
    }

    // ── §3 维护盖支 ──
    cells.insert(read_chain::PS_FOOD_USED, used);
    cells.insert(read_chain::PS_FOOD_CAP, 50);
    cells.insert(read_chain::PS_FOOD_CAP_CEILING, 100);
    cells.insert(read_chain::PS_GOLD, 0);
    cells.insert(read_chain::PS_LUMBER, 0);
    cells.insert(read_chain::PS_GOLD_UPKEEP_RATE, c13);
    cells.insert(read_chain::PS_LUMBER_UPKEEP_RATE, c14);
    {
        let cellfn = |idx: i32| cells.get(&idx).copied();
        let mut env = make_env(&mut parts, &cellfn, ceiling, Some(tip));
        env.tax_gold.copy_from_slice(&taxes);
        env.tax_lumber.copy_from_slice(&taxl);
        env.tax_mult = mult;
        let mut ops = Vec::new();
        let mut log = Vec::new();
        tooltip::build(bar, &covers, covers[2], &mut env, &mut log, &mut ops);
        let Some(TooltipOp::LineSet(_, lines, _)) = ops.get(1) else {
            panic!("维护支行装填缺失");
        };
        // 行1＝档文案（档 2＝低维修费用——摘要 [低维] 前缀＋语料全文）。
        let low_prefix = bracketed(pass_line(tooltip(), "维护支三行"), "档文案[");
        let low_full = corpus_val("UPKEEP_LOW");
        assert!(
            low_full.starts_with(low_prefix.trim_end_matches('…')),
            "摘要前缀在语料内（{low_prefix} vs {low_full}）"
        );
        assert_eq!(
            lines[0].as_deref(),
            Some(low_full.as_str()),
            "维护行1＝档文案全文"
        );
        // 行2＝两税行（第一 printf＋第二 printf 摘要文本拼接）。
        let want_line2 = format!(
            "{}{}",
            quoted(pass_line(tooltip(), "维护支第一 printf"), "（实测"),
            quoted(pass_line(tooltip(), "第二 printf"), "（实测"),
        );
        assert_eq!(
            lines[1].as_deref(),
            Some(want_line2.as_str()),
            "维护行2＝税率行"
        );
        // 行3＝UBERTIP＋环（首条摘要钉＋全环独立 oracle〔探针乘链转录〕；
        // 字节长钉）。
        let first_ring = quoted(pass_line(tooltip(), "INFO/WOOD 环"), "首条");
        let mut want_line3 = corpus_val("RESOURCE_UBERTIP_UPKEEP");
        let mut prev: i32 = -1;
        for (i, thr) in upkeep::DEFAULT_TABLE[0].iter().enumerate() {
            let m = ceiling.min(*thr);
            if m == 0 || m == -1 || m == prev {
                break;
            }
            let tg = (taxes[i] * mult) as i32;
            let tl = (taxl[i] * mult) as i32;
            let tt = corpus_val(match i {
                0 => "UPKEEP_NONE",
                1 => "UPKEEP_LOW",
                _ => "UPKEEP_HIGH",
            });
            // 环序/停点/税算＝oracle 独立面；格式串＝语料原文经 sprintf
            // （sprintf 面另由首条摘要钉独立校验）。
            let fmt_key = if 100 - tl >= 100 {
                "RESOURCE_UBERTIP_UPKEEP_INFO"
            } else {
                "RESOURCE_UBERTIP_UPKEEP_INFO_WOOD"
            };
            want_line3 += &tooltip::sprintf(
                &corpus_val(fmt_key),
                &[
                    SprintfArg::Num(prev + 1),
                    SprintfArg::Num(m),
                    SprintfArg::Str(&tt),
                    SprintfArg::Num(100 - tg),
                    SprintfArg::Num(100 - tl),
                ],
            );
            prev = m;
        }
        assert_eq!(
            lines[2].as_deref(),
            Some(want_line3.as_str()),
            "维护行3 全环"
        );
        let l3 = lines[2].as_ref().expect("行3 在档");
        let want_bytes: usize = pass_line(tooltip(), "维护支三行")
            .split_once("UBERTIP+环[")
            .unwrap()
            .1
            .split_once(" B]")
            .unwrap()
            .0
            .parse()
            .unwrap();
        assert_eq!(l3.len(), want_bytes, "维护行3 字节长（摘要钉）");
        // sprintf 面独立抽查（首条＝WOOD 支：100−tl<100；两格式全 %d/%s/%%）。
        let wood_fmt = corpus_val("RESOURCE_UBERTIP_UPKEEP_INFO_WOOD");
        let seg = tooltip::sprintf(
            &wood_fmt,
            &[
                SprintfArg::Num(0),
                SprintfArg::Num(40),
                SprintfArg::Str(&corpus_val("UPKEEP_NONE")),
                SprintfArg::Num(0),
                SprintfArg::Num(0),
            ],
        );
        assert_eq!(seg, first_ring, "sprintf(WOOD 格式)＝首条");
    }

    // ── §4 门与空路径 ──
    {
        let cellfn = |idx: i32| cells.get(&idx).copied();
        let mut env = make_env(&mut parts, &cellfn, ceiling, None);
        let mut ops = Vec::new();
        let mut log = Vec::new();
        tooltip::build(bar, &covers, covers[0], &mut env, &mut log, &mut ops);
        assert!(ops.is_empty(), "tooltip 帧取用为 0 ⇒ 全静");
        assert!(log.is_empty());
        pass_line(tooltip(), "tooltip 帧取用为 0 ⇒ 无 printf/行装填/悬停旗写");
    }
    {
        // 槽记录空 ⇒ 全静（门记录缺席＝None）。
        let mut table = upkeep::TableCache::new();
        let mut food = food_cap::Cache::new();
        let dom = domain(&corpus());
        let empty = domain(&[]);
        let mut env = tooltip::TooltipEnv {
            table: &mut table,
            row_selector: 0,
            sources: upkeep::Sources::EMPTY,
            food: &mut food,
            food_source: Source::Absent,
            l10n: tooltip_keys::L10n { a: &dom, b: &empty },
            local_record: None,
            observed: None,
            observer_name: "",
            name_size: 0,
            ceiling,
            tax_gold: [0.0; 10],
            tax_lumber: [0.0; 10],
            tax_mult: 1.0,
            tip_frame: Some(tip),
        };
        let mut ops = Vec::new();
        let mut log = Vec::new();
        tooltip::build(bar, &covers, covers[0], &mut env, &mut log, &mut ops);
        assert!(ops.is_empty(), "槽记录空 ⇒ 全静");
        pass_line(tooltip(), "槽记录空 ⇒ 全静");
    }
}

// ═══════════════════════════
// C3：观察者路（emu §6）
// ═══════════════════════════

#[test]
fn c3_observer_name_matches_summary_vectors() {
    let player = corpus_val("PLAYER");
    // 槽号（摘要 '(槽2+1)'）与名（实测 '玩家 3'）。
    let l = pass_line(tooltip(), "FUN_6f2a2540 名＝");
    let slot: i32 = l
        .split_once("(槽")
        .unwrap()
        .1
        .chars()
        .next()
        .unwrap()
        .to_digit(10)
        .unwrap() as i32;
    let want_name = quoted(l, "；实测");
    let (built, wrote) = tooltip::observer_name(slot, None, &player);
    assert_eq!(built, want_name, "惰建名＝PLAYER 文＋空格＋(槽+1)");
    assert!(wrote, "名字域写（FUN_6f051310 记录面）");
    // 截断体缓冲容量 0x80（摘要 '(文案缓冲, 0x80)'）。
    let size_line = pass_line(tooltip(), "FUN_6f2a2540(buf, size)");
    let size = usize::from_str_radix(
        size_line
            .split_once(", 0x")
            .unwrap()
            .1
            .split(')')
            .next()
            .unwrap(),
        16,
    )
    .unwrap();
    assert_eq!(size, tooltip::NAME_BUF_CAP);
    assert_eq!(
        upkeep::observer_name_text(&built, size),
        want_name,
        "FUN_6f2a2540 截断＝全名（size 足容）"
    );
    // 名字域非空 ⇒ 不惰建、用现有名（实测 '已改名'；set=None）。
    let existing = quoted(pass_line(tooltip(), "名字域非空 ⇒ 不惰建"), "（实测");
    let (name2, wrote2) = tooltip::observer_name(slot, Some(&existing), &player);
    assert_eq!(name2, existing, "现有名直用");
    assert!(!wrote2, "不惰建（set=None）");
    // tier_text 观察者路＝名截断（档位被越过、零查表）。
    let dom = domain(&corpus());
    let empty = domain(&[]);
    let l10n = tooltip_keys::L10n { a: &dom, b: &empty };
    let mut log = Vec::new();
    assert_eq!(
        tooltip::tier_text(2, true, &l10n, &want_name, size, &mut log),
        want_name,
        "观察者门≠0 ⇒ 名字路（档 2 被越过）"
    );
    assert!(log.is_empty(), "观察者路零查表");
}

// ═══════════════════════════
// C4：基矩阵（minimap-emu §1–§2；FUN_6f1a8330 真字节逐指令转录）
// ═══════════════════════════

/// 探针源相机状态用例（§1 八例 `cases = [`＋§2 四例 `vec_cases = [`）。
fn camera_cases(key: &str) -> Vec<Vec<f32>> {
    let src = probe(PROBE_MINIMAP_EMU);
    let rest = src.split_once(key).unwrap_or_else(|| panic!("{key}")).1;
    let body = rest.split_once("\n    ]").unwrap().0;
    body.lines()
        .filter_map(|l| {
            let l = l.trim().trim_end_matches(',');
            let inner = l.strip_prefix('[')?.strip_suffix(']')?;
            Some(
                inner
                    .split(',')
                    .filter(|t| !t.trim().is_empty())
                    .map(|t| t.trim().parse::<f32>().unwrap())
                    .collect::<Vec<f32>>(),
            )
        })
        .collect()
}

/// 独立 oracle（探针 m_scalar 的逐式转录；f32 逐步舍入）。
fn oracle_scalar(c: &[f32]) -> f32 {
    let m = |a: f32, b: f32| a * b;
    let g = |i: usize| c[i];
    let t1 = m(m(g(0), g(4)), g(8));
    let t2 = m(m(g(1), g(5)), g(6));
    let t3 = m(m(g(2), g(4)), g(6));
    let t4 = m(m(g(3), g(1)), g(8));
    let t5 = m(m(g(0), g(5)), g(7));
    let acc = t1 + t2;
    let acc = acc - t3;
    let acc = acc - t4;
    acc - t5
}

#[test]
fn c4_base_matrix_matches_summary_vectors() {
    // §1 八例＋§2 四例：f 标量五项式（float32 逐步舍入）对独立 oracle 逐位。
    let all_cases: Vec<_> = camera_cases("cases = [")
        .into_iter()
        .chain(camera_cases("vec_cases = ["))
        .collect();
    assert_eq!(all_cases.len(), 12, "8＋4 用例");
    for (idx, c) in all_cases.iter().enumerate() {
        assert_eq!(c.len(), 9, "例 {idx} 字段数");
        let state = CameraState(std::array::from_fn(|i| c[i]));
        let got = bm::scalar_f(&state);
        let want = oracle_scalar(c);
        assert_eq!(got.to_bits(), want.to_bits(), "例 {idx} f 标量");
    }
    // VA 锚。
    assert_eq!(bm::SHELL_VA, 0x6f0d_3340);
    assert_eq!(bm::SCALAR_VA, 0x6f1a_85a0);
    assert_eq!(bm::SCALE_VA, 0x6f1a_9110);
    assert_eq!(bm::BASIS_VA, 0x6f1a_8330);
    assert_eq!(bm::SIGN_MASK_VA, 0x6f95_a590);
    assert_eq!(bm::POLY_VA, 0x6f0d_2370);
    assert_eq!(bm::CLICK_VA, 0x6f3a_4aa0);
    assert_eq!(bm::CAM_MOVE_VA, 0x6f3a_0250);
    // FUN_6f1a8330 余因子体向量（输入字段按 +0x00..+0x20 排列）。
    let ctx = CameraState([1., 2., 3., 0., 1., 4., 5., 6., 0.]);
    assert_eq!(
        m_bits(&bm::basis_cofactors(&ctx)),
        m_bits(&[-24., 18., 5., 20., -15., -4., -5., 4., 1.]),
        "FUN_6f1a8330 九余因子输出"
    );
    let diagonal = CameraState([2., 0., 0., 0., 3., 0., 0., 0., 4.]);
    let mut build_ops = Vec::new();
    assert_eq!(
        m_bits(&bm::base_matrix_from_state(&diagonal, &mut build_ops)),
        m_bits(&[0.5, -0., 0., -0., 1. / 3., -0., 0., -0., 0.25]),
        "FUN_6f0d3340 cofactors→1/f"
    );
    assert_eq!(
        build_ops,
        vec![bm::BaseOp::Scalar, bm::BaseOp::Basis, bm::BaseOp::Scale]
    );
    let second = CameraState([4., 0., 0., 0., 2., 0., 0., 0., 1.]);
    let third = CameraState([3., 0., 0., 0., 6., 0., 0., 0., 2.]);
    let mut slots = bm::RebuildSlots {
        m654: diagonal.0,
        m678: [0.; 9],
        m69c: second.0,
        m6c0: [0.; 9],
        m6e4: third.0,
        m708: [0.; 9],
    };
    let built = slots.rebuild_basis_matrices();
    assert_eq!(m_bits(&built[0]), m_bits(&slots.m678), "+654→+678");
    assert_eq!(m_bits(&built[1]), m_bits(&slots.m6c0), "+69c→+6c0");
    assert_eq!(m_bits(&built[2]), m_bits(&slots.m708), "+6e4→+708");
    let products = slots.rebuild_and_composite(&[1., 0., 0., 0., 1., 0., 0., 0., 1.]);
    assert_eq!(
        products.map(|(slot, _)| slot),
        [Slot::M72c, Slot::M750, Slot::M774, Slot::M798],
        "三路重建后复用 K6 乘链"
    );
    // FUN_6f1a9110＝基 9 元×(1.0f/f)。
    let basis: Mat3 = [2.0, 0.0, 4.0, 0.0, 8.0, 0.0, 16.0, 0.0, 32.0];
    let scaled = bm::basis_scaled(&basis, 4.0);
    let w = 1.0f32 / 4.0;
    assert_eq!(scaled, basis.map(|x| x * w), "基×w");
    // 显式基缩放兼容面；实状态构建和三路槽映射在上方逐指令向量验收。
    let state = CameraState([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    let mut ops = Vec::new();
    let out = bm::base_matrix(&basis, &state, &mut ops);
    assert_eq!(ops, vec![bm::BaseOp::Scalar, bm::BaseOp::Scale]);
    assert_eq!(
        m_bits(&out),
        m_bits(&bm::basis_scaled(&basis, bm::scalar_f(&state)))
    );
    // 确定性（重跑逐位一致）与有限性（emu §2 断言面）。
    let mut ops2 = Vec::new();
    let out2 = bm::base_matrix(&basis, &state, &mut ops2);
    assert_eq!(m_bits(&out2), m_bits(&out), "重跑逐位一致");
    assert!(out.iter().all(|v| v.is_finite()));
}

// ═══════════════════════════
// C5：点击体／相机移动体（minimap-emu §3–§4）
// ═══════════════════════════

#[test]
fn c5_click_and_camera_move_match_summary_vectors() {
    let this = 0x1000_0000u32;
    let cam = 0x5151_0000u32;
    assert_eq!(bm::PICK_VA, 0x6f3a_76d0);
    assert_eq!(bm::CURRENT_CAM_VA, 0x6f39_8520);
    assert_eq!(bm::REFRESH_VA, 0x6f35_6e50);
    assert_eq!(bm::PAN_VA, 0x6f34_daa0);
    assert_eq!(bm::PAN_TAIL_VA, 0x6f3a_54f0);
    assert_eq!(bm::EVT_CODE_PAN, 0x0001_0065);
    assert_eq!(bm::EVT_CODE_TAIL, 0x0005_0064);
    assert_eq!(bm::EVT_BTN_OFF, 0x10);
    assert_eq!(bm::EVT_WX_OFF, 0x14);
    assert_eq!(bm::EVT_WY_OFF, 0x18);
    assert_eq!(bm::EVT_CLICK_VT, 0x6f99_256c);
    assert_eq!(bm::EVT_DRAG_VT, 0x6f99_2578);
    assert_eq!(bm::EVT_CLICK_CTOR_VA, 0x6f38_3100);
    assert_eq!(bm::EVT_DRAG_CTOR_VA, 0x6f38_3130);
    // §3 点击体：btn=1（wx=3.5, wy=−2.25）⇒ 拾取＋刷新链；btn=2 ⇒ 无拾取。
    let evt = ClickEvent {
        button: 1,
        wx: 3.5,
        wy: -2.25,
    };
    let mut ops = Vec::new();
    bm::click_body(this, &evt, cam, &mut ops);
    assert_eq!(
        ops,
        vec![
            ClickOp::Pick(this, [3.5, -2.25, 0.0]),
            ClickOp::CurrentCamera(this),
            ClickOp::Refresh(cam),
        ],
        "btn=1：拾取＋刷新链"
    );
    let evt = ClickEvent {
        button: 2,
        wx: 9.0,
        wy: 1.0,
    };
    let mut ops = Vec::new();
    bm::click_body(this, &evt, cam, &mut ops);
    assert_eq!(
        ops,
        vec![ClickOp::CurrentCamera(this), ClickOp::Refresh(cam)],
        "btn=2：无拾取、刷新链跑"
    );

    // §4 相机移动体三码。
    let evt = CamMoveEvent {
        code: 0x0001_0065,
        wx: 12.5,
        wy: -3.0,
    };
    let mut ops = Vec::new();
    let ret = bm::camera_move(this, &evt, cam, &mut ops);
    assert_eq!(ret, 1, "0x10065 返 1");
    assert_eq!(
        ops,
        vec![
            CamMoveOp::CurrentCamera(this),
            CamMoveOp::PanCamera(cam, 12.5, -3.0),
        ],
        "0x10065：PanCameraTo(cam,{{wx,wy}})"
    );
    let evt = CamMoveEvent {
        code: 0x0005_0064,
        wx: 0.0,
        wy: 0.0,
    };
    let mut ops = Vec::new();
    let ret = bm::camera_move(this, &evt, cam, &mut ops);
    assert_eq!(ret, 1, "0x50064 返 1");
    assert_eq!(ops.len(), 1, "0x50064 仅尾跳");
    let evt = CamMoveEvent {
        code: 0x0001_2345,
        wx: 1.0,
        wy: 2.0,
    };
    let mut ops = Vec::new();
    let ret = bm::camera_move(this, &evt, cam, &mut ops);
    assert_eq!(ret, 0, "其他码返 0");
    assert!(ops.is_empty(), "其他码无调用");
}

// ═══════════════════════════
// K6：合成段乘序（字节级定谳——乘序式与操作数链钉值；不造执行台预期值）
// ═══════════════════════════

#[test]
fn k6_composite_order_matches_operand_chain() {
    // MUL_CHAIN＝minimap-static §2 五步操作数设定链（0x6f39acc3…0x6f39aef7）。
    assert_eq!(bm::MUL_CHAIN.len(), 5);
    let chain = &bm::MUL_CHAIN;
    assert_eq!(
        (chain[0].a, chain[0].b, chain[0].dst),
        (Slot::M6c0, Slot::M678, Slot::Temp)
    );
    assert_eq!(
        (chain[1].a, chain[1].b, chain[1].dst),
        (Slot::M6e4, Slot::Temp, Slot::M72c)
    );
    assert_eq!(
        (chain[2].a, chain[2].b, chain[2].dst),
        (Slot::M69c, Slot::M708, Slot::M750)
    );
    assert_eq!(
        (chain[3].a, chain[3].b, chain[3].dst),
        (Slot::M654, Slot::M750, Slot::M774)
    );
    // K6：第五步 A＝S 对角块、B＝M(+0x708)（原 §Q2⑤ 读反的更正）。
    assert_eq!(
        (chain[4].a, chain[4].b, chain[4].dst),
        (Slot::SDiag, Slot::M708, Slot::M798)
    );
    // 乘序复合律（marker 矩阵非对易——次序写反即红）。
    let mk = |k: u32| std::array::from_fn(|i| ((k + i as u32 * 7) % 13) as f32 - 6.0);
    let (m654, m678, m69c, m6c0, m6e4, m708, s) = (mk(1), mk(2), mk(3), mk(4), mk(5), mk(6), mk(7));
    let inp = bm::CompositeInput {
        m654: &m654,
        m678: &m678,
        m69c: &m69c,
        m6c0: &m6c0,
        m6e4: &m6e4,
        m708: &m708,
        s: &s,
    };
    let got: BTreeMap<i32, Mat3> = bm::composite(&inp)
        .into_iter()
        .map(|(slot, m)| (slot as i32, m))
        .collect();
    let _ = m_bits;
    // 独立 oracle（探针乘链逐式转录）。
    let step1 = mm::mat_mul(&m6c0, &m678);
    let want_72c = mm::mat_mul(&m6e4, &step1);
    let want_750 = mm::mat_mul(&m69c, &m708);
    let want_774 = mm::mat_mul(&m654, &want_750);
    let want_798 = mm::mat_mul(&s, &m708);
    assert_eq!(m_bits(&got[&(Slot::M72c as i32)]), m_bits(&want_72c));
    assert_eq!(m_bits(&got[&(Slot::M750 as i32)]), m_bits(&want_750));
    assert_eq!(m_bits(&got[&(Slot::M774 as i32)]), m_bits(&want_774));
    assert_eq!(
        m_bits(&got[&(Slot::M798 as i32)]),
        m_bits(&want_798),
        "K6：M(+0x798)=S×M(+0x708)"
    );
    assert_ne!(
        m_bits(&got[&(Slot::M798 as i32)]),
        m_bits(&mm::mat_mul(&m708, &s)),
        "乘序写反必红（K6 面向）"
    );
    assert_eq!(bm::S_SCALE_CONST_VA, 0x6f99_4ed0);
    assert_eq!(
        bm::S_DIAGONAL_SOURCES,
        ["+0x20c", "+0x210", "ebp-0x78", "ebp-0x4c"]
    );
}

// ═══════════════════════════
// C6：装载链（portrait-emu §1）
// ═══════════════════════════

#[test]
fn c6_load_chain_matches_summary_vectors() {
    let portrait_id = 0x1000_0000u32;
    let mgr = 0x5151_0000u32;
    let cb = lc::SPN_CALLBACK_VA;
    let chain_val = 0x5a5a_0000u32;
    // 路径 0 ⇒ 全静。
    let mut ops = Vec::new();
    lc::load_chain(portrait_id, 0, 0, mgr, cb, chain_val, &mut ops);
    assert!(ops.is_empty(), "路径 0 ⇒ 全静");
    // 九步链。
    let path = 0x3000_0000u32;
    lc::load_chain(portrait_id, path, 0, mgr, cb, chain_val, &mut ops);
    let kinds: Vec<&str> = ops
        .iter()
        .map(|op| match op {
            LoadChainOp::AllocMgr(_) => "mgr",
            LoadChainOp::Spn(..) => "spn",
            LoadChainOp::Chain => "chain",
            LoadChainOp::Load(..) => "load",
            LoadChainOp::TeamColor(..) => "team",
            LoadChainOp::Store(..) => "store",
            LoadChainOp::Release(_) => "release",
        })
        .collect();
    assert_eq!(
        kinds,
        ["mgr", "spn", "chain", "chain", "chain", "load", "team", "store", "release"],
        "链序 mgr→SPN→c1→c2→c3→load→team(−1)→store→release"
    );
    assert_eq!(
        ops[5],
        LoadChainOp::Load(mgr, path, chain_val),
        "load 调用＝(ecx=mgr, edx=路径, 栈=链值)"
    );
    assert_eq!(
        ops[6],
        LoadChainOp::TeamColor(mgr, -1, 0),
        "team 调用＝(ecx=mgr, edx=−1, 栈=[ebp+0xc]=0)"
    );
    assert_eq!(
        ops[7],
        LoadChainOp::Store(portrait_id, mgr, 0, cb),
        "store 调用＝(肖像, mgr, 0, FUN_6f765130)"
    );
    assert_eq!(ops[8], LoadChainOp::Release(mgr), "release(mgr)");
    assert_eq!(lc::LOAD_CHAIN_VA, 0x6f3b_2ce0);
    assert_eq!(lc::MGR_ALLOC_VA, 0x6f18_50d0);
    assert_eq!(lc::SPN_VA, 0x6f35_a2f0);
    assert_eq!(lc::SPN_CALLBACK_VA, 0x6f76_5130);
    assert_eq!(lc::CHAIN1_VA, 0x6f6a_7730);
    assert_eq!(lc::CHAIN2_VA, 0x6f6a_7760);
    assert_eq!(lc::CHAIN3_VA, 0x6f6a_7700);
    assert_eq!(lc::MODEL_LOAD_VA, 0x6f33_def0);
    assert_eq!(lc::TEAM_COLOR_VA, 0x6f33_9390);
    assert_eq!(lc::STORE_VA, 0x6f0a_3a10);
    assert_eq!(lc::RELEASE_VA, 0x6f04_f1a0);
}

// ═══════════════════════════
// C6：句柄池解析（portrait-emu §2 七例＋钉体解码注例）
// ═══════════════════════════

#[test]
fn c6_handle_pool_matches_summary_vectors() {
    const TAG: u32 = 0x2b61_676c;
    let ok_id = 0x1000_0120u32;
    let bad_id = 0x1000_0121u32;
    let tag_of = |entry: u32| match entry {
        e if e == ok_id => TAG,
        e if e == bad_id => 0x1122_3344,
        _ => 0,
    };
    // 池布局＝探针 Rig（低表 [(−2,ok),(0,0)] 界 2；负表 [(−2,ok),(−2,bad)] 界 2）。
    let low = [(-2, ok_id), (0, 0u32)];
    let neg = [(-2, ok_id), (-2, bad_id)];
    let pool = HandlePool {
        low: &low,
        low_bound: 2,
        neg: &neg,
        neg_bound: 2,
    };
    // 摘要七例（ecx/edx/回值零或条目）。
    for l in portrait()
        .lines()
        .filter(|l| l.starts_with("[PASS] 低 ") || l.starts_with("[PASS] 负 "))
    {
        let body = l.split_once("（ecx=").unwrap().1;
        let (ecx, rest) = body.split_once(", edx=").unwrap();
        let (edx, eax) = rest.split_once(" → ").unwrap();
        let h = u32::from_str_radix(ecx.trim_start_matches("0x"), 16).unwrap();
        let tag = u32::from_str_radix(edx.trim_start_matches("0x"), 16).unwrap();
        let want_raw =
            u32::from_str_radix(eax.trim_end_matches('）').trim_start_matches("0x"), 16).unwrap();
        let want = if want_raw == 0 { 0 } else { ok_id };
        let got = hp::resolve(&pool, tag_of, h, tag);
        assert_eq!(got, want, "例 {l}");
    }
    // 钉体解码注例（本窗按 47 条钉体逐句解码：负路槽值≠−2 ⇒ 0——与低路同向；
    // 汇编 je/jne 极性相反、行为同向。emu §2 未覆盖此面）。
    let neg_slot0_zero = [(0, ok_id), (-2, bad_id)];
    let pool2 = HandlePool {
        low: &low,
        low_bound: 2,
        neg: &neg_slot0_zero,
        neg_bound: 2,
    };
    assert_eq!(
        hp::resolve(&pool2, tag_of, 0x8000_0000, TAG),
        0,
        "负路槽≠−2 ⇒ 0（钉体解码）"
    );
    // 锚。
    assert_eq!(hp::POOL_VA, 0x6fbe_40a8);
    assert_eq!(hp::RESOLVE_BODY_VA, 0x6f03_7350);
    assert_eq!(hp::POOL_LOW_TABLE_OFF, 0xc);
    assert_eq!(hp::POOL_LOW_BOUND_OFF, 0x1c);
    assert_eq!(hp::POOL_NEG_TABLE_OFF, 0x2c);
    assert_eq!(hp::POOL_NEG_BOUND_OFF, 0x3c);
    assert_eq!(hp::SLOT_VALID, -2);
    assert_eq!(hp::ENTRY_TAG_OFF, 0x18);
    assert_eq!(hp::ENTRY_STRIDE, 8);
}

// ═══════════════════════════
// C6：相机通道回调（op 形；通道 6／5 门序与变体覆盖面）＋脏链/分派锚
// ═══════════════════════════

#[test]
fn c6_camera_callbacks_op_shape() {
    let wrapper = CamCbWrapper {
        id: 0x7700_0000,
        handle_pair: (0xaaaa_0001, 0xbbbb_0001),
    };
    let obj = Some((0x8800_0000u32, 0x2b61_676c, 0u32));
    // 通道 6：解析→标签→+0x20→门前置→通道读→[out]。
    let mut ops = Vec::new();
    hp::camera_cb6(&wrapper, obj, &mut ops);
    assert_eq!(
        ops,
        vec![
            CamCbOp::Resolve(0xaaaa_0001, 0xbbbb_0001),
            CamCbOp::Gate(wrapper.id),
            CamCbOp::ChannelRead(0x8800_0000, 6, None),
            CamCbOp::WriteOut,
        ],
        "通道 6 门序（无变体查询）"
    );
    // 通道 5：前置变体查询（非 0 ⇒ [变体+0xa8] 覆盖缺省 [esi+0x30]）。
    let mut ops = Vec::new();
    hp::camera_cb5(&wrapper, obj, Some(0x6866_6d62), &mut ops);
    assert_eq!(
        ops,
        vec![
            CamCbOp::Resolve(0xaaaa_0001, 0xbbbb_0001),
            CamCbOp::VariantQuery,
            CamCbOp::Gate(wrapper.id),
            CamCbOp::ChannelRead(0x8800_0000, 5, Some(0x6866_6d62)),
            CamCbOp::WriteOut,
        ],
        "通道 5 门序＋变体覆盖"
    );
    // 标签不符／[obj+0x20]≠0 ⇒ 门停。
    let mut ops = Vec::new();
    hp::camera_cb6(&wrapper, Some((0x8800_0000, 0x1122_3344, 0)), &mut ops);
    assert_eq!(
        ops,
        vec![CamCbOp::Resolve(0xaaaa_0001, 0xbbbb_0001)],
        "标签不符"
    );
    let mut ops = Vec::new();
    hp::camera_cb6(&wrapper, Some((0x8800_0000, 0x2b61_676c, 1)), &mut ops);
    assert_eq!(
        ops,
        vec![CamCbOp::Resolve(0xaaaa_0001, 0xbbbb_0001)],
        "[obj+0x20]≠0"
    );
    // 解析空 ⇒ 单 Resolve 后停。
    let mut ops = Vec::new();
    hp::camera_cb6(&wrapper, None, &mut ops);
    assert_eq!(
        ops,
        vec![CamCbOp::Resolve(0xaaaa_0001, 0xbbbb_0001)],
        "解析空"
    );
    // 锚。
    assert_eq!(hp::CAM_CB6_VA, 0x6f3a_7760);
    assert_eq!(hp::CAM_CB5_VA, 0x6f3a_77b0);
    assert_eq!(hp::CHANNEL_READ_VA, 0x6f18_ead0);
    assert_eq!(hp::CB_GATE_VA, 0x6f6a_0d30);
    assert_eq!(hp::VARIANT_QUERY_PRE_VA, 0x6f57_b710);
    assert_eq!(hp::VARIANT_QUERY_BODY_VA, 0x6f46_f440);
    assert_eq!(hp::VARIANT_KEY_OFF, 0xa8);
    assert_eq!(hp::DEFAULT_KEY_OFF, 0x30);
    // 选择→脏链锚（字节门见 static_byte_gates）。
    assert_eq!(hp::DIRTY_SET_VA, 0x6f35_4fc0);
    assert_eq!(hp::CGAMEUI_DIRTY_OFF, 0x26c);
    assert_eq!(hp::DIRTY_POLL_VA, 0x6f35_2bf0);
    assert_eq!(hp::FRAME_CALLBACK_TABLE_SITE, 0x6f98_c418);
    assert_eq!(hp::FRAME_CALLBACK_NEIGHBOR, 0x6f0a_22b0);
    assert_eq!(hp::PORTRAIT_SCHED_VA, 0x6f34_e780);
    assert_eq!(hp::PORTRAIT_SCHED_OTHER_VA, 0x6f3b_4e60);
    assert_eq!(hp::DIRTY_SET_CALLERS, 30);
    assert_eq!(
        hp::DIRTY_SET_CALLER_BANDS,
        [0x6f23, 0x6f24, 0x6f25, 0x6f34, 0x6f35, 0x6f38, 0x6f39, 0x6f3c]
    );
    assert_eq!(hp::DETAIL_DISPATCH_VA, 0x6f3a_d030);
    assert_eq!(hp::PANEL_REFRESH_VA, 0x6f3a_9d20);
    assert_eq!(hp::DETAIL_INDICES, [5, 6, 3, 2, 1]);
    assert_eq!(hp::ENEMY_INVENTORY_KEY_VA, 0x6f98_ea34);
    assert_eq!(hp::ENEMY_INVENTORY_GATE_OFF, 0x334);
    assert_eq!(hp::UNIT_FLAG_BITS, [0x0200_0000, 0x0400_0000]);
    assert_eq!(hp::ICON_UPDATE_A_VA, 0x6f39_9720);
    assert_eq!(hp::ICON_UPDATE_B_VA, 0x6f39_97c0);
    assert_eq!(
        hp::ICON_UPDATE_HOSTS,
        [0x6f39_a510, 0x6f3a_c790, 0x6f3b_5010]
    );
}

// ═══════════════════════════
// 字节门（三 static 摘要 §1–§4；语料在场时全检）
// ═══════════════════════════

include!("battle_hud_e0333b_pins.rs");

#[test]
fn static_byte_gates() {
    // 引证行在档（逐地址）。
    let texts = [tooltip_static(), minimap_static(), portrait_static()];
    for &(va, _) in &SITE_PINS {
        let needle = format!("{va:#x} ");
        assert!(
            texts.iter().any(|t| t.lines().any(|l| l.contains(&needle))),
            "站点 {va:#010x} 无引证行"
        );
    }
    let Some(data) = game_dll() else {
        return;
    };
    let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
    // 整函数字节范围（sha256）。
    for &(entry, len, sha) in &WHOLE_PINS {
        let got = image_bytes(&img, entry, len);
        assert_eq!(hex(&common::sha256(&got)), sha, "whole {entry:#010x}");
    }
    // 引证站指令字节。
    for &(va, hexs) in &SITE_PINS {
        let want: Vec<u8> = (0..hexs.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hexs[i..i + 2], 16).unwrap())
            .collect();
        assert_eq!(image_bytes(&img, va, want.len()), want, "site {va:#010x}");
    }
    // Detail 五站 push imm（5/6/3/2/1）。
    for (i, &(site, imm, hexs)) in DETAIL_PUSHES.iter().enumerate() {
        assert_eq!(imm, hp::DETAIL_INDICES[i] as i64, "push imm 序 {i}");
        let want: Vec<u8> = (0..hexs.len())
            .step_by(2)
            .map(|k| u8::from_str_radix(&hexs[k..k + 2], 16).unwrap())
            .collect();
        assert_eq!(
            image_bytes(&img, site, want.len()),
            want,
            "push {site:#010x}"
        );
    }
    // S 对角乘数＝256.0。
    for &(va, raw) in &EXTRA_DWORDS {
        assert_eq!(u32_at(&img, va), raw, "常量 {va:#010x}");
        assert_eq!(f32::from_bits(raw), 256.0, "S 乘数 256.0");
    }
    // §2 串逐字节（含空串首字节 0）。
    for (va, txt) in static_strings() {
        let bytes = image_bytes(&img, va, txt.len().max(1) + 1);
        if txt.is_empty() {
            assert_eq!(bytes[0], 0, "空串 {va:#010x} 首字节");
        } else {
            assert_eq!(&bytes[..txt.len()], txt.as_bytes(), "串 {va:#010x}");
            assert_eq!(bytes[txt.len()], 0, "串尾 NUL {va:#010x}");
        }
    }
    // UPKEEP_OBSERVING 全档零字节引用（static §5）。
    assert_eq!(
        byte_count(&img, b"UPKEEP_OBSERVING"),
        0,
        "'UPKEEP_OBSERVING' 全档 0 命中"
    );
    // ── 引用普查（E8／dword 扫描）──
    // tooltip FUN_6f3ac2c0 E8 调用站恰 5（悬停处理＋四读数站）。
    let callers = e8_callers(&img, 0x6f3a_c2c0);
    assert_eq!(callers.len(), 5, "tooltip 调用站 {callers:08x?}");
    let hosts = [
        0x6f3a_7400u32,
        0x6f3b_0e00,
        0x6f3b_1560,
        0x6f3b_3960,
        0x6f3b_4960,
    ];
    for site in &callers {
        assert!(
            hosts.iter().any(|h| in_whole(*h, *site)),
            "tooltip 调用站 {site:#010x} 落宿主"
        );
    }
    // 广播宿主 A FUN_6f356f30 恰 4 宿主；B FUN_6f359b30 恰 1。
    let switch_callers = e8_callers(&img, 0x6f35_6f30);
    assert_eq!(switch_callers.len(), 4);
    for site in &switch_callers {
        assert!(
            [0x6f1c_d100u32, 0x6f35_20f0, 0x6f35_31b0, 0x6f3a_0660]
                .iter()
                .any(|h| in_whole(*h, *site)),
            "广播宿主 A 站 {site:#010x} 落宿主"
        );
    }
    let reb_callers = e8_callers(&img, 0x6f35_9b30);
    assert_eq!(reb_callers.len(), 1);
    assert!(
        in_whole(0x6f67_a2e0, reb_callers[0]),
        "广播宿主 B 站落 FUN_6f67a2e0"
    );
    // 行选择子链：FUN_6f029470 相对引用恰 1（0x6f028034 call→FUN_6f027fb0）；
    // FUN_6f027fb0 调用站恰 1（FUN_6f0297d0）；FUN_6f0297d0 零引用。
    let row_sites = rel_sites(&img, 0x6f02_9470);
    assert_eq!(row_sites, vec![0x6f02_8034]);
    let boot_callers = e8_callers(&img, 0x6f02_7fb0);
    assert_eq!(boot_callers.len(), 1);
    assert!(in_whole(0x6f02_97d0, boot_callers[0]));
    assert!(e8_callers(&img, 0x6f02_97d0).is_empty());
    assert!(dword_refs(&img, 0x6f02_97d0).is_empty());
    // A 表插装链：FUN_6f090d60 E8 恰 1（FUN_6f6e8230）；FUN_6f6e8230 dword 恰 1
    // @0x6f6d81df（push 回调形）。
    let ins_callers = e8_callers(&img, 0x6f09_0d60);
    assert_eq!(ins_callers.len(), 1);
    assert!(in_whole(0x6f6e_8230, ins_callers[0]));
    assert_eq!(dword_refs(&img, 0x6f6e_8230), vec![0x6f6d_81df]);
    // CRT 初始化体（E8 0／dword 恰 1＝初始化表站）。
    assert!(e8_callers(&img, 0x6f00_2a30).is_empty());
    assert_eq!(dword_refs(&img, 0x6f00_2a30), vec![0x6f94_edd4]);
    assert!(e8_callers(&img, 0x6f00_2a50).is_empty());
    assert_eq!(dword_refs(&img, 0x6f00_2a50), vec![0x6f94_edd0]);
    // 两表 ctor（E8/E9 0；dword 恰 1＝初始化体指针站）。
    for (ctor, site) in [(0x6f94_3670u32, 0x6f00_2a3bu32), (0x6f94_3720, 0x6f00_2a5b)] {
        assert!(e8_callers(&img, ctor).is_empty());
        assert!(rel_sites(&img, ctor).is_empty());
        assert_eq!(dword_refs(&img, ctor), vec![site]);
    }
    // 查表原语 745 站；哈希查体恰 7 站落五宿主。
    assert_eq!(
        e8_callers(&img, 0x6f09_0b00).len(),
        745,
        "FUN_6f090b00 E8 调用站 745"
    );
    let hash_hosts = e8_callers(&img, 0x6f06_b030);
    assert_eq!(hash_hosts.len(), 7, "FUN_6f06b030 E8 站 {hash_hosts:08x?}");
    let exp_hosts = [
        0x6f06_0bd0u32,
        0x6f06_6590,
        0x6f09_0b00,
        0x6f09_0d60,
        0x6f09_6ac0,
    ];
    for site in &hash_hosts {
        assert!(
            exp_hosts.iter().any(|h| in_whole(*h, *site)),
            "哈希查体站 {site:#010x} 落宿主"
        );
    }
    // dword refs 计数。
    for (g, n) in [
        (0x6fbb_80e8u32, 2usize),
        (0x6fbb_8110, 2),
        (0x6fbb_8248, 75),
        (0x6fbb_9cfc, 8),
        (0x6fb5_92f4, 3),
    ] {
        assert_eq!(dword_refs(&img, g).len(), n, "dword refs {g:#010x} = {n}");
    }
    // ── minimap ──
    // 世界点选取恰 5 站（含点击体）。
    let pick_callers = e8_callers(&img, bm::PICK_VA);
    assert_eq!(pick_callers.len(), 5);
    assert!(pick_callers.contains(&0x6f3a_4ad1), "点击体站");
    // UI 刷新原语在点击体内恰 2 站。
    let refresh_sites = e8_callers(&img, bm::REFRESH_VA);
    assert!(
        refresh_sites.contains(&0x6f3a_4adf) && refresh_sites.contains(&0x6f3a_4e25),
        "点击体内 2 站"
    );
    // 事件构造体虚表 dword 引用。
    assert_eq!(
        dword_refs(&img, bm::EVT_CLICK_VT),
        vec![0x6f38_3127],
        "ClickEvent vt 引用"
    );
    assert_eq!(
        dword_refs(&img, bm::EVT_DRAG_VT),
        vec![0x6f38_3157, 0x6f3a_3056],
        "DragEvent vt 引用"
    );
    // ── portrait ──
    // Detail 分派体：E8 恰 1（宿主 FUN_6f3a9d20）、dword 0。
    let dispatch_callers = e8_callers(&img, hp::DETAIL_DISPATCH_VA);
    assert_eq!(dispatch_callers.len(), 1);
    assert!(in_whole(hp::PANEL_REFRESH_VA, dispatch_callers[0]));
    assert!(dword_refs(&img, hp::DETAIL_DISPATCH_VA).is_empty());
    // 脏标志写方恰 30 站。
    let dirty_callers = e8_callers(&img, hp::DIRTY_SET_VA);
    assert_eq!(
        dirty_callers.len(),
        hp::DIRTY_SET_CALLERS,
        "选择事件源全集 30 站"
    );
    // 消费体：E8/E9 零、dword 恰 1＝帧回调表站（邻槽含 CMinimap Update）。
    assert!(e8_callers(&img, hp::DIRTY_POLL_VA).is_empty());
    assert!(rel_sites(&img, hp::DIRTY_POLL_VA).is_empty());
    assert_eq!(
        dword_refs(&img, hp::DIRTY_POLL_VA),
        vec![hp::FRAME_CALLBACK_TABLE_SITE]
    );
    assert_eq!(
        u32_at(&img, hp::FRAME_CALLBACK_TABLE_SITE),
        hp::DIRTY_POLL_VA
    );
    let mut has_neighbor = false;
    for k in 1..=8u32 {
        let v_lo = u32_at(&img, hp::FRAME_CALLBACK_TABLE_SITE - 4 * k);
        let v_hi = u32_at(&img, hp::FRAME_CALLBACK_TABLE_SITE + 4 * k);
        has_neighbor |= v_lo == hp::FRAME_CALLBACK_NEIGHBOR || v_hi == hp::FRAME_CALLBACK_NEIGHBOR;
    }
    assert!(has_neighbor, "帧回调表邻槽含 CMinimap Update");
    // 肖像总调度恰 2 宿主。
    let sched_callers = e8_callers(&img, hp::PORTRAIT_SCHED_VA);
    assert_eq!(sched_callers.len(), 2);
    assert!(
        sched_callers
            .iter()
            .all(|s| in_whole(hp::DIRTY_POLL_VA, *s) || in_whole(hp::PORTRAIT_SCHED_OTHER_VA, *s)),
        "总调度宿主"
    );
    // 图标 Update 各恰 3 宿主。
    for icon in [hp::ICON_UPDATE_A_VA, hp::ICON_UPDATE_B_VA] {
        let callers = e8_callers(&img, icon);
        assert_eq!(callers.len(), 3, "图标 Update {icon:#010x}");
        assert!(
            callers
                .iter()
                .all(|s| hp::ICON_UPDATE_HOSTS.iter().any(|h| in_whole(*h, *s))),
            "图标 Update 宿主"
        );
    }
    // 'DisplayEnemyInventory' 全档恰 1。
    assert_eq!(
        byte_count(&img, b"DisplayEnemyInventory"),
        1,
        "'DisplayEnemyInventory' 全档恰 1"
    );
}

/// 全镜像字节模式计数（各节 raw∩virtual 范围）。
fn byte_count(img: &war3::pe::PeImage, pattern: &[u8]) -> usize {
    let mut n = 0usize;
    for sec in img.sections() {
        let len = (sec.raw_size as usize).min(sec.virtual_size as usize);
        if let Some(bytes) = img.read(sec.virtual_address, len) {
            n += bytes
                .windows(pattern.len())
                .filter(|w| *w == pattern)
                .count();
        }
    }
    n
}

fn in_whole(host: u32, site: u32) -> bool {
    WHOLE_PINS
        .iter()
        .any(|&(e, len, _)| e == host && site >= e && site < e + len as u32)
}
