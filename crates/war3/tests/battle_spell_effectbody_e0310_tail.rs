//! U-S20 第六批效果面消费（E-0310 增补六/八＝BATTLE-TAIL440-EV R441＋BATTLE-TAIL443-EV
//! R443；DOTA-SPECEFF6-W 写码窗，2026-12-17；纯消费，零 REA job）。
//!
//! 权威面＝`docs/evidence/e0310.md` 增补六（七体转录·caller 普查·勘正候选四裁定）与
//! 增补八（vt+0x42c 微体群＋Ablo 特例＋槽值表 16 类＋四体四形槽位矩阵·勘正候选⑤）。
//!
//! 验收向量（摘要路径＋LF 归一 sha256 钉＝详情档登记值，装载即核）：
//! - `battle-tail440-ev.txt` 135/135（8,433B·sha256 `1c88359f…`）＝增补六登记；
//! - `battle-tail443-ev.txt` 121/121（6,897B·sha256 `6b6c5090…`）＝增补八登记。
//!
//! 模型来源＝探针源 `evidence/parsers/probe_battle_tail440_ev.py`、
//! `probe_battle_tail443_ev.py`（`BODIES` extent/sha 全值机械解析）。**钉值机械引用／
//! 模型逐句转录**：每节先解析摘要/探针源钉值行（期望值与输入值绝不取自本实现），再对
//! 产品常量做位型断言；场景期望自转录逐句手推（站点随注）。tail442（增补七）仅四体四形
//! 矩阵 Ablo 行引用（0x6f49c530＝R442 已档转录），不装载其摘要。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;

use war3::world_runtime::spell::effect::aoe_scan::{FN_AOE_SCAN, FN_DAMAGE_DATA_CTOR};
use war3::world_runtime::spell::effect::effect_body::{
    death_coil_amount, frost_nova_count, thunder_clap_stack_args, CORE_COOKIE_SLOT, CORE_E8_SITES,
    CORE_SEH_SCOPE, CORE_STUN_OFF, CORE_VT42C_SITE, DEATH_COIL_DIVISOR_BSS, DEATH_COIL_DT_BITMASK,
    DEATH_COIL_SEH_SCOPE, DEATH_COIL_STEPS, EXTENT_ENDS, FN_APPLY_5CBBC0, FN_BIG_STACK_CALL,
    FN_COOKIE_CHECK, FN_DEATH_COIL, FN_FROST_NOVA, FN_GET_DATA_B, FN_LAUNCH_580C90,
    FN_LEVEL_RECORD, FN_MISSILE_CORE, FN_MISSILE_LAUNCHER, FN_MISSILE_SHELL_A, FN_MISSILE_SHELL_B,
    FN_PRED1, FN_PRED2, FN_SOFT_DIV, FN_SOFT_MUL, FN_STACKOBJ_CTOR, FN_STACKOBJ_DTOR,
    FN_STR_KEY_VALUE, FN_TARGET_REF, FN_THUNDER_CLAP, FN_WIDGET_GETTER, FROST_NOVA_DT_BITMASK,
    FROST_NOVA_VT42C_FLAG_ARG, KEY_ETHEREAL_HEAL_BONUS, KEY_MISC, LAUNCHER_CALLS_CORE,
    STACKOBJ_VTABLE, TARGET_APPLY_SLOT, TC_BSS_1, TC_BSS_2, TC_BSS_3, TC_ONE_F_BITS,
    THUNDER_CLAP_EDX_CONST, THUNDER_CLAP_SCAN_COUNT,
};
use war3::world_runtime::spell::effect::flag_getters::{
    ablo_flag_outcome, vt42c_slot, vt430_slot, AbloFlagOutcome, ABLO_BIT20_MASK, ABLO_EVENT_CODE,
    ABLO_FLAG_GETTER, ABLO_FLAG_GETTER_SHA, ABLO_SELF_OFF, ABLO_SUBSCRIBE_TABLE, BUFF_APPLY_MATRIX,
    FLAG_GETTERS, FN_BUFF_AHTC, FN_BUFF_AOWS, FN_BUFF_AUFN, FN_EVENT_SUBSCRIBE, VT42C_SLOT_TABLE,
    VT430_SLOT_TABLE, VTABLE_SHORT_BOUNDS,
};
use war3::world_runtime::spell::effect::{
    target_kind, DEATH_COIL_TABLE, FN_TARGET_KIND, HOLY_BOLT_TABLE,
};

const TAIL440_SUMMARY: &str = "evidence/summaries/battle-tail440-ev.txt";
const TAIL440_SUMMARY_SHA256: &str =
    "1c88359fca6060b8c994ecdc2dbe7cdf7ea78219d75517d3eb2c9b81aa8aac61";
const TAIL443_SUMMARY: &str = "evidence/summaries/battle-tail443-ev.txt";
const TAIL443_SUMMARY_SHA256: &str =
    "6b6c509000611d0142cb1a9f3f3a8a5b5e8191d53f2fc4661c59cead822a4381";
const TAIL440_PROBE: &str = "evidence/parsers/probe_battle_tail440_ev.py";
const TAIL443_PROBE: &str = "evidence/parsers/probe_battle_tail443_ev.py";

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

/// 摘要行取值：`[PASS] <key>  <value>`（value 可含空格）。
fn summary_value(text: &str, key: &str) -> String {
    let needle = format!("[PASS] {key}  ");
    text.lines()
        .find(|l| l.starts_with(&needle))
        .unwrap_or_else(|| panic!("summary line missing: {key}"))[needle.len()..]
        .trim()
        .to_string()
}

/// 探针源 `BODIES` 表解析：`(entry, end, size, insns, ret, sha, name)`。
/// 条目跨行（`ret`/`sha`/`name` 在续行），先按条目分段合并再取字段。
fn parse_probe_bodies(src: &str) -> Vec<(u32, u32, u32, u32, String, String, String)> {
    let mut out = Vec::new();
    let mut cur: Option<(u32, String)> = None;
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("0x6F") && t.contains(": dict(end=0x") {
            if let Some(prev) = cur.take() {
                out.push(flatten(prev));
            }
            let entry_str = t.split(':').next().unwrap().trim();
            let entry = u32::from_str_radix(entry_str.trim_start_matches("0x"), 16)
                .unwrap_or_else(|e| panic!("entry {entry_str}: {e}"));
            let rest = t[t.find(": dict(end=").unwrap() + ": dict(end=".len()..].to_string();
            cur = Some((entry, rest));
        } else if !t.is_empty() && !t.starts_with('}') && t.contains('=') {
            if let Some((_, rest)) = cur.as_mut() {
                rest.push(' ');
                rest.push_str(t);
                rest.push(',');
            }
        }
    }
    if let Some(prev) = cur.take() {
        out.push(flatten(prev));
    }
    assert!(!out.is_empty(), "BODIES parse empty");
    out
}

/// 条目合并串 → 字段元组（`rest`＝`0x<END>, size=N, insns=N, ret="…", sha="…", name="…",`）。
fn flatten((entry, rest): (u32, String)) -> (u32, u32, u32, u32, String, String, String) {
    fn quoted(rest: &str, key: &str) -> String {
        let idx = rest.find(key).unwrap_or_else(|| panic!("{key}"));
        let after = &rest[idx + key.len()..]; // 指向 `="…"`
        let q1 = after.find('"').unwrap();
        let body = &after[q1 + 1..];
        let q2 = body.find('"').unwrap();
        body[..q2].to_string()
    }
    let num_dec = |key: &str| -> u32 {
        let idx = rest.find(key).unwrap_or_else(|| panic!("{key}"));
        let s = &rest[idx + key.len()..];
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        s[..end].parse::<u32>().unwrap()
    };
    let end = {
        // rest 以 `0x<END>, …` 开头：跳过 `0x` 前缀再取 hex 段。
        let hex = rest.trim_start_matches("0x");
        let e = hex
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(hex.len());
        u32::from_str_radix(&hex[..e], 16).unwrap()
    };
    let size = num_dec("size=");
    let insns = num_dec("insns=");
    let ret = quoted(&rest, "ret=");
    let sha = quoted(&rest, "sha=");
    let name = quoted(&rest, "name=");
    (entry, end, size, insns, ret, sha, name)
}

#[test]
fn s1_summaries_load_with_pinned_sha() {
    // 两摘要装载＋LF 归一 sha256＝详情档增补六/八登记值（探针 S0 门值同核）。
    assert_eq!(
        sha_hex(&sha256(load_lf(TAIL440_SUMMARY).as_bytes())),
        TAIL440_SUMMARY_SHA256
    );
    assert_eq!(
        sha_hex(&sha256(load_lf(TAIL443_SUMMARY).as_bytes())),
        TAIL443_SUMMARY_SHA256
    );
    assert!(load_lf(TAIL440_SUMMARY).contains("TOTAL 135 checks: 135 PASS / 0 FAIL"));
    assert!(load_lf(TAIL443_SUMMARY).contains("TOTAL 121 checks: 121 PASS / 0 FAIL"));
    // 探针源装载＋S0 门引用（Game.dll sha 由共享常量 GAME_DLL_SHA256 供给＝机械在场核）。
    for probe in [TAIL440_PROBE, TAIL443_PROBE] {
        let src = load_lf(probe);
        assert!(
            src.contains("GAME_DLL_SHA256") && src.contains("S0.Game.sha256"),
            "{probe} 基准身份引用在场"
        );
    }
}

#[test]
fn s2_probe_bodies_match_product_constants() {
    // tail440 七体：入口/extent 尾全位对拍（EXTENT_ENDS）＋insns/ret 形态。
    let p440 = parse_probe_bodies(&load_lf(TAIL440_PROBE));
    assert_eq!(p440.len(), 7, "tail440 BODIES 七体");
    for (entry, end, size, _insns, ret, _sha, _name) in &p440 {
        let hit = EXTENT_ENDS.iter().find(|(e, _)| e == entry);
        assert!(hit.is_some(), "entry {entry:#x} 应在产品 EXTENT_ENDS");
        assert_eq!(hit.unwrap().1, *end, "extent end {entry:#x}");
        assert_eq!(end - entry, *size, "size {entry:#x}");
        // ret 形态抽查（bare ret 仅 AHtc/AOws 体）。
        if *entry == FN_THUNDER_CLAP {
            assert_eq!(ret, "ret", "AHtc/AOws 体 bare ret");
        }
    }
    // tail443 十一体：flag_getters 表与三挂 Buff 体全位对拍。
    let p443 = parse_probe_bodies(&load_lf(TAIL443_PROBE));
    assert_eq!(p443.len(), 11, "tail443 BODIES 十一体");
    for (entry, end, size, insns, _ret, sha, _name) in &p443 {
        if let Some(g) = FLAG_GETTERS.iter().find(|g| g.addr == *entry) {
            assert_eq!(g.size, *size, "flag getter {} size", g.four_cc);
            assert_eq!(g.insns, *insns, "flag getter {} insns", g.four_cc);
            assert_eq!(g.sha, sha, "flag getter {} sha", g.four_cc);
            assert_eq!(end - entry, *size);
        } else if *entry == ABLO_FLAG_GETTER {
            assert_eq!(*size, 36);
            assert_eq!(*insns, 10);
            assert_eq!(ABLO_FLAG_GETTER_SHA, sha);
        } else {
            // 三挂 Buff 体入口在产品常量。
            assert!(
                [*entry] == [FN_BUFF_AHTC]
                    || [*entry] == [FN_BUFF_AOWS]
                    || [*entry] == [FN_BUFF_AUFN],
                "entry {entry:#x} 应为挂 Buff 体"
            );
        }
    }
}

#[test]
fn s3_death_coil_summary_pins_and_model() {
    let s = load_lf(TAIL440_SUMMARY);
    // Q4 站点值→产品常量（摘要行机械解析）。
    assert_eq!(
        summary_value(&s, "Q4.table.load"),
        "mov ecx, 0x6fa17dc4 [b9c47da16f]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.judge"),
        "call 0x6f5c5210 [e806dd0000]"
    );
    assert_eq!(
        summary_value(&s, "Q4.dtmask.40000"),
        "mov dword ptr [ebp - 0x88], 0x40000 [c78578ffffff00000400]"
    );
    assert_eq!(
        summary_value(&s, "Q4.key.misc"),
        "mov edx, 0x6f951b14 [ba141b956f]"
    );
    assert_eq!(
        summary_value(&s, "Q4.key.ethereal"),
        "push 0x6f9c934c [684c939c6f]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.keyval"),
        "call 0x6f02a4b0 [e8712fa7ff]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.div"),
        "call 0x6f052af0 [e87fb5a9ff]"
    );
    assert_eq!(
        summary_value(&s, "Q4.div.bssoperand"),
        "push 0x6fbb81dc [68dc81bb6f]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.apply"),
        "call 0x6f5cbbc0 [e816450100]"
    );
    assert_eq!(
        summary_value(&s, "Q4.stackobj.vtable"),
        "mov dword ptr [ebp - 0x98], 0x6f952f7c [c78568ffffff7c2f956f]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.getter8930"),
        "call 0x6f3f8930 [e82a13e4ff]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.5c6520"),
        "call 0x6f5c6520 [e8fcee0000]"
    );
    assert_eq!(
        summary_value(&s, "Q4.seh.scope"),
        "push 0x6f91880e [680e88916f]"
    );
    assert_eq!(
        summary_value(&s, "Q4.call.cookie"),
        "call 0x6f771125 [e83e9a1b00]"
    );
    // 体入口 join（EXTENT_ENDS 已在 S2 全位核，此处核入口常量）。
    assert_eq!(FN_DEATH_COIL, 0x6F5B_74B0);
    // T1 判定表钉（摘要含 Unicode −；产品表用 ASCII 负号同值）。
    assert!(s.contains("T1.judge.table  0x6fa17dc4 = [−1,1,0,1,−1,0,−1,0]"));
    assert_eq!(DEATH_COIL_TABLE, [-1, 1, 0, 1, -1, 0, -1, 0]);
    // Q4 三支语义手推（站点随注）：
    // kind=-1：0x6f052af0 除法（除数 BSS 运行期·无取负）→ [ebp-0x40]。
    assert_eq!(death_coil_amount(-1, 400.0, 1, false, 1.66, 2.0), 200.0);
    // kind=+1 非虚无：0x6f5b7557 原值 xor 取负。
    assert_eq!(death_coil_amount(1, 400.0, 1, false, 1.66, 2.0), -400.0);
    // kind=+1 虚无（vt42c 非零＋[+0x158]>0）：0x6f02a4b0 串键→0x6f0527e0 乘→xor 取负。
    // bonus=2.0 走软乘指数合成臂＝精确 800（1.66 软乘截断式非 IEEE 形态不入向量）。
    assert_eq!(death_coil_amount(1, 400.0, 1, true, 2.0, 2.0), -800.0);
    // kind=0：jne 0x6f5b7576 直落（原值）。
    assert_eq!(death_coil_amount(0, 400.0, 1, false, 1.66, 2.0), 400.0);
    // 真值 join：vt+0x42c 返值由 flag_getters AUdc 微体供（0x1）。
    assert_eq!(vt42c_slot("AUdc"), Some(0x6F5D_C650));
    // 产品常量↔摘要 imm 值 join。
    assert_eq!(DEATH_COIL_DT_BITMASK, 0x4_0000);
    assert_eq!(KEY_MISC, 0x6F951_B14);
    assert_eq!(KEY_ETHEREAL_HEAL_BONUS, 0x6F9C_934C);
    assert_eq!(FN_STR_KEY_VALUE, 0x6F02_A4B0);
    assert_eq!(FN_SOFT_DIV, 0x6F05_2AF0);
    assert_eq!(FN_SOFT_MUL, 0x6F05_27E0);
    assert_eq!(DEATH_COIL_DIVISOR_BSS, 0x6FBB_81DC);
    assert_eq!(FN_APPLY_5CBBC0, 0x6F5C_BBC0);
    assert_eq!(STACKOBJ_VTABLE, 0x6F952_F7C);
    assert_eq!(FN_WIDGET_GETTER, 0x6F3F_8930);
    assert_eq!(FN_TARGET_REF, 0x6F5C_6520);
    assert_eq!(DEATH_COIL_SEH_SCOPE, 0x6F91_880E);
    assert_eq!(FN_COOKIE_CHECK, 0x6F77_1125);
    assert_eq!(FN_TARGET_KIND, 0x6F5C_5210);
    // 判定核复用：同核异表（神圣之光 0x6fa17da4 vs 死亡缠绕 0x6fa17dc4）。
    assert_ne!(HOLY_BOLT_TABLE, DEATH_COIL_TABLE);
    assert_eq!(target_kind(&DEATH_COIL_TABLE, true, false, false), -1);
    assert_eq!(target_kind(&DEATH_COIL_TABLE, false, false, true), 1);
    // 动作序真字节形态。
    assert_eq!(DEATH_COIL_STEPS.len(), 14);
    let _ = (FN_STACKOBJ_CTOR, FN_STACKOBJ_DTOR); // 栈对象两站（转录承载）
}

#[test]
fn s4_frost_nova_summary_pins_and_model() {
    let s = load_lf(TAIL440_SUMMARY);
    // Q6 站点值→产品常量。
    assert_eq!(
        summary_value(&s, "Q6.call.dataB"),
        "call 0x6f3f7470 [e85b99e8ff]"
    );
    assert_eq!(summary_value(&s, "Q6.flag0x40.push"), "push 0x40 [6a40]");
    assert_eq!(
        summary_value(&s, "Q6.call.ctor685690"),
        "call 0x6f685690 [e85f7b1100]"
    );
    assert_eq!(
        summary_value(&s, "Q6.call.target120"),
        "call dword ptr [eax + 0x120] [ff9020010000]"
    );
    assert_eq!(
        summary_value(&s, "Q6.call.pred1"),
        "call 0x6f66e870 [e8a30d1000]"
    );
    assert_eq!(
        summary_value(&s, "Q6.call.pred2"),
        "call 0x6f67c450 [e877e91000]"
    );
    // Q8 vtable 三槽（AUfn）。
    assert_eq!(
        summary_value(&s, "Q8.vt.AUfn 0x6fa0390c vt+0x424"),
        "[0x6fa03d30]=0x6f56da80"
    );
    assert_eq!(
        summary_value(&s, "Q8.vt.AUfn 0x6fa0390c vt+0x434"),
        "[0x6fa03d40]=0x6f56a7f0"
    );
    assert_eq!(
        summary_value(&s, "Q8.vt.AUfn 0x6fa0390c vt+0x430"),
        "[0x6fa03d3c]=0x6f561b30"
    );
    // 产品 join：vt+0x424 入口/扫圆核共用槽/挂 Buff 体槽值。
    assert_eq!(FN_FROST_NOVA, 0x6F56_DA80);
    assert_eq!(FN_AOE_SCAN, 0x6F56_A7F0);
    assert_eq!(vt430_slot("AUfn"), Some(FN_BUFF_AUFN));
    // 勘正⑤：0x40 旗参被微体忽略；dt 位掩码＝vt+0x42c 返值 0x200。
    assert_eq!(FROST_NOVA_VT42C_FLAG_ARG, 0x40);
    assert_eq!(FROST_NOVA_DT_BITMASK, 0x200);
    assert_eq!(
        vt42c_slot("AUfn"),
        Some(0x6F56_D4A0),
        "AUfn 微体（mov eax,0x200）"
    );
    // 谓词计数门场景（je/jne→xor ecx,ecx／lea ecx,[eax+1]）。
    assert_eq!(frost_nova_count(true, true), 1);
    assert_eq!(frost_nova_count(false, true), 0);
    assert_eq!(frost_nova_count(true, false), 0);
    // 产品常量 join。
    assert_eq!(FN_GET_DATA_B, 0x6F3F_7470);
    assert_eq!(FN_PRED1, 0x6F66_E870);
    assert_eq!(FN_PRED2, 0x6F67_C450);
    assert_eq!(TARGET_APPLY_SLOT, 0x120);
    assert_eq!(FN_DAMAGE_DATA_CTOR, 0x6F68_5690);
}

#[test]
fn s5_thunder_clap_summary_pins_and_model() {
    let s = load_lf(TAIL440_SUMMARY);
    // Q5 站点值→产品常量。
    assert_eq!(
        summary_value(&s, "Q5.call.770120"),
        "call 0x6f770120 [e83f1c2000]"
    );
    assert_eq!(
        summary_value(&s, "Q5.bss1"),
        "mov eax, dword ptr [0x6fbb81dc] [a1dc81bb6f]"
    );
    assert_eq!(
        summary_value(&s, "Q5.bss2"),
        "mov eax, dword ptr [0x6fbb81d8] [a1d881bb6f]"
    );
    assert_eq!(
        summary_value(&s, "Q5.bss3"),
        "mov eax, dword ptr [0x6fbb823c] [a13c82bb6f]"
    );
    assert_eq!(
        summary_value(&s, "Q5.neg.xor"),
        "xor eax, 0x80000000 [3500000080]"
    );
    assert_eq!(
        summary_value(&s, "Q5.call.vt434"),
        "call dword ptr [eax + 0x434] [ff9034040000]"
    );
    // Q8 vtable：AHtc/AOws vt+0x428 共用 0x6f56e410；AHtc vt+0x434/0x430。
    assert_eq!(
        summary_value(&s, "Q8.vt.AHtc 0x6fa040c8 vt+0x428"),
        "[0x6fa044f0]=0x6f56e410"
    );
    assert_eq!(
        summary_value(&s, "Q8.vt.AOws 0x6fa04514 vt+0x428"),
        "[0x6fa0493c]=0x6f56e410"
    );
    assert_eq!(
        summary_value(&s, "Q8.vt.AHtc 0x6fa040c8 vt+0x434"),
        "[0x6fa044fc]=0x6f56a7f0"
    );
    assert_eq!(
        summary_value(&s, "Q8.vt.AHtc 0x6fa040c8 vt+0x430"),
        "[0x6fa044f8]=0x6f562000"
    );
    // T3 BSS 无文件初值（四槽）。
    assert!(s.contains("T3.bss.6fbb81dc  BSS 无文件初值"));
    assert!(s.contains("T3.bss.6fbb81d8  BSS 无文件初值"));
    assert!(s.contains("T3.bss.6fbb823c  BSS 无文件初值"));
    // 产品 join。
    assert_eq!(FN_THUNDER_CLAP, 0x6F56_E410);
    assert_eq!(FN_BIG_STACK_CALL, 0x6F77_0120);
    assert_eq!(THUNDER_CLAP_EDX_CONST, 0x12C);
    assert_eq!(TC_BSS_1, 0x6FBB_81DC);
    assert_eq!(TC_BSS_2, 0x6FBB_81D8);
    assert_eq!(TC_BSS_3, 0x6FBB_823C);
    assert_eq!(TC_ONE_F_BITS, 0x3F80_0000);
    assert_eq!(THUNDER_CLAP_SCAN_COUNT, 1);
    assert_eq!(vt430_slot("AHtc"), Some(FN_BUFF_AHTC));
    // 大栈参 7 参形态（push/sub 组合栈序：(Area, −BSS3, BSS2, BSS1, BSS1, 1.0f, 1)）。
    let args = thunder_clap_stack_args(300.0, 2.5, 1.5, 0.75);
    assert_eq!(args.len(), 7);
    assert_eq!(args[1].to_bits(), (-0.75f32).to_bits());
    assert_eq!(args[5].to_bits(), TC_ONE_F_BITS);
    assert_eq!(args[6], 1.0);
}

#[test]
fn s6_launcher_shells_core_summary_pins() {
    let s = load_lf(TAIL440_SUMMARY);
    // Q1 站序（发射体 13 条）。
    assert_eq!(
        summary_value(&s, "Q1.call.levelcore"),
        "call 0x6f5e38f0 [e8f2540700]"
    );
    assert_eq!(
        summary_value(&s, "Q1.call.missile"),
        "call 0x6f56ea20 [e817060000]"
    );
    assert!(s.contains("Q1 站序: 0x6f56e3f9 call 0x6f5e38f0（栈参1→eax）; 0x6f56e404 call 0x6f56ea20（push eax＋push [ebp+8]）"));
    // Q2 弹道核关键站。
    assert_eq!(
        summary_value(&s, "Q2.seh.scope"),
        "push 0x6f91090e [680e09916f]"
    );
    assert_eq!(
        summary_value(&s, "Q2.cookie.load"),
        "mov eax, dword ptr [0x6fb6a774] [a174a7b66f]"
    );
    assert_eq!(
        summary_value(&s, "Q2.src.hero9c"),
        "mov ecx, dword ptr [edi + 0x9c] [8b8f9c000000]"
    );
    assert_eq!(
        summary_value(&s, "Q2.call.launch"),
        "call 0x6f580c90 [e8a8200100]"
    );
    assert!(s.contains(
        "Q2.launch.params  尾六参 push 序 owner,[edi+0x34],edi,&[ebp-0x4c],&[ebp-0xf0],&[ebp-0xd0]"
    ));
    // Q3 薄壳孪生对（mnemonic/op_str 逐条全同·字节差仅 rel32）。
    assert!(s.contains("Q3.twins.isomorphic  mnemonic/op_str 逐条全同（两壳同调 0x6f56ea20，字节差仅 rel32·sha 已钉）"));
    // Q7 caller 普查：弹道核恰 3 站（全落三壳/发射体）；六体零站。
    assert_eq!(
        summary_value(&s, "Q7.caller.ea20"),
        "['0x6f56e3b8', '0x6f56e3d8', '0x6f56e404']"
    );
    assert_eq!(CORE_E8_SITES, [0x6F56_E3B8, 0x6F56_E3D8, 0x6F56_E404]);
    for key in [
        "Q7.caller.zero.6f56e3f0",
        "Q7.caller.zero.6f56e3b0",
        "Q7.caller.zero.6f56e3d0",
        "Q7.caller.zero.6f5b74b0",
        "Q7.caller.zero.6f56e410",
        "Q7.caller.zero.6f56da80",
    ] {
        assert_eq!(summary_value(&s, key), "0 站");
    }
    // Q9 勘正候选四裁定：方向单向（弹道核无回指三壳/发射体）。
    assert!(s.contains("Q9.direction.oneway  弹道核 16 个 E8/E9 目标中无回指三壳/发射体"));
    assert!(LAUNCHER_CALLS_CORE);
    // 产品 join。
    assert_eq!(FN_MISSILE_LAUNCHER, 0x6F56_E3F0);
    assert_eq!(FN_MISSILE_SHELL_A, 0x6F56_E3B0);
    assert_eq!(FN_MISSILE_SHELL_B, 0x6F56_E3D0);
    assert_eq!(FN_MISSILE_CORE, 0x6F56_EA20);
    assert_eq!(FN_LEVEL_RECORD, 0x6F5E_38F0);
    assert_eq!(CORE_SEH_SCOPE, 0x6F91_090E);
    assert_eq!(CORE_COOKIE_SLOT, 0x6FB6_A774);
    assert_eq!(CORE_STUN_OFF, 0x9C);
    assert_eq!(FN_LAUNCH_580C90, 0x6F58_0C90);
    // CORE_VT42C_SITE＝探针源 Q2.call.vt42c 站钉（0x6f56eb0f）。
    let probe = load_lf(TAIL440_PROBE);
    assert!(
        probe.contains("0x6F56EB0F, \"call\", \"[eax + 0x42c]\""),
        "探针源弹道核 vt+0x42c 站 0x6f56eb0f 钉"
    );
    assert_eq!(CORE_VT42C_SITE, 0x6F56_EB0F);
}

#[test]
fn s7_flag_getters_micro_bodies_and_slot_tables() {
    let s = load_lf(TAIL443_SUMMARY);
    // Q4 微体形（八行逐条）。
    assert_eq!(summary_value(&s, "Q4.micro.ANfb"), "mov eax,0x100; ret");
    assert_eq!(summary_value(&s, "Q4.micro.AUfn"), "mov eax,0x200; ret");
    assert_eq!(summary_value(&s, "Q4.micro.AHtb"), "mov eax,0x8000; ret");
    assert_eq!(
        summary_value(&s, "Q4.micro.AHtcAOws"),
        "mov eax,0x8000; ret"
    );
    assert_eq!(summary_value(&s, "Q4.micro.AUdc"), "mov eax,0x1; ret");
    assert_eq!(summary_value(&s, "Q4.micro.AHhb"), "mov eax,0x1; ret");
    assert_eq!(summary_value(&s, "Q4.micro.AOcl"), "xor eax,eax; ret");
    assert!(s.contains("Q4.twins.bytes  AHtb≡AHtc/AOws 微体·AUdc≡AHhb 微体（字节级同构）"));
    // Q5 槽值表全对拍（vt+0x42c 15 行 16 类语义＋AHbz 继承基类槽）。
    assert_eq!(summary_value(&s, "Q5.vt42c.AHbz"), "0x6f3dccc0");
    for (cc, want) in VT42C_SLOT_TABLE {
        let key = format!("Q5.vt42c.{cc}");
        let got = summary_value(&s, &key);
        let want_hex = format!("{want:#x}");
        assert_eq!(got.to_ascii_lowercase(), want_hex, "vt+0x42c slot {cc}");
    }
    // vt+0x430 九行全对拍。
    for (cc, want) in VT430_SLOT_TABLE {
        let key = format!("Q5.vt430.{cc}");
        let got = summary_value(&s, &key);
        let want_hex = format!("{want:#x}");
        assert_eq!(got.to_ascii_lowercase(), want_hex, "vt+0x430 slot {cc}");
    }
    // 短界越界观察（三类）。
    assert_eq!(summary_value(&s, "Q5.short.ANfb430"), "0x73694d43='CMis'");
    assert_eq!(summary_value(&s, "Q5.short.AUdc430"), "0x69624143='CAbi'");
    assert_eq!(summary_value(&s, "Q5.short.AEbl42c"), "0x69624143='CAbi'");
    // Ablo 特例真字节（S 站四行）。
    assert_eq!(
        summary_value(&s, "S.6f4050e0.6f4050e0"),
        "test dword ptr [ecx + 0x20], 0x100000 [f7412000001000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4050e0.6f4050ee"),
        "push 0xd01c2 [68c2010d00]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4050e0.6f4050f3"),
        "push 0x6fb593a0 [68a093b56f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4050e0.6f4050f8"),
        "add ecx, 0x124 [81c124010000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4050e0.6f4050fe"),
        "call 0x6f043700 [e8fde5c3ff]"
    );
    // 产品 join。
    assert_eq!(ABLO_BIT20_MASK, 0x10_0000);
    assert_eq!(ABLO_EVENT_CODE, 0xD01C2);
    assert_eq!(ABLO_SUBSCRIBE_TABLE, 0x6FB5_93A0);
    assert_eq!(ABLO_SELF_OFF, 0x124);
    assert_eq!(FN_EVENT_SUBSCRIBE, 0x6F04_3700);
    // Ablo 门场景（jne 0x6f405103 非零直落 ret／零支订阅）。
    assert_eq!(ablo_flag_outcome(0x10_0000), AbloFlagOutcome::Bit20Set);
    assert_eq!(ablo_flag_outcome(0), AbloFlagOutcome::Subscribe);
    // Q6 caller 普查：11 体全零站（纯 vt 间接形）。
    for entry in [
        "6f4050e0", "6f4bf1d0", "6f561b30", "6f561d10", "6f562000", "6f56d490", "6f56d4a0",
        "6f56d4b0", "6f56d4c0", "6f5dc650", "6f5dc660",
    ] {
        assert_eq!(summary_value(&s, &format!("Q6.zero.{entry}")), "0 站");
    }
}

#[test]
fn s8_buff_apply_bodies_matrix() {
    let s = load_lf(TAIL443_SUMMARY);
    // AHtc 体真字节站序（S 站逐条）。
    assert_eq!(
        summary_value(&s, "S.6f562000.6f562013"),
        "call 0x6f5e38f0 [e8d8180800]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f56205d"),
        "ucomiss xmm0, dword ptr [0x6fbb81d4] [0f2e05d481bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f562074"),
        "call 0x6f3cdc00 [e887bbe6ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f562082"),
        "call 0x6f3f74d0 [e84954e9ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f56208f"),
        "xor eax, 0x80000000 [3500000080]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f56209b"),
        "call 0x6f3f7530 [e89054e9ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f5620a9"),
        "xor eax, 0x80000000 [3500000080]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f5620b3"),
        "call 0x6f57b8f0 [e838980100]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f5620bb"),
        "call 0x6f46f440 [e880d3f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f5620d8"),
        "call dword ptr [edx + 0x358] [ff9258030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f5620e7"),
        "call 0x6f54fb00 [e814dafeff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f56211c"),
        "call dword ptr [edx + 0x354] [ff9254030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f562000.6f562125"),
        "call 0x6f46e090 [e866bff0ff]"
    );
    // AOws 站序。
    assert_eq!(
        summary_value(&s, "S.6f561d10.6f561d91"),
        "call 0x6f511f10 [e87a01fbff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561d10.6f561dbf"),
        "call dword ptr [edx + 0x360] [ff9260030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561d10.6f561dce"),
        "call 0x6f483a10 [e83d1cf2ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561d10.6f561dfb"),
        "call dword ptr [edx + 0x358] [ff9258030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561d10.6f561e04"),
        "call 0x6f46e090 [e887c2f0ff]"
    );
    // AUfn 站序。
    assert_eq!(
        summary_value(&s, "S.6f561b30.6f561bae"),
        "call 0x6f4b8db0 [e8fd71f5ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561b30.6f561bce"),
        "call dword ptr [edx + 0x360] [ff9260030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561b30.6f561bdd"),
        "call 0x6f483890 [e8ae1cf2ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561b30.6f561bfe"),
        "call dword ptr [edx + 0x35c] [ff925c030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f561b30.6f561c07"),
        "call 0x6f46e090 [e884c4f0ff]"
    );
    // 四体四形槽位矩阵（Ablo 行＝R442 已档 0x6f49c530 同形）。
    assert_eq!(BUFF_APPLY_MATRIX.len(), 4);
    assert_eq!(
        BUFF_APPLY_MATRIX[0],
        ("AHtc", 0x6F57_B8F0, 0x358, 0x6F54_FB00, 0x354, 0x6F46_E090)
    );
    assert_eq!(
        BUFF_APPLY_MATRIX[1],
        ("AOws", 0x6F51_1F10, 0x360, 0x6F48_3A10, 0x358, 0x6F46_E090)
    );
    assert_eq!(
        BUFF_APPLY_MATRIX[2],
        ("AUfn", 0x6F4B_8DB0, 0x360, 0x6F48_3890, 0x35C, 0x6F46_E090)
    );
    assert_eq!(
        BUFF_APPLY_MATRIX[3],
        ("Ablo", 0x6F4B_8CC0, 0x358, 0x6F48_2D50, 0x35C, 0x6F46_E090)
    );
    // 三体 extent join（tail443 BODIES·S2 已全位核，此处 join 产品常量）。
    assert_eq!(FN_BUFF_AHTC, 0x6F56_2000);
    assert_eq!(FN_BUFF_AOWS, 0x6F56_1D10);
    assert_eq!(FN_BUFF_AUFN, 0x6F56_1B30);
    assert_eq!(vt430_slot("AOws"), Some(FN_BUFF_AOWS));
    // vtable 短界越界观察 join。
    assert_eq!(VTABLE_SHORT_BOUNDS.len(), 3);
    let _ = &ABLO_FLAG_GETTER;
}
