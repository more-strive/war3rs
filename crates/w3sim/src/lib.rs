//! w3sim —— 确定性模拟核心（M3 v0）
//!
//! **服务器专用**：客户端永不链接本 crate（构建图物理隔离，防"顺手"在客户端跑模拟）。
//!
//! 确定性纪律（ARCHITECTURE §5.5，机器强制的部分靠 CI 逐 tick 哈希回归）：
//! - 只用 f32 的 `+ - * / sqrt`（IEEE 精确操作），无超越函数、无 rand；
//! - 无 HashMap 遍历：实体存 `Vec` 且**顺序恒为 id 升序**（分配单调递增 + retain 保序），
//!   所有遍历按 id 序进行——遍历顺序即规范；
//! - 时间 = tick 计数，不读墙钟。
//!
//! tick 流水（§5.4 的 v0 子集，顺序即规范）：
//! `timers(冷却) → AI 指令(小兵索敌) → 移动 → 战斗(同 tick 伤害同时结算) → 出兵 → 清理 → 胜负`
//!
//! v0 已知简化：无寻路（直线推进 + 落点可走检查，不可走即停）、无弹道（近战即时命中）、
//! 无 buff/光环、伤害无掷骰。这些按里程碑逐项替换，流水结构保持。
//! 隐身（v0）：出生即永隐（每队 3 号英雄"影袭者"），攻击不破隐、无渐隐时间；
//! 真视仅古树自带（Def.true_sight），塔/守卫/道具的真视等 M5 技能体系。

pub mod arena;

pub use arena::{anchors, single_lane_3v3, Arena};

pub use w3proto::{EntityId, PlayerId, Tick};

/// 出兵波间隔（15 s @ 20Hz）
pub const WAVE_INTERVAL: Tick = 300;
/// 首波兵
pub const FIRST_WAVE: Tick = 50;
/// 每波近战数（每队）
pub const WAVE_SIZE: usize = 3;
/// 场上近战上限（双队合计；无对局收束机制前的运行时守卫）
pub const MAX_ALIVE_MELEE: usize = 120;

/// 实体类别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ancient,
    Hero,
    Melee,
}

impl Kind {
    pub fn tag(self) -> u32 {
        match self {
            Kind::Ancient => 1,
            Kind::Hero => 2,
            Kind::Melee => 3,
        }
    }
}

/// 类别数值表（v0 硬编码；objdata 合并后由运行时定义替换）
pub struct Def {
    pub max_hp: u32,
    /// 每 tick 位移（世界单位）
    pub speed: f32,
    pub damage: u32,
    /// 攻击距离（中心到中心，v0 不算碰撞半径）
    pub range: f32,
    /// 攻击间隔（tick）
    pub cooldown: u32,
    /// 索敌范围
    pub aggro: f32,
    /// 视野半径（w3server 迷雾过滤用）
    pub vision: f32,
    /// 真视半径：照出**隐身**敌方单位的圈（0 = 无真视；普通视野照不出隐身）
    pub true_sight: f32,
}

pub fn def(kind: Kind) -> Def {
    match kind {
        Kind::Ancient => Def {
            max_hp: 2000,
            speed: 0.0,
            damage: 0,
            range: 0.0,
            cooldown: 0,
            aggro: 0.0,
            vision: 1400.0,
            // 基地自带真视（对应原版塔防真视）：隐身刺客贴到基地才现形
            true_sight: 700.0,
        },
        Kind::Hero => Def {
            max_hp: 1500,
            speed: 15.0, // 300 u/s
            damage: 70,
            range: 110.0,
            cooldown: 35,
            aggro: 900.0,
            vision: 1200.0,
            true_sight: 0.0,
        },
        Kind::Melee => Def {
            max_hp: 550,
            speed: 11.0, // 220 u/s
            damage: 45,
            range: 40.0,
            cooldown: 30,
            aggro: 500.0,
            vision: 800.0,
            true_sight: 0.0,
        },
    }
}

/// 玩家指令（模拟层用 f32；线上/录像走 w3proto::Order 的 i16 量化，由服务器换算）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    Move { unit: EntityId, x: f32, y: f32 },
    Attack { unit: EntityId, target: EntityId },
    Stop { unit: EntityId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError {
    NoSuchUnit,
    UnitDead,
    OutOfBounds,
}

/// 对局事件（与 w3proto::GameEvent 同形；模拟层不量化）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimEvent {
    Damage {
        source: EntityId,
        target: EntityId,
        amount: u32,
    },
    Died {
        unit: EntityId,
        killer: Option<EntityId>,
    },
}

#[derive(Debug, Clone)]
pub struct Entity {
    pub id: EntityId,
    pub kind: Kind,
    /// 0 = 西队，1 = 东队
    pub team: u8,
    /// 控制它的玩家槽位（英雄专有；小兵/古树为 None）
    pub owner: Option<PlayerId>,
    pub x: f32,
    pub y: f32,
    pub hp: u32,
    /// 显式移动目标
    pub goal: Option<(f32, f32)>,
    /// 当前攻击目标
    pub attack: Option<EntityId>,
    /// 攻击冷却剩余 tick
    pub cooldown: u32,
    /// 永久隐身（影袭者）：无真视的单位/玩家看不见它；攻击不破隐（v0 简化）
    pub invisible: bool,
}

impl Entity {
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
}

/// 模拟世界。所有遍历按 `entities` 的 Vec 顺序（= id 升序）进行
pub struct World {
    pub tick: Tick,
    pub arena: Arena,
    /// id 升序（分配单调 + 清理保序）——勿在外部改动顺序
    pub entities: Vec<Entity>,
    next_id: EntityId,
    next_wave: Tick,
    /// 对局胜者（某队古树被摧毁后冻结）
    pub winner: Option<u8>,
}

impl World {
    /// 自制单路 3v3：两古树 + 每队 3 英雄（英雄 id 3..=8，槽位 0..=5）。
    /// 每队 3 号英雄是**影袭者**（永久隐身）——隐身/真视语义的确定性载体
    pub fn new_single_lane_3v3() -> Self {
        let arena = single_lane_3v3();
        let mut w = Self {
            tick: 0,
            arena,
            entities: Vec::new(),
            next_id: 1,
            next_wave: FIRST_WAVE,
            winner: None,
        };
        w.spawn(Kind::Ancient, 0, None, anchors::WEST_ANCIENT);
        w.spawn(Kind::Ancient, 1, None, anchors::EAST_ANCIENT);
        for i in 0..3 {
            let west = w.spawn(
                Kind::Hero,
                0,
                Some(i as PlayerId),
                (anchors::WEST_HERO_X, anchors::HERO_Y[i]),
            );
            let east = w.spawn(
                Kind::Hero,
                1,
                Some(3 + i as PlayerId),
                (anchors::EAST_HERO_X, anchors::HERO_Y[i]),
            );
            if i == 2 {
                // 影袭者：双方镜像对称，公平性不破
                w.entity_mut(west).unwrap().invisible = true;
                w.entity_mut(east).unwrap().invisible = true;
            }
        }
        w
    }

    fn spawn(
        &mut self,
        kind: Kind,
        team: u8,
        owner: Option<PlayerId>,
        (x, y): (f32, f32),
    ) -> EntityId {
        let d = def(kind);
        let id = self.next_id;
        self.entities.push(Entity {
            id,
            kind,
            team,
            owner,
            x,
            y,
            hp: d.max_hp,
            goal: None,
            attack: None,
            cooldown: 0,
            invisible: false,
        });
        self.next_id += 1;
        id
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    /// 应用一条玩家指令（存在性/存活/越界校验；**所有权校验在 w3server**）
    pub fn apply(&mut self, o: Order) -> Result<(), ApplyError> {
        let id = match o {
            Order::Move { unit, x, y } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            Order::Attack { unit, .. } | Order::Stop { unit } => unit,
        };
        // 先无借用校验，再改写（避免跨调用持有实体引用）
        if self.entity(id).is_none() {
            return Err(ApplyError::NoSuchUnit);
        }
        if !self.entity(id).unwrap().is_alive() {
            return Err(ApplyError::UnitDead);
        }
        match o {
            Order::Move { x, y, .. } => {
                let e = self.entity_mut(id).unwrap();
                e.goal = Some((x, y));
                e.attack = None;
            }
            Order::Attack { target, .. } => {
                // 目标须存在且存活；已死者视同无目标（对局中目标可能刚死）
                let ok = self.entity(target).map(|t| t.is_alive()).unwrap_or(false);
                let e = self.entity_mut(id).unwrap();
                e.attack = ok.then_some(target);
                if ok {
                    e.goal = None;
                }
            }
            Order::Stop { .. } => {
                let e = self.entity_mut(id).unwrap();
                e.goal = None;
                e.attack = None;
            }
        }
        Ok(())
    }

    /// 推进一个 tick，返回本 tick 的事件（按发生顺序）
    pub fn step(&mut self) -> Vec<SimEvent> {
        let mut events = Vec::new();
        if self.winner.is_some() {
            return events;
        }
        self.tick += 1;

        // —— timers：冷却 ——
        for e in &mut self.entities {
            e.cooldown = e.cooldown.saturating_sub(1);
        }

        // —— AI 指令：小兵索敌（英雄/古树只执行显式指令）——
        // 决策与执行分两拍：先按 id 序读全场算好每个实体的行动，再统一应用，
        // 避免同 tick 内先手实体改变后手实体的决策输入（顺序效应是确定性的，但要显式）。
        #[derive(Clone, Copy)]
        enum Act {
            AttackAt(usize), // 目标下标
            March,           // 朝敌方古树推进（无显式目标的小兵）
            Follow(usize),   // 追击（攻击目标在射程外 → 朝它移动）
            Stand,
        }
        let n = self.entities.len();
        let mut acts: Vec<Act> = Vec::with_capacity(n);
        for (i, e) in self.entities.iter().enumerate() {
            if !e.is_alive() {
                acts.push(Act::Stand);
                continue;
            }
            match e.kind {
                Kind::Ancient => acts.push(Act::Stand),
                Kind::Melee => {
                    let a = self.pick_creep_target(i);
                    acts.push(match a {
                        Some((j, in_range)) if in_range => Act::AttackAt(j),
                        Some((j, _)) => Act::Follow(j),
                        None => Act::March,
                    });
                }
                Kind::Hero => {
                    // 英雄：显式 attack 指令驱动（v0 无自动反击）
                    match e.attack {
                        Some(tid) => match self
                            .entities
                            .iter()
                            .position(|t| t.id == tid && t.is_alive())
                        {
                            Some(j) => {
                                let dist = dist(e, &self.entities[j]);
                                let in_range = dist <= def(Kind::Hero).range;
                                acts.push(if in_range {
                                    Act::AttackAt(j)
                                } else {
                                    Act::Follow(j)
                                });
                            }
                            None => acts.push(Act::Stand),
                        },
                        None => acts.push(Act::Stand), // 移动在移动拍处理
                    }
                }
            }
        }

        // —— 移动（v0：直线推进 + 落点可走检查；显式 goal 的实体照走）——
        for (i, act) in acts.iter().enumerate() {
            let e = &self.entities[i];
            if !e.is_alive() {
                continue;
            }
            let step_len = def(e.kind).speed;
            if step_len == 0.0 {
                continue;
            }
            // 目的地：追击目标 > 显式 goal > （小兵）推进敌方古树
            let dest: Option<(f32, f32)> = match *act {
                Act::Follow(j) => {
                    let t = &self.entities[j];
                    Some((t.x, t.y))
                }
                Act::March => Some(match e.team {
                    0 => anchors::EAST_ANCIENT,
                    _ => anchors::WEST_ANCIENT,
                }),
                _ => e.goal,
            };
            let Some((gx, gy)) = dest else { continue };
            let (dx, dy) = (gx - e.x, gy - e.y);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= step_len {
                // 到点：只有显式 goal 会清（追击/推进下一点继续追）
                if matches!(act, Act::Stand) || e.goal.is_some() {
                    self.entities[i].x = gx;
                    self.entities[i].y = gy;
                    self.entities[i].goal = None;
                }
                continue;
            }
            let (nx, ny) = (e.x + dx / d * step_len, e.y + dy / d * step_len);
            if self.arena.walkable_at(nx, ny) {
                self.entities[i].x = nx;
                self.entities[i].y = ny;
            } else {
                // 不可走：停（v0 无寻路绕行）
                self.entities[i].goal = None;
            }
        }

        // —— 战斗：先收集全部攻击，再统一结算（同 tick 伤害同时生效）——
        let mut pending: Vec<(
            usize, /*攻击者*/
            usize, /*目标*/
            u32,   /*伤害*/
        )> = Vec::new();
        for (i, act) in acts.iter().enumerate() {
            let Act::AttackAt(j) = *act else { continue };
            let e = &self.entities[i];
            let t = &self.entities[j];
            if !e.is_alive() || !t.is_alive() || e.cooldown > 0 {
                continue;
            }
            let d = def(e.kind);
            if dist(e, t) > d.range {
                continue;
            }
            pending.push((i, j, d.damage));
        }
        for (i, j, dmg) in pending {
            let sid = self.entities[i].id;
            self.entities[i].cooldown = def(self.entities[i].kind).cooldown;
            let (tid, amount, was_alive) = {
                let t = &mut self.entities[j];
                let was_alive = t.is_alive();
                let amount = dmg.min(t.hp); // 结算量按剩余血封顶（事件与血量一致）
                t.hp = t.hp.saturating_sub(dmg);
                (t.id, amount, was_alive)
            };
            if amount > 0 {
                events.push(SimEvent::Damage {
                    source: sid,
                    target: tid,
                    amount,
                });
            }
            if was_alive && self.entities[j].hp == 0 {
                events.push(SimEvent::Died {
                    unit: tid,
                    killer: Some(sid),
                });
            }
        }

        // —— 出兵 ——
        if self.tick >= self.next_wave {
            let alive_melee = self
                .entities
                .iter()
                .filter(|e| e.kind == Kind::Melee && e.is_alive())
                .count();
            if alive_melee + WAVE_SIZE * 2 <= MAX_ALIVE_MELEE {
                for _ in 0..WAVE_SIZE {
                    self.spawn(Kind::Melee, 0, None, anchors::WEST_SPAWN);
                    self.spawn(Kind::Melee, 1, None, anchors::EAST_SPAWN);
                }
            }
            self.next_wave += WAVE_INTERVAL;
        }

        // —— 清理 + 胜负 ——
        let mut dead_ancient: Option<u8> = None;
        self.entities.retain(|e| {
            if !e.is_alive() {
                if e.kind == Kind::Ancient {
                    dead_ancient = Some(e.team);
                }
                false
            } else {
                true
            }
        });
        if let Some(loser) = dead_ancient {
            self.winner = Some(1 - loser);
        }
        events
    }

    /// 小兵索敌：aggro 内最近的敌方非古树；否则 aggro 内古树；否则 None。
    /// 隐身单位不参与索敌——小兵没有真视，看不见就打不着。
    /// 返回 (目标下标, 是否已进射程)
    fn pick_creep_target(&self, i: usize) -> Option<(usize, bool)> {
        let me = &self.entities[i];
        let aggro2 = def(Kind::Melee).aggro * def(Kind::Melee).aggro;
        let range = def(Kind::Melee).range;
        let mut best_unit: Option<(usize, f32)> = None;
        let mut best_ancient: Option<(usize, f32)> = None;
        for (j, t) in self.entities.iter().enumerate() {
            if j == i || !t.is_alive() || t.team == me.team || t.invisible {
                continue;
            }
            let d2 = dist2(me, t);
            if d2 > aggro2 {
                continue;
            }
            let better = |slot: &Option<(usize, f32)>| match slot {
                Some((_, bd)) => d2 < *bd,
                None => true,
            };
            if t.kind == Kind::Ancient {
                if better(&best_ancient) {
                    best_ancient = Some((j, d2));
                }
            } else if better(&best_unit) {
                best_unit = Some((j, d2));
            }
        }
        let (j, d2) = best_unit.or(best_ancient)?;
        Some((j, d2.sqrt() <= range))
    }

    /// 逐 tick 确定性哈希（CI 回归/双实例互校/录像回放校验用）
    ///
    /// 覆盖面**包含待执行意图**（`goal` / `attack`）：只比位置与血量的话，
    /// 一条打错目标的命令在下一次挥击前哈希完全相同，录像校验会放过它。
    /// 新增实体字段时必须同步加进这里，否则"哈希一致"就不再等于"世界一致"。
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325; // FNV-1a 64
        let feed = |b: u8, h: &mut u64| {
            *h ^= b as u64;
            *h = h.wrapping_mul(0x100000001b3);
        };
        for b in self.tick.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in self.next_id.to_le_bytes() {
            feed(b, &mut h);
        }
        feed(self.winner.unwrap_or(255), &mut h);
        for e in &self.entities {
            for b in e.id.to_le_bytes() {
                feed(b, &mut h);
            }
            feed(e.kind.tag() as u8, &mut h);
            feed(e.team, &mut h);
            // 隐身位也进哈希：它改变"谁能看见谁"，语义字段漏掉 = 哈希失真
            feed(u8::from(e.invisible), &mut h);
            for b in e.hp.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in e.x.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
            for b in e.y.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
            for b in e.cooldown.to_le_bytes() {
                feed(b, &mut h);
            }
            // goal：0 = 无目标，1 = 有目标（标签必须进哈希，否则 None 与 (0.0,0.0) 同价）
            match e.goal {
                None => feed(0, &mut h),
                Some((gx, gy)) => {
                    feed(1, &mut h);
                    for b in gx.to_bits().to_le_bytes() {
                        feed(b, &mut h);
                    }
                    for b in gy.to_bits().to_le_bytes() {
                        feed(b, &mut h);
                    }
                }
            }
            // attack：同上，None 与 id 0 必须可区分
            match e.attack {
                None => feed(0, &mut h),
                Some(t) => {
                    feed(1, &mut h);
                    for b in t.to_le_bytes() {
                        feed(b, &mut h);
                    }
                }
            }
        }
        h
    }
}

fn dist2(a: &Entity, b: &Entity) -> f32 {
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    dx * dx + dy * dy
}

fn dist(a: &Entity, b: &Entity) -> f32 {
    dist2(a, b).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
