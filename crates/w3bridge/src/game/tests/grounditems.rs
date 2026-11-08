//! 地面物品全链（真人操作链 G4 验收件）：脚本 `CreateItem` 落地 → VM
//! `ground_items` 提取（下行数据源）→ 玩家 `PickupItem` 令 → 权限闸（不
//! 在地面同码拒）→ 世界旁路入队 → 桥泵消费 → `engine_pickup_item`（在
//! 地面闸→射程闸→入包 attach_to_unit——UnitAddItem 同径）→ 地面表清。
//! 物品句柄号/位置记账沿 item 域（建档序句柄 = 下行 id 空间）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{ApplyError, Arena, Order, World};

/// 组装拾取局：u（玩家 0 英雄，出生 128,128）+ 脚本近处落地一件（句柄
/// 号读回全局）。物品 4CC 无需目录（拾取不查物品册——ground_items/入包
/// 全走记账面）
fn ground_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateItem takes integer itemId, real x, real y returns item
native SetItemPosition takes item whichItem, real x, real y returns nothing
native GetHandleId takes agent h returns integer
globals
unit u
item it
integer iid = 0
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set it = CreateItem('rde1', 148.0, 128.0)
    set iid = GetHandleId(it)
endfunction
function far takes nothing returns nothing
    call SetItemPosition(it, 1500.0, 128.0)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            moves_ground: true,
            ..data()
        },
    );
    let game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    Box::leak(Box::new(game))
}

fn handle_of(g: &ScriptedGame<'_>, name: &str) -> w3jassvm::Handle {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Handle(h) => *h,
        _ => panic!("{name} 应为单位句柄"),
    }
}

fn int_of(g: &ScriptedGame<'_>, name: &str) -> i32 {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Int(v) => *v,
        _ => panic!("{name} 应为整数"),
    }
}

fn world_id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    g.vm().world_id_of(handle_of(g, name)).unwrap()
}

/// 全链：脚本落地 → 地面表恰一件 → 拾取令（权限过 → 旁路 → 泵消费）
/// → 入包（背包记账换手）→ 地面表清；重复拾取（已入包）同码拒
#[test]
fn pickup_order_pumps_into_engine_and_clears_ground() {
    let game = ground_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    let iid = int_of(game, "iid") as u32;
    assert!(iid > 0, "句柄号正数（建档序）");
    // 脚本落地 → 地面表恰一件（下行数据源真值）
    assert_eq!(game.vm().ground_items().len(), 1, "落地后地面表一件");
    let order = Order::PickupItem { unit: u, item: iid };
    assert_eq!(
        game.authorize_player_order(order),
        Ok(order),
        "在地面权限过"
    );

    // 全链：世界旁路入队 → 桥泵消费（射程内 20 单位 ≤ 100 → 入包）
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert!(
        game.vm()
            .inventory_of(handle_of(game, "u"))
            .iter()
            .any(|(s, code, _)| *s == 0 && *code == i32::from_be_bytes(*b"rde1")),
        "拾取入包（槽 0 = rde1）"
    );
    assert!(game.vm().ground_items().is_empty(), "拾取后地面表清");
    // 已入包再拾：权限同码拒（不在地面）
    assert_eq!(
        game.authorize_player_order(order),
        Err(ApplyError::UseItemRejected),
        "已入包同码拒"
    );
}

/// 超距拒（射程 100 假设档）：物品在 1000 外，权限过（在地面）但引擎
/// 消费拍如实拒——物品留地面、不入包
#[test]
fn out_of_range_pickup_is_declined_in_engine() {
    let game = ground_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    // 挪远（> 100 单位——射程闸假设档 100）
    game.call("far").unwrap();
    let iid = int_of(game, "iid") as u32;
    let order = Order::PickupItem { unit: u, item: iid };
    assert_eq!(game.authorize_player_order(order), Ok(order));
    game.world().apply(order).unwrap();
    game.step().unwrap();
    // 引擎拒：地面表仍在、背包空（走触拾取 UX 归交互腿刀记余量）
    assert_eq!(game.vm().ground_items().len(), 1, "超距拒——物品留地面");
    assert!(
        game.vm().inventory_of(handle_of(game, "u")).is_empty(),
        "超距拒——不入包"
    );
}
