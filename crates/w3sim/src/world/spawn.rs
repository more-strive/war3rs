//! 世界生成（299 体量拆分刀，纯搬家零语义）：测试/桥接两条供给线——
//! 自制单路局（`new_single_lane_*` + 出兵 `spawn`）与脚本桥接面
//! （`empty`/`spawn_script`/`spawn_defined_*`，JASS CreateUnit 落世界）。
//! 私有构造两件 `pub(super)`：`world::step` 的出兵波与夜型登记仍在本体。

use super::*;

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

    pub(super) fn new_single_lane(per_team: usize) -> Self {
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
            use_item_destruct_requests: Vec::new(),
            pickup_requests: Vec::new(),
            swap_item_requests: Vec::new(),
            drop_item_requests: Vec::new(),
            learn_requests: Vec::new(),
            night_regen: std::collections::BTreeSet::new(),
            destructibles: Vec::new(),
            destruct_dead: std::collections::BTreeSet::new(),
            destruct_born: std::collections::BTreeSet::new(),
            heal_over_time: std::collections::BTreeMap::new(),
            death_snapshots: std::collections::BTreeMap::new(),
            reincarnations: std::collections::BTreeMap::new(),
            destruct_blockers: std::collections::HashMap::new(),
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

    pub(super) fn spawn(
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
            attack_destructible: None,
            auto_acquire: false,
            hold: None,
            patrol: None,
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
            use_item_destruct_requests: Vec::new(),
            pickup_requests: Vec::new(),
            swap_item_requests: Vec::new(),
            drop_item_requests: Vec::new(),
            learn_requests: Vec::new(),
            night_regen: std::collections::BTreeSet::new(),
            destructibles: Vec::new(),
            destruct_dead: std::collections::BTreeSet::new(),
            destruct_born: std::collections::BTreeSet::new(),
            heal_over_time: std::collections::BTreeMap::new(),
            death_snapshots: std::collections::BTreeMap::new(),
            reincarnations: std::collections::BTreeMap::new(),
            destruct_blockers: std::collections::HashMap::new(),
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
}
