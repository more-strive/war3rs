//! 换装域：运行中替换单位画像/定义——英雄成长（97 刀）、攻击时序
//! （战斗 v1）、暴击（140 刀/学习型刀）。入世界哈希的派生态换装统一
//! 走这里（apply_hero_growth 的差量平移语义是 war3 升级手感先例）。

use crate::{AttackProfile, CritProfile, EntityId, UnitDefinition};

use super::World;

impl World {
    /// 英雄成长后的定义换装（升级成长跟随，97 刀）：96 刀起派生位出生烘焙，
    /// 本方法令其活体化——升级/Set 三围后由桥按当前三围重算整份定义换入。
    /// **当前值随上限差量平移**（war3 语义：升级加力 = 当前 HP 同涨）；
    /// 上限缩水（Set 三围减值）则钳新上限。死亡单位不涨（复活走
    /// on_unit_created 全额重套的既有径）。实体不在册 = false（幂等——
    /// 世界击杀清理拍先行移除时静默跳过）
    pub fn apply_hero_growth(&mut self, id: EntityId, definition: UnitDefinition) -> bool {
        let Some(e) = self.entities.iter_mut().find(|e| e.id == id) else {
            return false;
        };
        let old = e.unit_definition.replace(definition);
        let Some(old) = old else {
            return true; // 原本无定义（内置摆件）：只装新，无差量可言
        };
        let new_def = e.unit_definition.expect("刚换入");
        if e.is_alive() {
            if new_def.base.max_hp > old.base.max_hp {
                e.set_life(e.life() + (new_def.base.max_hp - old.base.max_hp) as f32);
            } else {
                e.set_life(e.life());
            }
            if new_def.max_mana > old.max_mana {
                e.mana = (e.mana + (new_def.max_mana - old.max_mana)).min(new_def.max_mana);
            } else {
                e.mana = e.mana.min(new_def.max_mana);
            }
        } else {
            // 死亡：上限如实换装（复活全额重套会覆盖），当前值不涨
            e.hp = 0;
            e.life_offset = 0.0;
            e.mana = e.mana.min(new_def.max_mana);
        }
        true
    }

    /// 桥接层注入口：对象数据的攻击时序（攻击点/弹道速度）落到实体。
    /// 须在实体创建后、对局开跑前调用；对局中途改画像不影响在飞弹道
    /// （速度/伤害发射时已快照——见 [`Projectile`]）。无此实体返回 false
    /// 暴击画像换装（学习型被动本刀）：桥在 ability_learned/forgotten 后
    /// 重算调用。无目录定义的单位 no-op（学习暴击的实战单位必有定义——
    /// 桥 spawn 全走 spawn_defined；防御面记档）。Def.crit 入哈希（140 刀）
    pub fn set_crit_profile(&mut self, id: EntityId, crit: Option<CritProfile>) -> bool {
        match self.entities.iter_mut().find(|e| e.id == id) {
            Some(e) => e.unit_definition.as_mut().is_some_and(|d| {
                d.base.crit = crit;
                true
            }),
            None => false,
        }
    }

    pub fn set_attack_profile(&mut self, id: EntityId, profile: AttackProfile) -> bool {
        match self.entity_mut(id) {
            Some(e) => {
                e.profile = profile;
                true
            }
            None => false,
        }
    }

    /// 装备移速加成换装（第一百八十六刀）：每 tick 长度增量（桥侧已把
    /// `AIms` 的 u/s 加成 × TICK_SECONDS 量化）。**幂等**——同值重复设
    /// 不产生状态变化；实体不在册 = false（世界清理拍先行时静默跳过）。
    /// 与 `slow` 相互独立（加法通道 × 乘法通道），两者同时在场即原版
    /// `(基础 + 加成) × 保留系数` 语义
    pub fn set_speed_bonus(&mut self, id: EntityId, bonus: f32) -> bool {
        match self.entity_mut(id) {
            Some(e) => {
                e.speed_bonus = if bonus.is_finite() {
                    bonus.max(0.0)
                } else {
                    0.0
                };
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests;
