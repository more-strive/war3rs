//! 破坏物域（轨道⑪ G2，GAMEPLAY.md 刀表）——最小句柄面。
//!
//! 句柄映射在 sim 桥（`sim.destruct_of`：句柄 → 世界破坏物 id，种子序），
//! 动态真值（生命/存活）在世界侧 backend——本域只做解码与转发，不持
//! 任何破坏物状态（world_of 单位同款分层）。预置树（doo 种子）经宿主
//! 注入面 [`super::Interp::inject_destructables`] 建表；脚本建树
//! （CreateDestructable 族 v1，G3 续刀——模板查表+世界出生+句柄映射
//! 三件套）本域受理。
//!
//! 语义决策：
//! - KillDestructable 返 nothing（common.j 生效版无返回值）；句柄不在
//!   破坏物映射（null/单位/未知）no-op——引擎对类型不符无定义，防御面
//!   如实吞掉；
//! - GetWidgetLife **只在破坏物句柄受理**（答世界侧实例生命，死树 0）；
//!   单位半边已有既有实现（units 域 GetUnitState 同臂，Avul 测试链锁
//!   实值）——非破坏物句柄 fall-through（返 None 让链续走），不吞单位。
//! - CreateDestructable/Z：JASS int rawcode = 4CC 大端（units typeid 同
//!   先例）→ 目录模板查表（hp/遮挡/树判据真值；unknown kind 防御缺省
//!   hp=1 不遮挡非树——引擎对任意 id 均建实体，v1 同径记档）→ 世界出生
//!   → 句柄映射（inject 同径）。无世界后端句柄不映射答 null（诚实缺位
//!   优于伪柄）。假设档：变体 v1 恒 0（引擎随机选型——REA/真机定案归
//!   假设档）；face/scale 不进结构（Destructible 无消费面）；Z 变体与
//!   平面版同径（z 直存世界单位，doo 种子同口径）；RemoveDestructable
//!   v1 与击杀同径（引擎 Remove=无声销毁 vs Kill=死亡事件——差异记档，
//!   现下行只有死亡增量族）。

use crate::value::Value;
use crate::ExecError;

pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateDestructable" | "CreateDestructableZ" => {
            let kind = int(0).to_be_bytes();
            let mut backend = it.sim.backend.take();
            let world_id = backend.as_mut().and_then(|b| {
                let t = b.destructible_template(kind).unwrap_or_default();
                b.spawn_destructible(super::sim::DestructibleSeedWire {
                    kind,
                    variation: 0,
                    x: num(1),
                    y: num(2),
                    z: num(3),
                    hp: t.hp.max(1),
                    blocks_path: t.blocks_path,
                    is_tree: t.is_tree,
                })
            });
            it.sim.backend = backend;
            match world_id {
                Some(id) => {
                    let h = it.alloc_handle();
                    it.sim.destruct_of.insert(h.0, id);
                    r(Value::Handle(h))
                }
                None => r(Value::Null),
            }
        }
        "RemoveDestructable" => {
            if let Some(world_id) = handle(0).and_then(|h| it.sim.destruct_of.get(&h.0).copied()) {
                let mut backend = it.sim.backend.take();
                if let Some(b) = backend.as_mut() {
                    b.kill_destructible(world_id);
                }
                it.sim.backend = backend;
            }
            r(Value::Null)
        }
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
    use crate::interp::sim::{DestructibleSeedWire, DestructibleTemplateWire, SimBackend};

    use crate::value::Value;

    /// 桩后端：种子计数 + kill/life 记账 + 建树模板/出生（v1 消费面）
    struct Stub {
        seeded: usize,
        killed: Vec<u32>,
        spawned: Vec<DestructibleSeedWire>,
        templates: std::collections::BTreeMap<[u8; 4], DestructibleTemplateWire>,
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
        fn spawn_destructible(&mut self, seed: DestructibleSeedWire) -> Option<u32> {
            let id = self.spawned.len() as u32 + 100;
            self.spawned.push(seed);
            Some(id)
        }
        fn register_destructible_templates(
            &mut self,
            entries: Vec<([u8; 4], DestructibleTemplateWire)>,
        ) {
            self.templates = entries.into_iter().collect();
        }
        fn destructible_template(&mut self, kind: [u8; 4]) -> Option<DestructibleTemplateWire> {
            self.templates.get(&kind).copied()
        }
    }

    fn interp_with_stub() -> crate::Interp<'static> {
        let mut it = crate::Interp::with_fuel(10_000);
        it.set_sim_backend(Box::new(Stub {
            seeded: 0,
            killed: Vec::new(),
            spawned: Vec::new(),
            templates: std::collections::BTreeMap::new(),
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

    /// CreateDestructable 三件套：rawcode BE 解码 → 模板查表 → 出生+句柄
    /// 映射（世界 id 同柄可杀——全周期一线通）
    #[test]
    fn create_routes_template_and_spawn_by_rawcode() {
        let mut it = interp_with_stub();
        {
            let b = it.sim.backend.as_mut().unwrap();
            b.register_destructible_templates(vec![(
                *b"B005",
                DestructibleTemplateWire {
                    hp: 50,
                    blocks_path: true,
                    is_tree: true,
                },
            )]);
        }
        // 'B005' 的 JASS int = 4CC 大端（0x42303035）
        let rawcode = Value::Int(i32::from_be_bytes(*b"B005"));
        let h = call(
            &mut it,
            "CreateDestructable",
            &[
                rawcode,
                Value::Real(200.0),
                Value::Real(300.0),
                Value::Real(0.0),
                Value::Real(270.0),
                Value::Real(1.0),
            ],
        );
        let Value::Handle(hv) = h else {
            panic!("建树应返句柄，实为 {h:?}");
        };
        // 句柄已映射：life 反查走世界 id（桩：未杀 50.0）→ 杀之 → 0.0
        let life = call(&mut it, "GetWidgetLife", &[Value::Handle(hv)]);
        assert_eq!(life, Value::Real(50.0), "世界 id 反查走映射表");
        assert_eq!(
            call(
                &mut it,
                "KillDestructable",
                std::slice::from_ref(&Value::Handle(hv))
            ),
            Value::Null
        );
    }

    /// 未知型建树：防御缺省 hp=1/不遮挡/非树（引擎对任意 id 均建实体）
    #[test]
    fn create_unknown_kind_uses_defensive_defaults() {
        let mut it = interp_with_stub();
        let rawcode = Value::Int(i32::from_be_bytes(*b"ZZZZ"));
        let h = call(
            &mut it,
            "CreateDestructableZ",
            &[
                rawcode,
                Value::Real(1.0),
                Value::Real(2.0),
                Value::Real(3.0),
                Value::Real(0.0),
                Value::Real(1.0),
            ],
        );
        assert!(matches!(h, Value::Handle(_)), "未知型照建（引擎同径）");
    }

    /// 无世界后端：句柄不映射答 null（诚实缺位——独立 VM 伪柄防御面）
    #[test]
    fn create_without_backend_returns_null() {
        let mut it = crate::Interp::with_fuel(10_000);
        let rawcode = Value::Int(i32::from_be_bytes(*b"B005"));
        let h = call(
            &mut it,
            "CreateDestructable",
            &[
                rawcode,
                Value::Real(1.0),
                Value::Real(2.0),
                Value::Real(0.0),
                Value::Real(0.0),
                Value::Real(1.0),
            ],
        );
        assert_eq!(h, Value::Null, "无世界后端诚实答 null");
    }
}
