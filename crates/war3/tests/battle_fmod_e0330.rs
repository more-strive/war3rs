//! E-0330 增补三消费验收（FMOD-W，2026-12-04 纯消费写码窗）：`FUN_6f053df0` 软 fmod 核
//! 位级转录＋CAgentTimer 分段/到期契约——AI 线程定时器（U-AIC1）与物品补货计时
//! （E-0309 I24）两处消费点。
//!
//! 证据锚（预期值一律**机械解析摘要**；输入按探针 `probe_e0330_fmod.py` 的向量构造
//! 规则由标签解码，不手抄位型）：
//! - `evidence/summaries/e0330-fmod-vectors.txt`：Sec V 72 条 fmod 位级向量（真字节＝
//!   位级模型 100%）、Sec T `T1–T4`（CAgentTimer 四钉）；内容 sha256 钉在 `e0330.md`
//!   增补三 §0。
//! - `evidence/summaries/e0309-item2-emu.txt`：`Q5-TMR` 五行（E-0309 增补五事实五）。
//!
//! 跨探针钉（只核不改，E-0330 增补三 §5）：E-0250 事实AV `motion_cluster::
//! normalize_facing` 与 E-0328 `misc_ui_flow::world_aux::blight_cell_of` 在各自采样
//! 向量上与软 fmod 核对。
//!
//! 合同域外（不测、不作宣称）：NaN/Inf 输入（E-0330 增补三 §6 未决①）。

mod common;

use std::path::Path;

use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::ai::timer::{ThreadTimers, TimerExpiry};
use war3::world_runtime::item::restock_timer::{
    split_chunks, AgentTimer, TIMER_FLAG_ALT_CLOCK, TIMER_FLAG_MULTI_CHUNK, TIMER_FLAG_PERIODIC,
};
use war3::world_runtime::misc_ui_flow::world_aux::blight_cell_of;
use war3::world_runtime::motion_angle::fixed_trunc;
use war3::world_runtime::motion_cluster::normalize_facing;
use war3::world_runtime::softfloat::{soft_f32_to_i32, soft_fmod};

const FMOD_SUMMARY: &str = "evidence/summaries/e0330-fmod-vectors.txt";
const E0309_SUMMARY: &str = "evidence/summaries/e0309-item2-emu.txt";
/// `docs/evidence/e0330.md` 增补三 §0 所载摘要**内容** sha256（不含末行「输出 sha256」）。
const FMOD_SUMMARY_CONTENT_SHA256: &str =
    "5411873074bffe34a2a1ed0645fa2b014a0368e83cb9c04e06a0231739ad90fa";

// ===== 摘要机械解析（零手抄：位型、条数、计数全部读自摘要文本） =====

fn read_repo_lf(rel: &str) -> String {
    let raw = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel),
    )
    .unwrap_or_else(|e| panic!("read {rel}: {e}"));
    raw.replace("\r\n", "\n")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `s` 起首的十进制数（可带 `-`/小数点），到首个非数字字符止。
fn leading_number(s: &str) -> &str {
    let s = s.trim_start();
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(s.len());
    &s[..end]
}

/// `s` 起首的十进制数字串（无符号整数）。
fn leading_digits(s: &str) -> &str {
    let s = s.trim_start();
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    &s[..end]
}

/// `needle` 之后的十六进制数字串（到首个非十六进制字符止）。
fn hex_after<'a>(line: &'a str, needle: &str) -> Option<&'a str> {
    let rest = line.split_once(needle)?.1;
    let end = rest
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

fn parse_hex32(s: &str, what: &str) -> u32 {
    assert_eq!(s.len(), 8, "{what}：期望 8 位十六进制位型，实得 {s:?}");
    u32::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}：{s:?} {e}"))
}

/// 探针 `f2u`：十进制字面量取 double 最近值再转 f32。
fn f32_of_decimal(s: &str) -> f32 {
    s.parse::<f64>()
        .unwrap_or_else(|e| panic!("操作数 {s:?}: {e}")) as f32
}

/// 迭代器下一项的起首十进制数 → f32。
fn next_f32<'a>(it: &mut dyn Iterator<Item = &'a str>) -> f32 {
    f32_of_decimal(leading_number(it.next().expect("还有一项")))
}

/// 一条 fmod 向量（Sec V 行：`<tag> <标签> = 0x<位型> (<值>)  ieee=…`）。
#[derive(Debug)]
struct FmodVec {
    tag: String,
    label: String,
    expected: u32,
}

fn parse_fmod_vecs(text: &str) -> Vec<FmodVec> {
    let mut out = Vec::new();
    let mut in_v = false;
    for line in text.lines() {
        if line.starts_with("================ Sec V ") {
            in_v = true;
            continue;
        }
        if line.starts_with("================ Sec D ") {
            break;
        }
        if !in_v {
            continue;
        }
        let t = line.trim_start();
        if !t.starts_with('V') {
            continue;
        }
        let Some((left, right)) = t.split_once(" = 0x") else {
            continue;
        };
        let mut fields = left.split_whitespace();
        let tag = fields.next().unwrap().to_string();
        let label = fields.last().unwrap().to_string();
        let expected = parse_hex32(hex_after(right, "").unwrap(), &format!("{tag} {label}"));
        out.push(FmodVec {
            tag,
            label,
            expected,
        });
    }
    out
}

/// 摘要钉住的常量位型。
struct Consts {
    /// V0 行 `120.0f=0x…`（`[0x6fbb8324]`）。
    y120_bits: u32,
    /// V0 行 `2π=0x…`（探针台预写 `[0x6fb5945c]`）。
    two_pi_bits: u32,
    /// T3 行 `步长=max(0,0.0001f)=0x…`（`[0x6fb59394]` 下界）。
    min_bits: u32,
}

fn parse_consts(text: &str) -> Consts {
    let v0 = text
        .lines()
        .find(|l| l.trim_start().starts_with("V0 常量"))
        .expect("V0 常量行");
    let t3 = text
        .lines()
        .find(|l| l.trim_start().starts_with("T3 "))
        .expect("T3 行");
    Consts {
        y120_bits: parse_hex32(hex_after(v0, "120.0f=0x").unwrap(), "120.0f"),
        two_pi_bits: parse_hex32(hex_after(v0, "2π=0x").unwrap(), "2π"),
        min_bits: parse_hex32(hex_after(t3, ")=0x").unwrap(), "0.0001f 下界"),
    }
}

/// 向量标签的一个操作数 → f32 位型（逐条对应探针 `run_vectors` 的构造）。
fn decode_operand(tok: &str, k: &Consts) -> u32 {
    // 探针对 `0.0001` 直接写引擎常量位型（非 f32(0.0001)）。
    if tok == "0.0001" {
        return k.min_bits;
    }
    if tok == "2pi" {
        return k.two_pi_bits;
    }
    // `<k>*120`：`f2u(120.0 * k)`。
    if let Some((kk, "120")) = tok.split_once('*') {
        return ((120.0f64 * kk.parse::<f64>().unwrap()) as f32).to_bits();
    }
    // `<十进制>±<n>ulp`：同指数域内相邻位型（探针 `u_adj`）。
    for (sep, sign) in [("+", 1i64), ("-", -1i64)] {
        if let Some((base, adj)) = tok.split_once(sep) {
            if let Some(n) = adj.strip_suffix("ulp") {
                let bits = i64::from(f32_of_decimal(base).to_bits());
                return (bits + sign * n.parse::<i64>().unwrap()) as u32;
            }
        }
    }
    f32_of_decimal(tok).to_bits()
}

/// 一条 CAgentTimer 钉（Sec T 行 `T1–T4`）。
#[derive(Debug)]
struct TimerPin {
    id: String,
    dur: f32,
    chunks_total: u16,
    chunks_rem: u16,
    tail_bits: u32,
    /// `首段=120.0s`（T1／T4）。
    first_step_bits: Option<u32>,
    /// `步长=…=0x…`（T2 排余段步长；T3 无分块入队步长）。
    pinned_step_bits: Option<u32>,
    /// `dl=130.0`（T1）。
    dl: Option<f32>,
}

impl TimerPin {
    /// StartCore 首次入队步长位型：`chunks >= 1` → `max(120.0f,1e-4f)`，否则取钉值。
    fn initial_step_bits(&self, k: &Consts) -> u32 {
        self.first_step_bits
            .or(if self.chunks_total >= 1 {
                Some(k.y120_bits)
            } else {
                self.pinned_step_bits
            })
            .expect("首次入队步长")
    }

    /// rem 归零后的排余段步长位型：钉值优先，否则按 §4.4 `max(tail, 1e-4f)`。
    fn remainder_step_bits(&self, k: &Consts) -> u32 {
        self.pinned_step_bits
            .unwrap_or_else(|| self.remainder_step_by_contract(k))
    }

    fn remainder_step_by_contract(&self, k: &Consts) -> u32 {
        if f32::from_bits(self.tail_bits) >= f32::from_bits(k.min_bits) {
            self.tail_bits
        } else {
            k.min_bits
        }
    }
}

fn parse_timer_pins(text: &str) -> Vec<TimerPin> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        let Some(id) = ["T1 ", "T2 ", "T3 ", "T4 "]
            .iter()
            .find(|p| t.starts_with(**p))
        else {
            continue;
        };
        let dur = f32_of_decimal(
            line.split_once("ScheduleTimer(")
                .unwrap()
                .1
                .split_once("s)")
                .unwrap()
                .0,
        );
        let (chunks_total, chunks_rem) = match line.split_once("chunks=") {
            Some((_, rest)) => {
                let total: u16 = leading_digits(rest).parse().unwrap();
                let rem = match rest[leading_digits(rest).len()..].strip_prefix('/') {
                    Some(r) => leading_digits(r).parse().unwrap(),
                    None => total,
                };
                (total, rem)
            }
            // T4：`word 0xFFFF`——总/余块同为截断后的字。
            None => {
                let w = parse_hex32(
                    &format!("{:0>8}", hex_after(line, "word 0x").unwrap()),
                    "T4 word",
                ) as u16;
                (w, w)
            }
        };
        let tail_rest = line.split_once("tail=").unwrap().1;
        let tail_bits = match tail_rest.starts_with("0x") {
            true => parse_hex32(hex_after(tail_rest, "0x").unwrap(), "tail"),
            false => f32_of_decimal(leading_number(tail_rest)).to_bits(),
        };
        let first_step_bits = line
            .split_once("首段=")
            .map(|(_, r)| f32_of_decimal(leading_number(r)).to_bits());
        let pinned_step_bits = line
            .split_once("步长=")
            .map(|(_, r)| parse_hex32(hex_after(r, ")=0x").unwrap(), "步长"));
        let dl = line
            .split_once("dl=")
            .map(|(_, r)| f32_of_decimal(leading_number(r)));
        out.push(TimerPin {
            id: id.trim().to_string(),
            dur,
            chunks_total,
            chunks_rem,
            tail_bits,
            first_step_bits,
            pinned_step_bits,
            dl,
        });
    }
    out
}

// ===== 1. 摘要锚 =====

#[test]
fn fmod_summary_content_sha256_is_pinned() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let (body, tail) = text.rsplit_once("输出 sha256 ").expect("末行＝输出 sha256");
    let declared = tail.trim();
    // 探针：`body = "\n".join(OUT) + "\n"`，文件＝body＋「输出 sha256」末行。
    assert_eq!(
        hex(&common::sha256(body.as_bytes())),
        declared,
        "摘要内容 sha256 与摘要自述不符"
    );
    assert_eq!(
        declared, FMOD_SUMMARY_CONTENT_SHA256,
        "与 e0330.md 增补三 §0 所载内容 sha256 不符"
    );
}

// ===== 2. 软 fmod 核（FUN_6f053df0）：Sec V 全谱 =====

/// 解码一条向量标签为 `(x, y)`。
fn operands_of(v: &FmodVec, k: &Consts) -> (f32, f32) {
    let (xs, ys) = v.label.rsplit_once('/').expect("标签形如 x/y");
    (
        f32::from_bits(decode_operand(xs, k)),
        f32::from_bits(decode_operand(ys, k)),
    )
}

#[test]
fn soft_fmod_matches_true_bytes_on_full_spectrum() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    let vecs = parse_fmod_vecs(&text);
    let spectrum = text
        .lines()
        .find(|l| l.trim_start().starts_with("V 全谱 "))
        .expect("V 全谱计数行");
    let declared_n: usize = leading_digits(spectrum.trim_start().strip_prefix("V 全谱 ").unwrap())
        .parse()
        .unwrap();
    let declared_ieee: usize = leading_digits(spectrum.split_once("与 IEEE 位型不符 ").unwrap().1)
        .parse()
        .unwrap();
    assert_eq!(vecs.len(), declared_n, "向量条数＝摘要自述");

    let mut ieee_diff = 0usize;
    for v in &vecs {
        let (x, y) = operands_of(v, &k);
        let got = soft_fmod(x, y);
        assert_eq!(got.to_bits(), v.expected, "{} {}", v.tag, v.label);
        let ay = f32::from_bits(y.to_bits() & 0x7fff_ffff);
        if ay > 0.0 {
            assert!(got.abs() < ay, "|out|<|y|：{}", v.label);
        }
        if x != 0.0 && got != 0.0 {
            assert_eq!(
                got.is_sign_negative(),
                x.is_sign_negative(),
                "符号=x：{}",
                v.label
            );
        }
        // 与 IEEE fmod 位型比较（探针以 double fmod 后转 f32；余数本就可表示，位型相同）。
        let differs = if y == 0.0 {
            !matches!(got.to_bits(), 0 | 0x8000_0000)
        } else {
            got.to_bits() != (x % y).to_bits()
        };
        ieee_diff += usize::from(differs);
    }
    assert_eq!(
        ieee_diff, declared_ieee,
        "与 IEEE 位型不符条数＝摘要自述（独立核输入解码与摘要同源）"
    );
}

// ===== 3. CAgentTimer 分段/到期契约（E-0330 增补三 §4；Sec T T1–T4） =====

const SLOT: i32 = 7;
const THREAD: usize = 0;

/// OnExpire 到期链（§4.4–4.5）：`rem` 逐段递减不归零→重排 `120.0f`；归零→
/// `tail<0.0f` 直接 fire，`tail>=0.0f` 先排余段（步长＝`remainder_step_bits`）、
/// 再一次到期才 fire。
#[allow(clippy::too_many_arguments)]
fn walk_expiry_chain(
    core: &mut TickExecCore,
    timers: &mut ThreadTimers,
    seq: u32,
    chunks: u16,
    tail_bits: u32,
    chunk_bits: u32,
    remainder_step_bits: u32,
) {
    let mut at = 1u32;
    while at < u32::from(chunks) {
        match timers.on_expire(core, seq, 0.0) {
            Some(TimerExpiry::Rearm { segment }) => {
                assert_eq!(segment.to_bits(), chunk_bits, "第 {at} 次到期重排 120.0f")
            }
            other => panic!("第 {at} 次到期应重排 120s：{other:?}"),
        }
        assert_eq!(
            timers.plan(SLOT, THREAD).unwrap().remaining_chunks,
            u32::from(chunks) - at
        );
        at += 1;
    }
    if chunks >= 1 && f32::from_bits(tail_bits) >= 0.0 {
        match timers.on_expire(core, seq, 0.0) {
            Some(TimerExpiry::Rearm { segment }) => {
                assert_eq!(
                    segment.to_bits(),
                    remainder_step_bits,
                    "rem 归零→排余段步长"
                )
            }
            other => panic!("rem 归零应排余段：{other:?}"),
        }
        assert_eq!(timers.plan(SLOT, THREAD).unwrap().remaining_chunks, 0);
    }
    assert_eq!(
        timers.on_expire(core, seq, 0.0),
        Some(TimerExpiry::Fire),
        "末段到期才 fire"
    );
    assert_eq!(timers.fires, 1);
    assert_eq!(
        timers.on_expire(core, seq, 0.0),
        None,
        "一次性：fire 后不在册"
    );
}

#[test]
fn thread_timer_matches_t1_t4_pins() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    let pins = parse_timer_pins(&text);
    let ids: Vec<&str> = pins.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["T1", "T2", "T3", "T4"], "Sec T 四钉齐全");
    // 探针台族 1 时钟四钉同台：T1 行 `dl=130.0` − 首段 `120.0` 机械导出。
    let now =
        pins[0].dl.expect("T1 dl") - f32::from_bits(pins[0].first_step_bits.expect("T1 首段"));
    for p in &pins {
        let mut core = TickExecCore::new();
        let mut timers = ThreadTimers::new();
        let plan = timers.schedule(&mut core, SLOT, THREAD, now, p.dur);
        assert_eq!(
            plan.remaining_chunks,
            u32::from(p.chunks_total),
            "{} 总块",
            p.id
        );
        assert_eq!(plan.remainder.to_bits(), p.tail_bits, "{} tail", p.id);
        assert_eq!(
            plan.segment.to_bits(),
            p.initial_step_bits(&k),
            "{} 首次入队步长",
            p.id
        );
        if let Some(dl) = p.dl {
            assert_eq!(
                plan.due.to_bits(),
                dl.to_bits(),
                "{} deadline＝soft_add(now, step)",
                p.id
            );
        }
        assert_eq!(timers.plan(SLOT, THREAD), Some(&plan), "{} 挂单读面", p.id);
        walk_expiry_chain(
            &mut core,
            &mut timers,
            plan.seq,
            p.chunks_total,
            p.tail_bits,
            k.y120_bits,
            p.remainder_step_bits(&k),
        );
    }
}

/// §4 第 5 条：整倍数时长（tail=+0.0）整段走完后走排余臂排 `0.0001f` 微段，再一次到期才 fire。
#[test]
fn integer_multiples_take_min_micro_segment_before_fire() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    let micro = parse_timer_pins(&text)
        .into_iter()
        .find(|p| p.id == "T2")
        .and_then(|p| p.pinned_step_bits)
        .expect("T2 微段步长钉值");
    let mut n = 0usize;
    for v in parse_fmod_vecs(&text).into_iter().filter(|v| v.tag == "V3") {
        let (xs, _) = v.label.rsplit_once('/').unwrap();
        let (kk, "120") = xs.split_once('*').unwrap() else {
            panic!("V3 标签形如 k*120/120：{}", v.label);
        };
        // `k×120.0` 的整段数＝k（§4.1：`int(k·120) idiv 120`）。
        let chunks: u16 = kk.parse().unwrap();
        let mut core = TickExecCore::new();
        let mut timers = ThreadTimers::new();
        let plan = timers.schedule(
            &mut core,
            SLOT,
            THREAD,
            0.0,
            f32::from_bits(decode_operand(xs, &k)),
        );
        assert_eq!(
            plan.remaining_chunks,
            u32::from(chunks),
            "{} 整段数",
            v.label
        );
        assert_eq!(
            plan.remainder.to_bits(),
            v.expected,
            "{} tail=+0.0",
            v.label
        );
        walk_expiry_chain(
            &mut core,
            &mut timers,
            plan.seq,
            chunks,
            v.expected,
            k.y120_bits,
            micro,
        );
        n += 1;
    }
    assert!(n > 0, "V3 整倍数向量在档");
}

#[test]
fn agent_timer_arm_matches_t1_t4_pins() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    for p in parse_timer_pins(&text) {
        assert_eq!(
            split_chunks(p.dur),
            (p.chunks_total, f32::from_bits(p.tail_bits)),
            "{} split_chunks",
            p.id
        );
        let mut t = AgentTimer::new();
        t.arm(p.dur);
        assert_eq!(t.total_chunks_0x14, p.chunks_total, "{} [+0x14] 总块", p.id);
        assert_eq!(t.rem_chunks_0x16, p.chunks_rem, "{} [+0x16] 余块", p.id);
        assert_eq!(
            t.rem_tail_0x18.to_bits(),
            p.tail_bits,
            "{} [+0x18] tail",
            p.id
        );
        assert_eq!(
            t.queued_delay.to_bits(),
            p.initial_step_bits(&k),
            "{} 入队延迟",
            p.id
        );
        assert_eq!(
            t.flags_0x10 & TIMER_FLAG_MULTI_CHUNK != 0,
            p.chunks_total >= 1,
            "{} bit4＝chunks>=1（无符号）",
            p.id
        );
        assert_eq!(t.node_periodic, p.chunks_total >= 1, "{} 节点周期位", p.id);
    }
}

// ===== 4. 物品 I24：E-0309 增补五 Q5-TMR 真字节组 =====

#[test]
fn agent_timer_matches_e0309_q5_tmr_vectors() {
    let text = read_repo_lf(E0309_SUMMARY);
    let line = |name: &str| -> String {
        text.lines()
            .find(|l| l.contains(&format!("[PASS] {name}")))
            .unwrap_or_else(|| panic!("{name} 行不在摘要"))
            .to_string()
    };

    // UNARMED：`unarmed dur/rem == (0.0, 0.0)`。
    let l = line("Q5-TMR-UNARMED");
    let (d0, r0) = l
        .split_once("== (")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0
        .split_once(',')
        .unwrap();
    let (d0, r0) = (leading_number(d0), leading_number(r0.trim_start()));
    let t = AgentTimer::new();
    assert!(!t.armed);
    assert_eq!(
        (t.duration(), t.remaining(3.5)),
        (f32_of_decimal(d0), f32_of_decimal(r0))
    );

    // SHORT：`chunks=0 dur=10.0 rem=6.5`。
    let l = line("Q5-TMR-SHORT");
    let chunks: u16 = leading_digits(l.split_once("chunks=").unwrap().1)
        .parse()
        .unwrap();
    let dur = f32_of_decimal(leading_number(l.split_once("dur=").unwrap().1));
    let rem = f32_of_decimal(leading_number(l.split_once("rem=").unwrap().1));
    let mut t = AgentTimer::new();
    t.arm(dur);
    assert_eq!(t.total_chunks_0x14, chunks);
    assert_eq!(t.flags_0x10 & TIMER_FLAG_MULTI_CHUNK, 0, "无满块清 bit4");
    assert_eq!(t.duration(), dur);
    assert_eq!(t.remaining(rem), rem, "无满块 → expire−now");

    // TINY-CLAMP：`0.0s clamped to 0.0001`（探针记 `round(step, 5)`，同其 1e-6 容差）。
    let l = line("Q5-TMR-TINY-CLAMP");
    let tiny = f32_of_decimal(leading_number(l.split_once("TINY-CLAMP: ").unwrap().1));
    let clamped = f32_of_decimal(leading_number(l.split_once("clamped to ").unwrap().1));
    let mut t = AgentTimer::new();
    t.arm(tiny);
    assert!(
        (t.queued_delay - clamped).abs() < 1.0e-6,
        "{}s → {}",
        tiny,
        t.queued_delay
    );

    // LONG-250.5：`chunks=2 dur=250.5 rem2/1/0=230.5/110.50000762939453/100.0`。
    let l = line("Q5-TMR-LONG-250.5");
    let chunks: u16 = leading_digits(l.split_once("chunks=").unwrap().1)
        .parse()
        .unwrap();
    let dur = f32_of_decimal(leading_number(l.split_once("dur=").unwrap().1));
    let mut parts = l.split_once("rem2/1/0=").unwrap().1.split('/');
    let (r2, r1, r0) = (
        next_f32(&mut parts),
        next_f32(&mut parts),
        next_f32(&mut parts),
    );
    let mut t = AgentTimer::new();
    t.arm(dur);
    assert_eq!(t.total_chunks_0x14, chunks);
    assert_ne!(t.flags_0x10 & TIMER_FLAG_MULTI_CHUNK, 0, "满块置 bit4");
    assert!(t.node_periodic, "满块置节点周期位");
    assert_eq!(t.duration(), dur, "软加(软乘(n,120),tail)");
    // `expire − now` 由管理器给入；rem=0 时 remaining ≡ expire−now ⇒ 三读同参＝rem0。
    for (rem, want) in [(2u16, r2), (1, r1), (0, r0)] {
        t.rem_chunks_0x16 = rem;
        assert_eq!(t.remaining(r0), want, "rem_chunks={rem}");
    }
    // tail 与 E-0330 增补三 Sec V 核钉同源（§5「Q5-TMR-LONG-250.5 的 tail 即同源」）。
    let fmod = read_repo_lf(FMOD_SUMMARY);
    let v1 = parse_fmod_vecs(&fmod)
        .into_iter()
        .find(|v| v.label == "250.5/120")
        .expect("V1 核钉向量");
    assert_eq!(t.rem_tail_0x18.to_bits(), v1.expected);

    // CANCEL：`node_flag=0x10001, tmr_flag=0x10`——周期节点不置取消挂起，bit4 保留。
    let l = line("Q5-TMR-CANCEL");
    let node_flag = u32::from_str_radix(hex_after(&l, "node_flag=0x").unwrap(), 16).unwrap();
    let tmr_flag = u32::from_str_radix(hex_after(&l, "tmr_flag=0x").unwrap(), 16).unwrap();
    assert_eq!(
        node_flag & 1 == 1,
        t.node_periodic,
        "节点周期位（[node+0x12]&1）"
    );
    // 探针取消前把 flags 写作 bit1|bit2|bit4。
    t.flags_0x10 = TIMER_FLAG_MULTI_CHUNK | TIMER_FLAG_PERIODIC | TIMER_FLAG_ALT_CLOCK;
    t.cancel();
    assert!(!t.armed);
    assert_eq!(t.flags_0x10, tmr_flag, "清 bit1|bit2、保留 bit4");
}

// ===== 5. 跨探针钉（只核不改；E-0330 增补三 §5） =====

#[test]
fn motion_facing_reading_agrees_with_soft_fmod() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    let vecs = parse_fmod_vecs(&text);
    // Q4c 两位型（E-0250 事实AV 朝向面共用核）。
    let mut q4c = 0usize;
    for v in vecs.iter().filter(|v| v.label.ends_with("/2pi")) {
        let (x, two_pi) = operands_of(v, &k);
        assert_eq!(
            normalize_facing(x, two_pi).to_bits(),
            v.expected,
            "normalize_facing {}",
            v.label
        );
        q4c += 1;
    }
    assert_eq!(q4c, 2, "Q4c 两位型在档");
    // 全谱：运动域读法与软 fmod 核逐位相等。
    for v in &vecs {
        let (x, y) = operands_of(v, &k);
        assert_eq!(
            normalize_facing(x, y).to_bits(),
            soft_fmod(x, y).to_bits(),
            "{} {}",
            v.tag,
            v.label
        );
    }
}

#[test]
fn blight_cell_reading_decomposes_with_soft_fmod_on_e0328_samples() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    let mut n = 0usize;
    for v in parse_fmod_vecs(&text)
        .into_iter()
        .filter(|v| v.label.ends_with("/128"))
    {
        let (x, y) = operands_of(&v, &k);
        assert_eq!(soft_fmod(x, y).to_bits(), v.expected, "{}", v.label);
        let cell = blight_cell_of(x, 0.0).0;
        assert_eq!(
            cell as f32 * y + f32::from_bits(v.expected),
            x,
            "{}：格下标·128＋软 fmod 余量＝v",
            v.label
        );
        n += 1;
    }
    assert_eq!(n, 2, "E-0328 SetBlightPoint 两位型在档");
}

// ===== 6. f32→i32 截断转换（FUN_6f052f30；E-0330 增补三 §1＋E-0269 asm） =====

#[test]
fn soft_f32_to_i32_is_same_body_as_e0269_transcription_and_truncates() {
    let text = read_repo_lf(FMOD_SUMMARY);
    let k = parse_consts(&text);
    let mut inputs: Vec<f32> = parse_fmod_vecs(&text)
        .iter()
        .map(|v| operands_of(v, &k).0)
        .collect();
    inputs.extend(parse_timer_pins(&text).into_iter().map(|p| p.dur));
    // 有限正规数扫描（LCG；NaN/Inf 域外不测——§6 未决①）。
    let mut s = 0x60f3_df0u32;
    for _ in 0..8192 {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let exp = 1 + (s >> 24) % 254;
        inputs.push(f32::from_bits((s & 0x807f_ffff) | (exp << 23)));
    }
    for v in inputs {
        // 同源锁：与 E-0269 已落转录 `motion_angle::fixed_trunc`（同一 asm：job e0269b）逐位相等。
        assert_eq!(
            soft_f32_to_i32(v),
            fixed_trunc(v),
            "bits={:#010x}",
            v.to_bits()
        );
        // 截断语义：域内（|v|<2^31）与 Rust 向零截断转换相同。
        if v.abs() < 2_147_483_520.0 {
            assert_eq!(soft_f32_to_i32(v), v as i32, "bits={:#010x}", v.to_bits());
        }
    }
}
