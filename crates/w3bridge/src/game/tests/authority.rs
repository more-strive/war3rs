//! 跨层回归：脚本/世界生命同源、玩家命令不信任客户端、购买拒绝不产生副作用。
use crate::{backend::tests::data, ScriptedGame};
use w3jassvm::{Handle, Interp, Value};
use w3sim::{ApplyError, Arena, Order, SimEvent, SpellProfile, World};

const SCRIPT: &str = r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native ConvertUnitState takes integer i returns unitstate
native GetUnitState takes unit u, unitstate s returns real
native SetUnitState takes unit u, unitstate s, real v returns nothing
native GetWidgetLife takes widget w returns real
native SetWidgetLife takes widget w, real v returns nothing
native KillUnit takes unit u returns nothing
native RemoveUnit takes unit u returns nothing
native GetUnitX takes unit u returns real
native SetUnitX takes unit u, real x returns nothing
native SetUnitPosition takes unit u, real x, real y returns nothing
native CreateGroup takes nothing returns group
native GroupEnumUnitsInRange takes group g, real x, real y, real r, boolexpr f returns nothing
native FirstOfGroup takes group g returns unit
native Rect takes real a, real b, real c, real d returns rect
native CreateRegion takes nothing returns region
native RegionAddRect takes region r, rect b returns nothing
native TriggerRegisterEnterRegion takes trigger t, region r, boolexpr f returns event
native UnitDamageTarget takes unit s, widget t, real a, boolean attack, boolean ranged, attacktype at, damagetype dt, weapontype wt returns boolean
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns unitevent
native TriggerRegisterUnitEvent takes trigger t, unit u, unitevent e returns event
native TriggerAddAction takes trigger t, code f returns triggeraction
native UnitAddAbility takes unit u, integer a returns boolean
native SetUnitAbilityLevel takes unit u, integer a, integer l returns integer
native SetPlayerAbilityAvailable takes player p, integer a, boolean b returns nothing
native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player p, playerstate s, integer n returns nothing
native AddItemToStock takes unit s, integer i, integer c, integer m returns nothing
globals
unit hero
unit victim
unit shop
unitstate LIFE = ConvertUnitState(0)
integer hits = 0
integer deaths = 0
real seen = 0.0
integer enters = 0
unit nearby
endglobals
function enter takes nothing returns nothing
    set enters = enters + 1
endfunction
function hurt takes nothing returns nothing
    set hits = hits + 1
    set seen = GetUnitState(victim, LIFE)
endfunction
function dead takes nothing returns nothing
    set deaths = deaths + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local trigger d = CreateTrigger()
    local trigger e = CreateTrigger()
    local region r = CreateRegion()
    call RegionAddRect(r, Rect(500.0, 600.0, 600.0, 700.0))
    call TriggerRegisterEnterRegion(e, r, null)
    call TriggerAddAction(e, function enter)
    set hero = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set victim = CreateUnit(Player(5), 'H000', 160.0, 128.0, 0.0)
    set shop = CreateUnit(Player(15), 'nmrk', 192.0, 128.0, 0.0)
    call TriggerRegisterUnitEvent(t, victim, ConvertUnitEvent(52))
    call TriggerAddAction(t, function hurt)
    call TriggerRegisterUnitEvent(d, victim, ConvertUnitEvent(53))
    call TriggerAddAction(d, function dead)
    call UnitAddAbility(hero, 'A000')
    call SetUnitAbilityLevel(hero, 'A000', 2)
    call SetPlayerState(Player(0), ConvertPlayerState(1), 500)
    call AddItemToStock(shop, 'rst1', 2, 2)
endfunction
function hit takes nothing returns nothing
    call UnitDamageTarget(hero, victim, 0.25, false, false, null, null, null)
endfunction
function heal takes nothing returns nothing
    call SetUnitState(victim, LIFE, 100.5)
endfunction
function lethal takes nothing returns nothing
    call UnitDamageTarget(hero, victim, 10000.0, false, false, null, null, null)
endfunction
function disable takes nothing returns nothing
    call SetPlayerAbilityAvailable(Player(0), 'A000', false)
endfunction
function read takes nothing returns nothing
    set seen = GetUnitState(victim, LIFE)
endfunction
function widget_heal takes nothing returns nothing
    call SetWidgetLife(victim, 101.25)
    set seen = GetWidgetLife(victim)
endfunction
function state_kill takes nothing returns nothing
    call SetUnitState(victim, LIFE, 0.0)
endfunction
function widget_kill takes nothing returns nothing
    call SetWidgetLife(victim, 0.0)
endfunction
function ancient takes nothing returns nothing
    set victim = CreateUnit(Player(5), 'unpl', 256.0, 128.0, 0.0)
endfunction
function kill takes nothing returns nothing
    call KillUnit(victim)
endfunction
function remove takes nothing returns nothing
    call RemoveUnit(victim)
endfunction
function read_x takes nothing returns nothing
    set seen = GetUnitX(hero)
endfunction
function teleport takes nothing returns nothing
    call SetUnitPosition(hero, 768.0, 800.0)
endfunction
function set_x takes nothing returns nothing
    call SetUnitX(hero, 550.0)
endfunction
function enumerate takes nothing returns nothing
    local group g = CreateGroup()
    call GroupEnumUnitsInRange(g, 516.0, 640.0, 40.0, null)
    set nearby = FirstOfGroup(g)
endfunction
"#;

fn fixture(programs: &[w3jass::Program]) -> ScriptedGame<'_> {
    let mut vm = Interp::new();
    vm.load(programs);
    vm.init_globals().unwrap();
    let mut units = w3objdata::UnitCatalog::default();
    units.units.insert(*b"H000", data());
    units.units.insert(*b"nmrk", data());
    units.units.insert(*b"unpl", data());
    let mut items = w3objdata::ItemCatalog::default();
    items.items.insert(
        *b"rst1",
        w3objdata::ItemData {
            gold_cost: 200,
            ..Default::default()
        },
    );
    items.items.insert(
        *b"ratc",
        w3objdata::ItemData {
            gold_cost: 100,
            ..Default::default()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 4096])),
        None,
        units,
    )
    .with_item_catalog(&items);
    game.call("main").unwrap();
    game
}

fn handle(g: &ScriptedGame<'_>, name: &str) -> Handle {
    match g.vm().global(name).unwrap() {
        Value::Handle(h) => *h,
        _ => panic!("unit"),
    }
}
fn id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    g.vm().world_id_of(handle(g, name)).unwrap()
}
fn real(g: &ScriptedGame<'_>) -> f32 {
    match g.vm().global("seen").unwrap() {
        Value::Real(v) => *v,
        _ => panic!("real"),
    }
}

#[test]
fn script_damage_healing_and_fractional_life_share_world_state() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    let mut g = fixture(&p);
    let victim = id(&g, "victim");
    g.call("heal").unwrap();
    assert_eq!(g.world().unit_state(victim, 0), Some(100.5));
    for expected in [100.25, 100.0, 99.75, 99.5] {
        g.call("hit").unwrap();
        assert_eq!(real(&g), expected, "受伤回调看到世界真值");
        assert_eq!(g.world().unit_state(victim, 0), Some(expected));
    }
    g.step().unwrap();
    assert_eq!(
        g.vm().global("hits"),
        Some(&Value::Int(4)),
        "脚本伤害不得回灌二次点火"
    );
    assert_eq!(
        g.take_step_events()
            .iter()
            .filter(|e| matches!(e, SimEvent::Damage { .. }))
            .count(),
        4
    );
    g.step().unwrap();
    assert!(g.take_step_events().is_empty(), "下行事件消费一次");
    g.call("lethal").unwrap();
    assert!(g.world().entity(victim).is_none());
    assert_eq!(g.vm().global("deaths"), Some(&Value::Int(1)));
    g.step().unwrap();
    assert_eq!(
        g.take_step_events()
            .iter()
            .filter(|e| matches!(e, SimEvent::Died { .. }))
            .count(),
        1
    );
}

#[test]
fn normal_attack_fires_script_damage_and_getter_reads_world() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    let mut g = fixture(&p);
    let (hero, victim) = (id(&g, "hero"), id(&g, "victim"));
    g.world()
        .apply(Order::Attack {
            unit: hero,
            target: victim,
        })
        .unwrap();
    for _ in 0..80 {
        g.step().unwrap();
        if g.vm().global("hits") != Some(&Value::Int(0)) {
            break;
        }
    }
    assert_eq!(g.vm().global("hits"), Some(&Value::Int(1)));
    assert_eq!(Some(real(&g)), g.world().unit_state(victim, 0));
    g.call("read").unwrap();
    assert_eq!(Some(real(&g)), g.world().unit_state(victim, 0));
}

#[test]
fn widget_life_and_lethal_state_use_the_same_authority_without_resurrection() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    for kill in ["state_kill", "widget_kill"] {
        let mut g = fixture(&p);
        let victim = id(&g, "victim");
        g.call("widget_heal").unwrap();
        assert_eq!(g.world().unit_state(victim, 0), Some(real(&g)));
        assert_eq!(real(&g), 101.25);
        g.call(kill).unwrap();
        g.call(kill).unwrap();
        g.call("widget_heal").unwrap();
        assert_eq!(real(&g), 0.0, "写生命不能复活");
        assert!(g.world().entity(victim).is_none());
        assert_eq!(g.vm().global("deaths"), Some(&Value::Int(1)));
        g.step().unwrap();
        assert_eq!(
            g.take_step_events()
                .iter()
                .filter(|e| matches!(e, SimEvent::Died { .. }))
                .count(),
            1
        );
    }
}

#[test]
fn script_ancient_death_sets_winner_but_remove_does_not() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    for kill in ["kill", "state_kill", "widget_kill", "lethal", "remove"] {
        let mut g = fixture(&p);
        g.call("ancient").unwrap();
        let victim = id(&g, "victim");
        g.call(kill).unwrap();
        assert!(g.world().entity(victim).is_none());
        assert_eq!(
            g.world().winner,
            if kill == "remove" { None } else { Some(0) },
            "{kill}"
        );
        g.step().unwrap();
        assert_eq!(
            g.take_step_events()
                .iter()
                .filter(|e| matches!(e, SimEvent::Died { .. }))
                .count(),
            usize::from(kill != "remove"),
            "{kill}"
        );
    }
}

#[test]
fn world_movement_spatial_queries_regions_and_script_teleport_agree() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    let mut g = fixture(&p);
    let hero = id(&g, "hero");
    g.world().set_script_position(hero, 512.0, 640.0);
    g.call("read_x").unwrap();
    assert_eq!(real(&g), 512.0, "查询即时读世界");
    g.step().unwrap();
    assert_eq!(g.vm().global("enters"), Some(&Value::Int(1)));
    g.call("teleport").unwrap();
    assert_eq!(
        g.world().entity(hero).map(|e| (e.x, e.y)),
        Some((768.0, 800.0))
    );
    g.world().set_script_position(hero, 516.0, 640.0);
    g.step().unwrap();
    assert_eq!(g.vm().global("enters"), Some(&Value::Int(2)));
    g.call("enumerate").unwrap();
    assert_eq!(
        g.vm().global("nearby"),
        Some(&Value::Handle(handle(&g, "hero")))
    );
    g.call("set_x").unwrap();
    assert_eq!(
        g.world().entity(hero).map(|e| (e.x, e.y)),
        Some((550.0, 640.0)),
        "X 写入保留世界 Y"
    );
    g.step().unwrap();
    assert_eq!(
        g.vm().global("enters"),
        Some(&Value::Int(2)),
        "一次穿越只触发一次"
    );
}

#[test]
fn player_cast_derives_level_and_requires_learned_enabled_profile() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    let mut g = fixture(&p);
    let hero = id(&g, "hero");
    let ability = i32::from_be_bytes(*b"A000");
    let order = |ability, level| Order::Cast {
        unit: hero,
        ability,
        level,
        target: None,
        x: 0.0,
        y: 0.0,
    };
    assert_eq!(
        g.authorize_player_order(order(ability, 255)),
        Err(ApplyError::CastRejected),
        "无画像拒绝"
    );
    g.world()
        .register_spell_profile(ability, 2, SpellProfile::default());
    assert_eq!(
        g.authorize_player_order(order(ability, 255)),
        Err(ApplyError::CastRejected),
        "没有主动施法命令的技能不能从玩家入口施放"
    );
    g.vm.set_ability_orders([(ability, "thunderbolt".into())]);
    assert_eq!(
        g.authorize_player_order(order(ability, 255)),
        Ok(order(ability, 2))
    );
    assert_eq!(
        g.authorize_player_order(order(123, 2)),
        Err(ApplyError::CastRejected)
    );
    g.call("disable").unwrap();
    assert_eq!(
        g.authorize_player_order(order(ability, 2)),
        Err(ApplyError::CastRejected)
    );
}

#[test]
fn purchase_denies_unknown_unlisted_distant_enemy_and_has_no_side_effects() {
    let p = [w3jass::parse(SCRIPT).unwrap()];
    let mut g = fixture(&p);
    let (hero, shop) = (handle(&g, "hero"), handle(&g, "shop"));
    for item in [i32::from_be_bytes(*b"FAKE"), i32::from_be_bytes(*b"ratc")] {
        assert!(!g.vm.can_buy_item(hero, shop, item));
        assert!(!g.vm.engine_buy_item(hero, shop, item).unwrap());
    }
    assert!(g.vm.inventory_of(hero).is_empty());
    let item = i32::from_be_bytes(*b"rst1");
    let shop_id = id(&g, "shop");
    g.world()
        .entities
        .iter_mut()
        .find(|e| e.id == shop_id)
        .unwrap()
        .x = 1500.0;
    assert!(!g.vm.engine_buy_item(hero, shop, item).unwrap());
    g.world()
        .entities
        .iter_mut()
        .find(|e| e.id == shop_id)
        .unwrap()
        .x = 192.0;
    g.world().set_owner(shop_id, 5);
    assert!(!g.vm.engine_buy_item(hero, shop, item).unwrap());
    g.world().set_owner(shop_id, 15);
    assert!(g.vm.engine_buy_item(hero, shop, item).unwrap());
    assert!(
        g.vm.engine_buy_item(hero, shop, item).unwrap(),
        "拒绝请求没有扣金或扣库存"
    );
    assert!(!g.vm.engine_buy_item(hero, shop, item).unwrap(), "库存耗尽");
}
