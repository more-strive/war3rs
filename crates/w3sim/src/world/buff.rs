//! buff 域（3.11c）：施法命中效果的画像、施加与效果分类。
//!
//! 数据流：AbilityData 的 abuf（buff 表）+ ahdu/adur（英雄/非英雄双轨
//! 时长）由桥逐级量化成 [`BuffEffect`] 注入（`register_buff_profile`，
//! spell_profile 同款）；施法完成拍（cast.rs Effect 相位处）按**目标**
//! 英雄性挑轨挂 `entity.buffs`。**效果分类走 buff 4CC 白名单**（
//! [`BuffKind::of`]）而非 ability 4CC：DotA 自定义技能继承父本基值
//! （ability 码变、abuf 不变），按 buff 码分类对自定义技能天然免疫；
//! 真分类键挂 buff 底表的换源路线**已证伪**（2026-11-05 探针：
//! AbilityBuffData 仅名册元数据列、无效果分类列——分类在引擎二进制），
//! 白名单按码锚逐个入册即终案形态。
//!
//! 生命周期事件走旁路 vec（[`World::buff_events`]，spell_events 同款
//! 先例——不进 SimEvent：桥取走回灌 VM `IsUnitType(STUNNED)`）。
//! v1 假设档：同码重施加 = 刷新时长（war3 同构，未语料实证）；眩晕
//! 打断在飞 cast（Endcast 同形，死亡打断先例）；无时长数据不挂
//! （桥侧已滤，世界侧防御同款）；未识效果码挂记账（入哈希）无门控。

use crate::entity::{BuffEvent, Entity, Kind};
use crate::EntityId;

use super::World;

/// buff 效果分类（白名单硬编码表——数据源见模块注释的假设档）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuffKind {
    /// 眩晕：不能移动/攻击/施法（门控三处见 world.rs / cast.rs）
    Stun,
    /// 未识码：挂记账（入哈希）但无行为门控
    None,
}

impl BuffKind {
    pub fn of(buff: i32) -> Self {
        if buff.to_be_bytes() == *b"BPSE" {
            BuffKind::Stun // 风暴之锤眩晕（AHtb 语料锚）
        } else {
            BuffKind::None
        }
    }
}

/// buff 画像单条：码 + 双轨时长（tick）+ 可选移速/攻速保留系数。施加时按
/// 目标 `Kind::Hero` 挑轨（AHtb：非英雄 5s/英雄 3s——语料锚
/// w3objdata/tests/ability_data.rs）；`move_factor` 有值 = 该条同时施加
/// 减速态（系数挂 ability 侧 order=slow 族——DotA 自定义 buff 码全变，
/// 码白名单不适用，探针定案见 PARALLEL 板记档）；`attack_factor` =
/// DataB 攻速保留系数（107 刀攻速侧；None = 该施加无攻速面）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuffEffect {
    /// buff 4CC（原样 i32）
    pub buff: i32,
    pub normal_ticks: u32,
    pub hero_ticks: u32,
    /// 移速保留系数（0.6 = 保留 60% 原速；None = 无减速）
    pub move_factor: Option<f32>,
    /// 攻速保留系数（0.25 = 攻击冷却/前摇 ×4；None = 无攻速减速）
    pub attack_factor: Option<f32>,
    /// 施加隐身（110 刀）：order==windwalk 族条目——施加即时隐、
    /// 与该条 buff 同拍过期（无源不复隐）
    pub invis: bool,
}

impl World {
    /// 注册 buff 画像（(4CC, 等级) → 效果表）。桥从 AbilityData 逐级
    /// 转换注入；缺席组合 = 该技能不落 buff（spell_profile 的
    /// 「无数据不限制」对 buff 不适用——无数据即无效果）。中途注册
    /// 即时生效
    pub fn register_buff_profile(&mut self, ability: i32, level: u8, effects: Vec<BuffEffect>) {
        self.buff_profiles.insert((ability, level), effects);
    }

    /// 取走累积的 buff 生命周期事件（桥每泵回灌后调；取走即清）
    pub fn drain_buff_events(&mut self) -> Vec<BuffEvent> {
        std::mem::take(&mut self.buff_events)
    }

    /// 脚本侧驱散（`UnitRemoveAbility(B码)` 的世界侧落点，3.11c/3.8 余量）：
    /// 移除在身 buff 并收口派生态——stun 由 [`stunned`] 逐次计算（出列即
    /// 失效）；隐身源出侧面表，空则翻显（与过期拍同规，无源不复隐）；减速
    /// 强度按剩余 buff 的画像重算（多源取最深系数 + 最长剩余——与施加拍
    /// 「取更深」同口径的 v1 近似）。命中发 `gained=false` 生命周期事件
    /// （`IsUnitType(STUNNED)` 回灌与过期同径）。返回是否命中（不在身 = false）
    pub fn remove_buff(&mut self, unit: EntityId, buff: i32) -> bool {
        {
            let Some(e) = self.entities.iter_mut().find(|e| e.id == unit) else {
                return false;
            };
            let Some(pos) = e.buffs.iter().position(|(c, _)| *c == buff) else {
                return false;
            };
            e.buffs.remove(pos);
            if e.invis_buffs.contains(&buff) {
                e.invis_buffs.retain(|&c| c != buff);
                if e.invis_buffs.is_empty() {
                    e.invisible = false;
                    e.recloak = None;
                }
            }
        }
        // 减速面重算只在被移除码属于任一减速画像时（画像静态注入；键排序
        // 只为双跑确定性，系数 min/剩余 max 本身与扫描序无关）
        let mut slow_source = false;
        let mut keys: Vec<(i32, u8)> = self.buff_profiles.keys().copied().collect();
        keys.sort_unstable();
        for key in keys {
            let Some(effects) = self.buff_profiles.get(&key) else {
                continue;
            };
            if effects
                .iter()
                .any(|e| e.buff == buff && (e.move_factor.is_some() || e.attack_factor.is_some()))
            {
                slow_source = true;
                break;
            }
        }
        if slow_source {
            self.recompute_slow(unit);
        }
        self.buff_events.push(BuffEvent {
            unit,
            buff,
            gained: false,
        });
        true
    }

    /// 减速态按剩余 buff 重算（[`World::remove_buff`] 专用）：从全部画像中
    /// 找仍在身的减速 buff，取最深系数（min）与最长剩余；无源即清态。
    /// **v1 近似**：实体只存 buff 码不存施加者画像，同码不同技能按最深处理
    fn recompute_slow(&mut self, unit: EntityId) {
        let remaining: Vec<(i32, u32)> = match self.entities.iter().find(|e| e.id == unit) {
            Some(e) => e.buffs.clone(),
            None => return,
        };
        let mut keys: Vec<(i32, u8)> = self.buff_profiles.keys().copied().collect();
        keys.sort_unstable();
        let (mut move_f, mut attack_f, mut ticks) = (None::<f32>, None::<f32>, 0u32);
        for key in keys {
            let Some(effects) = self.buff_profiles.get(&key) else {
                continue;
            };
            for eff in effects {
                if eff.move_factor.is_none() && eff.attack_factor.is_none() {
                    continue;
                }
                let Some(&(_, rem)) = remaining.iter().find(|(c, _)| *c == eff.buff) else {
                    continue;
                };
                if let Some(f) = eff.move_factor {
                    move_f = Some(move_f.map_or(f, |m: f32| m.min(f)));
                }
                if let Some(f) = eff.attack_factor {
                    attack_f = Some(attack_f.map_or(f, |m: f32| m.min(f)));
                }
                ticks = ticks.max(rem);
            }
        }
        if let Some(e) = self.entities.iter_mut().find(|e| e.id == unit) {
            e.slow = if move_f.is_none() && attack_f.is_none() {
                None
            } else {
                Some((move_f.unwrap_or(1.0), attack_f, ticks))
            };
        }
    }
}

/// 眩晕判定（Entity 上三处门控共用）：任一在身 buff 分类为 Stun
pub(crate) fn stunned(e: &Entity) -> bool {
    e.buffs
        .iter()
        .any(|&(code, _)| BuffKind::of(code) == BuffKind::Stun)
}

/// 施加（cast.rs 完成段调用，Effect 相位时刻）：按目标英雄性挑轨、
/// 同码刷新、发获得事件；Stun 效果打断目标在飞 cast（清 + 只发
/// Endcast——死亡打断同形，war3 眩晕断引导假设档）
pub(super) fn apply(world: &mut World, target: EntityId, ability: i32, level: u8) {
    // 画像先拷出（BuffEffect: Copy——条目数个位数）：循环内要可变借实体
    let effects: Vec<BuffEffect> = world
        .buff_profiles
        .get(&(ability, level))
        .cloned()
        .unwrap_or_default();
    let is_hero = world
        .entity(target)
        .is_some_and(|t| t.kind == Kind::Hero && t.is_alive());
    for eff in effects {
        let ticks = if is_hero {
            eff.hero_ticks
        } else {
            eff.normal_ticks
        };
        if ticks == 0 {
            continue; // 无时长数据不挂（桥侧已滤，防御同款）
        }
        let mut interrupt = None;
        if let Some(t) = world.entity_mut(target) {
            if t.is_alive() {
                if let Some(slot) = t.buffs.iter_mut().find(|(c, _)| *c == eff.buff) {
                    slot.1 = ticks; // 同码刷新（假设档：war3 同构）
                } else {
                    t.buffs.push((eff.buff, ticks));
                }
                if BuffKind::of(eff.buff) == BuffKind::Stun {
                    interrupt = t.cast.take();
                }
                // 减速态（减速效果码刀 + 107 攻速侧）：两系数独立取更深
                // + 刷新时长（假设档：引擎多减速叠加规则复杂，v1 单态取
                // 最强）。时长与该条 buff 同轨同拍过期；攻速面 None 保持
                // （该施加无 DataB 不清已有的更深攻速减速）
                // buff 临时隐身（110 刀）：即时隐（无 fade 记假设档——
                // 渐隐真值挂真机探针）；code 入侧面表供过期收口。
                // 破隐窗口中施加 = 直接翻隐收口 recloak（新源即隐）
                if eff.invis {
                    t.invisible = true;
                    t.recloak = None;
                    if !t.invis_buffs.contains(&eff.buff) {
                        t.invis_buffs.push(eff.buff);
                    }
                }
                if eff.move_factor.is_some() || eff.attack_factor.is_some() {
                    t.slow = Some(match t.slow {
                        Some((f, a, _)) => (
                            eff.move_factor.map_or(f, |mf| f.min(mf)),
                            match (a, eff.attack_factor) {
                                (Some(x), Some(y)) => Some(x.min(y)),
                                (x, y) => x.or(y),
                            },
                            ticks,
                        ),
                        None => (eff.move_factor.unwrap_or(1.0), eff.attack_factor, ticks),
                    });
                }
            }
        }
        world.buff_events.push(BuffEvent {
            unit: target,
            buff: eff.buff,
            gained: true,
        });
        if let Some(tc) = interrupt {
            // 眩晕打断：只发 Endcast（法力未扣——扣费在 cast point 时刻，
            // 死亡打断同形）
            let mana_after = world.entity(target).map_or(0.0, |t| t.mana);
            world.spell_events.push(crate::SpellEvent {
                caster: target,
                ability: tc.ability,
                phase: crate::CastPhase::Endcast,
                target: tc.target,
                x: tc.x,
                y: tc.y,
                mana_after,
            });
        }
    }
}

/// 过期拍（world.rs timers 块调用）：逐条递减，归零即出列并发到期
/// 事件。返回值经世界级局部收集后并入 `buff_events`（借用分离）
pub(super) fn tick_down(e: &mut Entity, expired: &mut Vec<(EntityId, i32)>) {
    let mut kept = Vec::with_capacity(e.buffs.len());
    for (code, remaining) in std::mem::take(&mut e.buffs) {
        if remaining > 1 {
            kept.push((code, remaining - 1));
        } else {
            expired.push((e.id, code));
        }
    }
    e.buffs = kept;
}

#[cfg(test)]
pub(crate) mod tests;
