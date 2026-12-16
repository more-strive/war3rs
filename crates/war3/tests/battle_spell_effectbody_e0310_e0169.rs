//! 技能效果体首批闭合面消费（E-0310 增补三 Q3＋E-0169 增补九/十＋E-0240 班B/C；
//! DOTA-SPECEFF-W 写码窗，2026-12-17；纯消费，零 REA job）。
//!
//! 权威面＝`docs/evidence/e0310.md` 增补三 Q3（表 `AHhb`/`AUdc` 行、17 代表簇槽钉）、
//! `docs/evidence/e0169.md` 增补九（R416 定谳①②·T1/T2/T3 全转录）与增补十（R417
//! 定谳③）、`docs/evidence/e0240.md` 班B/C（`0x6f685690` 九域·`0x6f6b19e0` 即时域）。
//!
//! 验收向量（摘要路径＋LF 归一 sha256 钉＝详情档登记值，装载即核）：
//! - `e0310-us1-us2-us4-emu.txt` 51/51（V32–V36）＝`e0310.md` 增补三登记；
//! - `e0310-us1-us2-us4-static.txt` 81/81（两表·17 代表簇槽钉）＝同上；
//! - `ability-host-names-ev.txt` 78/78（T1/T2/T3 全转录）＝`e0169.md` 增补九登记；
//! - `ability-tail-ev.txt` 70/70（三薄壳全转录·四CC键常量）＝`e0169.md` 增补十登记。
//!
//! 模型来源＝探针源 `evidence/parsers/probe_e0310_us1_us2_us4_emu.py`、
//! `probe_ability_host_names_ev.py`、`probe_ability_tail_ev.py`。**钉值机械引用／模型逐句
//! 转录**：每节先复读摘要钉值行（期望值与输入值均自摘要/探针源/转录文本解析，绝不取自
//! 本实现），再对产品做位型断言。E-0169 三体零执行向量：常量自 T1/T2/T3 转录字节机械
//! 解码（rel32 目标、imm8/imm32），场景期望自转录逐句手推（站点随注）。
//! E-0240 master 摘要在详情档无 sha256 登记，仅做原句在场核。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use war3::world_runtime::damage::damage_va::WIDGET_DAMAGE_DATA_CTOR;
use war3::world_runtime::spell::effect::aoe_scan::{
    aoe_scan, aoe_target_apply, record_slot_of, scan_flags, AoeScanInput, AoeScanStep,
    AoeTargetInput, AoeTargetStep, AOE_RECORD_LEN, BSS_ZERO_F, DAMAGE_FLAG_ALWAYS,
    DAMAGE_FLAG_DEFAULT, ENUM_A10, ENUM_A11, ENUM_A7, ENUM_CASE, FN_AOE_CALLBACK_SHELL,
    FN_AOE_SCAN, FN_AOE_TARGET_CALLBACK, FN_DAMAGE_DATA_CTOR, FN_ENUMERATE_REQUEST, FN_GET_AREA,
    FN_GET_DATA_A, FN_HOST_FALLBACK, FN_ORDER_ACCEPT_GATE, FN_SLOT167_FORWARD,
    FN_TAIL_CALL_FOR_HELP, FN_TAIL_MASK, FN_UNIT_GATE, SCAN_FLAG_ALWAYS, SCAN_FLAG_ARG3,
    SCAN_TARGS_MASK,
};
use war3::world_runtime::spell::effect::missile_hit::{
    missile_hit, MissileHitExit, MissileHitInput, MissileHitStep, BPSE_FOURCC, BPSE_SLOT214_OFF,
    BPSE_SLOT216_OFF, FIND_ABILITY_ARGS, FN_ADD_ABILITY, FN_ADD_ABILITY_STAGE1,
    FN_ADD_ABILITY_STAGE2, FN_BORROW_BPSE, FN_BPSE_KEY, FN_FIND_ABILITY, FN_HANDLE_RESOLVE,
    FN_INPLACE_CTOR, FN_MISSILE_HIT, FN_PRE_MAIN, FN_RESOLVE_PAIR_A, FN_SPELL_SHIELD_SCAN,
    FN_UNIT_GATE as MISSILE_UNIT_GATE, MISSILE_FINALIZE_SLOT_OFF, MISSILE_HIT_SLOT_OFF,
    MISSILE_THUNDER_BOLT_VT, SLOT69_FILTER, UNIT_FLAG_20_BIT3, UNIT_FLAG_DEAD,
};
use war3::world_runtime::spell::effect::{
    holy_bolt_apply, target_kind, target_kind_index, EffectOp, DEATH_COIL_TABLE,
    ETHEREAL_HEAL_BONUS_DEFAULT, FN_TARGET_KIND, HOLY_BOLT_DT_BITMASK, HOLY_BOLT_TABLE,
    REPRESENTATIVE_SPELLS, UNIT_CLASS_UNDEAD, VT_394_CAN_COMMIT_EFFECT,
};

const STATIC_SUMMARY: &str = "evidence/summaries/e0310-us1-us2-us4-static.txt";
const STATIC_SUMMARY_SHA256: &str =
    "70483d086f727c986f5c9a10790752c53bbe834f46206da2587d53a933a5977c";
const EMU_SUMMARY: &str = "evidence/summaries/e0310-us1-us2-us4-emu.txt";
const EMU_SUMMARY_SHA256: &str = "ea271473ff6559916daaeca00f1309cafc8e798f89c579828cb35c8b5fc51932";
const EMU_PROBE: &str = "evidence/parsers/probe_e0310_us1_us2_us4_emu.py";
const HOST_NAMES_SUMMARY: &str = "evidence/summaries/ability-host-names-ev.txt";
const HOST_NAMES_SUMMARY_SHA256: &str =
    "a514d1242c5e075e4840f7d278972abbe8b415657e41d164abf774d261575a2b";
const TAIL_SUMMARY: &str = "evidence/summaries/ability-tail-ev.txt";
const TAIL_SUMMARY_SHA256: &str =
    "2bda28876d0f9bdc4917b3d5c6a370cc4ca5316aba5f12b558980e1702399d7a";
const DAMAGE_MASTER_SUMMARY: &str = "evidence/summaries/parallel-ev-damage-20261116_master.txt";
const E0240_DOC: &str = "docs/evidence/e0240.md";
const E0340_DOC: &str = "docs/evidence/e0340.md";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_lf(rel: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

/// 装载并核 LF 归一 sha256 钉值（＝详情档登记值）。
fn load_pinned(rel: &str, pin: &str) -> String {
    let text = load_lf(rel);
    assert_eq!(
        sha_hex(&common::sha256(text.as_bytes())),
        pin,
        "{rel} sha256(LF) ≠ 登记值"
    );
    text
}

fn line_of<'a>(text: &'a str, needle: &str) -> &'a str {
    let mut hits = text.lines().filter(|l| l.contains(needle));
    let first = hits.next().unwrap_or_else(|| panic!("缺行：{needle}"));
    assert!(hits.next().is_none(), "行不唯一：{needle}");
    first
}

fn hex_u32(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap_or_else(|e| panic!("hex {s:?}: {e}"))
}

/// `marker` 之后首个十进制数（遇到非数字字符即止）。
fn f32_after(s: &str, marker: &str) -> f32 {
    let rest = s
        .split_once(marker)
        .unwrap_or_else(|| panic!("缺标记 {marker:?}"))
        .1;
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
        .collect();
    num.parse::<f32>()
        .unwrap_or_else(|e| panic!("f32 {num:?}: {e}"))
}

/// `marker` 之后的首个十六进制串（跳过可选 `0x` 前缀）。
fn hex_after(s: &str, marker: &str) -> u32 {
    let rest = s
        .split_once(marker)
        .unwrap_or_else(|| panic!("缺标记 {marker:?}"))
        .1;
    let rest = rest.strip_prefix("0x").unwrap_or(rest);
    let num: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    hex_u32(&num)
}

/// `marker`（含其尾 `[`）之后至 `]` 的整数表。
fn bracket_i32s(s: &str, marker: &str) -> Vec<i32> {
    let rest = s
        .split_once(marker)
        .unwrap_or_else(|| panic!("缺标记 {marker:?}"))
        .1;
    let inner = rest
        .split_once(']')
        .unwrap_or_else(|| panic!("缺 ]：{rest}"))
        .0;
    inner
        .split(',')
        .map(|t| t.trim().parse::<i32>().expect("整数表项"))
        .collect()
}

/// 转录行：地址／字节十六进制／助记文本。
struct Insn {
    addr: u32,
    bytes: String,
    text: String,
}

/// 自 `head` 起至 `next`（或文末）的转录行。
fn block(text: &str, head: &str, next: &str) -> Vec<Insn> {
    let start = text.find(head).unwrap_or_else(|| panic!("缺块头 {head:?}"));
    let rest = &text[start..];
    let end = rest.find(next).unwrap_or(rest.len());
    rest[..end]
        .lines()
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.len() >= 3 && t[0].starts_with("0x") && t[1].chars().all(|c| c.is_ascii_hexdigit())
            {
                Some(Insn {
                    addr: hex_u32(t[0]),
                    bytes: t[1].to_ascii_lowercase(),
                    text: t[2..].join(" "),
                })
            } else {
                None
            }
        })
        .collect()
}

fn at<'a>(b: &'a [Insn], addr: u32) -> &'a Insn {
    b.iter()
        .find(|i| i.addr == addr)
        .unwrap_or_else(|| panic!("转录缺站 {addr:#x}"))
}

fn le_u32(bytes: &str, from_byte: usize) -> u32 {
    let mut v = 0u32;
    for i in 0..4 {
        v |= hex_u32(&bytes[(from_byte + i) * 2..(from_byte + i) * 2 + 2]) << (8 * i);
    }
    v
}

/// `e8 rel32` 直调目标。
fn rel32(insn: &Insn) -> u32 {
    assert!(
        insn.bytes.starts_with("e8") && insn.bytes.len() == 10,
        "{:#x} 非 e8 rel32：{}",
        insn.addr,
        insn.text
    );
    insn.addr
        .wrapping_add(5)
        .wrapping_add(le_u32(&insn.bytes, 1))
}

/// 尾 4 字节立即数（`68`/`25`/`0d`/`a1`/`b8` 族）。
fn imm32(insn: &Insn) -> u32 {
    assert!(
        insn.bytes.len() > 8 && insn.bytes.len() % 2 == 0,
        "{:#x} 无 imm32：{}",
        insn.addr,
        insn.text
    );
    le_u32(&insn.bytes, insn.bytes.len() / 2 - 4)
}

/// 尾字节立即数符号扩展（`6a ib` push 与 `83 /r ib` and/or 两形）。
fn trailing_imm8(insn: &Insn) -> u32 {
    let last = &insn.bytes[insn.bytes.len() - 2..];
    (hex_u32(last) as u8 as i8 as i32) as u32
}

fn byte_len(b: &[Insn]) -> usize {
    b.iter().map(|i| i.bytes.len() / 2).sum()
}

// =====================================================================
// §1 V32/V33：目标类判定（执行级）
// =====================================================================

#[test]
fn target_kind_vectors_v32_v33_from_emu_summary() {
    let emu = load_pinned(EMU_SUMMARY, EMU_SUMMARY_SHA256);
    let statik = load_pinned(STATIC_SUMMARY, STATIC_SUMMARY_SHA256);
    let probe = load_lf(EMU_PROBE);
    assert_eq!(
        line_of(&emu, "TOTAL UC_EMU32 VECTORS"),
        "TOTAL UC_EMU32 VECTORS: 51/51 PASS"
    );

    // 真体与调用形：0x6f5c5210(ecx=表, edx=施法者, target)。
    assert_eq!(FN_TARGET_KIND, 0x6F5C_5210);
    assert!(
        probe.contains("m.call(0x6F5C5210, args=(target,), ecx=tbl_va, edx=caster)"),
        "探针源缺真体调用行"
    );
    // 三位合成序（探针枚举序）：enemy=i>>2、ally=i>>1、undead=i&1。
    assert!(
        probe.contains(
            "hb_got = [eval_target_kind(0x6FA17DA4, (i >> 2) & 1, (i >> 1) & 1, i & 1) for i in range(8)]"
        ),
        "探针源缺三位枚举行"
    );
    assert!(
        probe.contains("dc_got = [eval_target_kind(0x6FA17DC4, (i >> 2) & 1, (i >> 1) & 1, i & 1) for i in range(8)]")
    );
    for i in 0..8u32 {
        assert_eq!(
            target_kind_index(i & 4 != 0, i & 2 != 0, i & 1 != 0),
            i as usize
        );
    }
    // undead 位＝[target+0x248]=2（探针置位）＝E-0340 增补二词位表 undead 0x2。
    assert!(probe.contains("m.w32(target + 0x248, 2 if is_undead else 0)"));
    let e0340 = load_lf(E0340_DOC);
    assert!(
        line_of(&e0340, "giant 0x1/undead 0x2/").contains("/undead 0x2/"),
        "E-0340 增补二词位表 undead 位"
    );
    assert_eq!(UNIT_CLASS_UNDEAD, 0x2);

    // 期望＝emu 摘要 V32/V33 行（真字节 8 组合）＋静态摘要两表行，三方互核。
    let hb_line = line_of(&emu, "Q3.V32_HolyBolt_TargetKind_All8Combos");
    let dc_line = line_of(&emu, "Q3.V33_DeathCoil_TargetKind_All8Combos");
    let hb = bracket_i32s(hb_line, "hb=[");
    let dc = bracket_i32s(dc_line, "dc=[");
    assert_eq!(
        hb,
        bracket_i32s(
            line_of(&statik, "Q3.HolyBolt_TargetKindTable"),
            "0x6fa17da4=["
        ),
        "emu V32 与静态表不一致"
    );
    assert_eq!(
        dc,
        bracket_i32s(
            line_of(&statik, "Q3.DeathCoil_TargetKindTable"),
            "0x6fa17dc4=["
        ),
        "emu V33 与静态表不一致"
    );
    assert_eq!(hb, HOLY_BOLT_TABLE.to_vec());
    assert_eq!(dc, DEATH_COIL_TABLE.to_vec());
    for i in 0..8 {
        let (enemy, ally, undead) = (i & 4 != 0, i & 2 != 0, i & 1 != 0);
        assert_eq!(
            target_kind(&HOLY_BOLT_TABLE, enemy, ally, undead),
            hb[i],
            "V32 组合 {i}（enemy={enemy} ally={ally} undead={undead}）@0x6f5c5210"
        );
        assert_eq!(
            target_kind(&DEATH_COIL_TABLE, enemy, ally, undead),
            dc[i],
            "V33 组合 {i}（enemy={enemy} ally={ally} undead={undead}）@0x6f5c5210"
        );
    }
}

// =====================================================================
// §2 V34–V36：神圣之光治疗/伤害体（执行级）
// =====================================================================

#[test]
fn holy_bolt_vectors_v34_v36_from_emu_summary() {
    let emu = load_pinned(EMU_SUMMARY, EMU_SUMMARY_SHA256);
    let probe = load_lf(EMU_PROBE);

    // 输入＝探针源 run_holybolt(±1, ethereal, DataA) 三行；加成＝hk_misc 写入值。
    let call_for = |tag: &str| -> (i32, bool, f32) {
        let mut lines = probe.lines();
        let mut prev = String::new();
        for l in lines.by_ref() {
            if l.contains(tag) {
                break;
            }
            if l.contains("run_holybolt(") {
                prev = l.trim().to_string();
            }
        }
        let args = prev
            .split_once("run_holybolt(")
            .unwrap_or_else(|| panic!("探针源缺 {tag} 前的 run_holybolt 调用"))
            .1;
        let mut it = args.split(", ");
        let kind: i32 = it
            .next()
            .unwrap()
            .trim()
            .replace('+', "")
            .parse()
            .expect("kind");
        let ethereal = matches!(it.next(), Some("True"));
        let data_a: f32 = it
            .next()
            .unwrap()
            .trim_end_matches(')')
            .parse()
            .expect("DataA");
        (kind, ethereal, data_a)
    };
    let bonus = f32_after(&probe, "mc.wf(p, ");
    assert_eq!(bonus, ETHEREAL_HEAL_BONUS_DEFAULT);

    // V34：全额治疗。
    let v34 = line_of(&emu, "Q3.V34_HolyBolt_AllyLivingHealsFull");
    let (kind, ethereal, data_a) = call_for("Q3.V34_");
    assert_eq!(f32_after(v34, "'Heal', "), data_a, "V34 治疗量≠DataA");
    assert_eq!(
        holy_bolt_apply(kind, ethereal, data_a, bonus),
        EffectOp::Heal(f32_after(v34, "'Heal', ")),
        "V34 @0x6f5b9fc0"
    );

    // V35：虚无 ×EtherealHealBonus。
    let v35 = line_of(&emu, "Q3.V35_HolyBolt_EtherealAllyHealBonus1.66x");
    let (kind, ethereal, data_a) = call_for("Q3.V35_");
    assert!(ethereal, "V35 须为虚无目标");
    let want = f32_after(v35, "'Heal', ");
    assert_eq!(
        holy_bolt_apply(kind, ethereal, data_a, bonus),
        EffectOp::Heal(want)
    );

    // V36：kind=-1 → DataA/2 与构造器第 2 栈参 0x2000（dt 位掩码位 13）。
    // 探针 run_holybolt 体内不写 target+0x248＝目标非亡灵，伤害支仍半额。
    let v36 = line_of(&emu, "Q3.V36_HolyBolt_EnemyUndeadHalfDamage0x2000");
    let (kind, ethereal, data_a) = call_for("Q3.V36_");
    assert_eq!(kind, -1);
    assert!(!ethereal);
    let body = probe
        .split_once("def run_holybolt(")
        .unwrap()
        .1
        .split_once("lg = run_holybolt(+1")
        .unwrap()
        .0;
    assert!(!body.contains("0x248"), "V36 目标须为非亡灵（未置 +0x248）");
    let want_amount = f32_after(v36, "('BuildDmg', ");
    let after_amount = v36.split_once("'BuildDmg', ").unwrap().1;
    let want_bits = hex_after(after_amount, ", '");
    assert!(
        probe.contains("hex(mc.r32(a + 4))"),
        "探针钩子第 2 读位须为第 2 栈参"
    );
    assert_eq!(
        holy_bolt_apply(kind, ethereal, data_a, bonus),
        EffectOp::Damage {
            amount: want_amount,
            dt_bitmask: want_bits,
        },
        "V36 @0x6f5b9fc0"
    );
    assert_eq!(want_bits, HOLY_BOLT_DT_BITMASK);
    assert_eq!(HOLY_BOLT_DT_BITMASK, 1 << 13);
}

// =====================================================================
// §3 代表簇槽钉（静态）：产品表 ↔ 静态摘要逐类对合
// =====================================================================

#[test]
fn representative_table_matches_static_summary() {
    let statik = load_pinned(STATIC_SUMMARY, STATIC_SUMMARY_SHA256);
    assert_eq!(
        line_of(&statik, "TOTAL STATIC CHECKS"),
        "TOTAL STATIC CHECKS: 81/81 PASS"
    );
    let mut seen = 0;
    for line in statik.lines().filter(|l| l.contains("[PASS] Q3.Rep.")) {
        let (_, rest) = line.split_once("[PASS] Q3.Rep.").unwrap();
        let (name, tail) = rest.split_once(": ").unwrap();
        let (code, _cls) = name.split_once('_').unwrap();
        let (fields, _note) = tail.split_once(" | ").unwrap();
        let mut vt = None;
        let mut v394 = None;
        let mut slots = Vec::new();
        for tok in fields.split_whitespace() {
            let (k, v) = tok.split_once('=').unwrap();
            let val = hex_u32(v);
            match k {
                "vt" => vt = Some(val),
                "394" => v394 = Some(val),
                "3c0" => slots.push((0x3C0u32, val)),
                _ => slots.push((hex_u32(k), val)),
            }
        }
        let rep = REPRESENTATIVE_SPELLS
            .iter()
            .find(|r| r.four_cc == code)
            .unwrap_or_else(|| panic!("产品表缺 {code}"));
        assert_eq!(rep.vt, vt.unwrap(), "{code} vt");
        assert_eq!(rep.vt_3c0, slots[0].1, "{code} vt+0x3c0");
        assert_eq!(v394, Some(VT_394_CAN_COMMIT_EFFECT), "{code} vt+0x394");
        let (slot2, impl2) = slots[1];
        let want_slot = if slot2 == 0x3C0 { 0 } else { slot2 };
        assert_eq!(rep.dispatch_slot, want_slot, "{code} 分派槽");
        assert_eq!(rep.dispatch_impl, impl2, "{code} 分派实现址");
        seen += 1;
    }
    assert_eq!(
        seen,
        REPRESENTATIVE_SPELLS.len(),
        "摘要代表类数＝产品表行数"
    );
    assert_eq!(seen, 17);
}

// =====================================================================
// §4 T3：AOE 扫圆核 0x6f56a7f0（转录级）
// =====================================================================

fn t3() -> Vec<Insn> {
    let s = load_pinned(HOST_NAMES_SUMMARY, HOST_NAMES_SUMMARY_SHA256);
    block(&s, "## T3 fn 0x6f56a7f0", "## T4")
}

#[test]
fn aoe_scan_core_pins_from_t3() {
    let t3 = t3();
    // extent [0x6f56a7f0,0x6f56a89e) 174B；首尾形。
    assert_eq!(t3[0].addr, FN_AOE_SCAN);
    assert_eq!(t3[0].text, "push ebp");
    assert_eq!(
        byte_len(&t3),
        0x6F56_A89E - 0x6F56_A7F0,
        "T3 字节总数≠extent"
    );
    let last = t3.last().unwrap();
    assert_eq!((last.addr, last.text.as_str()), (0x6F56_A89B, "ret 0xc"));

    // 直调目标（rel32 自转录字节解码）。
    for (site, want) in [
        (0x6F56_A802, FN_HOST_FALLBACK),
        (0x6F56_A812, FN_GET_AREA),
        (0x6F56_A820, FN_SLOT167_FORWARD),
        (0x6F56_A86D, FN_ENUMERATE_REQUEST),
        (0x6F56_A880, FN_TAIL_MASK),
        (0x6F56_A890, FN_TAIL_CALL_FOR_HELP),
    ] {
        assert_eq!(rel32(at(&t3, site)), want, "call @{site:#x}");
    }
    // 立即数位。
    assert_eq!(
        trailing_imm8(at(&t3, 0x6F56_A825)),
        (AOE_RECORD_LEN * 4) as u32,
        "memset 0x44"
    );
    assert_eq!(
        imm32(at(&t3, 0x6F56_A838)),
        SCAN_TARGS_MASK,
        "and eax, 0xffff0fff"
    );
    assert_eq!(
        imm32(at(&t3, 0x6F56_A840)),
        SCAN_FLAG_ALWAYS,
        "or eax, 0x10000"
    );
    assert_eq!(
        imm32(at(&t3, 0x6F56_A84B)),
        SCAN_FLAG_ARG3,
        "or eax, 0x8000"
    );
    assert_eq!(trailing_imm8(at(&t3, 0x6F56_A853)), ENUM_A11, "push 0x1f");
    assert_eq!(trailing_imm8(at(&t3, 0x6F56_A855)), ENUM_A10, "push -1");
    assert_eq!(trailing_imm8(at(&t3, 0x6F56_A859)), ENUM_A7, "push 0x1d");
    assert_eq!(trailing_imm8(at(&t3, 0x6F56_A865)), ENUM_CASE, "push 0xb");
    assert_eq!(
        imm32(at(&t3, 0x6F56_A868)),
        FN_AOE_CALLBACK_SHELL,
        "push 回调壳"
    );
    assert_eq!(imm32(at(&t3, 0x6F56_A87A)), BSS_ZERO_F, "push &0.0f");
    assert_eq!(
        at(&t3, 0x6F56_A83D).text,
        "mov dword ptr [ebp - 0x48], esi",
        "record[0]=abil"
    );
    assert_eq!(at(&t3, 0x6F56_A845).text, "cmp dword ptr [ebp + 0x10], 0");
    assert_eq!(at(&t3, 0x6F56_A849).text, "je 0x6f56a850");

    // 十一栈参压栈序（左起第 1 参最后压栈）。
    let pushes: Vec<&str> = t3
        .iter()
        .filter(|i| (0x6F56_A853..0x6F56_A86D).contains(&i.addr) && i.text.starts_with("push "))
        .map(|i| i.text.strip_prefix("push ").unwrap())
        .collect();
    assert_eq!(
        pushes,
        [
            "0x1f",
            "-1",
            "edi",
            "eax",
            "0x1d",
            "dword ptr [ebx]",
            "dword ptr [esi]",
            "dword ptr [ebp - 4]",
            "0xb",
            "eax",
            "0x6f573c10",
        ]
    );
    assert_eq!(
        at(&t3, 0x6F56_A872).text,
        "add esp, 0x2c",
        "11 栈参调用方清理"
    );
}

#[test]
fn aoe_scan_scenarios_from_t3() {
    let t3 = t3();
    // 独立复算期望：按 T3 位语义重算旗整形（0x6f56a832..0x6f56a84b）。
    let mask = imm32(at(&t3, 0x6F56_A838));
    let always = imm32(at(&t3, 0x6F56_A840));
    let arg3 = imm32(at(&t3, 0x6F56_A84B));
    let input = |targs: u32, arg3_on: bool| AoeScanInput {
        ability: 0x1000_0000,
        owner_30: 0,
        host_fallback: 0x2000_0000,
        level_50: 2,
        area: 250.0,
        targs_4c: targs,
        x: 1200.0,
        y: 800.0,
        arg3_nonzero: arg3_on,
        slot167_item: 0x77,
    };
    for (targs, on) in [
        (0u32, false),
        (0xFFFF_FFFF, false),
        (0x8000, true),
        (0xABCD_F00F, true),
    ] {
        let want = (targs & mask) | always | if on { arg3 } else { 0 };
        assert_eq!(scan_flags(targs, on), want, "targs={targs:#x} arg3={on}");
        let (plan, steps) = aoe_scan(&input(targs, on));
        assert_eq!(plan.flags, want);
        assert_eq!(plan.caster, 0x2000_0000, "[abil+0x30] 空走惰解");
        assert_eq!(plan.record[0], 0x1000_0000);
        assert!(plan.record[1..].iter().all(|&w| w == 0));
        assert_eq!(plan.record.len(), AOE_RECORD_LEN);
        let args = plan.request.stack_args(0x3000_0000);
        assert_eq!(args[0], FN_AOE_CALLBACK_SHELL);
        assert_eq!(args[1], 0x3000_0000);
        assert_eq!(args[2], ENUM_CASE);
        assert_eq!(args[3], 250.0f32.to_bits(), "第 4 参＝Area");
        assert_eq!(args[4], 1200.0f32.to_bits());
        assert_eq!(args[5], 800.0f32.to_bits());
        assert_eq!(args[6], ENUM_A7);
        assert_eq!(args[7], want);
        assert_eq!(args[8], 0x2000_0000);
        assert_eq!(args[9], ENUM_A10);
        assert_eq!(args[10], ENUM_A11);
        assert_eq!(
            steps,
            vec![
                AoeScanStep::ReadArea { level: 2 },
                AoeScanStep::ForwardSlot167 { item: 0x77 },
                AoeScanStep::ClearRecord,
                AoeScanStep::Enumerate,
                AoeScanStep::TailMask,
                AoeScanStep::TailCallForHelp,
            ]
        );
    }
    // slot167 取件为 0 → 不转发（0x6f56a820 壳内 test eax,eax; je）。
    let mut inp = input(0, false);
    inp.slot167_item = 0;
    let (_, steps) = aoe_scan(&inp);
    assert_eq!(steps[1], AoeScanStep::ClearRecord);
}

// =====================================================================
// §5 T2：逐目标回调 0x6f573b10＋壳 0x6f573c10（转录级）
// =====================================================================

fn t2() -> Vec<Insn> {
    let s = load_pinned(HOST_NAMES_SUMMARY, HOST_NAMES_SUMMARY_SHA256);
    block(&s, "## T2 回调体", "## T3 fn 0x6f56a7f0")
}

#[test]
fn aoe_target_callback_pins_from_t2() {
    let t2 = t2();
    assert_eq!(t2[0].addr, FN_AOE_TARGET_CALLBACK);
    assert_eq!(at(&t2, 0x6F57_3BFF).text, "ret 8");
    assert_eq!(
        byte_len(&t2[..at_idx(&t2, 0x6F57_3C02)]),
        0x6F57_3C02 - 0x6F57_3B10,
        "回调体字节总数≠extent 242B"
    );
    // 壳 15B：push edx/push ecx/mov ecx,[edx]/call 体/mov eax,1/ret。
    assert_eq!(at(&t2, 0x6F57_3C10).text, "push edx");
    assert_eq!(at(&t2, 0x6F57_3C11).text, "push ecx");
    assert_eq!(at(&t2, 0x6F57_3C12).text, "mov ecx, dword ptr [edx]");
    assert_eq!(rel32(at(&t2, 0x6F57_3C14)), FN_AOE_TARGET_CALLBACK);
    assert_eq!(imm32(at(&t2, 0x6F57_3C19)), 1, "mov eax, 1");
    assert_eq!(at(&t2, 0x6F57_3C1E).text, "ret");

    // 直调目标。
    for (site, want) in [
        (0x6F57_3B3A, FN_ORDER_ACCEPT_GATE),
        (0x6F57_3B51, FN_GET_DATA_A),
        (0x6F57_3B7D, FN_HOST_FALLBACK),
        (0x6F57_3BA1, FN_DAMAGE_DATA_CTOR),
        (0x6F57_3BBE, FN_UNIT_GATE),
    ] {
        assert_eq!(rel32(at(&t2, site)), want, "call @{site:#x}");
    }
    assert_eq!(
        FN_DAMAGE_DATA_CTOR, WIDGET_DAMAGE_DATA_CTOR,
        "E-0240 单源同锚"
    );
    // 间接调用槽。
    for (site, want) in [
        (0x6F57_3B22, "call dword ptr [eax + 0x11c]"),
        (0x6F57_3B31, "call dword ptr [eax + 0x308]"),
        (0x6F57_3B94, "call dword ptr [eax + 0x42c]"),
        (0x6F57_3BB6, "call dword ptr [eax + 0x120]"),
        (0x6F57_3BCD, "call dword ptr [edx + 0xec]"),
        (0x6F57_3BDE, "call dword ptr [eax + 0x114]"),
        (0x6F57_3BF3, "call dword ptr [eax + 0x430]"),
    ] {
        assert_eq!(at(&t2, site).text, want);
    }
    // 分支与常量。
    assert_eq!(
        at(&t2, 0x6F57_3B2A).text,
        "jne 0x6f573b5e",
        "slot71 非零→缺省支"
    );
    assert_eq!(
        at(&t2, 0x6F57_3B41).text,
        "jne 0x6f573b5e",
        "订单门非零→缺省支"
    );
    assert_eq!(at(&t2, 0x6F57_3B5C).text, "jmp 0x6f573b74", "有效支→公共段");
    assert_eq!(imm32(at(&t2, 0x6F57_3B5E)), BSS_ZERO_F, "缺省量 0.0f");
    assert_eq!(imm32(at(&t2, 0x6F57_3B63)), 1, "mov ebx, 1");
    assert_eq!(at(&t2, 0x6F57_3B82).text, "neg ebx");
    assert_eq!(at(&t2, 0x6F57_3B86).text, "sbb ecx, ecx");
    assert_eq!(
        trailing_imm8(at(&t2, 0x6F57_3B88)),
        DAMAGE_FLAG_DEFAULT,
        "and ecx, 0x10"
    );
    assert_eq!(
        trailing_imm8(at(&t2, 0x6F57_3B8B)),
        DAMAGE_FLAG_ALWAYS,
        "or ecx, 0x40"
    );
    assert_eq!(
        at(&t2, 0x6F57_3BD6).text,
        "mov dword ptr [ecx + eax*4 + 4], ebx",
        "record[id+1]=unit"
    );
    assert_eq!(at(&t2, 0x6F57_3BC7).text, "je 0x6f573bf9", "门 0→止");
    assert_eq!(
        at(&t2, 0x6F57_3BE6).text,
        "jne 0x6f573bf9",
        "slot69 al&8→止"
    );
    assert_eq!(
        at(&t2, 0x6F57_3BEC).text,
        "jne 0x6f573bf9",
        "缺省支不挂 Buff"
    );
    // 伤害包构造五栈参压栈序（0x6f573b84..0x6f573b9b）：
    // weapon_type=0、flags、[slot267 体内消费 owner/flags/0]、dt、amount 指针。
    assert_eq!(
        trailing_imm8(at(&t2, 0x6F57_3B84)),
        0,
        "push 0（weapontype）"
    );
    assert_eq!(at(&t2, 0x6F57_3B8E).text, "push ecx");
    assert_eq!(at(&t2, 0x6F57_3B8F).text, "push eax");
    assert_eq!(at(&t2, 0x6F57_3B9A).text, "push eax");
    assert_eq!(at(&t2, 0x6F57_3B9B).text, "push dword ptr [ebp + 8]");
    assert_eq!(at(&t2, 0x6F57_3B9E).text, "lea ecx, [ebp - 0x30]");
}

fn at_idx(b: &[Insn], addr: u32) -> usize {
    b.iter().position(|i| i.addr == addr).unwrap()
}

#[test]
fn aoe_target_callback_scenarios_from_t2() {
    let t2 = t2();
    let default_bit = trailing_imm8(at(&t2, 0x6F57_3B88));
    let always_bit = trailing_imm8(at(&t2, 0x6F57_3B8B));
    // 缺省量＝`mov eax,[0x6fbb81d4]` 所指 BSS CReal 0.0（静态摘要 BSS_INIT：xor edx,edx）。
    assert_eq!(imm32(at(&t2, 0x6F57_3B5E)), BSS_ZERO_F);
    let statik = load_pinned(STATIC_SUMMARY, STATIC_SUMMARY_SHA256);
    assert!(
        line_of(&statik, "BSS_INIT.CReal_0.0").contains("xor edx, edx ; mov ecx, 0x6fbb81d4"),
        "0x6fbb81d4 须为 BSS 0.0f"
    );
    let zero = 0.0f32;
    let base = || AoeTargetInput {
        unit_slot71: 0,
        order_name: 0xD00_66,
        order_gate: 0,
        level_50: 1,
        data_a: 175.0,
        owner_30: 0x2000_0000,
        host_fallback: 0,
        slot267_value: 0x2000,
        unit_gate: 0x4000_0000,
        unit_slot59: 3,
        unit_slot69_al: 0,
    };
    let run = |inp: &AoeTargetInput| {
        let (steps, out) = aoe_target_apply(inp);
        (steps, out)
    };

    // 有效支（0x6f573b43..0x6f573b5c → 0x6f573b74 公共段）。
    let (steps, out) = run(&base());
    assert!(!out.default_branch);
    assert_eq!(out.amount, 175.0);
    assert_eq!(out.flags, always_bit);
    assert_eq!(out.source, 0x2000_0000);
    assert_eq!(out.packet.flags, always_bit);
    assert_eq!(out.packet.dt_bitmask, 0x2000);
    assert_eq!(out.packet.amount, 175.0);
    assert_eq!(
        (out.record_slot, out.recorded_unit),
        (Some(4), Some(0x4000_0000))
    );
    assert!(out.hang_buff, "有效支且 slot69 al&8==0 → vt+0x430");
    assert_eq!(steps.len(), 9);
    assert_eq!(steps[0], AoeTargetStep::FilterSlot71);
    assert_eq!(steps[2], AoeTargetStep::ReadDataA { level: 1 });
    assert_eq!(steps.last(), Some(&AoeTargetStep::HangBuff));

    // slot71 非零 → jne 0x6f573b5e 缺省支：量 0.0、flags 加缺省位、不挂 Buff。
    let mut inp = base();
    inp.unit_slot71 = 1;
    let (steps, out) = run(&inp);
    assert!(out.default_branch);
    assert_eq!((out.amount, out.flags), (zero, always_bit | default_bit));
    assert_eq!(steps[1], AoeTargetStep::DefaultAmount);
    assert!(!out.hang_buff);
    // 订单受理门非零 → 同缺省支（slot71 门之后才查）。
    let mut inp = base();
    inp.order_gate = 0xDD;
    let (steps, out) = run(&inp);
    assert!(out.default_branch);
    assert_eq!(
        steps[1],
        AoeTargetStep::OrderGate {
            order_name: 0xD00_66
        }
    );
    assert_eq!(steps[2], AoeTargetStep::DefaultAmount);
    // 门 0（je 0x6f573bf9）：承伤后止。
    let mut inp = base();
    inp.unit_gate = 0;
    let (steps, out) = run(&inp);
    assert_eq!(steps.last(), Some(&AoeTargetStep::ApplyDamage));
    assert_eq!((out.record_slot, out.hang_buff), (None, false));
    // slot69 al&8（jne 0x6f573bf9）：记录后不挂 Buff。
    let mut inp = base();
    inp.unit_slot69_al = 8;
    let (steps, out) = run(&inp);
    assert_eq!(steps.last(), Some(&AoeTargetStep::FilterSlot69));
    assert_eq!((out.record_slot, out.hang_buff), (Some(4), false));
    // 归因 id 越界（record 17 dword）：下标不建模，挂 Buff 仍走。
    let mut inp = base();
    inp.unit_slot59 = 16;
    let (_, out) = run(&inp);
    assert_eq!((out.record_slot, out.hang_buff), (None, true));
    assert_eq!(record_slot_of(15), Some(16));
    // [abil+0x30] 空 → 0x6f038ae0 惰解归属（0x6f573b7b）。
    let mut inp = base();
    inp.owner_30 = 0;
    inp.host_fallback = 0x5000_0000;
    let (steps, out) = run(&inp);
    assert!(steps.contains(&AoeTargetStep::HostFallback));
    assert_eq!(out.source, 0x5000_0000);
}

// =====================================================================
// §6 T1：雷击弹体命中/终局处理 0x6f56b690（转录级）
// =====================================================================

fn t1() -> Vec<Insn> {
    let s = load_pinned(HOST_NAMES_SUMMARY, HOST_NAMES_SUMMARY_SHA256);
    block(&s, "## T1 slot47 全转录", "## T2 回调体")
}

#[test]
fn missile_hit_pins_from_t1() {
    let s = load_pinned(HOST_NAMES_SUMMARY, HOST_NAMES_SUMMARY_SHA256);
    let tail = load_pinned(TAIL_SUMMARY, TAIL_SUMMARY_SHA256);
    assert_eq!(line_of(&s, "TOTAL").trim(), "TOTAL 78 checks, FAIL=0");
    assert_eq!(
        line_of(&tail, "TOTAL").trim(),
        "TOTAL 70 checks, 70 PASS, 0 FAIL"
    );
    // RTTI 安装：.rdata 槽 0x6fa02acc＝vt+0xbc slot47；COL 名。
    let slot_ref = hex_after(line_of(&s, "Q2.entry-rdata-ref"), "'0x");
    assert_eq!(slot_ref - MISSILE_HIT_SLOT_OFF, MISSILE_THUNDER_BOLT_VT);
    assert_eq!(
        hex_u32(
            line_of(&s, "Q2.slot-value")
                .split("rd(")
                .nth(1)
                .unwrap()
                .split('=')
                .nth(1)
                .unwrap()
                .split(')')
                .next()
                .unwrap()
        ),
        FN_MISSILE_HIT
    );
    assert!(line_of(&s, "Q2.col-name").contains(".?AVCMissileThunderBolt@@"));
    assert!(line_of(&s, "Q2.slot-index").contains("slot47"));

    let t1 = t1();
    assert_eq!(t1[0].addr, FN_MISSILE_HIT);
    assert_eq!(t1[0].text, "push ebp");
    assert_eq!(
        byte_len(&t1),
        0x6F56_B7C3 - 0x6F56_B690,
        "T1 字节总数≠extent 307B"
    );
    assert_eq!(t1.last().unwrap().text, "ret");
    // 直调目标。
    for (site, want) in [
        (0x6F56_B69A, FN_RESOLVE_PAIR_A),
        (0x6F56_B6A1, MISSILE_UNIT_GATE),
        (0x6F56_B6C1, FN_SPELL_SHIELD_SCAN),
        (0x6F56_B6DC, FN_PRE_MAIN),
        (0x6F56_B6F2, FN_HANDLE_RESOLVE),
        (0x6F56_B6F9, MISSILE_UNIT_GATE),
        (0x6F56_B74F, FN_BPSE_KEY),
        (0x6F56_B757, FN_FIND_ABILITY),
        (0x6F56_B768, FN_INPLACE_CTOR),
        (0x6F56_B792, FN_BORROW_BPSE),
        (0x6F56_B7B7, FN_ADD_ABILITY),
    ] {
        assert_eq!(rel32(at(&t1, site)), want, "call @{site:#x}");
    }
    // 间接槽与门位。
    for (site, want) in [
        (0x6F56_B6CE, "call dword ptr [eax + 0xa8]"),
        (0x6F56_B72C, "call dword ptr [eax + 0x114]"),
        (0x6F56_B73E, "call dword ptr [eax + 0x11c]"),
        (0x6F56_B785, "call dword ptr [eax + 0x360]"),
        (0x6F56_B7AE, "call dword ptr [edx + 0x358]"),
    ] {
        assert_eq!(at(&t1, site).text, want);
    }
    assert_eq!(MISSILE_FINALIZE_SLOT_OFF, 0xA8);
    assert_eq!(BPSE_SLOT216_OFF, 0x360);
    assert_eq!(BPSE_SLOT214_OFF, 0x358);
    assert_eq!(
        at(&t1, 0x6F56_B711).text,
        "test dword ptr [edi + 0x5c], 0x100"
    );
    assert_eq!(UNIT_FLAG_DEAD, 0x100);
    assert_eq!(at(&t1, 0x6F56_B71E).text, "test byte ptr [edi + 0x20], 8");
    assert_eq!(UNIT_FLAG_20_BIT3, 8);
    assert_eq!(at(&t1, 0x6F56_B732).text, "test al, 8");
    assert_eq!(SLOT69_FILTER, 8);
    assert_eq!(at(&t1, 0x6F56_B6E9).text, "cmp eax, -1");
    // 分支目标。
    assert_eq!(
        at(&t1, 0x6F56_B6C8).text,
        "je 0x6f56b6da",
        "盾检 0→主效果路"
    );
    assert_eq!(at(&t1, 0x6F56_B703).text, "je 0x6f56b7bd", "unit_b 0→止");
    assert_eq!(
        at(&t1, 0x6F56_B760).text,
        "je 0x6f56b792",
        "无 BPSE 能力→借缺省"
    );
    assert_eq!(at(&t1, 0x6F56_B7C2).text, "ret");
    // 'BPSE' 键：0x6f511f10 常量体（Q3 行）。
    assert_eq!(
        hex_after(line_of(&s, "Q3.0x511f10-cc"), "mov eax,"),
        BPSE_FOURCC
    );
    assert_eq!(BPSE_FOURCC, 0x4250_5345);
    // Unit_FindAbility 五栈参压栈序（0x6f56b748..0x6f56b754）：残留 esi、1、1、eax(0)、
    // eax(0)、call 0x6f511f10 取 'BPSE'、push eax('BPSE')。前两 eax＝slot71 返回 0
    // （0x6f56b73e jne 已过），末 eax＝'BPSE' 键。
    let pushes: Vec<&str> = (0x6F56_B748..=0x6F56_B754)
        .filter_map(|a| t1.iter().find(|i| i.addr == a))
        .filter(|i| i.text.starts_with("push "))
        .map(|i| i.text.strip_prefix("push ").unwrap())
        .collect();
    assert_eq!(pushes, ["esi", "1", "1", "eax", "eax", "eax"]);
    assert_eq!(at(&t1, 0x6F56_B74F).text, "call 0x6f511f10");
    // 二段转发薄壳（增补十 Q5 全转录）：0x6f46dd80 → 0x6f50fe30，ret 4，23B。
    let shell = block(&tail, "## Q5 0x6f46e090", "## Q6");
    assert_eq!(rel32(at(&shell, 0x6F46_E096)), FN_ADD_ABILITY_STAGE1);
    assert_eq!(rel32(at(&shell, 0x6F46_E09E)), FN_ADD_ABILITY_STAGE2);
    assert_eq!(at(&shell, 0x6F46_E0A4).text, "ret 4");
    assert_eq!(byte_len(&shell), 0x6F46_E0A7 - 0x6F46_E090);
    assert_eq!(FIND_ABILITY_ARGS, [BPSE_FOURCC, 0, 0, 1, 1]);
}

#[test]
fn missile_hit_scenarios_from_t1() {
    let base = || MissileHitInput {
        pair_a: 0x3000_0000,
        unit_a: 0x3000_0000,
        field_b0: 0x9000_0000,
        field_ac: 0x9100_0000,
        spell_shield: 0,
        pair_b: 0x4000_0000,
        unit_b: 0x4000_0000,
        unit_a_flags_5c: 0,
        unit_a_flags_20: 0,
        unit_a_slot69_al: 0,
        unit_a_slot71: 0,
        bpse_ability: 0x6000_0000,
        borrowed_bpse: 0x6100_0000,
        field_94: 0x1234,
    };
    // 盾拦截 → this vt+0xa8 终局（0x6f56b6ca..0x6f56b6ce）。
    let mut inp = base();
    inp.spell_shield = 1;
    let (steps, exit) = missile_hit(&inp);
    assert_eq!(exit, MissileHitExit::Slot42Finalized);
    assert_eq!(
        steps,
        vec![
            MissileHitStep::ResolveUnitA,
            MissileHitStep::SpellShieldCheck,
            MissileHitStep::FinalizeSlot42,
        ]
    );
    // [this+0xb0]==0 → je 0x6f56b6da，不查盾。
    let mut inp = base();
    inp.field_b0 = 0;
    inp.spell_shield = 1;
    let (steps, exit) = missile_hit(&inp);
    assert_eq!(exit, MissileHitExit::Done);
    assert!(!steps.contains(&MissileHitStep::SpellShieldCheck));
    // unit_b 门 0（je 0x6f56b7bd）先于 unit_a 过滤。
    let mut inp = base();
    inp.unit_b = 0;
    inp.unit_a = 0;
    let (steps, exit) = missile_hit(&inp);
    assert_eq!(exit, MissileHitExit::UnitBNull);
    assert_eq!(steps.last(), Some(&MissileHitStep::ResolveUnitB));
    // owner 过滤五连各自出口。
    let last = |inp: &MissileHitInput| missile_hit(inp).0.last().copied();
    let mut inp = base();
    inp.unit_a = 0;
    assert_eq!(missile_hit(&inp).1, MissileHitExit::FilterRejected);
    assert_eq!(last(&inp), Some(MissileHitStep::ResolveUnitB));
    let mut inp = base();
    inp.unit_a_flags_5c = 0x100;
    assert_eq!(last(&inp), Some(MissileHitStep::FilterDead));
    let mut inp = base();
    inp.unit_a_flags_20 = 8;
    assert_eq!(last(&inp), Some(MissileHitStep::FilterFlag20Bit3));
    let mut inp = base();
    inp.unit_a_slot69_al = 8;
    assert_eq!(last(&inp), Some(MissileHitStep::FilterSlot69));
    let mut inp = base();
    inp.unit_a_slot71 = 1;
    assert_eq!(last(&inp), Some(MissileHitStep::FilterSlot71));
    // 有 BPSE 能力 → 就地构造 → slot216；无 → 借缺省 → slot214 → 二段转发。
    let (steps, exit) = missile_hit(&base());
    assert_eq!(exit, MissileHitExit::Done);
    assert_eq!(
        steps.last(),
        Some(&MissileHitStep::InplaceCtorAndSlot216 {
            ability: 0x6000_0000,
            unit_b: 0x4000_0000,
        })
    );
    let mut inp = base();
    inp.bpse_ability = 0;
    let (steps, exit) = missile_hit(&inp);
    assert_eq!(exit, MissileHitExit::Done);
    assert_eq!(
        &steps[steps.len() - 3..],
        [
            MissileHitStep::BorrowDefault,
            MissileHitStep::Slot214 {
                record: 0x6100_0000,
                unit_a: 0x3000_0000,
                unit_b: 0x4000_0000,
            },
            MissileHitStep::AddAbility {
                unit_a: 0x3000_0000,
                ability: 0x6100_0000,
            },
        ]
    );
}

// =====================================================================
// §7 E-0240 join：枚举请求同形·构造器实参序·尾段
// =====================================================================

#[test]
fn e0240_request_shape_and_ctor_order_join() {
    let master = load_lf(DAMAGE_MASTER_SUMMARY);
    let doc = load_lf(E0240_DOC);
    // 即时域 FUN_6f6b19e0 的同一枚举请求（班C ③）：常量位逐一对合。
    let l1 = line_of(&master, "FUN_6f661060(LAB_6f6af6b0, &ctx, 0xb,");
    let l2 = line_of(&master, "半径, x, y, 0x1d, param_6, 源, -1, 0x1f)");
    assert_eq!(hex_after(l1, "&ctx, "), ENUM_CASE, "case 0xb");
    assert_eq!(hex_after(l2, "x, y, "), ENUM_A7);
    assert!(l2.contains(", -1, 0x1f)"));
    assert_eq!(hex_after(l2, "源, -1, "), ENUM_A11);
    assert_eq!(ENUM_A10, u32::MAX);
    // 尾段同形：0x6f662780 → 0x6f6510a0（援助通知面）。
    let l3 = line_of(
        &master,
        "源在场尾段 FUN_6f662780(64B 掩码汇总)→FUN_6f6510a0",
    );
    assert_eq!(hex_after(l3, "源在场尾段 FUN_"), FN_TAIL_MASK);
    assert_eq!(hex_after(l3, "掩码汇总)→FUN_"), FN_TAIL_CALL_FOR_HELP);
    // 构造器实参序（班C 逐目标应用站）：amount 指针、dt 位掩码、源、flags、weapontype。
    assert!(line_of(
        &master,
        "FUN_6f685690(EDX, ctx+0x50=dt 位掩码, ctx+0x5c=源, flags|ctx+0x54, 0)"
    )
    .contains("dt 位掩码, ctx+0x5c=源, flags|ctx+0x54, 0)"));
    // 详情档九域：+0x14 dt 位掩码 1<<(dt&31) ⇒ 第 2 栈参为 dt 位掩码（非 flags）。
    let l4 = line_of(&doc, "+0x14 dt 位掩码 `1<<(dt&31)`/+0x20 attacktype");
    assert!(l4.contains("+0x10 amount/+0x14 dt 位掩码"));
    assert_eq!(HOLY_BOLT_DT_BITMASK.trailing_zeros(), 13);
}
