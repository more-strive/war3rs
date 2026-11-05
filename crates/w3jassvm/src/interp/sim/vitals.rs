//! 持续状态桥：世界在场时从权威值读写；VM 本地表仅为独立运行与事件镜像。
use crate::{ExecError, Handle, Interp};

pub(crate) fn read(it: &mut Interp<'_>, unit: Handle, code: u32) -> f32 {
    let world = it.sim.world_of.get(&unit.0).copied();
    if let (Some(world), Some(backend)) = (world, it.sim.backend.as_mut()) {
        if let Some(value) = backend.unit_state(world, code) {
            return value;
        }
    }
    it.units.get(unit).map_or(0.0, |u| u.state(code))
}

pub(crate) fn write(it: &mut Interp<'_>, unit: Handle, code: u32, value: f32) -> f32 {
    let world = it.sim.world_of.get(&unit.0).copied();
    let actual = if let (Some(world), Some(backend)) = (world, it.sim.backend.as_mut()) {
        backend.set_unit_state(world, code, value).unwrap_or(value)
    } else {
        value
    };
    if let Some(u) = it.units.get_mut(unit) {
        u.set_state(code, actual);
    }
    actual
}

pub(crate) fn damage(
    it: &mut Interp<'_>,
    source: Handle,
    target: Handle,
    amount: f32,
) -> Option<f32> {
    let target = it.sim.world_of.get(&target.0).copied()?;
    let source = it.sim.world_of.get(&source.0).copied().unwrap_or(0);
    it.sim.backend.as_mut()?.damage_unit(source, target, amount)
}

impl crate::Interp<'_> {
    /// 普通攻击与脚本伤害共用受伤/阈值通道；脚本伤害在 native 内即时分发。
    pub fn sync_world_damage(&mut self, hits: Vec<(u32, u32, u32)>) -> Result<(), ExecError> {
        for (source, target, amount) in hits {
            let Some(target) = self.handle_of_world(target) else {
                continue;
            };
            let Some(u) = self.units.get(target).filter(|u| u.alive) else {
                continue;
            };
            let old = u.life;
            let id = self.world_id_of(target).unwrap_or(0);
            let value = self.sim.backend.as_mut().and_then(|b| b.unit_state(id, 0));
            // step 已清理的死者，受伤回调仍先于死亡回调看到 life=0。
            let new = value.unwrap_or(0.0);
            self.units.get_mut(target).expect("已检查").life = new;
            let source = self.handle_of_world(source).unwrap_or(Handle(0));
            super::super::damage::fire_unit_damaged(self, source, target, amount as f32)?;
            super::super::states::on_state_changed(self, target, 0, old, new)?;
        }
        Ok(())
    }
}
