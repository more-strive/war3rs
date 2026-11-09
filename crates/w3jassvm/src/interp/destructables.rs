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

use super::sched::EnumCtx;
use crate::value::{Handle, Value};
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
                    it.sim.map_destructible(h.0, id);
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
        // ———— 枚举域（G3 余量·发芽 Sprout 的引擎缺口）：矩形内破坏物
        // 逐个 filter → 动作回调（EnumItemsInRect 同构）；候选 = 句柄
        // 升序（种子序 + 建树序——destruct_of 建档递增，枚举序确定）
        // × 矩形过滤（xy 经 backend 钩——世界是真值源）。上下文同栈
        // 共槽：GetFilterDestructable 过滤态 / GetEnumDestructable
        // 动作态（GetFilterUnit|GetEnumUnit 同规假设档）。null rect/
        // null 回调如实空转（枚举族惯例）；backend 缺席 = 无破坏物
        // 概念，候选空集
        "EnumDestructablesInRect" => {
            let Some(rect) = handle(0).and_then(|rh| it.geom.rect_get(rh)) else {
                return r(Value::Null);
            };
            let filter = handle(1).and_then(|b| it.sched.boolexpr(b));
            let Some(code) = args.get(2).and_then(Value::as_code) else {
                return r(Value::Null);
            };
            let mut handles: Vec<u32> = it.sim.destruct_of.keys().copied().collect();
            handles.sort_unstable();
            for h in handles {
                let Some(&world_id) = it.sim.destruct_of.get(&h) else {
                    continue;
                };
                let mut backend = it.sim.backend.take();
                let pos = backend.as_mut().and_then(|b| b.destructible_pos(world_id));
                it.sim.backend = backend;
                let Some((x, y)) = pos else {
                    continue; // 越界/已移除/后端无概念——不参与枚举
                };
                if !(x >= rect.minx && x <= rect.maxx && y >= rect.miny && y <= rect.maxy) {
                    continue;
                }
                it.sched.push_enum(EnumCtx {
                    destructable: Some(Handle(h)),
                    ..Default::default()
                });
                let pass = match &filter {
                    Some(f) => it.call_code(f, 0),
                    None => Ok(Value::Bool(true)),
                };
                if matches!(pass, Ok(Value::Bool(true))) {
                    let act = it.call_code(&code, 0);
                    it.sched.pop_enum();
                    if let Err(e) = act {
                        return Some(Err(e));
                    }
                } else {
                    it.sched.pop_enum();
                    if let Err(e) = pass {
                        return Some(Err(e));
                    }
                }
            }
            r(Value::Null)
        }
        "GetFilterDestructable" | "GetEnumDestructable" => r(it
            .sched
            .enum_destructable()
            .map_or(Value::Null, Value::Handle)),
        // 位置读面（枚举配套；单位半边 GetUnitX 同径——世界是真值源）
        "GetDestructableX" | "GetDestructableY" => {
            let v = handle(0).and_then(|h| {
                let wid = it.sim.destruct_of.get(&h.0).copied()?;
                let mut backend = it.sim.backend.take();
                let pos = backend.as_mut().and_then(|b| b.destructible_pos(wid));
                it.sim.backend = backend;
                pos
            });
            r(Value::Real(match (name, v) {
                ("GetDestructableX", Some((x, _))) => x,
                ("GetDestructableY", Some((_, y))) => y,
                _ => 0.0,
            }))
        }
        // BJ 存活谓词（common.j 无原生版——BJ 库惯例薄封装）：
        // 经 destructible_life 读面（>0 即活；None/死树答 false）
        "IsDestructableAliveBJ" => {
            let alive = handle(0).and_then(|h| {
                let wid = it.sim.destruct_of.get(&h.0).copied()?;
                let mut backend = it.sim.backend.take();
                let life = backend.as_mut().and_then(|b| b.destructible_life(wid));
                it.sim.backend = backend;
                life
            });
            r(Value::Bool(alive.is_some_and(|l| l > 0.0)))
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
        pos: std::collections::BTreeMap<u32, (f32, f32)>,
        /// 杀树令落点（脚本 IssueTargetOrder 臂）：(unit, destructible)
        attack_tree: std::rc::Rc<std::cell::RefCell<Vec<(u32, u32)>>>,
    }
    impl SimBackend for Stub {
        fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            0
        }
        fn advance(&mut self) {}
        fn seed_destructibles(&mut self, seeds: Vec<DestructibleSeedWire>) {
            self.seeded = seeds.len();
            for (i, sd) in seeds.iter().enumerate() {
                self.pos.insert(i as u32, (sd.x, sd.y));
            }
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
        fn destructible_pos(&mut self, id: u32) -> Option<(f32, f32)> {
            self.pos.get(&id).copied()
        }
        fn order_attack_destructible(&mut self, unit: u32, destructible: u32) -> bool {
            self.attack_tree.borrow_mut().push((unit, destructible));
            true
        }
    }

    fn interp_with_stub() -> crate::Interp<'static> {
        let mut it = crate::Interp::with_fuel(10_000);
        it.set_sim_backend(Box::new(Stub {
            seeded: 0,
            killed: Vec::new(),
            spawned: Vec::new(),
            templates: std::collections::BTreeMap::new(),
            pos: std::collections::BTreeMap::new(),
            attack_tree: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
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

    /// 枚举域（G3 余量）：EnumDestructablesInRect × GetEnumDestructable ×
    /// GetDestructableX/Y × IsDestructableAliveBJ——脚本级全链（Rect 域
    /// + Condition boolexpr + 回调上下文），桩种子两树一死（矩形内外/
    ///   存活过滤三态）
    #[test]
    fn enum_destructables_in_rect_filters_and_invokes_action() {
        let prog = w3jass::parse(
            r#"
native Rect takes real minx, real miny, real maxx, real maxy returns rect
native EnumDestructablesInRect takes rect r, boolexpr filter, code actionFunc returns nothing
native GetFilterDestructable takes nothing returns destructable
native GetEnumDestructable takes nothing returns destructable
native GetDestructableX takes destructable d returns real
native GetDestructableY takes destructable d returns real
native IsDestructableAliveBJ takes destructable d returns boolean
native KillDestructable takes destructable d returns nothing
native CreateTrigger takes nothing returns trigger
native TriggerRegisterTimerEvent takes trigger t, real timeout, boolean periodic returns event
native Condition takes code func returns boolexpr
globals
integer visits = 0
integer kills = 0
real seen_x = -1.0
real seen_y = -1.0
real enum_x = -1.0
destructable seen = null
endglobals
function filt takes nothing returns boolean
    return IsDestructableAliveBJ(GetFilterDestructable())
endfunction
function act takes nothing returns nothing
    set visits = visits + 1
    set seen = GetEnumDestructable()
    set seen_x = GetDestructableX(seen)
    set seen_y = GetDestructableY(seen)
    call KillDestructable(seen)
    set kills = kills + 1
endfunction
function main takes nothing returns nothing
    call EnumDestructablesInRect(Rect(0.0, 0.0, 100.0, 100.0), Condition(function filt), function act)
endfunction
"#,
        )
        .expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = crate::Interp::with_fuel(10_000);
        it.set_sim_backend(Box::new(Stub {
            seeded: 0,
            killed: Vec::new(),
            spawned: Vec::new(),
            templates: std::collections::BTreeMap::new(),
            pos: [
                (0u32, (64.0, 64.0)),
                (1u32, (200.0, 200.0)),
                (2u32, (32.0, 48.0)),
            ]
            .into_iter()
            .collect(),
            attack_tree: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }));
        // 预杀 2 号（存活过滤的死者样本）；句柄 1..=3 ↔ 世界 id 0..=2
        it.inject_destructables(3);
        let k = Value::Handle(crate::value::Handle(3));
        call(&mut it, "KillDestructable", std::slice::from_ref(&k));
        it.load(units);
        it.init_globals().expect("全局");
        it.call("main").expect("main");
        let visits = match it.global("visits").expect("全局") {
            Value::Int(v) => *v,
            v => panic!("visits 应 int：{v:?}"),
        };
        let kills = match it.global("kills").expect("全局") {
            Value::Int(v) => *v,
            v => panic!("kills 应 int：{v:?}"),
        };
        let sx = match it.global("seen_x").expect("全局") {
            Value::Real(v) => *v,
            v => panic!("seen_x 应 real：{v:?}"),
        };
        let sy = match it.global("seen_y").expect("全局") {
            Value::Real(v) => *v,
            v => panic!("seen_y 应 real：{v:?}"),
        };
        // 矩形 [0,100]² 内：0 号 (64,64) 活 ✓；1 号 (200,200) 界外 ✗；
        // 2 号 (32,48) 界内但已死 ✗——恰好 1 次动作回调
        assert_eq!(visits, 1, "矩形×存活过滤后恰访问 1 树");
        assert_eq!(kills, 1);
        assert_eq!(sx, 64.0, "枚举态 XY 读回");
        assert_eq!(sy, 64.0);
    }

    /// 脚本杀树令（G2 目标臂的脚本侧对称面）：`IssueTargetOrder(u,
    /// "attack", tree)` 必须路由到后端 `order_attack_destructible`
    /// （破坏物 id 空间），而不是被当成「无世界映射的单位目标」拒掉。
    /// 348 之后玩家点树与脚本发令走同一条世界令——本测锁目标解码三态
    #[test]
    fn issue_target_order_routes_tree_handle_to_destructible_arm() {
        let prog = w3jass::parse(
            r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateDestructable takes integer objectid, real x, real y, real face, real scale, real variation returns destructable
native IssueTargetOrder takes unit u, string o, widget t returns boolean
globals
unit u = null
destructable tree = null
boolean tree_ok = false
boolean unit_ok = false
endglobals
function setup takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set tree = CreateDestructable('ATtr', 64.0, 64.0, 0.0, 1.0, 0)
endfunction
function probe_tree takes nothing returns nothing
    set tree_ok = IssueTargetOrder(u, "attack", tree)
endfunction
function probe_unit takes nothing returns nothing
    set unit_ok = IssueTargetOrder(u, "attack", u)
endfunction
function main takes nothing returns nothing
endfunction
"#,
        )
        .expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let logged = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut it = crate::Interp::with_fuel(10_000);
        it.set_sim_backend(Box::new(Stub {
            seeded: 0,
            killed: Vec::new(),
            spawned: Vec::new(),
            templates: [(
                *b"ATtr",
                DestructibleTemplateWire {
                    hp: 50,
                    blocks_path: true,
                    is_tree: true,
                },
            )]
            .into_iter()
            .collect(),
            pos: std::collections::BTreeMap::new(),
            attack_tree: std::rc::Rc::clone(&logged),
        }));
        it.load(units);
        it.init_globals().expect("全局");
        it.call("setup").expect("setup");
        it.call("probe_tree").expect("probe_tree");
        assert!(
            matches!(it.global("tree_ok"), Some(Value::Bool(true))),
            "杀树令应受理：{:?}",
            it.global("tree_ok")
        );
        // 后端收到（世界单位 id 0，世界树 id 100——Stub.spawn_destructible 序）
        assert_eq!(*logged.borrow(), vec![(0u32, 100u32)], "落到破坏物臂");
        // 目标是自己（单位）：走单位臂（Stub 未实现 order_attack → false），
        // 不被破坏物臂吞掉
        it.call("probe_unit").expect("probe_unit");
        assert!(
            matches!(it.global("unit_ok"), Some(Value::Bool(false))),
            "单位目标不进破坏物臂"
        );
        assert_eq!(logged.borrow().len(), 1, "单位臂不追加杀树记录");
    }
}
