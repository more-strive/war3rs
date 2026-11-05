//! 昼夜时钟 e2e（昼夜时钟刀）：脚本跳钟（真图写法 SetFloatGameState 打
//! TIME_OF_DAY 槽）落世界 → 泵回灌推进 → GetTimeOfDay 读到推进中的
//! 真值——92 刀「静止于最近 Set」假设档活体化的验收件。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, World};

#[test]
fn time_of_day_jumps_flow_and_advance() {
    let program = w3jass::parse(
        r#"
native ConvertFGameState takes integer i returns fgamestate
native SetFloatGameState takes fgamestate s, real value returns nothing
native GetTimeOfDay takes nothing returns real
globals
real tod = -1.0
endglobals
function main takes nothing returns nothing
    call SetFloatGameState(ConvertFGameState(2), 12.0)
endfunction
function jump_night takes nothing returns nothing
    call SetFloatGameState(ConvertFGameState(2), 18.5)
endfunction
function probe takes nothing returns nothing
    set tod = GetTimeOfDay()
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
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    {
        let w = game.world();
        assert!((w.time_of_day - 12.0).abs() < 1e-6, "脚本跳钟落世界");
        assert!(!w.is_night(), "12:00 是昼");
    }
    // 推进 400 tick（20s = 1 游戏小时 @ 480s 日）→ 世界钟 13:00，
    // VM 槽经泵同步——GetTimeOfDay 读到的是推进值不是 Set 时的死值
    for _ in 0..400 {
        game.step().unwrap();
    }
    game.call("probe").unwrap();
    match game.vm().global("tod") {
        Some(w3jassvm::Value::Real(v)) => {
            assert!((v - 13.0).abs() < 0.01, "推进中的真值（实际 {v}）")
        }
        o => panic!("tod 应为实数：{o:?}"),
    }
    // 跳到夜里：世界 is_night 即时翻转（雾视野消费面，server 侧另锁）
    game.call("jump_night").unwrap();
    assert!(game.world().is_night(), "18.5 入夜");
}
