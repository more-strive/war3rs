//! 地面物品下行（G4）会话语义：首拍整表（含空表）、同值抑制、变更重发
//! （拾取清空那拍空表到达）、重连按当前表如实重发、观察位同收。

use super::*;

/// 地面物品供给泵（三拍变表：1 表 A → 2 同 A（抑制）→ 3 空（拾取清））
struct GroundPump {
    calls: usize,
}
impl crate::Pump for GroundPump {
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        Vec::new()
    }
    fn ground_items(&mut self) -> Vec<w3proto::GroundItemEntry> {
        self.calls += 1;
        match self.calls {
            1 | 2 => vec![
                w3proto::GroundItemEntry {
                    id: 90_017,
                    code: i32::from_be_bytes(*b"rde1"),
                    x: 100,
                    y: -40,
                },
                w3proto::GroundItemEntry {
                    id: 90_018,
                    code: i32::from_be_bytes(*b"ratc"),
                    x: 5,
                    y: 6,
                },
            ],
            _ => Vec::new(),
        }
    }
}

fn ground_of(msgs: &[ServerMsg]) -> Option<Vec<w3proto::GroundItemEntry>> {
    msgs.iter().find_map(|x| match x {
        ServerMsg::GroundItems(g) => Some(g.entries.clone()),
        _ => None,
    })
}

fn ground_match() -> Match {
    let mut m = Match::new_scripted(
        Arc::new(std::sync::Mutex::new(World::empty(
            w3sim::Arena::from_cells(8, 8, vec![1; 64]),
        ))),
        Box::new(GroundPump { calls: 0 }),
    );
    for p in 0..10u8 {
        m.drain(p);
    }
    m
}

/// 首拍整表（id 序）→ 同值抑制 → 变更（清空）重发空表——快照口径
#[test]
fn ground_items_change_only_and_empty_clears() {
    let mut m = ground_match();
    m.tick();
    let t = ground_of(&m.drain(0)).expect("首拍应下整表");
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].id, 90_017, "id 序排序对拍");
    assert_eq!(t[1].id, 90_018);
    // 空表参与对拍：合成局泵空表也如实首拍下发（重连清 stale 依赖）
    m.tick();
    assert!(ground_of(&m.drain(0)).is_none(), "同值抑制");
    // 变更拍：拾取清空 → 空表到达（客户端地面层清）
    m.tick();
    let t = ground_of(&m.drain(0)).expect("变更拍应发空表");
    assert!(t.is_empty(), "空表参与对拍（清地面层）");
}

/// 广播语义：slots + 观察位同表；重连（reset_outbox 清台账）→ 当前表
/// 如实重发
#[test]
fn ground_items_broadcast_and_reconnect() {
    let mut m = ground_match();
    m.join_observer(90);
    for p in 0..10u8 {
        m.drain(p);
    }
    m.drain(90);
    m.tick();
    assert_eq!(ground_of(&m.drain(90)).expect("观察位同收").len(), 2);
    for p in 0..10u8 {
        m.drain(p);
    }
    // 重连玩家 0：台账清位 → 下拍当前表重发
    m.reset_outbox(0);
    m.tick();
    assert_eq!(ground_of(&m.drain(0)).expect("重连整表重发").len(), 2);
}
