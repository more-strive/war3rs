//! 数值装配域（自 sim.rs trait impl 外移为固有 impl 块——E0119 约束
//! 下 trait impl 不可分块，大方法体外移固有块是 §4.1 职责缝）：VM 记账
//! 变化（随身物品技能码表 / 英雄三围）→ 世界数值与定义装配。trait
//! 入口在 [`super`] 的 `unit_item_abilities` / `hero_stats_changed`
//! （SimBackend 契约面），本文件持方法体。

use super::*;

impl WorldBackend {
    /// 随身物品授予的技能码表变化（第一百八十六/一百八十七/一百八十九/
    /// 一百九十二刀）：按当前背包重算的**整表**求和——移速走独立位（u/s ×
    /// TICK 量化，加法通道与减速保留系数相乘），攻速走独立位（IAS 百分比，
    /// 出手节奏除数），四族属性走定义折入（[`w3sim::World::apply_equip_stat`]）。
    /// 物品能力恒为 1 级（TFT：装备授予不升级），故只查 1 级槽。空表 =
    /// 归零（卸下即失效）；无目录命中的码不计（未知技能不凭空造加成）
    pub(super) fn apply_item_abilities(&mut self, world: u32, abilities: &[i32]) {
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
    pub(super) fn recompute_hero_stats(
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
