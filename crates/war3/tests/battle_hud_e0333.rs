//! E-0333 落码契约 H1–H21 验收（HUD-W 纯消费写码窗，2026-12-05；零 REA job、
//! 零 War3.exe 启动、零探针改动）。
//!
//! 验收来源＝六摘要（`evidence/summaries/e0333-{hudres,minimap,portrait}_{emu,static}.txt`，
//! LF 归一 sha256 身份钉）。预期值一律自摘要行机械解析；摘要只载计数的随机节
//! 按探针 LCG 镜像输入、以测试侧独立 oracle 对拍（小地图＝float32 单次舍入：
//! f64 宽格式运算后收窄，2p+2≤53 无双舍入；软浮点＝探针整数位级模型的逐式
//! 转录）；调用序列类预期＝探针 oracle 的逐字转录（摘要只列例名）。
//! 占位标签（`[none]`／`[low]`／…）只存在于本测试——H3 验收取 hudres-emu §5
//! 的替身标签面（真键名已由同日增补契约 C2 取证＝R107 `3466dde8`，并经
//! HUD-W2 接入 `game_hud::resources::tooltip_keys`——键名面与增补摘要的
//! 对拍见套件 `battle_hud_e0333b`；upkeep／stations 仍零键名串＝枚举面）。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::game_hud::backdrop::four_state::{self, ControlEnv, ControlState, FrameOp};
use war3::game_hud::backdrop::text_color;
use war3::game_hud::minimap::{self as mm, Mat3, Vec3};
use war3::game_hud::portrait::{
    self as pt, AppearanceDef, DetailOp, FrameFlags, InfoBar, Portrait, SetUnitEnv, SetUnitOp,
    UnitView, Wrapper,
};
use war3::game_hud::resources::alliance::{self, AllianceOp};
use war3::game_hud::resources::chain::{self, Bind, BindOp, ListenerTable, TickPlan};
use war3::game_hud::resources::food_cap::{self, Source};
use war3::game_hud::resources::hover::{self, HoverEnv, HoverOp, ResourceCover};
use war3::game_hud::resources::read_chain;
use war3::game_hud::resources::stations::{self, Station};
use war3::game_hud::resources::tooltip_keys;
use war3::game_hud::resources::upkeep::{self, TextKey, TextPlan};
use war3::game_hud::resources::{divisor_shape, player_state_read, resource_readout};
use war3::world_runtime::attack_tail_slots::{
    hash_4cc, FourccUiDefCache, HASH_4CC_LUT, HASH_4CC_LUT_VA,
};

const DIR: &str = "evidence/summaries/";
const HUDRES_EMU: &str = "e0333-hudres-emu.txt";
const HUDRES_STATIC: &str = "e0333-hudres-static.txt";
const MINIMAP_EMU: &str = "e0333-minimap-emu.txt";
const MINIMAP_STATIC: &str = "e0333-minimap-static.txt";
const PORTRAIT_EMU: &str = "e0333-portrait-emu.txt";
const PORTRAIT_STATIC: &str = "e0333-portrait-static.txt";
/// 六摘要 LF 归一 sha256（验收来源身份钉；E-0333 取证件表）。
const SHA_LF: [(&str, &str); 6] = [
    (
        HUDRES_EMU,
        "a21d8f341b7c89a5358881c83865aab9f16e2b43c8e73fbc39447af0a3a63f09",
    ),
    (
        HUDRES_STATIC,
        "164bae17d257bfc97c6a3ebacc8a9634043e0e426fb1cf31747030cf7674a6ad",
    ),
    (
        MINIMAP_EMU,
        "9a4b265c792ef7131aeb11e7794a9487b0f5b33f1e4f87c167f6733a99a773c8",
    ),
    (
        MINIMAP_STATIC,
        "1d4c4e7c3883cd28df90a8e37156ae35d26c939854fe963f951a50c09c0fbb94",
    ),
    (
        PORTRAIT_EMU,
        "e30b851e0d773fdf0ba4dfbc51dbf60079d0f0de69172a481577d337ccd9ead2",
    ),
    (
        PORTRAIT_STATIC,
        "edd3a544d7421acaf31199aa44790af2545be522e5f4fef5255b89f7976eead0",
    ),
];
/// 三 emu 摘要尾行 `合计：PASS n／FAIL 0`、三 static 摘要尾行 `断言 n/n`。
const EMU_PASS_TOTAL: [(&str, usize); 3] =
    [(HUDRES_EMU, 68), (MINIMAP_EMU, 12), (PORTRAIT_EMU, 13)];
const STATIC_ASSERT_TOTAL: [(&str, usize); 3] = [
    (HUDRES_STATIC, 78),
    (MINIMAP_STATIC, 21),
    (PORTRAIT_STATIC, 34),
];
/// Game.dll 1.27a 基线（三 static 摘要首行 `PASS Game.dll sha256 = …`）。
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

fn hudres() -> &'static str {
    summary(HUDRES_EMU)
}

fn hudres_static() -> &'static str {
    summary(HUDRES_STATIC)
}

fn minimap() -> &'static str {
    summary(MINIMAP_EMU)
}

fn minimap_static() -> &'static str {
    summary(MINIMAP_STATIC)
}

fn portrait() -> &'static str {
    summary(PORTRAIT_EMU)
}

fn portrait_static() -> &'static str {
    summary(PORTRAIT_STATIC)
}

/// 含 `needle` 的唯一 `[PASS] ` 行（emu 摘要）。
fn pass_line<'a>(text: &'a str, needle: &str) -> &'a str {
    let mut found = text
        .lines()
        .filter(|l| l.starts_with("[PASS] ") && l.contains(needle));
    let first = found
        .next()
        .unwrap_or_else(|| panic!("摘要缺含 {needle:?} 的 [PASS] 行"));
    assert!(found.next().is_none(), "含 {needle:?} 的 [PASS] 行不唯一");
    first
}

/// 含 `needle` 的唯一行。
fn line_with<'a>(text: &'a str, needle: &str) -> &'a str {
    let mut found = text.lines().filter(|l| l.contains(needle));
    let first = found
        .next()
        .unwrap_or_else(|| panic!("摘要缺含 {needle:?} 的行"));
    assert!(found.next().is_none(), "含 {needle:?} 的行不唯一");
    first
}

/// 以 `PASS <prefix>` 起首的 static 摘要行（无方括号）。
fn static_line<'a>(text: &'a str, prefix: &str) -> &'a str {
    line_with(text, &format!("PASS {prefix}"))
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

/// 行内 `key` 之后首个 `0x…` 的十六进制值。
fn hex_after(line: &str, key: &str) -> u32 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let rest = &line[at..];
    let start = rest
        .find("0x")
        .unwrap_or_else(|| panic!("锚 {key:?} 后无 0x：{line}"))
        + 2;
    let digits: String = rest[start..]
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    u32::from_str_radix(&digits, 16).unwrap()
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

/// 摘要里 Python 字面量形的极小解析器：`[..]`／`(..)`／`'..'`／`".."`／整数／浮点／名字。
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

fn as_str(l: &Lit) -> &str {
    match l {
        Lit::Str(s) => s,
        other => panic!("非字符串 {other:?}"),
    }
}

fn items(l: &Lit) -> &[Lit] {
    match l {
        Lit::List(v) => v,
        other => panic!("非列表 {other:?}"),
    }
}

fn ints(l: &Lit) -> Vec<i64> {
    items(l).iter().map(as_int).collect()
}

/// `line` 内 `anchor` 之后的首个 Python 字面量（列表或元组）。
fn lit_after(line: &str, anchor: &str) -> Lit {
    let at = line
        .find(anchor)
        .unwrap_or_else(|| panic!("缺锚 {anchor:?}：{line}"))
        + anchor.len();
    let b = line.as_bytes();
    let start = (at..b.len())
        .find(|&i| b[i] == b'[' || b[i] == b'(')
        .unwrap_or_else(|| panic!("锚 {anchor:?} 后无字面量：{line}"));
    parse_lit(line, start)
        .map(|(l, _)| l)
        .unwrap_or_else(|| panic!("字面量解析失败：{line}"))
}

fn pairs(l: &Lit) -> Vec<(i64, i64)> {
    items(l)
        .iter()
        .map(|t| {
            let v = ints(t);
            (v[0], v[1])
        })
        .collect()
}

fn triples(l: &Lit) -> Vec<(i64, i64, i64)> {
    items(l)
        .iter()
        .map(|t| {
            let v = ints(t);
            (v[0], v[1], v[2])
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
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_DLL_SHA,
        "Game.dll sha256 ≠ 基线"
    );
    Some(data)
}

fn u32_at(img: &war3::pe::PeImage, va: u32) -> u32 {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    let b = img
        .read(rva, 4)
        .unwrap_or_else(|| panic!("读 {va:#010x} 失败"));
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ═══════════════════════════
// 验收来源身份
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
    for (rel, n) in STATIC_ASSERT_TOTAL {
        assert!(
            summary(rel).trim_end().ends_with(&format!("断言 {n}/{n}")),
            "{rel} 尾行"
        );
        let l = static_line(summary(rel), "Game.dll sha256 = ");
        assert_eq!(
            l.trim_end_matches('。').rsplit(' ').next(),
            Some(GAME_DLL_SHA),
            "{rel} 目标哈希"
        );
    }
    game_dll();
}

// ═══════════════════════════
// 占位文案表（探针替身标签；键名不入行为码——只在测试内）
// ═══════════════════════════

type Lookup = dyn Fn(TextKey) -> Option<String>;

fn full_table(key: TextKey) -> Option<String> {
    match key {
        TextKey::None => Some("[none]".into()),
        TextKey::Low => Some("[low]".into()),
        TextKey::High => Some("[high]".into()),
        TextKey::HighN(2) => Some("[high2]".into()),
        _ => None,
    }
}

fn no_low_table(key: TextKey) -> Option<String> {
    match key {
        TextKey::None => Some("[none]".into()),
        TextKey::High => Some("[high]".into()),
        TextKey::HighN(2) => Some("[high2]".into()),
        _ => None,
    }
}

fn empty_table(_: TextKey) -> Option<String> {
    None
}

fn high2_only(key: TextKey) -> Option<String> {
    (key == TextKey::HighN(2)).then(|| "[high2]".into())
}

/// 计划→文本（观察者路未触发：名空、容量 0x40）。
fn render(plan: TextPlan, lookup: &Lookup) -> String {
    upkeep::render_plan(plan, lookup, "", 0x40)
}

type Cells = BTreeMap<i32, i32>;

fn cells(entries: &[(i32, i32)]) -> Cells {
    entries.iter().copied().collect()
}

/// 格原值读面（idx→raw）。
fn reader(c: &Cells) -> impl Fn(i32) -> Option<i32> + '_ {
    move |idx| c.get(&idx).copied()
}

/// 读数站环境（探针 §7／§8 同输入：缺省行 1、两源皆空、占位文案表）。
fn station_env<'a>(
    table: &'a mut upkeep::TableCache,
    food: &'a mut food_cap::Cache,
    texts: &'a Lookup,
) -> stations::Env<'a> {
    stations::Env {
        table,
        row_selector: 1,
        sources: upkeep::Sources::EMPTY,
        food,
        food_source: Source::Absent,
        texts,
        observer_name: "",
        name_size: 0x40,
    }
}

fn of(v: i64) -> i32 {
    v as i32
}

// ═══════════════════════════
// H1 读数链
// ═══════════════════════════

#[test]
fn h1_read_chain_matches_summary_vectors() {
    // hudres-emu §1：黄金／木材读原语 12 例（摘要载末 6 例）。
    let l = pass_line(hudres(), "黄金／木材读原语 12 例");
    for (raw, want) in pairs(&lit_after(l, "向零截断：")) {
        assert_eq!(read_chain::read_gold(of(raw)), of(want), "gold raw {raw}");
        assert_eq!(
            read_chain::read_lumber(of(raw)),
            of(want),
            "lumber raw {raw}"
        );
    }
    // §1：FUN_6f1c3360(容器, idx) 7 idx × 9 raw（摘要载 ±21 十四例）。
    let l = pass_line(hudres(), "FUN_6f1c3360(容器, idx)");
    for (idx, raw, want) in triples(&lit_after(l, "9 raw）：")) {
        assert_eq!(
            read_chain::cell_value(of(raw), of(idx)),
            of(want),
            "idx {idx} raw {raw}"
        );
    }
    // 探针 §1 全集镜像（12 raw／7 idx × 9 raw）：期望＝摘要行所述式。
    for raw in [
        0,
        1,
        5,
        9,
        10,
        11,
        99,
        12345,
        0x7FFF_FFFF,
        -0x8000_0000,
        -1,
        -10,
    ] {
        assert_eq!(read_chain::read_gold(raw), raw / 10);
        assert_eq!(read_chain::read_lumber(raw), raw / 10);
    }
    for idx in [0, 1, 2, 3, 4, 13, 14] {
        for raw in [0, 1, 9, 10, 21, -1, -5, -21, 101] {
            let want = if idx == 1 || idx == 2 { raw / 10 } else { raw };
            assert_eq!(
                read_chain::cell_value(raw, idx),
                want,
                "idx {idx} raw {raw}"
            );
        }
    }
    // §1：食物占用读原语＝容器+0x90 格原值（不 /10）；探针 raw 300 ⇒ 300。
    let l = pass_line(hudres(), "食物占用读原语 FUN_6f247d20");
    assert_eq!(hex_after(l, "＝容器"), 0x90);
    assert_eq!(read_chain::FOOD_USED_CELL_OFF, 0x90);
    assert_eq!(read_chain::read_food_used(300), 300);
    assert_eq!(read_chain::read_food_used(-21), -21);

    // hudres-static §7：common.j PLAYER_STATE 十值与字节偏移对合。
    let l = static_line(hudres_static(), "common.j PLAYER_STATE：");
    let (a, b) = l.split_once("（格＝容器+0x40+idx×16 ⇒ ").unwrap();
    let offs: Vec<i64> = b
        .trim_end_matches('）')
        .split('／')
        .map(|t| parse_num(t.trim_start_matches("+")))
        .collect();
    let mut k = 0;
    for tok in a.split('：').nth(1).unwrap().split('、') {
        let (name, value) = tok.split_once('=').unwrap();
        let value = parse_num(value);
        assert_eq!(
            read_chain::cell_offset(value as i32) as i64,
            offs[k],
            "{name}"
        );
        assert_eq!(
            read_chain::player_state_name(value as i32),
            Some(name),
            "{name}"
        );
        k += 1;
    }
    assert_eq!(k, 10);
    assert_eq!(
        [
            read_chain::PS_GAME_RESULT,
            read_chain::PS_GOLD,
            read_chain::PS_LUMBER,
            read_chain::PS_FOOD_CAP,
            read_chain::PS_FOOD_USED,
            read_chain::PS_FOOD_CAP_CEILING,
            read_chain::PS_ALLIED_VICTORY,
            read_chain::PS_OBSERVER,
            read_chain::PS_GOLD_UPKEEP_RATE,
            read_chain::PS_LUMBER_UPKEEP_RATE,
        ],
        [0, 1, 2, 4, 5, 6, 8, 11, 13, 14]
    );
    assert_eq!(read_chain::CELL_BASE_OFF, 0x40);
    assert_eq!(read_chain::CELL_STRIDE, 16);
    assert_eq!(read_chain::CELL_READ_VA, 0x6f03_9860);
    assert_eq!(read_chain::CELL_DIV_VA, 0x6f1c_3360);
    assert_eq!(stations::OBSERVER_CELL_OFF, 0xf0);
    assert_eq!(food_cap::SUPPLY_CELL_OFF, 0x80);
    assert_eq!(food_cap::CEILING_CELL_OFF, 0xa0);
    assert_eq!(food_cap::READ_FOOD_CAP_VA, 0x6f24_7ce0);

    // hudres-static §3a／§3c／§3d 字节钉（偏移常量的出处）。
    for pin in [
        "0x6f247ce0  [函数体 1 处含] lea ecx, [esi + 0x80]",
        "0x6f247ce0  [函数体 1 处含] lea ecx, [esi + 0xa0]",
        "0x6f247ce0  [函数体 1 处含] call 0x6f029ec0",
        "0x6f3beba6  lea ecx, [esi + 0xf0]",
        "0x6f3b0e26  lea ecx, [edi + 0xf0]",
        "0x6f3b0e4c  lea ecx, [edi + 0x50]",
        "0x6f3b15ac  lea ecx, [edi + 0x60]",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// H2 食物上限
// ═══════════════════════════

#[test]
fn h2_food_ceiling_matches_summary_vectors() {
    // hudres-emu §2 头行：缺省表与像内哨兵。
    let head = line_with(hudres(), "缺省表 @0x6f951e90 = ");
    let base = ints(&lit_after(head, "0x6f951e90 = "));
    assert_eq!(base, vec![90, 100]);
    assert_eq!(food_cap::DEFAULT_TABLE, [of(base[0]), of(base[1])]);
    assert_eq!(food_cap::DEFAULT_TABLE_VA, 0x6f95_1e90);
    assert_eq!(int_after(head, "像内哨兵 [0x6fb5930c] = "), -1);
    assert_eq!((food_cap::SENTINEL, food_cap::CACHE_VA), (-1, 0x6fb5_930c));

    // §2：两源皆空 ⇒ 缺省：行选择子 0／2／−1 ⇒ 行 0、1 ⇒ 行 1；缓存＝缺省值。
    let l = pass_line(hudres(), "两源皆空 ⇒ 缺省：行选择子");
    let row0 = int_after(l, "行 0（");
    let row1 = int_after(l, "行 1（");
    assert_eq!((row0, row1), (base[0], base[1]));
    let sel_text = l
        .split_once("行选择子 ")
        .unwrap()
        .1
        .split_once(" ⇒ 行 0（")
        .unwrap()
        .0;
    for sel in sel_text.split('／') {
        let sel = of(parse_num(sel));
        let mut cache = food_cap::Cache::new();
        assert!(!cache.filled());
        assert_eq!(cache.get(sel, Source::Absent), of(row0), "选择子 {sel}");
        assert!(cache.filled());
        assert_eq!(
            cache.get(1, Source::List(&[7])),
            of(row0),
            "已缓存 ⇒ 不再求值"
        );
        cache.reset();
        assert!(!cache.filled());
        assert_eq!(food_cap::default_row(sel), 0);
    }
    let mut cache = food_cap::Cache::new();
    assert_eq!(cache.get(1, Source::Absent), of(row1));
    assert_eq!(cache.value(), of(row1));
    assert_eq!(food_cap::global_ceiling(1, Source::Absent), of(row1));
    assert_eq!(food_cap::default_row(1), 1);
    for sel in [7, 100, -2] {
        assert_eq!(food_cap::default_row(sel), 0, "选择子 {sel}");
    }

    // §2：地图源四例与三路最小。
    let mut n = 0;
    for line in hudres()
        .lines()
        .filter(|l| l.starts_with("[PASS] 地图源 FoodCeiling="))
    {
        let lst: Vec<i32> = ints(&lit_after(line, "FoodCeiling="))
            .iter()
            .map(|&v| of(v))
            .collect();
        let ceiling = of(int_after(line, "全局上限 "));
        let min3 = ints(&lit_after(line, "；"));
        assert_eq!(min3.len(), 3);
        let got = of(int_after(line, ")="));
        let mut cache = food_cap::Cache::new();
        assert_eq!(
            cache.get(0, Source::List(&lst)),
            ceiling,
            "FoodCeiling={lst:?}"
        );
        assert_eq!(
            food_cap::food_cap(of(min3[0]), of(min3[1]), ceiling),
            got,
            "FoodCeiling={lst:?}"
        );
        n += 1;
    }
    assert_eq!(n, 4);
    assert_eq!(food_cap::CLAMP_RANGE, [1, 300]);
    let l = pass_line(hudres(), "min 取三路最小：供给");
    let (supply, ceiling_cell, global, got) = (
        of(int_after(l, "供给 ")),
        of(int_after(l, "上限格 ")),
        of(int_after(l, "全局 ")),
        of(int_after(l, "⇒ ")),
    );
    assert_eq!(food_cap::food_cap(supply, ceiling_cell, global), got);
    assert_eq!(food_cap::food_cap(-5, 7, 3), -5, "负值取最小不变号");

    // hudres-static §6：缺省表字节钉；Game.dll 两 int 字节门（语料在场）。
    let l = static_line(hudres_static(), "维护阈值缺省表 0x6f951e40");
    assert_eq!(ints(&lit_after(l, "食物上限缺省 0x6f951e90")), base);
    if let Some(data) = game_dll() {
        let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
        let mut at = food_cap::DEFAULT_TABLE_VA;
        for want in [90i32, 100] {
            assert_eq!(u32_at(&img, at) as i32, want, "缺省表 {at:#010x}");
            at += 4;
        }
    }
}

// ═══════════════════════════
// H3 维护：阈值表
// ═══════════════════════════

#[test]
fn h3_upkeep_table_matches_summary_vectors() {
    // hudres-emu §3 头行：缺省表两行与像内哨兵。
    let head = line_with(hudres(), "缺省表 @0x6f951e40（2 行 × 10）= ");
    let (a, b) = head.split_once(" ‖ ").unwrap();
    let row0 = ints(&lit_after(a, "= "));
    let row1 = ints(&lit_after(b, ""));
    assert_eq!((row0.len(), row1.len()), (10, 10));
    let want: [[i32; 10]; 2] = [&row0, &row1].map(|r| {
        let v: Vec<i32> = r.iter().map(|&x| of(x)).collect();
        v.try_into().unwrap()
    });
    assert_eq!(upkeep::DEFAULT_TABLE, want);
    assert_eq!(upkeep::DEFAULT_TABLE_VA, 0x6f95_1e40);
    assert_eq!(int_after(head, "像内哨兵 [0x6fb59310] = "), -1);
    assert_eq!((upkeep::SENTINEL, upkeep::CACHE_VA), (-1, 0x6fb5_9310));

    // §3：idx≥10 ⇒ 0 且不触发表装填（哨兵保持 −1）。
    let mut cache = upkeep::TableCache::new();
    assert!(!cache.is_filled());
    for idx in [10, 11, 100, -1] {
        assert_eq!(cache.threshold(idx, 0, upkeep::Sources::EMPTY), 0);
    }
    assert!(!cache.is_filled(), "越界不装填");

    // §3：两源皆空、行选择子五行。
    let mut n = 0;
    for line in hudres()
        .lines()
        .filter(|l| l.starts_with("[PASS] 两源皆空、行选择子"))
    {
        let sel_text = line
            .split_once("行选择子 ")
            .unwrap()
            .1
            .split_once(" ⇒ 缺省行 ")
            .unwrap()
            .0;
        let sel = match sel_text {
            "−1（像内值）" => -1,
            t => of(parse_num(t)),
        };
        let row = int_after(line, "缺省行 ") as usize;
        let mut cache = upkeep::TableCache::new();
        let got: Vec<i32> = (0..10)
            .map(|i| cache.threshold(i, sel, upkeep::Sources::EMPTY))
            .collect();
        assert_eq!(got, upkeep::DEFAULT_TABLE[row], "行选择子 {sel}");
        assert!(cache.is_filled(), "哨兵清、表缓存");
        let shown: Vec<i32> = ints(&lit_after(line, "缺省行 "))
            .iter()
            .map(|&v| of(v))
            .collect();
        assert_eq!(&got[..shown.len()], &shown[..]);
        n += 1;
    }
    assert_eq!(n, 5);
    assert_eq!(upkeep::default_row(1), 1);
    assert_eq!(upkeep::default_row(-1), 0);

    // §3：两源四例（摘要载表前四元；A 有键整体取 A，否则取 B；逐下标越界补 0）。
    type SourceCase = (Option<Vec<i32>>, Option<Vec<i32>>, Vec<i64>, [i32; 6]);
    let cases: [SourceCase; 4] = [
        // A=[7,8,9]、B=[1,2,3]：B 不参与（排除逐下标回退）。
        (
            Some(vec![7, 8, 9]),
            Some(vec![1, 2, 3]),
            vec![7, 8, 9, 0],
            [0; 6],
        ),
        // A 空、B 八个 10000：摘要载前四元；后六元＝探针 oracle [10000;4]+[0,0]。
        (
            None,
            Some(vec![10000; 8]),
            vec![10000; 4],
            [10000, 10000, 10000, 10000, 0, 0],
        ),
        (Some(vec![5]), None, vec![5, 0, 0, 0], [0; 6]),
        // A 异键（该源不含本键）＝缺席。
        (None, Some(vec![4, 5]), vec![4, 5, 0, 0], [0; 6]),
    ];
    let mut lines = hudres().lines().filter(|l| l.starts_with("[PASS] 源 A="));
    for (a, b, shown, tail) in cases {
        let line = lines.next().expect("两源例行");
        assert_eq!(ints(&lit_after(line, "表 = ")), shown, "{line}");
        let sources = upkeep::Sources {
            first: a.as_deref(),
            second: b.as_deref(),
        };
        let got = upkeep::fill_table(-1, sources);
        let mut want: Vec<i32> = shown.iter().map(|&v| of(v)).collect();
        want.extend_from_slice(&tail);
        assert_eq!(got.as_slice(), want.as_slice(), "{line}");
        // 经缓存体读取＝同表且装填一次。
        let mut cache = upkeep::TableCache::new();
        let via: Vec<i32> = (0..10).map(|i| cache.threshold(i, -1, sources)).collect();
        assert_eq!(via.as_slice(), want.as_slice());
        assert!(cache.is_filled());
        assert_eq!(cache.table, got);
        cache.reset();
        assert!(!cache.is_filled());
    }
    assert!(lines.next().is_none());

    // 字节钉与 Game.dll 缺省表字节门。
    assert!(hudres_static().contains("0x6f02ac0c  cmp dword ptr [0x6fb59310], -1"));
    assert!(hudres_static().contains("0x6f02b33f  mov dword ptr [0x6fb59310], 0xffffffff"));
    if let Some(data) = game_dll() {
        let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
        let mut at = upkeep::DEFAULT_TABLE_VA;
        for row in upkeep::DEFAULT_TABLE {
            for want in row {
                assert_eq!(u32_at(&img, at) as i32, want, "缺省表 {at:#010x}");
                at += 4;
            }
        }
    }
}

// ═══════════════════════════
// H3 维护：档位
// ═══════════════════════════

/// 探针 `m_tier`（测试侧独立 oracle）。
fn oracle_tier(t: &[i32], used: i32) -> i32 {
    let value = |i: usize| t.get(i).copied().unwrap_or(0);
    let mut i = 0;
    if value(0) == 0 {
        return 1;
    }
    loop {
        if value(i) >= used {
            return i as i32 + 1;
        }
        i += 1;
        if value(i) == 0 {
            return i as i32 + 1;
        }
    }
}

#[test]
fn h3_upkeep_tier_matches_summary_vectors() {
    // hudres-emu §4：缺省两行 × 11 个占用值（摘要载十例 (t0, t1, used, tier)）。
    let l = pass_line(hudres(), "缺省两行 × 11 个占用值与模型一致");
    let lit = lit_after(l, "一致：");
    let rows = items(&lit);
    assert_eq!(rows.len(), 10);
    for r in rows {
        let v = ints(r);
        let mut table = [10000; 10];
        table[0] = of(v[0]);
        table[1] = of(v[1]);
        let (used, want) = (of(v[2]), of(v[3]));
        assert_eq!(upkeep::tier(&table, used), want, "{v:?}");
        assert_eq!(oracle_tier(&table, used), want, "oracle {v:?}");
    }
    // 探针全集镜像：缺省两行 × 11 个占用值＝探针模型一致。
    for (sel, table) in [
        (1, upkeep::DEFAULT_TABLE[1]),
        (-1i32, upkeep::DEFAULT_TABLE[0]),
    ] {
        let mut cache = upkeep::TableCache::new();
        assert_eq!(cache.threshold(0, sel, upkeep::Sources::EMPTY), table[0]);
        for used in [0, 40, 41, 50, 51, 70, 71, 80, 81, 10000, 10001] {
            assert_eq!(
                upkeep::tier(&cache.table, used),
                oracle_tier(&table, used),
                "行 {sel:#x} 占用 {used}"
            );
        }
    }
    // §4：地图表 [10000×8]＋越界补 0。
    let l = pass_line(hudres(), "地图表 [10000×8]＋越界补 0");
    let used_text = l
        .split_once("占用 ")
        .unwrap()
        .1
        .split_once(" ⇒ 档 1")
        .unwrap()
        .0;
    let mut map = [0; 10];
    map[..8].fill(10000);
    for t in used_text.split('／') {
        let used = of(parse_num(t));
        assert_eq!(upkeep::tier(&map, used), 1, "占用 {used}");
        assert_eq!(oracle_tier(&map, used), 1);
    }
    let (t9, t9b) = (of(int_after(l, "10001 ⇒ ")), of(int_after(l, "20000 ⇒ ")));
    assert_eq!(
        (upkeep::tier(&map, 10001), upkeep::tier(&map, 20000),),
        (t9, t9b)
    );
    assert_eq!(
        (oracle_tier(&map, 10001), oracle_tier(&map, 20000)),
        (t9, t9b)
    );

    // §4：门＝本机容器 +0xf0 OBSERVER 格（0 读本机、≠0 读观察槽）。
    let l = pass_line(hudres(), "门=0 ⇒ 本机容器");
    let (local_tier, observed_tier) = (
        of(int_after(l, "占用 5 ⇒ 档 ")),
        of(int_after(l, "占用 60 ⇒ 档 ")),
    );
    let (obs, used) = (read_chain::PS_OBSERVER, read_chain::PS_FOOD_USED);
    let (gate_off, gate_on) = (cells(&[(obs, 0), (used, 5)]), cells(&[(obs, 1), (used, 5)]));
    let other = cells(&[(used, 60)]);
    let (gate_off, gate_on, other) = (reader(&gate_off), reader(&gate_on), reader(&other));
    let mut cache = upkeep::TableCache::new();
    let got_local = upkeep::station_tier(&gate_off, None, &mut cache, 0, upkeep::Sources::EMPTY);
    let got_observed = upkeep::station_tier(
        &gate_on,
        Some(&other),
        &mut cache,
        0,
        upkeep::Sources::EMPTY,
    );
    assert_eq!(
        (got_local, got_observed),
        (Some(local_tier), Some(observed_tier))
    );
    // 门=0 时即便给了观察槽容器也读本机容器。
    assert_eq!(
        upkeep::station_tier(
            &gate_off,
            Some(&other),
            &mut cache,
            0,
            upkeep::Sources::EMPTY
        ),
        Some(local_tier),
        "门=0 ⇒ 本机容器"
    );
    let no_gate = cells(&[(used, 5)]);
    assert!(
        upkeep::station_tier(
            &reader(&no_gate),
            Some(&other),
            &mut cache,
            0,
            upkeep::Sources::EMPTY
        )
        .is_none(),
        "观察槽≠本机而门格缺席＝结构化缺席"
    );
    assert_eq!(upkeep::TIER_VA, 0x6f3b_eb90);
    assert_eq!(upkeep::TEXT_VA, 0x6f3b_ec10);
    assert_eq!(upkeep::TEXT_JUMP_TABLE_VA, 0x6f3b_eda4);
    assert_eq!(upkeep::TABLE_VA, 0x6f02_ac00);
}

// ═══════════════════════════
// H3 维护：文案查表链（枚举输出；零键名串）
// ═══════════════════════════

#[test]
fn h3_upkeep_text_plan_matches_summary_vectors() {
    // hudres-emu §5：全表分支与缺第二键的表。
    let l = pass_line(hudres(), "18 例与模型一致；全表：");
    let (full, _no_low) = l.split_once("；缺 UPKEEP_LOW 的表：").unwrap();
    let map = full.split_once("全表：").unwrap().1;
    for tok in map.split('、') {
        let (tiers, want) = tok.split_once("→").unwrap();
        let want = want.trim_matches('"');
        for t in tiers.trim_start_matches("档 ").split('/') {
            let tier = of(parse_num(t));
            assert_eq!(
                render(
                    upkeep::text_plan(tier, false, |k| full_table(k).is_some()),
                    &full_table
                ),
                want,
                "档 {tier}"
            );
        }
    }
    let (low_tier, high_tier) = (2, 7);
    assert_eq!(
        render(
            upkeep::text_plan(low_tier, false, |k| no_low_table(k).is_some()),
            &no_low_table
        ),
        "",
        "缺第二键的表：档 2 ⇒ 空串"
    );
    assert_eq!(
        render(
            upkeep::text_plan(high_tier, false, |k| no_low_table(k).is_some()),
            &no_low_table
        ),
        "[high] 5",
        "缺第二键的表：档 7 ⇒ 「第三键＋空格＋5」"
    );
    // 探针 §5 全 18 例镜像（三表 × 六档）：期望＝探针 `m_upkeep_text`。
    let lookups: [&Lookup; 3] = [&full_table, &no_low_table, &empty_table];
    for lookup in lookups {
        let has = |k: TextKey| lookup(k).is_some();
        for tier in [0, 1, 2, 3, 4, 7] {
            let want = match tier {
                0 | 1 => lookup(TextKey::None).unwrap_or_default(),
                2 => lookup(TextKey::Low).unwrap_or_default(),
                3 => lookup(TextKey::High).unwrap_or_default(),
                _ => lookup(TextKey::HighN((tier - 2) as u32)).unwrap_or_else(|| {
                    format!("{} {}", lookup(TextKey::High).unwrap_or_default(), tier - 2)
                }),
            };
            assert_eq!(
                render(upkeep::text_plan(tier, false, has), lookup),
                want,
                "档 {tier}"
            );
        }
    }
    // §5：本地化表空。
    let l = pass_line(hudres(), "本地化表空：档 0..3");
    let lit = lit_after(l, "」：");
    let empty_rows = items(&lit);
    for row in empty_rows {
        let item = items(row);
        let tier = of(as_int(&item[0]));
        let want = as_str(&item[1]).to_string();
        assert_eq!(
            render(
                upkeep::text_plan(tier, false, |_: TextKey| false),
                &empty_table
            ),
            want,
            "档 {tier}"
        );
        assert_eq!(
            upkeep::text_plan(tier, false, |_: TextKey| false),
            if tier <= 3 {
                TextPlan::Text(upkeep::text_key(tier))
            } else {
                TextPlan::HighTextThenNumber((tier - 2) as u32)
            },
            "档 {tier} 计划"
        );
    }
    assert_eq!(empty_rows.len(), 7);
    assert_eq!(
        (0..=3).map(upkeep::text_key).collect::<Vec<_>>(),
        [TextKey::None, TextKey::None, TextKey::Low, TextKey::High]
    );
    // §5：第四键在表 ⇒ 档 4 取该键文本（不再追加）。
    pass_line(
        hudres(),
        "键 UPKEEP_HIGH2 在表 ⇒ 档 4 取该键文本（不再追加）",
    );
    assert_eq!(
        render(
            upkeep::text_plan(4, false, |k| high2_only(k).is_some()),
            &high2_only
        ),
        "[high2]"
    );
    assert_eq!(
        upkeep::text_plan(4, false, |k| high2_only(k).is_some()),
        TextPlan::Text(TextKey::HighN(2))
    );

    // §5：观察者路（名截断到容量 −1；空名 ⇒ 单空格）。
    let l = pass_line(hudres(), "观察者路：FUN_6f2a2540");
    let name = l
        .split_once("名 \"")
        .unwrap()
        .1
        .split_once("\" 容量 ")
        .unwrap()
        .0
        .to_string();
    let size = int_after(l, "容量 ") as usize;
    let truncated = l
        .split_once("缓冲 '")
        .unwrap()
        .1
        .split_once('\'')
        .unwrap()
        .0
        .to_string();
    let empty = l
        .split_once("空名 ⇒ '")
        .unwrap()
        .1
        .split_once('\'')
        .unwrap()
        .0
        .to_string();
    assert_eq!(
        upkeep::observer_name_text(&name, size),
        truncated,
        "名 {name:?} 容量 {size}"
    );
    assert_eq!(upkeep::observer_name_text("", size), empty);
    assert_eq!(
        upkeep::observer_name_text("abcdef", 1),
        "",
        "容量 1 ⇒ 零字节"
    );
    assert_eq!(
        upkeep::text_plan(2, true, |_: TextKey| false),
        TextPlan::ObserverName,
        "门≠0 ⇒ 观察者路（先于档位分支）"
    );
    assert_eq!(
        upkeep::render_plan(TextPlan::ObserverName, &empty_table, "", 0x40),
        upkeep::observer_name_text("", 0x40)
    );
    assert_eq!(
        upkeep::render_plan(TextPlan::ObserverName, &empty_table, "PlayerNine", 9),
        "PlayerNi"
    );
    assert_eq!(upkeep::OBSERVER_SPACE_VA, 0x6f96_5c00);
    assert_eq!(upkeep::NAME_TRUNC_CALL_VA, 0x6f3b_eca3);

    // 红线解除（依据：增补契约 C2 取证四键族，R107 `3466dde8`；HUD-W2 消费
    // ——键名面落 `game_hud/resources/tooltip_keys.rs`，upkeep／stations
    // 仍零键名串＝枚举面）。正面断言＝键名恰为 C2 四键族（档 0/1→
    // UPKEEP_NONE、2→UPKEEP_LOW、3→UPKEEP_HIGH、≥4→UPKEEP_HIGH%d
    // ×(档−2)）；与摘要逐字对拍详 `battle_hud_e0333b::
    // c2_key_names_match_summary_pins`（tooltip-static §2 逐字节）。
    assert_eq!(
        (0..=3).map(upkeep::text_key).collect::<Vec<_>>(),
        [TextKey::None, TextKey::None, TextKey::Low, TextKey::High,]
    );
    for (tier, n) in [(4u32, 2u32), (7, 5), (9, 7)] {
        assert_eq!(
            tooltip_keys::key_name(TextKey::HighN(n)),
            format!("UPKEEP_HIGH{n}"),
            "档 {tier} 第四键族构造（tooltip-static §2 钉）"
        );
    }
}

// ═══════════════════════════
// H6 联盟槽
// ═══════════════════════════

#[test]
fn h6_alliance_matches_summary_vectors() {
    // hudres-emu §6：setter 次序与帧偏移。
    let l = pass_line(hudres(), "setter：amt≠0 ⇒");
    assert!(l.contains("点击音→槽累加→全局累加→整数写帧（黄金帧 +0x1a0／木材帧 +0x1a4）"));
    assert!(l.contains("amt=0 ⇒ 全不做"));
    assert_eq!(alliance::TEXT_FRAME_OFF, [0x1a0, 0x1a4]);
    let mut slot = alliance::Slot::new(100, 500);
    let mut global = alliance::Global::default();
    let mut out = Vec::new();
    alliance::setter(alliance::Kind::Gold, &mut slot, &mut global, 250, &mut out);
    alliance::setter(alliance::Kind::Gold, &mut slot, &mut global, 0, &mut out);
    alliance::setter(
        alliance::Kind::Lumber,
        &mut slot,
        &mut global,
        -30,
        &mut out,
    );
    assert_eq!(slot.accum, [250, -30], "槽累加（探针 +0x17c／+0x180）");
    assert_eq!(global.accum, [250, -30]);
    assert_eq!(
        out,
        vec![
            AllianceOp::Click,
            AllianceOp::SetIntText {
                frame_off: 0x1a0,
                value: 250,
            },
            AllianceOp::Click,
            AllianceOp::SetIntText {
                frame_off: 0x1a4,
                value: -30,
            },
        ]
    );
    alliance::clear_accumulators(&mut global);
    assert_eq!(global.accum, [0, 0], "0x6f38f9b0：两累加域清零");
    pass_line(hudres(), "0x6f38f9b0：两累加域清零");
    assert_eq!(alliance::ACCUMULATOR_RESET_VA, 0x6f38_f9b0);
    assert_eq!(alliance::SETTER_VA, [0x6f38_d250, 0x6f38_d400]);
    assert_eq!(alliance::CLAMP_ARM_VA, 0x6f3a_5820);
    assert_eq!(alliance::RESET_VA, 0x6f38_f820);

    // §6：钳制臂九例（末例 kind 2＝返回 1 无动作）。cap＝本机玩家槽记录经
    // FUN_6f1c3360 的黄金／木材格读（探针：原值 1000／2000 ⇒ cap 100／200）。
    let l = pass_line(hudres(), "钳制臂 9 例");
    let lit = lit_after(l, "返回 1 无动作：");
    let rows = items(&lit);
    assert_eq!(rows.len(), 9);
    for (k, r) in rows.iter().enumerate() {
        let f = items(r);
        assert_eq!(f.len(), 6, "{r:?}");
        let (kind, plus, key, acc, gacc) = (
            of(as_int(&f[0])),
            as_int(&f[1]),
            as_int(&f[2]),
            of(as_int(&f[3])),
            of(as_int(&f[4])),
        );
        let mut slot = alliance::Slot::new(100, 500);
        let mut global = alliance::Global { accum: [gacc; 2] };
        slot.accum = [acc; 2];
        let mut out = Vec::new();
        if k < 8 {
            let want = of(as_int(&f[5]));
            let raw = [1000, 2000][kind as usize];
            let ret = alliance::clamp_arm(
                kind,
                plus != 0,
                key != 0,
                &mut slot,
                &mut global,
                &[raw, raw],
                &mut out,
            );
            assert_eq!(ret, 1, "{r:?}");
            assert_eq!(slot.accum[kind as usize] - acc, want, "{r:?}");
            assert_eq!(global.accum[kind as usize], gacc + want, "{r:?}");
            let mut want_ops = vec![AllianceOp::KeyStateQuery(1)];
            if want != 0 {
                want_ops.extend([
                    AllianceOp::Click,
                    AllianceOp::SetIntText {
                        frame_off: alliance::TEXT_FRAME_OFF[kind as usize],
                        value: acc + want,
                    },
                ]);
            }
            assert_eq!(out, want_ops, "{r:?}");
        } else {
            // 末例：kind 2 ⇒ 返回 1 无动作（第六项为文字注记）。
            assert_eq!((kind, as_str(&f[5])), (2, "ret 1 无动作"));
            let ret = alliance::clamp_arm(
                kind,
                true,
                false,
                &mut slot,
                &mut global,
                &[1000, 1000],
                &mut out,
            );
            assert_eq!((ret, slot.accum), (1, [7, 7]));
            assert_eq!(out, vec![AllianceOp::KeyStateQuery(1)]);
        }
    }
    // §6：步长 0／0 ⇒ amt 0 ⇒ setter 即返。
    pass_line(
        hudres(),
        "步长 0／0（地图 TradingIncSmall=TradingIncLarge=0）⇒ amt 0 ⇒ setter 即返",
    );
    let mut slot = alliance::Slot::new(0, 0);
    let mut global = alliance::Global { accum: [7, 7] };
    slot.accum = [7, 7];
    let mut out = Vec::new();
    let ret = alliance::clamp_arm(
        0,
        true,
        false,
        &mut slot,
        &mut global,
        &[1000, 1000],
        &mut out,
    );
    assert_eq!((ret, slot.accum, global.accum), (1, [7, 7], [7, 7]));
    assert_eq!(out, vec![AllianceOp::KeyStateQuery(1)]);
    // 钳制式独立点：先下界（不为负）后上限（不超过 cap）。
    assert_eq!(alliance::clamp_amount(30, 30, 100, 100, false), -30);
    assert_eq!(alliance::clamp_amount(250, 300, 100, 100, false), -200);
    assert_eq!(alliance::clamp_amount(0, 950, 100, 100, true), -850);
    assert_eq!(alliance::clamp_amount(0, 0, 100, 500, true), 100);

    // §6：复位＝两 setter(−槽累加)。
    pass_line(
        hudres(),
        "复位 FUN_6f38f820：两 setter(−槽累加) ⇒ 槽与全局同归零、两帧文本置 0",
    );
    let mut slot = alliance::Slot::new(100, 500);
    let mut global = alliance::Global { accum: [40, 40] };
    slot.accum = [40, 40];
    let mut out = Vec::new();
    alliance::reset(&mut slot, &mut global, &mut out);
    assert_eq!((slot.accum, global.accum), ([0, 0], [0, 0]));
    let texts: Vec<_> = out
        .iter()
        .filter_map(|o| match o {
            AllianceOp::SetIntText { frame_off, value } => Some((*frame_off, *value)),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec![(0x1a0, 0), (0x1a4, 0)]);
    assert_eq!(alliance::SLOT_ACCUM_OFF, [0x17c, 0x180]);
    assert_eq!(alliance::STEP_OFF, [0x168, 0x16c]);

    // hudres-static §4：两累加域 dword 引用全集恰三处（角色表）。
    for (va, hosts, arm_site) in [
        (
            "[0x6fbe6574]",
            ["FUN_6f38d250", "FUN_6f38f9b0", "FUN_6f3a5820"],
            "0x6f3a591a",
        ),
        (
            "[0x6fbe6578]",
            ["FUN_6f38d400", "FUN_6f38f9b0", "FUN_6f3a5820"],
            "0x6f3a58b7",
        ),
    ] {
        let refs: Vec<(String, String)> = hudres_static()
            .lines()
            .filter(|l| l.trim_start().starts_with("0x") && l.contains("宿主 ") && l.contains(va))
            .map(|l| {
                let t = l.trim();
                let site = t.split_whitespace().next().unwrap().to_string();
                let host = t
                    .split_once("宿主 ")
                    .unwrap()
                    .1
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .to_string();
                (site, host)
            })
            .collect();
        assert_eq!(
            refs.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(),
            hosts,
            "{va} 引用宿主"
        );
        assert_eq!(refs[2].0, arm_site, "{va} 钳制臂读站");
        let head = static_line(
            hudres_static(),
            &format!(
                "联盟{}累加域 {va}：全镜像 dword 引用恰 3 处",
                if va.ends_with("74]") {
                    "黄金"
                } else {
                    "木材"
                }
            ),
        );
        assert!(head.contains("setter 累加、清零体、钳制臂读"), "{head}");
    }
    assert_eq!(alliance::GLOBAL_ACCUMULATOR_VA, [0x6fbe_6574, 0x6fbe_6578]);
    assert_eq!(alliance::CLAMP_ARM_READ_SITES, [0x6f3a_591a, 0x6f3a_58b7]);
    assert_eq!(
        alliance::ACCUMULATOR_WRITE_SITES,
        [[0x6f38_d26b, 0x6f38_f9b2], [0x6f38_d41b, 0x6f38_f9bc],]
    );
    // static §3g：复位体两 setter 调用钉、钳制臂键态查询在前。
    for pin in [
        "0x6f38f820  [函数体 1 处含] mov eax, dword ptr [esi + 0x17c]",
        "0x6f38f820  [函数体 1 处含] call 0x6f38d250",
        "0x6f38f820  [函数体 1 处含] mov eax, dword ptr [esi + 0x180]",
        "0x6f38f820  [函数体 1 处含] call 0x6f38d400",
        "0x6f3a5827  mov ecx, 1",
        "0x6f3a582c  call 0x6f0576f0",
        "0x6f3a583d  mov eax, dword ptr [esi + 0x168]",
        "0x6f3a585b  movzx eax, word ptr [ecx + 0x28]",
        "0x6f3a5860  call 0x6f1c3330",
        "0x6f3a5939  ret 8",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// H4 读数站
// ═══════════════════════════

/// E-0333 §7 单站向量。稀疏快照是客户端的缺值边界，不假设原版格初值。
#[test]
fn h4_partial_frames_preserve_independent_text_and_food_color() {
    use read_chain::{
        PS_FOOD_CAP, PS_FOOD_CAP_CEILING, PS_FOOD_USED, PS_GOLD, PS_LUMBER, PS_OBSERVER,
    };
    pass_line(hudres(), "门=0：黄金 \"1234\"");
    pass_line(hudres(), "占用 60 > 上限 50");
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let mut env = station_env(&mut table, &mut food, &full_table);
    let partial = cells(&[
        (PS_OBSERVER, 0),
        (PS_GOLD, 12345),
        (PS_LUMBER, 250),
        (PS_FOOD_USED, 30),
    ]);
    let frames = stations::read_frames(&reader(&partial), None, &mut env);
    assert_eq!(
        frames.texts.each_ref().map(|s| s.as_deref()),
        [Some("1234"), Some("25"), Some("[none]"), None]
    );
    assert_eq!(frames.food_color, None);
    assert!(stations::readout(&reader(&partial), None, &mut env).is_none());

    let over = cells(&[
        (PS_OBSERVER, 0),
        (PS_FOOD_USED, 60),
        (PS_FOOD_CAP, 50),
        (PS_FOOD_CAP_CEILING, 100),
    ]);
    let frames = stations::read_frames(&reader(&over), None, &mut env);
    assert_eq!(frames.texts[0..2], [None, None]);
    assert_eq!(frames.texts[3].as_deref(), Some("60/50"));
    assert_eq!(frames.food_color, Some(0xffff0000));
}

#[test]
fn h4_partial_frames_respect_observer_gate() {
    use read_chain::{PS_GOLD, PS_OBSERVER};
    pass_line(hudres(), "本机观察者门≠0 ⇒ 四站改读观察槽容器");
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let mut env = station_env(&mut table, &mut food, &full_table);
    let local = cells(&[(PS_OBSERVER, 1), (PS_GOLD, 12345)]);
    let other = cells(&[(PS_GOLD, 7000)]);
    assert_eq!(
        stations::read_frames(&reader(&other), None, &mut env),
        stations::FrameReadout::default()
    );
    assert_eq!(
        stations::read_frames(&reader(&local), None, &mut env),
        stations::FrameReadout::default()
    );
    let frames = stations::read_frames(&reader(&local), Some(&reader(&other)), &mut env);
    assert_eq!(frames.texts, [Some("700".to_string()), None, None, None]);
}

#[test]
fn h4_stations_match_summary_vectors() {
    let (gold, lumber, used, supply, ceiling, obs) = (
        read_chain::PS_GOLD,
        read_chain::PS_LUMBER,
        read_chain::PS_FOOD_USED,
        read_chain::PS_FOOD_CAP,
        read_chain::PS_FOOD_CAP_CEILING,
        read_chain::PS_OBSERVER,
    );
    let normal = pass_line(hudres(), "门=0：黄金 \"1234\"");
    let white_hex = u32::from_str_radix(
        normal
            .split_once("白（0x")
            .unwrap()
            .1
            .split_once('）')
            .unwrap()
            .0,
        16,
    )
    .unwrap();
    let over = pass_line(hudres(), "占用 60 > 上限 50");
    let over_hex = u32::from_str_radix(
        over.split_once("红（0x")
            .unwrap()
            .1
            .split_once('）')
            .unwrap()
            .0,
        16,
    )
    .unwrap();
    assert_eq!(
        (stations::COLOR_NORMAL, stations::COLOR_OVER),
        (white_hex, over_hex)
    );
    assert_eq!(stations::FMT_UNIT, "%u");
    assert_eq!(stations::FMT_PAIR, "%u/%u");
    assert_eq!(stations::TEXT_FRAME_OFF, [0x124, 0x128, 0x12c, 0x130]);
    assert_eq!(
        stations::STATION_VA,
        [0x6f3b_0e00, 0x6f3b_1560, 0x6f3b_3960, 0x6f3b_4960]
    );

    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let t = |l: &str, anchor: &str| -> (Vec<String>, u32) {
        let lit = lit_after(l, anchor);
        let it = items(&lit);
        (
            it[..it.len() - 1]
                .iter()
                .map(|x| as_str(x).to_string())
                .collect(),
            as_int(&it[it.len() - 1]) as u32,
        )
    };
    // 门=0：四站读本机容器。
    let (texts, color) = t(normal, "= 100：");
    let c0 = cells(&[
        (obs, 0),
        (gold, 12345),
        (lumber, 250),
        (used, 30),
        (supply, 50),
        (ceiling, 100),
    ]);
    let ro = {
        let mut env = station_env(&mut table, &mut food, &full_table);
        stations::readout(&reader(&c0), None, &mut env).expect("本机容器全格在域")
    };
    assert_eq!(
        (
            ro.gold.clone(),
            ro.lumber.clone(),
            ro.food.clone(),
            ro.upkeep.clone(),
            ro.food_color
        ),
        (
            texts[0].clone(),
            texts[1].clone(),
            texts[2].clone(),
            texts[3].clone(),
            color
        ),
        "{normal}"
    );
    assert_eq!(ro.upkeep_tier, 1);
    assert_eq!(food.value(), 100, "全局上限取缺省行 1 = 100（缓存）");
    let mut env = station_env(&mut table, &mut food, &full_table);
    // 上限 0 ⇒ 食物文案 "%u"（仅占用）、白色；占用 60 ⇒ 维护档 2。
    let l = pass_line(hudres(), "上限 0 ⇒ 食物文案");
    let (texts, color) = t(l, "维护档 2：");
    let c0 = cells(&[
        (obs, 0),
        (gold, 12345),
        (lumber, 250),
        (used, 60),
        (supply, 0),
        (ceiling, 0),
    ]);
    let ro = stations::readout(&reader(&c0), None, &mut env).unwrap();
    assert_eq!(
        (ro.food.clone(), ro.upkeep.clone(), ro.food_color),
        (texts[0].clone(), texts[1].clone(), color)
    );
    assert_eq!(ro.upkeep_tier, 2);
    // 占用 60 > 上限 50 ⇒ 红。
    let (texts, color) = t(over, "红（0xffff0000）：");
    let c0 = cells(&[
        (obs, 0),
        (gold, 12345),
        (lumber, 250),
        (used, 60),
        (supply, 50),
        (ceiling, 100),
    ]);
    let ro = stations::readout(&reader(&c0), None, &mut env).unwrap();
    assert_eq!(
        (ro.food.clone(), ro.upkeep.clone(), ro.food_color),
        (texts[0].clone(), texts[1].clone(), color)
    );
    // 门≠0 ⇒ 四站改读观察槽容器；维护文案走观察者路（空名 ⇒ 单空格）。
    let l = pass_line(hudres(), "本机观察者门≠0 ⇒ 四站改读观察槽容器");
    let (texts, color) = t(l, "单空格）：");
    let local = cells(&[(obs, 1)]);
    let other = cells(&[
        (gold, 7000),
        (lumber, 300),
        (used, 5),
        (supply, 100),
        (ceiling, 100),
    ]);
    let (local, other) = (reader(&local), reader(&other));
    let ro = stations::readout(&local, Some(&other), &mut env).unwrap();
    assert_eq!(
        (
            ro.gold.clone(),
            ro.lumber.clone(),
            ro.food.clone(),
            ro.upkeep.clone(),
            ro.food_color
        ),
        (
            texts[0].clone(),
            texts[1].clone(),
            texts[2].clone(),
            texts[3].clone(),
            color
        )
    );
    // 观察者路有名：截断到容量 −1（§5）。
    env.observer_name = "PlayerNine";
    env.name_size = 9;
    let ro = stations::readout(&local, Some(&other), &mut env).unwrap();
    assert_eq!(ro.upkeep, "PlayerNi");
    env.observer_name = "";
    env.name_size = 0x40;
    // 负值经 "%u" 按 u32 打印（格式串语义）：trunc0(−10/10)=−1。
    let neg = cells(&[
        (obs, 0),
        (gold, -10),
        (lumber, 25),
        (used, 0),
        (supply, 0),
        (ceiling, 0),
    ]);
    let ro = stations::readout(&reader(&neg), None, &mut env).unwrap();
    assert_eq!((ro.gold.as_str(), ro.lumber.as_str()), ("4294967295", "2"));
    // 缺格＝结构化缺席（不猜 0）。
    assert!(stations::readout(&reader(&cells(&[(gold, 5)])), None, &mut env).is_none());

    // 悬停旗＋维护盖 ⇒ 仅维护站重建 tooltip（构建体阻塞——只落触发条件）。
    let l = pass_line(hudres(), "悬停旗 +0x158=0 ⇒ 不建 tooltip");
    assert!(l.contains("=1 且 +0x15c==维护盖 ⇒ 仅维护站重建 tooltip(资源条, 该盖)"));
    assert_eq!(
        (stations::HOVER_FLAG_OFF, stations::HOVER_COVER_OFF),
        (0x158, 0x15c)
    );
    assert_eq!(Station::Upkeep.cover_off(), Some(0x13c));
    assert_eq!(Station::Gold.cover_off(), Some(0x134));
    assert_eq!(Station::Lumber.cover_off(), Some(0x138));
    assert_eq!(
        Station::Food.cover_off(),
        None,
        "食物站比对槽未字节钉（不猜）"
    );
    assert!(!stations::tooltip_rebuild(0, 0x5151, 0x5151), "旗 0 ⇒ 不建");
    assert!(stations::tooltip_rebuild(1, 0x5151, 0x5151));
    assert!(
        !stations::tooltip_rebuild(1, 0x5151, 0x5152),
        "悬停盖非本站盖"
    );
    // 字节钉：四站门／帧槽／双色（static §3d）。
    for pin in [
        "0x6f3b0e26  lea ecx, [edi + 0xf0]",
        "0x6f3b0e7c  mov ecx, dword ptr [esi + 0x124]",
        "0x6f3b0e89  call 0x6f0c1020",
        "0x6f3b0e8e  cmp dword ptr [esi + 0x158], 0",
        "0x6f3b0e9d  cmp eax, dword ptr [esi + 0x134]",
        "0x6f3b15dc  mov ecx, dword ptr [esi + 0x128]",
        "0x6f3b15fd  cmp eax, dword ptr [esi + 0x138]",
        "0x6f3b3a09  mov dword ptr [ebp - 0x4c], 0xffff0000",
        "0x6f3b3a15  mov dword ptr [ebp - 0x48], 0xffffffff",
        "0x6f3b4986  mov ecx, dword ptr [esi + 0x12c]",
        "0x6f3b49a4  cmp eax, dword ptr [esi + 0x13c]",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// H5 刷新链
// ═══════════════════════════

/// 探针 BIND_SEQ 的解绑体六件（摘要未载——探针转录）。
const UNBIND_BODIES: [u32; 6] = [
    0x6f24_d730,
    0x6f24_d770,
    0x6f24_d750,
    0x6f24_d790,
    0x6f24_d6f0,
    0x6f24_d710,
];
/// 探针 EMIT_KEY（发射站 kind→键；跳转表 0x6f24a794 八项字节钉）。
const EMIT_KEYS: [u32; 6] = [0x8026b, 0x8026c, 0x8026d, 0x8026e, 0x8026f, 0x80270];

fn station_name(s: Option<Station>) -> &'static str {
    match s {
        Some(Station::Gold) => "黄金",
        Some(Station::Lumber) => "木材",
        Some(Station::Upkeep) => "维护",
        Some(Station::Food) => "食物",
        None => "无",
    }
}

#[test]
fn h5_chain_matches_summary_vectors() {
    let (gold, lumber, used, supply, ceiling) = (
        read_chain::PS_GOLD,
        read_chain::PS_LUMBER,
        read_chain::PS_FOOD_USED,
        read_chain::PS_FOOD_CAP,
        read_chain::PS_FOOD_CAP_CEILING,
    );
    // hudres-emu §8：六绑定体行（绑定体 VA／注册参数／键／监听槽）。
    let binds: Vec<(u32, i32, u32, u32)> = hudres()
        .lines()
        .filter(|l| l.starts_with("[PASS] 绑定体 "))
        .map(|l| {
            let body = u32::from_str_radix(
                l.split_once("绑定体 ")
                    .unwrap()
                    .1
                    .split_once('：')
                    .unwrap()
                    .0,
                16,
            )
            .unwrap();
            (
                body,
                of(int_after(l, "注册参数 ")),
                hex_after(l, "键 "),
                hex_after(l, "监听槽 "),
            )
        })
        .collect();
    assert_eq!(binds.len(), 6);
    let got: Vec<(u32, i32, u32, u32)> = chain::BINDS
        .iter()
        .map(|b| (b.bind_va, b.code, b.key, b.listen_off))
        .collect();
    assert_eq!(got, binds);
    assert_eq!(
        chain::BINDS.map(|b| b.code),
        [0, 1, 3, 4, 2, 2],
        "注册参数＝分发码（广播体 push 序列）"
    );
    assert_eq!(
        chain::BINDS.iter().map(|b| b.unbind_va).collect::<Vec<_>>(),
        UNBIND_BODIES.to_vec()
    );
    // kind→键与 kind→格 idx（探针 EMIT_KEY／§8 事件值例的格归属转录）。
    let idx_of = [
        read_chain::PS_GOLD,
        read_chain::PS_LUMBER,
        read_chain::PS_GOLD_UPKEEP_RATE,
        read_chain::PS_LUMBER_UPKEEP_RATE,
        read_chain::PS_FOOD_USED,
        read_chain::PS_FOOD_CAP,
    ];
    assert_eq!(
        chain::EMITS.map(|e| (e.key, e.state_idx)),
        std::array::from_fn(|i| (EMIT_KEYS[i], idx_of[i])),
        "kind→键／格（探针 EMIT_KEY 转录）"
    );
    assert_eq!(chain::EMIT_KEYS, EMIT_KEYS);

    // §8：广播体（资源条, 槽 1）⇒ 绑定六键 → [+0x150]=1 → 尾刷新四站读本机容器。
    let l = pass_line(hudres(), "广播体(资源条, 槽 1)");
    let lit = lit_after(l, "本机容器：");
    let want = items(&lit);
    let local = cells(&[
        (read_chain::PS_OBSERVER, 0),
        (gold, 11110),
        (lumber, 2220),
        (used, 10),
        (supply, 20),
        (ceiling, 20),
    ]);
    let mut bind = Bind::new();
    assert_eq!(
        (bind.slot, bind.armed),
        (0xc, false),
        "ctor +0x150=0xc、+0x154=0"
    );
    let mut listeners = ListenerTable::default();
    let mut out = Vec::new();
    assert!(chain::broadcast(
        &mut bind,
        &mut listeners,
        1,
        0x5a5a,
        &mut out
    ));
    assert_eq!(bind.slot, of(as_int(&want[0])), "条+0x150=1");
    let mut expect: Vec<BindOp> = Vec::new();
    for b in chain::BINDS.iter() {
        expect.push(BindOp::Bind {
            slot: 1,
            bind_va: b.bind_va,
            code: b.code,
            key: b.key,
            listen_off: b.listen_off,
        });
        assert_eq!(
            listeners.get(1, b.listen_off),
            Some(0x5a5a),
            "监听槽 +0x{:03x}＝建立助手产物",
            b.listen_off
        );
    }
    expect.push(BindOp::RefreshStations);
    assert_eq!(out, expect);
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let mut env = station_env(&mut table, &mut food, &full_table);
    let ro = stations::readout(&reader(&local), None, &mut env).unwrap();
    // 元组＝(槽, 黄金, 木材, 食物, 维护)。
    let texts: Vec<String> = want[1..5].iter().map(|x| as_str(x).to_string()).collect();
    assert_eq!(
        (
            ro.gold.as_str(),
            ro.lumber.as_str(),
            ro.food.as_str(),
            ro.upkeep.as_str()
        ),
        (
            texts[0].as_str(),
            texts[1].as_str(),
            texts[2].as_str(),
            texts[3].as_str()
        )
    );

    // §8：发射站 kind→事件值（探针观察者所见；值为格读取壳读数）。
    let l = pass_line(hudres(), "发射站 kind→键与事件值");
    let emitted: Vec<(i32, i64)> = items(&lit_after(l, "）："))
        .iter()
        .map(|x| {
            let v = ints(x);
            (of(v[0]), v[2])
        })
        .collect();
    assert_eq!(emitted.len(), 6);
    let c1 = cells(&[
        (gold, 4321),
        (lumber, 987),
        (used, 81),
        (supply, 100),
        (ceiling, 100),
        (read_chain::PS_GOLD_UPKEEP_RATE, 60),
        (read_chain::PS_LUMBER_UPKEEP_RATE, 40),
    ]);
    let c1 = reader(&c1);
    for (k, (kind, want)) in emitted.iter().enumerate() {
        assert_eq!(*kind, k as i32);
        let got = chain::emit_value(*kind, &c1).unwrap_or_else(|| panic!("kind {kind} 应发射"));
        assert_eq!(
            (got.key, got.state_idx, got.value),
            (EMIT_KEYS[k], idx_of[k], *want as i32),
            "kind {kind}"
        );
    }
    for kind in [6, 7, 8, -1] {
        assert!(
            chain::emit_value(kind, &c1).is_none(),
            "kind {kind} 不触任何站"
        );
    }
    assert_eq!(chain::EMIT_KIND_RETURN, 1, "kind6／kind7 返回 1");
    assert!(
        chain::emit_value(0, &|_| None).is_none(),
        "格缺席＝结构化缺席"
    );

    // §8：分发到读数站（kind→站）；四帧文本按 kind（探针 quads×8 的期望文本表）。
    let l = pass_line(hudres(), "分发到读数站");
    let arm = l.split_once("）：").unwrap().1;
    let mut station_of_kind = [None; 8];
    for tok in arm.split('；').take(4) {
        let (kinds, rest) = tok.split_once("→仅").unwrap();
        let name = rest.split('（').next().unwrap();
        let st = [
            Some(Station::Gold),
            Some(Station::Lumber),
            Some(Station::Upkeep),
            Some(Station::Food),
        ]
        .into_iter()
        .find(|s| station_name(*s) == name)
        .unwrap_or_else(|| panic!("站名 {name}"));
        for k in kinds.trim_start_matches("kind").split('／') {
            station_of_kind[of(parse_num(k)) as usize] = st;
        }
    }
    assert!(
        arm.contains("kind6（FUN_6f241d30 支）与 kind7（FUN_6f24a7c0 支）不触任何站；两者返回 1")
    );
    for (k, st) in station_of_kind.into_iter().enumerate() {
        assert_eq!(chain::station_for_kind(k as i32), st, "kind {k}");
    }
    let upkeep_tiers: Vec<i64> = arm
        .split_once("（占用 ")
        .unwrap()
        .1
        .split_once('）')
        .unwrap()
        .0
        .split(" ⇒ 档 ")
        .flat_map(|t| t.split('、'))
        .map(parse_num)
        .collect();
    assert_eq!(upkeep_tiers, vec![50, 1, 51, 2]);
    let quads = [
        [5000, 100, 10, 20],
        [6000, 200, 20, 30],
        [7000, 300, 50, 50],
        [8000, 400, 51, 60],
        [9000, 500, 60, 70],
        [10000, 600, 70, 80],
        [11000, 700, 70, 80],
        [12000, 800, 80, 90],
    ];
    let want_texts = [
        ["500", "ZZZ", "ZZZ", "ZZZ"],
        ["ZZZ", "20", "ZZZ", "ZZZ"],
        ["ZZZ", "ZZZ", "ZZZ", "[none]"],
        ["ZZZ", "ZZZ", "ZZZ", "[low]"],
        ["ZZZ", "ZZZ", "60/70", "ZZZ"],
        ["ZZZ", "ZZZ", "70/80", "ZZZ"],
        ["ZZZ", "ZZZ", "ZZZ", "ZZZ"],
        ["ZZZ", "ZZZ", "ZZZ", "ZZZ"],
    ];
    // 文本元组序＝探针 (黄金, 木材, 食物, 维护)。
    let order = [
        Station::Gold,
        Station::Lumber,
        Station::Food,
        Station::Upkeep,
    ];
    for ((k, quad), want) in quads.iter().enumerate().zip(want_texts) {
        let c0 = cells(&[
            (read_chain::PS_OBSERVER, 0),
            (gold, of(quad[0])),
            (lumber, of(quad[1])),
            (used, of(quad[2])),
            (supply, of(quad[3])),
            (ceiling, of(quad[3])),
        ]);
        let mut texts: [String; 4] = std::array::from_fn(|_| "ZZZ".to_string());
        if let Some(st) = station_of_kind[k] {
            let t = stations::read_station(st, &reader(&c0), None, &mut env).unwrap();
            texts[order.iter().position(|s| *s == st).unwrap()] = t;
        }
        assert_eq!(texts, want, "kind {k}");
    }

    // 分发码→站（跳转表 0x6f3a0854 七项：3／4 同指、5／6 同指、余项互异）。
    let jt = line_with(hudres_static(), "分发器 FUN_6f3a07d0 跳转表 0x6f3a0854：0x");
    let entries: Vec<u32> = jt
        .rsplit_once('：')
        .unwrap()
        .1
        .split_whitespace()
        .map(|t| u32::from_str_radix(t.trim_start_matches("0x"), 16).unwrap())
        .collect();
    assert_eq!(entries.len(), 7);
    assert_eq!((entries[3], entries[5]), (entries[4], entries[6]));
    for (a, b) in [(0, 1), (1, 2), (2, 3), (0, 2), (0, 3), (2, 5), (3, 5)] {
        assert_ne!(entries[a], entries[b], "跳转表项 {a}／{b}");
    }
    assert_eq!(chain::DISPATCH_JUMP_TABLE_VA, 0x6f3a_0854);
    for (k, key) in EMIT_KEYS.iter().enumerate() {
        let b = chain::BINDS.iter().find(|b| b.key == *key).unwrap();
        assert_eq!(
            chain::station_for_code(b.code),
            station_of_kind[k],
            "kind {k} 键 {key:#x} 分发码 {}",
            b.code
        );
    }
    assert_eq!(
        chain::station_for_code(5),
        None,
        "跳转表项 5／6 的站归属未证（不猜）"
    );
    if let Some(data) = game_dll() {
        let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
        for (i, want) in entries.iter().enumerate() {
            assert_eq!(
                u32_at(&img, chain::DISPATCH_JUMP_TABLE_VA + 4 * i as u32),
                *want,
                "跳转表项 {i}"
            );
        }
    }

    // §8：同槽再广播 ⇒ 早返；改播槽 0 ⇒ 解绑槽 1＋绑定槽 0＋刷新。
    let l = pass_line(hudres(), "同槽再广播 ⇒ 早返");
    let (same, new_slot) = (bind.slot, of(int_after(l, "改播槽 ")));
    let unbound = of(int_after(l, "解绑槽 "));
    let refreshed = l
        .split_once("刷新 \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0
        .to_string();
    let mut out = Vec::new();
    assert!(
        !chain::broadcast(&mut bind, &mut listeners, same, 0x5a5a, &mut out),
        "同槽早返"
    );
    assert!(out.is_empty());
    assert!(chain::broadcast(
        &mut bind,
        &mut listeners,
        new_slot,
        0x5a5a,
        &mut out
    ));
    assert_eq!((bind.slot, unbound), (new_slot, same));
    let mut expect: Vec<BindOp> = chain::BINDS
        .iter()
        .map(|b| BindOp::Unbind {
            slot: unbound,
            unbind_va: b.unbind_va,
            key: b.key,
        })
        .collect();
    for b in chain::BINDS.iter() {
        assert_eq!(
            listeners.get(unbound, b.listen_off),
            None,
            "槽 {unbound} 处理器已摘"
        );
        expect.push(BindOp::Bind {
            slot: new_slot,
            bind_va: b.bind_va,
            code: b.code,
            key: b.key,
            listen_off: b.listen_off,
        });
    }
    expect.push(BindOp::RefreshStations);
    assert_eq!(out, expect);
    let local = cells(&[
        (read_chain::PS_OBSERVER, 0),
        (gold, 12000),
        (lumber, 800),
        (used, 80),
        (supply, 90),
        (ceiling, 90),
    ]);
    let ro = stations::readout(&reader(&local), None, &mut env).unwrap();
    assert_eq!(ro.gold, refreshed, "改播后刷新文本");
    assert_eq!(
        chain::emit_value(0, &c1).unwrap().value,
        of(int_after(l, "（值 ")),
        "此后槽 1 发射值 432＝raw 4321/10"
    );

    // 字节钉：广播体 push 序列（注册参数 0／1／3／4／2／2）与 ctor 四字段初值。
    for pin in [
        "0x6f3b2866  mov eax, dword ptr [ebx + 0x150]",
        "0x6f3b288d  mov dword ptr [ebx + 0x150], eax",
        "0x6f3b28a0  push 0",
        "0x6f3b28b1  push 1",
        "0x6f3b28c0  push 3",
        "0x6f3b28cf  push 4",
        "0x6f3b28de  push 2",
        "0x6f3b28ed  push 2",
        "0x6f383c6a  mov dword ptr [esi + 0x150], 0xc",
        "0x6f383c74  mov dword ptr [esi + 0x154], 0",
        "0x6f383c7e  mov dword ptr [esi + 0x158], 0",
        "0x6f383c88  mov dword ptr [esi + 0x15c], 0",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
    assert_eq!(
        (chain::BROADCAST_VA, chain::EMIT_VA),
        (0x6f3b_2860, 0x6f24_a5d0)
    );
    assert_eq!(chain::EMIT_JUMP_TABLE_VA, 0x6f24_a794);
}

#[test]
fn h5_tick_arms_broadcast_once() {
    // hudres-emu §10：ctor 初值 ⇒ 首 tick 布防并广播本机槽；此后不广播。
    let l = pass_line(hudres(), "ctor 初值 +0x150=0xc ⇒ 首 tick");
    let ctor_slot = of(int_after(l, "+0x150="));
    let first = l.split_once("广播本机槽（+0x150=").unwrap().1;
    let local_slot = of(parse_num(first.split_once('、').unwrap().0));
    let first_gold = first
        .split_once("黄金 \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0
        .to_string();
    let later = int_after(l, "后 ") as usize;
    let changed = of(int_after(l, "（值变 "));
    assert_eq!(int_after(l, "+0x154 0→"), 1);
    assert_eq!(chain::CTOR_SLOT, ctor_slot);
    let mut bind = Bind::new();
    let mut listeners = ListenerTable::default();
    let mut out = Vec::new();
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let mut env = station_env(&mut table, &mut food, &full_table);
    let plan = chain::tick(&mut bind, &mut listeners, local_slot, 0x5a5a, &mut out);
    assert_eq!(
        plan,
        TickPlan {
            broadcast: true,
            fps_mem: false
        }
    );
    assert!(bind.armed);
    assert_eq!(bind.slot, local_slot, "广播本机槽 ⇒ +0x150=0");
    assert_eq!(out.len(), 7, "六绑定＋四站刷新");
    assert_eq!(out[6], BindOp::RefreshStations);
    let gold = read_chain::PS_GOLD;
    let c0 = cells(&[
        (read_chain::PS_OBSERVER, 0),
        (gold, 5000),
        (read_chain::PS_LUMBER, 100),
        (read_chain::PS_FOOD_USED, 10),
        (read_chain::PS_FOOD_CAP, 100),
        (read_chain::PS_FOOD_CAP_CEILING, 100),
    ]);
    let ro = stations::readout(&reader(&c0), None, &mut env).unwrap();
    assert_eq!(ro.gold, first_gold, "首 tick 刷新后的黄金文本");
    let mut out = Vec::new();
    for _ in 0..later {
        let plan = chain::tick(&mut bind, &mut listeners, local_slot, 0x5a5a, &mut out);
        assert_eq!(
            plan,
            TickPlan {
                broadcast: false,
                fps_mem: false
            }
        );
    }
    assert!(
        out.is_empty(),
        "此后 tick 不触文本帧（值变 {changed} 不自动反映——无逐帧累加驱动）"
    );
    bind.show_fps_mem = true;
    let plan = chain::tick(&mut bind, &mut listeners, local_slot, 0x5a5a, &mut out);
    assert_eq!(
        plan,
        TickPlan {
            broadcast: false,
            fps_mem: true
        },
        "+0x144≠0 ⇒ 每 tick 追加 FPS／内存文本体"
    );
    // 锚更新依据：E-0333 增补（HUD-EV3）Q2 接收者落点（K3 对合）——
    // BindOp::FpsText/MemText 补 `[bar+0x148]`/`[bar+0x14c]` 落点字段（HUD-W3）。
    assert!(
        matches!(
            out.as_slice(),
            [
                BindOp::FpsText {
                    receiver_off: chain::FPS_RENDER_OFF
                },
                BindOp::MemText {
                    receiver_off: chain::MEM_RENDER_OFF
                }
            ]
        ),
        "FPS 文本体在前、内存文本体在后（落点 0x148/0x14c）"
    );
    assert_eq!(
        (
            chain::FPS_MEM_FLAG_OFF,
            chain::ARMED_FLAG_OFF,
            chain::SLOT_FIELD_OFF
        ),
        (0x144, 0x154, 0x150)
    );
    assert_eq!(chain::TICK_VA, 0x6f3a_4980);
    for pin in [
        "0x6f3a4983  cmp dword ptr [esi + 0x154], 0",
        "0x6f3a498c  mov dword ptr [esi + 0x154], 1",
        "0x6f3a49a0  call 0x6f3b2860",
        "0x6f3a49a5  cmp dword ptr [esi + 0x144], 0",
        "0x6f3a49b0  call 0x6f3b0bc0",
        "0x6f3a49b7  call 0x6f3b18e0",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// H7 状态位与四态背板
// ═══════════════════════════

fn chain_ops() -> Vec<FrameOp> {
    vec![
        FrameOp::ObserverQuery(four_state::OBSERVER_KEY_STATE_DISPATCH),
        FrameOp::Dispatch(four_state::MOUSE_EVENT_OBJECT),
    ]
}

#[test]
fn h7_state_bits_and_four_state_backdrop() {
    // hudres-emu §11 规则行在场（验收来源）。
    let l = pass_line(hudres(), "置位体／清位体：state=[+0x1d4]");
    assert!(l.contains("new=(old|粘滞[+0x1d8]|mask)／(~mask&old)|粘滞"));
    assert!(l.contains("仅变化时尾调 vt+0xf0(变化位)"));
    let l = pass_line(hudres(), "FUN_6f0bf4f0（能力位 0x20）：选板＝enabled");
    assert!(l.contains("enabled(位1)∧¬pushed(位4)⇒[+0x1bc]／enabled∧pushed⇒[+0x1c0]／¬enabled∧¬pushed⇒[+0x1c4]／¬enabled∧pushed⇒[+0x1c8]"));
    assert!(l.contains("与当前 [+0x1b8] 不同 ⇒ 隐旧(vt+0xd0)／显新(vt+0xd4)／引用计数一加一减／写 [+0x1b8]；相同 ⇒ 不动"));
    assert_eq!(
        (
            four_state::STATE_OFF,
            four_state::STICKY_OFF,
            four_state::CAPS_OFF
        ),
        (0x1d4, 0x1d8, 0x1cc)
    );
    assert_eq!(
        (
            four_state::FLAG_ENABLED,
            four_state::FLAG_HIGHLIGHT,
            four_state::FLAG_PUSHED,
        ),
        (1, 2, 4)
    );
    assert_eq!(
        (
            four_state::CAP_HIGHLIGHT,
            four_state::CAP_FOUR_STATE,
            four_state::CAP_PUSHED,
        ),
        (0x10, 0x20, 0x40)
    );
    assert_eq!(four_state::BACKDROP_OFF, [0x1bc, 0x1c0, 0x1c4, 0x1c8]);
    assert_eq!(
        (four_state::CURRENT_OFF, four_state::HOVERED_GLOBAL_VA),
        (0x1b8, 0x6fbb_9d98)
    );
    assert_eq!(four_state::OBSERVER_KEY_STATE_DISPATCH, 0x4009_0068);
    assert_eq!(four_state::EVT_KEY_GLOBAL_VA, 0x6fb6_64c4);
    assert_eq!(four_state::MOUSE_EVENT_OBJECT, 0x6fb6_64bc);
    assert_eq!(four_state::PREBUILD_PRIMITIVE_VA, 0x6f0b_e5a0);
    assert_eq!(
        (
            four_state::STATE_SET_VA,
            four_state::STATE_CLEAR_VA,
            four_state::FOUR_STATE_VA
        ),
        (0x6f0b_e2d0, 0x6f0b_f2f0, 0x6f0b_f4f0)
    );

    // 置位／清位：重复置清与清粘滞位 ⇒ 无动作（探针例 1）。
    let mut st = ControlState {
        sticky: 0x100,
        ..ControlState::default()
    };
    let mut env = ControlEnv::default();
    let mut refs: BTreeMap<u32, u32> = BTreeMap::new();
    let mut out = Vec::new();
    four_state::set_state(&mut st, 1, &mut env, &mut refs, &mut out);
    assert_eq!(st.state, 0x101);
    four_state::set_state(&mut st, 1, &mut env, &mut refs, &mut out);
    assert_eq!(out, chain_ops());
    four_state::clear_state(&mut st, 1, &mut env, &mut refs, &mut out);
    assert_eq!(out.len(), 4);
    four_state::clear_state(&mut st, 0x100, &mut env, &mut refs, &mut out);
    assert_eq!((st.state, out.len()), (0x100, 4), "粘滞位不可清 ⇒ 无动作");
    assert!(!st.has(1) && st.has(0x100) && st.caps & 0x20 == 0);
    assert_eq!(
        env.evt_key,
        four_state::OBSERVER_KEY_STATE_DISPATCH,
        "[0x6fb664c4]=0x40090068"
    );

    // 使能槽 vt+0x10c（探针例 2）。
    let mut out = Vec::new();
    four_state::set_enabled(&mut st, 7, &mut env, &mut refs, &mut out);
    assert_eq!(st.state, 0x101);
    four_state::set_enabled(&mut st, 0, &mut env, &mut refs, &mut out);
    assert_eq!(st.state, 0x100);
    assert_eq!(out, [chain_ops(), chain_ops()].concat());

    // vt+0xf0：变化位含 1 ∧ 悬停本件 ∧ 非 enabled ⇒ 先悬停臂（探针例 3）。
    env.hovered_is_this = true;
    let mut out = Vec::new();
    four_state::state_changed(&mut st, 1, &mut env, &mut refs, &mut out);
    assert_eq!(out[0], FrameOp::HoverArm);
    assert_eq!(out[1..], chain_ops()[..]);
    // 观察者查询回 0 ⇒ 事件键保持；变化位不含 1 ⇒ 不调悬停臂（探针例 4）。
    env.hovered_is_this = false;
    env.observer_query_hit = false;
    env.evt_key = 0x1234;
    let mut out = Vec::new();
    four_state::state_changed(&mut st, 2, &mut env, &mut refs, &mut out);
    assert_eq!((out, env.evt_key), (chain_ops(), 0x1234));
    env.observer_query_hit = true;

    // 四态选板（探针例 5）：四分支与隐旧显新。
    let b: [u32; 4] = [0x5151_0000, 0x5151_0010, 0x5151_0020, 0x5151_0030];
    let mut st = ControlState {
        caps: 0x20,
        state: 0x101,
        backdrops: b,
        current: b[0],
        ..ControlState::default()
    };
    for f in b {
        refs.insert(f, 2);
    }
    // (步, 实参, 旧板下标, 新板下标)：置使能 0／置位 4／置使能 1／清位 4。
    let steps = [
        (0usize, 0u32, 0usize, 2usize),
        (1, 4, 2, 3),
        (2, 1, 3, 1),
        (3, 4, 1, 0),
    ];
    let mut out = Vec::new();
    for (k, arg, from, to) in steps {
        out.clear();
        match k {
            0 | 2 => four_state::set_enabled(&mut st, arg as i32, &mut env, &mut refs, &mut out),
            1 => four_state::set_state(&mut st, arg, &mut env, &mut refs, &mut out),
            _ => four_state::clear_state(&mut st, arg, &mut env, &mut refs, &mut out),
        }
        assert_eq!(
            (out[2..].to_vec(), st.current),
            (vec![FrameOp::Hide(b[from]), FrameOp::Show(b[to])], b[to]),
            "步 {k}"
        );
    }
    assert_eq!(b.map(|f| refs[&f]), [2, 2, 2, 2], "引用计数一加一减");
    let mut out = Vec::new();
    four_state::set_enabled(&mut st, 1, &mut env, &mut refs, &mut out);
    assert!(out.is_empty(), "相同 ⇒ 不动");

    // [+0x1bc]==0 ⇒ 先四态预建（探针例 6）。
    st.backdrops[0] = 0;
    env.prebuilt_first = b[0];
    let mut out = Vec::new();
    four_state::set_state(&mut st, 4, &mut env, &mut refs, &mut out);
    assert_eq!(st.backdrops[0], b[0]);
    assert_eq!(
        out[2..5],
        [
            FrameOp::Prebuild(1, 0),
            FrameOp::Hide(b[0]),
            FrameOp::Show(b[1])
        ]
    );

    // 能力位 0x10／0x40 子帧显隐（探针例 7）。
    let (hl, ps) = (0x6161_0000u32, 0x6161_0010);
    env.sub_frames = [hl, ps];
    st = ControlState {
        caps: 0x10,
        state: 0x105,
        ..ControlState::default()
    };
    let mut out = Vec::new();
    four_state::set_state(&mut st, 2, &mut env, &mut refs, &mut out);
    let r1 = out[2..].to_vec();
    out.clear();
    four_state::clear_state(&mut st, 2, &mut env, &mut refs, &mut out);
    let r2 = out[chain_ops().len()..].to_vec();
    st.caps = 0x40;
    st.state = 0x105;
    out.clear();
    four_state::set_state(&mut st, 0x10, &mut env, &mut refs, &mut out);
    let r3 = out[2..].to_vec();
    out.clear();
    four_state::clear_state(&mut st, 1, &mut env, &mut refs, &mut out);
    let r4 = out[chain_ops().len()..].to_vec();
    assert_eq!(r1, vec![FrameOp::GetSub(0), FrameOp::Show(hl)]);
    assert_eq!(r2, vec![FrameOp::GetSub(0), FrameOp::Hide(hl)]);
    assert_eq!(r3, vec![FrameOp::GetSub(1), FrameOp::Show(ps)]);
    assert_eq!(r4, vec![FrameOp::GetSub(1), FrameOp::Hide(ps)]);

    // 无能力位 0x20：四槽背板逐个释放＋引用计数减（归零 ⇒ 析构）＋槽清零（探针例 8）。
    st = ControlState {
        backdrops: b,
        ..ControlState::default()
    };
    for f in b {
        refs.insert(f, 1);
    }
    let mut out = Vec::new();
    four_state::set_state(&mut st, 8, &mut env, &mut refs, &mut out);
    let mut want = Vec::new();
    for f in b {
        want.extend([FrameOp::Release(f, 1), FrameOp::Destroy(f)]);
        assert_eq!(refs[&f], 0);
    }
    assert_eq!(out[2..], want[..]);
    assert_eq!(st.backdrops, [0; 4]);

    // 字节钉（static §3h）。
    for pin in [
        "0x6f0a95f3  cmp dword ptr [ebp + 8], 0",
        "0x6f0be2d3  mov eax, dword ptr [ecx + 0x1d4]",
        "0x6f0be2d9  mov edx, dword ptr [ecx + 0x1d8]",
        "0x6f0be2df  or edx, eax",
        "0x6f0bf2fe  and edx, eax",
        "0x6f0bf300  or edx, dword ptr [ecx + 0x1d8]",
        "0x6f0befdc  cmp dword ptr [0x6fbb9d98], esi",
        "0x6f0beff4  call 0x6f09cca0",
        "0x6f0be4f1  push 0x40090068",
        "0x6f0bf4f2  push 0x10",
        "0x6f0bf52e  push 0x40",
        "0x6f0bf579  push 0x20",
        "0x6f0bf58a  cmp dword ptr [esi + 0x1bc], 0",
        "0x6f0bf599  call 0x6f0be5a0",
        "0x6f0bf5b8  mov edi, dword ptr [esi + 0x1bc]",
        "0x6f0bf5da  mov edi, dword ptr [esi + 0x1c0]",
        "0x6f0bf5fc  mov edi, dword ptr [esi + 0x1c4]",
        "0x6f0bf626  mov edi, dword ptr [esi + 0x1c8]",
        "0x6f0bf634  mov ecx, dword ptr [esi + 0x1b8]",
        "0x6f0bf648  call dword ptr [eax + 0xd0]",
        "0x6f0bf652  call dword ptr [eax + 0xd4]",
        "0x6f0bf658  inc dword ptr [edi + 4]",
        "0x6f0bf665  dec dword ptr [ecx + 4]",
        "0x6f0bf685  call dword ptr [eax + 0xd8]",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// H8 文本帧状态色
// ═══════════════════════════

#[test]
fn h8_text_state_color() {
    // hudres-emu §12：灰度式三系数与字节位。
    let l = pass_line(hudres(), "色选择（[ebp-4]）");
    let gray = l.split_once("灰度＝").unwrap().1;
    let mut coefs = Vec::new();
    for part in gray.split(")+").take(3) {
        let inner = part.trim_start_matches('(');
        let (byte, coef) = inner.trim_start_matches("字节").split_once("×0x").unwrap();
        coefs.push((
            parse_num(byte),
            u32::from_str_radix(coef.split_once(')').unwrap().0, 16).unwrap(),
        ));
    }
    assert_eq!(coefs, vec![(1, 0x97), (2, 0x4d), (0, 0x1c)]);
    assert_eq!(text_color::GRAY_COEFS, [0x97, 0x4d, 0x1c]);
    assert_eq!(text_color::GRAY_BYTE_ORDER, [1, 2, 0]);
    assert!(l.contains("非 enabled(位1 清) ⇒ 定义标志[[+0x1f0]]&0x80 置 则取 [+0x1fc]，否则 FUN_6f0a9700([+0x1f4] 取灰度)"));
    assert!(l.contains(
        "enabled ⇒ (定义标志&0x200 ∧ 位 0x10) ∨ (能力位 1 ∧ 位 2) 则取 [+0x1f8]，否则 [+0x1f4]"
    ));
    assert!(gray.contains("三字节同值、字节 3 原样"));
    assert_eq!(text_color::DEF_FLAGS_PTR_OFF, 0x1f0);
    assert_eq!(text_color::COLOR_OFF, [0x1f4, 0x1f8, 0x1fc]);
    assert_eq!(
        (text_color::GRAYSCALE_VA, text_color::COLOR_SELECT_END_VA),
        (0x6f0a_9700, 0x6f0a_a3c2)
    );

    let normal = 0x80ff_8040u32;
    let highlight = 0x8040_ffff;
    let disabled = 0x80ff_00ff;
    // 探针 §12 八行（输入转录；期望＝摘要行灰度式与选择式）。
    let rows: [(u32, u32, u32, u32); 8] = [
        (0x100, 0, 0, text_color::grayscale(normal)),
        (0x100, 0x80, 0, disabled),
        (0x101, 0, 0, normal),
        (0x101, 0x200, 0, normal),
        (0x111, 0x200, 0, highlight),
        (0x103, 0, 1, highlight),
        (0x101, 0, 1, normal),
        (0x103, 0, 0, normal),
    ];
    for (state, defflags, caps, want) in rows {
        assert_eq!(
            text_color::state_color(state, caps, defflags, normal, highlight, disabled),
            want,
            "state {state:#x} defflags {defflags:#x} caps {caps:#x}"
        );
    }
    // 灰度式独立点：字节 3 原样、三字节同值（字节 1×0x97／字节 2×0x4d／字节 0×0x1c）。
    let x = 0x12_34_56_78u32;
    let byte = |i: u32| (x >> (8 * i)) & 0xff;
    let luma = (((byte(1) * 0x97) >> 8) + ((byte(2) * 0x4d) >> 8) + ((byte(0) * 0x1c) >> 8)) & 0xff;
    assert_eq!(
        text_color::grayscale(x),
        byte(3) << 24 | luma << 16 | luma << 8 | luma
    );
    // 字节钉（static §3i）。
    for pin in [
        "0x6f0a970f  imul eax, eax, 0x97",
        "0x6f0a971f  imul eax, ecx, 0x4d",
        "0x6f0aa356  push 0x80",
        "0x6f0aa364  mov eax, dword ptr [esi + 0x1fc]",
        "0x6f0aa375  call 0x6f0a9700",
        "0x6f0aa37c  push 0x200",
        "0x6f0aa38a  push 0x10",
        "0x6f0aa397  push 1",
        "0x6f0aa3a4  push 2",
        "0x6f0aa3b1  mov eax, dword ptr [esi + 0x1f8]",
        "0x6f0aa3b9  mov eax, dword ptr [esi + 0x1f4]",
        "0x6f0aa3bf  mov dword ptr [ebp - 4], eax",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// H9 资源盖悬停
// ═══════════════════════════

fn tip_ops(out: &[HoverOp]) -> Vec<&HoverOp> {
    out.iter()
        .filter(|o| !matches!(o, HoverOp::Deliver { .. }))
        .collect()
}

#[test]
fn h9_cover_hover() {
    // hudres-emu §9：绑定三字段。
    let l = pass_line(hudres(), "FUN_6f3b4720(盖, 5, 6, 处理器)＝三字段写");
    let (enter, leave) = (
        int_after(l, "+0x128=") as u32,
        int_after(l, "+0x12c=") as u32,
    );
    assert_eq!((enter, leave), (5, 6));
    assert!(l.contains("+0x124=处理器"));
    let mut cover = ResourceCover::default();
    hover::bind_cover(&mut cover, enter, leave, 0x6f99_4210);
    assert_eq!(
        (cover.enter_code, cover.leave_code, cover.handler),
        (5, 6, 0x6f99_4210)
    );
    assert_eq!(
        (
            hover::ENTER_CODE_OFF,
            hover::LEAVE_CODE_OFF,
            hover::HANDLER_OFF
        ),
        (0x128, 0x12c, 0x124)
    );
    assert_eq!((hover::ENTER_SLOT_OFF, hover::LEAVE_SLOT_OFF), (0x5c, 0x60));
    assert_eq!(hover::BIND_VA, 0x6f3b_4720);

    // 进入支：CGameUI+0x1ac 字段为 0 ⇒ 不投递；非 0 且偏好开 ⇒ tooltip。
    let l = pass_line(hudres(), "进入支：CGameUI+0x1ac 字段为 0 ⇒ 不投递");
    assert_eq!(int_after(l, "静态事件{+8="), 5);
    assert_eq!(hover::PREFERENCE_ID, 0x2a);
    assert_eq!(hover::CUI_FIELD_OFF, 0x1ac);
    assert_eq!(hover::EVENT_OBJECT_VA, 0x6fb6_9bb8);
    let mut env = HoverEnv {
        pref_on: true,
        cui_field_nonzero: false,
        tooltip_frame: 0x6161_6161,
        ..HoverEnv::default()
    };
    let mut out = Vec::new();
    hover::enter(&cover, &mut env, &mut out);
    assert!(out.is_empty(), "字段 0 ⇒ 不投递");
    env.cui_field_nonzero = true;
    hover::enter(&cover, &mut env, &mut out);
    assert_eq!(out, vec![HoverOp::Deliver { code: 5 }, HoverOp::Tooltip,]);
    // 偏好 0x2a=0 ⇒ 进入／离开均止于偏好门。
    pass_line(
        hudres(),
        "偏好 0x2a=0 ⇒ 进入／离开均止于偏好门（无 tooltip 调用）",
    );
    env.pref_on = false;
    let mut out = Vec::new();
    hover::enter(&cover, &mut env, &mut out);
    hover::leave(&cover, &mut env, &mut out);
    assert_eq!(
        out,
        vec![HoverOp::Deliver { code: 5 }, HoverOp::Deliver { code: 6 }],
        "止于偏好门：无 tooltip／隐 tooltip"
    );

    // 偏好开：离开支（不看该字段）⇒ tooltip 帧隐、悬停旗清零。
    let l = pass_line(hudres(), "偏好开：离开支（不看该字段）⇒ 静态事件{+8=6}");
    assert!(l.contains("tooltip 帧 +0x90=0、vt+0x64、资源条悬停旗 +0x158／+0x15c 清零"));
    assert_eq!(
        (
            hover::TOOLTIP_FLAG_OFF,
            hover::BAR_HOVER_FLAG_OFF,
            hover::BAR_HOVER_COVER_OFF
        ),
        (0x90, 0x158, 0x15c)
    );
    let mut env = HoverEnv {
        pref_on: true,
        cui_field_nonzero: true,
        tooltip_frame: 0x6161_6161,
        ..HoverEnv::default()
    };
    let mut out = Vec::new();
    hover::enter(&cover, &mut env, &mut out);
    assert_eq!(out, vec![HoverOp::Deliver { code: 5 }, HoverOp::Tooltip]);
    env.bar_hover = (1, 0x6161_6262);
    env.tooltip_flag = 1;
    let mut out = Vec::new();
    hover::leave(&cover, &mut env, &mut out);
    assert_eq!(
        out,
        vec![HoverOp::Deliver { code: 6 }, HoverOp::HideTooltip]
    );
    assert_eq!((env.bar_hover, env.tooltip_flag), ((0, 0), 0));
    env.cui_field_nonzero = false;
    let mut out = Vec::new();
    hover::leave(&cover, &mut env, &mut out);
    assert_eq!(
        out,
        vec![HoverOp::Deliver { code: 6 }, HoverOp::HideTooltip],
        "离开支不看该字段"
    );

    // 本机观察者门≠0 ⇒ FUN_6f3a7400 即返（无 tooltip）。
    pass_line(hudres(), "本机观察者门≠0 ⇒ FUN_6f3a7400 即返（无 tooltip）");
    let mut env = HoverEnv {
        pref_on: true,
        cui_field_nonzero: true,
        observer: true,
        ..HoverEnv::default()
    };
    let mut out = Vec::new();
    hover::enter(&cover, &mut env, &mut out);
    assert!(tip_ops(&out).is_empty(), "观察者 ⇒ 即返");
    // 处理器空 ⇒ 不投递（字节钉 0x6f3a2495 `cmp [esi+0x124],0`）。
    let bare = ResourceCover::default();
    env.observer = false;
    let mut out = Vec::new();
    hover::enter(&bare, &mut env, &mut out);
    hover::leave(&bare, &mut env, &mut out);
    assert!(out.is_empty());
    assert_eq!(hover::HOVER_HANDLER_VA, 0x6f3a_7400);
    assert_eq!(
        (hover::ENTER_VA, hover::LEAVE_VA),
        (0x6f3a_2460, 0x6f3a_29c0)
    );
    for pin in [
        "0x6f3a248c  cmp dword ptr [eax + 0x1ac], 0",
        "0x6f3a2495  cmp dword ptr [esi + 0x124], 0",
        "0x6f3a249e  mov eax, dword ptr [esi + 0x128]",
        "0x6f3a29e2  cmp dword ptr [esi + 0x124], 0",
        "0x6f3a29eb  mov eax, dword ptr [esi + 0x12c]",
        "0x6f3a7407  call 0x6f350ac0",
        "0x6f3a7420  push 0x2a",
        "0x6f3a7447  cmp dword ptr [ecx + 8], 5",
        "0x6f3a7451  mov dword ptr [eax + 0x90], 0",
        "0x6f3a745b  call dword ptr [edx + 0x64]",
        "0x6f3a745e  mov dword ptr [esi + 0x158], 0",
        "0x6f3a7468  mov dword ptr [esi + 0x15c], 0",
        "0x6f3a747e  call 0x6f3ac2c0",
        "0x6f3b472d  mov dword ptr [ecx + 0x128], eax",
        "0x6f3b4736  mov dword ptr [ecx + 0x12c], eax",
        "0x6f3b473c  mov dword ptr [ecx + 0x124], edx",
    ] {
        assert!(hudres_static().contains(pin), "缺字节钉 {pin:?}");
    }
}

// ═══════════════════════════
// K1／K3 产品侧处置
// ═══════════════════════════

fn table(entries: &[(i32, i32, i32)]) -> impl Fn(i32, i32) -> Option<i32> + '_ {
    let map: BTreeMap<(i32, i32), i32> = entries.iter().map(|&(s, st, v)| ((s, st), v)).collect();
    move |slot, state| map.get(&(slot, state)).copied()
}

fn readout_with(
    local_slot: i32,
    observed_slot: Option<i32>,
    entries: &[(i32, i32, i32)],
) -> Option<war3::game_hud::resources::ResourceReadout> {
    let read = table(entries);
    resource_readout(local_slot, observed_slot, &read)
}

#[test]
fn k1_k3_product_side_dispositions() {
    // K1：`divisor_shape`／`player_state_read` 在 E-0333 实测 idx 集上与 H1 逐值相等
    // （FUN_6f1c3360＝取格后 idx∈{1,2} 再 /10、其余原值——hudres-emu §1）。
    let l = pass_line(hudres(), "FUN_6f1c3360(容器, idx)");
    let mut idxs = Vec::new();
    for (idx, _, _) in triples(&lit_after(l, "9 raw）：")) {
        if !idxs.contains(&idx) {
            idxs.push(idx);
        }
    }
    assert_eq!(idxs, vec![0, 1, 2, 3, 4, 13, 14]);
    for idx in idxs {
        for raw in [0, 1, 9, 10, 21, -1, -5, -21, 101, i32::MIN, i32::MAX] {
            assert_eq!(
                player_state_read(raw, of(idx)),
                read_chain::cell_value(raw, of(idx)),
                "idx {idx} raw {raw}"
            );
        }
        assert_eq!(
            divisor_shape(of(idx)),
            if idx == 1 || idx == 2 { 10 } else { 1 }
        );
    }
    let t = table(&[(0, 1, 12345), (0, 2, 250)]);
    assert_eq!(read_chain::read_gold(t(0, 1).unwrap()), 1234);

    // K3：读数站门＝本机容器 OBSERVER 格（+0xf0）——非「结果码」。
    let gate = read_chain::PS_OBSERVER;
    let r = readout_with(
        0,
        Some(1),
        &[
            (0, gate, 1),
            (0, 0, 0),
            (0, 1, 1000),
            (0, 2, 2000),
            (1, 1, 7000),
            (1, 2, 300),
        ],
    )
    .expect("门格在域");
    assert_eq!(
        (r.gold, r.lumber, r.observer),
        (700, 30, Some(true)),
        "门≠0 ⇒ 观察槽容器"
    );
    let r = readout_with(
        0,
        Some(1),
        &[
            (0, gate, 0),
            (0, 0, 3),
            (0, 1, 1000),
            (0, 2, 2000),
            (1, 1, 7000),
            (1, 2, 300),
        ],
    )
    .expect("门格在域");
    assert_eq!(
        (r.gold, r.lumber, r.observer),
        (100, 200, Some(false)),
        "门=0 ⇒ 本机容器；结果码非零不改读观察槽（E-0333 K3 推翻旧读法）"
    );
    assert!(
        readout_with(0, Some(1), &[(0, 0, 3), (0, 1, 8000)]).is_none(),
        "观察槽≠本机而门格缺席＝结构化缺席（不猜门）"
    );
    let r = readout_with(0, None, &[(0, 0, 44), (0, 1, 5000), (0, 2, 0)])
        .expect("本机槽读数不依赖门格");
    assert_eq!(
        (r.gold, r.lumber, r.observer),
        (500, 0, None),
        "观察槽＝本机槽 ⇒ 门格不需读"
    );
    assert!(
        readout_with(0, None, &[(0, 2, 100)]).is_none(),
        "gold 缺 ⇒ None"
    );
    assert!(
        readout_with(0, None, &[(0, 1, 100)]).is_none(),
        "lumber 缺 ⇒ None"
    );

    // K3：四文本帧宿主＝资源条 +0x124..+0x130；盖 +0x124＝处理器（非文本帧）。
    assert_eq!(stations::TEXT_FRAME_OFF, [0x124, 0x128, 0x12c, 0x130]);
    assert_eq!(hover::HANDLER_OFF, 0x124);
    assert_eq!(stations::COVER_OFF, [0x134, 0x138, 0x13c, 0x140]);
    // K3：盖几何位型值（建帧体常量 0.01875／0.071875——非 0.3f／0.075f）。
    let l = static_line(hudres_static(), "建帧体含盖几何 0x3c99999a(=0.01875)");
    assert!(
        l.contains("0x3d933333(=0.071875)、FPS／内存帧高 0x3c800000(=0.015625) 与色 0xc0ffff40")
    );
    let vals = line_with(hudres_static(), "浮点值：0x3c99999a=");
    let pairs: Vec<(u32, f64)> = vals
        .split_once("浮点值：")
        .unwrap()
        .1
        .split_whitespace()
        .map(|t| {
            let (b, v) = t.split_once('=').unwrap();
            (
                u32::from_str_radix(b.trim_start_matches("0x"), 16).unwrap(),
                v.parse().unwrap(),
            )
        })
        .collect();
    assert_eq!(pairs.len(), 3);
    for (bits, want) in pairs {
        assert_eq!(f32::from_bits(bits) as f64, want, "{bits:#010x}");
    }
    assert_ne!(f32::from_bits(0x3c99_999a), 0.3);
    assert_ne!(f32::from_bits(0x3d93_3333), 0.075);
}

// ═══════════════════════════
// 小地图测试侧工具（探针 Lcg 镜像＋float32 单次舍入 oracle）
// ═══════════════════════════

/// 探针 `Lcg` 镜像：`s=(s*1103515245+12345)&0x7FFFFFFF`；`f`＝符号随机、指数落
/// [2^−20,2^20)、尾数全随机的有限 float32。
struct Lcg(u32);

impl Lcg {
    fn u32(&mut self) -> u32 {
        self.0 = (self.0.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7fff_ffff;
        self.0
    }

    fn f(&mut self) -> f32 {
        let r = self.u32();
        f32::from_bits(
            ((r >> 15) & 1) << 31 | (107 + ((r >> 23) & 0xff) % 41) << 23 | (r & 0x7f_ffff),
        )
    }

    fn mat(&mut self) -> Mat3 {
        std::array::from_fn(|_| self.f())
    }

    fn vec3(&mut self) -> Vec3 {
        std::array::from_fn(|_| self.f())
    }
}

/// float32 单次舍入 oracle：f64 宽格式运算后收窄（2·24+2=50≤53 ⇒ 双舍入无
/// 害，与实现侧 f32 运算逐位同值）——独立于被测实现所用的 f32 运算本身。
fn o_add(a: f32, b: f32) -> f32 {
    ((a as f64) + (b as f64)) as f32
}

fn o_sub(a: f32, b: f32) -> f32 {
    ((a as f64) - (b as f64)) as f32
}

fn o_mul(a: f32, b: f32) -> f32 {
    ((a as f64) * (b as f64)) as f32
}

fn o_div(a: f32, b: f32) -> f32 {
    ((a as f64) / (b as f64)) as f32
}

fn bits(v: f32) -> u32 {
    v.to_bits()
}

fn o_apply(m: &Mat3, x: f32, y: f32) -> Vec3 {
    std::array::from_fn(|r| o_add(o_add(o_mul(x, m[r]), o_mul(y, m[3 + r])), m[6 + r]))
}

fn o_mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    std::array::from_fn(|i| {
        let (c, r) = (i / 3, i % 3);
        o_add(
            o_add(o_mul(a[r], b[3 * c]), o_mul(a[3 + r], b[3 * c + 1])),
            o_mul(a[6 + r], b[3 * c + 2]),
        )
    })
}

fn o_transform(m: &Mat3, v: &Vec3) -> Vec3 {
    std::array::from_fn(|r| {
        o_add(
            o_add(o_mul(v[0], m[r]), o_mul(v[1], m[3 + r])),
            o_mul(v[2], m[6 + r]),
        )
    })
}

/// `comiss` 标志 (ZF, CF)：无序 ⇒ (1,1)；a>b ⇒ (0,0)；a==b ⇒ (1,0)；a<b ⇒ (0,1)。
fn flags(a: f32, b: f32) -> (bool, bool) {
    if a.is_nan() || b.is_nan() {
        (true, true)
    } else if a > b {
        (false, false)
    } else if a == b {
        (true, false)
    } else {
        (false, true)
    }
}

/// 钳制 oracle（标志语义）：`comiss lo,v；ja→lo；comiss v,hi；jbe→v；否则 hi`。
fn o_clamp(v: f32, lo: f32, hi: f32) -> f32 {
    let (zf, cf) = flags(lo, v);
    if !cf && !zf {
        return lo;
    }
    let (zf, cf) = flags(v, hi);
    if cf || zf {
        v
    } else {
        hi
    }
}

/// `cvttss2si r32` oracle：向零截断；NaN／越界 ⇒ `0x80000000`。
#[allow(clippy::manual_range_contains)] // 界判定式照硬件语义（下界、上界）分项写
fn o_cvttss2si(x: f32) -> u32 {
    const LO: f64 = -2147483648.0;
    const HI: f64 = 2147483648.0;
    let t = (x as f64).trunc();
    if t.is_nan() || !(t >= LO && t < HI) {
        0x8000_0000
    } else {
        t as i32 as u32
    }
}

/// `[PASS] <n> 例…` 行首例数。
fn leading_count(line: &str) -> usize {
    parse_num(num_token(line.strip_prefix("[PASS] ").unwrap())) as usize
}

/// 行内 `key` 之后首个 `FUN_xxxxxxxx` 的地址。
fn fn_va_after(line: &str, key: &str) -> u32 {
    let at = line.find(key).unwrap_or_else(|| panic!("缺锚 {key:?}")) + key.len();
    let rest = &line[at..];
    let start = at + rest.find("FUN_").unwrap() + 4;
    let digits: String = line[start..]
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect();
    u32::from_str_radix(&digits, 16).unwrap()
}

/// 行内全部 `0x…` 十六进制值（按出现序）。
fn all_hex(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = line[i..].find("0x") {
        let start = i + at + 2;
        let digits: String = line[start..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .collect();
        if digits.is_empty() {
            i = start;
            continue;
        }
        out.push(u32::from_str_radix(&digits, 16).unwrap());
        i = start + digits.len();
    }
    out
}

fn as_f32(l: &Lit) -> Option<f32> {
    match l {
        Lit::Float(v) => Some(*v as f32),
        Lit::Int(v) => Some(*v as f32),
        Lit::Name(n) if n == "nan" => None,
        other => panic!("非数值 {other:?}"),
    }
}

// ═══════════════════════════
// H10 小地图三叶
// ═══════════════════════════

#[test]
fn h10_minimap_leaves_match_summary_vectors() {
    // minimap-emu §1 矩阵乘 64 例（种子 11；例 0 恒等左因子、例 1 全 −0.0 右因子）。
    let head = line_with(minimap(), "§1 矩阵乘 FUN_");
    assert_eq!(mm::MATMUL_VA, fn_va_after(head, "§1 矩阵乘 "));
    let l = pass_line(minimap(), "例九元逐位一致");
    assert!(l.contains("含 eax=dst"));
    assert!(l.contains("例 0 恒等左因子、例 1 全 −0.0 右因子"));
    let mut g = Lcg(11);
    for k in 0..leading_count(l) {
        let mut a = g.mat();
        let mut b = g.mat();
        if k == 0 {
            a = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        }
        if k == 1 {
            b = [-0.0; 9];
        }
        assert_eq!(
            mm::mat_mul(&a, &b).map(bits),
            o_mat_mul(&a, &b).map(bits),
            "矩阵乘例 {k}"
        );
    }

    // §2 向量变换 64 例（种子 22；例 0 v=(1,0,0) ⇒ out=(m[0], m[1], m[2])）。
    let head = line_with(minimap(), "§2 向量变换 FUN_");
    assert_eq!(mm::VECXFM_VA, fn_va_after(head, "§2 向量变换 "));
    let l = pass_line(minimap(), "例三元逐位一致（含 eax=out");
    let mut g = Lcg(22);
    for k in 0..leading_count(l) {
        let m = g.mat();
        let v: Vec3 = if k == 0 { [1.0, 0.0, 0.0] } else { g.vec3() };
        assert_eq!(
            mm::transform(&m, &v).map(bits),
            o_transform(&m, &v).map(bits),
            "向量变换例 {k}"
        );
        if k == 0 {
            assert_eq!(mm::transform(&m, &v), [m[0], m[1], m[2]]);
        }
    }

    // §3 点累加变换 64 例（种子 33）：累加器三元更新、其余字（含 +0x34 哨兵）不触。
    let head = line_with(minimap(), "§3 点累加变换 FUN_");
    assert_eq!(mm::W2S_VA, fn_va_after(head, "§3 点累加变换 "));
    let h = all_hex(line_with(minimap(), "acc[0x24+r·4] = acc + "));
    assert_eq!(
        (h[0] as usize, h[1] as usize),
        (mm::W2S_ACC_OFF, mm::W2S_BASIS_OFF + 0x20),
        "acc 偏移／基矩阵止"
    );
    let l = pass_line(minimap(), "例累加器三元逐位一致");
    assert_eq!(
        hex_after(l, "+") as usize,
        mm::W2S_SENTINEL_OFF,
        "+0x34 哨兵不变"
    );
    let mut g = Lcg(33);
    for k in 0..leading_count(l) {
        let b = g.mat();
        let (p, acc) = (g.vec3(), g.vec3());
        let mut blk = mm::PointBlock {
            words: [0.0; mm::W2S_BLOCK_WORDS],
        };
        blk.words[..9].copy_from_slice(&b);
        blk.words[9..12].copy_from_slice(&acc);
        blk.words[13] = 7.5;
        let before = blk.words;
        blk.accumulate(&p);
        let s = o_transform(&b, &p);
        for r in 0..3 {
            assert_eq!(
                bits(blk.words[9 + r]),
                bits(o_add(acc[r], s[r])),
                "点累加例 {k} 元 {r}"
            );
        }
        for (i, (w, old)) in blk
            .words
            .iter()
            .zip(before.iter())
            .take(mm::W2S_BLOCK_WORDS)
            .enumerate()
        {
            if !(9..12).contains(&i) {
                assert_eq!(bits(*w), bits(*old), "点累加例 {k} 字 {i} 不触");
            }
        }
        assert_eq!(blk.basis(), &b);
    }
}

// ═══════════════════════════
// H11 两向换算
// ═══════════════════════════

#[test]
fn h11_two_way_conversion_matches_summary_vectors() {
    // §4 ping 写入：切片地址自摘要头行；矩阵偏移与四界偏移自规则行。
    let head = line_with(minimap(), "§4 ping 写入片段 FUN_");
    assert_eq!(mm::PING_WRITE_VA, fn_va_after(head, "§4 ping 写入片段 "));
    let h = all_hex(head);
    assert_eq!(mm::PING_SLICE, (h[0], h[1]));
    assert_eq!(h[2] as usize, mm::PING_SLOT_STRIDE);
    let rule = all_hex(line_with(minimap(), "(px,py,pz) = apply(M("));
    assert_eq!(
        (
            rule[0] as usize,
            rule[1] as usize,
            rule[2] as usize,
            rule[3] as usize,
            rule[4] as usize
        ),
        (
            mm::M_PING_OFF,
            mm::PX_LO_OFF,
            mm::PX_HI_OFF,
            mm::PY_LO_OFF,
            mm::PY_HI_OFF
        ),
        "M(+0x750)；px=[+0x648],[+0x650]；py=[+0x644],[+0x64c]"
    );
    let stores = line_with(minimap(), "槽 +8／+0xc 先存未钳值");
    assert_eq!(
        (
            int_after(stores, "槽 +") as usize,
            hex_after(stores, "／+") as usize,
            hex_after(stores, "覆写；槽 +") as usize,
        ),
        (
            mm::PING_SLOT_X_OFF,
            mm::PING_SLOT_Y_OFF,
            mm::PING_SLOT_Z_OFF
        )
    );
    assert_eq!(hex_after(stores, "[ebp+") as usize, 0x10, "帧槽 [ebp+0x10]");
    assert!(stores.contains("置 1.0f"));

    // §4 定向例（恒等矩阵；探针各例界 py∈[lo,hi]、px∈[lo+1,hi+2]）：摘要行 (x, y, px, py)。
    let d = line_with(minimap(), "定向例（x, y → px, py）：");
    let lit = lit_after(d, "定向例（x, y → px, py）：");
    let rows = items(&lit);
    assert_eq!(rows.len(), 5);
    let identity: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    // 探针五例的 (lo, hi) 输入。
    let bounds = [
        [0.0f32, 100.0],
        [0.0, 100.0],
        [50.0, 50.0],
        [0.0, 100.0],
        [0.0, 100.0],
    ];
    for (k, (row, &[lo, hi])) in rows.iter().zip(&bounds).enumerate() {
        let f = items(row);
        let (x, y, px, py) = (
            as_f32(&f[0]).unwrap_or(f32::NAN),
            as_f32(&f[1]).unwrap_or(f32::NAN),
            as_f32(&f[2]),
            as_f32(&f[3]),
        );
        let w = mm::ping_write(&identity, x, y, lo + 1.0, hi + 2.0, lo, hi);
        match (px, py) {
            (Some(px), Some(py)) => assert_eq!(
                (
                    bits(w.slot.x),
                    bits(w.slot.y),
                    bits(w.slot.z),
                    bits(w.frame_flag)
                ),
                (bits(px), bits(py), 0, 0x3f80_0000),
                "定向例 {k}"
            ),
            _ => assert!(
                w.slot.x.is_nan() && w.slot.y.is_nan(),
                "定向例 {k}：x 或 y 为 NaN ⇒ (nan, nan)"
            ),
        }
    }

    // §4 随机 40 例（种子 44）：M（9 抽）→ lo=g/64 → x=g/8 → y=g/8 → hi=g/8+300；
    // px 界 [lo+1, hi+2]、py 界 [lo, hi]（探针两域错开，防串用）。
    let l = pass_line(minimap(), "例（40 随机矩阵");
    let (total, random) = (leading_count(l), int_after(l, "例（") as usize);
    assert_eq!(total, random + rows.len());
    let mut g = Lcg(44);
    for k in 0..random {
        let m = g.mat();
        let lo = (g.f() as f64 / 64.0) as f32;
        let x = (g.f() as f64 / 8.0) as f32;
        let y = (g.f() as f64 / 8.0) as f32;
        let hi = (g.f() as f64 / 8.0 + 300.0) as f32;
        let (px_lo, px_hi) = ((lo as f64 + 1.0) as f32, (hi as f64 + 2.0) as f32);
        let w = mm::ping_write(&m, x, y, px_lo, px_hi, lo, hi);
        let o = o_apply(&m, x, y);
        assert_eq!(w.unclamped.map(bits), o.map(bits), "ping 例 {k} 未钳三元");
        assert_eq!(
            bits(w.slot.x),
            bits(o_clamp(o[0], px_lo, px_hi)),
            "ping 例 {k} px"
        );
        assert_eq!(
            bits(w.slot.y),
            bits(o_clamp(o[1], lo, hi)),
            "ping 例 {k} py"
        );
        assert_eq!(
            (bits(w.slot.z), bits(w.frame_flag)),
            (0, 0x3f80_0000),
            "ping 例 {k}"
        );
    }
    // 钳制式独立点：界退化为点、无序不钳、越界取界、lo==v ⇒ 原值（−0 不动）。
    assert_eq!(mm::clamp(5.0, 5.0, 5.0), 5.0);
    assert!(
        mm::clamp(f32::NAN, 0.0, 1.0).is_nan(),
        "v 无序 ⇒ jbe ⇒ 原值"
    );
    assert_eq!(
        mm::clamp(1.0, f32::NAN, 1.0),
        1.0,
        "lo 无序 ⇒ ja 不取 ⇒ v<=hi ⇒ 原值"
    );
    assert_eq!(mm::clamp(0.5, 0.0, f32::NAN), 0.5, "hi 无序 ⇒ 原值");
    assert_eq!(mm::clamp(-0.0, 0.0, 1.0).to_bits(), (-0.0f32).to_bits());
    assert_eq!(mm::clamp(7.0, 0.0, 1.0), 1.0);
    assert_eq!(mm::clamp(-7.0, 0.0, 1.0), 0.0);

    // §5 相机目标→像素 40 例（种子 55）：同式无钳制、两输入不被改写。
    let head = line_with(minimap(), "§5 Draw 相机目标→像素片段");
    let h = all_hex(head);
    assert_eq!(mm::CAM_SLICE, (h[0], h[1]));
    assert_eq!(h[7] as usize, mm::M_PING_OFF, "相机目标同走 M(+0x750)");
    let l = pass_line(minimap(), "例三元逐位一致（与 §4 同系数同次序");
    assert!(l.contains("两输入未被改写"));
    let mut g = Lcg(55);
    for k in 0..leading_count(l) {
        let m = g.mat();
        let (x, y) = (g.f(), g.f());
        assert_eq!(
            mm::camera_target(&m, x, y).map(bits),
            o_apply(&m, x, y).map(bits),
            "相机目标例 {k}"
        );
    }

    // §7 按下 (u,v)→世界 40 例（种子 77；例 0 u=v=0 ⇒ 常数列）。
    let head = line_with(minimap(), "§7 按下片段");
    let h = all_hex(head);
    assert_eq!(mm::PRESS_SLICE, (h[0], h[1]));
    assert_eq!(
        (h[2] as usize, h[3] as usize),
        (mm::EVENT_U_OFF, mm::EVENT_V_OFF)
    );
    assert_eq!(h[4] as usize, mm::M_CLICK_OFF, "m=M(+0x72c)");
    let l = pass_line(minimap(), "例（含 u=v=0");
    assert!(l.contains("u=v=0 ⇒ (m[6], m[7] 常数列)"));
    let mut g = Lcg(77);
    for k in 0..leading_count(l) {
        let m = g.mat();
        let (u, v) = if k == 0 { (0.0, 0.0) } else { (g.f(), g.f()) };
        let o = o_apply(&m, u, v);
        assert_eq!(mm::uv_to_world(&m, u, v), (o[0], o[1]), "按下例 {k}");
        if k == 0 {
            assert_eq!(mm::uv_to_world(&m, u, v), (m[6], m[7]));
        }
    }
}

// ═══════════════════════════
// H12 视口四角
// ═══════════════════════════

#[test]
fn h12_viewport_corners_match_summary_vectors() {
    let head = line_with(minimap(), "§6 Draw 视口矩形片段");
    let h = all_hex(head);
    assert_eq!(mm::VIEW_SLICE, (h[0], h[1]));
    let corners = all_hex(line_with(minimap(), "[+0x584]="));
    assert_eq!(
        corners,
        mm::VIEW_CORNERS_OFF
            .iter()
            .map(|&c| c as u32)
            .collect::<Vec<_>>()
    );
    let l = pass_line(minimap(), "例四角 12 元逐位一致");
    assert!(l.contains("z 恒 +0.0"));
    assert!(l.contains("四个输入量未被改写"));
    let mut g = Lcg(66);
    for k in 0..leading_count(l) {
        let m = g.mat();
        let (x1, y1, x2, y2) = (g.f(), g.f(), g.f(), g.f());
        let (c1, c2) = (o_apply(&m, x1, y1), o_apply(&m, x2, y2));
        let hdx = o_mul(o_sub(c2[0], c1[0]), 0.5);
        let hdy = o_mul(o_sub(c2[1], c1[1]), 0.5);
        let (bx, by) = (bits(hdx), bits(hdy));
        let want = [
            bx ^ 0x8000_0000,
            by,
            0,
            bx ^ 0x8000_0000,
            by ^ 0x8000_0000,
            0,
            bx,
            by,
            0,
            bx,
            by ^ 0x8000_0000,
            0,
        ];
        let got: Vec<u32> = mm::viewport_corners(&m, x1, y1, x2, y2)
            .iter()
            .flatten()
            .map(|v| bits(*v))
            .collect();
        assert_eq!(got, want, "视口例 {k}");
    }
}

// ═══════════════════════════
// H13 alpha 脉冲
// ═══════════════════════════

fn check_alpha(t: f32, period: f32, t2: &mut Vec<u32>) {
    let tp = if t <= period || t.is_nan() || period.is_nan() {
        t
    } else {
        o_add(2.0, mm::neg(t))
    };
    let q = o_add(o_mul(o_div(tp, period), 127.0), 128.0);
    let want = (o_cvttss2si(q) & 0xff) << 24;
    assert_eq!(mm::alpha_pulse(t, period), want, "t={t} T={period}");
    assert_eq!(
        mm::alpha_byte(t, period) as u32,
        want >> 24,
        "t={t} T={period}"
    );
    if period == 2.0 {
        t2.push(want >> 24);
    }
}

#[test]
fn h13_alpha_pulse_matches_summary_vectors() {
    let head = line_with(minimap(), "§9 Draw alpha 脉冲片段");
    let h = all_hex(head);
    assert_eq!(mm::ALPHA_SLICE, (h[0], h[1]));
    assert_eq!(
        (h[2] as usize, h[3]),
        (mm::PULSE_TIME_OFF, mm::PULSE_PERIOD_VA)
    );
    let line = line_with(minimap(), "→ alpha：");
    let lit = lit_after(line, "alpha：");
    let listed: Vec<u32> = ints(&lit).iter().map(|&v| v as u32).collect();
    assert_eq!(listed.len(), 8);
    assert!(line.contains("T=2.0 时"));
    let l = pass_line(minimap(), "例 eax 逐位一致");
    let total = leading_count(l);
    assert!(l.contains("NaN ⇒ cvttss2si 定值 0x80000000 取低 8 位＝0"));
    // 探针 T 集 × t 集（t 值经 f64 计算后收窄——与探针 `wf` 同）。
    let mut t2 = Vec::new();
    let mut n = 0;
    for period in [1.0f32, 2.0, 0.75] {
        for t in [0.0, 0.25, 1.0, 1.5, 2.0, 2.5] {
            n += 1;
            check_alpha((period as f64 * t) as f32, period, &mut t2);
        }
        for t in [-1.0f32, f32::NAN] {
            n += 1;
            check_alpha(t, period, &mut t2);
        }
    }
    assert_eq!(n, total);
    assert_eq!(t2, listed, "T=2.0 的八个 alpha 字节");
    // 独立点：`cvttss2si` 向零截断、越界／NaN ⇒ 不定值。
    assert_eq!(
        (mm::cvttss2si(159.75), mm::cvttss2si(-62.5)),
        (159, (-62i32) as u32)
    );
    assert_eq!(mm::cvttss2si(3.0e9), 0x8000_0000);
    assert_eq!(mm::alpha_pulse(0.0, 2.0), 128 << 24);
    assert_eq!(mm::alpha_pulse(f32::NAN, 2.0), 0);
    assert_eq!(mm::PULSE_PERIOD_IMAGE, 1.0);
}

// ═══════════════════════════
// H14 拖拽事件块
// ═══════════════════════════

#[test]
fn h14_drag_event_block_matches_summary_vectors() {
    let head = line_with(minimap(), "§8 拖拽片段");
    let h = all_hex(head);
    assert_eq!(mm::DRAG_SLICE, (h[0], h[1]));
    assert_eq!(h[2] as usize, mm::DRAG_BUTTON_OFF);
    let fields = all_hex(line_with(minimap(), "CMinimapDragEvent 虚表"));
    assert_eq!(
        (fields[1], fields[3]),
        (mm::DRAG_EVENT_VT, mm::DRAG_EVENT_CODE)
    );
    let l = pass_line(minimap(), "例事件块八元");
    assert!(l.contains("虚表／+4／+8=0x10065／+0xc／+0x10 按钮／+0x14 wx／+0x18 wy／[ebp−4]"));
    // 探针同一 Lcg：先复现 §7 的 40 例（M 9 抽；例 0 不抽 u／v），再 §8 的 20 例。
    let mut g = Lcg(77);
    for k in 0..leading_count(pass_line(minimap(), "例（含 u=v=0")) {
        let _ = g.mat();
        if k != 0 {
            let _ = (g.f(), g.f());
        }
    }
    for k in 0..leading_count(l) {
        let m = g.mat();
        let (u, v) = (g.f(), g.f());
        let button = g.u32() | 1;
        let o = o_apply(&m, u, v);
        let want = [
            mm::DRAG_EVENT_VT,
            0,
            mm::DRAG_EVENT_CODE,
            0,
            button,
            bits(o[0]),
            bits(o[1]),
            0,
        ];
        assert_eq!(mm::drag_event(&m, u, v, button).words(), want, "拖拽例 {k}");
    }
}

// ═══════════════════════════
// H15 ctor 渐变表与容器长度
// ═══════════════════════════

#[test]
fn h15_ctor_gradient_and_lengths_match_summary_vectors() {
    // §10 渐变表：T[i]=0xff−i（256 项）；表前 1 项／表后 2 项哨兵不变。
    let head = line_with(minimap(), "§10 ctor ");
    let h = all_hex(head);
    assert_eq!(mm::GRADIENT_SLICE, (h[0], h[1]));
    assert_eq!(h[2] as usize, mm::GRADIENT_PTR_OFF);
    assert_eq!(
        mm::GRADIENT_LEN_OFF + 4,
        mm::GRADIENT_PTR_OFF,
        "E-0259 dword 下标 0x17e／0x17f"
    );
    assert_eq!((h[3], h[4]), (0xff, 0xff), "表[i] = 0xff − i，i = 0..0xff");
    assert_eq!(h[4] as usize + 1, mm::GRADIENT_LEN);
    let l = pass_line(minimap(), "例（两种哨兵");
    assert_eq!(leading_count(l), 2);
    assert!(l.contains("表前 1 项／表后 2 项哨兵不变"));
    assert!(l.contains("256 项逐项一致"));
    for (k, guard) in [0xdead_beefu32, 0x1357_2468].into_iter().enumerate() {
        let mut tab = vec![guard; mm::GRADIENT_LEN + 3];
        assert!(
            mm::gradient_table(&mut tab[1..1 + mm::GRADIENT_LEN]),
            "例 {k}"
        );
        let want: Vec<u32> = std::iter::once(guard)
            .chain((0..mm::GRADIENT_LEN as u32).map(|i| 0xff - i))
            .chain([guard, guard])
            .collect();
        assert_eq!(tab, want, "渐变表例 {k}");
        assert_eq!((tab[1], tab[mm::GRADIENT_LEN]), (0xff, 0), "首尾项");
    }
    let mut short = vec![0xdead_beefu32; mm::GRADIENT_LEN - 1];
    assert!(!mm::gradient_table(&mut short), "短表不写");
    assert!(short.iter().all(|&w| w == 0xdead_beef));
    assert_eq!(mm::GRADIENT_LOOP_COUNT as usize, mm::GRADIENT_LEN);

    // §11 两处容器长度写：切片、两容器基址、长度槽偏移与两写入槽自摘要头行。
    let head = line_with(minimap(), "§11 ctor 两处容器长度写");
    let h = all_hex(head);
    assert_eq!(mm::CONTAINER_SLICES, [(h[0], h[1]), (h[2], h[3])]);
    assert_eq!(
        (h[4] as usize, h[5] as usize),
        (mm::CONTAINER_BASE_OFF[0], mm::CONTAINER_BASE_OFF[1]),
        "lea eax,[edi+0x19c]／[edi+0x1ac]"
    );
    assert_eq!(
        int_after(head, "[eax+") as usize,
        mm::CONTAINER_LEN_SLOT,
        "[eax+4]=2"
    );
    assert_eq!(
        (h[6] as usize, h[7] as usize),
        (
            mm::CONTAINER_BASE_OFF[0] + mm::CONTAINER_LEN_SLOT,
            mm::CONTAINER_BASE_OFF[1] + mm::CONTAINER_LEN_SLOT
        ),
        "[+0x1a0]=2、[+0x1b0]=2"
    );
    let l = pass_line(minimap(), "站 eax＝容器基址");
    assert!(l.contains("两槽写 2（邻槽哨兵不变）"));
    let mut obj = vec![0xdead_beefu32; 0x818 / 4];
    mm::container_lengths(&mut obj);
    let changed: Vec<(usize, u32)> = obj
        .iter()
        .enumerate()
        .filter(|&(_, &w)| w != 0xdead_beef)
        .map(|(i, &w)| (i * 4, w))
        .collect();
    assert_eq!(changed, vec![(0x1a0, 2), (0x1b0, 2)]);
    assert_eq!(mm::CONTAINER_LENGTH, 2);
}

// ═══════════════════════════
// 小地图字节钉（minimap-static §1／§3／§4／§5）
// ═══════════════════════════

/// minimap-static §3 逐地址引证的真实字节（切片建模全集：ctor 虚表写／相机目标／
/// ping／按下／拖拽／视口／alpha；转录自 Game.dll 基线，sha256 钉在 `game_dll`）。
const MINIMAP_PINS: [(u32, &str); 113] = [
    (0x6f38_2178, "c7074c24996f"),     // mov dword ptr [edi], 0x6f99244c
    (0x6f34_aa1d, "e81e770300"),       // call 0x6f382140
    (0x6f3a_3236, "f30f109f5c070000"), // movss xmm3, dword ptr [edi + 0x75c]
    (0x6f3a_323e, "f30f108750070000"), // movss xmm0, dword ptr [edi + 0x750]
    (0x6f3a_325e, "f30f589f68070000"), // addss xmm3, dword ptr [edi + 0x768]
    (0x6f3a_326e, "f30f109f54070000"), // movss xmm3, dword ptr [edi + 0x754]
    (0x6f3a_328a, "f30f589f6c070000"), // addss xmm3, dword ptr [edi + 0x76c]
    (0x6f3a_329a, "f30f109f58070000"), // movss xmm3, dword ptr [edi + 0x758]
    (0x6f3a_32aa, "f30f589f70070000"), // addss xmm3, dword ptr [edi + 0x770]
    (0x6f39_32de, "f30f105d0c"),       // movss xmm3, dword ptr [ebp + 0xc]
    (0x6f39_32e6, "f30f105508"),       // movss xmm2, dword ptr [ebp + 8]
    (0x6f39_32eb, "f30f10ab5c070000"), // movss xmm5, dword ptr [ebx + 0x75c]
    (0x6f39_32f3, "f30f108350070000"), // movss xmm0, dword ptr [ebx + 0x750]
    (0x6f39_32fb, "f30f10a354070000"), // movss xmm4, dword ptr [ebx + 0x754]
    (0x6f39_3303, "f30f108b58070000"), // movss xmm1, dword ptr [ebx + 0x758]
    (0x6f39_3332, "f30f58ab68070000"), // addss xmm5, dword ptr [ebx + 0x768]
    (0x6f39_334a, "f30f58a36c070000"), // addss xmm4, dword ptr [ebx + 0x76c]
    (0x6f39_3359, "f30f588b70070000"), // addss xmm1, dword ptr [ebx + 0x770]
    (0x6f39_3361, "660fd66908"),       // movq qword ptr [ecx + 8], xmm5
    (0x6f39_336e, "894110"),           // mov dword ptr [ecx + 0x10], eax
    (0x6f39_337c, "c744f71000000000"), // mov dword ptr [edi + esi*8 + 0x10], 0
    (0x6f39_3384, "f30f108b44060000"), // movss xmm1, dword ptr [ebx + 0x644]
    (0x6f39_338c, "0f2fc8"),           // comiss xmm1, xmm0
    (0x6f39_3397, "770d"),             // ja 0x6f3933a6
    (0x6f39_338f, "f30f10934c060000"), // movss xmm2, dword ptr [ebx + 0x64c]
    (0x6f39_3399, "0f2fc2"),           // comiss xmm0, xmm2
    (0x6f39_339c, "7605"),             // jbe 0x6f3933a3
    (0x6f39_33a6, "f30f108348060000"), // movss xmm0, dword ptr [ebx + 0x648]
    (0x6f39_33ae, "0f2fc3"),           // comiss xmm0, xmm3
    (0x6f39_33b9, "770d"),             // ja 0x6f3933c8
    (0x6f39_33b1, "f30f109350060000"), // movss xmm2, dword ptr [ebx + 0x650]
    (0x6f39_33bb, "0f2fda"),           // comiss xmm3, xmm2
    (0x6f39_33be, "7605"),             // jbe 0x6f3933c5
    (0x6f39_33cb, "f30f114108"),       // movss dword ptr [ecx + 8], xmm0
    (0x6f39_33d0, "f30f114cf70c"),     // movss dword ptr [edi + esi*8 + 0xc], xmm1
    (0x6f39_33d6, "c744f72001000000"), // mov dword ptr [edi + esi*8 + 0x20], 1
    (0x6f3a_2ebf, "f30f109e38070000"), // movss xmm3, dword ptr [esi + 0x738]
    (0x6f3a_2eca, "f30f595f28"),       // mulss xmm3, dword ptr [edi + 0x28]
    (0x6f3a_2ecf, "f30f10862c070000"), // movss xmm0, dword ptr [esi + 0x72c]
    (0x6f3a_2ed7, "f30f594724"),       // mulss xmm0, dword ptr [edi + 0x24]
    (0x6f3a_2ee0, "f30f10863c070000"), // movss xmm0, dword ptr [esi + 0x73c]
    (0x6f3a_2eed, "f30f589e44070000"), // addss xmm3, dword ptr [esi + 0x744]
    (0x6f3a_2ef5, "f30f115d08"),       // movss dword ptr [ebp + 8], xmm3
    (0x6f3a_2efa, "f30f109e30070000"), // movss xmm3, dword ptr [esi + 0x730]
    (0x6f3a_2f0b, "f30f589e48070000"), // addss xmm3, dword ptr [esi + 0x748]
    (0x6f3a_2f13, "f30f115df0"),       // movss dword ptr [ebp - 0x10], xmm3
    (0x6f3a_2f18, "e8e301feff"),       // call 0x6f383100
    (0x6f3a_2f28, "8945e4"),           // mov dword ptr [ebp - 0x1c], eax
    (0x6f3a_2f2d, "f30f1145e8"),       // movss dword ptr [ebp - 0x18], xmm0
    (0x6f3a_2f41, "f30f1145ec"),       // movss dword ptr [ebp - 0x14], xmm0
    (0x6f3a_2f46, "ff5010"),           // call dword ptr [eax + 0x10]
    (0x6f3a_2e61, "858608060000"),     // test dword ptr [esi + 0x608], eax
    (0x6f3a_2e71, "89860c060000"),     // mov dword ptr [esi + 0x60c], eax
    (0x6f3a_2e77, "e8549ad1ff"),       // call 0x6f0bc8d0
    (0x6f3a_2e7c, "6864000100"),       // push 0x10064
    (0x6f3a_2e83, "e84838cbff"),       // call 0x6f0566d0
    (0x6f3a_2e90, "8b8604060000"),     // mov eax, dword ptr [esi + 0x604]
    (0x6f3a_2eb2, "e89903faff"),       // call 0x6f343250
    (0x6f3a_2f4b, "83ff01"),           // cmp edi, 1
    (0x6f3a_2f58, "c7860c06000000000000"), // mov dword ptr [esi + 0x60c], 0
    (0x6f3a_301b, "f30f10862c070000"), // movss xmm0, dword ptr [esi + 0x72c]
    (0x6f3a_3023, "f30f10a638070000"), // movss xmm4, dword ptr [esi + 0x738]
    (0x6f3a_302b, "f30f594724"),       // mulss xmm0, dword ptr [edi + 0x24]
    (0x6f3a_3033, "f30f596728"),       // mulss xmm4, dword ptr [edi + 0x28]
    (0x6f3a_3038, "c745e065000100"),   // mov dword ptr [ebp - 0x20], 0x10065
    (0x6f3a_303f, "f30f109e30070000"), // movss xmm3, dword ptr [esi + 0x730]
    (0x6f3a_3053, "c745d87825996f"),   // mov dword ptr [ebp - 0x28], 0x6f992578
    (0x6f3a_305a, "f30f10863c070000"), // movss xmm0, dword ptr [esi + 0x73c]
    (0x6f3a_3067, "f30f58a644070000"), // addss xmm4, dword ptr [esi + 0x744]
    (0x6f3a_3073, "f30f589e48070000"), // addss xmm3, dword ptr [esi + 0x748]
    (0x6f3a_3081, "8b860c060000"),     // mov eax, dword ptr [esi + 0x60c]
    (0x6f3a_308f, "f30f1165ec"),       // movss dword ptr [ebp - 0x14], xmm4
    (0x6f3a_3094, "f30f115df0"),       // movss dword ptr [ebp - 0x10], xmm3
    (0x6f3a_3099, "ff5010"),           // call dword ptr [eax + 0x10]
    (0x6f3a_2fee, "83be0c06000000"),   // cmp dword ptr [esi + 0x60c], 0
    (0x6f3a_34b5, "f30f10975c070000"), // movss xmm2, dword ptr [edi + 0x75c]
    (0x6f3a_34bf, "f30f108750070000"), // movss xmm0, dword ptr [edi + 0x750]
    (0x6f3a_34c7, "f30f598518ffffff"), // mulss xmm0, dword ptr [ebp - 0xe8]
    (0x6f3a_34d9, "f30f59951cffffff"), // mulss xmm2, dword ptr [ebp - 0xe4]
    (0x6f3a_34e7, "f30f108f60070000"), // movss xmm1, dword ptr [edi + 0x760]
    (0x6f3a_350d, "f30f108754070000"), // movss xmm0, dword ptr [edi + 0x754]
    (0x6f3a_3515, "f30f598518ffffff"), // mulss xmm0, dword ptr [ebp - 0xe8]
    (0x6f3a_351d, "f30f59adfcfeffff"), // mulss xmm5, dword ptr [ebp - 0x104]
    (0x6f3a_3525, "f30f10a760070000"), // movss xmm4, dword ptr [edi + 0x760]
    (0x6f3a_3539, "f30f5985f8feffff"), // mulss xmm0, dword ptr [ebp - 0x108]
    (0x6f3a_3541, "f30f589768070000"), // addss xmm2, dword ptr [edi + 0x768]
    (0x6f3a_3549, "f30f59a5fcfeffff"), // mulss xmm4, dword ptr [ebp - 0x104]
    (0x6f3a_3551, "f30f588f6c070000"), // addss xmm1, dword ptr [edi + 0x76c]
    (0x6f3a_355d, "f30f108754070000"), // movss xmm0, dword ptr [edi + 0x754]
    (0x6f3a_3565, "f30f5985f8feffff"), // mulss xmm0, dword ptr [ebp - 0x108]
    (0x6f3a_356d, "f30f58af68070000"), // addss xmm5, dword ptr [edi + 0x768]
    (0x6f3a_3579, "f30f1005880d956f"), // movss xmm0, dword ptr [0x6f950d88]
    (0x6f3a_3581, "f30f5cea"),         // subss xmm5, xmm2
    (0x6f3a_358d, "f30f59e8"),         // mulss xmm5, xmm0
    (0x6f3a_3591, "f30f5ce1"),         // subss xmm4, xmm1
    (0x6f3a_3598, "0f571590a5956f"),   // xorps xmm2, xmmword ptr [0x6f95a590]
    (0x6f3a_359f, "f30f59e0"),         // mulss xmm4, xmm0
    (0x6f3a_35b4, "660fd68784050000"), // movq qword ptr [edi + 0x584], xmm0
    (0x6f3a_35cf, "660fd69790050000"), // movq qword ptr [edi + 0x590], xmm2
    (0x6f3a_35f0, "660fd6879c050000"), // movq qword ptr [edi + 0x59c], xmm0
    (0x6f3a_3611, "660fd6afa8050000"), // movq qword ptr [edi + 0x5a8], xmm5
    (0x6f3a_377d, "f30f108f04040000"), // movss xmm1, dword ptr [edi + 0x404]
    (0x6f3a_3785, "f30f1015ac9bb66f"), // movss xmm2, dword ptr [0x6fb69bac]
    (0x6f3a_378d, "0f2fca"),           // comiss xmm1, xmm2
    (0x6f3a_3796, "760e"),             // jbe 0x6f3a37a6
    (0x6f3a_3798, "f30f100598ad956f"), // movss xmm0, dword ptr [0x6f95ad98]
    (0x6f3a_37a0, "f30f5cc1"),         // subss xmm0, xmm1
    (0x6f3a_37a9, "f30f5ec2"),         // divss xmm0, xmm2
    (0x6f3a_37b0, "f30f5905c041966f"), // mulss xmm0, dword ptr [0x6f9641c0]
    (0x6f3a_37b8, "f30f58050cd8956f"), // addss xmm0, dword ptr [0x6f95d80c]
    (0x6f3a_37c0, "f30f2cc0"),         // cvttss2si eax, xmm0
    (0x6f3a_37c4, "0fb6c0"),           // movzx eax, al
    (0x6f3a_37c7, "c1e018"),           // shl eax, 0x18
];

#[test]
fn minimap_byte_gates() {
    // §1 虚表槽（PASS 行逐槽 `+0xNN=FUN_xxxxxxxx`）。
    let vt = static_line(minimap_static(), "CMinimap 虚表 ");
    let vtable = u32::from_str_radix(
        vt.split_once("CMinimap 虚表 0x")
            .unwrap()
            .1
            .split('：')
            .next()
            .unwrap(),
        16,
    )
    .unwrap();
    assert_eq!(mm::VT, vtable);
    let slots: Vec<(u32, u32)> = vt
        .rsplit_once('：')
        .unwrap()
        .1
        .split(['、', '；'])
        .filter(|tok| tok.contains("=FUN_"))
        .map(|tok| {
            let (off, f) = tok.trim().split_once("=FUN_").unwrap();
            (
                u32::from_str_radix(off.trim_start_matches("+0x"), 16).unwrap(),
                u32::from_str_radix(f, 16).unwrap(),
            )
        })
        .collect();
    assert_eq!(slots.len(), 9);
    let slot = |off: u32| slots.iter().find(|s| s.0 == off).unwrap().1;
    assert_eq!(slot(0x30), mm::DRAW_VA);
    assert_eq!(slot(0x38), mm::PRESS_VA);
    assert_eq!(slot(0x40), mm::DRAG_VA);

    // §5 浮点常量位型（逐 dword）。
    let mut consts = Vec::new();
    for l in minimap_static().lines() {
        let Some(rest) = l.trim().strip_prefix("0x") else {
            continue;
        };
        let Some((va, tail)) = rest.split_once(" = 0x") else {
            continue;
        };
        let Some((raw, value)) = tail.split_once(" (") else {
            continue;
        };
        consts.push((
            u32::from_str_radix(va, 16).unwrap(),
            u32::from_str_radix(raw, 16).unwrap(),
            value.trim_end_matches(')').parse::<f64>().unwrap(),
        ));
    }
    assert_eq!(consts.len(), 13);
    let const_at = |va: u32| consts.iter().find(|c| c.0 == va).unwrap().1;
    assert_eq!(const_at(mm::CONST_HALF_VA), 0x3f00_0000, "0.5");
    assert_eq!(const_at(mm::CONST_TWO_VA), 0x4000_0000, "2.0");
    assert_eq!(const_at(mm::CONST_127_VA), 0x42fe_0000, "127.0");
    assert_eq!(const_at(mm::CONST_128_VA), 0x4300_0000, "128.0");
    assert_eq!(const_at(mm::SIGN_MASK_VA), 0x8000_0000, "−0.0 符号掩码");
    // §4 周期像内位型（摘要载小端字节串 `0000803f`＝1.0f）。
    let period = line_with(minimap_static(), "像内位型＝");
    let text = period
        .split_once("像内位型＝")
        .unwrap()
        .1
        .split('（')
        .next()
        .unwrap();
    let le: [u8; 4] =
        std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap());
    let want_period = u32::from_le_bytes(le);
    assert_eq!(f32::from_bits(want_period), mm::PULSE_PERIOD_IMAGE);

    // 引证行在档（逐地址）＋ Game.dll 字节门（语料在场）。
    for &(va, _) in &MINIMAP_PINS {
        let cited = line_with(minimap_static(), &format!("{va:#x}  "));
        assert!(
            cited.trim_start().starts_with(&format!("{va:#x} ")),
            "{cited}"
        );
    }
    let Some(data) = game_dll() else {
        return;
    };
    let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
    for &(va, hex) in &MINIMAP_PINS {
        let rva = img
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
        let got = img.read(rva, hex.len() / 2).unwrap();
        let want: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        assert_eq!(got, want, "{va:#010x}");
    }
    for &(va, raw, value) in &consts {
        assert_eq!(u32_at(&img, va), raw, "常量 {va:#010x}");
        assert_eq!(f32::from_bits(raw) as f64, value, "常量值 {va:#010x}");
    }
    assert_eq!(u32_at(&img, mm::PULSE_PERIOD_VA), want_period);
    assert_eq!(mm::PULSE_PERIOD_IMAGE.to_bits(), want_period);
    for &(off, f) in &slots {
        assert_eq!(u32_at(&img, vtable + off), f, "vt+{off:#x}");
    }
}

// ═══════════════════════════
// C 段 H16–H21：肖像·信息条纯核
// （portrait-emu §1–§10；portrait-static §1／§3／§6）
// ═══════════════════════════

/// 探针 `sar(v, n)`：32 位算术右移（结果按 32 位截断）。
fn o_sar(v: u32, n: u32) -> u32 {
    if v & 0x8000_0000 != 0 {
        (v >> n).wrapping_sub(1 << (32 - n))
    } else {
        v >> n
    }
}

/// 探针 `safemul(a, b)`（`FUN_6f0527e0` 整数码自写乘）逐式转录。
fn o_safemul(a: u32, b: u32) -> u32 {
    let sign = (a ^ b) & 0x8000_0000;
    let (ea, eb) = (a & 0x7f80_0000, b & 0x7f80_0000);
    let (ma, mb) = (a & 0x007f_ffff, b & 0x007f_ffff);
    if mb == 0 || ma == 0 {
        if ea == 0 || eb == 0 {
            return 0;
        }
        let ecx = ea.wrapping_add(0xc080_0000);
        let eax = eb.wrapping_add(ecx);
        let mut ecx = eax;
        let eax = eax.wrapping_add(0xff80_0000);
        ecx |= ma;
        let eax = !o_sar(eax, 31);
        ecx |= mb;
        ecx |= sign;
        return ecx & eax;
    }
    let ma = ma | 0xff80_0000;
    let mb = mb | 0xff80_0000;
    let esi = eb.wrapping_sub(0x3f80_0000);
    let (eax, ebx) = (ma << 8, mb << 8);
    let esi = esi.wrapping_add(ea);
    let mut edx = ((u64::from(eax) * u64::from(ebx)) >> 32) as u32;
    let cl = edx >> 31;
    edx >>= cl;
    edx >>= 7;
    let eax = esi.wrapping_sub(0x0080_0000);
    let ecx = (cl << 23).wrapping_add(esi);
    let edx = (edx & 0x007f_ffff) | ecx | sign;
    edx & !o_sar(eax, 31)
}

/// 探针 `recip(x, T)`（`FUN_6f053ff0`：查表＋一步修正）逐式转录；`t`＝
/// Game.dll `0x6f952fc0` 起 1025 词。
fn o_recip(x: u32, t: &[u32]) -> u32 {
    let ebx = x;
    let esi = ebx & 0x007f_ffff;
    let edx = (esi >> 13) as usize;
    let esi = esi << 19;
    let ecx = (((esi >> 13) | esi) >> 13) | esi;
    let edi = t[edx];
    let eax = edi.wrapping_sub(t[edx + 1]);
    let eax_exp = ebx & 0x7f80_0000;
    let edi = edi.wrapping_sub(((u64::from(eax) * u64::from(ecx)) >> 32) as u32);
    let edi = edi.wrapping_sub(eax_exp);
    let ebx = ebx & 0x8000_0000;
    let edi = edi.wrapping_add(0x7e80_0000);
    let ebx = ebx | edi;
    let eax = !o_sar(edi.wrapping_sub(0x0080_0000), 31);
    ebx & eax
}

/// 探针 `safediv(a, b)`（`FUN_6f052af0`；a＝栈参分母、b＝edx）。
fn o_safediv(a: u32, b: u32, t: &[u32]) -> u32 {
    if a == b {
        0x3f80_0000
    } else {
        o_safemul(b, o_recip(a, t))
    }
}

/// 探针 `life_frac(life, mx)`（`FUN_6f398ff0`）。
fn o_life_frac(life: u32, mx: u32, t: &[u32]) -> u32 {
    if mx == 0 || mx == 0x8000_0000 {
        0
    } else {
        o_safediv(mx, life, t)
    }
}

/// 探针 `cvtt(x)`（`cvttss2si`）。
fn o_cvtt(x: f32) -> u32 {
    let v = x as f64;
    if x.is_nan() || !(-2147483648.0..2147483648.0).contains(&v) {
        return 0x8000_0000;
    }
    v.trunc() as i64 as u32
}

/// 探针 `fneg`（符号位翻转）。
fn o_fneg(x: f32) -> f32 {
    f32::from_bits(x.to_bits() ^ 0x8000_0000)
}

/// 探针 `hp_color(frac)`（§5 色段；断点常数取摘要 §6 位型）。
fn o_hp_color(frac: f32, c03: f32, c06: f32, c08: f32) -> u32 {
    let (r, g) = if frac > c06 {
        (
            o_cvtt(o_add(
                255.0,
                o_fneg(o_mul(o_mul(o_add(frac, o_fneg(0.5)), 255.0), 2.0)),
            )) & 0xff,
            0xff,
        )
    } else if frac > c03 {
        (0xff, o_cvtt(o_mul(o_div(frac, c06), 255.0)) & 0xff)
    } else {
        (0xff, o_cvtt(o_mul(o_div(frac, c08), 255.0)) & 0xff)
    };
    0xff00_0000 | (r << 16) | (g << 8)
}

/// `math.frexp(lo)[1]`（lo＞0）：双精度阶码字段 −1022。
fn o_frexp_exp(lo: f64) -> i32 {
    ((lo.to_bits() >> 52) & 0x7ff) as i32 - 1022
}

/// 探针 `ulps(x, y)`（按较小者末位计，银行家舍入）。
fn o_ulps(x: f64, y: f64) -> usize {
    if x == y {
        return 0;
    }
    let lo = x.abs().min(y.abs());
    if lo == 0.0 {
        return 1 << 30;
    }
    let e = o_frexp_exp(lo);
    let step = if e >= -125 {
        2.0f64.powi(e - 24)
    } else {
        2.0f64.powi(-149)
    };
    ((x - y).abs() / step).round_ties_even() as usize
}

/// `x·2^ex ⋚ y·2^ey`（x、y 非 0）：先比最高位序，再把两数顶位对齐逐位比。
fn cmp_pow2(x: u128, ex: i32, y: u128, ey: i32) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let bx = 128 - x.leading_zeros();
    let by = 128 - y.leading_zeros();
    let top = (bx as i32 + ex).cmp(&(by as i32 + ey));
    if top != Ordering::Equal {
        return top;
    }
    (x << (128 - bx)).cmp(&(y << (128 - by)))
}

/// 探针 `fdiv(a, b)`（`rnd(Fraction(a)/Fraction(b))`：两**双精度**的精确商
/// → float32 单次「最近偶」舍入；a、b 有限、非次正规）。实现：f64 商收窄到
/// f32；仅当 f64 商恰落 float32 中点（尾数 bit28=1 且低 28 位为 0）时，收窄
/// 结果依赖被舍去的尾数——此时用整数精确比较 `|a/b| ⋚ |q|` 定侧（其余情形
/// 精确商与 f64 商在中点同侧，收窄结果不变）。
fn o_fdiv_f64(a: f64, b: f64) -> f32 {
    use std::cmp::Ordering;
    if a == 0.0 {
        return if a.is_sign_negative() != b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    let q = a / b;
    let f = q as f32;
    if q.to_bits() & ((1u64 << 29) - 1) != (1u64 << 28) {
        return f;
    }
    let decomp = |x: f64| -> (u128, i32) {
        let bits = x.to_bits();
        (
            u128::from(bits & ((1u64 << 52) - 1) | (1u64 << 52)),
            (((bits >> 52) & 0x7ff) as i32) - 1023 - 52,
        )
    };
    let (la, ea) = decomp(a.abs());
    let (lb, eb) = decomp(b.abs());
    let (lq, eq) = decomp(q.abs());
    let side = cmp_pow2(la, ea, lq * lb, eq + eb);
    let up = (f as f64).abs() > q.abs();
    let mag = i64::from(f.to_bits() & 0x7fff_ffff);
    let adj = match (side, up) {
        (Ordering::Greater, false) => mag + 1,
        (Ordering::Less, true) => mag - 1,
        _ => mag,
    };
    let sign = u32::from((a < 0.0) != (b < 0.0)) << 31;
    f32::from_bits(sign | adj as u32)
}

/// Game.dll 倒数表 `0x6f952fc0` 起 1025 词。
fn recip_table(img: &war3::pe::PeImage) -> Vec<u32> {
    (0..pt::RECIP_TABLE_LEN as u32)
        .map(|i| u32_at(img, pt::RECIP_TABLE_VA + 4 * i))
        .collect()
}

/// 十六进制 token（可无 `0x` 前缀）。
fn hex_u32(tok: &str) -> u32 {
    u32::from_str_radix(tok.trim_start_matches("0x"), 16).unwrap()
}

/// static §6 浮点常量行 `(VA, 位型, 值)`。
fn float_consts(text: &'static str) -> Vec<(u32, u32, f64)> {
    let mut consts = Vec::new();
    for l in text.lines() {
        let Some(rest) = l.trim().strip_prefix("0x") else {
            continue;
        };
        let Some((va, tail)) = rest.split_once(" = 0x") else {
            continue;
        };
        let Some((raw, value)) = tail.split_once(" (") else {
            continue;
        };
        consts.push((
            u32::from_str_radix(va, 16).unwrap(),
            u32::from_str_radix(raw, 16).unwrap(),
            value.trim_end_matches(')').parse::<f64>().unwrap(),
        ));
    }
    consts
}

/// 摘要 `va → 位型`。
fn raw_at(consts: &[(u32, u32, f64)], va: u32) -> u32 {
    consts.iter().find(|c| c.0 == va).unwrap().1
}

/// `§n …` 节头块（节标题行至下一 `[PASS]` 行前）。
fn section(text: &'static str, title: &str) -> String {
    text.lines()
        .skip_while(|l| !l.starts_with(title))
        .take_while(|l| !l.starts_with("[PASS]"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
#[allow(clippy::neg_cmp_op_on_partial_ord)] // 偏差环循环条件照探针逐字转录（mx ≤ 0 或 NaN 即跳）
fn h16_softfloat_and_life_fraction() {
    // 表身份（emu 首行；static §6：1025 项逐字节钉）。
    let head = line_with(portrait(), "倒数表 0x6f952fc0：1025 项");
    assert_eq!(hex_after(head, "倒数表 "), pt::RECIP_TABLE_VA);
    assert_eq!(
        pt::RECIP_TABLE_LEN,
        int_after(head, "0x6f952fc0：") as usize
    );
    let Some(data) = game_dll() else {
        return;
    };
    let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
    let t = recip_table(&img);
    assert_eq!(t[0], hex_after(head, "T[0]="));
    assert_eq!(t[1], hex_after(head, "T[1]="));
    assert_eq!(t[1023], hex_after(head, "T[1023]="));
    assert_eq!(t[1024], hex_after(head, "T[1024]="));

    // §1 乘 FUN_6f0527e0。
    let h1 = section(portrait(), "§1 乘 ");
    assert_eq!(pt::MUL_VA, fn_va_after(&h1, "§1 乘 "));
    let l1 = pass_line(portrait(), "96 随机全位型＋15 定向");
    let mut g = Lcg(101);
    let mut rnd32 = || g.u32() | ((g.u32() & 1) << 31);
    let mut cases: Vec<(u32, u32)> = (0..96).map(|_| (rnd32(), rnd32())).collect();
    cases.extend([
        (0x3F800000, 0x3F800000),
        (0x3F800000, 0x40000000),
        (0, 0x40000000),
        (0x80000000, 0x40000000),
        (0x7F800000, 0x3F800000),
        (0x3F800000, 0x7F800000),
        (0x7FC00000, 0x3F800000),
        (0x3F800000, 0x7FC00000),
        (0x00000001, 0x3F800000),
        (0x00000001, 0x007FFFFF),
        (0x7F000000, 0x7F000000),
        (0x7E800000, 0x7E800000),
        (0x00800000, 0x00800000),
        (0x3F7FFFFF, 0x3F7FFFFF),
        (0xBF000000, 0x40000000),
    ]);
    assert_eq!(cases.len(), leading_count(l1));
    for (a, b) in cases {
        assert_eq!(
            pt::soft_mul(f32::from_bits(a), f32::from_bits(b)).to_bits(),
            o_safemul(a, b),
            "§1 ({a:#010x},{b:#010x})"
        );
    }

    // §2 近似倒数 FUN_6f053ff0。
    let h2 = section(portrait(), "§2 近似倒数 ");
    assert_eq!(pt::RECIP_VA, fn_va_after(&h2, "§2 近似倒数 "));
    let l2 = pass_line(portrait(), "96 随机全位型＋12 定向");
    let mut g = Lcg(202);
    let mut rnd32 = || g.u32() | ((g.u32() & 1) << 31);
    let mut xs: Vec<u32> = (0..96).map(|_| rnd32()).collect();
    xs.extend([
        0x3F800000, 0x40000000, 0x3F000000, 0, 0x80000000, 0x7F800000, 0xFF800000, 0x7FC00000,
        0x00000001, 0x00800000, 0x3F7FFFFF, 0x3F800001,
    ]);
    assert_eq!(xs.len(), leading_count(l2));
    for x in xs {
        assert_eq!(
            pt::soft_rcp(f32::from_bits(x)).to_bits(),
            o_recip(x, &t),
            "§2 ({x:#010x})"
        );
    }
    assert!(l2.contains("recip(1.0)=1.0f"));
    assert_eq!(pt::soft_rcp(1.0).to_bits(), 0x3f80_0000);
    let in_place = pass_line(portrait(), "原位写：");
    let from = hex_after(in_place, "（");
    let to = hex_after(in_place, "→ ");
    assert_eq!(pt::soft_rcp(f32::from_bits(from)).to_bits(), to);

    // §3「安全除」FUN_6f052af0：探针例 (a, b)＝(栈参, edx) ⇒ 商＝b·recip(a)
    // ＝产品 soft_div(分子 b, 分母 a)。位型相等 ⇒ 1.0f（+0 对 −0 不相等）。
    let h3 = section(portrait(), "§3 「安全除」");
    assert_eq!(pt::DIV_VA, fn_va_after(&h3, "§3 「安全除」"));
    let l3 = pass_line(portrait(), "64 随机全位型＋7 定向");
    let mut g = Lcg(303);
    let mut rnd32 = || g.u32() | ((g.u32() & 1) << 31);
    let mut cases: Vec<(u32, u32)> = (0..64).map(|_| (rnd32(), rnd32())).collect();
    cases.extend([
        (0x3F800000, 0x3F800000),
        (0x3F800000, 0x40000000),
        (0, 0x80000000),
        (0x80000000, 0),
        (0x40490FDB, 0x3F800000),
        (0x7FC00000, 0x3F800000),
        (0x3F800000, 0),
    ]);
    assert_eq!(cases.len(), leading_count(l3));
    for (a, b) in cases {
        assert_eq!(
            pt::soft_div(f32::from_bits(b), f32::from_bits(a)).to_bits(),
            o_safediv(a, b, &t),
            "§3 ({a:#010x},{b:#010x})"
        );
    }
    // 偏差环（同一 LCG 流续抽）：产品值对 IEEE 商的 ulp 距离与不等组数＝摘要行。
    // 探针式：`mx=float(g.f()*400.0)`、`life=g.f()*mx 或 mx` 皆为**未收窄的双精度**
    // ——只有软浮点路 `bits(mx)`／`bits(life)` 才收窄到 float32；IEEE 参照
    // `fdiv(life, mx)`＝两双精度之精确商单次舍入（`o_fdiv_f64`）。
    let l3d = pass_line(portrait(), "与 IEEE 除法的偏差（");
    let (mut worst, mut cnt, mut ran) = (0usize, 0usize, 0usize);
    for _ in 0..int_after(l3d, "偏差（") {
        let mx = g.f() as f64 * 400.0;
        if !(mx > 0.0) {
            continue;
        }
        let life = if g.u32() & 1 != 0 {
            g.f() as f64 * mx
        } else {
            mx
        };
        ran += 1;
        let (mx32, life32) = ((mx as f32).to_bits(), (life as f32).to_bits());
        let got = pt::life_frac(f32::from_bits(life32), f32::from_bits(mx32));
        assert_eq!(got.to_bits(), o_life_frac(life32, mx32, &t));
        let ieee = o_fdiv_f64(life, mx);
        worst = worst.max(o_ulps(got as f64, ieee as f64));
        cnt += usize::from(got != ieee);
    }
    assert_eq!(worst, int_after(l3d, "最大 ") as usize, "最大 ulp");
    assert_eq!(cnt, int_after(l3d, "不等 ") as usize, "不等组数");
    assert!(ran > cnt && cnt > 0, "偏差环须有实际组数：{ran}");

    // §4 生命比例 FUN_6f398ff0。
    let h4 = section(portrait(), "§4 生命比例 ");
    assert_eq!(pt::LIFE_FRAC_VA, fn_va_after(&h4, "§4 生命比例 "));
    assert_eq!(pt::ZERO_UNIT_VA, hex_after(&h4, "max 与 ["));
    assert_eq!(
        pt::LIFE_GETTER_OFF,
        hex_after(&h4, "否则 life=vt+") as usize
    );
    assert_eq!(pt::MAX_LIFE_GETTER_OFF, hex_after(&h4, "max=vt+") as usize);
    assert_eq!(pt::ZERO_IMAGE, 0.0);
    assert_eq!(pt::ZERO_IMAGE.to_bits(), 0);
    let l4 = pass_line(portrait(), "48 随机全位型＋10 定向");
    let out_line = line_with(portrait(), "定向例输出：");
    let outs: Vec<f64> = out_line
        .split_once("定向例输出：")
        .unwrap()
        .1
        .split_whitespace()
        .map(|tok| tok.parse().unwrap())
        .collect();
    assert_eq!(outs.len(), 9);
    let mut g = Lcg(404);
    let mut rnd32 = || g.u32() | ((g.u32() & 1) << 31);
    let mut cases: Vec<(u32, u32)> = (0..48).map(|_| (rnd32(), rnd32())).collect();
    cases.extend([
        (0x3F800000, 0),
        (0x3F800000, 0x80000000),
        (0x3F800000, 0x7FC00000),
        (0x42C80000, 0x42C80000),
        (0x40000000, 0x42C80000),
        (0x3F000000, 0x42C80000),
        (0xBF000000, 0x42C80000),
        (0x7FC00000, 0x42C80000),
        (0, 0x42C80000),
        (0x42480000, 0x40490FDB),
    ]);
    assert_eq!(cases.len(), leading_count(l4));
    for (k, (life, mx)) in cases.iter().enumerate() {
        let got = pt::life_frac(f32::from_bits(*life), f32::from_bits(*mx));
        assert_eq!(got.to_bits(), o_life_frac(*life, *mx, &t), "§4 #{k}");
        if (48..57).contains(&k) {
            assert_eq!(got as f64, outs[k - 48], "§4 定向 #{k}");
        }
    }
}

#[test]
fn h17_hp_text_color() {
    let consts = float_consts(portrait_static());
    assert_eq!(consts.len(), 10);
    let l = pass_line(portrait(), "13 定向＋40 随机");
    assert_eq!(leading_count(l), 13 + 40);
    let h = line_with(portrait(), "§5 肖像 HP 文本色段 ");
    assert_eq!(pt::HP_COLOR_SLICE.0, hex_after(h, "文本色段 "));
    assert_eq!(pt::HP_COLOR_SLICE.1, hex_after(h, ".."));
    assert_eq!(
        pt::HP_COLOR_INIT,
        hex_after(line_with(portrait(), "色块初值 0x"), "色块初值 ")
    );
    // 断点常数：值定义、位型进断言（摘要 §6）。
    assert_eq!(pt::HP_HIGH.to_bits(), raw_at(&consts, pt::HP_HIGH_VA));
    assert_eq!(pt::HP_LOW.to_bits(), raw_at(&consts, pt::HP_LOW_VA));
    assert_eq!(
        pt::HP_LOW_DIVISOR.to_bits(),
        raw_at(&consts, pt::HP_LOW_DIVISOR_VA)
    );
    assert_eq!(pt::HP_MID.to_bits(), raw_at(&consts, pt::HP_MID_VA));
    assert_eq!(pt::BYTE_MAX.to_bits(), raw_at(&consts, pt::BYTE_MAX_VA));
    assert_eq!(pt::TWO.to_bits(), raw_at(&consts, pt::TWO_VA));
    let (c03, c06, c08) = (
        f32::from_bits(raw_at(&consts, pt::HP_LOW_VA)),
        f32::from_bits(raw_at(&consts, pt::HP_HIGH_VA)),
        f32::from_bits(raw_at(&consts, pt::HP_LOW_DIVISOR_VA)),
    );
    let Some(data) = game_dll() else {
        return;
    };
    let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
    let t = recip_table(&img);

    // 定向行 `frac→(R,G)`。
    let row_line = line_with(portrait(), "定向例 frac→(R,G)：");
    let rg: Vec<(u32, u32)> = row_line
        .split_once("定向例 frac→(R,G)：")
        .unwrap()
        .1
        .split_whitespace()
        .map(|tok| {
            let (_, pair) = tok.split_once("→(").unwrap();
            let (r, g) = pair.trim_end_matches(')').split_once(',').unwrap();
            (r.parse().unwrap(), g.parse().unwrap())
        })
        .collect();
    assert_eq!(rg.len(), 13);
    let xs: [f64; 13] = [
        -0.5,
        0.0,
        0.1,
        c03 as f64,
        0.3000001,
        0.5,
        c06 as f64,
        0.600001,
        0.9,
        1.0,
        1.5,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut cases: Vec<(u32, u32)> = xs
        .iter()
        .map(|&x| ((x as f32).to_bits(), 0x3f80_0000))
        .collect();
    let mut g = Lcg(505);
    for _ in 0..40 {
        let life = (g.f() as f64 * 2.0 - 0.5) as f32;
        let mx = (g.f() as f64 * 200.0) as f32;
        cases.push((life.to_bits(), mx.to_bits()));
    }
    assert_eq!(cases.len(), leading_count(l));
    for (k, (life, mx)) in cases.iter().enumerate() {
        let got = pt::hp_text_color(f32::from_bits(*life), f32::from_bits(*mx));
        let fb = o_life_frac(*life, *mx, &t);
        assert_eq!(got.frac.to_bits(), fb, "比例位型 #{k}");
        assert_eq!(
            got.color,
            o_hp_color(f32::from_bits(fb), c03, c06, c08),
            "色块 #{k}"
        );
        if k < 13 {
            assert_eq!(
                ((got.color >> 16) & 0xff, (got.color >> 8) & 0xff),
                rg[k],
                "定向 #{k}"
            );
        }
    }
}

#[test]
fn h18_portrait_set_unit() {
    use SetUnitOp as Op;
    let l = pass_line(portrait(), "引用计数逐项一致");
    // PASS 行自称「12 例」而括号内实列 13 个例名（探针 bad 表亦 13 项——文案
    // 计数笔误，行为面无影响；登记于 e0333 消费注记）。行首计数照摘要字面取，
    // 例名逐个在档，本测试按 13 例逐项跑。
    assert_eq!(leading_count(l), 12);
    assert_eq!(l.split('（').next().unwrap(), "[PASS] 12 例");
    {
        let names = l.split_once('（').unwrap().1.split(')').next().unwrap();
        assert_eq!(names.split('／').count(), 13);
    }
    for name in [
        "忙位",
        "空参",
        "解析空",
        "标签不符",
        "+0x20 非 0",
        "隐位→清肖像",
        "同对象同类型去抖",
        "亡故显帧",
        "存活∧+0x20 位 8 隐帧",
        "force 走重装与上色链",
        "无模型帧不挂回调",
        "变体类型键",
        "引用归零调析构",
    ] {
        assert!(l.contains(name), "{name}");
    }
    let blk = section(portrait(), "§10 肖像 SetUnit ");
    assert_eq!(pt::SET_UNIT_VA, fn_va_after(&blk, "§10 肖像 SetUnit "));
    // 注：`hex_after`／`int_after` 的锚不得以 `0x` 收尾（否则取不到目标 token）。
    assert_eq!(pt::BUSY_OFF, hex_after(&blk, "[+") as usize);
    assert_eq!(pt::UNIT_TAG_OFF, int_after(&blk, "[对象+") as usize);
    // 标签常量在 static §3 引证行 `0x6f3bd2bb cmp dword ptr [eax + 0xc], 0x2b61676c`。
    assert_eq!(
        pt::UNIT_TAG,
        hex_after(line_with(portrait_static(), "0x6f3bd2bb  "), ", ")
    );
    assert_eq!(
        pt::UNIT_FLAG_OFF,
        int_after(&blk, "'lga+'／[对象+") as usize
    );
    assert_eq!(
        pt::WRAPPER_HIDE_FLAGS_OFF,
        int_after(&blk, "[wrapper+") as usize
    );
    assert_eq!(pt::WRAPPER_HIDE_FLAG, hex_after(&blk, "[wrapper+0x5c]&"));
    assert_eq!(
        pt::WRAPPER_TYPE_KEY_OFF,
        int_after(&blk, "类型键=[wrapper+") as usize
    );
    assert_eq!(pt::VARIANT_KEY_OFF, int_after(&blk, "[变体+") as usize);
    assert_eq!(pt::OBJECT_OFF, hex_after(&blk, "[肖像+") as usize);
    assert_eq!(pt::TYPE_KEY_OFF, hex_after(&blk, "且 [+") as usize);
    assert_eq!(
        pt::TYPE_KEY_OFF,
        hex_after(&blk, "尾段：换对象、[") as usize
    );
    assert_eq!(pt::HP_FRAME_OFF, hex_after(&blk, "双条刷新、帧 [") as usize);
    assert_eq!(pt::HIDE_VA, fn_va_after(&blk, "→隐("));
    assert_eq!(pt::SHOW_VA, fn_va_after(&blk, "否则显("));
    assert_eq!(pt::MP_FRAME_OFF, hex_after(&blk, "；帧 [") as usize);
    assert_eq!(pt::CALLBACK6_VA, hex_after(&blk, "(6,"));
    assert_eq!(pt::CALLBACK5_VA, hex_after(&blk, "(5,"));
    assert_eq!(
        pt::OBJECT_OFF,
        hex_after(blk.split_once(")／(5,").unwrap().1, "&[肖像+") as usize
    );
    // static §4 引用普查行与 §3 引证行。
    let st = portrait_static();
    assert_eq!(
        pt::CLEAR_VA,
        fn_va_after(static_line(st, "清肖像 "), "清肖像 ")
    );
    assert_eq!(
        pt::BARS_VA,
        fn_va_after(static_line(st, "肖像双条 "), "肖像双条 ")
    );
    assert_eq!(
        pt::PATH_SHELL_VA,
        fn_va_after(static_line(st, "路径壳 "), "路径壳 ")
    );
    assert_eq!(
        pt::LOAD_VA,
        fn_va_after(static_line(st, "模型装载 "), "模型装载 ")
    );
    assert_eq!(
        pt::LISTEN6_VA,
        hex_after(line_with(st, "0x6f3bd437  "), "call ")
    );
    assert_eq!(
        pt::LISTEN5_VA,
        hex_after(line_with(st, "0x6f3bd451  "), "call ")
    );
    assert_eq!(
        pt::WRAPPER_REFS_OFF,
        int_after(line_with(st, "0x6f3bd34b  "), "[ecx + ") as usize
    );
    assert_eq!(
        pt::WRAPPER_REFS_OFF,
        int_after(line_with(st, "0x6f3bd464  "), "[esi + ") as usize
    );
    // §6 上限读取 FUN_6f03ae60（法力上限门同体：`FUN_6f03ae60(wrapper+0xb8)`）。
    let h6 = section(portrait(), "§6 上限读取 ");
    assert_eq!(pt::MAX_STAT_VA, fn_va_after(&h6, "§6 上限读取 "));
    assert_eq!(pt::RESOLVE_VA, fn_va_after(&h6, "块+0xc)"));
    assert_eq!(pt::STAT_PAIR_OFF.0, int_after(&h6, "句柄对 (块+") as usize);
    assert_eq!(pt::STAT_PAIR_OFF.1, int_after(&h6, ", 块+") as usize);
    assert_eq!(
        pt::PROVIDER_MAX_STAT_OFF,
        hex_after(&h6, "[提供者+") as usize
    );
    let l6 = pass_line(portrait(), "out=[提供者+0x84]、eax=out");
    let pair: Vec<u32> = l6
        .split_once(")=(")
        .unwrap()
        .1
        .split(')')
        .next()
        .unwrap()
        .split(", ")
        .map(hex_u32)
        .collect();
    assert_eq!(pair, vec![0x1111_2222, 0x3333_4444]);
    assert_eq!(pt::stat_pair(&[0, 0, pair[0], pair[1]]), (pair[0], pair[1]));
    // 探针头注替身面与栈实参（摘要不载地址；逐字转录自探针 §10）。
    assert_eq!(pt::VARIANT_QUERY_VA, 0x6f46_f440);
    assert_eq!(pt::VARIANT_QUERY_ARG, 0x4155_6e50);
    assert_eq!(pt::KEEP_VA, 0x6f3a_eeb0);
    assert_eq!(pt::MODEL_FRAME_VA, 0x6f0a_3300);
    assert_eq!(pt::OWNER_COLOR_VA, 0x6f33_9390);
    assert_eq!(pt::VERTEX_COLOR_VA, 0x6f18_4f00);
    assert_eq!(pt::ASSIGN_VA, 0x6f25_6b50);
    assert_eq!(pt::ALIVE_VA, 0x6f66_ea60);
    assert_eq!(pt::ALIVE_QUERY_ARG, 1);
    assert_eq!(pt::LOAD_FLAGS, 0);
    assert_eq!(pt::WRAPPER_COLOR_SLOT, 0x64);
    assert_eq!(pt::MANA_STAT_BLOCK_OFF, 0xb8);
    assert_eq!(pt::WRAPPER_HANDLE_PAIR_OFF, 0xc);
    assert_eq!(
        pt::WRAPPER_FLAGS_20_OFF,
        int_after(&blk, "∧[wrapper+") as usize
    );
    assert_eq!(
        pt::WRAPPER_COLOR_ARG_OFF,
        int_after(&blk, "查色(wrapper,[wrapper+") as usize
    );
    assert_eq!(
        pt::WRAPPER_HIDE_BAR_BIT,
        int_after(&blk, "[wrapper+0x20]&") as u32
    );

    // 合成地址（探针 rig：A=wrapper、T=肖像、hp／mp=双条帧、frame=模型帧、
    // path=路径、0x777=色对象、prev=旧对象；`[wrapper+0xc]`／`[wrapper+0xc0]`
    // 两句柄对）。
    const A: u32 = 0x1111_0000;
    const HP: u32 = 0x3333_0000;
    const MP: u32 = 0x3333_0010;
    const FRAME: u32 = 0x4444_0000;
    const PATH: u32 = 0x5555_0000;
    const PREV: u32 = 0x6666_0000;
    const COLOR_OBJ: u32 = 0x777;
    const H1: (u32, u32) = (0xAAAA_0001, 0xBBBB_0001);
    const H2: (u32, u32) = (0xAAAA_0002, 0xBBBB_0002);
    const KEY: u32 = 0x6866_6D61;
    const VARIANT_KEY: u32 = 0x6866_6D62;
    const STALE: u32 = 0x6F6F_6F6F;
    // 探针期望表（逐字转录自探针 §10）：
    //   head = [("resolve", 0xAAAA0001, 0xBBBB0001), ("variant", 0x41556E50)]
    //   reload = [("path",), ("load", path, 0), ("keep",), ("frame",)]
    //   color = [("color", A, 0x5A), ("frame",), ("owner", frame, colorobj),
    //            ("frame",), ("setcolor", 0, 0)]
    //   tail(hp_evt, mp_evt, listen) = [("assign", T+0x238, SLOT), ("bars",),
    //            ("alive", 1), (hp_evt,), ("resolve", 0xAAAA0002, 0xBBBB0002),
    //            (mp_evt,), ("frame",)]
    //        ＋ listen ⇒ [("listen6", 0x6F3A7760, T+0x238, 0),
    //                     ("listen5", 0x6F3A77B0, T+0x238, 0)]
    fn head() -> Vec<Op> {
        vec![Op::Resolve(H1.0, H1.1), Op::VariantQuery]
    }
    fn reload() -> Vec<Op> {
        vec![Op::Path, Op::Load(PATH, 0), Op::Keep, Op::ModelFrame]
    }
    fn color() -> Vec<Op> {
        vec![
            Op::QueryColor(0x5A),
            Op::ModelFrame,
            Op::OwnerColor(FRAME, COLOR_OBJ),
            Op::ModelFrame,
            Op::VertexColor,
        ]
    }
    fn tail(hp: Op, mp: Op, listen: bool) -> Vec<Op> {
        let mut v = vec![
            Op::AssignObject,
            Op::RefreshBars,
            Op::AliveQuery,
            hp,
            Op::Resolve(H2.0, H2.1),
            mp,
            Op::StoredModelFrame,
        ];
        if listen {
            v.extend([Op::Listen6, Op::Listen5]);
        }
        v
    }
    fn full(hp: Op, mp: Op, listen: bool) -> Vec<Op> {
        let mut v = head();
        v.extend(reload());
        v.extend(color());
        v.extend(tail(hp, mp, listen));
        v
    }
    let unit = |tag: u32, flags_20: u32| Some(UnitView { tag, flags_20 });
    struct Rig {
        portrait: Portrait,
        wrapper: Wrapper,
        resolved: Option<UnitView>,
        env: SetUnitEnv,
    }
    fn call(rig: &mut Rig, wrapper: bool, force: u32) -> Vec<Op> {
        rig.portrait.object = PREV;
        rig.portrait.type_key = STALE;
        rig.wrapper.refs = 2;
        let mut out = Vec::new();
        pt::set_unit(
            &mut rig.portrait,
            wrapper.then_some(&mut rig.wrapper),
            rig.resolved,
            &rig.env,
            force,
            &mut out,
            &mut Vec::new(),
        );
        out
    }
    fn call_raw(rig: &mut Rig, force: u32) -> Vec<Op> {
        let mut out = Vec::new();
        pt::set_unit(
            &mut rig.portrait,
            Some(&mut rig.wrapper),
            rig.resolved,
            &rig.env,
            force,
            &mut out,
            &mut Vec::new(),
        );
        out
    }
    let mut rig = Rig {
        portrait: Portrait {
            busy: 0,
            object: PREV,
            type_key: STALE,
            hp_frame: HP,
            mp_frame: MP,
            hp_cache: (0, 0),
            mp_cache: (0, 0),
            mgr: 0,
            pending_1e4: 0,
            pending_200: 0,
            pending_21c: 0,
        },
        wrapper: Wrapper {
            id: A,
            handle_pair: H1,
            color_arg: 0x5A,
            type_key: KEY,
            flags_5c: 0,
            flags_20: 0,
            mana_pair: H2,
            refs: 2,
        },
        resolved: unit(pt::UNIT_TAG, 0),
        env: SetUnitEnv {
            variant_key: None,
            path: PATH,
            model_frame: FRAME,
            stored_model_frame: FRAME,
            color_object: COLOR_OBJ,
            alive: true,
            max_mana: 0.0,
            bars: pt::bars::BarInputs {
                env: pt::bars::BarEnv::default(),
                life: 0.0,
                max_life: 0.0,
                mana_cur: 0.0,
            },
        },
    };
    let resolve = || vec![Op::Resolve(H1.0, H1.1)];
    // ① 忙位：调用序空、字段不动；出口引用仍 −1（探针断言 2→1）。
    rig.portrait.busy = 1;
    assert!(call(&mut rig, true, 0).is_empty());
    assert_eq!((rig.portrait.object, rig.portrait.type_key), (PREV, STALE));
    assert_eq!(rig.wrapper.refs, 1);
    rig.portrait.busy = 0;
    // ② 空参
    assert!(call(&mut rig, false, 0).is_empty());
    // ③ 解析空
    rig.resolved = None;
    assert_eq!(call(&mut rig, true, 0), resolve());
    // ④ 标签不符
    rig.resolved = unit(KEY, 0);
    assert_eq!(call(&mut rig, true, 0), resolve());
    // ⑤ `[对象+0x20]` 非 0
    rig.resolved = unit(pt::UNIT_TAG, 5);
    assert_eq!(call(&mut rig, true, 0), resolve());
    rig.resolved = unit(pt::UNIT_TAG, 0);
    // ⑥ 隐位→清肖像（清肖像先于变体查询并返回）
    rig.wrapper.flags_5c = 0x100;
    assert_eq!(
        call(&mut rig, true, 0),
        vec![Op::Resolve(H1.0, H1.1), Op::Clear]
    );
    rig.wrapper.flags_5c = 0;
    // ⑦ 同对象同类型去抖（`[+0x238]`==wrapper、`[+0x23c]`==类型键、force==0）
    rig.env.max_mana = 100.0;
    rig.portrait.object = A;
    rig.portrait.type_key = KEY;
    rig.wrapper.refs = 2;
    let mut want = head();
    want.extend(tail(Op::Show(HP), Op::Show(MP), true));
    assert_eq!(call_raw(&mut rig, 0), want);
    assert_eq!((rig.portrait.type_key, rig.wrapper.refs), (KEY, 1));
    // ⑧ 亡故显帧 `[+0x240]`（`[wrapper+0x20]`=8、存活查询回 0）
    rig.wrapper.flags_20 = 8;
    rig.env.alive = false;
    assert_eq!(
        call(&mut rig, true, 0),
        full(Op::Show(HP), Op::Show(MP), true)
    );
    assert_eq!((rig.portrait.object, rig.portrait.type_key), (A, KEY));
    // ⑨ 存活 ∧ `[wrapper+0x20]` 位 8 ⇒ 隐帧 `[+0x240]`
    rig.env.alive = true;
    assert_eq!(
        call(&mut rig, true, 0),
        full(Op::Hide(HP), Op::Show(MP), true)
    );
    // ⑩ force 走重装与上色链（上限法力 0 ⇒ 隐 `[+0x244]`；引用终 2）
    rig.wrapper.flags_20 = 0;
    rig.env.max_mana = 0.0;
    assert_eq!(
        call(&mut rig, true, 1),
        full(Op::Show(HP), Op::Hide(MP), true)
    );
    assert_eq!(rig.wrapper.refs, 2);
    // ⑪ 无模型帧不挂回调（上色链止于首次取帧、尾段不挂回调）
    rig.env.model_frame = 0;
    rig.env.stored_model_frame = 0;
    let mut want = head();
    want.extend(reload());
    want.extend(tail(Op::Show(HP), Op::Hide(MP), false));
    assert_eq!(call(&mut rig, true, 1), want);
    // ⑫ 变体类型键（变体非 0 ⇒ `[变体+0xa8]`）
    rig.env.variant_key = Some(VARIANT_KEY);
    assert_eq!(call(&mut rig, true, 1), want);
    assert_eq!(rig.portrait.type_key, VARIANT_KEY);
    // ⑬ 引用归零调析构（标签不符、引用 1）
    rig.env.variant_key = None;
    rig.resolved = unit(KEY, 0);
    rig.portrait.object = PREV;
    rig.portrait.type_key = STALE;
    rig.wrapper.refs = 1;
    let mut out = Vec::new();
    pt::set_unit(
        &mut rig.portrait,
        Some(&mut rig.wrapper),
        rig.resolved,
        &rig.env,
        0,
        &mut out,
        &mut Vec::new(),
    );
    assert_eq!(out, vec![Op::Resolve(H1.0, H1.1), Op::Destroy(A)]);
    assert_eq!(rig.wrapper.refs, 0);
    assert_eq!(rig.portrait.object, PREV);
}

#[test]
fn h19_detail_index() {
    let l = pass_line(portrait(), "idx=0..9 与 0xffffffff 的返回：");
    let got: Vec<u32> = l
        .split_once("的返回：")
        .unwrap()
        .1
        .split_whitespace()
        .map(hex_u32)
        .collect();
    assert_eq!(got.len(), 11);
    let frames: [u32; 7] = std::array::from_fn(|i| 0x5151_0000 + 0x10 * i as u32);
    assert_eq!(&got[..7], &frames[..]);
    assert_eq!(&got[7..], &[0; 4]);
    let h = section(portrait(), "§7 按索引取 Detail 帧 ");
    assert_eq!(pt::DETAIL_GET_VA, fn_va_after(&h, "§7 按索引取 Detail 帧 "));
    assert_eq!(pt::DETAIL_JUMP_TABLE_VA, hex_after(&h, "走跳转表 "));
    assert_eq!(pt::DETAIL_FRAMES_OFF, hex_after(&h, "[this+") as usize);
    assert_eq!(
        pt::DETAIL_JUMP_TABLE_LEN,
        int_after(&h, "idx≤") as usize + 1
    );
    assert_eq!(
        pt::DETAIL_CLEAR_INDEX,
        int_after(&h, "→[this+0x12c+4·idx]，") as u32
    );
    assert_eq!(pt::DETAIL_SLOTS, pt::DETAIL_CLEAR_INDEX as usize);
    assert_eq!(
        pt::INFO_BAR_VT,
        hex_after(
            line_with(portrait_static(), ".?AVCInfoBar@@ vt "),
            ".?AVCInfoBar@@ vt "
        )
    );
    let bar = InfoBar { index: 0, frames };
    for i in 0..10u32 {
        assert_eq!(pt::detail_frame(&bar, i), got[i as usize], "idx={i}");
    }
    assert_eq!(pt::detail_frame(&bar, 0xffff_ffff), got[10]);
    // 跳转表八项（static §6）。
    let jt = static_line(portrait_static(), "Detail 索引跳转表 ");
    assert_eq!(hex_after(jt, "跳转表 "), pt::DETAIL_JUMP_TABLE_VA);
    let want: Vec<u32> = jt
        .split_once("八项＝")
        .unwrap()
        .1
        .split_whitespace()
        .map(hex_u32)
        .collect();
    assert_eq!(want.len(), pt::DETAIL_JUMP_TABLE_LEN);
}

#[test]
fn h20_detail_switch() {
    let l = pass_line(portrait(), "调用序、字段与帧 [+0x90] 逐项一致");
    assert_eq!(leading_count(l), 7);
    for name in [
        "同 idx",
        "idx 0 不动",
        "切到 7 只隐旧帧",
        "空→5 只显新帧",
        "3→5 先隐后显",
        "目标帧空只隐",
        "idx 9 记索引不显",
    ] {
        assert!(l.contains(name), "{name}");
    }
    let blk = section(portrait(), "§8 Detail 切换 ");
    assert_eq!(pt::SWITCH_DETAIL_VA, fn_va_after(&blk, "§8 Detail 切换 "));
    assert_eq!(pt::DETAIL_INDEX_OFF, hex_after(&blk, "idx==[+") as usize);
    assert_eq!(pt::DETAIL_GET_VA, fn_va_after(&blk, "新帧="));
    assert_eq!(
        pt::DETAIL_CURRENT_OFF,
        hex_after(&blk, "[+0x128]=idx、[+") as usize
    );
    assert_eq!(pt::FRAME_FLAG_OFF, hex_after(&blk, "旧帧 [+") as usize);
    assert_eq!(pt::FRAME_HIDDEN, int_after(&blk, "旧帧 [+0x90]=") as u32);
    assert_eq!(pt::FRAME_HIDE_SLOT, hex_after(&blk, "虚槽 +") as usize);
    assert_eq!(pt::FRAME_SHOWN, int_after(&blk, "则 [+0x90]=") as u32);
    assert_eq!(
        pt::FRAME_SHOW_SLOT,
        hex_after(&blk, "则 [+0x90]=1、虚槽 +") as usize
    );
    assert_eq!(pt::DETAIL_CURRENT_OFF, pt::DETAIL_FRAMES_OFF);

    // 探针 rig：七帧 fr[0..7]；槽 i（1..6）＝fr[i]，`[+0x12c]`＝当前帧；
    // 六帧 `[+0x90]` 每例前置 0xAA；`empty=(0x13C,)` ⇒ 槽 4 置空。
    const AA: u32 = 0xAA;
    let fr: [u32; 7] = std::array::from_fn(|i| 0x5151_0000 + 0x10 * i as u32);
    let empty_slot = (0x13c - pt::DETAIL_FRAMES_OFF) / 4;
    assert_eq!(empty_slot, 4);
    #[derive(Default)]
    struct Flags(BTreeMap<u32, u32>);
    impl FrameFlags for Flags {
        fn flag(&mut self, frame: u32) -> Option<&mut u32> {
            self.0.get_mut(&frame)
        }
    }
    fn run(
        flags: &mut Flags,
        fr: &[u32; 7],
        cur_idx: u32,
        cur: u32,
        idx: u32,
        empty: Option<usize>,
        log: &mut Vec<DetailOp>,
    ) -> (u32, u32) {
        log.clear();
        for f in &fr[1..] {
            flags.0.insert(*f, AA);
        }
        let mut bar = InfoBar {
            index: cur_idx,
            frames: [0; 7],
        };
        bar.frames[1..].copy_from_slice(&fr[1..]);
        bar.frames[0] = cur;
        if let Some(i) = empty {
            bar.frames[i] = 0;
        }
        pt::switch_detail(&mut bar, idx, flags, log);
        (bar.index, bar.frames[0])
    }
    let snap = |flags: &Flags| -> [u32; 6] { std::array::from_fn(|i| flags.0[&fr[i + 1]]) };
    use DetailOp::{Hide, Show};
    let aa = || [AA; 6];
    type Want = (Vec<DetailOp>, u32, u32, [u32; 6]);
    type Case = (&'static str, u32, u32, u32, Option<usize>, Want);
    let cases: [Case; 7] = [
        ("同 idx", 3, fr[3], 3, None, (vec![], 3, fr[3], aa())),
        ("idx 0", 5, fr[5], 0, None, (vec![], 5, fr[5], aa())),
        (
            "切到 7",
            3,
            fr[3],
            7,
            None,
            (vec![Hide(fr[3])], 7, 0, [AA, AA, 0, AA, AA, AA]),
        ),
        (
            "空→5",
            0,
            0,
            5,
            None,
            (vec![Show(fr[5])], 5, fr[5], [AA, AA, AA, AA, 1, AA]),
        ),
        (
            "3→5",
            3,
            fr[3],
            5,
            None,
            (
                vec![Hide(fr[3]), Show(fr[5])],
                5,
                fr[5],
                [AA, AA, 0, AA, 1, AA],
            ),
        ),
        ("目标帧空", 0, 0, 4, Some(empty_slot), (vec![], 4, 0, aa())),
        ("idx 9", 0, 0, 9, None, (vec![], 9, 0, aa())),
    ];
    let mut flags = Flags::default();
    let mut log = Vec::new();
    for (name, cur_idx, cur, idx, empty, want) in cases {
        let (index, current) = run(&mut flags, &fr, cur_idx, cur, idx, empty, &mut log);
        assert_eq!((log.clone(), index, current, snap(&flags)), want, "{name}");
    }
}

#[test]
fn h21_appearance_lookup() {
    let l = pass_line(portrait(), "命中：FUN_6f327020 回节点、零调用");
    let blk = section(portrait(), "§9 单位外观定义查表 ");
    assert_eq!(pt::LOOKUP_VA, fn_va_after(&blk, "§9 单位外观定义查表 "));
    assert_eq!(pt::HASH_VA, fn_va_after(&blk, "哈希 "));
    assert_eq!(pt::BUCKETS_PTR_VA, hex_after(&blk, "桶=["));
    assert_eq!(pt::MASK_VA, hex_after(&blk, "(h&["));
    assert_eq!(pt::BUCKET_STRIDE, int_after(&blk, ")·") as usize);
    assert_eq!(pt::NODE_HASH_OFF, int_after(&blk, "链节点 [+") as usize);
    assert_eq!(pt::NODE_KEY_OFF, int_after(&blk, "且 [+") as usize);
    assert_eq!(pt::NODE_ALLOC_VA, fn_va_after(&blk, "未命中→"));
    assert_eq!(pt::NODE_MGR_VA, hex_after(&blk, "未命中→FUN_6f32d970("));
    assert_eq!(pt::PATH_SHELL_VA, fn_va_after(&blk, "调虚槽 0。"));
    assert_eq!(pt::NODE_PATH_OFF, int_after(&blk, "=[节点+") as usize);
    assert_eq!(hex_after(l, "实参 ("), pt::NODE_MGR_VA);
    // 表对象实参 'portraitModelPath'（e0333 ⑤；摘要不载）。
    assert_eq!(pt::PORTRAIT_MODEL_PATH_NAME_VA, 0x6f98_a938);

    // 探针 rig：键 'amfh'；预置节点 [+4]=h、[+0x18]=键、[+0x38]=路径 ⇒ 命中；
    // 键+1 未命中 ⇒ 建节点（实参 (0x6fbe6114,h,0,0)）、虚槽 0 一次、[+0x38]=0。
    // 掩码 7 为探针合成值（`[0x6fbe6138]` BSS；运行期桶数未由本探针建立）。
    let key = 0x6866_6D61;
    let path = 0x5151_0000;
    let mut cache = FourccUiDefCache::<AppearanceDef, 8>::new();
    let (got, created) = pt::appearance_path(&mut cache, key, |_| AppearanceDef {
        portrait_model_path: path,
    });
    assert_eq!((got, created), (path, true));
    let (got, created) = pt::appearance_path(&mut cache, key, |_| panic!("命中不得建节点"));
    assert_eq!((got, created), (path, false));
    assert_eq!(cache.lazy_init_count(), 1);
    let mut log = Vec::new();
    let (got, created) = pt::appearance_path(&mut cache, key + 1, |k| {
        log.push(k);
        AppearanceDef::default()
    });
    assert_eq!((got, created), (0, true));
    assert_eq!(log, vec![key + 1]);
    assert_eq!(cache.lazy_init_count(), 2);
    assert_eq!(cache.get(key + 1), Some(&AppearanceDef::default()));
    assert_eq!(cache.get(key + 2), None);
    let (got, created) = pt::appearance_path(&mut cache, key + 1, |_| panic!("再查不重建"));
    assert_eq!((got, created), (0, false));
    // 桶寻址 `h & mask`；节点双字段（hash、键）由命中／未命中区分体现。
    let h = hash_4cc(key + 1);
    assert_eq!(
        FourccUiDefCache::<AppearanceDef, 8>::bucket_index(key + 1),
        (h & 7) as usize
    );
}

/// 引证站 E8 目标 ↔ 产品常量（portrait-static §3 `call` 行中产品持有的站）。
const CALL_SITES: [(u32, u32); 18] = [
    (0x6f3b_d2e9, pt::CLEAR_VA),
    (0x6f3b_d330, pt::PATH_SHELL_VA),
    (0x6f3b_d33a, pt::LOAD_VA),
    (0x6f3b_d3b2, pt::BARS_VA),
    (0x6f3b_d3d2, pt::HIDE_VA),
    (0x6f3b_d3df, pt::SHOW_VA),
    (0x6f3b_d3f0, pt::MAX_STAT_VA),
    (0x6f3b_d409, pt::SHOW_VA),
    (0x6f3b_d410, pt::HIDE_VA),
    (0x6f3b_d437, pt::LISTEN6_VA),
    (0x6f3b_d451, pt::LISTEN5_VA),
    (0x6f32_4cd5, pt::LOOKUP_VA),
    (0x6f32_7076, pt::NODE_ALLOC_VA),
    (0x6f3b_1252, pt::DETAIL_GET_VA),
    (0x6f38_f4ce, pt::SWITCH_DETAIL_VA),
    (0x6f39_9030, pt::DIV_VA),
    (0x6f05_2b0f, pt::MUL_VA),
    (0x6f3b_bdc9, pt::LIFE_FRAC_VA),
];

/// 产品常量的小端字节须落在引证指令字节内（`(站, 常量值, 名)`）。
const CONST_IN_INS: [(u32, u32, &str); 28] = [
    (0x6f3b_d2bb, pt::UNIT_TAG, "UNIT_TAG"),
    (0x6f3b_d2d4, pt::UNIT_FLAG_OFF as u32, "UNIT_FLAG_OFF"),
    (
        0x6f3b_d2de,
        pt::WRAPPER_HIDE_FLAGS_OFF as u32,
        "WRAPPER_HIDE_FLAGS_OFF",
    ),
    (0x6f3b_d2de, pt::WRAPPER_HIDE_FLAG, "WRAPPER_HIDE_FLAG"),
    (
        0x6f3b_d2f3,
        pt::WRAPPER_TYPE_KEY_OFF as u32,
        "WRAPPER_TYPE_KEY_OFF",
    ),
    (0x6f3b_d30f, pt::VARIANT_KEY_OFF as u32, "VARIANT_KEY_OFF"),
    (0x6f3b_d34b, pt::WRAPPER_REFS_OFF as u32, "WRAPPER_REFS_OFF"),
    (0x6f3b_d3ac, pt::TYPE_KEY_OFF as u32, "TYPE_KEY_OFF"),
    (
        0x6f3b_d3c6,
        pt::WRAPPER_HIDE_BAR_BIT,
        "WRAPPER_HIDE_BAR_BIT",
    ),
    (0x6f3b_d3fa, pt::ZERO_UNIT_VA, "ZERO_UNIT_VA"),
    (0x6f3b_122a, pt::DETAIL_INDEX_OFF as u32, "DETAIL_INDEX_OFF"),
    (0x6f3b_1242, pt::FRAME_FLAG_OFF as u32, "FRAME_FLAG_OFF"),
    (0x6f3b_1242, pt::FRAME_HIDDEN, "FRAME_HIDDEN"),
    (0x6f3b_1259, pt::DETAIL_INDEX_OFF as u32, "DETAIL_INDEX_OFF"),
    (
        0x6f3b_125f,
        pt::DETAIL_CURRENT_OFF as u32,
        "DETAIL_CURRENT_OFF",
    ),
    (0x6f3b_126b, pt::FRAME_FLAG_OFF as u32, "FRAME_FLAG_OFF"),
    (0x6f3b_126b, pt::FRAME_SHOWN, "FRAME_SHOWN"),
    (
        0x6f39_8ddd,
        pt::DETAIL_JUMP_TABLE_VA,
        "DETAIL_JUMP_TABLE_VA",
    ),
    (0x6f3b_bdbf, pt::HP_COLOR_INIT, "HP_COLOR_INIT"),
    (0x6f3b_bdce, pt::HP_HIGH_VA, "HP_HIGH_VA"),
    (0x6f3b_bddf, pt::HP_MID_VA, "HP_MID_VA"),
    (0x6f3b_bdfa, pt::TWO_VA, "TWO_VA"),
    (0x6f3b_be2e, pt::BYTE_MAX_VA, "BYTE_MAX_VA"),
    (0x6f05_4013, pt::RECIP_TABLE_VA, "RECIP_TABLE_VA"),
    (0x6f32_7071, pt::NODE_MGR_VA, "NODE_MGR_VA"),
    (0x6f32_7080, pt::NODE_HASH_OFF as u32, "NODE_HASH_OFF"),
    (0x6f32_7086, pt::NODE_KEY_OFF as u32, "NODE_KEY_OFF"),
    (0x6f32_4cdf, pt::NODE_PATH_OFF as u32, "NODE_PATH_OFF"),
];

/// portrait-static §3 逐地址引证 89 条（真实字节；`cite_portrait.py` 读出）。
const PORTRAIT_PINS: [(u32, &str); 89] = [
    (0x6f3b_d2bb, "81780c6c67612b"), // cmp dword ptr [eax + 0xc], 0x2b61676c
    (0x6f3b_d2d4, "837a2000"),       // cmp dword ptr [edx + 0x20], 0
    (0x6f3b_d2de, "f7465c00010000"), // test dword ptr [esi + 0x5c], 0x100
    (0x6f3b_d2e9, "e86223fdff"),     // call 0x6f38f650
    (0x6f3b_d2f3, "8b5e30"),         // mov ebx, dword ptr [esi + 0x30]
    (0x6f3b_d30f, "8b98a8000000"),   // mov ebx, dword ptr [eax + 0xa8]
    (0x6f3b_d330, "e89b79f6ff"),     // call 0x6f324cd0
    (0x6f3b_d33a, "e8a159ffff"),     // call 0x6f3b2ce0
    (0x6f3b_d34b, "ff4104"),         // inc dword ptr [ecx + 4]
    (0x6f3b_d3ac, "899f3c020000"),   // mov dword ptr [edi + 0x23c], ebx
    (0x6f3b_d3b2, "e809e5ffff"),     // call 0x6f3bb8c0
    (0x6f3b_d3c6, "f6432008"),       // test byte ptr [ebx + 0x20], 8
    (0x6f3b_d3d2, "e8f924d0ff"),     // call 0x6f0bf8d0
    (0x6f3b_d3df, "e88c26d0ff"),     // call 0x6f0bfa70
    (0x6f3b_d3f0, "e86bdac7ff"),     // call 0x6f03ae60
    (0x6f3b_d3fa, "0f2f05d481bb6f"), // comiss xmm0, dword ptr [0x6fbb81d4]
    (0x6f3b_d407, "7607"),           // jbe 0x6f3bd410
    (0x6f3b_d409, "e86226d0ff"),     // call 0x6f0bfa70
    (0x6f3b_d410, "e8bb24d0ff"),     // call 0x6f0bf8d0
    (0x6f3b_d437, "e87419ddff"),     // call 0x6f18edb0
    (0x6f3b_d451, "e8aa17ddff"),     // call 0x6f18ec00
    (0x6f3b_d464, "ff4e04"),         // dec dword ptr [esi + 4]
    (0x6f32_4cd5, "e846230000"),     // call 0x6f327020
    (0x6f32_4cdf, "8b4038"),         // mov eax, dword ptr [eax + 0x38]
    (0x6f32_706c, "6a00"),           // push 0
    (0x6f32_7071, "b91461be6f"),     // mov ecx, 0x6fbe6114
    (0x6f32_7076, "e8f5680000"),     // call 0x6f32d970
    (0x6f32_7080, "897e04"),         // mov dword ptr [esi + 4], edi
    (0x6f32_7086, "894e18"),         // mov dword ptr [esi + 0x18], ecx
    (0x6f32_708b, "ff12"),           // call dword ptr [edx]
    (0x6f3b_122a, "39be28010000"),   // cmp dword ptr [esi + 0x128], edi
    (0x6f3b_1232, "85ff"),           // test edi, edi
    (0x6f3b_1242, "c7819000000000000000"), // mov dword ptr [ecx + 0x90], 0
    (0x6f3b_124c, "ff5064"),         // call dword ptr [eax + 0x64]
    (0x6f3b_1252, "e8797bfeff"),     // call 0x6f398dd0
    (0x6f3b_1259, "89be28010000"),   // mov dword ptr [esi + 0x128], edi
    (0x6f3b_125f, "898e2c010000"),   // mov dword ptr [esi + 0x12c], ecx
    (0x6f3b_126b, "c7819000000001000000"), // mov dword ptr [ecx + 0x90], 1
    (0x6f3b_1275, "ff5068"),         // call dword ptr [eax + 0x68]
    (0x6f39_8dd8, "83fa07"),         // cmp edx, 7
    (0x6f39_8ddd, "ff2495308e396f"), // jmp dword ptr [edx*4 + 0x6f398e30]
    (0x6f38_f4cc, "6a07"),           // push 7
    (0x6f38_f4ce, "e84d1d0200"),     // call 0x6f3b1220
    (0x6f39_900c, "0f2e05d481bb6f"), // ucomiss xmm0, dword ptr [0x6fbb81d4]
    (0x6f39_9017, "7b2a"),           // jnp 0x6f399043
    (0x6f39_9030, "e8bb9acbff"),     // call 0x6f052af0
    (0x6f39_9043, "a1d481bb6f"),     // mov eax, dword ptr [0x6fbb81d4]
    (0x6f05_2b1d, "c7060000803f"),   // mov dword ptr [esi], 0x3f800000
    (0x6f05_2b0f, "e8ccfcffff"),     // call 0x6f0527e0
    (0x6f05_4013, "8b3c95c02f956f"), // mov edi, dword ptr [edx*4 + 0x6f952fc0]
    (0x6f05_401c, "2b0495c42f956f"), // sub eax, dword ptr [edx*4 + 0x6f952fc4]
    (0x6f05_403e, "81c70000807e"),   // add edi, 0x7e800000
    (0x6f3b_bdbf, "c785e4feffff00ff00ff"), // mov dword ptr [ebp - 0x11c], 0xff00ff00
    (0x6f3b_bdc9, "e822d2fdff"),     // call 0x6f398ff0
    (0x6f3b_bdce, "f30f100598b4976f"), // movss xmm0, dword ptr [0x6f97b498]
    (0x6f3b_bddf, "f30f5c0d880d956f"), // subss xmm1, dword ptr [0x6f950d88]
    (0x6f3b_bdfa, "f30f590d98ad956f"), // mulss xmm1, dword ptr [0x6f95ad98]
    (0x6f3b_be20, "f30f5ec8"),       // divss xmm1, xmm0
    (0x6f3b_be26, "f30f5e0d9cb4976f"), // divss xmm1, dword ptr [0x6f97b49c]
    (0x6f3b_be2e, "f30f590db06a956f"), // mulss xmm1, dword ptr [0x6f956ab0]
    (0x6f3b_be54, "e8d73bd0ff"),     // call 0x6f0bfa30
    (0x6f3b_bd99, "0f2f05b84e996f"), // comiss xmm0, dword ptr [0x6f994eb8]
    (0x6f3b_be79, "0f2f05d481bb6f"), // comiss xmm0, dword ptr [0x6fbb81d4]
    (0x6f0b_f8e0, "e84ba4ffff"),     // call 0x6f0b9d30
    (0x6f0b_fa80, "e85b98ffff"),     // call 0x6f0b92e0
    (0x6f65_0fe5, "f6465c40"),       // test byte ptr [esi + 0x5c], 0x40
    (0x6f65_0fef, "f6462001"),       // test byte ptr [esi + 0x20], 1
    (0x6f65_1032, "ff90ec000000"),   // call dword ptr [eax + 0xec]
    (0x6f65_104c, "68b012656f"),     // push 0x6f6512b0
    (0x6f65_1051, "e80a000100"),     // call 0x6f661060
    (0x6f65_12e0, "e80b7dd4ff"),     // call 0x6f398ff0
    (0x6f65_12e5, "f30f1005f493b56f"), // movss xmm0, dword ptr [0x6fb593f4]
    (0x6f65_12f3, "0f97c0"),         // seta al
    (0x6f65_12fc, "ff90ec000000"),   // call dword ptr [eax + 0xec]
    (0x6f65_1306, "e8051b2500"),     // call 0x6f8a2e10
    (0x6f65_1321, "e89a1b2500"),     // call 0x6f8a2ec0
    (0x6f65_1428, "e893192500"),     // call 0x6f8a2dc0
    (0x6f8a_2e7a, "f780d002000000002000"), // test dword ptr [eax + 0x2d0], 0x200000
    (0x6f8a_2e8f, "e82ce0ffff"),     // call 0x6f8a0ec0
    (0x6f8a_2f39, "e8f27affff"),     // call 0x6f89aa30
    (0x6f89_4388, "8188d002000000002000"), // or dword ptr [eax + 0x2d0], 0x200000
    (0x6f36_8fa3, "e8f863feff"),     // call 0x6f34f3a0
    (0x6f36_8fa8, "83b8d801000000"), // cmp dword ptr [eax + 0x1d8], 0
    (0x6f36_8fbc, "898680010000"),   // mov dword ptr [esi + 0x180], eax
    (0x6f36_8fcd, "89867c010000"),   // mov dword ptr [esi + 0x17c], eax
    (0x6f36_c342, "83bbd801000000"), // cmp dword ptr [ebx + 0x1d8], 0
    (0x6f36_c36f, "e8fce10000"),     // call 0x6f37a570
    (0x6f02_37ca, "8981d8010000"),   // mov dword ptr [ecx + 0x1d8], eax
    (0x6f02_37a5, "8981d0010000"),   // mov dword ptr [ecx + 0x1d0], eax
];

/// 虚表行槽 `(偏移, 函数)`：`after` 之后的 `+0xNN=FUN` token。
fn vt_slots(line: &str, after: &str) -> Vec<(u32, u32)> {
    line.split_once(after)
        .unwrap()
        .1
        .split_whitespace()
        .filter(|t| t.contains('=') && t.starts_with("+0x"))
        .map(|t| {
            let (off, f) = t.split_once('=').unwrap();
            (
                u32::from_str_radix(off.trim_start_matches("+0x"), 16).unwrap(),
                u32::from_str_radix(f, 16).unwrap(),
            )
        })
        .collect()
}

fn pin_bytes(hexs: &str) -> Vec<u8> {
    (0..hexs.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hexs[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn portrait_byte_gates() {
    let st = portrait_static();
    // §1 虚表与槽。
    let pl = line_with(st, ".?AVCPortraitButton@@ vt ");
    assert_eq!(pt::PORTRAIT_VT, hex_after(pl, ".?AVCPortraitButton@@ vt "));
    assert!(pl.contains(" 73 槽"));
    let pslots = vt_slots(pl, "槽：");
    assert_eq!(pslots.len(), 5);
    assert_eq!(
        pslots.iter().find(|s| s.1 == pt::SET_UNIT_VA).unwrap().0,
        pt::SET_UNIT_SLOT_OFF as u32
    );
    let il = line_with(st, ".?AVCInfoBar@@ vt ");
    assert_eq!(pt::INFO_BAR_VT, hex_after(il, ".?AVCInfoBar@@ vt "));
    assert!(il.contains(" 27 槽"));
    let ul = il.split_once(".?AVCUnit@@ vt ").unwrap().1;
    assert_eq!(pt::UNIT_VT, hex_u32(ul.split_once('：').unwrap().0));
    let uslots = vt_slots(ul, "：");
    assert_eq!(uslots.len(), 3);
    assert_eq!(
        uslots
            .iter()
            .find(|s| s.0 == pt::LIFE_GETTER_OFF as u32)
            .unwrap()
            .1,
        0x6f66_7a40
    );
    assert_eq!(
        uslots
            .iter()
            .find(|s| s.0 == pt::MAX_LIFE_GETTER_OFF as u32)
            .unwrap()
            .1,
        0x6f66_7b40
    );
    // dword 引用恰虚表槽（四体只经虚表派发进入）。
    for (f, slot) in [
        (
            pt::SET_UNIT_VA,
            pt::PORTRAIT_VT + pt::SET_UNIT_SLOT_OFF as u32,
        ),
        (0x6f66_8670, pt::UNIT_VT + 0xec),
        (0x6f66_7a40, pt::UNIT_VT + pt::LIFE_GETTER_OFF as u32),
        (0x6f66_7b40, pt::UNIT_VT + pt::MAX_LIFE_GETTER_OFF as u32),
    ] {
        let l = static_line(st, &format!("FUN_{f:08x}："));
        assert_eq!(hex_after(l, "虚表槽 "), slot, "FUN_{f:08x}");
    }
    // §6 常量位型、四键哈希表、倒数表身份。
    let consts = float_consts(st);
    assert_eq!(consts.len(), 10);
    for (_, raw, value) in &consts {
        assert_eq!(f32::from_bits(*raw) as f64, *value);
    }
    let lut = line_with(st, "四键哈希表 0x");
    assert_eq!(pt::HASH_LUT_VA, hex_after(lut, "四键哈希表 "));
    assert_eq!(pt::HASH_LUT_VA, HASH_4CC_LUT_VA);
    let lut_sha = lut.split_once("sha256=").unwrap().1.trim();
    let rt = line_with(st, "倒数表 0x6f952fc0（1025");
    assert_eq!(pt::RECIP_TABLE_VA, hex_after(rt, "倒数表 "));
    let rt_sha = rt.split_once("sha256=").unwrap().1.trim();
    let jt = static_line(st, "Detail 索引跳转表 ");
    let jump: Vec<u32> = jt
        .split_once("八项＝")
        .unwrap()
        .1
        .split_whitespace()
        .map(hex_u32)
        .collect();
    assert_eq!(jump.len(), pt::DETAIL_JUMP_TABLE_LEN);
    // 引证行在档（逐地址）。
    for &(va, _) in &PORTRAIT_PINS {
        let key = format!("{va:#x} ");
        assert!(
            st.lines().any(|l| l.trim_start().starts_with(&key)),
            "引证行缺席 {va:#x}"
        );
    }
    let Some(data) = game_dll() else {
        return;
    };
    let img = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
    let rva = |va: u32| {
        img.va_to_rva(va)
            .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"))
    };
    // 字节钉。
    for &(va, hexs) in &PORTRAIT_PINS {
        let got = img.read(rva(va), hexs.len() / 2).unwrap();
        assert_eq!(got, pin_bytes(hexs), "{va:#010x}");
    }
    // 引证站 E8 目标＝产品常量。
    for &(site, target) in &CALL_SITES {
        let b = img.read(rva(site), 5).unwrap();
        assert_eq!(b[0], 0xE8, "{site:#010x}");
        let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
        assert_eq!(
            (site as i64 + 5 + rel as i64) as u32,
            target,
            "call {site:#010x}"
        );
    }
    // 产品常量的小端字节落在引证指令字节内。
    for &(va, value, name) in &CONST_IN_INS {
        let pin = PORTRAIT_PINS.iter().find(|p| p.0 == va).unwrap().1;
        let ins = pin_bytes(pin);
        let n = if value <= 0xff {
            1
        } else if value <= 0xffff {
            2
        } else {
            4
        };
        assert!(
            ins.windows(n).any(|w| w == &value.to_le_bytes()[..n]),
            "{name}={value:#x} 不在 {va:#010x} 字节内"
        );
    }
    // 虚表槽与跳转表。
    for &(off, f) in &pslots {
        assert_eq!(u32_at(&img, pt::PORTRAIT_VT + off), f, "vt+{off:#x}");
    }
    for &(off, f) in &uslots {
        assert_eq!(u32_at(&img, pt::UNIT_VT + off), f, "vt+{off:#x}");
    }
    for (i, &target) in jump.iter().enumerate() {
        assert_eq!(
            u32_at(&img, pt::DETAIL_JUMP_TABLE_VA + 4 * i as u32),
            target
        );
    }
    // 浮点常量。
    for &(va, raw, _) in &consts {
        assert_eq!(u32_at(&img, va), raw, "常量 {va:#010x}");
    }
    // 四键哈希表 16×int（产品 `HASH_4CC_LUT` 同表）与倒数表 1025×int。
    let lut_bytes = img.read(rva(pt::HASH_LUT_VA), 64).unwrap();
    assert_eq!(hex(&common::sha256(lut_bytes)), lut_sha);
    for (i, &w) in HASH_4CC_LUT.iter().enumerate() {
        assert_eq!(u32_at(&img, pt::HASH_LUT_VA + 4 * i as u32), w, "LUT[{i}]");
    }
    let rt_bytes = img
        .read(rva(pt::RECIP_TABLE_VA), pt::RECIP_TABLE_LEN * 4)
        .unwrap();
    assert_eq!(hex(&common::sha256(rt_bytes)), rt_sha);
    // 词读面与字节钉同源（`recip_table` 供 oracle 取表）。
    for (i, &w) in recip_table(&img).iter().enumerate() {
        assert_eq!(rt_bytes[4 * i..4 * i + 4], w.to_le_bytes(), "T[{i}]");
    }
}
