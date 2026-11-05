//! 权威持续状态、位置与脚本事件的桥接。trait 壳只委托。
use super::WorldBackend;
use w3sim::SimEvent;

impl WorldBackend {
    /// 出生与 SetUnitOwner 必须使用同一映射；电脑保留阵营但不可被网络座位认领。
    pub(super) fn apply_player_layout(&mut self, id: u32, native: u8) {
        let owner = self.player_layout.player(native);
        let team = self.player_layout.team(native);
        if let Some(e) = self.world_mut().entities.iter_mut().find(|e| e.id == id) {
            e.owner = owner;
            e.team = team;
        }
    }
    pub(crate) fn authoritative_unit_position(&mut self, unit: u32) -> Option<(f32, f32)> {
        self.world().entity(unit).map(|e| (e.x, e.y))
    }

    pub(crate) fn authoritative_set_unit_position(
        &mut self,
        unit: u32,
        x: f32,
        y: f32,
    ) -> Option<(f32, f32)> {
        self.world_mut().set_script_position(unit, x, y)
    }

    pub(crate) fn authoritative_unit_positions(&mut self) -> Vec<(u32, f32, f32)> {
        self.world()
            .entities
            .iter()
            .map(|e| (e.id, e.x, e.y))
            .collect()
    }

    pub(crate) fn authoritative_can_interact_shop(&mut self, buyer: u32, shop: u32) -> bool {
        let w = self.world();
        let (Some(b), Some(s)) = (w.entity(buyer), w.entity(shop)) else {
            return false;
        };
        let dx = b.x - s.x;
        let dy = b.y - s.y;
        // 600 世界单位为当前交互规则；中立店或己方店可买，敌方店拒绝。
        b.is_alive()
            && s.is_alive()
            && (s.team >= 2 || b.team == s.team)
            && dx * dx + dy * dy <= 600.0 * 600.0
    }

    pub(crate) fn authoritative_unit_state(&mut self, unit: u32, code: u32) -> Option<f32> {
        self.world().unit_state(unit, code)
    }

    pub(crate) fn authoritative_set_unit_state(
        &mut self,
        unit: u32,
        code: u32,
        value: f32,
    ) -> Option<f32> {
        self.world_mut().set_unit_state(unit, code, value)
    }

    pub(crate) fn authoritative_damage_unit(
        &mut self,
        source: u32,
        target: u32,
        amount: f32,
    ) -> Option<f32> {
        let events = self.world_mut().damage_unit(source, target, amount);
        self.script_events.extend(events);
        self.world().unit_state(target, 0)
    }

    pub(crate) fn authoritative_world_damage_events(&mut self) -> Vec<(u32, u32, u32)> {
        self.step_events
            .iter()
            .filter_map(|e| match *e {
                SimEvent::Damage {
                    source,
                    target,
                    amount,
                } => Some((source, target, amount)),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn authoritative_finish_step_events(&mut self) {
        self.step_events.append(&mut self.script_events);
    }

    pub(crate) fn authoritative_kill_unit(&mut self, unit: u32) {
        let event = self.world_mut().kill_script_unit(unit);
        if let Some(event) = event {
            if !self
                .script_events
                .iter()
                .any(|e| matches!(e, SimEvent::Died {unit:id,..} if *id == unit))
            {
                self.script_events.push(event);
            }
        }
        self.spawns.remove(&unit);
        self.info.remove(&unit);
    }
}
