//! ★ 信息泄漏测试（ARCHITECTURE §6.1）——本项目存在的核心理由，进 CI
//!
//! 断言：
//! 1. 任一玩家的下行帧**只含其队伍视野内的实体**（几何 oracle，与过滤实现独立）；
//! 2. **事件负载**不引用任何该玩家此刻无从知晓的 id；
//! 3. 增量帧要求删除的实体必须是该玩家已知的；
//! 4. 客户端按帧合并出来的状态，与"此刻可见状态"完全一致（增量的正确性）。

use std::collections::{BTreeMap, BTreeSet};
use w3proto::{Delta, EntityId, EntityState, GameEvent, ServerMsg, Snapshot};
use w3server::{bots, Match, ViewAudit};

/// 跑完整局（0 队推进 / 1 队挂机），逐帧校验可见性、事件负载与增量重建
#[test]
fn full_match_no_leak_and_ends() {
    let mut m = Match::new_3v3();
    let players: Vec<(u8, u8)> = m.slots.iter().map(|s| (s.player, s.team)).collect();
    for (p, _) in &players {
        m.drain(*p); // 丢弃 Welcome
    }
    let mut views: BTreeMap<u8, ViewAudit> = players
        .iter()
        .map(|(p, t)| (*p, ViewAudit::new(*t)))
        .collect();

    let mut ticks = 0u32;
    let mut frames = 0u64;
    let mut keyframes = 0u64;
    let mut deltas = 0u64;
    let mut died_events = 0u64;
    let mut got_game_over: Vec<u8> = Vec::new();
    while m.world().winner.is_none() {
        assert!(ticks < 40_000, "对局应在限定 tick 内结束");
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            let rejects = m.submit(p, &[o]);
            assert!(
                rejects.is_empty(),
                "tick {} 机器人指令被拒: {:?}（指令 {:?}）",
                m.world().tick,
                rejects,
                o
            );
        }
        // tick 开始时的可见集合 = 该玩家此刻合法已知的上界
        let pre: Vec<BTreeSet<EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();
        m.tick();
        ticks += 1;

        for (p, team) in &players {
            let view = views.get_mut(p).expect("每个玩家都有视角");
            for msg in m.drain(*p) {
                match &msg {
                    ServerMsg::Snapshot(s) => {
                        frames += 1;
                        keyframes += 1;
                        for ev in &s.events {
                            if matches!(ev, GameEvent::Died { .. }) {
                                died_events += 1;
                            }
                        }
                        view.apply_snapshot(m.world(), &pre[*team as usize], s)
                            .unwrap_or_else(|leak| panic!("{leak}（玩家 {p} 下行）"));
                    }
                    ServerMsg::Delta(d) => {
                        frames += 1;
                        deltas += 1;
                        for ev in &d.events {
                            if matches!(ev, GameEvent::Died { .. }) {
                                died_events += 1;
                            }
                        }
                        view.apply_delta(m.world(), &pre[*team as usize], d)
                            .unwrap_or_else(|leak| panic!("{leak}（玩家 {p} 下行）"));
                    }
                    ServerMsg::GameOver { winner: 0 } => got_game_over.push(*p),
                    ServerMsg::GameOver { .. } => panic!("胜者应为西队"),
                    ServerMsg::Welcome { .. } => unreachable!("Welcome 只在开局"),
                }
            }
            // 增量正确性：客户端重建的状态 == 该队此刻的可见状态
            assert_eq!(
                view.known,
                m.visible_state(*team),
                "tick {} 玩家 {p} 的增量重建与实际可见状态不一致",
                m.world().tick
            );
        }
    }
    assert_eq!(m.world().winner, Some(0), "推进方应获胜");
    assert!(frames > 0 && deltas > 0 && keyframes > 0, "两种帧都应出现");
    assert!(
        deltas > keyframes,
        "增量应占多数（关键帧 {keyframes}，增量 {deltas}）"
    );
    // 回归：Died 事件曾因 post 世界 + pre 下标错位被全部吞掉（单局 0 条）
    assert!(died_events > 0, "整局必须送达阵亡事件，实际 0 条");
    assert_eq!(
        got_game_over,
        vec![0, 1, 2, 3, 4, 5],
        "所有玩家应收到 GameOver"
    );
}

/// 带宽：增量必须显著小于逐 tick 全量（同一局、同一批命令）
#[test]
fn delta_is_much_smaller_than_full_snapshots() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let (mut delta_bytes, mut full_frames, mut frame_bytes) = (0u64, 0u64, 0u64);
    for _ in 0..600 {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        for p in 0..6u8 {
            for msg in m.drain(p) {
                frame_bytes += msg.encode().len() as u64;
                match msg {
                    ServerMsg::Snapshot(_) => full_frames += 1,
                    ServerMsg::Delta(d) => {
                        delta_bytes += d.upsert.len() as u64 * 17;
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(frame_bytes > 0);
    assert!(
        full_frames <= 6 * (600 / w3server::KEYFRAME_INTERVAL as u64 + 2),
        "全量帧应只出现在关键帧周期：{full_frames}"
    );
    // 全量口径 = 每次可见实体数 × 17 B；实际下发字节应远低于它
    let full_equiv = 6 * 600 * 13 * 17;
    assert!(
        frame_bytes * 3 < full_equiv,
        "增量后下行应低于全量的 1/3：实际 {frame_bytes} vs 全量口径 {full_equiv}"
    );
    assert!(delta_bytes < full_equiv / 2, "增量实体字节应远低于全量");
}

/// 丢帧/重连后必须能靠关键帧自愈：丢弃一次基线，下一帧就是全量
#[test]
fn keyframe_recovers_after_dropped_frames() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 先正常跑几帧建立增量基线
    for _ in 0..5 {
        m.tick();
        m.drain(0);
    }
    // 模拟传输层丢帧：标记该玩家需要关键帧
    m.mark_needs_keyframe(0);
    m.submit(
        0,
        &[w3server::SimOrder::Move {
            unit: 3,
            x: 200.0,
            y: 1024.0,
        }],
    );
    m.tick();
    let msgs = m.drain(0);
    let Some(ServerMsg::Snapshot(s)) = msgs.first() else {
        panic!("丢帧后首包必须是关键帧，实际 {msgs:?}");
    };
    // 关键帧是自包含的：实体数应等于该队此刻可见的实体数
    assert_eq!(s.entities.len(), m.visible_state(0).len());
}

/// 字节级金丝雀（§6.1"不含任何字节"的字面检查）：
/// 开局雾窗内（前 60 tick，无任何接触），东队古树与三英雄距西队 > 视野，
/// 其**完整实体记录字节**（17 B：id/kind/team/量化坐标/hp/max_hp）不得出现在
/// 西队任何玩家的下行里。
///
/// 用完整记录而非裸 id 扫描：4 字节 id 模式会与数值字段撞车
/// （如 hp=550 编码 26 02 00 00 内含 02 00 00 00），那是误报不是泄漏；
/// 17 字节记录含 kind/team/坐标组合，结构上不可能自然产生。
#[test]
fn canary_hidden_entity_records_absent_from_downlink() {
    use w3proto::EntityKind;

    // 用服务器同款编码器构造"假如泄漏了会出现的字节"
    let record_of = |id: u32, kind: EntityKind, x: i16, y: i16, hp: u32| {
        let probe = ServerMsg::Snapshot(Snapshot {
            tick: 0,
            entities: vec![EntityState {
                id,
                kind,
                team: 1,
                x,
                y,
                hp,
                max_hp: hp,
            }],
            events: vec![],
        })
        .encode();
        // 头部 = tag(1) + tick(4) + count(2)；记录长 17
        probe[7..7 + 17].to_vec()
    };
    // 东古树 id 2 @ (1920,1024) hp 2000；东英雄 4/6/8 @ (1856, y) hp 1500
    let needles: Vec<(u32, Vec<u8>)> = vec![
        (2, record_of(2, EntityKind::Ancient, 1920, 1024, 2000)),
        (4, record_of(4, EntityKind::Hero, 1856, 896, 1500)),
        (6, record_of(6, EntityKind::Hero, 1856, 1024, 1500)),
        (8, record_of(8, EntityKind::Hero, 1856, 1152, 1500)),
    ];

    let mut m = Match::new_3v3();
    let west: Vec<u8> = m
        .slots
        .iter()
        .filter(|s| s.team == 0)
        .map(|s| s.player)
        .collect();
    for p in 0..6u8 {
        m.drain(p);
    }
    for _ in 0..60 {
        m.tick();
        for p in &west {
            for msg in m.drain(*p) {
                let bytes = msg.encode();
                for (id, needle) in &needles {
                    assert!(
                        !bytes.windows(17).any(|w| w == needle.as_slice()),
                        "隐藏实体 {id} 的完整记录出现在玩家 {p} 的下行中"
                    );
                }
            }
        }
    }
}

/// 录像 = 命令流：用录像逐 tick 重放，哈希必须与线上完全一致（自有录像的根基）
#[test]
fn replay_reproduces_match_exactly() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let mut live_hashes = Vec::new();
    while m.world().winner.is_none() {
        assert!(live_hashes.len() < 40_000);
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        live_hashes.push(m.world().hash());
    }

    // 重放：fresh world，按生效 tick 应用命令流
    let replay: Vec<(u32, u8, w3sim::Order)> = m.replay().to_vec();
    let mut w = w3sim::World::new_single_lane_3v3();
    let total = live_hashes.len() as u32;
    for t in 1..=total {
        for (_, _, o) in replay.iter().filter(|(et, _, _)| *et == t) {
            w.apply(*o).unwrap();
        }
        w.step();
        assert_eq!(
            w.hash(),
            live_hashes[(t - 1) as usize],
            "tick {t} 录像重放漂移"
        );
    }
    assert_eq!(w.winner, Some(0));
}

/// 增量帧的线格式自洽：编码 → 解码 → 合并，与直接合并等价
#[test]
fn delta_wire_roundtrip_matches_in_memory() {
    let d = Delta {
        tick: 9,
        removed: vec![1],
        upsert: vec![EntityState {
            id: 2,
            kind: w3proto::EntityKind::Hero,
            team: 0,
            x: 1,
            y: 2,
            hp: 3,
            max_hp: 4,
        }],
        events: vec![],
    };
    let wire = ServerMsg::Delta(d.clone());
    let back = ServerMsg::decode(&wire.encode()).unwrap();
    assert_eq!(back, wire);

    let mut a = BTreeMap::new();
    let mut b = BTreeMap::new();
    d.apply_to(&mut a);
    if let ServerMsg::Delta(d2) = back {
        d2.apply_to(&mut b);
    }
    assert_eq!(a, b);
}
