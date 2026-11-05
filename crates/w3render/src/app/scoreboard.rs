//! 计分板面板（客户端壳，162 刀）：Tab 开关、按行拼格。
//!
//! 数据是服务器广播的 `ClientView.scoreboard`（脚本 multiboard 的显示态
//! 快照）——面板零推演，只把行优先的格子文本按行拼出来。默认字体非等宽，
//! 列对齐靠空格拼凑（真表格/图标归美术链余量）；行数按协议上界钳 12。

use bevy::prelude::*;

use super::Viewer;

/// 面板最多显示的行数（协议行数上限内的窗口）
pub(crate) const MAX_ROWS: usize = 12;

/// 把一行的格子拼成一行文本：按列序取 `(row, col, text)`，列间两空格。
/// 纯函数（好测）：列空洞跳过、文本原样（截断在协议侧已做）
pub(crate) fn row_line(cells: &[(u8, u8, String)], row: u8) -> String {
    let mut cols: Vec<(&u8, &String)> = cells
        .iter()
        .filter(|(r, _, t)| *r == row && !t.is_empty())
        .map(|(_, c, t)| (c, t))
        .collect();
    cols.sort_by_key(|(c, _)| **c);
    cols.iter()
        .map(|(_, t)| t.as_str())
        .collect::<Vec<_>>()
        .join("  ")
}

// —— 组件标记 ————————————————————————————————————————

#[derive(Component)]
pub(crate) struct ScoreboardPanel;

#[derive(Component)]
pub(crate) struct ScoreboardTitle;

#[derive(Component)]
pub(crate) struct ScoreboardRowText(pub usize);

/// 生成面板（setup 一次；初始隐藏、居中偏上）
pub(crate) fn spawn_scoreboard_panel(commands: &mut Commands) {
    commands
        .spawn((
            ScoreboardPanel,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(70.0),
                width: Val::Px(560.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.5)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.93)),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.42, 0.9)),
        ))
        .with_children(|panel| {
            panel.spawn((
                ScoreboardTitle,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.88, 0.65)),
            ));
            for i in 0..MAX_ROWS {
                panel.spawn((
                    ScoreboardRowText(i),
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.86, 0.86, 0.80)),
                ));
            }
        });
}

/// 逐帧刷新：Tab 开且榜存在 → 显示 + 填行；否则隐藏
#[allow(clippy::type_complexity)]
pub(super) fn refresh_scoreboard(
    viewer: NonSend<Viewer>,
    mut panel_q: Query<&mut Node, With<ScoreboardPanel>>,
    mut title_q: Query<&mut Text, (With<ScoreboardTitle>, Without<ScoreboardRowText>)>,
    mut row_q: Query<(&ScoreboardRowText, &mut Text), Without<ScoreboardTitle>>,
) {
    let board = viewer
        .view
        .scoreboard
        .as_ref()
        .filter(|_| viewer.scoreboard_open);
    if let Ok(mut n) = panel_q.single_mut() {
        n.display = if board.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    let Some(b) = board else { return };
    if let Ok(mut t) = title_q.single_mut() {
        t.0 = b.title.clone();
    }
    for (marker, mut t) in row_q.iter_mut() {
        t.0 = if (marker.0 as u8) < b.rows && marker.0 < MAX_ROWS {
            row_line(&b.cells, marker.0 as u8)
        } else {
            String::new()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_line_orders_by_column_and_skips_holes() {
        let cells = vec![
            (1, 2, "c".to_string()),
            (0, 1, "b".to_string()),
            (1, 0, "a".to_string()),
            (0, 3, "".to_string()), // 空格（协议侧只发非空，防御面）
            (2, 0, "x".to_string()),
        ];
        assert_eq!(row_line(&cells, 0), "b", "行 0 只有 col1");
        assert_eq!(row_line(&cells, 1), "a  c", "行 1 按列序拼接、列间两空格");
        assert_eq!(row_line(&cells, 2), "x");
        assert_eq!(row_line(&cells, 9), "");
    }
}
