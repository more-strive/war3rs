//! 迷雾投影 —— 世界 → 下发口径的唯一变换点。
//!
//! 可见性判定（队伍视野圈 + 隐身/真视）、残影台账、事件脱敏都在这里；
//! [`crate::session`] 只做编排，[`crate::audit`] 用独立几何复核这里的输出。
//!
//! 可见性 v1.1 语义（队伍共享视野）：
//! - 己方实体**恒可见**；
//! - 敌方实体可见 ⇔ 存在己方存活单位与其距离 ≤ 该己方单位的视野半径；
//! - **可见性以 id 为键**（`BTreeSet<EntityId>`）：tick 开始记账一次，事件按下标对齐的
//!   掩码已废除——死者会在 `step()` 内被清理，按下标 zip 必然错位（历史 bug：Died
//!   事件全部被吞）；
//! - 事件过滤：**一方可见即下发，但不可见一方的 id 一律脱敏为
//!   [`crate::UNKNOWN_ENTITY`]**（你被雾里的东西打了，该知道自己掉血，但不该知道是谁、
//!   也不该拿到它的 handle）；双方都不可见的战斗与玩家无关，整条丢弃；
//! - `Died` 的 `killer` 只在攻击者同样可见时保留，否则置 None（否则等于白送凶手 id）；
//!
//! 可见性 v1.2（迷雾残影）：
//! - 敌方**建筑**走出视野后不下发 `removed`，改发一条 `ghost=true` 的冻结状态——
//!   原版"迷雾内建筑留最后所见残影"的语义，且这份记忆**由服务器持有**（ARCHITECTURE §5.4）；
//! - 残影期间任何字段不刷新（刷新即泄漏：等于告诉你雾里建筑现在的状态）；
//! - 残影终结于"原址再次被照亮"：实体还在 → 实况覆盖；实体已消失 → `removed`
//!   （雾中被拆掉的建筑会以残影留到你再去照亮那块地——过期情报是特性不是 bug）；
//! - 单位（英雄/小兵）无残影，走出视野即 `removed`（与原版一致）：
//!   单位会动，"最后所见"很快失真成误导；建筑不会动，残影才有价值；
//!
//! 可见性 v1.3（隐身/真视）：
//! - 敌方**隐身**单位不吃普通视野圈，只吃己方单位的**真视圈**（`Def.true_sight`，
//!   v0 只有古树自带 700）：隐身刺客贴脸也看不见，推到基地才被真视照出来；
//! - 己方隐身单位恒可见（自己的影袭者自己总看得见，且照常给全队提供视野）。
//!
//! 可见性 v1.4（揭示，126 刀）：**已显形**（`Bdet` 在身——显影尘 AItb 的
//! AoE 效果标记，`Entity::is_revealed`）的隐身单位回到普通视野口径——
//! 尘粉落在身上的隐形英雄在视野内即现形（真视圈照旧并行生效）。

use std::collections::{BTreeMap, BTreeSet};

use w3proto::{
    facing_bucket, quant, ActionCode, EntityId, EntityKind, EntityState, GameEvent, FACING_KEEP,
};
use w3sim::{Entity, Kind, SimEvent, World};

use crate::UNKNOWN_ENTITY;

fn kind_of(k: Kind) -> EntityKind {
    match k {
        Kind::Ancient => EntityKind::Ancient,
        Kind::Hero => EntityKind::Hero,
        Kind::Melee => EntityKind::Melee,
        Kind::Script => EntityKind::Script,
    }
}

/// 模拟实体 → 线上实体状态（下发口径的唯一投影点；残影由 [`compose_view`] 另行标旗）。
///
/// R3 起推导**动作与朝向**（切换时机来自服务器，客户端不自推）：
/// - 动作优先级：施法 > 起手/攻击 > 移动 > 站立
/// - 朝向优先级：攻击目标 > 施法目标点 > 移动目标；静止无目标发
///   [`FACING_KEEP`]（朝向连续性归客户端表现层）
pub(crate) fn state_of(world: &World, e: &Entity) -> EntityState {
    let (action, dx, dy) = if e.cast.is_some() {
        let mut v = (0.0f32, 0.0f32);
        if let Some(c) = &e.cast {
            // 目标单位优先；无单位则用施法点
            if let Some(t) = c.target.and_then(|id| world.entity(id)) {
                v = (t.x - e.x, t.y - e.y);
            } else {
                v = (c.x - e.x, c.y - e.y);
            }
        }
        (ActionCode::Cast, v.0, v.1)
    } else if let Some(w) = &e.windup {
        // 起手面向攻击目标（目标可能已亡——那时风也该停了，防御性回退
        // KEEP）。树目标（普攻杀树，G2 攻击目标臂）面向破坏物表固定点
        let v = match w.target {
            w3sim::TargetRef::Unit(id) => world
                .entity(id)
                .map(|t| (t.x - e.x, t.y - e.y))
                .unwrap_or((f32::NAN, f32::NAN)),
            w3sim::TargetRef::Tree(d) => world
                .destructible(d)
                .map(|t| (t.x - e.x, t.y - e.y))
                .unwrap_or((f32::NAN, f32::NAN)),
        };
        (ActionCode::Attack, v.0, v.1)
    } else if let Some((gx, gy)) = e.goal {
        (ActionCode::Walk, gx - e.x, gy - e.y)
    } else {
        (ActionCode::Stand, f32::NAN, f32::NAN)
    };
    let facing = if dx.is_finite() && dy.is_finite() && (dx != 0.0 || dy != 0.0) {
        facing_bucket(dx, dy)
    } else {
        FACING_KEEP
    };
    EntityState {
        id: e.id,
        kind: kind_of(e.kind),
        team: e.team,
        x: quant::encode_pos(e.x),
        y: quant::encode_pos(e.y),
        hp: e.hp,
        max_hp: e.definition().max_hp,
        // 法力（3.14）：世界 f32（回复累加器）→ u32 floor（游戏显示口径）；
        // NaN/负经 max(0) 归零，`as` 饱和转换防坏值越界。max_mana 在
        // UnitDefinition（Def 无此字段）——无定义单位 0/0（合成局如实无蓝）
        mana: e.mana.max(0.0) as u32,
        max_mana: e.unit_definition.map_or(0.0, |d| d.max_mana).max(0.0) as u32,
        ghost: false,
        // 幻象位（切片④）：sim 复制核直读——ghost 冻结残影天然携带
        // 快照时刻的本位（残影由实况快照克隆而来）
        illusion: e.illusion,
        action,
        facing,
    }
}

/// 队伍视野集合（按 id）：己方恒真；敌方须在某己方存活单位的视野圆内。
/// **隐身敌方只认真视圈**（`Def.true_sight`）：普通视野照得见它的圈和
/// 真视圈是两回事——隐身单位站在你眼皮底下也不可见，除非有真视哨兵。
/// 只收存活己方单位做哨兵——死者不提供视野/真视
pub(crate) fn visible_ids(world: &World, team: u8) -> BTreeSet<EntityId> {
    // 己方存活单位的位置 + 视野 + 真视（按 id 序收集，纪律同模拟层）
    let seers: Vec<(f32, f32, f32, f32)> = world
        .entities
        .iter()
        .filter(|e| e.team == team && e.is_alive())
        .map(|e| {
            (
                e.x,
                e.y,
                e.sight(world.is_night()),
                e.definition().true_sight,
            )
        })
        .collect();
    let mut vis = BTreeSet::new();
    for e in &world.entities {
        if !e.is_alive() {
            continue;
        }
        if e.team == team {
            vis.insert(e.id);
            continue;
        }
        let seen = seers.iter().any(|&(sx, sy, vision, true_sight)| {
            let (dx, dy) = (e.x - sx, e.y - sy);
            let d2 = dx * dx + dy * dy;
            if e.invisible {
                // 已显形（Bdet 在身，126 刀）：回到普通视野口径——尘粉
                // 落在身上的隐形英雄视野内即现形；真视圈照旧并行生效
                (e.is_revealed() && d2 <= vision * vision)
                    || (true_sight > 0.0 && d2 <= true_sight * true_sight)
            } else {
                d2 <= vision * vision
            }
        });
        if seen {
            vis.insert(e.id);
        }
    }
    vis
}

/// 观察位口径：全部存活实体（无视阵营、视野与隐身——观察无对抗性，
/// 服务器直接发全量）。存活过滤与 [`visible_ids`] 同口径
pub(crate) fn all_ids(world: &World) -> BTreeSet<EntityId> {
    world
        .entities
        .iter()
        .filter(|e| e.is_alive())
        .map(|e| e.id)
        .collect()
}

/// 下发口径：实见实体（`ghost=false`）∪ 隐藏建筑的冻结残影（`ghost=true`）。
///
/// 台账里"当前不可见"的条目就是残影；同 id 永远以实见优先（实见先入表，
/// 残影只补差集）。残影期间状态逐位不变——它就是台账里的那份冻结值
pub(crate) fn compose_view(
    world: &World,
    vis: &BTreeSet<EntityId>,
    ledger: &BTreeMap<EntityId, EntityState>,
) -> BTreeMap<EntityId, EntityState> {
    let mut cur: BTreeMap<EntityId, EntityState> = world
        .entities
        .iter()
        .filter(|e| vis.contains(&e.id))
        .map(|e| (e.id, state_of(world, e)))
        .collect();
    for (id, seen) in ledger {
        if !cur.contains_key(id) {
            let mut ghost = *seen;
            ghost.ghost = true;
            cur.insert(*id, ghost);
        }
    }
    cur
}

/// 刷新一队的"最后所见"台账（残影数据源）。确定性：只做集合运算，无顺序效应。
///
/// - 实见（在场且可见）→ 刷新为实况；
/// - 敌方建筑隐藏 → 保留旧值不动（冻结——这就是"最后所见"的本体）；
/// - 敌方单位隐藏 → 移除（单位无残影，走出视野即从画面消失）；
/// - 实体已从世界消失（雾中阵亡被清理）→ 残影保留到**原址再次被照亮**，
///   照亮即清除：不去看，"那里曾有建筑"的记忆就一直留着。
pub(crate) fn update_last_seen(
    world: &World,
    team: u8,
    vis: &BTreeSet<EntityId>,
    ledger: &mut BTreeMap<EntityId, EntityState>,
) {
    for e in &world.entities {
        if e.team == team {
            continue; // 己方恒可见，不需要残影记忆
        }
        if vis.contains(&e.id) {
            ledger.insert(e.id, state_of(world, e));
        } else if e.kind != Kind::Ancient {
            ledger.remove(&e.id);
        }
        // 敌方建筑隐藏：保留冻结旧值（从未实见过则台账里本来就没有它）
    }
    ledger.retain(|id, st| world.entity(*id).is_some() || !spot_visible(world, team, st.x, st.y));
}

/// 某点是否被该队的视野照亮（残影的"原址复查"判定）。
///
/// 坐标用残影里存的量化值：与泄漏 oracle 的 [`crate::audit::entity_check`] 同一容差（+1 LSB），
/// 两边必须一致，否则边界上一边判"已照亮"、一边判"还在雾里"，对不上账
fn spot_visible(world: &World, team: u8, x: i16, y: i16) -> bool {
    let (x, y) = (quant::decode_pos(x), quant::decode_pos(y));
    world.entities.iter().any(|a| {
        if a.team != team || !a.is_alive() {
            return false;
        }
        let (dx, dy) = (x - a.x, y - a.y);
        let vis = a.definition().vision + 1.0;
        dx * dx + dy * dy <= vis * vis
    })
}

/// 事件过滤：一方可见即下发，不可见一方的 id 脱敏为 [`UNKNOWN_ENTITY`]。
/// 双方都在雾里的战斗整条丢弃（与玩家无关，不该占用任何字节）
pub(crate) fn filter_events(events: &[SimEvent], pre: &BTreeSet<EntityId>) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for ev in events {
        match *ev {
            SimEvent::Damage {
                source,
                target,
                amount,
            } => {
                let (s, t) = (pre.contains(&source), pre.contains(&target));
                if !s && !t {
                    continue;
                }
                out.push(GameEvent::Damage {
                    source: if s { source } else { UNKNOWN_ENTITY },
                    target: if t { target } else { UNKNOWN_ENTITY },
                    amount,
                });
            }
            SimEvent::Died { unit, killer, .. } => {
                if !pre.contains(&unit) {
                    continue; // 没见过它生，就不告诉它死
                }
                out.push(GameEvent::Died {
                    unit,
                    // 凶手不可见 → 置 None：否则等于白送隐藏单位的 id
                    killer: killer.filter(|k| pre.contains(k)),
                });
            }
        }
    }
    out
}

/// 事件里出现的实体 id（用于泄漏审计）
pub fn event_ids(ev: &GameEvent) -> Vec<EntityId> {
    match *ev {
        GameEvent::Damage { source, target, .. } => vec![source, target],
        GameEvent::Died { unit, killer } => {
            let mut v = vec![unit];
            if let Some(k) = killer {
                v.push(k);
            }
            v
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::{ActionCode, FACING_KEEP};

    /// R3.1：动作/朝向的投影推导（「切换时机来自服务器」——客户端不自推）。
    /// 优先级：施法 > 攻击起手 > 移动 > 站立；静止无目标发 FACING_KEEP
    /// 幻象位下行（切片④）：复制核造出的镜像在快照里带 illusion=true，
    /// 本体 false——半透明渲染的真值源；与 ghost（迷雾残影）正交
    #[test]
    fn illusion_flag_projected_from_world() {
        let mut world = World::empty(w3sim::Arena::from_cells(16, 16, vec![1; 16 * 16]));
        let src = world.spawn_script(0, 100.0, 100.0);
        let ill = world.create_illusion(src, 100, 0.28).expect("复制核");
        let st_ill = state_of(&world, world.entity(ill).unwrap());
        assert!(st_ill.illusion, "镜像下行须带幻象位");
        assert!(!st_ill.ghost);
        let st_src = state_of(&world, world.entity(src).unwrap());
        assert!(!st_src.illusion, "本体不带");
    }

    #[test]
    fn action_and_facing_priority() {
        let mut world = World::empty(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]));
        let id = world.spawn_script(0, 100.0, 100.0);

        // 移动 → Walk + 朝向桶（向 +Y 走 = 4 桶）
        world
            .apply(w3sim::Order::Move {
                unit: id,
                x: 100.0,
                y: 300.0,
            })
            .unwrap();
        let st = state_of(&world, world.entity(id).unwrap());
        assert_eq!(st.action, ActionCode::Walk, "{:?}", st);
        assert_eq!(st.facing, 4, "+Y 桶：{:?}", st);

        // 到达后（无 goal 无目标）→ Stand + KEEP（朝向连续性归客户端）
        world.apply(w3sim::Order::Stop { unit: id }).unwrap();
        for _ in 0..64 {
            world.step();
        }
        let st = state_of(&world, world.entity(id).unwrap());
        assert_eq!(st.action, ActionCode::Stand, "{:?}", st);
        assert_eq!(st.facing, FACING_KEEP, "{:?}", st);
    }

    #[test]
    fn object_definitions_drive_snapshot_health_and_visibility_oracle() {
        let mut base = w3sim::def(Kind::Script);
        base.max_hp = 900;
        base.vision = 100.0;
        let definition = w3sim::UnitDefinition {
            type_id: i32::from_be_bytes(*b"hfoo"),
            base,
            armor: 2.0,
            max_mana: 0.0,
            initial_mana: 0.0,
            damage_max: 0,
            night_vision: 50.0,
            // 3.6a（在途）新增的战斗字段：本夹具只测视野/血量投影，取中性值
            // ——无骰 = 平伤；普通攻击/无甲 = 该字段落地前的旧行为
            damage_dice: 0,
            damage_sides: 0,
            attack_type: w3sim::AttackType::Normal,
            armor_type: w3sim::ArmorType::Unarmored,
            // 九十六刀新增的回复字段：本夹具不测回复，中性值 0 = 旧行为
            // （随刀顺手补——二十七刀补 3.6a 字段的同型先例）
            hp_regen: 0.0,
            mana_regen: 0.0,
        };
        let mut world = World::empty(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]));
        let own = world.spawn_defined_script(0, 100.0, 100.0, definition);
        let seen = world.spawn_script(5, 150.0, 100.0);
        let hidden = world.spawn_script(5, 250.0, 100.0);
        let visible = visible_ids(&world, 0);
        assert_eq!(visible, BTreeSet::from([own, seen]));
        let view = compose_view(&world, &visible, &BTreeMap::new());
        assert_eq!(view[&own].max_hp, 900);
        assert_eq!(view[&own].hp, 900);
        assert!(!view.contains_key(&hidden));
        let mut snapshot = w3proto::Snapshot {
            tick: world.tick,
            entities: view.into_values().collect(),
            events: vec![],
        };
        crate::audit::verify_snapshot_visibility(&world, 0, &visible, &visible, &snapshot).unwrap();
        snapshot
            .entities
            .push(state_of(&world, world.entity(hidden).unwrap()));
        assert!(
            crate::audit::verify_snapshot_visibility(&world, 0, &visible, &visible, &snapshot)
                .is_err()
        );
    }

    /// 昼夜时钟刀：夜战雾收窄——同一哨兵同一敌人，昼（vision 1000）
    /// 可见、夜（night_vision 300）不可见、dawn 6:00 天亮复见
    #[test]
    fn night_swaps_vision_to_night_sight() {
        let mut base = w3sim::def(Kind::Script);
        base.vision = 1000.0;
        let definition = w3sim::UnitDefinition {
            type_id: i32::from_be_bytes(*b"hfoo"),
            base,
            armor: 0.0,
            max_mana: 0.0,
            initial_mana: 0.0,
            damage_max: 0,
            night_vision: 300.0,
            damage_dice: 0,
            damage_sides: 0,
            attack_type: w3sim::AttackType::Normal,
            armor_type: w3sim::ArmorType::Unarmored,
            hp_regen: 0.0,
            mana_regen: 0.0,
        };
        let mut world = World::empty(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]));
        let _own = world.spawn_defined_script(0, 100.0, 100.0, definition);
        let enemy = world.spawn_script(5, 900.0, 100.0); // 距 800：昼罩夜不罩
        world.set_time_of_day(12.0);
        assert!(
            visible_ids(&world, 0).contains(&enemy),
            "昼：vision 1000 罩住 800"
        );
        world.set_time_of_day(18.5);
        assert!(
            !visible_ids(&world, 0).contains(&enemy),
            "夜：night_vision 300 罩不住 800"
        );
        world.set_time_of_day(6.0);
        assert!(
            visible_ids(&world, 0).contains(&enemy),
            "dawn 6:00 天亮（dawn 含头为昼）"
        );
    }

    /// 事件过滤：不可见一方脱敏，双方都不可见整条丢弃，凶手不可见则置 None
    #[test]
    fn event_filter_scrubs_hidden_party() {
        let pre: BTreeSet<EntityId> = [3u32].into_iter().collect();
        let evs = vec![
            // 雾里打我方单位：下发，但攻击者 id 脱敏
            SimEvent::Damage {
                source: 99,
                target: 3,
                amount: 10,
            },
            // 双方都在雾里：与玩家无关，丢弃
            SimEvent::Damage {
                source: 98,
                target: 97,
                amount: 10,
            },
            // 我方单位阵亡、凶手在雾里：保留死亡，凶手置 None
            SimEvent::Died {
                unit: 3,
                killer: Some(99),
                x: 0.0,
                y: 0.0,
            },
        ];
        let out = filter_events(&evs, &pre);
        assert_eq!(out.len(), 2, "雾中互殴应被丢弃：{out:?}");
        assert!(matches!(
            out[0],
            GameEvent::Damage {
                source: UNKNOWN_ENTITY,
                target: 3,
                amount: 10
            }
        ));
        assert!(matches!(
            out[1],
            GameEvent::Died {
                unit: 3,
                killer: None
            }
        ));
    }

    /// 揭示语义（126 刀，可见性 v1.4）：windwalk 上隐的敌方单位在己方
    /// 普通视野内不可见（真视圈照旧）→ 尘形 AoE 施上 `Bdet`（`is_revealed`）
    /// → 同一视野圈内翻可见。全程 pub API（windwalk buff 的 invis 位与
    /// AoE 施加都走世界施法管线——桥/宿主同径）
    #[test]
    fn revealed_invisible_unit_becomes_visible_in_plain_vision() {
        let mut world = World::empty(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]));
        // 施法者（西队）：目录定义带 1000 视野（Script 摆件 vision 0 看不见）
        let def = w3sim::UnitDefinition {
            type_id: 0,
            base: w3sim::Def {
                max_hp: 500,
                vision: 1000.0,
                ..w3sim::def(Kind::Script)
            },
            ..zero_definition()
        };
        let caster = world.spawn_defined_script(0, 100.0, 100.0, def);
        let victim = world.spawn_script(5, 200.0, 100.0); // 敌方，距 100

        // ① windwalk（110 刀）自施上隐：BuffEffect.invis → Effect 相位隐身
        let ww = i32::from_be_bytes(*b"A0WW");
        world.register_spell_profile(
            ww,
            1,
            w3sim::SpellProfile {
                cast_point: 0,
                mana_cost: 0.0,
                cooldown: 0,
                range: f32::MAX,
                targets: 0,
                area: 0.0,
            },
        );
        world.register_buff_profile(
            ww,
            1,
            vec![w3sim::BuffEffect {
                buff: i32::from_be_bytes(*b"B0WK"),
                normal_ticks: 600,
                hero_ticks: 600,
                move_factor: None,
                attack_factor: None,
                invis: true,
            }],
        );
        assert!(world.order_cast(victim, ww, 1, Some(victim), None));
        world.step();
        assert!(world.entity(victim).unwrap().invisible, "windwalk 上隐");
        assert!(
            !visible_ids(&world, 0).contains(&victim),
            "隐身敌单位在 1000 视野内不可见（无真视）"
        );

        // ② 尘形 AoE（无目标施法 → 施法者位为心）：敌方过滤 + Bdet 上身
        let dust = i32::from_be_bytes(*b"AItb");
        world.register_spell_profile(
            dust,
            1,
            w3sim::SpellProfile {
                cast_point: 0,
                mana_cost: 0.0,
                cooldown: 0,
                range: f32::MAX,
                targets: 0,
                area: 300.0,
            },
        );
        world.register_buff_profile(
            dust,
            1,
            vec![w3sim::BuffEffect {
                buff: w3sim::BUFF_DETECTED,
                normal_ticks: 240,
                hero_ticks: 240,
                move_factor: None,
                attack_factor: None,
                invis: false,
            }],
        );
        assert!(world.order_cast(caster, dust, 1, None, None));
        world.step();
        assert!(world.entity(victim).unwrap().is_revealed(), "Bdet 在身");
        assert!(
            visible_ids(&world, 0).contains(&victim),
            "已显形：同一普通视野圈内翻可见"
        );
    }

    /// 零值目录定义（上方测试的 SpellProfile/UnitDefinition 补全用）
    fn zero_definition() -> w3sim::UnitDefinition {
        w3sim::UnitDefinition {
            type_id: 0,
            base: w3sim::def(Kind::Script),
            armor: 0.0,
            max_mana: 0.0,
            initial_mana: 0.0,
            damage_max: 0,
            night_vision: 0.0,
            damage_dice: 0,
            damage_sides: 0,
            attack_type: w3sim::AttackType::Normal,
            armor_type: w3sim::ArmorType::Unarmored,
            hp_regen: 0.0,
            mana_regen: 0.0,
        }
    }
}
