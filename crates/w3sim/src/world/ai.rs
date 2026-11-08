//! 索敌 AI —— 自动采集（从 world.rs 迁入并泛化，§4.1 体量门禁）。
//!
//! 泛化点（命令族 2.3）：原 `pick_creep_target` 硬编码 `def(Kind::Melee)`
//! 的 aggro/range——内置小兵恰好等于自身定义，行为无差；Script 单位自此
//! 消费**逐实体** `definition().aggro/.range`（objdata acquisition_range
//! 自 3.1 接线以来的首个行为消费面）。零索敌圈或零攻击力的单位不采集
//! （摆件 attack-move 退化为平移——如实语义，不猜默认圈）。
//!
//! 语义（原样保留，假设档见 world.rs 历史）：索敌圈内**最近的敌方非古树**、
//! 否则圈内古树（古树降优先——小兵先打兵再拆家）；隐身单位不参与索敌
//! （无真视看不见就打不着）；平局取低 id（遍历序即规范）。
//! 返回 (目标下标, 是否已进射程)。只读不写（决策拍纪律）。

use crate::entity::{Entity, Kind};

use super::dist2;

pub(super) fn acquire(entities: &[Entity], i: usize) -> Option<(usize, bool)> {
    let me = &entities[i];
    let d = me.definition();
    if d.aggro <= 0.0 || d.damage == 0 {
        return None;
    }
    let aggro2 = d.aggro * d.aggro;
    let mut best_unit: Option<(usize, f32)> = None;
    let mut best_ancient: Option<(usize, f32)> = None;
    for (j, t) in entities.iter().enumerate() {
        if j == i || !t.is_attackable() || t.team == me.team || t.invisible {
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
    Some((j, d2.sqrt() <= d.range))
}

/// 保持姿态的射程内采集（H 键，SOLO 行 118）：采集候选圈与 [`acquire`]
/// 同源（aggro 圈 + 存活/敌我/隐身闸），但只回**攻击射程内**的目标——
/// 永不给出追击（Follow），原版 H 核心语义。保持单位不动（位置 ≈
/// 锚位；被推挤不归位记假设档）。
pub(super) fn acquire_hold(entities: &[Entity], i: usize) -> Option<usize> {
    let me = &entities[i];
    let d = me.definition();
    if d.aggro <= 0.0 || d.damage == 0 {
        return None;
    }
    let aggro2 = d.aggro * d.aggro;
    let range2 = d.range * d.range;
    let mut best_unit: Option<(usize, f32)> = None;
    let mut best_ancient: Option<(usize, f32)> = None;
    for (j, t) in entities.iter().enumerate() {
        if j == i || !t.is_attackable() || t.team == me.team || t.invisible {
            continue;
        }
        let d2 = dist2(me, t);
        if d2 > aggro2 || d2 > range2 {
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
    best_unit.or(best_ancient).map(|(j, _)| j)
}

#[cfg(test)]
mod tests;
