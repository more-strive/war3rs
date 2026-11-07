//! 模拟世界 —— 行为部分：tick 流水、指令应用、确定性哈希。
//!
//! 类型与数值表见 [`crate::entity`]，竞技场几何见 [`crate::arena`]。

use crate::arena::{anchors, single_lane_3v3, single_lane_5v5, Arena};
use crate::rng::Rng;
use crate::{
    def, pathing, AttackProfile, Entity, EntityId, EquipStatBonus, Kind, PlayerId, Projectile,
    SimEvent, Tick, UnitDefinition,
};

mod ai;
pub(crate) mod buff;
mod cast;
mod collision;
mod combat;
pub(crate) mod day;
mod equip;
mod hash;
pub mod morph;
pub(crate) mod orderev;
mod orders;
mod regen;
mod spatial;
mod vitals;

pub use day::{DayCycle, TICK_SECONDS};

/// 出兵波间隔（15 s @ 20Hz）
pub const WAVE_INTERVAL: Tick = 300;
/// 首波兵
pub const FIRST_WAVE: Tick = 50;
/// 每波近战数（每队）
pub const WAVE_SIZE: usize = 3;
/// 场上近战上限（双队合计；无对局收束机制前的运行时守卫）
pub const MAX_ALIVE_MELEE: usize = 120;

/// 移动速度硬上限（u/s，第一百八十九刀）：原版移速封顶 522（`AIms` 顶档
/// 冲刺 522 即为此值语料；TFT 面板上限同数）。消费点在移动拍——**先合
/// 加法通道再封顶，减速乘在封顶后**（原版语义：加成后总速受 522 天花板，
/// 减速再把上限内速度乘下来）。0.05s × 522 = 26.1/tick
pub const MAX_MOVE_SPEED: f32 = 522.0;

/// 用物品旁路请求（真人操作链第一刀）：`(单位, 槽位 0..=5, 目标, 落点)`。
/// 目标形式落点不参与（0 填充）；点形式目标为 None——两形与线格式约定
/// 一致。世界侧只做常规闸，语义闸（槽位/物品/施法）在桥消费拍
pub type UseItemRequest = (EntityId, u8, Option<EntityId>, (f32, f32));

/// 模拟世界。所有遍历按 `entities` 的 Vec 顺序（= id 升序）进行
pub struct World {
    pub tick: Tick,
    pub arena: Arena,
    /// id 升序（分配单调 + 清理保序）——勿在外部改动顺序
    pub entities: Vec<Entity>,
    /// 在飞弹道（Vec 序 = 发射序；行为见 world::combat）
    pub projectiles: Vec<Projectile>,
    next_id: EntityId,
    next_projectile_seq: u64,
    next_wave: Tick,
    /// 掷骰种子流（战斗出手时消费；**不进哈希**——世界历史的确定派生，
    /// 见 rng 模块注释。v1 固定默认种子，对局种子将来随 w3replay 头接入）
    pub(crate) rng: Rng,
    /// 对局胜者（某队古树被摧毁后冻结）
    pub winner: Option<u8>,
    /// 施法画像表（(4CC, 等级) → 前置/耗蓝/冷却/射程）。只查不遍历——
    /// 哈希侧按键排序后入列（确定性）；桥逐级注入（cast.rs）
    pub(crate) spell_profiles: std::collections::HashMap<(i32, u8), crate::SpellProfile>,
    /// 施法相位事件累积（受令的 Channel + 施法拍产物）；桥每泵 drain 回灌
    pub(crate) spell_events: Vec<crate::SpellEvent>,
    /// buff 画像表（(4CC, 等级) → 效果表，3.11c）。只查不遍历（哈希侧
    /// 排序入列）；桥逐级注入（buff.rs）
    pub(crate) buff_profiles: std::collections::HashMap<(i32, u8), Vec<crate::BuffEffect>>,
    /// buff 生命周期事件累积（施加/过期）；桥每泵 drain 回灌
    pub(crate) buff_events: Vec<crate::BuffEvent>,
    /// 变身画像（勘察切片③）：(技能, 级) → 换装定义 + 持续 tick——
    /// 桥按 AEme 族逐级注册，Effect 相位消费（spell_profiles 同款）
    pub(crate) morph_profiles: std::collections::HashMap<(i32, u8), morph::MorphProfile>,
    /// 发令事件队列（apply Ok 入队；drain_order_events 取走——139/141 单源）
    pub(crate) order_events: Vec<orderev::OrderEvent>,
    /// 昼夜钟位（小时 0..24，昼夜时钟刀）：定率推进 + 脚本跳变（misc
    /// 三键真值 480s/6/18，见 day 模块）。入哈希——雾视野消费面
    pub time_of_day: f32,
    /// 昼夜周期参数（misc 覆盖；默认 = 底表真值）
    pub(crate) day: DayCycle,
    /// 破隐重隐等待（fade 真值刀）：默认 = CLOAK_FADE_TICKS（InvisSpeed
    /// 0.4s × 20Hz = 8 tick）；misc 覆盖经桥量化注入（apply_misc）
    pub(crate) recloak_ticks: u32,
    /// 购买请求旁路（3.4 购买链）：apply 收令入队，桥泵每步 drain 走
    /// VM engine_buy_item。不进哈希——同 tick 被桥消费，非持久世界态
    pub(crate) buy_requests: Vec<(EntityId, EntityId, i32)>,
    /// 用物品请求旁路（真人操作链第一刀）：apply 收令入队，桥泵每步
    /// drain 走 VM engine_use_item（槽位 → 物品 4CC → 首技能 →
    /// cast_ability，UnitUseItem native 同构）。不进哈希——同
    /// buy_requests 纪律
    pub(crate) use_item_requests: Vec<UseItemRequest>,
    /// 学技能请求旁路（真人操作链第二刀）：`(单位, 技能 4CC)`，apply
    /// 收令入队，桥泵每步 drain 走 VM engine_learn_skill（技能点/技能册
    /// /上限/习得等级四闸 + 消点 + IncUnitAbilityLevel native 同构）。
    /// 不进哈希——同 buy_requests 纪律
    pub(crate) learn_requests: Vec<(EntityId, i32)>,
    /// 夜型回复单位（RegenType=night，158 刀）：id 集，桥 spawn 时登记。
    /// HP 回复拍只在夜间生效（昼=0）；入哈希（BTreeSet 序 = id 序确定性）
    pub(crate) night_regen: std::collections::BTreeSet<EntityId>,
}

impl World {
    /// 自制单路 3v3：两古树 + 每队 3 英雄（英雄 id 3..=8，槽位 0..=5）。
    /// 每队 3 号英雄是**影袭者**（永久隐身）——隐身/真视语义的确定性载体
    pub fn new_single_lane_3v3() -> Self {
        Self::new_single_lane(3)
    }

    /// 自制单路 5v5（DoD 10 人局）：两古树 + 每队 5 英雄（槽位 0..=9）。
    /// 每队三号位（i==2）仍是影袭者——与 3v3 同一定义位，镜像对称
    pub fn new_single_lane_5v5() -> Self {
        Self::new_single_lane(5)
    }

    fn new_single_lane(per_team: usize) -> Self {
        let arena = if per_team <= 3 {
            single_lane_3v3()
        } else {
            single_lane_5v5()
        };
        let mut w = Self {
            tick: 0,
            arena,
            entities: Vec::new(),
            projectiles: Vec::new(),
            next_id: 1,
            next_projectile_seq: 1,
            next_wave: FIRST_WAVE,
            rng: Rng::new(),
            winner: None,
            spell_profiles: std::collections::HashMap::new(),
            spell_events: Vec::new(),
            buff_profiles: std::collections::HashMap::new(),
            buff_events: Vec::new(),
            morph_profiles: std::collections::HashMap::new(),
            order_events: Vec::new(),
            time_of_day: day::START_HOUR,
            day: DayCycle::default(),
            recloak_ticks: crate::entity::CLOAK_FADE_TICKS,
            buy_requests: Vec::new(),
            use_item_requests: Vec::new(),
            learn_requests: Vec::new(),
            night_regen: std::collections::BTreeSet::new(),
        };
        w.spawn(Kind::Ancient, 0, None, anchors::WEST_ANCIENT);
        w.spawn(Kind::Ancient, 1, None, anchors::EAST_ANCIENT);
        let ys: &[f32] = if per_team <= 3 {
            &anchors::HERO_Y
        } else {
            &anchors::HERO_Y5
        };
        for (i, &y) in ys.iter().enumerate().take(per_team) {
            let west = w.spawn(
                Kind::Hero,
                0,
                Some(i as PlayerId),
                (anchors::WEST_HERO_X, y),
            );
            let east = w.spawn(
                Kind::Hero,
                1,
                Some((per_team + i) as PlayerId),
                (anchors::EAST_HERO_X, y),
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
            invulnerable: false,
            life_offset: 0.0,
            goal: None,
            path: Vec::new(),
            attack: None,
            auto_acquire: false,
            cooldown: 0,
            profile: AttackProfile::default(),
            backswing: 0,
            windup: None,
            invisible: false,
            recloak: None,
            mana: 0.0,
            regen_acc: 0.0,
            cast: None,
            slow: None,
            speed_bonus: 0.0,
            equip_stat: EquipStatBonus::default(),
            equip_applied: EquipStatBonus::default(),
            attack_speed_bonus: 0.0,
            crit_streak: 0,
            illusion: false,
            illus_life: None,
            illus_dmg_mult: 0.0,
            morph: None,
            order_queue: Vec::new(),
            ability_cds: Vec::new(),
            buffs: Vec::new(),
            invis_buffs: Vec::new(),
        });
        self.next_id += 1;
        id
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    /// 当前是否夜间（18:00–06:00，dusk/dawn 真值）——雾视野消费面
    /// （`Def::sight`）
    pub fn is_night(&self) -> bool {
        self.day.is_night(self.time_of_day)
    }

    /// 昼夜周期换装（misc 三键经桥注入；默认 = 底表真值 480/6/18）
    pub fn set_day_cycle(&mut self, cycle: DayCycle) {
        self.day = cycle;
    }

    /// 脚本跳钟（SetTimeOfDay / SetFloatGameState(TIME_OF_DAY)）：规范到
    /// 0..24。入哈希（跳变是模拟输入——重放须同跳）
    pub fn set_time_of_day(&mut self, hours: f32) {
        if hours.is_finite() {
            self.time_of_day = ((hours % 24.0) + 24.0) % 24.0;
        }
    }

    /// 重隐等待换装（fade 真值刀）：misc InvisSpeed 覆盖经桥量化注入；
    /// 不入哈希（初始化参数，day_cycle 同类）
    pub fn set_recloak_ticks(&mut self, ticks: u32) {
        self.recloak_ticks = ticks;
    }

    /// 重隐等待读回（观测/测试面）
    pub fn recloak_ticks(&self) -> u32 {
        self.recloak_ticks
    }

    /// 空世界（桥接用）：给定竞技场、零实体、不出兵——世界内容全部由
    /// 脚本侧 CreateUnit 驱动
    pub fn empty(arena: Arena) -> Self {
        Self {
            tick: 0,
            arena,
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
            morph_profiles: std::collections::HashMap::new(),
            order_events: Vec::new(),
            time_of_day: day::START_HOUR,
            day: DayCycle::default(),
            recloak_ticks: crate::entity::CLOAK_FADE_TICKS,
            buy_requests: Vec::new(),
            use_item_requests: Vec::new(),
            learn_requests: Vec::new(),
            night_regen: std::collections::BTreeSet::new(),
        }
    }

    /// 桥接入口：JASS CreateUnit 落世界（v0 一律 [`Kind::Script`] 摆件）。
    /// 阵营按 DotA 槽位约定：0..=4 近卫 / 5..=9 天灾 / 其余（含中立 15）→ 中立 2。
    /// owner 如实落位（CreateUnit 的 player 实参——91 刀前恒 None，脚本世界
    /// 所有权闸全关的根因；中立 15/电脑 10..=11 亦如实，无玩家可命即拒令）
    pub fn spawn_script(&mut self, owner_slot: u8, x: f32, y: f32) -> EntityId {
        let team = slot_team(owner_slot);
        self.spawn(Kind::Script, team, Some(owner_slot), (x, y))
    }

    /// 归属迁移（SetUnitOwner 世界腿，91 刀）：owner 落位 + 阵营随主
    /// （与 [`World::spawn_script`] 同约定——单一事实源；DotA ZO1 选人链
    /// 只在本方内转移，跨方转移同映射生效）。实体不在册 = false
    pub fn set_owner(&mut self, id: EntityId, owner_slot: u8) -> bool {
        match self.entity_mut(id) {
            Some(e) => {
                e.owner = Some(owner_slot);
                e.team = slot_team(owner_slot);
                true
            }
            None => false,
        }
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
        entity.mana = definition.initial_mana.min(definition.max_mana);
        entity.unit_definition = Some(definition);
        id
    }

    /// 带定义的古树类落世界（DoD 终局链 v0）：Kind 为 `Ancient`——step
    /// 清理拍见到它死亡即置 winner（[`World::step`] 判胜唯一入口）。
    /// 6.83d 的古树由脚本 CreateUnit 造，bridge 按 rawcode 识别后走本入口
    /// （识别锚待探针刀：is_building+hp 阈值/白名单候选，板面记档）；
    /// 其余数值/归属语义与 [`spawn_defined_script`] 完全同构。
    pub fn spawn_defined_ancient(
        &mut self,
        team: u8,
        x: f32,
        y: f32,
        definition: UnitDefinition,
    ) -> EntityId {
        let id = self.spawn(Kind::Ancient, team.min(1), None, (x, y));
        let entity = self.entity_mut(id).expect("刚创建");
        entity.hp = definition.base.max_hp;
        entity.mana = definition.initial_mana.min(definition.max_mana);
        entity.unit_definition = Some(definition);
        id
    }

    fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    /// 登记夜型回复单位（RegenType=night，桥 spawn 处调；幂等）。
    /// 定义换装/复活 id 不变——登记天然存活；despawn 清位（防陈旧 id 入哈希）
    pub fn set_night_regen(&mut self, id: EntityId) {
        self.night_regen.insert(id);
    }

    /// 夜型回复读回（观测/测试面）
    pub fn is_night_regen(&self, id: EntityId) -> bool {
        self.night_regen.contains(&id)
    }

    /// 按世界 id 移除实体（脚本 KillUnit/RemoveUnit 的世界侧同步，桥经
    /// despawn_unit 调）。调用时机在步与步之间：在飞弹道对失踪目标下一拍
    /// 自动消散、决策拍重采集意图，与 step 清理拍移除死者的下游行为同构
    /// （区别仅在于不产生 Died 事件——死亡归战斗结算，移除归脚本语义）。
    /// 返回是否确有此实体（幂等：重复移除如实 false）
    /// 幻象复制（幻象复制核刀，勘察 5e6e74d 切片①）：源实体全字段
    /// 复制 + 新 id + `illusion` 标记 + 寿命/吸收率——原版语义面：
    /// 继承源**当前** HP（非满血）、位置/朝向同源、寿命 = hero_dur 列
    /// （mirror 族 42s→tick 由调用方换算）、伤害吸收率 Data 列。
    /// 返回幻象 id；源不在场 = None。确定性：next_id 单调分配
    pub fn create_illusion(
        &mut self,
        source: EntityId,
        lifetime_ticks: u32,
        dmg_mult: f32,
    ) -> Option<EntityId> {
        let mut e = self.entities.iter().find(|e| e.id == source)?.clone();
        e.id = self.next_id;
        e.illusion = true;
        e.illus_life = Some(lifetime_ticks);
        e.illus_dmg_mult = dmg_mult;
        e.cast = None; // 施法态不复制（假设档：镜像瞬间的施法进度不继承）
        e.ability_cds.clear();
        // 指令态不复制（原版镜像站桩待命，勘察记档）：移动目标/寻路/
        // 攻击目标/指令队列全清（队列属指令态——幻象不继承原队）
        e.goal = None;
        e.path.clear();
        e.attack = None;
        e.order_queue.clear();
        self.next_id += 1;
        let id = e.id;
        self.entities.push(e);
        Some(id)
    }

    /// 幻象读回（`IsUnitIllusion` 真值源；非在场单位 = false）
    pub fn is_illusion(&self, id: EntityId) -> bool {
        self.entities.iter().any(|e| e.id == id && e.illusion)
    }

    pub fn despawn(&mut self, id: EntityId) -> bool {
        let before = self.entities.len();
        self.entities.retain(|e| e.id != id);
        self.night_regen.remove(&id); // 夜型登记随实体出表（防陈旧 id 入哈希）
        before != self.entities.len()
    }

    // 指令应用域（apply + 旁路队列取走）在 orders.rs（§4.1 一个命令域
    // 一个文件；购买/用物品旁路的语义闸在桥消费拍）

    /// attack-move 姿态开关（命令族 2.3 的桥接注入口）：on = goal 保留 +
    /// 逐 tick 自动索敌。apply 的显式指令一律先清此位——桥侧顺序 =
    /// apply(Move) 成功后再开位。无此实体返回 false
    pub fn set_auto_acquire(&mut self, id: EntityId, on: bool) -> bool {
        match self.entity_mut(id) {
            Some(e) => {
                e.auto_acquire = on;
                true
            }
            None => false,
        }
    }

    /// 推进一个 tick，返回本 tick 的事件（按发生顺序）
    pub fn step(&mut self) -> Vec<SimEvent> {
        let mut events = Vec::new();
        if self.winner.is_some() {
            return events;
        }
        self.tick += 1;
        // 昼夜钟（昼夜时钟刀）：定率推进（misc 三键），确定性 f32 累加
        self.time_of_day = (self.time_of_day + self.day.per_tick()) % 24.0;

        // —— timers：冷却 + 重隐 + buff 过期（条目到零即出列，保持单条目）——
        let mut buff_expiries: Vec<(EntityId, i32)> = Vec::new();
        let mut expired_illusions: Vec<EntityId> = Vec::new();
        for e in &mut self.entities {
            e.cooldown = e.cooldown.saturating_sub(1);
            e.backswing = e.backswing.saturating_sub(1); // 后摇窗递减（移动指令在 apply 里清零取消）
                                                         // 破隐窗口收口：倒计时归零即重隐（窗口内新交互会重置计时）
            if let Some(r) = &mut e.recloak {
                *r = r.saturating_sub(1);
                if *r == 0 {
                    e.recloak = None;
                    e.invisible = true;
                }
            }
            for cd in &mut e.ability_cds {
                cd.1 = cd.1.saturating_sub(1);
            }
            e.ability_cds.retain(|&(_, r)| r > 0);
            // 减速态递减（recloak 同款）：归零清除，移动拍自此恢复全速
            if let Some((_, _, r)) = &mut e.slow {
                *r = r.saturating_sub(1);
                if *r == 0 {
                    e.slow = None;
                }
            }
            buff::tick_down(e, &mut buff_expiries);
            // 幻象寿命递减（timers 同款）：归零收集消散（死亡事件抑制
            // 假设档——原版幻象到期消散不触发死亡奖励/事件，勘察记档）
            if let Some(life) = &mut e.illus_life {
                *life = life.saturating_sub(1);
                if *life == 0 {
                    expired_illusions.push(e.id);
                }
            }
        }
        for id in expired_illusions {
            self.despawn(id);
        }
        // 变身寿命（勘察切片③，timers 同段）：归零回归施法前快照
        morph::tick(self);
        for (id, code) in buff_expiries {
            // buff 临时隐身收口（110 刀）：过期码出侧面表；空 = 无源不复隐
            //（invisible 翻假 + 破隐窗口一并收口——无源不复活）
            if let Some(e) = self.entities.iter_mut().find(|e| e.id == id) {
                if e.invis_buffs.contains(&code) {
                    e.invis_buffs.retain(|&c| c != code);
                    if e.invis_buffs.is_empty() {
                        e.invisible = false;
                        e.recloak = None;
                    }
                }
            }
            self.buff_events.push(crate::BuffEvent {
                unit: id,
                buff: code,
                gained: false,
            });
        }

        // —— 回复拍（3.5 regen 管线，96 刀）：HP/MP 逐 tick 结算（timers 后、
        // 决策前——纯数值演化不读决策输入，见 regen 模块注释）——
        let night = self.is_night();
        regen::resolve(&mut self.entities, &self.night_regen, night);

        // —— AI 指令：小兵索敌 / attack-move 姿态（古树只执行显式指令）——
        // 决策与执行分两拍：先按 id 序读全场算好每个实体的行动，再统一应用，
        // 避免同 tick 内先手实体改变后手实体的决策输入（顺序效应是确定性的，但要显式）。
        let n = self.entities.len();
        // 攻击目标失效清账（ADR-0017 弹栈挂钩②）：显式攻击的目标已死/
        // 消失 = 该令完成——清 attack 并弹队首。cast 在身跳过（施法拍
        // 完成时弹——完成拍接管，不与挂钩③重复）。死亡清队随实体清场
        // 自然成立（队列属实体）。目标失效但队列空：行为与既有逐位一致
        // （attack 残留 Some(死 id) 时决策拍本就折叠成 Stand——清账只是
        // 把折叠显式化，队列空时不改观感）
        for idx in 0..n {
            let (attack, casting, alive) = {
                let e = &self.entities[idx];
                (e.attack, e.cast.is_some(), e.is_alive())
            };
            if !alive || casting {
                continue;
            }
            let Some(t) = attack else { continue };
            let gone = !self.entity(t).is_some_and(|e| e.is_alive());
            if gone {
                let id = self.entities[idx].id;
                self.entities[idx].attack = None;
                self.advance_queue(id);
            }
        }
        let mut acts: Vec<Act> = Vec::with_capacity(n);
        for (i, e) in self.entities.iter().enumerate() {
            if !e.is_alive() {
                acts.push(Act::Stand);
                continue;
            }
            if e.cast.is_some() || buff::stunned(e) {
                // 施法中/眩晕不攻击（施法拍语义；眩晕 → Stand 令 combat 拍
                // 清 windup——3.11c 门控之一）；移动拍另生根/止步
                acts.push(Act::Stand);
                continue;
            }
            match e.kind {
                Kind::Ancient => acts.push(Act::Stand),
                Kind::Melee => {
                    let a = ai::acquire(&self.entities, i);
                    acts.push(match a {
                        Some((j, in_range)) if in_range => Act::AttackAt(j),
                        Some((j, _)) => Act::Follow(j),
                        None => Act::March,
                    });
                }
                Kind::Hero | Kind::Script => {
                    // 显式 attack 指令驱动（v0 无自动反击）；无显式目标但持有
                    // attack-move 姿态 → 逐 tick 自动索敌（决策只读：不落
                    // e.attack，每 tick 重采集即"挽留"——目标出索敌圈即放行，
                    // 死亡即恢复行军，goal 从未被清）
                    match e.attack {
                        Some(tid) => match self
                            .entities
                            .iter()
                            .position(|t| t.id == tid && t.is_attackable())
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
                        None => {
                            acts.push(if e.auto_acquire && e.goal.is_some() {
                                match ai::acquire(&self.entities, i) {
                                    Some((j, true)) => Act::AttackAt(j),
                                    Some((j, false)) => Act::Follow(j),
                                    None => Act::Stand, // 无敌 → 移动拍按 goal 行军
                                }
                            } else {
                                Act::Stand // 移动在移动拍处理
                            });
                        }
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
            if !e.is_alive()
                || e.windup.is_some()
                || e.cast.is_some()
                || e.backswing > 0 // 后摇站桩（v2）：新移动指令立即取消（apply 清零）
                || buff::stunned(e)
                || matches!(act, Act::AttackAt(_))
            {
                // 挥击中（windup）/ 射程内攻击中（AttackAt）/ 眩晕（3.11c：
                // buff 在身寸步难行）止步：出手前置期与交战中的单位不移动
                //（attack-move 保留 goal 但交战时原地打——v0 显式攻击本就无
                // goal，此闸对既有路径零漂移；假设档同 windup）
                continue;
            }
            // 减速态折算步长（保留系数 × 全速；负系数防御性钳 0——
            // 桥侧已滤非正值，此处第二道闸）。装备加成（第一百八十六刀）
            // 是**加法通道**：原版语义 (基础 + 加成) × 保留系数——靴子
            // 与减速同时在场时减速也作用在加成后的总速上。
            // 522 u/s 天花板（第一百八十九刀）在加法通道之后、乘法通道
            // 之前：原版封顶的是「加成后的总速」，减速不把速度顶回天花板
            let base_len =
                (e.definition().speed + e.speed_bonus).min(MAX_MOVE_SPEED * TICK_SECONDS);
            let step_len = base_len * e.slow.map_or(1.0, |(f, _, _)| f.max(0.0));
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

            // 显式 goal 且无缓存路径：现算（起点格不可走则回退 v0 直线语义）。
            // **路径永远算向 goal**（非当前行动目的地——追击期 dest 是敌人，
            // v0 里 Follow 与 goal 互斥故旧写法等价；attack-move 打破互斥后
            // 敌位路径会在交战结束后冒充"到达"清掉行军目标）
            if let Some((g2x, g2y)) = goal.filter(|_| self.entities[i].path.is_empty()) {
                let start = self.arena.cell_of(ex, ey);
                let goal_cell = self.arena.cell_of(g2x, g2y);
                let grid = self.arena.path_grid();
                let wps: Vec<(f32, f32)> = match pathing::find_path(&grid, start, goal_cell) {
                    pathing::PathResult::Complete(cells) => {
                        let mut v: Vec<(f32, f32)> = cells[..cells.len().saturating_sub(1)]
                            .iter()
                            .map(|&(cx, cy)| self.arena.cell_center(cx, cy))
                            .collect();
                        v.push((g2x, g2y)); // 末拐点 = 精确目标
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

            // 当前行进目标：追击 = 直接瞄准目标（v0 语义——attack-move 的追击
            // 要真正逼近敌人，不沿 goal 旧路径走过；交战结束后沿旧路径恢复
            // 行军，段被挡时保险丝重算——假设档记此）；否则路径下一拐点
            // （显式 goal），无路径则目的地点本身（推进）
            let (tx, ty) = if matches!(act, Act::Follow(_)) {
                (gx, gy)
            } else {
                match self.entities[i].path.first() {
                    Some(&(x, y)) => (x, y),
                    None => (gx, gy),
                }
            };
            let (dx, dy) = (tx - ex, ty - ey);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= step_len {
                if self.entities[i].path.is_empty() {
                    // 直线到点：吸附目的地；**只有目的地 = 显式 goal（Stand）才清
                    // goal**——追击（Follow）到点只吸附不清（attack-move 的行军
                    // 目标必须保留；v0 里 Follow 与 goal 互斥，此条件对既有路径
                    // 零漂移）
                    if matches!(act, Act::Stand) && goal.is_some() {
                        self.entities[i].x = gx;
                        self.entities[i].y = gy;
                        self.entities[i].goal = None;
                        // 到达 = 移动令完成（ADR-0017 弹栈挂钩①）：队首即弹
                        let id = self.entities[i].id;
                        self.advance_queue(id);
                    }
                } else {
                    // 到拐点：吸附拐点，本 tick 止步（下一 tick 走下一段，
                    // 速度不跨段叠加）；走完最后一段 = 到达（goal 清）
                    self.entities[i].path.remove(0);
                    self.entities[i].x = tx;
                    self.entities[i].y = ty;
                    if self.entities[i].path.is_empty() && goal.is_some() {
                        self.entities[i].goal = None;
                        // 同上（挂钩①路径段形态）
                        let id = self.entities[i].id;
                        self.advance_queue(id);
                    }
                }
                continue;
            }
            let (nx, ny) = (ex + dx / d * step_len, ey + dy / d * step_len);
            // 落点三态：直步可行 → 走；被挡（地形或单位占用）→ 滑移探针绕行；
            // 全失败 → 地形挡死保持 v0 语义（停/重算），单位堵死则原地等待
            let terrain_ok = self.arena.walkable_at(nx, ny);
            if terrain_ok && !collision::blocked(self, i, nx, ny) {
                self.entities[i].x = nx;
                self.entities[i].y = ny;
            } else if terrain_ok && collision::push_through(self, i, nx, ny, dx / d, dy / d) {
                // 推挤让路（3.7 v4，原版 unit pushing 优先于绕行）：直步
                // 被单位挡时先把挡路的**静止盟友**推开（垂直侧移/窄处
                // 前推）——泉水堵死（realpush 链级事实一）的解方：围而
                // 不叠对分离相位零触发，纯侧移滑移只会沿撞区边缘蹭、
                // 永不前移。推不动（敌方/动作中/墙角）再走滑移绕行
                self.entities[i].x = nx;
                self.entities[i].y = ny;
            } else if let Some((sx, sy)) = collision::slide_step(self, i, dx, dy, d, step_len) {
                self.entities[i].x = sx;
                self.entities[i].y = sy;
            } else if !terrain_ok {
                if self.entities[i].path.is_empty() {
                    // 直线路线被挡且无路：停（v0 语义；NoStart 回退也落在这）
                    self.entities[i].goal = None;
                } else {
                    // 路径段被挡（理论上拉直后不应发生——保险丝）：弃缓存下一 tick 重算
                    self.entities[i].path.clear();
                }
            }
            // terrain_ok 但被单位堵死且滑移全失败：本 tick 原地（goal/path
            // 保留——分离相位可能清出空间，下一 tick 重试；反复堵 = 卡兵）
        }

        // —— 碰撞分离（world::collision）：解叠推挤。必须在战斗拍之前——
        // 出手判定的中心距要消费分离后的位置；推挤只动 x/y，自动进哈希 ——
        collision::resolve(self);

        // —— 弹道 + 战斗（world::combat）：推进在飞弹道、推进/起手 windup、
        // 近战出手与弹道到达合并成一份 pending 统一结算（同 tick 伤害同时生效）——
        combat::resolve(self, &acts, &mut events);

        // —— 施法拍（world::cast）：倒计时/完成结算/死亡打断（3.3）——
        cast::resolve(self);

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

    /// 逐 tick 确定性哈希（CI 回归/双实例互校/录像回放校验用）。
    /// 覆盖面与纪律见 [`hash::hash_of`]（战斗 v1 起新增 profile/windup/弹道）
    pub fn hash(&self) -> u64 {
        hash::hash_of(self)
    }
}

/// 决策拍的行动意图（world 内部 + combat 消费）。先按 id 序读全场算好
/// 每个实体的行动，再统一应用——见 [`World::step`] 决策拍注释
#[derive(Clone, Copy)]
pub(crate) enum Act {
    AttackAt(usize), // 目标下标
    March,           // 朝敌方古树推进（无显式目标的小兵）
    Follow(usize),   // 追击（攻击目标在射程外 → 朝它移动）
    Stand,
}

pub(crate) fn dist2(a: &Entity, b: &Entity) -> f32 {
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    dx * dx + dy * dy
}

pub(crate) fn dist(a: &Entity, b: &Entity) -> f32 {
    dist2(a, b).sqrt()
}

/// 槽位 → 阵营（DotA 约定）：0..=4 近卫 / 5..=9 天灾 / 其余（含中立 15）→ 中立 2。
/// spawn_script 与 set_owner 共用——归属与阵营映射的单一事实源
fn slot_team(owner_slot: u8) -> u8 {
    match owner_slot {
        0..=4 => 0,
        5..=9 => 1,
        _ => 2,
    }
}

#[cfg(test)]
mod tests;
