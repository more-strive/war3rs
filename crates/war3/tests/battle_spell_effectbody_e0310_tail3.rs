//! U-S20 第八批效果面消费（E-0310 增补七＝BATTLE-TAIL442-EV R442 沿留四体；DOTA-SPECEFF8-W
//! 写码窗，2026-12-17；纯消费，零 REA job）。
//!
//! 权威面＝`docs/evidence/e0310.md` 增补七（12 体转录·caller 普查·勘正候选②③④）。
//! 验收向量＝`battle-tail442-ev.txt` 180/180（12,007B·sha256 `46305c48…`＝增补七登记）。
//! 模型来源＝探针源 `evidence/parsers/probe_battle_tail442_ev.py`（BODIES extent/sha
//! 全值机械解析）＋逐指令转录（`.local/battle-tail440-ev/body_*.txt`·不入仓·站点随注）。
//! **钉值机械引用／模型逐句转录**：每节先解析摘要/探针源钉值行（期望值与输入值绝不取
//! 自本实现），再对产品常量做位型断言；场景期望自转录逐句手推。产品面＝
//! `effect::class_effects` 第八批四体（直线波核/AOsh-AUcs 两壳/跳链核）。
//!
//! 与 `battle_spell_effectbody_e0310_tail2`（第七批套件）共用同一权威摘要；本套件承载
//! 第七批沿留「四体显式沿留」的消费翻面（S2：12 体全在库）。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;

use war3::world_runtime::spell::effect::aoe_scan::{FN_GET_AREA, FN_GET_DATA_A};
use war3::world_runtime::spell::effect::class_effects::{
    jump_bss_pick, jump_lga_hit, jump_misc_gate, jump_negate_on_flag, jump_slot_patch,
    shell_fixed_forward, shell_point_forward, wave_flag_word, wave_select_pair, BATCH8_EXTENTS,
    EXTENT_ENDS, FN_COMPACT_10C3C0, FN_DIST_MISC_76D960, FN_DUAL_TABLE_HANDLE, FN_EMIT_4A79B0,
    FN_GET_DATA_C, FN_GET_DATA_D, FN_JUMP_CORE, FN_POSITION_EXTRACT, FN_POS_EMIT_6320B0,
    FN_REF_INC_1B9690, FN_SHELL_FIXED, FN_SHELL_POINT, FN_SLOT_ALLOC_3244A0, FN_SOFT_SUB,
    FN_TARGET_NEW_3FA4A0, FN_WAVE_CORE, JUMP_BSS_PICK_A, JUMP_BSS_PICK_B, JUMP_CORE_VT42C_SITES,
    JUMP_DOT25_ADDR, JUMP_DOT25_BITS, JUMP_EXTERNAL_SITE, JUMP_MISC_GATE_SITES,
    JUMP_REFCOUNT_SITES, JUMP_SEH_SCOPE, JUMP_SEH_STATE, JUMP_SLOT_FIELD_OFFS, JUMP_SLOT_STRIDE,
    JUMP_TARGET_DISPATCH_SLOT, JUMP_VT348_SLOT, LGA_FIELD_OFFS, LGA_PLUS_TAG, LGA_TAG_CMP_OFF,
    OBJ_I158_OFF, SHELL_VT_SITES, TARGET_VT2D0_SLOT, WAVE_ARCH_INIT, WAVE_BSS_8C14,
    WAVE_BUFF_STACK_EBP, WAVE_CALLER_SITES, WAVE_ENUM_TAIL_6C10, WAVE_ENUM_TAIL_6CC0,
    WAVE_FETCH_ORDER, WAVE_FLAG_KEEP_MASK, WAVE_FLAG_SET_BITS, WAVE_FLAG_WORD_OFF,
    WAVE_GETTER_A1_ORIGIN_EBP, WAVE_GETTER_A2_MINS_EBP, WAVE_GETTER_A3_DATAC_EBP,
    WAVE_GETTER_STACK_ARGS, WAVE_INT2F_ADDR, WAVE_INT2F_BITS, WAVE_LEVEL_OFF, WAVE_SEH_SCOPE,
    WAVE_SEH_STATE, WIDGET_POS_SLOT,
};
use war3::world_runtime::spell::effect::effect_body::{
    CORE_COOKIE_SLOT, DEATH_COIL_DIVISOR_BSS, FN_GET_DATA_B, FN_STACKOBJ_CTOR, FN_STACKOBJ_DTOR,
    FN_STR_KEY_VALUE, KEY_ETHEREAL_HEAL_BONUS, KEY_MISC, STACKOBJ_VTABLE,
};
use war3::world_runtime::spell::effect::flag_getters::{vt430_slot, VT42C_SLOT_TABLE};

const TAIL442_SUMMARY: &str = "evidence/summaries/battle-tail442-ev.txt";
const TAIL442_SUMMARY_SHA256: &str =
    "46305c487719061557a01697f9cdb2ace3bc5704c3eaf402aab267084cc68350";
const TAIL442_PROBE: &str = "evidence/parsers/probe_battle_tail442_ev.py";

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

/// 摘要行取值：`[PASS] <key>  <value>`。
fn summary_value(text: &str, key: &str) -> String {
    let needle = format!("[PASS] {key}  ");
    text.lines()
        .find(|l| l.starts_with(&needle))
        .unwrap_or_else(|| panic!("summary line missing: {key}"))[needle.len()..]
        .trim()
        .to_string()
}

/// 探针源 `BODIES` 表解析（条目跨行·分段合并）：`(entry, end, size, insns, ret, sha, name)`。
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

fn flatten((entry, rest): (u32, String)) -> (u32, u32, u32, u32, String, String, String) {
    fn quoted(rest: &str, key: &str) -> String {
        let idx = rest.find(key).unwrap_or_else(|| panic!("{key}"));
        let after = &rest[idx + key.len()..];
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
fn s1_summary_load_with_pinned_sha() {
    assert_eq!(
        sha_hex(&sha256(load_lf(TAIL442_SUMMARY).as_bytes())),
        TAIL442_SUMMARY_SHA256
    );
    assert!(load_lf(TAIL442_SUMMARY).contains("TOTAL 180 checks: 180 PASS / 0 FAIL"));
    let src = load_lf(TAIL442_PROBE);
    assert!(
        src.contains("GAME_DLL_SHA256") && src.contains("S0.Game.sha256"),
        "探针基准身份引用在场"
    );
}

#[test]
fn s2_probe_bodies_twelve_all_in_product() {
    // 第八批翻面：tail442 BODIES 12 体全部在库（第七批 EXTENT_ENDS 8＋第八批 BATCH8_EXTENTS 4）。
    let bodies = parse_probe_bodies(&load_lf(TAIL442_PROBE));
    assert_eq!(bodies.len(), 12, "tail442 BODIES 十二体");
    let mut product_tables: Vec<(u32, u32)> = Vec::new();
    product_tables.extend(EXTENT_ENDS.iter().copied());
    product_tables.extend(BATCH8_EXTENTS.iter().copied());
    for (entry, end, size, _insns, _ret, _sha, _name) in &bodies {
        assert_eq!(end - entry, *size, "size {entry:#x}");
        let hit = product_tables
            .iter()
            .find(|(e, _)| e == entry)
            .unwrap_or_else(|| panic!("body {entry:#x} 不在任何产品 extent 表"));
        assert_eq!(hit.1, *end, "extent end {entry:#x}");
    }
    assert_eq!(product_tables.len(), 12, "产品 extent 表合计 12 行零重复");
    // 摘要四体 extent 行抽查（机械值）。
    let s = load_lf(TAIL442_SUMMARY);
    assert_eq!(
        summary_value(&s, "Q0.extent.6f4efba0"),
        "[0x6f4efba0,0x6f4effc4) 1060B/326条"
    );
    assert_eq!(
        summary_value(&s, "Q0.extent.6f4c4d00"),
        "[0x6f4c4d00,0x6f4c4f93) 659B/215条"
    );
    assert_eq!(
        summary_value(&s, "Q0.extent.6f4eda00"),
        "[0x6f4eda00,0x6f4eda14) 20B/8条"
    );
    assert_eq!(
        summary_value(&s, "Q0.extent.6f4edac0"),
        "[0x6f4edac0,0x6f4edb10) 80B/34条"
    );
    // ret 形抽查（body transcript 首尾对合）。
    assert_eq!(summary_value(&s, "Q0.retform.6f4efba0"), "ret 0xc");
    assert_eq!(summary_value(&s, "Q0.retform.6f4c4d00"), "ret 0xc");
    assert_eq!(summary_value(&s, "Q0.retform.6f4eda00"), "ret 8");
    assert_eq!(summary_value(&s, "Q0.retform.6f4edac0"), "ret 4");
}

#[test]
fn s3_wave_core_pins_and_joins() {
    let s = load_lf(TAIL442_SUMMARY);
    // 波核 S 站序（20 站）。
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efbe3"),
        "call dword ptr [edx + 0xb8] [ff92b8000000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efbeb"),
        "call 0x6f03b720 [e830bbb4ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efc0b"),
        "call 0x6f3f74d0 [e8c078f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efc19"),
        "call 0x6f3f6920 [e8026df0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efc74"),
        "mov edx, 0x6fbe8c14 [ba148cbe6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efe00"),
        "movd xmm0, dword ptr [0x6fa4a5d4] [660f6e05d4a5a46f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efe67"),
        "mov dword ptr [ebp - 0xb8], 0x6f952f7c [c78548ffffff7c2f956f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4efe83"),
        "call 0x6f051310 [e88814b6ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff04"),
        "call 0x6f3f7470 [e86775f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff12"),
        "call 0x6f3f7410 [e8f974f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff20"),
        "call 0x6f3f7530 [e80b76f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff3e"),
        "call 0x6f3f6c10 [e8cd6cf0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff48"),
        "call dword ptr [eax + 0x2d0] [ff90d0020000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff77"),
        "call dword ptr [esi + 0x42c] [ff962c040000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4eff98"),
        "call dword ptr [eax + 0x430] [ff9030040000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efba0.6f4effab"),
        "call 0x6f050a40 [e8900ab6ff]"
    );
    // Q15 常量行。
    assert_eq!(summary_value(&s, "Q15.int2f"), "0x6fa4a5d4=0xfffe7961");
    assert_eq!(summary_value(&s, "Q15.bss.6fbe8c14"), "BSS 无文件初值");
    // 产品 join。
    assert_eq!(FN_WAVE_CORE, 0x6F4E_FBA0);
    assert_eq!(WIDGET_POS_SLOT, 0xB8);
    assert_eq!(FN_POSITION_EXTRACT, 0x6F03_B720);
    assert_eq!(FN_GET_DATA_C, 0x6F3F_74D0);
    assert_eq!(FN_GET_DATA_D, 0x6F3F_7530);
    assert_eq!(FN_GET_AREA, 0x6F3F_6920);
    assert_eq!(FN_GET_DATA_A, 0x6F3F_7410);
    assert_eq!(FN_GET_DATA_B, 0x6F3F_7470);
    assert_eq!(WAVE_LEVEL_OFF, 0x50);
    assert_eq!(WAVE_BSS_8C14, 0x6FBE_8C14);
    assert_eq!(FN_SOFT_SUB, 0x6F05_28B0);
    assert_eq!(WAVE_INT2F_ADDR, 0x6FA4_A5D4);
    assert_eq!(WAVE_INT2F_BITS, 0xFFFE_7961);
    assert_eq!(STACKOBJ_VTABLE, 0x6F952_F7C);
    assert_eq!(FN_STACKOBJ_CTOR, 0x6F05_1310);
    assert_eq!(FN_STACKOBJ_DTOR, 0x6F05_0A40);
    assert_eq!(WAVE_ENUM_TAIL_6CC0, 0x6F3F_6CC0);
    assert_eq!(WAVE_ENUM_TAIL_6C10, 0x6F3F_6C10);
    assert_eq!(TARGET_VT2D0_SLOT, 0x2D0);
    assert_eq!(FN_POS_EMIT_6320B0, 0x6F63_20B0);
    assert_eq!(FN_DIST_MISC_76D960, 0x6F76_D960);
    assert_eq!(FN_COMPACT_10C3C0, 0x6F10_C3C0);
    assert_eq!(WAVE_SEH_SCOPE, 0x6F90_2F9E);
    assert_eq!(CORE_COOKIE_SLOT, 0x6FB6_A774);
    // 五列取值序表与单源一致。
    assert_eq!(
        WAVE_FETCH_ORDER,
        [
            ("DataC", FN_GET_DATA_C, 0x6F4E_FC0B),
            ("Area", FN_GET_AREA, 0x6F4E_FC19),
            ("DataB", FN_GET_DATA_B, 0x6F4E_FF04),
            ("DataA", FN_GET_DATA_A, 0x6F4E_FF12),
            ("DataD", FN_GET_DATA_D, 0x6F4E_FF20),
        ]
    );
}

#[test]
fn s4_shell_pins_and_models() {
    let s = load_lf(TAIL442_SUMMARY);
    // 固定转发壳 S 站。
    assert_eq!(
        summary_value(&s, "S.6f4eda00.6f4eda0b"),
        "call 0x6f4efba0 [e890210000]"
    );
    // 目标点版 S 站。
    assert_eq!(
        summary_value(&s, "S.6f4edac0.6f4edad9"),
        "call dword ptr [eax + 0xb8] [ff90b8000000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4edac0.6f4edae1"),
        "call 0x6f03b720 [e83adcb4ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4edac0.6f4edb03"),
        "call 0x6f4efba0 [e898200000]"
    );
    // Q13 波核 caller 普查 4 站。
    assert_eq!(
        summary_value(&s, "Q13.wave4"),
        "['0x6f4eda0b', '0x6f4eda61', '0x6f4edab1', '0x6f4edb03']"
    );
    // Q14 两壳 vtable 槽站。
    assert_eq!(
        summary_value(&s, "Q14.vt.AOsh vt+0x418"),
        "[0x6f9dca28]=0x6f4eda00"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.AUcs vt+0x418"),
        "[0x6f9c5ab0]=0x6f4eda00"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.AOsh vt+0x424"),
        "[0x6f9dca34]=0x6f4edac0"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.AUcs vt+0x424"),
        "[0x6f9c5abc]=0x6f4edac0"
    );
    // 产品 join。
    assert_eq!(FN_SHELL_FIXED, 0x6F4E_DA00);
    assert_eq!(FN_SHELL_POINT, 0x6F4E_DAC0);
    assert_eq!(SHELL_VT_SITES.len(), 4);
    // 模型向量（body 逐句手推）：
    // 固定转发＝第 3 参恒 0（push 0 先行）。
    assert_eq!(shell_fixed_forward(7, 9), (7, 9, 0));
    // 目标点版：null 守卫（je epilogue 0x6f4edb08）→ None；非空 →（全量 12B, 尾 8B, 目标）。
    assert_eq!(shell_point_forward(0, [1, 2, 3]), None);
    assert_eq!(
        shell_point_forward(0x77, [4, 5, 6]),
        Some(([4, 5, 6], [5, 6], 0x77))
    );
}

#[test]
fn s5_wave_flag_and_select_models() {
    // 旗字变换（站 0x6f4efedc and 0xffff0fff → 0x6f4efee1 or 0x10000 → 0x6f4efee6 写回 a1 槽）。
    assert_eq!(wave_flag_word(0x0002_3000), 0x0003_0000);
    assert_eq!(wave_flag_word(0), 0x0001_0000);
    // 全 1 入参：bit16 已置位＝OR 无变化（机械验算 0xFFFF_FFFF&0xFFFF_0FFF=0xFFFF_0FFF）。
    assert_eq!(wave_flag_word(0xFFFF_FFFF), 0xFFFF_0FFF);
    assert_eq!(WAVE_FLAG_WORD_OFF, 0x4C);
    assert_eq!(WAVE_FLAG_KEEP_MASK, 0xFFFF_0FFF);
    assert_eq!(WAVE_FLAG_SET_BITS, 0x1_0000);
    // 双选择链（站序手推·转录级选择语义）：
    // 链一：[ebp-0x4c]=5.0 vs [ebp-0x14]=7.0（5<=7 取 cand）→ 5.0；5.0 vs [ebp-0x54]=6.0
    // （5<=6 取 cand2）→ 6.0。链二：[ebp-0x50]=3.0 vs [ebp-0x10]=9.0 → 3.0；3.0 vs
    // [ebp-0x58]=4.0 → 4.0。
    assert_eq!(
        wave_select_pair([5.0, 7.0, 6.0], [3.0, 9.0, 4.0]),
        (6.0, 4.0)
    );
    // 混合路径：链一第二比较 cand2 < 当前 → 保留当前（7.0 vs 6.0 → 7.0）；链二第二比较
    // 当前 <= cand2 → 取 cand2（8.0 vs 9.5 → 9.5）。
    assert_eq!(
        wave_select_pair([8.0, 7.0, 6.0], [9.0, 8.0, 9.5]),
        (7.0, 9.5)
    );
    // int→float 惯式（movd 0xfffe7961 + cvtdq2ps）＝ -99999.0f（机械换算）。
    assert_eq!(WAVE_INT2F_BITS as i32, -99_999);
    assert_eq!((WAVE_INT2F_BITS as i32) as f32, -99_999.0);
    // 栈对象 init 六域（vt join）＋SEH 状态演进。
    assert_eq!(WAVE_ARCH_INIT[3], (-0xB8, STACKOBJ_VTABLE));
    assert_eq!(
        WAVE_ARCH_INIT,
        [
            (-0xD0, 0),
            (-0xC4, 1),
            (-0xC0, 0),
            (-0xB8, 0x6F952_F7C),
            (-0xB4, 0),
            (-0xB0, 0)
        ]
    );
    assert_eq!(WAVE_SEH_STATE, [0, 1, 2, -1]);
    // getter 12 栈参＋前三参 out 帧偏移；挂 Buff 5 栈参帧偏移序。
    assert_eq!(WAVE_GETTER_STACK_ARGS, 12);
    assert_eq!(WAVE_GETTER_A1_ORIGIN_EBP, -0xE4);
    assert_eq!(WAVE_GETTER_A2_MINS_EBP, -0x74);
    assert_eq!(WAVE_GETTER_A3_DATAC_EBP, -0x34);
    assert_eq!(WAVE_BUFF_STACK_EBP, [-0x2C, -0x1C, -0x34, -0x98, -0x20]);
    // AOsh/AUcs vt+0x430 槽值（flag_getters 表 join·体级留沿留）。
    assert_eq!(vt430_slot("AOsh"), Some(0x6F4E_BAF0));
    assert_eq!(vt430_slot("AUcs"), Some(0x6F4A_9210));
    // vt+0x42c 槽值表 join（AOcl=0x6f4bf1d0 在第七批档）。
    assert!(VT42C_SLOT_TABLE
        .iter()
        .any(|(cc, v)| *cc == "AOcl" && *v == 0x6F4B_F1D0));
}

#[test]
fn s6_jump_core_pins_and_joins() {
    let s = load_lf(TAIL442_SUMMARY);
    // 跳链核 S 站序（16 站）。
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4d31"),
        "call 0x6f3f7410 [e8da26f3ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4d5d"),
        "call 0x6f3f74d0 [e86e27f3ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4d65"),
        "mov edx, 0x6fbb81d8 [bad881bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4d6e"),
        "call 0x6f0528b0 [e83ddbb8ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4e28"),
        "call dword ptr [eax + 0x430] [ff9030040000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4e49"),
        "mov edx, 0x6f951b14 [ba141b956f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4e51"),
        "call 0x6f02a4b0 [e85a56b6ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4e9a"),
        "call dword ptr [eax + 0x42c] [ff902c040000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4ea7"),
        "xor eax, 0x80000000 [3500000080]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4ef9"),
        "call 0x6f4a79b0 [e8b22afeff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4f02"),
        "call dword ptr [eax + 0x42c] [ff902c040000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4f0d"),
        "mov eax, 0x6fbb81d8 [b8d881bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4f12"),
        "mov ecx, 0x6fbb81dc [b9dc81bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4f21"),
        "mov eax, dword ptr [0x6fb593d4] [a1d493b56f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4f2d"),
        "call dword ptr [eax + 0x348] [ff9048030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4c4d00.6f4c4f53"),
        "call dword ptr [edi + 0xa4] [ff97a4000000]"
    );
    // Q13/Q15 行。
    assert_eq!(
        summary_value(&s, "Q13.chain3"),
        "['0x6f4ac359', '0x6f4ac372', '0x6f4c5474']"
    );
    assert_eq!(
        summary_value(&s, "Q15.dot25"),
        "0x6fb593d4=0x3e800000(0.25f)"
    );
    // 产品 join。
    assert_eq!(FN_JUMP_CORE, 0x6F4C_4D00);
    assert_eq!(JUMP_SEH_SCOPE, 0x6F8F_F1C8);
    assert_eq!(JUMP_SLOT_STRIDE, 12);
    assert_eq!(JUMP_SLOT_FIELD_OFFS, [0x134, 0x138]);
    assert_eq!(LGA_PLUS_TAG, 0x2B61_676C);
    assert_eq!(LGA_PLUS_TAG.to_le_bytes(), *b"lga+");
    assert_eq!(LGA_TAG_CMP_OFF, 0x0C);
    assert_eq!(LGA_FIELD_OFFS, [0x14, 0x18]);
    assert_eq!(FN_DUAL_TABLE_HANDLE, 0x6F03_7350);
    assert_eq!(FN_REF_INC_1B9690, 0x6F1B_9690);
    assert_eq!(OBJ_I158_OFF, 0x158);
    assert_eq!(FN_TARGET_NEW_3FA4A0, 0x6F3F_A4A0);
    assert_eq!(FN_SLOT_ALLOC_3244A0, 0x6F32_44A0);
    assert_eq!(FN_EMIT_4A79B0, 0x6F4A_79B0);
    assert_eq!(JUMP_BSS_PICK_A, 0x6FBB_81D8);
    assert_eq!(JUMP_BSS_PICK_B, 0x6FBB_81DC);
    assert_eq!(DEATH_COIL_DIVISOR_BSS, 0x6FBB_81DC);
    assert_eq!(JUMP_DOT25_ADDR, 0x6FB5_93D4);
    assert_eq!(JUMP_DOT25_BITS, 0x3E80_0000);
    assert_eq!(f32::from_bits(JUMP_DOT25_BITS), 0.25);
    assert_eq!(JUMP_CORE_VT42C_SITES, [0x6F4C_4E9A, 0x6F4C_4F02]);
    assert_eq!(JUMP_TARGET_DISPATCH_SLOT, 0xA4);
    assert_eq!(JUMP_VT348_SLOT, 0x348);
    assert_eq!(JUMP_EXTERNAL_SITE, 0x6F4C_5474);
    assert_eq!(JUMP_REFCOUNT_SITES, [0x6F4C_4E8D, 0x6F4C_4F59, 0x6F4C_4F76]);
    assert_eq!(JUMP_SEH_STATE, [0, 2, 0, -1]);
    assert_eq!(
        JUMP_MISC_GATE_SITES,
        [0x6F4C_4E28, 0x6F4C_4E42, 0x6F4C_4E49, 0x6F4C_4E51]
    );
    assert_eq!(KEY_MISC, 0x6F951_B14);
    assert_eq!(KEY_ETHEREAL_HEAL_BONUS, 0x6F9C_934C);
    assert_eq!(FN_STR_KEY_VALUE, 0x6F02_A4B0);
}

#[test]
fn s7_jump_core_models() {
    // 'lga+' 三门（test esi/je → handle test/je → tag sete/cmovne/je）。
    assert!(jump_lga_hit(true, true, true));
    assert!(!jump_lga_hit(false, true, true));
    assert!(!jump_lga_hit(true, false, true));
    assert!(!jump_lga_hit(true, true, false));
    // 槽补丁（基址＝12*旧跳数；命中两域 / 未命中 -1/-1）。
    assert_eq!(jump_slot_patch(0, None), (0x134, 0x138, -1, -1));
    assert_eq!(jump_slot_patch(1, Some((-2, -3))), (0x140, 0x144, -2, -3));
    assert_eq!(jump_slot_patch(2, Some((7, 9))), (0x14C, 0x150, 7, 9));
    // 挂 Buff 门三连。
    assert!(jump_misc_gate(1, 1, 1));
    assert!(!jump_misc_gate(0, 1, 1));
    assert!(!jump_misc_gate(1, 0, 1));
    assert!(!jump_misc_gate(1, 1, 0));
    // BSS 对选择（cmove：返 0→0x6fbb81d8 / 非 0→0x6fbb81dc）。
    assert_eq!(jump_bss_pick(0), 0x6FBB_81D8);
    assert_eq!(jump_bss_pick(0x200), 0x6FBB_81DC);
    assert_eq!(jump_bss_pick(-1), 0x6FBB_81DC);
    // 取负门（getter 返非 0 → 累加值位级取负）。
    assert_eq!(jump_negate_on_flag(1, 5), 5 ^ (0x8000_0000u32 as i32));
    assert_eq!(
        jump_negate_on_flag(0x200, -7),
        (-7) ^ (0x8000_0000u32 as i32)
    );
    assert_eq!(jump_negate_on_flag(0, 5), 5);
    // 位级取负非浮点取反：5.0f（位型 0x40a00000）取负＝0xc0a00000（xor 0x80000000）。
    assert_eq!(
        jump_negate_on_flag(1, 0x40A0_0000u32 as i32),
        0xC0A0_0000u32 as i32
    );
    assert_eq!(
        f32::from_bits(jump_negate_on_flag(1, 0x40A0_0000u32 as i32) as u32),
        -5.0
    );
}
