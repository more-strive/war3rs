//! AOre 重生裁决域测试（G6 复活链 sim 腿）：世界死亡 → 桥查 VM 册 →
//! AOre 技命中入台账（DataA1 秒 × 20 tick）/未中释放快照 → 快进复活。
//! 世界行为面（快照/计时/挪尸/id 复用）在 w3sim world/tests/reincarn.rs
//! ——本文件锁「桥裁决」层：册来源（直挂/无技）与表查证。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

/// A29M（DotA 信使重生技，真档 DataA1=140s）
const A29M: i32 = i32::from_be_bytes(*b"A29M");

fn game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
globals
unit victim = null
unit bystander = null
boolean add_ok = false
endglobals
function main takes nothing returns nothing
    set victim = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set bystander = CreateUnit(Player(0), 'H001', 200.0, 128.0, 0.0)
    set add_ok = UnitAddAbility(victim, 'A29M')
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
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    // with_abilities 不经（合成局无 AbilityCatalog）——直挂表手工注入
    // （A29M=140s 真档锚，与 reincarn_corpus.rs 语料锁同源）
    game.reincarnation_delays.insert(A29M, 140);
    Box::leak(Box::new(game))
}

fn world_id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Handle(h) => g.vm().world_id_of(*h).unwrap(),
        v => panic!("{name} 应为单位句柄：{v:?}"),
    }
}

fn kill_in_world(g: &ScriptedGame<'_>, id: u32) {
    let mut w = g.world.lock().unwrap();
    // 第二杀时场上可能只剩目标自身（第一杀后无第三方）——killer 退化为
    // 自杀记账（damage_unit 对 source 无闸，语义等同）
    let killer = w
        .entities
        .iter()
        .find(|e| e.id != id)
        .map(|e| e.id)
        .unwrap_or(id);
    w.damage_unit(killer, id, 999_999.0);
    w.step(); // 清理拍：死者出表、快照入账
}

/// 册有 AOre 技（UnitAddAbility 直挂）→ 台账 140s×20=2800 tick →
/// 快进复活（id 复用、满血）；册无技单位快照即释。
#[test]
fn aoere_book_death_resolves_to_reincarnation_ledger() {
    let g = game();
    let victim = world_id(g, "victim");
    let bystander = world_id(g, "bystander");
    assert_eq!(
        g.vm().global("add_ok").unwrap(),
        &w3jassvm::Value::Bool(true),
        "挂技先证明（册非空前提）"
    );

    kill_in_world(g, victim);
    kill_in_world(g, bystander);
    // 裁决（step 泵序同位：deaths 到手、sync_world_deaths 前）
    let deaths = vec![
        w3jassvm::WorldDeath {
            victim,
            killer: None,
            grants: Vec::new(),
        },
        w3jassvm::WorldDeath {
            victim: bystander,
            killer: None,
            grants: Vec::new(),
        },
    ];
    g.resolve_reincarnations(&deaths);
    {
        let mut w = g.world.lock().unwrap();
        assert_eq!(w.reincarnation_of(victim), Some(2800), "140s × 20 tick");
        assert!(
            w.reincarnation_of(bystander).is_none(),
            "册无 AOre 不入台账"
        );
        // 负档快照即释（私账经公共 API 探针：start 对已释快照拒答）
        assert!(!w.start_reincarnation(bystander, 1), "负档快照已释放");
    }

    // 快进 2800 拍（经桥泵——世界 tick 与台账递减同走）
    for _ in 0..2800 {
        g.step().unwrap();
    }
    let w = g.world.lock().unwrap();
    let e = w.entity(victim).expect("2800 拍后复活（id 复用）");
    assert!(e.is_alive());
    assert_eq!(e.hp, e.definition().max_hp, "复活满血");
    assert!(w.entity(bystander).is_none(), "无重生语义永不出表");
}
