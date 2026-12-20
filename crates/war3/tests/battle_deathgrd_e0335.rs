//! 死亡守卫体门序三支站序模型＋+0x40 偏移转发垫核验（可写刀⑭消费——
//! E-0335 增补 TAILJUMP-EV R608；BATTLE-DEATHGRD-W，2026-12-20）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0335.md` 增补
//! TAILJUMP-EV 节＋battle 台账 R608 节＋探针摘要
//! `evidence/summaries/e0335-tailjump-ev.txt`（sha256
//! `38dbb3145202f2555c2e6d543c4b5b5ad09358661ce3dd8b08eda362a99227e1`
//! 3610B 纯 LF）；模型来源＝探针
//! `evidence/parsers/probe_e0335_tailjump_ev.py`（sha256
//! `a64a013dea1a72f768f1eb89daee2d977dac531eafdc1b7e213bd8b787270344`
//! 27896B——两靶全 SEQ 59 条＋census×2＋RTTI＋宿主 join＋closure×3＋
//! stub 带断言；实跑 45/45 SELF-CHECK ALL PASS——R608 开工复核）。
//!
//! 产品承载＝`world_runtime/attack_chain/death_guard.rs`（FUN_6f65c480
//! 守卫体门序三支纯核＋全 SEQ 57 行站序表＋FUN_6f6ba9a0 +0x40 转发垫＋
//! census 通道封口＋closure 三快照钉行＋宿主通道 R607 join）；**模型层
//! 只落守卫体门序站序，死亡链 callee 链不重写**（E-0264 面⑤单源＝
//! `death_process` 七步既有建模）。
//!
//! 验收向量（任务书口径）：两靶全 SEQ 59 条/census×2 PIN 作期望（探针
//! 机械转录）；纯核分支向量以显式输入承载（守卫再检体返回值不冒充）。
//! `--nocapture` 输出 `GRD` 行。
//!
//! 显式边界（沿留不猜·E-0335 R608/R609 沿留移交承原样）：E9 站
//! 0x6f49ae4b 宿主归容沿留；closure 三体 own-body 逐句承原样（守卫再检
//! 体＝e0247 未决⑧）；CEffectProcedural vtable 全表归属沿留⑦；守卫八
//! callee own-body 未取证（站序承载不冒充）；运行期接线＝模型层不接线。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::world_runtime::attack_chain::{
    chain_gates, chain_va, death_guard_run, pad_forward, ClosurePin, GuardBranch, GuardStep,
    CORPSE_TAIL_BODY, DEATH_CHAIN_CALLEE, GUARD_BLOCKED_AND_SITE, GUARD_BLOCKED_BIT,
    GUARD_BLOCKED_CLEAR_MASK, GUARD_BODY_BOUNDARY, GUARD_BODY_EXT, GUARD_BODY_FACTS,
    GUARD_BODY_SHA, GUARD_CENSUS_E8, GUARD_CENSUS_E9, GUARD_CENSUS_FILE_DWORD,
    GUARD_CENSUS_TEXT_IMM32, GUARD_DEAD_GATE_SITE, GUARD_EARLY_EXIT_SITE, GUARD_EMISSION_KEYS,
    GUARD_PAIR_OFF_250, GUARD_PAIR_OFF_254, GUARD_PAIR_RESET_VALUE, GUARD_PAIR_SITE_250,
    GUARD_PAIR_SITE_254, GUARD_PASS_SITE, GUARD_RECHECK_BODY, GUARD_RECHECK_SITE,
    GUARD_SETLIFE_SITE, GUARD_SET_DEAD_SITE, GUARD_SET_FLAG20_SITE, GUARD_STATIONS,
    GUARD_TAILJUMP_TARGET, GUARD_THROTTLE_SITE, GUARD_TRANSITION_SITE, GUARD_VT_A0_SITE,
    HERO_S340_BODY_EXT, HERO_S340_BODY_FACTS, HERO_S340_BODY_SHA, HERO_S340_DIRECT_SITE,
    HERO_S340_PAD_SITE, JUMP_TABLE_FIRST_DWORD, JUMP_TABLE_ISLAND, PAD_BOUNDARY, PAD_CENSUS_E8,
    PAD_CENSUS_E9, PAD_CENSUS_FILE_DWORD, PAD_CENSUS_TEXT_IMM32, PAD_DATA_STATION, PAD_EXT,
    PAD_FACTS, PAD_OFFSET, PAD_RTTI_COL_VA, PAD_RTTI_PCD, PAD_RTTI_PTD, PAD_RTTI_SIG,
    PAD_RTTI_TD_NAME, PAD_SHA, PAD_TARGET, PAD_VTABLE_SLOT, PAD_VTABLE_SLOT_OFFSET, PAD_VTABLE_VA,
    SACRIFICE_S344_BODY_EXT, SACRIFICE_S344_BODY_FACTS, SACRIFICE_S344_BODY_SHA,
    SACRIFICE_S344_GUARD_SITE, SETLIFE_NODE_OFF, SETLIFE_ZERO_GLOBAL, STUB_ARM_SITES,
    STUB_BAND_SPAN, TAIL_ARG4,
};

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/e0335-tailjump-ev.txt";
const SUMMARY_SHA256: &str = "38dbb3145202f2555c2e6d543c4b5b5ad09358661ce3dd8b08eda362a99227e1";
const PROBE: &str = "parsers/probe_e0335_tailjump_ev.py";
const PROBE_SHA256: &str = "a64a013dea1a72f768f1eb89daee2d977dac531eafdc1b7e213bd8b787270344";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&sha256(&lf))
}

fn read_evidence(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    std::fs::read(&p)
        .unwrap_or_else(|e| panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e))
}

fn summary_text() -> String {
    String::from_utf8(read_evidence(SUMMARY)).expect("摘要 UTF-8")
}

// ===== 探针 PIN 同源钉值（probe_e0335_tailjump_ev.py 机械转录） =====

/// PIN g480.seq 57 行（守卫体全 SEQ——站址＋机读文本，独立转录自探针 JSON）。
const PIN_GUARD_SEQ: [(u32, &str); 57] = [
    (0x6f65c480, "push esi"),
    (0x6f65c481, "mov esi, ecx"),
    (0x6f65c483, "test dword ptr [esi + 0x5c], 0x100"),
    (0x6f65c48a, "jne 0x6f65c4b0"),
    (0x6f65c48c, "call 0x6f470310"),
    (0x6f65c491, "test eax, eax"),
    (0x6f65c493, "je 0x6f65c4b2"),
    (0x6f65c495, "and dword ptr [esi + 0x5c], 0xffffdfff"),
    (0x6f65c49c, "mov dword ptr [esi + 0x254], 0xffffffff"),
    (0x6f65c4a6, "mov dword ptr [esi + 0x250], 0xffffffff"),
    (0x6f65c4b0, "pop esi"),
    (0x6f65c4b1, "ret"),
    (0x6f65c4b2, "mov ecx, esi"),
    (0x6f65c4b4, "call 0x6f671540"),
    (0x6f65c4b9, "or dword ptr [esi + 0x5c], 0x100"),
    (0x6f65c4c0, "mov ecx, esi"),
    (0x6f65c4c2, "mov eax, dword ptr [esi]"),
    (0x6f65c4c4, "push 0"),
    (0x6f65c4c6, "call dword ptr [eax + 0xa0]"),
    (0x6f65c4cc, "or dword ptr [esi + 0x5c], 0x20"),
    (0x6f65c4d0, "lea ecx, [esi + 0x164]"),
    (0x6f65c4d6, "push 1"),
    (0x6f65c4d8, "call 0x6f03ed90"),
    (0x6f65c4dd, "push 0x6fbb81d4"),
    (0x6f65c4e2, "lea ecx, [esi + 0x98]"),
    (0x6f65c4e8, "call 0x6f03afb0"),
    (0x6f65c4ed, "mov ecx, esi"),
    (0x6f65c4ef, "call 0x6f676670"),
    (0x6f65c4f4, "push -1"),
    (0x6f65c4f6, "push -1"),
    (0x6f65c4f8, "mov ecx, esi"),
    (0x6f65c4fa, "call 0x6f6338e0"),
    (0x6f65c4ff, "mov ecx, esi"),
    (0x6f65c501, "call 0x6f633650"),
    (0x6f65c506, "mov ecx, esi"),
    (0x6f65c508, "call 0x6f33c290"),
    (0x6f65c50d, "mov ecx, esi"),
    (0x6f65c50f, "call 0x6f655ee0"),
    (0x6f65c514, "push 1"),
    (0x6f65c516, "push 1"),
    (0x6f65c518, "mov ecx, esi"),
    (0x6f65c51a, "call 0x6f65ab50"),
    (0x6f65c51f, "push 0xd0153"),
    (0x6f65c524, "mov ecx, esi"),
    (0x6f65c526, "call 0x6f6747f0"),
    (0x6f65c52b, "push 0xd0178"),
    (0x6f65c530, "mov ecx, esi"),
    (0x6f65c532, "call 0x6f6747f0"),
    (0x6f65c537, "push 0xd0144"),
    (0x6f65c53c, "mov ecx, esi"),
    (0x6f65c53e, "call 0x6f6747f0"),
    (0x6f65c543, "push 4"),
    (0x6f65c545, "mov ecx, esi"),
    (0x6f65c547, "call 0x6f675070"),
    (0x6f65c54c, "mov ecx, esi"),
    (0x6f65c54e, "pop esi"),
    (0x6f65c54f, "jmp 0x6f6607d0"),
];

/// PIN t9a0.seq 2 行（转发垫全 SEQ）。
const PIN_PAD_SEQ: [(u32, &str); 2] = [
    (0x6f6ba9a0, "add ecx, 0x40"),
    (0x6f6ba9a3, "jmp 0x6f3c64c0"),
];

/// PIN closure e8_sites（守卫再检体 E8 恰 1＝守卫再检调站独占）。
const PIN_RECHECK_E8_SITE: u32 = 0x6f65c48c;

// ===== G0 摘要/探针身份钉与关键行复读 =====

#[test]
fn g0_summary_identity_and_key_lines() {
    let blob = read_evidence(SUMMARY);
    assert_eq!(sha256_lf(&blob), SUMMARY_SHA256, "摘要身份钉 GRD-G0");
    let probe = read_evidence(PROBE);
    assert_eq!(sha256_lf(&probe), PROBE_SHA256, "探针身份钉 GRD-G0");
    let probe_text = String::from_utf8(probe).expect("探针 UTF-8");
    // 探针 PIN 关键行在档（机械 containment——本套件转录同源）。
    assert!(
        probe_text.contains("\"0x6f65c54f\", \"jmp 0x6f6607d0\""),
        "探针守卫尾跳行在档 GRD-G0"
    );
    assert!(
        probe_text.contains("\"0x6f6ba9a3\", \"jmp 0x6f3c64c0\""),
        "探针垫尾跳行在档 GRD-G0"
    );
    assert!(
        probe_text
            .contains("\"e8\": [\"0x6f4e29fa\", \"0x6f57dc50\", \"0x6f5b6b05\", \"0x6f672f85\"]"),
        "探针守卫 E8 census 行在档 GRD-G0"
    );
    assert!(
        probe_text.contains("\"td_name\": \".?AVCEffectProcedural@@\""),
        "探针 RTTI TD 名行在档 GRD-G0"
    );

    let text = summary_text();
    // 面一 extent 行：212B/57＋jmp+cc(12)。
    let face1 = text
        .lines()
        .find(|l| l.contains("extent [0x6f65c480,0x6f65c554)"))
        .expect("摘要含守卫 extent 行");
    assert!(
        face1.contains("212B/57") && face1.contains("jmp+cc(12)"),
        "守卫 extent 行双 token GRD-G0"
    );
    // 面三垫行：add ecx,0x40; jmp 0x6f3c64c0＝+0x40 偏移转发垫。
    let pad = text
        .lines()
        .find(|l| l.contains("add ecx,0x40; jmp 0x6f3c64c0"))
        .expect("摘要含垫行");
    assert!(
        pad.contains("8B/2") && pad.contains("thiscall·零返回"),
        "垫行双 token GRD-G0"
    );
    // 面三数据通道行：RTTI CEffectProcedural 双源合流。
    let rtti = text
        .lines()
        .find(|l| l.contains(".?AVCEffectProcedural@@"))
        .expect("摘要含 RTTI 行");
    assert!(
        rtti.contains("0x6f9e8214") && rtti.contains("slot13") && rtti.contains("双源合流"),
        "RTTI 行三 token GRD-G0"
    );
    // 面四守卫 census 行：E8 恰 4/E9 恰 2/imm32/dw 恰 0。
    let census = text
        .lines()
        .find(|l| l.contains("0x6f65c480 census＝E8 恰 4"))
        .expect("摘要含守卫 census 行");
    assert!(
        census.contains("E9 恰 2") && census.contains("imm32/dw 恰 0"),
        "守卫 census 行双 token GRD-G0"
    );
    // 面四 stub 带行：0xD019F 臂＋跳转表数据岛。
    let stub = text
        .lines()
        .find(|l| l.contains("stub 带＝0xD019F 臂"))
        .expect("摘要含 stub 带行");
    assert!(
        stub.contains("0x6f672fe8") && stub.contains("e0247:248 表基 join"),
        "stub 带行双 token GRD-G0"
    );
    // R609 销案裁定行（面一定性 join 张力已闭合——消费窗承档口径）。
    assert!(
        text.contains("SetLife(0.0)") && text.contains("定时器族移除站级 join"),
        "摘要含 SetLife 张力承档行 GRD-G0"
    );
}

// ===== G1 体界身份钉（两靶 extent＋closure 三快照＋宿主通道） =====

#[test]
fn g1_body_identity_pins() {
    // 守卫体 extent/条数/boundary/sha（PIN g480·e0247:186 既档 join）。
    assert_eq!(
        GUARD_BODY_EXT,
        (0x6f65c480, 0x6f65c554),
        "守卫体 extent GRD-G1"
    );
    assert_eq!(GUARD_BODY_FACTS, (212, 57), "守卫体 字节/条数 GRD-G1");
    assert_eq!(GUARD_BODY_BOUNDARY, "jmp+cc(12)", "守卫体 boundary GRD-G1");
    assert_eq!(
        GUARD_BODY_SHA, "8fc4b173479e27c8504a14f95a0410105f8711c6a933f7de0cf665db7d34b26e",
        "守卫体 sha GRD-G1"
    );
    assert_eq!(
        GUARD_TAILJUMP_TARGET, 0x6f6607d0,
        "守卫尾跳靶＝转尸体体 GRD-G1"
    );
    // 转发垫 extent/条数/boundary/sha（PIN t9a0·零既档新钉）。
    assert_eq!(PAD_EXT, (0x6f6ba9a0, 0x6f6ba9a8), "垫 extent GRD-G1");
    assert_eq!(PAD_FACTS, (8, 2), "垫 字节/条数 GRD-G1");
    assert_eq!(PAD_BOUNDARY, "jmp+cc(8)", "垫 boundary GRD-G1");
    assert_eq!(
        PAD_SHA, "7cbb1d002c401fcc4c3c2feabe57bf4990a684c1baa534ff143554249556cd51",
        "垫 sha GRD-G1"
    );
    assert_eq!(PAD_OFFSET, 0x40, "垫偏移 GRD-G1");
    assert_eq!(PAD_TARGET, 0x6f3c64c0, "垫转发靶 GRD-G1");
    // closure 三快照（只钉 extent/boundary/census 不逐句）。
    assert_eq!(
        CORPSE_TAIL_BODY,
        ClosurePin {
            ext: (0x6f6607d0, 0x6f66089e),
            facts: (206, 60),
            boundary: "ret+cc(2)",
            sha256: "8ec0c2e82b22b7aab3b9f89c60718e85ad80904aa0d8ea816a02c485837d15e4",
            census: (33, 18, 0),
        },
        "转尸体体快照 GRD-G1"
    );
    assert_eq!(
        DEATH_CHAIN_CALLEE,
        ClosurePin {
            ext: (0x6f3c64c0, 0x6f3c64e5),
            facts: (37, 17),
            boundary: "ret+cc(11)",
            sha256: "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
            census: (30, 7, 0),
        },
        "死亡链 callee 快照 GRD-G1"
    );
    assert_eq!(
        GUARD_RECHECK_BODY,
        ClosurePin {
            ext: (0x6f470310, 0x6f470398),
            facts: (136, 58),
            boundary: "ret+cc(8)",
            sha256: "2a7142cba6cc47a0b59f71f094a9debf6b23f1414199221df703367596517c67",
            census: (1, 0, 0),
        },
        "守卫再检体快照 GRD-G1"
    );
    // 结构 join：垫靶＝死亡链 callee 起点；守卫尾跳靶＝转尸体体起点。
    assert_eq!(PAD_TARGET, DEATH_CHAIN_CALLEE.ext.0, "垫靶 join GRD-G1");
    assert_eq!(
        GUARD_TAILJUMP_TARGET, CORPSE_TAIL_BODY.ext.0,
        "尾跳靶 join GRD-G1"
    );
    // 宿主通道（R607 committed PIN join）。
    assert_eq!(
        HERO_S340_BODY_EXT,
        (0x6f50a8b0, 0x6f50a8f1),
        "s340 覆写体 extent GRD-G1"
    );
    assert_eq!(HERO_S340_BODY_FACTS, (65, 21), "s340 字节/条数 GRD-G1");
    assert_eq!(
        HERO_S340_BODY_SHA, "86958fe8098063d0bea425518ebc69b4d14124c35ff7690e753309bd579893cc",
        "s340 sha GRD-G1"
    );
    assert_eq!(
        SACRIFICE_S344_BODY_EXT,
        (0x6f4e92d0, 0x6f4e9354),
        "s344 体 extent GRD-G1"
    );
    assert_eq!(
        SACRIFICE_S344_BODY_FACTS,
        (132, 44),
        "s344 字节/条数 GRD-G1"
    );
    assert_eq!(
        SACRIFICE_S344_BODY_SHA, "d3e8c7f7b09772860796c7dc1f4aa1ba9234d40d14d3dd02df061660cd91c239",
        "s344 sha GRD-G1"
    );
    assert_eq!(
        SACRIFICE_S344_GUARD_SITE, 0x6f4e934f,
        "s344 直入守卫站 GRD-G1"
    );
    let text = summary_text();
    let closure = text
        .lines()
        .find(|l| l.contains("closure 快照＝0x6f6607d0"))
        .expect("摘要含 closure 行");
    assert!(
        closure.contains("206B/60") && closure.contains("37B/17") && closure.contains("136B/58"),
        "closure 行三快照 token GRD-G1"
    );
}

// ===== G2 全 SEQ 站序表＋census 通道封口（PIN g480.seq/t9a0.seq/census） =====

#[test]
fn g2_station_table_and_census() {
    // 57 行全 SEQ 零改动转录（模型站表 vs PIN 独立转录逐位对拍）。
    assert_eq!(GUARD_STATIONS.len(), 57, "站表行数 GRD-G2");
    assert_eq!(GUARD_STATIONS, PIN_GUARD_SEQ, "守卫全 SEQ 57 行对拍 GRD-G2");
    assert!(
        GUARD_STATIONS.windows(2).all(|w| w[0].0 < w[1].0),
        "站表升序 GRD-G2"
    );
    // 门序三支关键站行（SEQ 极性机读）。
    assert_eq!(
        GUARD_STATIONS[2],
        (0x6f65c483, "test dword ptr [esi + 0x5c], 0x100"),
        "①bit8 已死门行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[4],
        (0x6f65c48c, "call 0x6f470310"),
        "②守卫再检调站行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[8],
        (0x6f65c49c, "mov dword ptr [esi + 0x254], 0xffffffff"),
        "缺省对槽一写行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[9],
        (0x6f65c4a6, "mov dword ptr [esi + 0x250], 0xffffffff"),
        "缺省对槽二写行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[14],
        (0x6f65c4b9, "or dword ptr [esi + 0x5c], 0x100"),
        "死亡域置旗行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[25],
        (0x6f65c4e8, "call 0x6f03afb0"),
        "SetLife 站 callee 行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[35],
        (0x6f65c508, "call 0x6f33c290"),
        "节流撤销站行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[41],
        (0x6f65c51a, "call 0x6f65ab50"),
        "死亡转移站行 GRD-G2"
    );
    assert_eq!(
        GUARD_STATIONS[57 - 1],
        (0x6f65c54f, "jmp 0x6f6607d0"),
        "尾跳末行 GRD-G2"
    );
    // 阻死支缺省对机读序（先 0x254 后 0x250）。
    assert!(
        GUARD_PAIR_SITE_254 < GUARD_PAIR_SITE_250,
        "缺省对写序先 254 后 250 GRD-G2"
    );
    assert_eq!(GUARD_PAIR_OFF_254, 0x254, "槽一偏移 GRD-G2");
    assert_eq!(GUARD_PAIR_OFF_250, 0x250, "槽二偏移 GRD-G2");
    assert_eq!(GUARD_PAIR_RESET_VALUE, 0xffff_ffff, "缺省对写入值 GRD-G2");
    assert_eq!(GUARD_BLOCKED_CLEAR_MASK, 0xffffdfff, "阻死清位掩码 GRD-G2");
    assert_eq!(GUARD_BLOCKED_BIT, 0x2000, "阻死清位目标位 GRD-G2");
    // 主路站序：置旗→vt+0xa0→or 0x20→SetLife→节流撤销→转移→三投→尾段→尾跳。
    assert!(GUARD_SET_DEAD_SITE < GUARD_VT_A0_SITE, "置旗先于 vt GRD-G2");
    assert!(
        GUARD_VT_A0_SITE < GUARD_SET_FLAG20_SITE,
        "vt 先于 or20 GRD-G2"
    );
    assert!(
        GUARD_SET_FLAG20_SITE < GUARD_SETLIFE_SITE,
        "or20 先于 SetLife GRD-G2"
    );
    assert!(
        GUARD_SETLIFE_SITE < GUARD_THROTTLE_SITE,
        "SetLife 先于节流 GRD-G2"
    );
    assert!(
        GUARD_THROTTLE_SITE < GUARD_TRANSITION_SITE,
        "节流先于转移 GRD-G2"
    );
    assert!(
        GUARD_TRANSITION_SITE < GUARD_STATIONS[42].0,
        "转移先于三投 GRD-G2"
    );
    // 守卫三投键（引擎 push 序）。
    assert_eq!(
        GUARD_EMISSION_KEYS,
        [0xd0153, 0xd0178, 0xd0144],
        "三投键序 GRD-G2"
    );
    assert_eq!(TAIL_ARG4, 4, "尾段实参 GRD-G2");
    // SetLife 站 join：callee 同体＝chain_va::FN_LIFE_ZERO 单源（join 不复制）。
    assert_eq!(
        chain_va::FN_LIFE_ZERO,
        0x6f03afb0,
        "SetLife callee 单源 GRD-G2"
    );
    assert_eq!(SETLIFE_ZERO_GLOBAL, 0x6fbb81d4, "SetLife 值源全局 GRD-G2");
    assert_eq!(SETLIFE_NODE_OFF, 0x98, "SetLife 节点域 GRD-G2");
    // census 通道封口（PIN g480_census）。
    assert_eq!(
        GUARD_CENSUS_E8,
        [0x6f4e29fa, 0x6f57dc50, 0x6f5b6b05, 0x6f672f85],
        "守卫 E8 恰 4 站 GRD-G2"
    );
    assert_eq!(
        GUARD_CENSUS_E9,
        [0x6f49ae4b, 0x6f4e934f],
        "守卫 E9 恰 2 站 GRD-G2"
    );
    assert_eq!(GUARD_CENSUS_TEXT_IMM32, 0, "守卫 imm32 恰 0 GRD-G2");
    assert_eq!(GUARD_CENSUS_FILE_DWORD, 0, "守卫 dword 恰 0 GRD-G2");
    // E9 站归容：s344 尾跳站＝census 第二站（R607 join）。
    assert_eq!(
        SACRIFICE_S344_GUARD_SITE, GUARD_CENSUS_E9[1],
        "s344 站归容 GRD-G2"
    );
    // stub 带（PIN S39/S40）。
    assert_eq!(
        STUB_ARM_SITES,
        (0x6f672f83, 0x6f672f85),
        "stub 臂双站 GRD-G2"
    );
    assert_eq!(
        GUARD_CENSUS_E8[3], STUB_ARM_SITES.1,
        "stub 臂 call 站＝E8 第四站 GRD-G2"
    );
    assert_eq!(
        STUB_BAND_SPAN,
        (0x6f672e41, 0x6f673050),
        "stub 带全域 GRD-G2"
    );
    assert_eq!(JUMP_TABLE_ISLAND, 0x6f672fe8, "跳转表数据岛 GRD-G2");
    assert_eq!(
        JUMP_TABLE_FIRST_DWORD, 0x6f672f52,
        "跳转表首 dword（stub 带内 VA） GRD-G2"
    );
    assert!(
        JUMP_TABLE_FIRST_DWORD >= STUB_BAND_SPAN.0 && JUMP_TABLE_FIRST_DWORD < STUB_BAND_SPAN.1,
        "首 dword 落 stub 带内 GRD-G2"
    );
    // 守卫再检体 E8 站＝守卫再检调站（closure census join）。
    assert_eq!(GUARD_RECHECK_SITE, PIN_RECHECK_E8_SITE, "再检调站 GRD-G2");
    assert_eq!(GUARD_RECHECK_BODY.census.0, 1, "再检体 E8 恰 1 GRD-G2");
    let text = summary_text();
    let census = text
        .lines()
        .find(|l| l.contains("0x6f65c480 census＝E8 恰 4"))
        .expect("摘要含守卫 census 行");
    assert!(
        census.contains("0x6f4e29fa")
            && census.contains("0x6f672f85")
            && census.contains("0x6f49ae4b"),
        "census 行三站 token GRD-G2"
    );
}

// ===== G3 门序三支行为纯核（显式输入向量） =====

#[test]
fn g3_gate_branch_vectors() {
    // ①bit8 已死门：早退零调用（recheck 值不被读——门序在前）。
    let mut flags = 0x100u32;
    let mut p254 = 0x1111u32;
    let mut p250 = 0x2222u32;
    let run = death_guard_run(&mut flags, &mut p254, &mut p250, true);
    assert_eq!(run.branch, GuardBranch::AlreadyDead, "已死门分支 GRD-G3");
    assert!(run.steps.is_empty(), "早退零调用 GRD-G3");
    assert_eq!(run.flags_5c, 0x100, "早退旗域不变 GRD-G3");
    assert_eq!((p254, p250), (0x1111, 0x2222), "早退缺省对不变 GRD-G3");
    // bit8 以外位不拦（test 位测极性——0x200/0x2000/0x10 等位不影响门①）。
    let mut flags = 0x2210u32;
    let mut p254 = 0u32;
    let mut p250 = 0u32;
    let run = death_guard_run(&mut flags, &mut p254, &mut p250, false);
    assert_eq!(
        run.branch,
        GuardBranch::DeathMainPath,
        "bit8 以外位不拦 GRD-G3"
    );
    // ②阻死支：守卫再检体返非 0→清 0x2000＋缺省对双 −1（机读序）。
    let mut flags = 0x2011u32;
    let mut p254 = 0x7bu32;
    let mut p250 = 0x7cu32;
    let run = death_guard_run(&mut flags, &mut p254, &mut p250, true);
    assert_eq!(run.branch, GuardBranch::Blocked, "阻死分支 GRD-G3");
    assert_eq!(run.flags_5c, 0x0011, "阻死清 0x2000 余位保留 GRD-G3");
    assert_eq!(p254, GUARD_PAIR_RESET_VALUE, "缺省对槽一 −1 GRD-G3");
    assert_eq!(p250, GUARD_PAIR_RESET_VALUE, "缺省对槽二 −1 GRD-G3");
    assert_eq!(
        run.steps,
        vec![
            GuardStep::BlockedFlagCleared,
            GuardStep::PairSlot254Reset,
            GuardStep::PairSlot250Reset,
        ],
        "阻死支站序（先 254 后 250） GRD-G3"
    );
    assert_eq!(run.steps.len(), 3, "阻死支零调用站 GRD-G3");
    assert_eq!(GUARD_BLOCKED_AND_SITE, 0x6f65c495, "阻死 and 站 GRD-G3");
    // ②放行：再检体返 0→死亡主路（je 0x6f65c4b2 极性）。
    assert_eq!(GUARD_PASS_SITE, 0x6f65c4b2, "放行臂 GRD-G3");
    assert_eq!(GUARD_RECHECK_SITE, 0x6f65c48c, "再检调站 GRD-G3");
    assert_eq!(GUARD_DEAD_GATE_SITE, 0x6f65c483, "已死门站 GRD-G3");
    assert_eq!(GUARD_EARLY_EXIT_SITE, 0x6f65c4b0, "早退臂 GRD-G3");
    // ③死亡主路全链：站序 15 行＋旗域写入面 {0x100,0x20}。
    let mut flags = 0x2u32;
    let mut p254 = 0u32;
    let mut p250 = 0u32;
    let run = death_guard_run(&mut flags, &mut p254, &mut p250, false);
    assert_eq!(run.branch, GuardBranch::DeathMainPath, "主路分支 GRD-G3");
    assert_eq!(
        run.steps,
        vec![
            GuardStep::PreludeCall,
            GuardStep::DeadFlagSet,
            GuardStep::VtA0Call,
            GuardStep::Flag0x20Set,
            GuardStep::Node164Call,
            GuardStep::SetLifeStation,
            GuardStep::Call6f676670,
            GuardStep::Call6f6338e0,
            GuardStep::Call6f633650,
            GuardStep::ThrottleRevoke,
            GuardStep::Call6f655ee0,
            GuardStep::DeathTransition,
            GuardStep::GuardEmissions,
            GuardStep::Call6f675070,
            GuardStep::TailJumpCorpse,
        ],
        "主路全链站序 GRD-G3"
    );
    assert_eq!(run.flags_5c, 0x122, "主路旗域 0x100|0x20 置位 GRD-G3");
    assert_eq!(
        run.flags_5c & chain_gates::DEATH_FLAG_0X20,
        chain_gates::DEATH_FLAG_0X20,
        "主路 0x20 位 GRD-G3"
    );
    assert_eq!(p254 + p250, 0, "主路不触缺省对 GRD-G3");
    // 主路站数与 SetLife/转移站序（机读序——引擎时序：转移先于七步链入口）。
    assert_eq!(run.steps.len(), 15, "主路站数 GRD-G3");
    let trans = run
        .steps
        .iter()
        .position(|s| *s == GuardStep::DeathTransition)
        .expect("转移站在链");
    let setlife = run
        .steps
        .iter()
        .position(|s| *s == GuardStep::SetLifeStation)
        .expect("SetLife 站在链");
    assert!(setlife < trans, "SetLife 先于转移 GRD-G3");
    let tail = run.steps.len() - 1;
    assert_eq!(
        run.steps[tail],
        GuardStep::TailJumpCorpse,
        "尾跳收链 GRD-G3"
    );
}

// ===== G4 +0x40 转发垫（双源合流＋宿主双子对象偏移） =====

#[test]
fn g4_pad_dual_source_and_hosts() {
    // 垫纯核：ecx+0x40 前向加（thiscall；回绕面＝加法语义显式）。
    assert_eq!(pad_forward(0x1000), 0x1040, "垫加法 GRD-G4");
    assert_eq!(pad_forward(0xffff_ff00), 0xffff_ff40, "垫加法高位 GRD-G4");
    assert_eq!(pad_forward(u32::MAX), 0x3f, "垫回绕显式 GRD-G4");
    // 数据通道：vtable slot13 偏移结构一致＋RTTI 四元组。
    assert_eq!(PAD_CENSUS_E8, 0, "垫 E8 恰 0 GRD-G4");
    assert_eq!(PAD_CENSUS_E9, [0x6f50a8ec], "垫 E9 恰 1 站 GRD-G4");
    assert_eq!(PAD_CENSUS_TEXT_IMM32, 0, "垫 imm32 恰 0 GRD-G4");
    assert_eq!(PAD_CENSUS_FILE_DWORD, 1, "垫 dword 恰 1 GRD-G4");
    assert_eq!(PAD_DATA_STATION, 0x6f9e8214, "数据站 GRD-G4");
    assert_eq!(PAD_VTABLE_VA, 0x6f9e81e0, "vtable VA GRD-G4");
    assert_eq!(PAD_VTABLE_SLOT, 13, "slot13 GRD-G4");
    assert_eq!(PAD_VTABLE_SLOT_OFFSET, 0x34, "槽偏移 GRD-G4");
    assert_eq!(
        PAD_DATA_STATION,
        PAD_VTABLE_VA + PAD_VTABLE_SLOT_OFFSET as u32,
        "数据站＝vtable+0x34 结构 join GRD-G4"
    );
    assert_eq!(PAD_RTTI_COL_VA, 0x6faa1ad0, "COL VA GRD-G4");
    assert_eq!(PAD_RTTI_SIG, 0, "COL sig GRD-G4");
    assert_eq!(PAD_RTTI_PTD, 0x6fb9b7b4, "COL pTD GRD-G4");
    assert_eq!(PAD_RTTI_PCD, 0x6faa1ae4, "COL pCD GRD-G4");
    assert_eq!(PAD_RTTI_TD_NAME, ".?AVCEffectProcedural@@", "TD 名 GRD-G4");
    // 宿主通道：s340 同 callee 双子对象偏移各调一次（+0x44 直调＋+0x40 经垫）。
    assert_eq!(
        HERO_S340_DIRECT_SITE, 0x6f50a8e4,
        "s340 +0x44 直调站 GRD-G4"
    );
    assert_eq!(HERO_S340_PAD_SITE, 0x6f50a8ec, "s340 尾跳站 GRD-G4");
    assert!(
        HERO_S340_DIRECT_SITE < HERO_S340_PAD_SITE,
        "直调先于尾跳 GRD-G4"
    );
    assert_eq!(
        HERO_S340_PAD_SITE, PAD_CENSUS_E9[0],
        "尾跳站＝垫 E9 独占 GRD-G4"
    );
    let text = summary_text();
    let host = text
        .lines()
        .find(|l| l.contains("0x6f50a8b0（CAbilityHero s340"))
        .expect("摘要含 s340 宿主行");
    assert!(
        host.contains("65B/21") && host.contains("+0x44 直调＋+0x40 经垫"),
        "s340 宿主行双 token GRD-G4"
    );
    let sac = text
        .lines()
        .find(|l| l.contains("0x6f4e92d0（CAbilitySacrifice s344"))
        .expect("摘要含 s344 宿主行");
    assert!(
        sac.contains("132B/44") && sac.contains("jmp 0x6f65c480"),
        "s344 宿主行双 token GRD-G4"
    );
}
