//! 相机：世界坐标 ↔ 屏幕坐标、视野剔剔除、跟随夹取、缩放。
//!
//! # 两套 y 轴
//!
//! 世界是**数学向**（y 向北，和 w3e/w3i 一致），屏幕是**图像向**（y 向下）。
//! 全项目只有这里做一次翻转，别处一律传世界坐标——否则 y 会在各层之间
//! 被翻偶数次，表现为"地图上下颠倒但测试全绿"这种最难查的 bug。

use w3formats::w3e::{Terrain, TILE_SIZE};

/// 轴对齐矩形（世界单位）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Bounds {
    pub fn new(min: [f32; 2], max: [f32; 2]) -> Self {
        Self { min, max }
    }

    /// 地形覆盖的世界范围（w3e 原点 + 地块数 × 128）
    pub fn of_terrain(t: &Terrain) -> Self {
        Self {
            min: [t.offset_left, t.offset_bottom],
            max: [
                t.offset_left + t.tile_width() as f32 * TILE_SIZE,
                t.offset_bottom + t.tile_height() as f32 * TILE_SIZE,
            ],
        }
    }

    pub fn width(&self) -> f32 {
        self.max[0] - self.min[0]
    }
    pub fn height(&self) -> f32 {
        self.max[1] - self.min[1]
    }
    pub fn center(&self) -> [f32; 2] {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
        ]
    }
    pub fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= self.min[0] && p[0] <= self.max[0] && p[1] >= self.min[1] && p[1] <= self.max[1]
    }

    /// 外扩 `m` 世界单位（用于把精灵半径算进剔除范围）
    pub fn inflate(&self, m: f32) -> Self {
        Self {
            min: [self.min[0] - m, self.min[1] - m],
            max: [self.max[0] + m, self.max[1] + m],
        }
    }

    pub fn intersects(&self, o: &Bounds) -> bool {
        self.min[0] <= o.max[0]
            && self.max[0] >= o.min[0]
            && self.min[1] <= o.max[1]
            && self.max[1] >= o.min[1]
    }
}

/// 2D 正交相机。`scale` = 每世界单位对应多少像素。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub center: [f32; 2],
    pub scale: f32,
}

impl Camera {
    /// 最小缩放：整张 16384 跨度的地图塞进 1280 宽的窗口约需 0.078，留点余量
    pub const MIN_SCALE: f32 = 0.04;
    /// 最大缩放：约 640 世界单位满屏，够看清单个单位
    pub const MAX_SCALE: f32 = 4.0;
    /// 默认缩放：约 2560 世界单位满屏，接近原版交战视野
    pub const DEFAULT_SCALE: f32 = 0.5;

    pub fn new(center: [f32; 2], scale: f32) -> Self {
        Self {
            center,
            scale: scale.clamp(Self::MIN_SCALE, Self::MAX_SCALE),
        }
    }

    /// 让整张地图正好装进视口
    pub fn fit(bounds: &Bounds, viewport: [f32; 2]) -> Self {
        let s = (viewport[0] / bounds.width().max(1.0)).min(viewport[1] / bounds.height().max(1.0))
            * 0.98; // 留一点边，避免接缝像素被裁掉
        Self::new(bounds.center(), s)
    }

    pub fn half_view(&self, viewport: [f32; 2]) -> [f32; 2] {
        [
            viewport[0] * 0.5 / self.scale,
            viewport[1] * 0.5 / self.scale,
        ]
    }

    /// 世界 → 屏幕像素（原点左上，y 向下）
    pub fn world_to_screen(&self, w: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
        let s = self.scale;
        [
            viewport[0] * 0.5 + (w[0] - self.center[0]) * s,
            viewport[1] * 0.5 - (w[1] - self.center[1]) * s,
        ]
    }

    /// 屏幕像素 → 世界（点选、拖拽平移用）
    pub fn screen_to_world(&self, p: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
        let s = self.scale;
        [
            self.center[0] + (p[0] - viewport[0] * 0.5) / s,
            self.center[1] - (p[1] - viewport[1] * 0.5) / s,
        ]
    }

    /// 当前可见的世界矩形
    pub fn visible(&self, viewport: [f32; 2]) -> Bounds {
        let h = self.half_view(viewport);
        Bounds::new(
            [self.center[0] - h[0], self.center[1] - h[1]],
            [self.center[0] + h[0], self.center[1] + h[1]],
        )
    }

    /// 把相机中心夹回地图内。地图比视野窄的轴上**居中**而不是贴边——
    /// 贴边会让窗口一侧露出大片黑边，玩家会以为地图加载失败。
    pub fn clamp_to(&mut self, viewport: [f32; 2], bounds: &Bounds) {
        let h = self.half_view(viewport);
        let c = bounds.center();
        for axis in 0..2 {
            let extent = if axis == 0 {
                bounds.width()
            } else {
                bounds.height()
            };
            if extent <= h[axis] * 2.0 {
                self.center[axis] = c[axis];
            } else {
                self.center[axis] =
                    self.center[axis].clamp(bounds.min[axis] + h[axis], bounds.max[axis] - h[axis]);
            }
        }
    }

    /// 平滑跟随：每帧向目标靠 `t`（0..=1），1 表示硬跟随。
    ///
    /// 不用 `1 - exp(-k·dt)` 那种写法：它要在渲染层调 `exp`，
    /// 而本 crate 的兄弟 crate 正被 clippy 禁止一切超越函数以便逐 tick 哈希。
    /// 渲染层虽然不参与哈希，但保持同一种写法省得下次跨层复制粘贴时踩雷。
    pub fn follow(&mut self, target: [f32; 2], t: f32, viewport: [f32; 2], bounds: &Bounds) {
        let t = t.clamp(0.0, 1.0);
        for (c, tgt) in self.center.iter_mut().zip(target.iter()) {
            *c += (*tgt - *c) * t;
        }
        self.clamp_to(viewport, bounds);
    }

    /// 以屏幕锚点为中心缩放（锚点下的世界坐标保持不动）
    pub fn zoom_at(&mut self, factor: f32, anchor: [f32; 2], viewport: [f32; 2], bounds: &Bounds) {
        let before = self.screen_to_world(anchor, viewport);
        self.scale = (self.scale * factor).clamp(Self::MIN_SCALE, Self::MAX_SCALE);
        let after = self.screen_to_world(anchor, viewport);
        self.center[0] += before[0] - after[0];
        self.center[1] += before[1] - after[1];
        self.clamp_to(viewport, bounds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VP: [f32; 2] = [1280.0, 720.0];

    fn bounds() -> Bounds {
        Bounds::new([-8192.0, -8192.0], [8192.0, 8192.0])
    }

    #[test]
    fn center_maps_to_viewport_center() {
        let cam = Camera::new([100.0, -50.0], 0.5);
        let s = cam.world_to_screen([100.0, -50.0], VP);
        assert!((s[0] - VP[0] * 0.5).abs() < 1e-3);
        assert!((s[1] - VP[1] * 0.5).abs() < 1e-3);
    }

    #[test]
    fn y_axis_flips_between_world_and_screen() {
        let cam = Camera::new([0.0, 0.0], 1.0);
        // 世界 +y 是北，屏幕上应当在上方（更小的 y）
        let north = cam.world_to_screen([0.0, 100.0], VP);
        let south = cam.world_to_screen([0.0, -100.0], VP);
        assert!(north[1] < VP[1] * 0.5);
        assert!(south[1] > VP[1] * 0.5);
    }

    #[test]
    fn screen_and_world_roundtrip() {
        let cam = Camera::new([1234.5, -987.25], 0.37);
        for p in [[0.0, 0.0], [640.0, 360.0], [1279.0, 719.0], [17.0, 700.0]] {
            let w = cam.screen_to_world(p, VP);
            let back = cam.world_to_screen(w, VP);
            assert!((back[0] - p[0]).abs() < 1e-2, "{p:?} → {back:?}");
            assert!((back[1] - p[1]).abs() < 1e-2, "{p:?} → {back:?}");
        }
    }

    #[test]
    fn clamp_keeps_view_inside_map() {
        let b = bounds();
        let mut cam = Camera::new([99999.0, -99999.0], 0.5);
        cam.clamp_to(VP, &b);
        let v = cam.visible(VP);
        assert!(v.min[0] >= b.min[0] - 1e-3);
        assert!(v.max[0] <= b.max[0] + 1e-3);
        assert!(v.min[1] >= b.min[1] - 1e-3);
        assert!(v.max[1] <= b.max[1] + 1e-3);
    }

    #[test]
    fn clamp_centers_axis_when_map_narrower_than_view() {
        // 地图只有 200 宽，视野 2560 宽：应居中，而不是贴到 min 边
        let b = Bounds::new([-100.0, -100.0], [100.0, 100.0]);
        let mut cam = Camera::new([500.0, 500.0], 0.5);
        cam.clamp_to(VP, &b);
        assert!((cam.center[0] - b.center()[0]).abs() < 1e-3);
        assert!((cam.center[1] - b.center()[1]).abs() < 1e-3);
    }

    #[test]
    fn follow_converges_and_never_overshoots_past_clamp() {
        let b = bounds();
        let mut cam = Camera::new([0.0, 0.0], 0.5);
        let target = [3000.0, 2000.0];
        let mut prev = cam.center;
        for _ in 0..200 {
            cam.follow(target, 0.1, VP, &b);
            // 单调靠近，不越过目标
            assert!(cam.center[0] >= prev[0] - 1e-3);
            assert!(cam.center[0] <= target[0] + 1e-3);
            prev = cam.center;
        }
        assert!((cam.center[0] - target[0]).abs() < 5.0);
    }

    #[test]
    fn zoom_at_keeps_anchor_world_fixed() {
        let b = bounds();
        let mut cam = Camera::new([500.0, 500.0], 0.5);
        let anchor = [900.0, 300.0];
        let before = cam.screen_to_world(anchor, VP);
        cam.zoom_at(1.8, anchor, VP, &b);
        let after = cam.screen_to_world(anchor, VP);
        assert!(
            (before[0] - after[0]).abs() < 1e-2,
            "{before:?} vs {after:?}"
        );
        assert!(
            (before[1] - after[1]).abs() < 1e-2,
            "{before:?} vs {after:?}"
        );
    }

    #[test]
    fn zoom_respects_limits() {
        let b = bounds();
        let mut cam = Camera::new([0.0, 0.0], 0.5);
        for _ in 0..100 {
            cam.zoom_at(0.5, [640.0, 360.0], VP, &b);
        }
        assert!(cam.scale >= Camera::MIN_SCALE - 1e-6);
        for _ in 0..200 {
            cam.zoom_at(2.0, [640.0, 360.0], VP, &b);
        }
        assert!(cam.scale <= Camera::MAX_SCALE + 1e-6);
    }

    #[test]
    fn fit_shows_whole_map() {
        let b = bounds();
        let cam = Camera::fit(&b, VP);
        let v = cam.visible(VP);
        assert!(v.width() >= b.width() - 1.0);
        assert!(v.height() >= b.height() - 1.0);
    }
}
