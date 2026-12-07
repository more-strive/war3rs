//! E-0333 增补（HUD-EV4）落码契约 D1（双条刷新核）／D2（忙位生命周期）验收
//! （HUD-W4 纯消费写码窗，2026-12-07；零 REA job、零 War3.exe 启动、零探针
//! 改动、零新 E-ID）。
//!
//! 权威面＝`docs/evidence/e0333.md`「增补（HUD-EV4）」Q7/Q8 节（R129
//! `b1d8d5de`；勘误 K8/K9/K10 以落码形态承接）。验收向量＝
//! `evidence/summaries/e0333e-hud-ev4-{emu,static}.txt`（emu §1–§6：软加/
//! 上取整/截断三表＋双条全体 V1–V11＋事件臂 S1a–S5＋编排 O1–O11；static
//! §1–§5），LF 归一 sha256 身份钉。钉值机械引用／模型逐句转录——预期值一律
//! 自摘要行机械解析，绝不取自本实现输出；§2 随机 200 点＝测试侧 LCG（探针
//! Python `random.Random(7)` 不可移植镜像，域同 [−5000,5000]）＋独立 f64-ceil
//! oracle 对拍。消费窗零 REA job；缺口只登记不猜（任务记录
//! `.zcode/plans/battle-hud-w4-portrait-20261207.md`）。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::game_hud::portrait::bars::{self, BarAddends, BarEnv, BarId, BarOp, BarUnit};
use war3::game_hud::portrait::busy::{self as bs, BusyOp, GameUiView, LoadEnv, PortraitEvent};
use war3::game_hud::portrait::{self as pt, Portrait, SetUnitEnv, SetUnitOp, UnitView, Wrapper};

const DIR: &str = "evidence/summaries/";
const EV4_EMU: &str = "e0333e-hud-ev4-emu.txt";
const EV4_STATIC: &str = "e0333e-hud-ev4-static.txt";
/// 双摘要 LF 归一 sha256（E-0333 增补（HUD-EV4）取证件；任务记录 R129）。
const SHA_LF: [(&str, &str); 2] = [
    (
        EV4_EMU,
        "a1e4b11d449f492100ee083c8a54bc19818c4d9930d0291ae8000c135eb28edc",
    ),
    (
        EV4_STATIC,
        "3fbe2d525022f963acdd2983fa842b65aef73ec60a482d9d03dafb10bd414487",
    ),
];
/// Game.dll 1.27a 基线。
const GAME_DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

// ───────────────────────── helpers ─────────────────────────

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
    summary(EV4_EMU)
}

fn stat() -> &'static str {
    summary(EV4_STATIC)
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

/// 以 `PASS <prefix>` 起首的 static 摘要行。
fn static_line<'a>(text: &'a str, prefix: &str) -> &'a str {
    line_with(text, &format!("PASS {prefix}"))
}

fn num_token(rest: &str) -> &str {
    let start = rest
        .find(|c: char| !c.is_whitespace())
        .unwrap_or(rest.len());
    let body = &rest[start..];
    let end = body
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '.' || *c == '+'))
        .map_or(body.len(), |(i, _)| i);
    &body[..end]
}

/// 行内 `key` 之后的首个数值 token（Python repr：`inf`/`nan`/`1e+20` 可解析）。
fn py_num(line: &str, key: &str) -> f32 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    num_token(&line[at..])
        .parse::<f32>()
        .unwrap_or_else(|e| panic!("float {:?}: {e}", num_token(&line[at..])))
}

/// 行内 `key` 之后的首个整数。
fn int_after(line: &str, key: &str) -> i64 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let tok = num_token(&line[at..]);
    let (neg, body) = match tok.strip_prefix('-') {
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

/// 行内 `key` 之后的 `['a', 'b']` 型引号清单。
fn quoted_list(line: &str, key: &str) -> Vec<String> {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let rest = &line[at..];
    let start = rest.find('[').unwrap() + 1;
    let end = rest[start..].find(']').unwrap() + start;
    let body = &rest[start..end];
    if body.trim().is_empty() {
        return Vec::new();
    }
    body.split("', '")
        .map(|s| s.trim_matches(['\'', ' ']).to_string())
        .collect()
}

fn bar_kinds(ops: &[BarOp]) -> Vec<&'static str> {
    ops.iter().filter_map(|o| o.kind()).collect()
}

fn busy_kinds(ops: &[BusyOp]) -> Vec<&'static str> {
    ops.iter().filter_map(|o| o.kind()).collect()
}

/// 测试侧 LCG（splitmix64；探针 Python `random.Random(7)` 不可移植镜像——
/// 只取同域 [−5000,5000]，oracle 独立对拍）。
struct Lcg(u64);

impl Lcg {
    fn next_u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }

    /// [0,1) 均匀。
    fn f(&mut self) -> f64 {
        f64::from(self.next_u32()) / f64::from(u32::MAX)
    }
}

/// math.ceil 模型（独立 oracle：f64 精确整数、[0,1) 界外回 +0.0——与产品
/// soft_ceil 的分式实现异源）。
fn o_soft_ceil(x: f32) -> f32 {
    if !x.is_finite() {
        return x;
    }
    if x.abs() < 1.0 {
        return 0.0;
    }
    f64::from(x).ceil() as f32
}

// ───────────────────────── §0 身份钉 ─────────────────────────

#[test]
fn evidence_identity() {
    for (rel, sha) in SHA_LF {
        let bytes = std::fs::read(repo_root().join(DIR).join(rel)).unwrap();
        assert_eq!(sha256_lf(&bytes), sha, "{rel}");
    }
    assert_eq!(
        std::fs::read(repo_root().join("testdata/WarcraftIIIFrozenThrone/Game.dll"))
            .map(|b| hex(&common::sha256(&b)))
            .unwrap_or_default(),
        GAME_DLL_SHA,
        "Game.dll 基线"
    );
    assert!(
        emu().trim_end().ends_with("合计：PASS 110／FAIL 0"),
        "emu 尾行"
    );
    assert!(
        emu().starts_with("[PASS] Game.dll sha256 = 基线"),
        "emu 首行"
    );
    assert!(
        stat().contains("断言合计：194 PASS / 0 FAIL"),
        "static 尾行"
    );
}

// ───────────────────────── §1 软加 ─────────────────────────

#[test]
fn d1_soft_add_summary_vectors() {
    // §1 头行＝体身份（softfloat.rs `soft_add`＝FUN_6f0529d0 位级转录——
    // E-0250 在档单源，本窗零重转录）。
    assert!(emu().contains("§1 FUN_6f0529d0 软加定谳（out=ecx, a=edx, b=栈参；float32 逐位）"));
    let mut n = 0;
    for l in emu().lines() {
        let Some(rest) = l.strip_prefix("[PASS] a=") else {
            continue;
        };
        let _ = rest;
        let a = py_num(l, "a=");
        let b = py_num(l, "b=");
        let want = hex_after(l, "位型 ");
        assert_eq!(
            bars::soft_add(a, b).to_bits(),
            want,
            "软加 #{n}（a={a} b={b}）"
        );
        n += 1;
    }
    assert_eq!(n, 14, "§1 定向行数");
    // 两处引擎对 IEEE 差异行在档（(＋0)+(−0)→−0.0、(−inf)+(+inf)→+0.0）。
    assert!(emu().contains("IEEE (+0)+(−0)=+0，引擎软加回 −0.0"));
    assert!(emu().contains("IEEE (−inf)+(+inf)=NaN，引擎软加回 +0.0"));
}

// ───────────────────────── §2 上取整 ─────────────────────────

#[test]
fn d1_soft_ceil_summary_vectors() {
    assert!(emu().contains("§2 FUN_6f053510 上取整体"));
    let mut n = 0;
    for l in emu().lines() {
        if !(l.starts_with("[PASS] in=") && l.contains("位型")) {
            continue;
        }
        let x = py_num(l, "in=");
        let want = hex_after(l, "位型 ");
        assert_eq!(bars::soft_ceil(x).to_bits(), want, "ceil #{n}（in={x}）");
        n += 1;
    }
    assert_eq!(n, 24, "§2 定向行数");
    // 随机 200 点（探针域 [−5000,5000]；测试侧 LCG＋独立 f64-ceil oracle）。
    let rl = pass_line(emu(), "§2 随机 200 点对拍 math.ceil 模型失配");
    assert_eq!(int_after(rl, "失配="), 0);
    let mut g = Lcg(0x2026_1207);
    let mut worst = 0usize;
    for k in 0..200 {
        let x = ((g.f() * 10000.0) - 5000.0) as f32;
        if bars::soft_ceil(x).to_bits() != o_soft_ceil(x).to_bits() {
            worst += 1;
        }
    }
    assert_eq!(worst, 0, "随机 200 点 ceil oracle 失配");
    // 边界：±0 → +0.0、−0.5 → +0.0（|x|<1 支先于整值恒等）。
    assert_eq!(bars::soft_ceil(-0.5).to_bits(), 0);
    assert_eq!(bars::soft_ceil(-0.0).to_bits(), 0);
}

// ───────────────────────── §3 截断 ─────────────────────────

#[test]
fn d1_soft_trunc_summary_vectors() {
    assert!(emu().contains("§3 FUN_6f052f30 截断（ecx=&f；float→int 向零）"));
    let mut n = 0;
    for l in emu().lines() {
        if !(l.starts_with("[PASS] in=") && l.contains("（期望")) {
            continue;
        }
        let x = py_num(l, "in=");
        let want = int_after(l, "→ ");
        assert_eq!(
            bars::soft_trunc(x),
            want as i32,
            "trunc #{n}（in={x}）——inf→0、NaN→0x80000000（emu §3 直证）"
        );
        n += 1;
    }
    assert_eq!(n, 10, "§3 定向行数");
}

// ───────────────────────── §4 双条全体 ─────────────────────────

/// §4 用例布景（缺省＝探针 setup_case：life 100／umax 200／mana 50·100／
/// alive／宽 0.05；条帧非空 0x51512000·0x51512100；缓存对零）。
fn f_case() -> (Portrait, BarUnit, BarEnv) {
    let p = Portrait {
        busy: 0,
        object: 0x1001_0280,
        type_key: 0,
        hp_frame: 0x5151_2000,
        mp_frame: 0x5151_2100,
        hp_cache: (0, 0),
        mp_cache: (0, 0),
        mgr: 0,
        pending_1e4: 0,
        pending_200: 0,
        pending_21c: 0,
    };
    let unit = BarUnit {
        record: Some(UnitView {
            tag: pt::UNIT_TAG,
            flags_20: 0,
        }),
        alive: true,
        hide_hp: false,
        life: 100.0,
        max_life: 200.0,
        mana_gate: 100.0,
        mana_cur: 50.0,
        mana_max: 100.0,
    };
    let env = BarEnv {
        width_hp: 0.05,
        width_mp: 0.05,
        ..BarEnv::default()
    };
    (p, unit, env)
}

fn bar_texts(ops: &[BarOp]) -> Vec<String> {
    ops.iter()
        .filter_map(|o| match o {
            BarOp::Text(_, t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

fn bar_colour(ops: &[BarOp]) -> Option<(BarId, u32)> {
    ops.iter().find_map(|o| match o {
        BarOp::Colour(id, c) => Some((*id, *c)),
        _ => None,
    })
}

#[test]
fn d1_bars_gates_v1() {
    for name in [
        "V1a 忙位",
        "V1b wrapper 空",
        "V1c 句柄解析空",
        "V1d 记录标签",
        "V1e [记录+0x20]≠0",
    ] {
        assert!(emu().contains(name), "{name}");
    }
    // V1a：忙位非 0 ⇒ 全静（渲染态保存都不到）。
    let (mut p, unit, env) = f_case();
    p.busy = 0x1234;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert!(out.is_empty(), "V1a");
    // V1b：wrapper 空。
    let (mut p, unit, env) = f_case();
    p.object = 0;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert!(out.is_empty(), "V1b");
    // V1c：句柄解析空。
    let (mut p, mut unit, env) = f_case();
    unit.record = None;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert!(out.is_empty(), "V1c");
    // V1d：记录标签≠'lga+'。
    let (mut p, mut unit, env) = f_case();
    unit.record = Some(UnitView {
        tag: 0x1122_3344,
        flags_20: 0,
    });
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert!(out.is_empty(), "V1d");
    // V1e：解析记录 `[+0x20]` 非 0（对象＝记录，与 HP 段位 8 测试对象分立）。
    let (mut p, mut unit, env) = f_case();
    unit.record = Some(UnitView {
        tag: pt::UNIT_TAG,
        flags_20: 1,
    });
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert!(out.is_empty(), "V1e");
}

#[test]
fn d1_bars_normal_path_v2() {
    let line = pass_line(emu(), "V2 正常路替身序列");
    let want_kinds = quoted_list(line, "实测 ");
    let texts_line = pass_line(emu(), "V2 HP 文本＝");
    let texts = quoted_list(texts_line, "实测 ");
    let colour_line = pass_line(emu(), "V2 frac=1.0");
    let want_colour = hex_after(colour_line, "HP 色 ");
    let want_frame = int_after(colour_line, "实测 [(") as u32;
    let hp_cache_line = pass_line(emu(), "V2 HP 缓存写");
    let mp_cache_line = pass_line(emu(), "V2 MP 缓存写");

    let (mut p, mut unit, env) = f_case();
    // 输入自文本期望机械回填（HP「200 / 200」、MP「50 / 100」；探针 life=200
    // umax=200 mana 50/100）。
    let (hp_cur, hp_max) = texts[0].split_once(" / ").unwrap();
    let (mp_cur, mp_max) = texts[1].split_once(" / ").unwrap();
    unit.life = hp_cur.parse::<f32>().unwrap();
    unit.max_life = hp_max.parse::<f32>().unwrap();
    unit.mana_cur = mp_cur.parse::<f32>().unwrap();
    unit.mana_max = mp_max.parse::<f32>().unwrap();
    unit.mana_gate = unit.mana_max;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_kinds(&out), want_kinds, "V2 替身序列");
    assert_eq!(bar_texts(&out), texts, "V2 文本");
    assert_eq!(
        bar_colour(&out),
        Some((BarId::Hp, want_colour)),
        "V2 色（frac=1.0 ⇒ 0xff00ff00）"
    );
    assert_eq!(want_frame, p.hp_frame, "V2 色站接收者＝HP 条帧");
    assert_eq!(p.hp_cache, (200, 200), "V2 {}", hp_cache_line);
    assert_eq!(p.mp_cache, (50, 100), "V2 {}", mp_cache_line);
}

#[test]
fn d1_bars_cache_short_circuit_v3_v4() {
    // V3：两对全等 ⇒ 文本/宽门/色段全跳；缓存仍重写（写站比较前——static
    // §2 站 0x6f3bbcfc 钉）。
    let line = pass_line(emu(), "V3 缓存两对全等");
    let want_kinds = quoted_list(line, "实测 ");
    let (mut p, mut unit, env) = f_case();
    unit.life = 200.0;
    unit.max_life = 200.0;
    p.hp_cache = (200, 200);
    p.mp_cache = (50, 100);
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_kinds(&out), want_kinds, "V3 序列（无 text/colour）");
    assert!(
        bar_texts(&out).is_empty() && bar_colour(&out).is_none(),
        "V3 全跳"
    );
    assert_eq!(p.hp_cache, (200, 200), "V3 HP 缓存仍重写");
    assert_eq!(p.mp_cache, (50, 100), "V3 MP 缓存仍重写");
    assert!(stat().contains("HP 缓存现值写（比较前）"), "先写后比站");
    // V4：上限缓存异 ⇒ HP 文本写（MP 对全等仍跳）。
    let l4 = pass_line(emu(), "V4 HP 上限缓存异");
    let want = quoted_list(l4, "实测 ");
    let (mut p, mut unit, env) = f_case();
    unit.life = 200.0;
    unit.max_life = 200.0;
    p.hp_cache = (200, 199);
    p.mp_cache = (50, 100);
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_texts(&out), want, "V4 文本");
}

#[test]
fn d1_bars_width_gate_v5() {
    let l5a = pass_line(emu(), "V5a 宽=0.078125 恰等");
    let want_a = quoted_list(l5a, "实测 ");
    let (mut p, mut unit, mut env) = f_case();
    unit.life = 200.0;
    unit.max_life = 200.0;
    env.width_hp = bars::WIDTH_LIMIT;
    env.width_mp = bars::WIDTH_LIMIT;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_texts(&out), want_a, "V5a 恰等保留（jbe）");
    let l5b = pass_line(emu(), "V5b 宽>阈");
    let want_b = quoted_list(l5b, "实测 ");
    let (mut p, mut unit, mut env) = f_case();
    unit.life = 200.0;
    unit.max_life = 200.0;
    env.width_hp = 0.079;
    env.width_mp = 0.079;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_texts(&out), want_b, "V5b 追加置空串（HP/MP 各一）");
    assert_eq!(env.width_hp > bars::WIDTH_LIMIT, true, "阈常量位型");
    assert_eq!(bars::WIDTH_LIMIT.to_bits(), bars::WIDTH_LIMIT_BITS);
}

#[test]
fn d1_bars_colour_thresholds_v6() {
    // V6 定标＝umax=1.0 使 frac=life·recip(1.0)=life 恒等（探针 setup 说明；
    // 六向量的期望色值自身即该定标的机械验证）。
    // (tag, life, umax)——阈等向量取自 hp_color 既有常量（h17 已钉同位型）。
    let cases: [(&str, f32, f32); 6] = [
        ("V6a", pt::HP_HIGH, 1.0),
        ("V6b", pt::HP_LOW, 1.0),
        ("V6c", 0.0, 1.0),
        ("V6d", f32::NAN, 1.0),
        ("V6e", 100.0, 0.0),
        ("V6f", f32::INFINITY, 1.0),
    ];
    for (tag, life, umax) in cases {
        let line = pass_line(emu(), tag);
        let want = hex_after(line, "实测 ");
        let (mut p, mut unit, env) = f_case();
        unit.life = life;
        unit.max_life = umax;
        let mut out = Vec::new();
        bars::refresh_bars(&mut p, &unit, &env, &mut out);
        assert_eq!(bar_colour(&out), Some((BarId::Hp, want)), "{tag}（{line}）");
    }
}

#[test]
fn d1_bars_alive_mana_gates_v7_v8() {
    // V7a：存活∧位 8 ⇒ HP 段跳（无色写/缓存不动）但 MP 段照跑（位 8 对象＝
    // wrapper，与门⑤记录对象分立——探针 setup_case 实证）。
    let l7a = pass_line(emu(), "V7a 存活∧[+0x20]&8");
    let want = quoted_list(l7a, "实测 ");
    let (mut p, mut unit, env) = f_case();
    unit.hide_hp = true;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_kinds(&out), want, "V7a 序列");
    assert_eq!(p.hp_cache, (0, 0), "V7a HP 缓存不动");
    // V7b：亡故（存活门 0）⇒ HP 段照跑。
    assert!(emu().contains("V7b 亡故（存活门 0）⇒ HP 段照跑"));
    let (mut p, mut unit, env) = f_case();
    unit.alive = false;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert!(bar_colour(&out).is_some(), "V7b HP 段照跑（色写在列）");
    // V8a：MP 上限=0.0 ⇒ MP 段全跳（comiss [0x6fbb81d4] jbe）。
    let l8a = pass_line(emu(), "V8a MP 上限=0.0");
    let want = quoted_list(l8a, "实测 ");
    let want_texts = quoted_list(l8a, "／");
    let (mut p, mut unit, env) = f_case();
    unit.mana_gate = 0.0;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_kinds(&out), want, "V8a 序列（gate 读后即跳）");
    assert_eq!(bar_texts(&out), want_texts, "V8a 文本（仅 HP）");
    // V8b：MP 上限 NaN（comiss 无序 jbe）⇒ MP 全跳。
    assert!(emu().contains("V8b MP 上限 NaN（comiss 无序 jbe）⇒ MP 全跳"));
    let (mut p, mut unit, env) = f_case();
    unit.mana_gate = f32::NAN;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_kinds(&out), want, "V8b 序列同 V8a");
}

#[test]
fn d1_bars_addends_nan_v9_v10() {
    // V9：修饰加数（站序对——先站 B 槽后站 A 槽）；MP 侧无 ceil（K10）。
    let l9 = pass_line(emu(), "V9 修饰加数");
    let texts = quoted_list(l9, "实测 ");
    let addends = BarAddends {
        hp_cur: (py_num(l9, "[-0x84]("), py_num(l9, "[-0xe0](")),
        hp_max: (py_num(l9, "[-0x7c]("), py_num(l9, "[-0xd8](")),
        mp_cur: (py_num(l9, "[-0x80]("), py_num(l9, "[-0xdc](")),
        mp_max: (py_num(l9, "[-0x78]("), py_num(l9, "[-0xd4](")),
    };
    assert_eq!(addends.hp_cur, (1.5, 10.0), "V9 站序对锚");
    let (mut p, unit, mut env) = f_case();
    env.addends = addends;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(bar_texts(&out), texts, "V9 文本（HP ceil／MP 直截断）");
    // V10：NaN 现值 → 截断 0x80000000（HP 量化路与 MP 直截断路一致）；
    // wsprintf %u 渲染 2147483648。
    let l10 = pass_line(emu(), "V10 NaN 现值");
    let hp_bits = hex_after(l10, "实测 hp=");
    let mp_bits = hex_after(l10, " mp=");
    let l10t = pass_line(emu(), "V10 HP 文本 %u 渲染");
    let texts = quoted_list(l10t, "实测 ");
    let (mut p, mut unit, env) = f_case();
    unit.life = f32::NAN;
    unit.mana_cur = f32::NAN;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    assert_eq!(p.hp_cache.0, hp_bits, "V10 HP 截断位型");
    assert_eq!(p.mp_cache.0, mp_bits, "V10 MP 截断位型");
    assert_eq!(bar_texts(&out), texts, "V10 %u 渲染");
}

#[test]
fn d1_bars_lazy_build_v11() {
    let l11 = pass_line(emu(), "V11 懒建两次");
    let l11f = pass_line(emu(), "V11 字体解析");
    assert!(
        l11f.contains("恰两次"),
        "MasterFont×2（profile 键 'PortraitStats'）"
    );
    assert!(l11f.contains("'PortraitStats'"), "profile 键站");
    assert!(l11.contains("'ctor_render'"), "建帧站形");
    let parent = int_after(l11, "('ctor_render', ") as u32;
    let (mut p, unit, mut env) = f_case();
    p.hp_frame = 0;
    p.mp_frame = 0;
    env.parent_frame = parent; // [CGameUI+0x428]（emu 分配替身回值同源）
    env.alloc_hp_frame = 0x5151_2000;
    env.alloc_mp_frame = 0x5151_2100;
    let mut out = Vec::new();
    bars::refresh_bars(&mut p, &unit, &env, &mut out);
    let builds: Vec<BarId> = out
        .iter()
        .filter_map(|o| match o {
            BarOp::LazyBuild(id) => Some(*id),
            _ => None,
        })
        .collect();
    assert_eq!(builds, vec![BarId::Hp, BarId::Mp], "V11 单块双条两槽各重建");
    assert_eq!(
        (p.hp_frame, p.mp_frame),
        (env.alloc_hp_frame, env.alloc_mp_frame),
        "V11 懒建后两槽非零（分配回值）"
    );
}

// ───────────────────────── D1 static 行钉 ─────────────────────────

#[test]
fn d1_static_pins() {
    // §1 整函数钉：本窗建模面的 VA↔条数子集。
    let pins: Vec<(u32, i64)> = stat()
        .lines()
        .filter(|l| l.starts_with("PASS FUN_") && l.contains("整函数钉"))
        .map(|l| {
            let at = "PASS FUN_".len();
            (
                u32::from_str_radix(&l[at..at + 8], 16).unwrap(),
                int_after(l, "钉 "),
            )
        })
        .collect();
    assert_eq!(pins.len(), 21, "§1 行数");
    for (va, n) in [
        (bars::BARS_BODY_VA, 427),
        (bs::ORCH_VA, 68),
        (bs::CLEAR_BUSY_VA, 17),
        (bars::SOFT_ADD_VA, 108),
        (bars::SOFT_CEIL_VA, 63),
        (bars::SOFT_TRUNC_VA, 31),
        (bars::AGG_SUM_VA, 438),
        (bars::MEASURE_VA, 39),
        (bs::TRIGGER_VA, 61),
        (pt::CLEAR_VA, 30),
        (bars::AGG_CTOR_VA, 40),
        (pt::ALIVE_VA, 17),
        (bars::MANA_CUR_VA, 37),
        (pt::MAX_STAT_VA, 10),
        (pt::LIFE_FRAC_VA, 42),
    ] {
        assert_eq!(
            pins.iter().find(|p| p.0 == va).map(|p| p.1),
            Some(n),
            "FUN_{va:08x} 条数"
        );
    }
    let s = |needle: &str| static_line(stat(), needle);
    // §2 站位：宽门阈/格式串/空串/缓存对（先写后比）/懒建/字体链。
    assert_eq!(
        hex_after(s("0x6f3bbd99 "), "[0x6f994eb8]"),
        bars::WIDTH_LIMIT_VA
    );
    assert_eq!(
        hex_after(s("0x6f3bbd5e "), "push "),
        bars::HP_TEXT_FORMAT_VA
    );
    assert_eq!(hex_after(s("0x6f3bbdad "), "置空串 "), bars::EMPTY_STR_VA);
    assert_eq!(
        int_after(s("0x6f3bbcfc "), "[edi + "),
        bars::HP_CACHE_CUR_OFF as i64
    );
    assert_eq!(
        int_after(s("0x6f3bbd4a "), "[edi + "),
        bars::HP_CACHE_MAX_OFF as i64
    );
    assert_eq!(
        int_after(s("0x6f3bbeec "), "[edi + "),
        bars::MP_CACHE_CUR_OFF as i64
    );
    assert_eq!(
        int_after(s("0x6f3bbf3a "), "[edi + "),
        bars::MP_CACHE_MAX_OFF as i64
    );
    assert!(s("0x6f3bbcfc ").contains("（比较前）"), "先写后比站");
    assert_eq!(hex_after(s("0x6f3bb9ce "), "push "), bars::LAZY_FILE_STR_VA);
    assert_eq!(
        int_after(s("0x6f3bb9c9 "), "push "),
        bars::LAZY_ASSERT_LINE_HP as i64
    );
    assert_eq!(
        int_after(s("0x6f3bbb0c "), "push "),
        bars::LAZY_ASSERT_LINE_MP as i64
    );
    assert_eq!(hex_after(s("0x6f3bb9de "), "call "), bars::LAZY_ALLOC_VA);
    assert_eq!(hex_after(s("0x6f3bba8e "), "call "), bars::COLOUR_SET_VA);
    assert!(s("0x6f3bba8e ").contains("0xff23cd00"), "HP 底色");
    assert!(s("0x6f3bbbcb ").contains("0xffc3dbff"), "MP 底色");
    assert_eq!(hex_after(s("0x6f3bbad7 "), "call "), bars::FONT_PROFILE_VA);
    assert_eq!(hex_after(s("0x6f3bbaf9 "), "call "), bars::FONT_RESOLVE_VA);
    assert_eq!(hex_after(s("0x6f3bbb05 "), "call "), bars::FONT_APPLY_VA);
    // K9/K10 站位：HP 量化在链、MP 直截断（无量化）。
    assert_eq!(hex_after(s("0x6f3bbce4 "), "call "), bars::SOFT_CEIL_VA);
    assert_eq!(hex_after(s("0x6f3bbee1 "), "call "), bars::SOFT_TRUNC_VA);
    assert!(s("0x6f3bbee1 ").contains("（无量化）"), "K10 MP 无量化站");
    assert!(
        stat().contains("量化体 FUN_6f053510 于双条体内恰 2"),
        "K9 普查"
    );
    assert!(
        stat().contains("FUN_6f0bfa30 色写站于双条体内恰 3"),
        "K8 普查"
    );
    // §4 位型常数（懒建几何/材质/底色/刷新色块基）。
    assert_eq!(
        hex_after(s("[0x6f994eb8] 位型 "), "位型 "),
        bars::WIDTH_LIMIT_BITS
    );
    assert_eq!(
        hex_after(s("位型 0x3e5b851f"), "位型 "),
        bars::LAZY_ANCHOR_X_BITS
    );
    assert_eq!(
        hex_after(s("位型 0x3ce7d567"), "位型 "),
        bars::LAZY_ANCHOR_Y_HP_BITS
    );
    assert_eq!(
        hex_after(s("位型 0x3c6147ae"), "位型 "),
        bars::LAZY_ANCHOR_Y_MP_BITS
    );
    assert_eq!(
        hex_after(s("位型 0x3c428f5c"), "位型 "),
        bars::LAZY_BAR_HEIGHT_BITS
    );
    assert_eq!(
        hex_after(s("位型 0xee000000"), "位型 "),
        bars::LAZY_MATERIAL_ARG_BITS
    );
    let colors = s("懒建底色 HP=");
    assert_eq!(hex_after(colors, "HP="), bars::HP_BASE_COLOR);
    assert_eq!(hex_after(colors, "MP="), bars::MP_BASE_COLOR);
    assert_eq!(hex_after(colors, "刷新色块基 "), bars::HP_COLOR_BASE);
    // 串行（字体键/格式串/空串/MasterFont）。
    assert_eq!(
        hex_after(s("串 0x6f992e2c"), "串 "),
        bars::FONT_PROFILE_KEY_VA
    );
    assert_eq!(
        hex_after(s("串 0x6f9910e4"), "串 "),
        bars::HP_TEXT_FORMAT_VA
    );
    assert_eq!(hex_after(s("串 0x6f950d90"), "串 "), bars::EMPTY_STR_VA);
    assert_eq!(hex_after(s("串 0x6f97756c"), "串 "), bars::MASTER_FONT_VA);
}

// ───────────────────────── §5 事件臂 ─────────────────────────

fn d2_env() -> LoadEnv {
    LoadEnv {
        path: 0x6f96_0000,
        model_frame: 0x6f0a_0000,
        portrait_id: 0x1001_0700, // emu 肖像 268502784
        cgameui: 0x1001_0000,
    }
}

fn d2_portrait() -> Portrait {
    Portrait {
        busy: 0,
        object: 0x7abc,
        type_key: 0x1234,
        hp_frame: 0x5151_2000,
        mp_frame: 0x5151_2100,
        hp_cache: (0, 0),
        mp_cache: (0, 0),
        mgr: 0x6f11_0000,
        pending_1e4: 0x11,
        pending_200: 0x22,
        pending_21c: 0x33,
    }
}

fn d2_wrapper(id: u32, refs: u32) -> Wrapper {
    Wrapper {
        id,
        handle_pair: (0, pt::UNIT_TAG),
        color_arg: 0,
        type_key: 0x1234,
        flags_5c: 0,
        flags_20: 0,
        mana_pair: (0, 0),
        refs,
    }
}

fn d2_evt(code: u32) -> PortraitEvent {
    PortraitEvent {
        code,
        arg_u10: 0x1001_0280,
        arg_u14: 0x4444,
        arg_f18: 3.5,
        gates_pass: true,
        p2: 0x1001_0280,
    }
}

fn cancel_offsets(ops: &[BusyOp]) -> Vec<usize> {
    ops.iter()
        .filter_map(|o| match o {
            BusyOp::Cancel(off) => Some(*off),
            _ => None,
        })
        .collect()
}

#[test]
fn d2_event_arms_s1_s5() {
    // S1a：0x50065 忙门（busy≠0）⇒ 叶体不调（只剩尾调）。
    let mut p = d2_portrait();
    p.busy = 0x9;
    let mut out = Vec::new();
    bs::dispatch_event(&mut p, None, &d2_evt(bs::EVT_LEAF2), &d2_env(), &mut out);
    assert_eq!(busy_kinds(&out), vec!["tail"], "S1a 忙门");
    // S1b：busy==0 ⇒ 叶体 FUN_6f3b5ca0(p2, [evt+0x18]f, [evt+0x14])。
    let l1b = pass_line(emu(), "S1b 0x50065 叶体");
    let f = py_num(l1b, "[evt+0x18]f=");
    let u = hex_after(l1b, "[evt+0x14]=");
    let p2 = hex_after(l1b, "('leaf2', '");
    assert_eq!((f, u), (3.5, 0x4444), "S1b 实参锚");
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::dispatch_event(&mut p, None, &d2_evt(bs::EVT_LEAF2), &d2_env(), &mut out);
    assert_eq!(
        out,
        vec![BusyOp::Leaf2 { p: p2, f, u }, BusyOp::DispatchTail,],
        "S1b"
    );
    // S1c/S1d：0x50066/67 ⇒ 叶体 FUN_6f3b5e50(p2)（0x50067 无 evt 对比门）。
    for (tag, code) in [("S1c", bs::EVT_LEAF0_A), ("S1d", bs::EVT_LEAF0_B)] {
        assert!(emu().contains(&format!("{tag} 0x5006")), "{tag}");
        let mut p = d2_portrait();
        let mut out = Vec::new();
        bs::dispatch_event(&mut p, None, &d2_evt(code), &d2_env(), &mut out);
        assert_eq!(
            out,
            vec![BusyOp::Leaf0 { p: 0x1001_0280 }, BusyOp::DispatchTail,],
            "{tag}"
        );
    }
    // S2：0x50068 → 清忙位体真跑（无忙门）。
    let mut p = d2_portrait();
    p.busy = 0x1234;
    let mut old = d2_wrapper(0x7abc, 1);
    let env = d2_env();
    let mut out = Vec::new();
    bs::dispatch_event(
        &mut p,
        Some(&mut old),
        &d2_evt(bs::EVT_LOAD_DONE),
        &env,
        &mut out,
    );
    assert_eq!(p.busy, 0, "S2a [+0x260] 归零（写站 0x6f3924a9）");
    assert_eq!(
        cancel_offsets(&out),
        vec![bs::QUEUE_OFF_200, bs::QUEUE_OFF_21C, bs::QUEUE_OFF_1E4,],
        "S2b 取消三队列序"
    );
    assert_eq!(p.mgr, 0, "S2c [+0x258]=0");
    assert!(
        out.contains(&BusyOp::Unref { destroyed: true }),
        "S2c 引用归零析构"
    );
    assert_eq!(p.object, 0, "S2c [+0x238]=0");
    let hides: Vec<u32> = out
        .iter()
        .filter_map(|o| match o {
            BusyOp::Hide(f) => Some(*f),
            _ => None,
        })
        .collect();
    assert_eq!(hides, vec![0x5151_2000, 0x5151_2100], "S2d 隐双条");
    assert_eq!(
        out.iter()
            .filter(|o| matches!(o, BusyOp::UiNotify { .. }))
            .count(),
        1,
        "S2e 尾调恰一"
    );
    assert_eq!(
        out.iter()
            .filter(|o| matches!(o, BusyOp::DispatchTail))
            .count(),
        1,
        "S5 尾调恰一次"
    );
    // S3：0x50069 → 仅取消 [+0x21c]＋FUN_6f3afc70(p2, 忙位 wrapper, 0)。
    let l3b = pass_line(emu(), "S3b 0x50069");
    let busy_wrapper = hex_after(l3b, "忙位 wrapper ");
    assert_eq!(busy_wrapper, 0x5aa5, "S3b 实参锚");
    let mut p = d2_portrait();
    p.busy = 0x5aa5;
    let mut out = Vec::new();
    bs::dispatch_event(
        &mut p,
        None,
        &d2_evt(bs::EVT_ANIM_REPLAY),
        &d2_env(),
        &mut out,
    );
    assert_eq!(
        cancel_offsets(&out),
        vec![bs::QUEUE_OFF_21C],
        "S3a 仅取消 +0x21c"
    );
    assert_eq!(p.pending_21c, 0, "S3a 槽清零");
    assert!(
        out.contains(&BusyOp::ApplyAnim {
            wrapper: 0x5aa5,
            flag: 0,
        }),
        "S3b 忙位 wrapper 重放"
    );
    // S4：未知码 0x50064 ⇒ 直落尾调。
    let l4 = pass_line(emu(), "S4 未知码");
    assert_eq!(quoted_list(l4, "实测 "), vec!["tail"], "S4");
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::dispatch_event(&mut p, None, &d2_evt(0x50_0064), &d2_env(), &mut out);
    assert_eq!(busy_kinds(&out), vec!["tail"], "S4");
}

// ───────────────────────── §6 编排与触发壳 ─────────────────────────

/// 行内 `key` 之后的 `[a, b, …]` 数值清单（浮点 token 截断承载）。
fn int_seq(line: &str, key: &str) -> Vec<i64> {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let rest = &line[at..];
    let start = rest.find('[').unwrap() + 1;
    let end = rest[start..].find(']').unwrap() + start;
    rest[start..end]
        .replace("('post', ", "")
        .replace("'", "")
        .replace(')', "")
        .split(", ")
        .map(|t| t.trim().parse::<f64>().unwrap() as i64)
        .collect()
}

#[test]
fn d2_orchestration_o1_o8() {
    let env = d2_env();
    // O1 编排序（替身 kinds）。
    let l1 = pass_line(emu(), "O1 编排序");
    let want = quoted_list(l1, "实测 ");
    let mut p = d2_portrait();
    let mut old = d2_wrapper(0x7abc, 2);
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, Some(&mut old), 0x5aa5, 7, 1.0, 2.0, &env, &mut out);
    assert_eq!(busy_kinds(&out), want, "O1 编排序");
    // O2 忙位写站生效。
    assert_eq!(p.busy, 0x5aa5, "O2 [esi+0x260]=wrapper（0x6f3afd4d）");
    // O3 无条件投 0x50068→[+0x200]（f=[ebp+0x10]=1.0；O3 自有布景 f2=0 ⇒ 单投递）。
    let l3 = pass_line(emu(), "O3 无条件投");
    let t3 = int_seq(l3, "实测 ");
    let mut p3 = d2_portrait();
    let mut out3 = Vec::new();
    bs::load_orchestration(&mut p3, None, 0x5aa5, 0, 1.0, 0.0, &env, &mut out3);
    assert_eq!(
        out3.iter().find_map(|o| match o {
            BusyOp::Post {
                slot_off,
                f,
                code,
                payload,
            } => Some((*slot_off, *f, *code, *payload)),
            _ => None,
        }),
        Some((bs::QUEUE_OFF_200, t3[1] as f32, t3[2] as u32, t3[3] as u32)),
        "O3（slot={:x} code={:x} payload={:x}）",
        t3[0] - t3[3],
        t3[2],
        t3[3]
    );
    assert_eq!(t3[3] as u32, env.portrait_id, "O3 载荷=肖像");
    // O4 动画应用 flag=[ebp+0x14]>0。
    let l4 = pass_line(emu(), "O4 FUN_6f3afc70");
    let flag = int_after(l4, "flag=[ebp+0x14]>0=") as u32;
    assert_eq!(
        out.iter().find_map(|o| match o {
            BusyOp::ApplyAnim { flag, .. } => Some(*flag),
            _ => None,
        }),
        Some(flag),
        "O4 flag"
    );
    // O5 装载链 (ecx=肖像, 路径, arg2)。
    assert!(
        out.contains(&BusyOp::LoadChain {
            path: env.path,
            arg2: 7,
        }),
        "O5"
    );
    // O6 条件投 0x50069→[+0x21c]（f1=2.0>f2=1.0；O6 自有布景）。
    let l6 = pass_line(emu(), "O6 [ebp+0x10]>[ebp+0x14]");
    let t6 = int_seq(l6, "实测 ");
    let mut p6 = d2_portrait();
    let mut out6 = Vec::new();
    bs::load_orchestration(&mut p6, None, 0x5aa5, 0, 2.0, 1.0, &env, &mut out6);
    let posts: Vec<(usize, f32, u32, u32)> = out6
        .iter()
        .filter_map(|o| match o {
            BusyOp::Post {
                slot_off,
                f,
                code,
                payload,
            } => Some((*slot_off, *f, *code, *payload)),
            _ => None,
        })
        .collect();
    assert_eq!(posts.len(), 2, "O6 两投递");
    assert_eq!(
        posts[1],
        (bs::QUEUE_OFF_21C, t6[6] as f32, t6[7] as u32, t6[8] as u32),
        "O6 第二投递（slot={:x} code={:x}）",
        t6[5] - t6[8],
        t6[7]
    );
    // O7a/b/c：等值/NaN/无序 ⇒ 不投 0x50069。
    for tag in ["O7a", "O7b", "O7c"] {
        assert!(emu().contains(tag), "{tag}");
    }
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, None, 0x5aa5, 0, 1.0, 0.0, &env, &mut out);
    assert_eq!(posts_count(&out), 1, "O7a [ebp+0x14]==0.0 不投");
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, None, 0x5aa5, 0, 1.0, f32::NAN, &env, &mut out);
    assert_eq!(posts_count(&out), 1, "O7b NaN 不投");
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, None, 0x5aa5, 0, 2.0, 2.0, &env, &mut out);
    assert_eq!(posts_count(&out), 1, "O7c 等值 jbe 不投");
    // O8 flag seta：0.0 ⇒ 0（NaN 亦 0）。
    let l8 = pass_line(emu(), "O8 flag=[ebp+0x14]>0");
    assert_eq!(int_after(l8, "（实测 flag="), 0, "O8");
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, None, 0x5aa5, 0, 1.0, 0.0, &env, &mut out);
    assert!(
        out.contains(&BusyOp::ApplyAnim {
            wrapper: 0x5aa5,
            flag: 0,
        }),
        "O8 seta=0"
    );
    // 模型帧非 0 ⇒ 两体 op 面。
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, None, 0x5aa5, 0, 1.0, 2.0, &env, &mut out);
    assert!(
        out.contains(&BusyOp::ModelFrameSetup),
        "模型帧非 0 支（FUN_6f32ff90/6f186fc0）"
    );
}

fn posts_count(ops: &[BusyOp]) -> usize {
    ops.iter()
        .filter(|o| matches!(o, BusyOp::Post { .. }))
        .count()
}

#[test]
fn d2_trigger_shell_o9_o11() {
    let env = d2_env();
    // O9：[CGameUI+0x180]∈{1,3} ⇒ 分支装载 FUN_6f3b3370（不触发编排、无尾段）。
    let l9 = pass_line(emu(), "O9 [CGameUI+0x180]");
    assert!(l9.contains("('leaf7'") && l9.contains("orch=[]"), "O9");
    for mode in [1u32, 3] {
        let ui = GameUiView {
            mode,
            pref_cached: None,
        };
        let mut p = d2_portrait();
        let mut out = Vec::new();
        bs::load_trigger(&mut p, None, &ui, 0x5aa5, 0, 1.0, 2.0, &env, &mut out);
        assert_eq!(busy_kinds(&out), vec!["leaf7"], "O9 mode={mode}");
        assert_eq!(p.busy, 0, "O9 编排不触发");
    }
    // O10：正常路（偏好已缓存）＝编排＋壳尾段恰一次（O10b）。
    let l10 = pass_line(emu(), "O10 正常路");
    assert!(l10.contains("('orch', "), "O10 编排桩一");
    let ui = GameUiView {
        mode: 0,
        pref_cached: Some(0x55),
    };
    let mut p = d2_portrait();
    let mut old = d2_wrapper(0x7abc, 2);
    let mut out = Vec::new();
    bs::load_trigger(
        &mut p,
        Some(&mut old),
        &ui,
        0x5aa5,
        0,
        1.0,
        2.0,
        &env,
        &mut out,
    );
    let kinds = busy_kinds(&out);
    assert_eq!(
        &kinds[..kinds.len() - 1],
        &[
            "cancel",
            "store_model",
            "path",
            "loadchain",
            "apply",
            "model_frame",
            "post"
        ][..],
        "O10 编排序"
    );
    assert_eq!(kinds.last(), Some(&"op6"), "O10 壳尾段");
    assert_eq!(p.busy, 0x5aa5, "O10 编排触发");
    assert!(emu().contains("O10b 壳尾段 FUN_6f357690 恰一次"), "O10b");
    // O11：wrapper=0 ⇒ 编排不调、尾段照跑、偏好惰读（pref_get/pref_set）。
    let l11 = pass_line(emu(), "O11 wrapper=0");
    let want = quoted_list(l11, "实测 ");
    let ui = GameUiView {
        mode: 0,
        pref_cached: None,
    };
    let mut p = d2_portrait();
    let mut out = Vec::new();
    bs::load_trigger(&mut p, None, &ui, 0, 0, 1.0, 2.0, &env, &mut out);
    assert_eq!(busy_kinds(&out), want, "O11");
    assert_eq!(p.busy, 0, "O11 编排不调");
}

// ───────────────────────── D2 static 行钉 ─────────────────────────

#[test]
fn d2_static_pins() {
    let s = |needle: &str| static_line(stat(), needle);
    // 写站/清零站（肖像族域恰两站＋指令文本＋字节）。
    let wr = s("0x6f3afd4d ");
    assert_eq!(hex_after(wr, "PASS "), bs::BUSY_WRITE_STATION);
    assert!(wr.contains("[esi + 0x260], edi"), "写站指令形");
    let zr = s("0x6f3924a9 ");
    assert_eq!(hex_after(zr, "PASS "), bs::BUSY_ZERO_STATION);
    assert!(zr.contains("[esi + 0x260], 0"), "清零站指令形");
    assert!(
        stat().contains("c7 86 60 02 00 00 00 00 00 00"),
        "清零站字节"
    );
    assert!(
        stat().contains("写站恰两站＝{0x6f3afd4d 写 wrapper, 0x6f3924a9 写 0}"),
        "§3 肖像族域恰两站"
    );
    assert!(
        stat().contains("89 形恰 23＋C7 形恰 26＝49 站"),
        "指令级普查计数"
    );
    // 事件臂跳转表（§5 五臂）。
    let jt = s("跳转表＝");
    for code in [
        bs::EVT_LEAF2,
        bs::EVT_LEAF0_A,
        bs::EVT_LEAF0_B,
        bs::EVT_LOAD_DONE,
        bs::EVT_ANIM_REPLAY,
    ] {
        assert!(jt.contains(&format!("0x{code:05x}")), "臂 {code:05x}");
    }
    assert!(jt.contains("FUN_6f3b5ca0"), "0x50065 叶");
    assert!(jt.contains("FUN_6f3b5e50"), "0x50066/67 叶");
    assert!(jt.contains("FUN_6f3924a0"), "0x50068 清忙位");
    assert_eq!(hex_after(s("0x6f3a0541 "), "call "), bs::CLEAR_BUSY_VA);
    assert!(s("0x6f3a0541 ").contains("无忙门"), "0x50068 无忙门");
    assert_eq!(hex_after(s("0x6f3a056a "), "call "), bs::APPLY_ANIM_VA);
    assert_eq!(
        int_after(s("0x6f3a0562 "), "push dword ptr [esi + "),
        pt::BUSY_OFF as i64,
        "0x50069 实参＝忙位域"
    );
    assert_eq!(
        int_after(s("0x6f3a0555 "), "lea ecx, [esi + "),
        bs::QUEUE_OFF_21C as i64,
        "0x50069 取消槽"
    );
    // 编排尾段两投递站＋条件门三站。
    assert_eq!(hex_after(s("0x6f3afd92 "), "call "), bs::EVENT_POST_VA);
    assert_eq!(hex_after(s("0x6f3afdc6 "), "call "), bs::EVENT_POST_VA);
    assert!(s("0x6f3afda3 ").contains("test ah, 0x44"), "有序等值门①");
    assert!(s("0x6f3afda6 ").contains("jnp"), "有序等值门②");
    assert!(s("0x6f3afdb0 ").contains("jbe"), "比较门");
    // 清忙位体链（取消×2＋清肖像＋尾调）。
    assert_eq!(hex_after(s("0x6f3924b3 "), "call "), bs::EVENT_CANCEL_VA);
    assert_eq!(hex_after(s("0x6f3924be "), "call "), bs::EVENT_CANCEL_VA);
    assert_eq!(hex_after(s("0x6f3924c5 "), "call "), pt::CLEAR_VA);
    assert_eq!(hex_after(s("0x6f3924d8 "), "call "), bs::UI_NOTIFY_VA);
    // 归属互证（§3）。
    assert!(
        stat().contains("装载编排 FUN_6f3afd10：E8 调用站恰 1"),
        "写站宿主恰 1"
    );
    assert!(
        stat().contains("清忙位体 FUN_6f3924a0：E8 调用站恰 1"),
        "清零站宿主恰 1"
    );
    assert!(
        stat().contains("事件分派体 FUN_6f3a0420：全镜像 dword 引用恰 1＝0x6f992308"),
        "vt+0xc 恰 1"
    );
    assert_eq!(bs::DISPATCH_JUMP_TABLE, 0x6f3a_0580);
    assert_eq!(bs::DISPATCH_VA, 0x6f3a_0420);
}

// ───────────────────────── D2 接线与生命周期 ─────────────────────────

#[test]
fn d2_setunit_busy_lifecycle_wiring() {
    // 生命周期：编排写站置忙 → SetUnit 忙门不动 → 0x50068 分派清零 → SetUnit
    // 全流（RefreshBars 站落 D1 刷新核，生命／法力条状态迁移）。
    let env = d2_env();
    let mut p = d2_portrait();
    let mut old = d2_wrapper(0x7abc, 1);
    let mut wrap = d2_wrapper(0x5aa5, 3);
    let mut out = Vec::new();
    bs::load_orchestration(&mut p, Some(&mut old), 0x5aa5, 0, 1.0, 2.0, &env, &mut out);
    assert_eq!(p.busy, 0x5aa5, "编排写站置忙");
    assert_eq!(old.refs, 0, "清肖像旧 wrapper 归零");
    // SetUnit 忙门：装载未完成 ⇒ 调用序空、字段不动；出口引用仍 −1。
    let sui = SetUnitEnv {
        variant_key: None,
        path: env.path,
        model_frame: 0,
        stored_model_frame: 0,
        color_object: 0,
        alive: true,
        max_mana: 100.0,
        bars: bars::BarInputs {
            env: BarEnv::default(),
            life: 200.0,
            max_life: 200.0,
            mana_cur: 50.0,
        },
    };
    let unit = Some(UnitView {
        tag: pt::UNIT_TAG,
        flags_20: 0,
    });
    let mut ops = Vec::new();
    let mut bars_out = Vec::new();
    pt::set_unit(
        &mut p,
        Some(&mut wrap),
        unit,
        &sui,
        0,
        &mut ops,
        &mut bars_out,
    );
    assert!(ops.is_empty(), "SetUnit 忙门不动");
    assert_eq!(wrap.refs, 2, "出口引用 −1");
    assert_eq!(
        (p.object, p.type_key),
        (0, 0x1234),
        "字段不动（编排清肖像后 [+0x238]=0）"
    );
    // 0x50068 分派 → 清零（清忙位体真跑）。
    let mut out = Vec::new();
    bs::dispatch_event(
        &mut p,
        Some(&mut wrap),
        &d2_evt(bs::EVT_LOAD_DONE),
        &env,
        &mut out,
    );
    assert_eq!(p.busy, 0, "完成清零");
    // SetUnit 全流：RefreshBars 站执行 D1 刷新核（V2 形替身序列）。
    let mut ops = Vec::new();
    let mut bars_out = Vec::new();
    pt::set_unit(
        &mut p,
        Some(&mut wrap),
        unit,
        &sui,
        0,
        &mut ops,
        &mut bars_out,
    );
    assert!(ops.contains(&SetUnitOp::RefreshBars), "刷新站在列");
    assert_eq!(
        bar_kinds(&bars_out),
        vec![
            "save6",
            "set6",
            "aggregate",
            "text",
            "colour",
            "mana_max",
            "mana_cur",
            "mana_max",
            "text",
            "set6",
        ],
        "D1 刷新核随站执行（V2 形）"
    );
    assert_eq!(bar_texts(&bars_out), vec!["200 / 200", "50 / 100"]);
    assert_eq!(p.hp_cache, (200, 200), "生命条缓存迁移");
    assert_eq!(p.mp_cache, (50, 100), "法力条缓存迁移");
    assert_eq!(
        bar_colour(&bars_out),
        Some((BarId::Hp, 0xff00_ff00)),
        "HP 色站（frac=1.0）"
    );
}
