//! 驱动器单测（不起组装链——用内置局验证「同径重放」逻辑本身）：
//! 命令经受理闸重注入、逐检查点对拍、终局双断言、篡改命令必被抓。
//! 真图整局对拍（组装链 + TCP 局落盘 → 脚本重放）在
//! `w3cli/tests/serve_map.rs` 的 `#[ignore]` e2e。

use super::drive_scripted;
use w3replay::{Record, Replay};
use w3server::{bots, Match};

/// 打一局内置 3v3（西推东守，sim 命令域同款打法）并导出录像
/// （有终局、有命令流、有检查点）
fn play_match() -> Replay {
    let mut m = Match::new_3v3();
    let players: Vec<u8> = m.slots.iter().map(|s| s.player).collect();
    for p in &players {
        m.drain(*p); // 丢弃 Welcome
    }
    while m.world().winner.is_none() {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty(), "bot 命令不应被受理闸拒绝");
        }
        m.tick();
        for p in &players {
            let _ = m.drain(*p);
        }
    }
    m.replay_doc().expect("完整对局应能导出录像")
}

#[test]
fn driver_replays_builtin_match_exactly() {
    let r = play_match();
    assert!(r.counts().0 > 0, "测试前提：录像里应有命令");
    let mut m2 = Match::new_3v3();
    let pb = drive_scripted(&mut m2, &r).expect("同径重放必须全过");
    let (end_tick, end_winner, end_hash) = r.end().expect("导出时有终局");
    assert_eq!(pb.tick, end_tick);
    assert_eq!(pb.final_hash, end_hash, "终局哈希必须与录像一致");
    assert_eq!(pb.winner, end_winner);
    assert_eq!(pb.orders, r.counts().0, "录像里每条命令都应被重放");
    assert!(
        pb.checkpoints > 5,
        "检查点应逐个比对，实际 {}",
        pb.checkpoints
    );
}

/// 篡改命令（模拟"录像被错误记录/世界被干预"）：驱动器必须抓到——
/// 或在检查点上分叉，或终局哈希不符。这正是对拍存在的理由
#[test]
fn driver_catches_tampered_command() {
    let mut r = play_match();
    let mut tampered = false;
    for rec in &mut r.records {
        if let Record::Order(o) = rec {
            if let w3proto::Order::Move { x, .. } = &mut o.order {
                *x = x.saturating_add(600); // 完全不同的落点
                tampered = true;
            }
            break; // 只改第一条命令
        }
    }
    assert!(tampered, "测试前提：首条记录应是 Move 命令");
    let mut m2 = Match::new_3v3();
    let err = drive_scripted(&mut m2, &r).expect_err("篡改过的录像不该重放成功");
    assert!(
        err.contains("分叉") || err.contains("不符"),
        "应报分叉/哈希不符，实际：{err}"
    );
}
