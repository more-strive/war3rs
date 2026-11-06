//! World 行为测试：确定性、指令校验、移动/战斗、出兵、胜负、隐身语义。

use super::*;
use crate::rng::Rng;
use crate::{ApplyError, Kind, Order, CLOAK_FADE_TICKS};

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
    // 真兵线几何但不出兵（empty 关闭波次）——3.7 碰撞层让「英雄站兵线 +
    // 周期出兵」的旧写法卷入交战死亡（兵线行为漂移属预期；本测试只测移动）
    let mut w = World::empty(single_lane_3v3());
    let hero = w.spawn(Kind::Hero, 0, None, (256.0, 1024.0));
    // 英雄（speed 15/t）沿兵线走 1088 单位
    w.apply(Order::Move {
        unit: hero,
        x: 1344.0,
        y: 1024.0,
    })
    .unwrap();
    for _ in 0..200 {
        w.step();
    }
    let e = w.entity(hero).unwrap();
    assert_eq!((e.x, e.y), (1344.0, 1024.0), "应精确到点");
    // 朝墙（森林）走：目标格不可走 → v1 寻路给"最近可达格"的部分路径，
    // 停在该格中心（兵线南缘行 28 = y 896..928，中心 912）且 goal 清空。
    // v0 是直线撞墙停在半格——语义升级为走到最近可达点，断言同步收紧
    w.apply(Order::Move {
        unit: hero,
        x: 1344.0,
        y: 100.0,
    })
    .unwrap();
    for _ in 0..300 {
        w.step();
    }
    let e = w.entity(hero).unwrap();
    assert!(
        (896.0..=928.0).contains(&e.y),
        "应停在兵线南缘行内（y 896..928），实际 y={}",
        e.y
    );
    assert!(e.goal.is_none(), "到达最近可达点应清空 goal");
    assert!(e.path.is_empty(), "路径应走完");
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

/// 绕障寻路 e2e：竖墙封死中线、缺口在北端——显式 goal 必须绕行而非撞墙止步
#[test]
fn hero_detours_around_wall() {
    let (w, h) = (64usize, 64usize);
    let mut cells = vec![1u8; w * h];
    // 竖墙 x=32 全高，只留 y 0..4 的北端缺口
    for y in 4..h {
        cells[y * w + 32] = 0;
    }
    let arena = Arena::from_cells(w, h, cells);
    let mut world = World {
        tick: 0,
        arena,
        entities: Vec::new(),
        projectiles: Vec::new(),
        next_id: 1,
        next_projectile_seq: 1,
        next_wave: Tick::MAX, // 不出兵，聚焦单实体
        rng: Rng::new(),
        winner: None,
        spell_profiles: std::collections::HashMap::new(),
        spell_events: Vec::new(),
        buff_profiles: std::collections::HashMap::new(),
        buff_events: Vec::new(),
        order_events: Vec::new(),
        time_of_day: 8.0,
        day: crate::DayCycle::default(),
        recloak_ticks: crate::CLOAK_FADE_TICKS,
        buy_requests: Vec::new(),
        use_item_requests: Vec::new(),
        learn_requests: Vec::new(),
        night_regen: std::collections::BTreeSet::new(),
    };
    let hero = world.spawn(Kind::Hero, 0, Some(0), (528.0, 1040.0));

    world
        .apply(Order::Move {
            unit: hero,
            x: 1552.0,
            y: 1040.0,
        })
        .unwrap();
    let mut min_y = f32::MAX;
    for _ in 0..2000 {
        world.step();
        let e = world.entity(hero).unwrap();
        min_y = min_y.min(e.y);
        // 墙列 x∈[1024,1056) 只许在北端缺口（y<128）穿越
        if e.x >= 1024.0 && e.x < 1056.0 {
            assert!(e.y < 128.0, "穿墙: x={} y={}", e.x, e.y);
        }
        if e.goal.is_none() {
            break;
        }
    }
    let e = world.entity(hero).unwrap();
    assert_eq!((e.x, e.y), (1552.0, 1040.0), "绕行后应精确到点");
    assert!(min_y < 128.0, "应从北端缺口绕行（min_y={min_y}）");
}

/// 寻路确定性：同一场绕障对局跑两遍，逐 50 tick 哈希序列相同
#[test]
fn detour_determinism_double_run() {
    let run_once = || {
        let (w, h) = (64usize, 64usize);
        let mut cells = vec![1u8; w * h];
        for y in 4..h {
            cells[y * w + 32] = 0;
        }
        let mut world = World {
            tick: 0,
            arena: Arena::from_cells(w, h, cells),
            entities: Vec::new(),
            projectiles: Vec::new(),
            next_id: 1,
            next_projectile_seq: 1,
            next_wave: Tick::MAX,
            rng: Rng::new(),
            winner: None,
            spell_profiles: std::collections::HashMap::new(),
            spell_events: Vec::new(),
            buff_profiles: std::collections::HashMap::new(),
            buff_events: Vec::new(),
            order_events: Vec::new(),
            time_of_day: 8.0,
            day: crate::DayCycle::default(),
            recloak_ticks: crate::CLOAK_FADE_TICKS,
            buy_requests: Vec::new(),
            use_item_requests: Vec::new(),
            learn_requests: Vec::new(),
            night_regen: std::collections::BTreeSet::new(),
        };
        let hero = world.spawn(Kind::Hero, 0, Some(0), (528.0, 1040.0));
        world
            .apply(Order::Move {
                unit: hero,
                x: 1552.0,
                y: 1040.0,
            })
            .unwrap();
        let mut hashes = Vec::new();
        for _ in 0..600 {
            world.step();
            hashes.push(world.hash());
        }
        hashes
    };
    assert_eq!(run_once(), run_once(), "双跑哈希序列分叉");
}

/// despawn（脚本移除的世界侧同步）：实体消失、幂等如实 false、
/// 移除后世界照常运转（弹道/决策对失踪实体的处理与死亡同构）
#[test]
fn despawn_removes_entity_and_world_keeps_stepping() {
    let mut w = World::new_single_lane_3v3();
    let id = w.entities[0].id;
    assert!(w.despawn(id));
    assert!(w.entity(id).is_none());
    assert!(!w.despawn(id), "重复 despawn 如实 false");
    for _ in 0..10 {
        w.step();
    }
    // 移除不产生 Died 事件（死亡归战斗结算，移除归脚本语义）
    // ——下一刀的世界→VM 同步链靠 Died 区分两者
}

/// 攻击移动（2.3 玩家侧）：姿态令在 apply 内原子落地——goal + 索敌位
/// 同设；后续显式令（Move/Attack/Stop）照旧清位；越界与 Move 同拒
#[test]
fn attack_move_order_sets_goal_and_stance_atomically() {
    let mut w = World::new_single_lane_3v3();
    let hero = w.entities.iter().find(|e| e.kind == Kind::Hero).unwrap().id;
    // 原子落地：goal + 姿态
    assert!(w
        .apply(Order::AttackMove {
            unit: hero,
            x: 600.0,
            y: 600.0
        })
        .is_ok());
    let e = w.entity(hero).unwrap();
    assert_eq!(e.goal, Some((600.0, 600.0)));
    assert!(e.auto_acquire, "姿态应随令开启（原子——录像回放同径）");
    // 显式移动取消姿态（既有语义不漂移）
    assert!(w
        .apply(Order::Move {
            unit: hero,
            x: 700.0,
            y: 700.0
        })
        .is_ok());
    assert!(!w.entity(hero).unwrap().auto_acquire);
    // 再次姿态令 → 停止令清位
    assert!(w
        .apply(Order::AttackMove {
            unit: hero,
            x: 800.0,
            y: 800.0
        })
        .is_ok());
    assert!(w.apply(Order::Stop { unit: hero }).is_ok());
    let e = w.entity(hero).unwrap();
    assert!(!e.auto_acquire && e.goal.is_none());
    // 越界与 Move 同拒
    assert_eq!(
        w.apply(Order::AttackMove {
            unit: hero,
            x: 1e9,
            y: 0.0
        }),
        Err(ApplyError::OutOfBounds)
    );
}

/// 破隐交互（3.8 v1）：出手/施法破隐，重隐计时归零回隐；挥击中止不破隐
#[test]
fn attacking_breaks_invisibility_then_recloaks() {
    let mut w = World::new_single_lane_3v3();
    let striker = w.entities.iter().find(|e| e.invisible).unwrap().id; // 西 7
    let foe = w
        .entities
        .iter()
        .find(|e| e.team == 1 && e.kind == Kind::Hero)
        .unwrap()
        .id;
    // 贴身 + 攻击令：即时近战画像 → 下一拍出手破隐
    let (sx, sy) = (w.entity(striker).unwrap().x, w.entity(striker).unwrap().y);
    let f = w.entity_mut(foe).unwrap();
    f.x = sx + 60.0;
    f.y = sy;
    assert!(w
        .apply(Order::Attack {
            unit: striker,
            target: foe
        })
        .is_ok());
    for _ in 0..3 {
        run(&mut w, 1);
        if !w.entity(striker).unwrap().invisible {
            break;
        }
    }
    let e = w.entity(striker).unwrap();
    assert!(!e.invisible, "出手应破隐");
    assert_eq!(e.recloak, Some(CLOAK_FADE_TICKS));
    assert_eq!(
        CLOAK_FADE_TICKS, 8,
        "数据锚：InvisSpeed=0.4s × 20Hz（底表两档）"
    );
    // 窗口内可见性由 server 侧 fog 测试对拍；这里验计时归零重隐
    for _ in 0..CLOAK_FADE_TICKS {
        run(&mut w, 1);
    }
    assert!(w.entity(striker).unwrap().invisible, "倒计时归零应重隐");
    assert_eq!(w.entity(striker).unwrap().recloak, None);
}

#[test]
fn cancelled_windup_does_not_break_invisibility() {
    let mut w = World::new_single_lane_3v3();
    let striker = w.entities.iter().find(|e| e.invisible).unwrap().id;
    let foe = w
        .entities
        .iter()
        .find(|e| e.team == 1 && e.kind == Kind::Hero)
        .unwrap()
        .id;
    // 目标 windup 中途死亡（出手判定失败 → 取消，不破隐）
    let (sx, sy) = (w.entity(striker).unwrap().x, w.entity(striker).unwrap().y);
    let f = w.entity_mut(foe).unwrap();
    f.x = sx + 60.0;
    f.y = sy;
    f.hp = 1;
    assert!(w
        .apply(Order::Attack {
            unit: striker,
            target: foe
        })
        .is_ok());
    w.entity_mut(foe).unwrap().hp = 0; // windup 前已死 → 判定失败取消
    run(&mut w, 3);
    assert!(
        w.entity(striker).unwrap().invisible,
        "挥击中止不破隐（DotA 同构）"
    );
}

#[test]
fn casting_breaks_invisibility_at_order() {
    let (mut w, a, b) = crate::world::cast::tests::world_pair();
    let _ = (a, b);
    w.entity_mut(a).unwrap().invisible = true; // 手工造隐身施法者
    w.register_spell_profile(0x4142_4344, 1, crate::SpellProfile::default());
    assert!(w.order_cast(a, 0x41424344, 1, None, None));
    let e = w.entity(a).unwrap();
    assert!(!e.invisible, "施法受令即破隐（起手就是交互）");
    assert_eq!(e.recloak, Some(CLOAK_FADE_TICKS));
    for _ in 0..CLOAK_FADE_TICKS + 2 {
        run(&mut w, 1);
    }
    assert!(w.entity(a).unwrap().invisible, "施法后同样重隐");
}

/// DoD 终局链 v0：脚本古树（Kind::Ancient + 定义）死亡 → winner 置位。
/// 这是 6.83d 终局可达的结构前提——Script kind 的古树永远触发不了判胜拍
#[test]
fn scripted_ancient_death_sets_winner() {
    let mk = |hp: u32| crate::UnitDefinition {
        type_id: 0,
        base: crate::entity::Def {
            max_hp: hp,
            speed: 0.0,
            damage: 1,
            range: 1.0,
            cooldown: u32::MAX,
            aggro: 0.0,
            vision: 0.0,
            true_sight: 0.0,
            collision: 32.0,
            class: None,
            crit: None,
        },
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 1,
        night_vision: 0.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: crate::AttackType::Normal,
        armor_type: crate::ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
    };
    let mut w = World::empty(crate::arena::single_lane_3v3());
    let d = mk(500);
    let west = w.spawn_defined_ancient(0, 128.0, 1024.0, d);
    let east = w.spawn_defined_ancient(1, 1920.0, 1024.0, mk(500));
    assert!(w.winner.is_none());
    // 直接打死东古树（绕战斗管线，只验判胜拍）
    let e = w.entity_mut(east).unwrap();
    e.hp = 0;
    w.step();
    assert_eq!(w.winner, Some(0), "东古树亡 → 西队胜");
    assert!(w.entity(east).is_none(), "死者出表");
    assert!(w.entity(west).is_some());
}

/// 归属迁移（91 刀 SetUnitOwner 世界腿）：owner 落位 + 阵营随主
/// （spawn_script 同约定——单一事实源）；不在册 id 如实 false
#[test]
fn set_owner_remaps_team() {
    let mut w = World::empty(single_lane_3v3());
    let id = w.spawn_script(0, 10.0, 10.0);
    assert_eq!(w.entity(id).unwrap().owner, Some(0), "spawn 如实落主");
    assert!(w.set_owner(id, 7));
    let e = w.entity(id).unwrap();
    assert_eq!(e.owner, Some(7));
    assert_eq!(e.team, 1, "阵营随主（5..=9 天灾）");
    assert!(!w.set_owner(9999, 0), "不在册 id 如实 false");
}

/// 成长换装（97 刀升级成长跟随）：上限涨 = 当前随差量平移（war3 升级
/// 手感）；上限缩 = 钳新上限；死亡不涨（复活全额重套）；无定义实体只装新
#[test]
fn apply_hero_growth_shifts_current_with_max() {
    fn grown(max_hp: u32, max_mana: f32) -> crate::UnitDefinition {
        crate::UnitDefinition {
            base: crate::entity::Def {
                max_hp,
                speed: 0.0,
                damage: 0,
                range: 0.0,
                cooldown: u32::MAX,
                aggro: 0.0,
                vision: 0.0,
                true_sight: 0.0,
                collision: 0.0,
                class: None,
                crit: None,
            },
            max_mana,
            initial_mana: 0.0,
            ..zero_def()
        }
    }
    fn zero_def() -> crate::UnitDefinition {
        crate::UnitDefinition {
            type_id: 0,
            base: crate::entity::Def {
                max_hp: 1,
                speed: 0.0,
                damage: 0,
                range: 0.0,
                cooldown: u32::MAX,
                aggro: 0.0,
                vision: 0.0,
                true_sight: 0.0,
                collision: 0.0,
                class: None,
                crit: None,
            },
            armor: 0.0,
            max_mana: 0.0,
            initial_mana: 0.0,
            damage_max: 0,
            night_vision: 0.0,
            damage_dice: 0,
            damage_sides: 0,
            attack_type: crate::AttackType::Normal,
            armor_type: crate::ArmorType::Unarmored,
            hp_regen: 0.0,
            mana_regen: 0.0,
        }
    }
    let mut w = World::empty(single_lane_3v3());
    let mut base = grown(100, 100.0);
    base.initial_mana = 10.0;
    let id = w.spawn_defined_script(0, 10.0, 10.0, base);
    let e = w.entity_mut(id).unwrap();
    e.hp = 50; // 半血
    e.mana = 10.0;

    // 升级：上限 100→200（HP）/100→200（MP）——当前随差量 +50/+100
    assert!(w.apply_hero_growth(id, grown(200, 200.0)));
    let e = w.entity(id).unwrap();
    assert_eq!(e.hp, 150, "半血 50 + 上限差量 100");
    assert!((e.mana - 110.0).abs() < 1e-4, "10 + (200-100)");
    assert_eq!(e.unit_definition.unwrap().base.max_hp, 200, "定义换装");

    // 缩水（Set 三围减值）：当前钳新上限
    assert!(w.apply_hero_growth(id, grown(80, 90.0)));
    let e = w.entity(id).unwrap();
    assert_eq!(e.hp, 80, "钳 80");
    assert!((e.mana - 90.0).abs() < 1e-4, "钳 90");

    // 死亡：当前不涨（复活走 on_unit_created 全额重套），定义如实换装
    let e = w.entity_mut(id).unwrap();
    e.hp = 0;
    assert!(w.apply_hero_growth(id, grown(400, 400.0)));
    let e = w.entity(id).unwrap();
    assert_eq!(e.hp, 0, "尸体不涨");
    assert_eq!(e.unit_definition.unwrap().base.max_hp, 400);

    // 无定义实体（内置摆件）：只装新、当前值不动；不在册 id 幂等 false
    let plain = w.spawn_script(0, 30.0, 30.0);
    let e = w.entity_mut(plain).unwrap();
    e.hp = 7;
    assert!(w.apply_hero_growth(plain, grown(300, 0.0)));
    let e = w.entity(plain).unwrap();
    assert_eq!((e.hp, e.mana), (7, 0.0), "无定义只装新");
    assert!(!w.apply_hero_growth(9999, grown(1, 0.0)), "不在册 false");
}

/// 用物品旁路入队（真人操作链第一刀）：apply 只做常规闸 + 点形式查界内，
/// 语义闸（槽位/物品/施法）在桥消费拍——世界侧只验两形入队与取走即清
#[test]
fn use_item_bypass_queues_both_forms_and_drains_clear() {
    let mut w = World::empty(single_lane_3v3());
    let hero = w.spawn(Kind::Hero, 0, None, (256.0, 1024.0));
    let foe = w.spawn(Kind::Hero, 5, None, (512.0, 1024.0));

    // 目标形式：坐标是 0 填充（线格式约定），不查界内照样入队
    w.apply(Order::UseItem {
        unit: hero,
        slot: 0,
        target: Some(foe),
        x: 0.0,
        y: 0.0,
    })
    .unwrap();
    // 点形式：落点须界内
    w.apply(Order::UseItem {
        unit: hero,
        slot: 1,
        target: None,
        x: 640.0,
        y: 1024.0,
    })
    .unwrap();
    assert_eq!(
        w.drain_use_item_requests(),
        vec![
            (hero, 0, Some(foe), (0.0, 0.0)),
            (hero, 1, None, (640.0, 1024.0))
        ],
        "两形按 apply 序入队"
    );
    assert!(w.drain_use_item_requests().is_empty(), "取走即清");

    // 点形式界外拒（与 Cast 点形式同口径）；单位不存在同常规闸
    assert_eq!(
        w.apply(Order::UseItem {
            unit: hero,
            slot: 0,
            target: None,
            x: 99999.0,
            y: 1024.0,
        }),
        Err(ApplyError::OutOfBounds)
    );
    assert_eq!(
        w.apply(Order::UseItem {
            unit: 9999,
            slot: 0,
            target: None,
            x: 640.0,
            y: 1024.0,
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert!(w.drain_use_item_requests().is_empty(), "被拒的令不入队");
}

/// 学技能旁路入队（真人操作链第二刀）：无坐标形式——常规闸（存在/存活）
/// 过了就入队，语义闸（技能点/技能册/上限/习得等级）在桥消费拍
#[test]
fn learn_skill_bypass_queues_and_drains_clear() {
    let mut w = World::empty(single_lane_3v3());
    let hero = w.spawn(Kind::Hero, 0, None, (256.0, 1024.0));

    w.apply(Order::LearnSkill {
        unit: hero,
        ability: i32::from_be_bytes(*b"AHbz"),
    })
    .unwrap();
    w.apply(Order::LearnSkill {
        unit: hero,
        ability: i32::from_be_bytes(*b"Aamk"),
    })
    .unwrap();
    assert_eq!(
        w.drain_learn_requests(),
        vec![
            (hero, i32::from_be_bytes(*b"AHbz")),
            (hero, i32::from_be_bytes(*b"Aamk")),
        ],
        "按 apply 序入队"
    );
    assert!(w.drain_learn_requests().is_empty(), "取走即清");

    // 单位不存在同常规闸；被拒的令不入队
    assert_eq!(
        w.apply(Order::LearnSkill {
            unit: 9999,
            ability: i32::from_be_bytes(*b"AHbz"),
        }),
        Err(ApplyError::NoSuchUnit)
    );
    assert!(w.drain_learn_requests().is_empty(), "被拒的令不入队");
}

// ———— 幻象复制核（幻象刀，勘察 5e6e74d 切片①） ————————————

/// 复制对拍：新 id、全字段镜像（位置/HP/队伍/归属/定义）、幻象标记
/// + 寿命/吸收率落位；源施法态/冷却不继承
#[test]
fn create_illusion_clones_source_fields() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let src = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    // 源造状态：半血 + 移动目标
    w.entities.iter_mut().find(|e| e.id == src).unwrap().hp = 300;
    w.entities.iter_mut().find(|e| e.id == src).unwrap().goal = Some((200.0, 200.0));

    let id = w.create_illusion(src, 40, 0.5).expect("源在场");
    assert_ne!(id, src, "新 id");
    let (e, s) = (w.entity(id).unwrap(), w.entity(src).unwrap());
    assert!(e.illusion && !s.illusion);
    assert_eq!(e.illus_life, Some(40));
    assert!((e.illus_dmg_mult - 0.5).abs() < f32::EPSILON);
    assert_eq!((e.x, e.y), (s.x, s.y), "位置同源");
    assert_eq!(e.hp, 300, "继承源当前 HP（非满血）");
    assert_eq!(e.team, s.team);
    assert_eq!(e.owner, s.owner);
    assert_eq!(e.goal, None, "施法/移动指令态不复制");
    assert!(w.is_illusion(id) && !w.is_illusion(src));
    assert!(w.create_illusion(999, 1, 0.0).is_none(), "源不在场 None");
}

/// 寿命消散：timers 拍递减，归零 despawn（死亡事件抑制——不发 Died）
#[test]
fn illusion_expires_after_lifetime() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let src = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    let id = w.create_illusion(src, 3, 0.0).expect("在场");
    let _ = run(&mut w, 2);
    assert!(w.entity(id).is_some(), "寿命未到在场");
    assert!(w.is_illusion(id));
    let ev = run(&mut w, 1);
    assert!(w.entity(id).is_none(), "归零消散");
    assert!(
        !ev.iter()
            .any(|e| matches!(e, SimEvent::Died { unit, .. } if *unit == id)),
        "消散不发死亡事件（假设档记档）"
    );
}

/// 哈希可分：幻象位/寿命/吸收率翻转改哈希（可观测状态入哈希）
#[test]
fn illusion_state_changes_hash() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let src = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    let h0 = w.hash();
    let id = w.create_illusion(src, 40, 0.5).expect("在场");
    let h1 = w.hash();
    assert_ne!(h0, h1, "幻象出现改哈希");
    run(&mut w, 1);
    let h2 = w.hash();
    assert_ne!(h1, h2, "寿命递减改哈希");
    let _ = id;
}
