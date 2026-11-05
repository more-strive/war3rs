//! 物品面：商店库存 istr 补货经桥泵。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

/// 3.4 商店库存消费 e2e：with_item_catalog 带 istr（2 秒）→ 脚本
/// AddItemToStock 上架 0/3 → 桥泵补货（40 tick = 2s 首件）→ max 钳制；
/// 单位表条目泵再多也不涨（脚本自管实证）
#[test]
fn item_stock_restocks_through_bridge_pump() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native AddUnitToStock takes unit whichUnit, integer unitId, integer currentStock, integer stockMax returns nothing
globals
unit shop
endglobals
function main takes nothing returns nothing
    set shop = CreateUnit(Player(0), 'nmrk', 128.0, 128.0, 0.0)
    call AddItemToStock(shop, 'gold', 0, 2)
    call AddUnitToStock(shop, 'odef', 0, 2)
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
        *b"gold",
        w3objdata::ItemData {
            stock_regen: Some(2),
            ..Default::default()
        },
    );
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(*b"nmrk", data());
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_item_catalog(&items);
    game.call("main").unwrap();
    let shop = match game.vm().global("shop") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        g => panic!("shop 应为单位句柄：{g:?}"),
    };
    let gold = i32::from_be_bytes(*b"gold");
    let odef = i32::from_be_bytes(*b"odef");
    assert_eq!(game.vm().stock_level(shop, gold), Some(0), "上架 cur=0");
    for _ in 0..39 {
        game.step().unwrap();
    }
    assert_eq!(game.vm().stock_level(shop, gold), Some(0), "39 拍未到 2s");
    game.step().unwrap();
    assert_eq!(game.vm().stock_level(shop, gold), Some(1), "第 40 拍到货");
    for _ in 0..40 {
        game.step().unwrap();
    }
    assert_eq!(game.vm().stock_level(shop, gold), Some(2), "再 2s 补满");
    for _ in 0..80 {
        game.step().unwrap();
    }
    assert_eq!(game.vm().stock_level(shop, gold), Some(2), "max=2 钳制");
    assert_eq!(game.vm().stock_level(shop, odef), Some(0), "单位表不补货");
}
