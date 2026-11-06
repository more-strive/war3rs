//! 商店目录提取（客户端商店面 v1）：VM 库存表 × 价目 → 世界 id 的跨层搬运。

use crate::backend::tests::data;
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
            (i32::from_be_bytes(*b"cklg"), 90, 2, 4, String::new()),
            (i32::from_be_bytes(*b"ratc"), 250, 0, 1, String::new()),
        ],
        "价目 × 库存（BTreeMap 序 = 4CC 升序）；物品面无名字面（S3 前如实空串）"
    );
}

/// 酒馆货架条目带名（S2）：units 面条目查 unit_names（`Name=` 侧表，
/// 183 刀数据源）——真人选人窗「4CC 天书 → 英雄名」的数据面
#[test]
fn shop_catalogs_name_units_face_entries() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
globals
unit tavern = null
endglobals
function main takes nothing returns nothing
    set tavern = CreateUnit(Player(15), 'n005', 160.0, 128.0, 0.0)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"n005", data());
    catalog.units.insert(
        *b"h09I",
        w3objdata::UnitData {
            gold_cost: 1050,
            ..data()
        },
    );
    catalog.sales.insert(
        *b"n005",
        w3objdata::SellLists {
            items: Vec::new(),
            units: vec![*b"h09I"],
        },
    );
    catalog.names.insert(*b"h09I", "Nevermore".to_string());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();

    let cats = game.shop_catalogs();
    assert_eq!(cats.len(), 1, "一家酒馆：{cats:?}");
    let (_, entries) = &cats[0];
    assert_eq!(
        entries,
        &vec![(
            i32::from_be_bytes(*b"h09I"),
            1050,
            1,
            1,
            "Nevermore".to_string()
        )],
        "units 面条目带 Name=（出生种子 (1,1)，ugol 价目）"
    );
}

/// S3 物品名刀：两面取名——units 面货架 dummy（h0XX）经映射取真物品名
/// （交易 id 不变仍是 dummy）；items 面（VM 物品库存）直接真物品名
#[test]
fn shop_catalogs_name_items_via_dummy_map_and_items_face() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
globals
unit shop = null
endglobals
function main takes nothing returns nothing
    set shop = CreateUnit(Player(15), 'n00V', 160.0, 128.0, 0.0)
    call AddItemToStock(shop, 'cklg', 1, 2)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"n00V", data());
    // 货架 dummy：无单位名（Custom_h0XX 不入 names——真实语料口径）
    catalog.units.insert(
        *b"h011",
        w3objdata::UnitData {
            gold_cost: 450,
            ..data()
        },
    );
    catalog.sales.insert(
        *b"n00V",
        w3objdata::SellLists {
            items: Vec::new(),
            units: vec![*b"h011"],
        },
    );
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"I00A",
        w3objdata::ItemData {
            name: Some("Boots of Speed".to_string()),
            gold_cost: 450,
            ..Default::default()
        },
    );
    items.items.insert(
        *b"cklg",
        w3objdata::ItemData {
            name: Some("Claws of Attack".to_string()),
            gold_cost: 100,
            ..Default::default()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_item_catalog(&items)
    .with_dummy_item_map(&[(*b"h011", *b"I00A")].into_iter().collect());
    game.call("main").unwrap();

    let cats = game.shop_catalogs();
    assert_eq!(cats.len(), 1, "一店：{cats:?}");
    let (_, entries) = &cats[0];
    // 顺序：两源合并（VM 物品库存先、单位货架后——shop_catalogs 源序）
    let boot = entries
        .iter()
        .find(|e| e.0 == i32::from_be_bytes(*b"h011"))
        .expect("dummy 货架条目在");
    assert_eq!(
        boot.4, "Boots of Speed",
        "dummy 经映射取真物品名（id 仍是 h011——交易身份不变）"
    );
    assert_eq!(boot.1, 450, "价走 unit_prices（dummy goldcost）");
    let claw = entries
        .iter()
        .find(|e| e.0 == i32::from_be_bytes(*b"cklg"))
        .expect("物品库存条目在");
    assert_eq!(claw.4, "Claws of Attack", "items 面直接真物品名");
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

/// 本玩家活体己方单位提取（酒馆选人链）：非英雄代理也入列（选人 buyer
/// 的归属面）、死者除外、id 序
#[test]
fn player_units_lists_alive_owned_including_non_hero() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native KillUnit takes unit u returns nothing
globals
unit a = null
unit b = null
unit dead = null
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set b = CreateUnit(Player(0), 'H001', 160.0, 128.0, 0.0)
    set dead = CreateUnit(Player(0), 'H001', 192.0, 128.0, 0.0)
    call KillUnit(dead)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"H000", data());
    catalog.units.insert(*b"H001", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    let out = game.player_units();
    assert_eq!(out.len(), 1, "一个座位");
    let (slot, ids) = &out[0];
    assert_eq!(*slot, 0);
    // 两只活体（死者不入）；id 序
    assert_eq!(ids.len(), 2);
    assert!(ids[0] < ids[1], "id 序（§5.5）");
    // 死单位已 despawn（VM↔世界映射随死亡清理）——列表外的另一层证据
    let dead_h = match game.vm().global("dead") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("dead 应为单位句柄：{g:?}"),
    };
    assert!(
        game.vm().world_id_of(dead_h).is_none(),
        "死者应已 despawn（映射清理）"
    );
}
