//! 悬停光圈（227 刀记档余量③「悬停光标」，S4 打磨）：cursor 下的世界
//! 实体脚下一圈弱化圆盘——悬浮标签（254）答「叫什么」，光圈答
//! 「指的是谁」，点前即知命中目标（观战/新玩家判读项）。
//!
//! 选中盘（sync_units 的 SELECT_RING 圆盘）同族几何的放大弱化档：
//! 半径 1.45×半高（选中 1.25）/ 下移 0.30×半高同式 / 同色 SELECT_RING
//! 但 alpha 0.14（选中 0.30）——同时悬停+选中时两圈同心可辨。z 层
//! （268）：2D 路径压选中盘之下（选中优先可见）；modeled 单位自带
//! 圆影（impostor 内）会盖没影下盘圈，改压影之上、仍在金盘/选中盘
//! 之下。命中与 [`Scene::pick`] 同一套遮挡顺序（南压北、id 大后画），
//! 残影不命中（pick 内建过滤）。

use bevy::prelude::*;

use super::input::cursor_screen;
use super::tex::{to_color_a, z_of, CircleTex};
use super::Viewer;
use crate::color;

/// 悬停光圈的标记（全局恰一个，布线锁钉死）
#[derive(Component)]
pub(crate) struct HoverRing;

/// 悬停光圈常量：与选中盘（sync_units）同族的放大弱化档。
/// 半径 1.45×半高（选中 1.25——外圈包住选中盘）、alpha 0.14
/// （选中 0.30——弱到不抢「已选中」的语义）。
const HOVER_ALPHA: f32 = 0.14;

/// 光圈几何（纯函数）：半径与 y 偏移，`inv` = 1/相机缩放
/// （sync_units 的世界换算同式）。
pub(crate) fn hover_geo(size_px: f32, inv: f32) -> (f32, f32) {
    let half = size_px * 0.5;
    (half * 1.45 * inv, -half * 0.30 * inv)
}

/// 光圈 z 偏移（纯函数，268）：modeled 单位压自身圆影之上（+0.00012，
/// 金盘 +0.00015/选中盘 +0.0002 之下——悬停最弱层级也最低）；2D 路径
/// 维持选中盘（−0.0002）之下
pub(crate) fn hover_z(modeled: bool) -> f32 {
    if modeled {
        0.00012
    } else {
        -0.0003
    }
}

/// 悬停光圈节点（Startup 挂载，name_tip 同构；CircleTex 缺席 =
/// 白方块兜底，setup 先于本系统注入故正常路径恒有）
pub(super) fn spawn_hover_ring(mut commands: Commands, circle: Option<Res<CircleTex>>) {
    commands.spawn((
        HoverRing,
        Sprite {
            image: circle.map(|c| c.0.clone()).unwrap_or_default(),
            color: to_color_a(color::SELECT_RING, HOVER_ALPHA),
            custom_size: Some(Vec2::splat(0.0)),
            ..default()
        },
        Transform::default(),
        Visibility::Hidden,
    ));
}

/// 每帧刷新：cursor → scene.pick → 实体脚下定位/缩放/显隐。
pub(super) fn refresh_hover_ring(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    mut ring: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<HoverRing>>,
) {
    let Ok((mut xf, mut sprite, mut vis)) = ring.single_mut() else {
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
    // z：2D 路径压选中盘（z_of - 0.0002）之下——同悬停+选中时选中盘后画
    // 在上；modeled 单位自带圆影（impostor +0.0001 内，267）会盖没影下
    // 一切盘圈，改压影之上（+0.00012，金盘 +0.00015 与选中盘 +0.0002
    // 之下——悬停是最弱的提示，层级也最低）
    let modeled = viewer
        .models
        .as_ref()
        .map(|rt| super::models::is_modeled(rt, &viewer.view, s.id, s.kind, s.team))
        .unwrap_or(false);
    xf.translation = Vec3::new(
        s.world[0],
        s.world[1] + y_off,
        z_of(s.world[1]) + hover_z(modeled),
    );
    *vis = Visibility::Visible;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_ring_spawn_is_single_hidden_node() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_hover_ring(commands.reborrow(), None);
        }
        world.flush();
        let mut q = world.query::<(&HoverRing, &Visibility)>();
        let mut found = q.iter(&world);
        let (_, vis) = found.next().expect("恰一个 HoverRing");
        assert!(found.next().is_none(), "全局唯一");
        assert_eq!(*vis, Visibility::Hidden, "初始隐藏");
    }

    #[test]
    fn hover_geo_is_selection_family_scaled() {
        // 选中盘族：半径 ∝ 半高、下移 0.30×半高；本刀 1.45× 外圈包住选中 1.25×
        let (r, y_off) = hover_geo(50.0, 1.0);
        assert!((r - 36.25).abs() < 1e-6, "1.45 x half = 36.25, got {r}");
        assert!(
            (y_off + 7.5).abs() < 1e-6,
            "下移 0.30 x half = 7.5, got {y_off}"
        );
        // 相机缩放换算线性（inv 同 sync_units）
        let (r2, _) = hover_geo(50.0, 0.5);
        assert!((r2 - 18.125).abs() < 1e-6);
        // 与选中盘（1.25×）同实体同心时外圈严格更大
        let sel = 50.0 * 0.5 * 1.25;
        assert!(r > sel, "hover 外圈 {r} 应大于选中盘 {sel}");
    }

    /// 盘圈族 z 阶梯（268）：modeled 单位上 圆影(0.0001) < 悬停 < 金盘
    /// (0.00015) < 选中 (0.0002) < 血条 (0.0003)；2D 路径悬停压选中盘
    /// （-0.0002）之下
    #[test]
    fn hover_z_layers_above_shadow_but_below_discs() {
        const IMPOSTOR: f32 = 0.0001;
        const GOLD: f32 = 0.00015;
        let h = hover_z(true);
        assert!(h > IMPOSTOR, "modeled 悬停须压过圆影（impostor 内）");
        assert!(h < GOLD, "悬停压金盘（{GOLD}）之下，实际 {h}");
        let h2d = hover_z(false);
        assert!(h2d < -0.0002, "2D 悬停须在选中盘（-0.0002）之下");
    }
}
