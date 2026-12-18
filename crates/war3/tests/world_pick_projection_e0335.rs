//! 对局窗口点选投影纯函数向量（E-0335 Q4 点选谓词产品接线面；2026-12-18
//! MOUSE-SELECT-W 写码窗·用户报障「鼠标进入游戏后没有选中重渲染/点击效果」
//! 消费落码）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **权威面**：`docs/evidence/e0335.md` Q4（点选谓词 `FUN_6f37a620`＝投影
//!   →dist²→近优先→可选门取最近；光标屏幕坐标缓存域）＋E-0313 增补
//!   （INPUT-FHDRV-EV2）世界拾取结果域；模型单一源＝
//!   `war3::world_entry::project_world_to_screen`／[`war3::world_entry::
//!   PICK_RADIUS_PX`]（`src/world_entry/pick.rs`）。
//! - **投影几何**：与 `camstate::mouse_pan::unproject_ground` 互逆同向（屏幕
//!   y 向下→NDC y 向上；wgpu NDC z∈[0,1]；w>0 门）——R522 MOUSE-PAN-W
//!   既有显式承载面（产品等价声明见 pick.rs 模块头）。
//! - **向量域**：纯函数投影（NDC 映射/y 翻转/近平面-远平面-视口外/零尺寸
//!   门）＋平移缩放阵把目标世界点送到屏幕中心（酒馆近选端到端＝语料套件
//!   `dota_tavern_select_e0335::dota_window_pick_selects_tavern_at_cursor`，
//!   语料门内）。预期值=测试内几何恒等式，非实现输出回抄。
//!
//! # 边界
//!
//! 纯投影面：不建链、不拾取、不触语料（`cargo test -p war3 --test
//! world_pick_projection_e0335` 全环境可跑——lib test 门被 cmdbar_emit_core
//! 在途红阻塞〔R521 登记·非本窗面〕，本套件为本刀纯向量的可跑承载）。

use war3::world_entry::{project_world_to_screen, PICK_RADIUS_PX};

/// 恒等投影阵（列主序 I4）：NDC＝世界 xy，屏幕＝视口线性映射。
fn identity() -> [f32; 16] {
    let mut m = [0.0f32; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = 1.0;
    m[15] = 1.0;
    m
}

/// 平移＋缩放投影阵（列主序）：ndc=(world−t)/s——把指定世界点送到屏幕
/// 中心（相机真值面＝bin `game_camera::from_state`，bin 测试域）。
fn look_at_world(t: [f32; 2], s: f32) -> [f32; 16] {
    let mut m = [0.0f32; 16];
    m[0] = 1.0 / s;
    m[5] = 1.0 / s;
    m[10] = 1.0;
    m[12] = -t[0] / s;
    m[13] = -t[1] / s;
    m[15] = 1.0;
    m
}

#[test]
fn project_maps_ndc_with_y_flip() {
    let vp = identity();
    // NDC(0,0)（世界原点）→屏幕中心。
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.0, 0.0, 0.0]),
        Some([400.0, 300.0]),
        "世界原点→屏幕中心（y 翻转基线）"
    );
    // NDC x+ →屏幕右；NDC y+（世界上方）→屏幕上方（y 减）。
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.5, 0.0, 0.0]),
        Some([600.0, 300.0]),
        "NDC x+0.5→屏幕 x=0.75w"
    );
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.0, -0.5, 0.0]),
        Some([400.0, 450.0]),
        "NDC y−0.5→屏幕 y=0.75h（y 向下）"
    );
    // 视口四角（NDC ±1）。
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [1.0, 1.0, 0.0]),
        Some([800.0, 0.0]),
        "NDC(+1,+1)→右上角"
    );
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [-1.0, -1.0, 0.0]),
        Some([0.0, 600.0]),
        "NDC(−1,−1)→左下角"
    );
}

#[test]
fn project_rejects_depth_and_viewport_outsiders() {
    let vp = identity();
    // wgpu NDC z∈[0,1]（近平面 0/远平面 1）——域外即拒。
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.0, 0.0, -2.0]),
        None,
        "NDC z<0（近平面后）＝None"
    );
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.0, 0.0, 2.0]),
        None,
        "NDC z>1（远平面后）＝None"
    );
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.0, 0.0, -0.0]),
        Some([400.0, 300.0]),
        "NDC z=−0.0（IEEE 等值 +0.0）＝在近平面"
    );
    // 视口外（NDC |x|>1）＝None（候选门：引擎候选＝射线命中必在视口内）。
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [1.5, 0.0, 0.0]),
        None,
        "NDC x 越视口＝None"
    );
    assert_eq!(
        project_world_to_screen(&vp, [800.0, 600.0], [0.0, 1.2, 0.0]),
        None,
        "NDC y 越视口＝None"
    );
    // 零尺寸视口＝None。
    assert_eq!(
        project_world_to_screen(&vp, [0.0, 0.0], [0.0, 0.0, 0.0]),
        None,
        "零尺寸视口＝None"
    );
}

#[test]
fn translated_projection_centers_target_and_radius_relation() {
    let m = look_at_world([100.0, 200.0], 1000.0);
    let vp = [800.0, 600.0];
    // 目标世界点→屏幕中心。
    assert_eq!(
        project_world_to_screen(&m, vp, [100.0, 200.0, 0.0]),
        Some([400.0, 300.0]),
        "平移缩放阵把目标点送到屏幕中心"
    );
    // 缩放比几何：世界 60 单位≈24px（s=1000，x 半轴 400px/ndc 1.0→
    // 60/1000×400=24px）＝[`PICK_RADIUS_PX`] 的世界域当量——半径截断的
    // 可选性边界（拾取侧截断在语料套件端到端验）。
    let offset = project_world_to_screen(&m, vp, [100.0 + 60.0, 200.0, 0.0]).unwrap();
    let dx = offset[0] - 400.0;
    assert!(
        (dx - PICK_RADIUS_PX).abs() < 0.01,
        "60 世界单位→{dx}px≈半径"
    );
    // 半径外光标（屏幕角）距离远超半径——投影仍在（投影面无半径域）。
    let far = project_world_to_screen(&m, vp, [100.0, 200.0, 0.0]).unwrap();
    let ddx = far[0] - 5.0;
    let ddy = far[1] - 5.0;
    assert!(
        ddx * ddx + ddy * ddy > PICK_RADIUS_PX * PICK_RADIUS_PX,
        "中心↔屏幕角距离超半径"
    );
}
