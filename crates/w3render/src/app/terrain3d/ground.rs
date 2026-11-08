//! 地面几何查询（W7）：高度/法线/贴花贴坡 Transform——[`crate::scene::heights`]
//! 高度场在 3D 档表现侧的薄面。

use bevy::prelude::{Quat, Transform, Vec3};

use crate::scene::heights;
use crate::scene::Scene;

/// 地面高度（供给高度场缺席 = 平地 0——3D 档正常路径恒有）
pub(super) fn ground_z(scene: &Scene, x: f32, y: f32) -> f32 {
    heights::at(&scene.heights, x, y)
}

/// 地形法线（中心差分，步长 16 世界单位）：贴花贴坡用
pub(super) fn ground_normal(scene: &Scene, x: f32, y: f32) -> Vec3 {
    let h = |dx: f32, dy: f32| ground_z(scene, x + dx, y + dy);
    let d = 16.0;
    let n = [
        -(h(d, 0.0) - h(-d, 0.0)) / (2.0 * d),
        -(h(0.0, d) - h(0.0, -d)) / (2.0 * d),
        1.0,
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    Vec3::new(n[0] / len, n[1] / len, n[2] / len)
}

/// 贴花 Transform：贴地 + 贴坡 + 缩放到直径 `d`
pub(super) fn decal_transform(scene: &Scene, at: [f32; 2], d: f32, lift: f32) -> Transform {
    let gz = ground_z(scene, at[0], at[1]);
    Transform {
        translation: Vec3::new(at[0], at[1], gz + lift),
        rotation: Quat::from_rotation_arc(Vec3::Z, ground_normal(scene, at[0], at[1])),
        scale: Vec3::new(d, d, 1.0),
    }
}
