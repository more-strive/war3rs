//! 世界位置是脚本查询与空间枚举的来源，避免生命同源后仍按出生位置治疗/伤害。
use crate::{ExecError, Handle, Interp};

pub(crate) fn read(it: &mut Interp<'_>, unit: Handle) -> Option<(f32, f32)> {
    if let Some(id) = it.world_id_of(unit) {
        if let Some(position) = it.sim.backend.as_mut().and_then(|b| b.unit_position(id)) {
            return Some(position);
        }
    }
    it.units.get(unit).map(|u| (u.x, u.y))
}

pub(crate) fn write(it: &mut Interp<'_>, unit: Handle, x: f32, y: f32) -> Option<(f32, f32)> {
    let old = read(it, unit)?;
    if !x.is_finite() || !y.is_finite() {
        return Some(old);
    }
    let actual = it
        .world_id_of(unit)
        .and_then(|id| {
            it.sim
                .backend
                .as_mut()
                .and_then(|b| b.set_unit_position(id, x, y))
        })
        .unwrap_or((x, y));
    let u = it.units.get_mut(unit)?;
    (u.x, u.y) = actual;
    Some(actual)
}

impl Interp<'_> {
    /// 空间枚举仍消费 VM 单位表；在脚本泵前及世界移动后同步，并分发区域
    /// 边沿与入圈边沿（后者为成对尾拍：同步循环内脚本迁移不分发——
    /// `syncing` 门拦下 on_unit_moved 的脚本路径，同批位移由尾拍按
    /// before/after 快照差统一评估，防双发；回调报错也保证门复位）。
    pub fn sync_world_positions(&mut self) -> Result<(), ExecError> {
        let positions = self
            .sim
            .backend
            .as_mut()
            .map(|b| b.unit_positions())
            .unwrap_or_default();
        // 入圈注册非空才取全表快照（无注册 = 零成本直通）
        let before = if self.inrange.is_empty() {
            Vec::new()
        } else {
            self.units.alive_positions()
        };
        self.inrange.syncing = true;
        let mut res = Ok(());
        for (id, x, y) in positions {
            let Some(h) = self.handle_of_world(id) else {
                continue;
            };
            // 前一单位的区域触发器可能已传送当前单位；不要用旧快照覆盖它。
            let (x, y) = self
                .sim
                .backend
                .as_mut()
                .and_then(|b| b.unit_position(id))
                .unwrap_or((x, y));
            let Some(u) = self.units.get_mut(h) else {
                continue;
            };
            let old = (u.x, u.y);
            (u.x, u.y) = (x, y);
            if let Err(e) = super::super::regions::on_unit_moved(self, h, old, (x, y)) {
                res = Err(e);
                break;
            }
        }
        self.inrange.syncing = false;
        res?;
        super::super::inrange::on_positions_synced(self, &before)
    }
}
