//! 指针反馈（W7）：悬停光圈 + 瞄准圈——cursor → pick/ground → 贴花，
//! 光标形态与 2D 档 `refresh_aim` 同一条逻辑，几何 `hover_geo` 同族。

use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

use crate::input::{cast_range_query, CastShape};

use super::super::aim::aim_range_display;
use super::super::hover::hover_geo;
use super::super::input::cursor_screen;
use super::super::Viewer;
use super::ground::decal_transform;
use super::{Aim3d, Hover3d, LIFT_HOVER, LIFT_MARKER};

/// 悬停光圈（3D 档）：cursor → pick → 脚下贴花（几何 hover_geo 同族）
pub(crate) fn refresh_hover_3d(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    mut ring: Query<(&mut Transform, &mut Visibility), With<Hover3d>>,
) {
    let Ok((mut xf, mut vis)) = ring.single_mut() else {
        return;
    };
    let mut hide = || *vis = Visibility::Hidden;
    let Some(scene) = &viewer.scene else {
        hide();
        return;
    };
    let Some(cursor) = windows.single().ok().and_then(cursor_screen) else {
        hide();
        return;
    };
    // 单位优先；没有单位时退到可点破坏物（G2 客户端点树腿——树/门/木桶
    // 由本模块的实例层画、没有 Sprite，但右键能砍，所以悬停要给光圈：
    // 「看起来能点」与「点了有反应」必须是同一批格子）
    let (world, size_px) = match scene
        .pick(cursor)
        .and_then(|id| scene.entity(id))
        .map(|s| (s.world, s.size_px))
    {
        Some(hit) => hit,
        None => match scene.destructible_at(cursor) {
            Some(d) => (d.world, d.size_px),
            None => {
                hide();
                return;
            }
        },
    };
    let inv = 1.0 / scene.camera.scale.max(1e-4);
    let (r, y_off) = hover_geo(size_px, inv);
    *xf = decal_transform(scene, [world[0], world[1] + y_off], r * 2.0, LIFT_HOVER);
    *vis = Visibility::Visible;
}

/// 瞄准圈（3D 档）：布防态 Point → 地面范围贴花；Unit → 脚下琥珀圈；
/// 光标形态与 2D 档 [`super::super::aim::refresh_aim`] 同一条逻辑
pub(crate) fn refresh_aim_3d(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    mut cursor_icon: Query<&mut CursorIcon, With<PrimaryWindow>>,
    mut ring: Query<
        (
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        With<Aim3d>,
    >,
) {
    let armed = viewer.cast_armed.is_some();
    if let Ok(mut icon) = cursor_icon.single_mut() {
        *icon = CursorIcon::System(if armed {
            SystemCursorIcon::Crosshair
        } else {
            SystemCursorIcon::Default
        });
    }
    let Ok((mut xf, mut mat, mut vis)) = ring.single_mut() else {
        return;
    };
    let mut hide = || *vis = Visibility::Hidden;
    let Some(arm) = viewer.cast_armed else {
        hide();
        return;
    };
    let Some(scene) = &viewer.scene else {
        hide();
        return;
    };
    let Some(rt) = viewer.t3d.as_ref() else {
        hide();
        return;
    };
    let Some(cursor) = windows.single().ok().and_then(cursor_screen) else {
        hide();
        return;
    };
    let inv = 1.0 / scene.camera.scale.max(1e-4);
    match arm.shape() {
        CastShape::Unit => {
            let Some(id) = scene.pick(cursor) else {
                hide();
                return;
            };
            let Some(s) = scene.entity(id) else {
                hide();
                return;
            };
            let (r, y_off) = hover_geo(s.size_px, inv);
            **mat = rt.aim_mat_unit.clone();
            *xf = decal_transform(scene, [s.world[0], s.world[1] + y_off], r * 2.0, LIFT_HOVER);
            *vis = Visibility::Visible;
        }
        CastShape::Point => {
            let (q, level) = match cast_range_query(&arm, viewer.view.panel.as_ref()) {
                Some(pair) => pair,
                None => {
                    hide();
                    return;
                }
            };
            let Some(range) = viewer
                .cast_ranges
                .as_ref()
                .and_then(|p| p(q, level))
                .and_then(aim_range_display)
            else {
                hide();
                return;
            };
            let world = scene.ground_at_screen(cursor);
            **mat = rt.aim_mat_point.clone();
            *xf = decal_transform(scene, world, range * 2.0, LIFT_MARKER);
            *vis = Visibility::Visible;
        }
    }
}
