//! 鼠标镜头平移（边缘滚动＋中键拖拽）契约套件。
//!
//! 消费面＝`camstate::mouse_pan`：速度基 `SPEED_BASE`（E-0213 R346⑥）、六门
//! 路由 `scroll_arm_route`（E-0213 R346②）、相机投影矩阵单一源
//! `render::model3d`（E-0254/E-0295 消费面）、拖拽抓地语义（E-0340 模型
//! 语义的显式输入承载）。方向语义/边缘带宽＝产品显式输入（模块头沿守）。
#![cfg(feature = "render")]

use war3::camstate::{mat4_invert, unproject_ground, MousePanState, ScrollGateSupply, SPEED_BASE};
use war3::render::model3d::{look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295, Mat4};

fn test_view_proj(eye: [f32; 3], at: [f32; 3], aspect: f32) -> Mat4 {
    let view = look_at_d3d_z_up(eye, at);
    let proj = ndc_z_unit_range(&perspective_e0295(
        70.0_f32.to_radians(),
        aspect,
        100.0,
        5000.0,
    ));
    mat_mul(&proj, &view)
}

fn identity() -> Mat4 {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

#[test]
fn mat4_invert_produces_identity_for_camera_view_proj() {
    let vp = test_view_proj([0.0, -1000.0, 1000.0], [0.0, 0.0, 0.0], 800.0 / 600.0);
    let inv = mat4_invert(&vp).expect("non-singular camera matrix");
    let prod = mat_mul(&vp, &inv);
    let id = identity();
    for (i, (got, want)) in prod.iter().zip(id.iter()).enumerate() {
        assert!(
            (got - want).abs() < 1e-3,
            "m[{i}] got {got} want {want} (prod={prod:?})"
        );
    }
}

#[test]
fn unproject_center_hits_camera_target_and_screen_axes_map() {
    let eye = [0.0, -1000.0, 1000.0];
    let at = [0.0, 0.0, 0.0];
    let vp = test_view_proj(eye, at, 800.0 / 600.0);
    let inv = mat4_invert(&vp).unwrap();
    let viewport = [800.0, 600.0];
    let center = unproject_ground(&inv, viewport, [400.0, 300.0], 0.0).unwrap();
    assert!(
        center[0].abs() < 1e-2 && center[1].abs() < 1e-2,
        "center={center:?}"
    );
    assert_eq!(center[2], 0.0);
    // 屏幕左缘 → 世界 X−；右缘 → X+；上缘 → Y+；下缘 → Y−（与 key_scroll 同向）。
    let left = unproject_ground(&inv, viewport, [40.0, 300.0], 0.0).unwrap();
    let right = unproject_ground(&inv, viewport, [760.0, 300.0], 0.0).unwrap();
    let top = unproject_ground(&inv, viewport, [400.0, 40.0], 0.0).unwrap();
    let bottom = unproject_ground(&inv, viewport, [400.0, 560.0], 0.0).unwrap();
    assert!(
        left[0] < -50.0 && right[0] > 50.0,
        "left={left:?} right={right:?}"
    );
    assert!(
        top[1] > 50.0 && bottom[1] < -50.0,
        "top={top:?} bottom={bottom:?}"
    );
}

#[test]
fn edge_band_directions_gate_and_axes() {
    let gates = ScrollGateSupply {
        in_game: true,
        ..ScrollGateSupply::default()
    };
    let viewport = [800.0, 600.0];
    let mut st = MousePanState::default();
    assert_eq!(st.edge_delta(viewport, &gates, 1.0, 0.016), [0.0, 0.0]);
    st.on_cursor_moved(4.0, 300.0);
    let [dx, dy] = st.edge_delta(viewport, &gates, 1.0, 0.016);
    assert!(dx < 0.0 && dy == 0.0);
    assert!((dx - -SPEED_BASE * 0.016).abs() < 1e-3);
    st.on_cursor_moved(796.0, 300.0);
    assert!(st.edge_delta(viewport, &gates, 1.0, 0.016)[0] > 0.0);
    st.on_cursor_moved(400.0, 2.0);
    let [dx, dy] = st.edge_delta(viewport, &gates, 1.0, 0.016);
    assert!(dx == 0.0 && dy > 0.0, "top dy={dy}");
    st.on_cursor_moved(400.0, 598.0);
    let [dx, dy] = st.edge_delta(viewport, &gates, 1.0, 0.016);
    assert!(dx == 0.0 && dy < 0.0, "bottom dy={dy}");
    // 双角＝双轴独立分量。
    st.on_cursor_moved(1.0, 1.0);
    let [dx, dy] = st.edge_delta(viewport, &gates, 1.0, 0.016);
    assert!(dx < 0.0 && dy > 0.0);
    // 中心＝零；在局门关＝零；dt=0/零尺寸＝零。
    st.on_cursor_moved(400.0, 300.0);
    assert_eq!(st.edge_delta(viewport, &gates, 1.0, 0.016), [0.0, 0.0]);
    st.on_cursor_moved(2.0, 300.0);
    let closed = ScrollGateSupply::default();
    assert_eq!(st.edge_delta(viewport, &closed, 1.0, 0.016), [0.0, 0.0]);
    assert_eq!(st.edge_delta(viewport, &gates, 1.0, 0.0), [0.0, 0.0]);
    assert_eq!(st.edge_delta([0.0, 0.0], &gates, 1.0, 0.016), [0.0, 0.0]);
    // 光标离窗＝零。
    st.on_cursor_left();
    assert_eq!(st.edge_delta(viewport, &gates, 1.0, 0.016), [0.0, 0.0]);
}

#[test]
fn middle_drag_moves_target_opposite_world_cursor_motion() {
    let vp = test_view_proj([0.0, -1000.0, 1000.0], [0.0, 0.0, 0.0], 800.0 / 600.0);
    let viewport = [800.0, 600.0];
    let gates = ScrollGateSupply {
        in_game: true,
        ..ScrollGateSupply::default()
    };
    let mut st = MousePanState::default();
    st.on_cursor_moved(400.0, 300.0);
    st.on_middle_button(true);
    assert!(st.begin_drag(&vp, 0.0, viewport));
    assert!(st.is_dragging());
    // 同位置＝零位移。
    assert_eq!(st.drag_delta(viewport, &gates), [0.0, 0.0]);
    // 光标右移 → 相机目标点向 X−（地形跟随光标）。
    st.on_cursor_moved(480.0, 300.0);
    let [dx, dy] = st.drag_delta(viewport, &gates);
    assert!(dx < 0.0, "drag right dx={dx}");
    assert!(dy.abs() < 1e-3, "drag right dy={dy}");
    // 同一新位置再算＝零（基已更新）。
    assert_eq!(st.drag_delta(viewport, &gates), [0.0, 0.0]);
    // 重新在屏中心按下：光标下移（x 不变）→ 相机目标点向 Y+。
    st.on_middle_button(false);
    st.on_cursor_moved(400.0, 300.0);
    st.on_middle_button(true);
    assert!(st.begin_drag(&vp, 0.0, viewport));
    st.on_cursor_moved(400.0, 360.0);
    let [dx, dy] = st.drag_delta(viewport, &gates);
    assert!(dx.abs() < 1e-3, "drag down dx={dx}");
    assert!(dy > 0.0, "drag down dy={dy}");
    // 拖拽中边缘滚动停。
    st.on_cursor_moved(1.0, 1.0);
    assert_eq!(st.edge_delta(viewport, &gates, 1.0, 0.016), [0.0, 0.0]);
    // 释放＝停止拖拽、清会话。
    st.on_middle_button(false);
    assert!(!st.is_dragging());
    assert_eq!(st.drag_delta(viewport, &gates), [0.0, 0.0]);
}

#[test]
fn drag_gate_blocked_and_focus_loss_cancel() {
    let vp = test_view_proj([0.0, -1000.0, 1000.0], [0.0, 0.0, 0.0], 800.0 / 600.0);
    let viewport = [800.0, 600.0];
    let open = ScrollGateSupply {
        in_game: true,
        ..ScrollGateSupply::default()
    };
    let closed = ScrollGateSupply::default();
    let mut st = MousePanState::default();
    st.on_cursor_moved(400.0, 300.0);
    st.on_middle_button(true);
    assert!(st.begin_drag(&vp, 0.0, viewport));
    st.on_cursor_moved(500.0, 300.0);
    assert_eq!(
        st.drag_delta(viewport, &closed),
        [0.0, 0.0],
        "in_game 门关＝零位移"
    );
    // 门关时基已更新：门开同位置不再跳变。
    assert_eq!(st.drag_delta(viewport, &open), [0.0, 0.0]);
    // 失焦＝取消拖拽并清光标。
    st.on_focus(false);
    assert!(!st.is_dragging());
    assert!(st.cursor().is_none());
    // 取消后按下状态也清：需重新按中键才可建立会话。
    assert!(!st.begin_drag(&vp, 0.0, viewport));
}

#[test]
fn begin_drag_requires_middle_cursor_and_valid_matrix() {
    let vp = test_view_proj([0.0, -1000.0, 1000.0], [0.0, 0.0, 0.0], 800.0 / 600.0);
    let viewport = [800.0, 600.0];
    let mut st = MousePanState::default();
    st.on_cursor_moved(400.0, 300.0);
    assert!(!st.begin_drag(&vp, 0.0, viewport), "中键未按下");
    st.on_middle_button(true);
    st.on_cursor_left();
    assert!(!st.begin_drag(&vp, 0.0, viewport), "光标缺席");
    st.on_cursor_moved(400.0, 300.0);
    let singular = [0.0f32; 16];
    assert!(!st.begin_drag(&singular, 0.0, viewport), "奇异矩阵");
    assert!(st.begin_drag(&vp, 0.0, viewport));
    // 已在拖拽＝不重复捕获。
    assert!(!st.begin_drag(&vp, 0.0, viewport));
}
