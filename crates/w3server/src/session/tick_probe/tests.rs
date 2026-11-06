//! TickProbe 统计面测试：分位点数学用合成样本精确锁（墙钟值本身不可断言
//! ——µs 级拍快于调度粒度），Match 挂载链验「逐拍入册 + 缺席零影响」。

use super::TickProbe;
use crate::Match;
use std::sync::Arc;

/// 合成样本的分位点精确锁：1..=100 µs 各一拍——p50=50/p90=90/p99=99/max=100，
/// avg=50.5（`q()` 取整口径与 192 soak 同源）
#[test]
fn snapshot_percentiles_match_synthetic_samples() {
    let probe = TickProbe::new();
    for us in 1..=100u32 {
        probe.record_us(std::time::Duration::from_micros(us as u64));
    }
    let s = probe.snapshot();
    assert_eq!(s.ticks, 100);
    // q() 取点 = sort[(n-1)*p]（0 基）——100 样本中位取第 51 个值
    assert_eq!(s.p50_us, 51);
    assert_eq!(s.p90_us, 90);
    assert_eq!(s.p99_us, 99);
    assert_eq!(s.max_us, 100);
    assert!((s.avg_us - 50.5).abs() < 1e-9, "avg {}", s.avg_us);
}

/// 空探针快照：全零不炸
#[test]
fn empty_probe_snapshot_is_zeroed() {
    let s = TickProbe::new().snapshot();
    assert_eq!(s.ticks, 0);
    assert_eq!(s.avg_us, 0.0);
    assert_eq!(s.p50_us, 0);
    assert_eq!(s.p90_us, 0);
    assert_eq!(s.p99_us, 0);
    assert_eq!(s.max_us, 0);
}

/// Match 挂载链：逐拍入册（含早退拍）；缺席探针对局照常推进（零影响——
/// 探针不改任何模拟行为，这里只验「不挂载也照常 tick」）
#[test]
fn match_with_probe_records_every_tick() {
    let probe = Arc::new(TickProbe::new());
    let mut m = Match::new_3v3().with_tick_probe(probe.clone());
    for _ in 0..16 {
        m.tick();
    }
    let s = probe.snapshot();
    assert_eq!(s.ticks, 16, "逐拍入册");
    assert!(
        s.p50_us <= s.p90_us && s.p90_us <= s.p99_us && s.p99_us <= s.max_us,
        "分位点单调：p50 {}/p90 {}/p99 {}/max {}",
        s.p50_us,
        s.p90_us,
        s.p99_us,
        s.max_us
    );
    assert!(s.avg_us > 0.0, "均值非零（拍已发生）");
    // 缺席探针：照常 tick 不炸（Option 空分支零开销路径）
    let mut bare = Match::new_3v3();
    let tick0 = bare.world().tick;
    bare.tick();
    assert_eq!(bare.world().tick, tick0 + 1);
}
