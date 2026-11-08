//! 吃树全链（真人操作链 G3 交互腿验收件）：玩家 `UseItemOnDestructable`
//! 令 → 世界树闸（id 界内 ∧ 存活——死树/无树同码拒）→ 旁路请求 → 桥泵
//! 消费 → `engine_use_item_on_destructable`（主动闸 → 杀树 backend 单源
//! → 扣充能 → 回血渐回化（渐回真值窗：115/16s——XEO 语料锁翻案旧
//! 「即时 175」假设档）。物品/句柄用法沿 useitem.rs
//! 同款（VM 借 'static 程序切片）；杀树的世界侧真值经 304 表直读。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{ApplyError, Arena, Order, World};

/// 组装吃树局：u（玩家 0 英雄）+ 一棵树（种子序 id 0，hero 邻格不堵路）。
/// 物品 'tkno' 带主动技（主动闸真值）+ 3 充能（give 段 SetItemCharges）
fn eattree_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddItemById takes unit whichUnit, integer itemId returns item
native SetItemCharges takes item whichItem, integer charges returns nothing
native GetItemCharges takes item whichItem returns integer
native UnitHasItem takes unit whichUnit, item whichItem returns boolean
globals
unit u
item it
integer charges_out = 0
boolean has_out = true
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
endfunction
function give takes nothing returns nothing
    set it = UnitAddItemById(u, 'tkno')
    call SetItemCharges(it, 3)
endfunction
function peek takes nothing returns nothing
    set charges_out = GetItemCharges(it)
endfunction
function slotpeek takes nothing returns nothing
    set has_out = UnitHasItem(u, it)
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
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"tkno",
        w3objdata::ItemData {
            ability_ids: vec![*b"AItb"],
            ..Default::default()
        },
    );
    let game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_item_catalog(&items);
    // 一棵树（种子序 = id 0；不堵路——寻路面不在本测族）
    game.world().seed_destructibles([w3sim::DestructibleSeed {
        kind: *b"ATtr",
        variation: 0,
        x: 160.0,
        y: 160.0,
        z: 0.0,
        hp: 50,
        blocks_path: false,
        is_tree: true,
    }]);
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

fn hero_of(g: &ScriptedGame<'_>) -> w3sim::Entity {
    g.world()
        .entities
        .iter()
        .find(|e| e.x == 128.0)
        .cloned()
        .expect("英雄在场")
}

fn charges_of(g: &mut ScriptedGame<'_>) -> i32 {
    g.call("peek").unwrap();
    match g.vm().global("charges_out").unwrap() {
        w3jassvm::Value::Int(v) => *v,
        _ => panic!("charges_out 应为整数"),
    }
}

/// 全链：世界树闸（越界/死树同码拒且不入队）→ 发物 → 旁路入队 → 桥泵
/// 消费 → 杀树 + 扣充能 + 回血 v1——树死亡进 304 死亡集（308 下行增量
/// 随流），充能经脚本 GetItemCharges 读回
#[test]
fn eat_tree_order_gates_kill_consume_and_heal() {
    let game = eattree_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    let order = Order::UseItemOnDestructable {
        unit: u,
        slot: 0,
        destructible: 0,
    };

    // 槽位闸（授权面·VM 背包权威）：空槽同码拒（UseItem 同律）
    let bad_id = Order::UseItemOnDestructable {
        unit: u,
        slot: 0,
        destructible: 99,
    };
    assert_eq!(
        game.authorize_player_order(bad_id),
        Err(ApplyError::UseItemRejected)
    );

    // 发物入槽 0（3 充能）+ 预伤（回血可观测）
    game.call("give").unwrap();
    assert_eq!(charges_of(game), 3, "give 段充能 3");
    // 树半边闸（世界 apply 面——sim 拥有破坏物表）：越界 id 同码拒且
    // 不入旁路队（UseItemRejected 同码不细分树因，类内不细分纪律同
    // UseItem；两层各守一半）
    assert_eq!(game.world().apply(bad_id), Err(ApplyError::UseItemRejected));
    assert!(game.world().drain_use_item_destruct_requests().is_empty());
    {
        let mut w = game.world();
        let e = w.entities.iter_mut().find(|e| e.id == u).unwrap();
        e.hp = 100;
    }
    assert_eq!(
        game.authorize_player_order(order),
        Ok(order),
        "发物后权限过"
    );

    // 全链：世界旁路入队 → 桥泵消费（杀树→扣充能→回血）
    game.world().apply(order).unwrap();
    game.step().unwrap();
    {
        let w = game.world();
        let tree = w.destructible(0).unwrap();
        assert!(!tree.alive && tree.hp == 0, "吃树令 → 树死（304 迁移）");
        assert!(
            w.destruct_dead().contains(&0),
            "死亡集入册——308 下行差分随流"
        );
    }
    assert_eq!(charges_of(game), 2, "充能 3→2");
    // 渐回真值（渐回真值窗——XEO 语料锁）：不再即时 175——首拍 +115/320
    // （0.359375 二进制精确），在册 ticks 319
    // 渐回拍序（桥 step：advance 先于吃树 drain——首步只入册不结算）：
    // 步 1 后 HOT 在册 ticks=320、life 未动
    let (life_after, ticks_after) = {
        let w = game.world();
        let e = w.entities.iter().find(|e| e.id == u).unwrap();
        (e.life(), w.heal_over_time_of(u))
    };
    assert_eq!(life_after, 100.0, "首步仅入册（advance 先于 drain）");
    assert_eq!(
        ticks_after.map(|h| h.ticks_left),
        Some(320),
        "在册满 320 tick"
    );
    // 步 2 首次结算：+115/320 精确落账（脚本 SetUnitState 同 real 口径）
    game.step().unwrap();
    let first_tick = 115.0 / 320.0;
    let (life_after, ticks_after) = {
        let w = game.world();
        let e = w.entities.iter().find(|e| e.id == u).unwrap();
        (e.life(), w.heal_over_time_of(u))
    };
    assert!(
        (life_after - (100.0 + first_tick)).abs() < 0.01,
        "渐回首拍 +115/320（life {life_after}）"
    );
    assert_eq!(
        ticks_after.map(|h| h.ticks_left),
        Some(319),
        "首拍已结一 tick"
    );
    // 续拍渐回曲线：再走 319 步后总量恰 +115（钳 max 前——夹具 max 需 ≥215）
    for _ in 0..319 {
        game.step().unwrap();
    }
    let hero = hero_of(game);
    let (max_hp, hot_left) = {
        let w = game.world();
        (
            w.entities
                .iter()
                .find(|e| e.id == u)
                .map(|e| e.unit_definition.map(|d| d.base.max_hp).unwrap_or(0))
                .unwrap_or(0),
            w.heal_over_time_of(u),
        )
    };
    let expected = if max_hp >= 215 { 215 } else { max_hp };
    assert_eq!(
        hero.hp, expected,
        "渐回满程 +115（100 → {}，期望 {expected}；max_hp={max_hp}）",
        hero.hp
    );
    assert!(hot_left.is_none(), "期满摘除");
    game.step().unwrap();

    // 死树再吃：世界树闸同码拒（存活位已翻——授权面只查槽，树闸在
    // apply）——不给桥递脏请求
    assert_eq!(
        game.world().apply(order),
        Err(ApplyError::UseItemRejected),
        "死树如实拒"
    );
    assert!(game.world().drain_use_item_destruct_requests().is_empty());
    assert_eq!(charges_of(game), 2, "拒路径零消费");
}

/// 耗尽移除全链（G4 续刀——311「1→0 保留」假设档随刀翻案）：三口吃
/// 满——每口充能 -1 树死随单源；第三口 1→0 物品离包（UnitHasItem
/// false、GetItemCharges 句柄死语义读 0）
#[test]
fn charge_exhaustion_removes_item_from_inventory() {
    let game = eattree_game();
    game.call("main").unwrap();
    // 补两棵树（种子序 1/2——夹具已种 id 0；同参数不堵路）
    game.world().seed_destructibles([
        w3sim::DestructibleSeed {
            kind: *b"ATtr",
            variation: 0,
            x: 192.0,
            y: 160.0,
            z: 0.0,
            hp: 50,
            blocks_path: false,
            is_tree: true,
        },
        w3sim::DestructibleSeed {
            kind: *b"ATtr",
            variation: 0,
            x: 224.0,
            y: 160.0,
            z: 0.0,
            hp: 50,
            blocks_path: false,
            is_tree: true,
        },
    ]);
    game.call("give").unwrap();
    let u = world_id(game, "u");
    for id in 0..3u32 {
        let order = Order::UseItemOnDestructable {
            unit: u,
            slot: 0,
            destructible: id,
        };
        assert_eq!(
            game.authorize_player_order(order),
            Ok(order),
            "第 {} 口权限过",
            id + 1
        );
        game.world().apply(order).unwrap();
        game.step().unwrap();
        assert!(
            !game.world().destructible(id).unwrap().alive,
            "第 {} 口树死",
            id + 1
        );
    }
    // 耗尽：句柄读回 0（get 过滤 alive→map_or 0 同码）+ 物品离包
    assert_eq!(charges_of(game), 0, "三口吃满读回 0");
    game.call("slotpeek").unwrap();
    assert!(
        matches!(
            game.vm().global("has_out"),
            Some(w3jassvm::Value::Bool(false))
        ),
        "耗尽物品 UnitHasItem false（离包）"
    );
}

/// 空/无主动槽闸在 VM 半边：无物槽位令到泵时如实拒（引擎返 false）——
/// 树不冤死、充能不误扣（防御重复吃之外的第二道闸）
#[test]
fn empty_slot_eat_tree_reaches_engine_and_is_declined() {
    let game = eattree_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    // 直发世界旁路（绕过 authorize——模拟改包客户端；VM 半边闸兜住）
    game.world()
        .apply(Order::UseItemOnDestructable {
            unit: u,
            slot: 3,
            destructible: 0,
        })
        .unwrap();
    game.step().unwrap();
    assert!(
        game.world().destructible(0).is_some_and(|d| d.alive),
        "空槽吃树：树不冤死"
    );
    assert!(game.world().drain_use_item_destruct_requests().is_empty());
}
