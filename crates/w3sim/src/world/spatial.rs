//! 脚本位置写入域。世界和 VM 的空间查询共享同一位置。
use crate::{EntityId, World};

impl World {
    /// 清旧路径使后续移动从新位置规划；SetPosition 寻路挤兑差异待 parity。
    /// 实体已出表（死者）时回退改写死亡快照/重生台账坐标（G6 复活链
    /// 挪尸钩——DotA BRO 倒数剩 2s SetUnitPosition 挪尸至泉的引擎承接：
    /// 复活落位=尸位语义）。
    pub fn set_script_position(&mut self, id: EntityId, x: f32, y: f32) -> Option<(f32, f32)> {
        if let Some(e) = self.entity_mut(id) {
            if x.is_finite() && y.is_finite() {
                (e.x, e.y) = (x, y);
                e.path.clear();
            }
            return Some((e.x, e.y));
        }
        if x.is_finite() && y.is_finite() && self.set_death_position(id, x, y) {
            return Some((x, y));
        }
        None
    }
}
