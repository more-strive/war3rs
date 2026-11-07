//! 玩家资源提取（W5 资源下行数据链）：VM 记账 → `player_resources` 行。
//!
//! 本文件证明的是**提取面**（全槽出行/含 0 槽/写侧合成观测）——四元
//! 真值由 w3jassvm 的 players 域测试锁（`player_resources_quad_readback`），
//! 泵侧变更检测由 w3server 的 session 测试锁，三层各管一段。

use crate::ScriptedGame;
use w3jassvm::Interp;
use w3sim::{Arena, World};

const SRC: &str = r#"
constant native ConvertPlayerState takes integer i returns playerstate
native SetPlayerState takes player whichPlayer, playerstate whichPlayerState, integer value returns nothing
native Player takes integer number returns player
globals
playerstate PS_GOLD = null
playerstate PS_LUMBER = null
endglobals
function main takes nothing returns nothing
    set PS_GOLD = ConvertPlayerState(1)
    set PS_LUMBER = ConvertPlayerState(2)
    call SetPlayerState(Player(3), PS_GOLD, 875)
    call SetPlayerState(Player(3), PS_LUMBER, 5000)
endfunction
"#;

fn game() -> ScriptedGame<'static> {
    let program = w3jass::parse(SRC).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().expect("全局初始化");
    vm.call("main").expect("main");
    ScriptedGame::new(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
    )
}

/// 全槽出行：写过的槽带真值、未写槽全 0 也在场（资源栏 tick 0 语义——
/// 与 hero_panels「有英雄才出条目」的语义差是本面的立身之本），
/// 行数 = PLAYER_SLOTS（确定性）
#[test]
fn rows_cover_all_slots_including_zero() {
    let g = game();
    let rows = g.player_resources();
    assert_eq!(rows.len(), w3jassvm::interp::PLAYER_SLOTS);
    let slot3 = rows.iter().find(|r| r.slot == 3).expect("槽 3 出行");
    assert_eq!(
        (slot3.gold, slot3.lumber, slot3.food_used, slot3.food_cap),
        (875, 5000, 0, 0),
        "写侧真值合成（金/木写入、粮族未写默认 0）"
    );
    let slot0 = rows.iter().find(|r| r.slot == 0).expect("槽 0 出行");
    assert_eq!(
        (slot0.gold, slot0.lumber, slot0.food_used, slot0.food_cap),
        (0, 0, 0, 0),
        "未写槽全 0 也在场"
    );
    // 槽序确定（泵侧逐玩家对拍依赖行序稳定）
    let slots: Vec<u8> = rows.iter().map(|r| r.slot).collect();
    assert!(slots.windows(2).all(|w| w[0] < w[1]), "槽升序");
}
