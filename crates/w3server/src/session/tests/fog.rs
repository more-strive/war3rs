//! 迷雾/残影/隐身语义测试：走完整 Match 编排（submit → tick → drain），
//! 断言"下发的每个字节都符合可见性语义"。

use super::*;
use crate::verify_snapshot_visibility;
use w3sim::Order as SO;

#[test]
fn visibility_filter_hides_far_enemies() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let pre0 = m.visible_ids(0);
    let pre1 = m.visible_ids(1);
    m.tick();
    // 西队玩家 0：开局只见己方（3 英雄 + 古树 id 1）；敌方一切不可见
    let msgs = m.drain(0);
    let ServerMsg::Snapshot(s) = &msgs[0] else {
        panic!("应下发快照，实际 {msgs:?}")
    };
    let ids: Vec<EntityId> = s.entities.iter().map(|e| e.id).collect();
    assert!(!ids.contains(&2), "东古树开局不可见（距离 > 视野）");
    assert!(!ids.contains(&6), "东英雄开局不可见");
    assert!(ids.contains(&1) && ids.contains(&3), "己方恒可见");
    let vis0 = m.visible_ids(0); // 先算（Mutex 不可重入：实参里不得再调 m）
    verify_snapshot_visibility(&m.world(), 0, &pre0, &vis0, s).unwrap();

    // 东队玩家 3 对称：看不到西古树（id 1）
    let msgs = m.drain(3);
    let ServerMsg::Snapshot(s) = &msgs[0] else {
        panic!("应下发快照")
    };
    let ids: Vec<EntityId> = s.entities.iter().map(|e| e.id).collect();
    assert!(!ids.contains(&1));
    assert!(ids.contains(&2));
    let vis1 = m.visible_ids(1);
    verify_snapshot_visibility(&m.world(), 1, &pre1, &vis1, s).unwrap();
}

#[test]
fn enemy_becomes_visible_when_in_range() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 西英雄（id 3）直接空降到东英雄（id 6）旁边 300 单位处 → 应互相可见
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x = 1728.0 - 300.0;
    let pre0 = m.visible_ids(0);
    m.tick();
    let msgs = m.drain(0);
    let ServerMsg::Snapshot(s) = &msgs[0] else {
        panic!("应下发快照")
    };
    assert!(s.entities.iter().any(|e| e.id == 6), "进入视野的敌人应可见");
    let vis0 = m.visible_ids(0); // 先算（Mutex 不可重入：实参里不得再调 m）
    verify_snapshot_visibility(&m.world(), 0, &pre0, &vis0, s).unwrap();
}

/// 残影生命周期：实见 → 走出视野成影（冻结、不 removed）→ 再照亮（实况覆盖）
#[test]
fn ghost_freezes_while_hidden_and_revives_on_re_vision() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 西英雄 3 空降到东古树旁（顺带照亮东英雄 4/6；影袭者 8 是隐身单位，
    // 普通视野照不见——它从一开始就不在画面里，也永远不会出现在 removed）
    {
        let mut w = m.world_mut();
        let h = w.entities.iter_mut().find(|e| e.id == 3).unwrap();
        h.x = 1920.0 - 200.0;
        h.y = 1024.0;
    }
    m.tick(); // tick 1：关键帧（此刻东古树与东英雄 4/6 以实见入画；8 隐身不入画）
    let first = m.drain(0);
    let Some(ServerMsg::Snapshot(s1)) = first.first() else {
        panic!("tick 1 应为关键帧，实际 {first:?}")
    };
    assert!(
        !s1.entities.iter().any(|e| e.id == 8),
        "隐身的东影袭者即使在英雄 3 视野内也不得入画"
    );
    // 撤出视野（英雄 3 到 x=320：距东古树 1600 > 1200；其余己方哨兵也照不到）
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x -= 1400.0;
    m.tick(); // tick 2：建筑成影，单位直接 removed
    let msgs = m.drain(0);
    let Some(ServerMsg::Delta(d)) = msgs.first() else {
        panic!("tick 2 应为增量帧，实际 {msgs:?}");
    };
    let ghost = d
        .upsert
        .iter()
        .find(|e| e.id == 2)
        .expect("东古树应以残影形态出现在增量里");
    assert!(ghost.ghost, "走出视野的建筑应转为残影");
    assert!(!d.removed.contains(&2), "建筑成影后不得再发 removed");
    assert_eq!(ghost.hp, 2000, "残影冻结在最后实见的状态");
    assert!(
        d.removed.contains(&4) && d.removed.contains(&6),
        "单位走出视野应直接 removed（无残影），实际 removed={:?}",
        d.removed
    );
    assert!(
        !d.removed.contains(&8),
        "隐身的影袭者从未入画，不该有 removed（它根本不在已知集合里）"
    );

    // 雾中掉血（模拟雾中被拆）：残影必须一字不刷新，且静默期一帧都不发
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 2)
        .unwrap()
        .hp = 777;
    let mut quiet = 0;
    for _ in 0..20 {
        m.tick();
        quiet += m.drain(0).len();
    }
    assert_eq!(quiet, 0, "全场静止（含冻结残影）不该有任何帧");
    let view = m.visible_state(0);
    let frozen = view.get(&2).expect("残影应留在可见状态里");
    assert!(frozen.ghost);
    assert_eq!(frozen.hp, 2000, "雾中的实况 777 不得渗进残影");

    // 回去照亮：实况覆盖残影
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x += 1400.0;
    m.tick();
    let msgs = m.drain(0);
    let seen = msgs.iter().find_map(|x| match x {
        ServerMsg::Delta(d) => d.upsert.iter().find(|e| e.id == 2).map(|e| (e.ghost, e.hp)),
        _ => None,
    });
    assert_eq!(seen, Some((false, 777)), "重新照亮应以实况覆盖残影");
}

/// 雾中消亡的建筑：残影一直留到原址再次被照亮为止（过期情报是特性不是 bug）
#[test]
fn ghost_of_dead_building_lingers_until_spot_relit() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    {
        let mut w = m.world_mut();
        let h = w.entities.iter_mut().find(|e| e.id == 3).unwrap();
        h.x = 1920.0 - 200.0;
        h.y = 1024.0;
    }
    m.tick();
    m.drain(0);
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x -= 1400.0;
    m.tick(); // 成影
    m.drain(0);
    // 直接把东古树移出世界（绕过胜负判定，只测台账语义：等价于雾中被拆）
    m.world_mut().entities.retain(|e| e.id != 2);
    m.tick();
    let msgs = m.drain(0);
    for msg in &msgs {
        if let ServerMsg::Delta(d) = msg {
            assert!(
                !d.removed.contains(&2),
                "原址未被照亮前，雾中消亡的建筑残影不得消失"
            );
        }
    }
    assert!(m.visible_state(0).contains_key(&2), "残影应留在下发口径里");
    // 英雄回访原址 → 残影被清除（"那里曾有建筑"的记忆到此更新）
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x += 1400.0;
    m.tick();
    let msgs = m.drain(0);
    let removed = msgs.iter().any(|x| match x {
        ServerMsg::Delta(d) => d.removed.contains(&2),
        _ => false,
    });
    assert!(removed, "照亮原址后残影应被 removed");
    assert!(!m.visible_state(0).contains_key(&2));
}

/// 回归：Died 事件必须真的送达（历史 bug —— post 世界 + pre 下标错位导致全部被吞）
#[test]
fn died_event_reaches_client() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 把西英雄 3 挪到东英雄 4 身边，并把 4 的血压到一刀可杀
    {
        let mut w = m.world_mut();
        let (x, y) = w.entity(4).map(|e| (e.x, e.y)).unwrap();
        let h = w.entities.iter_mut().find(|e| e.id == 3).unwrap();
        h.x = x - 100.0;
        h.y = y;
        w.entities.iter_mut().find(|e| e.id == 4).unwrap().hp = 10;
    }
    let pre0 = m.visible_ids(0);
    assert!(pre0.contains(&4), "贴身敌人应在视野内");

    let mut died: Vec<(EntityId, Option<EntityId>)> = Vec::new();
    for _ in 0..60 {
        m.submit(0, &[SO::Attack { unit: 3, target: 4 }]);
        m.tick();
        // 首帧关键帧、后续是增量：两种形态都要看
        for msg in m.drain(0) {
            let events = match msg {
                ServerMsg::Snapshot(s) => s.events,
                ServerMsg::Delta(d) => d.events,
                _ => continue,
            };
            for ev in events {
                if let GameEvent::Died { unit, killer } = ev {
                    died.push((unit, killer));
                }
            }
        }
        if !died.is_empty() {
            break;
        }
    }
    assert_eq!(died, vec![(4, Some(3))], "应收到东英雄阵亡且凶手是西英雄 3");
}

/// 隐身/真视的可见性语义：影袭者站在敌方普通视野圈内也隐形，
/// 只有进真视圈（v0 = 己方古树 700）才现形；己方永远看得见自己的影袭者
#[test]
fn invisible_hero_needs_true_sight_to_be_seen() {
    let mut m = Match::new_3v3();
    // 西英雄 3 挪到中线，把东影袭者 8 放它身旁：在视野 1200 内、
    // 但距西古树 >700（真视外）——"眼皮底下也看不见"正是要验的语义
    super::tp(&mut m, 3, 900.0, 1024.0);
    super::tp(&mut m, 8, 950.0, 1024.0);
    let vis = m.visible_ids(0);
    assert!(vis.contains(&3), "前提：西英雄 3 在自己视野内");
    assert!(!vis.contains(&8), "隐身单位在普通视野内也不可见");
    assert!(m.visible_ids(1).contains(&8), "己方恒可见自己的影袭者");

    // 贴到西古树（(128,1024) 真视 700 内）→ 现形
    super::tp(&mut m, 8, 228.0, 1024.0);
    assert!(m.visible_ids(0).contains(&8), "真视圈内隐身单位应现形");
}

/// 攻击指令的目标闸：隐身 / 雾外 / 不存在的 id **同码**拒（UnseenTarget）——
/// 区分它们就是给改包客户端递 id 探测器。真视现形后同一目标立即放行
#[test]
fn attack_orders_require_visible_target() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 雾外：东英雄 4 在地图对面
    let r = m.submit(0, &[SO::Attack { unit: 3, target: 4 }]);
    assert!(
        matches!(r.as_slice(), [Reject::UnseenTarget(4)]),
        "雾外目标应拒，实际 {r:?}"
    );
    // 隐身：东影袭者 8（此刻在东半场，本就在雾外，但语义走的是隐身位）
    let r = m.submit(0, &[SO::Attack { unit: 3, target: 8 }]);
    assert!(
        matches!(r.as_slice(), [Reject::UnseenTarget(8)]),
        "隐身目标应拒，实际 {r:?}"
    );
    // 不存在：同一个码，不给"这个 id 是否存在"的探测口
    let r = m.submit(
        0,
        &[SO::Attack {
            unit: 3,
            target: 999,
        }],
    );
    assert!(
        matches!(r.as_slice(), [Reject::UnseenTarget(999)]),
        "不存在目标应与不可见同码，实际 {r:?}"
    );
    // Move 吃的是公开坐标，不受目标闸约束
    assert!(m
        .submit(
            0,
            &[SO::Move {
                unit: 3,
                x: 300.0,
                y: 1024.0
            }]
        )
        .is_empty());
    // 真视现形 → 同一目标立刻可打
    super::tp(&mut m, 8, 228.0, 1024.0);
    assert!(
        m.submit(0, &[SO::Attack { unit: 3, target: 8 }]).is_empty(),
        "真视现形后应放行"
    );
}

/// 破隐交互（3.8 v1）：隐身单位出手攻击 → 破隐窗口内对敌可见
/// （UnseenTarget 闸随之放行）；重隐计时归零 → 重新不可见且同码拒
#[test]
fn attacking_reveals_invisible_unit_until_recloak() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 西英雄 3 与东影袭者 8 贴身互殴位（双方射程内）
    super::tp(&mut m, 3, 900.0, 1024.0);
    super::tp(&mut m, 8, 950.0, 1024.0);
    assert!(!m.visible_ids(0).contains(&8), "前提：隐身不可见");
    // 东影袭者攻击西英雄 3：即时近战画像 → 出手破隐
    let r = m.submit(5, &[SO::Attack { unit: 8, target: 3 }]);
    assert!(
        r.is_empty(),
        "己方目标（对东队而言 8 自己出手）不应被拒：{r:?}"
    );
    let mut revealed = false;
    for _ in 0..6 {
        m.tick();
        if m.visible_ids(0).contains(&8) {
            revealed = true;
            break;
        }
    }
    assert!(revealed, "出手后破隐窗口内应可见");
    // 可见窗口内：西队的攻击指令对 8 放行（不再是 UnseenTarget）
    let r = m.submit(0, &[SO::Attack { unit: 3, target: 8 }]);
    assert!(r.is_empty(), "破隐窗口内目标应放行：{r:?}");
    // 等重隐计时归零（20 tick + 余量；期间 8 不再出手——BAT 35 > 窗口）
    for _ in 0..w3sim::CLOAK_FADE_TICKS + 6 {
        m.tick();
    }
    assert!(!m.visible_ids(0).contains(&8), "重隐后应回到不可见");
    let r = m.submit(0, &[SO::Attack { unit: 3, target: 8 }]);
    assert!(
        matches!(r.as_slice(), [Reject::UnseenTarget(8)]),
        "重隐后应同码拒：{r:?}"
    );
}

/// 施法共享攻击的目标闸：雾外 / 隐身 / 不存在的 id **同码**拒。
/// 漏掉这道闸的后果与攻击完全相同——改包客户端拿一串 id 逐个试施法，
/// "能不能对雾里的它放出技能"就成了一台免费隐身探测器
#[test]
fn cast_orders_share_the_attack_target_gate() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let cast_at = |target| SO::Cast {
        unit: 3,
        ability: i32::from_le_bytes(*b"AHtb"),
        level: 1,
        target: Some(target),
        x: 0.0,
        y: 0.0,
    };
    // 雾外（东英雄 4 在地图对面）
    let r = m.submit(0, &[cast_at(4)]);
    assert!(
        matches!(r.as_slice(), [Reject::UnseenTarget(4)]),
        "雾外施法目标应拒，实际 {r:?}"
    );
    // 不存在：同一个码
    let r = m.submit(0, &[cast_at(999)]);
    assert!(
        matches!(r.as_slice(), [Reject::UnseenTarget(999)]),
        "不存在目标应与不可见同码，实际 {r:?}"
    );
    // 己方目标恒可见（受理层放行；执行层五闸另算）
    assert!(
        m.submit(0, &[cast_at(3)]).is_empty(),
        "己方目标不该吃目标闸"
    );
    // 点施法无目标，不吃目标闸（坐标是公开信息）
    assert!(m
        .submit(
            0,
            &[SO::Cast {
                unit: 3,
                ability: i32::from_le_bytes(*b"AHbz"),
                level: 1,
                target: None,
                x: 1200.0,
                y: 1024.0,
            }]
        )
        .is_empty());
}
