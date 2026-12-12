//! 相机 tick 接线套件（CAM-TICK 2026-12-12；E-0323 增补 CAM-EV ⑻–⑾＋增补
//! CAM-EV3 ①③④⑤ 消费——零 REA job，期望值=独立模型逐 op 复算，不抄产品
//! 输出）。
//!
//! 覆盖：噪声发生器使能门内逐帧推进／target·source 噪声偏移施加（⑽ R1/R4
//! 公式形＋CAM-EV3 ④ min 对称）／基线每帧重导出非累积（R4 注记）／rotate
//! mode 2 捕获+角推进+合成（CAM-EV3 ③＋⑾ R5/R6 不变式）／边界钳制四界
//! （CAM-EV3 ⑤）／未 seed 零态=零扰动（PLAYABILITY 基线保持前提）。

use war3::world_runtime::camera_fog::camera::{CameraBoundary, CameraState, PI_F32};
use war3::world_runtime::camera_fog::noise::NoiseGenerator;

fn seeded_gen(value_seed: (f32, f32)) -> NoiseGenerator {
    // walk 支直入（countdown=0）：一步 pos=step、值=0.5·2·pos²+3·pos+1
    // （N2 转录参数形：c2=2/c1=3/base=1/step=0.5——期望序列 2.75/5.0/7.75…）。
    NoiseGenerator {
        value: value_seed.0,
        target: value_seed.1,
        pos: 0.0,
        step: 0.5,
        coefficient_linear: 3.0,
        coefficient_quad: 2.0,
        base: 1.0,
        life: f32::MAX,
        walk_active: true,
        countdown: 0.0,
    }
}

#[test]
fn noise_gens_advance_within_enable_gate_only() {
    let mut cam = CameraState::new();
    cam.target_noise.enabled = true;
    cam.target_noise_gens = [seeded_gen((0.0, 0.0)), seeded_gen((0.0, 0.0))];
    // source 侧未使能：gen3 预置非零走值位→不得推进。
    let mut g3 = seeded_gen((0.0, 0.0));
    g3.pos = 7.0;
    cam.source_noise_gens = [g3, seeded_gen((0.0, 0.0))];

    cam.step_noise();
    let (g1, g2) = (&cam.target_noise_gens[0], &cam.target_noise_gens[1]);
    // 一步：pos=0.5、值=walk_value(0.5)=0.5·2·0.25+1.5+1=2.75（N2 首步钉值形）。
    assert_eq!(g1.pos, 0.5);
    assert_eq!(g1.value, 2.75);
    assert_eq!(g2.pos, 0.5);
    assert_eq!(g2.value, 2.75);
    // source 未使能：pos 不动。
    assert_eq!(cam.source_noise_gens[0].pos, 7.0);

    // 关门后 target gen 亦不动。
    cam.target_noise.enabled = false;
    cam.step_noise();
    assert_eq!(cam.target_noise_gens[0].pos, 0.5);
    assert_eq!(cam.source_noise_gens[0].pos, 7.0);
}

#[test]
fn target_noise_offset_applied_per_frame_non_accumulated() {
    let mut cam = CameraState::new();
    cam.target_noise.enabled = true;
    cam.target_noise_gens = [seeded_gen((0.0, 0.0)), seeded_gen((0.0, 0.0))];
    cam.step_noise(); // gen1 θ=2.75、gen2 mag=2.75
    let theta = cam.target_noise_gens[0].value;
    let mag = cam.target_noise_gens[1].value;

    let t0 = cam.render_target_position();
    let t1 = cam.render_target_position();
    // 同一走值态重复读=同值（基线每帧重导出非累积——R4 注记）。
    assert_eq!(t0, t1);
    // 偏移=⑽ 公式形独立复算。
    let exp = [
        0.0 + mag * theta.cos(),
        0.0 + mag * theta.sin(),
        0.0 + mag * theta.sin().min(theta.cos()),
    ];
    for i in 0..3 {
        assert_eq!(t0[i], exp[i], "comp {i}");
    }

    // 推进一步后偏移随走值变化（5.0 步进形：pos=1.0→值=5.0）。
    cam.step_tweens(0.0);
    cam.step_rotate(0.0);
    cam.step_noise();
    let theta2 = cam.target_noise_gens[0].value;
    let mag2 = cam.target_noise_gens[1].value;
    assert_eq!(theta2, 5.0);
    assert_eq!(mag2, 5.0);
    let t2 = cam.render_target_position();
    let exp2 = [
        mag2 * theta2.cos(),
        mag2 * theta2.sin(),
        mag2 * theta2.sin().min(theta2.cos()),
    ];
    for i in 0..3 {
        assert!(
            (t2[i] - exp2[i]).abs() < 1e-6,
            "comp2 {i}: {} vs {}",
            t2[i],
            exp2[i]
        );
    }
}

#[test]
fn source_noise_offset_applies_to_eye_only() {
    let mut cam = CameraState::new();
    cam.source_noise.enabled = true;
    cam.source_noise_gens = [seeded_gen((0.0, 0.0)), seeded_gen((0.0, 0.0))];
    cam.target_noise.enabled = true;
    cam.target_noise_gens = [seeded_gen((0.0, 0.0)), seeded_gen((0.0, 0.0))];
    cam.step_noise();

    // eye=球坐标导出（默认域值：dist1650/aoa304°/rot90°/zoff0，target=0）＋
    // source 偏移；target 偏移只进 at 面。
    let eye = cam.render_eye_position();
    let tgt = cam.tick_target_position();
    // 球坐标独立复算（C1 公式形）。
    let aoa = 304.0 * PI_F32 / 180.0;
    let rot = 90.0 * PI_F32 / 180.0;
    let dist = 1650.0_f32;
    let horiz = dist * aoa.cos();
    let exp_eye = [
        0.0 - horiz * rot.cos(),
        0.0 - horiz * rot.sin(),
        0.0 + 0.0 - dist * aoa.sin(),
    ];
    let s_theta = cam.source_noise_gens[0].value;
    let s_mag = cam.source_noise_gens[1].value;
    assert_eq!(tgt, [0.0; 3], "tick 基线 target 不含 target 噪声");
    let exp_tgt = cam.render_target_position();
    assert_ne!(exp_tgt[0], 0.0, "render target 含 target 偏移");
    for i in 0..3 {
        assert!((eye[i] - exp_eye[i]).abs() > 1e-3, "eye {i} 含 source 偏移");
    }
    // source 偏移分量独立复算。
    let off = cam.source_noise_offset().unwrap();
    assert_eq!(off[0], s_mag * s_theta.cos());
    assert_eq!(off[1], s_mag * s_theta.sin());
    assert_eq!(off[2], s_mag * s_theta.sin().min(s_theta.cos()));
    // eye==球坐标基线＋off（同形加法逐位；f32 无减法回收等价性）。
    for i in 0..3 {
        assert_eq!(eye[i], exp_eye[i] + off[i], "eye offset comp {i}");
    }
}

#[test]
fn rotate_mode_capture_zero_angle_then_compose_r6_invariant() {
    let mut cam = CameraState::new();
    cam.set_field(6, 0.0, 0.0, false);
    cam.target_pos = [300.0, 400.0, 0.0];
    // 捕获（CAM-EV3 ③）：target_offset=(300,400,0)−(100,200,0)、angle=0。
    cam.set_rotate_mode(100.0, 200.0, PI_F32 / 2.0, 2.0);
    let rm = cam.rotate_mode.clone().unwrap();
    assert_eq!(rm.angle_rad, 0.0);
    assert_eq!(rm.target_offset, [200.0, 200.0, 0.0]);
    // 角 0=恒等合成：tick target=原 target（合成不动位）。
    assert_eq!(cam.tick_target_position(), [300.0, 400.0, 0.0]);

    // 推进 1s：angle=π/2（软加）→合成=Rz(90°)·(200,200,0)+center=(−200,200)+center
    // ＝R6 右手系不变式（offset (200,200)→(−200,200)）；cos(π/2) 有 −4.4e-8
    // 级尾差→1e-4 容差（R5/R6 执行台形为同式真字节，此处容差只吃 libm 尾差）。
    cam.step_rotate(1.0);
    let t = cam.tick_target_position();
    assert!((t[0] - (-100.0)).abs() < 1e-4, "x {}", t[0]);
    assert!((t[1] - 400.0).abs() < 1e-4, "y {}", t[1]);
    assert_eq!(t[2], 0.0);
    // 读面回卷不越界（wrap 后仍在 [0,2π)）。
    let rm2 = cam.rotate_mode.clone().unwrap();
    assert!(rm2.angle_rad >= 0.0);
}

#[test]
fn boundary_clamp_four_bounds_on_tick_face() {
    let mut cam = CameraState::new();
    cam.boundary = Some(CameraBoundary {
        x_min: -100.0,
        x_max: 100.0,
        y_min: -50.0,
        y_max: 50.0,
    });
    // pan 出界→tick 面钳制（PanCameraTo 提交域出界路径；CAM-EV3 ⑤）。
    cam.pan_to(500.0, -800.0, None);
    let t = cam.tick_target_position();
    assert_eq!(t, [100.0, -50.0, 0.0]);
    // 域内不钳。
    cam.pan_to(10.0, -20.0, None);
    assert_eq!(cam.tick_target_position(), [10.0, -20.0, 0.0]);
    // 边界缺位=不钳（未装配域零扰动）。
    cam.boundary = None;
    cam.pan_to(500.0, -800.0, None);
    assert_eq!(cam.tick_target_position(), [500.0, -800.0, 0.0]);
}

#[test]
fn unseeded_gens_and_no_boundary_keep_baseline_untouched() {
    let mut cam = CameraState::new();
    cam.target_noise.enabled = true;
    cam.source_noise.enabled = true;
    cam.step_noise();
    cam.step_noise();
    // 零态 gen（未 seed）：值恒 0＝零位移。
    assert_eq!(cam.target_noise_offset(), Some([0.0; 3]));
    assert_eq!(cam.source_noise_offset(), Some([0.0; 3]));
    assert_eq!(cam.render_target_position(), cam.tick_target_position());
    assert_eq!(cam.render_eye_position(), cam.eye_position());
    // mode=0 无 rotate：tick 面=target 域值面。
    assert_eq!(cam.tick_target_position(), cam.target_position());
}

#[test]
fn ground_z_nine_point_flat_plane_lifts_target() {
    // CAM-RIDE：九点核 out.z=Σw·h/Σw（e0323 增补节 ⑤）——均权九点平面
    // z=1024 ⇒ target z=1024；眼 z 随 target 球坐标同步传播。
    let mut cam = CameraState::new();
    let plane: std::sync::Arc<war3::world_runtime::camera_fog::GroundZFn> =
        std::sync::Arc::new(|_x: f32, _y: f32| 1024.0_f32);
    cam.ground_z = Some(war3::world_runtime::camera_fog::GroundZSampler(plane));
    let t = cam.tick_target_position();
    assert_eq!(t, [0.0, 0.0, 1024.0]);
    // eye z=tgt.z+zoff−dist·sin(aoa)（C1 公式形）——基面抬升同步传播。
    let e = cam.render_eye_position();
    let expect = 1024.0 - cam.fields[0] * cam.fields[2].sin();
    assert!((e[2] - expect).abs() < 1e-3, "eye z {} != {}", e[2], expect);
}

#[test]
fn ground_z_center_weight_only_samples_target_point() {
    // 中心权重形：非中心权=0 ⇒ 只采 (x,y) 本点（九点序中心=下标 4）。
    let mut cam = CameraState::new();
    cam.ground_weights = [0.0; 9];
    cam.ground_weights[4] = 1.0;
    let slope: std::sync::Arc<war3::world_runtime::camera_fog::GroundZFn> =
        std::sync::Arc::new(|x: f32, y: f32| 100.0 * x + 10.0 * y);
    cam.ground_z = Some(war3::world_runtime::camera_fog::GroundZSampler(slope));
    cam.target_pos = [64.0, 32.0, 0.0];
    let t = cam.tick_target_position();
    assert_eq!(t, [64.0, 32.0, 100.0 * 64.0 + 10.0 * 32.0]);
}

#[test]
fn ground_z_zero_weight_band_keeps_state_z() {
    // 全零权带=wsum 0 保护（不除零）：z 维持状态机值。
    let mut cam = CameraState::new();
    cam.ground_weights = [0.0; 9];
    let plane: std::sync::Arc<war3::world_runtime::camera_fog::GroundZFn> =
        std::sync::Arc::new(|_x: f32, _y: f32| 1024.0_f32);
    cam.ground_z = Some(war3::world_runtime::camera_fog::GroundZSampler(plane));
    cam.target_pos = [8.0, 9.0, 5.0];
    assert_eq!(cam.tick_target_position(), [8.0, 9.0, 5.0]);
}

#[test]
fn ground_z_sampler_absent_keeps_state_z() {
    // 采样器缺席（headless 既有契约）：z 不变。
    let mut cam = CameraState::new();
    cam.target_pos = [1.0, 2.0, 3.0];
    assert_eq!(cam.tick_target_position(), [1.0, 2.0, 3.0]);
}
