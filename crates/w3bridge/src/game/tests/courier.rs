//! 信使链（G6 第一刀验收件，GAMEPLAY §四 G6 落刀面①②）：玩家
//! `BuyItem` 买货架信使 'h014' → 单位货架分流 → `engine_buy_unit`
//! 建于商店位（175/180 链——1b09f14 探针勘定的购买半边）→ 脚本信使
//! 面 natives：UnitAddType/UnitRemoveType 翻 UNIT_TYPE_PEON（真图
//! -courier 命令 Courier_Add/Remove 的引擎落点——G6 缺口①补齐）+
//! 投递转移链（UnitRemoveItem 卸下 → UnitAddItem 换主——真图投递
//! 脚本同径，VM item 域 natives）。夹具沿 sellunit.rs（AddUnitToStock
//! 上架 + 金查扣真值），269 handler 只捕获句柄不删（信使留场服役
/// ——与 DotA 选人「即买即删」惯用法相反）。
use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, Order, World};

/// 组装信使局：hero（玩家 0，128,128）+ shop（玩家 1，160,128）+
/// 货架 h014 一件（金 200）+ 269 handler 捕获售出句柄（信使留场）
fn courier_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
native GetPlayerState takes player p, playerstate s returns integer
native AddUnitToStock takes unit whichUnit, integer unitId, integer currentStock, integer stockMax returns nothing
native CreateTrigger takes nothing returns trigger
native ConvertPlayerUnitEvent takes integer i returns playerevent
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerevent e, boolexpr f returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native GetSoldUnit takes nothing returns unit
native UnitAddItemById takes unit whichUnit, integer itemId returns item
native UnitAddType takes unit whichUnit, unittype whichUnitType returns boolean
native UnitRemoveType takes unit whichUnit, unittype whichUnitType returns boolean
native IsUnitType takes unit whichUnit, unittype whichUnitType returns boolean
native ConvertUnitType takes integer i returns unittype
native UnitRemoveItem takes unit whichUnit, item whichItem returns nothing
native UnitAddItem takes unit whichUnit, item whichItem returns boolean
native UnitItemInSlot takes unit whichUnit, integer itemSlot returns item
globals
unit hero = null
unit shop = null
unit courier = null
integer gold_after = -1
boolean add_ok = false
boolean peon_after_add = false
boolean remove_ok = false
boolean peon_after_remove = false
boolean readd_ok = false
boolean peon_again = false
item carried = null
boolean readd_ok2 = false
item transferred = null
item courier_slot0_after = null
trigger t = null
endglobals
function on_sell takes nothing returns nothing
    set courier = GetSoldUnit()
endfunction
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 400)
    call AddUnitToStock(shop, 'h014', 1, 1)
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(1), ConvertPlayerUnitEvent(269), null)
    call TriggerAddAction(t, function on_sell)
endfunction
function peon_flip takes nothing returns nothing
    local unittype T_PEON = ConvertUnitType(16)
    set add_ok = UnitAddType(courier, T_PEON)
    set peon_after_add = IsUnitType(courier, T_PEON)
    set remove_ok = UnitRemoveType(courier, T_PEON)
    set peon_after_remove = IsUnitType(courier, T_PEON)
    set readd_ok = UnitAddType(courier, T_PEON)
    set peon_again = IsUnitType(courier, T_PEON)
endfunction
function carry takes nothing returns nothing
    set carried = UnitAddItemById(courier, 'rde1')
endfunction
function read_gold takes nothing returns nothing
    set gold_after = GetPlayerState(Player(0), ConvertPlayerState(1))
endfunction
function deliver takes nothing returns nothing
    call UnitRemoveItem(courier, carried)
    set readd_ok2 = UnitAddItem(hero, carried)
    set transferred = UnitItemInSlot(hero, 0)
    set courier_slot0_after = UnitItemInSlot(courier, 0)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new([program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"H000", data());
    catalog.units.insert(*b"H001", data());
    catalog.units.insert(
        *b"h014",
        w3objdata::UnitData {
            gold_cost: 200,
            ..data()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    Box::leak(Box::new(game))
}

fn handle_of(g: &ScriptedGame<'_>, name: &str) -> w3jassvm::Handle {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Handle(h) => *h,
        _ => panic!("{name} 应为单位句柄"),
    }
}

fn opt_handle(g: &ScriptedGame<'_>, name: &str) -> Option<w3jassvm::Handle> {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Handle(h) => Some(*h),
        w3jassvm::Value::Null => None,
        g2 => panic!("{name} 应为单位句柄或 null：{g2:?}"),
    }
}

fn world_id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    g.vm().world_id_of(handle_of(g, name)).unwrap()
}

/// 购买→信使建→PEON 翻面：BuyItem 命中 units 货架 → engine_buy_unit
/// 建于商店位（归买主、金 400→200）→ 269 捕获句柄 →
/// UnitAddType/UnitRemoveType 翻 PEON 位（IsUnitType 联动 + 重复翻面
/// 如实 false）
#[test]
fn courier_purchase_creates_unit_and_peon_flip_roundtrips() {
    let game = courier_game();
    let hero_w = world_id(game, "hero");
    let shop_w = world_id(game, "shop");
    let h014 = i32::from_be_bytes(*b"h014");
    {
        let mut w = game.world();
        w.apply(Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: h014,
        })
        .unwrap();
    }
    game.step().unwrap();
    // 269 捕获到句柄 + 世界里有 h014 信使（归买主、建于商店位）
    let courier_h = opt_handle(game, "courier").expect("269 应带出信使句柄");
    assert!(game.vm().world_id_of(courier_h).is_some(), "信使已桥接");
    {
        let w = game.world();
        let c = w
            .entities
            .iter()
            .find(|e| e.unit_definition.is_some_and(|d| d.type_id == h014))
            .expect("购买后世界里应有 h014 信使");
        assert_eq!(c.owner, Some(0), "信使归买主");
        let shop_e = w.entities.iter().find(|e| e.id == shop_w).unwrap();
        assert!(
            (c.x - shop_e.x).abs() < 1.0 && (c.y - shop_e.y).abs() < 1.0,
            "建于商店位"
        );
    }
    // 金查扣：400−200=200（GetPlayerState 读回——sellunit 同径）
    game.call("read_gold").unwrap();
    assert_eq!(
        match game.vm().global("gold_after").unwrap() {
            w3jassvm::Value::Int(v) => *v,
            g2 => panic!("gold_after 应为整数：{g2:?}"),
        },
        200
    );

    // PEON 翻面：真图 -courier 命令引擎落点（Courier_Add/Remove）
    game.call("peon_flip").unwrap();
    let b = |n: &str| match game.vm().global(n).unwrap() {
        w3jassvm::Value::Bool(v) => *v,
        g2 => panic!("{n} 应为布尔：{g2:?}"),
    };
    assert!(b("add_ok"), "首加翻面成功");
    assert!(b("peon_after_add"), "IsUnitType 联动位读");
    assert!(b("remove_ok"), "首删翻面成功");
    assert!(!b("peon_after_remove"), "删后谓词回 false");
    assert!(b("readd_ok"), "再加翻面成功");
    assert!(b("peon_again"), "再翻联动");
}

/// 投递转移全链（真图投递脚本同径）：信使携物（UnitAddItemById）→
/// UnitRemoveItem 卸下 → UnitAddItem 换主 → hero 槽 0 到货、信使空槽
#[test]
fn courier_delivery_transfer_moves_item_between_inventories() {
    let game = courier_game();
    game.call("main").unwrap();
    // 购买建信使（上一测已锁建单位细节；本测只取其句柄走投递面）
    let hero_w = world_id(game, "hero");
    let shop_w = world_id(game, "shop");
    let h014 = i32::from_be_bytes(*b"h014");
    {
        let mut w = game.world();
        w.apply(Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: h014,
        })
        .unwrap();
    }
    game.step().unwrap();
    opt_handle(game, "courier").expect("269 带出信使句柄");

    // 携物：信使背包进一件（UnitAddItemById 脚本路径）
    game.call("carry").unwrap();
    assert!(opt_handle(game, "carried").is_some(), "携物句柄非 null");
    // 投递：卸下 + 换主（真图投递脚本同径 natives）
    game.call("deliver").unwrap();
    assert!(
        opt_handle(game, "transferred").is_some(),
        "hero 槽 0 应到货"
    );
    assert!(
        opt_handle(game, "courier_slot0_after").is_none(),
        "信使槽 0 已空——转移完成"
    );
}
