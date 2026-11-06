//! 原生玩家编号、网络所有权与阵营三者分开，改主和 UI 读面使用同一配置。
use crate::{PlayerLayout, ScriptedGame};
use w3jassvm::{Interp, Value};
use w3sim::{Arena, World};

const SCRIPT: &str = r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native SetUnitOwner takes unit u, player p, boolean color returns nothing
native GetOwningPlayer takes unit u returns player
native GetPlayerId takes player p returns integer
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer n returns nothing
native GetPlayerState takes player p, playerstate s returns integer
native AddItemToStock takes unit u, integer i, integer c, integer m returns nothing
globals
unit array units
integer native_owner = -1
unit shop
integer computer_gold = 0
integer player_gold = 0
endglobals
function main takes nothing returns nothing
    local integer i = 0
    loop
        exitwhen i >= 16
        set units[i] = CreateUnit(Player(i), 'H000', 128.0 + i * 32.0, 128.0, 0.0)
        set i = i + 1
    endloop
endfunction
function transfer takes nothing returns nothing
    call SetUnitOwner(units[1], Player(11), false)
    set native_owner = GetPlayerId(GetOwningPlayer(units[1]))
endfunction
function neutral takes nothing returns nothing
    call SetUnitOwner(units[1], Player(15), false)
endfunction
function computer takes nothing returns nothing
    call SetUnitOwner(units[1], Player(0), false)
endfunction
function shop_setup takes nothing returns nothing
    set shop = CreateUnit(Player(15), 'nmrk', 160.0, 192.0, 0.0)
    call AddItemToStock(shop, 'rst1', 1, 1)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 900)
    call SetPlayerState(Player(1), ConvertPlayerState(1), 200)
endfunction
function money takes nothing returns nothing
    set computer_gold = GetPlayerState(Player(0), ConvertPlayerState(1))
    set player_gold = GetPlayerState(Player(1), ConvertPlayerState(1))
endfunction
"#;

fn layout() -> PlayerLayout {
    PlayerLayout::new(
        [
            None,
            Some(0),
            Some(1),
            Some(2),
            Some(3),
            Some(4),
            None,
            Some(5),
            Some(6),
            Some(7),
            Some(8),
            Some(9),
            None,
            None,
            None,
            None,
        ],
        [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 0, 1, 2],
    )
    .unwrap()
}

fn game() -> ScriptedGame<'static> {
    let programs = Box::leak(Box::new(vec![w3jass::parse(SCRIPT).unwrap()]));
    let mut vm = Interp::new();
    vm.load(programs);
    vm.init_globals().unwrap();
    let mut data = crate::backend::tests::data();
    data.is_hero = true;
    let catalog = w3objdata::UnitCatalog {
        units: std::collections::BTreeMap::from([(*b"H000", data)]),
        ..Default::default()
    };
    let mut g = ScriptedGame::with_unit_data_and_layout(
        vm,
        World::empty(Arena::from_cells(32, 32, vec![1; 32 * 32])),
        None,
        catalog,
        layout(),
    );
    g.call("main").unwrap();
    g
}

#[test]
fn native_slots_project_to_ten_seats_and_computers_have_no_command_owner() {
    let mut g = game();
    let w = g.world();
    for player in 0..10 {
        let native = g.player_layout().native(player).unwrap();
        let e = &w.entities[native as usize];
        assert_eq!(e.owner, Some(player));
        assert_eq!(e.team, player / 5);
        assert_eq!(g.player_layout().player(native), Some(player));
    }
    for (native, team) in [(0, 0), (6, 1), (13, 0), (14, 1), (12, 2), (15, 2)] {
        let e = &w.entities[native];
        assert_eq!((e.owner, e.team), (None, team));
    }
    drop(w);
    let panels = g.hero_panels();
    assert_eq!(panels.len(), 10);
    assert_eq!(
        panels.iter().map(|r| r.slot).collect::<Vec<_>>(),
        (0..10).collect::<Vec<_>>()
    );
}

#[test]
fn script_transfer_preserves_native_owner_and_remaps_world_owner_and_team() {
    let mut g = game();
    let id = g.world().entities[1].id;
    g.call("transfer").unwrap();
    assert_eq!(g.vm().global("native_owner"), Some(&Value::Int(11)));
    {
        let w = g.world();
        let e = w.entity(id).unwrap();
        assert_eq!((e.owner, e.team), (Some(9), 1));
    }
    for (call, team) in [("neutral", 2), ("computer", 0)] {
        g.call(call).unwrap();
        let w = g.world();
        let e = w.entity(id).unwrap();
        assert_eq!((e.owner, e.team), (None, team));
    }
}

#[test]
fn ambiguous_or_invalid_layout_is_rejected() {
    assert!(PlayerLayout::new([Some(0); 16], [0; 16]).is_err());
    assert!(PlayerLayout::new([None; 16], [3; 16]).is_err());
    let mut owners = [None; 16];
    owners[1] = Some(16);
    assert!(PlayerLayout::new(owners, [0; 16]).is_err());
    assert_eq!(layout().native(10), None);
    assert_eq!(layout().player(16), None);
}

#[test]
#[should_panic(expected = "自定义玩家布局须在空世界初始化")]
fn custom_layout_cannot_silently_mix_with_an_existing_world() {
    let mut w = World::empty(Arena::from_cells(4, 4, vec![1; 16]));
    w.spawn_script(1, 32.0, 32.0);
    ScriptedGame::with_unit_data_and_layout(Interp::new(), w, None, Default::default(), layout());
}

#[test]
fn network_seat_zero_purchase_charges_native_player_one_and_routes_inventory_back() {
    let mut g = game();
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"rst1",
        w3objdata::ItemData {
            gold_cost: 100,
            ..Default::default()
        },
    );
    g = g.with_item_catalog(&items);
    g.call("shop_setup").unwrap();
    let id = g.world().entities[1].id;
    let buyer = g.vm.handle_of_world(id).unwrap();
    let shop = match g.vm.global("shop").unwrap() {
        Value::Handle(h) => *h,
        _ => panic!("shop"),
    };
    let item = i32::from_be_bytes(*b"rst1");
    let shop_id = g.vm.world_id_of(shop).unwrap();
    assert!(g
        .authorize_player_order(w3sim::Order::BuyItem {
            unit: id,
            shop: shop_id,
            item
        })
        .is_ok());
    assert!(g.vm.engine_buy_item(buyer, shop, item).unwrap());
    g.call("money").unwrap();
    assert_eq!(g.vm.global("computer_gold"), Some(&Value::Int(900)));
    assert_eq!(g.vm.global("player_gold"), Some(&Value::Int(100)));
    let panels = g.hero_panels();
    let panel = panels.iter().find(|p| p.slot == 0).unwrap();
    assert_eq!(panel.hero, id);
    assert_eq!(panel.items.len(), 1);
    assert_eq!(panel.items[0].1, item);
}
