//! 4.2 观战延迟流：观察位共享流环形窗的四个语义锚。
//!
//! 双胞胎对照法：同一机器人策略跑 D=0 与 D=延迟 两局，世界确定性
//! ⇒ 两局逐 tick 相同；观察位流各自 drain 后按 tick 对拍。

use super::*;
use w3proto::ServerMsg;

// 观察位 id 由传输层从观察槽池分配（≥ SLOT_COUNT，2.6 组局刀 12 化后
// = 12..=15）；Match 层测试只须取玩家槽（3v3 = 0..=5）之外的任意 id
const OBS: PlayerId = 6;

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
    // 帧序锚只看帧消息（Snapshot/Delta）——观察位流里的非帧即时面
    // （Chat 广播/G4 地面物品整表快照/类型册）不进帧序（它们的即时性
    // 是各自下行语义，与延迟窗正交）
    let frames: Vec<&ServerMsg> = got.iter().filter(|m| frame_tick(m).is_some()).collect();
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
    // 尾部节奏维持：终局后逐拍放空直到 GameOver 到达（世界已冻结、
    // 无令可喂；放空拍数 = 环内积压 ≤ D，护栏取 D+8）
    let mut guard = D + 8;
    while !msgs
        .iter()
        .any(|m_| matches!(m_, ServerMsg::GameOver { .. }))
    {
        assert!(guard > 0, "尾窗应在 D 拍内放完");
        guard -= 1;
        m.tick();
        msgs.extend(m.drain(OBS));
    }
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
    // 尾窗确实放完了：GameOver 前最近的帧恰为终局帧（逐拍放空不丢帧）
    let last_frame = frames[..over_pos]
        .iter()
        .flatten()
        .copied()
        .max()
        .expect("应有尾帧");
    assert_eq!(
        last_frame, final_tick,
        "尾帧应恰为终局帧（实况 {final_tick}，D={D}）"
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
                map_hash: 0,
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

// ---------------------------------------------------------------- 运行时调节
// （4.2 余量，M6 运营面）：不重建 Match 的延迟窗调整——三条语义锚。

/// 单拍推进并驱动机器人（保持世界每拍都有位移/战斗，从而每拍都有帧可断言；
/// 静态 tick 的增量抑制是带宽优化，会让「每帧一条」的计数口径失真）
fn advance(m: &mut Match, n: u32) -> Vec<ServerMsg> {
    let mut got = Vec::new();
    for _ in 0..n {
        for (p, o) in bots::orders(m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty(), "机器人指令不该被拒");
        }
        m.tick();
        got.extend(m.drain(OBS));
    }
    got
}

/// 调小：下一拍一次性补发超额历史帧——观察位快进但**帧序不变**，
/// 补发后恰好落在新延迟前沿（不越过实况、不跳帧）
#[test]
fn runtime_lower_delay_catches_up_in_one_tick() {
    const D0: Tick = 20;
    const D1: Tick = 5;
    let mut m = Match::new_3v3().with_spectator_delay(D0);
    m.join_observer(OBS);
    let _ = m.drain(OBS);
    let _ = advance(&mut m, 60);
    assert_eq!(m.spectator_delay(), D0);

    m.set_spectator_delay(D1);
    assert_eq!(m.spectator_delay(), D1);
    let burst = advance(&mut m, 1);
    let ticks: Vec<Tick> = burst.iter().filter_map(frame_tick).collect();
    assert_eq!(
        ticks.len() as Tick,
        D0 - D1 + 1,
        "补发超额 {D0}−{D1} 帧 + 本拍 1 帧：{ticks:?}"
    );
    assert_eq!(ticks.first().copied(), Some(60 - D0 + 1), "首帧=窗口最老帧");
    assert_eq!(
        ticks.last().copied(),
        Some(61 - D1),
        "末帧恰在新延迟前沿（live−D1）"
    );
    assert!(
        ticks.windows(2).all(|w| w[1] == w[0] + 1),
        "补发必须逐帧连续、顺序不变：{ticks:?}"
    );
}

/// 调大：窗未填满前**冻结**（绝不提前泄出 live−新延迟以内的画面），
/// 恰好补齐 D1−D0 拍后从环最老帧续流
#[test]
fn runtime_raise_delay_freezes_then_resumes_at_new_frontier() {
    const D0: Tick = 5;
    const D1: Tick = 20;
    let mut m = Match::new_3v3().with_spectator_delay(D0);
    m.join_observer(OBS);
    let _ = m.drain(OBS);
    let _ = advance(&mut m, 30);

    m.set_spectator_delay(D1);
    let mut resumed: Option<(Tick, Vec<Tick>)> = None;
    for t in 31..=60 {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty(), "机器人指令不该被拒");
        }
        m.tick();
        let ticks: Vec<Tick> = m.drain(OBS).iter().filter_map(frame_tick).collect();
        assert!(
            ticks.iter().all(|&f| f + D1 <= t),
            "调大后任何帧都不得越过新延迟前沿（t={t}，帧={ticks:?}）"
        );
        if !ticks.is_empty() {
            resumed = Some((t, ticks));
            break;
        }
    }
    let (at, ticks) = resumed.expect("窗口补齐后应恢复投递");
    assert_eq!(
        at,
        30 + (D1 - D0) + 1,
        "冻结拍数应为 D1−D0（实况 tick {at}）"
    );
    assert_eq!(ticks, vec![at - D1], "续流首帧 = 新延迟前沿");
}

/// 调 0：先把环形窗积压按序冲完，再切本拍实况——帧序连续、无跳帧
#[test]
fn runtime_zero_delay_flushes_backlog_then_live() {
    const D0: Tick = 20;
    let mut m = Match::new_3v3().with_spectator_delay(D0);
    m.join_observer(OBS);
    let _ = m.drain(OBS);
    let _ = advance(&mut m, 60);

    m.set_spectator_delay(0);
    let ticks: Vec<Tick> = advance(&mut m, 1).iter().filter_map(frame_tick).collect();
    assert_eq!(
        ticks.len() as Tick,
        D0 + 1,
        "积压 {D0} 帧 + 本拍实况 1 帧：{ticks:?}"
    );
    assert_eq!(ticks.first().copied(), Some(60 - D0 + 1), "积压最老帧先发");
    assert_eq!(ticks.last().copied(), Some(61), "最后一帧是实况（live）");
    assert!(
        ticks.windows(2).all(|w| w[1] == w[0] + 1),
        "冲刷必须逐帧连续：{ticks:?}"
    );
}

/// 尾部节奏维持（4.2 余量收口）：终局拍**玩家即时收 GameOver**（实况
/// 流本拍已到终局帧）；观察位此后每拍至多一帧（原节拍放空），恰第 D 拍
/// （环积压放完）收 GameOver——不跳切、不多帧、终局消息不早于延迟流
/// 最后一帧（不变式与 v1 冲尾窗同）
#[test]
fn tail_frames_pace_one_per_tick_after_gameover() {
    const D: Tick = 12;
    let mut m = Match::new_3v3().with_spectator_delay(D);
    m.join_observer(OBS);
    m.drain(OBS);
    while m.world().winner.is_none() {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty());
        }
        m.tick();
        m.drain(OBS);
    }
    // 终局拍：玩家即时收 GameOver（取 0 号玩家的收件）
    let player_msgs = m.drain(0);
    assert!(
        player_msgs
            .iter()
            .any(|m_| matches!(m_, ServerMsg::GameOver { .. })),
        "玩家的 GameOver 在终局拍即达（不陪观察位等尾窗）"
    );
    // 观察位逐拍放空：每拍至多一帧，恰 D 拍收 GameOver
    let mut ticks_after = 0u32;
    loop {
        m.tick();
        ticks_after += 1;
        let got = m.drain(OBS);
        let frames = got.iter().filter(|m_| frame_tick(m_).is_some()).count();
        assert!(frames <= 1, "放空期每拍至多一帧（实际 {frames}）");
        if got
            .iter()
            .any(|m_| matches!(m_, ServerMsg::GameOver { .. }))
        {
            break;
        }
        assert!(
            ticks_after <= D + 2,
            "尾窗应在 D 拍内放完（已 {ticks_after}）"
        );
    }
    assert_eq!(ticks_after, D + 1, "D 帧逐拍放空 + 环空的下一拍发 GameOver");
    // 放空后再 tick：终局冻结，什么也不发
    m.tick();
    assert!(m.drain(OBS).is_empty(), "GameOver 后观察位流静默");
}

/// 尾部放空期迟到/重连观察位：**即时结局**——Welcome + 冻结世界全量
/// 关键帧 + GameOver（不回放尾窗：首帧基线落在冻结世界、尾帧又是更早
/// tick，回放即时间倒灌）；不入 observers 集，其余观察位放空不受扰
#[test]
fn late_joiner_during_tail_gets_instant_ending() {
    const D: Tick = 12;
    const LATE: PlayerId = 7; // 观察槽池第二个 id
    let mut m = Match::new_3v3().with_spectator_delay(D);
    m.join_observer(OBS);
    m.drain(OBS);
    while m.world().winner.is_none() {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty());
        }
        m.tick();
        m.drain(OBS);
    }
    let final_tick = m.world().tick;
    m.tick(); // 放空一拍后迟到者入局
    m.join_observer(LATE);
    let got = m.drain(LATE);
    let frames: Vec<Option<Tick>> = got.iter().map(frame_tick).collect();
    assert_eq!(
        frames.iter().flatten().count(),
        1,
        "迟到者恰一帧（冻结世界关键帧）：{got:?}"
    );
    assert_eq!(frames[0], Some(final_tick), "关键帧 = 终局冻结拍");
    assert!(
        matches!(got.last(), Some(ServerMsg::GameOver { .. })),
        "流尾即 GameOver（即时结局）"
    );
    // 原观察位不受扰：继续逐拍放空到自己的 GameOver
    let mut guard = D + 2;
    loop {
        m.tick();
        let got = m.drain(OBS);
        if got
            .iter()
            .any(|m_| matches!(m_, ServerMsg::GameOver { .. }))
        {
            break;
        }
        assert!(guard > 0, "原观察位应照常放空");
        guard -= 1;
    }
}
