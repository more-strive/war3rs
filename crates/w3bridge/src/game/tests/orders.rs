//! 命令面：Issue* 四变体经 sim 域分派的布尔语义与句柄路由。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

/// 命令族 2.3（脚本 → native）：Issue* 四变体经 sim 域分派的布尔语义——
/// 句柄映射、指令串路由（attack/smart/move/stop）、未识指令与 null 目标
/// 如实 false
#[test]
fn issue_natives_dispatch_through_sim_domain() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native IssueTargetOrder takes unit u, string order, widget target returns boolean
native IssuePointOrder takes unit u, string order, real x, real y returns boolean
native IssuePointOrderLoc takes unit u, string order, location l returns boolean
native IssueImmediateOrder takes unit u, string order returns boolean
native Location takes real x, real y returns location
globals
    unit a = null
    unit b = null
    boolean r_attack = true
    boolean r_point = true
    boolean r_loc = true
    boolean r_stop = true
    boolean r_patrol = true
    boolean r_null = true
    boolean r_smart = true
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
    set b = CreateUnit(Player(5), 'hfoo', 160.0, 128.0, 0.0)
    set r_attack = IssueTargetOrder(a, "attack", b)
    set r_smart = IssueTargetOrder(a, "smart", b)
    set r_point = IssuePointOrder(a, "attack", 400.0, 128.0)
    set r_loc = IssuePointOrderLoc(a, "move", Location(300.0, 128.0))
    set r_stop = IssueImmediateOrder(a, "stop")
    set r_patrol = IssuePointOrder(a, "patrol", 400.0, 128.0)
    set r_null = IssueTargetOrder(a, "attack", null)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"hfoo", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    for (name, expected) in [
        ("r_attack", true),
        ("r_smart", true),
        ("r_point", true),
        ("r_loc", true),
        ("r_stop", true),
        ("r_patrol", false),
        ("r_null", false),
    ] {
        assert_eq!(
            game.vm().global(name),
            Some(&w3jassvm::Value::Bool(expected)),
            "{name}"
        );
    }
    // 末指令为 stop → 世界侧全清（r_null 在 stop 后且失败，不改状态）
    assert_eq!(game.vm().sim_bridged_units(), 2);
}
