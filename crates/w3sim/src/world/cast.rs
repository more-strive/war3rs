//! 施法拍（3.3 施法管线）——受令校验、cast point 倒计时、法力/冷却闸、
//! 五相位事件。
//!
//! 状态机三段（画像 [`crate::SpellProfile`]，逐级由桥注入）：
//! - **受令**（[`World::order_cast`]，宿主在 tick 间调）：存活/已在施法/
//!   冷却/法力/目标存活+射程 五闸，过闸即入 `cast` 并当场发 **Channel**
//!   （假设档：Channel 在受令时发，非进入 tick 拍后）。
//! - **倒计时**（[`World::step`] 施法拍）：每 tick 减一；期间施法者生根
//!   （移动拍闸）且不攻击（决策拍 Stand——windup 被 combat 拍清）。
//! - **完成**（倒计时归零）：扣蓝（引擎同构：扣在 cast point 时刻）、
//!   起冷却，**Cast → Effect → Finish → Endcast** 同 tick 依序发
//!   （v1 无 back——真实 cast point/backswing 字段未接线，见 entity.rs
//!   CastPhase 注）。死亡/清场打断 → 只发 **Endcast**。
//!
//! 事件不进 `SimEvent`（proto 同形对局事件面，浮点破坏 Eq）；由桥经
//! [`World::drain_spell_events`] 取走回灌 VM 五相位触发器。
//! 多施法者同 tick 完成时按实体 id 序、各自四相位连续分组——确定性
//! 假设档（引擎按相位全局交错，多 caster 同刻完成前不可观测）。

use crate::entity::{Cast, CastPhase, SpellEvent};
use crate::EntityId;

use super::World;

impl World {
    /// 注册施法画像（(4CC, 等级) → 前置/耗蓝/冷却/射程）。桥从 AbilityData
    /// 逐级转换注入；缺席组合按 [`crate::SpellProfile::default`]（无数据
    /// 不限制——假设档）。对局中途注册即时生效（后续受令读取）
    pub fn register_spell_profile(
        &mut self,
        ability: i32,
        level: u8,
        profile: crate::SpellProfile,
    ) {
        self.spell_profiles.insert((ability, level), profile);
    }

    /// 宿主驱动的施法指令（桥入口；ById 命令族路由是余量——需 AbilityData
    /// 的 order 映射）。返回 false = 拒绝（五闸任一不过），拒绝不产生事件
    pub fn order_cast(
        &mut self,
        unit: EntityId,
        ability: i32,
        level: u8,
        target: Option<EntityId>,
        point: Option<(f32, f32)>,
    ) -> bool {
        let Some(i) = self
            .entities
            .iter()
            .position(|e| e.id == unit && e.is_alive())
        else {
            return false;
        };
        let e = &self.entities[i];
        if e.cast.is_some() {
            return false; // v1 不排队不打断（假设档：新令不让路）
        }
        if super::buff::stunned(e) {
            return false; // 眩晕拒令（3.11c 五闸之外的第六态——在飞 cast
                          // 由眩晕施加时打断，见 buff::apply）
        }
        if e.ability_cds.iter().any(|&(a, r)| a == ability && r > 0) {
            return false;
        }
        let profile = self
            .spell_profiles
            .get(&(ability, level))
            .copied()
            .unwrap_or_default();
        if e.mana < profile.mana_cost {
            return false;
        }
        // 目标类施法：目标须存活且此刻在射程内（v1 不走位贴近——假设档；
        // 玩家令下的走位施法等 ById 命令族接线）。点坐标取目标受令位置
        let (x, y) = match target {
            Some(t) => {
                let Some(tid) = self
                    .entities
                    .iter()
                    .position(|t2| t2.id == t && t2.is_alive())
                else {
                    return false;
                };
                // 目标语表闸·队伍面（112 刀 v1）：同队目标须有 ally/friend
                // 位、异队目标须有 enemy 位；自身目标恒过（假设档：enemy
                // 词表的自身施法引擎语义未证，脚本实际不这么调）。
                // 0 = 不限制；点施法/无目标（None）不经此闸
                if profile.targets != 0 && self.entities[tid].id != e.id {
                    const ENEMY: u32 = 1 << 7;
                    const ALLY_OR_FRIEND: u32 = (1 << 2) | (1 << 8);
                    let ok = if self.entities[tid].team == e.team {
                        profile.targets & ALLY_OR_FRIEND != 0
                    } else {
                        profile.targets & ENEMY != 0
                    };
                    if !ok {
                        return false;
                    }
                }
                // 目标语表闸·分类面（targets 分类位地基刀）：air/ground/
                // hero/nonhero/structure/ancient/mechanical/ward 正位约束；
                // 无目录数据（class=None）= 不限制（诚实降级）
                if let Some(class) = self.entities[tid].definition().class {
                    if !crate::entity::class_allows(class, profile.targets) {
                        return false;
                    }
                }
                let (tx, ty) = (self.entities[tid].x, self.entities[tid].y);
                let dx = tx - e.x;
                let dy = ty - e.y;
                if (dx * dx + dy * dy).sqrt() > profile.range {
                    return false;
                }
                (tx, ty)
            }
            None => point.unwrap_or((e.x, e.y)),
        };
        let mana_after = e.mana;
        // 施法破隐（3.8 v1）：受令即暴露（DotA 施法在起手破 invis），
        // 不等 cast point——起手就是交互
        if e.invisible || e.recloak.is_some() {
            self.entities[i].invisible = false;
            self.entities[i].recloak = Some(crate::entity::CLOAK_FADE_TICKS);
        }
        self.entities[i].cast = Some(Cast {
            ability,
            level,
            target,
            x,
            y,
            remaining: profile.cast_point,
        });
        self.spell_events.push(SpellEvent {
            caster: unit,
            ability,
            phase: CastPhase::Channel,
            target,
            x,
            y,
            mana_after,
        });
        true
    }

    /// 取走累积的施法相位事件（桥每泵回灌后调；取走即清）
    pub fn drain_spell_events(&mut self) -> Vec<SpellEvent> {
        std::mem::take(&mut self.spell_events)
    }
}

/// 施法拍入口（[`World::step`] 战斗拍之后调用）：先处理死者（只发
/// Endcast），再推进倒计时、完成结算。按实体 id 序逐个处理
pub(super) fn resolve(world: &mut World) {
    let mut i = 0;
    while i < world.entities.len() {
        let Some(cast) = world.entities[i].cast else {
            i += 1;
            continue;
        };
        let id = world.entities[i].id;
        let alive = world.entities[i].is_alive();
        if !alive {
            world.entities[i].cast = None;
            world.spell_events.push(SpellEvent {
                caster: id,
                ability: cast.ability,
                phase: CastPhase::Endcast,
                target: cast.target,
                x: cast.x,
                y: cast.y,
                mana_after: world.entities[i].mana,
            });
            i += 1;
            continue;
        }
        if cast.remaining > 0 {
            world.entities[i]
                .cast
                .as_mut()
                .expect("上方 Some")
                .remaining -= 1;
            if world.entities[i]
                .cast
                .as_ref()
                .expect("上方 Some")
                .remaining
                > 0
            {
                i += 1;
                continue;
            }
        }
        // 完成：扣蓝（cast point 时刻——引擎同构）、起冷却、四相位依序
        let profile = world
            .spell_profiles
            .get(&(cast.ability, cast.level))
            .copied()
            .unwrap_or_default();
        let e = &mut world.entities[i];
        e.mana = (e.mana - profile.mana_cost).max(0.0);
        if profile.cooldown > 0 {
            // 同技能旧冷却已过期才会过受令闸——直接覆写等价于 push；
            // 防御性 retain 保持单技能单条目
            e.ability_cds.retain(|&(a, _)| a != cast.ability);
            e.ability_cds.push((cast.ability, profile.cooldown));
        }
        e.cast = None;
        let mana_after = e.mana;
        for phase in [
            CastPhase::Cast,
            CastPhase::Effect,
            CastPhase::Finish,
            CastPhase::Endcast,
        ] {
            world.spell_events.push(SpellEvent {
                caster: id,
                ability: cast.ability,
                phase,
                target: cast.target,
                x: cast.x,
                y: cast.y,
                mana_after,
            });
        }
        // Effect 相位落地（3.11c）：buff 画像按目标英雄性挑轨施加（眩晕
        // 白名单打断目标在飞 cast）。施加在四相位事件之后——桥回灌顺序
        // buff 先于 spell dispatch（game.rs step），Effect handler 内
        // IsUnitType(STUNNED) 即可读（mana 先行同款纪律）
        if let Some(t) = cast.target {
            super::buff::apply(world, t, cast.ability, cast.level);
        }
        i += 1;
    }
}

#[cfg(test)]
pub(crate) mod tests;
