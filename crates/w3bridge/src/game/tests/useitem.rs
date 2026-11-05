//! 用物品全链（真人操作链第一刀验收件）：玩家 `UseItem` 令 → 权限闸
//! （空槽同码拒）→ 世界旁路入队 → 桥泵消费 → `engine_use_item`
//! （槽位 → 物品首技能 → cast_ability，与 `UnitUseItem` native 同径）→
//! AoE 生效。物品/画像沿用 dust.rs 的真语料锚（AItb 图内行 357）——
//! 效果语义那边已锁，本文件只验「玩家令链路把令送进同一个引擎入口」。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{ApplyError, Arena, Order, World};

const BDET: i32 = i32::from_be_bytes(*b"Bdet");

/// 组装用物品局：u（玩家 0）+ 半径内敌 near（玩家 5）。泄漏持有与
/// dust.rs 同款（VM 借 'static 程序切片）
fn useitem_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddItemById takes unit whichUnit, integer itemId returns item
globals
unit u
unit near
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set near = CreateUnit(Player(5), 'H000', 1000.0, 128.0, 0.0)
endfunction
function give takes nothing returns nothing
    call UnitAddItemById(u, 'dust')
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    // moves_ground：尘词表 air,ground 是 OR 允许集，分类位补地面位走
    // 正径（dust.rs 同款注记——缺了它 AoE 目标过滤把全员筛掉）
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            moves_ground: true,
            ..data()
        },
    );
    let mut abils = w3objdata::AbilityCatalog::default();
    // AItb 真语料锚（dust.rs 同源：area 1050 / Dur 12 / Bdet）
    abils.abilities.insert(
        *b"AItb",
        w3objdata::AbilityData {
            levels: 1,
            is_item: true,
            areas: [Some(1050.0), None, None, None],
            durations: [Some(12.0), None, None, None],
            hero_durations: [Some(12.0), None, None, None],
            buff_ids: [vec![*b"Bdet"], vec![], vec![], vec![]],
            targets: [
                w3objdata::Targets::from_slk("air,ground"),
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        },
    );
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"dust",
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
    .with_abilities(&abils)
    .with_item_catalog(&items);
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

/// 世界实体按出生 x 定位（dust.rs 同款）
fn at(game: &ScriptedGame<'_>, x: f32) -> w3sim::Entity {
    game.world()
        .entities
        .iter()
        .find(|e| (e.x - x).abs() < 1.0)
        .cloned()
        .expect("按出生 x 定位")
}

/// 全链：空槽权限拒（且不入队）→ 发物入槽 → 权限过 → 世界旁路入队 →
/// 桥泵消费 → 引擎施放（dust 同款 AoE 断言：半径内敌方上 Bdet + 显形）
#[test]
fn use_item_order_rejects_empty_slot_then_pumps_into_engine_cast() {
    let game = useitem_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    let order = Order::UseItem {
        unit: u,
        slot: 0,
        target: None,
        x: 128.0,
        y: 128.0,
    };

    // 空槽：权限闸同码拒（UseItemRejected），世界侧无副作用
    assert_eq!(
        game.authorize_player_order(order),
        Err(ApplyError::UseItemRejected)
    );

    // 发物入槽 0：权限过（槽位解析权威在 VM 背包）
    game.call("give").unwrap();
    assert_eq!(game.authorize_player_order(order), Ok(order));

    // 全链：世界旁路入队 → 桥泵消费（engine_use_item → cast_ability）→
    // AoE 生效。泵在 step N 泵段入令（Channel 当拍回灌），施法相位在
    // step N+1 的 world advance 完成（dust.rs 的 native 路径是"发令在
    // 步外、一步收口"；这里是"发令在步内泵段"，多一步属泵位次序）
    game.world().apply(order).unwrap();
    game.step().unwrap();
    game.step().unwrap();
    let near = at(game, 1000.0);
    assert_eq!(near.buffs, vec![(BDET, 240)], "872 ≤ 1050：12s = 240 tick");
    assert!(near.is_revealed(), "Bdet → 已显形");
    assert!(
        game.world().drain_use_item_requests().is_empty(),
        "泵已消费旁路队列"
    );

    // 二步不再点火（队列已清；buff 刷新与否是引擎语义，链路侧只验不重放）
    game.step().unwrap();
    let near = at(game, 1000.0);
    assert_eq!(near.buffs.len(), 1, "旁路令不重放");
}
