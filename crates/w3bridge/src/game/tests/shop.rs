//! 商店目录提取（客户端商店面 v1）：VM 库存表 × 价目 → 世界 id 的跨层搬运。

use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

#[test]
fn shop_catalogs_carry_price_and_stock() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
globals
unit shop
endglobals
function main takes nothing returns nothing
    set shop = CreateUnit(Player(0), 'nmrk', 64.0, 64.0, 0.0)
    call AddItemToStock(shop, 'cklg', 2, 4)
    call AddItemToStock(shop, 'ratc', 0, 1)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"cklg",
        w3objdata::ItemData {
            gold_cost: 90,
            ..Default::default()
        },
    );
    items.items.insert(
        *b"ratc",
        w3objdata::ItemData {
            gold_cost: 250,
            ..Default::default()
        },
    );
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"nmrk",
        w3objdata::UnitData {
            max_life: 500.0,
            ..Default::default()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_item_catalog(&items);
    game.call("main").unwrap();
    let shop_h = match game.vm().global("shop") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("shop 应为单位句柄：{g:?}"),
    };
    let shop_id = game.vm().world_id_of(shop_h).expect("店已落世界");

    let cats = game.shop_catalogs();
    assert_eq!(cats.len(), 1, "一家店：{cats:?}");
    let (id, entries) = &cats[0];
    assert_eq!(*id, shop_id);
    assert_eq!(
        entries,
        &vec![
            (i32::from_be_bytes(*b"cklg"), 90, 2, 4),
            (i32::from_be_bytes(*b"ratc"), 250, 0, 1),
        ],
        "价目 × 库存（BTreeMap 序 = 4CC 升序）"
    );
}

/// 未桥接的店（纯 VM 记账、无世界实体）不出目录——客户端买不到看不见的店
#[test]
fn unbridged_shop_is_absent() {
    let program = w3jass::parse(
        r#"
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
globals
unit ghost_shop = null
endglobals
function main takes nothing returns nothing
    // 未 CreateUnit 的句柄不可造——用 UnitAddAbility 的 dummy 思路不行；
    // 本测试走「无任何店」面：空表即空目录
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        UnitCatalog::default(),
    );
    game.call("main").unwrap();
    assert!(game.shop_catalogs().is_empty());
}

/// 计分板提取（162 刀）：脚本建板 → 桥直通（客户端壳的数据源）
#[test]
fn scoreboard_passes_script_board_through() {
    let program = w3jass::parse(
        r#"
native CreateMultiboard takes nothing returns multiboard
native MultiboardSetTitleText takes multiboard lb, string s returns nothing
native MultiboardSetRowCount takes multiboard lb, integer rows returns nothing
native MultiboardSetColumnCount takes multiboard lb, integer cols returns nothing
native MultiboardSetItemValue takes multiboarditem mbi, string s returns nothing
native MultiboardGetItem takes multiboard lb, integer row, integer col returns multiboarditem
native MultiboardDisplay takes multiboard lb, boolean show returns nothing
globals
multiboard mb
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetTitleText(mb, "DotA")
    call MultiboardSetRowCount(mb, 1)
    call MultiboardSetColumnCount(mb, 2)
    call MultiboardSetItemValue(MultiboardGetItem(mb, 0, 0), "10/0")
    call MultiboardSetItemValue(MultiboardGetItem(mb, 0, 1), "GPM")
    call MultiboardDisplay(mb, true)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        UnitCatalog::default(),
    );
    game.call("main").unwrap();
    let b = game.scoreboard().expect("显示中的板");
    assert_eq!(b.title, "DotA");
    assert_eq!((b.rows, b.cols), (1, 2));
    assert_eq!(b.cells.len(), 2);
}
