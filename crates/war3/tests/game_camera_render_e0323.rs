//! 对局相机域值→呈现相机投影公开契约与真链读面套件（CAM-W 2026-12-12，
//! WORLD-BLANK 沿留①消费；零 REA job）。
//!
//! 权威面＝`docs/evidence/e0323.md`（C1/C5/A6.3：CCameraWar3 域值→球坐标
//! eye/target 导出与 E-0254 视图矩阵一致；A 系 Reset 0 档默认表）×
//! `docs/evidence/e0254.md` 增补（WRES-EV §1：FUN_6f0d31d0 透视/FUN_6f0d2ad0
//! look-at 全库唯一站转录）×E-0295 事实⑲（up 一般式源域未证＝up ẑ 承载沿留）。
//! 产品单一源＝`game_client::game_camera::from_state`（bin 模块 path-include）；
//! 消费面＝windowed/headless 每帧 `WorldModelsGpu::override_camera`＋
//! `TerrainGeosetGpu::write_view_proj`。
//!
//! 钉值纪律：eye/target 公式已由 `battle_camera_fog_e0323`（E-0323 A6.3/C1
//! 真字节对拍 47/47）锁定——本套件只锁**组合面**（打包恒等/同式恒等/行为面），
//! 不重抄公式数值。

#![allow(dead_code)]

#[path = "../src/bin/game_client/game_camera.rs"]
mod game_camera;

use game_camera::from_state;
use war3::render::model3d::{look_at_d3d_z_up, mat_mul, ndc_z_unit_range, perspective_e0295};
use war3::world_runtime::camera_fog::CameraState;

fn finite(m: &[f32; 16]) -> bool {
    m.iter().all(|v| v.is_finite())
}

/// 默认域值（Reset 0 档表，E-0323 A 系）投影：打包恒等锁＋同式恒等锁＋
/// 有限性＋视轴方向性（at=视线目标 ⇒ NDC 中心；clip.w=z_view=distance）。
#[test]
fn default_fields_projection_contract() {
    let cam = CameraState::new();
    let cf = from_state(&cam, 800.0, 600.0);
    // 打包恒等（SceneCamera=域值直读，不得转写）。
    assert_eq!(cf.scene.eye, cam.eye_position(), "eye=球坐标导出直读");
    assert_eq!(cf.scene.at, cam.target_position(), "at=target 直读");
    assert_eq!(cf.scene.fov.to_bits(), cam.get_field(3).to_bits(), "fov");
    assert_eq!(cf.scene.near.to_bits(), cam.get_field(7).to_bits(), "near");
    assert_eq!(cf.scene.far.to_bits(), cam.get_field(1).to_bits(), "far");
    // 同式恒等（view_proj=ndc∘(P×V)；单一源不得漂移）。
    // E-0333，800×600 世界帧 y=[20,471)。灯柱看板的前向取自视图第三行。
    assert_eq!(cf.size(), [800., 451.]);
    let forward = war3::render::anima::reference_vector(cf.scene.eye, cf.scene.at);
    for (index, expected) in [2, 6, 10].into_iter().zip(forward) {
        assert!((cf.view[index] - expected).abs() < 1e-6);
    }
    let hand = ndc_z_unit_range(&mat_mul(
        &perspective_e0295(cf.scene.fov, 800.0 / 451.0, cf.scene.near, cf.scene.far),
        &look_at_d3d_z_up(cf.scene.eye, cf.scene.at),
    ));
    assert_eq!(cf.view_proj, hand, "view_proj 与 bg_camera_mvp 同式逐位");
    assert!(finite(&cf.view_proj) && finite(&cf.view) && finite(&cf.proj));
    // 视轴方向性：at 世界点投影居中（默认 rot=90°/aoa=304°/dist=1650 ⇒
    // eye=(≈0,−922.66,+1367.92)）；clip.w=视深=distance。
    let p = [0.0f32, 0.0, 0.0, 1.0];
    let clip: [f32; 4] = {
        let m = &cf.view_proj;
        let mut c = [0.0f32; 4];
        for (col, v) in c.iter_mut().enumerate() {
            *v = m[col * 4] * p[0]
                + m[col * 4 + 1] * p[1]
                + m[col * 4 + 2] * p[2]
                + m[col * 4 + 3] * p[3];
        }
        c
    };
    assert!(clip[3] > 0.0, "clip.w=z_view>0（目标在相机前方）");
    let (nx, ny) = (clip[0] / clip[3], clip[1] / clip[3]);
    assert!(nx.abs() < 1e-3, "at 居中：ndc.x={nx}");
    assert!(ny.abs() < 1e-3, "at 居中：ndc.y={ny}");
    // eye 高于目标（默认 AOA=304° ⇒ sin<0 ⇒ −dist·sin>0）：默认=俯视位姿。
    assert!(
        cf.scene.eye[2] > cf.scene.at[2],
        "默认俯视：eye.z={} > at.z={}",
        cf.scene.eye[2],
        cf.scene.at[2]
    );
}

/// SetCameraField 立即支（|dur|<0.001，E-0323 A4.1）行为面：distance 立即
/// 生效→eye/矩阵随域值变；fov/near/far 域直通投影域。
#[test]
fn set_field_immediate_drives_projection() {
    let mut cam = CameraState::new();
    let base = from_state(&cam, 800.0, 600.0);
    // distance 3000（field 0，非角度；dur=0=立即支）。
    cam.set_field(0, 3000.0, 0.0, false);
    let cf = from_state(&cam, 800.0, 600.0);
    assert_eq!(cam.get_field(0), 3000.0, "立即支落 fields");
    assert_ne!(cf.scene.eye, base.scene.eye, "distance 变 ⇒ eye 变");
    assert_eq!(cf.scene.at, base.scene.at, "target 不随 distance 变");
    assert_ne!(cf.view_proj, base.view_proj, "投影随域值变");
    // eye.z 公式直读恒等（−dist·sin(aoa)；同式锁非手抄）。
    let aoa = cam.get_field(2);
    let dist = cam.get_field(0);
    let zoff = cam.get_field(6);
    let expect_z = cf.scene.at[2] + zoff - dist * aoa.sin();
    assert_eq!(cf.scene.eye[2].to_bits(), expect_z.to_bits(), "eye.z 同式");
    // fov 域直通投影域（field 3 度入弧出：90° 立即）。
    cam.set_field(3, 90.0, 0.0, true);
    let cf2 = from_state(&cam, 800.0, 600.0);
    let fov90 = 90.0f32.to_radians();
    assert!(
        (cf2.scene.fov - fov90).abs() < 1e-6,
        "度入弧出：fov={}",
        cf2.scene.fov
    );
    assert_ne!(cf2.proj, cf.proj, "fov 变 ⇒ 投影变");
    assert_eq!(cf2.scene.eye, cf.scene.eye, "fov 不动 eye");
}

/// 链级读面（CAM-W）：车道缺席=None；安装后=执行域相机状态（域值投影
/// 与直读同一 CameraState 实例——渲染消费单一数据源）。
#[test]
fn chain_camera_state_read_face() {
    let map = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/DotA v6.83d.w3x"
    ));
    if !map.exists() {
        eprintln!("SKIP_ENV 缺基准语料 DotA v6.83d.w3x");
        return;
    }
    let session = match war3::game_session::LoadSession::new(
        map,
        war3::game_session::LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    };
    let slots = std::num::NonZeroUsize::new(1).unwrap();
    let mut chain = war3::world_entry::WorldEntryChain::new(session, slots, 0);
    assert!(
        chain.camera_state().is_none(),
        "车道缺席=None（渲染侧保持装载面相机）"
    );
    chain
        .install_script_lane(Vec::new(), Vec::new())
        .expect("空车道装载（最小程序件）");
    let fog = chain
        .minimap_fog_grid()
        .expect("fog in a mapless script lane");
    assert_eq!((fog.width, fog.height, fog.stride), (64, 64, 64));
    assert_eq!((fog.origin_x, fog.origin_y), (-4096.0, -4096.0));
    let cam = chain.camera_state().expect("车道在场=相机读面在场");
    let cf = from_state(cam, 800.0, 600.0);
    assert_eq!(cf.scene.eye, cam.eye_position(), "链级=同一状态实例");
    assert!(finite(&cf.view_proj));
}
