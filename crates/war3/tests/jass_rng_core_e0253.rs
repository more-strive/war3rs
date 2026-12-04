//! E-0253 增补二换核验收（RNG-SWAP-W，2026-12-04）：随机表核（`FUN_6f1ae7e0` 初始化＋
//! `FUN_6f199400` 步进）单源、JASS 流初态，以及 `GetRandomInt`／`GetRandomReal`／
//! `SetRandomSeed` 三 native——逐值对 Game.dll 真字节。
//!
//! 对拍源＝取证摘要原文；预期值在测试运行期机械解析，零手抄；摘要内容以 sha256 锚住
//! （E-0253 增补二·2）：
//! - `evidence/summaries/e0328-um18-rng-emu.txt`（uc_emu32 执行通道 33/33）；
//! - `evidence/summaries/e0328-um18-softfloat-vectors.txt`（软浮点三原语 2000 行）。
//!
//! 摘要行形（解析锚）：
//! - E2：`seed=0x…` 头行＋四行 8 列十六进制＋`⇒ … 末状态真字节=<值> <索引字> 模型=…`；
//! - E3：`状态 {<值>, <索引字>}：真字节读址＝+0x…（按地址升序）；新值 <值>（…）；新索引字 <值>`；
//! - E4：`[PASS] E4 … 两种走法末状态相同 <值> <索引字>`／`… 末值 <值>`；
//! - E5：`seed=0x… GetRandomInt(<a>, <b>) 连抽 16 次＝…`／`GetRandomInt(<a>, <b>)×<n>＝…`
//!   （后者的种子恒 12345——探针 `edges` 段）；
//! - E6：`seed=12345 GetRandomReal(<a>, <b>)×16＝…`；
//! - E7：`SetRandomSeed(<n>)：JASS 单例状态＝<值> <索引字>；…`。

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use war3::glue::seqreq::SpriteRng;
use war3::jass::slot_kind;
use war3::script_runtime::jass_rng::{JassRng, TableRng, JASS_STREAM_BOOT_SEED, RNG_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::misc_ui_flow::math_str;
use war3::world_runtime::softfloat;
use war3::world_runtime::unit_attrs::unit_attrs_va;

#[cfg(feature = "render")]
use war3::render::particle2::{StormRng, RNG_TABLE_E0322};

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const EMU_SUMMARY: &str = "evidence/summaries/e0328-um18-rng-emu.txt";
const EMU_SUMMARY_SHA256: &str = "fe2306516ee846adba97e04ee933afc82befe06a8ee2cbcabf95a68370709c03";
const SOFTFLOAT_VECTORS: &str = "evidence/summaries/e0328-um18-softfloat-vectors.txt";
const SOFTFLOAT_VECTORS_SHA256: &str =
    "509b6b8b19f78489f63f2dd78b25396858df8097e72448acaf7173c376e27ba2";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 读库内摘要：盘面为 CRLF 检出形时归一回 LF（blob 纯 LF），再核 sha256 锚。
fn banked(rel: &str, sha256_hex: &str) -> String {
    let path = Path::new(REPO).join(rel);
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("{rel} 读取失败: {e}"));
    let normalized: Vec<u8> = raw.into_iter().filter(|b| *b != b'\r').collect();
    assert_eq!(
        hex(&common::sha256(&normalized)),
        sha256_hex,
        "{rel} SHA-256 偏离登记锚"
    );
    String::from_utf8(normalized).expect("摘要为 UTF-8")
}

fn emu_summary() -> String {
    banked(EMU_SUMMARY, EMU_SUMMARY_SHA256)
}

fn hex_u32(tok: &str) -> u32 {
    u32::from_str_radix(tok, 16).unwrap_or_else(|e| panic!("十六进制记号 {tok:?}: {e}"))
}

/// 串首连续十六进制位（容 `0x` 前缀）。
fn lead_hex(s: &str) -> u32 {
    let s = s.strip_prefix("0x").unwrap_or(s);
    let end = s.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(s.len());
    hex_u32(&s[..end])
}

fn between<'a>(line: &'a str, open: &str, close: &str) -> &'a str {
    let a = line
        .find(open)
        .unwrap_or_else(|| panic!("缺 {open:?}: {line}"))
        + open.len();
    let rest = &line[a..];
    let b = rest
        .find(close)
        .unwrap_or_else(|| panic!("缺 {close:?}: {line}"));
    &rest[..b]
}

/// `anchor` 之后的余串。
fn after<'a>(line: &'a str, anchor: &str) -> &'a str {
    let a = line
        .find(anchor)
        .unwrap_or_else(|| panic!("缺 {anchor:?}: {line}"))
        + anchor.len();
    &line[a..]
}

/// `seed=` 之后的种子：`0x` 十六进制（E2／E5）或十进制（E6）。
fn seed_of(rest: &str) -> u32 {
    match rest.strip_prefix("0x") {
        Some(hex) => lead_hex(hex),
        None => {
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            rest[..end]
                .parse()
                .unwrap_or_else(|e| panic!("十进制种子 {rest:?}: {e}"))
        }
    }
}

/// 索引字四字节 `(b24, b16, b8, b0)`。
fn index_bytes(word: u32) -> [u32; 4] {
    [
        word >> 24,
        (word >> 16) & 0xff,
        (word >> 8) & 0xff,
        word & 0xff,
    ]
}

/// E2：`(种子, 32 步值, 末状态 {值, 索引字})`。
fn parse_step32(text: &str) -> Vec<(u32, Vec<u32>, [u32; 2])> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for i in 0..lines.len() {
        let t = lines[i].trim_start();
        if !(t.starts_with("seed=") && t.contains("真字节 32 步")) {
            continue;
        }
        let seed = seed_of(after(t, "seed="));
        let mut values = Vec::new();
        for l in &lines[i + 1..i + 5] {
            values.extend(l.split_whitespace().map(hex_u32));
        }
        let mut end = after(lines[i + 5], "末状态真字节=").split_whitespace();
        let end = [lead_hex(end.next().unwrap()), lead_hex(end.next().unwrap())];
        out.push((seed, values, end));
    }
    out
}

/// E3：三个非对齐注入态 `(值, 索引字, 四路读址（摘要按地址升序列）, 新值, 新索引字)`。
fn parse_unaligned(text: &str) -> Vec<(u32, u32, [u32; 4], u32, u32)> {
    text.lines()
        .filter(|l| l.trim_start().starts_with("状态 {"))
        .map(|l| {
            let mut st = between(l, "状态 {", "}")
                .split(',')
                .map(|s| lead_hex(s.trim()));
            let value = st.next().unwrap();
            let index_word = st.next().unwrap();
            let offsets: Vec<u32> = between(l, "真字节读址＝", "；")
                .split_whitespace()
                .map(|t| hex_u32(t.trim_start_matches("+0x")))
                .collect();
            let offsets: [u32; 4] = offsets.try_into().expect("四路读址");
            let new_value = lead_hex(after(l, "新值 "));
            let new_index_word = lead_hex(after(l, "新索引字 "));
            (value, index_word, offsets, new_value, new_index_word)
        })
        .collect()
}

/// E4：批量形 100 步末状态（探针种子 12345）与 `0x7fffffff` 十万步末值。
fn parse_batch(text: &str) -> ([u32; 2], u32) {
    let line100 = text
        .lines()
        .find(|l| l.contains("两种走法末状态相同 "))
        .expect("E4 批量形行");
    let mut it = after(line100, "两种走法末状态相同 ").split_whitespace();
    let end = [lead_hex(it.next().unwrap()), lead_hex(it.next().unwrap())];
    let long = text
        .lines()
        .find(|l| l.contains("末值 "))
        .expect("E4 长程行");
    (end, lead_hex(after(long, "末值 ")))
}

/// E5：`(种子, a, b, 连抽值)`；无 `seed=` 前缀的端点行种子恒 12345。
fn parse_int_rows(text: &str) -> Vec<(u32, i32, i32, Vec<i32>)> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let seed = match t.strip_prefix("seed=") {
                Some(rest) if t.contains("GetRandomInt(") => seed_of(rest),
                _ if t.starts_with("GetRandomInt(") => 12345,
                _ => return None,
            };
            let mut ab = between(t, "GetRandomInt(", ")")
                .split(',')
                .map(|s| s.trim().parse::<i64>().unwrap());
            let values: Vec<i32> = after(t, "＝")
                .split_whitespace()
                .map(|x| x.parse::<i64>().unwrap() as i32)
                .collect();
            Some((
                seed,
                ab.next().unwrap() as i32,
                ab.next().unwrap() as i32,
                values,
            ))
        })
        .collect()
}

/// E6：`(种子, a, b, 16 个 f32 位型)`。
fn parse_real_rows(text: &str) -> Vec<(u32, f32, f32, Vec<u32>)> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let rest = t.strip_prefix("seed=")?;
            if !t.contains("GetRandomReal(") {
                return None;
            }
            let seed = seed_of(rest);
            let mut ab = between(t, "GetRandomReal(", ")")
                .split(',')
                .map(|s| s.trim().parse::<f32>().unwrap());
            let bits: Vec<u32> = after(t, "＝").split_whitespace().map(hex_u32).collect();
            Some((seed, ab.next().unwrap(), ab.next().unwrap(), bits))
        })
        .collect()
}

/// E7：`SetRandomSeed` 调后 JASS 单例状态 `(种子, 值, 索引字)`。
fn parse_seed_rows(text: &str) -> Vec<(u32, u32, u32)> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim_start();
            if !t.starts_with("SetRandomSeed(") {
                return None;
            }
            let seed = between(t, "SetRandomSeed(", ")").parse::<u32>().unwrap();
            let mut it = after(t, "JASS 单例状态＝").split_whitespace();
            Some((
                seed,
                lead_hex(it.next().unwrap()),
                lead_hex(it.next().unwrap()),
            ))
        })
        .collect()
}

fn step_values(text: &str) -> BTreeMap<u32, Vec<u32>> {
    parse_step32(text)
        .into_iter()
        .map(|(seed, values, _)| (seed, values))
        .collect()
}

// ===== 桩 =====

fn i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn ret(v: Slot) -> i32 {
    v.value
}

fn retf(v: Slot) -> f32 {
    f32::from_bits(v.value as u32)
}

/// 流置 `init(seed)`——执行通道 E5／E6 的初态置法＝真 `0x6f1ae7e0`，不多步。
fn core_seeded(seed: u32) -> TickExecCore {
    let mut core = TickExecCore::new();
    let init = TableRng::from_seed(seed);
    core.set_rng_state(init.value as i32, init.index_word);
    core
}

// ===== 1) 表与 init =====

/// 表＝`0x6f964e48` 起 64 词（增补二·4）；前 244 B＝E-0322／E-0326 所载 61 词。
#[test]
fn table_is_64_banked_words() {
    assert_eq!(RNG_TABLE.len(), 64);
    let bytes: Vec<u8> = RNG_TABLE.iter().flat_map(|w| w.to_le_bytes()).collect();
    assert_eq!(
        hex(&common::sha256(&bytes[..244])),
        "6f63efe3b2f5671f17cdaf261b0696182ded0927e787a30ab2da6e2ca1e67eed",
        "前 244 B（61 词）"
    );
    assert_eq!(
        hex(&common::sha256(&bytes)),
        "ab809fa11d38d2f59a23157edec2c1cea21e74e2ae53b2f1fc0b76c9aaba129f",
        "全 256 B"
    );
}

/// 粒子面的 61 词表是单源表的前缀视图，不是第二份表。
#[cfg(feature = "render")]
#[test]
fn particle_table_is_a_view_of_the_single_source() {
    assert_eq!(RNG_TABLE_E0322.as_slice(), &RNG_TABLE[..61]);
}

/// `init(seed)`＝`{seed, (seed%61)<<2 | (seed%59)<<10 | (seed%53)<<18 | (seed%47)<<26}`（增补二·5）：
/// E1 两钉（E-0306／E-0322）＋ E-0328 RNG-1..3 打包；三个取用方同一 init。
#[test]
fn init_matches_true_bytes() {
    for (seed, value, index_word) in [
        (0x5370_5269u32, 0x5370_5269u32, 0x387c_2070u32),
        (0x1234_5678, 0x1234_5678, 0x7c74_6084),
        (0, 0, 0),
        (12345, 12345, 0x7cc4_385c),
        (0x7fff_ffff, 0x7fff_ffff, 0x5050_d8e8),
    ] {
        let core = TableRng::from_seed(seed);
        assert_eq!(
            (core.value, core.index_word),
            (value, index_word),
            "init({seed:#010x})"
        );
        let jass = JassRng::from_seed(seed);
        assert_eq!(
            (jass.value() as u32, jass.index_word()),
            (value, index_word)
        );
        assert_eq!(SpriteRng::from_seed(seed).state(), [value, index_word]);
        #[cfg(feature = "render")]
        {
            let storm = StormRng::new(seed);
            assert_eq!((storm.seed, storm.idx_packed), (value, index_word));
        }
    }
}

/// init 只产 4 的倍数字节偏移，域对 step 封闭（执行 E3「初始化态读址」：偏移全为 4 的倍数、
/// 最大 0xf0）——回写索引字的四字节即上一步回绕后的读址。
#[test]
fn initialized_offsets_stay_in_reachable_domain() {
    const BOUNDS: [u32; 4] = [184, 208, 232, 240];
    let check = |word: u32, what: &str| {
        for (b, max) in index_bytes(word).into_iter().zip(BOUNDS) {
            assert!(b % 4 == 0 && b <= max, "{what}: 索引字 {word:#010x}");
        }
    };
    for seed in (0..=0xffff_fff0u32)
        .step_by(7919)
        .chain([0x7fff_ffff, 0x8000_0000, 0xffff_ffff])
    {
        check(TableRng::from_seed(seed).index_word, "init");
    }
    let mut peak = 0u32;
    for seed in [0u32, 1, 12345, 0x7fff_ffff, 0x1234_5678] {
        let mut core = TableRng::from_seed(seed);
        for _ in 0..200 {
            core.next_u32();
            check(core.index_word, "step");
            peak = peak.max(index_bytes(core.index_word).into_iter().max().unwrap());
        }
    }
    assert_eq!(peak, 0xf0, "初始化态最大读址");
}

// ===== 2) 核步进 =====

/// 执行 E2：五种子各 32 步值序列与末状态＝真字节；`JassRng`／`SpriteRng`（及 `StormRng`）
/// 与核走同一实现。
#[test]
fn step32_five_seeds_via_single_source() {
    let vectors = parse_step32(&emu_summary());
    assert_eq!(vectors.len(), 5);
    for (seed, values, end) in &vectors {
        assert_eq!(values.len(), 32);
        let mut core = TableRng::from_seed(*seed);
        let got: Vec<u32> = (0..32).map(|_| core.next_u32()).collect();
        assert_eq!(got, *values, "seed {seed:#010x}");
        assert_eq!(
            [core.value, core.index_word],
            *end,
            "seed {seed:#010x} 末状态"
        );

        let mut jass = JassRng::from_seed(*seed);
        let got: Vec<u32> = (0..32).map(|_| jass.next() as u32).collect();
        assert_eq!(got, *values, "JassRng seed {seed:#010x}");
        assert_eq!([jass.value() as u32, jass.index_word()], *end);

        let mut sprite = SpriteRng::from_seed(*seed);
        let got: Vec<u32> = (0..32).map(|_| sprite.next_u32()).collect();
        assert_eq!(got, *values, "SpriteRng seed {seed:#010x}");
        assert_eq!(sprite.state(), *end);

        #[cfg(feature = "render")]
        {
            let mut storm = StormRng::new(*seed);
            let got: Vec<u32> = (0..32).map(|_| storm.next_u32()).collect();
            assert_eq!(got, *values, "StormRng seed {seed:#010x}");
            assert_eq!([storm.seed, storm.idx_packed], *end);
        }
    }
}

/// 执行 E2「产品自指钉状态」行：`{1, 0x040c181c}` 8 步与末状态。
#[test]
fn self_state_eight_steps() {
    let text = emu_summary();
    let line = text
        .lines()
        .find(|l| l.contains("产品测试自指状态 {"))
        .expect("E2 自指钉行");
    let mut st = between(line, "产品测试自指状态 {", "}")
        .split(',')
        .map(|s| lead_hex(s.trim()));
    let (value, index_word) = (st.next().unwrap(), st.next().unwrap());
    assert_eq!((value, index_word), (1, 0x040c_181c));
    let values: Vec<u32> = between(line, "真字节 8 步＝", "；")
        .split_whitespace()
        .map(hex_u32)
        .collect();
    let mut end = after(line, "末状态＝").split_whitespace();
    let end = [lead_hex(end.next().unwrap()), lead_hex(end.next().unwrap())];
    let mut core = TableRng::from_state(value, index_word);
    let got: Vec<u32> = (0..8).map(|_| core.next_u32()).collect();
    assert_eq!(got, values);
    assert_eq!([core.value, core.index_word], end);
}

/// 执行 E3：三个非对齐注入态——真字节恰在 `TABLE+{b24,b16,b8,b0}` 各读 4 字节
/// （含非 4 对齐地址）；回写索引字的四字节即该四路读址。
#[test]
fn unaligned_byte_offset_reads() {
    let rows = parse_unaligned(&emu_summary());
    assert_eq!(rows.len(), 3);
    for (value, index_word, offsets, new_value, new_index_word) in rows {
        let mut core = TableRng::from_state(value, index_word);
        assert_eq!(
            core.next_u32(),
            new_value,
            "状态 {value:#010x} {index_word:#010x}"
        );
        assert_eq!(core.index_word, new_index_word);
        let mut lanes = index_bytes(new_index_word);
        lanes.sort_unstable();
        let mut listed = offsets;
        listed.sort_unstable();
        assert_eq!(listed, lanes, "四路读址＝回绕后的 {{b24,b16,b8,b0}}");
    }
}

/// 执行 E4：批量形 100 步（种子 12345）末状态；`0x7fffffff` 十万步末值。
#[test]
fn batch_and_long_run() {
    let (end100, long_value) = parse_batch(&emu_summary());
    let mut core = TableRng::from_seed(12345);
    for _ in 0..100 {
        core.next_u32();
    }
    assert_eq!([core.value, core.index_word], end100);
    let mut core = TableRng::from_seed(0x7fff_ffff);
    for _ in 0..100_000 {
        core.next_u32();
    }
    assert_eq!(core.value, long_value);
}

// ===== 3) native 桥 =====

/// 执行 E5：五种子×{(1,10),(0,1)}×16 连抽＋端点八行；等值臂不步进，其余每次调用恰步进一次。
#[test]
fn get_random_int_true_bytes() {
    let text = emu_summary();
    let steps = step_values(&text);
    let rows = parse_int_rows(&text);
    assert_eq!(rows.len(), 10 + 8);
    for (seed, a, b, values) in &rows {
        let mut core = core_seeded(*seed);
        let before = (core.rng_debug_value(), core.rng_debug_index_word());
        for (n, want) in values.iter().enumerate() {
            let got = ret(core
                .try_call("GetRandomInt", &[i(*a), i(*b)])
                .expect("在档"));
            assert_eq!(got, *want, "seed {seed:#010x} ({a}, {b}) 第 {n} 次");
        }
        if a == b {
            assert_eq!(
                (core.rng_debug_value(), core.rng_debug_index_word()),
                before,
                "等值臂不步进"
            );
        } else {
            assert_eq!(
                core.rng_debug_value() as u32,
                steps[seed][values.len() - 1],
                "seed {seed:#010x} ({a}, {b}) 每次调用恰步进一次"
            );
        }
    }
    // 自指状态 `{1, 0x040c181c}` 的 `GetRandomInt(1,10)×6`。
    let line = text
        .lines()
        .find(|l| l.contains("[PASS] E5 产品自指钉"))
        .expect("E5 自指钉行");
    let want: Vec<i32> = between(line, "×6＝", "]")
        .trim_start_matches('[')
        .split(',')
        .map(|x| x.trim().parse().unwrap())
        .collect();
    let mut core = TickExecCore::new();
    core.set_rng_state(1, 0x040c_181c);
    let got: Vec<i32> = (0..6)
        .map(|_| ret(core.try_call("GetRandomInt", &[i(1), i(10)]).unwrap()))
        .collect();
    assert_eq!(got, want);
}

/// 执行 E6：seed 12345 五组端点各 16 连抽的 f32 位型；值域 `[*a, *a+span)`；
/// 等值行不步进，其余每次调用恰步进一次。
#[test]
fn get_random_real_true_bytes() {
    let text = emu_summary();
    let steps = step_values(&text);
    let rows = parse_real_rows(&text);
    assert_eq!(rows.len(), 5);
    for (seed, a, b, bits) in &rows {
        assert_eq!(bits.len(), 16);
        let mut core = core_seeded(*seed);
        let before = (core.rng_debug_value(), core.rng_debug_index_word());
        let span = (b - a).abs();
        for (n, want) in bits.iter().enumerate() {
            let got = retf(
                core.try_call("GetRandomReal", &[r(*a), r(*b)])
                    .expect("在档"),
            );
            assert_eq!(got.to_bits(), *want, "({a}, {b}) 第 {n} 次");
            if span != 0.0 {
                assert!(
                    *a <= got && got < a + span,
                    "值域 [{a}, {})：{got}",
                    a + span
                );
            }
        }
        if span == 0.0 {
            assert_eq!(
                (core.rng_debug_value(), core.rng_debug_index_word()),
                before,
                "等值行不步进"
            );
        } else {
            assert_eq!(core.rng_debug_value() as u32, steps[seed][15]);
        }
    }
    // 自指状态 `{1, 0x040c181c}` 的 `GetRandomReal(3,5)`。
    let line = text
        .lines()
        .find(|l| l.contains("[PASS] E6 产品自指钉"))
        .expect("E6 自指钉行");
    let want = lead_hex(after(line, "GetRandomReal(3,5)＝"));
    let mut core = TickExecCore::new();
    core.set_rng_state(1, 0x040c_181c);
    assert_eq!(
        retf(core.try_call("GetRandomReal", &[r(3.0), r(5.0)]).unwrap()).to_bits(),
        want
    );
}

/// 执行 E6「退化门」：`|*a−*b| < 2.0e-7f`（`0x3456bf95`）⇒ 返 *a、不步进——
/// `(3,3)`、`(3, 3+1e-8)`（f32 仍＝3）、`(1.0, 1.0+1ulp)` 三例后状态未变。
#[test]
fn get_random_real_degenerate_gate() {
    let mut core = core_seeded(12345);
    let before = (core.rng_debug_value(), core.rng_debug_index_word());
    for (a, b) in [
        (3.0_f32, 3.0),
        (3.0, 3.0 + 1e-8),
        (1.0, f32::from_bits(0x3f80_0001)),
    ] {
        let got = retf(core.try_call("GetRandomReal", &[r(a), r(b)]).expect("在档"));
        assert_eq!(got.to_bits(), a.to_bits(), "({a}, {b})");
    }
    assert_eq!(
        (core.rng_debug_value(), core.rng_debug_index_word()),
        before
    );
}

/// 执行 E7：`SetRandomSeed(seed)` 调后 JASS 流＝`init(seed)` 步进一次；首抽另用，
/// 不进 `GetRandom*` 序列（调后流值＝init 序列第 1 步，下一次抽样用第 2 步）。
#[test]
fn set_random_seed_post_state() {
    let text = emu_summary();
    let steps = step_values(&text);
    let rows = parse_seed_rows(&text);
    assert_eq!(rows.len(), 5);
    for (seed, value, index_word) in rows {
        assert_eq!(
            math_str::set_random_seed(seed as i32),
            (value as i32, index_word),
            "set_random_seed({seed})"
        );
        let mut core = TickExecCore::new();
        core.try_call("SetRandomSeed", &[i(seed as i32)])
            .expect("在档");
        assert_eq!(
            (core.rng_debug_value() as u32, core.rng_debug_index_word(),),
            (value, index_word),
            "SetRandomSeed({seed})"
        );
        let mut once = JassRng::from_seed(seed);
        once.next();
        assert_eq!(
            (once.value() as u32, once.index_word()),
            (value, index_word)
        );
        if let Some(v) = steps.get(&seed) {
            assert_eq!(value, v[0], "首抽已被 SetRandomSeed 取走");
            // (0, 0x7fffffff)：值域 [0, 0x7fffffff]，结果＝r>>1，可反读下一步的 r。
            assert_eq!(
                ret(core
                    .try_call("GetRandomInt", &[i(0), i(0x7fff_ffff)])
                    .unwrap()) as u32,
                v[1] >> 1,
                "下一次抽样用 init 序列第 2 步"
            );
        }
    }
}

/// JASS 流缺省初态＝进程启动态 `init(0x69707365)`（CIpse 会话管理器 ctor，增补二·5）；
/// 零态缺省退场。步进一次＝执行 E7「SetRandomSeed(1768977253)」行（同一种子）。
#[test]
fn jass_stream_default_is_process_start_state() {
    assert_eq!(JASS_STREAM_BOOT_SEED, 0x6970_7365);
    let core = TickExecCore::new();
    let (_, value, index_word) = parse_seed_rows(&emu_summary())
        .into_iter()
        .find(|(seed, _, _)| *seed == 0x6970_7365)
        .expect("E7 含 1768977253");
    assert_eq!(core.rng_debug_value() as u32, JASS_STREAM_BOOT_SEED);
    let mut boot = JassRng::default();
    assert_eq!(
        (boot.value() as u32, boot.index_word()),
        (core.rng_debug_value() as u32, core.rng_debug_index_word())
    );
    assert_eq!(boot.next() as u32, value);
    assert_eq!(boot.index_word(), index_word);
}

// ===== 4) 软浮点与换核牵连 =====

/// `e0328-um18-softfloat-vectors.txt` 2000 行（每行 `x y add sub mul` 位型；`dst = *x OP *y`）：
/// 产品 `world_runtime::softfloat` 的加／减／乘逐位一致——`GetRandomReal` 的算术基础。
#[test]
fn softfloat_primitives_match_true_bytes() {
    let text = banked(SOFTFLOAT_VECTORS, SOFTFLOAT_VECTORS_SHA256);
    let mut rows = 0usize;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let f: Vec<u32> = line.split_whitespace().map(hex_u32).collect();
        assert_eq!(f.len(), 5, "{line}");
        let (x, y) = (f32::from_bits(f[0]), f32::from_bits(f[1]));
        assert_eq!(softfloat::soft_add(x, y).to_bits(), f[2], "{line}");
        assert_eq!(softfloat::soft_sub(x, y).to_bits(), f[3], "{line}");
        assert_eq!(softfloat::soft_mul(x, y).to_bits(), f[4], "{line}");
        rows += 1;
    }
    assert_eq!(rows, 2000);
}

/// 换核牵连（E-0318 V6 × 增补二·6）：`PlaceRandomUnit` 的阈值＝会话
/// `GetRandomReal(0, 总权)` 原值 ∈ `[0, 总权)`——不按被作废的
/// `[low+span, low+2·span)` 值域折回（折回会使阈值恒负、多项池恒中首项）。
#[test]
fn place_random_unit_threshold_is_session_draw() {
    const SEED: u32 = 12345;
    let entries: [(i32, f32); 3] = [(0x6866_6f6f, 1.0), (0x6862_6172, 2.0), (0x6862_617a, 1.0)];
    // 期望值＝核首抽（执行 E2 seed 12345 第 1 步）经装配式与池规则的独立推演。
    let draw = JassRng::from_seed(SEED).next() as u32;
    let frac = f32::from_bits((draw & 0x7f_ffff) | 0x3f80_0000);
    let unit = softfloat::soft_add(frac, -1.0);
    let mut total = 0.0_f32;
    for w in entries.iter().map(|e| e.1) {
        total = softfloat::soft_add(total, w);
    }
    let threshold = softfloat::soft_add(0.0, softfloat::soft_mul(total, unit));
    let mut cum = 0.0_f32;
    let mut want = entries[0].0;
    for (id, w) in entries {
        cum = softfloat::soft_add(cum, w);
        if cum > threshold {
            want = id;
            break;
        }
    }
    assert_ne!(want, entries[0].0, "样本须选中非首项，才区分得开旧折回");

    let mut core = core_seeded(SEED);
    let pool = ret(core.try_call("CreateUnitPool", &[]).unwrap());
    for (id, w) in entries {
        core.try_call("UnitPoolAddUnitType", &[h(pool), i(id), r(w)])
            .unwrap();
    }
    core.unit_attrs_mut().enable_trace();
    let placed = ret(core
        .try_call(
            "PlaceRandomUnit",
            &[h(pool), h(PLAYER_HANDLE_BASE), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    assert_ne!(placed, 0, "池非空→选中并造单位");
    assert_eq!(core.units()[&placed].unit_id, want, "选中项");
    let thresholds: Vec<Vec<u32>> = core
        .unit_attrs_mut()
        .take_trace()
        .into_iter()
        .filter(|e| e.target_va == unit_attrs_va::POOL_THRESHOLD)
        .map(|e| e.args)
        .collect();
    assert_eq!(thresholds, vec![vec![total.to_bits(), threshold.to_bits()]]);
}
