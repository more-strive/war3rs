//! 装载屏覆盖层（w3i 装载屏五字段的渲染端）
//!
//! 生命周期：`setup` 时按 [`crate::loading::LoadingScreen`] spawn 全屏覆盖；
//! 网络首帧（`scene`）到达前常显；到达后再保底 [`MIN_HOLD_SECS`]、
//! 经 [`FADE_SECS`] 手写 alpha 淡出（sync 落点标记的 progress→alpha 手法）。
//! 数据（贴图/文本）全在宿主解好——本模块只做摆放与淡出。

use bevy::prelude::*;

use crate::app::tex::image_from_texture;
use crate::loading::LoadingScreen;

/// 首帧到达后装载屏至少再停留的秒数（原版装载屏也有最低显示时长，
/// 顺带给无人值守截图留出满 alpha 窗口）
const MIN_HOLD_SECS: f32 = 1.2;
/// 淡出时长
const FADE_SECS: f32 = 1.0;

/// 覆盖层根节点（`display` 显隐的总开关）
#[derive(Component)]
pub(crate) struct LoadingRoot;

/// 需要参与淡出的可视化节点（图块/文本）
#[derive(Component)]
pub(crate) struct LoadingFade;

/// 装载屏运行时状态（挂在 `Viewer` 上：spawn 数据 + 已显示秒数）
pub(super) struct LoadingState {
    pub(super) screen: LoadingScreen,
    pub(super) held: f32,
}

/// 全屏装载屏：图块按归一化矩形摆放（y 向上 → UI y 向下翻转），
/// 文本三件套上中下排布（空串不渲染）。全 ASCII——内置 FiraMono 无 CJK
/// 字形（HUD 同款约定，见 sync::update_hud 文档）。
pub(super) fn spawn_loading_screen(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    screen: &LoadingScreen,
) {
    commands
        .spawn((
            LoadingRoot,
            // 显式全局顶层：0.19 的 UI 根序按实体 id 走（实测与 spawn 序相反，
            // 见 spawn 序记忆档），「压轴 spawn」不保证盖住 HUD——装载屏期
            // HUD 调试行/小地图曾透出（229 刀修）。GlobalZIndex>0 恒在所有
            // 无全局层的 UI 之上，与 spawn 序解耦
            GlobalZIndex(1000),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                // 注意零 padding：absolute 定位的图块以 root 的 padding box
                // 为基准，任何 padding 都会把拼贴挤出错位缝隙（四象限必须
                // 精确铺满全屏）。文本的留白由文本块自己的 margin 出
                padding: UiRect::all(Val::Px(0.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.02, 0.04, 1.0)),
        ))
        .with_children(|root| {
            // 图块：脱离 flex 流，按 MDX 矩形摆放（y 向上 → UI y 向下翻转）。
            // fit 模式 = Stretch（贴图拉满矩形）：与原版一致——装载屏 MDX 的
            // quad 顶点已烘焙正确纵横比（DotA：1024×768 整图切四块，上
            // 512²×2 + 下 512×256×2，密度均匀 1/1280 px/unit），引擎把每张
            // 贴图拉伸到自己的 quad、quad 拼满画布、画布铺满视口。Auto 的
            // contain 会在每个矩形内保纵横比留边（1280×720 窗实测：全屏
            // 200px 竖缝 + 两侧 100px 底色带，229 刀修）。178 刀记档的
            // 「Stretch 满屏斑驳」按 0.19.1 源读不成立（无子矩形时 UV 恒
            // [0,1]、quad=节点框，无越界采样），229 刀实测复核推翻
            for img in &screen.images {
                let [x0, y0, x1, y1] = img.rect;
                root.spawn((
                    LoadingFade,
                    ImageNode {
                        image: images.add(image_from_texture(&img.texture)),
                        color: Color::srgba(1.0, 1.0, 1.0, 1.0),
                        image_mode: NodeImageMode::Stretch,
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x0 * 100.0),
                        top: Val::Percent((1.0 - y1) * 100.0),
                        width: Val::Percent((x1 - x0) * 100.0),
                        height: Val::Percent((y1 - y0) * 100.0),
                        ..default()
                    },
                ));
            }
            // 上区：标题 + 副标题（居中）
            if !screen.title.is_empty() || !screen.subtitle.is_empty() {
                root.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    margin: UiRect::percent(0.0, 0.0, 8.0, 0.0),
                    ..default()
                })
                .with_children(|top| {
                    if !screen.title.is_empty() {
                        top.spawn((
                            LoadingFade,
                            Text::new(ascii(&screen.title)),
                            TextFont {
                                font_size: FontSize::Px(30.0),
                                ..default()
                            },
                            TextColor(TITLE_COLOR),
                        ));
                    }
                    if !screen.subtitle.is_empty() {
                        top.spawn((
                            LoadingFade,
                            Text::new(ascii(&screen.subtitle)),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(TITLE_COLOR),
                        ));
                    }
                });
            }
            // 底区：装载文本（限行防溢出屏幕）
            if !screen.text.is_empty() {
                root.spawn((
                    LoadingFade,
                    Text::new(ascii(&clip_lines(&screen.text))),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(TITLE_COLOR),
                    Node {
                        width: Val::Percent(88.0),
                        margin: UiRect::percent(0.0, 0.0, 0.0, 5.0),
                        ..default()
                    },
                ));
            }
        });
}

const TITLE_COLOR: Color = Color::srgba(0.92, 0.90, 0.82, 1.0);
/// 长文本最多展示的行数（装载屏短命，宁截勿溢出屏幕）
const MAX_TEXT_LINES: usize = 14;

/// HUD 同款 ASCII 约定：非 ASCII/控制字符换成空格（保留换行）
fn ascii(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c == '\n' || c.is_ascii_graphic() || c == ' ' {
                c
            } else {
                ' '
            }
        })
        .collect()
}

fn clip_lines(s: &str) -> String {
    let mut out: String = s
        .lines()
        .take(MAX_TEXT_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    if s.lines().count() > MAX_TEXT_LINES {
        out.push('…');
    }
    out
}

/// 覆盖层淡出：`scene` 首帧到达且保底展示后开始，alpha 归零即整体隐藏。
pub(super) fn refresh_loading(
    mut viewer: NonSendMut<crate::app::Viewer>,
    time: Res<Time>,
    mut roots: Query<(&mut Node, &mut BackgroundColor), With<LoadingRoot>>,
    mut fades: Query<&mut ImageNode, With<LoadingFade>>,
    mut texts: Query<&mut TextColor, With<LoadingFade>>,
) {
    let scene_ready = viewer.scene.is_some();
    let Some(state) = viewer.loading.as_mut() else {
        return;
    };
    state.held += time.delta_secs();
    let over_hold = scene_ready && state.held > MIN_HOLD_SECS;
    if !over_hold {
        return;
    }
    let alpha = 1.0 - ((state.held - MIN_HOLD_SECS) / FADE_SECS).clamp(0.0, 1.0);
    if alpha <= 0.0 {
        for (mut node, _) in &mut roots {
            node.display = Display::None;
        }
        viewer.loading = None;
        return;
    }
    for (_, mut bg) in &mut roots {
        bg.0 = Color::srgba(0.02, 0.02, 0.04, alpha);
    }
    for mut img in &mut fades {
        img.color = Color::srgba(1.0, 1.0, 1.0, alpha);
    }
    for mut t in &mut texts {
        t.0 = Color::srgba(0.92, 0.90, 0.82, alpha);
    }
}
