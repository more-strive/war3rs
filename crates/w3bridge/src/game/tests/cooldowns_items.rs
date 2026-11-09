//! 物品格冷却全链锁（G3 物品 CD——GAMEPLAY 差距表「cooldowns 下行不含
//! 物品格」的验证收口）：`UseItem → cast 完成 → ability_cds 置位 →
//! hero_cooldowns 物品 join`（槽位 × 物品首技能 × 世界 CD × 画像总时长）。
//!
//! 本文件证明**引擎链已通**（各段分别由 292 系/328 系落库，唯缺整链锁）：
//! - 用后起 CD（总时长经 with_abilities → 画像注入，acdn 4s → 80 tick）；
//! - CD 中复用不重置（order_cast 冷却闸拒——BKB/跳刀复用语义）；
//! - 到期归零可复用、复用重启 CD；
//! - **CD 挂技能码不挂槽位**（假设档，hero.rs join 注记）：SwapItemSlots
//!   移格后 CD 随物品走（同技能双件共享 CD 是该档已知语义，per-instance
//!   细分归真机/REA 定案——ADR-0015 归口）。
//!
//! 逐 tick 递减/死亡清零由 w3sim world 测试锁（cooldowns.rs 注同源）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, Order, World};

/// 4 秒 = 80 tick（ticks_of 同式：4e6 µs ÷ 50_000）
const CD_TICKS: u32 = 80;

/// 组装物品 CD 局：英雄 u（玩家 0）+ 'dust'（首技能 AItb，acdn=4s，
/// 无 cast point/无 buff——纯 CD 锁不带效果噪声）。画像经 with_abilities
/// 逐级注入（与生产 serve 同管道，非直写 register_spell_profile）
fn item_cd_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddItemById takes unit whichUnit, integer itemId returns item
globals
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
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
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            is_hero: true,
            ..data()
        },
    );
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"AItb",
        w3objdata::AbilityData {
            levels: 1,
            is_item: true,
            cooldowns: [Some(4.0), None, None, None],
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

fn world_id(g: &ScriptedGame<'_>) -> u32 {
    match g.vm().global("u").unwrap() {
        w3jassvm::Value::Handle(h) => g.vm().world_id_of(*h).unwrap(),
        _ => panic!("u 应为单位句柄"),
    }
}

/// 玩家 0 的物品冷却行 `(槽位, 剩余, 总时长)`
fn item_rows(g: &ScriptedGame<'_>) -> Vec<(u8, u32, u32)> {
    g.hero_cooldowns().remove(0).items
}

/// 用一次 0 槽（无目标形，落施法者位；area 0 无 AoE 噪声）
fn use_slot0(g: &mut ScriptedGame<'_>) {
    g.world()
        .apply(Order::UseItem {
            unit: world_id(g),
            slot: 0,
            target: None,
            x: 128.0,
            y: 128.0,
        })
        .unwrap();
    g.step().unwrap();
    g.step().unwrap();
}

/// 全周期：空背包无行 → 占格零 CD 行 → 用后起 CD → CD 中复用不重置 →
/// 到期归零 → 复用重启
#[test]
fn item_cooldown_full_cycle_downlink() {
    let game = item_cd_game();
    game.call("main").unwrap();

    assert!(item_rows(game).is_empty(), "无物品不入物品冷却行");

    game.call("give").unwrap();
    assert_eq!(
        item_rows(game),
        vec![(0, 0, CD_TICKS)],
        "占格即有行（无 CD=0），总时长=画像 1 级"
    );

    use_slot0(game);
    let (slot, r0, total) = item_rows(game)[0];
    assert_eq!((slot, total), (0, CD_TICKS), "槽位与总时长");
    assert!(
        (CD_TICKS - 3..=CD_TICKS).contains(&r0),
        "用后 CD 起表（泵序差 ≤3 tick）：{r0}"
    );

    // CD 中复用：order_cast 冷却闸拒——不重置、不延长，只随 tick 走
    use_slot0(game);
    let (_, r1, _) = item_rows(game)[0];
    assert!(r1 < r0, "CD 中复用不得重置（{r1} 应 < {r0}）");

    // 到期：步进到归零（上限防死循环——超 2×CD 仍非零即红）
    for _ in 0..(CD_TICKS * 2) {
        if item_rows(game).first().is_some_and(|&(_, r, _)| r == 0) {
            break;
        }
        game.step().unwrap();
    }
    assert_eq!(
        item_rows(game),
        vec![(0, 0, CD_TICKS)],
        "到期归零（行仍在——物品还占格）"
    );

    // 复用重启：CD 重新起表
    use_slot0(game);
    let (_, r2, _) = item_rows(game)[0];
    assert!(r2 > CD_TICKS - 4, "到期后复用重启 CD：{r2}");
}

/// CD 挂技能码不挂槽位（假设档锁）：SwapItemSlots 移格（0→5 空槽=移动）
/// 后，剩余与总时长随物品走
#[test]
fn item_cooldown_follows_item_across_slots() {
    let game = item_cd_game();
    game.call("main").unwrap();
    game.call("give").unwrap();
    use_slot0(game);
    let (_, r0, _) = item_rows(game)[0];
    assert!(r0 > CD_TICKS - 4, "前置：CD 在表");

    game.world()
        .apply(Order::SwapItemSlots {
            unit: world_id(game),
            a: 0,
            b: 5,
        })
        .unwrap();
    game.step().unwrap();
    let rows = item_rows(game);
    assert_eq!(rows.len(), 1, "移动不移除");
    assert_eq!(rows[0].0, 5, "随物品落到槽 5");
    assert_eq!(rows[0].2, CD_TICKS, "总时长不变");
    assert!(
        rows[0].1 > 0 && rows[0].1 <= r0,
        "剩余随物品迁移且只随 tick 衰减：{} vs {r0}",
        rows[0].1
    );
}
