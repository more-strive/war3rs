//! 回复拍（3.5 regen 管线，96 刀）：HP/MP 逐 tick 结算。
//!
//! 速率在定义里已是**每 tick**单位（桥侧 `StrRegenBonus×力量` /
//! `IntRegenBonus×智力` 每秒率 × TICK 量化注入——ADR-0005 同纪律，
//! 模拟层 tick 原生不持秒概念）。相序 = timers 拍之后、AI 决策之前：
//! 回复是纯数值演化，不读决策输入；本拍先后对同 tick 的战斗结算无影响
//! （伤害与回复各自独立作用在 hp/mana 上，无读-写交错）。
//!
//! **假设档**（记档待真机探针）：
//! - 仅正向回复——负速率（生命/魔法衰减）余量，DotA 主面无此需求；
//! - 死亡单位不回复（hp=0 的尸体不自愈，清理拍移除前保持死态）；
//! - 满值时 HP 累加器冻结不清零（续战语义中性，确定性不受影响）；
//! - 基础（非英雄）回复 = 0——~~UnitData 未解析 ureg/umpr 族字段~~
//!   （132 刀已接 regenHP/regenMana；本条作废）；
//! - **夜门（158 刀）**：`RegenType=night` 单位只在夜间回 HP（昼=0），
//!   登记走 [`crate::World::set_night_regen`] 侧表；`blight` 门记余量
//!   （荒芜台账在桥/服务端，world 无地皮查询面）；夜门只作用于 **HP**
//!   （mana 无时段门——regenType 列只管 HP，数据实证）；**假设档**：夜型
//!   单位的英雄三围回复同随门（夜型单位皆非英雄，影响可忽略——记档）。

use std::collections::BTreeSet;

use crate::entity::Entity;
use crate::EntityId;

/// 逐实体结算回复（世界实体向量序 = id 序，§5.5 固定遍历）。
/// `night_only` = 夜型单位登记集；`is_night` = 当前昼夜判（World::is_night）
pub(crate) fn resolve(entities: &mut [Entity], night_only: &BTreeSet<EntityId>, is_night: bool) {
    for e in entities {
        if !e.is_alive() {
            continue;
        }
        let Some(d) = e.unit_definition else {
            continue;
        };
        let hp_gated = !is_night && night_only.contains(&e.id);
        if d.mana_regen > 0.0 && e.mana < d.max_mana {
            e.mana = (e.mana + d.mana_regen).min(d.max_mana);
        }
        if d.hp_regen > 0.0 && e.hp < d.base.max_hp && !hp_gated {
            e.regen_acc += d.hp_regen;
            let whole = e.regen_acc as u32; // 正数 floor：攒整才落 hp
            if whole > 0 {
                e.hp = e.hp.saturating_add(whole).min(d.base.max_hp);
                e.regen_acc -= whole as f32;
            }
        }
    }
}

#[cfg(test)]
mod tests;
