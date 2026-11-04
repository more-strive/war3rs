//! ADR-0010 组装闭环（第八十四刀）：脚本世界经 `Pump` 注入 `Match`——
//! 一拍由 `ScriptedGame` 的脚本泵推进（VM 时钟 + 世界 + 三路回灌），
//! `Match` 负责命令受理/迷雾投影/文件流。组装层（w3cli serve --map）
//! 的 `ScriptedPump` 与 `Match::new_scripted` 在此锁定契约。

use std::sync::{Arc, Mutex};

use w3bridge::ScriptedGame;
use w3proto::GameEvent;
use w3server::{Match, Pump};
use w3sim::{Arena, SimEvent, World};

/// 组装层的脚本泵：一拍 = `ScriptedGame::step`（内部完成时钟/世界/死亡/
/// buff/相位回灌），事件经 `take_step_events` 交回 Match 投影
struct ScriptedPump {
    game: ScriptedGame<'static>,
}

impl Pump for ScriptedPump {
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        self.game.step().expect("脚本泵执行");
        self.game.take_step_events()
    }
}

#[test]
fn scripted_world_pumps_through_match() {
    // 合成脚本：militia a 对 b 下手（b 血量被 UnitData 压到一击可杀）
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native IssueTargetOrder takes unit u, string o, widget t returns boolean
globals
unit a
unit b
boolean ordered = false
endglobals
function main takes nothing returns nothing
set a = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
set b = CreateUnit(Player(5), 'hpea', 160.0, 128.0, 0.0)
set ordered = IssueTargetOrder(a, "attack", b)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = w3jassvm::Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    // 单位定义抄 backend fixture 数值（射程/移速/伤害/视野全非零——
    // 全零定义会追不上且击杀事件被迷雾滤掉）
    let mut catalog = w3objdata::UnitCatalog::default();
    catalog.units.insert(
        *b"hfoo",
        w3objdata::UnitData {
            max_life: 420.0,
            move_speed: 270.0,
            armor: 0.0,
            damage_base: 12.0,
            damage_dice: 1.0,
            damage_sides: 2.0,
            attack_range: 90.0,
            attack_interval: 1.35,
            day_vision: 1400.0,
            night_vision: 800.0,
            ..Default::default()
        },
    );
    catalog.units.insert(
        *b"hpea",
        w3objdata::UnitData {
            max_life: 10.0, // 一击必杀（fixture 伤害 ~13）
            day_vision: 1400.0,
            attack_range: 90.0,
            ..Default::default()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    assert!(
        matches!(
            game.vm().global("ordered"),
            Some(w3jassvm::Value::Bool(true))
        ),
        "攻击令应落到世界"
    );

    // 组装：同一世界实例 + 脚本泵
    let world = game.world_handle();
    let mut m = Match::new_scripted(world, Box::new(ScriptedPump { game }));

    // 泵 120 拍：世界由脚本泵推进，Match 做投影
    let mut died: Vec<(u32, Option<u32>)> = Vec::new();
    for _ in 0..120 {
        m.tick();
        for msg in m.drain(0) {
            let events = match msg {
                w3proto::ServerMsg::Snapshot(s) => s.events,
                w3proto::ServerMsg::Delta(d) => d.events,
                _ => continue,
            };
            for ev in events {
                if let GameEvent::Died { unit, killer } = ev {
                    died.push((unit, killer));
                }
            }
        }
    }
    // 断言一：世界确由脚本泵推进（Match 不直接 step 世界）
    assert_eq!(m.world().tick, 120, "世界 tick = 拍数（脚本泵供数）");
    // 断言二：脚本世界的击杀经投影链到达客户端事件流
    assert!(
        died.iter().any(|(u, k)| *u == 2 && *k == Some(1)),
        "脚本世界击杀应以 Died 事件下发（b=2 被 a=1 击杀），实际 {died:?}"
    );
}
