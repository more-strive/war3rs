//! 破坏物域（轨道⑪ G2，GAMEPLAY.md 刀表）——最小句柄面。
//!
//! 句柄映射在 sim 桥（`sim.destruct_of`：句柄 → 世界破坏物 id，种子序），
//! 动态真值（生命/存活）在世界侧 backend——本域只做解码与转发，不持
//! 任何破坏物状态（world_of 单位同款分层）。预置树（doo 种子）经宿主
//! 注入面 [`super::Interp::inject_destructables`] 建表；脚本建树
//! （CreateDestructable 族）与 widget 全家归 G3+ 余量。
//!
//! 语义决策：
//! - KillDestructable 返 nothing（common.j 生效版无返回值）；句柄不在
//!   破坏物映射（null/单位/未知）no-op——引擎对类型不符无定义，防御面
//!   如实吞掉；
//! - GetWidgetLife **只在破坏物句柄受理**（答世界侧实例生命，死树 0）；
//!   单位半边已有既有实现（units 域 GetUnitState 同臂，Avul 测试链锁
//!   实值）——非破坏物句柄 fall-through（返 None 让链续走），不吞单位。

use crate::value::Value;
use crate::ExecError;

pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        "KillDestructable" => {
            if let Some(world_id) = handle(0).and_then(|h| it.sim.destruct_of.get(&h.0).copied()) {
                let mut backend = it.sim.backend.take();
                if let Some(b) = backend.as_mut() {
                    b.kill_destructible(world_id);
                }
                it.sim.backend = backend;
            }
            r(Value::Null)
        }
        "GetWidgetLife" => {
            let world_id = handle(0).and_then(|h| it.sim.destruct_of.get(&h.0).copied());
            let Some(world_id) = world_id else {
                // 非破坏物句柄（单位/null/未知）：fall-through 走单位半边
                return None;
            };
            let mut backend = it.sim.backend.take();
            let life = backend.as_mut().and_then(|b| b.destructible_life(world_id));
            it.sim.backend = backend;
            r(Value::Real(life.unwrap_or(0.0)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::interp::sim::{DestructibleSeedWire, SimBackend};

    use crate::value::Value;

    /// 桩后端：种子计数 + kill/life 记账（最小消费面）
    struct Stub {
        seeded: usize,
        killed: Vec<u32>,
    }
    impl SimBackend for Stub {
        fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            0
        }
        fn advance(&mut self) {}
        fn seed_destructibles(&mut self, seeds: Vec<DestructibleSeedWire>) {
            self.seeded = seeds.len();
        }
        fn kill_destructible(&mut self, id: u32) -> bool {
            self.killed.push(id);
            true
        }
        fn destructible_life(&mut self, id: u32) -> Option<f32> {
            Some(if self.killed.contains(&id) { 0.0 } else { 50.0 })
        }
    }

    fn interp_with_stub() -> crate::Interp<'static> {
        let mut it = crate::Interp::with_fuel(10_000);
        it.set_sim_backend(Box::new(Stub {
            seeded: 0,
            killed: Vec::new(),
        }));
        it.inject_destructables(2);
        it
    }

    fn call(it: &mut crate::Interp<'static>, name: &str, args: &[Value]) -> Value {
        crate::interp::destructables::native(it, name, args, 0)
            .expect("域应受理")
            .expect("无执行错")
    }

    #[test]
    fn kill_and_life_route_through_backend_by_handle() {
        let mut it = interp_with_stub();
        // 句柄 1、2（alloc 从 1 起）；杀 1 → 后端收到世界 id 0
        let h = Value::Handle(crate::value::Handle(1));
        assert_eq!(
            call(&mut it, "KillDestructable", std::slice::from_ref(&h)),
            Value::Null
        );
        // GetWidgetLife 读杀死的 0 号 → 0.0；活的 1 号 → 50.0
        let dead = call(&mut it, "GetWidgetLife", &[h]);
        let alive = call(
            &mut it,
            "GetWidgetLife",
            &[Value::Handle(crate::value::Handle(2))],
        );
        assert_eq!(dead, Value::Real(0.0));
        assert_eq!(alive, Value::Real(50.0));
    }

    #[test]
    fn unknown_handle_is_silent_noop_and_fall_through() {
        let mut it = interp_with_stub();
        let ghost = Value::Handle(crate::value::Handle(99));
        assert_eq!(
            call(&mut it, "KillDestructable", std::slice::from_ref(&ghost)),
            Value::Null
        );
        // 非破坏物句柄：GetWidgetLife fall-through（单位半边在 units 域）
        assert!(
            crate::interp::destructables::native(&mut it, "GetWidgetLife", &[ghost], 0).is_none()
        );
        assert_eq!(
            call(&mut it, "KillDestructable", &[Value::Null]),
            Value::Null
        );
        assert!(
            crate::interp::destructables::native(&mut it, "GetWidgetLife", &[Value::Null], 0)
                .is_none()
        );
    }

    #[test]
    fn non_domain_names_fall_through() {
        let mut it = interp_with_stub();
        assert!(
            crate::interp::destructables::native(&mut it, "GetUnitLife", &[Value::Null], 0)
                .is_none(),
            "非破坏物面不受理"
        );
    }
}
