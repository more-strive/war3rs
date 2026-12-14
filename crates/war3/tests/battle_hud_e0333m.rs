//! 对局 HUD 屏上呈现面套件（E-0333 增补（HUD-EV11）＋E-0335/E-0209/E-0264
//! 增补消费；HUD-PRESENT-W 纯消费写码窗 R340，2026-12-14；零 REA job）。
//!
//! 权威面＝四详情档增补节；验收向量＝`evidence/summaries/e0333m-hud-present-ev.txt`
//! （LF 归一 sha256 `d9481969f919ef5c53be8a81aaf253f78f91a12263f868601553499c6e35efc5`，
//! 探针 60/60 双跑同哈希；模型来源＝probe＋REA ev59-a/b/c/d raw 伪码）。
//! **钉值机械引用探针摘要／raw read_bytes，期望值绝不取自本实现输出**；
//! 消费窗零 REA job。覆盖：T1 摘要身份／面 B 绑定链 T2–T5／面 C 双表＋
//! 切换器＋路由 T6–T10／面 A Update 站 T11–T14／面 D 常量与池归属 T15–T16。

#![allow(dead_code)]

mod common;

use std::path::Path;

use war3::game_hud::cmdbar_bind::{
    BindOutcome, BindRec, CmdButtonBinding, BIND_BODY_VA, BIND_SLOT_OFF, CLEAR_FRAME_VA,
    CMD_BUTTON_COL, CMD_BUTTON_DATA_TD, CMD_BUTTON_VT, FINDBUTTON_VA, LGA_TAG, RECORD_PTR_OFF,
    UNBIND_VT12_VA, VALUE_GETTER_VT_OFF, VT12_THUNK_VA, VT_COL_PLUS,
};
use war3::game_hud::minimap::update_chain::{
    minimap_update, rebuild_trigger, PingLifeSlot, DT_CLAMP_MAX, REBUILD_VA, UPDATE_VA,
    VT_WRITE_SITES,
};
use war3::game_hud::statusbar::{
    ctor_write_sequence as sb_ctor_seq, MAX_VALUE_BITS, MIN_VALUE_BITS, POOL_CALLERS,
    POOL_ELEM_SIZE, POOL_FACTORY_VA, POOL_GROW_VA, POOL_OWNERSHIP_NOTE, STATUSBAR_COL,
    STATUSBAR_VT,
};
use war3::game_hud::upper_buttonbar::{
    ctor_write_sequence as ub_ctor_seq, route_slot_disp, route_upper_button, show_frame,
    FrameQueries, ShowFrameOp, UpperRoute, CTOR_VA, MAIN_VT, MAIN_VT_ADDR, ROUTER_VA,
    SHOW_FRAME_VA, SUB_VT, SUB_VT_ADDR, TIMER_ARM_OFF,
};

// ─────────────────────────
// 证据件（模板=battle_hud_e0333k；钉不静默）
// ─────────────────────────

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/e0333m-hud-present-ev.txt";
/// 摘要 LF 归一 sha256（登记值＝e0333 增补 HUD-EV11 取证件节）。
const SUMMARY_SHA: &str = "d9481969f919ef5c53be8a81aaf253f78f91a12263f868601553499c6e35efc5";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&common::sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e),
    }
}

fn summary() -> String {
    String::from_utf8_lossy(&read(SUMMARY)).replace("\r\n", "\n")
}

// ─────────────────────────
// T1 摘要身份＋探针计数
// ─────────────────────────

#[test]
fn t01_summary_identity_and_counts() {
    let raw = read(SUMMARY);
    assert_eq!(
        sha256_lf(&raw),
        SUMMARY_SHA,
        "T01 摘要 LF 归一 sha256（登记钉）"
    );
    let s = summary();
    assert!(
        s.contains("合计 60 断言：60 PASS / 0 FAIL"),
        "T01a 探针计数行（60/60 双跑同哈希）"
    );
    assert!(s.contains("[PASS] 0 Game.dll sha256"), "T01b 目标哈希行");
    for face in [
        "A1 CMinimap vt",
        "B1 CCommandButton vt",
        "C1 UpperButtonBar",
        "D1 CSimpleStatusBar ctor",
    ] {
        assert!(s.contains(face), "T01c 面节缺失：{}", face);
    }
}

// ─────────────────────────
// T2–T5 面 B 绑定链（期望表＝REA ev59-b read_bytes 机械解码）
// ─────────────────────────

#[test]
fn t02_cmdbutton_vt_full_table() {
    let expected: [u32; 30] = [
        0x6fa88294, 0x6f332030, 0x6f0bd240, 0x6f38a240, 0x6f0bd920, 0x6f0bce10, 0x6f0b9fa0,
        0x6f0bce40, 0x6f0bcdf0, 0x6f0b9740, 0x6f0b9650, 0x6f0ba1a0, 0x6f0b9b40, 0x6f3a2c90,
        0x6f0b9b80, 0x6f0b9b50, 0x6f0b9950, 0x6f0b9a60, 0x6f0b9ae0, 0x6f0b9af0, 0x6f0b9b00,
        0x6f0bb6c0, 0x6f0bb760, 0x6f0b9b30, 0x6f3a2270, 0x6f3a2900, 0x6f0b96b0, 0x6f0ba100,
        0x6f0bb560, 0x6f3afb40,
    ];
    assert_eq!(
        VT_COL_PLUS, expected,
        "T02 vt 30 dword 全表逐值（raw 期望表）"
    );
    assert_eq!(VT_COL_PLUS[0], CMD_BUTTON_COL, "T02a 首项=COL 0x6fa88294");
    assert_eq!(
        VT_COL_PLUS[13], VT12_THUNK_VA,
        "T02b vt[12]=thunk 0x6f3a2c90"
    );
    assert_eq!(VT_COL_PLUS[24], 0x6f3a_2270, "T02c vt[23]=tooltip 路");
    assert_eq!(
        VT_COL_PLUS[29], 0x6f3a_fb40,
        "T02d vt[28]=tooltip getter 族"
    );
    assert_eq!(CMD_BUTTON_VT, 0x6f98f6a8);
    assert_eq!(
        CMD_BUTTON_DATA_TD, 0x6fb8e530,
        "T02e CCommandButtonData TD（互证）"
    );
    assert_eq!(BIND_SLOT_OFF, 0x6d4);
    assert_eq!(RECORD_PTR_OFF, 0x190);
    assert_eq!(VALUE_GETTER_VT_OFF, 0x2dc);
    assert_eq!(BIND_BODY_VA, 0x6f3afe40);
    assert_eq!(UNBIND_VT12_VA, 0x6f3925a0);
    assert_eq!(CLEAR_FRAME_VA, 0x6f39a4c0);
    assert_eq!(FINDBUTTON_VA, 0x6f398950);
}

#[test]
fn t03_bind_prefers_shorter_cooldown() {
    // 呈现选择判据（FUN_6f3afe40 vt+0x2dc 比较；R344 asm 机械对拍极性勘正
    // 0x6f3afec1..0x6f3afedc＝`comiss 新,旧; jb→接受`）：**新 < 旧 → 换绑**
    // （vt+0x2dc＝冷却剩余秒，R343 B1 终裁——选最先就绪者）；新 ≥ 旧
    // （含等值）→ 返 0 拒。e0335 增补二散文「新值 ≤ 旧值 → 返 0」极性笔误
    // （消费注记登记，原文不改）。
    let mut b = CmdButtonBinding::default();
    b.bind(Some(BindRec::new(LGA_TAG, 0, 7)), &|r| r.value, true);
    let out = b.bind(Some(BindRec::new(LGA_TAG, 0, 7)), &|r| r.value, true);
    assert_eq!(out, BindOutcome::Rejected, "T03a 新=旧 → 拒（jb 不跳）");
    let out = b.bind(Some(BindRec::new(LGA_TAG, 0, 9)), &|r| r.value, true);
    assert_eq!(out, BindOutcome::Rejected, "T03b 新>旧 → 拒");
    assert_eq!(b.current().map(|r| r.value), Some(7), "T03c 旧绑定不动");
    let out = b.bind(Some(BindRec::new(LGA_TAG, 0, 3)), &|r| r.value, true);
    assert_eq!(
        out,
        BindOutcome::Applied,
        "T03d 新<旧 → 换绑（冷却更短＝最先就绪）"
    );
    assert_eq!(b.current().map(|r| r.value), Some(3));
}

#[test]
fn t04_bind_gates_lga_busy_and_accept_query() {
    let mut b = CmdButtonBinding::default();
    b.bind(Some(BindRec::new(LGA_TAG, 0, 5)), &|r| r.value, true);
    let out = b.bind(Some(BindRec::new(0x1234, 0, 9)), &|r| r.value, true);
    assert_eq!(out, BindOutcome::Rejected, "T04a 标签门（'lga+' 外拒）");
    let out = b.bind(Some(BindRec::new(LGA_TAG, 1, 9)), &|r| r.value, true);
    assert_eq!(out, BindOutcome::Rejected, "T04b 忙门（[+0x20]!=0 拒）");
    // 比较门先行（新 3 < 旧 5 过门）；接受查询 0 → 清槽。
    let out = b.bind(Some(BindRec::new(LGA_TAG, 0, 3)), &|r| r.value, false);
    assert_eq!(out, BindOutcome::Cleared, "T04c 接受查询 0 → 清槽");
    assert!(b.current().is_none(), "T04d 槽空");
    let mut b2 = CmdButtonBinding::default();
    b2.bind(Some(BindRec::new(LGA_TAG, 0, 1)), &|r| r.value, true);
    assert_eq!(
        b2.bind(None, &|_| 0, true),
        BindOutcome::Applied,
        "T04e 解绑形返 1"
    );
    assert!(b2.current().is_none());
}

#[test]
fn t05_refcount_and_clear_frame_ops() {
    // 引用计数形：新 +1；解绑 −1；归零析构（dropped）。
    let mut shared = BindRec::new(LGA_TAG, 0, 9);
    shared.refcount = 2;
    let mut b = CmdButtonBinding::default();
    b.bind(Some(shared), &|r| r.value, true);
    let out = b.bind(Some(BindRec::new(LGA_TAG, 0, 4)), &|r| r.value, true);
    assert_eq!(out, BindOutcome::Applied, "T05 换绑（新 4 < 旧 9）");
    assert_eq!(b.current().unwrap().refcount, 2, "T05a 新引用 +1");
    assert_eq!(
        b.bind(None, &|_| 0, true),
        BindOutcome::Applied,
        "T05b 解绑"
    );
    // 清帧 op 面（FUN_6f39a4c0 71B 逐句）：帧门在 → 三 op；门 0 → 零 op。
    let mut b3 = CmdButtonBinding::default();
    let ops = b3.clear_frame(true, true);
    assert_eq!(
        ops,
        vec!["frame_slot24_clear", "frame_vt_64", "fade_out"],
        "T05c 清帧 op 序"
    );
    assert!(
        b3.clear_frame(false, true).is_empty(),
        "T05d 帧门 0 → 零 op"
    );
}

// ─────────────────────────
// T6–T10 面 C（期望表＝REA ev59-c read_bytes 机械解码）
// ─────────────────────────

#[test]
fn t06_upper_buttonbar_dual_vt_tables() {
    let expected_main: [u32; 33] = [
        0x6f0b99c0, 0x6f0bd240, 0x6f38b700, 0x6f0bd920, 0x6f0bce10, 0x6f0b9fa0, 0x6f0bce40,
        0x6f0bcdf0, 0x6f0b9740, 0x6f398340, 0x6f0ba1a0, 0x6f0b9b40, 0x6f0b9ad0, 0x6f0b9b80,
        0x6f0b9b50, 0x6f0b9950, 0x6f0b9a60, 0x6f0b9ae0, 0x6f0b9af0, 0x6f0b9b00, 0x6f0b9b10,
        0x6f0b9b20, 0x6f0b9b30, 0x6f0b9a70, 0x6f0b9aa0, 0x6f0b96b0, 0x6f0ba100, 0x6fa877e8,
        0x6f031fb0, 0x6f389a80, 0x6f056af0, 0x6f3a0af0, 0x6f0562e0,
    ];
    assert_eq!(MAIN_VT, expected_main, "T06 主表 33 dword 逐值");
    let expected_sub: [u32; 6] = [
        0x6f031fb0, 0x6f389a80, 0x6f056af0, 0x6f3a0af0, 0x6f0562e0, 0x6f056300,
    ];
    assert_eq!(SUB_VT, expected_sub, "T06a 次表六槽逐值（E-0209 定案）");
    assert_eq!(SUB_VT_ADDR, MAIN_VT_ADDR + 0x70, "T06b 次表=主表+0x70");
    assert_eq!(&MAIN_VT[28..33], &SUB_VT[..5], "T06c 主表尾=次表视图");
    assert_eq!(MAIN_VT[3], 0x6f0bd920, "T06d 主表[3]=槽3 共享体（互证）");
    assert_eq!(ROUTER_VA, MAIN_VT[31], "T06e 路由器=主表[31]");
    assert_eq!(CTOR_VA, 0x6f3852f0);
    assert_eq!(SHOW_FRAME_VA, 0x6f356ac0);
    assert_eq!(TIMER_ARM_OFF, 0x164);
}

#[test]
fn t07_ctor_write_sequence_shape() {
    assert_eq!(
        ub_ctor_seq(),
        [
            "base_ctor",
            "mode_base",
            "vt_main_write",
            "vt_sub_write",
            "event_timer_embed",
            "timer_arm_1",
            "trailing_clears",
        ],
        "T07 ctor op 序（E8 三站 0x6f0b8c00/0x6f055c90/0x6f7c0290）"
    );
}

#[test]
fn t08_show_frame_noop_and_outgoing() {
    let q = FrameQueries {
        q18: true,
        q1c: false,
        q20: true,
        q24: true,
        q28: true,
    };
    let ops = show_frame(
        Some(0x10),
        Some(0x10),
        q,
        q,
        true,
        0x40,
        (0x20, 0x30),
        false,
    );
    assert!(ops.is_empty(), "T08a 同帧 no-op（守卫在场无预置守卫）");
    // 退场段：q18(cur)=0 → 原版条件 (q18==0)‖… 真 → 尺度槽（非 0 支）。
    let q0 = FrameQueries { q18: false, ..q };
    let ops = show_frame(Some(0x10), None, q0, q0, true, 0x40, (0x20, 0x30), false);
    assert_eq!(
        ops,
        vec![
            ShowFrameOp::HideHelper(0x40),
            ShowFrameOp::LeaveNotify,
            ShowFrameOp::HideHelper(0x40),
            ShowFrameOp::CommitSlot(None),
        ],
        "T08b 退场段 q18(cur)=0 → 尺度槽两连＋退场通知"
    );
    // 尺度 0 支：q18(cur)=1 ∧ target 侧 q18=0 → HideHelper(0)（原版三元 0 支）。
    let qa = FrameQueries { q18: true, ..q };
    let qt = FrameQueries { q18: false, ..q };
    let ops = show_frame(
        Some(0x10),
        Some(0x50),
        qa,
        qt,
        true,
        0x40,
        (0x20, 0x30),
        false,
    );
    assert_eq!(
        ops[0],
        ShowFrameOp::HideHelper(0),
        "T08c 尺度 0 支（cur 活∧新不活）"
    );
}

#[test]
fn t09_show_frame_enter_mutex_tail() {
    let q = FrameQueries {
        q18: true,
        q1c: true,
        q20: true,
        q24: true,
        q28: true,
    };
    let ops = show_frame(Some(0x10), Some(0x50), q, q, true, 0x40, (0x20, 0x30), true);
    assert_eq!(
        ops,
        vec![
            ShowFrameOp::HideHelper(0x40),
            ShowFrameOp::LeaveNotify,
            ShowFrameOp::LeaveExtra,
            ShowFrameOp::EnterMain,
            ShowFrameOp::MutexClear,
            ShowFrameOp::PostEnter,
            ShowFrameOp::CommitSlot(Some(0x50)),
        ],
        "T09a 进场全序（0x50 不在 {{0x20,0x30}} → 互斥命中）"
    );
    let ops = show_frame(
        Some(0x10),
        Some(0x20),
        q,
        q,
        true,
        0x40,
        (0x20, 0x30),
        false,
    );
    assert!(
        !ops.contains(&ShowFrameOp::MutexClear),
        "T09b 目标在互斥双槽内 → 互斥跳过"
    );
    let qn = FrameQueries { q24: false, ..q };
    let ops = show_frame(None, Some(0x50), qn, qn, true, 0x40, (0x20, 0x30), false);
    assert_eq!(
        ops,
        vec![
            ShowFrameOp::EnterMain,
            ShowFrameOp::MutexClear,
            ShowFrameOp::PostEnter,
            ShowFrameOp::TailGuard,
        ],
        "T09c 尾守卫支不记账（current=None 退场段跳过；0x50 不在互斥双槽 → MutexClear 命中）"
    );
    let ops = show_frame(
        Some(0x10),
        Some(0x10),
        q,
        q,
        false,
        0x40,
        (0x20, 0x30),
        false,
    );
    assert_eq!(
        ops.first(),
        Some(&ShowFrameOp::Preguard),
        "T09d 守卫旗 0 → 预置守卫"
    );
}

#[test]
fn t10_router_case_table() {
    assert_eq!(route_upper_button(0), Some(UpperRoute::ShowQuests));
    assert_eq!(route_upper_button(1), Some(UpperRoute::ShowMenu));
    assert_eq!(route_upper_button(2), Some(UpperRoute::ShowAllies));
    assert_eq!(route_upper_button(3), Some(UpperRoute::ShowChat));
    assert_eq!(route_upper_button(4), Some(UpperRoute::EventC45));
    assert_eq!(route_upper_button(5), Some(UpperRoute::EventC45));
    assert_eq!(route_upper_button(6), Some(UpperRoute::EventC6));
    assert_eq!(route_upper_button(7), None, "T10a 界外 None");
    assert_eq!(route_slot_disp(UpperRoute::ShowQuests), Some(0x228));
    assert_eq!(route_slot_disp(UpperRoute::ShowMenu), Some(0x238));
    assert_eq!(route_slot_disp(UpperRoute::ShowAllies), Some(0x240));
    assert_eq!(route_slot_disp(UpperRoute::ShowChat), Some(0x23c));
    assert_eq!(route_slot_disp(UpperRoute::EventC45), None);
}

// ─────────────────────────
// T11–T14 面 A Update 站
// ─────────────────────────

#[test]
fn t11_update_dt_clamp_upper_only() {
    let empty: Vec<PingLifeSlot> = Vec::new();
    let no = |_: u32, _: f32| false;
    let dur = |_: u32| 0.0f32;
    let out = minimap_update(1.5, 1.0, 0b11, true, 0x55, 0, empty.clone(), &no, &dur);
    assert_eq!(out.clock, DT_CLAMP_MAX, "T11a 上钳 2.0f");
    let out = minimap_update(0.5, 0.25, 0b11, true, 0x55, 0, empty.clone(), &no, &dur);
    assert_eq!(out.clock, 0.75, "T11b 未钳累加");
    let out = minimap_update(-3.0, -1.0, 0b11, true, 0x55, 0, empty, &no, &dur);
    assert_eq!(out.clock, -4.0, "T11c 无下钳（伪码仅上钳支）");
}

#[test]
fn t12_hidden_gate_and_rebuild_trigger() {
    let empty: Vec<PingLifeSlot> = Vec::new();
    let no = |_: u32, _: f32| false;
    let dur = |_: u32| 0.0f32;
    let out = minimap_update(0.0, 0.1, 0b00, false, 0x55, 0, empty.clone(), &no, &dur);
    assert!(out.early_return, "T12a 隐藏门＋基类返 0 → 早退");
    let out = minimap_update(0.0, 0.1, 0b10, false, 0x55, 0, empty.clone(), &no, &dur);
    assert!(!out.early_return, "T12b 门位!=0 → 不早退");
    let out = minimap_update(0.0, 0.1, 0b00, true, 0x55, 0, empty.clone(), &no, &dur);
    assert!(!out.early_return, "T12c 基类活 → 不早退");
    let out = minimap_update(0.0, 0.1, 0b11, true, 0, 0, empty.clone(), &no, &dur);
    assert!(out.rebuild_triggered, "T12d [+0x1cc]==0 → [vt+0xe4]");
    let out = minimap_update(0.0, 0.1, 0b11, true, 0x55, 0, empty, &no, &dur);
    assert!(!out.rebuild_triggered);
    assert!(rebuild_trigger(0) && !rebuild_trigger(1), "T12e 谓词面");
    assert_eq!(UPDATE_VA, 0x6f3a45a0);
    assert_eq!(REBUILD_VA, 0x6f39a680);
    assert_eq!(VT_WRITE_SITES, [0x6f382178, 0x6f387dfb], "T12f vt 写站恰 2");
}

#[test]
fn t13_ping_slot_first_flip_refresh() {
    let slot = PingLifeSlot {
        obj: 0x77,
        timer: -0.5,
        first_flip: 0,
        variant: 0,
        alive: 1,
        ops: Vec::new(),
    };
    let seen: std::cell::RefCell<Vec<u32>> = std::cell::RefCell::new(Vec::new());
    let out = minimap_update(
        0.0,
        1.0,
        0b11,
        true,
        0x55,
        1,
        vec![slot],
        &|obj, dt| {
            let _ = (obj, dt);
            false
        },
        &|v| {
            seen.borrow_mut().push(v);
            4.0
        },
    );
    let s = &out.ping_slots[0];
    assert_eq!(s.first_flip, 1, "T13a 首翻旗置 1");
    assert_eq!(s.timer, 4.0, "T13b 变体时长回填");
    assert_eq!(seen.into_inner(), vec![1], "T13c 变体域 0 → 取 1");
    assert!(s.ops.contains(&"duration_refresh"));
}

#[test]
fn t14_ping_slot_release_and_dirty() {
    let slot = PingLifeSlot {
        obj: 0x77,
        timer: -0.5,
        first_flip: 1,
        variant: 2,
        alive: 1,
        ops: Vec::new(),
    };
    let out = minimap_update(
        0.0,
        1.0,
        0b11,
        true,
        0x55,
        1,
        vec![slot],
        &|_, _| true,
        &|_| 0.0,
    );
    let s = &out.ping_slots[0];
    assert_eq!(s.alive, 0, "T14a 清活");
    assert_eq!(s.variant, 0, "T14b 清变体");
    assert!(out.ping_dirty, "T14c 步非零 → [+0x18a]=1");
    assert!(s.ops.contains(&"slot_release"));
    let dead = PingLifeSlot {
        obj: 0,
        timer: -1.0,
        first_flip: 0,
        variant: 0,
        alive: 0,
        ops: Vec::new(),
    };
    let out = minimap_update(
        0.0,
        1.0,
        0b11,
        true,
        0x55,
        1,
        vec![dead],
        &|_, _| true,
        &|_| 0.0,
    );
    assert!(!out.ping_dirty, "T14d 死槽零贡献");
}

// ─────────────────────────
// T15–T16 面 D 常量与池归属
// ─────────────────────────

#[test]
fn t15_statusbar_ctor_constants() {
    assert_eq!(MAX_VALUE_BITS, 0x42c8_0000);
    assert_eq!(MIN_VALUE_BITS, 0x4248_0000);
    assert_eq!(
        f32::from_bits(MAX_VALUE_BITS),
        100.0,
        "T15a 100.0f 位型解码"
    );
    assert_eq!(f32::from_bits(MIN_VALUE_BITS), 50.0, "T15b 50.0f 位型解码");
    assert_eq!(STATUSBAR_VT, 0x6f95cabc);
    assert_eq!(STATUSBAR_COL, 0x6fa6fb14);
    assert_eq!(POOL_ELEM_SIZE, 0x138);
    assert_eq!(POOL_GROW_VA, 0x6f3b1630);
    assert_eq!(
        POOL_CALLERS,
        [0x6f3ad9e0, 0x6f3b1d80, 0x6f3b37f0],
        "T15c 三 caller"
    );
    assert_eq!(POOL_FACTORY_VA, 0x6f3990c0);
    let seq = sb_ctor_seq();
    assert_eq!(seq.len(), 6, "T15d ctor op 序长度");
    assert_eq!(seq[3], "max_100");
    assert_eq!(seq[4], "min_50");
}

#[test]
fn t16_pool_ownership_annotation() {
    assert!(POOL_OWNERSHIP_NOTE.contains("COccupUI pool"));
    assert!(POOL_OWNERSHIP_NOTE.contains("same pool"));
}
