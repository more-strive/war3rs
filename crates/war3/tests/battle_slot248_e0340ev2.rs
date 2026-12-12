//! E-0340EV2（E-0340 增补二）攻击域 +0x248/+0x24c 槽域定名消费验收（WSIM-W10
//! 纯消费写码窗 R251，对局线——零 REA job、零 War3.exe 启动/attach、零运行期
//! 探针、零视觉判读、零行为改动＝注记/登记面级）。
//!
//! 权威面＝`docs/evidence/e0340.md`「增补二（2026-12-12 E-0340EV2 …R250）」
//! §1–§6＋`docs/evidence/e0247.md`「勘误注记二」。预期值一律**机械解析**（不手抄）：
//! - `evidence/summaries/e0340ev2-attack-domain-close-static.txt`（sha256 钉值）
//!   §1（位串域定名：12 词位表 0x6fb69e98／targType&0x1e／Balance 五 token 槽/
//!   分类器表A／A2 宿主翻正）、§2（morph 链 FUN_6f653220 定谳）、§3（峰值链：
//!   +0x248 供给峰值/+0x24c 占用峰值/E-0247 赏金 label 勘误候选）、§4（0xa9/0xaa
//!   消费链负观察）、§6（0x80268 join）；
//! - 探针 `evidence/parsers/probe_e0340ev2.py`（sha256 钉值；84/84 PASS）；
//! - 产品消费面＝`world_runtime::unit_attrs::{predicates, unit_lifecycle_va,
//!   morph_chain_va, unit_attrs_va}`＋`world_runtime::economy`（峰值链注记）
//!   ＋`world_runtime::attack_chain`（赏金 label 勘误候选交叉注）。
//!
//! 声明：钉值机械引用／注记逐句对照；消费窗零 REA job；全量未跑（多窗口令
//! 2026-12-05，隔离树配方）。

mod common;

use std::path::Path;

use war3::world_runtime::attack_chain::chain_va::FN_BOUNTY_READ;
use war3::world_runtime::economy::PlayerLedger;
use war3::world_runtime::unit_attrs::morph_chain_va;
use war3::world_runtime::unit_attrs::predicates::{
    CLASS_WORD_BIT_TABLE_6FB69E98, TARGTYPE_LOAD_MASK_0X1E, TYPE_MASK_TABLE_6F966448,
};
use war3::world_runtime::unit_attrs::unit_attrs_va::{
    FOOD_DELTA_COMMIT, FOOD_MADE_TAIL, FOOD_USED_TAIL,
};
use war3::world_runtime::unit_attrs::unit_lifecycle_va;

const SHA_SUMMARY: &str = "64cbb5bf999fc6fe1bb0df168b8091fc4afc1ae5f05b9e0c06c1da07e0f34f97";
const SHA_PROBE: &str = "ff651cee5f89e3667f18630836ee81f77dfc2a88fe1bd325f1ccf92ce3589262";
const SUMMARY_PATH: &str = "evidence/summaries/e0340ev2-attack-domain-close-static.txt";
const PROBE_PATH: &str = "evidence/parsers/probe_e0340ev2.py";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn sha256_lf_hex(bytes: &[u8]) -> String {
    // LF 归一后再哈希（git archive 文本件 autocrlf 出 CRLF——battle_wsimsub 同例）。
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    common::sha256(&lf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn summary_text() -> String {
    String::from_utf8(read_evidence(SUMMARY_PATH)).unwrap()
}

fn src_text(rel: &str) -> String {
    String::from_utf8(read_evidence(rel)).unwrap()
}

// ── S0：证据文件钉值＋权威文本 token（机械解析面） ──

#[test]
fn s0_evidence_pins_and_authority_tokens() {
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_PATH)),
        SHA_SUMMARY,
        "E-0340EV2 摘要钉值（双跑同哈希）"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence(PROBE_PATH)),
        SHA_PROBE,
        "probe_e0340ev2.py 钉值"
    );
    let s = summary_text();
    // §1 位串域定名 token。
    for tok in [
        "CUnit+0x248 = 单位分类位和（12 词位表 0x6fb69e98：giant0x1/",
        "ward0x200/standon0x400/tauren0x800）",
        "CUnit+0x24c = targType&0x1e（目标类型位",
        "记录五槽 {c1 armor→+0x24c, c2 artillery→+0x254, c3 melee→+0x248, c4 ranged→+0x250, c5 caster→+0x258}",
        "分类器表A 0x6fb6a278：{_,-→0, armor1, artillery2, melee3, ranged4, caster5}",
        "6f643580=CUnit ctor（[0x92]/[0x93]=0＋[0x94/95]=−1）",
        "6f64e810=objdb 单位类型记录装载体",
        "6f682b00=CUnitDatabase ctor",
        "6f66f310=CUnit 存档流装载体",
    ] {
        assert!(s.contains(tok), "§1 token 缺失：{tok}");
    }
    // §2 morph 链 token。
    for tok in [
        "## §2 A3 FUN_6f653220＝CUnit 类型替换（morph/Chaos）实现体（定谳）",
        "FUN_6f652c80(旧类型用量)",
        "AUAbilReplaceInfo 能力替换清单＋'AInv' 快表重查",
        "hero 型门（fourCC 高字节∈['A','Z'] 0x1a 窗）",
    ] {
        assert!(s.contains(tok), "§2 token 缺失：{tok}");
    }
    // §3 峰值链 token。
    for tok in [
        "ECX=P+0x80＝供给格（E-0333 ② join）；delta=FUN_6f662900=记录[0x18]（供给量）",
        "峰值=[P+0x248]=max(峰值,stat)——CPlayerWar3+0x248＝食物供给历史峰值",
        "FUN_6f23dac0(ECX=P,delta)＝LEA ECX,[P+0x90]（食物占用格，E-0333 ① join）",
        "[P+0x24c]=max——CPlayerWar3+0x24c＝食物占用历史峰值；delta=FUN_6f662960=记录[0x17]（占用成本）",
        "E-0247「单位赏金」label 勘误候选（实为 food made/cost）",
    ] {
        assert!(s.contains(tok), "§3 token 缺失：{tok}");
    }
    // §4 0xa9/0xaa 负观察 token。
    for tok in [
        "归一体 FUN_6f4e69f0＝白名单 {0,0x96,0xa2,0xa9,0xaa,0x36} 直通其余→0x73",
        "零 E8 caller（虚槽/未挂接沿留）",
        "'Not enough' 全档零命中——码→文案静态表未取得（UNPROVEN 沿留）",
    ] {
        assert!(s.contains(tok), "§4 token 缺失：{tok}");
    }
    // §6 0x80268 join token。
    assert!(
        s.contains("[域+0x24c]=0x80268 键（ctor 预置/回调命中写）"),
        "§6 0x80268 token 缺失"
    );
    // e0247.md 勘误注记二（三段式）在档 token。
    let e0247 = src_text("docs/evidence/e0247.md");
    for tok in [
        "## 勘误注记二（2026-12-12 WSIM-W10 对局线纯消费写码窗 R251",
        "「单位赏金」**业务名 label 勘误候选**",
        "CPlayerWar3+0x80 供给格",
        "勘误对象＝业务名 label，非机制描述",
    ] {
        assert!(e0247.contains(tok), "e0247 勘误注记二 token 缺失：{tok}");
    }
}

// ── S1：①位串域——12 词位表＋targType 掩码（产品登记面） ──

#[test]
fn s1_class_word_bit_table_and_targtype_mask() {
    // 摘要 §1 词位序（giant..tauren 位 0x1..0x800）逐项机械对照。
    let expect: [(&str, u32); 12] = [
        ("giant", 0x0001),
        ("undead", 0x0002),
        ("summoned", 0x0004),
        ("mechanical", 0x0008),
        ("peon", 0x0010),
        ("sapper", 0x0020),
        ("townhall", 0x0040),
        ("ancient", 0x0080),
        ("neutral", 0x0100),
        ("ward", 0x0200),
        ("standon", 0x0400),
        ("tauren", 0x0800),
    ];
    assert_eq!(
        CLASS_WORD_BIT_TABLE_6FB69E98.len(),
        12,
        "12 词位表项数（0x6fb69e98 {{词,位}} 8B×12）"
    );
    for (i, (word, bit)) in expect.iter().enumerate() {
        let got = &CLASS_WORD_BIT_TABLE_6FB69E98[i];
        assert_eq!(
            (got.0, got.1),
            (*word, *bit),
            "词位[{i}] {word}={bit:#06x}（表基 0x6fb69e98）"
        );
    }
    // E-0309 join：&0x200＝ward 店拒位。
    let ward = CLASS_WORD_BIT_TABLE_6FB69E98
        .iter()
        .find(|(w, _)| *w == "ward")
        .unwrap();
    assert_eq!(ward.1, 0x200, "E-0309 [unit+0x248]&0x200 ward 店拒位");
    // targType&0x1e（record+0x1b4＝record[0x6d]；FUN_6f67c110 条件 setter）。
    assert_eq!(TARGTYPE_LOAD_MASK_0X1E, 0x1e, "targType 装载掩码 &0x1e");
    // E-0318 既有九型掩码表为 12 词位表的可变型别子集（位值域互证）。
    let subset_bits: Vec<u32> = TYPE_MASK_TABLE_6F966448.iter().map(|&(_, m)| m).collect();
    for m in &subset_bits {
        assert!(
            CLASS_WORD_BIT_TABLE_6FB69E98.iter().any(|&(_, b)| b == *m),
            "0x6f966448 掩码 {m:#06x} 必为 12 词位位值之一（子集关系）"
        );
    }
}

// ── S2：①Balance 记录五 token 槽＋分类器表A（机械对照；记录侧不并入 CUnit 建模＝W1'） ──

#[test]
fn s2_balance_record_five_token_slots_and_classifier() {
    // 摘要 §1：五类词→分类器码→记录槽（c1..c5）。
    let expect: [(&str, u32, u32); 5] = [
        // (词, 分类器码, 记录槽偏移)
        ("armor", 1, 0x24c),
        ("artillery", 2, 0x254),
        ("melee", 3, 0x248),
        ("ranged", 4, 0x250),
        ("caster", 5, 0x258),
    ];
    for (word, code, slot) in expect {
        assert!(
            summary_text().contains(&format!("{word}{code}→+0x{slot:x}"))
                || summary_text().contains(&format!("c{} {}→+0x{slot:x}", code, word)),
            "五槽映射 {word}({code})→rec+{slot:#x} 摘要锚缺失"
        );
    }
    // 分类器表A 0x6fb6a278 七项（{_,-→0, armor1..caster5}）——摘要 token 已在
    // S0 断言；此处钉五类码序与 fourCC 打包源（FUN_6f04f160 前 4 字节移位或）。
    let codes: [(&str, u32); 5] = [
        ("armor", 1),
        ("artillery", 2),
        ("melee", 3),
        ("ranged", 4),
        ("caster", 5),
    ];
    for (word, code) in codes {
        assert!(
            summary_text().contains(&format!("{word}{code}")),
            "分类器表A 词码 {word}→{code}（表基 0x6fb6a278）"
        );
    }
}

// ── S3：②morph 链＋④A2 宿主翻正（产品 VA 登记面） ──

#[test]
fn s3_morph_chain_and_unit_lifecycle_va_anchors() {
    // morph_chain_va（E-0340EV2 §2 定谳）。
    assert_eq!(
        morph_chain_va::MORPH_TYPE_REPLACE_CORE,
        0x6f65_3220,
        "FUN_6f653220＝CUnit 类型替换 morph/Chaos 实现体"
    );
    assert_eq!(
        morph_chain_va::MORPH_OLD_TYPE_SUPPLY_ADJUST,
        0x6f65_2c80,
        "FUN_6f652c80＝旧类型 supply 调整（D1p 减臂）"
    );
    assert_eq!(
        morph_chain_va::MORPH_RECORD_STRUCT_LOADER,
        0x6f65_aea0,
        "FUN_6f65aea0＝记录 getter 族装载体（struct+0x5c/+0x78 源）"
    );
    assert_eq!(
        morph_chain_va::TARGTYPE_CONDITIONAL_SETTER,
        0x6f67_c110,
        "FUN_6f67c110＝+0x24c 条件 setter"
    );
    assert_eq!(
        morph_chain_va::AINV_QUICKTABLE_FOURCC,
        0x6f53_b6f0,
        "FUN_6f53b6f0＝'AInv' 快表常量体（morph ⑤ 重查站）"
    );
    assert_eq!(
        morph_chain_va::MORPH_CALLER_REPRESENTATIVE,
        0x6f4e_2c00,
        "FUN_6f4e2c00＝callers 12 站代表站"
    );
    // unit_lifecycle_va（E-0340EV2 §1 A2 宿主翻正）。
    assert_eq!(
        unit_lifecycle_va::CUNIT_CTOR,
        0x6f64_3580,
        "FUN_6f643580＝CUnit ctor（[0x92]/[0x93]=0 出生零 init）"
    );
    assert_eq!(
        unit_lifecycle_va::OBJDB_UNIT_RECORD_LOADER,
        0x6f64_e810,
        "FUN_6f64e810＝objdb 单位类型记录装载体（A2 翻正）"
    );
    assert_eq!(
        unit_lifecycle_va::CUNIT_DATABASE_CTOR,
        0x6f68_2b00,
        "FUN_6f682b00＝CUnitDatabase ctor（A2 翻正）"
    );
    assert_eq!(
        unit_lifecycle_va::CUNIT_SAVE_STREAM_LOADER,
        0x6f66_f310,
        "FUN_6f66f310＝CUnit 存档流装载体（CSaveGame.h）"
    );
    assert_eq!(
        unit_lifecycle_va::CUNIT_INITIALIZER,
        0x6f66_c930,
        "FUN_6f66c930＝CUnit 初始化器（A1 原样）"
    );
}

// ── S4：③峰值链——VA join＋PlayerLedger max 形（产品行为面） ──

#[test]
fn s4_peak_chain_va_join_and_ledger_max_form() {
    // E-0318 既有钉 × E-0340EV2 §3 读法 join：供给 delta＝record[0x18]／
    // 占用 delta＝record[0x17]／占用格提交体。
    assert_eq!(
        FOOD_MADE_TAIL, 0x6f66_2900,
        "FOOD_MADE_TAIL＝FUN_6f662900（供给量读；E-0247 赏金 label 勘误候选）"
    );
    assert_eq!(
        FOOD_USED_TAIL, 0x6f66_2960,
        "FOOD_USED_TAIL＝FUN_6f662960（占用成本读＝record[0x17]）"
    );
    assert_eq!(
        FOOD_DELTA_COMMIT, 0x6f23_dac0,
        "FOOD_DELTA_COMMIT＝FUN_6f23dac0（占用格提交体；+0x24c 峰值臂）"
    );
    // 赏金 label 勘误候选交叉注在产品（attack_chain FN_BOUNTY_READ 同址）。
    assert_eq!(
        FN_BOUNTY_READ, 0x6f66_2900,
        "death 链读体同址（label 候选）"
    );
    let chain_src = src_text("crates/war3/src/world_runtime/attack_chain.rs");
    assert!(
        chain_src.contains("label 勘误候选"),
        "attack_chain.rs FN_BOUNTY_READ 勘误候选交叉注在档"
    );
    // PlayerLedger +0x24c 峰值 max 形（只升不降；JBE skip 转录）。
    let mut p = PlayerLedger::default();
    assert_eq!(p.food_delta(5), 5, "占用格 +=delta（RAW 域）");
    assert_eq!(p.food_peak, 5, "[P+0x24c]=max(峰值,stat)");
    assert_eq!(p.food_delta(-3), 2, "回落不降峰（bit0x200 减臂同形）");
    assert_eq!(p.food_peak, 5, "峰值只升不降");
    assert_eq!(p.food_delta(9), 11, "增臂越峰即抬");
    assert_eq!(p.food_peak, 11, "峰值=11");
    // economy.rs 注记升级红线（+0x248 供给峰值定名＋未承载登记＋勘误候选指针）。
    let eco_src = src_text("crates/war3/src/world_runtime/economy.rs");
    for tok in [
        "CPlayerWar3+0x248 ＝ 食物供给历史峰值",
        "食物占用历史峰值",
        "供给峰值 +0x248 本账本未承载",
        "FUN_6f662900＝单位赏金哈希表读",
        "E-0340EV2 ③",
    ] {
        assert!(eco_src.contains(tok), "economy.rs 注记 token 缺失：{tok}");
    }
}

// ── S5：产品消费面红线（登记面在树） ──

#[test]
fn s5_product_registration_red_lines() {
    // unit_attrs/mod.rs 消费段＋predicates.rs 12 词位表登记。
    let mod_src = src_text("crates/war3/src/world_runtime/unit_attrs/mod.rs");
    for tok in [
        "E-0340EV2 增补二消费",
        "pub mod unit_lifecycle_va",
        "pub mod morph_chain_va",
        "五 token 槽 {c1 armor→rec+0x24c",
        "A2「强候选 13 站」收窄",
    ] {
        assert!(mod_src.contains(tok), "unit_attrs/mod.rs token 缺失：{tok}");
    }
    let pred_src = src_text("crates/war3/src/world_runtime/unit_attrs/predicates.rs");
    for tok in [
        "pub const CLASS_WORD_BIT_TABLE_6FB69E98",
        "pub const TARGTYPE_LOAD_MASK_0X1E",
    ] {
        assert!(pred_src.contains(tok), "predicates.rs token 缺失：{tok}");
    }
    // attack_gate_hosts.rs 0xa9/0xaa 负观察闭合注。
    let gate_src = src_text("crates/war3/src/world_runtime/attack_gate_hosts.rs");
    for tok in [
        "E-0340EV2 ④ 消费链负观察闭合",
        "{0,0x96,0xa2,0xa9,0xaa,0x36}",
        "'Not enough' 全档零命中",
    ] {
        assert!(
            gate_src.contains(tok),
            "attack_gate_hosts.rs token 缺失：{tok}"
        );
    }
    // e0340.md 消费注记一在档。
    let e0340 = src_text("docs/evidence/e0340.md");
    assert!(
        e0340.contains("## 消费注记一（2026-12-12 WSIM-W10 对局线纯消费写码窗 R251"),
        "e0340.md 消费注记一在档"
    );
}
