//! 逐帧驱动（W7）：水面换帧 + 岸浪切桶（地图钟）+ 3D 相机跟随——
//! 都是「非单位」的世界面刷新，不碰 Ephemeral3d。

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::terrain3d::gpu::{self, PropInstance};

use super::super::Viewer;
use super::mat::{gpu_image, mesh_of, unlit_mat};
use super::{PropBaked, Shore3d, Water3d};

/// 水面换帧 + 岸浪切桶（地图钟推进；水/浪都在「Display」层——不参与模拟）
pub(crate) fn advance_water(
    mut viewer: NonSendMut<Viewer>,
    time: Res<Time>,
    mut water_q: Query<&mut MeshMaterial3d<StandardMaterial>, With<Water3d>>,
    mut shore_q: Query<(&Shore3d, &mut Visibility)>,
) {
    let Some(rt) = viewer.t3d.as_mut() else {
        return;
    };
    rt.elapsed_ms += time.delta_secs() * 1000.0;
    if let Some(w) = &rt.water {
        let idx = w.art.frame_index(rt.elapsed_ms).min(w.mats.len() - 1);
        if let Ok(mut mat) = water_q.get_mut(w.entity) {
            **mat = w.mats[idx].clone();
        }
    }
    if rt.shore_buckets > 0 {
        let bucket = (rt.elapsed_ms / rt.shore_bucket_ms) as usize % rt.shore_buckets;
        for (s, mut vis) in &mut shore_q {
            *vis = if s.bucket == bucket {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

/// 逐帧同步 3D 相机：眼位 = 中心（XY, z_ref）沿视线后退 2000，缩放互倒
/// （与 2D 档 sync_camera 同一语义）。朝向 boot 定死（基不变）
/// 3D 相机查询项（W7 的类型别名——独立别名防 clippy type_complexity
/// 挡 window 档门禁，hud/resources.rs 同款）
type Cam3dQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection),
    (With<Camera3d>, Without<Camera2d>),
>;

pub(crate) fn sync_camera_3d(viewer: NonSend<Viewer>, mut cam: Cam3dQuery) {
    let Some(scene) = &viewer.scene else { return };
    let Some(o) = &scene.camera.oblique else {
        return;
    };
    let Ok((mut t, mut proj)) = cam.single_mut() else {
        eprintln!("[w3render] 找不到 Camera3d，3D 档画面会是空的");
        return;
    };
    const EYE_BACK: f32 = 2000.0;
    let c = scene.camera.center;
    t.translation = Vec3::new(
        c[0] - o.fwd[0] * EYE_BACK,
        c[1] - o.fwd[1] * EYE_BACK,
        scene.camera.z_ref - o.fwd[2] * EYE_BACK,
    );
    if let Projection::Orthographic(p) = &mut *proj {
        p.scale = 1.0 / scene.camera.scale.max(1e-4);
    }
}
/// 装饰物死亡签名：ClientView 死亡 id 集 FNV-1a（BTreeMap id 序迭代 =
/// 确定性，§5.5）——变化才重烘（G3 渲染腿：树死可见）
pub(crate) fn dead_sig(view: &w3proto::ClientView) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for (&id, e) in &view.destructibles {
        if !e.alive {
            for b in id.to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        }
    }
    h
}

/// 活体过滤（G3 渲染腿）：`None` = 装饰物族（不下行恒画）；`Some(id)`
/// 查 ClientView——缺席（下行未达/空册）视作活，`alive=false` 摘
pub(crate) fn alive_instances(
    instances: &[PropInstance],
    view: &w3proto::ClientView,
) -> Vec<PropInstance> {
    instances
        .iter()
        .filter(|i| match i.destructible {
            None => true,
            Some(id) => view.destructibles.get(&id).map(|e| e.alive).unwrap_or(true),
        })
        .cloned()
        .collect()
}

/// 装饰物重烘（G3 渲染腿）：死亡签名变化才整体重烘 prop/影网格——
/// 树死可见（ClientView alive 原位翻 false → 下帧摘除）。签名不变时
/// 每帧只付一次 BTreeMap 遍历（DotA ~5.2K 条，60fps 预算内）。boot 不
/// 再烘焙装饰物——单一代码路径（本系统首帧必烘，`dead_sig` 初值 MAX）
pub(crate) fn refresh_props_3d(
    mut commands: Commands,
    mut viewer: NonSendMut<Viewer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    baked: Query<Entity, With<PropBaked>>,
) {
    let Viewer { view, t3d, .. } = &mut *viewer;
    let Some(rt) = t3d.as_mut() else {
        return;
    };
    if rt.instances.is_empty() {
        return;
    }
    let sig = dead_sig(view);
    if sig == rt.dead_sig {
        return;
    }
    rt.dead_sig = sig;
    for e in baked.iter() {
        commands.entity(e).despawn();
    }
    // 借用分离：先取走摆放表再借模型表（重烘产物攒本地，末尾一并归还）
    let owned = std::mem::take(&mut rt.instances);
    let filtered = alive_instances(&owned, view);
    let (prop_meshes, shadows) = gpu::props_to_meshes(&rt.props, &filtered);
    let mut fresh = Vec::new();
    for gm in &prop_meshes {
        let mat = materials.add(unlit_mat(
            Some(images.add(gpu_image(&gm.tex))),
            Color::srgb(1.0, 1.0, 1.0),
            gm.mode,
        ));
        fresh.push(
            commands
                .spawn((
                    PropBaked,
                    Mesh3d(meshes.add(mesh_of(gm))),
                    MeshMaterial3d(mat),
                    RenderLayers::layer(1),
                ))
                .id(),
        );
    }
    // 圆影批：树影随活体重算（死树影同步摘）
    if let Some(tex) = &rt.shadow {
        if !shadows.is_empty() {
            let gm = gpu::shadow_mesh(&shadows, tex);
            fresh.push(
                commands
                    .spawn((
                        PropBaked,
                        Mesh3d(meshes.add(mesh_of(&gm))),
                        MeshMaterial3d(materials.add(unlit_mat(
                            Some(images.add(gpu_image(&gm.tex))),
                            Color::srgb(1.0, 1.0, 1.0),
                            gm.mode,
                        ))),
                        RenderLayers::layer(1),
                    ))
                    .id(),
            );
        }
    }
    if let Some(tex) = &rt.shadow {
        if !shadows.is_empty() {
            let gm = gpu::shadow_mesh(&shadows, tex);
            fresh.push(
                commands
                    .spawn((
                        PropBaked,
                        Mesh3d(meshes.add(mesh_of(&gm))),
                        MeshMaterial3d(materials.add(unlit_mat(
                            Some(images.add(gpu_image(&gm.tex))),
                            Color::srgb(1.0, 1.0, 1.0),
                            gm.mode,
                        ))),
                        RenderLayers::layer(1),
                    ))
                    .id(),
            );
        }
    }
    rt.instances = owned;
    rt.prop_entities = fresh;
}

#[cfg(test)]
pub(crate) fn tests_inst(destructible: Option<u32>) -> PropInstance {
    PropInstance {
        model: 0,
        place: crate::model::Placement {
            at: [0.0, 0.0, 0.0],
            yaw: 0.0,
            scale: 1.0,
        },
        phase: 0.0,
        shadow: None,
        destructible,
    }
}
