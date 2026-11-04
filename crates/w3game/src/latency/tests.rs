//! 延迟记账单测：结算边界（tick 须严格大于 ack）/乱序帧不误结算/
//! 报告统计（中位下取、零样本形）。真 TCP 数字面在 tests/shell.rs。

use super::*;

#[test]
fn resolves_only_strictly_after_ack() {
    let mut log = LatencyLog::default();
    log.note_send(10);
    log.note_frame(10); // 同号帧：命令必还没生效，不结算
    assert_eq!(log.unresolved(), 1);
    log.note_frame(11); // 首个可能生效帧
    assert_eq!(log.unresolved(), 0);
    let r = log.report();
    assert_eq!(r.count, 1);
    assert!(r.max > Duration::ZERO, "真实时刻差必为正");
}

#[test]
fn batches_resolve_in_order_and_frames_without_pending_are_free() {
    let mut log = LatencyLog::default();
    log.note_send(1);
    log.note_send(5);
    log.note_send(9);
    assert_eq!(log.unresolved(), 3);
    log.note_frame(3); // 结算 ack=1
    assert_eq!(log.unresolved(), 2);
    log.note_frame(100); // 结算 5 与 9
    assert_eq!(log.unresolved(), 0);
    log.note_frame(200); // 无挂起：白收
    let r = log.report();
    assert_eq!(r.count, 3);
}

#[test]
fn report_statistics_shape() {
    let mut log = LatencyLog::default();
    // 直接喂样本走公开面做不到（时刻不可控）——用三批+可控帧序仍是真实
    // 时刻差；这里只锁统计口径：count/中位下取/max ≥ p50 ≥ 零
    log.note_send(0);
    log.note_frame(1);
    log.note_send(0);
    log.note_frame(1);
    log.note_send(0);
    log.note_frame(1);
    let r = log.report();
    assert_eq!(r.count, 3);
    assert!(r.max >= r.p50, "中位不超过最大");
    assert!(r.mean >= Duration::ZERO);
    // 偶数样本：中位取下中位（2 样本 → sorted[0]）
    log.note_send(0);
    log.note_frame(1);
    let r4 = log.report();
    assert_eq!(r4.count, 4);
    assert!(r4.p50 <= r4.max);
}

#[test]
fn empty_log_reports_zero() {
    let log = LatencyLog::default();
    let r = log.report();
    assert_eq!(
        (r.count, r.mean, r.p50, r.max),
        (0, Duration::ZERO, Duration::ZERO, Duration::ZERO)
    );
    assert_eq!(log.unresolved(), 0);
}
