//! 模拟世界 —— 行为部分：tick 流水、指令应用、确定性哈希。
//!
//! 类型与数值表见 [`crate::entity`]，竞技场几何见 [`crate::arena`]。

use crate::arena::{anchors, single_lane_3v3, Arena};
use crate::{
    def, pathing, ApplyError, Entity, EntityId, Kind, Order, PlayerId, SimEvent, Tick,
    UnitDefinition,
};

/// 出兵波间隔（15 s @ 20Hz）
pub const WAVE_INTERVAL: Tick = 300;
/// 首波兵
pub const FIRST_WAVE: Tick = 50;
/// 每波近战数（每队）
pub const WAVE_SIZE: usize = 3;
/// 场上近战上限（双队合计；无对局收束机制前的运行时守卫）
pub const MAX_ALIVE_MELEE: usize = 120;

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
            unit_definition: None,
            team,
            owner,
            x,
            y,
            hp: d.max_hp,
            goal: None,
            path: Vec::new(),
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

    /// 空世界（桥接用）：给定竞技场、零实体、不出兵——世界内容全部由
    /// 脚本侧 CreateUnit 驱动
    pub fn empty(arena: Arena) -> Self {
        Self {
            tick: 0,
            arena,
            entities: Vec::new(),
            next_id: 1,
            next_wave: Tick::MAX,
            winner: None,
        }
    }

    /// 桥接入口：JASS CreateUnit 落世界（v0 一律 [`Kind::Script`] 摆件）。
    /// 阵营按 DotA 槽位约定：0..=4 近卫 / 5..=9 天灾 / 其余（含中立 15）→ 中立 2
    pub fn spawn_script(&mut self, owner_slot: u8, x: f32, y: f32) -> EntityId {
        let team = match owner_slot {
            0..=4 => 0,
            5..=9 => 1,
            _ => 2,
        };
        self.spawn(Kind::Script, team, None, (x, y))
    }

    /// 对象目录已就绪时的脚本创建入口：位置/类别沿用桥接路径，数值由定义决定。
    pub fn spawn_defined_script(
        &mut self,
        owner_slot: u8,
        x: f32,
        y: f32,
        definition: UnitDefinition,
    ) -> EntityId {
        let id = self.spawn_script(owner_slot, x, y);
        let entity = self.entity_mut(id).expect("刚创建");
        entity.hp = definition.base.max_hp;
        entity.unit_definition = Some(definition);
        id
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
                e.path.clear(); // 缓存失效，移动拍按新 goal 重算
                e.attack = None;
            }
            Order::Attack { target, .. } => {
                // 目标须存在且存活；已死者视同无目标（对局中目标可能刚死）
                let ok = self.entity(target).map(|t| t.is_alive()).unwrap_or(false);
                let e = self.entity_mut(id).unwrap();
                e.attack = ok.then_some(target);
                if ok {
                    e.goal = None;
                    e.path.clear();
                }
            }
            Order::Stop { .. } => {
                let e = self.entity_mut(id).unwrap();
                e.goal = None;
                e.path.clear();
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
                Kind::Hero | Kind::Script => {
                    // 英雄：显式 attack 指令驱动（v0 无自动反击）
                    match e.attack {
                        Some(tid) => match self
                            .entities
                            .iter()
                            .position(|t| t.id == tid && t.is_alive())
                        {
                            Some(j) => {
                                let dist = dist(e, &self.entities[j]);
                                let in_range = dist <= e.definition().range;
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

        // —— 移动 ——
        // v1：显式 goal 走"网格 A* + 视线拉直"的路径（[world 语义不变性]开阔地拉直后
        // 路径退化为 [终点] 单拐点，移动算术与 v0 直线逐位相同）；追击/推进仍直线
        // （追击目标每 tick 在动、宽兵线直线即最优）。路径是 (位置, goal, 网格) 的
        // 确定函数：指令只清缓存，重算集中在移动拍。
        for (i, act) in acts.iter().enumerate() {
            let e = &self.entities[i];
            if !e.is_alive() {
                continue;
            }
            let step_len = e.definition().speed;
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
            // 后文要写 path/位置，先把 e 的读值拷出（全部 Copy），借用到此为止
            let (ex, ey, goal) = (e.x, e.y, e.goal);

            // 显式 goal 且无缓存路径：现算（起点格不可走则回退 v0 直线语义）
            if goal.is_some() && self.entities[i].path.is_empty() {
                let start = self.arena.cell_of(ex, ey);
                let goal_cell = self.arena.cell_of(gx, gy);
                let grid = self.arena.path_grid();
                let wps: Vec<(f32, f32)> = match pathing::find_path(&grid, start, goal_cell) {
                    pathing::PathResult::Complete(cells) => {
                        let mut v: Vec<(f32, f32)> = cells[..cells.len().saturating_sub(1)]
                            .iter()
                            .map(|&(cx, cy)| self.arena.cell_center(cx, cy))
                            .collect();
                        v.push((gx, gy)); // 末拐点 = 精确目标
                        v
                    }
                    // 不可达：走到离目标最近的可达格中心为止（末拐点取格中心，
                    // 不能是墙里的精确目标）
                    pathing::PathResult::Partial(cells) => cells
                        .iter()
                        .map(|&(cx, cy)| self.arena.cell_center(cx, cy))
                        .collect(),
                    pathing::PathResult::NoStart => Vec::new(),
                };
                self.entities[i].path = wps;
            }

            // 当前行进目标：路径下一拐点（显式 goal），否则目的地点本身（追击/推进）
            let (tx, ty) = match self.entities[i].path.first() {
                Some(&(x, y)) => (x, y),
                None => (gx, gy),
            };
            let (dx, dy) = (tx - ex, ty - ey);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= step_len {
                if self.entities[i].path.is_empty() {
                    // 直线到点：只有显式 goal 会清（追击/推进下一点继续追）
                    if matches!(act, Act::Stand) || goal.is_some() {
                        self.entities[i].x = gx;
                        self.entities[i].y = gy;
                        self.entities[i].goal = None;
                    }
                } else {
                    // 到拐点：吸附拐点，本 tick 止步（下一 tick 走下一段，
                    // 速度不跨段叠加）；走完最后一段 = 到达（goal 清）
                    self.entities[i].path.remove(0);
                    self.entities[i].x = tx;
                    self.entities[i].y = ty;
                    if self.entities[i].path.is_empty() && goal.is_some() {
                        self.entities[i].goal = None;
                    }
                }
                continue;
            }
            let (nx, ny) = (ex + dx / d * step_len, ey + dy / d * step_len);
            if self.arena.walkable_at(nx, ny) {
                self.entities[i].x = nx;
                self.entities[i].y = ny;
            } else if self.entities[i].path.is_empty() {
                // 直线路线被挡且无路：停（v0 语义；NoStart 回退也落在这）
                self.entities[i].goal = None;
            } else {
                // 路径段被挡（理论上拉直后不应发生——保险丝）：弃缓存下一 tick 重算
                self.entities[i].path.clear();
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
            let d = e.definition();
            if dist(e, t) > d.range {
                continue;
            }
            pending.push((i, j, d.damage));
        }
        for (i, j, dmg) in pending {
            let sid = self.entities[i].id;
            self.entities[i].cooldown = self.entities[i].definition().cooldown;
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
            if let Some(definition) = e.unit_definition {
                for byte in definition.hash().to_le_bytes() {
                    feed(byte, &mut h);
                }
            }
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
mod tests;
