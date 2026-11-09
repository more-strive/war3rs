//! 发令事件域测试：三形点火与上下文读面 / order id 表（真图数值锚，
//! 851968+w3g 动作码互证）/ OrderId·OrderId2String 往返 / current_order
//! 记账 / 拒令不点火。

use crate::Interp;

/// 脚本夹具：两单位（玩家 0/5）+ 三形注册（单位级挂 u、玩家级挂玩家 0
/// 带 filter 门）+ 各形 handler 把上下文写进全局；oid_suite 内联断言
/// OrderId 族（无宿主参入口——Interp::call 无参，全走脚本自断）
fn script() -> w3jass::Program {
    w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateTrigger takes nothing returns trigger
native TriggerRegisterUnitEvent takes trigger t, unit u, unitevent e returns event
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerunitevent e, boolexpr f returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native ConvertUnitEvent takes integer i returns unitevent
native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native Condition takes code f returns boolexpr
native IssuePointOrder takes unit u, string o, real x, real y returns boolean
native IssueTargetOrder takes unit u, string o, widget t returns boolean
native IssueImmediateOrder takes unit u, string o returns boolean
native GetIssuedOrderId takes nothing returns integer
native GetOrderPointX takes nothing returns real
native GetOrderPointY takes nothing returns real
native GetOrderTargetUnit takes nothing returns unit
native GetOrderTarget takes nothing returns widget
native GetOrderTargetDestructable takes nothing returns destructable
native GetTriggerUnit takes nothing returns unit
native GetUnitCurrentOrder takes unit u returns integer
native OrderId takes string s returns integer
native OrderId2String takes integer i returns string
globals
unit u
unit v
integer got_id = -1
real got_x = -1.0
real got_y = -1.0
unit got_target = null
widget got_widget = null
destructable got_dest = null
unit got_trigger_unit = null
integer player_hits = 0
integer filter_seen = 0
integer oid_bad = 0
integer o2s_bad = 0
integer probe_oid = -1
integer issue_ok = -1
endglobals
function on_order takes nothing returns nothing
    set got_id = GetIssuedOrderId()
    set got_x = GetOrderPointX()
    set got_y = GetOrderPointY()
    set got_target = GetOrderTargetUnit()
    set got_widget = GetOrderTarget()
    set got_dest = GetOrderTargetDestructable()
    set got_trigger_unit = GetTriggerUnit()
endfunction
function on_player_order takes nothing returns nothing
    set player_hits = player_hits + 1
endfunction
function filter_gate takes nothing returns boolean
    set filter_seen = filter_seen + 1
    return true
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local trigger p = CreateTrigger()
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set v = CreateUnit(Player(5), 'hfoo', 100.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(75))
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(76))
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(77))
    call TriggerAddAction(t, function on_order)
    call TriggerRegisterPlayerUnitEvent(p, Player(0), ConvertPlayerUnitEvent(38), Condition(function filter_gate))
    call TriggerRegisterPlayerUnitEvent(p, Player(0), ConvertPlayerUnitEvent(39), Condition(function filter_gate))
    call TriggerRegisterPlayerUnitEvent(p, Player(0), ConvertPlayerUnitEvent(40), Condition(function filter_gate))
    call TriggerAddAction(p, function on_player_order)
endfunction
function issue_point takes nothing returns nothing
    call IssuePointOrder(u, "move", 256.0, 512.0)
endfunction
function issue_target_attack takes nothing returns nothing
    call IssueTargetOrder(u, "attack", v)
endfunction
function issue_smart_on_self takes nothing returns nothing
    call IssueTargetOrder(u, "smart", u)
endfunction
function issue_stop takes nothing returns nothing
    call IssueImmediateOrder(u, "stop")
endfunction
function issue_rejected takes nothing returns nothing
    set issue_ok = IssueTargetOrder(u, "attack", null)
endfunction
function probe_cur_order takes nothing returns nothing
    set probe_oid = GetUnitCurrentOrder(u)
endfunction
function oid_suite takes nothing returns nothing
    if OrderId("smart") != 851971 then set oid_bad = oid_bad + 1 endif
    if OrderId("stop") != 851972 then set oid_bad = oid_bad + 1 endif
    if OrderId("attack") != 851983 then set oid_bad = oid_bad + 1 endif
    if OrderId("move") != 851986 then set oid_bad = oid_bad + 1 endif
    if OrderId("patrol") != 851990 then set oid_bad = oid_bad + 1 endif
    // 全表翻真（277 刀）：旧 "hold" 假串修正为原版 "holdposition"
    if OrderId("holdposition") != 851993 then set oid_bad = oid_bad + 1 endif
    // 表查优先于 4CC："slow"/"heal" 在表（852075/852063）——OrderId 不走
    // rawcode 编码；表外 4CC 兜底不变（"zzzz"）
    if OrderId("slow") != 852075 then set oid_bad = oid_bad + 1 endif
    if OrderId("heal") != 852063 then set oid_bad = oid_bad + 1 endif
    if OrderId("zzzz") != 'zzzz' then set oid_bad = oid_bad + 1 endif
    // 技能长串假设档翻真（旧 v1 答 0）
    if OrderId("thunderbolt") != 852095 then set oid_bad = oid_bad + 1 endif
    if OrderId("frostnova") != 852226 then set oid_bad = oid_bad + 1 endif
    if OrderId2String(851971) != "smart" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851972) != "stop" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851983) != "attack" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851986) != "move" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(852095) != "thunderbolt" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851993) != "holdposition" then set o2s_bad = o2s_bad + 1 endif
    // FF4 实证 852625（AItb 显影尘）无串：如实空串（id→技能直连另刀）
    if OrderId2String(852625) != "" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String('slow') != "slow" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(16909060) != "" then set o2s_bad = o2s_bad + 1 endif
endfunction
"#,
    )
    .unwrap()
}

/// 最小世界后端：四基础令全受理（spawn 单调 id）
mod backend {
    use crate::interp::sim::SimBackend;

    pub struct Orders(u32);
    impl Orders {
        pub fn new() -> Self {
            Self(0)
        }
    }
    impl SimBackend for Orders {
        fn spawn_unit(&mut self, _owner: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            self.0 += 1;
            self.0
        }
        fn advance(&mut self) {}
        fn order_move(&mut self, _u: u32, _x: f32, _y: f32) -> bool {
            true
        }
        fn order_attack(&mut self, _u: u32, _t: u32) -> bool {
            true
        }
        fn order_attack_move(&mut self, _u: u32, _x: f32, _y: f32) -> bool {
            true
        }
        fn order_stop(&mut self, _u: u32) -> bool {
            true
        }
    }
}

fn setup() -> Interp<'static> {
    let prog = script();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().unwrap();
    it.set_sim_backend(Box::new(backend::Orders::new()));
    it.call("main").unwrap();
    it
}

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(crate::Value::Int(v)) => *v,
        g => panic!("{n} 应为整数：{g:?}"),
    }
}

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(crate::Value::Real(v)) => *v,
        g => panic!("{n} 应为实数：{g:?}"),
    }
}

/// 单源语义：Issue 受理**不再直接点火**（141 删——世界 apply 是唯一
/// 事件源，防脚本令双发）；记账立即生效
#[test]
fn issue_does_not_fire_directly_but_ledgers() {
    let mut it = setup();
    let (before_id, before_hits) = (int(&it, "got_id"), int(&it, "player_hits"));
    it.call("issue_point").unwrap();
    assert_eq!(int(&it, "got_id"), before_id, "native 不点火（单源）");
    assert_eq!(int(&it, "player_hits"), before_hits, "玩家级同拍零命中");
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 851986, "记账不受影响（受理即写）");
}

/// fire_world_order（桥泵回灌入口）：kind→三形码/id 映射 + 句柄回解 +
/// 玩家级 filter 门同拍求值——世界路径（网络玩家令/AI 令）的事件面
#[test]
fn fire_world_order_maps_kinds_and_fires() {
    let mut it = setup();
    let u_world = it.world_id_of(handle(&it, "u")).expect("u 已桥接");
    let v_world = it.world_id_of(handle(&it, "v")).expect("v 已桥接");
    // kind 0 = Move（POINT 851986，点上下文）
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 0,
        x: 256.0,
        y: 512.0,
        target: None,

        destructible: None,
        phase: 0,
    })
    .unwrap();
    assert_eq!(int(&it, "got_id"), 851986);
    assert_eq!(real(&it, "got_x"), 256.0);
    assert_eq!(real(&it, "got_y"), 512.0);
    assert!(matches!(it.global("got_target"), Some(crate::Value::Null)));
    assert_eq!(int(&it, "player_hits"), 1, "玩家级 POINT(39) 一发");
    assert_eq!(int(&it, "filter_seen"), 1, "filter 门先于 handler");
    // kind 2 = Attack（TARGET 851983，目标句柄回解）
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 2,
        x: 0.0,
        y: 0.0,
        target: Some(v_world),

        destructible: None,
        phase: 0,
    })
    .unwrap();
    assert_eq!(int(&it, "got_id"), 851968 + 0x0F, "attack = 851983");
    let (t, v) = match (it.global("got_target"), it.global("v")) {
        (Some(crate::Value::Handle(a)), Some(crate::Value::Handle(b))) => (a, b),
        g => panic!("目标应为 v 句柄：{g:?}"),
    };
    assert_eq!(t, v);
    // kind 3 = Stop（无目标形 851972）；kind 1 = AttackMove（POINT 851983
    // attack 姿态——假设档：引擎对 attack-move 发何 id 未证）
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 3,
        x: 0.0,
        y: 0.0,
        target: None,

        destructible: None,
        phase: 0,
    })
    .unwrap();
    assert_eq!(int(&it, "got_id"), 851972);
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 1,
        x: 8.0,
        y: 9.0,
        target: None,

        destructible: None,
        phase: 0,
    })
    .unwrap();
    assert_eq!(
        int(&it, "got_id"),
        851983,
        "AttackMove 按 attack 姿态（假设档）"
    );
    assert_eq!(real(&it, "got_x"), 8.0);
    // 未映射单位（dummy 世界 id）空转不报错
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: 9_999,
        kind: 0,
        x: 0.0,
        y: 0.0,
        target: None,

        destructible: None,
        phase: 0,
    })
    .unwrap();
    // 记账随回灌更新
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 851983);
}

/// 杀树事件的目标读面（348 客户端点树之后的脚本可见面）：kind 6 =
/// AttackTree → TARGET 形事件 + id 按 attack（假设档）+ 破坏物目标
/// 三读——`GetOrderTargetDestructable` 答句柄、`GetOrderTarget`（widget）
/// 答同一棵树、`GetOrderTargetUnit` 答 null（树不是单位）
#[test]
fn fire_world_order_attack_tree_exposes_destructible_target() {
    let mut it = setup();
    let u_world = it.world_id_of(handle(&it, "u")).expect("u 已桥接");
    // 注入一条破坏物（doo 种子面：世界 id 0 ↔ VM 句柄）
    let tree = it.inject_destructables(1)[0];
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 6,
        x: 0.0,
        y: 0.0,
        target: None,
        destructible: Some(0),
        phase: 0,
    })
    .unwrap();
    assert_eq!(int(&it, "got_id"), 851983, "杀树按 attack 姿态（假设档）");
    match it.global("got_dest") {
        Some(crate::Value::Handle(h)) => assert_eq!(*h, tree, "答注入的那棵树句柄"),
        g => panic!("GetOrderTargetDestructable 应为树句柄：{g:?}"),
    }
    match it.global("got_widget") {
        Some(crate::Value::Handle(h)) => assert_eq!(*h, tree, "widget 基型兜底到树"),
        g => panic!("GetOrderTarget 应为树句柄：{g:?}"),
    }
    assert!(
        matches!(it.global("got_target"), Some(crate::Value::Null)),
        "树不是单位：GetOrderTargetUnit 答 null"
    );
    // 无句柄的世界 id（合成局未注入的树）：诚实 null，不 panic
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 6,
        x: 0.0,
        y: 0.0,
        target: None,
        destructible: Some(99),
        phase: 0,
    })
    .unwrap();
    assert!(
        matches!(it.global("got_dest"), Some(crate::Value::Null)),
        "未注入的树答 null（诚实缺位优于伪柄）"
    );
    // 单位攻击事件不污染破坏物臂（两臂互斥）
    let v_world = it.world_id_of(handle(&it, "v")).expect("v 已桥接");
    it.fire_world_order(crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 2,
        x: 0.0,
        y: 0.0,
        target: Some(v_world),
        destructible: None,
        phase: 0,
    })
    .unwrap();
    assert!(
        matches!(it.global("got_dest"), Some(crate::Value::Null)),
        "单位攻击的破坏物臂为空"
    );
}

fn handle(it: &Interp<'_>, n: &str) -> crate::value::Handle {
    match it.global(n) {
        Some(crate::Value::Handle(h)) => *h,
        g => panic!("{n} 应为单位句柄：{g:?}"),
    }
}

/// OrderId/OrderId2String：基础六串真值（851968+w3g 动作码，与
/// 83/105 刀真语料表互证）+ 4CC 串往返 + 长串答 0（假设档）+ 未识空串
#[test]
fn order_id_roundtrip_matches_w3g_action_table() {
    let mut it = setup();
    it.call("oid_suite").unwrap();
    assert_eq!(int(&it, "oid_bad"), 0, "OrderId 全表应命中");
    assert_eq!(int(&it, "o2s_bad"), 0, "OrderId2String 反查全命中");
}

/// GetUnitCurrentOrder：初始 0、受理后记账；拒令（attack 打 null 目标 →
/// backend 不可受理）不点火也不改记账
#[test]
fn current_order_ledger_and_rejected_order_silent() {
    let mut it = setup();
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 0, "初始无令");
    it.call("issue_point").unwrap();
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 851986, "move 受理后记账");
    let (before_id, before_hits) = (int(&it, "got_id"), int(&it, "player_hits"));
    it.call("issue_rejected").unwrap();
    assert!(
        matches!(it.global("issue_ok"), Some(crate::Value::Bool(false))),
        "null 目标应拒：{:?}",
        it.global("issue_ok")
    );
    assert_eq!(int(&it, "got_id"), before_id, "拒令不点火（上下文不变）");
    assert_eq!(int(&it, "player_hits"), before_hits, "拒令不计玩家级命中");
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 851986, "拒令不改记账");
}

/// 三相门（ADR-0017 分刀 2）：QueuedIssue 只点火不翻 current_order
/// （队令尚未执行——修 289「current_order 指向未执行令」疣）；PopExec
/// 只翻不点火（弹栈执行开始才是真当前令——「弹栈不重发」维持）
#[test]
fn phase_gates_trigger_fire_and_state_sync() {
    let mut it = setup();
    let u_world = it.world_id_of(handle(&it, "u")).expect("u 已桥接");
    let ev = |phase: u8| crate::interp::sim::WorldOrderEvent {
        unit: u_world,
        kind: 0,
        x: 256.0,
        y: 512.0,
        target: None,
        destructible: None,
        phase,
    };
    // 基准：无事件时触发零发、current_order 零
    assert_eq!(int(&it, "player_hits"), 0);
    // QueuedIssue：触发发了（受理通知），current_order 不翻
    it.fire_world_order(ev(1)).unwrap();
    assert_eq!(int(&it, "player_hits"), 1, "受理通知照发");
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 0, "队令不翻当前令记账");
    // PopExec：current_order 翻到执行令，触发不发
    it.fire_world_order(ev(2)).unwrap();
    assert_eq!(int(&it, "player_hits"), 1, "弹栈不重发（触发零增量）");
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 851986, "执行令入记账（move=851986）");
    // Issue：点火 + 翻账（既有行为面）
    it.fire_world_order(ev(0)).unwrap();
    assert_eq!(int(&it, "player_hits"), 2);
    it.call("probe_cur_order").unwrap();
    assert_eq!(int(&it, "probe_oid"), 851986);
}
