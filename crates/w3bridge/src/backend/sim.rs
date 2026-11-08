//! [`SimBackend`] 的 w3sim 适配 impl——自 `backend.rs` 整块迁出（体量
//! 门禁刀：一 type 一 trait 一 impl 块的 E0119 约束下按域拆块不可行，
//! 壳留类型定义、肉即本文件）。结构体/字段与辅助域见 `backend.rs`。

use super::*;

impl SimBackend for WorldBackend {
    fn unit_invulnerable(&mut self, unit: u32) -> Option<bool> {
        self.world().entity(unit).map(|e| e.invulnerable)
    }

    fn set_unit_invulnerable(&mut self, unit: u32, enabled: bool) {
        self.world_mut().set_invulnerable(unit, enabled);
    }
    fn unit_position(&mut self, unit: u32) -> Option<(f32, f32)> {
        self.authoritative_unit_position(unit)
    }
    fn set_unit_position(&mut self, unit: u32, x: f32, y: f32) -> Option<(f32, f32)> {
        self.authoritative_set_unit_position(unit, x, y)
    }
    fn unit_positions(&mut self) -> Vec<(u32, f32, f32)> {
        self.authoritative_unit_positions()
    }
    fn can_interact_shop(&mut self, buyer: u32, shop: u32) -> bool {
        self.authoritative_can_interact_shop(buyer, shop)
    }
    fn unit_state(&mut self, unit: u32, code: u32) -> Option<f32> {
        self.authoritative_unit_state(unit, code)
    }

    fn set_unit_state(&mut self, unit: u32, code: u32, value: f32) -> Option<f32> {
        self.authoritative_set_unit_state(unit, code, value)
    }

    fn damage_unit(&mut self, source: u32, target: u32, amount: f32) -> Option<f32> {
        self.authoritative_damage_unit(source, target, amount)
    }

    fn world_damage_events(&mut self) -> Vec<(u32, u32, u32)> {
        self.authoritative_world_damage_events()
    }

    fn finish_step_events(&mut self) {
        self.authoritative_finish_step_events()
    }
    fn spawn_unit(&mut self, owner: u8, typeid: i32, x: f32, y: f32, _face: f32) -> u32 {
        // 目录查表走跨源机器（id_lookup——脚本 rawcode 小写 × "Hpal" 怪癖
        // 族目录键的 casing 回退；316 余量·补线小刀，世界定义臂收口）
        let (id, info) = match w3objdata::id_lookup(&self.units.units, &typeid.to_be_bytes()) {
            Some(data) => {
                // DoD 终局链 v1：古树白名单分流——etol/unpl 以 Kind::Ancient
                // 落世界（step 清理拍见其死亡即置 winner；世界实证 6.83d
                // 两古树 max_hp=4250，由脚本创建、rawcode 经变量传入）
                let mut def = definition(typeid, data, &self.attr_bonuses);
                // 真视圈（119 刀）：abilList 含 Adt1（哨卫 oeye——118 考古）
                def.base.true_sight = self.true_sight_of(typeid);
                // 暴击（本刀）：abilList × 暴击族查表（多源取首中，假设档）
                // 学习型刀：出生源先记变量，拿到世界 id 后写回退缓存
                let born_crit = self.crit_of(typeid);
                def.base.crit = born_crit;
                let is_ancient = matches!(&typeid.to_be_bytes(), b"etol" | b"unpl");
                let id = if is_ancient {
                    let team = self.player_layout.team(owner);
                    self.world_mut().spawn_defined_ancient(team, x, y, def)
                } else {
                    self.world_mut().spawn_defined_script(owner, x, y, def)
                };
                let profile = attack_profile_for(data, &self.attr_bonuses);
                self.world_mut().set_attack_profile(id, profile);
                // 夜型回复（158 刀）：regenType=night 的目录单位登记世界侧表
                // ——HP 回复拍只在夜间生效（定义换装/复活同 id 天然存活）
                if data.regen_type == w3objdata::RegenType::Night {
                    self.world_mut().set_night_regen(id);
                }
                // 学习型刀：出生暴击源缓存（遗忘学习源的回退基线）
                self.born_crit.insert(id, born_crit);
                (
                    id,
                    SpawnInfo {
                        owner_slot: owner,
                        is_hero: data.is_hero,
                        level: data.level.max(0.0) as u32,
                    },
                )
            }
            None => (
                self.world_mut().spawn_script(owner, x, y),
                SpawnInfo {
                    owner_slot: owner,
                    is_hero: false,
                    level: 0,
                },
            ),
        };
        self.apply_player_layout(id, owner);
        self.spawns.insert(id, (x, y));
        self.info.insert(id, info);
        self.spawned_total += 1;
        id
    }

    fn unit_initial_state(&mut self, typeid: i32) -> Option<UnitInitialState> {
        // 主体在 [`spawn`] 域（180 刀拆分）
        self.initial_state(typeid)
    }
    fn advance(&mut self) {
        // 借用分离：先取事件再计数（守卫临时不得与 self.combat_events 同语句交错）
        let events = self.world_mut().step();
        self.combat_events += events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    w3sim::SimEvent::Damage { .. } | w3sim::SimEvent::Died { .. }
                )
            })
            .count() as u64;
        self.step_events = events;
    }

    /// 世界推进一步并回报死亡（3.5 死亡同步链供给面）：计数口径与
    /// advance 相同（Damage/Died 都进 combat_events），Died 另带上报
    /// （含 melee 分摊 XP 授予名单——xp_grants）。
    /// 顺序 = 世界事件序（combat 逐结算序，确定）
    fn advance_with_deaths(&mut self) -> Vec<WorldDeath> {
        let events = self.world_mut().step();
        self.step_events = events.clone();
        let mut deaths = Vec::new();
        for e in &events {
            match e {
                w3sim::SimEvent::Damage { .. } => self.combat_events += 1,
                w3sim::SimEvent::Died { unit, killer, x, y } => {
                    self.combat_events += 1;
                    let grants = self.xp_grants(*unit, *killer, *x, *y);
                    deaths.push(WorldDeath {
                        victim: *unit,
                        killer: *killer,
                        grants,
                    });
                }
            }
        }
        deaths
    }

    /// 脚本 KillUnit/RemoveUnit 的世界侧：移除实体 + 出生点/信息记账清位
    /// （已移除单位不再计入 units_displaced_total 观测）
    fn despawn_unit(&mut self, unit: u32) -> bool {
        self.spawns.remove(&unit);
        self.info.remove(&unit);
        self.world_mut().despawn(unit)
    }

    fn kill_unit(&mut self, unit: u32) {
        self.authoritative_kill_unit(unit)
    }

    fn terrain_type_at(&mut self, x: f32, y: f32) -> i32 {
        let Some(t) = self.terrain.as_ref() else {
            return 0;
        };
        if let Some((slot, _)) = self.cell_of(x, y).and_then(|k| self.terrain_edits.get(&k)) {
            return t
                .ground_tilesets
                .get(*slot)
                .map_or(0, |c| i32::from_be_bytes(*c));
        }
        t.terrain_type_at(x, y)
    }

    fn terrain_variance_at(&mut self, x: f32, y: f32) -> i32 {
        if let Some((_, v)) = self.cell_of(x, y).and_then(|k| self.terrain_edits.get(&k)) {
            return i32::from(*v);
        }
        self.terrain
            .as_ref()
            .map_or(0, |t| t.terrain_variance_at(x, y))
    }

    fn point_blighted(&mut self, x: f32, y: f32) -> bool {
        if let Some(&b) = self.cell_of(x, y).and_then(|k| self.blight_edits.get(&k)) {
            return b;
        }
        self.terrain.as_ref().is_some_and(|t| t.blight_at(x, y))
    }

    fn set_terrain_type(
        &mut self,
        x: f32,
        y: f32,
        terrain: i32,
        variation: i32,
        area: i32,
        shape: i32,
    ) {
        let Some(t) = self.terrain.as_ref() else {
            return;
        };
        // 假设档：非本图地块表的 4CC 不伪造——ground_tilesets 是读回的
        // 唯一槽位表，凭空扩槽会让 GetTerrainType 失锚
        let Some(slot) = t
            .ground_tilesets
            .iter()
            .position(|c| i32::from_be_bytes(*c) == terrain)
        else {
            return;
        };
        let var = variation.clamp(0, 31) as u8;
        let Some((c0, r0)) = self.cell_of(x, y) else {
            return;
        };
        let a = area.max(0);
        for r in (r0 - a)..=(r0 + a) {
            for c in (c0 - a)..=(c0 + a) {
                if r >= 0 && c >= 0 && (r as usize) < t.height && (c as usize) < t.width {
                    self.terrain_edits.insert((c, r), (slot, var));
                    self.terrain_edits_made += 1;
                }
            }
        }
        let _ = shape; // 假设档记档：shape 未消费——6.83d 恢复链实证为死代码
                       // （Command_Terrain 零引用），其写调用用 area=1（方刷）而非单格
    }

    fn set_blight(&mut self, x: f32, y: f32, radius: f32, on: bool) {
        let Some(t) = self.terrain.as_ref() else {
            return;
        };
        let Some((c0, r0)) = self.cell_of(x, y) else {
            return;
        };
        let span = (radius.abs() / w3formats::w3e::TILE_SIZE).ceil() as i32 + 1;
        let r2 = radius * radius;
        for r in (r0 - span)..=(r0 + span) {
            for c in (c0 - span)..=(c0 + span) {
                if !(r >= 0 && c >= 0 && (r as usize) < t.height && (c as usize) < t.width) {
                    continue;
                }
                // 假设档：格样本点取格中心（world_xy 格角 +TILE/2）——与查询的
                // floor 映射对称（格角采样会让圆心所在格反而不入圆，写查失衡）
                let (wx, wy) = t.world_xy(c as usize, r as usize);
                let (wx, wy) = (
                    wx + w3formats::w3e::TILE_SIZE * 0.5,
                    wy + w3formats::w3e::TILE_SIZE * 0.5,
                );
                let (dx, dy) = (wx - x, wy - y);
                if dx * dx + dy * dy <= r2 {
                    self.blight_edits.insert((c, r), on);
                }
            }
        }
    }

    fn set_blight_cell(&mut self, x: f32, y: f32, on: bool) {
        if let Some(k) = self.cell_of(x, y) {
            self.blight_edits.insert(k, on);
        }
    }

    fn set_blight_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, on: bool) {
        let Some(t) = self.terrain.as_ref() else {
            return;
        };
        let (minx, maxx) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (miny, maxy) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let tsize = w3formats::w3e::TILE_SIZE;
        let cl = ((minx - t.offset_left) / tsize).floor() as i32;
        let ch = ((maxx - t.offset_left) / tsize).floor() as i32;
        let rl = ((miny - t.offset_bottom) / tsize).floor() as i32;
        let rh = ((maxy - t.offset_bottom) / tsize).floor() as i32;
        for r in rl.max(0)..=rh.min(t.height as i32 - 1) {
            for c in cl.max(0)..=ch.min(t.width as i32 - 1) {
                self.blight_edits.insert((c, r), on);
            }
        }
    }

    // —— 指令族（命令上下文 2.3）：直通 world.apply（存在性/存活/越界校验
    // 在 sim 侧；脚本侧无所有权概念——玩家校验属 w3server 层）。失败 =
    // war3 同构的 false
    fn set_pathing_grid(&mut self, grid: w3jassvm::PathGridWire) {
        self.pathing = Some(grid);
    }

    fn seed_destructibles(&mut self, seeds: Vec<w3jassvm::DestructibleSeedWire>) {
        self.world_mut()
            .seed_destructibles(seeds.into_iter().map(|s| w3sim::DestructibleSeed {
                kind: s.kind,
                variation: s.variation,
                x: s.x,
                y: s.y,
                z: s.z,
                hp: s.hp,
                blocks_path: s.blocks_path,
                is_tree: s.is_tree,
            }));
    }

    fn kill_destructible(&mut self, id: u32) -> bool {
        self.world_mut().kill_destructible(id)
    }
    fn damage_destructible(&mut self, id: u32, amount: f32) -> bool {
        self.world_mut().damage_destructible(id, amount)
    }
    fn spawn_destructible(&mut self, seed: w3jassvm::DestructibleSeedWire) -> Option<u32> {
        Some(
            self.world_mut()
                .spawn_destructible(w3sim::DestructibleSeed {
                    kind: seed.kind,
                    variation: seed.variation,
                    x: seed.x,
                    y: seed.y,
                    z: seed.z,
                    hp: seed.hp,
                    blocks_path: seed.blocks_path,
                    is_tree: seed.is_tree,
                }),
        )
    }

    fn register_destructible_templates(
        &mut self,
        entries: Vec<([u8; 4], w3jassvm::DestructibleTemplateWire)>,
    ) {
        self.destruct_templates = entries.into_iter().collect();
    }

    fn destructible_template(
        &mut self,
        kind: [u8; 4],
    ) -> Option<w3jassvm::DestructibleTemplateWire> {
        self.destruct_templates.get(&kind).copied()
    }
    fn apply_heal_over_time(&mut self, unit: u32, ticks: u32, per_tick: f32) -> bool {
        self.world_mut().apply_heal_over_time(unit, ticks, per_tick)
    }

    fn destructible_life(&mut self, id: u32) -> Option<f32> {
        self.world()
            .destructible(id)
            .map(|d| if d.alive { d.hp as f32 } else { 0.0 })
    }

    fn set_hero_ai(&mut self, on: bool) {
        self.hero_ai = on;
    }

    fn player_selected(&mut self, player: u8, unit: u32) {
        // 英雄册登记：同槽重复 select 后写胜（repick 语义同样成立）
        self.hero_of.insert(player, unit);
    }

    fn set_unit_owner(&mut self, unit: u32, owner: u8) {
        self.apply_player_layout(unit, owner);
        if let Some(info) = self.info.get_mut(&unit) {
            info.owner_slot = owner;
        }
    }

    fn hero_ai_step(&mut self) {
        if !self.hero_ai {
            return;
        }
        // v2 假设档（记源码）：**全册驱动**——逐槽登记的英雄全部开拔（v1 只驱
        // 每队最早一个），20 tick 决策一次，attack-move 至敌方古树坐标（59 刀
        // 原子令全链；途中自动索敌——兵线/英雄同场即真推进）。死英雄跳过
        //（脚本复活后同 id 重驱）；技能/回城/撤退归后续
        let w = self.world();
        if !w.tick.is_multiple_of(20) {
            return;
        }
        let ancients: Vec<(u8, f32, f32)> = w
            .entities
            .iter()
            .filter(|e| e.is_alive() && e.kind == w3sim::Kind::Ancient)
            .map(|e| (e.team, e.x, e.y))
            .collect();
        // 英雄册优先（进场链）：select 登记的英雄；册外的 info.is_hero 兜底
        // 全量（3.5 XP 分摊线的前置——合成局/无 select 泵仍可跑 AI）。
        // 槽序 → id 序固定遍历，同 id 双册去重（§5.5）
        let mut pick: Vec<(u8, u32)> = Vec::new();
        for slot in 0..=11u8 {
            if let Some(&id) = self.hero_of.get(&slot) {
                if let Some(e) = w.entity(id).filter(|e| e.is_alive()) {
                    if (e.team as usize) < 2 && !pick.iter().any(|&(_, i)| i == id) {
                        pick.push((e.team, id));
                    }
                }
            }
        }
        for e in &w.entities {
            if !e.is_alive() || (e.team as usize) >= 2 {
                continue;
            }
            if let Some(info) = self.info.get(&e.id) {
                if info.is_hero && !pick.iter().any(|&(_, i)| i == e.id) {
                    pick.push((e.team, e.id));
                }
            }
        }
        drop(w);
        if ancients.is_empty() {
            return;
        }
        for (team, unit) in pick {
            if let Some((_, gx, gy)) = ancients
                .iter()
                .find(|(t, _, _)| *t as usize != team as usize)
            {
                let _ = self.world_mut().apply(w3sim::Order::AttackMove {
                    unit,
                    x: *gx,
                    y: *gy,
                });
            }
        }
    }

    fn world_winner(&mut self) -> Option<u8> {
        self.world().winner
    }

    fn world_hash(&mut self) -> u64 {
        self.world().hash()
    }

    fn terrain_pathable(&mut self, x: f32, y: f32, code: i32) -> bool {
        // v1 仅 WALKABILITY(1) 接网格；其余码恒 true（wpm 各层未接，记档）
        if code != 1 {
            return true;
        }
        let Some(g) = self.pathing.as_ref() else {
            return true; // 无网格 = 不设障（语义修正记档，见 trait 注）
        };
        let col = ((x - g.left) / 32.0).floor() as i32;
        let row = ((y - g.bottom) / 32.0).floor() as i32;
        if !(col >= 0 && row >= 0 && (col as usize) < g.width && (row as usize) < g.height) {
            return true; // 图外不设障（与读三件套 w3e 自钳语义分开记档）
        }
        if let Some(&p) = self.pathable_edits.get(&(col, row)) {
            return p; // 覆盖层优先（SetTerrainPathable 后写胜）
        }
        g.cells[row as usize * g.width + col as usize] != 0
    }

    fn set_terrain_pathable(&mut self, x: f32, y: f32, code: i32, on: bool) {
        if code != 1 {
            return; // 非 WALKABILITY 码 no-op 记档
        }
        let Some(g) = self.pathing.as_ref() else {
            return;
        };
        let col = ((x - g.left) / 32.0).floor() as i32;
        let row = ((y - g.bottom) / 32.0).floor() as i32;
        if col >= 0 && row >= 0 && (col as usize) < g.width && (row as usize) < g.height {
            self.pathable_edits.insert((col, row), on);
        }
    }

    fn order_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.world_mut().apply(Order::Move { unit, x, y }).is_ok()
    }

    fn order_attack(&mut self, unit: u32, target: u32) -> bool {
        self.world_mut()
            .apply(Order::Attack { unit, target })
            .is_ok()
    }

    fn order_stop(&mut self, unit: u32) -> bool {
        self.world_mut().apply(Order::Stop { unit }).is_ok()
    }

    /// 攻击移动 = apply(Move)（清姿态）成功后再开姿态——顺序保证标志存活
    fn order_attack_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.world_mut().apply(Order::Move { unit, x, y }).is_ok()
            && self.world_mut().set_auto_acquire(unit, true)
    }

    /// 即时令四法（ADR-0017 分刀 2，#6 候选语义假设档）：apply_instant
    /// 分岔——效果同面、**队列保留**（脚本即时令不打断玩家 shift 路点
    /// 链；stop 不设即时面，打断清队只归非即时 ImmediateOrder）
    fn order_instant_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.world_mut()
            .apply_instant(Order::Move { unit, x, y })
            .is_ok()
    }

    fn order_instant_attack(&mut self, unit: u32, target: u32) -> bool {
        self.world_mut()
            .apply_instant(Order::Attack { unit, target })
            .is_ok()
    }

    /// 攻击移动 = 即时 Move + 姿态开启（非即时版两步法同构；auto_acquire
    /// 是姿态位不是队列态，不参与清队面）
    fn order_instant_attack_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.world_mut()
            .apply_instant(Order::Move { unit, x, y })
            .is_ok()
            && self.world_mut().set_auto_acquire(unit, true)
    }

    /// 施法即时面：`order_cast` 直写 cast 态**天然不触队列**（施法五相位
    /// 自成生命周期）——override 只为语义显式与记档，行为与默认委派同
    fn cast_ability_instant(
        &mut self,
        unit: u32,
        ability: i32,
        level: u8,
        target: Option<u32>,
        point: Option<(f32, f32)>,
    ) -> bool {
        self.world_mut()
            .order_cast(unit, ability, level, target, point)
    }

    // —— 观测计数（coverage/e2e 的兵线验证信号；只读不参与模拟语义）——
    fn combat_events_total(&mut self) -> u64 {
        self.combat_events
    }

    fn units_displaced_total(&mut self) -> u64 {
        self.spawns
            .iter()
            .filter(|(id, (sx, sy))| {
                self.world().entity(**id).is_some_and(|e| {
                    let (dx, dy) = (e.x - sx, e.y - sy);
                    (dx * dx + dy * dy).sqrt() > 128.0
                })
            })
            .count() as u64
    }

    fn terrain_edits_total(&mut self) -> u64 {
        self.terrain_edits_made
    }

    fn units_spawned_total(&mut self) -> u64 {
        self.spawned_total
    }

    fn spell_events(&mut self) -> Vec<WorldSpell> {
        self.drain_spell_events()
    }

    fn set_ability_profiles(&mut self, profiles: Vec<AbilityProfileWire>) {
        self.install_ability_profiles(profiles)
    }

    fn set_buff_profiles(&mut self, profiles: Vec<w3jassvm::BuffProfileWire>) {
        self.install_buff_profiles(profiles)
    }

    fn set_morph_profiles(&mut self, profiles: Vec<w3jassvm::MorphProfileWire>) {
        self.install_morph_profiles(profiles)
    }

    fn order_events(&mut self) -> Vec<w3jassvm::WorldOrderEvent> {
        self.drain_order_events()
    }

    fn buff_events(&mut self) -> Vec<w3jassvm::WorldBuffEvent> {
        self.drain_buff_events()
    }

    fn take_step_events(&mut self) -> Vec<w3jassvm::StepEventWire> {
        self.drain_step_events()
    }

    fn set_hero_xp_range(&mut self, range: f32) {
        self.xp_range = range;
    }

    // —— 施法面（3.3，世界闸在 w3sim::world::cast；本块只直通）——
    fn cast_ability(
        &mut self,
        unit: u32,
        ability: i32,
        level: u8,
        target: Option<u32>,
        point: Option<(f32, f32)>,
    ) -> bool {
        self.world_mut()
            .order_cast(unit, ability, level, target, point)
    }

    // —— buff 面（3.11c）：画像注入与生命周期事件取走，均直通世界 ——

    /// B 码可见性（3.11c/3.8 余量）：脚本 `GetUnitAbilityLevel` 技能册
    /// miss 后的世界回退——在身 = 1（buff 等级恒 1，与施加面一致）
    fn world_buff_level(&mut self, unit: u32, buff: i32) -> i32 {
        i32::from(
            self.world()
                .entity(unit)
                .is_some_and(|e| e.buffs.iter().any(|&(c, _)| c == buff)),
        )
    }

    /// 脚本驱散落世界（`UnitRemoveAbility(B码)`）：world 侧移除 + 派生态
    /// 收口 + 到期事件（stun 回灌面同径，见 `w3sim::World::remove_buff`）
    fn world_remove_buff(&mut self, unit: u32, buff: i32) -> bool {
        self.world_mut().remove_buff(unit, buff)
    }

    /// 幻象读回（幻象复制核刀）：世界 `Entity.illusion` 位
    fn world_is_illusion(&mut self, unit: u32) -> bool {
        self.world_mut().is_illusion(unit)
    }

    /// 幻象复制（幻象复制核刀）：世界 API 直通——镜像触发面的宿主入口
    /// （AOmi 类 handler 消费；寿命 tick 换算在调用方）
    fn world_create_illusion(
        &mut self,
        source: u32,
        lifetime_ticks: u32,
        dmg_mult: f32,
    ) -> Option<u32> {
        self.world_mut()
            .create_illusion(source, lifetime_ticks, dmg_mult)
    }

    /// 昼夜钟跳变（昼夜时钟刀）：SetTimeOfDay / TIME_OF_DAY 槽写入共用
    /// ——世界规范到 0..24 并入哈希（跳变 = 模拟输入，重放须同跳）
    fn set_time_of_day(&mut self, hours: f32) {
        self.world_mut().set_time_of_day(hours);
    }

    /// 昼夜周期注入（misc 三键真值 480/6/18；桥在 apply_misc 喂）
    fn set_day_cycle(&mut self, day_secs: f32, dawn: f32, dusk: f32) {
        self.world_mut().set_day_cycle(w3sim::DayCycle {
            day_secs,
            dawn,
            dusk,
        });
    }

    /// 重隐等待注入（fade 真值刀）：misc InvisSpeed 的 tick 量化值
    fn set_recloak_ticks(&mut self, ticks: u32) {
        self.world_mut().set_recloak_ticks(ticks);
    }

    /// 购买请求旁路取走（3.4 购买链）：直通世界
    fn drain_buy_requests(&mut self) -> Vec<(u32, u32, i32)> {
        self.world_mut().drain_buy_requests()
    }

    /// 用物品请求旁路取走（真人操作链）：直通世界（tuple 同构直返）
    fn drain_use_item_requests(&mut self) -> Vec<w3jassvm::UseItemRequestWire> {
        self.world_mut().drain_use_item_requests()
    }

    fn drain_use_item_destruct_requests(&mut self) -> Vec<w3jassvm::UseItemOnDestructableWire> {
        self.world_mut().drain_use_item_destruct_requests()
    }

    fn drain_pickup_requests(&mut self) -> Vec<w3jassvm::PickupItemWire> {
        self.world_mut().drain_pickup_requests()
    }

    /// 学技能请求旁路取走（真人操作链第二刀）：直通世界
    fn drain_learn_requests(&mut self) -> Vec<(u32, i32)> {
        self.world_mut().drain_learn_requests()
    }

    /// 世界钟读回（桥泵每步回灌 VM gamestate——GetTimeOfDay 真值源）
    fn world_time_of_day(&mut self) -> f32 {
        self.world().time_of_day
    }

    fn set_attribute_bonuses(&mut self, bonuses: w3jassvm::AttributeBonusesWire) {
        self.attr_bonuses = bonuses;
    }

    fn set_true_sight_radius(&mut self, radius: f32) {
        self.true_sight_radius = radius;
    }

    // 暴击三钩（学习型刀）：实现在 backend/crit.rs（装配域）
    fn set_crit_profiles(&mut self, profiles: Vec<w3jassvm::CritProfileWire>) {
        self.install_crit_profiles(profiles);
    }

    fn ability_learned(&mut self, world: u32, ability: i32, level: u8) {
        self.note_ability_learned(world, ability, level);
    }

    fn ability_forgotten(&mut self, world: u32, ability: i32) {
        self.note_ability_forgotten(world, ability);
    }

    /// 随身物品授予的技能码表变化（第一百八十六/一百八十七/一百八十九/
    /// 一百九十二刀）：按当前背包重算的**整表**求和——移速走独立位（u/s ×
    /// TICK 量化，加法通道与减速保留系数相乘），攻速走独立位（IAS 百分比，
    /// 出手节奏除数），四族属性走定义折入（[`w3sim::World::apply_equip_stat`]）。
    /// 物品能力恒为 1 级（TFT：装备授予不升级），故只查 1 级槽。空表 =
    /// 归零（卸下即失效）；无目录命中的码不计（未知技能不凭空造加成）
    fn unit_item_abilities(&mut self, world: u32, abilities: &[i32]) {
        let mut total = ItemAbilityBonus::default();
        for code in abilities {
            if let Some(b) = self.item_bonuses.get(code) {
                total.speed += b.speed;
                total.damage += b.damage;
                total.armor += b.armor;
                total.max_hp += b.max_hp;
                total.max_mana += b.max_mana;
                total.attack_speed += b.attack_speed;
            }
        }
        // 攻击力净额负值（减益族）在整数域无意义——下限钳 0（原版攻击力
        // 不为负；面板最低 1 由伤害掷骰本身保底），护甲/上限保留负值
        let stat = w3sim::EquipStatBonus {
            damage: total.damage.max(0.0).round() as u32,
            armor: total.armor,
            max_hp: total.max_hp.round() as i32,
            max_mana: total.max_mana.round(),
        };
        let mut w = self.world_mut();
        w.set_speed_bonus(world, total.speed * crate::TICK_SECONDS);
        // 攻速（第一百九十二刀）：多件**线性叠加**（原版 IAS 加法规），
        // 钳位（−80%/+400%）与世界侧一道在 setter 里
        w.set_attack_speed_bonus(world, total.attack_speed);
        w.apply_equip_stat(world, stat);
    }

    /// 英雄三围变化（升级成长跟随，97 刀）：目录基值覆写为**当前**三围后
    /// 走 `definition` 全链重算（派生位/回复/攻速单点事实源），定义换装
    /// （当前值随差量平移见 `World::apply_hero_growth`）+ 时序画像同系数
    /// 重缩放。返回派生读数供 VM 侧同步；目录缺席（非桥接目录单位）= None
    fn hero_stats_changed(
        &mut self,
        world_id: u32,
        typeid: i32,
        str_v: f32,
        agi_v: f32,
        int_v: f32,
    ) -> Option<(f32, f32)> {
        // 跨源查表同机器（id_lookup——spawn_unit 收口同款，316 余量·补线）
        let mut data: UnitData = *w3objdata::id_lookup(&self.units.units, &typeid.to_be_bytes())?;
        data.hero_str = str_v;
        data.hero_agi = agi_v;
        data.hero_int = int_v;
        let mut def = definition(typeid, &data, &self.attr_bonuses);
        def.base.true_sight = self.true_sight_of(typeid);
        // 暴击：出生源装配后学习槽覆回（学习型刀——97 刀换装不得抹掉中途
        // 学的暴击；与 refresh_crit 同优先级）
        def.base.crit = self.crit_of(typeid);
        if let Some(&(ability, level)) = self.learned_crit.get(&world_id) {
            let idx = (level as usize).saturating_sub(1).min(3);
            def.base.crit = self
                .crit_profiles
                .get(&ability)
                .and_then(|slots| slots[idx])
                .map(|(chance, multiplier)| w3sim::CritProfile { chance, multiplier })
                .or(def.base.crit);
        }
        let profile = attack_profile_for(&data, &self.attr_bonuses);
        let out = (def.base.max_hp as f32, def.max_mana);
        let mut world = self.world_mut();
        world.apply_hero_growth(world_id, def);
        world.set_attack_profile(world_id, profile);
        Some(out)
    }
}

impl WorldBackend {
    /// 世界只读借用（读面合同：仅在两拍之间借用，泵内不重入——
    /// ADR-0010 D；借用冲突即 panic，测试锁纪律）
    pub(crate) fn world(&self) -> std::sync::MutexGuard<'_, World> {
        self.world.lock().expect("世界锁中毒")
    }

    /// 世界可变借用（trait 方法内部用，借用即时释放）
    pub(super) fn world_mut(&self) -> std::sync::MutexGuard<'_, World> {
        self.world.lock().expect("世界锁中毒")
    }

    /// 真视半径（119 刀）：单位 abilList 含 Adt1（Detect 被动——118 考古
    /// 定案的哨卫链）时取注入半径（Adt1 的 Rng1），否则 0（无真视）
    pub(super) fn true_sight_of(&self, typeid: i32) -> f32 {
        // 侧表查表同机器（id_lookup——316 余量·补线小刀收口）
        let has_adt1 = w3objdata::id_lookup(&self.unit_abilities, &typeid.to_be_bytes())
            .is_some_and(|list| list.iter().any(|a| *a == *b"Adt1"));
        has_adt1
            .then_some(self.true_sight_radius)
            .filter(|r| *r > 0.0)
            .unwrap_or(0.0)
    }

    /// 未钳位格坐标（越界 None——写侧不落边界；读侧 w3e 自钳语义不变）
    pub(super) fn cell_of(&self, x: f32, y: f32) -> Option<(i32, i32)> {
        let t = self.terrain.as_ref()?;
        let col = ((x - t.offset_left) / w3formats::w3e::TILE_SIZE).floor() as i32;
        let row = ((y - t.offset_bottom) / w3formats::w3e::TILE_SIZE).floor() as i32;
        (col >= 0 && row >= 0 && (col as usize) < t.width && (row as usize) < t.height)
            .then_some((col, row))
    }
}
