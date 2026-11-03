//! World 行为测试：确定性、指令校验、移动/战斗、出兵、胜负、隐身语义。

use super::*;
use crate::{Kind, Order};

fn run(w: &mut World, ticks: Tick) -> Vec<SimEvent> {
    let mut ev = Vec::new();
    for _ in 0..ticks {
        ev.extend(w.step());
    }
    ev
}

#[test]
fn initial_setup() {
    let w = World::new_single_lane_3v3();
    assert_eq!(w.tick, 0);
    assert_eq!(w.entities.len(), 8); // 2 古树 + 6 英雄
    let heroes: Vec<&Entity> = w.entities.iter().filter(|e| e.kind == Kind::Hero).collect();
    assert_eq!(heroes.len(), 6);
    // 每个玩家槽位恰有一个英雄（id 分配序是实现细节，按 owner 断言）
    for slot in 0..6u8 {
        assert_eq!(
            heroes.iter().filter(|e| e.owner == Some(slot)).count(),
            1,
            "槽位 {slot} 的英雄数"
        );
    }
    // id 升序
    assert!(
        w.entities.windows(2).all(|p| p[0].id < p[1].id),
        "实体应按 id 升序"
    );
}

/// 哈希必须覆盖"待执行意图"：命令打错目标时位置与血量暂时不变，
/// 若哈希漏掉 attack/goal，录像校验会放过这类分叉
#[test]
fn hash_covers_pending_intent() {
    let mut a = World::new_single_lane_3v3();
    let mut b = World::new_single_lane_3v3();
    a.apply(Order::Attack {
        unit: 3,
        target: 2, // 东古树
    })
    .unwrap();
    b.apply(Order::Attack {
        unit: 3,
        target: 4, // 东英雄 —— 与上者位置血量此刻都还没变
    })
    .unwrap();
    // 预置条件：两者位置/血量此刻一致，只有意图不同
    assert_eq!(a.entities.len(), b.entities.len());
    assert_ne!(a.hash(), b.hash(), "attack 目标不同，哈希必须不同");

    // None 与 Some(0) 不能撞价
    let mut c = World::new_single_lane_3v3();
    let mut d = World::new_single_lane_3v3();
    c.apply(Order::Stop { unit: 3 }).unwrap();
    d.entities[2].attack = Some(0);
    assert_ne!(c.hash(), d.hash(), "None 与 Some(0) 必须可区分");
    let _ = d.step();
}

#[test]
fn determinism_same_commands_same_hash() {
    let mut a = World::new_single_lane_3v3();
    let mut b = World::new_single_lane_3v3();
    let cmds = |w: &mut World| {
        // 玩家 0 的英雄（id 3）前压，玩家 3 的英雄（id 6）也前压
        w.apply(Order::Move {
            unit: 3,
            x: 1500.0,
            y: 1024.0,
        })
        .unwrap();
        w.apply(Order::Move {
            unit: 6,
            x: 700.0,
            y: 1024.0,
        })
        .unwrap();
    };
    cmds(&mut a);
    cmds(&mut b);
    for t in 1..=600 {
        a.step();
        b.step();
        assert_eq!(a.hash(), b.hash(), "tick {t} 哈希漂移");
    }
}

#[test]
fn apply_validates() {
    let mut w = World::new_single_lane_3v3();
    assert_eq!(
        w.apply(Order::Move {
            unit: 99,
            x: 0.0,
            y: 0.0
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert_eq!(
        w.apply(Order::Move {
            unit: 3,
            x: 99999.0,
            y: 0.0
        }),
        Err(ApplyError::OutOfBounds)
    );
    // 攻击不存在的目标：指令接受但目标清空（对局中目标可能已死）
    w.apply(Order::Attack {
        unit: 3,
        target: 99,
    })
    .unwrap();
    assert!(w.entity(3).unwrap().attack.is_none());
}

#[test]
fn movement_stops_at_wall_and_reaches_goal() {
    let mut w = World::new_single_lane_3v3();
    // 英雄（speed 15/t）沿兵线走 1024 单位
    w.apply(Order::Move {
        unit: 3,
        x: 1344.0,
        y: 1024.0,
    })
    .unwrap();
    for _ in 0..200 {
        w.step();
    }
    let e = w.entity(3).unwrap();
    assert_eq!((e.x, e.y), (1344.0, 1024.0), "应精确到点");
    // 朝墙（森林）走：应停在兵线南缘且 goal 清空
    w.apply(Order::Move {
        unit: 3,
        x: 1344.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..300 {
        w.step();
    }
    let e = w.entity(3).unwrap();
    assert!(
        (896.0..912.0).contains(&e.y),
        "应停在兵线南缘（y≈896），实际 y={}",
        e.y
    );
    assert!(e.goal.is_none(), "撞墙应清空 goal");
}

#[test]
fn creeps_spawn_and_clash() {
    let mut w = World::new_single_lane_3v3();
    // 出生点相距 1536，相向合速 22 u/tick → 接战约 70 tick 后；跑 75 tick 留余量
    let ev = run(&mut w, FIRST_WAVE + 75);
    let melee: Vec<&Entity> = w
        .entities
        .iter()
        .filter(|e| e.kind == Kind::Melee)
        .collect();
    assert_eq!(melee.len(), WAVE_SIZE * 2, "首波兵应到位");
    assert!(
        ev.iter().any(|e| matches!(e, SimEvent::Damage { .. })),
        "首波兵应已交火"
    );
}

#[test]
fn game_ends_when_ancient_falls() {
    // 无英雄干扰：让小兵互砍太慢——直接命令西队三英雄（3/5/7，东西交错分配）冲东古树
    let mut w = World::new_single_lane_3v3();
    for uid in [3, 5, 7] {
        w.apply(Order::Attack {
            unit: uid,
            target: 2, // 东古树
        })
        .unwrap();
    }
    let ev = run(&mut w, 20_000);
    assert_eq!(w.winner, Some(0), "西队应拆掉东古树");
    assert!(
        ev.iter()
            .any(|e| matches!(e, SimEvent::Died { unit: 2, .. })),
        "东古树应有死亡事件"
    );
    // 胜负已定后世界冻结
    let h = w.hash();
    w.step();
    assert_eq!(h, w.hash());
}

/// 影袭者（每队 3 号英雄）出生即永隐，双方镜像对称；其余单位不隐身。
/// 隐身位进哈希：翻转必须可分辨，否则"谁能看见谁"的变化从录像校验里漏掉
#[test]
fn strikers_spawn_invisible_and_hash_covers_the_bit() {
    let w = World::new_single_lane_3v3();
    let inv: Vec<EntityId> = w
        .entities
        .iter()
        .filter(|e| e.invisible)
        .map(|e| e.id)
        .collect();
    assert_eq!(inv, vec![7, 8], "西 7 / 东 8 两位影袭者，别的不隐身");

    let mut b = World::new_single_lane_3v3();
    b.entity_mut(3).unwrap().invisible = true;
    let a = World::new_single_lane_3v3();
    assert_ne!(a.hash(), b.hash(), "隐身位必须进哈希");
}

/// 小兵没有真视：隐身英雄贴脸也不进索敌（对照：同距离下可见英雄立刻被咬）
#[test]
fn creeps_do_not_aggro_invisible_units() {
    let mut w = World::new_single_lane_3v3();
    run(&mut w, FIRST_WAVE + 1); // 快进到首波兵在场
    let full = def(Kind::Hero).max_hp;
    // 西影袭者 7 传送到东小兵身旁 20 单位（远小于索敌 500 / 射程 40）
    let (cx, cy) = w
        .entities
        .iter()
        .find(|e| e.kind == Kind::Melee && e.team == 1)
        .map(|e| (e.x, e.y))
        .unwrap();
    {
        let h = w.entity_mut(7).unwrap();
        h.x = cx + 20.0;
        h.y = cy;
    }
    run(&mut w, 5);
    assert_eq!(w.entity(7).unwrap().hp, full, "隐身贴脸不应挨打");

    // 对照组：同位置关掉隐身，5 tick 内必被咬掉血
    w.entity_mut(7).unwrap().invisible = false;
    run(&mut w, 5);
    assert!(
        w.entity(7).unwrap().hp < full,
        "可见目标在同距离应被索敌攻击"
    );
}
