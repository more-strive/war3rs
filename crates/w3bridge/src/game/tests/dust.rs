//! 尘链全链 e2e（ADR-0011 验收件，第一百三十五刀）：127（B 码脚本可见/
//! 驱散）与 129（AoE 施加/揭示）各测各的半边——本文件把两半接成一条流：
//! **`UnitUseItem('dust')` 物品真入口**（65 刀名册首技能路由）→ 129 的
//! AoE 施加（半径内敌方上 `Bdet`、`is_revealed`）→ 127 的投影式回退
//! （脚本 `GetUnitAbilityLevel(Bdet)` 轮询真值）→ 驱散 / 240 tick 过期
//! 双收口。画像用**真语料锚**：AItb 图内行 357 = area 1050 / Dur·HeroDur
//! 12 / BuffID Bdet（120 刀 map_overlay 锁的同源值，非缩比夹具）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

const BDET: i32 = i32::from_be_bytes(*b"Bdet");

/// 组装尘局：u（玩家 0）+ 半径内敌 near（玩家 5）+ 半径外敌 far +
/// 同队友 ally（玩家 1），尘物品名册（dust → AItb）与真语料锚画像。
/// 泄漏持有（VM 借 'static 程序切片——sim/tests 同款手法）
fn dust_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native CreateItem takes integer itemid, real x, real y returns item
native UnitUseItem takes unit whichUnit, item itemToUse returns nothing
native UnitRemoveAbility takes unit whichUnit, integer abilityId returns boolean
native GetUnitAbilityLevel takes unit whichUnit, integer abilityId returns integer
globals
unit u
unit near
unit far
unit ally
item wand
integer lv_near = -1
integer lv_far = -1
integer lv_ally = -1
integer lv_after_dispel = -1
integer lv_expired = -1
boolean dispel_ok = false
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set near = CreateUnit(Player(5), 'H000', 1000.0, 128.0, 0.0)
    set far = CreateUnit(Player(6), 'H000', 2200.0, 128.0, 0.0)
    set ally = CreateUnit(Player(1), 'H000', 300.0, 128.0, 0.0)
    set wand = CreateItem('dust', 0.0, 0.0)
endfunction
function use_dust takes nothing returns nothing
    call UnitUseItem(u, wand)
endfunction
function probe takes nothing returns nothing
    set lv_near = GetUnitAbilityLevel(near, 'Bdet')
    set lv_far = GetUnitAbilityLevel(far, 'Bdet')
    set lv_ally = GetUnitAbilityLevel(ally, 'Bdet')
endfunction
function dispel takes nothing returns nothing
    set dispel_ok = UnitRemoveAbility(near, 'Bdet')
    set lv_after_dispel = GetUnitAbilityLevel(near, 'Bdet')
endfunction
function probe_expired takes nothing returns nothing
    set lv_expired = GetUnitAbilityLevel(near, 'Bdet')
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    // moves_ground：尘词表 air,ground 是 OR 允许集，夹具分类位补地面位
    // 走正径（129 刀 e2e 同款注记）
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            moves_ground: true,
            ..data()
        },
    );
    let mut abils = w3objdata::AbilityCatalog::default();
    // AItb 真语料锚（图内行 357）：area 1050 / Dur·HeroDur 12 / Bdet；
    // 词表实串 air,enemies,ground,invulnerable,neutral,vulnerable——
    // "enemies" 不在 token 表（有效 token 是 enemy）→ 生效面无队伍位，
    // 世界侧按「无队伍位 → 敌方」（129 刀假设档，MOO/D01 同口径）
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

/// 世界实体按出生 x 定位（129 刀 e2e 同款）
fn at(game: &ScriptedGame<'_>, x: f32) -> w3sim::Entity {
    game.world()
        .entities
        .iter()
        .find(|e| (e.x - x).abs() < 1.0)
        .cloned()
        .expect("按出生 x 定位")
}

fn int_global(game: &ScriptedGame<'_>, name: &str) -> i32 {
    match game.vm().global(name) {
        Some(w3jassvm::Value::Int(v)) => *v,
        g => panic!("{name} 应为整数：{g:?}"),
    }
}

fn bool_global(game: &ScriptedGame<'_>, name: &str) -> bool {
    match game.vm().global(name) {
        Some(w3jassvm::Value::Bool(v)) => *v,
        g => panic!("{name} 应为布尔：{g:?}"),
    }
}

/// 全链：物品真入口 → AoE 半径/敌我过滤 → 脚本轮询真值 → 驱散收口。
/// 127+129 两半在一条流里互为对方的前置（ADR-0011 决策 2×3 的验收）
#[test]
fn dust_item_use_reveals_enemies_and_script_polls_and_dispels() {
    let game = dust_game();
    game.call("main").unwrap();
    // 物品入口（65 刀路由：名册首技能 → cast_ability，不经技能册闸）
    game.call("use_dust").unwrap();
    game.step().unwrap(); // cast_point 0：本拍完成即 AoE

    // 世界侧（129 半边）：半径内敌方上 Bdet + 揭示；外敌/友军不沾
    let near = at(game, 1000.0);
    assert_eq!(
        near.buffs,
        vec![(BDET, 240)],
        "u@128 → near@1000 距 872 ≤ 1050：12s = 240 tick"
    );
    assert!(near.is_revealed(), "Bdet → 已显形");
    assert!(at(game, 2200.0).buffs.is_empty(), "距 2072 > 1050 不沾");
    assert!(
        at(game, 300.0).buffs.is_empty(),
        "同队不沾（无队伍位→敌方）"
    );

    // 脚本侧（127 半边）：技能册 miss → 世界 buff 回退，轮询答真值
    game.call("probe").unwrap();
    assert_eq!(int_global(game, "lv_near"), 1, "MIO 轮询语义面：Bdet 在身");
    assert_eq!(int_global(game, "lv_far"), 0);
    assert_eq!(int_global(game, "lv_ally"), 0);

    // 驱散（MIO 摘壳的真实动作）：VM native → 世界 remove_buff → 揭示失效
    game.call("dispel").unwrap();
    assert!(bool_global(game, "dispel_ok"), "B 码驱散应命中");
    assert_eq!(int_global(game, "lv_after_dispel"), 0, "驱散后轮询归零");
    let near = at(game, 1000.0);
    assert!(near.buffs.is_empty(), "世界侧同步出列");
    assert!(!near.is_revealed(), "揭示随驱散失效");
}

/// 过期收口：12s = 240 tick 后 buff 自然到期——轮询归零、揭示失效
/// （无源不复显的显影面：驱散后不会自己回来，过期同理）
#[test]
fn dust_reveal_expires_after_duration() {
    let game = dust_game();
    game.call("main").unwrap();
    game.call("use_dust").unwrap();
    game.step().unwrap();
    assert!(at(game, 1000.0).is_revealed(), "施加拍即显形");

    for _ in 0..240 {
        game.step().unwrap(); // timers 拍逐 tick 递减
    }
    let near = at(game, 1000.0);
    assert!(near.buffs.is_empty(), "240 tick 恰好到期出列");
    assert!(!near.is_revealed(), "揭示随过期失效");
    game.call("probe_expired").unwrap();
    assert_eq!(int_global(game, "lv_expired"), 0, "过期后轮询归零");
}
