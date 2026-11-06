//! 换装域：运行中替换单位画像/定义——英雄成长（97 刀）、攻击时序
//! （战斗 v1）、暴击（140 刀/学习型刀）。入世界哈希的派生态换装统一
//! 走这里（apply_hero_growth 的差量平移语义是 war3 升级手感先例）。

use crate::{AttackProfile, CritProfile, EntityId, EquipStatBonus, UnitDefinition};

use super::World;

/// 装备攻速加成的两个原版边界（第一百九十二刀）：−80%（攻速降到 20%）
/// 与 +400%（IAS 天花板）——前者与 `definition::attack_speed_factor` 的
/// 0.2 地板同源，后者是原版 −80%..+400% 的公开口径（**假设档**：DotA 1
/// 走 WC3 引擎，未在真机逐档实证）
const MIN_ATTACK_SPEED_BONUS: f32 = -0.8;
const MAX_ATTACK_SPEED_BONUS: f32 = 4.0;

/// 装备属性折入定义（就地，第一百八十九刀）：攻击力同加下限与上限
/// （原版「加攻击」对 min/max 同额），护甲/生命上限/魔法上限直加。
/// **只折算数值**——当前 hp/mana 的平移由调用方按上限差量处理
/// （[`World::apply_equip_stat`] 与 [`World::apply_hero_growth`] 共用）。
/// 上限钳到 1..=u32::MAX（护甲/魔法可负——减益族是合法净额）
///
/// **返回实际折入量**（189 刀尾刀）：钳位在场时请求量 ≠ 实际折入量
/// （基础 200 生命 + 物品 −300 被钳到 1，实际只折入 −199）。调用方把
/// 实际量记进 [`Entity::equip_applied`]，[`unfold_equip_stat`] 按它减回，
/// 否则按请求量反算会把被钳掉的量反向放大（1 − (−300) = 301 ≠ 200）。
/// 请求量另存 [`Entity::equip_stat`]，供属性成长换装按物品宣称值重折。
/// 未触发钳位时两者相等（187 刀口径不变）
fn fold_equip_stat(d: &mut UnitDefinition, bonus: EquipStatBonus) -> EquipStatBonus {
    if bonus.is_zero() {
        return EquipStatBonus::default();
    }
    let damage_before = d.base.damage;
    let armor_before = d.armor;
    let max_hp_before = d.base.max_hp;
    let max_mana_before = d.max_mana;
    d.base.damage = d.base.damage.saturating_add(bonus.damage);
    d.damage_max = d.damage_max.saturating_add(bonus.damage);
    d.armor += bonus.armor;
    d.base.max_hp =
        (i64::from(max_hp_before) + i64::from(bonus.max_hp)).clamp(1, i64::from(u32::MAX)) as u32;
    d.max_mana = (max_mana_before + bonus.max_mana).max(0.0);
    EquipStatBonus {
        damage: d.base.damage - damage_before,
        armor: d.armor - armor_before,
        max_hp: (i64::from(d.base.max_hp) - i64::from(max_hp_before)) as i32,
        max_mana: d.max_mana - max_mana_before,
    }
}

/// 撤销装备属性（就地）：以**镜像量**为准逐项减回（不靠「新值取反」的
/// 浮点往返）。上限先用整数域算，避免 f32 上大数丢精度。
/// 减的是**实际折入量**（[`Entity::equip_applied`]，见 [`fold_equip_stat`]），
/// 故逐项减回恒为精确逆运算——钳位造成的差额不会在卸载时被反向放大
fn unfold_equip_stat(d: &mut UnitDefinition, old: EquipStatBonus) {
    if old.is_zero() {
        return;
    }
    d.base.damage = d.base.damage.saturating_sub(old.damage);
    d.damage_max = d.damage_max.saturating_sub(old.damage);
    d.armor -= old.armor;
    d.base.max_hp =
        (i64::from(d.base.max_hp) - i64::from(old.max_hp)).clamp(1, i64::from(u32::MAX)) as u32;
    d.max_mana = (d.max_mana - old.max_mana).max(0.0);
}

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
        // 装备属性是镜像量（第一百八十九刀）：外来定义按目录基值造，
        // **不含装备加成**——不重折一次，升级会把护甲/攻击/生命上限
        // 里的装备部分抹掉（一次差量平移算总账，镜像不变）
        //
        // 重折用**请求量**（189 刀尾刀）：外来定义就是基值，钳位要按
        // 「物品宣称减多少」重新判断；同时重记实际折入量，将来卸下仍
        // 是精确逆运算（实际量随基值变，不能沿用旧值）
        let equip = e.equip_stat;
        let applied = fold_equip_stat(e.unit_definition.as_mut().expect("刚换入"), equip);
        e.equip_applied = applied;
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

    /// 装备攻速加成换装（第一百九十二刀）：桥按随身物品技能码求和后的
    /// **IAS 小数百分比整份净值**（`AIas` 族 DataA1，多件线性叠加——原版
    /// IAS 加法规）。**不折定义**——IAS 是出手时刻的缩放系数（与 `slow` 的
    /// 保留系数同一除法通道），定义里已有敏捷攻速与属性成长，折进去会
    /// 让每次换装都得重算整份定义。
    ///
    /// 钳位 = 原版地板/天花板：`[-0.8, 4.0]`（−80% 攻速与 +400% 上限——
    /// 前者与 `attack_speed_factor` 的 0.2 地板同源）。NaN/∞ 归 0
    /// （非语料护栏，同 `set_speed_bonus`）。幂等；不在册 = false
    pub fn set_attack_speed_bonus(&mut self, id: EntityId, pct: f32) -> bool {
        match self.entity_mut(id) {
            Some(e) => {
                e.attack_speed_bonus = if pct.is_finite() {
                    pct.clamp(MIN_ATTACK_SPEED_BONUS, MAX_ATTACK_SPEED_BONUS)
                } else {
                    0.0
                };
                true
            }
            None => false,
        }
    }

    /// 装备属性加成换装（第一百八十九刀）：桥按随身物品技能码求和后的
    /// **整份净值**（`AIat`/`AIde`/`AIml`/`AImm` 四族）。四族就地折入定义
    /// （定义是单点事实源：属性成长换装/脚本写值都走它），镜像量存
    /// [`Entity::equip_stat`] 供卸下精确回退。
    ///
    /// **当前值随上限差量平移**（war3 语义：戴上 +450 生命的物品，当前
    /// 生命同步 +450；卸下同缩）——与 `apply_hero_growth` 同口径。
    /// 幂等（同值不产生状态变化）；无目录定义的单位答 false（内置摆件
    /// 无装备概念）；死亡单位只换上限不动当前值（复活全额重套）
    ///
    /// 镜像量存两份（189 刀尾刀）：[`Entity::equip_stat`] 记**请求量**
    /// （属性成长换装按它重折，钳位要按物品宣称值重判），
    /// [`Entity::equip_applied`] 记**实际折入量**（卸下按它逐项减回才是
    /// 精确逆运算）。未触发钳位时两份相等（187/189 口径不变）
    pub fn apply_equip_stat(&mut self, id: EntityId, bonus: EquipStatBonus) -> bool {
        let Some(e) = self.entity_mut(id) else {
            return false;
        };
        if e.equip_stat == bonus {
            return true;
        }
        let applied_old = e.equip_applied;
        let Some(d) = e.unit_definition.as_mut() else {
            return false;
        };
        let old_max_hp = d.base.max_hp;
        let old_max_mana = d.max_mana;
        unfold_equip_stat(d, applied_old);
        let applied = fold_equip_stat(d, bonus);
        let new_max_hp = d.base.max_hp;
        let new_max_mana = d.max_mana;
        e.equip_stat = bonus;
        e.equip_applied = applied;
        if e.is_alive() {
            let dhp = i64::from(new_max_hp) - i64::from(old_max_hp);
            if dhp != 0 {
                e.set_life(e.life() + dhp as f32);
            }
            if new_max_mana > old_max_mana {
                e.mana = (e.mana + (new_max_mana - old_max_mana)).min(new_max_mana);
            } else {
                e.mana = e.mana.min(new_max_mana);
            }
        } else {
            e.mana = e.mana.min(new_max_mana);
        }
        true
    }
}

#[cfg(test)]
mod tests;
