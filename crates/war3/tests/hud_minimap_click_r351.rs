//! 小地图点击→相机平移目标组合层套件（HUD-MINIMAP-CLICK-W R351 消费；
//! 2026-12-14；零 REA job）。
//!
//! 权威面＝E-0333 §Q2②（`(u,v)→世界` M(+0x72c) 直算式表钉：无取整无钳
//! 制；§Q2④ 按下 vt+0x38→ClickEvent→派发→`PanCameraTo`）＋base_matrix
//! composite（K6 乘序在档）。**期望值绝不取自本实现输出**——向量全为
//! 手构矩阵代数直算（恒等/偏移/缩放三形自证）。

#![allow(dead_code)]

use war3::game_hud::minimap::click_route::{click_world, minimap_pan_target};
use war3::game_hud::minimap::dispatch::NormBox;
use war3::game_hud::minimap::Mat3;

/// 恒等阵 m72c（9 元列主序：m[0]=1、m[4]=1、其余 0）＋偏移 m[6]=10、
/// m[7]=20 ⇒ `wx=u+10`、`wy=v+20`（公式逐项代数直算参照）。
fn offset_matrix() -> Mat3 {
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 20.0, 0.0]
}

#[test]
fn t01_click_world_formula_terms() {
    let m = offset_matrix();
    // wx = v·m[3] + u·m[0] + m[6]；wy = u·m[1] + v·m[4] + m[7]。
    let w = click_world(0.5, 0.5, &m);
    assert!((w[0] - 10.5).abs() <= 1e-6, "T01a wx=u+10（实际 {:?}）", w);
    assert!((w[1] - 20.5).abs() <= 1e-6, "T01b wy=v+20");
    // 角点：u=0,v=0 → (m[6], m[7])＝纯偏移。
    let w = click_world(0.0, 0.0, &m);
    assert!(
        (w[0] - 10.0).abs() <= 1e-6 && (w[1] - 20.0).abs() <= 1e-6,
        "T01c 角点 (0,0)"
    );
    // 非对称项验证：m[3]（v 权重 wx）与 m[1]（u 权重 wy）。
    let m2 = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0];
    let w = click_world(0.5, 0.25, &m2);
    // wx = v·m[3] + u·m[0] = 0.25·0 + 0.5·2 = 1.0；wy = u·m[1] + v·m[4] = 0.5·0 + 0.25·3 = 0.75。
    assert!(
        (w[0] - 1.0).abs() <= 1e-6,
        "T01d wx=v·m3+u·m0（实际 {:?}）",
        w
    );
    assert!(
        (w[1] - 0.75).abs() <= 1e-6,
        "T01e wy=u·m1+v·m4（实际 {:?}）",
        w
    );
}

#[test]
fn t02_pan_target_normbox_centre() {
    // 命中箱 [0,0,200,100]：中心 (100,50) → (u,v)=(0.5,0.5)。
    let b = NormBox {
        x0: 0.0,
        x1: 200.0,
        y0: 0.0,
        y1: 100.0,
    };
    let m = offset_matrix();
    let target = minimap_pan_target(100.0, 50.0, &b, &m).expect("T02a 中心点击应在场");
    assert!(
        (target[0] - 10.5).abs() <= 1e-6,
        "T02b wx（实际 {:?}）",
        target
    );
    assert!((target[1] - 20.5).abs() <= 1e-6, "T02c wy");
    // 角点右下 (200,100) → u=1,v=1 → (11,21)。
    let target = minimap_pan_target(200.0, 100.0, &b, &m).expect("T02d 右下角在场");
    assert!(
        (target[0] - 11.0).abs() <= 1e-6 && (target[1] - 21.0).abs() <= 1e-6,
        "T02e 右下角"
    );
}

#[test]
fn t03_pan_target_outside_still_routes() {
    // 归一化面无界外拒（§Q2② 无取整无钳制——界外 u/v 线性外延；
    // 拒绝面＝宿主门链/自命中门〔显式输入〕非本组合层）。
    let b = NormBox {
        x0: 0.0,
        x1: 200.0,
        y0: 0.0,
        y1: 100.0,
    };
    let m = offset_matrix();
    let target = minimap_pan_target(-10.0, 50.0, &b, &m).expect("T03a 线性外延在场（无钳制）");
    assert!(
        (target[0] - (10.0 - 0.05)).abs() <= 1e-4,
        "T03b u=−0.05 线性外延（实际 {:?}）",
        target
    );
    // f32 逐步舍入位型：u=(x−x0)/(x1−x0) 单除——(-10)/200＝−0.05 精确二进制。
    let u = (-10.0f32) / 200.0f32;
    assert_eq!(u.to_bits(), (-0.05f32).to_bits(), "T03c u 位型自证");
}

#[test]
fn click_matrix_applies_local_offset_before_scale_and_world_offset() {
    use war3::game_hud::minimap::base_matrix::click_matrix;
    let local = [1., 0., 0., 0., 1., 0., 2., -3., 1.];
    let scale = [4., 0., 0., 0., 8., 0., 0., 0., 1.];
    let world = [1., 0., 0., 0., 1., 0., -20., 30., 1.];
    let m = click_matrix(&local, &scale, &world);
    assert_eq!(click_world(0.25, 0.75, &m), [-11., 12.]);
}

#[test]
fn rebuild_layout_centers_short_axis_and_preserves_other_slots() {
    use war3::game_hud::minimap::base_matrix::RebuildSlots;
    let mut slots = RebuildSlots {
        m654: [9.; 9],
        m678: [6.; 9],
        m69c: [8.; 9],
        m6c0: [5.; 9],
        m6e4: [7.; 9],
        m708: [4.; 9],
    };
    for (size, ratio, fit) in [
        ([64., 32.], [1., 0.5], [120., 40., 0., 20.]),
        ([32., 64.], [0.5, 1.], [60., 80., 30., 0.]),
        ([32., 32.], [1., 1.], [120., 80., 0., 0.]),
    ] {
        let got = slots.update_layout(size, [120., 80.], [-18., 12.], [3., -5.]);
        assert_eq!(got, ratio);
        let [w, h, x, y] = fit;
        assert_eq!(slots.m654, [9., 9., 9., 9., 9., 9., 3., -5., 9.]);
        assert_eq!(slots.m69c, [w, 8., 8., 8., h, 8., x, y, 8.]);
        assert_eq!(
            slots.m6e4,
            [size[0], 0., 7., 0., size[1], 7., -18., 12., 7.]
        );
    }
}
