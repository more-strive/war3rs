//! 9d8c 接管者协议类族模型层核验（可写刀⑨消费——E-0335 增补
//! ABILACT-EV R592；BATTLE-TAKERPROT-W，2026-12-20）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0335.md` 增补
//! ABILACT-EV 节＋battle 台账 R592 节＋探针摘要
//! `evidence/summaries/battle-abilact-ev.txt`（sha256
//! `f2de11a3d2304607fa6dfc14c94ebec82a9247b11382178c578e479d2f08b195`
//! 5201B 纯 LF）；模型来源＝探针
//! `evidence/parsers/probe_battle_abilact_ev.py`（sha256
//! `1f93bb1b3dd00fa25659c5e3aa8faca3ee365928c59fd90c990f1738279d7b71`
//! 30303B——SETTER/SLOT33/CD50/BASE34/BASE35/WF34/WF35 全 SEQ＋
//! BASE35_VT_NAMES 41 名单同源承载档）。
//!
//! 产品承载＝`game_input/taker_prot.rs`（slot33 广播递归纯核＋释放原语
//! 逐句＋slot34/35 基类默认双件协议序＋41 vt 名单与行归属解析＋
//! CWorldFrameWar3 唯一覆写对逐句＋拆除通知槽形）；setter 纯核单源在
//! `game_input/input_targets.rs`（本套件只 join 不重写）。
//!
//! 验收向量（任务书口径）：摘要「G1 身份定谳/基类双件/wf 覆写对/拆除
//! 槽形」行＋探针 PIN 全 SEQ 步序与名单——纯核分支向量以显式输入承载
//! （宿主读数不冒充）。
//!
//! 显式边界（沿留不猜·E-0335 R592 沿留移交承原样）：每帧驱动链
//! FUN_6f09be30/FUN_6f0996e0 只钉锚不接线；wf 体 callee own-body
//! （0x6f3c3370 族）沿留⑤；0x6f0be2d0/0x6f0bf2f0/0x6f0566d0 只钉站锚；
//! GLUEMGR 槽34/35 上冒体与 CControl vt +0x88/+0x8c 通知行两槽号域并存
//! 不合并（`glue::hostface` E-0061 域词承原样）。`--nocapture` 输出
//! `TAKER` 行。
//!
//! 续棒扩展（R603·BATTLE-TAKERPROT2-W 续刀＝R594 ABILACT-EV2 已闭证据消
//! 费）：G10＝slot33 arg0 源 +0x2c 状态重装体 FUN_6f09cd13（PIN CD13_EXT/
//! SEQ）；G11＝释放链终端 0x6f0c9830 own-body（C9830/CA010/A3A10 PIN）＋
//! slot33 调用方谱（raw 76＝真 66＋伪 10·CFrame 系恰 2 站）。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::game_input::input_targets::{
    takeover_set, TAKEOVER_OFF_ACTIVATE, TAKEOVER_OFF_DEACTIVATE,
};
use war3::game_input::taker_prot::{
    base_notify_steps, is_family, is_slot31_32_override, release_primitive, release_terminal_steps,
    slot33_broadcast, slot34_row_of, slot35_row_of, state_reload, wf_activate, wf_deactivate,
    wf_gate_open, BaseNotifyStep, DemolitionNotify, NotifyRow, ReleaseStep, ReleaseTerminalStep,
    Slot33Step, StateReloadInput, StateReloadStep, WfActivateInput, WfActivateStep,
    WfDeactivateInput, WfDeactivateStep, WfGameUiView, CALLEE_DEACT_MARK, CALLEE_HIDE_WALK,
    CALLEE_SELECT_ARM, CALLEE_SELECT_CLEAR, CALLEE_TAIL_97C0, CALLEE_TAIL_9810, CHILD_FIRST_FIELD,
    CHILD_NEXT_FIELD, CHILD_NODE_OBJ_FIELD, DEMOLITION_NOTIFIES, DRIVE_BODY, DRIVE_POINT_TEST,
    EVENT_KEY, EVENT_RECORD, EVENT_RECORD_KEY, EVENT_RECORD_PAYLOAD, FAMILY_VT_NAMES, FIRE_VT_OFF,
    GAMEUI_F1AC_GATE, GAMEUI_GETTER, GLUEMGR_SLOT34_BUBBLE, GLUEMGR_SLOT35_BUBBLE, OBSERVER_QUERY,
    RELEASE_BUILD, RELEASE_NULL_RET_SITE, RELEASE_PRIMITIVE, RELEASE_QUERY, RELEASE_QUERY_EXT,
    RELEASE_TAILJUMP, RELEASE_TERMINAL, RELOAD_BODY, RELOAD_BROADCAST_CALL_SITE,
    RELOAD_BROADCAST_VT_OFF, RELOAD_CLEAR, RELOAD_LOAD, RELOAD_STATE_FIELD, RENDER_STATE_GLOBAL,
    RENDER_TERMINAL, SETTER_CALLER_SITE, SETTER_SITE, SLOT31_32_OVERRIDE_NAMES, SLOT33_BODY,
    SLOT33_CFRAME_SITES, SLOT33_CHILD_VT_OFF, SLOT33_GUARD_FIELD, SLOT33_PSEUDO_SITES,
    SLOT33_RAW84_HITS, SLOT33_REAL_SITES, SLOT33_RECURSE_SITE, SLOT33_RELEASE_SITE,
    SLOT34_ACTIVATE_BASE, SLOT34_ROW_VT_OFF, SLOT35_DEACTIVATE_BASE, SLOT35_ROW_VT_OFF, STATE_BIT,
    STATE_BIT_CLEAR, STATE_BIT_SET, TAKER_GLOBAL, TERMINAL_ARG1, TERMINAL_ARG2, TREF_QUERY,
    WF_ACTIVATE_BODY, WF_DEACTIVATE_BODY, WF_F1C4, WF_F248, WF_F250, WF_F2F8, WF_F2FC, WF_F300,
    WF_VT, WF_VT_RTTI,
};
use war3::glue::evtchain::targets as evt_targets;
use war3::glue::evtchain::xrefs as evt_xrefs;
use war3::glue::hostface::targets as hf_targets;

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/battle-abilact-ev.txt";
const SUMMARY_SHA256: &str = "f2de11a3d2304607fa6dfc14c94ebec82a9247b11382178c578e479d2f08b195";
const PROBE: &str = "parsers/probe_battle_abilact_ev.py";
const PROBE_SHA256: &str = "1f93bb1b3dd00fa25659c5e3aa8faca3ee365928c59fd90c990f1738279d7b71";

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

// ===== 探针 PIN 同源钉值（probe_battle_abilact_ev.py 机械转录） =====

/// PIN BASE34/BASE35 体界（字节 extent）。
const PIN_BASE34_EXT: (u32, u32) = (0x6f0b_eac0, 0x6f0b_eb03);
const PIN_BASE35_EXT: (u32, u32) = (0x6f0b_eb10, 0x6f0b_eb53);
/// PIN SETTER 体界（seamless·46B）。
const PIN_SETTER_EXT: (u32, u32) = (0x6f09_cf40, 0x6f09_cf6e);
/// PIN SLOT33 体界（62B·尾 ret 4）。
const PIN_SLOT33_EXT: (u32, u32) = (0x6f09_b7f0, 0x6f09_b82e);
/// PIN CD50 体界（33B）。
const PIN_CD50_EXT: (u32, u32) = (0x6f09_cd50, 0x6f09_cd71);
/// PIN WF34/WF35 体界。
const PIN_WF34_EXT: (u32, u32) = (0x6f36_79a0, 0x6f36_7a83);
const PIN_WF35_EXT: (u32, u32) = (0x6f36_7a90, 0x6f36_7b31);
/// PIN BASE35_VT_NAMES 41 名单（字节排序序·零改动转录）。
const PIN_FAMILY_VT_NAMES: [&str; 41] = [
    ".?AVCBattleNetChatActionMenu@@",
    ".?AVCBattleNetChatEditBox@@",
    ".?AVCBattleNetClanMateListBox@@",
    ".?AVCBattleNetClanPane@@",
    ".?AVCBattleNetFriendsListBox@@",
    ".?AVCBattleNetFriendsPane@@",
    ".?AVCBattleNetIconSelectBox@@",
    ".?AVCBattleNetNewsBox@@",
    ".?AVCBattleNetProfileListBox@@",
    ".?AVCBattleNetStatusBox@@",
    ".?AVCBattleNetUserListBox@@",
    ".?AVCButtonFrame@@",
    ".?AVCCampaignListBox@@",
    ".?AVCChatDisplay@@",
    ".?AVCChatEditBox@@",
    ".?AVCCheckBox@@",
    ".?AVCCheckListBox@@",
    ".?AVCControl@@",
    ".?AVCEditBox@@",
    ".?AVCLeaderboardList@@",
    ".?AVCListBox@@",
    ".?AVCListBoxItem@@",
    ".?AVCListBoxWar3@@",
    ".?AVCListButton@@",
    ".?AVCMapList@@",
    ".?AVCMapPreferenceBox@@",
    ".?AVCMenu@@",
    ".?AVCMultiboardList@@",
    ".?AVCPopupMenu@@",
    ".?AVCPortraitButton@@",
    ".?AVCQuestItemList@@",
    ".?AVCQuestList@@",
    ".?AVCRadioGroup@@",
    ".?AVCScrollBar@@",
    ".?AVCSlashChatBox@@",
    ".?AVCSlider@@",
    ".?AVCTeamColorMenu@@",
    ".?AVCTextArea@@",
    ".?AVCTextButtonFrame@@",
    ".?AVCTextFrame@@",
    ".?AVCTimerTextFrame@@",
];

// ===== G0 摘要身份钉与关键行复读 =====

#[test]
fn g0_summary_identity_and_key_lines() {
    let blob = read_evidence(SUMMARY);
    assert_eq!(sha256_lf(&blob), SUMMARY_SHA256, "摘要身份钉 {SUMMARY}");
    let probe = read_evidence(PROBE);
    assert_eq!(sha256_lf(&probe), PROBE_SHA256, "探针身份钉 {PROBE}");
    let probe_text = String::from_utf8(probe).expect("探针 UTF-8");
    assert!(
        probe_text.contains("BASE35_VT_NAMES = ['.?AVCBattleNetChatActionMenu@@'"),
        "探针 PIN 名单头部在档（TAKER-G0）"
    );

    let text = summary_text();
    // 身份定谳行：值域＝帧树 CControl 系帧对象·族总 42 vt·每帧驱动链。
    let verdict = text
        .lines()
        .find(|l| l.contains("身份定谳：9d8c 值域"))
        .expect("摘要含身份定谳行");
    assert!(
        verdict.contains("协议类族 42 vt") && verdict.contains("FUN_6f09be30 -> FUN_6f0996e0"),
        "身份定谳行双 token（族 42 vt＋驱动链）〔TAKER-G0〕"
    );
    // slot33 行：守卫 +0x2c + 9d8c==this -> FUN_6f09cd50 + 子链递归。
    let slot33 = text
        .lines()
        .find(|l| l.contains("slot33 单例比较体 0x6f09b7f0"))
        .expect("摘要含 slot33 行");
    assert!(
        slot33.contains("9d8c==this")
            && slot33.contains("FUN_6f09cd50")
            && slot33.contains("[子件vt+0x84]"),
        "slot33 行三 token〔TAKER-G0〕"
    );
    // 基类双件行：0x40090066 事件发射＋记录域。
    let base = text
        .lines()
        .find(|l| l.contains("slot34/35 基类默认双件"))
        .expect("摘要含基类双件行");
    assert!(
        base.contains("0x40090066")
            && base.contains("0x6fb664fc=1/0")
            && base.contains("0x6fb664ec"),
        "基类双件行三 token（键/载荷/记录基）〔TAKER-G0〕"
    );
    // wf 覆写对行：旗与门。
    let wf34 = text
        .lines()
        .find(|l| l.contains("wf slot34 激活 0x6f3679a0"))
        .expect("摘要含 wf 激活行");
    assert!(
        wf34.contains("[ebx+0x2f8]/[ebx+0x300] 门") && wf34.contains("[ebx+0x2fc]=1"),
        "wf 激活行旗/门 token〔TAKER-G0〕"
    );
    let wf35 = text
        .lines()
        .find(|l| l.contains("wf slot35 停用 0x6f367a90"))
        .expect("摘要含 wf 停用行");
    assert!(
        wf35.contains("[ebx+0x2fc]=0"),
        "wf 停用行旗 token〔TAKER-G0〕"
    );
    // 拆除槽形行：9d90→slot37 新钉。
    let demo = text
        .lines()
        .find(|l| l.contains("拆除体 FUN_6f098f50 通知槽形全钉"))
        .expect("摘要含拆除槽形行");
    assert!(
        demo.contains("9d90->[vt+0x94](slot37)") && demo.contains("9d8c->[vt+0x8c](slot35)"),
        "拆除槽形行双 token〔TAKER-G0〕"
    );
}

// ===== G1 setter 通知协议（join input_targets 纯核·PIN SEQ 序） =====

#[test]
fn g1_setter_join_and_notify_order() {
    // 体界/站址 join（PIN SETTER_EXT＋写站）。
    assert_eq!(PIN_SETTER_EXT.0, 0x6f09_cf40, "setter 体首〔TAKER-G1〕");
    assert_eq!(SETTER_SITE, 0x6f09_cf59, "setter 写站 89 35 形〔TAKER-G1〕");
    assert_eq!(
        TAKEOVER_OFF_DEACTIVATE, 0x8c,
        "停用通知行 vt+0x8c＝slot35〔TAKER-G1〕"
    );
    assert_eq!(
        TAKEOVER_OFF_ACTIVATE, 0x88,
        "激活通知行 vt+0x88＝slot34〔TAKER-G1〕"
    );

    // 通知序（PIN SEQ 逐句：arg==现值 je 早退→旧≠0 call [旧+0x8c]→写→
    // 新≠0 尾跳 [新+0x88]）——input_targets::takeover_set 单源行为对拍。
    let mut cell = Some(0x1234_5678);
    let out = takeover_set(&mut cell, 0x1234_5678);
    assert!(
        !out.written && out.notifies.is_empty(),
        "arg==现值早退〔TAKER-G1〕"
    );

    let out = takeover_set(&mut cell, 0x9abc_def0);
    assert!(out.written, "写执行〔TAKER-G1〕");
    assert_eq!(cell, Some(0x9abc_def0), "全局终态〔TAKER-G1〕");
    assert_eq!(out.notifies.len(), 2, "通知对两发〔TAKER-G1〕");
    assert_eq!(
        out.notifies[0].obj, 0x1234_5678,
        "旧者先（停用）〔TAKER-G1〕"
    );
    assert_eq!(out.notifies[0].vt_off, 0x8c, "停用 [旧vt+0x8c]〔TAKER-G1〕");
    assert_eq!(
        out.notifies[1].obj, 0x9abc_def0,
        "新者后（激活·尾跳形）〔TAKER-G1〕"
    );
    assert_eq!(out.notifies[1].vt_off, 0x88, "激活 [新vt+0x88]〔TAKER-G1〕");

    // 清 0 支：旧≠0 只发停用、写 0、无激活。
    let out = takeover_set(&mut cell, 0);
    assert_eq!(cell, None, "清 0 终态〔TAKER-G1〕");
    assert_eq!(out.notifies.len(), 1, "只停用〔TAKER-G1〕");
    assert_eq!(out.notifies[0].vt_off, 0x8c, "停用行〔TAKER-G1〕");
}

// ===== G2 slot33 广播递归（PIN SLOT33 SEQ 步序） =====

#[test]
fn g2_slot33_broadcast_recursion() {
    // 体界与站序（PIN：释放臂 0x6f09b809 先于递归站 0x6f09b81b）。
    assert_eq!(
        PIN_SLOT33_EXT,
        (SLOT33_BODY, 0x6f09_b82e),
        "slot33 体界〔TAKER-G2〕"
    );
    assert_eq!(SLOT33_GUARD_FIELD, 0x2c, "守卫字段〔TAKER-G2〕");
    assert_eq!(SLOT33_CHILD_VT_OFF, 0x84, "子项虚调 vt+0x84〔TAKER-G2〕");
    assert_eq!(CHILD_FIRST_FIELD, 0x1c, "子链首〔TAKER-G2〕");
    assert_eq!(CHILD_NEXT_FIELD, 0x8, "子链次〔TAKER-G2〕");
    assert_eq!(
        CHILD_NODE_OBJ_FIELD, 0xc,
        "节点+0xc＝子帧对象（PIN 新钉）〔TAKER-G2〕"
    );
    assert_eq!(SLOT33_RELEASE_SITE, 0x6f09_b809, "释放臂站〔TAKER-G2〕");
    assert_eq!(SLOT33_RECURSE_SITE, 0x6f09_b81b, "递归站〔TAKER-G2〕");
    assert!(
        SLOT33_RELEASE_SITE < SLOT33_RECURSE_SITE,
        "释放臂先于子链递归（PIN 0x6f09b809<0x6f09b81b）〔TAKER-G2〕"
    );
    // join：hostface GLUEMGR 域同体同字段（引用不重复取证）。
    assert_eq!(
        hf_targets::SLOT33_BROADCAST,
        SLOT33_BODY,
        "hostface 同体 join〔TAKER-G2〕"
    );
    assert_eq!(
        hf_targets::SLOT33_GUARD_FIELD,
        SLOT33_GUARD_FIELD,
        "守卫字段 join〔TAKER-G2〕"
    );
    assert_eq!(
        hf_targets::CHILD_FIRST_FIELD,
        CHILD_FIRST_FIELD,
        "子链字段 join〔TAKER-G2〕"
    );

    // 守卫闭：[this+0x2c]≠0 → jne 早退（全体不走·PIN 0x6f09b7fa）。
    let steps = slot33_broadcast(0x1111, 0x1111, 5, &[0x2222]);
    assert_eq!(steps, vec![Slot33Step::GuardBlocked], "守卫闭〔TAKER-G2〕");

    // 释放臂＋递归：taker==this → cd50(param) 在前，子链按序。
    let steps = slot33_broadcast(0x1111, 0x1111, 0, &[0x2222, 0x3333]);
    assert_eq!(
        steps,
        vec![
            Slot33Step::ReleaseArm,
            Slot33Step::ChildNotify { child: 0x2222 },
            Slot33Step::ChildNotify { child: 0x3333 },
        ],
        "释放臂→子链序〔TAKER-G2〕"
    );

    // taker≠this：只递归。
    let steps = slot33_broadcast(0x1111, 0x4444, 0, &[0x2222]);
    assert_eq!(
        steps,
        vec![Slot33Step::ChildNotify { child: 0x2222 }],
        "只递归〔TAKER-G2〕"
    );

    // 守卫开＋空子链：只有释放臂。
    let steps = slot33_broadcast(0x1111, 0x1111, 0, &[]);
    assert_eq!(steps, vec![Slot33Step::ReleaseArm], "空子链〔TAKER-G2〕");
}

// ===== G3 释放原语（PIN CD50 SEQ·caller 恰 4 join） =====

#[test]
fn g3_release_primitive_chain() {
    assert_eq!(
        PIN_CD50_EXT,
        (RELEASE_PRIMITIVE, 0x6f09_cd71),
        "cd50 体界〔TAKER-G3〕"
    );
    assert_eq!(RELEASE_QUERY, 0x6f0c_a010, "查询 getter〔TAKER-G3〕");
    assert_eq!(RELEASE_BUILD, 0x6f0c_a020, "SEH 建层〔TAKER-G3〕");
    assert_eq!(RELEASE_TAILJUMP, 0x6f0c_9830, "尾跳目标〔TAKER-G3〕");
    assert_eq!(
        RELEASE_NULL_RET_SITE, 0x6f09_cd6d,
        "空查询早退站〔TAKER-G3〕"
    );

    // 查询空 → ret 4（PIN je 0x6f09cd6d 臂）。
    assert_eq!(
        release_primitive(None),
        vec![ReleaseStep::Query, ReleaseStep::NullReturn],
        "空查询早退〔TAKER-G3〕"
    );
    // 查询命中 → push 1 建层 → 尾跳（param 尾传·cd50 本体不读〔R594〕）。
    assert_eq!(
        release_primitive(Some(0x6fbba11c)),
        vec![
            ReleaseStep::Query,
            ReleaseStep::Build,
            ReleaseStep::TailJump
        ],
        "命中建层尾跳〔TAKER-G3〕"
    );

    // join：三处单源同址（hostface/evtchain/taker_prot）。
    assert_eq!(
        hf_targets::PASS_VALUE_HELPER,
        RELEASE_PRIMITIVE,
        "hostface join〔TAKER-G3〕"
    );
    assert_eq!(
        evt_xrefs::RENDER_INVALIDATE,
        RELEASE_PRIMITIVE,
        "evtchain join〔TAKER-G3〕"
    );
    // caller E8 恰 4（evtchain CD50_REF_SITES 单源；站 0＝slot33 释放臂）。
    assert_eq!(
        evt_xrefs::CD50_REF_SITES,
        [0x6f09_b809, 0x6f09_b83b, 0x6f09_b865, 0x6f0c_1904],
        "恰 4 站〔TAKER-G3〕"
    );
    assert_eq!(
        evt_xrefs::CD50_REF_SITES[0],
        SLOT33_RELEASE_SITE,
        "站 0＝slot33 释放臂〔TAKER-G3〕"
    );
    assert!(
        evt_xrefs::CD50_REF_SITES[1] >= GLUEMGR_SLOT34_BUBBLE
            && evt_xrefs::CD50_REF_SITES[1] < GLUEMGR_SLOT35_BUBBLE,
        "站 1∈GLUEMGR 槽34 上冒体（0x6f09b83b——基类默认件经上冒体调 cd50）〔TAKER-G3〕"
    );
    assert!(
        evt_xrefs::CD50_REF_SITES[2] >= GLUEMGR_SLOT35_BUBBLE
            && evt_xrefs::CD50_REF_SITES[2] < 0x6f09_b8b0,
        "站 2∈GLUEMGR 槽35 上冒体（0x6f09b865；上界＝slot31 体首 PIN R594）〔TAKER-G3〕"
    );
}

// ===== G4 slot34/35 基类默认双件协议序（PIN BASE34/BASE35 SEQ） =====

#[test]
fn g4_base_notify_pair_protocol() {
    // 体界（PIN EXT）与常量。
    assert_eq!(
        PIN_BASE34_EXT,
        (SLOT34_ACTIVATE_BASE, 0x6f0b_eb03),
        "激活件体界〔TAKER-G4〕"
    );
    assert_eq!(
        PIN_BASE35_EXT,
        (SLOT35_DEACTIVATE_BASE, 0x6f0b_eb53),
        "停用件体界〔TAKER-G4〕"
    );
    assert_eq!(EVENT_KEY, 0x4009_0066, "事件键〔TAKER-G4〕");
    assert_eq!(
        EVENT_RECORD, 0x6fb6_64ec,
        "记录基（push 操作数）〔TAKER-G4〕"
    );
    assert_eq!(
        EVENT_RECORD_KEY, 0x6fb6_64f4,
        "记录键域（基+8）〔TAKER-G4〕"
    );
    assert_eq!(
        EVENT_RECORD_PAYLOAD, 0x6fb6_64fc,
        "记录载荷域（基+0x10）〔TAKER-G4〕"
    );
    assert_eq!(FIRE_VT_OFF, 0x10, "fire 入口 vt+0x10＝slot4〔TAKER-G4〕");
    assert_eq!(OBSERVER_QUERY, 0x6f05_66d0, "观察者查询体〔TAKER-G4〕");
    assert_eq!(STATE_BIT_SET, 0x6f0b_e2d0, "位 0x10 置助手〔TAKER-G4〕");
    assert_eq!(STATE_BIT_CLEAR, 0x6f0b_f2f0, "位 0x10 清助手〔TAKER-G4〕");
    assert_eq!(STATE_BIT, 0x10, "状态位〔TAKER-G4〕");
    assert_eq!(
        GLUEMGR_SLOT34_BUBBLE,
        hf_targets::SLOT34_BUBBLE,
        "GLUEMGR 槽34 上冒体 join〔TAKER-G4〕"
    );
    assert_eq!(
        GLUEMGR_SLOT35_BUBBLE,
        hf_targets::SLOT35_BUBBLE,
        "GLUEMGR 槽35 上冒体 join〔TAKER-G4〕"
    );

    // 激活件命中：bubble→set→query→fire(payload 1)（PIN BASE34 SEQ 全序）。
    assert_eq!(
        base_notify_steps(true, true),
        vec![
            BaseNotifyStep::GluemgrBubble { body: 0x6f09_b830 },
            BaseNotifyStep::StateBit { set: true },
            BaseNotifyStep::ObserverQuery { hit: true },
            BaseNotifyStep::EventFire { payload: 1 },
        ],
        "激活件全序〔TAKER-G4〕"
    );
    // 查询未命中：无 fire（PIN je 0x6f0beb01 臂）。
    assert_eq!(
        base_notify_steps(true, false).last().copied(),
        Some(BaseNotifyStep::ObserverQuery { hit: false }),
        "未命中无 fire〔TAKER-G4〕"
    );
    // 停用件：bubble 0x6f09b860／clear／payload 0（PIN BASE35 SEQ 极性对）。
    assert_eq!(
        base_notify_steps(false, true),
        vec![
            BaseNotifyStep::GluemgrBubble { body: 0x6f09_b860 },
            BaseNotifyStep::StateBit { set: false },
            BaseNotifyStep::ObserverQuery { hit: true },
            BaseNotifyStep::EventFire { payload: 0 },
        ],
        "停用件全序〔TAKER-G4〕"
    );
}

// ===== G5 41 vt 名单与行归属解析（PIN BASE35_VT_NAMES＋WF34/WF35_VTS） =====

#[test]
fn g5_family_names_and_row_resolution() {
    assert_eq!(FAMILY_VT_NAMES.len(), 41, "族 41 vt〔TAKER-G5〕");
    assert_eq!(
        FAMILY_VT_NAMES, PIN_FAMILY_VT_NAMES,
        "名单零改动转录对拍〔TAKER-G5〕"
    );
    assert!(
        !FAMILY_VT_NAMES.contains(&WF_VT_RTTI),
        "wf 不在基类承载名单〔TAKER-G5〕"
    );
    // 族总 42 vt 身份定谳（41 基类承载＋1 唯一覆写）。
    let mut all = FAMILY_VT_NAMES.to_vec();
    all.push(WF_VT_RTTI);
    assert_eq!(all.len(), 42, "族总 42 vt〔TAKER-G5〕");

    assert!(is_family(".?AVCControl@@"), "基类本体〔TAKER-G5〕");
    assert!(is_family(".?AVCTextFrame@@"), "文本帧成员〔TAKER-G5〕");
    assert!(!is_family(WF_VT_RTTI), "覆写体非基类承载〔TAKER-G5〕");
    assert_eq!(WF_VT, 0x6f98_dcd0, "wf vt〔TAKER-G5〕");

    // slot34 行（+0x88 激活）：41 族→基类默认 payload 1；wf→唯一覆写。
    assert_eq!(
        slot34_row_of(".?AVCControl@@"),
        NotifyRow::BaseDefault {
            body: 0x6f0b_eac0,
            payload: 1,
        },
        "族内 slot34 行〔TAKER-G5〕"
    );
    assert_eq!(
        slot34_row_of(WF_VT_RTTI),
        NotifyRow::WorldFrameOverride { body: 0x6f36_79a0 },
        "wf slot34 行唯一覆写（全镜像恰 1）〔TAKER-G5〕"
    );
    // slot35 行（+0x8c 停用）：payload 0／wf 覆写。
    assert_eq!(
        slot35_row_of(".?AVCListBox@@"),
        NotifyRow::BaseDefault {
            body: 0x6f0b_eb10,
            payload: 0,
        },
        "族内 slot35 行〔TAKER-G5〕"
    );
    assert_eq!(
        slot35_row_of(WF_VT_RTTI),
        NotifyRow::WorldFrameOverride { body: 0x6f36_7a90 },
        "wf slot35 行唯一覆写〔TAKER-G5〕"
    );
    assert_eq!(SLOT34_ROW_VT_OFF, 0x88, "行偏移 join〔TAKER-G5〕");
    assert_eq!(SLOT35_ROW_VT_OFF, 0x8c, "行偏移 join〔TAKER-G5〕");

    // slot31/32 覆写三类（R594 join）；slot33 全族无覆写＝无表可判。
    assert_eq!(
        SLOT31_32_OVERRIDE_NAMES,
        [
            ".?AVCTextFrame@@",
            ".?AVCListBoxItem@@",
            ".?AVCTimerTextFrame@@",
        ],
        "三类名单〔TAKER-G5〕"
    );
    assert!(
        is_slot31_32_override(".?AVCTextFrame@@"),
        "覆写成员〔TAKER-G5〕"
    );
    assert!(
        !is_slot31_32_override(".?AVCControl@@"),
        "基类非覆写〔TAKER-G5〕"
    );
}

// ===== G6 wf 激活覆写体分支矩阵（PIN WF34 SEQ 逐句） =====

#[test]
fn g6_wf_activate_branch_matrix() {
    assert_eq!(
        PIN_WF34_EXT,
        (WF_ACTIVATE_BODY, 0x6f36_7a83),
        "wf 激活体界〔TAKER-G6〕"
    );
    assert_eq!(GAMEUI_GETTER, 0x6f34_f3a0, "getter〔TAKER-G6〕");
    assert_eq!(GAMEUI_F1AC_GATE, 0x1ac, "[gameui+0x1ac] 门〔TAKER-G6〕");
    assert_eq!(TREF_QUERY, 0x6f35_0bb0, "TRef 查询体〔TAKER-G6〕");
    assert_eq!(WF_F250, 0x250, "[wf+0x250] 门〔TAKER-G6〕");
    assert_eq!(WF_F2F8, 0x2f8, "[wf+0x2f8] 门〔TAKER-G6〕");
    assert_eq!(WF_F300, 0x300, "[wf+0x300] 门〔TAKER-G6〕");
    assert_eq!(WF_F2FC, 0x2fc, "[wf+0x2fc] 旗〔TAKER-G6〕");
    assert_eq!(
        WF_F1C4, 0x1c4,
        "[wf+0x1c4]（== world_pick 静默清旧门同域）〔TAKER-G6〕"
    );
    assert_eq!(WF_F248, 0x248, "[wf+0x248]（停用臂清）〔TAKER-G6〕");
    assert_eq!(
        CalleeChecks::select_arm(),
        0x6f3c_3370,
        "选圈臂 callee〔TAKER-G6〕"
    );

    // 门族谓词（两件同谓词）：[2f8]≠0 ∨ [300]≠-1＝开。
    assert!(wf_gate_open(1, -1), "f2f8≠0 开〔TAKER-G6〕");
    assert!(wf_gate_open(0, 0), "f300≠-1 开〔TAKER-G6〕");
    assert!(!wf_gate_open(0, -1), "双闭＝关〔TAKER-G6〕");

    // a) getter=0 → 早退支＝仅 bubble（PIN 0x6f367a77..a82）。
    let (steps, flag) = wf_activate(&WfActivateInput {
        gameui: None,
        wf_f250: 0,
        wf_f2f8: 1,
        wf_f300: 0,
    });
    assert_eq!(
        steps,
        vec![WfActivateStep::GetterCall, WfActivateStep::EarlyBubbleExit],
        "早退支〔TAKER-G6〕"
    );
    assert_eq!(flag, None, "早退无旗写〔TAKER-G6〕");

    // b) f1ac==0 → 同早退支。
    let (steps, flag) = wf_activate(&WfActivateInput {
        gameui: Some(WfGameUiView {
            f1ac: 0,
            q220: Some(1),
            q210: Some(1),
        }),
        wf_f250: 0,
        wf_f2f8: 1,
        wf_f300: 0,
    });
    assert_eq!(
        steps,
        vec![WfActivateStep::GetterCall, WfActivateStep::EarlyBubbleExit],
        "f1ac 门闭早退〔TAKER-G6〕"
    );
    assert_eq!(flag, None, "f1ac 门闭无旗写〔TAKER-G6〕");

    // c) q220 命中臂：3c3370(1)→[wf+0x250] 门（PIN 0x6f3679f4..a0f）→
    // 恒走渲染藏链；**旗不写**（旗站 0x6f367a3b 只在臂二可达）。
    let (steps, flag) = wf_activate(&WfActivateInput {
        gameui: Some(WfGameUiView {
            f1ac: 1,
            q220: Some(0x6000_0000),
            q210: None,
        }),
        wf_f250: 0,
        wf_f2f8: 0,
        wf_f300: -1,
    });
    assert_eq!(
        steps,
        vec![
            WfActivateStep::GetterCall,
            WfActivateStep::SelectArmHot {
                f250_gate_passed: false
            },
            WfActivateStep::RenderSlot52Hide,
            WfActivateStep::Tail,
        ],
        "q220 臂（250 门闭）〔TAKER-G6〕"
    );
    assert_eq!(flag, None, "q220 臂不写旗（PIN 旗站在臂二）〔TAKER-G6〕");

    let (steps, _flag) = wf_activate(&WfActivateInput {
        gameui: Some(WfGameUiView {
            f1ac: 1,
            q220: Some(0x6000_0000),
            q210: None,
        }),
        wf_f250: 5,
        wf_f2f8: 0,
        wf_f300: -1,
    });
    assert_eq!(
        steps,
        vec![
            WfActivateStep::GetterCall,
            WfActivateStep::SelectArmHot {
                f250_gate_passed: true
            },
            WfActivateStep::RenderSlot52Hide,
            WfActivateStep::Tail,
        ],
        "q220 臂（250 门开→3c36b0(0)）〔TAKER-G6〕"
    );

    // d) q220 空∧q210 命中∧门开：368d60→旗写 1→渲染藏链（PIN
    // 0x6f367a15..a45）。
    let (steps, flag) = wf_activate(&WfActivateInput {
        gameui: Some(WfGameUiView {
            f1ac: 1,
            q220: None,
            q210: Some(0x6000_0001),
        }),
        wf_f250: 0,
        wf_f2f8: 1,
        wf_f300: -1,
    });
    assert_eq!(
        steps,
        vec![
            WfActivateStep::GetterCall,
            WfActivateStep::SelectArmCold { gate_open: true },
            WfActivateStep::RenderSlot52Hide,
            WfActivateStep::Tail,
        ],
        "q210 臂门开〔TAKER-G6〕"
    );
    assert_eq!(flag, Some(1), "[wf+0x2fc]=1（PIN 0x6f367a3b）〔TAKER-G6〕");

    // e) 门闭：跳尾（PIN 0x6f367a39 je 0x6f367a58）——无旗无藏链。
    let (steps, flag) = wf_activate(&WfActivateInput {
        gameui: Some(WfGameUiView {
            f1ac: 1,
            q220: None,
            q210: Some(0x6000_0001),
        }),
        wf_f250: 0,
        wf_f2f8: 0,
        wf_f300: -1,
    });
    assert_eq!(
        steps,
        vec![
            WfActivateStep::GetterCall,
            WfActivateStep::SelectArmCold { gate_open: false },
            WfActivateStep::Tail,
        ],
        "q210 臂门闭跳尾〔TAKER-G6〕"
    );
    assert_eq!(flag, None, "门闭无旗写〔TAKER-G6〕");

    // f) 两查询全空：直落尾（PIN 0x6f367a13 je 0x6f367a58）。
    let (steps, flag) = wf_activate(&WfActivateInput {
        gameui: Some(WfGameUiView {
            f1ac: 1,
            q220: None,
            q210: None,
        }),
        wf_f250: 1,
        wf_f2f8: 1,
        wf_f300: 0,
    });
    assert_eq!(
        steps,
        vec![WfActivateStep::GetterCall, WfActivateStep::Tail],
        "双空直落尾〔TAKER-G6〕"
    );
    assert_eq!(flag, None, "双空无旗写〔TAKER-G6〕");
}

// ===== G7 wf 停用覆写体分支矩阵（PIN WF35 SEQ 逐句） =====

#[test]
fn g7_wf_deactivate_branch_matrix() {
    assert_eq!(
        PIN_WF35_EXT,
        (WF_DEACTIVATE_BODY, 0x6f36_7b31),
        "wf 停用体界〔TAKER-G7〕"
    );
    assert_eq!(
        CalleeChecks::deact_mark(),
        0x6f36_d1a0,
        "停用标记 callee〔TAKER-G7〕"
    );
    assert_eq!(
        CalleeChecks::tail_97c0(),
        0x6f36_97c0,
        "激活尾 callee〔TAKER-G7〕"
    );
    assert_eq!(
        CalleeChecks::tail_9810(),
        0x6f36_9810,
        "停用尾 callee（0,0,0）〔TAKER-G7〕"
    );
    assert_eq!(
        CalleeChecks::hide_walk(),
        0x6f36_8d60,
        "臂二 walk callee〔TAKER-G7〕"
    );
    assert_eq!(
        CalleeChecks::select_clear(),
        0x6f3c_36b0,
        "选圈清 callee〔TAKER-G7〕"
    );
    assert_eq!(
        evt_targets::SLOT52_HIDE_VT,
        0xd0,
        "slot52 藏 vt 偏移 join〔TAKER-G7〕"
    );
    assert_eq!(
        evt_targets::SLOT53_SHOW_VT,
        0xd4,
        "slot53 显 vt 偏移 join〔TAKER-G7〕"
    );

    // a) getter=0 → 早退支＝**直接 ret（无 bubble——与激活早退不对称·
    // PIN 0x6f367b2e..b30）**。
    let (steps, flag) = wf_deactivate(&WfDeactivateInput {
        gameui: None,
        wf_f2f8: 1,
        wf_f300: 0,
    });
    assert_eq!(
        steps,
        vec![WfDeactivateStep::GetterCall, WfDeactivateStep::EarlyReturn],
        "早退支无 bubble〔TAKER-G7〕"
    );
    assert_eq!(flag, None, "早退无旗写〔TAKER-G7〕");

    // b) 全通：显链→旗清→选清→尾（PIN 0x6f367ab0..b29 全序）。
    let (steps, flag) = wf_deactivate(&WfDeactivateInput {
        gameui: Some(war3::game_input::taker_prot::WfDeactivateGameUiView {
            f1ac: 1,
            render_q: Some(0x6fbba11c),
            q220: Some(0x6000_0000),
        }),
        wf_f2f8: 1,
        wf_f300: -1,
    });
    assert_eq!(
        steps,
        vec![
            WfDeactivateStep::GetterCall,
            WfDeactivateStep::RenderSlot53Show,
            WfDeactivateStep::Flag2fcClear,
            WfDeactivateStep::SelectClear,
            WfDeactivateStep::Tail,
        ],
        "全通序〔TAKER-G7〕"
    );
    assert_eq!(flag, Some(0), "[wf+0x2fc]=0（PIN 0x6f367ae0）〔TAKER-G7〕");

    // c) 门闭：无旗步（PIN 0x6f367ade je 0x6f367aea）。
    let (steps, flag) = wf_deactivate(&WfDeactivateInput {
        gameui: Some(war3::game_input::taker_prot::WfDeactivateGameUiView {
            f1ac: 1,
            render_q: Some(0x6fbba11c),
            q220: None,
        }),
        wf_f2f8: 0,
        wf_f300: -1,
    });
    assert_eq!(
        steps,
        vec![
            WfDeactivateStep::GetterCall,
            WfDeactivateStep::RenderSlot53Show,
            WfDeactivateStep::Tail,
        ],
        "门闭无旗步〔TAKER-G7〕"
    );
    assert_eq!(flag, None, "门闭无旗写〔TAKER-G7〕");

    // d) 渲染查询空：无显链步（PIN 0x6f367abb je 0x6f367ace）——旗/选清/尾照走。
    let (steps, _flag) = wf_deactivate(&WfDeactivateInput {
        gameui: Some(war3::game_input::taker_prot::WfDeactivateGameUiView {
            f1ac: 1,
            render_q: None,
            q220: Some(0x6000_0000),
        }),
        wf_f2f8: 1,
        wf_f300: 0,
    });
    assert_eq!(
        steps,
        vec![
            WfDeactivateStep::GetterCall,
            WfDeactivateStep::Flag2fcClear,
            WfDeactivateStep::SelectClear,
            WfDeactivateStep::Tail,
        ],
        "渲染查询空跳显链〔TAKER-G7〕"
    );
}

// ===== G8 拆除通知槽形＋驱动链沿留锚 =====

#[test]
fn g8_demolition_notifies_and_drive_chain() {
    // PIN 四联：9d88→+0x74 slot29／9d8c→+0x8c slot35／9d90→+0x94 slot37／
    // 9d94→+0xa0 slot40。
    let want = [
        DemolitionNotify {
            global: 0x6fbb_9d88,
            vt_off: 0x74,
            slot: 29,
        },
        DemolitionNotify {
            global: 0x6fbb_9d8c,
            vt_off: 0x8c,
            slot: 35,
        },
        DemolitionNotify {
            global: 0x6fbb_9d90,
            vt_off: 0x94,
            slot: 37,
        },
        DemolitionNotify {
            global: 0x6fbb_9d94,
            vt_off: 0xa0,
            slot: 40,
        },
    ];
    assert_eq!(DEMOLITION_NOTIFIES, want, "拆除通知四联〔TAKER-G8〕");
    for row in DEMOLITION_NOTIFIES.iter() {
        assert_eq!(
            row.slot,
            row.vt_off as usize / 4,
            "槽号＝vt_off/4〔TAKER-G8〕"
        );
    }

    // 驱动链沿留锚（只钉不接线——任务书边界）。
    assert_eq!(DRIVE_BODY, 0x6f09_be30, "驱动体锚〔TAKER-G8〕");
    assert_eq!(DRIVE_POINT_TEST, 0x6f09_96e0, "slot10 点测试锚〔TAKER-G8〕");
    assert_eq!(
        SETTER_CALLER_SITE, 0x6f09_bf4e,
        "setter 唯一 E8 caller 站〔TAKER-G8〕"
    );
    assert_eq!(TAKER_GLOBAL, 0x6fbb_9d8c, "接管者全局〔TAKER-G8〕");
    assert_eq!(
        hf_targets::BROADCAST_TAKEOVER_GLOBAL,
        TAKER_GLOBAL as usize,
        "全局 join hostface〔TAKER-G8〕"
    );
    // 站级 sanity：setter 写站∈setter 体界；释放臂站∈slot33 体界。
    assert!(
        SETTER_SITE > PIN_SETTER_EXT.0 && SETTER_SITE < PIN_SETTER_EXT.1,
        "写站在体内〔TAKER-G8〕"
    );
    assert!(
        SLOT33_RELEASE_SITE > PIN_SLOT33_EXT.0 && SLOT33_RELEASE_SITE < PIN_SLOT33_EXT.1,
        "释放臂站在体内〔TAKER-G8〕"
    );
}

/// wf 体 callee 锚（PIN WF34/WF35 SEQ 站值·own-body＝R592 沿留⑤承原样）。
struct CalleeChecks;

impl CalleeChecks {
    fn select_arm() -> u32 {
        CALLEE_SELECT_ARM
    }
    fn select_clear() -> u32 {
        CALLEE_SELECT_CLEAR
    }
    fn hide_walk() -> u32 {
        CALLEE_HIDE_WALK
    }
    fn deact_mark() -> u32 {
        CALLEE_DEACT_MARK
    }
    fn tail_97c0() -> u32 {
        CALLEE_TAIL_97C0
    }
    fn tail_9810() -> u32 {
        CALLEE_TAIL_9810
    }
}

// 摘要 G1 逐句面复读（slot34/35 与 caller 恰 4 行 token·防断词单行内）。
#[test]
fn g9_summary_setter_and_cd50_lines() {
    let text = summary_text();
    let setter = text
        .lines()
        .find(|l| l.contains("setter FUN_6f09cf40 own-body"))
        .expect("摘要含 setter 行");
    assert!(
        setter.contains("call [旧vt+0x8c]") && setter.contains("[新vt+0x88]"),
        "setter 行通知对 token〔TAKER-G9〕"
    );
    let cd50 = text
        .lines()
        .find(|l| l.contains("FUN_6f09cd50 [0x6f09cd50,0x6f09cd71)"))
        .expect("摘要含 cd50 行");
    assert!(
        cd50.contains("0x6f0ca010")
            && cd50.contains("0x6f0ca020(1)")
            && cd50.contains("0x6f0c9830"),
        "cd50 行链三 token〔TAKER-G9〕"
    );
    let rel = format!("{:?}", RELEASE_STEP_SMOKE);
    assert!(rel.contains("Query"), "释放步冒烟（{}）〔TAKER-G9〕", rel);
}

/// 释放步冒烟钉（编译期常量防死码裁剪·值面在 G3 对拍）。
const RELEASE_STEP_SMOKE: [ReleaseStep; 2] = [ReleaseStep::Query, ReleaseStep::TailJump];

// ===== R594 PIN 同源钉值（probe_battle_abilact2_ev.py 机械转录·续棒） =====

/// PIN CD13/C9830/CA010/A3A10 体界＋A3A10 条数。
const PIN_CD13_EXT: (u32, u32) = (0x6f09_cd13, 0x6f09_cd4c);
const PIN_C9830_EXT: (u32, u32) = (0x6f0c_9830, 0x6f0c_9843);
const PIN_CA010_EXT: (u32, u32) = (0x6f0c_a010, 0x6f0c_a016);
const PIN_A3A10_EXT: (u32, u32) = (0x6f0a_3a10, 0x6f0a_3b35);
const PIN_A3A10_N: usize = 97;

// ===== G10 slot33 arg0 源＝+0x2c 状态重装体（PIN CD13_EXT/SEQ·R594 续棒） =====

#[test]
fn g10_state_reload_cd13() {
    assert_eq!(
        PIN_CD13_EXT,
        (RELOAD_BODY, 0x6f09_cd4c),
        "cd13 体界〔TAKER-G10〕"
    );
    assert_eq!(RELOAD_STATE_FIELD, 0x2c, "状态槽 +0x2c〔TAKER-G10〕");
    assert_eq!(
        SLOT33_GUARD_FIELD, RELOAD_STATE_FIELD,
        "guard 同域 join〔TAKER-G10〕"
    );
    assert_eq!(RELOAD_CLEAR, 0x6f04_f1a0, "旧值清原语〔TAKER-G10〕");
    assert_eq!(RELOAD_LOAD, 0x6f04_f200, "新值装载原语〔TAKER-G10〕");
    assert_eq!(
        RELOAD_BROADCAST_VT_OFF, 0x84,
        "尾段 slot33 vt+0x84〔TAKER-G10〕"
    );
    assert_eq!(
        SLOT33_CHILD_VT_OFF, RELOAD_BROADCAST_VT_OFF,
        "下行 vt 偏移同域〔TAKER-G10〕"
    );
    assert_eq!(
        RELOAD_BROADCAST_CALL_SITE, 0x6f09_cd40,
        "下行虚调站〔TAKER-G10〕"
    );

    // 全支：旧≠0→清（含零写站）；arg0≠0→装载；尾广播（CD13_SEQ 分岔结构）。
    let (steps, state) = state_reload(&StateReloadInput {
        old_state: 7,
        arg0: 0x6000_0001,
        load_return: 0x6000_0002,
    });
    assert_eq!(
        steps,
        vec![
            StateReloadStep::OldValueClear,
            StateReloadStep::NewValueLoad,
            StateReloadStep::Broadcast
        ],
        "全支序〔TAKER-G10〕"
    );
    assert_eq!(state, 0x6000_0002, "终态＝装载返回值〔TAKER-G10〕");

    // 旧=0：无清步（PIN je 0x6f09cd2a 臂）。
    let (steps, state) = state_reload(&StateReloadInput {
        old_state: 0,
        arg0: 5,
        load_return: 6,
    });
    assert_eq!(
        steps,
        vec![StateReloadStep::NewValueLoad, StateReloadStep::Broadcast],
        "无清支〔TAKER-G10〕"
    );
    assert_eq!(state, 6, "装载写回〔TAKER-G10〕");

    // arg0=0：无装载（PIN je 0x6f09cd3b 臂）；旧≠0 时清支零写终态。
    let (steps, state) = state_reload(&StateReloadInput {
        old_state: 9,
        arg0: 0,
        load_return: 0,
    });
    assert_eq!(
        steps,
        vec![StateReloadStep::OldValueClear, StateReloadStep::Broadcast],
        "arg0=0 无装载〔TAKER-G10〕"
    );
    assert_eq!(state, 0, "清支零写终态〔TAKER-G10〕");

    // 双零：直落广播，状态不变。
    let (steps, state) = state_reload(&StateReloadInput {
        old_state: 0,
        arg0: 0,
        load_return: 0,
    });
    assert_eq!(
        steps,
        vec![StateReloadStep::Broadcast],
        "双零直广播〔TAKER-G10〕"
    );
    assert_eq!(state, 0, "双零终态〔TAKER-G10〕");
}

// ===== G11 释放链终端＋slot33 调用方谱（PIN C9830/CA010/A3A10·R594 续棒） =====

#[test]
fn g11_release_terminal_and_caller_spectrum() {
    assert_eq!(
        PIN_C9830_EXT,
        (RELEASE_TERMINAL, 0x6f0c_9843),
        "c9830 体界〔TAKER-G11〕"
    );
    assert_eq!(
        RELEASE_TAILJUMP, RELEASE_TERMINAL,
        "cd50 尾跳目标＝终端体〔TAKER-G11〕"
    );
    assert_eq!(
        PIN_CA010_EXT,
        (RELEASE_QUERY, 0x6f0c_a016),
        "getter 体界〔TAKER-G11〕"
    );
    assert_eq!(
        RELEASE_QUERY_EXT.1 - RELEASE_QUERY_EXT.0,
        6,
        "getter 6B/2〔TAKER-G11〕"
    );
    assert_eq!(
        RENDER_STATE_GLOBAL, 0x6fbb_a11c,
        "渲染状态机全局槽〔TAKER-G11〕"
    );
    assert_eq!(
        PIN_A3A10_EXT,
        (RENDER_TERMINAL, 0x6f0a_3b35),
        "a3a10 体界〔TAKER-G11〕"
    );
    assert_eq!(
        PIN_A3A10_EXT.1 - PIN_A3A10_EXT.0,
        293,
        "a3a10 293B〔TAKER-G11〕"
    );
    assert_eq!(PIN_A3A10_N, 97, "a3a10 97 条〔TAKER-G11〕");
    assert_eq!(TERMINAL_ARG1, 0, "信封 arg1=0〔TAKER-G11〕");
    assert_eq!(TERMINAL_ARG2, -1, "信封 arg2=-1〔TAKER-G11〕");
    assert_eq!(
        release_terminal_steps(),
        vec![
            ReleaseTerminalStep::RenderTerminalCall,
            ReleaseTerminalStep::Return
        ],
        "终端步序〔TAKER-G11〕"
    );

    // 调用方谱（R594 普查）：raw 76＝真 66＋伪 10；CFrame 系恰 2 站。
    assert_eq!(SLOT33_RAW84_HITS, 76, "raw [reg+0x84] 命中〔TAKER-G11〕");
    assert_eq!(SLOT33_REAL_SITES, 66, "真站〔TAKER-G11〕");
    assert_eq!(SLOT33_PSEUDO_SITES, 10, "伪站〔TAKER-G11〕");
    assert_eq!(
        SLOT33_RAW84_HITS,
        SLOT33_REAL_SITES + SLOT33_PSEUDO_SITES,
        "76＝66＋10 恒等〔TAKER-G11〕"
    );
    assert_eq!(SLOT33_CFRAME_SITES.len(), 2, "CFrame 系恰 2〔TAKER-G11〕");
    assert_eq!(
        SLOT33_CFRAME_SITES[0], SLOT33_RECURSE_SITE,
        "谱[0]＝slot33 自递归站 join〔TAKER-G11〕"
    );
    assert_eq!(
        SLOT33_CFRAME_SITES[1], RELOAD_BROADCAST_CALL_SITE,
        "谱[1]＝cd13 下行站 join〔TAKER-G11〕"
    );
    assert!(
        SLOT33_CFRAME_SITES[0] > PIN_SLOT33_EXT.0 && SLOT33_CFRAME_SITES[0] < PIN_SLOT33_EXT.1,
        "谱[0]∈slot33 体〔TAKER-G11〕"
    );
    assert!(
        SLOT33_CFRAME_SITES[1] > PIN_CD13_EXT.0 && SLOT33_CFRAME_SITES[1] < PIN_CD13_EXT.1,
        "谱[1]∈cd13 体〔TAKER-G11〕"
    );
}
