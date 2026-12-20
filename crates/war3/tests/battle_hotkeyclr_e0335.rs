//! 热键清位体＋能力数据应用编排段级站序模型核验（可写刀⑫消费——E-0335
//! 增补 HOTKEYTRIG-EV3 R606；BATTLE-HOTKEYCLR-W，2026-12-20）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0335.md` 增补
//! HOTKEYTRIG-EV3 节＋battle 台账 R606 节＋探针摘要
//! `evidence/summaries/e0335-hotkeytrig3-ev.txt`（sha256
//! `8a4610c51fbd150a6b65bbd75be5c89b5ef9b24b21413470f9c88aa2ec684fb7`
//! 5322B 纯 LF）；模型来源＝探针
//! `evidence/parsers/probe_e0335_hotkeytrig3_ev.py`（sha256
//! `66e9fdaecbf0db330fa9b2bd6f552103ae3cd8855baeb887640c6880e4d30245`
//! 61834B——ab180 真界 670 条＋a7960 219 条全 SEQ PIN＋STATIONS 站表＋
//! census×2＋ab180_callees 48 行同源承载档）。
//!
//! 产品承载＝`game_input/hotkey_clear.rs`（FUN_6f3a7960 清位复合体门序
//! 纯核＋FUN_6f3ab180 真界段 A–J 站序表＋真界勘正 extent 钉＋caller
//! census）；**模型层只落段级站序，670 条逐句行为不落**。
//!
//! 验收向量（任务书口径）：探针 48/48 SELF-CHECK ALL PASS（摘要哈希
//! `8a4610c5…4fb7`）；PIN 站表/extent/sha/census 作期望。纯核分支向量
//! 以显式输入承载（宿主读数不冒充）。`--nocapture` 输出 `HKCLR` 行。
//!
//! 显式边界（沿留不猜·E-0335 R606 沿留移交承原样）：FUN_6f3ab180 进入
//! 通道＝vt 槽/表驱动候选（全镜像零静态引用·运行期他机）；a7960 逐句
//! 深面（旗域语义/子链载荷）与段内 callee own-body 沿留③；
//! 0x6f3abb30 thunk slot 0x12c/4=75 归属类沿留④。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::game_hud::resources::command_bar::PUSH_FACE_AC790;
use war3::game_input::hotkey_clear::{
    clear_body, ClearStep, SegmentKind, BUSY_FIELD, CALLER_CENSUS, CLEAR_BODY_EXT,
    CLEAR_BODY_FACTS, CLEAR_BODY_SHA, CLEAR_CALLER_HOST, CLEAR_CALLER_SITE, CLEAR_STATIONS,
    CLEAR_VALUE, FLAG_FIELD_144, FLAG_FIELD_90, FN_DUAL_C1, FN_DUAL_C2, FN_GS_CHECK,
    FN_HANDLE_PARSE, LGA_TAG, NOISE_BODY_347665_EXT, NOISE_BODY_347665_FACTS,
    NOISE_BODY_347665_SHA, ORCH_BODY_EXT, ORCH_BODY_FACTS, ORCH_BODY_SHA, ORCH_STATIONS,
    REC_FIELD_190, REC_HOTKEY_OFF, RING_BASE_FIELD, RING_COUNT_FIELD, SEGMENT_CALLEES,
    SEWN_R605_BYTES, SEWN_R605_EXT, SEWN_R605_SHA, SITE_CLEAR_WRITE, SITE_DUAL_C1, SITE_DUAL_C2,
    SITE_FLAG_144, SITE_FLAG_90, SITE_GATE_FAIL_EXIT, SITE_ORCH_APPLY_CALL, SITE_ORCH_BTN_CALLS,
    SITE_ORCH_CLEAR_CALL, SITE_ORCH_COOLDOWN_CALL, SITE_ORCH_GAMEUI_CALL, SITE_ORCH_GS_CALL,
    SITE_ORCH_KEYSTR_CALL, SITE_ORCH_PREFS_INIT, SITE_ORCH_PREFS_READ, SITE_ORCH_REFRESH_CALL,
    SITE_ORCH_TAIL_RET, SITE_ORCH_UNBIND_CALL, SITE_ORCH_WRITE_5AC, SITE_VT68_NOTIFY, STATE_BIT,
    STATE_FIELD, TAG_FIELD, VT_NOTIFY_OFF, VT_THUNK_ABB30_EXT,
};

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/e0335-hotkeytrig3-ev.txt";
const SUMMARY_SHA256: &str = "8a4610c51fbd150a6b65bbd75be5c89b5ef9b24b21413470f9c88aa2ec684fb7";
const PROBE: &str = "parsers/probe_e0335_hotkeytrig3_ev.py";
const PROBE_SHA256: &str = "66e9fdaecbf0db330fa9b2bd6f552103ae3cd8855baeb887640c6880e4d30245";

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

// ===== 探针 PIN 同源钉值（probe_e0335_hotkeytrig3_ev.py 机械转录） =====

/// PIN ab180_callees 48 行（首现站址·callee 升序＝段序）。
const PIN_ORCH_CALLEES: [(u32, u32); 48] = [
    (0x6f3a_b1d0, 0x6f03_7350),
    (0x6f3a_b21b, 0x6f65_18d0),
    (0x6f3a_b228, 0x6f66_e700),
    (0x6f3a_b231, 0x6f30_e9a0),
    (0x6f3a_b24f, 0x6f3f_82c0),
    (0x6f3a_b257, 0x6f46_f440),
    (0x6f3a_b271, 0x6f3f_8140),
    (0x6f3a_b295, 0x6f3f_9370),
    (0x6f3a_b2a1, 0x6f3a_7960),
    (0x6f3a_b2d1, 0x6f66_dfe0),
    (0x6f3a_b2ef, 0x6f65_2900),
    (0x6f3a_b332, 0x6f34_f3a0),
    (0x6f3a_b399, 0x6f66_78b0),
    (0x6f3a_b3b7, 0x6f3b_1c90),
    (0x6f3a_b3cc, 0x6f3b_1d20),
    (0x6f3a_b3fc, 0x6f38_f370),
    (0x6f3a_b410, 0x6f0b_b8d0),
    (0x6f3a_b420, 0x6f32_4ad0),
    (0x6f3a_b429, 0x6f33_6d50),
    (0x6f3a_b465, 0x6f0b_fa30),
    (0x6f3a_b4b2, 0x6f0b_b4e0),
    (0x6f3a_b4f3, 0x6f3a_f030),
    (0x6f3a_b51b, 0x6f32_6ae0),
    (0x6f3a_b575, 0x6f02_3e00),
    (0x6f3a_b585, 0x6f02_3ed0),
    (0x6f3a_b58e, 0x6f32_6ba0),
    (0x6f3a_b5a8, 0x6f32_70a0),
    (0x6f3a_b5e5, 0x6f63_cb00),
    (0x6f3a_b5f6, 0x6f63_cb60),
    (0x6f3a_b615, 0x6f09_0b00),
    (0x6f3a_b696, 0x6f12_05d4),
    (0x6f3a_b747, 0x6f12_0634),
    (0x6f3a_b7b2, 0x6f63_a8a0),
    (0x6f3a_b7c0, 0x6f37_d800),
    (0x6f3a_b7ef, 0x6f05_2f30),
    (0x6f3a_b84f, 0x6f3b_45b0),
    (0x6f3a_b888, 0x6f3b_45f0),
    (0x6f3a_b8cc, 0x6f3a_ec60),
    (0x6f3a_b907, 0x6f3a_eca0),
    (0x6f3a_b914, 0x6f63_ab40),
    (0x6f3a_b92a, 0x6f63_ac50),
    (0x6f3a_b96e, 0x6f35_8b10),
    (0x6f3a_b981, 0x6f35_9d60),
    (0x6f3a_b9be, 0x6f3b_5810),
    (0x6f3a_b9e8, 0x6f39_25a0),
    (0x6f3a_ba03, 0x6f35_0bb0),
    (0x6f3a_bad9, 0x6f35_6e50),
    (0x6f3a_bb04, 0x6f77_1125),
];

/// 段 A–J callee 计数（证据档逐段叙事机械转录；G＝0，GsCheck＝1）。
const PIN_SEGMENT_COUNTS: [(SegmentKind, usize); 11] = [
    (SegmentKind::SegmentA, 11),
    (SegmentKind::SegmentB, 5),
    (SegmentKind::SegmentC, 7),
    (SegmentKind::SegmentD, 4),
    (SegmentKind::SegmentE, 5),
    (SegmentKind::SegmentF, 3),
    (SegmentKind::SegmentG, 0),
    (SegmentKind::SegmentH, 4),
    (SegmentKind::SegmentI, 2),
    (SegmentKind::SegmentJ, 6),
    (SegmentKind::GsCheck, 1),
];

// ===== G0 摘要/探针身份钉与关键行复读 =====

#[test]
fn g0_summary_identity_and_key_lines() {
    let blob = read_evidence(SUMMARY);
    assert_eq!(sha256_lf(&blob), SUMMARY_SHA256, "摘要身份钉 HKCLR-G0");
    let probe = read_evidence(PROBE);
    assert_eq!(sha256_lf(&probe), PROBE_SHA256, "探针身份钉 HKCLR-G0");
    let probe_text = String::from_utf8(probe).expect("探针 UTF-8");
    // 探针 PIN 站表头部在档（机械 containment——本套件转录同源）。
    assert!(
        probe_text.contains("\"clear_call\": [1866117793, \"call 0x6f3a7960\"]"),
        "探针 ab180 清位调站行在档 HKCLR-G0"
    );
    assert!(
        probe_text.contains("\"lga_cmp\": [1866103181, \"cmp dword ptr [eax + 0xc], 0x2b61676c\"]"),
        "探针 a7960 'lga+' 门站行在档 HKCLR-G0"
    );
    assert!(
        probe_text.contains("\"c_a7960\": {\"0x6f3ab180\": [1866117793]}"),
        "探针 caller census 行在档 HKCLR-G0"
    );

    let text = summary_text();
    // 真界勘正行：缝合假界第三例＋真界 2445B/670＋GS check 站。
    let g1 = text
        .lines()
        .find(|l| l.contains("①R605 提交 extent"))
        .expect("摘要含真界勘正行");
    assert!(
        g1.contains("缝合假界") && g1.contains("2445B/670") && g1.contains("0x6f3abb04"),
        "真界勘正行三 token（假界/真界/GS 站）HKCLR-G0"
    );
    // 零静态引用行：caller census。
    let census = text
        .lines()
        .find(|l| l.contains("②caller census"))
        .expect("摘要含 caller census 行");
    assert!(
        census.contains("E8 恰 0") && census.contains("全镜像零静态引用"),
        "caller census 行双 token HKCLR-G0"
    );
    // a7960 门序行：'lga+' 门＋旗写＋子链环＋清位站＋caller 独占。
    let gate = text
        .lines()
        .find(|l| l.contains("④门序＝arg 句柄对"))
        .expect("摘要含门序行");
    assert!(
        gate.contains("0x2b61676c")
            && gate.contains("0x6f3a7ba0")
            && gate.contains("caller E8 恰 1"),
        "门序行三 token（标签/清位站/独占 caller）HKCLR-G0"
    );
    // 归判行：命令卡记录/按钮装配编排体。
    let verdict = text
        .lines()
        .find(|l| l.contains("归判＝命令卡记录/按钮装配编排体"))
        .expect("摘要含归判行");
    assert!(
        verdict.contains("语义名承既档域词不发明"),
        "归判行承档 token HKCLR-G0"
    );
}

// ===== G1 真界勘正 extent 钉（缝合假界第三例） =====

#[test]
fn g1_true_boundary_correction() {
    // 真界 [0x6f3ab180,0x6f3abb0d) 2445B/670 sha eb47e3ee…（PIN b_ab180_true）。
    assert_eq!(
        ORCH_BODY_EXT,
        (0x6f3a_b180, 0x6f3a_bb0d),
        "真界 extent HKCLR-G1"
    );
    assert_eq!(ORCH_BODY_FACTS, (2445, 670), "真界 字节/条数 HKCLR-G1");
    assert_eq!(
        ORCH_BODY_SHA, "eb47e3ee967fbd205b51365755ec182c376c17bb244e10db3be0c92ed55f233c",
        "真界 sha HKCLR-G1"
    );
    // 缝合假界 [0x6f3ab180,0x6f3abb3e) 2494B sha 32d6687c…（勘正对照）。
    assert_eq!(
        SEWN_R605_EXT,
        (0x6f3a_b180, 0x6f3a_bb3e),
        "缝合假界 extent HKCLR-G1"
    );
    assert_eq!(SEWN_R605_BYTES, 2494, "缝合假界字节数 HKCLR-G1");
    assert_eq!(
        SEWN_R605_SHA, "32d6687ce1e010f4c5d6144523b2bdba0a274e3fd0b9f85335f75b392f97dd9f",
        "缝合假界 sha HKCLR-G1"
    );
    // 假界缝合根因＝vt 转发 thunk 分立（14B [0x6f3abb30,0x6f3abb3e)）。
    assert_eq!(
        VT_THUNK_ABB30_EXT,
        (0x6f3a_bb30, 0x6f3a_bb3e),
        "thunk extent HKCLR-G1"
    );
    assert!(
        VT_THUNK_ABB30_EXT.1 <= SEWN_R605_EXT.1 && VT_THUNK_ABB30_EXT.0 > ORCH_BODY_EXT.1,
        "thunk 在真界尾后、假界域内（分立定谳）HKCLR-G1"
    );
    // 末条 ret 与 GS check 站序（GS 先行）。
    assert_eq!(SITE_ORCH_TAIL_RET, 0x6f3a_bb0c, "末条 ret HKCLR-G1");
    assert_eq!(SITE_ORCH_GS_CALL, 0x6f3a_bb04, "GS check 站 HKCLR-G1");
    assert_eq!(FN_GS_CHECK, 0x6f77_1125, "GS check 体 HKCLR-G1");
    assert!(SITE_ORCH_GS_CALL < SITE_ORCH_TAIL_RET, "GS 先行 HKCLR-G1");
    // 清位复合体 extent 723B/219 sha 981d3f59…（PIN b_a7960）。
    assert_eq!(
        CLEAR_BODY_EXT,
        (0x6f3a_7960, 0x6f3a_7c33),
        "a7960 extent HKCLR-G1"
    );
    assert_eq!(CLEAR_BODY_FACTS, (723, 219), "a7960 字节/条数 HKCLR-G1");
    assert_eq!(
        CLEAR_BODY_SHA, "981d3f5918b922eddf223f8054f29c60e82e72cc1a3b519a5d7c803c2f33b9ff",
        "a7960 sha HKCLR-G1"
    );
    // ④归判体 561B/126 sha e2e2dc87…（PIN b_body_347665）。
    assert_eq!(
        NOISE_BODY_347665_EXT,
        (0x6f34_7665, 0x6f34_7896),
        "④归判体 extent HKCLR-G1"
    );
    assert_eq!(
        NOISE_BODY_347665_FACTS,
        (561, 126),
        "④归判体 字节/条数 HKCLR-G1"
    );
    assert_eq!(
        NOISE_BODY_347665_SHA, "e2e2dc87c418514f28c3e7bfee1a77994f2f764037bd253f67c121934b5b198b",
        "④归判体 sha HKCLR-G1"
    );
    let text = summary_text();
    let sewn = text
        .lines()
        .find(|l| l.contains("sewn_R605＝"))
        .expect("摘要含缝合假界行");
    assert!(
        sewn.contains("2494B") && sewn.contains("32d6687c"),
        "缝合假界行双 token HKCLR-G1"
    );
}

// ===== G2 编排体段 A–J 站序表（PIN ab180_callees 48 行＋STATIONS 19 行） =====

#[test]
fn g2_orchestration_segment_model() {
    // 48 行 callee 全表零改动转录（站址＋callee 对齐 PIN）。
    let folded: Vec<(u32, u32)> = SEGMENT_CALLEES.iter().map(|(s, c, _)| (*s, *c)).collect();
    assert_eq!(folded, PIN_ORCH_CALLEES, "ab180_callees 48 行对拍 HKCLR-G2");
    // 段字母表与计数（A11/B5/C7/D4/E5/F3/G0/H4/I2/J6/GsCheck1）。
    for (kind, want) in PIN_SEGMENT_COUNTS {
        let got = SEGMENT_CALLEES
            .iter()
            .filter(|(_, _, k)| *k == kind)
            .count();
        assert_eq!(got, want, "段计数 {:?} HKCLR-G2", kind);
    }
    // 段序单调（段字母表序＝站址升序——SEGMENT_CALLEES 行序即段序）。
    let mut last: Option<usize> = None;
    for (_, _, k) in SEGMENT_CALLEES {
        let cur = PIN_SEGMENT_COUNTS.iter().position(|(kk, _)| *kk == k);
        if let (Some(l), Some(c)) = (last, cur) {
            assert!(c >= l, "段序单调 HKCLR-G2");
        }
        last = cur;
    }
    // PIN 站表 19 行零改动转录。
    assert_eq!(ORCH_STATIONS.len(), 19, "站表行数 HKCLR-G2");
    assert_eq!(
        ORCH_STATIONS[1],
        (0x6f3a_b2a1, "call 0x6f3a7960"),
        "清位调站行 HKCLR-G2"
    );
    assert_eq!(
        ORCH_STATIONS[8],
        (0x6f3a_b81b, "mov dword ptr [eax + 0x5ac], ecx"),
        "段 G 热键写站行 HKCLR-G2"
    );
    assert_eq!(
        ORCH_STATIONS[18],
        (0x6f3a_bb0c, "ret"),
        "末条 ret 行 HKCLR-G2"
    );
    // 站址升序（站表保序＝PIN）。
    assert!(
        ORCH_STATIONS.windows(2).all(|w| w[0].0 < w[1].0),
        "站表升序 HKCLR-G2"
    );
    // 语义锚常量（证据档段叙事站址）。
    assert_eq!(SITE_ORCH_CLEAR_CALL, 0x6f3a_b2a1, "段 A 清位调站 HKCLR-G2");
    assert_eq!(
        SITE_ORCH_GAMEUI_CALL, 0x6f3a_b332,
        "段 B getter 站 HKCLR-G2"
    );
    assert_eq!(SITE_ORCH_KEYSTR_CALL, 0x6f3a_b420, "段 C 键串站 HKCLR-G2");
    assert_eq!(
        SITE_ORCH_PREFS_INIT, 0x6f3a_b575,
        "段 D 懒初始化站 HKCLR-G2"
    );
    assert_eq!(SITE_ORCH_PREFS_READ, 0x6f3a_b585, "段 D 读取器站 HKCLR-G2");
    assert_eq!(SITE_ORCH_WRITE_5AC, 0x6f3a_b81b, "段 G 热键写站 HKCLR-G2");
    assert_eq!(
        SITE_ORCH_BTN_CALLS,
        [0x6f3a_b84f, 0x6f3a_b888, 0x6f3a_b8cc, 0x6f3a_b907],
        "段 H 按钮族四站 HKCLR-G2"
    );
    assert_eq!(
        SITE_ORCH_REFRESH_CALL, 0x6f3a_b96e,
        "段 J 刷新壳站 HKCLR-G2"
    );
    assert_eq!(
        SITE_ORCH_COOLDOWN_CALL, 0x6f3a_b9be,
        "段 J 冷却链站 HKCLR-G2"
    );
    assert_eq!(SITE_ORCH_UNBIND_CALL, 0x6f3a_b9e8, "段 J 解绑站 HKCLR-G2");
    assert_eq!(
        SITE_ORCH_APPLY_CALL, 0x6f3a_bad9,
        "段 J 选择应用站 HKCLR-G2"
    );
    // 段 A 清位调 callee＝清位复合体本体（互为专属单元锚）。
    let clear_row = SEGMENT_CALLEES
        .iter()
        .find(|(s, _, _)| *s == SITE_ORCH_CLEAR_CALL)
        .expect("段 A 清位调行在表");
    assert_eq!(
        clear_row,
        &(0x6f3a_b2a1, 0x6f3a_7960, SegmentKind::SegmentA),
        "清位调行 callee＝FUN_6f3a7960 HKCLR-G2"
    );
    // 段 G＝零 callee 段（写站唯一内容）。
    assert!(
        !SEGMENT_CALLEES
            .iter()
            .any(|(s, _, k)| *k == SegmentKind::SegmentG && *s != 0),
        "段 G 零 callee HKCLR-G2"
    );
    // caller census：编排体零静态引用；清位复合体恰 1 独占。
    assert_eq!(CALLER_CENSUS.1, 1, "清位 caller 恰 1 HKCLR-G2");
    assert_eq!(CALLER_CENSUS.0.len(), 1, "清位 caller 表行数 HKCLR-G2");
    assert_eq!(
        (CALLER_CENSUS.0[0].0, CALLER_CENSUS.0[0].1),
        (CLEAR_CALLER_HOST, [CLEAR_CALLER_SITE].as_slice()),
        "清位 caller 宿主/站 HKCLR-G2"
    );
    assert_eq!(CLEAR_CALLER_HOST, 0x6f3a_b180, "宿主＝编排体 HKCLR-G2");
    assert_eq!(CLEAR_CALLER_SITE, 0x6f3a_b2a1, "站＝段 A 清位调 HKCLR-G2");
    let text = summary_text();
    let seg_line = text
        .lines()
        .find(|l| l.contains("③段 A（门＋能力域读＋清位调）"))
        .expect("摘要含段 A 行");
    assert!(
        seg_line.contains("0x6f3ab2a1")
            && seg_line.contains("0x6f3f82c0")
            && seg_line.contains("0x6f652900"),
        "段 A 行 callee 序三 token HKCLR-G2"
    );
}

// ===== G3 清位复合体门序纯核（PIN a7960 STATIONS 10 行＋SEQ 极性） =====

#[test]
fn g3_clear_body_gate_order() {
    // PIN 站表 10 行零改动转录。
    assert_eq!(CLEAR_STATIONS.len(), 10, "a7960 站表行数 HKCLR-G3");
    assert_eq!(
        CLEAR_STATIONS[0],
        (0x6f3a_797e, "call 0x6f037350"),
        "句柄解析站行 HKCLR-G3"
    );
    assert_eq!(
        CLEAR_STATIONS[1],
        (0x6f3a_798d, "cmp dword ptr [eax + 0xc], 0x2b61676c"),
        "'lga+' 门站行 HKCLR-G3"
    );
    assert_eq!(
        CLEAR_STATIONS[9],
        (0x6f3a_7ba0, "mov dword ptr [eax + 0x5ac], 0xffffffff"),
        "清位站行 HKCLR-G3"
    );
    assert!(
        CLEAR_STATIONS.windows(2).all(|w| w[0].0 < w[1].0),
        "a7960 站表升序 HKCLR-G3"
    );
    // 站序：旗写先于 vt 通知先于双读先于清位站（证据档门序叙事）。
    assert!(SITE_FLAG_144 < SITE_FLAG_90, "旗写序 HKCLR-G3");
    assert!(SITE_FLAG_90 < SITE_VT68_NOTIFY, "旗写先于 vt 通知 HKCLR-G3");
    assert!(SITE_VT68_NOTIFY < SITE_DUAL_C1, "vt 先于双读 HKCLR-G3");
    assert!(SITE_DUAL_C1 < SITE_DUAL_C2, "双读序 HKCLR-G3");
    assert!(SITE_DUAL_C2 < SITE_CLEAR_WRITE, "双读先于清位站 HKCLR-G3");
    // 语义常量（机读）。
    assert_eq!(TAG_FIELD, 0xc, "标签域 HKCLR-G3");
    assert_eq!(LGA_TAG, 0x2b61_676c, "'lga+' 标签 HKCLR-G3");
    assert_eq!(BUSY_FIELD, 0x20, "忙碌域 HKCLR-G3");
    assert_eq!(STATE_FIELD, 0x5c, "状态旗域 HKCLR-G3");
    assert_eq!(STATE_BIT, 0x100, "状态旗位 HKCLR-G3");
    assert_eq!(FLAG_FIELD_144, 0x144, "旗写域一 HKCLR-G3");
    assert_eq!(FLAG_FIELD_90, 0x90, "旗写域二 HKCLR-G3");
    assert_eq!(VT_NOTIFY_OFF, 0x68, "vt 通知槽 HKCLR-G3");
    assert_eq!(RING_COUNT_FIELD, 0x12c, "环计数域 HKCLR-G3");
    assert_eq!(RING_BASE_FIELD, 0x130, "环数组基域 HKCLR-G3");
    assert_eq!(REC_FIELD_190, 0x190, "环条目记录域 HKCLR-G3");
    assert_eq!(REC_HOTKEY_OFF, 0x5ac, "记录热键域 HKCLR-G3");
    assert_eq!(CLEAR_VALUE, 0xffff_ffff, "清位值＝-1 HKCLR-G3");
    assert_eq!(FN_HANDLE_PARSE, 0x6f03_7350, "句柄解析体 HKCLR-G3");
    assert_eq!(FN_DUAL_C1, 0x6f65_18d0, "双读一 HKCLR-G3");
    assert_eq!(FN_DUAL_C2, 0x6f66_dfe0, "双读二 HKCLR-G3");
    assert_eq!(SITE_GATE_FAIL_EXIT, 0x6f3a_7c1a, "门败退场臂 HKCLR-G3");

    // 门闭向量（SEQ 极性——五门 je/jne 0x6f3a7c1a）。
    let arg = 0x1122_0000u32;
    let steps = clear_body(None, LGA_TAG, 0, 0, 1, 1, 3);
    assert_eq!(
        steps,
        vec![ClearStep::ArgNull, ClearStep::GateFailExit],
        "arg 空门闭 HKCLR-G3"
    );
    let steps = clear_body(Some(0), LGA_TAG, 0, 0, 1, 1, 3);
    assert_eq!(
        steps,
        vec![
            ClearStep::HandleResolve,
            ClearStep::HandleNull,
            ClearStep::GateFailExit
        ],
        "解析空门闭 HKCLR-G3"
    );
    let steps = clear_body(Some(arg), 0x1234, 0, 0, 1, 1, 3);
    assert_eq!(
        steps,
        vec![
            ClearStep::HandleResolve,
            ClearStep::TagMismatch,
            ClearStep::GateFailExit
        ],
        "'lga+' 门闭 HKCLR-G3"
    );
    let steps = clear_body(Some(arg), LGA_TAG, 7, 0, 1, 1, 3);
    assert_eq!(
        steps,
        vec![
            ClearStep::HandleResolve,
            ClearStep::Busy,
            ClearStep::GateFailExit
        ],
        "忙碌门闭 HKCLR-G3"
    );
    let steps = clear_body(Some(arg), LGA_TAG, 0, 0x100, 1, 1, 3);
    assert_eq!(
        steps,
        vec![
            ClearStep::HandleResolve,
            ClearStep::StateBusy,
            ClearStep::GateFailExit
        ],
        "状态旗门闭 HKCLR-G3"
    );
    // 环空＝干净退（无清位站——SEQ 0x6f3a7c11 ret 4）。
    let steps = clear_body(Some(arg), LGA_TAG, 0, 0, 0xaaaa, 0xbbbb, 0);
    assert_eq!(
        steps,
        vec![
            ClearStep::HandleResolve,
            ClearStep::FlagsSet,
            ClearStep::VtNotify,
            ClearStep::DualRead {
                c1: 0xaaaa,
                c2: 0xbbbb
            },
            ClearStep::RingWalk { count: 0 },
        ],
        "环空干净退 HKCLR-G3"
    );
    // 全通：旗写→vt 通知→双读→环→清位站（PIN 门序全链）。
    let steps = clear_body(Some(arg), LGA_TAG, 0, 0x2ff, 0x1111, 0x2222, 4);
    assert_eq!(
        steps,
        vec![
            ClearStep::HandleResolve,
            ClearStep::FlagsSet,
            ClearStep::VtNotify,
            ClearStep::DualRead {
                c1: 0x1111,
                c2: 0x2222
            },
            ClearStep::RingWalk { count: 4 },
            ClearStep::HotkeyClear,
        ],
        "门序全链 HKCLR-G3"
    );
    // 状态旗位内含 0x100 以外位不拦（test 位测极性）。
    let steps = clear_body(Some(arg), LGA_TAG, 0, 0x2ff, 1, 1, 1);
    assert!(
        steps.contains(&ClearStep::FlagsSet) && !steps.contains(&ClearStep::StateBusy),
        "0x100 以外位不拦 HKCLR-G3"
    );
}

// ===== G4 ③销案 join＋④归判承档 =====

#[test]
fn g4_case_close_and_verdict_joins() {
    // ③销案＝e0333 增补既档闭：FUN_6f3aea90 tooltip 装载核消费单源在
    // command_bar.rs PUSH_FACE_AC790（e0333 F3 单源——join 不重写）。
    assert_eq!(
        PUSH_FACE_AC790.0, 0x6f3a_c790,
        "AC790 体 join（e0333 单源）HKCLR-G4"
    );
    let text = summary_text();
    let close = text
        .lines()
        .find(|l| l.contains("⑤③FUN_6f3aea90 tooltip 装载体"))
        .expect("摘要含销案行");
    assert!(
        close.contains("e0333 增补既档闭") && close.contains("引用即闭销案"),
        "销案行双 token HKCLR-G4"
    );
    // ④归判＝布局/位置结构域（esi 场廓 +0x5a4..+0x5b8 带）＝非命令卡/
    // 非能力类——业务名不发明，只承 extent 钉。
    let verdict = text
        .lines()
        .find(|l| l.contains("⑥④0x6f347665 归判"))
        .expect("摘要含归判行");
    assert!(
        verdict.contains("布局/位置结构域") && verdict.contains("跨类噪声定性维持"),
        "归判行双 token HKCLR-G4"
    );
    // 沿留声明行（进入通道 vt 槽候选）。
    let open = text
        .lines()
        .find(|l| l.contains("进入通道零静态引用沿留声明"))
        .expect("摘要含沿留声明行");
    assert!(
        open.contains("vt 槽/表驱动候选") && open.contains("运行期他机"),
        "沿留声明行双 token HKCLR-G4"
    );
}
