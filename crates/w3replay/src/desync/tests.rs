//! desync 对拍测试：同形/命令差异先行/纯哈希分叉（非确定性铁证形）/
//! 前缀一致截断/不可比五路，全部用 testkit 合成对局（真实命令流 + 逐
//! 检查点哈希）改造。

use super::*;
use crate::testkit::scripted_match;

/// 改一条命令的目标坐标（模拟"同 tick 同玩家不同指令"——命令差异形）
fn tamper_order(r: &Replay, tick: Tick) -> Replay {
    let mut r = r.clone();
    for rec in &mut r.records {
        if let Record::Order(o) = rec {
            if o.tick == tick {
                if let w3proto::Order::Move { x, .. } = &mut o.order {
                    *x = x.saturating_add(500);
                }
            }
        }
    }
    r
}

/// 改一个检查点哈希（模拟"同输入不同输出"——非确定性/版本漂移形；
/// 不动任何命令）
fn tamper_hash(r: &Replay, tick: Tick) -> Replay {
    let mut r = r.clone();
    for rec in &mut r.records {
        if let Record::Checkpoint { tick: t, hash } = rec {
            if *t == tick {
                *hash ^= 0x1;
            }
        }
    }
    r
}

/// 砍尾（模拟写入中断——前缀一致形）：去掉 End 并截短记录
fn truncate(r: &Replay, keep_ticks: Tick) -> Replay {
    let mut r = r.clone();
    r.records.retain(|rec| match rec {
        Record::Order(o) => o.tick <= keep_ticks,
        Record::Checkpoint { tick, .. } => *tick <= keep_ticks,
        Record::End { .. } => false,
    });
    r
}

#[test]
fn identical_replays_report_identical() {
    let a = scripted_match(200, 20);
    let b = scripted_match(200, 20);
    let report = diff(&a, &b);
    assert!(
        report.identical(),
        "同种子合成双跑必须逐记录一致：{report:?}"
    );
    assert_eq!(report.common_end_tick, 200);
}

#[test]
fn order_diff_pins_the_exact_record() {
    let a = scripted_match(200, 20);
    let b = tamper_order(&a, 81); // tick 81 有命令（每 20 tick 起点系）
    let report = diff(&a, &b);
    assert!(!report.identical());
    let d = report.first_order_diff.expect("命令差异应被钉住");
    assert_eq!(d.tick, 81);
    let (ra, rb) = (d.a.unwrap(), d.b.unwrap());
    assert_eq!((ra.tick, ra.player, ra.seq), (rb.tick, rb.player, rb.seq));
    assert_ne!(ra.order, rb.order, "同元不同指令——正是要报的差异");
    // 存量检查点哈希是文件内静态值——篡改命令不动它们，文件级对拍只报
    // 命令差异；"后果哈希分叉"要靠单录像回放（Replay::play 会钉到 tick 100）
    assert!(
        report.first_hash_divergence.is_none(),
        "静态哈希未被篡改——文件级对拍不得凭空报分叉"
    );
}

#[test]
fn hash_only_divergence_is_the_nondeterminism_smoking_gun() {
    let a = scripted_match(200, 20);
    let b = tamper_hash(&a, 60);
    let report = diff(&a, &b);
    assert!(!report.identical());
    assert!(
        report.first_order_diff.is_none(),
        "命令流逐条一致——分叉不赖输入"
    );
    let h = report.first_hash_divergence.expect("纯哈希分叉应报出");
    assert_eq!(h.tick, 60);
    assert_ne!(h.a, h.b);
}

#[test]
fn truncated_prefix_is_length_only() {
    let a = scripted_match(200, 20);
    let b = truncate(&a, 100);
    let report = diff(&a, &b);
    assert!(!report.identical());
    assert!(
        report.first_order_diff.is_some(),
        "短侧命令流先尽 = 缺命令形"
    );
    assert!(
        report.first_hash_divergence.is_none(),
        "共同前缀内检查点全同"
    );
    assert_eq!(report.longer_side, Some('a'));
    assert_eq!(report.common_end_tick, 100, "共同前缀末 = 短侧末 tick");
}

#[test]
fn different_matches_are_incomparable() {
    let a = scripted_match(200, 20);
    // 不同 tick 跨度 = 不同的世界轨迹（起始哈希仍同、End 哈希不同）
    let b = scripted_match(120, 20);
    let report = diff(&a, &b);
    // 前缀一致、b 先完——不属不可比（同局截断形）
    assert_eq!(report.longer_side, Some('a'));

    // 起始哈希不同 = 真不可比
    let mut c = scripted_match(200, 20);
    c.start_hash ^= 0xff;
    let report = diff(&a, &c);
    assert!(report.incomparable.is_some());
    assert!(!report.identical());
}
