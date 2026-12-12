//! 相机噪声发生器走值核与 Tick 应用/旋转合成纯函数核套件（CAM-NOISE
//! 2026-12-12；E-0323 增补 CAM-EV ⑻–⑾ 消费；零 REA job）。
//!
//! 钉值＝`evidence/summaries/e0323-camtw-emu.txt`（28/28 双跑同哈希）执行台
//! 参数机械转录（N2/N3/N4 seed 与 R1/R4/R5 基线同源——期望值按真字节独立
//! 模型逐 op f32 舍入复算，不读产品输出）。Tick 接线宿主/重定目标 RNG/旋转
//! 角推进＝沿留（noise.rs 档注），本套件只锁纯函数核。

use war3::world_runtime::camera_fog::noise::{
    axis_angle_z_matrix, noise_offset, rotate_compose, NoiseGenerator,
};

/// 独立模型：walk 支一步（逐 op 一次 f32 舍入——执行台 `walk_model` 同形，
/// 静态转录 0x6f880ee0..0x6f880f60）。
fn walk_step(g: &mut NoiseGenerator) -> f32 {
    g.pos += g.step;
    let q = ((g.coefficient_quad * g.pos) * g.pos) * 0.5;
    let l1 = g.coefficient_linear * g.pos;
    let v = q + l1 + g.base;
    g.value = v;
    g.life -= 1.0;
    if g.life <= 0.0 {
        g.value = g.target;
        g.life = 0.0;
    }
    g.value
}

/// N2 走值核真字节六步（seed 同执行台：v0=10/pos0=0/step=0.5/c1=3/c2=2/
/// base=1/life=1e6）——前三步=['2.75','5.0','7.75']（摘要钉值），全六步
/// 与独立模型逐位同。
#[test]
fn n2_walk_core_six_steps() {
    let mut g = NoiseGenerator {
        value: 10.0,
        target: 99.0,
        pos: 0.0,
        step: 0.5,
        coefficient_linear: 3.0,
        coefficient_quad: 2.0,
        base: 1.0,
        life: 1e6,
        walk_active: true,
        countdown: 0.0,
    };
    // 独立模型（本地复算，逐 op 舍入）。
    let mut m = g;
    let mut expect = Vec::new();
    for _ in 0..6 {
        expect.push(walk_step(&mut m));
    }
    let mut got = Vec::new();
    for _ in 0..6 {
        g.step();
        got.push(g.value);
    }
    assert_eq!(got.len(), 6);
    assert_eq!(
        format!("{:?}", got[..3].to_vec()),
        "[2.75, 5.0, 7.75]",
        "摘要 N2 前三步钉值"
    );
    for (i, (a, b)) in got.iter().zip(expect.iter()).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "步 {i} 逐位同独立模型");
    }
    assert_eq!(got[0].to_bits(), 2.75f32.to_bits());
}

/// N3 寿命衰减 snap（life=2）：步 1 life=1 值=2.75；步 2 life=0 值=snap
/// 目标 77.0（当步 snap，位级）。
#[test]
fn n3_life_expiry_snaps_to_target() {
    let mut g = NoiseGenerator {
        value: 10.0,
        target: 77.0,
        pos: 0.0,
        step: 0.5,
        coefficient_linear: 3.0,
        coefficient_quad: 2.0,
        base: 1.0,
        life: 2.0,
        walk_active: true,
        countdown: 0.0,
    };
    g.step();
    assert_eq!(g.life, 1.0);
    assert_eq!(g.value.to_bits(), 2.75f32.to_bits());
    g.step();
    assert_eq!(g.life, 0.0);
    assert_eq!(g.value.to_bits(), 77.0f32.to_bits(), "当步 snap 目标");
    // snap 后不再推进（重定目标=⑿ 沿留，本核保持）。
    g.step();
    assert_eq!(g.value.to_bits(), 77.0f32.to_bits());
    assert_eq!(g.life, 0.0);
}

/// N4 倒计时分支（walk 未激活、countdown=2.5、值=5.0）：步 1..3 countdown
/// 1.5/0.5/0.0 值不动；步 4（到 0 当步转 walk——seed 空域）值=0.0。
#[test]
fn n4_countdown_then_walk() {
    let mut g = NoiseGenerator {
        value: 5.0,
        target: 0.0,
        pos: 0.0,
        step: 0.0,
        coefficient_linear: 0.0,
        coefficient_quad: 0.0,
        base: 0.0,
        life: 0.0,
        walk_active: false,
        countdown: 2.5,
    };
    let mut seq = Vec::new();
    for _ in 0..4 {
        g.step();
        seq.push((g.countdown, g.value));
    }
    let expect: [(f32, f32); 4] = [(1.5, 5.0), (0.5, 5.0), (0.0, 5.0), (0.0, 0.0)];
    for (i, ((gc, gv), (ec, ev))) in seq.iter().zip(expect.iter()).enumerate() {
        assert_eq!(gc, ec, "步 {i} countdown");
        assert_eq!(gv.to_bits(), ev.to_bits(), "步 {i} 值");
    }
}

/// R1 Tick 噪声应用（θ=1.5/mag=2.5/基线 (444,555,666)——执行台 gen 预置
/// 演化一步后的 θ/mag 值）：期望按独立模型逐 op f32 舍入。
#[test]
fn r1_noise_application_formula() {
    let theta: f32 = 1.5;
    let mag: f32 = 2.5;
    let tgt = [444.0f32, 555.0, 666.0];
    let got = noise_offset(tgt, theta, mag, false);
    let (s, c) = (f32::sin(theta), f32::cos(theta));
    let exp = [tgt[0] + mag * c, tgt[1] + mag * s, tgt[2] + mag * s.min(c)];
    assert!(
        (got[0] - exp[0]).abs() < 0.5
            && (got[1] - exp[1]).abs() < 0.5
            && (got[2] - exp[2]).abs() < 0.5,
        "R1 公式面：got={got:?} exp={exp:?}"
    );
    assert!((got[0] - 444.17685).abs() < 1e-3, "x=444+2.5·cos(1.5)");
    assert!((got[1] - 557.49371).abs() < 1e-3, "y=555+2.5·sin(1.5)");
    assert!((got[2] - 666.17682).abs() < 1e-3, "z=666+2.5·min(sin,cos)");
}

/// R4 vertOnly 分支：x/y=基线不动、z += mag（668.5=666+2.5）。
#[test]
fn r4_vert_only_branch() {
    let got = noise_offset([444.0, 555.0, 666.0], 1.5, 2.5, true);
    assert_eq!(got[0], 444.0);
    assert_eq!(got[1], 555.0);
    assert!((got[2] - 668.5).abs() < 1e-4, "z+=mag: {}", got[2]);
}

/// R5/R6 旋转合成（angle=π/2、center=(1000,2000,0)、offset=(30,−40,0)）：
/// got=(1040,2030,0)；Rz(90°) 几何不变式 offset→(40,30,·)。
#[test]
fn r5_r6_rotate_compose() {
    let angle = std::f32::consts::FRAC_PI_2;
    let m = axis_angle_z_matrix(angle);
    // R7 有界面（|m|≤1.001）。
    assert!(m.iter().all(|v| v.abs() <= 1.001), "R7 矩阵有界: {m:?}");
    let got = rotate_compose([1000.0, 2000.0, 0.0], [30.0, -40.0, 0.0], &m);
    assert!((got[0] - 1040.0).abs() < 1e-3, "R5 x: {}", got[0]);
    assert!((got[1] - 2030.0).abs() < 1e-3, "R5 y: {}", got[1]);
    assert!(got[2].abs() < 1e-3, "R5 z: {}", got[2]);
    // R6 不变式（右手系）。
    assert!((got[0] - 1040.0).abs() < 1.0 && (got[1] - 2030.0).abs() < 1.0);
}
