//! w3bridge —— VM↔模拟 桥：脚本驱动的对局宿主。
//!
//! 拥有 [`Interp`] 与 [`World`] 的是本 crate（服务器/工具侧）；w3jassvm 经
//! [`SimBackend`] 回调落世界，自身不依赖 w3sim——VM 保持纯净（语料测试、
//! `w3cli jass` 工具照旧独立跑），构建图新增的边只有本 crate → 两端。
//!
//! 泵序（每 tick，顺序即规范）：
//! `advance_clock(0.05)` 先行——脚本计时器/触发器到期，CreateUnit 在
//! backend 在位时同步落世界；随后 `backend.advance_with_deaths()` ——
//! 世界推进一步；第三拍**死亡回灌**（3.5）：世界击杀的 victim 经
//! `sync_world_deaths` 翻死 VM 单位并点火死亡触发器（同 tick 闭环）。
//! 顺序保证：脚本本 tick 生成的单位下一 tick 起进世界流水。
//!
//! 创建桥支持 CreateUnit/AtLoc 与可选对象目录（with_unit_data）；
//! 句柄↔世界 id 双向映射在 w3jassvm::interp::sim。
//! 观测走 VM 侧（[`ScriptedGame::vm`] 的 `sim_bridged_units`）。世界的直接
//! 只读访问、移动同步、指令族（IssueOrder）余量、真图 arena 是后续刀——
//! 世界在 backend 内，外部访问面等 w3server 快照需求落地时一并设计。
//!
//! 地形读三件套（GetTerrainType/Variance、IsPointBlighted）真值 = w3e 数据：
//! [`ScriptedGame::with_terrain`] 挂图后经 backend 供值（不挂 = 零值）。
//! [`ScriptedGame::with_unit_data`] 再挂合并后的单位目录，为世界和 VM 的出生
//! 状态提供数值；未知 rawcode 保留占位行为，缺父本由目录 orphans 如实记录。
//!
//! 指令入口 [`ScriptedGame::chat`]：宿主把玩家指令（"-ap" 等模式选择）注入
//! VM 的 chat 触发管线——真图"模式选择 → 周期出兵"链路的起点。

use w3formats::w3e::Terrain;
use w3jassvm::{
    AbilityProfileWire, HeroSeed, Interp, SimBackend, UnitClassification, UnitInitialState,
    WorldDeath, WorldSpell,
};
use w3objdata::{ArmorKind, AttackKind, UnitCatalog, UnitData};
use w3sim::{ArmorType, AttackProfile, AttackType, Def, Order, UnitDefinition, World};

/// 引擎逻辑步长（秒）：20Hz，与 w3sim 每 tick 一步一致
pub const TICK_SECONDS: f32 = 0.05;

/// 远程弹道速度（每 tick 位移 = 1000 世界单位/秒）。真值在 Profile TXT 段
/// （Missilespeed，元数据键 ua1z）——该段未接线（路线图余量），v1 全远程
/// 统一常量，**假设档记此处**；Profile 接线后改为逐单位真值
pub const PROJECTILE_SPEED_PER_TICK: f32 = 1000.0 * TICK_SECONDS;

/// 出生信息（XP 分摊要的归属/英雄性/等级）。世界 Entity 的 owner 是
/// None（脚本单位只落 team）、kind 一律 Script——归属与英雄性只有桥
/// 在 spawn 时按目录记下。键 = 世界 id，despawn 时清位
struct SpawnInfo {
    owner_slot: u8,
    is_hero: bool,
    /// ulev（UnitBalance.level）——被杀单位等级，授予表行键
    level: u32,
}

/// w3sim::World 的 backend 适配器（注入 VM；World 由它持有）
/// 寻格网格（2.5 收官件）：w3map::WalkGrid 的桥侧自持形态（构建图隔离
/// ——桥不依赖 w3map，w3cli 装配时转换五字段）。格 32 单位、行 0 = 南、
/// 1 = 可走（CANT_WALK/BORDER 均清位——谓词与 w3map 同规）
pub struct PathGrid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
    pub left: f32,
    pub bottom: f32,
}

struct WorldBackend {
    world: World,
    /// 真图地形（w3e 解析结果）；缺席 = 无地形概念，查询族答零值
    terrain: Option<Terrain>,
    /// 写侧地形态台账（2.5）：格(col,row) → (地面地块槽, 变体)；荒芜格 →
    /// 覆盖。查询**先查台账再落 w3e 初值**——w3e.rs「接上后本查询改走动态
    /// 台账」的兑现。单键读写永不迭代（确定性纪律）
    terrain_edits: std::collections::HashMap<(i32, i32), (usize, u8)>,
    blight_edits: std::collections::HashMap<(i32, i32), bool>,
    /// 写侧地形态累计格数（观测计数——combat_events 同款先例）
    terrain_edits_made: u64,
    /// 寻格网格（None = 无 wpm 概念，WALKABILITY 恒 true——不设障）
    pathing: Option<w3jassvm::PathGridWire>,
    /// SetTerrainPathable 覆盖层：格 → 可走性覆盖（v1 仅 WALKABILITY）
    pathable_edits: std::collections::HashMap<(i32, i32), bool>,
    units: UnitCatalog,
    /// 出生点记忆（观测：units_displaced_total 用；只查+计数，不参与模拟）
    spawns: std::collections::HashMap<u32, (f32, f32)>,
    info: std::collections::HashMap<u32, SpawnInfo>,
    /// 引擎 XP 分摊圈半径（misc HeroExpRange 覆盖；默认 melee 1200——
    /// warcraft3.info 实证。DotA=0.0：引擎分摊惰性，脚本自管 XP）
    xp_range: f32,
    /// 累计出生数（观测：与 spawns 图不同**不随 despawn 清位**——真图
    /// 「造了又移除」的 dummy 周期在 bridged 计数上不可见，出生流量是
    /// 唯一诚实信号，3.5 死亡同步起用于 e2e 的倒计时活跃断言）
    spawned_total: u64,
    /// 累计交战事件数（观测：Damage/Died 计数）
    combat_events: u64,
}

/// melee 默认授予表（按被杀单位等级 1..=10，下标 0 基）。社区资料两说
/// （warcraft3.info 全表在图片里），25/40/65… 为主流记忆——**假设档**，
/// 终审挂 4.3 真机录像回归；>10 级用末值，0 级（无目录/占位）不授予
const XP_AWARD: [i32; 10] = [25, 40, 65, 105, 165, 260, 410, 640, 950, 1250];

/// 引擎分摊圈默认（warcraft3.info 文本实证：melee 默认 1200）
const DEFAULT_XP_RANGE: f32 = 1200.0;

fn xp_award(level: u32) -> i32 {
    if level == 0 {
        0
    } else {
        XP_AWARD[(level.min(10) - 1) as usize]
    }
}

impl SimBackend for WorldBackend {
    fn spawn_unit(&mut self, owner: u8, typeid: i32, x: f32, y: f32, _face: f32) -> u32 {
        let (id, info) = match self.units.units.get(&typeid.to_be_bytes()) {
            Some(data) => {
                let id = self
                    .world
                    .spawn_defined_script(owner, x, y, definition(typeid, data));
                // 攻击时序画像（战斗 v1）：攻击点 µs → tick 量化（ADR-0005 同
                // 纪律：+0.5 舍入到 µs 再 div_ceil 半步）；远程挂弹道速度
                let ap_micros = (f64::from(data.attack_point) * 1_000_000.0 + 0.5) as u64;
                // 弹道速度真值（Profile 段 Missilespeed，③ 刀已供数）：
                // 远程且段内有键 → 每秒速度量化到每 tick（hrif 1900/Hamg 900
                // 语料锁）；远程无键 → 引擎默认 1000 u/s 常量兜底（假设档）
                let projectile = if data.is_ranged {
                    Some(
                        data.projectile_speed
                            .map_or(PROJECTILE_SPEED_PER_TICK, |v| v * TICK_SECONDS),
                    )
                } else {
                    None
                };
                self.world.set_attack_profile(
                    id,
                    AttackProfile {
                        attack_point: ap_micros.div_ceil(50_000).min(u64::from(u32::MAX)) as u32,
                        projectile,
                    },
                );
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
                self.world.spawn_script(owner, x, y),
                SpawnInfo {
                    owner_slot: owner,
                    is_hero: false,
                    level: 0,
                },
            ),
        };
        self.spawns.insert(id, (x, y));
        self.info.insert(id, info);
        self.spawned_total += 1;
        id
    }

    fn unit_initial_state(&mut self, typeid: i32) -> Option<UnitInitialState> {
        let data = self.units.units.get(&typeid.to_be_bytes())?;
        Some(UnitInitialState {
            max_life: data.max_life.round() as u32 as f32,
            max_mana: data.max_mana,
            initial_mana: data.initial_mana,
            class: UnitClassification {
                is_hero: data.is_hero,
                is_building: data.is_building,
                moves_ground: data.moves_ground,
                moves_flying: data.moves_flying,
                // bit 布局与 objdata::units::CLASS_* 同值对应（1<<UNIT_TYPE 码）
                classes: data.classes,
            },
            // 三围种子（3.5 提交 3）：基值四舍五入整型（GetHeroStr 读数）、
            // 成长 unreal 原值（VM 侧小数累加器保精）
            hero: data.is_hero.then_some(HeroSeed {
                str: data.hero_str.round() as i32,
                agi: data.hero_agi.round() as i32,
                int: data.hero_int.round() as i32,
                str_growth: data.hero_str_growth,
                agi_growth: data.hero_agi_growth,
                int_growth: data.hero_int_growth,
            }),
        })
    }

    fn advance(&mut self) {
        self.combat_events += self
            .world
            .step()
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    w3sim::SimEvent::Damage { .. } | w3sim::SimEvent::Died { .. }
                )
            })
            .count() as u64;
    }

    /// 世界推进一步并回报死亡（3.5 死亡同步链供给面）：计数口径与
    /// advance 相同（Damage/Died 都进 combat_events），Died 另带上报
    /// （含 melee 分摊 XP 授予名单——xp_grants）。
    /// 顺序 = 世界事件序（combat 逐结算序，确定）
    fn advance_with_deaths(&mut self) -> Vec<WorldDeath> {
        let events = self.world.step();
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
        self.world.despawn(unit)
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
        self.world.apply(Order::Move { unit, x, y }).is_ok()
    }

    fn order_attack(&mut self, unit: u32, target: u32) -> bool {
        self.world.apply(Order::Attack { unit, target }).is_ok()
    }

    fn order_stop(&mut self, unit: u32) -> bool {
        self.world.apply(Order::Stop { unit }).is_ok()
    }

    /// 攻击移动 = apply(Move)（清姿态）成功后再开姿态——顺序保证标志存活
    fn order_attack_move(&mut self, unit: u32, x: f32, y: f32) -> bool {
        self.world.apply(Order::Move { unit, x, y }).is_ok()
            && self.world.set_auto_acquire(unit, true)
    }

    // —— 观测计数（coverage/e2e 的兵线验证信号；只读不参与模拟语义）——
    fn combat_events_total(&mut self) -> u64 {
        self.combat_events
    }

    fn units_displaced_total(&mut self) -> u64 {
        self.spawns
            .iter()
            .filter(|(id, (sx, sy))| {
                self.world.entity(**id).is_some_and(|e| {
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
        self.world.order_cast(unit, ability, level, target, point)
    }

    fn spell_events(&mut self) -> Vec<WorldSpell> {
        self.world
            .drain_spell_events()
            .into_iter()
            .map(|e| WorldSpell {
                caster: e.caster,
                ability: e.ability,
                phase: e.phase.tag() as u8,
                target: e.target,
                x: e.x,
                y: e.y,
                mana_after: e.mana_after,
            })
            .collect()
    }

    fn set_ability_profiles(&mut self, profiles: Vec<AbilityProfileWire>) {
        for p in profiles {
            self.world.register_spell_profile(
                p.ability,
                p.level,
                w3sim::SpellProfile {
                    cast_point: p.cast_point,
                    mana_cost: p.mana_cost,
                    cooldown: p.cooldown,
                    range: p.range,
                },
            );
        }
    }
}

impl WorldBackend {
    /// 未钳位格坐标（越界 None——写侧不落边界；读侧 w3e 自钳语义不变）
    fn cell_of(&self, x: f32, y: f32) -> Option<(i32, i32)> {
        let t = self.terrain.as_ref()?;
        let col = ((x - t.offset_left) / w3formats::w3e::TILE_SIZE).floor() as i32;
        let row = ((y - t.offset_bottom) / w3formats::w3e::TILE_SIZE).floor() as i32;
        (col >= 0 && row >= 0 && (col as usize) < t.width && (row as usize) < t.height)
            .then_some((col, row))
    }

    /// melee 分摊（3.5 击杀 XP）：被杀单位等级查授予表 → 击杀者玩家的
    /// 分摊圈内存活英雄均分（floor 均摊、余数逐个给世界 id 序最小者——
    /// 取整规则假设档）。圈半径 = xp_range（misc HeroExpRange 覆盖；
    /// DotA=0.0 即引擎分摊惰性——XP 分发是脚本系统的职责，引擎如实不掺和）
    fn xp_grants(&self, victim: u32, killer: Option<u32>, x: f32, y: f32) -> Vec<(u32, i32)> {
        let Some(killer) = killer else {
            return Vec::new();
        };
        let Some(ki) = self.info.get(&killer) else {
            return Vec::new();
        };
        let award = xp_award(self.info.get(&victim).map_or(0, |i| i.level));
        if award <= 0 {
            return Vec::new();
        }
        let r2 = self.xp_range * self.xp_range;
        let heroes: Vec<u32> = self
            .world
            .entities
            .iter()
            .filter(|e| e.is_alive())
            .filter(|e| {
                self.info
                    .get(&e.id)
                    .is_some_and(|i| i.is_hero && i.owner_slot == ki.owner_slot)
            })
            .filter(|e| {
                let (dx, dy) = (e.x - x, e.y - y);
                dx * dx + dy * dy <= r2
            })
            .map(|e| e.id)
            .collect();
        if heroes.is_empty() {
            return Vec::new();
        }
        // entities Vec 序 = id 升序（next_id 单调递增）——余数归序最小者确定
        let n = heroes.len() as i32;
        let per = award / n;
        let mut rem = award % n;
        heroes
            .into_iter()
            .map(|id| {
                let grant = per + i32::from(rem > 0);
                rem -= i32::from(rem > 0);
                (id, grant)
            })
            .collect()
    }
}

/// 脚本驱动的对局：VM 泵时钟、世界推 tick，CreateUnit 同步双向。
pub struct ScriptedGame<'a> {
    vm: Interp<'a>,
    /// 累计世界死亡同步数（观测：deaths_synced_total——兵线真实阵亡信号）
    deaths_synced: u64,
}

impl<'a> ScriptedGame<'a> {
    /// 组装：VM（已 load/init_globals，config/main 由调用方决定）+ 世界。
    /// 世界内容全部由脚本驱动——用 [`World::empty`] 造空场
    pub fn new(vm: Interp<'a>, world: World) -> Self {
        Self::with_unit_data(vm, world, None, UnitCatalog::default())
    }

    /// [`new`] + 挂真图地形：GetTerrainType/GetTerrainVariance/IsPointBlighted
    /// 自此答 w3e 真值（世界仍由脚本驱动；arena 与 w3e 各管各的坐标面）
    pub fn with_terrain(vm: Interp<'a>, world: World, terrain: Terrain) -> Self {
        Self::with_unit_data(vm, world, Some(terrain), UnitCatalog::default())
    }

    /// 挂寻格网格（2.5 收官件）：IsTerrainPathable/SetTerrainPathable 的
    /// WALKABILITY 真值自此走 wpm 口径（CANT_WALK/BORDER 均不可走）+
    /// 写侧覆盖层。None 缺席 = 不设障（trait 默认语义）
    pub fn with_pathing(mut self, grid: PathGrid) -> Self {
        let wire = w3jassvm::PathGridWire {
            width: grid.width,
            height: grid.height,
            cells: grid.cells,
            left: grid.left,
            bottom: grid.bottom,
        };
        self.vm.with_sim_backend(|b| b.set_pathing_grid(wire));
        self
    }

    /// 挂 item 名册（3.4 ItemData 消费面）：从 w3objdata ItemCatalog 拷贝成
    /// VM 侧名册（构建图隔离——桥做数值搬运，classify 分类位同款先例）。
    /// GetItemName/Level/Type 与 IsItem(Powerup|Sellable)/IsItemId 族自此
    /// 答真值；ItemClass → ITEM_TYPE_* 码按 1.27 生效版 common.j 实证序映射
    pub fn with_item_catalog(mut self, catalog: &w3objdata::ItemCatalog) -> Self {
        let entries = catalog.items.iter().map(|(id, d)| {
            let item_type = match d.class {
                w3objdata::ItemClass::Permanent => 0,
                w3objdata::ItemClass::Charged => 1,
                w3objdata::ItemClass::PowerUp => 2,
                w3objdata::ItemClass::Artifact => 3,
                w3objdata::ItemClass::Purchasable => 4,
                w3objdata::ItemClass::Campaign => 5,
                w3objdata::ItemClass::Miscellaneous => 6,
            };
            (
                u32::from_be_bytes(*id) as i32,
                w3jassvm::ItemInfo {
                    name: d.name.clone(),
                    level: d.level,
                    item_type,
                    powerup: d.powerup,
                    sellable: d.sellable,
                    pawnable: d.pawnable,
                    ability_ids: d
                        .ability_ids
                        .iter()
                        .map(|a| u32::from_be_bytes(*a) as i32)
                        .collect(),
                },
            )
        });
        self.vm.set_item_catalog(entries);
        self
    }

    /// 同时挂载已合并单位数值与可选地形；应在执行 config/main 前调用。
    /// 未在目录内的 rawcode 继续按无数值的 Script 占位，不伪造父本。
    pub fn with_unit_data(
        vm: Interp<'a>,
        world: World,
        terrain: Option<Terrain>,
        units: UnitCatalog,
    ) -> Self {
        let mut vm = vm;
        vm.set_sim_backend(Box::new(WorldBackend {
            world,
            terrain,
            terrain_edits: std::collections::HashMap::new(),
            blight_edits: std::collections::HashMap::new(),
            terrain_edits_made: 0,
            pathing: None,
            pathable_edits: std::collections::HashMap::new(),
            units,
            spawns: std::collections::HashMap::new(),
            info: std::collections::HashMap::new(),
            xp_range: DEFAULT_XP_RANGE,
            spawned_total: 0,
            combat_events: 0,
        }));
        Self {
            vm,
            deaths_synced: 0,
        }
    }

    /// 推一个引擎 tick：脚本时钟先行、世界随后、**世界死亡回灌第三拍**
    /// （顺序见模块注释——3.5 起死亡同步进规范泵序：世界击杀的 victim
    /// 在同 tick 内翻死 VM 单位并点火死亡触发器）。脚本回调内的执行错误
    /// 原样上抛（同 advance_clock 契约）
    pub fn step(&mut self) -> Result<(), w3jassvm::ExecError> {
        self.vm.advance_clock(TICK_SECONDS)?;
        let deaths = self
            .vm
            .with_sim_backend(|b| b.advance_with_deaths())
            .unwrap_or_default();
        if !deaths.is_empty() {
            self.deaths_synced += deaths.len() as u64;
            self.vm.sync_world_deaths(deaths)?;
        }
        // 第四拍（3.3）：世界施法相位回灌——法力同步先行（handler 读到的
        // GetUnitState(MANA) 已是扣费后值），再按序五相位点火。顺序与
        // 死亡同步同理：世界先走完，脚本在同泵内看到结果
        let spells = self
            .vm
            .with_sim_backend(|b| b.spell_events())
            .unwrap_or_default();
        if !spells.is_empty() {
            spell::dispatch(&mut self.vm, spells)?;
        }
        Ok(())
    }

    /// 观测：累计世界死亡同步数（世界击杀 → VM 翻死的次数）——
    /// 兵线真实阵亡/死亡事件点火的 e2e 信号
    pub fn deaths_synced_total(&self) -> u64 {
        self.deaths_synced
    }

    /// 观测透传：世界累计交战事件数（Damage/Died）——coverage/e2e 的
    /// 兵线接触信号
    pub fn combat_events_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.combat_events_total())
            .unwrap_or(0)
    }

    /// 观测透传：离出生点超 4 格（128 单位）的单位数——兵线开拔信号
    pub fn units_displaced_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.units_displaced_total())
            .unwrap_or(0)
    }

    /// 观测透传：累计单位出生数（不随移除清位）——「造了又移除」的
    /// dummy 周期（真图倒计时中期计时器）在 bridged 计数上不可见，
    /// 出生流量是唯一诚实信号
    /// 写侧地形态累计格数（2.5 恢复链 e2e 观测面）
    pub fn terrain_edits_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.terrain_edits_total())
            .unwrap_or(0)
    }

    pub fn units_spawned_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.units_spawned_total())
            .unwrap_or(0)
    }

    /// 执行脚本入口（config/main）——backend 在位，期间的 CreateUnit
    /// 同步落世界。main 应在 step 泵开始前调完
    pub fn call(&mut self, name: &str) -> Result<w3jassvm::Value, w3jassvm::ExecError> {
        self.vm.call(name)
    }

    /// 设置规范视点槽（ADR-0009 的桥侧透传，第二十八刀留言缝）：此后
    /// GetLocalPlayer 答该槽玩家——真图宿主同步门（==WO）与 gamecache
    /// Sync 链路自此点火。DotA 泵建议槽 1（WO）。应在 config/main 前调
    pub fn set_local_player(&mut self, slot: usize) {
        self.vm.set_local_player(slot);
    }

    /// 槽位/控制器真值注入（2.6）：会话开局布局——DotA 12 人局 =
    /// 0..=11 Playing/User、12..=15 Empty/None。应与 misc/local_player
    /// 同期（config 前）调；未注入走独立 VM 默认
    pub fn set_player_slot_state(&mut self, slot: usize, state: w3jassvm::SlotState) {
        self.vm.set_player_slot_state(slot, state);
    }

    pub fn set_player_control(&mut self, slot: usize, control: w3jassvm::PlayerControl) {
        self.vm.set_player_control(slot, control);
    }

    /// 挂 gameplay constants（`war3mapMisc.txt` → [`w3objdata::MiscData`]，
    /// 3.5）：NeedHeroXP 换 VM 英雄门槛表、HeroExpRange 覆盖引擎分摊圈。
    /// 应在 config/main 前调；缺席键不动默认（门槛 = 标准对战表、
    /// 圈 = melee 1200）
    pub fn apply_misc(&mut self, misc: &w3objdata::MiscData) {
        if let Some(need) = &misc.hero_xp_needed {
            self.vm.set_hero_xp_thresholds(need);
        }
        if let Some(range) = misc.hero_xp_range {
            self.vm.with_sim_backend(|b| b.set_hero_xp_range(range));
        }
    }

    /// 玩家聊天注入（模式选择的入口）：按注册序点燃该玩家命中的 chat
    /// 触发器（chat 域第十七刀的点火面）。slot = 玩家槽位 0..=15。
    /// 真图 WO（聊天注册者）实证解析为 Player(1)，但宿主不必预判——
    /// 对全部槽位逐一点火即桩免疫（只有注册者的触发器命中）
    pub fn chat(&mut self, slot: u8, msg: &str) -> Result<(), w3jassvm::ExecError> {
        self.vm
            .fire_player_chat(w3jassvm::Handle(w3jassvm::PLAYER_BASE + slot as u32), msg)
    }

    /// VM 只读访问（统计/桥接观测：`sim_bridged_units`、`global` 等）
    pub fn vm(&self) -> &Interp<'a> {
        &self.vm
    }
}

/// objdata 的世界单位/秒 → 模拟每 tick 数值。伤害 = 下限 + 骰子（模拟侧
/// 原版 PRNG 逐骰真分布）；减免（攻击×护甲类型表 + 护甲值公式）在模拟侧
/// impact 时刻结算。枚举映射是双 crate 同值集的桥（classify 分类位格局）。
fn definition(type_id: i32, data: &UnitData) -> UnitDefinition {
    let (min, max) = data.damage_range();
    let attack_micros = (f64::from(data.attack_interval) * 1_000_000.0 + 0.5) as u64;
    UnitDefinition {
        type_id,
        base: Def {
            max_hp: data.max_life.round() as u32,
            speed: data.move_speed * TICK_SECONDS,
            damage: min as u32,
            range: data.attack_range,
            cooldown: attack_micros.div_ceil(50_000).min(u64::from(u32::MAX)) as u32,
            aggro: data.acquisition_range,
            vision: data.day_vision,
            true_sight: 0.0,
            // ucol 真值（第四十刀数据侧 → 本刀桥腿闭缝）：UnitUI.slk
            // collisionSize，运行时按 collision::tiered 量化成方形档位
            collision: data.collision_size,
        },
        armor: data.armor,
        max_mana: data.max_mana,
        initial_mana: data.initial_mana.min(data.max_mana),
        damage_max: max as u32,
        night_vision: data.night_vision,
        damage_dice: data.damage_dice.floor().max(0.0) as u32,
        damage_sides: data.damage_sides.floor().max(0.0) as u32,
        attack_type: map_attack(data.attack_type),
        armor_type: map_armor(data.armor_type),
    }
}

fn map_attack(k: AttackKind) -> AttackType {
    match k {
        AttackKind::Normal => AttackType::Normal,
        AttackKind::Piercing => AttackType::Piercing,
        AttackKind::Siege => AttackType::Siege,
        AttackKind::Magic => AttackType::Magic,
        AttackKind::Chaos => AttackType::Chaos,
        AttackKind::Hero => AttackType::Hero,
        AttackKind::Spell => AttackType::Spell,
    }
}

fn map_armor(k: ArmorKind) -> ArmorType {
    match k {
        ArmorKind::Light => ArmorType::Light,
        ArmorKind::Medium => ArmorType::Medium,
        ArmorKind::Heavy => ArmorType::Heavy,
        ArmorKind::Fortified => ArmorType::Fortified,
        ArmorKind::Hero => ArmorType::Hero,
        ArmorKind::Unarmored => ArmorType::Unarmored,
        ArmorKind::Divine => ArmorType::Divine,
    }
}

mod spell;

#[cfg(test)]
mod tests;
