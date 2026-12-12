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
//!   相机 up 的一般式=三角度轨三角组合（事实⑲），但其源域判读非直证
//!   （a0/a5/a6↔域值映射未证＝E-0295 未决④）且世界视图消费归属未对帐
//!   （E-0323 增补（CAM-EV2）沿留㊁）——**本刀以 up=ẑ 承载，roll≠0 位姿
//!   的原版 up 差异=沿留，不猜**。
//! - **域值=当前值投影**：补间（`active_tweens`）到期回写未接线（CAM-EV
//!   未决①④ 消费移交面）——本模块直读 `fields` 当前值（GetCameraField
//!   立即语义），补间逐帧步进=沿留。
//! - **边界钳制未接线**：`FUN_6f341a70` 边界投影+地形采样（E-0323 A6.4）
//!   产品面缺位——target 出地图域时按域值直投影（沿留）。

use war3::render::model3d::{
    look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295, Mat4, SceneCamera,
};
use war3::world_runtime::camera_fog::CameraState;

/// 对局相机帧（域值投影产物；四矩阵一次合成，消费方不得再自乘）。
pub struct GameCameraFrame {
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

/// 域值→相机帧（单一源；`width/height`=实际视口像素——E-0295 事实⑮
/// aspect=帧矩形宽/高）。
pub fn from_state(cam: &CameraState, width: f32, height: f32) -> GameCameraFrame {
    let scene = SceneCamera {
        eye: cam.eye_position(),
        at: cam.target_position(),
        fov: cam.get_field(3),
        near: cam.get_field(7),
        far: cam.get_field(1),
    };
    let aspect = width / height;
    let view = look_at_d3d_z_up(scene.eye, scene.at);
    let proj_raw = perspective_e0295(scene.fov, aspect, scene.near, scene.far);
    let proj = ndc_z_unit_range(&proj_raw);
    let view_proj = ndc_z_unit_range(&mat_mul(&proj_raw, &view));
    GameCameraFrame {
        scene,
        view_proj,
        view,
        proj,
    }
}
