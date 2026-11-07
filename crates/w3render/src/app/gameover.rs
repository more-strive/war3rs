//! 结束画面 v1（S6-W6a）：GameOver 到达后的全屏结算遮罩——原版终局
//! 的「谁赢了」时刻。v1 文本面（scoreboard 同构：spawn 一次常驻 +
//! 逐帧刷新显隐 + 纯函数可测）；原版胜负面板图/继续观战按钮归余量
//! （BLP 资产与交互面，与 CJK 字体同档资产刀）。
//!
//! 分层：[`winner_title`] 纯函数（窗口侧与测试共用）；面板显隐在
//! [`refresh_game_over`]（`view.winner` 在场 → 显示；缺席/观战未到
//! → 隐藏不占交互）。**Esc 退出径**在 `input.rs`（game_over 在场时
//! 直退——终局后商店面板先关分支无意义）。

use bevy::prelude::*;

use super::Viewer;

/// 终局遮罩根节点（全局恰一个，布线锁钉死）
#[derive(Component)]
pub(crate) struct GameOverPanel;

/// 队伍名（与 HUD 第一行 side() 同源口径：0 西 / 其余东）
pub(crate) fn side_name(team: u8) -> &'static str {
    if team == 0 {
        "West"
    } else {
        "East"
    }
}

/// 胜负标题（纯函数）：`{West/East} wins`——HUD 行同文案放大版
pub(crate) fn winner_title(winner: u8) -> String {
    format!("{} wins", side_name(winner))
}

/// 生成终局面板（setup 一次；初始隐藏、全屏居中三层：遮罩/标题/副行）
pub(super) fn spawn_game_over_panel(mut commands: Commands) {
    commands
        .spawn((
            GameOverPanel,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(0.0),
                top: Val::Percent(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            GlobalZIndex(50),
        ))
        .with_children(|panel| {
            panel.spawn((
                GameOverTitle,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(44.0),
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.90, 0.62)),
            ));
            panel.spawn((
                GameOverHint,
                Text::new("Press Esc to exit"),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgba(0.85, 0.85, 0.80, 0.75)),
            ));
        });
}

/// 标题（布线锁/刷新双用标记）
#[derive(Component)]
pub(crate) struct GameOverTitle;

/// 副行（Esc 提示）
#[derive(Component)]
pub(crate) struct GameOverHint;

/// 逐帧刷新：winner 在场 → 显示 + 填标题；缺席 → 隐藏
#[allow(clippy::type_complexity)]
pub(super) fn refresh_game_over(
    viewer: NonSend<Viewer>,
    mut panel_q: Query<&mut Node, With<GameOverPanel>>,
    mut title_q: Query<&mut Text, With<GameOverTitle>>,
) {
    let over = viewer.view.winner;
    if let Ok(mut n) = panel_q.single_mut() {
        n.display = if over.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let (Ok(mut text), Some(w)) = (title_q.single_mut(), over) {
        text.0 = winner_title(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winner_title_sides_and_ascii() {
        assert_eq!(winner_title(0), "West wins");
        assert_eq!(winner_title(1), "East wins");
        assert_eq!(winner_title(3), "East wins", "非 0 队一律东（HUD 同口径）");
        for w in [0u8, 1, 3] {
            assert!(winner_title(w).is_ascii(), "{}", winner_title(w));
        }
    }

    #[test]
    fn game_over_panel_spawn_is_single_hidden() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_game_over_panel(commands.reborrow());
        }
        world.flush();
        let mut q = world.query::<(&GameOverPanel, &mut Node)>();
        let mut found = q.iter_mut(&mut world);
        let (_, node) = found.next().expect("恰一个 GameOverPanel");
        assert!(found.next().is_none(), "全局唯一");
        assert_eq!(node.display, Display::None, "初始隐藏");
        assert_eq!(node.width, Val::Percent(100.0), "全屏遮罩");
        assert_eq!(node.height, Val::Percent(100.0));
    }

    #[test]
    fn game_over_children_are_title_plus_hint() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_game_over_panel(commands.reborrow());
        }
        world.flush();
        assert_eq!(
            world.query::<&GameOverTitle>().iter(&world).count(),
            1,
            "恰一标题"
        );
        assert_eq!(
            world.query::<&GameOverHint>().iter(&world).count(),
            1,
            "恰一副行"
        );
    }
}
