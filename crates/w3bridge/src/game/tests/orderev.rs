//! 发令事件世界侧 e2e（141）：世界 apply 是唯一事件源——脚本 Issue 与
//! 宿主直令（网络玩家令同径）在同一拍回灌合流，各恰好一发（单源去重的
//! 验收锚：139 期的 native 直接点火已删）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, Order, World};

fn orderev_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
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
native GetIssuedOrderId takes nothing returns integer
native GetOrderPointX takes nothing returns real
native GetOrderPointY takes nothing returns real
native GetOrderTargetUnit takes nothing returns unit
native GetUnitCurrentOrder takes unit u returns integer
globals
unit u
unit v
integer got_id = -1
real got_x = -1.0
real got_y = -1.0
integer player_hits = 0
integer cur = -1
endglobals
function on_order takes nothing returns nothing
    set got_id = GetIssuedOrderId()
    set got_x = GetOrderPointX()
    set got_y = GetOrderPointY()
    set player_hits = player_hits + 1
endfunction
function filter_gate takes nothing returns boolean
    return true
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local trigger p = CreateTrigger()
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(5), 'H000', 300.0, 128.0, 0.0)
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(76))
    call TriggerAddAction(t, function on_order)
    call TriggerRegisterPlayerUnitEvent(p, Player(0), ConvertPlayerUnitEvent(39), Condition(function filter_gate))
    call TriggerRegisterPlayerUnitEvent(p, Player(0), ConvertPlayerUnitEvent(40), Condition(function filter_gate))
    call TriggerAddAction(p, function on_order)
endfunction
function issue_move takes nothing returns nothing
    call IssuePointOrder(u, "move", 256.0, 512.0)
endfunction
function probe_cur takes nothing returns nothing
    set cur = GetUnitCurrentOrder(u)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"H000", data());
    let game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    Box::leak(Box::new(game))
}

fn int(game: &ScriptedGame<'_>, n: &str) -> i32 {
    match game.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g => panic!("{n} 应为整数：{g:?}"),
    }
}

fn real(game: &ScriptedGame<'_>, n: &str) -> f32 {
    match game.vm().global(n) {
        Some(w3jassvm::Value::Real(v)) => *v,
        g => panic!("{n} 应为实数：{g:?}"),
    }
}

/// 世界 x 定位实体 id（e2e 同款）
fn id_at(game: &ScriptedGame<'_>, x: f32) -> w3sim::EntityId {
    game.world()
        .entities
        .iter()
        .find(|e| (e.x - x).abs() < 1.0)
        .map(|e| e.id)
        .expect("按出生 x 定位")
}

/// 脚本路径：Issue → world.apply 入队 → 桥泵回灌 → 单位级 + 玩家级各一发，
/// 且**只有一发**（单源去重验收——139 期 native 直接点火若未删会双发）
#[test]
fn script_issue_fires_once_through_world_source() {
    let game = orderev_game();
    game.call("main").unwrap();
    game.call("issue_move").unwrap();
    assert_eq!(int(game, "player_hits"), 0, "Issue 当刻不点火（单源）");
    game.step().unwrap(); // 世界入队 + 桥回灌同拍
    assert_eq!(int(game, "got_id"), 851986, "move = 851986");
    assert_eq!(real(game, "got_x"), 256.0);
    assert_eq!(real(game, "got_y"), 512.0);
    // 单位级(76) 一发 + 玩家级(39) 一发 = 恰好 2（双通道各一次；无双发）
    assert_eq!(int(game, "player_hits"), 2, "unit+player 双通道各一发");
    game.step().unwrap();
    assert_eq!(
        int(game, "player_hits"),
        2,
        "次拍无残留事件（drain 取走即清）"
    );
    game.call("probe_cur").unwrap();
    assert_eq!(int(game, "cur"), 851986, "记账随令更新");
}

/// 宿主直令路径（网络玩家令同径）：world.apply → 同拍回灌，TARGET 形
/// 目标句柄回解；脚本侧零参与
#[test]
fn host_world_order_fires_target_shape() {
    let game = orderev_game();
    game.call("main").unwrap();
    let (uid, vid) = (id_at(game, 128.0), id_at(game, 300.0));
    game.world()
        .apply(Order::Attack {
            unit: uid,
            target: vid,
        })
        .unwrap();
    game.step().unwrap();
    assert_eq!(int(game, "got_id"), 851983, "attack = 851983");
    assert_eq!(
        int(game, "player_hits"),
        1,
        "只注册了玩家级 TARGET(40)——一发"
    );
    game.call("probe_cur").unwrap();
    assert_eq!(int(game, "cur"), 851983);
}
