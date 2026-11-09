//! 物品槽令族全链（真人操作链 S6 物品拖拽·服务侧半边验收件）：
//! 玩家 `SwapItemSlots`/`DropItem` 令 → 权限闸（单位世界映射——槽位是
//! VM 背包权威内部位，客户端不可伪造）→ 世界旁路入队 → 桥泵消费 →
//! `engine_swap_item_slots`（记账交换，同单位槽位变化零码表重算）/
//! `engine_drop_item`（droppable 闸 → detach 同径离包+技能码/三围整表
//! 重算，落地坐标=单位 VM 记账位）。客户端拖拽交互归 app 面空闲刀
//! （伤害数字窗在途），本件收口命令/数据半边。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{ApplyError, Arena, Order, World};

const GOLD: i32 = i32::from_be_bytes(*b"gold");
const WOOD: i32 = i32::from_be_bytes(*b"wood");
const GEM: i32 = i32::from_be_bytes(*b"gemt");

/// 组装拖拽局：u（玩家 0 英雄，出生 128,128）+ 三件入包（槽 0=gold、
/// 槽 1=wood、槽 2=gemt 且建档即锁 SetItemDroppable false）
fn slot_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateItem takes integer itemId, real x, real y returns item
native UnitAddItem takes unit u, item it returns boolean
native SetItemDroppable takes item it, boolean d returns nothing
globals
unit u
item lock
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    call UnitAddItem(u, CreateItem('gold', 0.0, 0.0))
    call UnitAddItem(u, CreateItem('wood', 0.0, 0.0))
    set lock = CreateItem('gemt', 0.0, 0.0)
    call SetItemDroppable(lock, false)
    call UnitAddItem(u, lock)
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

fn world_id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    g.vm().world_id_of(handle_of(g, name)).unwrap()
}

fn inv(g: &ScriptedGame<'_>) -> Vec<(u8, i32, u8)> {
    g.vm().inventory_of(handle_of(g, "u"))
}

/// 交换全链：权限过 → 旁路 → 泵消费 → 槽位记账对调；地面表不动
/// （同单位槽位变化无离包）；双空引擎拒如实丢（背包不扰动）
#[test]
fn swap_order_pumps_into_engine_and_swaps_slots() {
    let game = slot_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    assert_eq!(
        inv(game),
        vec![(0, GOLD, 0), (1, WOOD, 0), (2, GEM, 0)],
        "前置：建档序三件各就各位"
    );
    // 换位：槽 0 ↔ 槽 1
    let order = Order::SwapItemSlots {
        unit: u,
        a: 0,
        b: 1,
    };
    assert_eq!(
        game.authorize_player_order(order),
        Ok(order),
        "单位在册权限过"
    );
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert_eq!(
        inv(game),
        vec![(1, GOLD, 0), (0, WOOD, 0), (2, GEM, 0)],
        "两槽记账对调"
    );
    assert!(game.vm().ground_items().is_empty(), "交换不落地");
    // 移空：槽 2（gem）移到槽 5
    let order = Order::SwapItemSlots {
        unit: u,
        a: 2,
        b: 5,
    };
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert_eq!(
        inv(game),
        vec![(1, GOLD, 0), (0, WOOD, 0), (5, GEM, 0)],
        "有物槽 → 空槽 = 移动"
    );
    // 双空：权限过（单位在册）但引擎拒——如实丢，背包不扰动
    let order = Order::SwapItemSlots {
        unit: u,
        a: 3,
        b: 4,
    };
    assert_eq!(game.authorize_player_order(order), Ok(order));
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert_eq!(
        inv(game),
        vec![(1, GOLD, 0), (0, WOOD, 0), (5, GEM, 0)],
        "双空拒后背包不变"
    );
}

/// 丢弃全链：droppable 物落地到单位位（地面表可见=拾取令族同一 id
/// 空间）+ 背包清；锁定物（SetItemDroppable false）引擎拒仍留包；
/// 空槽拒同码；无映射单位权限面同码拒
#[test]
fn drop_order_pumps_into_engine_and_lands_at_unit() {
    let game = slot_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    // 丢弃槽 0（gold，droppable 默认 true）
    let order = Order::DropItem { unit: u, slot: 0 };
    assert_eq!(
        game.authorize_player_order(order),
        Ok(order),
        "单位在册权限过"
    );
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert_eq!(inv(game), vec![(1, WOOD, 0), (2, GEM, 0)], "槽 0 已离包");
    let ground = game.vm().ground_items();
    assert_eq!(ground.len(), 1, "恰一件落地");
    assert_eq!(ground[0].1, GOLD, "落地的是 gold");
    assert_eq!(
        (ground[0].2, ground[0].3),
        (128.0, 128.0),
        "落到单位位（VM 记账）"
    );
    // 锁定物（槽 2 gem，SetItemDroppable false）：引擎拒如实丢——
    // 仍在包、地面表不增
    let order = Order::DropItem { unit: u, slot: 2 };
    assert_eq!(
        game.authorize_player_order(order),
        Ok(order),
        "权限不查 droppable"
    );
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert_eq!(inv(game), vec![(1, WOOD, 0), (2, GEM, 0)], "锁定物仍留包");
    assert_eq!(game.vm().ground_items().len(), 1, "锁定拒后地面表不增");
    // 再丢已空的槽 0：引擎拒同码
    let order = Order::DropItem { unit: u, slot: 0 };
    game.world().apply(order).unwrap();
    game.step().unwrap();
    assert_eq!(game.vm().ground_items().len(), 1, "空槽拒后地面表不增");
    // 权限面：单位不在世界映射同码拒（UseItemRejected 复用——物品槽
    // 操作拒绝类，类内不细分纪律）
    assert_eq!(
        game.authorize_player_order(Order::DropItem {
            unit: 9999,
            slot: 1
        }),
        Err(ApplyError::UseItemRejected),
        "无映射单位同码拒"
    );
}
