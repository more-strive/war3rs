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
    if OrderId("hold") != 851993 then set oid_bad = oid_bad + 1 endif
    if OrderId("slow") != 'slow' then set oid_bad = oid_bad + 1 endif
    if OrderId("thunderbolt") != 0 then set oid_bad = oid_bad + 1 endif
    if OrderId2String(851971) != "smart" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851972) != "stop" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851983) != "attack" then set o2s_bad = o2s_bad + 1 endif
    if OrderId2String(851986) != "move" then set o2s_bad = o2s_bad + 1 endif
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

/// 点形：id=move(851986)、X/Y=受令点、目标 null、玩家级 filter 门同拍求值
#[test]
fn point_order_fires_with_point_context() {
    let mut it = setup();
    it.call("issue_point").unwrap();
    assert_eq!(int(&it, "got_id"), 851968 + 0x12, "move = 851986");
    assert_eq!(real(&it, "got_x"), 256.0);
    assert_eq!(real(&it, "got_y"), 512.0);
    assert!(
        matches!(it.global("got_target"), Some(crate::Value::Null)),
        "点形无目标"
    );
    assert_eq!(int(&it, "player_hits"), 1, "玩家级 POINT(39) 同拍一发");
    assert_eq!(int(&it, "filter_seen"), 1, "filter 门先于 handler 求值");
    // 当事单位上下文：handler 里 GetTriggerUnit = 受令者 u
    let (got, u) = match (it.global("got_trigger_unit"), it.global("u")) {
        (Some(crate::Value::Handle(a)), Some(crate::Value::Handle(b))) => (a, b),
        g => panic!("句柄读回应为 u：{g:?}"),
    };
    assert_eq!(got, u);
}

/// 目标形：id=attack(851983)、目标句柄回读、点 (0,0)（假设档）
#[test]
fn target_order_fires_with_target_context() {
    let mut it = setup();
    it.call("issue_target_attack").unwrap();
    assert_eq!(int(&it, "got_id"), 851968 + 0x0F, "attack = 851983");
    let (t, v) = match (it.global("got_target"), it.global("v")) {
        (Some(crate::Value::Handle(a)), Some(crate::Value::Handle(b))) => (a, b),
        g => panic!("目标应为 v 句柄：{g:?}"),
    };
    assert_eq!(t, v);
    assert_eq!(real(&it, "got_x"), 0.0, "目标形点坐标答 0（假设档）");
}

/// 无目标形（stop=851972）与 smart 的右键口径（851971——真图
/// war3map.j:19087 的比较值）
#[test]
fn immediate_and_smart_ids_match_corpus() {
    let mut it = setup();
    it.call("issue_stop").unwrap();
    assert_eq!(int(&it, "got_id"), 851968 + 0x04, "stop = 851972");
    it.call("issue_smart_on_self").unwrap();
    assert_eq!(int(&it, "got_id"), 851968 + 0x03, "smart = 851971");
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
