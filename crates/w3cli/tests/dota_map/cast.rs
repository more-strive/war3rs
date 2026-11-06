//! 已学技能的真人施法命令真图验收（接 206 学技链余量①）。

use super::{load_bridged_game_with_abilities, MAP};
use w3sim::Order;

const ABILITY: i32 = i32::from_be_bytes(*b"AHbz");

#[test]
#[ignore = "已学技能真图施法 e2e（release ~1min；进场 + 学技 + Cast 泵回灌）"]
fn dota_real_player_casts_a_learned_skill() {
    let Some(mut game) = load_bridged_game_with_abilities() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    game.call("config").expect("config");
    game.call("main").expect("main");
    game.step().expect("聊天注册预热 1");
    game.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = game.player_layout().native(player).expect("原生玩家槽");
        game.chat(native, "-ap").expect("模式输入");
    }

    let heroes = w3cli::serve::enter_assisted_heroes(&mut game).expect("十人进场");
    let (_, hero) = heroes[0];
    let hero_world = game.vm().world_id_of(hero).expect("英雄世界映射");
    let initial_points = game.vm_mut().grant_skill_points(hero, 1);
    assert!(initial_points >= 1, "技能点={initial_points}");

    game.world()
        .apply(Order::LearnSkill {
            unit: hero_world,
            ability: ABILITY,
        })
        .expect("首学命令受理");
    game.step().expect("首学泵回灌");
    let learned_level = game.vm().ability_level(hero, ABILITY);
    assert_eq!(learned_level, 1, "技能已入册");

    let cast = Order::Cast {
        unit: hero_world,
        ability: ABILITY,
        level: u8::MAX,
        target: None,
        x: 0.0,
        y: 0.0,
    };
    let authorized = game
        .authorize_player_order(cast)
        .expect("玩家施法应从技能册推导等级");
    let Order::Cast { level, .. } = authorized else {
        unreachable!("Cast authorization preserves order kind")
    };
    assert_eq!(level, learned_level as u8, "拒绝客户端自报技能等级");

    let (x, y, mana_before) = {
        let world = game.world();
        let caster = world.entity(hero_world).expect("施法者");
        (caster.x, caster.y, caster.mana)
    };
    let Order::Cast {
        unit,
        ability,
        level,
        ..
    } = authorized
    else {
        unreachable!()
    };
    game.world()
        .apply(Order::Cast {
            unit,
            ability,
            level,
            target: None,
            x,
            y,
        })
        .expect("Cast 命令经世界五闸受理");
    for _ in 0..40 {
        game.step().expect("施法事件泵回灌");
        if game.world().entity(hero_world).expect("施法者").mana < mana_before {
            break;
        }
    }

    let mana_after = game.world().entity(hero_world).expect("施法者存活").mana;
    assert!(
        mana_after < mana_before,
        "施法应扣蓝：{mana_before} → {mana_after}"
    );
}
