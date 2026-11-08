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

/// 斜视投影基（W7 GPU 地形）：与离线 `terrain3d::View` / 单位 impostor
/// 同一套 yaw/pitch 正交基（[`Self::DEFAULT`] = yaw 90° / pitch 52°——从南
/// 向北俯视，单位 impostor 画布就是按它光栅的，两边天然同一视角）。
///
/// `Camera` 持有它之后 [`Camera::project3`]/[`Camera::ground_unproject`]
/// 走三维投影；**所有 2D 方法（`world_to_screen`/`screen_to_world`）保持
/// 原俯视语义不变**——斜视只在 `Some` 时由调用方显式走 3D 入口，
/// flat 档（`None`，默认）的每一条像素断言零漂移。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oblique {
    /// 屏幕右方向（世界系单位向量）。yaw 90° 时恰为 +x
    pub right: [f32; 3],
    /// 屏幕上方向（世界系单位向量）
    pub up: [f32; 3],
    /// 视线方向（从眼睛指向场景）
    pub fwd: [f32; 3],
}

impl Oblique {
    /// 与单位 impostor 的 `VIEW_YAW_DEG`/`VIEW_PITCH_DEG` 同值（90/52）。
    /// 不直接 import 那两个常量：scene 子树有自己的演进节奏（R3 余量），
    /// 这里复制数值 + 注释互指，改一处查另一处
    pub const DEFAULT_YAW_DEG: f32 = 90.0;
    pub const DEFAULT_PITCH_DEG: f32 = 52.0;

    /// 由 yaw/pitch 构基（公式与离线 `model::View::new` 逐字相同——同一
    /// 套右手系，两条路径的屏幕坐标才有逐像素可比性）
    #[allow(clippy::disallowed_methods)]
    pub fn new(yaw_deg: f32, pitch_deg: f32) -> Self {
        let yaw = yaw_deg.to_radians();
        let pitch = pitch_deg.to_radians();
        let fwd = normalize3([
            -yaw.cos() * pitch.cos(),
            yaw.sin() * pitch.cos(),
            -pitch.sin(),
        ]);
        let right = normalize3(cross3(fwd, [0.0, 0.0, 1.0]));
        let up = cross3(right, fwd);
        Self { right, up, fwd }
    }

    pub fn default_basis() -> Self {
        Self::new(Self::DEFAULT_YAW_DEG, Self::DEFAULT_PITCH_DEG)
    }

    /// 俯角的余切（水平分量 / 竖直分量）：每降 1 单位高度视线向前多走
    /// 多少水平距离——剔除外扩量用。只许 sqrt（IEEE 精确），hypot 禁用
    pub fn pitch_cotan(&self) -> f32 {
        let horiz = (self.fwd[0] * self.fwd[0] + self.fwd[1] * self.fwd[1]).sqrt();
        horiz.max(1e-6) / self.fwd[2].abs().max(1e-6)
    }
}

/// 斜视档同屏竖直方向的地面跨度放大系数 = 1/sin(俯角)：
/// 视线斜穿地面，等高线上相邻两点的屏幕 y 差被 1/sin 压缩，反过来同一
/// 屏高覆盖的地面南北跨度放大 1/sin（52° 时约 1.27）。只用 sqrt（hypot 禁用）
fn oblique_y_stretch(o: &Oblique) -> f32 {
    // 地面沿视线水平分量投影到屏幕上方向，跨度放大 = 1/|fwd.z|
    // （即 1/sin(pitch)）。使用水平分量会得到 1/cos(pitch)，把视野
    // 过度外扩约 28%，造成远处实体过早进入批次。
    1.0 / o.fwd[2].abs().max(1e-6)
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 2D 正交相机。`scale` = 每世界单位对应多少像素。
///
/// `oblique`（W7）= `Some` 时这是一台**斜俯视正交相机**：`center` 仍是
/// 注视的地面点（x/y），`z_ref` 是该点的高程（每帧由场景层从 w3e 采样
/// 回填——投影中心钉在注视地面上，镜头平移时画面不整体上下漂）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub center: [f32; 2],
    pub scale: f32,
    /// 斜视基（W7）；`None` = 正俯视（本刀之前的全部行为）
    pub oblique: Option<Oblique>,
    /// 注视点高程（W7 斜视档用；flat 档恒 0 且不参与任何计算）
    pub z_ref: f32,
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
            oblique: None,
            z_ref: 0.0,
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

    /// 世界 → 屏幕像素（原点左上，y 向下）。
    ///
    /// **只做俯视 2D**（忽略高度）：斜视档的三维投影走 [`Self::project3`]，
    /// 两个入口分开是刻意的——把 z 偷偷塞进这个函数会让 flat 档的既有
    /// 调用点（HUD/小地图/测试）在斜视档悄悄拿错坐标，错误面不可控。
    pub fn world_to_screen(&self, w: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
        let s = self.scale;
        [
            viewport[0] * 0.5 + (w[0] - self.center[0]) * s,
            viewport[1] * 0.5 - (w[1] - self.center[1]) * s,
        ]
    }

    /// 屏幕像素 → 世界（点选、拖拽平移用）。
    ///
    /// 同 [`Self::world_to_screen`]：只做俯视 2D。斜视档的落点反投影走
    /// [`Self::ground_unproject`]
    pub fn screen_to_world(&self, p: [f32; 2], viewport: [f32; 2]) -> [f32; 2] {
        let s = self.scale;
        [
            self.center[0] + (p[0] - viewport[0] * 0.5) / s,
            self.center[1] - (p[1] - viewport[1] * 0.5) / s,
        ]
    }

    /// 三维世界点 → 屏幕像素（W7 斜视档）。flat 档等价
    /// [`Self::world_to_screen`]（z 被忽略）——单一入口让调用方不用分档。
    pub fn project3(&self, p: [f32; 3], viewport: [f32; 2]) -> [f32; 2] {
        let Some(o) = self.oblique else {
            return self.world_to_screen([p[0], p[1]], viewport);
        };
        let c = [self.center[0], self.center[1], self.z_ref];
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let s = self.scale;
        [
            viewport[0] * 0.5 + dot3(d, o.right) * s,
            viewport[1] * 0.5 - dot3(d, o.up) * s,
        ]
    }

    /// 屏幕像素 → 地面点（W7 斜视档）：沿视线迭代贴地（高度场不是平面，
    /// 一次相交解不出来；52° 俯角下 6 轮固定迭代收敛到亚世界单位）。
    ///
    /// `gz` 是地面高度采样器（w3e 双线性）。flat 档等价
    /// [`Self::screen_to_world`]（`gz` 不被调用）
    pub fn ground_unproject(
        &self,
        screen: [f32; 2],
        viewport: [f32; 2],
        gz: impl Fn([f32; 2]) -> f32,
    ) -> [f32; 2] {
        let Some(o) = self.oblique else {
            return self.screen_to_world(screen, viewport);
        };
        let s = self.scale;
        // 视线经过的参考点：注视中心 + 屏幕偏移（视平面内）
        let c = [self.center[0], self.center[1], self.z_ref];
        let rx = (screen[0] - viewport[0] * 0.5) / s;
        let uy = (viewport[1] * 0.5 - screen[1]) / s;
        let q = [
            c[0] + o.right[0] * rx + o.up[0] * uy,
            c[1] + o.right[1] * rx + o.up[1] * uy,
            c[2] + o.right[2] * rx + o.up[2] * uy,
        ];
        // 沿 fwd 走 t 到达地面：q + t·fwd，解 q_z + t·fwd_z = gz(xy(t))。
        // 迭代：用上一轮 xy 的地面高度更新 t（fwd_z < 0，朝下看）。
        // 单独 .min(-1e-3) 是负值防御：几乎平视时步长有界，不发散
        let fz = o.fwd[2].min(-1e-3);
        let (mut x, mut y) = (q[0], q[1]);
        let mut t;
        for _ in 0..12 {
            t = (gz([x, y]) - q[2]) / fz;
            x = q[0] + o.fwd[0] * t;
            y = q[1] + o.fwd[1] * t;
        }
        [x, y]
    }

    /// 当前可见的世界矩形（W7 斜视档：俯视口径的保守外扩）。
    ///
    /// [`Self::visible`] 保持精确俯视语义不动（小地图/HUD/既有测试零漂移）；
    /// 斜视档剔除走本方法——视线斜穿高度场，屏幕上沿/下沿能看到的地面比
    /// 正俯视更远（坡顶会从「画面外」探进来），外扩量 = 半视高
    /// ×(1/sin(俯角)−1) + 高差 × cot(俯角)，宁多画不少画，
    /// 不参与任何投影计算。flat 档（`oblique = None`）退化为 `visible`
    pub fn visible_span(&self, viewport: [f32; 2], z_span: f32) -> Bounds {
        let h = self.half_view(viewport);
        let (mut lo, mut hi) = (
            [self.center[0] - h[0], self.center[1] - h[1]],
            [self.center[0] + h[0], self.center[1] + h[1]],
        );
        if let Some(o) = self.oblique {
            let extra = h[1] * (oblique_y_stretch(&o) - 1.0) + z_span * o.pitch_cotan();
            lo[1] -= extra;
            hi[1] += extra;
        }
        Bounds::new(lo, hi)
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

    // ---- W7 斜视档 ----

    fn oblique_cam() -> Camera {
        let mut c = Camera::new([1000.0, -2000.0], 0.5);
        c.oblique = Some(Oblique::default_basis());
        c.z_ref = 512.0;
        c
    }

    #[test]
    fn oblique_basis_matches_impostor_view() {
        // 与 impostor/离线 render3d 同 yaw90/pitch52：sin52≈0.788, cos52≈0.616
        let o = Oblique::default_basis();
        assert!((o.right[0] - 1.0).abs() < 1e-5, "{:?}", o.right);
        assert!(o.right[1].abs() < 1e-5 && o.right[2].abs() < 1e-5);
        assert!((o.up[1] - 0.788).abs() < 1e-3, "{:?}", o.up);
        assert!((o.up[2] - 0.616).abs() < 1e-3, "{:?}", o.up);
        assert!(o.up[0].abs() < 1e-5);
        assert!((o.fwd[1] - 0.616).abs() < 1e-3 && (o.fwd[2] + 0.788).abs() < 1e-3);
        // 基是正交归一的（右手系：right×up = -fwd 方向上屏幕 z）
        let ru = cross3(o.right, o.up);
        for (r, f) in ru.iter().zip(o.fwd.iter()) {
            assert!((r + f).abs() < 1e-5, "基不正交");
        }
    }

    #[test]
    fn project3_flat_equals_world_to_screen() {
        let cam = Camera::new([123.0, 456.0], 0.37);
        let p3 = cam.project3([900.0, -100.0, 777.0], VP);
        let p2 = cam.world_to_screen([900.0, -100.0], VP);
        assert!((p3[0] - p2[0]).abs() < 1e-4 && (p3[1] - p2[1]).abs() < 1e-4);
    }

    #[test]
    fn oblique_center_projects_to_screen_center() {
        let cam = oblique_cam();
        let c = [cam.center[0], cam.center[1], cam.z_ref];
        let s = cam.project3(c, VP);
        assert!((s[0] - VP[0] * 0.5).abs() < 1e-3, "{s:?}");
        assert!((s[1] - VP[1] * 0.5).abs() < 1e-3, "{s:?}");
    }

    #[test]
    fn oblique_higher_point_shifts_screen_up() {
        let cam = oblique_cam();
        let base = cam.project3([2000.0, 0.0, 512.0], VP);
        let peak = cam.project3([2000.0, 0.0, 1024.0], VP);
        assert!(peak[1] < base[1] - 100.0, "高度感：越高的点屏幕 y 越小");
        // 东移只动 x：right = (1,0,0) 时纯水平位移不改屏幕 y
        let east = cam.project3([2100.0, 0.0, 512.0], VP);
        assert!((east[1] - base[1]).abs() < 1e-3);
    }

    #[test]
    fn oblique_roundtrip_on_flat_ground() {
        let cam = oblique_cam();
        let z = cam.z_ref;
        for w in [
            [cam.center[0], cam.center[1]],
            [3000.0, -500.0],
            [-800.0, 4000.0],
        ] {
            let s = cam.project3([w[0], w[1], z], VP);
            let back = cam.ground_unproject(s, VP, |_| z);
            assert!(
                (back[0] - w[0]).abs() < 0.5 && (back[1] - w[1]).abs() < 0.5,
                "{w:?} → {s:?} → {back:?}"
            );
        }
    }

    #[test]
    fn oblique_roundtrip_on_sloped_ground() {
        // 沿视线方向的斜坡（z = 512 + 0.4·y）是最不利情形：一次相交解不出，
        // 迭代贴地要收敛
        let cam = oblique_cam();
        let gz = |p: [f32; 2]| 512.0 + 0.4 * p[1];
        for w in [[500.0, 800.0], [-2500.0, -1500.0]] {
            let s = cam.project3([w[0], w[1], gz(w)], VP);
            let back = cam.ground_unproject(s, VP, gz);
            assert!(
                (back[0] - w[0]).abs() < 0.5 && (back[1] - w[1]).abs() < 0.5,
                "{w:?} → {s:?} → {back:?}"
            );
        }
    }

    #[test]
    fn ground_unproject_flat_ignores_gz() {
        let cam = Camera::new([10.0, 20.0], 0.5);
        let s = [640.0, 360.0];
        let a = cam.ground_unproject(s, VP, |p| 999.0 * p[0]);
        let b = cam.screen_to_world(s, VP);
        assert!((a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4);
    }

    #[test]
    fn visible_span_flat_equals_visible() {
        let cam = Camera::new([0.0, 0.0], 0.5);
        let a = cam.visible_span(VP, 768.0);
        let b = cam.visible(VP);
        assert_eq!(a, b);
    }

    #[test]
    fn visible_span_oblique_expands_y_only() {
        let cam = oblique_cam();
        let flat = Camera::new(cam.center, cam.scale).visible(VP);
        let span = cam.visible_span(VP, 768.0);
        assert_eq!(span.min[0], flat.min[0]);
        assert_eq!(span.max[0], flat.max[0]);
        // 52°：半视高 720 ⇒ 720×(1.27−1)≈194；高差 768×cot52°≈600；
        // 合计≈794。
        let extra_lo = flat.min[1] - span.min[1];
        let extra_hi = span.max[1] - flat.max[1];
        assert!(extra_lo > 700.0 && extra_lo < 900.0, "{extra_lo}");
        assert!((extra_hi - extra_lo).abs() < 1e-3);
    }
}
