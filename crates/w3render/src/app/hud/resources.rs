//! HUD 资源栏（S6-W5 客户端半边，第二百八十八刀）：右上金/木/粮行。
//!
//! 数据源 [`ClientView::resources`]（第二百八十七刀 `PlayerResources`
//! 按玩家定向下行）——缺席（观战位 / 未收到 / 合成局）整行隐藏，不占
//! 位。v1 是文本行：原版的金币/木材/面包图标与字体观感记余量（资源
//! 图标 BLP 供给链与 CJK 字体同档，归后续资产刀）。
//!
//! 文本全 ASCII（app/sync.rs 同规：默认字体无 CJK 字形）。

use bevy::prelude::*;

use w3proto::PlayerResources;

use super::Viewer;

/// 资源行根：可见性 = 有无数据（观战/未收到隐藏；子节点继承父可见性）
#[derive(Component)]
pub(crate) struct ResourceBar;

/// 金数额（金色文本）
#[derive(Component)]
pub(crate) struct GoldText;

/// 木数额（木绿文本）
#[derive(Component)]
pub(crate) struct LumberText;

/// 用粮/粮仓（白文本，`用/仓` 自释义）
#[derive(Component)]
pub(crate) struct FoodText;

/// 三额文本（纯函数：刷新系统与测试共用；负金如实显示——287 刀编解码
/// 层不猜钳制的口径延续到显示层）
pub(crate) fn resource_texts(r: &PlayerResources) -> (String, String, String) {
    (
        r.gold.to_string(),
        r.lumber.to_string(),
        format!("{}/{}", r.food_used, r.food_cap),
    )
}

/// 生成资源行：右上、横排三额。原版资源条在右上小地图上方——同一
/// 锚位（`top`/`right` 绝对定位），行高独立于底部命令栏
pub(crate) fn spawn_resource_bar(commands: &mut Commands) {
    commands
        .spawn((
            ResourceBar,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                right: Val::Px(8.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(14.0),
                padding: UiRect::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.60)),
        ))
        .with_children(|bar| {
            bar.spawn((
                GoldText,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                // 金色（原版金币数字的暖黄）
                TextColor(Color::srgb(0.98, 0.85, 0.35)),
            ));
            bar.spawn((
                LumberText,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                // 木绿（原版木材数字的偏冷绿）
                TextColor(Color::srgb(0.55, 0.85, 0.45)),
            ));
            bar.spawn((
                FoodText,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.90, 0.88)),
            ));
        });
}

/// 逐帧刷新：`ClientView.resources` 在场 → 三额入文本 + 整行可见；
/// 缺席 → 隐藏（保留节点，重连/进局零重建）。三个文本查询是互斥的
/// 标记组件（各实体恰挂一个），同系统无 B0001 风险
pub(crate) fn refresh_resources(
    viewer: NonSend<Viewer>,
    mut bar_q: Query<&mut Visibility, With<ResourceBar>>,
    mut gold_q: Query<&mut Text, With<GoldText>>,
    mut lumber_q: Query<&mut Text, With<LumberText>>,
    mut food_q: Query<&mut Text, With<FoodText>>,
) {
    let Ok(mut bar) = bar_q.single_mut() else {
        return;
    };
    let Some(r) = viewer.view.resources else {
        *bar = Visibility::Hidden;
        return;
    };
    *bar = Visibility::Visible;
    let (gold, lumber, food) = resource_texts(&r);
    if let Ok(mut t) = gold_q.single_mut() {
        t.0 = gold;
    }
    if let Ok(mut t) = lumber_q.single_mut() {
        t.0 = lumber;
    }
    if let Ok(mut t) = food_q.single_mut() {
        t.0 = food;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 布线锁：一次生成恰一行（隐藏起步——数据未到不占位）+ 三额文本
    /// 各一。空 World + `World::flush` 应用命令（headless 无布局系统；
    /// 实体位序是内部细节不锁序——hud.rs 同款纪律）
    #[test]
    fn resource_bar_spawns_hidden_with_three_amounts() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_resource_bar(&mut commands);
        }
        world.flush();
        assert_eq!(world.query::<&ResourceBar>().iter(&world).count(), 1);
        let hidden = world
            .query::<(&ResourceBar, &Visibility)>()
            .iter(&world)
            .filter(|(_, v)| **v == Visibility::Hidden)
            .count();
        assert_eq!(hidden, 1, "数据未到整行隐藏");
        assert_eq!(world.query::<&GoldText>().iter(&world).count(), 1);
        assert_eq!(world.query::<&LumberText>().iter(&world).count(), 1);
        assert_eq!(world.query::<&FoodText>().iter(&world).count(), 1);
    }

    /// 三额文本格式：正数直显、粮自释义 `用/仓`、负金如实（287 负值
    /// 环回的显示侧对齐）、全 ASCII（默认字体无 CJK 字形）
    #[test]
    fn resource_texts_format_ascii_and_negative() {
        let r = PlayerResources {
            gold: 875,
            lumber: 5000,
            food_used: 5,
            food_cap: 10,
        };
        assert_eq!(
            resource_texts(&r),
            ("875".to_string(), "5000".to_string(), "5/10".to_string())
        );
        let neg = PlayerResources {
            gold: -25,
            ..Default::default()
        };
        let (g, l, f) = resource_texts(&neg);
        assert_eq!((g.as_str(), l.as_str(), f.as_str()), ("-25", "0", "0/0"));
        assert!(g.is_ascii() && l.is_ascii() && f.is_ascii());
    }
}
