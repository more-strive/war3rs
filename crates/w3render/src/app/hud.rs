//! 底部命令栏（3.14 客户端 HUD v1）+ 链路状态行。
//!
//! # v1 的诚实边界
//!
//! 技能 4 格 / 物品 6 格是**占位骨架**：协议（w3proto）尚无英雄技能册与
//! 物品栏的下发面（3.3/3.4 的服务端余量），格子先把原版布局立起来，
//! 协议扩展后逐格点亮。现在栏里活的只有真实数据：自家英雄身份/HP/MP
//! （HP 自 v1；MP 自 3.14 协议扩展——`EntityState.mana/max_mana` 下行，
//! 第一百三十四刀）、阵营色、链路状态（4.1 的 [`LinkNote`] 探针）。
//!
//! HUD 文本全 ASCII（app/sync.rs 同规：默认字体无 CJK 字形）。

use bevy::prelude::*;
use bevy::ui::BorderColor;

use crate::input::HudKey;

use super::icons::{icon_bundle, refresh_slot_icons, AbilityIcon, IconCache, ItemIcon};
use super::Viewer;

/// 链路状态的 UI 语义（w3render 侧的呈现枚举）。网络语义的真身在各
/// 宿主壳（w3game 的 `LinkStatus`），壳负责映射——w3render 不依赖
/// w3net/w3game，依赖方向不可反。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkNote {
    /// 首连握手进行中
    Connecting,
    /// 连接健康
    Online,
    /// 掉线重连中（第 n 次尝试，n 从 1 起）
    Reconnecting(u32),
    /// 重连放弃，连接已死
    Abandoned,
}

impl LinkNote {
    /// HUD 短文本（ASCII）。显示层数据，纯函数好测。
    pub fn text(&self) -> String {
        match self {
            LinkNote::Connecting => "link: connecting...".to_string(),
            LinkNote::Online => "link: online".to_string(),
            LinkNote::Reconnecting(n) => format!("link: reconnecting (try {n})"),
            LinkNote::Abandoned => "link: LOST".to_string(),
        }
    }

    fn color(&self) -> Color {
        match self {
            LinkNote::Online => Color::srgb(0.62, 0.88, 0.62),
            LinkNote::Connecting | LinkNote::Reconnecting(_) => Color::srgb(0.95, 0.80, 0.35),
            LinkNote::Abandoned => Color::srgb(0.95, 0.40, 0.35),
        }
    }
}

/// 链路状态探针：宿主壳注入的"现在链路如何"读取器（轮询，任意线程安全）。
/// 未注入（如无网络的地图漫游窗）时命令栏不显示链路行。
pub type LinkProbe = std::sync::Arc<dyn Fn() -> LinkNote + Send + Sync>;

/// 命令栏高度（逻辑像素）——小地图锚在它上方，两处必须同源
pub(crate) const BAR_HEIGHT: f32 = 88.0;

/// 探针资源（`app::run` 在 `cfg.link` 存在时插入）
#[derive(Resource)]
pub(crate) struct LinkProbeRes(pub LinkProbe);

// —— 命令栏组件标记 ——————————————————————————————

/// 整条命令栏（一次性生成，不逐帧重建）
#[derive(Component)]
pub(crate) struct HudBar;

/// 自家英雄身份行
#[derive(Component)]
pub(crate) struct HeroText;

/// 自家英雄 HP 行
#[derive(Component)]
pub(crate) struct HpText;

/// 自家英雄 MP 行（3.14 协议扩展：EntityState.mana/max_mana 下行后点亮）
#[derive(Component)]
pub(crate) struct MpText;

/// 三围行（S4 数值面）：面板 stats 下行后点亮
#[derive(Component)]
pub(crate) struct StatsText;

/// 链路状态行
#[derive(Component)]
pub(crate) struct LinkText;

/// 技能格值文本（第 n 格，0..=3 = QWER）——面板下发后点亮（3.14 第二件）
#[derive(Component)]
pub(crate) struct AbilityText(pub usize);

/// 物品格值文本（第 n 格，0..=5 = 1-6）
#[derive(Component)]
pub(crate) struct ItemText(pub usize);

/// 技能/物品格本体（S4 点击面）：带热键位身份——点格 = 按其热键布防
/// （QWER/1-6 键盘路径的鼠标等价物，原版「点格=用」语义）
#[derive(Component)]
pub(crate) struct HudSlot(pub HudKey);

/// 头像框（背景色随阵营）
#[derive(Component)]
pub(crate) struct PortraitBox;

/// 头像图标层（S4 余量·头像真图）：44×44 ImageNode 铺满头像框，探针
/// 解出（`rawcodes[hero]` → units 面恒正常形）才点亮；缺席链任一环
/// （rawcode 未下行/探针缺席/查无图）保持隐藏——阵营色块回退
#[derive(Component)]
pub(crate) struct PortraitIcon;

/// 生成底部命令栏（setup 一次）。全宽贴底，内容居中；压掉旧的
/// "底部操作提示"一行文本（热键提示移进栏内右区，信息不丢）。
pub(crate) fn spawn_command_bar(commands: &mut Commands) {
    commands
        .spawn((
            HudBar,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Px(BAR_HEIGHT),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(20.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect {
                    top: Val::Px(2.0),
                    ..default()
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.86)),
            BorderColor::all(Color::srgba(0.55, 0.50, 0.38, 0.85)),
        ))
        .with_children(|bar| {
            // 左区：头像框 + 身份 + HP
            bar.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(3.0),
                width: Val::Px(150.0),
                ..default()
            })
            .with_children(|zone| {
                zone.spawn((
                    PortraitBox,
                    Node {
                        width: Val::Px(44.0),
                        height: Val::Px(44.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.78, 0.68, 0.42)),
                    BackgroundColor(Color::srgb(0.25, 0.25, 0.28)),
                ))
                .with_children(|frame| {
                    frame.spawn((
                        PortraitIcon,
                        ImageNode::default(),
                        Visibility::Hidden,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                    ));
                });
                zone.spawn((
                    HeroText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.88, 0.65)),
                ));
                zone.spawn((
                    HpText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.85, 0.85, 0.80)),
                ));
                zone.spawn((
                    MpText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    // 法力蓝（与 HP 行同形异色——原版命令栏的口径）
                    TextColor(Color::srgb(0.60, 0.72, 0.95)),
                ));
                zone.spawn((
                    StatsText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    // 三围行（S4 数值面）：暗金——低于 HP/MP 行一级
                    TextColor(Color::srgb(0.80, 0.72, 0.50)),
                ));
            });

            // 中区：技能 4 格（上行）+ 物品 6 格（下行）——占位骨架，
            // 协议有技能册/物品栏下发后逐格点亮（见模块注释）
            bar.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|slots| {
                slots.spawn(Node::default()).with_children(|row| {
                    for (i, k) in ["Q", "W", "E", "R"].iter().enumerate() {
                        slot_value(row, 46.0, k, HudKey::Ability(i as u8));
                    }
                });
                slots.spawn(Node::default()).with_children(|row| {
                    for (i, k) in ["1", "2", "3", "4", "5", "6"].iter().enumerate() {
                        slot_value(row, 30.0, k, HudKey::Item(i as u8));
                    }
                });
            });

            // 右区：链路状态 + 热键提示（顶替原底部提示行）
            bar.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(4.0),
                width: Val::Px(360.0),
                ..default()
            })
            .with_children(|zone| {
                zone.spawn((
                    LinkText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.62, 0.88, 0.62)),
                ));
                zone.spawn((
                    Text::new("A attack-move   SPC stop   F follow   ESC quit"),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.82, 0.82, 0.76, 0.65)),
                ));
            });
        });
}

/// 一个带值文本的格：边框方块 + 值文本（初值 = 热键占位，面板到达后由
/// refresh_bar 覆写成 `4CC·lv` / `4CC`——3.14 第二件的点亮口径）。
/// `key` 同时是点击命中的身份（[`HudSlot`]）——点格 = 按其热键布防
fn slot_value(parent: &mut ChildSpawnerCommands, size: f32, hotkey: &str, key: HudKey) {
    parent
        .spawn((
            HudSlot(key),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                margin: UiRect::horizontal(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.55, 0.50, 0.38, 0.7)),
            BackgroundColor(Color::srgba(0.08, 0.09, 0.11, 0.9)),
        ))
        .with_children(|slot| {
            // 图标层（美术链）：默认隐藏、解出后铺满格子点亮；查无保持隐藏，
            // 下面的值文本继续承担 4CC 占位
            match key {
                HudKey::Ability(i) => {
                    slot.spawn((AbilityIcon(usize::from(i)), icon_bundle()));
                }
                HudKey::Item(i) => {
                    slot.spawn((ItemIcon(usize::from(i)), icon_bundle()));
                }
            }
            // 标记 + 初值（热键占位）一起入 bundle
            match key {
                HudKey::Ability(i) => {
                    slot.spawn((
                        AbilityText(usize::from(i)),
                        Text::new(hotkey),
                        TextFont {
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.88, 0.70)),
                    ));
                }
                HudKey::Item(i) => {
                    slot.spawn((
                        ItemText(usize::from(i)),
                        Text::new(hotkey),
                        TextFont {
                            font_size: FontSize::Px(8.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.88, 0.70)),
                    ));
                }
            }
        });
}

/// 逐帧刷新命令栏的活数据：身份/HP/阵营色/链路状态。
/// 读 `Viewer`（pump_frames 已在本帧推进 view）与链路探针资源。
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn refresh_bar(
    viewer: NonSend<Viewer>,
    probe: Option<Res<LinkProbeRes>>,
    mut hero_q: Query<
        &mut Text,
        (
            With<HeroText>,
            Without<HpText>,
            Without<MpText>,
            Without<StatsText>,
            Without<LinkText>,
        ),
    >,
    mut hp_q: Query<
        &mut Text,
        (
            With<HpText>,
            Without<HeroText>,
            Without<MpText>,
            Without<StatsText>,
            Without<LinkText>,
        ),
    >,
    mut mp_q: Query<
        &mut Text,
        (
            With<MpText>,
            Without<HeroText>,
            Without<HpText>,
            Without<StatsText>,
            Without<LinkText>,
        ),
    >,
    mut link_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<LinkText>,
            Without<HeroText>,
            Without<HpText>,
            Without<MpText>,
            Without<StatsText>,
        ),
    >,
    mut stats_q: Query<
        &mut Text,
        (
            With<StatsText>,
            Without<HeroText>,
            Without<HpText>,
            Without<MpText>,
            Without<LinkText>,
        ),
    >,
    mut portrait_q: Query<&mut BackgroundColor, With<PortraitBox>>,
    // 头像图标层与技能/物品格图标层配对互斥（B0001——两 Query 都摸
    // ImageNode/Visibility，Without 不全即系统参数冲突 panic）
    mut portrait_icon_q: Query<
        (&mut ImageNode, &mut Visibility),
        (With<PortraitIcon>, Without<AbilityIcon>, Without<ItemIcon>),
    >,
    mut icons: ResMut<IconCache>,
    mut images: ResMut<Assets<Image>>,
    ability_icon_q: Query<(&AbilityIcon, &mut ImageNode, &mut Visibility), Without<ItemIcon>>,
    item_icon_q: Query<(&ItemIcon, &mut ImageNode, &mut Visibility), Without<AbilityIcon>>,
    // 格子文本四行与四个身份行必须两两 Without（154 刀加格子时漏了互斥，
    // B0001 潜伏——彼时窗口特性是红的从未开窗，本刀冒烟首曝后修复）
    mut ability_q: Query<
        (&AbilityText, &mut Text),
        (
            Without<HeroText>,
            Without<HpText>,
            Without<MpText>,
            Without<LinkText>,
            Without<StatsText>,
            Without<ItemText>,
        ),
    >,
    mut item_q: Query<
        (&ItemText, &mut Text),
        (
            Without<HeroText>,
            Without<HpText>,
            Without<MpText>,
            Without<LinkText>,
            Without<StatsText>,
            Without<AbilityText>,
        ),
    >,
) {
    // 身份 + HP + MP：自家英雄在 ClientView 里就有一手数据
    let side = |t: u8| if t == 0 { "west" } else { "east" };
    let (hero_line, hp_line, mp_line, team_color) = match viewer.renderer.hero {
        Some(h) => {
            let ent = viewer.view.entities.get(&h);
            let name = match ent {
                Some(e) => format!("hero #{h} ({})", side(e.team)),
                None => format!("hero #{h} (unseen)"),
            };
            let hp = match ent {
                Some(e) => format!("HP {}/{}", e.hp, e.max_hp),
                None => "HP ?".to_string(),
            };
            // 法力（3.14）：无蓝单位 0/0 也如实显示——数值面协议已通
            let mp = match ent {
                Some(e) => format!("MP {}/{}", e.mana, e.max_mana),
                None => "MP ?".to_string(),
            };
            let team = ent.map(|e| e.team).unwrap_or(2);
            (name, hp, mp, team_color_of(team))
        }
        None => (
            "spectator".to_string(),
            String::new(),
            String::new(),
            Color::srgb(0.30, 0.30, 0.33),
        ),
    };
    if let Ok(mut t) = hero_q.single_mut() {
        t.0 = hero_line;
    }
    if let Ok(mut t) = hp_q.single_mut() {
        t.0 = hp_line;
    }
    if let Ok(mut t) = mp_q.single_mut() {
        t.0 = mp_line;
    }
    // 三围行（S4 数值面）：面板 stats 直排；无面板（观战/未建档）空行
    if let Ok(mut t) = stats_q.single_mut() {
        t.0 = viewer
            .view
            .panel
            .as_ref()
            .map(|p| stats_line(p.stats))
            .unwrap_or_default();
    }
    if let Ok(mut c) = portrait_q.single_mut() {
        c.0 = team_color;
    }
    // 头像真图（S4 余量）：rawcodes 旁路（131 刀 R3 收口）取英雄单位
    // 4CC → units 面图标（恒正常形）；缺席链任一环节 → 隐藏，阵营色
    // 块回退（美术增益不是门槛）
    let portrait = viewer
        .renderer
        .hero
        .and_then(|h| viewer.view.rawcodes.get(&h).copied())
        .and_then(|code| icons.handle(code as i32, 1, &mut images));
    if let Ok((mut img, mut vis)) = portrait_icon_q.single_mut() {
        match portrait {
            Some(h) => {
                img.image = h;
                *vis = Visibility::Visible;
            }
            None => *vis = Visibility::Hidden,
        }
    }

    // 英雄面板（3.14 第二件）+ HUD 真图标（美术链）：图标层先刷（缓存先
    // 暖），解出图标的格子文本让位——技能只留等级数字（>1 才有信息量）、
    // 物品只留充能数；查无图标（探针缺席/归档缺图）回退「4CC·lv」/「4CC」
    // 文本占位。面板缺席（合成局/未到）整体保持热键占位
    let panel = viewer.view.panel.as_ref();
    let code4 = |c: i32| -> String {
        let b = c.to_be_bytes();
        String::from_utf8_lossy(&b).trim().to_string()
    };
    if let Some(p) = panel {
        refresh_slot_icons(p, &mut icons, &mut images, ability_icon_q, item_icon_q);
        for (marker, mut t) in ability_q.iter_mut() {
            let v = p.abilities.get(marker.0).map(|(c, lv)| {
                if icons.resolved(*c, (*lv).max(1)) {
                    if *lv > 1 {
                        lv.to_string()
                    } else {
                        String::new()
                    }
                } else if *lv > 0 {
                    format!("{}·{}", code4(*c), lv)
                } else {
                    code4(*c)
                }
            });
            if let Some(v) = v {
                t.0 = v;
            }
        }
        for (marker, mut t) in item_q.iter_mut() {
            let v = p.items.get(marker.0).map(|(slot, c, charges)| {
                // items 按槽序非压缩序：格 n = 槽 n
                let _ = slot;
                if icons.resolved(*c, 0) {
                    if *charges > 0 {
                        charges.to_string()
                    } else {
                        String::new()
                    }
                } else {
                    code4(*c)
                }
            });
            if let Some(v) = v {
                t.0 = v;
            }
        }
    }

    // 链路状态：探针未注入（漫游窗）时隐藏该行
    if let Some(note) = probe.map(|p| (p.0)()) {
        if let Ok((mut t, mut c)) = link_q.single_mut() {
            t.0 = note.text();
            c.0 = note.color();
        }
    } else if let Ok((mut t, _)) = link_q.single_mut() {
        t.0 = String::new();
    }
}

/// 阵营 → 头像底色（team 0 西 / 1 东 / 其他灰）
/// 三围行文本（S4 数值面）：`S 18 A 24 I 15`——原版角色面板口径的
/// 单行压缩；全 ASCII（内置字体无 CJK）
fn stats_line((str_v, agi_v, int_v): (i32, i32, i32)) -> String {
    format!("S {str_v} A {agi_v} I {int_v}")
}

fn team_color_of(team: u8) -> Color {
    match team {
        0 => Color::srgb(0.35, 0.55, 0.95),
        1 => Color::srgb(0.95, 0.45, 0.35),
        _ => Color::srgb(0.30, 0.30, 0.33),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}

// ———— 技能 tooltip（轨道⑩ 长尾·tooltip 刀 UI 半边） ————————————

/// tooltip 面板根（显示/隐藏由 [`refresh_tooltip`] 控制）
#[derive(Component)]
pub(crate) struct TooltipPanel;

/// tooltip 首行（技能名 + 热键；`AbilityTexts` 册缺席 = 4CC 回退）
#[derive(Component)]
pub(crate) struct TooltipTitle;

/// tooltip 次行（Ubertip 说明；色码/占位符如实透传——富文本另刀）
#[derive(Component)]
pub(crate) struct TooltipBody;

/// 生成 tooltip 面板（setup 一次；初始隐藏）。贴 HUD 上方左侧——
/// 跟随鼠标涉及逐帧钳位与层级，固定锚简化（ hover 判定在格上，
/// 位置语义等价）
pub(crate) fn spawn_tooltip(commands: &mut Commands) {
    commands
        .spawn((
            TooltipPanel,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                bottom: Val::Px(BAR_HEIGHT + 8.0),
                max_width: Val::Px(420.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.5)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.94)),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.42, 0.85)),
        ))
        .with_children(|panel| {
            panel.spawn((
                TooltipTitle,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.88, 0.65)),
            ));
            panel.spawn((
                TooltipBody,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.85, 0.80)),
            ));
        });
}

/// hover 检测 + tooltip 刷新（每帧）：光标在技能格上（S4 窗 HudSlot
/// 命中数学复用）→ 查 `ClientView.ability_texts`（240 下行册）→
/// 显示 name/tip/ubertip；册缺席（238 前行为/合成局）回退 4CC；
/// 离格/无面板隐藏。物品格同 hover 语义（items 面无文本册——只回退）
#[allow(clippy::type_complexity)]
pub(super) fn refresh_tooltip(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    slots: Query<(&HudSlot, &ComputedNode, &UiGlobalTransform)>,
    mut panel_q: Query<&mut Node, With<TooltipPanel>>,
    mut title_q: Query<&mut Text, (With<TooltipTitle>, Without<TooltipBody>)>,
    mut body_q: Query<&mut Text, (With<TooltipBody>, Without<TooltipTitle>)>,
) {
    let Ok(window) = windows.single() else { return };
    let mut show: Option<String> = None;
    if let (Some(cursor), Some(panel)) = (window.cursor_position(), viewer.view.panel.as_ref()) {
        for (slot, node, transform) in slots.iter() {
            let HudKey::Ability(i) = slot.0 else { continue };
            let Some(&(_, lv)) = panel.abilities.get(usize::from(i)) else {
                continue;
            };
            if lv == 0 {
                continue; // 未学格不 hover（禁用态无说明）
            }
            // S4 窗同款命中口径（物理像素真布局判定）
            if !node.contains_point(*transform, cursor) {
                continue;
            }
            {
                let code = &panel.abilities[usize::from(i)].0;
                let b = code.to_be_bytes();
                let c4 = String::from_utf8_lossy(&b).trim().to_string();
                match viewer.view.ability_texts.get(&(*code, lv)) {
                    Some(e) if !e.name.is_empty() => {
                        let head = format!("{}, lv {}", e.name, lv);
                        show = match (!e.tip.is_empty(), !e.ubertip.is_empty()) {
                            (true, true) => Some(format!("{head}\n{}\n{}", e.tip, e.ubertip)),
                            (true, false) => Some(format!("{head}\n{}", e.tip)),
                            _ => Some(head),
                        };
                    }
                    _ => show = Some(format!("{c4}, lv {lv}")),
                }
                break;
            }
        }
    }
    if let Ok(mut n) = panel_q.single_mut() {
        n.display = if show.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    let (title, body) = match show.as_deref().and_then(|s| s.split_once('\n')) {
        Some((t, rest)) => (t.to_string(), rest.to_string()),
        None => (show.clone().unwrap_or_default(), String::new()),
    };
    if let Ok(mut t) = title_q.single_mut() {
        t.0 = title;
    }
    if let Ok(mut t) = body_q.single_mut() {
        t.0 = body;
    }
}
