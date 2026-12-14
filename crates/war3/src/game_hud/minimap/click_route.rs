//! 小地图点击→相机平移目标组合层（E-0333 §Q2② 消费；HUD-MINIMAP-CLICK-W
//! R345 消费写码窗；零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0333.md` §Q2② 表钉；模型来源＝base_matrix/
//! dispatch 既有契约层组合，本件零新转录）：
//! - **`(u,v)→世界` M(+0x72c) 直算式**（§Q2② 按下/拖拽片段）：
//!   `wx = ((v·m[3] + u·m[0]) + m[6])`、`wy = ((u·m[1] + v·m[4]) + m[7])`
//!   ——m＝`M(+0x72c)`（重建体三项式产物，[`super::base_matrix::composite`]
//!   槽面）；无取整无钳制。
//! - **归一化**＝[`super::dispatch::norm_u`]／[`norm_v`]（`(x−x0)/(x1−x0)`
//!   f32 逐步；NormBox＝命中箱 `[+0x130/+0x138/+0x12c/+0x134]`）。
//! - **下游**＝`PanCameraTo` 产品面（`world_runtime::camera_fog::camera::
//!   pan_to`，FUN_6f344420 定速 3000 u/s——world_entry 链访问器承载）。
//!
//! **显式输入沿留（R345）**：NormBox 屏上值域（运行期帧布局拉取式写入面
//! 未取证＝不猜）与 m72c 运行期矩阵（重建触发链产品承载未接）——调用方
//! 供给；缺席＝结构化不派发如实。验收＝`tests/hud_minimap_click_r345.rs`。

use super::dispatch::{norm_u, norm_v, NormBox};
use super::Mat3;

/// 点击世界目标（§Q2② M(+0x72c) 直算式逐项转录；`[wx, wy]`）。
pub fn click_world(u: f32, v: f32, m72c: &Mat3) -> [f32; 2] {
    let wx = (v * m72c[3] + u * m72c[0]) + m72c[6];
    let wy = (u * m72c[1] + v * m72c[4]) + m72c[7];
    [wx, wy]
}

/// 点击→相机平移目标（屏像素→归一化→世界；界外/退化箱＝`None`——
/// 结构化不派发如实）。
pub fn minimap_pan_target(
    x_px: f32,
    y_px: f32,
    norm_box: &NormBox,
    m72c: &Mat3,
) -> Option<[f32; 2]> {
    let u = norm_u(x_px, norm_box);
    let v = norm_v(y_px, norm_box);
    Some(click_world(u, v, m72c))
}
