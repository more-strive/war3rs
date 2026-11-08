//! 破坏物下行（轨道⑪ G3 下行腿）会话语义：首见整表、杀树增量、
//! 静止拍零流量、重连整表按当前位重建、空世界抑制、观察位同收。

use super::*;

/// 空泵：世界零推进（脚本行为不在本测族面；树死经 `world_mut` 直杀）
struct StillPump;
impl crate::Pump for StillPump {
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        Vec::new()
    }
}

/// 两棵树的小世界（10 槽脚本局；遮占位 false——寻路面不在本测族）
fn world_with_trees() -> Arc<Mutex<World>> {
    let mut world = World::empty(w3sim::Arena::from_cells(8, 8, vec![1; 64]));
    world.seed_destructibles([
        w3sim::DestructibleSeed {
            kind: *b"ATtr",
            variation: 0,
            x: 100.0,
            y: 100.0,
            z: 0.0,
            hp: 50,
            blocks_path: false,
            is_tree: true,
        },
        w3sim::DestructibleSeed {
            kind: *b"NTtw",
            variation: 1,
            x: 132.0,
            y: 100.0,
            z: 0.0,
            hp: 50,
            blocks_path: false,
            is_tree: true,
        },
    ]);
    Arc::new(std::sync::Mutex::new(world))
}

fn table_of(msgs: &[ServerMsg]) -> Option<Vec<w3proto::DestructibleEntry>> {
    msgs.iter().find_map(|x| match x {
        ServerMsg::Destructables(d) => Some(d.entries.clone()),
        _ => None,
    })
}

/// 死亡增量提取（空 killed 判 None——单 delta 合流后半边可为空）
fn delta_of(msgs: &[ServerMsg]) -> Option<Vec<u32>> {
    msgs.iter().find_map(|x| match x {
        ServerMsg::DestructableDelta(k) => Some(k.killed.clone()).filter(|v| !v.is_empty()),
        _ => None,
    })
}

/// 出生增量提取（空 born 判 None——单 delta 合流后半边可为空）
fn born_of(msgs: &[ServerMsg]) -> Option<Vec<w3proto::DestructibleEntry>> {
    msgs.iter().find_map(|x| match x {
        ServerMsg::DestructableDelta(k) => Some(k.born.clone()).filter(|v| !v.is_empty()),
        _ => None,
    })
}

/// 首见整表 → 杀树增量 → 静止拍零流量（全员广播序）
#[test]
fn static_table_then_kill_delta_then_quiet() {
    let mut m = Match::new_scripted(world_with_trees(), Box::new(StillPump));
    for p in 0..10u8 {
        m.drain(p);
    }
    m.tick();
    let table = table_of(&m.drain(0)).expect("首拍应下整表");
    assert_eq!(table.len(), 2);
    assert_eq!(table[0].id, 0, "种子序 = id 序");
    assert_eq!(
        table[0].kind,
        i32::from_be_bytes(*b"ATtr"),
        "4CC 位型 BE 序即 ASCII 序"
    );
    assert_eq!(table[0].x, 100, "位置量化");
    assert!(table.iter().all(|e| e.alive));
    // 广播语义：每个槽同表（缓存台账各自建）
    for p in 1..10u8 {
        assert_eq!(table_of(&m.drain(p)).expect("槽应同收整表").len(), 2);
    }
    // 静止拍：整表/增量零流量（变更才发）
    m.tick();
    for p in 0..10u8 {
        let d = m.drain(p);
        assert!(
            table_of(&d).is_none() && delta_of(&d).is_none(),
            "静止拍零破坏物流量（槽 {p}）"
        );
    }
    // 杀树 0：下一拍增量 id 序到全员
    assert!(m.world_mut().kill_destructible(0));
    m.tick();
    for p in 0..10u8 {
        assert_eq!(delta_of(&m.drain(p)).expect("死亡增量"), vec![0]);
    }
    // 再静止拍：已告知死者不重报
    m.tick();
    for p in 0..10u8 {
        assert!(delta_of(&m.drain(p)).is_none(), "台账差分不重报（槽 {p}）");
    }
}

/// 重连：`reset_outbox` 清台账 → 下一拍整表按当前存活位重建（死位如实），
/// 其后差分只报新死者
#[test]
fn reconnect_resends_table_with_current_alive_bits() {
    let mut m = Match::new_scripted(world_with_trees(), Box::new(StillPump));
    for p in 0..10u8 {
        m.drain(p);
    }
    m.tick();
    let _ = m.drain(0);
    assert!(m.world_mut().kill_destructible(1));
    m.tick();
    assert_eq!(delta_of(&m.drain(0)).expect("死亡增量"), vec![1]);
    // 重连（0 号槽）：台账清位后整表重发，树 1 带死位
    m.reset_outbox(0);
    m.tick();
    let table = table_of(&m.drain(0)).expect("重连应下整表");
    assert_eq!(table.len(), 2);
    assert!(!table[1].alive && table[1].hp == 0, "死位如实重建");
    assert!(table[0].alive);
    assert!(delta_of(&m.drain(0)).is_none(), "整表已含死位，无重复增量");
    // 重连后的静止拍：不再发
    m.tick();
    let d = m.drain(0);
    assert!(table_of(&d).is_none() && delta_of(&d).is_none());
}

/// 出生增量（建树下行腿）：脚本建树 → 单 delta born 条目到全员 → 静止
/// 拍零流量（台账差分不重报）→ 杀出生树 → killed 增量照常
#[test]
fn spawn_born_delta_then_quiet_then_kill() {
    let mut m = Match::new_scripted(world_with_trees(), Box::new(StillPump));
    for p in 0..10u8 {
        m.drain(p);
    }
    m.tick();
    let _ = table_of(&m.drain(0)).expect("首拍整表");
    // 静态种子不入 born 集：整表拍后静止拍零流量
    m.tick();
    for p in 0..10u8 {
        let d = m.drain(p);
        assert!(born_of(&d).is_none(), "静态种子不报出生（槽 {p}）");
    }
    // 脚本建树（B005 Sprout 同型）：born 台账差分 → 单 delta 合流
    let born_id = m.world_mut().spawn_destructible(w3sim::DestructibleSeed {
        kind: *b"B005",
        variation: 0,
        x: 164.0,
        y: 100.0,
        z: 0.0,
        hp: 50,
        blocks_path: false,
        is_tree: true,
    });
    assert_eq!(born_id, 2, "出生 id = 表尾索引（种子 2 条）");
    m.tick();
    for p in 0..10u8 {
        let born = born_of(&m.drain(p)).expect("出生增量（槽 {p}）");
        assert_eq!(born.len(), 1);
        let e = born[0];
        assert_eq!(e.id, 2);
        assert_eq!(e.kind, i32::from_be_bytes(*b"B005"), "4CC 位型");
        assert_eq!(e.hp, 50);
        assert!(e.alive, "出生树活位");
        assert!(delta_of(&m.drain(p)).is_none(), "同拍无死者（槽 {p}）");
    }
    // 静止拍：已告知出生者不重报
    m.tick();
    for p in 0..10u8 {
        let d = m.drain(p);
        assert!(
            born_of(&d).is_none() && delta_of(&d).is_none(),
            "台账差分（槽 {p}）"
        );
    }
    // 杀出生树：死亡增量照常（出生集与死亡集独立刻画全周期）
    assert!(m.world_mut().kill_destructible(2));
    m.tick();
    for p in 0..10u8 {
        let d = m.drain(p);
        assert_eq!(delta_of(&d).expect("出生树死亡增量"), vec![2]);
        assert!(born_of(&d).is_none());
    }
}

/// 重连整表含出生树：reset_outbox 清双台账 → 整表按当前位重建（含出生
/// 树如实），无重复出生增量
#[test]
fn reconnect_table_includes_born_trees() {
    let mut m = Match::new_scripted(world_with_trees(), Box::new(StillPump));
    for p in 0..10u8 {
        m.drain(p);
    }
    m.tick();
    let _ = m.drain(0);
    m.world_mut().spawn_destructible(w3sim::DestructibleSeed {
        kind: *b"B005",
        variation: 0,
        x: 164.0,
        y: 100.0,
        z: 0.0,
        hp: 50,
        blocks_path: false,
        is_tree: true,
    });
    m.tick();
    assert_eq!(born_of(&m.drain(0)).expect("出生增量").len(), 1);
    // 重连：双台账清位 → 整表按当前位重建含出生树（3 条）
    m.reset_outbox(0);
    m.tick();
    let table = table_of(&m.drain(0)).expect("重连整表");
    assert_eq!(table.len(), 3, "出生树入整表");
    assert_eq!(table[2].kind, i32::from_be_bytes(*b"B005"));
    assert!(table[2].alive);
    assert!(
        born_of(&m.drain(0)).is_none() && delta_of(&m.drain(0)).is_none(),
        "整表已含出生树，无重复增量"
    );
}

/// 空世界零破坏物：不发空册（客户端缺省空表同语义——合成局零流量）
#[test]
fn empty_world_suppresses_destructables() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    m.tick();
    for p in 0..6u8 {
        let d = m.drain(p);
        assert!(
            d.iter().all(|x| !matches!(
                x,
                ServerMsg::Destructables(_) | ServerMsg::DestructableDelta(_)
            )),
            "空世界不发空册（槽 {p}）"
        );
    }
}

/// 观察位同收（树全可见——广播语义无玩家归属）：整表与增量照常
#[test]
fn observer_receives_table_and_deltas() {
    let mut m = Match::new_scripted(world_with_trees(), Box::new(StillPump));
    m.join_observer(90); // 观察位 id 不与 10 槽重叠
    for p in 0..10u8 {
        m.drain(p);
    }
    m.drain(90);
    m.tick();
    assert_eq!(table_of(&m.drain(90)).expect("观察位应收整表").len(), 2);
    assert!(m.world_mut().kill_destructible(0));
    m.tick();
    assert_eq!(delta_of(&m.drain(90)).expect("观察位应收增量"), vec![0]);
}
