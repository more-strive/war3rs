use super::*;

#[test]
fn hero_bar_ratio_is_bounded_and_handles_zero_max() {
    assert_eq!(ratio(50, 100), 0.5);
    assert_eq!(ratio(200, 100), 1.0);
    assert_eq!(ratio(-10, 100), 0.0);
    assert_eq!(ratio(10, 0), 0.0);
}

/// S4 点击面布线锁：命令栏一次生成后恰 10 个 HudSlot（4 技能 + 6 物品），
/// 十个热键位身份恰各出现一次（点击路由按它归位热键）。空 World +
/// `World::flush` 应用命令——headless 无布局系统参与。不锁实体序：
/// bevy 0.19 实体 bits 序与 spawn 序相反（实证），位序是内部实现细节
#[test]
fn portrait_box_has_hidden_icon_layer() {
    // S4 余量（头像真图）布线锁：头像框内恰一个图标层，初始隐藏
    // （rawcodes 旁路 + 探针解出才点亮）；框本体照旧（阵营色块回退面）
    let mut world = bevy::ecs::world::World::new();
    {
        let mut commands = world.commands();
        spawn_command_bar(&mut commands);
    }
    world.flush();
    let n = world.query::<&PortraitIcon>().iter(&world).count();
    assert_eq!(n, 1, "恰一个头像图标层");
    let hidden = world
        .query::<(&PortraitIcon, &Visibility)>()
        .iter(&world)
        .filter(|(_, v)| **v == Visibility::Hidden)
        .count();
    assert_eq!(hidden, 1, "初始隐藏");
    assert_eq!(world.query::<&PortraitBox>().iter(&world).count(), 1);
}

#[test]
fn hud_slots_cover_all_hotkey_positions() {
    let mut world = bevy::ecs::world::World::new();
    {
        let mut commands = world.commands();
        spawn_command_bar(&mut commands);
    }
    world.flush();
    let mut keys: Vec<(u8, u8)> = world
        .query::<&HudSlot>()
        .iter(&world)
        .map(|s| match s.0 {
            HudKey::Ability(i) => (0, i),
            HudKey::Item(i) => (1, i),
        })
        .collect();
    assert_eq!(keys.len(), 10, "4 技能格 + 6 物品格");
    keys.sort_unstable();
    let want: Vec<(u8, u8)> = (0..4u8)
        .map(|i| (0, i))
        .chain((0..6u8).map(|i| (1, i)))
        .collect();
    assert_eq!(keys, want, "HudSlot 身份应恰为 QWER×4 + 1-6×6 各一次");
}

#[test]
fn stats_line_is_compact_and_ascii() {
    assert_eq!(stats_line((18, 24, 15)), "S 18 A 24 I 15");
    assert_eq!(stats_line((0, 0, 0)), "S 0 A 0 I 0");
    assert!(stats_line((1, 2, 3)).is_ascii());
}

#[test]
fn link_note_text_is_ascii_and_stable() {
    assert_eq!(LinkNote::Connecting.text(), "link: connecting...");
    assert_eq!(LinkNote::Online.text(), "link: online");
    assert_eq!(
        LinkNote::Reconnecting(3).text(),
        "link: reconnecting (try 3)"
    );
    assert_eq!(LinkNote::Abandoned.text(), "link: LOST");
    // 全 ASCII（默认字体无 CJK 字形，写中文会渲染成豆腐块）
    for n in [
        LinkNote::Connecting,
        LinkNote::Online,
        LinkNote::Reconnecting(12),
        LinkNote::Abandoned,
    ] {
        assert!(n.text().is_ascii(), "{:?}", n.text());
    }
}
