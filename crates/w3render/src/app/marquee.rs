//! 框选矩形（S6-W1）：左键拖拽时的屏幕矩形指示——原版同款的白描边
//! 半透明矩形。节点本身是 UI 覆盖层（不进场景 z 序，恒压最上）；
//! 拖拽状态在 [`super::Viewer::marquee`]，本模块只管「有拖拽且超过
//! 阈值时显示、抬起点结算在 input.rs」。
//!
//! 坐标换算：marquee 存**物理**像素（与点选/hover 同空间）；Bevy UI
//! 节点用**逻辑**像素——除以 `scale_factor`（DPI 缩放下不除会偏移，
//! cursor_screen 的逆向同款坑）。

use bevy::prelude::*;

use super::Viewer;
use crate::selection::MARQUEE_DRAG_PX;

/// 框选矩形的标记（全局恰一个，hover_ring 同构）
#[derive(Component)]
pub(crate) struct MarqueeRect;

/// 矩形几何（纯函数）：物理像素对角点 + DPI → UI 逻辑像素的
/// (left, top, width, height)。对角乱序归一；拖拽未超阈值时
/// width/height 可为 0（调用方按阈值先判，不显示）
pub(crate) fn rect_ui(a: [f32; 2], b: [f32; 2], scale: f32) -> (f32, f32, f32, f32) {
    let x0 = a[0].min(b[0]);
    let y0 = a[1].min(b[1]);
    let (w, h) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs());
    (x0 / scale, y0 / scale, w / scale, h / scale)
}

/// 是否达到显示/框选阈值（拖拽位移 ≥ [`MARQUEE_DRAG_PX`]）
pub(crate) fn beyond_drag(a: [f32; 2], b: [f32; 2]) -> bool {
    (b[0] - a[0]).abs() >= MARQUEE_DRAG_PX || (b[1] - a[1]).abs() >= MARQUEE_DRAG_PX
}

/// 框选矩形节点（Startup 挂载，初始隐藏；描边白 1px + 极淡填充——
/// 原版是纯描边，填充淡到 0.08 只为多层次场景下的可见性兜底）
pub(super) fn spawn_marquee_rect(mut commands: Commands) {
    commands.spawn((
        MarqueeRect,
        Node {
            position_type: PositionType::Absolute,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.9)),
        Visibility::Hidden,
    ));
}

/// 每帧刷新：marquee 在场且超阈值 → 定位/显隐（scoreboard/shop 的
/// border+BorderColor 同款组合）
pub(super) fn refresh_marquee_rect(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    mut rect: Query<(&mut Node, &mut Visibility), With<MarqueeRect>>,
) {
    let Ok((mut node, mut vis)) = rect.single_mut() else {
        return;
    };
    let Some([a, b]) = viewer.marquee else {
        *vis = Visibility::Hidden;
        return;
    };
    if !beyond_drag(a, b) {
        *vis = Visibility::Hidden;
        return;
    }
    let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    let (left, top, w, h) = rect_ui(a, b, scale);
    node.left = Val::Px(left);
    node.top = Val::Px(top);
    node.width = Val::Px(w);
    node.height = Val::Px(h);
    *vis = Visibility::Visible;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_ui_normalizes_diagonal_and_divides_scale() {
        // b 在左上（反向拖拽）也要归一成 left/top + 正尺寸
        let (l, t, w, h) = rect_ui([100.0, 200.0], [40.0, 120.0], 2.0);
        assert!((l - 20.0).abs() < 1e-6);
        assert!((t - 60.0).abs() < 1e-6);
        assert!((w - 30.0).abs() < 1e-6);
        assert!((h - 40.0).abs() < 1e-6);
    }

    #[test]
    fn beyond_drag_matches_marquee_threshold() {
        assert!(!beyond_drag([0.0, 0.0], [5.9, 0.0]), "微颤不算框选");
        assert!(beyond_drag([0.0, 0.0], [6.0, 0.0]), "达到阈值");
        assert!(beyond_drag([0.0, 0.0], [0.0, 7.0]), "任一轴达标即可");
    }

    #[test]
    fn marquee_rect_spawn_is_single_hidden_node() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_marquee_rect(commands.reborrow());
        }
        world.flush();
        let mut q = world.query::<(&MarqueeRect, &Visibility)>();
        let mut found = q.iter(&world);
        let (_, vis) = found.next().expect("恰一个 MarqueeRect");
        assert!(found.next().is_none(), "全局唯一");
        assert_eq!(*vis, Visibility::Hidden, "初始隐藏");
    }
}
