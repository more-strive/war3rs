//! Match 会话机制测试：受理/定序/配额/生效期拒绝/错峰/队列上限/增量语义。
//! 迷雾与残影语义见 `fog.rs`，录像见 `replay.rs`（都是本模块的子模块，
//! 以便访问 Match 的私有字段做篡改类测试）。

use super::*;
use crate::bots;
use crate::wire::Reject;
use crate::{MAX_ORDERS_PER_TICK, UNKNOWN_ENTITY};
use w3proto::Snapshot;
use w3sim::Order as SO;

mod authority;
mod chat;
mod delay;
mod fog;
mod latejoin;
mod observer;
mod replay;

/// 某玩家的英雄 id（英雄 id 是东西交替分配的，不能靠 slot + 3 推算）
fn hero_of(player: PlayerId) -> EntityId {
    Match::new_3v3()
        .slot_of(player)
        .unwrap_or_else(|| panic!("玩家 {player} 应有槽位"))
        .hero
}

/// 测试辅助：直接空降实体（改世界会断录像对应关系——replay::tampering 测试钉的就是它）
fn tp(m: &mut Match, id: EntityId, x: f32, y: f32) {
    let mut world = m.world_mut();
    let e = world
        .entities
        .iter_mut()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("实体 {id} 应存在"));
    e.x = x;
    e.y = y;
}

/// 跑完一整局并导出录像（测试与 CLI 共用的编排）
fn play_to_end(max_ticks: u32) -> Match {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    while {
        let w = m.world();
        w.winner.is_none() && w.tick < max_ticks
    } {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            assert!(m.submit(p, &[o]).is_empty(), "机器人指令不该被拒");
        }
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    m
}

#[test]
fn welcome_and_ownership() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        let msgs = m.drain(p);
        assert_eq!(msgs.len(), 1, "开局应只有 Welcome");
        assert!(matches!(msgs[0], ServerMsg::Welcome { player, .. } if player == p));
    }
    // 玩家 0 不能指挥东队英雄（id 4，owner=玩家 3）
    let rejects = m.submit(
        0,
        &[SO::Move {
            unit: 4,
            x: 100.0,
            y: 100.0,
        }],
    );
    assert_eq!(rejects, vec![Reject::NotYourUnit(4)]);
    // 也不能指挥小兵/古树（无主单位：报"不存在"比报"不是你的"更准确，
    // 因为所有权压根无从查起）
    let rejects = m.submit(0, &[SO::Stop { unit: 1 }]);
    assert_eq!(rejects, vec![Reject::NoSuchUnit(1)]);
    // 未知玩家
    let rejects = m.submit(9, &[SO::Stop { unit: 3 }]);
    assert_eq!(rejects, vec![Reject::NoSuchPlayer(9)]);
    // 自己的英雄可以
    assert!(m
        .submit(
            0,
            &[SO::Move {
                unit: 3,
                x: 100.0,
                y: 100.0
            }]
        )
        .is_empty());
    // 命令先入队，tick 边界才生效并进录像
    assert_eq!(m.pending_batches(), 1, "命令应排在 tick 边界，不立即生效");
    assert_eq!(m.replay().len(), 0);
    m.tick();
    assert_eq!(m.replay().len(), 1, "生效后进录像");
    assert_eq!(m.pending_batches(), 0);
}

/// 定序契约：seq 必须严格递增，重复/倒退整批拒
#[test]
fn stale_seq_is_rejected() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let o = SO::Stop { unit: 3 };
    assert!(m.submit_seq(0, 5, &[o]).is_empty());
    assert_eq!(
        m.submit_seq(0, 5, &[o]),
        vec![Reject::StaleSeq { got: 5, last: 5 }],
        "同一 seq 重放必须被拒"
    );
    assert_eq!(
        m.submit_seq(0, 3, &[o]),
        vec![Reject::StaleSeq { got: 3, last: 5 }],
        "倒序 seq 必须被拒"
    );
    assert!(m.submit_seq(0, 6, &[o]).is_empty(), "递增 seq 正常接受");
    // 每个玩家独立计数：玩家 3 的 seq 1 不受玩家 0 影响
    // （英雄 id 不是 slot+3：东西队交替分配，一律查 Slot.hero）
    let h3 = m.slot_of(3).unwrap().hero;
    assert!(m.submit_seq(3, 1, &[SO::Stop { unit: h3 }]).is_empty());

    // 重连：seq 从 1 重新开始必须能通过（否则重连者的命令全被判过期）
    m.reset_outbox(0);
    assert!(m.submit_seq(0, 1, &[o]).is_empty(), "重连后 seq 归零");
}

/// 同一批命令，提交顺序不同 → 世界必须一致（定序只认 (player, seq)）
#[test]
fn order_budget_blocks_flood() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let h = hero_of(0);
    let o = SO::Stop { unit: h };
    // 配额内：逐批塞满
    for seq in 1..=MAX_ORDERS_PER_TICK as u64 {
        assert!(m.submit_seq(0, seq, &[o]).is_empty(), "第 {seq} 条应被接受");
    }
    // 超一条也不行（含已排队的）
    assert_eq!(
        m.submit_seq(0, MAX_ORDERS_PER_TICK as u64 + 1, &[o]),
        vec![Reject::OrderBudget {
            cap: MAX_ORDERS_PER_TICK
        }]
    );
    // 单批超限同样整批拒
    m.tick();
    let over = vec![o; MAX_ORDERS_PER_TICK + 1];
    assert_eq!(
        m.submit_seq(0, MAX_ORDERS_PER_TICK as u64 + 2, &over),
        vec![Reject::OrderBudget {
            cap: MAX_ORDERS_PER_TICK
        }]
    );
}

/// 同一批命令，提交顺序不同 → 世界必须一致（定序只认 (player, seq)）
#[test]
fn submit_order_across_players_does_not_change_outcome() {
    let mk = || {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        m
    };
    let (o0, o3) = (
        SO::Move {
            unit: hero_of(0),
            x: 1500.0,
            y: 700.0,
        },
        SO::Move {
            unit: hero_of(3),
            x: 1900.0,
            y: 700.0,
        },
    );
    let mut a = mk();
    a.submit(0, &[o0]);
    a.submit(3, &[o3]);
    let mut b = mk();
    b.submit(3, &[o3]);
    b.submit(0, &[o0]);
    for _ in 0..20 {
        a.tick();
        b.tick();
    }
    assert_eq!(a.world().hash(), b.world().hash(), "提交顺序不得影响世界");
    assert_eq!(a.replay().len(), b.replay().len());
    assert_eq!(a.replay(), b.replay(), "录像顺序也必须一致");
}

/// 生效期拒绝走独立通道：不 panic、不污染录像，计数可查
#[test]
fn apply_error_is_recorded_separately() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 坐标越界：所有权这关是过的（单位是自己的），生效时被模拟层拒
    let rejects = m.submit(
        0,
        &[SO::Move {
            unit: hero_of(0),
            x: -50_000.0,
            y: -50_000.0,
        }],
    );
    assert!(rejects.is_empty(), "所有权这关是过的");
    m.tick();
    assert_eq!(m.apply_error_count(), 1);
    assert_eq!(m.apply_errors().len(), 1);
    assert_eq!(m.apply_errors()[0].1, 0);
    assert!(m.replay().is_empty(), "被拒命令不进录像");
    assert_eq!(m.take_apply_errors().len(), 1);
    assert_eq!(m.apply_errors().len(), 0);
    assert_eq!(m.apply_error_count(), 1, "取走明细不归零计数");
}

/// 关键帧错峰：热身之后同一 tick 不出现两个玩家同时收全量
#[test]
fn keyframes_are_staggered() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let mut per_tick: BTreeMap<Tick, Vec<PlayerId>> = BTreeMap::new();
    for _ in 0..crate::KEYFRAME_INTERVAL * 2 {
        m.tick();
        for p in 0..6u8 {
            let keyframe = m
                .drain(p)
                .iter()
                .any(|x| matches!(x, ServerMsg::Snapshot(_)));
            if keyframe {
                per_tick.entry(m.world().tick).or_default().push(p);
            }
        }
    }
    // 开局每人一帧关键帧（needs_keyframe 初始为真），之后必须错开
    let burst: Vec<&Vec<PlayerId>> = per_tick
        .iter()
        .filter(|(t, _)| **t > 1)
        .map(|(_, v)| v)
        .collect();
    assert!(
        burst.iter().all(|v| v.len() <= 1),
        "错峰后每 tick 至多一个玩家收全量，实际 {:?}",
        burst
    );
    // 总量不变：每人每 KEYFRAME_INTERVAL 一帧（±1 帧相位差）
    let total: usize = burst.iter().map(|v| v.len()).sum();
    assert!(
        (6 * 2 - 6..=6 * 2 + 6).contains(&total),
        "错峰不该改变关键帧总量，实际 {total}"
    );
}

/// drain 对未知玩家不 panic；帧队列有上限、丢最旧、丢后首包必为关键帧
#[test]
fn drain_unknown_player_and_bounded_queue() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    assert!(m.drain(9).is_empty(), "未知玩家应返回空表而非 panic");
    // 持续产生变化（每 tick 挪一点），逼队列触顶
    for i in 0..crate::MAX_QUEUED_FRAMES as u32 + 10 {
        m.submit(
            0,
            &[SO::Move {
                unit: 3,
                x: 100.0 + i as f32,
                y: 1024.0,
            }],
        );
        m.tick();
    }
    let msgs = m.drain(0);
    let frames = msgs
        .iter()
        .filter(|x| matches!(x, ServerMsg::Snapshot(_) | ServerMsg::Delta(_)))
        .count();
    assert_eq!(frames, crate::MAX_QUEUED_FRAMES, "队列应被压回上限");
    assert!(m.dropped_snapshots(0) >= 1, "应记录丢弃数");
    // 丢帧即失同步：下一次下发必须是全量关键帧
    m.submit(
        0,
        &[SO::Move {
            unit: 3,
            x: 500.0,
            y: 1024.0,
        }],
    );
    m.tick();
    let got = m.drain(0);
    assert!(
        matches!(got.first(), Some(ServerMsg::Snapshot(_))),
        "丢帧后首包必须是关键帧，实际 {got:?}"
    );
}

/// 增量语义：静止 tick 不发包，有变化才发，且只带变化的部分
#[test]
fn delta_only_carries_changes() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    m.tick(); // tick 1：关键帧
    assert!(matches!(m.drain(0).first(), Some(ServerMsg::Snapshot(_))));
    // 全场静止（无指令、首波未到）→ 不应有任何帧
    let mut sent_in_quiet = 0;
    for _ in 0..20 {
        m.tick();
        sent_in_quiet += m.drain(0).len();
    }
    assert_eq!(sent_in_quiet, 0, "静止 tick 不应发包");
    // 动一下 → 只带 1 个 upsert，且没有全量实体表
    m.submit(
        0,
        &[SO::Move {
            unit: 3,
            x: 100.0,
            y: 1024.0,
        }],
    );
    m.tick();
    let msgs = m.drain(0);
    let Some(ServerMsg::Delta(d)) = msgs.first() else {
        panic!("应为增量帧，实际 {msgs:?}")
    };
    assert_eq!(d.removed.len(), 0);
    assert!(
        d.upsert.len() <= 2,
        "只该带变化的实体，实际 {} 条",
        d.upsert.len()
    );
}

/// 类型册首见/关键帧/离场三锚（R3 收口）：带目录定义的实体首见时
/// **先于引入帧**收到 `EntityTypes`；关键帧重建带全量；离场随
/// `Delta.removed` 由客户端清除——三态都在同一 ClientView 上闭环
#[test]
fn entity_types_first_sight_keyframe_and_purge() {
    let mk_def = |code: &str| w3sim::UnitDefinition {
        type_id: i32::from_be_bytes(code.as_bytes().try_into().unwrap()),
        base: w3sim::def(w3sim::Kind::Script),
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 0,
        night_vision: 50.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: w3sim::AttackType::Normal,
        armor_type: w3sim::ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
    };
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 首帧前在场：own 队（恒可见），类型 = hfoo
    let first = m
        .world_mut()
        .spawn_defined_script(0, 1000.0, 700.0, mk_def("hfoo"));
    // 客户端闭环从 Welcome 起全程单视图，逐拍按序应用
    let mut view = w3proto::ClientView::new();
    m.tick();
    let msgs = m.drain(0);
    for x in &msgs {
        view.apply(x);
    }
    let et = msgs.iter().find_map(|x| match x {
        ServerMsg::EntityTypes(pairs) => Some(pairs.clone()),
        _ => None,
    });
    let pairs = et.expect("首帧关键帧前应带类型册");
    assert_eq!(pairs, vec![(first, u32::from_be_bytes(*b"hfoo"))]);
    let kf_pos = msgs
        .iter()
        .position(|x| matches!(x, ServerMsg::Snapshot(_)))
        .expect("首帧是关键帧");
    let et_pos = msgs
        .iter()
        .position(|x| matches!(x, ServerMsg::EntityTypes(_)))
        .expect("类型册在场");
    assert!(et_pos < kf_pos, "类型册必须先于它引入的帧：{msgs:?}");
    assert_eq!(view.rawcode(first), Some(u32::from_be_bytes(*b"hfoo")));

    // 静止若干拍：非关键帧的批次不该出现类型册（关键帧重建合法重发全量；
    // 本窗口 KEYFRAME_INTERVAL=100，8 拍内实际不会撞上错峰相位）
    let mut quiet_et = 0;
    for _ in 0..8 {
        m.tick();
        let msgs = m.drain(0);
        if !msgs.iter().any(|x| matches!(x, ServerMsg::Snapshot(_))) {
            quiet_et += msgs
                .iter()
                .filter(|x| matches!(x, ServerMsg::EntityTypes(_)))
                .count();
        }
        for x in &msgs {
            view.apply(x);
        }
    }
    assert_eq!(quiet_et, 0, "静止期不该重复下发类型");
    assert_eq!(view.rawcode(first), Some(u32::from_be_bytes(*b"hfoo")));

    // 首见：新 own 队实体入场（恒可见——绕开迷雾布局依赖）→ ET 先于 Delta
    let second = m
        .world_mut()
        .spawn_defined_script(0, 1040.0, 700.0, mk_def("orai"));
    m.tick();
    let msgs = m.drain(0);
    for x in &msgs {
        view.apply(x);
    }
    let et_pos = msgs
        .iter()
        .position(|x| matches!(x, ServerMsg::EntityTypes(_)))
        .expect("首见实体应带类型册：{msgs:?}");
    let d_pos = msgs
        .iter()
        .position(|x| matches!(x, ServerMsg::Delta(_)))
        .expect("非关键帧应为增量");
    assert!(et_pos < d_pos);
    match &msgs[et_pos] {
        ServerMsg::EntityTypes(pairs) => {
            assert_eq!(pairs, &vec![(second, u32::from_be_bytes(*b"orai"))])
        }
        _ => unreachable!(),
    }
    assert_eq!(view.rawcode(first), Some(u32::from_be_bytes(*b"hfoo")));
    assert_eq!(view.rawcode(second), Some(u32::from_be_bytes(*b"orai")));

    // 离场：打空血 → step 清理 → Delta.removed → 客户端类型册同步清除
    {
        let mut world = m.world_mut();
        let e = world
            .entities
            .iter_mut()
            .find(|e| e.id == second)
            .expect("实体在场");
        e.hp = 0;
    }
    m.tick();
    let msgs = m.drain(0);
    let removed_delta = msgs.iter().find_map(|x| match x {
        ServerMsg::Delta(d) if d.removed.contains(&second) => Some(d.clone()),
        _ => None,
    });
    let d = removed_delta.expect("离场应发 removed：{msgs:?}");
    for x in &msgs {
        view.apply(x);
    }
    let _ = d;
    assert_eq!(view.rawcode(second), None, "removed 后类型册应清除");
    assert_eq!(view.rawcode(first), Some(u32::from_be_bytes(*b"hfoo")));
}

/// 攻击移动（2.3 玩家侧）：所有权闸同形（异名拒），生效后姿态落地
#[test]
fn attack_move_order_ownership_and_stance() {
    let mut m = Match::new_3v3();
    let mine = hero_of(0);
    let theirs = hero_of(3);
    // 异己单位 → NotYourUnit（与 Move/Attack 同闸）
    let r = m.submit(
        0,
        &[SO::AttackMove {
            unit: theirs,
            x: 100.0,
            y: 100.0,
        }],
    );
    assert!(matches!(r[0], crate::wire::Reject::NotYourUnit(_)));
    // 己方 → 受理且生效即姿态
    assert!(m
        .submit(
            0,
            &[SO::AttackMove {
                unit: mine,
                x: 600.0,
                y: 600.0
            }]
        )
        .is_empty());
    m.tick();
    let e = m.world().entity(mine).unwrap().clone();
    assert!(e.auto_acquire, "姿态应随令生效");
    assert_eq!(e.goal, Some((600.0, 600.0)));
}

/// 法力下行（3.14 协议扩展）：世界 f32 → u32 floor（游戏显示口径）；
/// 无定义单位（合成局的原生单位）如实 0/0——不臆造蓝条
#[test]
fn mana_flows_and_floors_to_client() {
    let def = w3sim::UnitDefinition {
        type_id: i32::from_be_bytes(*b"Hamg"),
        base: w3sim::def(w3sim::Kind::Script),
        max_mana: 400.0,
        initial_mana: 284.7,
        ..make_definition()
    };
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let caster = m.world_mut().spawn_defined_script(0, 1000.0, 700.0, def);
    m.tick();
    let mut view = w3proto::ClientView::new();
    for x in &m.drain(0) {
        view.apply(x);
    }
    let st = view.entities.get(&caster).expect("own 队恒可见");
    assert_eq!(st.mana, 284, "284.7 floor 到 284（游戏显示口径）");
    assert_eq!(st.max_mana, 400);
    // 无定义的合成英雄：0/0 如实下行（协议通了，数值面诚实）
    let hero = m.slot_of(0).unwrap().hero;
    let hero_st = view.entities.get(&hero).expect("自家英雄可见");
    assert_eq!((hero_st.mana, hero_st.max_mana), (0, 0));

    // 扣蓝/回蓝走同一条投影：直写世界法力（f32 小数）→ 下一拍下行量化值
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == caster)
        .unwrap()
        .mana = 100.4;
    m.tick();
    for x in &m.drain(0) {
        view.apply(x);
    }
    assert_eq!(view.entities[&caster].mana, 100, "100.4 floor 到 100");
}

/// 131 测试用的最小定义夹具（mana 测试经 `..make_definition()` 复用）
fn make_definition() -> w3sim::UnitDefinition {
    w3sim::UnitDefinition {
        type_id: 0,
        base: w3sim::def(w3sim::Kind::Script),
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 0,
        night_vision: 50.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: w3sim::AttackType::Normal,
        armor_type: w3sim::ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
    }
}

/// 本玩家单位列表下发（酒馆选人链）：变更才发、按玩家定向
#[test]
fn player_units_sends_on_change_only() {
    struct UnitsPump {
        calls: usize,
    }
    impl super::super::Pump for UnitsPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn player_units(&mut self) -> Vec<(PlayerId, Vec<EntityId>)> {
            self.calls += 1;
            match self.calls {
                1 | 2 => vec![(0, vec![201, 264])],
                3 => vec![(0, vec![201, 264, 302])],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(UnitsPump { calls: 0 }));
    for p in 0..10u8 {
        m.drain(p);
    }
    let has_units = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::PlayerUnits(p) => Some(p.units.clone()),
            _ => None,
        })
    };
    // 第一拍：列表到达玩家 0（且只有玩家 0——定向）
    m.tick();
    assert_eq!(
        has_units(&m.drain(0)).expect("首拍应下列表"),
        vec![201, 264]
    );
    assert!(has_units(&m.drain(1)).is_none(), "单位列表按玩家定向");
    // 第二拍：同值重复 → 抑制
    m.tick();
    assert!(has_units(&m.drain(0)).is_none(), "同值列表不该重发");
    // 第三拍：英雄出生列表变化 → 下发
    m.tick();
    assert_eq!(
        has_units(&m.drain(0)).expect("变更应下发"),
        vec![201, 264, 302]
    );
}

/// 英雄面板下发（3.14 第二件）：变更才发、缓存抑制重复
#[test]
fn hero_panel_sends_on_change_only() {
    use w3proto::HeroPanel;
    /// 带拍次的 stub 泵：第 1 拍给 v1、第 2 拍重复 v1、第 3 拍升级 v2
    struct PanelPump {
        calls: usize,
    }
    impl super::super::Pump for PanelPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn panels(&mut self) -> Vec<(PlayerId, HeroPanel)> {
            self.calls += 1;
            let ab = |lvl: u8| HeroPanel {
                hero: 7,
                skill_points: 0,
                abilities: vec![(i32::from_be_bytes(*b"A000"), lvl)],
                items: vec![],
                // 230 刀字段：本测只锁面板「变更才发」节拍，三围零值即可
                stats: (0, 0, 0),
            };
            match self.calls {
                1 | 2 => vec![(0, ab(1))],
                3 => vec![(0, ab(2))],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(PanelPump { calls: 0 }));
    for p in 0..10u8 {
        m.drain(p);
    }
    let has_panel = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::HeroPanel(p) => Some(p.clone()),
            _ => None,
        })
    };
    // 第一拍：v1 到达玩家 0（且只有玩家 0——定向）
    m.tick();
    assert_eq!(
        has_panel(&m.drain(0)).expect("首拍应下面板").abilities[0].1,
        1
    );
    assert!(has_panel(&m.drain(1)).is_none(), "面板按玩家定向");
    // 第二拍：同值重复 → 抑制
    m.tick();
    assert!(has_panel(&m.drain(0)).is_none(), "同值面板不该重发");
    // 第三拍：升级 v2 → 下发
    m.tick();
    assert_eq!(
        has_panel(&m.drain(0)).expect("变更应下发").abilities[0].1,
        2
    );
}

/// 商店目录广播（客户端商店面 v1）：变更才发、全玩家广播、观察位不发
#[test]
fn shop_catalog_broadcast_on_change() {
    use w3proto::{ShopCatalog, ShopEntry};
    struct ShopPump {
        calls: usize,
    }
    impl super::super::Pump for ShopPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn shops(&mut self) -> Vec<ShopCatalog> {
            self.calls += 1;
            let entry = |stock: u8| ShopEntry {
                item: i32::from_be_bytes(*b"cklg"),
                price: 90,
                stock,
                max: 4,
                name: String::new(),
            };
            match self.calls {
                1 | 2 => vec![ShopCatalog {
                    shop: 3,
                    entries: vec![entry(2)],
                }],
                3 => vec![ShopCatalog {
                    shop: 3,
                    entries: vec![entry(1)],
                }],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::new_single_lane_3v3()));
    let mut m = Match::new_scripted(world, Box::new(ShopPump { calls: 0 }));
    m.join_observer(12);
    for p in 0..10u8 {
        m.drain(p);
    }
    m.drain(12);
    let catalog = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::ShopCatalog(c) => Some(c.clone()),
            _ => None,
        })
    };
    m.tick();
    let got = catalog(&m.drain(0)).expect("首拍广播目录");
    assert_eq!(got.entries[0].stock, 2);
    assert!(catalog(&m.drain(5)).is_none(), "雾外店铺不能收到库存");
    assert!(catalog(&m.drain(12)).is_none(), "观察位不发");
    m.tick();
    assert!(catalog(&m.drain(0)).is_none(), "同值抑制");
    m.tick();
    assert_eq!(
        catalog(&m.drain(0)).expect("售出变更应广播").entries[0].stock,
        1
    );
}

/// 计分板：变更才发、显式收件玩家、观察位不发。
#[test]
fn scoreboard_broadcast_on_change() {
    use w3proto::Scoreboard;
    struct BoardPump {
        calls: usize,
    }
    impl super::super::Pump for BoardPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn scoreboards(&mut self) -> Vec<(w3proto::PlayerId, Scoreboard)> {
            self.calls += 1;
            let board = match self.calls {
                1 | 2 => Some(Scoreboard {
                    title: "SCORE".into(),
                    rows: 1,
                    cols: 1,
                    cells: vec![(0, 0, "1".into())],
                }),
                3 => Some(Scoreboard {
                    title: "SCORE".into(),
                    rows: 1,
                    cols: 1,
                    cells: vec![(0, 0, "2".into())],
                }),
                _ => None,
            };
            board.map(|b| (0, b)).into_iter().collect()
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(BoardPump { calls: 0 }));
    m.join_observer(12);
    for p in 0..10u8 {
        m.drain(p);
    }
    m.drain(12);
    let board = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::Scoreboard(b) => Some(b.clone()),
            _ => None,
        })
    };
    m.tick();
    assert_eq!(board(&m.drain(0)).expect("首拍下榜").cells[0].2, "1");
    assert!(board(&m.drain(7)).is_none(), "他人本地板不得广播");
    assert!(board(&m.drain(12)).is_none(), "观察位不发");
    m.tick();
    assert!(board(&m.drain(0)).is_none(), "同值抑制");
    m.tick();
    assert_eq!(board(&m.drain(0)).expect("变更应广播").cells[0].2, "2");
}

/// 技能文本伴随发射（tooltip 刀）：供给条目全局去重（(code,level) 一发
/// 到位）+ 广播 slots 与观察位 + 升级换级号补发新级
#[test]
fn ability_texts_broadcast_once_per_level() {
    use super::super::Pump;
    use std::sync::{Arc, Mutex};
    use w3proto::AbilityTextEntry;
    struct TextPump {
        level: std::sync::Arc<std::sync::atomic::AtomicU8>,
    }
    impl Pump for TextPump {
        fn pump(&mut self, _world: &Arc<Mutex<w3sim::World>>) -> Vec<w3sim::SimEvent> {
            Vec::new()
        }
        fn ability_texts(&mut self) -> Vec<AbilityTextEntry> {
            let level = self.level.load(std::sync::atomic::Ordering::Relaxed);
            vec![AbilityTextEntry {
                code: i32::from_be_bytes(*b"Aamk"),
                level,
                name: "Attribute Bonus".into(),
                tip: String::new(),
                ubertip: format!("level {level} points"),
            }]
        }
    }
    let level = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(1));
    let world = Arc::new(std::sync::Mutex::new(w3sim::World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(
        world,
        Box::new(TextPump {
            level: level.clone(),
        }),
    );
    for p in 0..10u8 {
        m.drain(p);
    }
    let texts = |msgs: &[ServerMsg]| -> Vec<AbilityTextEntry> {
        msgs.iter()
            .flat_map(|x| match x {
                ServerMsg::AbilityTexts { entries } => entries.clone(),
                _ => Vec::new(),
            })
            .collect()
    };
    // 首拍：L1 一发（玩家 0 收到）
    m.tick();
    let got = texts(&m.drain(0));
    assert_eq!(got.len(), 1, "首拍发 L1");
    assert_eq!(got[0].level, 1);
    // 再拍：同 (code,level) 去重抑制
    m.tick();
    assert!(texts(&m.drain(0)).is_empty(), "同键抑制");
    m.tick();
    assert!(texts(&m.drain(0)).is_empty(), "持续抑制");
    // 升级（泵供给 L3）：新级号补发
    level.store(3, std::sync::atomic::Ordering::Relaxed);
    m.tick();
    let got = texts(&m.drain(0));
    assert_eq!(got.len(), 1, "新级号补发");
    assert_eq!(got[0].level, 3);
}
