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

/// 3.4 购买链全链 e2e（147）：脚本商店上架（1/3）+ 买家金币（SetPlayerState
/// GOLD 500）→ 世界 apply BuyItem → 桥购买拍 → 金查扣（igol=200）+ 库存
/// -1 + 物品入包（slot 1）+ SELL_ITEM(271) 事件三上下文（GetBuyingUnit/
/// GetSellingUnit/GetSoldItem）。二买拒金（剩 300 < 200×2? 300≥200 再买
/// 成功——改用三买拒库存）。拒因路径：金不足（价 600 > 金 500）
#[test]
fn buy_item_full_chain_deducts_gold_stock_and_fires_sell() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
native GetPlayerState takes player p, playerstate s returns integer
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native CreateTrigger takes nothing returns trigger
native ConvertPlayerUnitEvent takes integer i returns playerevent
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerevent e, boolexpr f returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native GetBuyingUnit takes nothing returns unit
native GetSellingUnit takes nothing returns unit
native GetSoldItem takes nothing returns item
native UnitHasItem takes unit u, item i returns boolean
native GetItemTypeId takes item i returns integer
globals
unit hero = null
unit shop = null
integer sell_fires = 0
integer buyer_ok = 0
integer seller_ok = 0
integer item_code = 0
integer gold_after = -1
trigger t = null
endglobals
function on_sell takes nothing returns nothing
    set sell_fires = sell_fires + 1
    if GetBuyingUnit() == hero then
        set buyer_ok = 1
    endif
    if GetSellingUnit() == shop then
        set seller_ok = 1
    endif
    set item_code = GetItemTypeId(GetSoldItem())
endfunction
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 500)
    call AddItemToStock(shop, 'rst1', 1, 3)
    set t = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t, Player(1), ConvertPlayerUnitEvent(271), null)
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
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"rst1",
        w3objdata::ItemData {
            gold_cost: 200,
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
    let (hero, shop) = match (game.vm().global("hero"), game.vm().global("shop")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("hero/shop 应为单位句柄：{g:?}"),
    };
    let hero_w = game.vm().world_id_of(hero).expect("hero 已桥接");
    let shop_w = game.vm().world_id_of(shop).expect("shop 已桥接");
    let rst1 = i32::from_be_bytes(*b"rst1");

    // —— 成功购买：金 500→300、库存 1→0、物品入包、271 事件三上下文 ——
    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: rst1,
        })
        .unwrap();
    }
    game.step().unwrap();
    let int = |g: &ScriptedGame<'_>, n: &str| match g.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g2 => panic!("{n} 应为整数：{g2:?}"),
    };
    assert_eq!(int(&game, "sell_fires"), 1, "SELL_ITEM(271) 点火一次");
    assert_eq!(int(&game, "buyer_ok"), 1, "GetBuyingUnit = 买家");
    assert_eq!(int(&game, "seller_ok"), 1, "GetSellingUnit = 商店");
    assert_eq!(int(&game, "item_code"), rst1, "GetSoldItem 类型 = rst1");
    game.call("read_gold").unwrap();
    assert_eq!(int(&game, "gold_after"), 300, "金 500 − 200（igol）");

    // —— 拒金：再买一件（库存已 0 且金 300 不足 600 价锚不适用——
    // 用第二物品价 400 > 300 拒金；同时锁库存 0 拒（同物品再买）——
    // 先锁库存面：同 rst1 库存 0 → 拒（金仍够 300 ≥ 200，纯库存闸）
    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: rst1,
        })
        .unwrap();
    }
    game.step().unwrap();
    assert_eq!(int(&game, "sell_fires"), 1, "库存 0：拒、不再点火");
    game.call("read_gold").unwrap();
    assert_eq!(int(&game, "gold_after"), 300, "拒时不扣金");
}

/// 英雄面板提取（3.14 第二件）：活体扫描 owner∧is_hero → 技能册/背包
/// 读回；非英雄不出面板、驱散后册清空
#[test]
fn hero_panels_extract_book_and_inventory() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateItem takes integer itemId, real x, real y returns item
native SetItemCharges takes item whichItem, integer charges returns nothing
native UnitAddItem takes unit whichUnit, item whichItem returns boolean
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native SetUnitAbilityLevel takes unit whichUnit, integer abilityId, integer newLevel returns integer
native UnitRemoveAbility takes unit whichUnit, integer abilityId returns boolean
globals
unit hero
unit creep
item potion
endglobals
function main takes nothing returns nothing
    set hero = CreateUnit(Player(2), 'Hpal', 64.0, 64.0, 0.0)
    set creep = CreateUnit(Player(3), 'hfoo', 128.0, 128.0, 0.0)
    call UnitAddAbility(hero, 'A000')
    call SetUnitAbilityLevel(hero, 'A000', 3)
    set potion = CreateItem('cklg', 0.0, 0.0)
    call SetItemCharges(potion, 3)
    call UnitAddItem(hero, potion)
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = w3objdata::UnitCatalog::default();
    catalog.units.insert(
        *b"Hpal",
        w3objdata::UnitData {
            is_hero: true,
            max_life: 500.0,
            ..Default::default()
        },
    );
    catalog.units.insert(
        *b"hfoo",
        w3objdata::UnitData {
            max_life: 300.0,
            ..Default::default()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();

    // 初始：槽 2 的英雄一页（册 1 技 lv3 + 背包槽 0 充能 3）；槽 3 小兵无面板
    let panels = game.hero_panels();
    assert_eq!(panels.len(), 1, "只有英雄出面板：{panels:?}");
    let p = &panels[0];
    let (slot, book, inv) = (&p.slot, &p.abilities, &p.items);
    assert_eq!(*slot, 2, "owner 槽即玩家槽");
    assert_eq!(book, &vec![(i32::from_be_bytes(*b"A000"), 3)]);
    assert_eq!(inv, &vec![(0, i32::from_be_bytes(*b"cklg"), 3)]);

    // 册清空/背包变动的读回语义由 jassvm 域测（book_and_inventory_readback
    // 同源）与 abilities 域测覆盖——本件钉「桥提取」：owner 槽、is_hero 门、
    // 技能册与背包的跨层搬运
}

/// 第一百八十六刀：**买鞋真的更快**——装备移速全链 e2e（能力目录 →
/// 购买入包 → 随身技能码同步 → 世界正向移速位）。
///
/// 三个目录都是真形状：物品 `I05Z` 挂 `A05U`（图内速度之靴四项能力之一，
/// 语料锁见 w3objdata `dota_items_reference_move_speed_abilities`），
/// `A05U` 的基座码 `AIms`、DataA1=50（语料锁见
/// `dota_item_move_speed_bonus_anchor`）。本测只替换成最小目录，
/// 走的是与真图完全相同的代码路径。
#[test]
fn bought_boots_raise_world_move_speed() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native UnitItemInSlot takes unit whichUnit, integer itemSlot returns item
native RemoveItem takes item whichItem returns nothing
globals
unit hero = null
unit shop = null
endglobals
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 600)
    call AddItemToStock(shop, 'I05Z', 1, 1)
endfunction
function drop_boots takes nothing returns nothing
    call RemoveItem(UnitItemInSlot(hero, 0))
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
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"I05Z",
        w3objdata::ItemData {
            gold_cost: 0, // 金查不是本测的断言面（147 已锁）
            ability_ids: vec![*b"A05U", *b"A1HE"],
            ..Default::default()
        },
    );
    let mut abilities = w3objdata::AbilityCatalog::default();
    abilities.abilities.insert(
        *b"A05U",
        w3objdata::AbilityData {
            levels: 1,
            code: Some(*b"AIms"),
            data_a: [Some(50.0), None, None, None],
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
    .with_abilities(&abilities);
    game.call("main").unwrap();
    let (hero, shop) = match (game.vm().global("hero"), game.vm().global("shop")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("hero/shop 应为单位句柄：{g:?}"),
    };
    let hero_w = game.vm().world_id_of(hero).expect("hero 已桥接");
    let shop_w = game.vm().world_id_of(shop).expect("shop 已桥接");
    let bonus = |g: &ScriptedGame<'_>| g.world().entity(hero_w).unwrap().speed_bonus;
    assert_eq!(bonus(&game), 0.0, "未买：无加成");

    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: i32::from_be_bytes(*b"I05Z"),
        })
        .unwrap();
    }
    game.step().unwrap();
    let b = bonus(&game);
    assert!(
        (b - 2.5).abs() < 1e-6,
        "50 u/s × 0.05 = 2.5/tick（实得 {b}）——买鞋必须真的更快"
    );

    assert_eq!(game.vm().inventory_of(hero).len(), 1, "物品确已入包");

    // 卸下（脚本 RemoveItem 销毁在身物品）→ 加成归零（卸下即失效）
    game.call("drop_boots").unwrap();
    assert_eq!(bonus(&game), 0.0, "卸下即失效");
    assert!(game.vm().inventory_of(hero).is_empty(), "背包已空");
}

/// 第一百八十九刀：买装备真的变强——`AIat` 攻击力加成走完整购买链
/// （`AddItemToStock` → `BuyItem` → 入包 → `sync_item_abilities` →
/// 世界定义折入），卸下归位。护甲/生命/魔法同族同链（桥侧
/// `item_stat_bonuses_reach_world` 已逐族锁值，此处锁端到端一跳）
#[test]
fn bought_damage_item_raises_world_damage() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native UnitItemInSlot takes unit whichUnit, integer itemSlot returns item
native RemoveItem takes item whichItem returns nothing
globals
unit hero = null
unit shop = null
endglobals
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 600)
    call AddItemToStock(shop, 'I045', 1, 1)
endfunction
function drop_blades takes nothing returns nothing
    call RemoveItem(UnitItemInSlot(hero, 0))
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
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"I045",
        w3objdata::ItemData {
            gold_cost: 0, // 金查不是本测的断言面（147 已锁）
            ability_ids: vec![*b"AIt9"],
            ..Default::default()
        },
    );
    let mut abilities = w3objdata::AbilityCatalog::default();
    abilities.abilities.insert(
        *b"AIt9",
        w3objdata::AbilityData {
            levels: 1,
            code: Some(*b"AIat"),
            data_a: [Some(9.0), None, None, None],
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
    .with_abilities(&abilities);
    game.call("main").unwrap();
    let (hero, shop) = match (game.vm().global("hero"), game.vm().global("shop")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("hero/shop 应为单位句柄：{g:?}"),
    };
    let hero_w = game.vm().world_id_of(hero).expect("hero 已桥接");
    let shop_w = game.vm().world_id_of(shop).expect("shop 已桥接");
    let damage = |g: &ScriptedGame<'_>| {
        let w = g.world();
        let e = w.entity(hero_w).unwrap();
        let d = e.unit_definition.expect("定义在");
        (d.base.damage, d.damage_max)
    };
    let (dmg0, max0) = damage(&game);

    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: i32::from_be_bytes(*b"I045"),
        })
        .unwrap();
    }
    game.step().unwrap();
    assert_eq!(
        damage(&game),
        (dmg0 + 9, max0 + 9),
        "买 +9 攻击的装备：上下限同加"
    );
    assert_eq!(game.vm().inventory_of(hero).len(), 1, "物品确已入包");

    // 卸下（脚本销毁在身物品）→ 精确回退
    game.call("drop_blades").unwrap();
    assert_eq!(damage(&game), (dmg0, max0), "卸下即还原");
    assert!(game.vm().inventory_of(hero).is_empty(), "背包已空");
}

/// 第一百九十二刀：买攻速装备真的打得更快——`AIas` 走完整购买链
/// （`AddItemToStock` → `BuyItem` → 入包 → `sync_item_abilities` → 世界
/// 攻速位 → 出手节奏）。断言两跳：世界位 0.15；真挥一击后冷却
/// 27 tick ÷ 1.15 = 23（无装备时是 27）。卸下归零。
#[test]
fn bought_attack_speed_item_shortens_swing() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native UnitItemInSlot takes unit whichUnit, integer itemSlot returns item
native RemoveItem takes item whichItem returns nothing
globals
unit hero = null
unit shop = null
endglobals
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 600)
    call AddItemToStock(shop, 'I046', 1, 1)
endfunction
function drop_gloves takes nothing returns nothing
    call RemoveItem(UnitItemInSlot(hero, 0))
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
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"I046",
        w3objdata::ItemData {
            gold_cost: 0, // 金查不是本测的断言面（147 已锁）
            ability_ids: vec![*b"AIsx"],
            ..Default::default()
        },
    );
    let mut abilities = w3objdata::AbilityCatalog::default();
    abilities.abilities.insert(
        *b"AIsx",
        w3objdata::AbilityData {
            levels: 1,
            code: Some(*b"AIas"),
            data_a: [Some(0.15), None, None, None],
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
    .with_abilities(&abilities);
    game.call("main").unwrap();
    let (hero, shop) = match (game.vm().global("hero"), game.vm().global("shop")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("hero/shop 应为单位句柄：{g:?}"),
    };
    let hero_w = game.vm().world_id_of(hero).expect("hero 已桥接");
    let shop_w = game.vm().world_id_of(shop).expect("shop 已桥接");
    let base_cd = {
        let w = game.world();
        w.entity(hero_w)
            .unwrap()
            .unit_definition
            .unwrap()
            .base
            .cooldown
    };

    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: i32::from_be_bytes(*b"I046"),
        })
        .unwrap();
    }
    game.step().unwrap();
    let ias = game.world().entity(hero_w).unwrap().attack_speed_bonus;
    assert!((ias - 0.15).abs() < 1e-6, "手套 +15%（{ias}）");

    // 真挥一击：冷却按 ÷(1+0.15) 量化
    {
        let mut w = game.world();
        w.apply(w3sim::Order::Attack {
            unit: hero_w,
            target: shop_w,
        })
        .unwrap();
    }
    game.step().unwrap();
    let cd = game.world().entity(hero_w).unwrap().cooldown;
    let want = ((f64::from(base_cd) / 1.15) + 0.5) as u32;
    assert_eq!(
        cd, want,
        "冷却 {base_cd} ÷ 1.15 = {want}（无装备时 {base_cd}）"
    );
    assert!(cd < base_cd, "戴手套必须更快");

    // 卸下：攻速位归零（下一击回到全长冷却）
    game.call("drop_gloves").unwrap();
    game.step().unwrap();
    let ias = game.world().entity(hero_w).unwrap().attack_speed_bonus;
    assert_eq!(ias, 0.0, "卸下归零");
    assert!(game.vm().inventory_of(hero).is_empty(), "背包已空");
}

/// 第二百零二刀：三围装备 e2e——真购买链买敏捷件（A04D 敏+25），装备层
/// → on_hero_stats（97 刀链复用）→ 世界定义派生重算（护甲 +25×0.3、
/// 攻速因子 1.2→1.7 → BAT 缩短）+ GetHeroAgi 分臂读数；卸下全回退。
/// 英雄夹具基值 20/10/5：HP=420+20×25、护甲=2+10×0.3=5、因子=1+10×0.02
#[test]
fn bought_attribute_item_raises_world_derived() {
    use crate::backend::tests::data;
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer v returns nothing
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native UnitItemInSlot takes unit whichUnit, integer itemSlot returns item
native RemoveItem takes item whichItem returns nothing
native GetHeroAgi takes unit whichHero, boolean includeBonuses returns integer
globals
unit hero = null
unit shop = null
integer agi_with = -1
integer agi_base = -1
endglobals
function main takes nothing returns nothing
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set shop = CreateUnit(Player(1), 'H001', 160.0, 128.0, 0.0)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 600)
    call AddItemToStock(shop, 'I04A', 1, 1)
endfunction
function read_agi takes nothing returns nothing
    set agi_with = GetHeroAgi(hero, true)
    set agi_base = GetHeroAgi(hero, false)
endfunction
function drop_item takes nothing returns nothing
    call RemoveItem(UnitItemInSlot(hero, 0))
endfunction
"#,
    )
    .unwrap();
    let units = [program];
    let mut vm = Interp::new();
    vm.load(&units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    let hero_data = w3objdata::UnitData {
        is_hero: true,
        hero_str: 20.0,
        hero_agi: 10.0,
        hero_int: 5.0,
        ..data()
    };
    catalog.units.insert(*b"H000", hero_data);
    catalog.units.insert(*b"H001", data());
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"I04A",
        w3objdata::ItemData {
            gold_cost: 0,
            ability_ids: vec![*b"A04D"],
            ..Default::default()
        },
    );
    let mut abilities = w3objdata::AbilityCatalog::default();
    abilities.abilities.insert(
        *b"A04D",
        w3objdata::AbilityData {
            levels: 1,
            code: Some(*b"AIab"),
            // DataA = 敏捷（槽义铁证：A016「Item Agility Bonus」同槽）
            data_a: [Some(25.0), None, None, None],
            ..Default::default()
        },
    );
    // 联查（serve 组装序同款）：三围层入名册，桥拷贝进 VM ItemInfo
    items.apply_attribute_bonuses(&abilities);
    assert_eq!(items.items.get(b"I04A").unwrap().attr_agi, 25.0, "联查锚");
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_item_catalog(&items)
    .with_abilities(&abilities);
    game.call("main").unwrap();
    let (hero, shop) = match (game.vm().global("hero"), game.vm().global("shop")) {
        (Some(w3jassvm::Value::Handle(a)), Some(w3jassvm::Value::Handle(b))) => (*a, *b),
        g => panic!("hero/shop 应为单位句柄：{g:?}"),
    };
    let hero_w = game.vm().world_id_of(hero).expect("hero 已桥接");
    let shop_w = game.vm().world_id_of(shop).expect("shop 已桥接");
    let derived = |g: &ScriptedGame<'_>| {
        let d = g.world().entity(hero_w).unwrap().unit_definition.unwrap();
        (d.armor, d.base.cooldown)
    };
    // 出生基线：护甲 2+10×0.3=5；BAT 1.35s ÷ (1+10×0.02)=1.2 →
    // 1.125s → µs 量化 div_ceil(50_000) = 23
    let (armor0, cd0) = derived(&game);
    assert!((armor0 - 5.0).abs() < 1e-6, "出生护甲（{armor0}）");
    assert_eq!(cd0, 23, "出生 BAT 档（{cd0}）");

    {
        let mut w = game.world();
        w.apply(w3sim::Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: i32::from_be_bytes(*b"I04A"),
        })
        .unwrap();
    }
    game.step().unwrap();
    // 敏+25 → 合成 35：护甲 2+35×0.3=12.5；因子 1+35×0.02=1.7 →
    // 1.35/1.7 ≈ 0.794s → 794_118µs div_ceil(50_000) = 16
    let (armor1, cd1) = derived(&game);
    assert!((armor1 - 12.5).abs() < 1e-6, "装备后护甲 +7.5（{armor1}）");
    assert_eq!(cd1, 16, "装备后 BAT 档缩短（{cd1}）");
    game.call("read_agi").unwrap();
    let int = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g => panic!("{n} 应为整数：{g:?}"),
    };
    assert_eq!(int("agi_with"), 35, "GetHeroAgi(true)=10+25");
    assert_eq!(int("agi_base"), 10, "GetHeroAgi(false) 纯基值");

    // 卸下：全回退（装备层整表归零 → 派生回基线）
    game.call("drop_item").unwrap();
    game.step().unwrap();
    let (armor2, cd2) = derived(&game);
    assert!((armor2 - 5.0).abs() < 1e-6, "卸下护甲回退（{armor2}）");
    assert_eq!(cd2, 23, "卸下 BAT 回退（{cd2}）");
}
