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

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::entity::Entity;
use crate::world::HealOverTime;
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
        if d.hp_regen > 0.0 && e.life() < d.base.max_hp as f32 && !hp_gated {
            e.regen_acc += d.hp_regen;
            let whole = e.regen_acc as u32; // 正数 floor：攒整才落 hp
            if whole > 0 {
                e.set_life(e.life() + whole as f32);
                e.regen_acc -= whole as f32;
            }
        }
    }
}

/// 渐回拍（渐回真值窗）：逐条目治疗 + 计数递减 + 到期摘除。真值口径 =
/// DotA 6.83d war3map.j XEO（SetUnitState(LIFE,+115/16)×1s×16——本拍
/// 每 sim tick 结算，总量/时限不变、粒度细化到 50ms）。满值照加（引擎
/// LIFE 为 real，钳最大值——脚本同语义）；死亡单位跳过（死亡摘除在
/// 清理拍/`despawn` 两径）。BTreeMap id 序遍历（§5.5）
pub(crate) fn resolve_heal_over_time(
    entities: &mut [Entity],
    hots: &mut BTreeMap<EntityId, HealOverTime>,
) {
    let mut expired: Vec<EntityId> = Vec::new();
    for id in hots.keys().copied().collect::<Vec<_>>() {
        let Some(hot) = hots.get_mut(&id) else {
            continue;
        };
        let Some(e) = entities.iter_mut().find(|e| e.id == id) else {
            expired.push(id);
            continue;
        };
        if !e.is_alive() {
            expired.push(id); // 防御面——死亡摘除主径在清理拍
            continue;
        }
        let Some(d) = e.unit_definition else {
            expired.push(id);
            continue;
        };
        let max = d.base.max_hp as f32;
        if e.life() < max {
            e.set_life((e.life() + hot.per_tick).min(max));
        }
        hot.ticks_left -= 1;
        if hot.ticks_left == 0 {
            expired.push(id);
        }
    }
    for id in expired {
        hots.remove(&id);
    }
}

#[cfg(test)]
mod tests;
