//! 会话槽台账测试：无洞推导 / 离座认回 / 防御面

use super::{
    SessionSlots, SlotInfo, CONTROL_NONE, CONTROL_USER, SLOT_STATE_EMPTY, SLOT_STATE_LEFT,
    SLOT_STATE_PLAYING, VM_SLOTS,
};

fn info(state: i32, control: i32) -> SlotInfo {
    SlotInfo { state, control }
}

/// 初始态：16 槽全 EMPTY/NONE——未开局也有完整布局（无洞从第 0 秒成立）
#[test]
fn fresh_ledger_derives_all_empty() {
    let l = SessionSlots::new(12);
    assert_eq!(l.layout(), [info(SLOT_STATE_EMPTY, CONTROL_NONE); VM_SLOTS]);
}

/// 10 人局无洞（DotA 形状，容量 12）：0..=9 入座 PLAYING/USER，
/// 10/11 与 12..=15 EMPTY/NONE——16 槽逐槽有真值
#[test]
fn ten_player_shape_has_no_holes() {
    let mut l = SessionSlots::new(12);
    for p in 0..=9 {
        l.mark_online(p);
    }
    let mut expect = [info(SLOT_STATE_EMPTY, CONTROL_NONE); VM_SLOTS];
    for e in expect.iter_mut().take(10) {
        *e = info(SLOT_STATE_PLAYING, CONTROL_USER);
    }
    assert_eq!(l.layout(), expect);
}

/// 离座翻 LEFT（controller 保持 USER——假设档）、同名认回翻回 PLAYING
#[test]
fn leave_marks_left_and_reclaim_restores_playing() {
    let mut l = SessionSlots::new(12);
    l.mark_online(7);
    l.mark_left(7);
    assert_eq!(l.layout()[7], info(SLOT_STATE_LEFT, CONTROL_USER));
    l.mark_online(7); // 同名认回原座（4.1）
    assert_eq!(l.layout()[7], info(SLOT_STATE_PLAYING, CONTROL_USER));
}

/// 从未入座的槽 mark_left 不得凭空变 LEFT；越界（观察位 id/坏 id）no-op
#[test]
fn never_seated_and_out_of_capacity_are_noop() {
    let mut l = SessionSlots::new(6);
    l.mark_left(3); // 未入座：不得凭空 LEFT
    assert_eq!(l.layout()[3], info(SLOT_STATE_EMPTY, CONTROL_NONE));
    l.mark_online(6); // 观察位 id（≥ 容量 6）：no-op
    l.mark_left(6);
    assert_eq!(l.layout()[6], info(SLOT_STATE_EMPTY, CONTROL_NONE));
    l.mark_left(99); // 坏 id
    assert_eq!(l.layout()[15], info(SLOT_STATE_EMPTY, CONTROL_NONE));
}

/// 容量钳 16：VM 槽空间就是上界
#[test]
fn capacity_clamps_to_vm_slots() {
    let mut l = SessionSlots::new(20);
    l.mark_online(15);
    assert_eq!(l.layout()[15], info(SLOT_STATE_PLAYING, CONTROL_USER));
}
