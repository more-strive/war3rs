//! 小地图（3.14 余量）：左下角面板——地形缩略 + 实体点 + 相机视野框。
//!
//! # 信息边界
//!
//! 面板上画的实体来自 `Scene`（由 `ClientView` 推导）——服务器已按迷雾
//! 过滤过的下行流，这里**不做任何额外的可见性推演**（残影点也是服务器
//! 明确下发的"最后所见"），小地图与主画面同权，零泄漏面。
//!
//! # 坐标口径（三套，换算点全部收在本文件）
//!
//! - **世界**：y 向上，`Bounds` 界定；
//! - **面板**：面板内像素，左上原点 y 向下（UI 习惯）——实体点/视野框
//!   作为面板根的**绝对定位子节点**（Bevy UI 的 Absolute 相对父级）；
//! - **物理屏幕**：输入层口径（左上原点、物理像素，含 DPI 因子）——
//!   UI 布局用逻辑像素，命中判定用物理像素，[`panel_rect_physical`]
//!   是两套之间唯一的换算点。
//!
//! 输入语义（RTS 惯例，接线在 `app/input.rs`）：面板内**左键 = 跳镜头**、
//! **右键 = 对该点发移动令**（与主画面右键同一条 `submit` 路径）；两键
//! 都吞掉——落在面板上的点击绝不该经 `screen_to_world` 换算成世界点击
//! （那会点到地图角落去）。

use bevy::prelude::*;
use bevy::ui::BorderColor;

use crate::camera::Bounds;
use crate::scene::{Scene, Sprite};

use super::hud::BAR_HEIGHT;
use super::Viewer;

/// 面板边长（逻辑像素）。地图是方的，面板也方
pub(crate) const MM_SIZE: f32 = 176.0;
/// 面板距窗口左缘/命令栏上缘的留白（逻辑像素）。pub(crate)：聊天日志行的避让几何用（233 刀起）
pub(crate) const MM_MARGIN: f32 = 10.0;

// —— 纯换算（无 Bevy 依赖，单测锁口径） ——————————————————

/// 世界坐标 → 面板内像素（左上原点、y 向下——世界 y 向上故翻转）
pub(crate) fn world_to_panel(bounds: &Bounds, world: [f32; 2]) -> [f32; 2] {
    let w = (bounds.max[0] - bounds.min[0]).max(1e-3);
    let h = (bounds.max[1] - bounds.min[1]).max(1e-3);
    [
        (world[0] - bounds.min[0]) / w * MM_SIZE,
        (1.0 - (world[1] - bounds.min[1]) / h) * MM_SIZE,
    ]
}

/// 面板内像素 → 世界坐标（`world_to_panel` 的逆；面板点越界钳回边界内）
pub(crate) fn panel_to_world(bounds: &Bounds, p: [f32; 2]) -> [f32; 2] {
    let w = (bounds.max[0] - bounds.min[0]).max(1e-3);
    let h = (bounds.max[1] - bounds.min[1]).max(1e-3);
    [
        bounds.min[0] + (p[0] / MM_SIZE).clamp(0.0, 1.0) * w,
        bounds.min[1] + (1.0 - (p[1] / MM_SIZE).clamp(0.0, 1.0)) * h,
    ]
}

/// 面板在**物理像素**屏幕坐标（左上原点）的矩形 `[x0, y0, x1, y1]`。
/// `vp` = 渲染层视口（物理像素）、`scale` = 窗口 DPI 因子——UI 布局的
/// 逻辑像素 × scale 才与输入层的光标物理像素同口径
pub(crate) fn panel_rect_physical(vp: [f32; 2], scale: f32) -> [f32; 4] {
    let (s, m, size) = (scale, MM_MARGIN, MM_SIZE);
    let bottom = (BAR_HEIGHT + m) * s; // 面板下缘离窗口底的距离（物理 px）
    let x0 = m * s;
    let y1 = vp[1] - bottom;
    [x0, y1 - size * s, x0 + size * s, y1]
}

/// 物理屏幕点是否落在面板内
pub(crate) fn hit(rect: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3]
}

/// 物理屏幕点 → 面板内像素（调用方已判 [`hit`]；点被钳回面板内）
pub(crate) fn panel_point(rect: [f32; 4], p: [f32; 2], scale: f32) -> [f32; 2] {
    [
        (p[0] - rect[0]).clamp(0.0, MM_SIZE * scale),
        (p[1] - rect[1]).clamp(0.0, MM_SIZE * scale),
    ]
}

// —— 组件与资源 ——————————————————————————————

/// 面板根（一次性生成；实体点逐帧挂它下面）
#[derive(Component)]
pub(crate) struct MinimapPanel;

/// 实体点（逐帧重建，与 sync_units 同款节奏）
#[derive(Component)]
pub(crate) struct MinimapDot;

/// 相机视野框（一次性生成，逐帧改位置尺寸）
#[derive(Component)]
pub(crate) struct MinimapCamRect;

/// 面板根实体（spawn_minimap 登记；refresh 挂点用）
#[derive(Resource)]
pub(crate) struct MinimapRoot(pub Entity);

/// 生成小地图面板（setup 一次）。`terrain` 复用主地形贴图句柄——
/// 同一张图两个尺寸，不多占一份显存。
pub(crate) fn spawn_minimap(commands: &mut Commands, terrain: Handle<Image>) {
    let mut panel = commands.spawn((
        MinimapPanel,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(MM_MARGIN),
            bottom: Val::Px(BAR_HEIGHT + MM_MARGIN),
            width: Val::Px(MM_SIZE),
            height: Val::Px(MM_SIZE),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.55, 0.50, 0.38, 0.85)),
        BackgroundColor(Color::srgba(0.03, 0.04, 0.05, 0.9)),
    ));
    panel.with_children(|panel| {
        // 地形缩略：拉伸铺满面板（烘焙图与地图同为方形，无纵横比问题）
        panel.spawn((
            ImageNode {
                image: terrain,
                ..default()
            },
            Node {
                width: Val::Px(MM_SIZE),
                height: Val::Px(MM_SIZE),
                ..default()
            },
        ));
        // 相机视野框：位置尺寸逐帧改（见 refresh_minimap）
        panel.spawn((
            MinimapCamRect,
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.95, 0.95, 0.85, 0.9)),
        ));
    });
    let root = panel.id();
    commands.insert_resource(MinimapRoot(root));
}

/// 逐帧刷新：实体点整体重建 + 相机视野框改位。
/// 实体来源 `Scene`（与主画面同一份绘制清单——同权同可见性）。
pub(super) fn refresh_minimap(
    mut commands: Commands,
    viewer: NonSend<Viewer>,
    root: Option<Res<MinimapRoot>>,
    dots: Query<Entity, With<MinimapDot>>,
    mut cam_rect: Query<&mut Node, (With<MinimapCamRect>, Without<MinimapPanel>)>,
) {
    for e in &dots {
        commands.entity(e).despawn();
    }
    let (Some(root), Some(s)) = (root.map(|r| r.0), viewer.scene.as_ref()) else {
        return;
    };
    let bounds = &viewer.renderer.terrain.bounds;
    for e in &s.entities {
        let p = world_to_panel(bounds, e.world);
        let (size, color) = dot_style(e);
        commands.entity(root).with_child((
            MinimapDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(p[0] - size * 0.5),
                top: Val::Px(p[1] - size * 0.5),
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
            BackgroundColor(color),
        ));
    }
    update_cam_rect(&mut cam_rect, s, bounds);
}

/// 点的尺寸与颜色：自家英雄金 > 英雄/古树 > 小兵/摆件；残影压暗
/// （与主画面 ghost 语义一致——"最后所见"照常显示，只是灰）
fn dot_style(e: &Sprite) -> (f32, Color) {
    use w3proto::EntityKind::{Ancient, Hero};
    let base = if e.is_self {
        (8.0, Color::srgb(1.0, 0.85, 0.30))
    } else {
        let big = matches!(e.kind, Hero | Ancient);
        let c = if e.team == 0 {
            Color::srgb(0.35, 0.60, 0.95)
        } else {
            Color::srgb(0.95, 0.45, 0.35)
        };
        (if big { 7.0 } else { 5.0 }, c)
    };
    if e.ghost {
        // 残影：不按阵营染色——那是一段记忆，不是实况
        (base.0, Color::srgba(0.55, 0.55, 0.55, 0.45))
    } else {
        base
    }
}

/// 相机视野框：主画面可见的世界范围 → 面板矩形。
/// 世界视野尺寸 = 视口像素 × (1/scale)（scale = 每世界单位的像素数）
fn update_cam_rect(
    q: &mut Query<&mut Node, (With<MinimapCamRect>, Without<MinimapPanel>)>,
    s: &Scene,
    bounds: &Bounds,
) {
    let Ok(mut node) = q.single_mut() else {
        return;
    };
    let w_world = s.viewport[0] / s.camera.scale.max(1e-4);
    let h_world = s.viewport[1] / s.camera.scale.max(1e-4);
    let bounds_w = (bounds.max[0] - bounds.min[0]).max(1e-3);
    let bounds_h = (bounds.max[1] - bounds.min[1]).max(1e-3);
    let w = (w_world / bounds_w * MM_SIZE).clamp(4.0, MM_SIZE);
    let h = (h_world / bounds_h * MM_SIZE).clamp(4.0, MM_SIZE);
    let c = world_to_panel(bounds, s.camera.center);
    node.left = Val::Px((c[0] - w * 0.5).clamp(0.0, MM_SIZE - w));
    node.top = Val::Px((c[1] - h * 0.5).clamp(0.0, MM_SIZE - h));
    node.width = Val::Px(w);
    node.height = Val::Px(h);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Bounds {
        Bounds::new([0.0, 0.0], [2048.0, 2048.0])
    }

    #[test]
    fn world_panel_roundtrip_with_y_flip() {
        let b = bounds();
        // 世界西南角（原点）→ 面板左下；世界东北角 → 面板右上（y 翻转）
        assert_eq!(world_to_panel(&b, [0.0, 0.0]), [0.0, MM_SIZE]);
        assert_eq!(world_to_panel(&b, [2048.0, 2048.0]), [MM_SIZE, 0.0]);
        assert_eq!(world_to_panel(&b, [1024.0, 512.0]), [88.0, 132.0]);
        // 逆变换往返
        for w in [[100.0, 200.0], [1900.0, 700.0], [1024.0, 1024.0]] {
            let p = world_to_panel(&b, w);
            let back = panel_to_world(&b, p);
            assert!((back[0] - w[0]).abs() < 0.5, "{w:?} -> {p:?} -> {back:?}");
            assert!((back[1] - w[1]).abs() < 0.5, "{w:?} -> {p:?} -> {back:?}");
        }
    }

    #[test]
    fn panel_to_world_clamps_outside() {
        let b = bounds();
        assert_eq!(panel_to_world(&b, [-10.0, -10.0]), [0.0, 2048.0]);
        assert_eq!(panel_to_world(&b, [999.0, 999.0]), [2048.0, 0.0]);
    }

    #[test]
    fn panel_rect_anchors_bottom_left_above_command_bar() {
        // scale 1：面板贴命令栏上方、距左缘 10
        let r = panel_rect_physical([1280.0, 720.0], 1.0);
        let y1 = 720.0 - 88.0 - 10.0;
        assert_eq!(r, [10.0, y1 - MM_SIZE, 10.0 + MM_SIZE, y1]);
        // scale 2（HiDPI）：逻辑尺寸 ×2，锚点仍正确
        let r2 = panel_rect_physical([2560.0, 1440.0], 2.0);
        let y1_2 = 1440.0 - 196.0;
        assert_eq!(r2, [20.0, y1_2 - MM_SIZE * 2.0, 20.0 + MM_SIZE * 2.0, y1_2]);
        // 命中判定与面板内换算
        let center = [(r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5];
        assert!(hit(r, center));
        assert!(!hit(r, [5.0, 5.0]));
        let pp = panel_point(r, center, 1.0);
        assert!((pp[0] - MM_SIZE * 0.5).abs() < 0.5);
        assert!((pp[1] - MM_SIZE * 0.5).abs() < 0.5);
    }
}
