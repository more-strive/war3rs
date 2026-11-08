//! 一次性装配（W7）：吃掉 [`Terrain3dSupply`]，建双相机、静态地形/装饰物/
//! 圆影网格、水面帧材质、岸浪帧桶、共享 billboard/贴花几何与悬停/瞄准
//! 贴花，留 [`Terrain3dRt`] 运行时。挂在 Startup 链 `spawn_name_tip` 之后
//! （CircleTex 已由 setup 注入）。

use std::collections::HashMap;

// bevy 0.19 拆 crate 后的稳定路径：ScalingMode/OrthographicProjection/ClearColor*
// 在 bevy_camera（render 面只剩 Camera/Camera2d/Camera3d 等组件 re-export）；
// RenderLayers 在 bevy_camera::visibility。
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColor, ClearColorConfig, OrthographicProjection, ScalingMode};
use bevy::prelude::*;

use crate::camera::Oblique;
use crate::color;
use crate::scene::model::impostor;
use crate::terrain3d::gpu;
use crate::terrain3d::gpu::GpuBlend;
use crate::terrain3d::gpu::GpuMesh;
use crate::terrain3d::{collect, Stats};

use super::super::tex::CircleTex;
use super::super::Viewer;
use super::mat::{gpu_image, mesh_of, rgba_alpha, unlit_mat};
use super::{Aim3d, Hover3d, Shore3d, Terrain3d, Terrain3dRt, Water3d, WaterRt, LIFT_OVERLAY};

pub(crate) fn boot_3d(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    circle: Option<Res<CircleTex>>,
    mut viewer: NonSendMut<Viewer>,
) {
    let Some(supply) = viewer.t3d_supply.take() else {
        return;
    };

    // ── 相机 ──
    let ob = Oblique::default_basis();
    let right = Vec3::from_array(ob.right);
    let up = Vec3::from_array(ob.up);
    let back = Vec3::from_array([-ob.fwd[0], -ob.fwd[1], -ob.fwd[2]]);
    // Camera3d：本地 +X/Y = 相机 right/up，+Z = 视线反向（bevy 相机看 −Z）
    commands.spawn((
        Camera3d::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        Camera {
            order: 0,
            clear_color: ClearColorConfig::Default,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            near: 10.0,
            far: 24000.0,
            scaling_mode: ScalingMode::WindowSize,
            scale: 1.0,
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_rotation(Quat::from_mat3(&Mat3::from_cols(right, up, back))),
        RenderLayers::layer(1),
    ));
    // Camera2d 覆盖机：恒等像素档（默认 Projection 即 WindowSize(1.0)/scale 1/
    // 平移 0），不清屏（3D 机已清），接住全部 bevy_ui 与像素空間精灵
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        bevy::ui::IsDefaultUiCamera,
    ));
    // 距离雾方程尚未接入 Bevy 管线；清屏固定用深色地面背景。w3i 中
    // 常见的紫色哨兵值只用于离线雾混合，不能直接成为窗口背景。
    commands.insert_resource(ClearColor(Color::srgb(0.04, 0.05, 0.07)));

    // ── 地形批次 → 静态网格 ──
    let mut stats = Stats::default();
    let batches = collect(
        &supply.terrain,
        supply.tiles.as_ref(),
        supply.water.as_ref(),
        true,
        supply.cliffs,
        &mut stats,
    );
    let mut ground_meshes = 0;
    for gm in gpu::batches_to_meshes(&batches, LIFT_OVERLAY) {
        spawn_grounded(
            &mut commands,
            &mut meshes,
            &mut images,
            &mut materials,
            &gm,
            Terrain3d,
        );
        ground_meshes += 1;
    }

    // ── 装饰物/崖面（绑定姿势世界烘模）+ 圆影 ──
    let (prop_meshes, shadows) = gpu::props_to_meshes(&supply.props, &supply.instances);
    let mut prop_batches = 0;
    for gm in &prop_meshes {
        spawn_grounded(
            &mut commands,
            &mut meshes,
            &mut images,
            &mut materials,
            gm,
            Terrain3d,
        );
        prop_batches += 1;
    }
    if let (Some(tex), false) = (supply.shadow.as_ref(), shadows.is_empty()) {
        let gm = gpu::shadow_mesh(&shadows, tex);
        spawn_grounded(
            &mut commands,
            &mut meshes,
            &mut images,
            &mut materials,
            &gm,
            Terrain3d,
        );
    }

    // ── 真贴图水面：几何一个实体，帧材质逐桶换 ──
    let mut water = None;
    if let Some(art) = supply.water {
        let n = art.frame_count();
        if n > 0 && gpu::has_water(&batches) {
            let gm = gpu::water_quads_to_mesh(&batches);
            let mesh = meshes.add(mesh_of(&gm));
            let mats: Vec<_> = (0..n)
                .map(|i| {
                    let t = art.frame_at(i as f32 * art.loop_ms() / n as f32);
                    materials.add(unlit_mat(
                        Some(images.add(gpu_image(t))),
                        Color::srgb(1.0, 1.0, 1.0),
                        GpuBlend::Blend,
                    ))
                })
                .collect();
            let entity = commands
                .spawn((
                    Water3d,
                    Terrain3d,
                    Mesh3d(mesh),
                    MeshMaterial3d(mats[0].clone()),
                    RenderLayers::layer(1),
                ))
                .id();
            water = Some(WaterRt { entity, mats, art });
        }
    }

    // ── 岸浪：帧桶面片集，逐桶可见性切换 ──
    let mut shore_buckets = 0;
    let mut shore_bucket_ms = 100.0;
    if let Some(art) = &supply.shore {
        let frames = gpu::shore_frames(art);
        shore_bucket_ms = frames.bucket_ms;
        shore_buckets = frames.frames.len();
        for (i, set) in frames.frames.iter().enumerate() {
            for gm in set {
                let mat = materials.add(unlit_mat(
                    Some(images.add(gpu_image(&gm.tex))),
                    Color::srgb(1.0, 1.0, 1.0),
                    gm.mode,
                ));
                commands.spawn((
                    Shore3d { bucket: i },
                    Terrain3d,
                    Mesh3d(meshes.add(mesh_of(gm))),
                    MeshMaterial3d(mat),
                    RenderLayers::layer(1),
                    Visibility::Hidden,
                ));
            }
        }
    }

    // ── 共享单元几何（billboard 板 / 贴花 quad）与悬停/瞄准贴花 ──
    let billboard_mesh = meshes.add(mesh_of(&gpu::impostor_quad(
        impostor::CANVAS_W as f32,
        impostor::CANVAS_H as f32,
        impostor::FEET,
        ob.right,
        ob.up,
    )));
    let decal_mesh = meshes.add(mesh_of(&gpu::ground_decal_quad()));
    let circle_image = circle.map(|c| c.0.clone()).unwrap_or_default();
    let select_mat = materials.add(unlit_mat(
        Some(circle_image.clone()),
        rgba_alpha(color::SELECT_RING, 0.30),
        GpuBlend::Blend,
    ));
    commands.spawn((
        Hover3d,
        Mesh3d(decal_mesh.clone()),
        MeshMaterial3d(select_mat),
        RenderLayers::layer(1),
        Visibility::Hidden,
    ));
    let aim_mat_point = materials.add(unlit_mat(
        Some(circle_image.clone()),
        rgba_alpha(color::AIM_RING, 0.35),
        GpuBlend::Blend,
    ));
    let aim_mat_unit = materials.add(unlit_mat(
        Some(circle_image.clone()),
        rgba_alpha(color::AIM_RING, 0.40),
        GpuBlend::Blend,
    ));
    commands.spawn((
        Aim3d,
        Mesh3d(decal_mesh.clone()),
        MeshMaterial3d(aim_mat_point.clone()),
        RenderLayers::layer(1),
        Visibility::Hidden,
    ));

    eprintln!(
        "[w3render] GPU 地形 boot：地形批 {ground_meshes} · 道具批 {prop_batches}（{} 摆放）· 影 {} · 岸浪桶 {shore_buckets} · 水面帧 {}",
        supply.instances.len(),
        shadows.len(),
        water.as_ref().map(|w| w.mats.len()).unwrap_or(0),
    );

    viewer.t3d = Some(Terrain3dRt {
        water,
        shore_buckets,
        shore_bucket_ms,
        elapsed_ms: 0.0,
        billboard_mesh,
        decal_mesh,
        circle_image,
        billboard_mats: HashMap::new(),
        decal_mats: HashMap::new(),
        aim_mat_point,
        aim_mat_unit,
    });
}

fn spawn_grounded(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    gm: &GpuMesh,
    marker: impl Bundle,
) {
    if gm.positions.is_empty() {
        return;
    }
    let mat = materials.add(unlit_mat(
        Some(images.add(gpu_image(&gm.tex))),
        Color::srgb(1.0, 1.0, 1.0),
        gm.mode,
    ));
    commands.spawn((
        marker,
        Mesh3d(meshes.add(mesh_of(gm))),
        MeshMaterial3d(mat),
        RenderLayers::layer(1),
    ));
}
