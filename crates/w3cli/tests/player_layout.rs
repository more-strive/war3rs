//! 网络座位边界（4/5）与地图原生编号（5/7）不得混用；电脑没有可冒领的座位。
use std::sync::{Arc, Mutex};
use w3server::{Match, Pump};
use w3sim::{Arena, Order, SimEvent, World};

struct ScriptPump(w3bridge::ScriptedGame<'static>);
impl Pump for ScriptPump {
    fn pump(&mut self, _: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        self.0.step().unwrap();
        self.0.take_step_events()
    }
}

#[test]
fn ten_network_seats_command_only_their_native_players_units() {
    let p = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
function main takes nothing returns nothing
    local integer i = 0
    loop
        exitwhen i >= 16
        call CreateUnit(Player(i), 'hfoo', 128.0 + i * 16.0, 128.0, 0.0)
        set i = i + 1
    endloop
endfunction
"#,
    )
    .unwrap();
    let programs = Box::leak(Box::new(vec![p]));
    let mut vm = w3jassvm::Interp::new();
    vm.load(programs);
    vm.init_globals().unwrap();
    let mut catalog = w3objdata::UnitCatalog::default();
    catalog.units.insert(
        *b"hfoo",
        w3objdata::UnitData {
            max_life: 1000.0,
            move_speed: 270.0,
            ..Default::default()
        },
    );
    let layout = w3cli::serve::dota_player_layout();
    let mut game = w3bridge::ScriptedGame::with_unit_data_and_layout(
        vm,
        World::empty(Arena::from_cells(32, 32, vec![1; 32 * 32])),
        None,
        catalog,
        layout,
    );
    game.call("main").unwrap();
    let ids: Vec<_> = game.world().entities.iter().map(|e| e.id).collect();
    let handle = game.world_handle();
    let mut m = Match::new_scripted(handle, Box::new(ScriptPump(game)));
    let order = |id| Order::Move {
        unit: id,
        x: 512.0,
        y: 512.0,
    };
    for player in 0..10 {
        let native = layout.native(player).unwrap() as usize;
        assert!(
            m.submit(player, &[order(ids[native])]).is_empty(),
            "seat {player} / native {native}"
        );
        let other = layout.native((player + 1) % 10).unwrap() as usize;
        assert!(!m.submit(player, &[order(ids[other])]).is_empty());
        assert!(
            !m.submit(player, &[order(ids[0])]).is_empty(),
            "近卫电脑不可被认领"
        );
        assert!(
            !m.submit(player, &[order(ids[6])]).is_empty(),
            "天灾电脑不可被认领"
        );
    }
    m.tick();
    assert!(m.take_apply_errors().is_empty());
    assert_eq!(m.replay().len(), 10);
    for (player, entry) in m.replay().iter().enumerate() {
        let native = layout.native(player as u8).unwrap() as usize;
        assert_eq!(entry.player, player as u8);
        assert_eq!(entry.order, order(ids[native]));
    }
}
