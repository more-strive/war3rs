//! 逐帧驱动（W7）：水面换帧 + 岸浪切桶（地图钟）+ 3D 相机跟随——
//! 都是「非单位」的世界面刷新，不碰 Ephemeral3d。

use bevy::prelude::*;

use super::super::Viewer;
use super::{Shore3d, Water3d};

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
