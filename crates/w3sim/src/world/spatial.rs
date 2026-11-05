//! 脚本位置写入域。世界和 VM 的空间查询共享同一位置。
use crate::{EntityId, World};

impl World {
    /// 清旧路径使后续移动从新位置规划；SetPosition 寻路挤兑差异待 parity。
    pub fn set_script_position(&mut self, id: EntityId, x: f32, y: f32) -> Option<(f32, f32)> {
        let e = self.entity_mut(id)?;
        if x.is_finite() && y.is_finite() {
            (e.x, e.y) = (x, y);
            e.path.clear();
        }
        Some((e.x, e.y))
    }
}
