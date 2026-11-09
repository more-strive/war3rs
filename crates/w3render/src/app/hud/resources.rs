//! HUD 资源栏（S6-W5 客户端半边，第二百八十八刀）：右上金/木/粮行。
//!
//! 数据源 [`ClientView::resources`]（第二百八十七刀 `PlayerResources`
//! 按玩家定向下行）——缺席（观战位 / 未收到 / 合成局）整行隐藏，不占
//! 位。图标由 ConsoleSkin 供给；几何优先采用宿主加载的 ResourceBar.fdf。
//!
//! 文本全 ASCII（app/sync.rs 同规：默认字体无 CJK 字形）。

use bevy::prelude::*;

use w3proto::PlayerResources;

use crate::app::layout;

use super::Viewer;

/// 资源行根：可见性 = 有无数据（观战/未收到隐藏；子节点继承父可见性）
#[derive(Component)]
pub(crate) struct ResourceBar;

/// 金数额（金色文本）
#[derive(Component, Default)]
pub(crate) struct GoldText;

/// 木数额（木绿文本）
#[derive(Component, Default)]
pub(crate) struct LumberText;

/// 用粮/粮仓（白文本，`用/仓` 自释义）
#[derive(Component, Default)]
pub(crate) struct FoodText;

/// 三额公共标记（合并刷新查询的范围圈定——bevy 的访问检查按组件不按
/// 原型：三条 `&mut Text` 正过滤查询无法证明互斥，同系统即 B0001
/// 〔实窗首帧 init 爆，单测各查各的 World 抓不到——话报刀前车〕）
#[derive(Component)]
pub(crate) struct AmountText;

/// 资源单元背景，用于形成原版顶部资源条的分隔区。
#[derive(Component, Clone, Copy)]
pub(crate) struct ResourceIcon(pub(crate) usize);

/// 三额文本（纯函数：刷新系统与测试共用；负金如实显示——287 刀编解码
/// 层不猜钳制的口径延续到显示层）
pub(crate) fn resource_texts(r: &PlayerResources) -> (String, String, String) {
    (
        r.gold.to_string(),
        r.lumber.to_string(),
        format!("{}/{}", r.food_used, r.food_cap),
    )
}

/// 生成资源行：FDF 控制框内几何；根框贴顶/距右位置仍待引擎证据。
pub(crate) fn spawn_resource_bar(
    commands: &mut Commands,
    definition: Option<&w3formats::fdf::layout::ResourceBarLayout>,
) {
    let size = definition.map_or([0.33828125, 0.0218], |l| l.size);
    commands
        .spawn((
            ResourceBar,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                right: layout::x(0.032),
                flex_direction: FlexDirection::Row,
                width: layout::x(size[0]),
                height: layout::y(size[1]),
                border: UiRect::ZERO,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::srgba(0.66, 0.52, 0.28, 0.92)),
        ))
        .with_children(|bar| {
            resource_cell::<GoldText>(bar, 0, definition);
            resource_cell::<LumberText>(bar, 1, definition);
            resource_cell::<FoodText>(bar, 2, definition);
        });
}

// ResourceBarFrame FDF: right-aligned amounts, room for icons and upkeep.
fn resource_cell<T: Component + Default>(
    parent: &mut ChildSpawnerCommands,
    index: usize,
    definition: Option<&w3formats::fdf::layout::ResourceBarLayout>,
) {
    let file = ["GoldIcon", "LumberIcon", "SupplyIcon"][index];
    let cell = definition.and_then(|l| l.cells.iter().find(|c| c.icon_file == file));
    let icon_offset = cell.map_or(
        [
            [0.0, -0.003125],
            [0.0859375, -0.003125],
            [0.17265625, -0.003125],
        ][index],
        |c| c.icon_offset,
    );
    let text_right = cell.map_or([0.26484375, 0.178125, 0.09140625][index], |c| c.text_right);
    let text_top = cell.map_or(0.003125, |c| c.text_top);
    let icon_size = definition.map_or([0.01640625; 2], |l| l.icon_size);
    let text_height = definition.map_or(0.01640625, |l| l.text_height);
    parent.spawn((
        ResourceIcon(index),
        ImageNode::default(),
        Node {
            position_type: PositionType::Absolute,
            left: layout::x(icon_offset[0]),
            top: layout::y(-icon_offset[1]),
            width: layout::x(icon_size[0]),
            height: layout::y(icon_size[1]),
            ..default()
        },
    ));
    parent.spawn((
        T::default(),
        AmountText,
        Node {
            position_type: PositionType::Absolute,
            right: layout::x(text_right),
            top: layout::y(text_top),
            width: layout::x(0.075),
            height: layout::y(text_height),
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: FontSize::Vh(layout::y_pct(0.01)),
            ..default()
        },
        TextLayout::justify(Justify::Right),
        TextColor(Color::WHITE),
    ));
}
/// 逐帧刷新：`ClientView.resources` 在场 → 三额入文本 + 整行可见；
/// 缺席 → 隐藏（保留节点，重连/进局零重建）。三额走**单条合并查询**
/// （`AmountText` 圈定 + Option 标记判别归属）——同系统多条
/// `&mut Text` 是 B0001（bevy 按组件计访问冲突，正过滤证明不了互斥；
/// 本系统即首炸点，实窗冒烟定案后修正案）
/// 三额合并查询项（B0001 修正案的类型别名——单条查询 + Option 标记
/// 判别归属；独立别名防 clippy type_complexity 挡 window 档门禁）
type AmountQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Option<&'static GoldText>,
        Option<&'static LumberText>,
        Option<&'static FoodText>,
    ),
    With<AmountText>,
>;

pub(crate) fn refresh_resources(
    viewer: NonSend<Viewer>,
    mut bar_q: Query<&mut Visibility, With<ResourceBar>>,
    mut texts: AmountQuery,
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
    for (mut t, is_gold, is_lumber, is_food) in texts.iter_mut() {
        if is_gold.is_some() {
            t.0 = gold.clone();
        } else if is_lumber.is_some() {
            t.0 = lumber.clone();
        } else if is_food.is_some() {
            t.0 = food.clone();
        }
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
            spawn_resource_bar(&mut commands, None);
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

    #[test]
    fn supplied_resource_geometry_binds_by_name_after_reordering() {
        use w3formats::fdf::layout::{ResourceBarLayout, ResourceCellLayout};
        let definition = ResourceBarLayout {
            size: [0.4, 0.04],
            icon_size: [0.02, 0.025],
            text_height: 0.03,
            cells: vec![
                ResourceCellLayout {
                    icon_offset: [0.2, -0.008],
                    text_right: 0.05,
                    text_top: 0.009,
                    icon_file: "SupplyIcon".into(),
                    text_name: "ResourceBarSupplyText".into(),
                },
                ResourceCellLayout {
                    icon_offset: [0.01, -0.006],
                    text_right: 0.28,
                    text_top: 0.007,
                    icon_file: "GoldIcon".into(),
                    text_name: "ResourceBarGoldText".into(),
                },
                ResourceCellLayout {
                    icon_offset: [0.1, -0.004],
                    text_right: 0.17,
                    text_top: 0.005,
                    icon_file: "LumberIcon".into(),
                    text_name: "ResourceBarLumberText".into(),
                },
            ],
            upkeep_text_right: Some(0.003),
        };
        let mut world = World::new();
        spawn_resource_bar(&mut world.commands(), Some(&definition));
        world.flush();
        let root = world
            .query_filtered::<&Node, With<ResourceBar>>()
            .single(&world)
            .unwrap();
        assert_eq!(root.width, layout::x(0.4));
        assert_eq!(root.height, layout::y(0.04));
        for (icon, node) in world.query::<(&ResourceIcon, &Node)>().iter(&world) {
            let file = ["GoldIcon", "LumberIcon", "SupplyIcon"][icon.0];
            let cell = definition
                .cells
                .iter()
                .find(|c| c.icon_file == file)
                .unwrap();
            assert_eq!(node.left, layout::x(cell.icon_offset[0]));
            assert_eq!(node.top, layout::y(-cell.icon_offset[1]));
            assert_eq!(node.width, layout::x(0.02));
            assert_eq!(node.height, layout::y(0.025));
        }
        let gold = world
            .query_filtered::<&Node, With<GoldText>>()
            .single(&world)
            .unwrap();
        assert_eq!(gold.right, layout::x(0.28));
        assert_eq!(gold.top, layout::y(0.007));
        assert_eq!(gold.height, layout::y(0.03));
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
