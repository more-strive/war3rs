//! U-S20 第七批效果面消费（E-0310 增补七＝BATTLE-TAIL442-EV R442；DOTA-SPECEFF6-W
//! 续棒写码窗，2026-12-17；纯消费，零 REA job）。
//!
//! 权威面＝`docs/evidence/e0310.md` 增补七（12 体转录·caller 普查·勘正候选②③④）。
//! 验收向量＝`battle-tail442-ev.txt` 180/180（12,007B·sha256 `46305c48…`＝增补七登记）。
//! 模型来源＝探针源 `evidence/parsers/probe_battle_tail442_ev.py`（BODIES extent/sha
//! 全值机械解析）。**钉值机械引用／模型逐句转录**：每节先解析摘要/探针源钉值行（期望
//! 值与输入值绝不取自本实现），再对产品常量做位型断言；场景期望自转录逐句手推（站点
//! 随注）。产品面＝`effect::class_effects` 八体（四体沿留＝直线波核/跳链核/AOsh-AUcs
//! 两壳，探针侧自洽）。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;

use war3::world_runtime::spell::effect::class_effects::{
    ablo_apply_path, chain_lightning_plan, polymorph_outcome, summon_anim_pick,
    teleport_stack_args, ApplyPrimitivePath, PolymorphOutcome, APPLY_EXISTING_SLOT, APPLY_NEW_SLOT,
    APPLY_NEW_STAGE1_SLOT, APPLY_SITE, BOSF_FOURCC_BITS, CHAIN_BIT19, CHAIN_BIT20, CHAIN_COEF_BSS,
    CHAIN_COEF_CONTAINER_OFF, CHAIN_JUMP_COUNT_OFF, CHAIN_TARGET_GATE_OFF, CLEAR_OLD_FN,
    DUR_EXTRA_OFF, EXTENT_ENDS, FN_ABILITY_NEW, FN_APPLY_PRIMITIVE, FN_ATTACH_HWE, FN_ATTACH_OSF,
    FN_BLINK, FN_BLOODLUST, FN_BOSF_FOURCC, FN_CHAIN_LIGHTNING, FN_CLEAR_OLD, FN_DURATION_LOOKUP,
    FN_GET_DUR, FN_GET_HERO_DUR, FN_ID_FACTORY_BLO, FN_IS_HERO, FN_JUMP_CORE, FN_OWNER_REGISTER,
    FN_POLYMORPH, FN_PREBLINK, FN_PREPOLY, FN_PRETRANSFORM, FN_RECORD_PREP, FN_REFRESH_38E0,
    FN_REFRESH_3980, FN_REGISTER_ABILITY, FN_SOFT_ADD, FN_SOFT_F32_TO_I32, FN_SUMMON_FINALIZE,
    FN_SUMMON_FIRE, FN_SUMMON_WATER, FN_TRIEXTRACT, FN_UNIT_CREATE, FN_UNIT_TYPE_DEF,
    ILLUSION_BIT30, JUMP_CORE_SITES, KILL_SLOT, POLY_TARGET_SRC_OFF, SCALE_SLOT, SUMMON_ANIM_A,
    SUMMON_ANIM_B, TELEPORT_SLOT, TIMED_LIFE_SLOT, TRANSFORM_SLOT, UNIT_TYPE_SLOT_HWE,
};
use war3::world_runtime::spell::effect::flag_getters::BUFF_APPLY_MATRIX;
use war3::world_runtime::spell::effect::terrain_sample::FN_TERRAIN_HEIGHT_SAMPLE;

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
    fn quoted(rest: &str, key: &str) -> String {
        let idx = rest.find(key).unwrap_or_else(|| panic!("{key}"));
        let after = &rest[idx + key.len()..];
        let q1 = after.find('"').unwrap();
        let body = &after[q1 + 1..];
        let q2 = body.find('"').unwrap();
        body[..q2].to_string()
    }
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
fn s2_probe_bodies_twelve_match_product_eight() {
    // tail442 BODIES 12 体：产品八体全位对拍；四体沿留（波核/跳链核/AOsh-AUcs 两壳）。
    let bodies = parse_probe_bodies(&load_lf(TAIL442_PROBE));
    assert_eq!(bodies.len(), 12, "tail442 BODIES 十二体");
    let deferred: &[u32] = &[0x6F4C_4D00, 0x6F4E_DA00, 0x6F4E_DAC0, 0x6F4E_FBA0];
    let mut product_hits = 0;
    for (entry, end, size, _insns, _ret, _sha, _name) in &bodies {
        assert_eq!(end - entry, *size, "size {entry:#x}");
        if let Some((_, want_end)) = EXTENT_ENDS.iter().find(|(e, _)| e == entry) {
            product_hits += 1;
            assert_eq!(*want_end, *end, "extent end {entry:#x}");
        } else {
            assert!(deferred.contains(entry), "entry {entry:#x} 应为显式沿留体");
        }
    }
    assert_eq!(product_hits, 8, "产品面八体");
    // 摘要 Q0 行抽查（入口/尾对合）。
    let s = load_lf(TAIL442_SUMMARY);
    assert_eq!(
        summary_value(&s, "Q0.extent.6f4ac2e0"),
        "[0x6f4ac2e0,0x6f4ac37e) 158B/57条"
    );
    assert_eq!(
        summary_value(&s, "Q0.extent.6f612f50"),
        "[0x6f612f50,0x6f613025) 213B/84条"
    );
    assert_eq!(
        summary_value(&s, "Q0.extent.6f49c530"),
        "[0x6f49c530,0x6f49c5a8) 120B/51条"
    );
}

#[test]
fn s3_chain_lightning_pins_and_model() {
    let s = load_lf(TAIL442_SUMMARY);
    // S 站序逐条（AOcl 体 57 条）。
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac2f3"),
        "mov dword ptr [esi + 0x124], 0 [c7862401000000000000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac301"),
        "push 0x6fbb81d8 [68d881bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac306"),
        "call dword ptr [eax] [ff10]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac333"),
        "or dword ptr [esi + 0x20], 0x80000 [814e2000000800]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac343"),
        "cmp dword ptr [edi + 0xec], 0 [83bfec00000000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac34c"),
        "or dword ptr [esi + 0x20], 0x100000 [814e2000001000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac359"),
        "call 0x6f4c4d00 [e8a2890100]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac2e0.6f4ac372"),
        "call 0x6f4c4d00 [e889890100]"
    );
    // 产品 join。
    assert_eq!(FN_CHAIN_LIGHTNING, 0x6F4A_C2E0);
    assert_eq!(FN_JUMP_CORE, 0x6F4C_4D00);
    assert_eq!(CHAIN_JUMP_COUNT_OFF, 0x124);
    assert_eq!(CHAIN_COEF_CONTAINER_OFF, 0x128);
    assert_eq!(CHAIN_COEF_BSS, 0x6FBB_81D8);
    assert_eq!(CHAIN_BIT19, 0x8_0000);
    assert_eq!(CHAIN_BIT20, 0x10_0000);
    assert_eq!(CHAIN_TARGET_GATE_OFF, 0xEC);
    assert_eq!(JUMP_CORE_SITES, [0x6F4A_C359, 0x6F4A_C372]);
    // 双谓词复用单源（增补六 effect_body 同锚）。
    assert_eq!(
        war3::world_runtime::spell::effect::effect_body::FN_PRED1,
        0x6F66_E870
    );
    // 门场景（站序手推）。
    let plan = chain_lightning_plan(true, true, 1);
    assert!(plan.bit19_set && plan.bit20_set && plan.core_called);
    let plan = chain_lightning_plan(false, false, -1);
    assert!(!plan.bit19_set && !plan.bit20_set && plan.core_called);
}

#[test]
fn s4_blink_pins_and_terrain_join() {
    let s = load_lf(TAIL442_SUMMARY);
    // S 站序逐条（AEbl 体 52 条）。
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abe91"),
        "mov eax, dword ptr [edi + 0xf8] [8b87f8000000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abea3"),
        "call 0x6f634b40 [e8988c1800]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abebc"),
        "call 0x6f6715a0 [e8df561c00]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abedc"),
        "call dword ptr [edx + 0x180] [ff9280010000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abee2"),
        "or dword ptr [esi + 0x20], 0x800000 [814e2000008000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abef4"),
        "and dword ptr [esi + 0x20], 0xff7fffff [816620ffff7fff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4abe80.6f4abefd"),
        "call 0x6f633980 [e87e7a1800]"
    );
    // 产品 join。
    assert_eq!(FN_BLINK, 0x6F4A_BE80);
    assert_eq!(FN_PREBLINK, 0x6F67_15A0);
    assert_eq!(TELEPORT_SLOT, 0x180);
    assert_eq!(FN_REFRESH_38E0, 0x6F63_38E0);
    assert_eq!(FN_REFRESH_3980, 0x6F63_3980);
    // 地形高度采样器 join（已落 terrain_sample 单源·勘正候选三续证）。
    assert_eq!(FN_TERRAIN_HEIGHT_SAMPLE, 0x6F63_4B40);
    // 十参形态（a5=采样高显式注入·站序 push 序反排）。
    assert_eq!(teleport_stack_args(5), [0, 0, 1, 1, 5, 0, 0, 0, -1, 0]);
    assert_eq!(teleport_stack_args(0)[8], -1);
    assert_eq!(teleport_stack_args(0)[2], 1);
}

#[test]
fn s5_summons_pins_and_off_by_one() {
    let s = load_lf(TAIL442_SUMMARY);
    // AHwe 站序。
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f47d"),
        "call dword ptr [edx + 0x3e8] [ff92e8030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f491"),
        "call 0x6f3f78b0 [e81a84e8ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f4bc"),
        "call 0x6f3f6920 [e85f74e8ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f4ca"),
        "call 0x6f3f7410 [e8417fe8ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f4d1"),
        "call 0x6f052f30 [e85a3aaeff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f4e9"),
        "ucomiss xmm0, dword ptr [0x6fbb81d4] [0f2e05d481bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f4f4"),
        "test ah, 0x44 [f6c444]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f50b"),
        "cmovne eax, edx [0f45c2]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f517"),
        "call dword ptr [eax + 0xec] [ff90ec000000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f522"),
        "call 0x6f5e3740 [e819420700]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f530"),
        "call 0x6f419c90 [e85ba7eaff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f547"),
        "call dword ptr [eax + 0x3e4] [ff90e4030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f56f460.6f56f550"),
        "call 0x6f65d980 [e82be40e00]"
    );
    // AOsf 站序。
    assert_eq!(
        summary_value(&s, "S.6f4efa60.6f4efa6e"),
        "call 0x6f4f7de0 [e86d830000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efa60.6f4efa73"),
        "mov edx, 0x6f509560 [ba6095506f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efa60.6f4efa7a"),
        "call 0x6f02f230 [e8b1f7b3ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efa60.6f4efa94"),
        "call 0x6f3fad70 [e8d7b2f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efa60.6f4efade"),
        "call 0x6f3f7470 [e88d79f0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4efa60.6f4efb5e"),
        "call 0x6f417f20 [e8bd83f2ff]"
    );
    // 'BOsf' 取值器真字节。
    assert_eq!(
        summary_value(&s, "S.6f4f7de0.6f4f7de0"),
        "mov eax, 0x424f7366 [b866734f42]"
    );
    assert_eq!(summary_value(&s, "S.6f4f7de0.6f4f7de5"), "ret  [c3]");
    // Q15 常量。
    assert_eq!(summary_value(&s, "Q15.bosf.bytes"), "b866734f42c3");
    assert_eq!(
        summary_value(&s, "Q15.6f509560.is.text"),
        "0x6f509560 落 .text＝函数指针非数据"
    );
    // 产品 join。
    assert_eq!(FN_SUMMON_WATER, 0x6F56_F460);
    assert_eq!(FN_SUMMON_FIRE, 0x6F4E_FA60);
    assert_eq!(FN_BOSF_FOURCC, 0x6F4F_7DE0);
    assert_eq!(BOSF_FOURCC_BITS, 0x424F_7366);
    assert_eq!(FN_CLEAR_OLD, 0x6F02_F230);
    assert_eq!(CLEAR_OLD_FN, 0x6F50_9560);
    assert_eq!(FN_UNIT_TYPE_DEF, 0x6F3F_AD70);
    assert_eq!(UNIT_TYPE_SLOT_HWE, 0x3E8);
    assert_eq!(FN_GET_DUR, 0x6F3F_78B0);
    assert_eq!(DUR_EXTRA_OFF, 0x9C);
    assert_eq!(FN_SOFT_ADD, 0x6F05_29D0);
    assert_eq!(FN_SOFT_F32_TO_I32, 0x6F05_2F30);
    assert_eq!(FN_UNIT_CREATE, 0x6F5E_3740);
    assert_eq!(FN_OWNER_REGISTER, 0x6F5E_3730);
    assert_eq!(TIMED_LIFE_SLOT, 0x3E4);
    assert_eq!(FN_SUMMON_FINALIZE, 0x6F65_D980);
    // 差一位对拍（AHwe vs AOsf 能力侧挂接核）。
    assert_eq!(FN_ATTACH_HWE, 0x6F41_9C90);
    assert_eq!(FN_ATTACH_OSF, 0x6F41_7F20);
    assert_ne!(FN_ATTACH_HWE, FN_ATTACH_OSF);
    // 等值惯式场景（站序手推）。
    assert_eq!(summon_anim_pick(true), SUMMON_ANIM_A);
    assert_eq!(summon_anim_pick(false), SUMMON_ANIM_B);
}

#[test]
fn s6_bloodlust_and_apply_primitive() {
    let s = load_lf(TAIL442_SUMMARY);
    // Ablo 体站序。
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac032"),
        "call 0x6f3f7470 [e839b4f4ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac040"),
        "call 0x6f3f7410 [e8cbb3f4ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac04d"),
        "call dword ptr [eax + 0x2b8] [ff90b8020000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac056"),
        "call 0x6f5e38f0 [e895781300]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac08e"),
        "call 0x6f0529d0 [e83d69baff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac0a1"),
        "call 0x6f3cdc00 [e85a1bf2ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f4ac020.6f4ac0cb"),
        "call 0x6f49c530 [e86004ffff]"
    );
    // ablo_apply 站序。
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c541"),
        "call 0x6f4b8cc0 [e87ac70100]"
    );
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c549"),
        "call 0x6f46f440 [e8f22efdff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c560"),
        "call dword ptr [edx + 0x358] [ff9258030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c56d"),
        "call 0x6f482d50 [e8de67feff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c579"),
        "call dword ptr [edx + 0x324] [ff9224030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c593"),
        "call dword ptr [edx + 0x35c] [ff925c030000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f49c530.6f49c59c"),
        "call 0x6f46e090 [e8ef1afdff]"
    );
    // 产品 join。
    assert_eq!(FN_BLOODLUST, 0x6F4A_C020);
    assert_eq!(FN_APPLY_PRIMITIVE, 0x6F49_C530);
    assert_eq!(APPLY_SITE, 0x6F4A_C0CB);
    assert_eq!(SCALE_SLOT, 0x2B8);
    assert_eq!(FN_IS_HERO, 0x6F5E_38F0);
    assert_eq!(FN_GET_HERO_DUR, 0x6F3F_7E30);
    assert_eq!(FN_RECORD_PREP, 0x6F3C_DC00);
    assert_eq!(FN_ID_FACTORY_BLO, 0x6F4B_8CC0);
    assert_eq!(FN_ABILITY_NEW, 0x6F48_2D50);
    assert_eq!(FN_REGISTER_ABILITY, 0x6F46_E090);
    // 参差形态：既有缺第 2 栈参/新造全传（body 逐句手推·转录级注记）。
    assert_eq!(ablo_apply_path(true), ApplyPrimitivePath::Existing);
    assert_eq!(ablo_apply_path(false), ApplyPrimitivePath::New);
    assert_eq!(APPLY_EXISTING_SLOT, 0x358);
    assert_eq!(APPLY_NEW_SLOT, 0x35C);
    assert_eq!(APPLY_NEW_STAGE1_SLOT, 0x324);
    // 四体四形矩阵 Ablo 行（第六批 flag_getters 已落·join）。
    assert_eq!(
        BUFF_APPLY_MATRIX[3],
        ("Ablo", 0x6F4B_8CC0, 0x358, 0x6F48_2D50, 0x35C, 0x6F46_E090)
    );
}

#[test]
fn s7_polymorph_pins_and_model() {
    let s = load_lf(TAIL442_SUMMARY);
    // Aply 体站序。
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612f5f"),
        "test dword ptr [edi + 0x5c], 0x40000000 [f7475c00000040]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612f6a"),
        "push 0x6fbb81d4 [68d481bb6f]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612f6f"),
        "call dword ptr [eax + 0x124] [ff9024010000]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612f88"),
        "call 0x6f669be0 [e8536c0500]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612f9b"),
        "call 0x6f417e80 [e8e04ee0ff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612fb5"),
        "call 0x6f3f7e30 [e8764edeff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f612ff3"),
        "call 0x6f626670 [e878360100]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f613003"),
        "call 0x6f3f6dd0 [e8c83ddeff]"
    );
    assert_eq!(
        summary_value(&s, "S.6f612f50.6f613016"),
        "call dword ptr [edx + 0x43c] [ff923c040000]"
    );
    // 产品 join。
    assert_eq!(FN_POLYMORPH, 0x6F61_2F50);
    assert_eq!(ILLUSION_BIT30, 0x4000_0000);
    assert_eq!(KILL_SLOT, 0x124);
    assert_eq!(POLY_TARGET_SRC_OFF, 0x1FC);
    assert_eq!(TRANSFORM_SLOT, 0x43C);
    assert_eq!(FN_PREPOLY, 0x6F66_9BE0);
    assert_eq!(FN_TRIEXTRACT, 0x6F41_7E80);
    assert_eq!(FN_DURATION_LOOKUP, 0x6F62_6670);
    assert_eq!(FN_PRETRANSFORM, 0x6F3F_6DD0);
    // 分支场景（站序手推）。
    assert_eq!(
        polymorph_outcome(0x4000_0000),
        PolymorphOutcome::InstantKill
    );
    assert_eq!(polymorph_outcome(0), PolymorphOutcome::Transform);
}

#[test]
fn s8_caller_census_and_vtable() {
    let s = load_lf(TAIL442_SUMMARY);
    // Q13 caller 普查行。
    assert_eq!(
        summary_value(&s, "Q13.wave4"),
        "['0x6f4eda0b', '0x6f4eda61', '0x6f4edab1', '0x6f4edb03']"
    );
    assert_eq!(
        summary_value(&s, "Q13.chain3"),
        "['0x6f4ac359', '0x6f4ac372', '0x6f4c5474']"
    );
    assert_eq!(
        summary_value(&s, "Q13.apply2"),
        "['0x6f4ac0cb', '0x6f4d1af0']"
    );
    assert_eq!(summary_value(&s, "Q13.bosf8"), "8 站");
    assert_eq!(summary_value(&s, "Q13.ahwe1"), "['0x6f61393a']");
    for key in [
        "Q13.zero.6f4eda00",
        "Q13.zero.6f4edac0",
        "Q13.zero.6f4ac2e0",
        "Q13.zero.6f4abe80",
        "Q13.zero.6f4ac020",
        "Q13.zero.6f612f50",
    ] {
        assert_eq!(summary_value(&s, key), "0 站");
    }
    // Q14 vtable 槽值（八类）。
    assert_eq!(
        summary_value(&s, "Q14.vt.AOcl vt+0x424"),
        "[0x6f9c9198]=0x6f4ac2e0"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.AEbl vt+0x418"),
        "[0x6f9c3ce8]=0x6f4abe80"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.AHwe vt+0x3c0"),
        "[0x6f9d8cc0]=0x6f56f460"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.AOsf vt+0x3c0"),
        "[0x6f9e6248]=0x6f4efa60"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.Ablo vt+0x424"),
        "[0x6f9bdad8]=0x6f4ac020"
    );
    assert_eq!(
        summary_value(&s, "Q14.vt.Aply vt+0x424"),
        "[0x6fa25a40]=0x6f612f50"
    );
    // Q15 0.25f 常量（跳链核承载·沿留体注记）。
    assert_eq!(
        summary_value(&s, "Q15.dot25"),
        "0x6fb593d4=0x3e800000(0.25f)"
    );
}
