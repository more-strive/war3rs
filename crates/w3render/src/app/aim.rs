//! 施法瞄准指示（S6-W3）：布防态的可视化「这一下落哪」——
//! ① **Point 形**：光标处画 AoE 范围圈（半径 = aare 世界单位，经
//!    [`crate::input::CastRangeProbe`] 探针注入；无数据降级只换光标）；
//! ② **Unit 形**：光标命中单位脚下琥珀脚圈（hover 圈同族几何）；
//! ③ 布防光标 Crosshair（[`bevy::window::CursorIcon`]）。
//!
//! 与 hover/marquee 同构：全局单节点 + 每帧刷新 + 纯函数可测；
//! 状态（布防中的 [`crate::input::CastArm`]）在 Viewer，本模块只读。
//! 非法目标变色（targets 位语义判光标处合法性）记余量——v1 只指示
//! 「落哪」不裁决「能不能」，最终语义闸在服务端（input 层既有纪律）。

use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

use super::hover::{hover_geo, hover_z};
use super::input::cursor_screen;
use super::models;
use super::tex::{to_color_a, z_of, CircleTex, MARKER_Z};
use super::Viewer;
use crate::color;
use crate::input::{cast_range_query, CastShape};

/// 瞄准圈的标记（全局恰一个，hover/marquee 同构）
#[derive(Component)]
pub(crate) struct AimRing;

/// 显示半径钳制（世界单位）：语料里 aare 有 10^5 级异常值（引擎永达
/// 不到的哨兵档）——显示层钳到 3000（约全屏），语义闸仍在服务端。
/// 纯显示钳制：命令落点不受影响
pub(crate) const AIM_RANGE_DISPLAY_MAX: f32 = 3000.0;

/// 探针范围 → 显示半径（纯函数）：`<=0` 或非有限 = 无范围（不画圈）；
/// 超界钳 [`AIM_RANGE_DISPLAY_MAX`]
pub(crate) fn aim_range_display(range: f32) -> Option<f32> {
    if !range.is_finite() || range <= 0.0 {
        return None;
    }
    Some(range.min(AIM_RANGE_DISPLAY_MAX))
}

/// 瞄准圈节点（Startup 挂载，初始隐藏；CircleTex 缺席 = 白方块兜底，
/// hover 同款纪律——setup 先于本系统注入故正常路径恒有）
pub(super) fn spawn_aim_ring(mut commands: Commands, circle: Option<Res<CircleTex>>) {
    commands.spawn((
        AimRing,
        Sprite {
            image: circle.map(|c| c.0.clone()).unwrap_or_default(),
            color: to_color_a(color::AIM_RING, 0.35),
            custom_size: Some(Vec2::splat(0.0)),
            ..default()
        },
        Transform::default(),
        Visibility::Hidden,
    ));
}

/// 每帧刷新：布防态 → 圈定位/显隐 + 光标形态。
/// Point 形圈贴地（MARKER_Z，与命令落点标记同层——都是「画在地上的圈」）；
/// Unit 形脚圈走 hover 同族几何与 z 阶梯（268）。光标：布防中 Crosshair，
/// 否则 Default——0.19 里光标图标是窗口实体上的独立 [`CursorIcon`]
/// 组件（不在 CursorOptions 字段里）；每帧写无脏检查开销
pub(super) fn refresh_aim(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    mut cursor_icon: Query<&mut CursorIcon, With<PrimaryWindow>>,
    mut ring: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<AimRing>>,
) {
    let armed = viewer.cast_armed.is_some();
    if let Ok(mut icon) = cursor_icon.single_mut() {
        *icon = CursorIcon::System(if armed {
            SystemCursorIcon::Crosshair
        } else {
            SystemCursorIcon::Default
        });
    }
    let Ok((mut xf, mut sprite, mut vis)) = ring.single_mut() else {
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
    let Some(cursor) = windows.single().ok().and_then(cursor_screen) else {
        hide();
        return;
    };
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
            let inv = 1.0 / scene.camera.scale.max(1e-4);
            let (r, y_off) = hover_geo(s.size_px, inv);
            sprite.custom_size = Some(Vec2::splat(r * 2.0));
            sprite.color = to_color_a(color::AIM_RING, 0.40);
            // z 阶梯同 hover（268）：modeled 压圆影上、2D 压选中盘下
            let modeled = viewer
                .models
                .as_ref()
                .map(|rt| models::is_modeled(rt, &viewer.view, s.id, s.kind, s.team))
                .unwrap_or(false);
            xf.translation = Vec3::new(
                s.world[0],
                s.world[1] + y_off,
                z_of(s.world[1]) + hover_z(modeled),
            );
            *vis = Visibility::Visible;
        }
        CastShape::Point => {
            // 半径经探针（缺数据/物品槽解析不出 = 不画圈只准星，降级不阻断）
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
            let world = scene.camera.screen_to_world(cursor, scene.viewport);
            sprite.custom_size = Some(Vec2::splat(range * 2.0));
            sprite.color = to_color_a(color::AIM_RING, 0.35);
            xf.translation = Vec3::new(world[0], world[1], MARKER_Z);
            *vis = Visibility::Visible;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aim_ring_spawn_is_single_hidden_node() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_aim_ring(commands.reborrow(), None);
        }
        world.flush();
        let mut q = world.query::<(&AimRing, &Visibility)>();
        let mut found = q.iter(&world);
        let (_, vis) = found.next().expect("恰一个 AimRing");
        assert!(found.next().is_none(), "全局唯一");
        assert_eq!(*vis, Visibility::Hidden, "初始隐藏");
    }

    #[test]
    fn aim_range_display_clamps_and_rejects() {
        assert_eq!(aim_range_display(200.0), Some(200.0), "正常范围原样");
        assert_eq!(aim_range_display(1050.0), Some(1050.0), "显影尘 1050 档");
        assert_eq!(
            aim_range_display(100_000.0),
            Some(AIM_RANGE_DISPLAY_MAX),
            "哨兵异常值钳显示"
        );
        assert_eq!(aim_range_display(0.0), None, "零 = 无范围");
        assert_eq!(aim_range_display(-5.0), None);
        assert_eq!(aim_range_display(f32::NAN), None, "非有限拒绝");
        assert_eq!(aim_range_display(f32::INFINITY), None);
    }
}
