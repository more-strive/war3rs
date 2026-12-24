//! 对局相机域值→呈现相机投影（CAM-W 刀，2026-12-12 WORLD-BLANK 沿留①消费；
//! 零 REA job）。
//!
//! 证据链（全部既有 E-ID）：
//! - **E-0323 C1/C5/A6.3**（CAM-EV/EV2 定谳面）：`CCameraWar3` 域值→
//!   eye/target=镜头球坐标导出（target + distance/aoa/rotation/zoffset，
//!   与 E-0254 视图矩阵一致）——[`crate::world_runtime::camera_fog::CameraState::
//!   eye_position`]/[`target_position`] 产品承载已由 `battle_camera_fog_e0323`
//!   真字节对拍锁定；本模块只打包域值读面（`get_field` 直读，A4.1 语义）。
//! - **E-0254 WRES-EV §1**：3D 透视构造体 `FUN_6f0d31d0`（fov 修正式
//!   `1/tan(fov·0.5/√(aspect²+1))`、D3D z 域；aspect=帧矩形宽/高）与
//!   look-at 基构造体 `FUN_6f0d2ad0`——全库唯一 3D 透视/look-at 站
//!   （E-0295 事实⑭⑮），菜单背景相机支（`bg_camera_mvp_e0295`）已消费
//!   同式；本刀把**世界相机域**接上同一公式面（单一源升级）。
//! - **域值缺省**＝Reset 0 档表（E-0323 A 系：distance 1650/FARZ 5000/
//!   AOA 304°/FOV 70°/ROLL 0/ROTATION 90°/ZOFFSET 0/NEARZ 100）。
//!
//! 承载声明（不冒充原版，逐条登记）：
//! - **up=ẑ 承载**：视图基用 [`look_at_d3d_z_up`]（≡原版 `FUN_6f0d2ad0`
//!   当 up∥ẑ——E-0295 事实⑲ 菜单相机三角度=0 时逐元素等价成立）。对局
//!   相机 up 的一般式=三角度轨三角组合（事实⑲；CAM-EV3 已钉 a0/a6↔记录
//!   域映射，但**场景相机对象载荷每帧同步方未定位＝CAM-EV3 新沿留㊀**）
//!   ——**本刀维持 up=ẑ 承载，roll≠0 位姿的原版 up 差异=沿留，不猜**。
//! - **域值=当前值投影**：`fields` 当前值=补间/旋转角逐帧推进后的值
//!   （CAM-TWEEN＋CAM-TICK `camera_step_dt` 接线）。
//! - **边界钳制**（CAM-TICK 2026-12-12 接线）：`CameraState::boundary`
//!   显式输入四界（CAM-EV3 ⑤ 定谳结构）；`None`=不钳——未装配域=零扰动。
//! - **噪声**（CAM-TICK 2026-12-12 接线）：target 侧（⑽）与 source/eye 侧
//!   （CAM-EV3 ④）偏移按发生器走值施加（基线每帧重导出非累积）；seed=
//!   显式输入（⑿ RNG 沿留）——未 seed 零态=零位移。

use war3::render::model3d::{
    look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295, Mat4, SceneCamera,
};
use war3::render::viewport_station::ViewportOutcome;
use war3::world_runtime::camera_fog::CameraState;

/// 对局相机帧（域值投影产物；四矩阵一次合成，消费方不得再自乘）。
pub struct GameCameraFrame {
    pub aspect: f32,
    viewport: ViewportOutcome,
    host_height: f32,
    /// 域值打包（eye/at/fov/near/far——E-0323 域语义）。
    pub scene: SceneCamera,
    /// 视图投影（`ndc∘(透视×基)`——与 `bg_camera_mvp_e0295` 同式；模型层
    /// `WorldModelsGpu::view_proj` 与地形层 `write_view_proj` 消费）。
    pub view_proj: Mat4,
    /// 视图基半（粒子视空间网格上传消费）。
    pub view: Mat4,
    /// 投影半（NDC 域适配后；粒子 PRE2 uniform 消费）。
    pub proj: Mat4,
}

impl GameCameraFrame {
    pub fn size(&self) -> [f32; 2] {
        [self.viewport.px_w, self.viewport.px_h]
    }

    /// 拾取与订单使用世界帧局部坐标。上下 HUD 带不参与世界命中。
    pub fn local_cursor(&self, [x, y]: [f32; 2]) -> Option<[f32; 2]> {
        let x = x - self.viewport.px_x1;
        let y = y - self.viewport.top(self.host_height);
        ((0.0..self.viewport.px_w).contains(&x) && (0.0..self.viewport.px_h).contains(&y))
            .then_some([x, y])
    }

    /// 中键拖动与边缘滚屏共享客户区光标。将全宽世界帧的 clip Y 映回客户区，
    /// 保持边缘滚屏使用原来的整窗边界。
    pub fn client_view_proj(&self) -> Mat4 {
        let mut m = self.view_proj;
        let h = self.host_height.max(1.0);
        let scale = self.viewport.px_h / h;
        let shift = 1.0 - (2.0 * self.viewport.top(h) + self.viewport.px_h) / h;
        for col in m.chunks_exact_mut(4) {
            col[1] = scale * col[1] + shift * col[3];
        }
        m
    }
}

/// 域值→相机帧（单一源；`width/height`=宿主像素——E-0295 事实⑮
/// aspect=帧矩形宽/高）。CAM-TICK 2026-12-12：eye/at 切换为渲染读面
/// [`render_eye_position`]/[`render_target_position`]（rotate 合成→边界
/// 钳制→噪声偏移；未启用域=零扰动，`battle_camera_fog_e0323` 契约由
/// 原读面锁维持）。
pub fn from_state(cam: &CameraState, width: f32, height: f32) -> GameCameraFrame {
    let scene = SceneCamera {
        eye: cam.render_eye_position(),
        at: cam.render_target_position(),
        fov: cam.get_field(3),
        near: cam.get_field(7),
        far: cam.get_field(1),
    };
    let viewport =
        ViewportOutcome::for_frame(war3::game_hud::frame_chain::world_viewport(), width, height);
    let aspect = viewport.px_w.max(1.0) / viewport.px_h.max(1.0);
    let view = look_at_d3d_z_up(scene.eye, scene.at);
    let proj_raw = perspective_e0295(scene.fov, aspect, scene.near, scene.far);
    let proj = ndc_z_unit_range(&proj_raw);
    let view_proj = ndc_z_unit_range(&mat_mul(&proj_raw, &view));
    GameCameraFrame {
        viewport,
        host_height: height,
        aspect,
        scene,
        view_proj,
        view,
        proj,
    }
}

/// 4×4 逆矩阵（高斯-约当；CMD-CARD-W 待目标点反投影输入——**显式产品
/// 推导非引擎转录**：引擎 unproject 核 `FUN_6f3747f0`/frustum 捕获通道
/// 沿留，本函数只服务点单下发世界点这一呈现域算术）。奇异（行约简零
/// 主元）＝None。
pub(super) fn mat4_inverse(m: &Mat4) -> Option<Mat4> {
    let mut a = *m;
    let mut inv = [
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ];
    for col in 0..4 {
        // 选主元。
        let (pivot, _) = (col..4).map(|r| (r, a[r * 4 + col].abs())).fold(
            (col, a[col * 4 + col].abs()),
            |(pr, pv), (r, v)| {
                if v > pv {
                    (r, v)
                } else {
                    (pr, pv)
                }
            },
        );
        if a[pivot * 4 + col].abs() < 1e-12 {
            return None;
        }
        if pivot != col {
            for k in 0..4 {
                a.swap(col * 4 + k, pivot * 4 + k);
                inv.swap(col * 4 + k, pivot * 4 + k);
            }
        }
        let d = a[col * 4 + col];
        for k in 0..4 {
            a[col * 4 + k] /= d;
            inv[col * 4 + k] /= d;
        }
        for r in 0..4 {
            if r == col {
                continue;
            }
            let f = a[r * 4 + col];
            if f == 0.0 {
                continue;
            }
            for k in 0..4 {
                a[r * 4 + k] -= f * a[col * 4 + k];
                inv[r * 4 + k] -= f * inv[col * 4 + k];
            }
        }
    }
    Some(inv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use war3::world_entry::project_world_to_screen;

    #[test]
    fn world_viewport_edges_and_camera_input() {
        let cam = CameraState::new();
        for (w, h, top, end) in [
            (800., 600., 20., 471.),
            (1280., 720., 24., 565.),
            (1366., 768., 26., 602.),
            (1920., 1080., 36., 847.),
            (2560., 1440., 48., 1129.),
        ] {
            let frame = from_state(&cam, w, h);
            assert_eq!(frame.size(), [w, end - top]);
            assert_eq!(frame.aspect, w / (end - top));
            assert_eq!(frame.local_cursor([0., top]), Some([0., 0.]));
            assert_eq!(frame.local_cursor([0., top - 1.]), None);
            assert_eq!(frame.local_cursor([0., end]), None);
            assert_eq!(frame.local_cursor([w, top]), None);
            let client = frame.client_view_proj();
            let target = frame.scene.at;
            let [x, y] = project_world_to_screen(&client, [w, h], target).unwrap();
            assert!((x - w * 0.5).abs() < 0.001 && (y - (top + end) * 0.5).abs() < 0.001);
            let p = [target[0] + 120., target[1] - 60., target[2]];
            let cursor = project_world_to_screen(&client, [w, h], p).unwrap();
            let local = frame.local_cursor(cursor).unwrap();
            let inv = mat4_inverse(&frame.view_proj).unwrap();
            let hit = war3::camstate::unproject_ground(&inv, frame.size(), local, p[2]).unwrap();
            assert!((hit[0] - p[0]).abs() < 0.02 && (hit[1] - p[1]).abs() < 0.02);
        }
    }
}
