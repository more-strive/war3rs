//! 英雄冷却提取（W5 冷却下行数据件三，第二百九十一刀）：VM 册等级 →
//! 世界画像总时长的连接面。
//!
//! 本文件证明**提取面**：`ability_cds` 直读 + (册, 画像) 总时长连接 +
//! 无画像降级 0。剩余逐 tick 递减/死亡清理由 w3sim 的 world 测试锁，
//! 泵侧变更检测归 w3server，tag 编解码归 w3proto——四层各管一段。
//! 夹具与 learn.rs 同款纪律（合成 4CC + 极简目录）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::{AbilityCatalog, AbilityData, UnitCatalog, UnitData};
use w3sim::{Arena, SpellProfile, World};

const ALRN: i32 = i32::from_be_bytes(*b"ALrn");
/// 进册但不注册画像：总时长 0 路径（learn.rs 目录缺行探针同款）
const AMSX: i32 = i32::from_be_bytes(*b"Amsx");

fn cooldown_game() -> ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
globals
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    call UnitAddAbility(u, 'ALrn')
    call UnitAddAbility(u, 'Amsx')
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
        UnitData {
            is_hero: true,
            ..data()
        },
    );
    let mut abils = AbilityCatalog::default();
    abils.abilities.insert(
        *b"ALrn",
        AbilityData {
            levels: 3,
            req_level: 1,
            ..Default::default()
        },
    );
    ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_abilities(&abils)
}

fn world_id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Handle(h) => g.vm().world_id_of(*h).unwrap(),
        _ => panic!("{name} 应为单位句柄"),
    }
}

/// 提取面：cds 直读 + 册 1 级 → 画像总时长连接 + 无画像降级 0；
/// 槽/英雄 id 定位与活体扫描同 hero_panels
#[test]
fn hero_cooldowns_join_book_level_to_profile_total() {
    let mut g = cooldown_game();
    g.call("main").expect("main");
    // ALrn 1 级画像（总 54 tick）注册；Amsx 不注册（总 0 路径）
    {
        let mut w = g.world();
        w.register_spell_profile(
            ALRN,
            1,
            SpellProfile {
                cooldown: 54,
                ..Default::default()
            },
        );
        let id = world_id(&g, "u");
        let e = w
            .entities
            .iter_mut()
            .find(|e| e.id == id)
            .expect("英雄在场");
        e.ability_cds.push((ALRN, 27));
        e.ability_cds.push((AMSX, 3));
    }
    let rows = g.hero_cooldowns();
    assert_eq!(rows.len(), 1, "一英雄一行");
    let r = &rows[0];
    assert_eq!(r.slot, 0);
    assert_eq!(r.hero, world_id(&g, "u"));
    assert!(
        r.entries.contains(&(ALRN, 27, 54)),
        "册 1 级连接画像总 54：{:?}",
        r.entries
    );
    assert!(
        r.entries.contains(&(AMSX, 3, 0)),
        "进册无画像如实 0：{:?}",
        r.entries
    );
}

/// 无冷却英雄出**空 entries 行**（不是无行）——「英雄在场但没在冷却」
/// 与「没有英雄」是两回事：前者要发空表清客户端遮罩，后者不出行
#[test]
fn idle_hero_yields_empty_entries_row() {
    let mut g = cooldown_game();
    g.call("main").expect("main");
    let rows = g.hero_cooldowns();
    assert_eq!(rows.len(), 1, "英雄在场即出行");
    assert!(rows[0].entries.is_empty(), "无冷却 = 空 entries");
}
