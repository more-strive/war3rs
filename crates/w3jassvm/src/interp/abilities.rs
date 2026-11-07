//! ability 记账域（unit→技能等级表——DotA buff 系统的地基）。
//!
//! 第十五刀。选型数据驱动：真图调用点 GetUnitAbilityLevel×1241 /
//! UnitRemoveAbility×1487 / UnitAddAbility×276 / SetUnitAbilityLevel×256
//! / MakeAbilityPermanent×66 / Inc×1，合计 ~3300 处——DotA 把 buff/debuff
//! 整个实现为"哑技能的加减与等级查询"（加 'Bxxx' = 上 buff，
//! GetUnitAbilityLevel>0 = 判在身，Remove = 驱散），记账形状比技能
//! 语义（对象数据侧，后续刀）更先行。
//!
//! 语义锁（语料签名实证，patch_common.j:1508-1511/1596-1598）：
//! - 七个 native 全带返回值（等级族返 integer、加删永久族返 boolean）；
//! - **记账数据随单位走**（units::Unit.abilities）：死单位保留（引擎
//!   同构——死亡不清技能），RemoveUnit 随单位出表自动清理；
//! - 单位不在表 / null → 等级族答 0、布尔族答 false（与各域无效参同规）。
//! - **世界 buff 回退**（3.11c/3.8 余量）：技能册 miss 时
//!   `GetUnitAbilityLevel` 经 [`super::sim::SimBackend::world_buff_level`]
//!   查世界在身 buff（施法管线挂的 B 码对脚本可见——真图显影尘的
//!   `GetUnitAbilityLevel(Bdet)` 轮询）；`UnitRemoveAbility` 同步驱散
//!   世界 buff（`world_remove_buff`）。技能册命中优先（学习技能等级）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - **入表即 1 级**（对象数据未接线的如实桩——引擎按数据初值给级，
//!   接线后按 abilcode 查数据）；
//! - 已有技能再 Add = 不动等级（返 true）；Remove 不存在的技能返 false；
//! - SetUnitAbilityLevel：等级 <1 拒绝答 0（引擎等级域 [1,∞)）；技能
//!   不在身 → 0 空转；成功答新等级；
//! - Inc/Dec：不在身答 0 空转；Dec 下限 1（不自动移除——引擎的 0 级
//!   技能存在与否未证，保守不删）；
//! - MakeAbilityPermanent 只记账（true=标记、false=清标记），消费在
//!   变形管线（熊形态变身清非永久技能——未接线，标记先行）；
//! - 活死单位都收记账（无生理闸——脚本给尸体挂效果是合法用法）。

use crate::value::Value;
use crate::ExecError;

/// 命中 ability 记账域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // int 取参：错型一律 0（类型检查过的脚本不会错型，防御性）
    let int = |i: usize| {
        args.get(i).map_or(0, |v| match v {
            Value::Int(i) => *i,
            _ => 0,
        })
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        "UnitAddAbility" => {
            let Some((u, code)) = handle(0)
                .map(|h| (h, int(1)))
                .filter(|(h, _)| it.units.get(*h).is_some())
            else {
                return r(Value::Bool(false));
            };
            {
                let unit = it.units.get_mut(u).expect("上面已校验在表");
                if !unit.abilities.iter().any(|a| a.code == code) {
                    // 入表即 1 级（假设档，见模块注释）
                    unit.abilities.push(super::units::AbilityEntry {
                        code,
                        level: 1,
                        permanent: false,
                        book: 0,
                    });
                }
                // Aspb 容器展开（279 刀）：code 是注入表里的容器 → 内含
                // 技能同步入册（level=1 假设档——DotA 容器技全 1 级；
                // 只入 VM 册，不触发世界 ability_learned——容器是记账
                // 面，世界侧能力 = 容器码本身已通知）
                if let Some(contents) = it.sim.spellbooks.get(&code).cloned() {
                    for inner in contents {
                        if !unit.abilities.iter().any(|a| a.code == inner) {
                            unit.abilities.push(super::units::AbilityEntry {
                                code: inner,
                                level: 1,
                                permanent: false,
                                book: code,
                            });
                        }
                    }
                }
            }
            // 学习型被动（本刀）：世界侧同步——桥查暴击表换装 Def.crit
            if let Some(&world) = it.sim.world_of.get(&u.0) {
                it.with_sim_backend(|b| b.ability_learned(world, code, 1));
            }
            if code == super::sim::invulnerability::AVUL {
                super::sim::invulnerability::sync(it, u);
            }
            // 技能三围层（属性加点刀）：首学 1 级阶梯入账
            super::hero::sync_skill_stats(it, u);
            r(Value::Bool(true))
        }
        "UnitRemoveAbility" => {
            let Some(u) = handle(0).filter(|h| it.units.get(*h).is_some()) else {
                return r(Value::Bool(false));
            };
            let code = int(1);
            let register_removed = {
                let unit = it.units.get_mut(u).expect("上面已校验在表");
                let before = unit.abilities.len();
                let was_present = unit.abilities.iter().any(|a| a.code == code);
                unit.abilities.retain(|a| a.code != code);
                // Aspb 容器对称拆除（279 刀）：摘容器只连带**该书授予的**
                // 条目（entry.book == 容器码）——独立直挂/别书授予的同码
                // 条目不误删（引擎「技能实例带来源」语义，AbilityEntry.book）
                if was_present {
                    unit.abilities.retain(|a| a.book != code);
                }
                unit.abilities.len() != before
            };
            // 世界 buff 驱散（3.11c/3.8 余量）：B 码不在技能册时也须落到
            // 世界（显影尘脚本 UnitRemoveAbility(Bdet) 的语义面）；非 buff
            // 码世界侧如实 miss。返回值 = 两侧命中取或（引擎返 boolean）
            let world_removed = it
                .sim
                .world_of
                .get(&u.0)
                .copied()
                .and_then(|world| it.with_sim_backend(|b| b.world_remove_buff(world, code)))
                .unwrap_or(false);
            // 学习型被动（本刀）：遗忘同步——学习源摘除，桥重算（回出生源）
            if register_removed {
                if code == super::sim::invulnerability::AVUL {
                    super::sim::invulnerability::sync(it, u);
                }
                if let Some(&world) = it.sim.world_of.get(&u.0) {
                    it.with_sim_backend(|b| b.ability_forgotten(world, code));
                }
                // 技能三围层（属性加点刀）：摘除后整表重算（Aamk 阶梯随
                // 遗忘回退）
                super::hero::sync_skill_stats(it, u);
            }
            r(Value::Bool(register_removed || world_removed))
        }
        "UnitMakeAbilityPermanent" => {
            let (Some(u), Some(flag)) = (handle(0), args.get(1).map(Value::as_bool)) else {
                return r(Value::Bool(false));
            };
            let Some(unit) = it.units.get_mut(u) else {
                return r(Value::Bool(false));
            };
            match unit.abilities.iter_mut().find(|a| a.code == int(2)) {
                Some(a) => {
                    a.permanent = flag;
                    r(Value::Bool(true))
                }
                None => r(Value::Bool(false)),
            }
        }
        "GetUnitAbilityLevel" => {
            let code = int(1);
            let lvl = match handle(0) {
                Some(h) => {
                    let registered = it
                        .units
                        .get(h)
                        .and_then(|u| u.abilities.iter().find(|a| a.code == code))
                        .map_or(0, |a| a.level);
                    if registered > 0 {
                        registered
                    } else {
                        // 技能册 miss → 世界 buff 回退（B 码可见性，3.11c/
                        // 3.8 余量）；无桥接映射/无后端如实 0
                        it.sim
                            .world_of
                            .get(&h.0)
                            .copied()
                            .and_then(|world| {
                                it.with_sim_backend(|b| b.world_buff_level(world, code))
                            })
                            .unwrap_or(0)
                    }
                }
                None => 0,
            };
            r(Value::Int(lvl))
        }
        "SetUnitAbilityLevel" => {
            let (Some(u), level) = (handle(0), int(2)) else {
                return r(Value::Int(0));
            };
            let Some(unit) = it.units.get_mut(u) else {
                return r(Value::Int(0));
            };
            let mut applied = 0i32;
            match unit.abilities.iter_mut().find(|a| a.code == int(1)) {
                Some(a) if level >= 1 => {
                    a.level = level;
                    applied = level;
                }
                _ => {}
            }
            // 学习型被动（本刀）：逐级画像按新等级重取
            if applied > 0 {
                if let Some(&world) = it.sim.world_of.get(&u.0) {
                    let code = int(1);
                    it.with_sim_backend(|b| b.ability_learned(world, code, applied as u8));
                }
                // 技能三围层（属性加点刀）：阶梯按新等级重取
                super::hero::sync_skill_stats(it, u);
            }
            r(Value::Int(applied))
        }
        "IncUnitAbilityLevel" | "DecUnitAbilityLevel" => {
            let Some(u) = handle(0) else {
                return r(Value::Int(0));
            };
            let Some(unit) = it.units.get_mut(u) else {
                return r(Value::Int(0));
            };
            let delta = if name == "IncUnitAbilityLevel" { 1 } else { -1 };
            let mut final_level = 0i32;
            if let Some(a) = unit.abilities.iter_mut().find(|a| a.code == int(1)) {
                a.level = (a.level + delta).max(1); // Dec 下限 1（假设档）
                final_level = a.level;
            }
            // 学习型被动（本刀）：等级变化重取逐级画像
            if final_level > 0 {
                if let Some(&world) = it.sim.world_of.get(&u.0) {
                    let code = int(1);
                    it.with_sim_backend(|b| b.ability_learned(world, code, final_level as u8));
                }
                // 技能三围层（属性加点刀）：阶梯按新等级重取
                super::hero::sync_skill_stats(it, u);
            }
            r(Value::Int(final_level))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
