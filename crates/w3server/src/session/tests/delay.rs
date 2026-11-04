//! 4.2 观战延迟流：观察位共享流环形窗的四个语义锚。
//!
//! 双胞胎对照法：同一机器人策略跑 D=0 与 D=延迟 两局，世界确定性
//! ⇒ 两局逐 tick 相同；观察位流各自 drain 后按 tick 对拍。

use super::*;
use w3proto::ServerMsg;

const OBS: PlayerId = 6; // 观察槽池首个 id（SPECTATOR_COUNT=4：6..=9）

/// 跑 N tick 并喂机器人指令；返回 (局, 观察位累计消息)
fn run_with_delay(delay: Tick, ticks: u32) -> (Match, Vec<ServerMsg>) {
    let mut m = Match::new_3v3().with_spectator_delay(delay);
    m.join_observer(OBS);
    m.drain(OBS); // 取走 Welcome
    let mut got = Vec::new();
    for _ in 0..ticks {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty(), "机器人指令不该被拒");
        }
        m.tick();
        got.extend(m.drain(OBS));
    }
    (m, got)
}

/// 帧消息的 tick（Snapshot/Delta；非帧消息 None）
fn frame_tick(m: &ServerMsg) -> Option<Tick> {
    match m {
        ServerMsg::Snapshot(s) => Some(s.tick),
        ServerMsg::Delta(d) => Some(d.tick),
        _ => None,
    }
}

#[test]
fn delayed_stream_lags_by_window_and_starts_with_keyframe() {
    const D: Tick = 40;
    let (m, got) = run_with_delay(D, 200);
    let frames: Vec<&ServerMsg> = got.iter().collect();
    assert!(!frames.is_empty(), "200 tick 足够越过延迟窗");
    // 首帧必须是关键帧（join_observer 强制），且不早于加入点 + D + 1
    assert!(
        matches!(frames[0], ServerMsg::Snapshot(_)),
        "观察位首帧应为全量关键帧"
    );
    for (i, m_) in frames.iter().enumerate() {
        let t = frame_tick(m_).expect("延迟窗期内只该有帧消息");
        assert!(
            t + D <= m.world().tick,
            "第 {i} 帧tick {t} 滞后不足（实况 {}）",
            m.world().tick
        );
        // 帧序严格递增：延迟不改变顺序，只是整体后移
        if i > 0 {
            assert!(t > frame_tick(frames[i - 1]).unwrap(), "帧 tick 应递增");
        }
    }
}

#[test]
fn delayed_content_equals_live_twin() {
    const D: Tick = 40;
    // 双胞胎：同策略同 tick 数，世界确定性 ⇒ 逐 tick 相同
    let (_, live) = run_with_delay(0, 200);
    let (_, delayed) = run_with_delay(D, 200);
    let snap_of = |msgs: &[ServerMsg]| -> Vec<(Tick, Vec<w3proto::EntityState>)> {
        msgs.iter()
            .filter_map(|m| match m {
                // 同一观察位 id ⇒ 关键帧相位 (tick + player) 相同 ⇒ 快照集可直接对拍
                ServerMsg::Snapshot(s) => Some((s.tick, s.entities.clone())),
                _ => None,
            })
            .collect()
    };
    let live_snaps = snap_of(&live);
    let delayed_snaps = snap_of(&delayed);
    assert!(
        !delayed_snaps.is_empty() && !live_snaps.is_empty(),
        "两侧都应有快照帧"
    );
    // 延迟流的每个快照都与直播流同 tick 快照逐字段一致：
    // 延迟只移动时间轴，不改变任何一帧的内容
    for (t, ents) in &delayed_snaps {
        let twin = live_snaps
            .iter()
            .find(|(lt, _)| lt == t)
            .unwrap_or_else(|| panic!("直播侧应有同 tick {t} 快照"));
        assert_eq!(ents, &twin.1, "tick {t} 快照内容应与直播一致");
    }
}

#[test]
fn players_live_while_observer_lags() {
    const D: Tick = 60;
    let (mut m, _) = run_with_delay(D, 150);
    // 玩家流零影响：槽位玩家最新帧 tick == 实况（由 live 分支直发）
    let p0: Vec<ServerMsg> = m.drain(0);
    let latest = p0.iter().filter_map(frame_tick).max().expect("玩家应有帧");
    assert_eq!(latest, 150, "玩家帧应与实况同 tick（延迟只作用于观察位）");
    // 观察位此刻的积压帧全部滞后 ≥ D
    let obs: Vec<ServerMsg> = m.drain(OBS);
    for m_ in &obs {
        if let Some(t) = frame_tick(m_) {
            assert!(t + D <= 150, "观察位帧 {t} 不该追上实况");
        }
    }
}

#[test]
fn game_over_arrives_after_tail_frames() {
    const D: Tick = 40;
    let mut m = Match::new_3v3().with_spectator_delay(D);
    m.join_observer(OBS);
    m.drain(OBS);
    let mut msgs = Vec::new();
    let max_ticks = 60_000u32;
    while {
        let w = m.world();
        w.winner.is_none() && w.tick < max_ticks
    } {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty());
        }
        m.tick();
        msgs.extend(m.drain(OBS));
    }
    assert!(m.world().winner.is_some(), "60k tick 内应打完（快进口径）");
    let final_tick = m.world().tick;
    let frames: Vec<Option<Tick>> = msgs.iter().map(frame_tick).collect();
    let over_pos = msgs
        .iter()
        .position(|m_| matches!(m_, ServerMsg::GameOver { .. }))
        .expect("应有 GameOver");
    // GameOver 之后不能再有帧
    assert!(
        frames[over_pos + 1..].iter().all(Option::is_none),
        "GameOver 应是观察位流的最后一条"
    );
    // 尾窗确实冲刷了：GameOver 前最近的帧落在终局前的延迟窗内
    let last_frame = frames[..over_pos]
        .iter()
        .flatten()
        .copied()
        .max()
        .expect("应有尾帧");
    assert!(
        last_frame + D >= final_tick,
        "尾帧 {last_frame} 应已冲到终局（实况 {final_tick}，D={D}）"
    );
}

/// 4.1×4.2 交互核验（重连带补偿余量的探针）：延迟窗下的**重连**观察位
/// 不得看到未来。拔线（离线期停止 drain——传输层 Leave 也会 drain 一次，
/// 如实模拟）走过 > D tick 后重连（`join_observer` 再入，w3net 认座同款）：
/// ① 重连后首帧必须是关键帧（Snapshot——增量基线已随 reset 清空）；
/// ② 首帧 tick ≤ 当拍 live−D（延迟前沿不变式对重连者同样成立——
/// 离线期 `observers` 集仍含该位，延迟环持续维护，重连即从环前沿续看）。
#[test]
fn reconnecting_observer_never_sees_future() {
    const D: Tick = 40;
    let mut m = Match::new_3v3().with_spectator_delay(D);
    m.join_observer(OBS);
    m.drain(OBS);
    // 在线期：走 120 tick 并持续收流
    for _ in 0..120 {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty());
        }
        m.tick();
        let _ = m.drain(OBS);
    }
    // 拔线：Leave 的 drain 一次 + 离线 80 tick（> D）不收流
    let _ = m.drain(OBS);
    for _ in 0..80 {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty());
        }
        m.tick();
    }
    let live_at_rejoin = m.world().tick;
    // 重连：认座同款入口
    m.join_observer(OBS);
    let hand = m.drain(OBS);
    assert!(
        matches!(
            hand.first(),
            Some(ServerMsg::Welcome {
                spectator: true,
                ..
            })
        ),
        "重连首条应是观察位 Welcome"
    );
    // 再走几拍收重连后的帧
    let mut frames: Vec<ServerMsg> = Vec::new();
    for _ in 0..5 {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty());
        }
        m.tick();
        frames.extend(m.drain(OBS));
    }
    let frontier = live_at_rejoin + 5 - D;
    let first = frames
        .iter()
        .find_map(frame_tick)
        .expect("重连后应有帧（环前沿已满，下一拍即投递）");
    assert!(
        first <= frontier,
        "重连首帧 {first} 不得越过延迟前沿 {frontier}（未来泄漏）"
    );
    assert!(
        frames.iter().any(|f| matches!(f, ServerMsg::Snapshot(_))),
        "重连后的首帧必须是关键帧（增量基线已清）"
    );
}
