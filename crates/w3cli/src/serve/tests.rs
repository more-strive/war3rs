//! 规范视点是地图原生玩家，计分板收件人必须转换为网络座位。
use super::*;

#[test]
fn canonical_scoreboard_routes_to_its_network_seat_and_never_to_a_computer() {
    let p = w3jass::parse(
        r#"
native CreateMultiboard takes nothing returns multiboard
native MultiboardSetTitleText takes multiboard b, string s returns nothing
native MultiboardSetRowCount takes multiboard b, integer n returns nothing
native MultiboardSetColumnCount takes multiboard b, integer n returns nothing
native MultiboardDisplay takes multiboard b, boolean s returns nothing
function main takes nothing returns nothing
    local multiboard b = CreateMultiboard()
    call MultiboardSetTitleText(b, "private")
    call MultiboardSetRowCount(b, 1)
    call MultiboardSetColumnCount(b, 1)
    call MultiboardDisplay(b, true)
endfunction
"#,
    )
    .unwrap();
    let programs = Box::leak(Box::new(vec![p]));
    for (native, recipient) in [
        (1, Some(0)),
        (5, Some(4)),
        (7, Some(5)),
        (11, Some(9)),
        (6, None),
    ] {
        let mut vm = w3jassvm::Interp::new();
        vm.load(programs);
        vm.init_globals().unwrap();
        let mut game = w3bridge::ScriptedGame::with_unit_data_and_layout(
            vm,
            World::empty(w3sim::Arena::from_cells(4, 4, vec![1; 16])),
            None,
            w3objdata::UnitCatalog::default(),
            dota_player_layout(),
        );
        game.set_local_player(native);
        game.call("main").unwrap();
        let mut pump = ScriptedPump { game };
        let boards = pump.scoreboards();
        assert_eq!(
            boards.iter().map(|(p, _)| *p).collect::<Vec<_>>(),
            recipient.into_iter().collect::<Vec<_>>()
        );
    }
}
