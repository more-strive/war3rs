//! 卖单位链（175 刀选人引擎半边）：BuyItem 命中 units 库存走
//! engine_buy_unit——金查扣（ugol 侧表）+ 库存扣减 + CreateUnit(买主@
//! 商店位) + SELL(269) 三上下文；DotA 惯用法 handler 即买即删。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

/// 全链 e2e：脚本 AddUnitToStock 上架 1 件（DotA 酒馆形态）+ 买家金 2000
/// → 世界 apply BuyItem → 桥购买拍分流 units → 金 2000−1050（ugol）+
/// 库存 1→0 + 售出单位归买主@商店位 + 269 handler 收
/// GetBuyingUnit/GetSellingUnit/GetSoldUnit/GetUnitPointValue（300）四件
/// → handler RemoveUnit（DotA 即买即删）。二买拒库存（不再点火不扣金）
#[test]
fn buy_unit_full_chain_deducts_gold_stock_and_fires_sell() {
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
native GetBuyingUnit takes nothing returns unit
native GetSellingUnit takes nothing returns unit
native GetSoldUnit takes nothing returns unit
native GetUnitPointValue takes unit whichUnit returns integer
native GetOwningPlayer takes unit whichUnit returns player
native GetUnitX takes unit whichUnit returns real
native GetUnitY takes unit whichUnit returns real
native RemoveUnit takes unit whichUnit returns nothing
globals
unit hero = null
unit shop = null
integer sell_fires = 0
integer buyer_ok = 0
integer seller_ok = 0
integer point_val = -1
integer owner_ok = 0
real sold_x = -1.0
real sold_y = -1.0
integer gold_after = -1
trigger t = null
endglobals
function on_sell takes nothing returns nothing
    local unit sold = GetSoldUnit()
    set sell_fires = sell_fires + 1
    if GetBuyingUnit() == hero then
        set buyer_ok = 1
    endif
    if GetSellingUnit() == shop then
        set seller_ok = 1
    endif
    set point_val = GetUnitPointValue(sold)
    if GetOwningPlayer(sold) == Player(0) then
        set owner_ok = 1
    endif
    set sold_x = GetUnitX(sold)
    set sold_y = GetUnitY(sold)
    // DotA 选人惯用法：引擎造的单位即买即删（脚本自建真英雄）
    call RemoveUnit(sold)
    set sold = null
endfunction
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 2000)
    call AddUnitToStock(shop, 'h09I', 1, 1)
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(1), ConvertPlayerUnitEvent(269), null)
    call TriggerAddAction(t, function on_sell)
endfunction
function read_gold takes nothing returns nothing
    set gold_after = GetPlayerState(Player(0), ConvertPlayerState(1))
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
    catalog.units.insert(
        *b"h09I",
        w3objdata::UnitData {
            gold_cost: 1050,
            point_value: 300,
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
    let (hero, shop) = match (game.vm().global("hero"), game.vm().global("shop")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("hero/shop 应为单位句柄：{g:?}"),
    };
    let hero_w = game.vm().world_id_of(hero).expect("hero 已桥接");
    let shop_w = game.vm().world_id_of(shop).expect("shop 已桥接");
    let h09i = i32::from_be_bytes(*b"h09I");

    // —— 成功购买：金 2000→950、库存 1→0、售出单位归买主@商店位、
    //    269 点火一次带四上下文、handler 即买即删 ——
    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: h09i,
        })
        .unwrap();
    }
    game.step().unwrap();
    let int = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g2 => panic!("{n} 应为整数：{g2:?}"),
    };
    let real = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Real(v)) => *v,
        g2 => panic!("{n} 应为实数：{g2:?}"),
    };
    assert_eq!(int(&game, "sell_fires"), 1, "SELL(269) 点火一次");
    assert_eq!(int(&game, "buyer_ok"), 1, "GetBuyingUnit = 买家");
    assert_eq!(int(&game, "seller_ok"), 1, "GetSellingUnit = 商店");
    assert_eq!(
        int(&game, "point_val"),
        300,
        "GetUnitPointValue = upoi 出生种子"
    );
    assert_eq!(int(&game, "owner_ok"), 1, "售出单位归买主（Player 0）");
    assert_eq!(real(&game, "sold_x"), 160.0, "售出单位落在商店位 x");
    assert_eq!(real(&game, "sold_y"), 128.0, "售出单位落在商店位 y");
    game.call("read_gold").unwrap();
    assert_eq!(int(&game, "gold_after"), 950, "金 2000 − 1050（ugol 侧表）");

    // —— 二买拒库存（金仍够 950 < 1050 也拒金，先拒库存面任一）——
    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: h09i,
        })
        .unwrap();
    }
    game.step().unwrap();
    assert_eq!(int(&game, "sell_fires"), 1, "库存 0：拒、不再点火");
    game.call("read_gold").unwrap();
    assert_eq!(int(&game, "gold_after"), 950, "拒时不扣金");
}

/// 静态 Sellunits 货架出生种子（180 刀）：catalog.sales 命中的单位
/// CreateUnit 即有货（AddUnitToStock 同一记账）；玩家级 authorize
/// 预检对单位货架 BuyItem 走 can_buy_unit 分流（此前单位 4CC 过物品
/// 名册必拒——真网络选人令卡死点）
#[test]
fn sellunits_birth_seed_and_authorize_routing() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
globals
unit buyer = null
unit tavern = null
endglobals
function main takes nothing returns nothing
    set buyer = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set tavern = CreateUnit(Player(15), 'n005', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 2000)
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
    catalog.units.insert(*b"n005", data());
    catalog.units.insert(
        *b"h09I",
        w3objdata::UnitData {
            gold_cost: 1050,
            point_value: 300,
            ..data()
        },
    );
    // Profile 段 useu 静态货架：n005 卖 h09I（157 刀数据面的引擎消费）
    catalog.sales.insert(
        *b"n005",
        w3objdata::SellLists {
            items: Vec::new(),
            units: vec![*b"h09I"],
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    let (buyer, tavern) = match (game.vm().global("buyer"), game.vm().global("tavern")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("buyer/tavern 应为单位句柄：{g:?}"),
    };
    // ① 出生种子：未 AddUnitToStock 的酒馆因 sales 命中即有货 (1,1)
    assert_eq!(
        game.vm().stock_level(tavern, i32::from_be_bytes(*b"h09I")),
        Some(1),
        "Sellunits 静态货架出生预置"
    );
    let buyer_w = game.vm().world_id_of(buyer).expect("buyer 已桥接");
    let tavern_w = game.vm().world_id_of(tavern).expect("tavern 已桥接");

    // ② authorize 预检分流：单位货架的 BuyItem 过（物品路径此前必拒——
    //    h09I 非物品名册成员）
    let order = w3sim::Order::BuyItem {
        unit: buyer_w,
        shop: tavern_w,
        item: i32::from_be_bytes(*b"h09I"),
    };
    game.authorize_player_order(order)
        .expect("单位货架选人令应过预检");

    // ③ 买入后货架扣减到 0；二买拒
    {
        let mut w = game.world();
        w.apply(order).unwrap();
    }
    game.step().unwrap();
    assert_eq!(
        game.vm().stock_level(tavern, i32::from_be_bytes(*b"h09I")),
        Some(0),
        "售出即扣减（(1,1) 唯一）"
    );
    assert!(
        game.authorize_player_order(w3sim::Order::BuyItem {
            unit: buyer_w,
            shop: tavern_w,
            item: i32::from_be_bytes(*b"h09I"),
        })
        .is_err(),
        "售罄二买应被预检拒"
    );
}
