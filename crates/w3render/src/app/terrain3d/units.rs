//! 单位表现（W7）：每帧整体重建 3D 单位内容——billboard 板（有模型）、
//! 地面色盘贴花 + 图标板（无模型降级）、血条（像素空間 Sprite）、
//! 自英雄金盘/选中盘/命令落点标记（地面贴花）。

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::color::{self, Rgba};
use crate::scene::{MarkerKind, Renderer};

use super::super::models;
use super::super::tex::ArtTex;
use super::super::Viewer;
use super::ground::{decal_transform, ground_z};
use super::{Ephemeral3d, Terrain3dRt, Tint3d, LIFT_MARKER, LIFT_SELECT, LIFT_SELF};

/// 血条中心的像素空間坐标（2D 恒等相机：world = 像素 − 半视口，y 上翻）。
/// 锚 = 实体投影点上方（半高 + 8px），与 2D 档血条几何同族
pub(super) fn bar_center(screen: [f32; 2], size_px: f32, viewport: [f32; 2]) -> [f32; 2] {
    [
        screen[0] - viewport[0] * 0.5,
        viewport[1] * 0.5 - screen[1] - (size_px * 0.5 + 8.0),
    ]
}

/// 每帧重建 3D 单位内容（billboard/贴花/血条）——与 2D 档
/// [`super::super::sync::sync_units`] 同一「整体重建」纪律，只是产物挂在
/// 3D 相机上
// 10 参 = handle_input 9 参同款 allow 先例（W2a 注释）
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_units_3d(
    mut commands: Commands,
    mut viewer: NonSendMut<Viewer>,
    keys: Res<ButtonInput<KeyCode>>,
    art: Option<Res<ArtTex>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time: Res<Time>,
    existing: Query<Entity, With<Ephemeral3d>>,
) {
    for e in &existing {
        commands.entity(e).despawn();
    }
    let Viewer {
        view,
        models,
        scene,
        interp,
        t3d,
        ..
    } = &mut *viewer;
    let Some(scene) = scene.as_ref() else { return };
    let Some(rt) = t3d.as_mut() else { return };
    let inv = 1.0 / scene.camera.scale.max(1e-4);
    let art_imgs: Option<&[Handle<Image>]> = art.as_deref().map(|a| a.0.as_slice());
    let now = time.elapsed_secs();
    let spawn_decal = |commands: &mut Commands,
                       rt: &mut Terrain3dRt,
                       materials: &mut Assets<StandardMaterial>,
                       at: [f32; 2],
                       d: f32,
                       lift: f32,
                       c: Rgba,
                       a: f32| {
        let mat = rt.decal_mat(materials, c, a);
        commands.spawn((
            Ephemeral3d,
            Mesh3d(rt.decal_mesh.clone()),
            MeshMaterial3d(mat),
            decal_transform(scene, at, d, lift),
            RenderLayers::layer(1),
        ));
    };

    for s in &scene.entities {
        let pos = interp.pos(s.id, s.world, now);
        let gz = ground_z(scene, pos[0], pos[1]);
        let size = s.size_px.max(2.0) * inv;

        // 自英雄金盘（2D 档同款 1.4×/0.55——modeled 分支被顶替的描边补位）
        if s.is_self {
            let r = s.size_px * 0.5 * 1.4 * inv;
            spawn_decal(
                &mut commands,
                rt,
                &mut materials,
                pos,
                r * 2.0,
                LIFT_SELF,
                color::SELF_OUTLINE,
                0.55,
            );
        }

        let modeled = models
            .as_mut()
            .and_then(|m| models::impostor_for(m, view, s.id, s.kind, s.team, &mut images));
        if let Some(image) = modeled {
            let tint = if s.ghost {
                Tint3d::Ghost
            } else if s.illusion {
                Tint3d::Illusion
            } else {
                Tint3d::Plain
            };
            let mat = rt.billboard_mat(&mut materials, &image, tint);
            commands.spawn((
                Ephemeral3d,
                Mesh3d(rt.billboard_mesh.clone()),
                MeshMaterial3d(mat),
                // 板的本地系即世界方向（四脚锚定在原点）——只平移不旋转
                Transform::from_xyz(pos[0], pos[1], gz),
                RenderLayers::layer(1),
            ));
        } else {
            // 无模型：地面色盘（降级档——等模型供给补位）
            spawn_decal(
                &mut commands,
                rt,
                &mut materials,
                pos,
                size,
                LIFT_MARKER,
                s.fill,
                0.9,
            );
            // 有贴图时盘上再立一块板（图标贴在站位上，仍有身份可辨）
            if let Some(img) = s
                .art
                .and_then(|i| art_imgs.and_then(|v| v.get(i as usize)).cloned())
            {
                let mat = rt.billboard_mat(&mut materials, &img, Tint3d::Plain);
                commands.spawn((
                    Ephemeral3d,
                    Mesh3d(rt.billboard_mesh.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(pos[0], pos[1], gz)
                        .with_scale(Vec3::splat((size / 256.0).max(0.02))),
                    RenderLayers::layer(1),
                ));
            }
        }

        // 血条：像素空間（2D 恒等相机），几何与 2D 档同族（宽夹 16..96px 高 4px）
        let alt_held = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
        if s.show_hp_bar || alt_held {
            let (w, h) = (s.size_px.clamp(16.0, 96.0), 4.0);
            let [cx, cy] = bar_center(s.screen, s.size_px, scene.viewport);
            let (back, fill) = Renderer::hp_colors();
            commands.spawn((
                Ephemeral3d,
                Sprite {
                    color: image_color(back),
                    custom_size: Some(Vec2::new(w, h)),
                    ..default()
                },
                Transform::from_xyz(cx, cy, 0.5),
            ));
            if s.hp_frac > 0.0 {
                let wf = w * s.hp_frac;
                commands.spawn((
                    Ephemeral3d,
                    Sprite {
                        color: image_color(fill),
                        custom_size: Some(Vec2::new(wf, h)),
                        ..default()
                    },
                    Transform::from_xyz(cx + (wf - w) * 0.5, cy, 0.6),
                ));
            }
        }
    }

    // 选中盘（2D 档同款 1.25×/0.30，S6-W1 多选每员一盘）
    for &sel in &scene.selection {
        if let Some(s) = scene.entity(sel) {
            let p = interp.pos(sel, s.world, now);
            let r = s.size_px * 0.5 * 1.25 * inv;
            spawn_decal(
                &mut commands,
                rt,
                &mut materials,
                p,
                r * 2.0,
                LIFT_SELECT,
                color::SELECT_RING,
                0.30,
            );
        }
    }

    // 命令落点标记（涨大 + 淡出，与 2D 档同款曲线）
    for m in &scene.markers {
        let t = m.progress.clamp(0.0, 1.0);
        let r = (7.0 + 11.0 * t) * inv;
        let c = match m.kind {
            MarkerKind::Move => color::MOVE_MARK,
            MarkerKind::Attack => color::ATTACK_MARK,
        };
        spawn_decal(
            &mut commands,
            rt,
            &mut materials,
            m.world,
            r * 2.0,
            LIFT_MARKER,
            c,
            0.75 * (1.0 - t),
        );
    }
}

fn image_color(c: Rgba) -> Color {
    Color::srgba_u8(c.r, c.g, c.b, c.a)
}
