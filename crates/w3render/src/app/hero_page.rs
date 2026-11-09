//! 英雄属性页（S6 UI·内容半边）：三围 + 技能册简表——「tooltip 数据
//! 已全」的页面化。overlay 模式（gameover/scoreboard 同款 spawn+refresh）；
//! v1 临时入口 = O 键 toggle（原版路径=点头像，挂 HUD 布局窗落库后的
//! 入口半边刀）；攻击力/护甲无下行记余量（三围/技能册/学技余量先行）。

use bevy::prelude::*;

use super::Viewer;

/// 面板行数上界（协议技能册上界 [`w3proto::PANEL_ABILITY_CAP`] 对齐）
pub(crate) const MAX_ROWS: usize = 16;

/// 属性页数据聚合（纯函数）：标题行 = 三围合成值 + 学技余量；技能行 =
/// 册添加序逐条（面板等级，名取 [`w3proto::AbilityTextEntry`]——
/// 逐级文案键 (code, level) 缺席回退 (code, 1)〔未学技显示 1 级文案〕，
/// 再缺席回退 4CC hex〔238 前行为〕）
pub(crate) fn hero_page_lines(
    panel: &w3proto::HeroPanel,
    texts: &std::collections::BTreeMap<(i32, u8), w3proto::AbilityTextEntry>,
) -> (String, Vec<String>) {
    let (s, a, i) = panel.stats;
    let title = format!(
        "力量 {s} · 敏捷 {a} · 智力 {i}    学技余量 {}",
        panel.skill_points
    );
    let name_of = |code: i32, level: u8| {
        texts
            .get(&(code, level))
            .or_else(|| texts.get(&(code, 1)))
            .map(|e| e.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("{:08x}", code as u32))
    };
    let rows = panel
        .abilities
        .iter()
        .map(|&(code, level)| {
            if level == 0 {
                format!("—    {}", name_of(code, 0))
            } else {
                format!("Lv{level:<3}{}", name_of(code, level))
            }
        })
        .collect();
    (title, rows)
}

// —— 组件标记 ————————————————————————————————————————

#[derive(Component)]
pub(crate) struct HeroPagePanel;

#[derive(Component)]
pub(crate) struct HeroPageTitle;

#[derive(Component)]
pub(crate) struct HeroPageRowText(pub usize);

/// 生成面板（setup 一次；初始隐藏、屏幕左中——不挡中央战况）
pub(crate) fn spawn_hero_page_panel(commands: &mut Commands) {
    commands
        .spawn((
            HeroPagePanel,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                top: Val::Percent(30.0),
                width: Val::Px(300.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.5)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.93)),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.42, 0.9)),
        ))
        .with_children(|panel| {
            panel.spawn((
                HeroPageTitle,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.88, 0.65)),
            ));
            for i in 0..MAX_ROWS {
                panel.spawn((
                    HeroPageRowText(i),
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

/// 逐帧刷新：O 键开且面板在（自家英雄面板）→ 显示 + 填行；否则隐藏
#[allow(clippy::type_complexity)]
pub(super) fn refresh_hero_page(
    viewer: NonSend<Viewer>,
    mut panel_q: Query<&mut Node, With<HeroPagePanel>>,
    mut title_q: Query<&mut Text, (With<HeroPageTitle>, Without<HeroPageRowText>)>,
    mut row_q: Query<(&HeroPageRowText, &mut Text), Without<HeroPageTitle>>,
) {
    let page = viewer
        .view
        .panel
        .as_ref()
        .filter(|_| viewer.hero_page_open)
        .map(|p| hero_page_lines(p, &viewer.view.ability_texts));
    if let Ok(mut n) = panel_q.single_mut() {
        n.display = if page.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    let Some((title, rows)) = page else { return };
    if let Ok(mut t) = title_q.single_mut() {
        t.0 = title;
    }
    for (marker, mut t) in row_q.iter_mut() {
        t.0 = rows.get(marker.0).cloned().unwrap_or_default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::AbilityTextEntry;

    fn texts(pairs: &[(i32, u8, &str)]) -> std::collections::BTreeMap<(i32, u8), AbilityTextEntry> {
        pairs
            .iter()
            .map(|&(c, l, n)| {
                (
                    (c, l),
                    AbilityTextEntry {
                        code: c,
                        level: l,
                        name: n.to_string(),
                        ..Default::default()
                    },
                )
            })
            .collect()
    }

    /// 册序逐行、未学技 1 级文案回退、空名回退 4CC（238 前行为）
    #[test]
    fn hero_page_lines_cover_panel_and_fallbacks() {
        let panel = w3proto::HeroPanel {
            hero: 1,
            skill_points: 2,
            // 添加序：已学 2 级锤 / 未学 / 册内无文本技
            abilities: vec![(0x4142_4344, 2), (0x4145_4647, 0), (0x5145_5253, 1)],
            items: vec![],
            stats: (18, 24, 15),
            mana_costs: vec![],
            // 尾追四件（333 数据半边）默认档——消费归属性页后续刀
            ..Default::default()
        };
        let texts = texts(&[
            (0x4142_4344, 2, "风暴之锤"),
            (0x4145_4647, 1, "重击"), // 未学技的 1 级文案
        ]);
        let (title, rows) = hero_page_lines(&panel, &texts);
        assert!(title.contains("力量 18") && title.contains("学技余量 2"));
        assert_eq!(rows.len(), 3, "册序逐条");
        assert_eq!(rows[0], "Lv2  风暴之锤");
        assert_eq!(rows[1], "—    重击", "未学技回退 1 级文案");
        assert_eq!(rows[2], "Lv1  51455253", "无文本回退 4CC hex");
    }
}
