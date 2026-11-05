//! 观察位语义：全量无迷雾、无残影、不可发命令、终局可达。
//! 注意断言**不用** `verify_snapshot_visibility`——那个 oracle 是队伍视野
//! 语义，观察位恰恰要"看见视野外的敌人"，对它跑审计必然误报。

use super::*;
use w3proto::{EntityKind, RejectCode};

/// 下发货里的第一条快照
fn first_snapshot(msgs: &[ServerMsg]) -> Snapshot {
    msgs.iter()
        .find_map(|m| match m {
            ServerMsg::Snapshot(s) => Some(s.clone()),
            _ => None,
        })
        .expect("应有快照")
}

#[test]
fn observer_welcome_and_full_no_fog_view() {
    let mut m = Match::new_3v3();
    m.join_observer(6);
    m.tick();

    let spec = m.drain(6);
    assert!(
        spec.iter().any(|m| matches!(
            m,
            ServerMsg::Welcome {
                player: 6,
                hero: UNKNOWN_ENTITY,
                spectator: true,
                map_hash: 0,
                ..
            }
        )),
        "观察位 Welcome：hero=0 哨兵 + spectator 标记，实际 {spec:?}"
    );
    let snap = first_snapshot(&spec);
    // 全量口径：双方古树、双方英雄都在（无视迷雾与隐身）
    for team in 0..=1u8 {
        assert!(
            snap.entities
                .iter()
                .any(|e| e.kind == EntityKind::Ancient && e.team == team),
            "观察位应看见 {team} 队古树"
        );
        assert!(
            snap.entities
                .iter()
                .any(|e| e.kind == EntityKind::Hero && e.team == team),
            "观察位应看见 {team} 队英雄"
        );
    }
    // 无残影：全量视图下"最后所见"无从谈起
    assert!(snap.entities.iter().all(|e| !e.ghost));

    // 迷雾对照：同 tick 西队玩家 0 看不见东队古树——证明上面那条真是观察位口径
    let p0 = m.drain(0);
    let snap0 = first_snapshot(&p0);
    assert!(
        !snap0
            .entities
            .iter()
            .any(|e| e.kind == EntityKind::Ancient && e.team == 1),
        "玩家 0 的迷雾视图不该有东队古树（否则对照失效）"
    );
}

#[test]
fn observer_orders_rejected_as_not_in_match() {
    let mut m = Match::new_3v3();
    m.join_observer(6);
    // 观察位不在槽位表里：submit 的第一道闸就是"玩家不在本对局"
    let rejects = m.submit(6, &[SimOrder::Stop { unit: hero_of(0) }]);
    assert_eq!(rejects.len(), 1);
    assert_eq!(rejects[0].code(), RejectCode::NotInMatch);
}

#[test]
fn observer_receives_game_over() {
    let mut m = Match::new_3v3();
    m.join_observer(6);
    for p in 0..6u8 {
        m.drain(p);
    }
    m.drain(6); // 丢弃 Welcome
    while {
        let w = m.world();
        w.winner.is_none() && w.tick < 100_000
    } {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 观察位不在循环里 drain：GameOver 永不丢帧，攒到终局统一验收
    }
    let last = m.drain(6);
    assert!(
        last.iter().any(|m| matches!(m, ServerMsg::GameOver { .. })),
        "观察位应收到终局，实际最后一批共 {} 条",
        last.len()
    );
}
