//! 生命/法力唯一写入口。VM 只保留脱离后端时的本地状态与事件镜像。

use crate::{ArmorType, AttackType, EntityId, SimEvent, UnitDefinition, World};

impl World {
    pub fn set_invulnerable(&mut self, id: EntityId, enabled: bool) {
        if let Some(e) = self.entity_mut(id) {
            e.invulnerable = enabled;
        }
    }
    /// 脚本死亡与 RemoveUnit 区分：古树死亡必须进入相同胜负状态。
    pub fn kill_script_unit(&mut self, id: EntityId) -> Option<SimEvent> {
        let e = self.entity(id)?;
        let event = SimEvent::Died {
            unit: id,
            killer: None,
            x: e.x,
            y: e.y,
        };
        if e.kind == crate::Kind::Ancient {
            self.winner = Some(1 - e.team);
        }
        self.despawn(id);
        Some(event)
    }
    /// JASS unitstate 码：0 life / 1 max life / 2 mana / 3 max mana；
    /// 4 索敌范围（**内部借道码**，非 common.j 公开面——Get/SetUnitAcquireRange
    /// 的世界真值源 Def.aggro，objdata acquisition_range 自 3.1 接线；168 刀）
    pub fn unit_state(&self, id: EntityId, code: u32) -> Option<f32> {
        let e = self.entity(id)?;
        match code {
            0 => Some(e.life()),
            1 => Some(e.definition().max_hp as f32),
            2 => Some(e.mana),
            3 => Some(e.unit_definition.map_or(0.0, |d| d.max_mana)),
            4 => Some(e.definition().aggro),
            _ => None,
        }
    }

    pub fn set_unit_state(&mut self, id: EntityId, code: u32, value: f32) -> Option<f32> {
        if !value.is_finite() {
            return self.unit_state(id, code);
        }
        let e = self.entity_mut(id)?;
        match code {
            0 if e.is_alive() => e.set_life(value),
            0 => {} // 死单位不可通过写生命复活
            2 => e.mana = value.clamp(0.0, e.unit_definition.map_or(0.0, |d| d.max_mana)),
            1 | 3 => {
                let base = e.definition();
                let d = e.unit_definition.get_or_insert(UnitDefinition {
                    type_id: 0,
                    base,
                    armor: 0.0,
                    max_mana: 0.0,
                    initial_mana: 0.0,
                    damage_max: base.damage,
                    night_vision: base.vision,
                    damage_dice: 0,
                    damage_sides: 0,
                    attack_type: AttackType::Normal,
                    armor_type: ArmorType::Medium,
                    hp_regen: 0.0,
                    mana_regen: 0.0,
                });
                if code == 1 {
                    d.base.max_hp = value.max(1.0).ceil() as u32;
                    e.set_life(e.life());
                } else {
                    d.max_mana = value.max(0.0);
                    e.mana = e.mana.min(d.max_mana);
                }
            }
            // 索敌范围写面（SetUnitAcquireRange 直通；负值夹 0）。换装
            // active Def——自动索敌 AI 立即按新圈工作（168 刀）
            4 => {
                let base = e.definition();
                let d = e.unit_definition.get_or_insert(UnitDefinition {
                    type_id: 0,
                    base,
                    armor: 0.0,
                    max_mana: 0.0,
                    initial_mana: 0.0,
                    damage_max: base.damage,
                    night_vision: base.vision,
                    damage_dice: 0,
                    damage_sides: 0,
                    attack_type: AttackType::Normal,
                    armor_type: ArmorType::Medium,
                    hp_regen: 0.0,
                    mana_regen: 0.0,
                });
                d.base.aggro = value.max(0.0);
            }
            _ => return None,
        }
        self.unit_state(id, code)
    }

    /// 已结算的脚本伤害：扣血与普通攻击使用同一生命写入入口。
    /// 类型减免仍由调用者决定；此 API 不把脚本伤害伪装成普通攻击。
    pub fn damage_unit(
        &mut self,
        source: EntityId,
        target: EntityId,
        amount: f32,
    ) -> Vec<SimEvent> {
        if !amount.is_finite() || amount <= 0.0 {
            return Vec::new();
        }
        let Some(t) = self.entity_mut(target).filter(|t| t.is_attackable()) else {
            return Vec::new();
        };
        let actual = amount.min(t.life());
        t.set_life((t.life() - actual).max(0.0));
        let mut events = vec![SimEvent::Damage {
            source,
            target,
            amount: actual.ceil() as u32,
        }];
        if !t.is_alive() {
            events.push(SimEvent::Died {
                unit: target,
                killer: Some(source),
                x: t.x,
                y: t.y,
            });
        }
        events
    }
}

#[cfg(test)]
mod tests;
